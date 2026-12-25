#![no_std]

extern crate alloc;

#[path = "../../../../common/forge/autosave.rs"]
mod autosave;
#[path = "../../../../common/forge/config.rs"]
mod config;
#[path = "../../../../common/forge/menu_font.rs"]
mod font;
mod hooks;
mod mem;
#[path = "../../../../common/forge/plugin_init.rs"]
mod plugin_init;
mod state;
mod text;

use core::ffi::{CStr, c_void};
use core::sync::atomic::{AtomicU8, Ordering::Relaxed};

use forge::imgui;
use forge::input::{Button, Input};
use forge::log::prelude::*;
use forge::sys::init::PluginInitParams;

/// `savedata:/monster_freeze.ini` 的 `[general]`: 菜单里的 Enable 开关与菜单语言。
const CONFIG: &str = "monster_freeze.ini";
/// `language` 的默认值: 中文菜单(字体缺失时自动退回英文)。
const LANGUAGE_DEFAULT: usize = text::ZH;
/// 插件 romfs 里的中文菜单字体(`scripts/build_menu_font.py` 生成)。
const FONT_PATH: &CStr = c"app:/nativeNX/monster_freeze/monster-freeze-cjk.ttf";

/// 菜单语言(`text::EN` / `text::ZH`)。
static LANGUAGE: AtomicU8 = AtomicU8::new(LANGUAGE_DEFAULT as u8);

/// 启动时读取设置; 没有文件时写入默认值。只在 `forge_onInit` 调用, 不在 hook 里。
/// `language`、`diagnostic` 依次追加在 `enabled` 之后: 旧版本的配置文件照常读取, 缺的键按默认值。
fn load_config() {
    let [(_, enabled), (_, language), (_, diagnostic)] =
        config::load(CONFIG, [("enabled", 1), ("language", LANGUAGE_DEFAULT as i32), ("diagnostic", 0)]);
    state::ENABLED.store(enabled != 0, Relaxed);
    state::DIAGNOSTIC.store(diagnostic != 0, Relaxed);
    let language = match language {
        0 => text::EN,
        1 => text::ZH,
        other => {
            warn!("[monster_freeze] language = {} unknown (0 = English, 1 = Chinese); using default", other);
            LANGUAGE_DEFAULT
        }
    };
    LANGUAGE.store(language as u8, Relaxed);
}

/// 设置改动后自动写盘(见 `common/forge/autosave.rs`)。
static AUTOSAVE: autosave::Autosave = autosave::Autosave::new();

/// 写进配置文件的那些值的指纹。
fn settings_print() -> u32 {
    autosave::fingerprint([
        state::ENABLED.load(Relaxed) as i32,
        LANGUAGE.load(Relaxed) as i32,
        state::DIAGNOSTIC.load(Relaxed) as i32,
    ])
}

/// 每帧回调(绘制线程)在设置改过且静置后调用, 写回当前设置。
fn save_config() -> bool {
    config::save(CONFIG, &[
        ("enabled", state::ENABLED.load(Relaxed) as i32),
        ("language", LANGUAGE.load(Relaxed) as i32),
        ("diagnostic", state::DIAGNOSTIC.load(Relaxed) as i32),
    ])
}

/// Forge 加载器在 ImGui 初始化后回调这里(`forge_onImGuiInit`); 用来装中文菜单字体。
#[unsafe(no_mangle)]
pub extern "C" fn forge_onImGuiInit(ctx: *mut c_void, _alloc: *mut c_void, _free: *mut c_void) {
    font::init(ctx, FONT_PATH, "monster_freeze");
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn forge_onLoad(params: *mut PluginInitParams) {
    unsafe { plugin_init::on_load(params, "Monster Freeze") };
}

#[unsafe(no_mangle)]
pub extern "C" fn forge_onInit() {
    if state::MF_READY.load(Relaxed) {
        return;
    }
    let _ = forge::log::init();
    let base = forge::mem::text_addr();
    if hooks::install(base) {
        load_config();
        AUTOSAVE.synced(settings_print());
        info!(
            "[monster_freeze] loaded, enabled {}; L+R+Up freeze / L+R+Down restore",
            state::ENABLED.load(Relaxed)
        );
    } else {
        error!(
            "[monster_freeze] unsupported instructions or hook creation failure; disabled"
        );
    }
}

#[forge::imgui_free_render]
fn tick() {
    if !state::MF_READY.load(Relaxed) {
        return;
    }
    AUTOSAVE.tick(settings_print(), save_config);
    let mut keys = 0;
    for (button, bit) in [
        (Button::L, 0x40),
        (Button::R, 0x80),
        (Button::Up, state::UP),
        (Button::Down, state::DOWN),
    ] {
        if Input::is_button_down(button) {
            keys |= bit;
        }
    }
    state::mf_tick(keys);
    log_events();
}

/// 一个 `f32` 位模式: 有限且绝对值 < 1e6 时显示两位小数, 否则(多半不是坐标)显示 `#` 加十六进制。
struct F(u32);

impl core::fmt::Display for F {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let value = f32::from_bits(self.0);
        if value.is_finite() && value > -1.0e6 && value < 1.0e6 {
            write!(f, "{:.2}", value)
        } else {
            write!(f, "#{:08X}", self.0)
        }
    }
}

