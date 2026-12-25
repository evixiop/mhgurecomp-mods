//! 任务重开 / 回集会所 — MHGU 1.4.0 Forge 插件, 取代 DeepDuckFantasy 的两条金手指。
//!
//! * 默认 `L + R + →`(可在 Forge 面板自定义 1~3 键组合)或菜单 `Restart quest`:
//!   放弃当前任务、跳过放弃动画, 回到出发前并自动重新出发, 猫饭保留(`reset.rs`);
//! * 默认 `ZL + ZR + →`(可在 Forge 面板自定义 1~3 键组合)或菜单 `Return to hub`:
//!   立即放弃任务, 正常回集会所 / 村(原金手指是 `ZR+ZL+↑`);
//! * 菜单 `No save`: main 调 `nn::fs::CommitSaveData` 时直接返回成功、不落盘(`code.rs`)。
//!
//! 总开关 `Enabled`(`quest_reset.ini` 的 `enabled`, 默认 1): 关闭后组合键和菜单命令都不响应,
//! No save 补丁撤回(正常存档)。已经在途的重开照常走完并还原猫饭补丁, 上锁也照常跟踪 ——
//! 中途丢下状态机会让游戏停在半途。
//!
//! 之前的版本直接写 main 的 text 段(= 访问违例)或用 `forge_patch_*`(= MHGURecomp 忽略)。
//! 现在全部改走 Forge 2.0.0 的 `forge_hook_create`, 且通过 `common/forge/plugin_init.rs`
//! 导出 `forge_onLoad/forge_onInit`(声明 2.0.0 + `PluginInitParams.name`, 不依赖 `forge::entry`
//! 的 `expect` 也不引入 `#[forge::plugin]` 的全局互斥锁)。
//!
//! 线程: 菜单(`forge_onImGuiRender`)只改原子量; 读写游戏内存和开关补丁都在每帧回调
//! (`forge_onImGuiFreeRender`, 游戏线程)里做。
//!
//! 菜单中文 / 英文两张表在 `text.rs`; 中文字体由 `forge_onImGuiInit` 装(`common/forge/menu_font.rs`)。
#![no_std]

extern crate alloc;

#[path = "../../../../common/forge/autosave.rs"]
mod autosave;
mod code;
#[path = "../../../../common/forge/config.rs"]
mod config;
#[path = "../../../../common/forge/menu_font.rs"]
mod font;
mod game;
#[allow(dead_code)]
#[path = "../../../../common/forge/mem.rs"]
mod mem;
#[path = "../../../../common/forge/plugin_init.rs"]
mod plugin_init;
mod reset;
#[path = "../../../../common/forge/slider.rs"]
mod slider;
mod text;

use alloc::string::String;
use core::ffi::{CStr, c_void};
use core::sync::atomic::{AtomicBool, AtomicU8, AtomicU16, AtomicU32, Ordering::Relaxed};

use forge::imgui;
use forge::input::{Button, Input};
use forge::log::prelude::*;
use forge::sys::imgui::ImVec2;
use forge::sys::init::PluginInitParams;

const CONFIG_FILE: &str = "quest_reset.ini";
/// `language` 的默认值: 中文菜单(字体缺失时自动退回英文)。
const LANGUAGE_DEFAULT: usize = text::ZH;
/// 标准手柄按钮号上限(0..=15, 与 `moon-jump` 一致); -1 = 不用。
const BUTTON_MAX: i32 = 15;
const BUTTON_NONE: u32 = u32::MAX;
/// 默认重开组合键: `L + R + Right` (`6, 7, 14`)。
const DEFAULT_RESTART_KEYS: [u32; 3] = [6, 7, 14];
/// 默认回集会所组合键: `ZL + ZR + Right` (`8, 9, 14`)。
/// 与重开共用 →; 两个组合键在同一帧同时按齐时重开优先(见 `tick`)。
const DEFAULT_HUB_KEYS: [u32; 3] = [8, 9, 14];
/// 配置键与默认值; 保留既有键顺序, 新增键追加在末尾(旧版本配置文件照常读取, 缺的键按默认值)。
const DEFAULTS: [config::Entry; 12] = [
    ("enabled", 1),
    ("chords", 1),
    ("no_save", 0),
    ("diagnostic", 0),
    ("language", LANGUAGE_DEFAULT as i32),
    ("restart_key1", DEFAULT_RESTART_KEYS[0] as i32),
    ("restart_key2", DEFAULT_RESTART_KEYS[1] as i32),
    ("restart_key3", DEFAULT_RESTART_KEYS[2] as i32),
    ("hub_key1", DEFAULT_HUB_KEYS[0] as i32),
    ("hub_key2", DEFAULT_HUB_KEYS[1] as i32),
    ("hub_key3", DEFAULT_HUB_KEYS[2] as i32),
    ("allow_after_clear", 0),
];
/// 插件 romfs 里的中文菜单字体(`scripts/build_menu_font.py` 生成)。
const FONT_PATH: &CStr = c"app:/nativeNX/quest_reset/quest-reset-cjk.ttf";

