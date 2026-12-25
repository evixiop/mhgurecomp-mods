//! Display Monster HP — MHGU 1.4.0 Forge 插件: 在画面上实时显示当前大型怪物的血量。
//!
//! 每 [`SCAN_INTERVAL`] 帧(菜单改动后立即)扫描怪物 manager 的 10 个槽位, 取大型怪物
//! (`actor+0xB5F7` 分类字节为 0, 与 monster-size 相同), 读 `param = [actor+0x1428]` 的
//! `param+0x370`(当前血量, i32)和 `param+0x374`(最大血量, i32), 每帧画在背景绘制列表上。
//! 只读不写, 不装 hook。地址与指令字证据见 ../README.md。
#![no_std]

extern crate alloc;

#[path = "../../../../common/forge/autosave.rs"]
mod autosave;
#[path = "../../../../common/forge/config.rs"]
mod config;
// 只读插件: 共用模块里的 `wr` 不用。
#[allow(dead_code)]
#[path = "../../../../common/forge/mem.rs"]
mod mem;
#[path = "../../../../common/forge/menu_font.rs"]
mod font;
#[path = "../../../../common/forge/plugin_init.rs"]
mod plugin_init;
mod overlay;
#[path = "../../../../common/forge/slider.rs"]
mod slider;
mod text;

use core::ffi::{CStr, c_void};
use core::ptr::{addr_of, addr_of_mut, read_volatile};
use core::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering::Relaxed};

use forge::imgui;
use forge::log::prelude::*;
use forge::sys::init::PluginInitParams;

use text::Line;

/// `main+0x1851FE0`: 怪物 manager 指针(与 monster-size / monster-freeze 相同)。
const MANAGER_ROOT: u32 = 0x1851FE0;
const SLOTS: u32 = 0x1C;
pub const SLOT_COUNT: usize = 10;
/// actor 分类字节, 0 = 大型怪物。
const CLASS_FLAG: u32 = 0xB5F7;
/// actor -> param 指针。
const PARAM_POINTER: u32 = 0x1428;
/// param 里的当前血量 / 最大血量(i32)。
const HP: u32 = 0x370;
const HP_MAX: u32 = 0x374;
/// 读到的最大血量超过这个值就当作不是怪物参数(大型怪物实际最多几万)。
const HP_LIMIT: i32 = 10_000_000;
const SCAN_INTERVAL: u32 = 6;
/// 菜单画过之后, 即使悬浮窗关闭也继续扫描这么多帧, 让菜单里的列表保持更新。
const MENU_GRACE: u32 = 30;

/// 安装前核对的指令字。`main+0x98BB0`(`ldr r0, [r1, #0x370]`)不在里面: 秒杀类金手指会改写它。
pub const EVIDENCE: [(u32, u32); 6] = [
    (0x5CEC8, 0xE590001C), // ldr r0, [r0, #0x1C]     manager 槽位表
    (0x97DF0, 0xE3010428), // movw r0, #0x1428        扣血函数 main+0x97DDC: actor -> param
    (0x97DF8, 0xE7BA6000), // ldr r6, [r10, r0]!     r10 = actor + 0x1428
    (0x98BB4, 0xE5912374), // ldr r2, [r1, #0x374]    最大血量
    (0x98BC0, 0xE5813370), // str r3, [r1, #0x370]    扣血后写回当前血量
    (0x98BCC, 0xE5901370), // ldr r1, [r0, #0x370]    重读当前血量做 0..max 钳制
];

const CONFIG: &str = "display_monster_hp.ini";
/// `language` 的默认值: 中文菜单(字体缺失时自动退回英文)。
const LANGUAGE_DEFAULT: usize = text::ZH;
/// `language` 追加在最后: 前面的键与旧版本相同, 旧配置文件照常读取(缺的键按默认值)。
const DEFAULTS: [config::Entry; 8] = [
    ("enabled", 1),
    ("x", 78),
    ("y", 3),
    ("scale", 100),
    ("bar", 1),
    ("percent", 1),
    ("background", 1),
    ("language", LANGUAGE_DEFAULT as i32),
];
const SCALE_MIN: i32 = 50;
const SCALE_MAX: i32 = 300;
/// 插件 romfs 里的中文菜单字体(`scripts/build_menu_font.py` 生成)。
const FONT_PATH: &CStr = c"app:/nativeNX/display_monster_hp/display-monster-hp-cjk.ttf";

