//! 猫饭技能锁定 — MHGU 1.4.0 forge 插件。
//!
//! 原金手指(攻大/短催/磨刀猫饭)逐条语义:
//!
//! ```text
//! 540D0000 01896C20        D = *(u32*)(main + 0x1896C20)   技能表对象指针
//! 780D0000 00000029        D += 0x29                      猫饭技能记录 +0xD
//! 610D0000 00000000 0000003B   *(u8*)D = 0x3B
//! 780D0000 00000001        D += 1
//! 610D0000 00000000 00000035   *(u8*)D = 0x35
//! 780D0000 00000001        D += 1
//! 610D0000 00000000 00000031   *(u8*)D = 0x31
//! ```
//!
//! 三个字节是写死在 `技能表对象 + 0x29` 上的三个猫饭技能 ID。游戏在吃猫饭时
//! (`main+0x1A5D5C`)会先清空记录, 再把菜谱项里的数据抄进来; 不吃猫饭时那里是 0,
//! 所以原金手指必须先吃一次。
//!
//! 本插件把"写一次"改成"常驻锁定":
//!   * `forge_onImGuiFreeRender`(`main+0x22F0` 处每帧无条件调用)里重写记录,
//!     指针每次重新解析, 对象重建也能跟上;
//!   * 挂钩 `main+0x1A5D5C`, 吃猫饭 / 重建记录之后立刻补写;
//!   * 挂钩 `main+0x4D3A08`(record, skillId) -> bool, 只有目标指针是猫饭记录时
//!     对我们的三个 ID 直接返回 true, 覆盖"清空后同一帧内就被查询"的窗口。
//!
//! 技能表对象里有两条记录, 吃一次饭会同时写:
//!
//! | 记录 | 偏移 | 内容 |
//! | --- | --- | --- |
//! | 料理 | `+0x1C` | `+4` = 菜谱项+0x0D(体力), `+5` = `菜谱项+0x0E+0x19` 上限 0x32(耐力), `+6..+0xC` = 菜谱项+0x11..0x17 |
//! | 酱料/饮品 | `+0x2C` | `+4` = 菜谱项+0x0F, `+5` = 菜谱项+0x10(原值), `+6..+0xC` = 菜谱项+0x18..0x1E |
//!
//! 两个记录的 `+0xD..+0xF` 都是三个技能 ID; `+4..+0xC` 是饭参数(体力/耐力/7 种
//! 食事效果 = 面板加成)。只写技能不写饭参数时, 技能生效但人物面板没有攻击力加成,
//! 所以插件两条记录一起写。
//!
//! 地址只对 1.4.0 (build FB08F1D20FD1204F) 成立。
//!
//! 注: 不用 `forge::os::thread` —— Forge 加载器没有导出 `nnos*` 线程符号
//! (`scripts/re/forge_loader_check.py` 会报 4 个 MISS), 插件会在 LoadModule 阶段失败。
#![no_std]
#![allow(static_mut_refs)]

extern crate alloc;

#[path = "../../../../common/forge/autosave.rs"]
mod autosave;
mod config;
mod font;
mod meals;
mod mem;
#[path = "../../../../common/forge/plugin_init.rs"]
mod plugin_init;
mod skills;
#[path = "../../../../common/forge/slider.rs"]
mod slider;
mod text;

use core::ptr::{read_volatile, write_volatile};
use core::sync::atomic::{AtomicBool, AtomicI32, AtomicU8, AtomicU32, Ordering::Relaxed};

use forge::log::prelude::*;
use forge::sys::init::PluginInitParams;

/// main + 0x1896C20: GOT 槽 main+0x1838BC4 指向的全局, 存技能表对象指针。
const SKILL_LIST_GLOBAL: u32 = 0x1896_C20;
/// main + 0x1858978: 当前玩家状态指针。
const PLAYER_GLOBAL: u32 = 0x185_8978;

/// 料理记录在技能表对象里的偏移(`main+0x4D31AC`)。
const DISH_RECORD: u32 = 0x1C;
/// 酱料/饮品记录在技能表对象里的偏移(`main+0x4D31BC`)。
const SAUCE_RECORD: u32 = 0x2C;

/// 记录 +4..+0x0C 的 9 个饭参数(体力 / 耐力 / 食事效果)。
const PARAM_LEN: u32 = 9;
/// 记录 +0xD..+0xF 的三个技能。
const SKILL_OFF: u32 = 0xD;

/// 菜谱项结构。
const ENTRY_STRIDE: u32 = 0x28;
const ENTRY_DISH_PARAM: u32 = 0x0D;
const ENTRY_DISH_LEVEL: u32 = 0x0E;
const ENTRY_DISH_EFFECTS: u32 = 0x11;
const ENTRY_SAUCE_PARAM: u32 = 0x0F;
const ENTRY_SAUCE_LEVEL: u32 = 0x10;
const ENTRY_SAUCE_EFFECTS: u32 = 0x18;

/// 攻大 0x3B / 短催 0x35 / 磨刀 0x31, 与原金手指一致。
const DEFAULT_SKILLS: [u8; 3] = [0x3B, 0x35, 0x31];

static ENABLED: AtomicBool = AtomicBool::new(true);
/// `Diagnostic log` 勾选后打印每帧/每次写入的细节。
static DIAG: AtomicBool = AtomicBool::new(false);
/// 菜单语言(`text::EN` / `text::ZH`, 也是 INI `language` 的值); 与预设名无关。
static LANGUAGE: AtomicU32 = AtomicU32::new(config::LANGUAGE_DEFAULT as u32);
static SKILLS: [AtomicU8; 3] = [
    AtomicU8::new(DEFAULT_SKILLS[0]),
    AtomicU8::new(DEFAULT_SKILLS[1]),
    AtomicU8::new(DEFAULT_SKILLS[2]),
];
/// 最近一次写的餐品ID, -1 = 没套用。
static MEAL: AtomicU32 = AtomicU32::new(u32::MAX);
/// 菜单里 `Meal id` 滑条的值: -2 = 自动, -1 = 不改动, 0..98 = 指定。
static PICK: AtomicI32 = AtomicI32::new(config::MEAL_DEFAULT);
/// 待套用的餐品ID(u32::MAX = 没有): 玩家/技能表还没就绪时由 tick 重试。
static PENDING: AtomicU32 = AtomicU32::new(u32::MAX);
/// tick 的帧计数, 用来给重试限速。
static FRAME: AtomicU32 = AtomicU32::new(0);
/// 上次使用的预设。
static ACTIVE: AtomicU32 = AtomicU32::new(0);
/// 配置里写了 `meal = -2`(自动): 玩家还没就绪时每 128 帧重试。
static AUTO: AtomicBool = AtomicBool::new(false);
/// 最近一次成功锁定的技能表对象, 0 = 还没出现。
static LIST: AtomicU32 = AtomicU32::new(0);