const BUTTON_NAMES: [&str; 16] =
    ["A", "B", "X", "Y", "L-stick", "R-stick", "L", "R", "ZL", "ZR", "+", "-", "Left", "Up", "Right", "Down"];

const NONE: u8 = 0;
const RESTART: u8 = 1;
const HUB: u8 = 2;

static READY: AtomicBool = AtomicBool::new(false);
/// 总开关; 关闭时见文件头。
static ENABLED: AtomicBool = AtomicBool::new(true);
static CHORDS: AtomicBool = AtomicBool::new(true);
static ALLOW_AFTER_CLEAR: AtomicBool = AtomicBool::new(false);
static NO_SAVE: AtomicBool = AtomicBool::new(false);
static DIAG: AtomicBool = AtomicBool::new(false);
/// 菜单语言(`text::EN` / `text::ZH`)。
static LANGUAGE: AtomicU8 = AtomicU8::new(LANGUAGE_DEFAULT as u8);
/// 重开任务 / 回集会所的自定义触发键槽(`0..=15`, `BUTTON_NONE` = 不用)。
static RESTART_KEYS: [AtomicU32; 3] = [
    AtomicU32::new(DEFAULT_RESTART_KEYS[0]),
    AtomicU32::new(DEFAULT_RESTART_KEYS[1]),
    AtomicU32::new(DEFAULT_RESTART_KEYS[2]),
];
static HUB_KEYS: [AtomicU32; 3] = [
    AtomicU32::new(DEFAULT_HUB_KEYS[0]),
    AtomicU32::new(DEFAULT_HUB_KEYS[1]),
    AtomicU32::new(DEFAULT_HUB_KEYS[2]),
];
/// 菜单按钮的请求, 由下一帧的回调执行。
static COMMAND: AtomicU8 = AtomicU8::new(NONE);
/// 上一帧按住的键位掩码; 组合键只在"刚按齐"的那一帧触发。
static LAST_KEYS: AtomicU16 = AtomicU16::new(u16::MAX);
/// 上一帧生效的两个组合键掩码签名(`restart | (hub << 16)`); 改键当帧只同步按键状态不触发。
static LAST_CHORDS: AtomicU32 = AtomicU32::new(u32::MAX);

#[unsafe(no_mangle)]
pub unsafe extern "C" fn forge_onLoad(params: *mut PluginInitParams) {
    unsafe { plugin_init::on_load(params, "Quest Reset") };
}

/// Forge 加载器在 ImGui 初始化后回调这里(`forge_onImGuiInit`); 用来装中文菜单字体。
#[unsafe(no_mangle)]
pub extern "C" fn forge_onImGuiInit(ctx: *mut c_void, _alloc: *mut c_void, _free: *mut c_void) {
    font::init(ctx, FONT_PATH, "quest_reset");
}

#[unsafe(no_mangle)]
pub extern "C" fn forge_onInit() {
    if READY.load(Relaxed) {
        return;
    }
    let _ = forge::log::init();
    let base = forge::mem::text_addr();
    game::set_base(base);
    let (meal, commit) = code::install();
    let dlc = game::init_dlc_helpers();
    apply_config();
    AUTOSAVE.synced(settings_print());
    READY.store(true, Relaxed);
    info!(
        "[quest_reset] loaded at {:08x}, enabled {}; meal hooks {}, no-save {}, dlc {}",
        base,
        ENABLED.load(Relaxed),
        if meal { "ok" } else { "unavailable" },
        if commit { "ok" } else { "unavailable" },
        if dlc { "ok" } else { "unavailable" }
    );
    if !meal || !commit {
        warn!("[quest_reset] remove the old Quest reset / No save cheats and restart the game");
    }
}