/// 菜单语言(`text::EN` / `text::ZH`)。
static LANGUAGE: AtomicU8 = AtomicU8::new(LANGUAGE_DEFAULT as u8);
/// main 基址; 0 表示未安装。
static BASE: AtomicU32 = AtomicU32::new(0);
static ENABLED: AtomicBool = AtomicBool::new(true);
/// 悬浮窗左上角, 屏幕宽 / 高的百分比。
static POS_X: AtomicU32 = AtomicU32::new(78);
static POS_Y: AtomicU32 = AtomicU32::new(3);
/// 字号与尺寸, 百分比。
static SCALE: AtomicU32 = AtomicU32::new(100);
static SHOW_BAR: AtomicBool = AtomicBool::new(true);
static SHOW_PERCENT: AtomicBool = AtomicBool::new(true);
static BACKGROUND: AtomicBool = AtomicBool::new(true);
/// 设置有变化, 下一帧立即扫描。
static DIRTY: AtomicBool = AtomicBool::new(true);
static MENU_TICKS: AtomicU32 = AtomicU32::new(0);

#[derive(Clone, Copy)]
pub struct Monster {
    pub hp: i32,
    pub max: i32,
}

impl Monster {
    const EMPTY: Self = Self { hp: 0, max: 0 };
}

pub struct Snapshot {
    /// manager 存在(在任务里)。
    pub present: bool,
    pub count: usize,
    pub monsters: [Monster; SLOT_COUNT],
}

impl Snapshot {
    pub fn list(&self) -> &[Monster] {
        self.monsters.get(..self.count).unwrap_or(&[])
    }
}

struct State {
    frame: u32,
    snapshot: Snapshot,
}

// 只在游戏线程的 Forge ImGui 回调(菜单与每帧回调同一线程)里访问。
static mut STATE: State =
    State { frame: 0, snapshot: Snapshot { present: false, count: 0, monsters: [Monster::EMPTY; SLOT_COUNT] } };

#[unsafe(no_mangle)]
pub unsafe extern "C" fn forge_onLoad(params: *mut PluginInitParams) {
    unsafe { plugin_init::on_load(params, "Display Monster HP") };
}

#[unsafe(no_mangle)]
pub extern "C" fn forge_onInit() {
    let _ = forge::log::init();
    let base = forge::mem::text_addr();
    if base == 0 || base & 3 != 0 {
        error!("[display_monster_hp] invalid main text base {:08x}; not installed", base);
        return;
    }
    for (offset, word) in EVIDENCE {
        let Some(addr) = base.checked_add(offset) else {
            return;
        };
        if !mem::mapped_integer(addr, 4, false) {
            error!("[display_monster_hp] main+{:#x} unmapped; not installed", offset);
            return;
        }
        let found = unsafe { read_volatile(addr as *const u32) };
        if found != word {
            error!("[display_monster_hp] main+{:#x} is {:08x}, expected {:08x}; not installed", offset, found, word);
            return;
        }
    }
    let values = config::load(CONFIG, DEFAULTS);
    let value = |key: &str| values.iter().find(|entry| entry.0 == key).map_or(0, |entry| entry.1);
    ENABLED.store(value("enabled") != 0, Relaxed);
    POS_X.store(value("x").clamp(0, 100) as u32, Relaxed);
    POS_Y.store(value("y").clamp(0, 100) as u32, Relaxed);
    SCALE.store(value("scale").clamp(SCALE_MIN, SCALE_MAX) as u32, Relaxed);
    SHOW_BAR.store(value("bar") != 0, Relaxed);
    SHOW_PERCENT.store(value("percent") != 0, Relaxed);
    BACKGROUND.store(value("background") != 0, Relaxed);
    let language = match value("language") {
        0 => text::EN,
        1 => text::ZH,
        other => {
            warn!("[display_monster_hp] language = {} unknown (0 = English, 1 = Chinese); using default", other);
            LANGUAGE_DEFAULT
        }
    };
    LANGUAGE.store(language as u8, Relaxed);
    BASE.store(base, Relaxed);
    AUTOSAVE.synced(settings_print());
    info!("[display_monster_hp] loaded at {:08x}, enabled {}", base, ENABLED.load(Relaxed));
}