/// 一条记录的饭参数快照。
struct Params {
    head: AtomicU32,
    mid: AtomicU32,
    tail: AtomicU8,
    valid: AtomicBool,
}

impl Params {
    const fn new() -> Self {
        Self {
            head: AtomicU32::new(0),
            mid: AtomicU32::new(0),
            tail: AtomicU8::new(0),
            valid: AtomicBool::new(false),
        }
    }

    /// 从 `addr` 采样; 全 0 视为"没有饭参数", 保留旧值。
    fn adopt(&self, addr: u32) {
        let head = unsafe { read_volatile(addr as *const u32) };
        let mid = unsafe { read_volatile((addr + 4) as *const u32) };
        let tail = unsafe { read_volatile((addr + 8) as *const u8) };
        if head == 0 && mid == 0 && tail == 0 {
            return;
        }
        self.head.store(head, Relaxed);
        self.mid.store(mid, Relaxed);
        self.tail.store(tail, Relaxed);
        self.valid.store(true, Relaxed);
    }

    fn write(&self, addr: u32) -> u32 {
        let mut changed = 0;
        for (index, slot) in [&self.head, &self.mid].iter().enumerate() {
            let value = slot.load(Relaxed);
            let cell = (addr + index as u32 * 4) as *mut u32;
            if unsafe { read_volatile(cell) } != value {
                unsafe { write_volatile(cell, value) };
                changed += 1;
            }
        }
        let value = self.tail.load(Relaxed);
        let cell = (addr + 8) as *mut u8;
        if unsafe { read_volatile(cell) } != value {
            unsafe { write_volatile(cell, value) };
            changed += 1;
        }
        changed
    }
}

static DISH_PARAMS: Params = Params::new();
static SAUCE_PARAMS: Params = Params::new();