/// 按钮号 -> 存储值; 越界一律当"不用"。
fn button_index(value: i32) -> u32 {
    if (0..=BUTTON_MAX).contains(&value) { value as u32 } else { BUTTON_NONE }
}

/// 配置里的按钮号 -> 存储值; `-1` 为不用, 其余越界记告警并按"不用"处理。
fn config_button(key: &str, value: i32) -> u32 {
    if value == -1 {
        return BUTTON_NONE;
    }
    if (0..=BUTTON_MAX).contains(&value) {
        return value as u32;
    }
    warn!("[quest_reset] {} = {} out of range (-1..={}); disabled", key, value, BUTTON_MAX);
    BUTTON_NONE
}

fn stored_button(value: u32) -> i32 {
    if value <= BUTTON_MAX as u32 { value as i32 } else { -1 }
}

fn button(index: u32) -> Option<Button> {
    Some(match index {
        0 => Button::A,
        1 => Button::B,
        2 => Button::X,
        3 => Button::Y,
        4 => Button::StickL,
        5 => Button::StickR,
        6 => Button::L,
        7 => Button::R,
        8 => Button::ZL,
        9 => Button::ZR,
        10 => Button::Plus,
        11 => Button::Minus,
        12 => Button::Left,
        13 => Button::Up,
        14 => Button::Right,
        15 => Button::Down,
        _ => return None,
    })
}

fn button_name(index: u32) -> &'static str {
    BUTTON_NAMES.get(index as usize).copied().unwrap_or("-")
}

fn chord_mask(slots: &[AtomicU32; 3]) -> u16 {
    let mut mask = 0u16;
    for slot in slots {
        let index = slot.load(Relaxed);
        if index <= BUTTON_MAX as u32 {
            mask |= 1u16 << index;
        }
    }
    mask
}

fn reset_default_chords() {
    for (slot, &default) in RESTART_KEYS.iter().zip(DEFAULT_RESTART_KEYS.iter()) {
        slot.store(default, Relaxed);
    }
    for (slot, &default) in HUB_KEYS.iter().zip(DEFAULT_HUB_KEYS.iter()) {
        slot.store(default, Relaxed);
    }
    LAST_KEYS.store(u16::MAX, Relaxed);
}

fn apply_config() {
    let entries = config::load(CONFIG_FILE, DEFAULTS);
    for (key, value) in entries {
        match key {
            "enabled" => ENABLED.store(value != 0, Relaxed),
            "chords" => CHORDS.store(value != 0, Relaxed),
            "no_save" => NO_SAVE.store(value != 0, Relaxed),
            "diagnostic" => DIAG.store(value != 0, Relaxed),
            "language" => {
                let language = match value {
                    0 => text::EN,
                    1 => text::ZH,
                    other => {
                        warn!(
                            "[quest_reset] language = {} unknown (0 = English, 1 = Chinese); using default",
                            other
                        );
                        LANGUAGE_DEFAULT
                    }
                };
                LANGUAGE.store(language as u8, Relaxed);
            }
            "restart_key1" => RESTART_KEYS[0].store(config_button(key, value), Relaxed),
            "restart_key2" => RESTART_KEYS[1].store(config_button(key, value), Relaxed),
            "restart_key3" => RESTART_KEYS[2].store(config_button(key, value), Relaxed),
            "hub_key1" => HUB_KEYS[0].store(config_button(key, value), Relaxed),
            "hub_key2" => HUB_KEYS[1].store(config_button(key, value), Relaxed),
            "hub_key3" => HUB_KEYS[2].store(config_button(key, value), Relaxed),
            "allow_after_clear" => ALLOW_AFTER_CLEAR.store(value != 0, Relaxed),
            _ => {}
        }
    }
    LAST_KEYS.store(u16::MAX, Relaxed);
    LAST_CHORDS.store(u32::MAX, Relaxed);
}

/// 设置改动后自动写盘(见 `common/forge/autosave.rs`)。
static AUTOSAVE: autosave::Autosave = autosave::Autosave::new();