/// Forge 初始化完 ImGui 之后回调一次(一个插件只能有一个)。`font::init` 先把当前上下文设成加载器的
/// (悬浮窗绘制也靠它), 再把中文菜单字体加进图集。加字体不改默认字体: 悬浮窗的 `igGetFont()` 在
/// 菜单的 push/pop 之外调用, 拿到的仍是 Forge 的拉丁字体。
#[unsafe(no_mangle)]
pub extern "C" fn forge_onImGuiInit(ctx: *mut c_void, _alloc: *mut c_void, _free: *mut c_void) {
    font::init(ctx, FONT_PATH, "display_monster_hp");
}

/// 大型怪物的血量; 不是大型怪物或任何一段不可访问时返回 `None`。
fn large_monster(actor: u32) -> Option<Monster> {
    if actor & 3 != 0 || !mem::mapped(actor, CLASS_FLAG + 1, false) {
        return None;
    }
    if unsafe { mem::rd8(actor + CLASS_FLAG) } != 0 {
        return None;
    }
    let param = unsafe { mem::rd(actor + PARAM_POINTER) };
    if param & 3 != 0 || !mem::mapped(param.wrapping_add(HP), 8, false) {
        return None;
    }
    let hp = unsafe { mem::rd(param + HP) } as i32;
    let max = unsafe { mem::rd(param + HP_MAX) } as i32;
    (max > 0 && max <= HP_LIMIT && hp <= max).then_some(Monster { hp: hp.max(0), max })
}

fn scan(base: u32, out: &mut Snapshot) {
    out.present = false;
    out.count = 0;
    let manager = unsafe { read_volatile((base + MANAGER_ROOT) as *const u32) };
    if manager == 0 || manager & 3 != 0 || !mem::mapped(manager + SLOTS, SLOT_COUNT as u32 * 4, false) {
        return;
    }
    out.present = true;
    for index in 0..SLOT_COUNT {
        let actor = unsafe { mem::rd(manager + SLOTS + index as u32 * 4) };
        let Some(monster) = large_monster(actor) else { continue };
        if let Some(slot) = out.monsters.get_mut(out.count) {
            *slot = monster;
            out.count += 1;
        }
    }
}

fn style() -> overlay::Style {
    overlay::Style {
        x: POS_X.load(Relaxed) as f32 / 100.0,
        y: POS_Y.load(Relaxed) as f32 / 100.0,
        scale: SCALE.load(Relaxed) as f32 / 100.0,
        bar: SHOW_BAR.load(Relaxed),
        percent: SHOW_PERCENT.load(Relaxed),
        background: BACKGROUND.load(Relaxed),
    }
}

/// 每帧回调(游戏线程)。不加锁、不写文件; 每 `SCAN_INTERVAL` 帧才做内存检查。
#[forge::imgui_free_render]
fn tick() {
    let base = BASE.load(Relaxed);
    if base == 0 {
        return;
    }
    let state = unsafe { &mut *addr_of_mut!(STATE) };
    state.frame = state.frame.wrapping_add(1);
    AUTOSAVE.tick(settings_print(), save_config);
    let enabled = ENABLED.load(Relaxed);
    let menu = MENU_TICKS.load(Relaxed);
    if menu > 0 {
        MENU_TICKS.store(menu - 1, Relaxed);
    }
    if !enabled && menu == 0 {
        // 关闭且菜单没在看: 不做任何内存访问。
        state.snapshot.present = false;
        state.snapshot.count = 0;
        return;
    }
    if DIRTY.load(Relaxed) || state.frame % SCAN_INTERVAL == 0 {
        DIRTY.store(false, Relaxed);
        scan(base, &mut state.snapshot);
    }
    if enabled {
        overlay::draw(state.snapshot.list(), &style());
    }
}