/// Forge 加载器在 ImGui 初始化后回调这里(`forge_onImGuiInit`); 用来补中文字体
/// (中文预设名与中文菜单共用同一只 `catfood-cjk.ttf`, 只装一次)。
#[unsafe(no_mangle)]
pub extern "C" fn forge_onImGuiInit(ctx: *mut core::ffi::c_void, _alloc: *mut core::ffi::c_void, _free: *mut core::ffi::c_void) {
    font::init(ctx);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn forge_onLoad(params: *mut PluginInitParams) {
    unsafe { plugin_init::on_load(params, "Cat Food Skill Lock") };
}

const MEAL_APPLY_OFFSET: u32 = 0x1A5D5C;
const MEAL_APPLY_PROLOGUE: [u32; 2] = [0xE92D47F0, 0xE24DD010];
const SKILL_QUERY_OFFSET: u32 = 0x4D3A08;
const SKILL_QUERY_PROLOGUE: [u32; 2] = [0xE5D0200D, 0xE1520001];

fn check_prologue(base: u32, offset: u32, expected: [u32; 2], label: &str) -> bool {
    let Some(addr) = base.checked_add(offset) else {
        return false;
    };
    if !mem::readable(addr, 8) {
        warn!("[foodlock] {} main+{:x} unmapped; hook skipped", label, offset);
        return false;
    }
    let w0 = unsafe { read_volatile(addr as *const u32) };
    let w1 = unsafe { read_volatile((addr + 4) as *const u32) };
    if w0 != expected[0] || w1 != expected[1] {
        warn!(
            "[foodlock] {} main+{:x} prologue {:08x} {:08x}, expected {:08x} {:08x}; hook skipped",
            label, offset, w0, w1, expected[0], expected[1]
        );
        return false;
    }
    true
}

#[unsafe(no_mangle)]
pub extern "C" fn forge_onInit() {
    let _ = forge::log::init();
    let base = forge::mem::text_addr();
    if base == 0 || base & 3 != 0 {
        error!("[foodlock] invalid main text base {:08x}; not installed", base);
        return;
    }
    // 吃猫饭/重建记录之后补写。
    let ok_meal = if check_prologue(base, MEAL_APPLY_OFFSET, MEAL_APPLY_PROLOGUE, "meal_apply") {
        forge::install_hook!(base, meal_apply);
        true
    } else {
        false
    };
    // 技能查询兜底: 记录刚被清空也能回答"有"。
    let ok_query = if check_prologue(base, SKILL_QUERY_OFFSET, SKILL_QUERY_PROLOGUE, "skill_query") {
        forge::install_hook!(base, skill_query);
        true
    } else {
        false
    };

    apply_config();
    AUTOSAVE.synced(settings_print());

    let skills = ids();
    info!(
        "[foodlock] loaded at {:08x}, hooks={}/{}, skills {:02x} {:02x} {:02x}",
        base, ok_meal, ok_query, skills[0], skills[1], skills[2]
    );
    tick();
}

/// 读取本地配置并套用(启动时用)。
fn apply_config() {
    let Some(settings) = config::load() else {
        info!("[foodlock] no savedata, using built-in defaults");
        return;
    };
    ENABLED.store(settings.enabled, Relaxed);
    DIAG.store(settings.diagnostic, Relaxed);
    LANGUAGE.store(settings.language as u32, Relaxed);
    ACTIVE.store(settings.active as u32, Relaxed);
    for (slot, &id) in SKILLS.iter().zip(settings.skills.iter()) {
        slot.store(id, Relaxed);
    }
    apply_pick(settings.meal);
}

/// 食事效果的 7 字节里, 下标就是效果种类; 0 = 攻击, 数值就是面板加成。
const EFFECT_ATTACK: u32 = 0;

/// 菜谱表 `(表首地址, 项数)`, 挂在 `玩家+0x1E4`; 还没建好时返回 None。
fn meal_table(player: u32) -> Option<(u32, u32)> {
    let meals = unsafe { read_volatile((player + 0x1E4) as *const u32) };
    if !mem::readable(meals, 0x70) {
        return None;
    }
    let count = unsafe { read_volatile((meals + 0x64) as *const u32) };
    let data = unsafe { read_volatile((meals + 0x6C) as *const u32) };
    (count != 0).then_some((data, count))
}

/// 餐品ID对应的 `(菜谱项地址, 表内下标, 表总项数)`; 表没建好或该项不可读时返回 None。
fn meal_entry_full(player: u32, id: u32) -> Option<(u32, u32, u32)> {
    let (data, count) = meal_table(player)?;
    let index = table_index(id, count);
    let entry = data + index * ENTRY_STRIDE;
    mem::readable(entry, ENTRY_STRIDE).then_some((entry, index, count))
}

/// 餐品ID对应的 `(菜谱项地址, 表内下标)`; 表没建好或该项不可读时返回 None。
fn meal_entry(player: u32, id: u32) -> Option<(u32, u32)> {
    meal_entry_full(player, id).map(|(entry, index, _)| (entry, index))
}

/// 扫一遍菜谱表(不打日志), 返回攻击加成最高的 `(餐品ID, 料理攻击, 酱料攻击)`。
fn find_best_attack_meal() -> Option<(u32, u8, u8)> {
    let (data, count) = meal_table(player_ptr()?)?;
    // 整张表只验证一次; count 是垃圾值时也在这里拦下, 不会空转。
    if !mem::readable(data, count.checked_mul(ENTRY_STRIDE)?) {
        return None;
    }
    let attack = |effects: u32| -> u8 {
        unsafe { read_volatile((effects + EFFECT_ATTACK) as *const u8) }
    };
    let mut best = ((0u8, 0u8), 0u32);
    for id in 0..count {
        let entry = data + table_index(id, count) * ENTRY_STRIDE;
        let dish = attack(entry + ENTRY_DISH_EFFECTS);
        let sauce = attack(entry + ENTRY_SAUCE_EFFECTS);
        if (dish, sauce) > best.0 {
            best = ((dish, sauce), id);
        }
    }
    (best.0 .0 != 0).then_some((best.1, best.0 .0, best.0 .1))
}

/// 扫一遍菜谱表, 返回攻击加成最高的餐品ID(料理优先, 并列看酱料, 再并列取序号最小)。
fn best_attack_meal() -> Option<u32> {
    let (id, dish, sauce) = find_best_attack_meal()?;
    info!("[foodlock] auto meal {} (attack {}+{})", id, dish, sauce);
    Some(id)
}

/// 设置改动后自动写盘(见 `common/forge/autosave.rs`)。
static AUTOSAVE: autosave::Autosave = autosave::Autosave::new();

/// 写进配置文件的那些值的指纹。
fn settings_print() -> u32 {
    let [a, b, c] = ids();
    autosave::fingerprint([
        ENABLED.load(Relaxed) as i32,
        DIAG.load(Relaxed) as i32,
        ACTIVE.load(Relaxed) as i32,
        a as i32,
        b as i32,
        c as i32,
        PICK.load(Relaxed),
        LANGUAGE.load(Relaxed) as i32,
        config::preset_rev() as i32,
    ])
}

/// 把当前状态写回配置文件。
fn save_config() -> bool {
    let mut active = ACTIVE.load(Relaxed) as usize;
    if active >= config::presets().len() {
        active = 0;
    }
    let settings = config::Settings {
        enabled: ENABLED.load(Relaxed),
        diagnostic: DIAG.load(Relaxed),
        active,
        skills: ids(),
        // 存用户的选择, 不是实际套上的餐品: 否则 -2(自动)存不下来,
        // 还没进存档就点保存时 meal 还会被改写成 -1。
        meal: PICK.load(Relaxed),
        language: LANGUAGE.load(Relaxed) as usize,
    };
    config::save(&settings)
}

fn ids() -> [u8; 3] {
    [SKILLS[0].load(Relaxed), SKILLS[1].load(Relaxed), SKILLS[2].load(Relaxed)]
}

/// 重新解析技能表对象指针。指针本身在 main 的 .bss, 随时可读。
fn skill_list() -> Option<u32> {
    let ptr = unsafe { read_volatile((forge::mem::text_addr() + SKILL_LIST_GLOBAL) as *const u32) };
    (ptr >= 0x1_0000 && ptr & 3 == 0).then_some(ptr)
}

/// 当前玩家状态指针(`main+0x1858978` → 玩家对象)。
fn player_ptr() -> Option<u32> {
    let ptr = unsafe { read_volatile((forge::mem::text_addr() + PLAYER_GLOBAL) as *const u32) };
    (ptr >= 0x1_0000 && ptr & 3 == 0).then_some(ptr)
}

/// 食堂列表序号 → 菜谱表下标。游戏里显示的顺序与表内顺序相反。
fn table_index(id: u32, count: u32) -> u32 {
    count.saturating_sub(1).saturating_sub(id.min(count.saturating_sub(1)))
}

/// 套用一个预设: 三个技能 + 餐品ID。
fn apply_preset(index: usize) {
    let Some(preset) = config::preset(index) else { return };
    for (slot, &id) in SKILLS.iter().zip(preset.skills.iter()) {
        slot.store(id, Relaxed);
    }
    ACTIVE.store(index as u32, Relaxed);
    info!(
        "[foodlock] preset {} '{}': skills {:02x} {:02x} {:02x} meal {}",
        index,
        preset.name(),
        preset.skills[0],
        preset.skills[1],
        preset.skills[2],
        preset.meal
    );
    apply_pick(preset.meal);
}

/// 记下要套用的餐品ID并立刻尝试; 失败(还没进存档)时由 `tick` 继续重试。
fn request_meal(id: u32) {
    PENDING.store(id, Relaxed);
    apply_meal(id);
}

/// 按餐品ID把菜谱项的数据写进两条记录, 复刻 `main+0x1A5D5C` 的写入规则。
fn apply_meal(id: u32) {
    let Some(player) = player_ptr() else { return };
    let Some(list) = skill_list() else { return };
    let Some((entry, index)) = meal_entry(player, id) else { return };

    let dish = list + DISH_RECORD;
    let sauce = list + SAUCE_RECORD;
    // 两条记录在同一对象里, 一次 readable 覆盖 dish+4 .. sauce+SKILL_OFF+3(含两段饭参数)。
    if !mem::readable(dish + 4, PIN_SPAN) {
        return;
    }

    let stamina = dish_stamina(player, entry);

    unsafe {
        write_volatile((dish + 4) as *mut u8, read_volatile((entry + ENTRY_DISH_PARAM) as *const u8));
        write_volatile((dish + 5) as *mut u8, stamina);
        for offset in 0..7u32 {
            let value = read_volatile((entry + ENTRY_DISH_EFFECTS + offset) as *const u8);
            write_volatile((dish + 6 + offset) as *mut u8, value);
        }
        write_volatile((sauce + 4) as *mut u8, read_volatile((entry + ENTRY_SAUCE_PARAM) as *const u8));
        // 酱料记录的 +5 是原值: 游戏 `main+0x1A5E54` 那里不加 0x19, 也不封顶。
        write_volatile((sauce + 5) as *mut u8, read_volatile((entry + ENTRY_SAUCE_LEVEL) as *const u8));
        for offset in 0..7u32 {
            let value = read_volatile((entry + ENTRY_SAUCE_EFFECTS + offset) as *const u8);
            write_volatile((sauce + 6 + offset) as *mut u8, value);
        }
        // 和吃饭一样标记"今天吃过", 并记下餐品ID。
        write_volatile((player + 0x1F) as *mut u8, 1);
        write_volatile((player + 0x21) as *mut u8, id as u8);
    }

    DISH_PARAMS.adopt(dish + 4);
    SAUCE_PARAMS.adopt(sauce + 4);
    MEAL.store(id, Relaxed);
    PENDING.store(u32::MAX, Relaxed);
    info!(
        "[foodlock] meal {} applied (table index {}): dish {:02x?} sauce {:02x?}",
        id,
        index,
        read_params(dish + 4),
        read_params(sauce + 4)
    );
    let _ = pin();
}

/// 料理记录 `+5`(耐力) 的取值。游戏在"今天还没吃饭(`玩家+0x1D/+0x1E` 都是 0)"时写
/// `菜谱项+0x0E + 0x19`, 上限 `0x32`(50); 否则(以及餐品还没解锁时)固定写 `0x32`。
/// 所以菜谱项里写 25 的餐品, 面板上是 50 —— 见 `mods/cat-food-lock/docs/MEALS.md`。
fn dish_stamina(player: u32, entry: u32) -> u8 {
    let fresh = unsafe { read_volatile((player + 0x1D) as *const u8) } == 0
        && unsafe { read_volatile((player + 0x1E) as *const u8) } == 0;
    if !fresh {
        return 0x32;
    }
    let raw = unsafe { read_volatile((entry + ENTRY_DISH_LEVEL) as *const u8) };
    raw.saturating_add(0x19).min(0x32)
}

/// 逐字节读: 调用方会传 `entry + 0x11` 这种非 4 字节对齐的地址, 不能按 u32 读。
fn read_params(addr: u32) -> [u8; PARAM_LEN as usize] {
    let mut out = [0u8; PARAM_LEN as usize];
    if !mem::readable(addr, PARAM_LEN) {
        return out;
    }
    for (index, slot) in out.iter_mut().enumerate() {
        *slot = unsafe { read_volatile((addr + index as u32) as *const u8) };
    }
    out
}

/// 两条记录需要覆盖的总跨度: 从 DISH_RECORD+4 到 SAUCE_RECORD+SKILL_OFF+3。
/// 一次 `readable` 即可验证整个范围, 避免循环内再做 svc。
const PIN_SPAN: u32 = SAUCE_RECORD + SKILL_OFF + 3 - DISH_RECORD - 4;

/// 把两条记录的技能与饭参数写回, 返回写到的技能表对象。
fn pin() -> Option<u32> {
    let list = skill_list()?;
    // 同一指针只在第一次出现时查页表; 指针变了才重新验证。
    // 一次验证覆盖 DISH 和 SAUCE 两条记录的完整操作区间。
    if LIST.load(Relaxed) != list && !mem::readable(list + DISH_RECORD + 4, PIN_SPAN) {
        return None;
    }
    let skills = ids();
    let mut changed = 0u32;
    for record in [DISH_RECORD, SAUCE_RECORD] {
        let base = list + record;
        for (i, &id) in skills.iter().enumerate() {
            let slot = (base + SKILL_OFF + i as u32) as *mut u8;
            if unsafe { read_volatile(slot) } != id {
                unsafe { write_volatile(slot, id) };
                changed += 1;
            }
        }
        let params = if record == DISH_RECORD { &DISH_PARAMS } else { &SAUCE_PARAMS };
        if params.valid.load(Relaxed) {
            changed += params.write(base + 4);
        } else {
            // 装插件之前就吃过饭: 直接接管现有数据。
            // 上面的 readable 已经覆盖了这段范围, 无需再查。
            params.adopt(base + 4);
        }
    }
    if changed != 0 && DIAG.load(Relaxed) {
        info!("[foodlock] rewrote {} byte(s) at {:08x}", changed, list);
    }
    Some(list)
}

/// `forge_onImGuiFreeRender`: Forge 每帧无条件调用的回调(`main+0x22F0`)。
/// 不画任何东西, 只把记录重新钉回去。
#[forge::imgui_free_render]
fn tick() {
    // 关闭插件也要把"关闭"存下来, 所以放在开关判断之前。
    AUTOSAVE.tick(settings_print(), save_config);
    if !ENABLED.load(Relaxed) {
        return;
    }
    let frame = FRAME.fetch_add(1, Relaxed);
    // 自动挑餐品 / 之前没套上的餐品: 玩家还没进存档时重试。
    let pending = PENDING.load(Relaxed);
    if pending != u32::MAX {
        if frame % 64 == 0 {
            apply_meal(pending);
        }
    } else if AUTO.load(Relaxed) && MEAL.load(Relaxed) == u32::MAX {
        if frame % 128 == 0 {
            if let Some(id) = best_attack_meal() {
                request_meal(id);
            }
        }
    }
    match pin() {
        Some(list) => {
            if LIST.swap(list, Relaxed) != list && DIAG.load(Relaxed) {
                info!(
                    "[foodlock] skill list {:08x}: dish {:02x?} (+0x1C) sauce {:02x?} (+0x2C)",
                    list,
                    read_params(list + DISH_RECORD),
                    read_params(list + SAUCE_RECORD)
                );
            }
        }
        None => {
            if LIST.swap(0, Relaxed) != 0 && DIAG.load(Relaxed) {
                info!("[foodlock] skill list unavailable, waiting");
            }
        }
    }
}

/// main+0x1A5D5C: 吃猫饭时把菜谱项抄进两条记录(先清空记录)。
/// 原本它把不吃猫饭的结果写成 0, 现在抄完立刻换回我们的数据。
#[forge::hook(offset = 0x1A5D5C)]
fn meal_apply(a0: u32, a1: u32, a2: u32, a3: u32) -> u32 {
    let ret = original!(a0, a1, a2, a3);
    if let Some(list) = skill_list() {
        if DIAG.load(Relaxed) {
            info!(
                "[foodlock] meal_apply: dish {:02x?} (+0x1C) sauce {:02x?} (+0x2C)",
                read_params(list + DISH_RECORD),
                read_params(list + SAUCE_RECORD)
            );
        }
        for (record, params) in [(DISH_RECORD, &DISH_PARAMS), (SAUCE_RECORD, &SAUCE_PARAMS)] {
            let addr = list + record + 4;
            // 点菜/吃饭都会走这里: 有数据就刷新快照, 空记录则保留上次的快照。
            if mem::readable(addr, PARAM_LEN) {
                params.adopt(addr);
            }
        }
    }
    if ENABLED.load(Relaxed) {
        let _ = pin();
    }
    ret
}

/// main+0x4D3A08: (record, skillId) -> 记录里是否有该技能。
/// 只在 record 是技能表对象的两条饭记录时补答我们的三个 ID, 其它原样返回。
#[forge::hook(offset = 0x4D3A08)]
fn skill_query(record: u32, skill: u32) -> u32 {
    let ret = original!(record, skill);
    if ret != 0 || skill > 0xFF || !ENABLED.load(Relaxed) {
        return ret;
    }
    let Some(list) = skill_list() else { return ret };
    if record != list + DISH_RECORD && record != list + SAUCE_RECORD {
        return ret;
    }
    let id = skill as u8;
    // 0 = 空槽, 不要让它对任何查询都回答"有"。
    if id == 0 {
        return ret;
    }
    let skills = ids();
    if skills.contains(&id) { 1 } else { ret }
}

#[forge::imgui_render]
fn menu() {
    // 节标题保持 ASCII, 与 Forge 菜单里其他插件一致。
    if !forge::imgui::tree_node(c"Cat Food Skill Lock") {
        return;
    }
    // 选了中文且字体就位才用中文表; 否则(字体缺失 / 图集还没重建)画英文, 不出乱码。
    let pushed = LANGUAGE.load(Relaxed) as usize == text::ZH && font::push_menu();
    menu_body(if pushed { text::ZH } else { text::EN });
    font::pop(pushed);
    forge::imgui::tree_pop();
}

fn menu_body(lang: usize) {
    let t = text::TEXTS[lang];

    let mut enabled = ENABLED.load(Relaxed);
    if forge::imgui::checkbox(t.enabled, &mut enabled) {
        ENABLED.store(enabled, Relaxed);
    }
    forge::imgui::same_line(0.0, -1.0);
    let mut chinese = LANGUAGE.load(Relaxed) as usize == text::ZH;
    if forge::imgui::checkbox(t.chinese, &mut chinese) {
        LANGUAGE.store(if chinese { text::ZH } else { text::EN } as u32, Relaxed);
    }
    if chinese && font::missing() {
        forge::imgui::text("Chinese font catfood-cjk.ttf missing; menu shown in English.");
    }

    // 餐品ID 放在配置项最上面: -2 = 自动(攻击最高), -1 = 不改动, 0..98 = 指定(游戏内看到的序号)。
    let mut pick = PICK.load(Relaxed);
    if slider::int(
        t.meal,
        &mut pick,
        config::MEAL_AUTO,
        config::MEAL_MAX,
    ) {
        PICK.store(pick, Relaxed);
    }
    // 松手(或键盘确认)后才真正套用, 拖动的每一帧不写内存。
    if forge::imgui::is_item_deactivated_after_edit() {
        apply_pick(pick);
    }
    draw_meal_info(pick, lang, t);

    // 三个猫饭技能槽: 下拉框显示 `0x3B 猫之骑乘高手` / `0x3B Felyne Rider`, 下方附官方效果说明。
    for (slot, label) in t.skill_slots.into_iter().enumerate() {
        draw_skill_slot(slot, label, lang, t);
    }

    // 预设管理: 名称输入框(留空自动命名) + 新增 / 套用 / 覆盖 / 删除。
    draw_presets(lang, t);

    let mut diag = DIAG.load(Relaxed);
    if forge::imgui::checkbox(t.diagnostic, &mut diag) {
        DIAG.store(diag, Relaxed);
    }

    forge::imgui::text(t.slider_hint);
    forge::imgui::text(t.autosave);
}

/// 菜单里的预设名称输入缓冲(仅 ImGui 渲染线程读写, 保证以 NUL 结尾)。
static mut PRESET_NAME_BUF: [u8; config::NAME_LEN + 1] = [0; config::NAME_LEN + 1];

enum PresetAction {
    Apply(usize),
    Overwrite(usize),
    Delete(usize),
}

/// 读取输入框里去掉首尾空白后的 UTF-8 文本; 为空或非法 UTF-8 时返回 None。
fn preset_input_text(buf: &[u8]) -> Option<&str> {
    let nul = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    let text = core::str::from_utf8(&buf[..nul]).ok()?.trim();
    (!text.is_empty()).then_some(text)
}

/// 拼出带下标的按钮标签: `<文字><id_prefix><index>\0`。
fn indexed_button_label<'a>(buf: &'a mut [u8], text: &str, id_prefix: &[u8], index: usize) -> Option<&'a core::ffi::CStr> {
    let mut len = 0;
    push_utf8(buf, &mut len, text);
    push_str(buf, &mut len, id_prefix);
    push_int(buf, &mut len, index as u32);
    cstr_from_buf(buf, len)
}

