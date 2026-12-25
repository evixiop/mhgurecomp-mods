//! 常接任务页（Favorite Quests）— MHGU 1.4.0 Forge 2.0.0 插件。
//!
//! 参考 MHGURecomp 的「集会所可以接村任务」（`runtime/hle/villagehub.c`），在集会所与 G 级
//! 集会酒场任务柜台的「集会所任务」前一页增加独立的「常接任务」列表页：
//!
//! * 默认打开集会所任务页，按 `L` 切到前一页「常接任务」（与 MHGURecomp 按 `R` 切村任务对称且零冲突）；
//! * 在任意任务列表（含二名、活动 DLC、村任务）按 `Y` 一键登记 / 取消登记；
//! * 后台静默统计每个任务的接取次数，可在 Forge 菜单切换「按接取次数排序」或从「高频接取记录」一键登记；
//! * 支持全范围任务（集会所下/上/G级、猎喵、二名特殊许可、活动 DLC、村任务；自动排除斗技大会）；
//! * 配置与列表自动节流保存至 `savedata:/favorite_quests.ini`。
#![no_std]

extern crate alloc;

#[allow(dead_code)]
#[path = "../../../../common/forge/autosave.rs"]
mod autosave;
mod config;
#[path = "../../../../common/forge/menu_font.rs"]
mod font;
mod game;
mod hooks;
mod ingame_text;
#[allow(dead_code)]
#[path = "../../../../common/forge/mem.rs"]
mod mem;
#[path = "../../../../common/forge/plugin_init.rs"]
mod plugin_init;
mod store;
mod text;

use alloc::ffi::CString;
use alloc::format;
use core::ffi::{CStr, c_void};
use core::sync::atomic::{AtomicBool, Ordering::Relaxed};

use forge::imgui;
use forge::log::prelude::*;
use forge::sys::imgui::{
    ImGuiCol, ImGuiTreeNodeFlags, ImVec2, igAlignTextToFramePadding, igPopStyleColor,
    igPushStyleColor_U32, igSeparator, igSpacing,
};
use forge::sys::init::PluginInitParams;

use crate::autosave::Autosave;
use crate::store::{
    ALLOW_VILLAGE, CMD_ADD_QUEST, CMD_CLEAR_FAVS, CMD_CLEAR_HISTORY, CMD_MOVE_DOWN, CMD_MOVE_TOP,
    CMD_MOVE_UP, CMD_REMOVE_QUEST, DEFAULT_OPEN_FAV, ENABLED, HIDE_LOCKED, LANG_EN, LANG_ZH,
    LANGUAGE, MAX_FAVORITES, SORT_BY_COUNT, SORT_MANUAL, SORT_MODE,
};

const FONT_PATH: &CStr = c"app:/nativeNX/favorite_quests/favorite-quests-cjk.ttf";

const PANEL_FLAGS: ImGuiTreeNodeFlags =
    ImGuiTreeNodeFlags(ImGuiTreeNodeFlags::Framed.0 | ImGuiTreeNodeFlags::SpanAvailWidth.0);
const PANEL_OPEN_FLAGS: ImGuiTreeNodeFlags = ImGuiTreeNodeFlags(
    ImGuiTreeNodeFlags::Framed.0
        | ImGuiTreeNodeFlags::SpanAvailWidth.0
        | ImGuiTreeNodeFlags::DefaultOpen.0,
);

/// ImGui ABGR8888 颜色（与 `custom-damage-text` 一致）。
const fn abgr(r: u8, g: u8, b: u8, a: u8) -> u32 {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16) | ((a as u32) << 24)
}

const COL_MUTED: u32 = abgr(168, 178, 194, 255);
const COL_WARN: u32 = abgr(240, 196, 84, 255);
const COL_DANGER: u32 = abgr(184, 56, 48, 255);
const COL_DANGER_HOVER: u32 = abgr(212, 72, 64, 255);
const COL_DANGER_ACTIVE: u32 = abgr(156, 42, 36, 255);