/// 写进配置文件的那些值的指纹。
fn settings_print() -> u32 {
    autosave::fingerprint([
        ENABLED.load(Relaxed) as i32,
        CHORDS.load(Relaxed) as i32,
        NO_SAVE.load(Relaxed) as i32,
        DIAG.load(Relaxed) as i32,
        LANGUAGE.load(Relaxed) as i32,
        stored_button(RESTART_KEYS[0].load(Relaxed)),
        stored_button(RESTART_KEYS[1].load(Relaxed)),
        stored_button(RESTART_KEYS[2].load(Relaxed)),
        stored_button(HUB_KEYS[0].load(Relaxed)),
        stored_button(HUB_KEYS[1].load(Relaxed)),
        stored_button(HUB_KEYS[2].load(Relaxed)),
        ALLOW_AFTER_CLEAR.load(Relaxed) as i32,
    ])
}

fn save_config() -> bool {
    let entries = [
        ("enabled", ENABLED.load(Relaxed) as i32),
        ("chords", CHORDS.load(Relaxed) as i32),
        ("no_save", NO_SAVE.load(Relaxed) as i32),
        ("diagnostic", DIAG.load(Relaxed) as i32),
        ("language", LANGUAGE.load(Relaxed) as i32),
        ("restart_key1", stored_button(RESTART_KEYS[0].load(Relaxed))),
        ("restart_key2", stored_button(RESTART_KEYS[1].load(Relaxed))),
        ("restart_key3", stored_button(RESTART_KEYS[2].load(Relaxed))),
        ("hub_key1", stored_button(HUB_KEYS[0].load(Relaxed))),
        ("hub_key2", stored_button(HUB_KEYS[1].load(Relaxed))),
        ("hub_key3", stored_button(HUB_KEYS[2].load(Relaxed))),
        ("allow_after_clear", ALLOW_AFTER_CLEAR.load(Relaxed) as i32),
    ];
    let saved = config::save(CONFIG_FILE, &entries);
    info!("[quest_reset] save config: {}", if saved { "ok" } else { "failed" });
    saved
}

/// 只轮询当前配置到的按键掩码, 减少每帧 `is_button_down` 调用。
fn pad(active_mask: u16) -> u16 {
    let mut keys = 0u16;
    let mut index = 0u32;
    while index <= BUTTON_MAX as u32 {
        let bit = 1u16 << index;
        if active_mask & bit != 0
            && let Some(b) = button(index)
            && Input::is_button_down(b)
        {
            keys |= bit;
        }
        index += 1;
    }
    keys
}

fn fired(keys: u16, last: u16, chord: u16) -> bool {
    chord != 0 && keys & chord == chord && last & chord != chord
}

/// 每帧(游戏线程)。空闲时只读配置到的按键, 不读游戏内存; 设置改过且静置后写一次配置。
#[forge::imgui_free_render]
fn tick() {
    if !READY.load(Relaxed) {
        return;
    }
    AUTOSAVE.tick(settings_print(), save_config);
    let enabled = ENABLED.load(Relaxed);
    code::commit(enabled && NO_SAVE.load(Relaxed));
    // 在途的重开 / 上锁不受总开关影响, 必须走完。
    reset::tick(DIAG.load(Relaxed));

    let mut command = COMMAND.swap(NONE, Relaxed);
    if !enabled {
        command = NONE;
    }
    if enabled && CHORDS.load(Relaxed) {
        let restart_mask = chord_mask(&RESTART_KEYS);
        let hub_mask = chord_mask(&HUB_KEYS);
        let active_mask = restart_mask | hub_mask;
        let sig = (restart_mask as u32) | ((hub_mask as u32) << 16);
        let changed = LAST_CHORDS.swap(sig, Relaxed) != sig;
        if active_mask == 0 {
            LAST_KEYS.store(u16::MAX, Relaxed);
        } else {
            let keys = pad(active_mask);
            let last = if changed {
                LAST_KEYS.store(keys, Relaxed);
                u16::MAX
            } else {
                LAST_KEYS.swap(keys, Relaxed)
            };
            if fired(keys, last, restart_mask) {
                command = RESTART;
            } else if fired(keys, last, hub_mask) {
                command = HUB;
            }
        }
    } else {
        // 重新启用(组合键或总开关)时如果组合键正按着, 不立刻触发。
        LAST_KEYS.store(u16::MAX, Relaxed);
    }
    match command {
        RESTART => {
            reset::restart(ALLOW_AFTER_CLEAR.load(Relaxed));
        }
        HUB => {
            reset::hub(ALLOW_AFTER_CLEAR.load(Relaxed));
        }
        _ => {}
    }
}