/// 预设区块: 名称输入框 +「存为新预设」+ 已有预设列表(套用 / 覆盖 / 删除)。
fn draw_presets(lang: usize, t: &'static text::Text) {
    let buf = unsafe { &mut PRESET_NAME_BUF };
    buf[config::NAME_LEN] = 0;
    forge::imgui::input_text_with_hint(
        t.preset_name,
        t.preset_name_hint,
        buf,
        forge::sys::imgui::ImGuiInputTextFlags::None,
    );

    let count = config::presets().len();
    if count < config::MAX_PRESETS {
        if forge::imgui::button(t.preset_add, forge::sys::imgui::ImVec2 { x: 0.0, y: 0.0 }) {
            let pick = PICK.load(Relaxed);
            let skills = ids();
            let mut auto_buf = [0u8; 64];
            let name = match preset_input_text(buf) {
                Some(custom) => custom,
                None => default_preset_name(&mut auto_buf, count, pick, skills, lang, t),
            };
            if let Some(index) = config::add_preset(name, skills, pick) {
                ACTIVE.store(index as u32, Relaxed);
                buf[0] = 0;
            }
        }
    } else {
        forge::imgui::text_colored(MUTED_COLOR, t.preset_full);
    }

    // 遍历预设时不修改 PRESETS, 把点击动作记下来在循环结束后统一执行。
    let mut action: Option<PresetAction> = None;
    let presets = config::presets();
    let mut label = [0u8; 128];
    let mut action_buf = [0u8; 64];
    for index in 0..presets.len() {
        let name = presets[index].name();
        let text = if !name.is_empty() && font::drawable(name) { name } else { t.preset };
        preset_label(&mut label, index, text);
        let apply_cstr = unsafe { core::ffi::CStr::from_ptr(label.as_ptr() as *const core::ffi::c_char) };
        let pushed = font::push(text);
        let clicked = forge::imgui::button(apply_cstr, forge::sys::imgui::ImVec2 { x: 0.0, y: 0.0 });
        font::pop(pushed);
        if clicked {
            action = Some(PresetAction::Apply(index));
        }

        forge::imgui::same_line(0.0, 6.0);
        if let Some(cstr) = indexed_button_label(&mut action_buf, t.preset_update, b"###cat_food_lock_preset_update", index) {
            if forge::imgui::small_button(cstr) {
                action = Some(PresetAction::Overwrite(index));
            }
        }

        forge::imgui::same_line(0.0, 4.0);
        if let Some(cstr) = indexed_button_label(&mut action_buf, t.preset_delete, b"###cat_food_lock_preset_delete", index) {
            if forge::imgui::small_button(cstr) {
                action = Some(PresetAction::Delete(index));
            }
        }
    }

    match action {
        Some(PresetAction::Apply(index)) => apply_preset(index),
        Some(PresetAction::Overwrite(index)) => {
            let custom = preset_input_text(buf);
            let renamed = custom.is_some();
            if config::update_preset(index, custom, ids(), PICK.load(Relaxed)) {
                ACTIVE.store(index as u32, Relaxed);
                if renamed {
                    buf[0] = 0;
                }
            }
        }
        Some(PresetAction::Delete(index)) => {
            if config::remove_preset(index) {
                let len = config::presets().len();
                let active = ACTIVE.load(Relaxed) as usize;
                let next = if len == 0 {
                    0
                } else if active > index {
                    active - 1
                } else {
                    active.min(len - 1)
                };
                ACTIVE.store(next as u32, Relaxed);
            }
        }
        None => {}
    }
}