/// 锁定的 XYZ; 还没被原生 pin 采样时显示 `-`。
struct Xyz<'a>(&'a state::Event);

impl core::fmt::Display for Xyz<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let event = self.0;
        if event.flags & state::HAS_XYZ != 0 {
            write!(f, "{},{},{}", F(event.x), F(event.y), F(event.z))
        } else {
            f.write_str("-")
        }
    }
}

/// 冻结 / 恢复各一行(hook 里只记数, 日志在这里写)。菜单 `诊断日志` 关着时 hook 不入队;
/// 刚关掉时队列里剩下的事件在这里丢弃, 不再输出。
fn log_events() {
    let diagnostic = state::DIAGNOSTIC.load(Relaxed);
    let dropped = state::drain(|event| {
        if !diagnostic {
            return;
        }
        let what = match event.kind {
            state::EVENT_FREEZE => "freeze",
            state::EVENT_RESTORE => "restore",
            state::EVENT_RELEASE => "release",
            _ => "lost",
        };
        info!("[monster_freeze] {} actor={:08x} xyz={}", what, event.actor, Xyz(event));
    });
    if diagnostic && dropped != 0 {
        warn!("[monster_freeze] {} freeze/restore events not logged (queue full)", dropped);
    }
}

#[forge::imgui_render]
fn menu() {
    // 节标题保持 ASCII, 与 Forge 菜单里其他插件一致。
    if !imgui::tree_node(c"Monster Freeze") {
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
    if !state::MF_READY.load(Relaxed) {
        imgui::text(t.not_installed);
        return;
    }
    let mut enabled = state::ENABLED.load(Relaxed);
    if imgui::checkbox(t.enabled, &mut enabled) {
        state::ENABLED.store(enabled, Relaxed);
        if !enabled {
            state::COMMAND.store(2, Relaxed);
        }
    }
    imgui::same_line(0.0, -1.0);
    let mut chinese = LANGUAGE.load(Relaxed) as usize == text::ZH;
    if imgui::checkbox(t.chinese, &mut chinese) {
        LANGUAGE.store(if chinese { text::ZH } else { text::EN } as u8, Relaxed);
    }
    imgui::same_line(0.0, -1.0);
    let mut diagnostic = state::DIAGNOSTIC.load(Relaxed);
    if imgui::checkbox(t.diagnostic, &mut diagnostic) {
        state::DIAGNOSTIC.store(diagnostic, Relaxed);
    }
    if chinese && font::missing() {
        imgui::text("Chinese font monster-freeze-cjk.ttf missing; menu shown in English.");
    }
    let size = forge::sys::imgui::ImVec2 { x: 0.0, y: 0.0 };
    if enabled && imgui::button(t.freeze, size) {
        state::COMMAND.store(1, Relaxed);
    }
    if imgui::button(t.restore, size) {
        state::COMMAND.store(2, Relaxed);
    }
    imgui::text(t.latched[(state::COUNT.load(Relaxed) as usize).min(2)]);
    // Why a freeze did or did not select anything.
    let scan = state::SCAN.load(Relaxed);
    if !state::MANAGER_FOUND.load(Relaxed) {
        imgui::text(t.no_manager);
    } else if scan == state::NO_SCAN {
        imgui::text(t.no_scan);
    } else {
        // Both counts are at most the ten manager slots.
        let line = alloc::format!("{}{}{}{}{}", t.scan[0], scan >> 8 & 0xFF, t.scan[1], scan & 0xFF, t.scan[2]);
        imgui::text(&line);
    }
    imgui::text(t.keys);
    imgui::text(t.caution);
}