fn append_chord(out: &mut String, slots: &[AtomicU32; 3], none: &str) {
    let mut seen = 0u16;
    let mut count = 0usize;
    for slot in slots {
        let index = slot.load(Relaxed);
        if index > BUTTON_MAX as u32 {
            continue;
        }
        let bit = 1u16 << index;
        if seen & bit != 0 {
            continue;
        }
        seen |= bit;
        if count > 0 {
            out.push_str(" + ");
        }
        out.push_str(button_name(index));
        count += 1;
    }
    if count == 0 {
        out.push_str(none);
    }
}

/// 单个按键槽选择: -1 = 不用, 0..=15 = Switch 标准按键; 同行显示当前按键名。
fn button_slot(label: &CStr, value: &AtomicU32) {
    let mut current = stored_button(value.load(Relaxed));
    if slider::int(label, &mut current, -1, BUTTON_MAX) {
        value.store(button_index(current), Relaxed);
        LAST_KEYS.store(u16::MAX, Relaxed);
    }
    let mut badge = String::from("[");
    badge.push_str(button_name(value.load(Relaxed)));
    badge.push(']');
    imgui::same_line(0.0, -1.0);
    imgui::text(&badge);
}

#[forge::imgui_render]
fn menu() {
    // 节标题保持 ASCII, 与 Forge 菜单里其他插件一致。
    if !imgui::tree_node(c"Quest Reset") {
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
    if !READY.load(Relaxed) {
        imgui::text(t.not_ready);
        return;
    }
    let size = ImVec2 { x: 0.0, y: 0.0 };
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
        imgui::text("Chinese font quest-reset-cjk.ttf missing; menu shown in English.");
    }
    if enabled {
        if imgui::button(t.restart, size) {
            COMMAND.store(RESTART, Relaxed);
        }
        if imgui::button(t.hub, size) {
            COMMAND.store(HUB, Relaxed);
        }
    } else {
        imgui::text(t.disabled);
    }

    let mut chords = CHORDS.load(Relaxed);
    if imgui::checkbox(t.chords, &mut chords) {
        CHORDS.store(chords, Relaxed);
    }
    let mut summary = String::from(t.restart_chord);
    append_chord(&mut summary, &RESTART_KEYS, t.none);
    imgui::text(&summary);
    summary.clear();
    summary.push_str(t.hub_chord);
    append_chord(&mut summary, &HUB_KEYS, t.none);
    imgui::text(&summary);

    if imgui::tree_node(t.custom_chords) {
        for (slot, label) in RESTART_KEYS.iter().zip(t.restart_key.iter()) {
            button_slot(label, slot);
        }
        for (slot, label) in HUB_KEYS.iter().zip(t.hub_key.iter()) {
            button_slot(label, slot);
        }
        if imgui::button(t.reset_chords, size) {
            reset_default_chords();
        }
        imgui::text(t.button_legend);
        imgui::text(t.slider_hint);
        imgui::tree_pop();
    }

    let mut allow_after_clear = ALLOW_AFTER_CLEAR.load(Relaxed);
    if imgui::checkbox(t.allow_after_clear, &mut allow_after_clear) {
        ALLOW_AFTER_CLEAR.store(allow_after_clear, Relaxed);
    }

    if code::commit_ready() {
        let mut no_save = NO_SAVE.load(Relaxed);
        if imgui::checkbox(t.no_save, &mut no_save) {
            NO_SAVE.store(no_save, Relaxed);
        }
    } else {
        imgui::text(t.no_save_unavailable);
    }
    if !code::meal_ready() {
        imgui::text(t.meal_unavailable);
    }

    let status = reset::status() as usize;
    imgui::text(t.status[if status < text::STATUSES { status } else { reset::IDLE as usize }]);
    if reset::held() {
        imgui::text(t.locked);
        if imgui::button(t.unlock, size) {
            reset::unlock();
        }
    }
    if reset::active() {
        imgui::text(t.in_flight[match reset::step() {
            1 => 0,
            2 => 1,
            13 => 2,
            _ => 3,
        }]);
    }
    imgui::text(t.offline);

    let mut diag = DIAG.load(Relaxed);
    if imgui::checkbox(t.diagnostic, &mut diag) {
        DIAG.store(diag, Relaxed);
    }
    imgui::text(t.autosave);
}