/// 生成新预设的默认名称(例如 `攻大 骑乘高手/短期催眠术/打磨术` 或 `AtkL Rider/Booster/Polisher`)。
fn default_preset_name<'a>(
    buf: &'a mut [u8; 64],
    index: usize,
    pick: i32,
    skills: [u8; 3],
    lang: usize,
    t: &'static text::Text,
) -> &'a str {
    let mut len = 0;
    if pick == config::MEAL_AUTO {
        push_utf8(buf, &mut len, t.preset_auto_meal);
    } else if pick < 0 {
        push_utf8(buf, &mut len, t.preset_keep_meal);
    } else {
        let id = pick as u32;
        let resolved = player_ptr().and_then(|player| meal_entry_full(player, id));
        if let Some((entry, table_idx, count)) = resolved {
            let mut wrote_effect = false;
            for kind in 0..7usize {
                let value = unsafe { read_volatile((entry + ENTRY_DISH_EFFECTS + kind as u32) as *const u8) };
                if let Some(tier) = effect_tier_index(kind, value) {
                    push_utf8(buf, &mut len, t.preset_short_effects[kind]);
                    push_utf8(buf, &mut len, t.preset_short_tiers[tier]);
                    wrote_effect = true;
                    break;
                }
            }
            if !wrote_effect {
                if count == meals::MEAL_COUNT as u32 {
                    if let Some(name) = meals::name(lang, table_idx as usize) {
                        push_utf8(buf, &mut len, name);
                    }
                }
                if len == 0 {
                    push_str(buf, &mut len, b"#");
                    push_int(buf, &mut len, id);
                }
            }
        } else {
            push_str(buf, &mut len, b"#");
            push_int(buf, &mut len, id);
        }
    }

    let mut skill_count = 0usize;
    for &sid in &skills {
        if sid == 0 {
            continue;
        }
        let Some(cstr) = skills::label(lang, sid) else { continue };
        let Ok(raw) = cstr.to_str() else { continue };
        // 去掉 `0xXX ` 前缀及常见前缀(`猫之` / `招财猫的` / `Felyne `), 让默认名更紧凑。
        let body = raw.get(5..).unwrap_or(raw);
        let short = if lang == text::ZH {
            body.strip_prefix("猫之").or_else(|| body.strip_prefix("招财猫的")).unwrap_or(body)
        } else {
            body.strip_prefix("Felyne ").unwrap_or(body)
        };
        if short.is_empty() {
            continue;
        }
        if skill_count == 0 {
            if len > 0 {
                push_str(buf, &mut len, b" ");
            }
        } else {
            push_str(buf, &mut len, b"/");
        }
        push_utf8(buf, &mut len, short);
        skill_count += 1;
    }

    if len == 0 {
        push_utf8(buf, &mut len, t.preset);
        push_str(buf, &mut len, b" ");
        push_int(buf, &mut len, index as u32);
    }
    core::str::from_utf8(&buf[..len]).unwrap_or(t.preset)
}

