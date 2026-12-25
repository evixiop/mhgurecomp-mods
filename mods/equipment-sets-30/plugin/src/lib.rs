//! 装备组合拓展到 30 页（Equipment Sets 30）— MHGU 1.4.0 Forge 2.0.0 插件。
//!
//! 将猎人「装备的个人组合」从原版 5 页（40 套）扩展至最高 **30 页（240 套）**：
//! * 原版页 1~5（编号 01~40）保持在原版 `system` 存档中，不改变原版存档格式；
//! * 扩展页 6~30（编号 41~240）按游戏存档槽 1/2/3 分别持久化至
//!   `savedata:/equipment_sets_30_slot{0|1|2}.bin`（含 CRC32 校验），随游戏存档事务级同步读写；
//! * 完整兼容装备箱自动整理、装备位置互换、出售/炼金/幻化校验、卸除装饰珠、组合重命名与跨页调序。
#![no_std]

extern crate alloc;

#[allow(dead_code)]
#[path = "../../../../common/forge/autosave.rs"]
mod autosave;
#[allow(dead_code)]
#[path = "../../../../common/forge/config.rs"]
mod config;
#[path = "../../../../common/forge/menu_font.rs"]
mod font;
mod game;
mod hooks;
#[allow(dead_code)]
#[path = "../../../../common/forge/mem.rs"]
mod mem;
#[path = "../../../../common/forge/plugin_init.rs"]
mod plugin_init;
#[path = "../../../../common/forge/slider.rs"]
mod slider;
mod store;
mod text;

use alloc::format;
use core::ffi::{CStr, c_void};
use core::sync::atomic::{AtomicBool, Ordering::Relaxed};

use forge::imgui;
use forge::log::prelude::*;
use forge::sys::imgui::ImVec2;
use forge::sys::init::PluginInitParams;

use crate::autosave::Autosave;
use crate::game::{EXT_SETS, MAX_PAGES, SETS_PER_PAGE, VANILLA_PAGES, VANILLA_SETS};
use crate::store::{
    ACTIVE_SLOT, DIRTY_UNSAVED, ENABLED, EXT_USED_COUNT, IO_ERROR, IO_FRESH, IO_LOADED,
    IO_LOADING, IO_SAVED, IO_SAVING, IO_STATUS, LANG_EN, LANG_ZH, LANGUAGE, TARGET_PAGES,
};

const SECTION_TITLE: &CStr = c"Equipment Sets 30";
const FONT_PATH: &CStr = c"app:/nativeNX/equipment_sets_30/equipment-sets-30-cjk.ttf";

static READY: AtomicBool = AtomicBool::new(false);
static AUTOSAVE: Autosave = Autosave::new();

#[unsafe(no_mangle)]
pub unsafe extern "C" fn forge_onLoad(params: *mut PluginInitParams) {
    unsafe { plugin_init::on_load(params, "Equipment Sets 30") };
}

#[unsafe(no_mangle)]
pub extern "C" fn forge_onImGuiInit(ctx: *mut c_void, _alloc: *mut c_void, _free: *mut c_void) {
    font::init(ctx, FONT_PATH, "equipment_sets_30");
}

#[unsafe(no_mangle)]
pub extern "C" fn forge_onInit() {
    if READY.load(Relaxed) {
        return;
    }
    let _ = forge::log::init();
    let base = forge::mem::text_addr();
    game::set_base(base);
    store::init_storage();
    store::load_config();
    let ok = hooks::install();
    AUTOSAVE.synced(store::config_fingerprint());
    READY.store(true, Relaxed);
    info!(
        "[equipment_sets_30] loaded at {:08x}, enabled={}, pages={}, hooks={}/{}",
        base,
        ENABLED.load(Relaxed),
        store::target_pages(),
        hooks::installed_count(),
        hooks::total_hooks()
    );
    if !ok {
        warn!("[equipment_sets_30] hook installation incomplete; expansion disabled");
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn forge_onImGuiFreeRender() {
    if !READY.load(Relaxed) {
        return;
    }
    store::tick_io();
    // 仅在游戏存储服务完全空闲时提交配置变更，避免与游戏写盘并发挂载 savedata。
    if game::savedata_service_idle() {
        AUTOSAVE.tick(store::config_fingerprint(), store::save_config);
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
    let want_zh = LANGUAGE.load(Relaxed) == LANG_ZH;
    let pushed = want_zh && font::push();
    let lang = if pushed { text::ZH } else { text::EN };
    let zh = lang == text::ZH;
    let t = text::table(lang);

    render_menu_body(t, want_zh, zh);

    font::pop(pushed);
    imgui::tree_pop();
}

fn render_menu_body(t: &text::Text, want_zh: bool, zh: bool) {
    if !hooks::hooks_ok() {
        imgui::text(t.hook_warn);
    }

    let mut enabled = ENABLED.load(Relaxed);
    if imgui::checkbox(t.enabled, &mut enabled) {
        ENABLED.store(enabled, Relaxed);
    }
    imgui::same_line(0.0, 12.0);
    let mut is_zh = want_zh;
    if imgui::checkbox(t.chinese, &mut is_zh) {
        LANGUAGE.store(if is_zh { LANG_ZH } else { LANG_EN }, Relaxed);
    }
    if want_zh && font::missing() {
        imgui::text(t.font_missing);
    }

    let mut pages = store::target_pages() as i32;
    if slider::int(
        t.pages_slider,
        &mut pages,
        VANILLA_PAGES as i32,
        MAX_PAGES as i32,
    ) {
        TARGET_PAGES.store(pages as u32, Relaxed);
    }
    let total_sets = (store::visible_pages() * SETS_PER_PAGE) as u32;
    let summary = if zh {
        format!(
            "当前生效：{} 页 / {} 套（原版 {} + 扩展 {}）",
            store::visible_pages(),
            total_sets,
            VANILLA_SETS,
            store::visible_ext_sets()
        )
    } else {
        format!(
            "Active: {} pages / {} sets (Vanilla {} + Extended {})",
            store::visible_pages(),
            total_sets,
            VANILLA_SETS,
            store::visible_ext_sets()
        )
    };
    imgui::text(&summary);
    imgui::text(t.pages_hint);

    let slot = ACTIVE_SLOT.load(Relaxed);
    let slot_line = if slot < 3 {
        format!("{}: #{}", t.slot_label, slot + 1)
    } else {
        format!("{}: {}", t.slot_label, t.slot_none)
    };
    imgui::text(&slot_line);

    let vanilla_used = game::count_vanilla_used();
    let ext_used = EXT_USED_COUNT.load(Relaxed) as usize;
    let used_line = format!(
        "{}: {} + {} / {}",
        t.sets_used_label,
        vanilla_used,
        ext_used,
        VANILLA_SETS + EXT_SETS
    );
    imgui::text(&used_line);

    let status_text = match IO_STATUS.load(Relaxed) {
        IO_LOADED => t.status_loaded,
        IO_SAVED => t.status_saved,
        IO_SAVING => t.status_saving,
        IO_LOADING => t.status_loading,
        IO_FRESH => t.status_fresh,
        IO_ERROR => t.status_error,
        _ => t.status_idle,
    };
    let status_line = format!("{}: {}", t.status_label, status_text);
    imgui::text(&status_line);

    if DIRTY_UNSAVED.load(Relaxed) {
        imgui::text(t.dirty_hint);
    }
    imgui::text(t.sync_note);

    if imgui::button(t.btn_save_cfg, ImVec2 { x: 0.0, y: 0.0 }) && game::savedata_service_idle() {
        if store::save_config() {
            AUTOSAVE.synced(store::config_fingerprint());
        }
    }
}