static READY: AtomicBool = AtomicBool::new(false);
static AUTOSAVE: Autosave = Autosave::new();
static CONFIRM_CLEAR_FAVS: AtomicBool = AtomicBool::new(false);
static CONFIRM_CLEAR_HIST: AtomicBool = AtomicBool::new(false);

#[unsafe(no_mangle)]
pub unsafe extern "C" fn forge_onLoad(params: *mut PluginInitParams) {
    unsafe { plugin_init::on_load(params, "Favorite Quests") };
}

#[unsafe(no_mangle)]
pub extern "C" fn forge_onImGuiInit(ctx: *mut c_void, _alloc: *mut c_void, _free: *mut c_void) {
    font::init(ctx, FONT_PATH, "favorite_quests");
}

#[unsafe(no_mangle)]
pub extern "C" fn forge_onInit() {
    if READY.load(Relaxed) {
        return;
    }
    let _ = forge::log::init();
    let base = forge::mem::text_addr();
    game::set_base(base);
    config::load();
    let ok = hooks::install();
    let fp = store::with_store(|s| s.fingerprint());
    AUTOSAVE.synced(fp);
    READY.store(true, Relaxed);
    info!(
        "[favorite_quests] loaded at {:08x}, enabled={}, favs={}, hooks={}",
        base,
        ENABLED.load(Relaxed),
        store::with_store(|s| s.fav_len),
        if ok { "ok" } else { "partial/failed" }
    );
}

#[unsafe(no_mangle)]
pub extern "C" fn forge_onImGuiFreeRender() {
    if !READY.load(Relaxed) {
        return;
    }
    if store::process_pending_cmd() {
        hooks::request_refresh();
    }
    hooks::tick_frame();
    let fp = store::with_store(|s| s.fingerprint());
    AUTOSAVE.tick(fp, config::save);
}

