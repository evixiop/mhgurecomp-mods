//! All Rotating Quests — MHGU 1.4.0 Forge 2.0.0 插件：常驻显示全部已解锁的随机/轮换古龙任务。
//!
//! 原理与逆向证据见 `../README.md` 与 `hooks.rs`。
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

mod hooks;
mod text;

use alloc::format;
use core::ffi::{CStr, c_void};
use core::sync::atomic::{AtomicU8, Ordering::Relaxed};

use forge::imgui;
use forge::log::prelude::*;
use forge::sys::imgui::ImVec2;
use forge::sys::init::PluginInitParams;

const SECTION_TITLE: &CStr = c"All Rotating Quests";
const FONT_PATH: &CStr = c"app:/nativeNX/all_rotating_quests/all-rotating-quests-cjk.ttf";
const CONFIG_FILE: &str = "all_rotating_quests.ini";
const LANGUAGE_DEFAULT: usize = text::ZH;

static LANGUAGE: AtomicU8 = AtomicU8::new(LANGUAGE_DEFAULT as u8);
/// 手动点击“立即保存”后的提示状态：0 无，1 成功，2 失败。
static SAVE_FEEDBACK: AtomicU8 = AtomicU8::new(0);
static AUTOSAVE: autosave::Autosave = autosave::Autosave::new();

fn settings_print() -> u32 {
    autosave::fingerprint([
        hooks::ENABLED.load(Relaxed) as i32,
        LANGUAGE.load(Relaxed) as i32,
    ])
}

fn load_config() {
    let entries = config::load(
        CONFIG_FILE,
        [
            ("enabled", 1),
            ("language", LANGUAGE_DEFAULT as i32),
        ],
    );
    hooks::ENABLED.store(entries[0].1 != 0, Relaxed);
    let lang = match entries[1].1 {
        0 => text::EN,
        1 => text::ZH,
        other => {
            warn!(
                "[all_rotating_quests] unknown language = {} (0=English, 1=Chinese); using default",
                other
            );
            LANGUAGE_DEFAULT
        }
    };
    LANGUAGE.store(lang as u8, Relaxed);
}

fn save_config() -> bool {
    config::save(
        CONFIG_FILE,
        &[
            ("enabled", hooks::ENABLED.load(Relaxed) as i32),
            ("language", LANGUAGE.load(Relaxed) as i32),
        ],
    )
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn forge_onLoad(params: *mut PluginInitParams) {
    unsafe { plugin_init::on_load(params, "All Rotating Quests") };
}

#[unsafe(no_mangle)]
pub extern "C" fn forge_onImGuiInit(ctx: *mut c_void, _alloc: *mut c_void, _free: *mut c_void) {
    font::init(ctx, FONT_PATH, "all_rotating_quests");
}

#[unsafe(no_mangle)]
pub extern "C" fn forge_onInit() {
    let _ = forge::log::init();
    load_config();
    let base = forge::mem::text_addr();
    if hooks::install(base) {
        AUTOSAVE.synced(settings_print());
    }
}

#[forge::imgui_free_render]
fn tick() {
    AUTOSAVE.tick(settings_print(), save_config);
}

#[forge::imgui_render]
fn menu() {
    if !imgui::tree_node(SECTION_TITLE) {
        return;
    }
    let want_zh = LANGUAGE.load(Relaxed) as usize == text::ZH;
    let pushed = want_zh && font::push();
    let lang = if pushed { text::ZH } else { text::EN };
    let t = &text::TEXTS[lang];

    if !hooks::is_installed() {
        imgui::text(t.status_fail);
    } else {
        imgui::text(t.status_ok);
    }

    let mut enabled = hooks::ENABLED.load(Relaxed);
    if imgui::checkbox(t.enabled, &mut enabled) {
        hooks::ENABLED.store(enabled, Relaxed);
        SAVE_FEEDBACK.store(0, Relaxed);
    }

    let mut zh = want_zh;
    if imgui::checkbox(t.chinese, &mut zh) {
        LANGUAGE.store(if zh { text::ZH } else { text::EN } as u8, Relaxed);
        SAVE_FEEDBACK.store(0, Relaxed);
    }
    if want_zh && font::missing() {
        imgui::text(t.font_missing);
    }

    if let Some((vanilla, active, boosted)) = hooks::snapshot() {
        let line = format!("{}{}/{}{}{}", t.diag_prefix, vanilla, active, t.diag_mid, boosted);
        imgui::text(&line);
    } else {
        imgui::text(t.diag_waiting);
    }

    imgui::text(t.note_scope);
    imgui::text(t.note_safe);

    if imgui::button(t.save_now, ImVec2 { x: 0.0, y: 0.0 }) {
        let ok = save_config();
        if ok {
            AUTOSAVE.synced(settings_print());
        }
        SAVE_FEEDBACK.store(if ok { 1 } else { 2 }, Relaxed);
    }
    match SAVE_FEEDBACK.load(Relaxed) {
        1 => imgui::text(t.saved_ok),
        2 => imgui::text(t.saved_fail),
        _ => {}
    }

    font::pop(pushed);
    imgui::tree_pop();
}