/// 绘制一个技能槽的下拉框(`0xXX 技能名`)与紧随其后的官方效果说明。
fn draw_skill_slot(slot: usize, label: &core::ffi::CStr, lang: usize, t: &'static text::Text) {
    let mut current = SKILLS[slot].load(Relaxed);
    let mut fallback = [0u8; 48];
    let preview = match skills::label(lang, current) {
        Some(known) => known,
        None => {
            let mut len = 0;
            push_hex_u8(&mut fallback, &mut len, current);
            push_utf8(&mut fallback, &mut len, t.skill_unknown_suffix);
            cstr_from_buf(&mut fallback, len).unwrap_or(c"0x??")
        }
    };

    if forge::imgui::begin_combo(label, preview, forge::sys::imgui::ImGuiComboFlags::None) {
        for raw in 0..skills::SKILL_COUNT {
            let sid = raw as u8;
            let Some(entry) = skills::label(lang, sid) else { continue };
            let selected = current == sid;
            if forge::imgui::selectable(
                entry,
                selected,
                forge::sys::imgui::ImGuiSelectableFlags::None,
                forge::sys::imgui::ImVec2 { x: 0.0, y: 0.0 },
            ) {
                SKILLS[slot].store(sid, Relaxed);
                current = sid;
            }
            if selected {
                unsafe { forge::sys::imgui::igSetItemDefaultFocus() };
            }
        }
        forge::imgui::end_combo();
    }

    let desc = skills::desc(lang, current).unwrap_or(t.skill_unknown_desc);
    forge::imgui::push_style_color(forge::sys::imgui::ImGuiCol::Text, MUTED_COLOR);
    forge::imgui::text_wrapped(desc);
    forge::imgui::pop_style_color(1);
}