#[unsafe(no_mangle)]
pub extern "C" fn forge_onImGuiRender() {
    if !READY.load(Relaxed) {
        return;
    }
    // 节标题保持 ASCII，与 Forge 菜单里其他插件一致。
    if !imgui::tree_node(c"Favorite Quests") {
        CONFIRM_CLEAR_FAVS.store(false, Relaxed);
        CONFIRM_CLEAR_HIST.store(false, Relaxed);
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

fn button_dyn(label: &str) -> bool {
    let Ok(cstr) = CString::new(label) else { return false };
    imgui::button(&cstr, ImVec2 { x: 0.0, y: 0.0 })
}

fn colored_text(color: u32, s: &str) {
    unsafe { igPushStyleColor_U32(ImGuiCol::Text, color) };
    imgui::text(s);
    unsafe { igPopStyleColor(1) };
}

fn danger_button(label: &CStr) -> bool {
    unsafe {
        igPushStyleColor_U32(ImGuiCol::Button, COL_DANGER);
        igPushStyleColor_U32(ImGuiCol::ButtonHovered, COL_DANGER_HOVER);
        igPushStyleColor_U32(ImGuiCol::ButtonActive, COL_DANGER_ACTIVE);
    }
    let clicked = imgui::button(label, ImVec2 { x: 0.0, y: 0.0 });
    unsafe { igPopStyleColor(3) };
    clicked
}

fn panel(title: &CStr, default_open: bool) -> bool {
    imgui::tree_node_ex(title, if default_open { PANEL_OPEN_FLAGS } else { PANEL_FLAGS })
}

fn end_panel() {
    unsafe { igSpacing() };
    imgui::tree_pop();
}

fn render_menu_body(t: &text::Text, want_zh: bool, zh: bool) {
    // ---------------------------------------------------------------------
    // 1. 顶部快捷栏：总开关 / 语言切换 / 仅在异常时显示的告警
    // ---------------------------------------------------------------------
    if !hooks::hooks_ok() {
        colored_text(COL_WARN, t.hook_warn);
    }

    let mut en = ENABLED.load(Relaxed);
    if imgui::checkbox(t.enabled, &mut en) {
        ENABLED.store(en, Relaxed);
    }
    imgui::same_line(0.0, 12.0);
    let mut is_zh = want_zh;
    if imgui::checkbox(t.chinese, &mut is_zh) {
        LANGUAGE.store(if is_zh { LANG_ZH } else { LANG_EN }, Relaxed);
    }
    if want_zh && font::missing() {
        colored_text(COL_WARN, t.font_missing);
    }

    // ---------------------------------------------------------------------
    // 2. 可折叠分类面板（带框全宽 tree_node_ex，稳定 ### ID）
    // ---------------------------------------------------------------------
    if panel(t.sec_settings, true) {
        let mut def_open = DEFAULT_OPEN_FAV.load(Relaxed);
        if imgui::checkbox(t.default_open, &mut def_open) {
            DEFAULT_OPEN_FAV.store(def_open, Relaxed);
        }

        let mut sort_cnt = SORT_MODE.load(Relaxed) == SORT_BY_COUNT;
        if imgui::checkbox(t.sort_by_count, &mut sort_cnt) {
            SORT_MODE.store(if sort_cnt { SORT_BY_COUNT } else { SORT_MANUAL }, Relaxed);
            hooks::request_refresh();
        }

        let mut allow_vil = ALLOW_VILLAGE.load(Relaxed);
        if imgui::checkbox(t.allow_village, &mut allow_vil) {
            ALLOW_VILLAGE.store(allow_vil, Relaxed);
            hooks::request_refresh();
        }

        let mut hide_lock = HIDE_LOCKED.load(Relaxed);
        if imgui::checkbox(t.hide_locked, &mut hide_lock) {
            HIDE_LOCKED.store(hide_lock, Relaxed);
            hooks::request_refresh();
        }

        colored_text(COL_MUTED, t.hint_controls);
        colored_text(COL_MUTED, t.hint_reorder);
        end_panel();
    }

    // 已登记的常接任务列表（默认折叠）
    let fav_count = store::with_store(|s| s.fav_len);
    let fav_node = format!("{} ({}/{})###fq_sec_favs", t.fav_header, fav_count, MAX_FAVORITES);
    if let Ok(cnode) = CString::new(fav_node) {
        if panel(&cnode, false) {
            if fav_count == 0 {
                CONFIRM_CLEAR_FAVS.store(false, Relaxed);
                colored_text(COL_MUTED, t.fav_empty);
            } else {
                let is_manual = SORT_MODE.load(Relaxed) == SORT_MANUAL;
                // 收集当前快照避免遍历中受影响
                let mut rows = [(0u32, 0u32); MAX_FAVORITES];
                store::with_store(|s| {
                    let mut i = 0;
                    while i < fav_count {
                        let q = s.favs[i].quest_id;
                        rows[i] = (q, s.accept_count(q));
                        i += 1;
                    }
                });

                let mut i = 0;
                while i < fav_count {
                    let (q, cnt) = rows[i];
                    let tag = game::kind_tag(q, zh);
                    let line = store::with_store(|s| {
                        let name = s.cached_title(q);
                        if name.is_empty() {
                            format!("{:2}. [{}] #{:07} ({}x)", i + 1, tag, q, cnt)
                        } else {
                            format!("{:2}. [{}] {} (#{:07}, {}x)", i + 1, tag, name, q, cnt)
                        }
                    });
                    if is_manual {
                        if i > 0 && button_dyn(&format!("{}##fq_top_{}", t.btn_top, q)) {
                            store::post_cmd(CMD_MOVE_TOP, q);
                        }
                        if i > 0 {
                            imgui::same_line(0.0, 4.0);
                            if button_dyn(&format!("{}##fq_up_{}", t.btn_up, q)) {
                                store::post_cmd(CMD_MOVE_UP, q);
                            }
                        }
                        if i + 1 < fav_count {
                            if i > 0 {
                                imgui::same_line(0.0, 4.0);
                            }
                            if button_dyn(&format!("{}##fq_dn_{}", t.btn_down, q)) {
                                store::post_cmd(CMD_MOVE_DOWN, q);
                            }
                        }
                        if fav_count > 1 {
                            imgui::same_line(0.0, 4.0);
                        }
                    }
                    if button_dyn(&format!("{}##fq_rm_{}", t.btn_del, q)) {
                        store::post_cmd(CMD_REMOVE_QUEST, q);
                    }
                    imgui::same_line(0.0, 8.0);
                    imgui::text(&line);
                    i += 1;
                }

                unsafe { igSpacing() };
                if CONFIRM_CLEAR_FAVS.load(Relaxed) {
                    if danger_button(t.btn_confirm_clear_favs) {
                        store::post_cmd(CMD_CLEAR_FAVS, 0);
                        CONFIRM_CLEAR_FAVS.store(false, Relaxed);
                    }
                    imgui::same_line(0.0, 8.0);
                    if imgui::button(t.btn_cancel, ImVec2 { x: 0.0, y: 0.0 }) {
                        CONFIRM_CLEAR_FAVS.store(false, Relaxed);
                    }
                } else if imgui::button(t.btn_clear_favs, ImVec2 { x: 0.0, y: 0.0 }) {
                    CONFIRM_CLEAR_FAVS.store(true, Relaxed);
                }
            }
            end_panel();
        } else {
            CONFIRM_CLEAR_FAVS.store(false, Relaxed);
        }
    }

    // 高频接取记录（默认折叠，支持一键登记）
    let (top_hist, hist_len) = store::with_store(|s| s.collect_top_history());
    let hist_node = format!("{} ({})###fq_sec_hist", t.hist_header, hist_len);
    if let Ok(cnode) = CString::new(hist_node) {
        if panel(&cnode, false) {
            if hist_len == 0 {
                CONFIRM_CLEAR_HIST.store(false, Relaxed);
                colored_text(COL_MUTED, t.hist_empty);
            } else {
                let show_n = hist_len.min(30);
                let mut i = 0;
                while i < show_n {
                    let h = top_hist[i];
                    let is_fav = store::with_store(|s| s.is_favorite(h.quest_id));
                    if is_fav {
                        colored_text(COL_MUTED, t.tag_added);
                    } else if button_dyn(&format!("{}##fq_hadd_{}", t.btn_add_fav, h.quest_id)) {
                        store::post_cmd(CMD_ADD_QUEST, h.quest_id);
                    }
                    imgui::same_line(0.0, 8.0);
                    let tag = game::kind_tag(h.quest_id, zh);
                    let name = h.title.as_str();
                    let line = if name.is_empty() {
                        format!("[{}] #{:07} - {}x", tag, h.quest_id, h.count)
                    } else {
                        format!("[{}] {} (#{:07}) - {}x", tag, name, h.quest_id, h.count)
                    };
                    imgui::text(&line);
                    i += 1;
                }

                unsafe { igSpacing() };
                if CONFIRM_CLEAR_HIST.load(Relaxed) {
                    if danger_button(t.btn_confirm_clear_hist) {
                        store::post_cmd(CMD_CLEAR_HISTORY, 0);
                        CONFIRM_CLEAR_HIST.store(false, Relaxed);
                    }
                    imgui::same_line(0.0, 8.0);
                    if imgui::button(t.btn_cancel, ImVec2 { x: 0.0, y: 0.0 }) {
                        CONFIRM_CLEAR_HIST.store(false, Relaxed);
                    }
                } else if imgui::button(t.btn_clear_hist, ImVec2 { x: 0.0, y: 0.0 }) {
                    CONFIRM_CLEAR_HIST.store(true, Relaxed);
                }
            }
            end_panel();
        } else {
            CONFIRM_CLEAR_HIST.store(false, Relaxed);
        }
    }

    // ---------------------------------------------------------------------
    // 3. 底部维护栏：分隔线 + 立即保存 + 垂直居中自动保存状态
    // ---------------------------------------------------------------------
    unsafe { igSeparator() };
    if imgui::button(t.save_now, ImVec2 { x: 0.0, y: 0.0 }) {
        if config::save() {
            AUTOSAVE.synced(store::with_store(|s| s.fingerprint()));
        }
    }
    imgui::same_line(0.0, 8.0);
    unsafe { igAlignTextToFramePadding() };
    colored_text(COL_MUTED, t.autosave);
}