/// 设置改动后自动写盘(见 `common/forge/autosave.rs`)。
static AUTOSAVE: autosave::Autosave = autosave::Autosave::new();

/// 写进配置文件的那些值的指纹。
fn settings_print() -> u32 {
    autosave::fingerprint([
        ENABLED.load(Relaxed) as i32,
        POS_X.load(Relaxed) as i32,
        POS_Y.load(Relaxed) as i32,
        SCALE.load(Relaxed) as i32,
        SHOW_BAR.load(Relaxed) as i32,
        SHOW_PERCENT.load(Relaxed) as i32,
        BACKGROUND.load(Relaxed) as i32,
        LANGUAGE.load(Relaxed) as i32,
    ])
}

fn save_config() -> bool {
    let mut entries = DEFAULTS;
    for entry in &mut entries {
        entry.1 = match entry.0 {
            "enabled" => ENABLED.load(Relaxed) as i32,
            "x" => POS_X.load(Relaxed) as i32,
            "y" => POS_Y.load(Relaxed) as i32,
            "scale" => SCALE.load(Relaxed) as i32,
            "bar" => SHOW_BAR.load(Relaxed) as i32,
            "percent" => SHOW_PERCENT.load(Relaxed) as i32,
            "background" => BACKGROUND.load(Relaxed) as i32,
            "language" => LANGUAGE.load(Relaxed) as i32,
            _ => entry.1,
        };
    }
    config::save(CONFIG, &entries)
}

fn checkbox(label: &CStr, flag: &AtomicBool) {
    let mut on = flag.load(Relaxed);
    if imgui::checkbox(label, &mut on) {
        flag.store(on, Relaxed);
        DIRTY.store(true, Relaxed);
    }
}

fn slider(label: &CStr, value: &AtomicU32, min: i32, max: i32) {
    let mut current = value.load(Relaxed) as i32;
    if slider::int(label, &mut current, min, max) {
        value.store(current.clamp(min, max) as u32, Relaxed);
    }
}

#[forge::imgui_render]
fn menu() {
    // 节标题保持 ASCII, 与 Forge 菜单里其他插件一致。
    if !imgui::tree_node(c"Display Monster HP") {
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
    MENU_TICKS.store(MENU_GRACE, Relaxed);
    checkbox(t.enabled, &ENABLED);
    imgui::same_line(0.0, -1.0);
    let mut chinese = LANGUAGE.load(Relaxed) as usize == text::ZH;
    if imgui::checkbox(t.chinese, &mut chinese) {
        LANGUAGE.store(if chinese { text::ZH } else { text::EN } as u8, Relaxed);
    }
    if chinese && font::missing() {
        imgui::text("Chinese font display-monster-hp-cjk.ttf missing; menu shown in English.");
    }
    checkbox(t.bar, &SHOW_BAR);
    checkbox(t.percent, &SHOW_PERCENT);
    checkbox(t.background, &BACKGROUND);
    slider(t.position_x, &POS_X, 0, 100);
    slider(t.position_y, &POS_Y, 0, 100);
    slider(t.scale, &SCALE, SCALE_MIN, SCALE_MAX);
    imgui::text(t.slider_hint);

    let snapshot = unsafe { &(*addr_of!(STATE)).snapshot };
    if !snapshot.present {
        imgui::text(t.not_present);
    } else if snapshot.count == 0 {
        imgui::text(t.no_monster);
    }
    for (index, monster) in snapshot.list().iter().enumerate() {
        let mut line = Line::new();
        text::monster_line(&mut line, t, index + 1, monster, true);
        imgui::text(line.as_str());
    }
    imgui::text(t.autosave);
}
