//! 配装器（Armor Set Builder）— MHGU 1.4.0 Forge 2.0.0 跨平台插件。
//!
//! * 内置全游戏合法护石规则（精确复刻 `main+0x14bba8` 与 `main+0x4d3080`），无需玩家持有护石；
//! * 默认解锁全部合法防具与装饰珠，默认按最高强化等级计算防御与技能；
//! * 武器与狩猎风格/狩技自动沿用当前玩家状态，按 8 大属性分类选择目标技能；
//! * 非阻塞分片求解并按 10 页 × 每页 8 套分页展示，选中后一键自动生成缺失满级防具/合法护石/装饰珠并登记至空位组合槽。
#![no_std]

extern crate alloc;

#[allow(dead_code)]
#[path = "../../../../common/forge/autosave.rs"]
mod autosave;
#[allow(dead_code)]
#[path = "../../../../common/forge/config.rs"]
mod config;
mod db;
#[path = "../../../../common/forge/menu_font.rs"]
mod font;
mod game;
#[allow(dead_code)]
#[path = "../../../../common/forge/mem.rs"]
mod mem;
#[path = "../../../../common/forge/plugin_init.rs"]
mod plugin_init;
mod solver;
mod text;
mod ui;

use alloc::boxed::Box;
use core::ffi::{CStr, c_void};
use core::ptr::null_mut;
use core::sync::atomic::{AtomicBool, Ordering::Relaxed};

use forge::graphics::Graphics;
use forge::imgui;
use forge::log::prelude::*;
use forge::sys::init::PluginInitParams;

use crate::autosave::{Autosave, fingerprint};
use crate::ui::UiState;

const SECTION_TITLE: &CStr = c"Armor Set Builder";
const FONT_PATH: &CStr = c"app:/nativeNX/armor_set_builder/armor-set-builder-cjk.ttf";
const CONFIG_FILE: &str = "armor_set_builder.ini";

static READY: AtomicBool = AtomicBool::new(false);
static ACTIVE_UI: AtomicBool = AtomicBool::new(false);
static PREV_MENU_VISIBLE: AtomicBool = AtomicBool::new(false);
static AUTOSAVE: Autosave = Autosave::new();

// 仅在 ImGui 渲染线程访问；`forge_onInit` 分配一次后常驻至进程退出。
static mut UI_STATE: *mut UiState = null_mut();

fn ui_state_mut() -> Option<&'static mut UiState> {
    let p = unsafe { UI_STATE };
    if p.is_null() {
        None
    } else {
        Some(unsafe { &mut *p })
    }
}

fn load_config(state: &mut UiState) {
    let entries = config::load(
        CONFIG_FILE,
        [
            ("language", 1),
            ("include_neset", 1),
            ("include_deviants", 1),
            ("avoid_negative", 0),
            ("sort_mode", 0),
            ("weapon_slots_mode", 0),
        ],
    );
    state.settings.language_zh = entries[0].1 != 0;
    state.settings.include_neset = entries[1].1 != 0;
    state.settings.include_deviants = entries[2].1 != 0;
    state.settings.avoid_negative = entries[3].1 != 0;
    state.settings.sort_mode = if entries[4].1 == 1 { 1 } else { 0 };
    state.settings.weapon_slots_mode = if (0..=4).contains(&entries[5].1) {
        entries[5].1 as u8
    } else {
        0
    };
}

fn settings_fingerprint(state: &UiState) -> u32 {
    fingerprint([
        state.settings.language_zh as i32,
        state.settings.include_neset as i32,
        state.settings.include_deviants as i32,
        state.settings.avoid_negative as i32,
        state.settings.sort_mode as i32,
        state.settings.weapon_slots_mode as i32,
    ])
}

fn save_config(state: &UiState) -> bool {
    if !game::savedata_service_idle() {
        return false;
    }
    config::save(
        CONFIG_FILE,
        &[
            ("language", state.settings.language_zh as i32),
            ("include_neset", state.settings.include_neset as i32),
            ("include_deviants", state.settings.include_deviants as i32),
            ("avoid_negative", state.settings.avoid_negative as i32),
            ("sort_mode", state.settings.sort_mode as i32),
            ("weapon_slots_mode", state.settings.weapon_slots_mode as i32),
        ],
    )
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn forge_onLoad(params: *mut PluginInitParams) {
    unsafe { plugin_init::on_load(params, "Armor Set Builder") };
}

#[unsafe(no_mangle)]
pub extern "C" fn forge_onImGuiInit(ctx: *mut c_void, _alloc: *mut c_void, _free: *mut c_void) {
    font::init(ctx, FONT_PATH, "armor_set_builder");
}

#[unsafe(no_mangle)]
pub extern "C" fn forge_onInit() {
    if READY.load(Relaxed) {
        return;
    }
    let _ = forge::log::init();
    let base = forge::mem::text_addr();
    let verified = game::init(base);

    let mut boxed = Box::new(UiState::new());
    load_config(&mut boxed);
    let fp = settings_fingerprint(&boxed);
    unsafe { UI_STATE = Box::into_raw(boxed) };
    AUTOSAVE.synced(fp);
    READY.store(true, Relaxed);

    info!(
        "[armor_set_builder] initialized at {:08x}, fns_verified={}",
        base, verified
    );
}

#[unsafe(no_mangle)]
pub extern "C" fn forge_onUpdate() {
    if !READY.load(Relaxed) {
        return;
    }
    game::tick_main_thread(ACTIVE_UI.load(Relaxed));
}

#[unsafe(no_mangle)]
pub extern "C" fn forge_onImGuiFreeRender() {
    if !READY.load(Relaxed) {
        return;
    }
    let menu_visible = Graphics::is_menu_visible();
    let Some(state) = ui_state_mut() else {
        return;
    };

    ACTIVE_UI.store(menu_visible || state.window_open, Relaxed);
    if menu_visible && !PREV_MENU_VISIBLE.swap(true, Relaxed) {
        game::request_immediate_sample();
    } else if !menu_visible {
        PREV_MENU_VISIBLE.store(false, Relaxed);
    }

    let want_zh = state.settings.language_zh;
    let zh = want_zh && font::ready();
    state.tick_render_thread(zh);

    if game::savedata_service_idle() {
        let fp = settings_fingerprint(state);
        AUTOSAVE.tick(fp, || save_config(state));
    }

    // 独立配装窗口仅在 Forge 菜单打开时可见，关闭 Forge 菜单即自动隐藏不遮挡战斗
    if menu_visible && state.window_open {
        let pushed = want_zh && font::push();
        let eff_zh = pushed;
        let t = text::table(if eff_zh { text::ZH } else { text::EN });
        ui::render_builder_window(state, t, eff_zh);
        font::pop(pushed);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn forge_onImGuiRender() {
    if !READY.load(Relaxed) {
        return;
    }
    if !imgui::tree_node(SECTION_TITLE) {
        return;
    }
    let Some(state) = ui_state_mut() else {
        imgui::tree_pop();
        return;
    };

    let want_zh = state.settings.language_zh;
    let pushed = want_zh && font::push();
    let eff_zh = pushed;
    let t = text::table(if eff_zh { text::ZH } else { text::EN });

    let mut force_save = false;
    ui::render_sidebar(state, t, eff_zh, font::missing(), || {
        force_save = true;
    });
    if force_save {
        let _ = save_config(state);
    }

    font::pop(pushed);
    imgui::tree_pop();
}
