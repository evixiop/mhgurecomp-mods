//! Monster Min HP — MHGU 1.4.0 Forge 插件: 任务记录里选中的怪物固定抽到原生最低血量档。
//!
//! 挂钩血量档 selector `main+0x68310`。普通抽档(`mode == 0`)且怪物 id 对应的任务缓存项是选中的
//! 记录时, 把随机数参数改成 0 再调用原函数, 于是总选中权重表第一项(各表里 delta 最小的一档)。
//! 其他模式(固定档、弱小招来)、Weakener 调整和边界钳制都走原流程。地址与指令字证据见 ../README.md。
//!
//! 菜单中文 / 英文两种(`text`), 中文用插件自带的字体子集(`font`), 字体缺失时自动显示英文。
#![no_std]

extern crate alloc;

#[path = "../../../../common/forge/autosave.rs"]
mod autosave;
#[path = "../../../../common/forge/config.rs"]
mod config;
#[path = "../../../../common/forge/menu_font.rs"]
mod font;
#[allow(dead_code)]
#[path = "../../../../common/forge/mem.rs"]
mod mem;
#[path = "../../../../common/forge/plugin_init.rs"]
mod plugin_init;
mod text;

use core::ptr::read_volatile;
use core::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering::Relaxed};

use forge::imgui;
use forge::log::prelude::*;
use forge::sys::init::PluginInitParams;

/// `main+0x3A8EF4`: `getter(quest, id)` 返回 `quest + 0x14E0 + 8 * k`(第 k 条怪物记录)或 0。
const CACHE_GETTER: u32 = 0x3A8EF4;
/// `main+0x188AD90`: 任务对象指针; selector 经 GOT `main+0x1838D28` 取的就是这个地址。
const QUEST_ROOT: u32 = 0x188AD90;
const CACHE: u32 = 0x14E0;
const CACHE_STRIDE: u32 = 8;
/// getter 比较的 id 槽数(`quest+0x12D4` 起, 步长 0x10)。
const RECORDS: usize = 5;

/// 安装前核对的指令字; 覆盖 selector 入口前两条指令及 getter 入口。
pub const EVIDENCE: [(u32, u32); 5] = [
    (0x68310, 0xE92D48F0),  // push {r4-r7, r11, lr}   selector w0
    (0x68314, 0xE59F0170),  // ldr r0, [pc, #0x170]    selector w1
    (0x6832C, 0xEB0D02F0),  // bl 0x3A8EF4
    (0x68424, 0xE713F114),  // sdiv r3, r4, r1         (r4 = 随机数参数)
    (0x3A8EF4, 0xE59020A4), // ldr r2, [r0, #0xA4]
];

const CONFIG: &str = "monster_min_hp.ini";
/// 配置数组里 `language` 的下标: 放在最后, 前面 `enabled`、`monster1..5` 的下标与旧版本相同。
const LANGUAGE_KEY: usize = RECORDS + 1;
/// `language` 的默认值: 中文菜单(字体缺失时自动退回英文)。
const LANGUAGE_DEFAULT: usize = text::ZH;
const DEFAULTS: [config::Entry; RECORDS + 2] = [
    ("enabled", 1),
    ("monster1", 1), ("monster2", 1), ("monster3", 0), ("monster4", 0), ("monster5", 0),
    ("language", LANGUAGE_DEFAULT as i32),
];

/// main 基址; 0 表示未安装。
static BASE: AtomicU32 = AtomicU32::new(0);
static ENABLED: AtomicBool = AtomicBool::new(true);
/// bit k = 任务记录第 k + 1 只。
static MASK: AtomicU32 = AtomicU32::new(0b11);
/// 菜单语言(`text::EN` / `text::ZH`)。
static LANGUAGE: AtomicU8 = AtomicU8::new(LANGUAGE_DEFAULT as u8);

/// 插件 romfs 里的中文菜单字体(`scripts/build_menu_font.py` 生成)。
const FONT_PATH: &core::ffi::CStr = c"app:/nativeNX/monster_min_hp/monster-min-hp-cjk.ttf";