fn push_hex_u8(buf: &mut [u8], len: &mut usize, value: u8) {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let text = [b'0', b'x', HEX[(value >> 4) as usize], HEX[(value & 0x0F) as usize]];
    push_str(buf, len, &text);
}

/// 生成 `P0 - default###cat_food_lock_preset0` 这样的按钮标签; 名字为空时退回 `P0 - preset`。
/// `###` 之后的 ID 只含下标: 切换菜单语言(`preset` / `预设`)不改变控件 ID。
fn preset_label(buf: &mut [u8], index: usize, name: &str) -> usize {
    let mut len = 0;
    push_str(buf, &mut len, b"P");
    push_int(buf, &mut len, index as u32);
    push_str(buf, &mut len, b" - ");
    if name.is_empty() {
        push_str(buf, &mut len, b"preset");
    } else {
        push_name(buf, &mut len, name);
    }
    push_str(buf, &mut len, b"###cat_food_lock_preset");
    push_int(buf, &mut len, index as u32);
    if len + 1 < buf.len() {
        buf[len] = 0;
        len += 1;
    }
    len
}

/// 复制名字: 按字符截断(不切坏 UTF-8), `#` 换成 `?`(ImGui 用它分隔 ID)。
fn push_name(buf: &mut [u8], len: &mut usize, name: &str) {
    let mut encoded = [0u8; 4];
    for ch in name.chars() {
        let bytes: &[u8] = if ch == '#' {
            b"?"
        } else {
            ch.encode_utf8(&mut encoded).as_bytes()
        };
        if *len + bytes.len() + 1 >= buf.len() {
            return;
        }
        buf[*len..*len + bytes.len()].copy_from_slice(bytes);
        *len += bytes.len();
    }
}

fn push_str(buf: &mut [u8], len: &mut usize, text: &[u8]) {
    for &byte in text {
        if *len + 1 >= buf.len() {
            return;
        }
        buf[*len] = byte;
        *len += 1;
    }
}

fn push_int(buf: &mut [u8], len: &mut usize, mut value: u32) {
    let mut digits = [0u8; 10];
    let mut count = 0;
    loop {
        digits[count] = b'0' + (value % 10) as u8;
        count += 1;
        value /= 10;
        if value == 0 || count == digits.len() {
            break;
        }
    }
    for index in (0..count).rev() {
        if *len + 1 >= buf.len() {
            return;
        }
        buf[*len] = digits[index];
        *len += 1;
    }
}

/// 切换餐品选择(配置 / 预设 / 菜单滑条共用): `-2` 自动挑攻击最高, `-1` 不动饭餐, 其余按餐品ID。
fn apply_pick(pick: i32) {
    // 比 -2 还小的值按"不改动"算, 超过上限的按最后一份。
    let pick = if pick < config::MEAL_AUTO { config::MEAL_NONE } else { pick.min(config::MEAL_MAX) };
    PICK.store(pick, Relaxed);
    AUTO.store(pick == config::MEAL_AUTO, Relaxed);
    // 上一个还没套上的选择作废, 否则 tick 重试时会盖掉这一次的选择。
    PENDING.store(u32::MAX, Relaxed);
    info!("[foodlock] meal pick {}", pick);
    if pick == config::MEAL_AUTO {
        // 清空 MEAL: 玩家/菜谱表还没就绪时, tick 的自动分支才会继续重试。
        MEAL.store(u32::MAX, Relaxed);
        if let Some(id) = best_attack_meal() {
            request_meal(id);
        }
    } else if pick >= 0 {
        request_meal(pick as u32);
    }
}

/// 7 种食事效果的分色高亮(攻=橙红、防=蓝、火=红、水=青、雷=黄、冰=浅蓝、龙=紫)。
const EFFECT_COLORS: [forge::sys::imgui::ImVec4; 7] = [
    forge::sys::imgui::ImVec4 { x: 1.00, y: 0.48, z: 0.25, w: 1.0 }, // 攻击
    forge::sys::imgui::ImVec4 { x: 0.35, y: 0.68, z: 1.00, w: 1.0 }, // 防御
    forge::sys::imgui::ImVec4 { x: 1.00, y: 0.32, z: 0.32, w: 1.0 }, // 火耐性
    forge::sys::imgui::ImVec4 { x: 0.22, y: 0.85, z: 0.90, w: 1.0 }, // 水耐性
    forge::sys::imgui::ImVec4 { x: 1.00, y: 0.88, z: 0.25, w: 1.0 }, // 雷耐性
    forge::sys::imgui::ImVec4 { x: 0.65, y: 0.88, z: 1.00, w: 1.0 }, // 冰耐性
    forge::sys::imgui::ImVec4 { x: 0.78, y: 0.45, z: 1.00, w: 1.0 }, // 龙耐性
];

/// 次要/调试提示颜色(灰)。
const MUTED_COLOR: forge::sys::imgui::ImVec4 = forge::sys::imgui::ImVec4 {
    x: 0.68,
    y: 0.68,
    z: 0.68,
    w: 1.0,
};

/// 写入 UTF-8 文本(按字符边界截断, 至少预留 1 字节给结尾 NUL)。
fn push_utf8(buf: &mut [u8], len: &mut usize, text: &str) {
    let mut encoded = [0u8; 4];
    for ch in text.chars() {
        let bytes = ch.encode_utf8(&mut encoded).as_bytes();
        if *len + bytes.len() + 1 >= buf.len() {
            return;
        }
        buf[*len..*len + bytes.len()].copy_from_slice(bytes);
        *len += bytes.len();
    }
}

/// 在 `buf[len]` 补 NUL 并构造 `&CStr`(无 panic 路径)。
fn cstr_from_buf(buf: &mut [u8], len: usize) -> Option<&core::ffi::CStr> {
    let end = len.min(buf.len().saturating_sub(1));
    buf[end] = 0;
    core::ffi::CStr::from_bytes_until_nul(&buf[..=end]).ok()
}