/// Forge 加载器在 ImGui 初始化后回调这里(`forge_onImGuiInit`); 用来装中文菜单字体。
#[unsafe(no_mangle)]
pub extern "C" fn forge_onImGuiInit(ctx: *mut core::ffi::c_void, _alloc: *mut core::ffi::c_void, _free: *mut core::ffi::c_void) {
    font::init(ctx, FONT_PATH, "monster_min_hp");
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn forge_onLoad(params: *mut PluginInitParams) {
    unsafe { plugin_init::on_load(params, "Monster Min HP") };
}

#[unsafe(no_mangle)]
pub extern "C" fn forge_onInit() {
    let _ = forge::log::init();
    let base = forge::mem::text_addr();
    if base == 0 || base & 3 != 0 {
        error!("[monster_min_hp] invalid main text base {:08x}; not installed", base);
        return;
    }
    for (offset, word) in EVIDENCE {
        let Some(addr) = base.checked_add(offset) else {
            return;
        };
        if !mem::mapped_integer(addr, 4, false) {
            error!("[monster_min_hp] main+{:#x} unmapped; not installed", offset);
            return;
        }
        let found = unsafe { read_volatile(addr as *const u32) };
        if found != word {
            error!("[monster_min_hp] main+{:#x} is {:08x}, expected {:08x}; not installed", offset, found, word);
            return;
        }
    }
    let values = config::load(CONFIG, DEFAULTS);
    ENABLED.store(values[0].1 != 0, Relaxed);
    let mask = (0..RECORDS).filter(|&k| values[k + 1].1 != 0).fold(0u32, |mask, k| mask | 1 << k);
    MASK.store(mask, Relaxed);
    let language = match values[LANGUAGE_KEY].1 {
        0 => text::EN,
        1 => text::ZH,
        other => {
            warn!("[monster_min_hp] language = {} unknown (0 = English, 1 = Chinese); using default", other);
            LANGUAGE_DEFAULT
        }
    };
    LANGUAGE.store(language as u8, Relaxed);
    BASE.store(base, Relaxed);
    AUTOSAVE.synced(settings_print());
    forge::install_hook!(base, select_hp_tier);
    info!("[monster_min_hp] loaded at {:08x}, enabled {}, records {:05b}", base, ENABLED.load(Relaxed), mask);
}

/// `main+0x68310`: `selector(this, mode, id, roll) -> HP 表索引`。
///
/// 只用整数寄存器, 不碰 VFP; 不加锁、不写文件。
#[forge::hook(offset = 0x68310)]
fn select_hp_tier(this: u32, mode: u32, id: u32, roll: u32) -> u32 {
    let roll = if mode == 0 && selected(id) { 0 } else { roll };
    original!(this, mode, id, roll)
}

/// `id` 是否对应选中的任务怪物记录。
///
/// selector 随后会用同一个任务对象和 id 调用同一个 getter; 这里不比原流程多读任何地址。
fn selected(id: u32) -> bool {
    let mask = MASK.load(Relaxed);
    if mask == 0 || !ENABLED.load(Relaxed) {
        return false;
    }
    let base = BASE.load(Relaxed);
    if base == 0 || !mem::mapped_integer(base.wrapping_add(QUEST_ROOT), 4, false) {
        return false;
    }
    let quest = unsafe { read_volatile((base + QUEST_ROOT) as *const u32) };
    if quest == 0 || quest & 3 != 0 || !mem::mapped_integer(quest, CACHE + RECORDS as u32 * CACHE_STRIDE, false) {
        return false;
    }
    let getter: extern "C" fn(u32, u32) -> u32 = unsafe { core::mem::transmute((base + CACHE_GETTER) as usize) };
    let offset = getter(quest, id).wrapping_sub(quest.wrapping_add(CACHE));
    let record = offset / CACHE_STRIDE;
    offset % CACHE_STRIDE == 0 && record < RECORDS as u32 && mask >> record & 1 != 0
}

/// 设置改动后自动写盘(见 `common/forge/autosave.rs`)。
static AUTOSAVE: autosave::Autosave = autosave::Autosave::new();

/// 写进配置文件的那些值的指纹。
fn settings_print() -> u32 {
    autosave::fingerprint([
        ENABLED.load(Relaxed) as i32,
        MASK.load(Relaxed) as i32,
        LANGUAGE.load(Relaxed) as i32,
    ])
}

/// 每帧(绘制线程): 设置改过且静置后写一次盘。不读游戏内存。
#[forge::imgui_free_render]
fn tick() {
    AUTOSAVE.tick(settings_print(), save_config);
}

fn save_config() -> bool {
    let mut entries = DEFAULTS;
    entries[0].1 = ENABLED.load(Relaxed) as i32;
    let mask = MASK.load(Relaxed);
    for (k, entry) in entries[1..=RECORDS].iter_mut().enumerate() {
        entry.1 = (mask >> k & 1) as i32;
    }
    entries[LANGUAGE_KEY].1 = LANGUAGE.load(Relaxed) as i32;
    config::save(CONFIG, &entries)
}

#[forge::imgui_render]
fn menu() {
    // 节标题保持 ASCII, 与 Forge 菜单里其他插件一致。
    if !imgui::tree_node(c"Monster Min HP") {
        return;
    }
    // 选了中文且字体就位才用中文表; 否则(字体缺失 / 图集还没重建)画英文, 不出乱码。
    let pushed = LANGUAGE.load(Relaxed) as usize == text::ZH && font::push();
    menu_body(if pushed { text::ZH } else { text::EN });
    font::pop(pushed);
    imgui::tree_pop();
}

fn menu_body(lang: usize) {
    let t = text::TEXTS[lang];
    if BASE.load(Relaxed) == 0 {
        imgui::text(t.not_installed);
        return;
    }
    let mut enabled = ENABLED.load(Relaxed);
    if imgui::checkbox(t.enabled, &mut enabled) {
        ENABLED.store(enabled, Relaxed);
    }
    imgui::same_line(0.0, -1.0);
    let mut chinese = LANGUAGE.load(Relaxed) as usize == text::ZH;
    if imgui::checkbox(t.chinese, &mut chinese) {
        LANGUAGE.store(if chinese { text::ZH } else { text::EN } as u8, Relaxed);
    }
    if chinese && font::missing() {
        imgui::text("Chinese font monster-min-hp-cjk.ttf missing; menu shown in English.");
    }
    let mut mask = MASK.load(Relaxed);
    for (k, &label) in t.monsters.iter().enumerate() {
        let mut on = mask >> k & 1 != 0;
        if imgui::checkbox(label, &mut on) {
            mask ^= 1 << k;
            MASK.store(mask, Relaxed);
        }
    }
    imgui::text(t.numbering);
    imgui::text(t.timing);
    imgui::text(t.autosave);
}