/// 绘制餐品滑条下方的即时详情(中英本地化 + 效果分色 + 自动模式实效 + 空项提示 + 诊断行)。
fn draw_meal_info(pick: i32, lang: usize, t: &'static text::Text) {
    let (id, is_auto) = if pick == config::MEAL_AUTO {
        let Some((best_id, _, _)) = find_best_attack_meal() else {
            forge::imgui::text(t.meal_state[0]);
            let mut buf = [0u8; 128];
            let mut len = 0;
            push_utf8(&mut buf, &mut len, t.meal_state[2]);
            if let Some(cstr) = cstr_from_buf(&mut buf, len) {
                forge::imgui::text_colored(MUTED_COLOR, cstr);
            }
            return;
        };
        (best_id, true)
    } else if pick < 0 {
        forge::imgui::text(t.meal_state[1]);
        return;
    } else {
        (pick as u32, false)
    };

    let ready =
        player_ptr().and_then(|player| meal_entry_full(player, id).map(|info| (player, info)));
    let Some((player, (entry, index, count))) = ready else {
        forge::imgui::text(t.meal_state[2]);
        return;
    };

    let vit = unsafe { read_volatile((entry + ENTRY_DISH_PARAM) as *const u8) };
    let raw_sta = unsafe { read_volatile((entry + ENTRY_DISH_LEVEL) as *const u8) };
    let sta = dish_stamina(player, entry);
    let mut effects = [0u8; 7];
    for (kind, slot) in effects.iter_mut().enumerate() {
        *slot = unsafe { read_volatile((entry + ENTRY_DISH_EFFECTS + kind as u32) as *const u8) };
    }
    let has_effects = effects.iter().any(|&v| v != 0);

    // 体力 / 耐力 / 7 项效果全 0 时视为真正的空占位项。
    if vit == 0 && raw_sta == 0 && !has_effects {
        forge::imgui::text_colored(MUTED_COLOR, t.meal_empty_slot);
        draw_meal_diag(id, index, raw_sta, is_auto);
        return;
    }

    // 第 1 行: 餐品名(自动模式附带实际选中的 #ID)。仅在菜谱表长度 == 99 时匹配静态表名。
    let dish_name = if count == meals::MEAL_COUNT as u32 {
        meals::name(lang, index as usize)
    } else {
        None
    };
    let mut header = [0u8; 256];
    let mut hlen = 0;
    if is_auto {
        push_utf8(&mut header, &mut hlen, t.meal_auto_prefix);
        push_int(&mut header, &mut hlen, id);
        if let Some(name) = dish_name {
            push_str(&mut header, &mut hlen, b" ");
            push_utf8(&mut header, &mut hlen, name);
        }
    } else {
        push_utf8(&mut header, &mut hlen, t.meal_name_prefix);
        match dish_name {
            Some(name) => push_utf8(&mut header, &mut hlen, name),
            None => {
                push_str(&mut header, &mut hlen, b"#");
                push_int(&mut header, &mut hlen, id);
            }
        }
    }
    forge::imgui::text(core::str::from_utf8(&header[..hlen]).unwrap_or(""));

    // 第 2 行: 体力 / 耐力 + 分色高亮的食事效果(推车摊基础套餐 7 字节全 0 时给灰色提示)。
    let mut base = [0u8; 128];
    let mut blen = 0;
    push_utf8(&mut base, &mut blen, t.meal_hp_prefix);
    push_int(&mut base, &mut blen, vit as u32);
    push_utf8(&mut base, &mut blen, t.meal_sta_prefix);
    push_int(&mut base, &mut blen, sta as u32);
    push_str(&mut base, &mut blen, b"  |  ");
    forge::imgui::text(core::str::from_utf8(&base[..blen]).unwrap_or(""));

    if !has_effects {
        forge::imgui::same_line(0.0, 0.0);
        forge::imgui::text_colored(MUTED_COLOR, t.meal_no_effect);
    } else {
        let mut shown = 0u32;
        for (kind, &value) in effects.iter().enumerate() {
            if value == 0 {
                continue;
            }
            forge::imgui::same_line(0.0, if shown == 0 { 0.0 } else { 10.0 });
            let mut item = [0u8; 64];
            let mut ilen = 0;
            push_utf8(&mut item, &mut ilen, t.meal_effects[kind]);
            if let Some(tier) = effect_tier_index(kind, value) {
                push_utf8(&mut item, &mut ilen, t.meal_tiers[tier]);
            } else {
                push_str(&mut item, &mut ilen, b" +");
            }
            push_int(&mut item, &mut ilen, value as u32);
            if let Some(cstr) = cstr_from_buf(&mut item, ilen) {
                forge::imgui::text_colored(EFFECT_COLORS[kind], cstr);
            }
            shown += 1;
        }
    }

    // 勾选「诊断日志」时额外显示一行内部调试字段(表内序与菜谱原始耐力)。
    draw_meal_diag(id, index, raw_sta, is_auto);
}

fn draw_meal_diag(id: u32, index: u32, raw_sta: u8, is_auto: bool) {
    if !DIAG.load(Relaxed) {
        return;
    }
    let mut diag = [0u8; 96];
    let mut len = 0;
    push_str(&mut diag, &mut len, b"[diag] ");
    if is_auto {
        push_str(&mut diag, &mut len, b"id ");
        push_int(&mut diag, &mut len, id);
        push_str(&mut diag, &mut len, b"  ");
    }
    push_str(&mut diag, &mut len, b"table ");
    push_int(&mut diag, &mut len, index);
    push_str(&mut diag, &mut len, b"  raw_sta ");
    push_int(&mut diag, &mut len, raw_sta as u32);
    if let Some(cstr) = cstr_from_buf(&mut diag, len) {
        forge::imgui::text_colored(MUTED_COLOR, cstr);
    }
}

/// 效果档位下标(0 = 小 / S, 1 = 中 / M, 2 = 大 / L)。
/// 阈值严格复刻游戏代码 `main+0x1A74A4..0x1A77B0`:
/// - 攻击(`0x1A775C`): <=4 小 / <=6 中 / >=7 大 (实值 3/5/7)
/// - 防御(`0x1A7784`): <=9 小 / <=14 中 / >=15 大 (实值 7/10/15)
/// - 五属性耐性(`0x1A74E0..0x1A773C`): <=4 小 / <=9 中 / >=10 大 (实值 3/5/7/10, 5 与 7 均为中)
fn effect_tier_index(kind: usize, value: u8) -> Option<usize> {
    if value == 0 {
        return None;
    }
    match kind {
        0 => Some(if value <= 4 { 0 } else if value <= 6 { 1 } else { 2 }),
        1 => Some(if value <= 9 { 0 } else if value <= 14 { 1 } else { 2 }),
        2..=6 => Some(if value <= 4 { 0 } else if value <= 9 { 1 } else { 2 }),
        _ => None,
    }
}
