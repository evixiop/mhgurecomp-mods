//! Forge 菜单中的 "Toadversary Training" 一节。
//!
//! 遵循仓库 AGENTS.md §3.15 紧凑三段式布局:
//! 1. 顶部快捷栏(伤害浮窗 / 中文菜单, 正常无告警时零占用)
//! 2. 全宽带框可折叠分类面板(`Framed | SpanAvailWidth`, 默认仅展开高频「训练行为」,
//!    「部位肉质」「狞猛部位」「部位位置」「伤害统计」均默认折叠, 首屏保持在 15 行以内)
//! 3. 底部维护栏(分隔线隔离「恢复默认」与内联二次确认, 同行垂直居中展示存档提示)

use core::ffi::CStr;
use core::fmt::Write;
use core::sync::atomic::{AtomicBool, AtomicU8, Ordering::Relaxed};

use forge::imgui;
use forge::sys::imgui::{
    ImGuiCol, ImGuiSliderFlags, ImGuiTreeNodeFlags, ImVec2, igAlignTextToFramePadding, igGetFontSize, igIndent,
    igPopStyleColor, igPushStyleColor_U32, igSeparator, igSetNextItemWidth, igSliderInt, igUnindent,
};

use crate::body;
use crate::font;
use crate::hitzone;
use crate::practice;
use crate::slider;
use crate::text::{self, Text};

/// 顶层节点标题: 纯 ASCII 英文, 与 `plugin_init::on_load` 完全一致。
pub const SECTION_TITLE: &CStr = c"Toadversary Training";

const WIDGET_WIDTH_EM: f32 = 12.0;
const INDENT_EM: f32 = 1.2;
/// 面板内缩进单选行标签对齐列宽(补偿 顶层节点 + 面板 + 子项缩进)。
const LABEL_COL_ZH_EM: f32 = 9.4;
const LABEL_COL_EN_EM: f32 = 12.2;
/// 面板顶层单选行标签对齐列宽(如「怒气状态」, 补偿 顶层节点 + 面板缩进)。
const RAGE_COL_ZH_EM: f32 = 8.4;
const RAGE_COL_EN_EM: f32 = 9.4;
/// 部位肉质/部位位置面板内缩进短标签(预设 / 部位, 含子项缩进)对齐列宽。
const HZ_COL_ZH_EM: f32 = 8.4;
const HZ_COL_EN_EM: f32 = 9.6;

const PANEL_FLAGS: ImGuiTreeNodeFlags =
    ImGuiTreeNodeFlags(ImGuiTreeNodeFlags::Framed.0 | ImGuiTreeNodeFlags::SpanAvailWidth.0);
const PANEL_OPEN_FLAGS: ImGuiTreeNodeFlags = ImGuiTreeNodeFlags(
    ImGuiTreeNodeFlags::Framed.0
        | ImGuiTreeNodeFlags::SpanAvailWidth.0
        | ImGuiTreeNodeFlags::DefaultOpen.0,
);

/// 语义着色(ABGR 格式, 克制使用)。
const COLOR_MUTED: u32 = 0xFF9E_9E9E;
const COLOR_ACTIVE: u32 = 0xFF78_DC78;
const COLOR_WARN: u32 = 0xFF5A_C8FF;
const COLOR_PRESET_BTN: u32 = 0xFFA8_6826;
const COLOR_PRESET_HOVER: u32 = 0xFFC4_7E34;
const COLOR_PRESET_ACTIVE: u32 = 0xFF8C_541C;
const COLOR_DANGER_BTN: u32 = 0xFF34_34B8;
const COLOR_DANGER_HOVER: u32 = 0xFF42_42D6;
const COLOR_DANGER_ACTIVE: u32 = 0xFF28_2899;

/// 「恢复默认」内联二次确认状态(只在 ImGui 线程访问)。
static CONFIRM_RESET: AtomicBool = AtomicBool::new(false);
/// 「部位肉质」面板当前选中的编辑部位(`0..5`, 默认 `0 = 头部`)。
static SELECTED_PART: AtomicU8 = AtomicU8::new(0);

struct LineBuf {
    bytes: [u8; 160],
    len: usize,
}

impl LineBuf {
    fn new() -> Self {
        Self { bytes: [0; 160], len: 0 }
    }

    fn as_str(&self) -> &str {
        core::str::from_utf8(self.bytes.get(..self.len).unwrap_or(&[])).unwrap_or("")
    }
}

impl Write for LineBuf {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        for ch in s.chars() {
            let mut tmp = [0u8; 4];
            let enc = ch.encode_utf8(&mut tmp).as_bytes();
            let Some(dst) = self.bytes.get_mut(self.len..self.len + enc.len()) else {
                break;
            };
            dst.copy_from_slice(enc);
            self.len += enc.len();
        }
        Ok(())
    }
}

pub fn draw(lang_setting: &AtomicU8) {
    if !imgui::tree_node(SECTION_TITLE) {
        CONFIRM_RESET.store(false, Relaxed);
        body::POS_PANEL_OPEN.store(false, Relaxed);
        return;
    }

    let want_zh = lang_setting.load(Relaxed) as usize == text::ZH;
    let pushed = want_zh && font::push();
    let lang = if pushed { text::ZH } else { text::EN };
    draw_body(lang, want_zh, lang_setting);
    font::pop(pushed);
    imgui::tree_pop();
}

fn draw_body(lang: usize, want_zh: bool, lang_setting: &AtomicU8) {
    let t = text::TEXTS[lang];
    if !practice::READY.load(Relaxed) {
        colored_text(COLOR_WARN, t.not_installed);
        return;
    }

    let em = font_em();

    // 1) 顶部快捷栏: 伤害浮窗 + 中文菜单
    let mut show_hud = practice::SHOW_HUD.load(Relaxed);
    if imgui::checkbox(t.show_hud, &mut show_hud) {
        practice::SHOW_HUD.store(show_hud, Relaxed);
    }
    imgui::same_line(0.0, -1.0);
    let mut chinese = want_zh;
    if imgui::checkbox(t.chinese, &mut chinese) {
        lang_setting.store(if chinese { text::ZH } else { text::EN } as u8, Relaxed);
    }
    if want_zh && font::missing() {
        colored_text(COLOR_WARN, t.font_missing);
    }

    // 2) 高频面板(默认展开): 训练行为
    if imgui::tree_node_ex(t.panel_behavior, PANEL_OPEN_FLAGS) {
        draw_behavior_panel(lang, t, em);
        imgui::tree_pop();
    }

    // 3) 部位肉质面板(默认折叠, 按需展开)
    if imgui::tree_node_ex(t.panel_hitzones, PANEL_FLAGS) {
        draw_hitzones_panel(lang, t, em);
        imgui::tree_pop();
    }

    // 4) 狞猛部位面板(默认折叠)
    if imgui::tree_node_ex(t.panel_hyper, PANEL_FLAGS) {
        draw_hyper_panel(t);
        imgui::tree_pop();
    }

    // 5) 部位位置面板(默认折叠; 展开时自动开启 3D 受击框实时预览)
    let pos_open = imgui::tree_node_ex(t.panel_pos, PANEL_FLAGS);
    body::POS_PANEL_OPEN.store(pos_open, Relaxed);
    if pos_open {
        draw_pos_panel(lang, t, em);
        imgui::tree_pop();
    }

    // 6) 伤害统计与浮窗面板(默认折叠)
    if imgui::tree_node_ex(t.panel_stats, PANEL_FLAGS) {
        draw_stats_panel(t, em, show_hud);
        imgui::tree_pop();
    }

    // 7) 底部维护栏: 分隔线隔离破坏性恢复默认 + 二次确认 + 垂直居中存档提示
    unsafe { igSeparator() };
    draw_footer(t, lang_setting);
}

fn draw_behavior_panel(lang: usize, t: &Text, em: f32) {
    let rage_col = (if lang == text::ZH { RAGE_COL_ZH_EM } else { RAGE_COL_EN_EM }) * em;

    // 1) 头部姿态(默认定格在 Motion 0x2F 最低点帧 49.0 完全静止不动, 模型与受击框 1:1 对齐)
    let head_down = practice::HEAD_DOWN_POSE.load(Relaxed);
    imgui::text(t.head_pose_label);
    imgui::same_line(rage_col, -1.0);
    if imgui::radio_button(t.head_pose_down, head_down) {
        practice::HEAD_DOWN_POSE.store(true, Relaxed);
    }
    imgui::same_line(0.0, -1.0);
    if imgui::radio_button(t.head_pose_up, !head_down) {
        practice::HEAD_DOWN_POSE.store(false, Relaxed);
    }

    if head_down {
        colored_text(COLOR_MUTED, t.head_pose_down_hint);
    } else {
        // 仅在「默认抬头（可动）」模式下展开自动攻击设置, 避免低头固定态出现无效控件
        let mut auto = practice::AUTO_ATTACKS.load(Relaxed);
        if imgui::checkbox(t.auto_attacks, &mut auto) {
            practice::AUTO_ATTACKS.store(auto, Relaxed);
        }

        if auto {
            unsafe { igIndent(INDENT_EM * em) };

            let col = (if lang == text::ZH { LABEL_COL_ZH_EM } else { LABEL_COL_EN_EM }) * em;
            imgui::text(t.attack_mode_label);
            imgui::same_line(col, -1.0);

            let mode = practice::ATTACK_MODE.load(Relaxed).min(practice::MODE_WATER);
            if imgui::radio_button(t.mode_both, mode == practice::MODE_BOTH) {
                practice::ATTACK_MODE.store(practice::MODE_BOTH, Relaxed);
            }
            imgui::same_line(0.0, -1.0);
            if imgui::radio_button(t.mode_stomp, mode == practice::MODE_STOMP) {
                practice::ATTACK_MODE.store(practice::MODE_STOMP, Relaxed);
            }
            imgui::same_line(0.0, -1.0);
            if imgui::radio_button(t.mode_water, mode == practice::MODE_WATER) {
                practice::ATTACK_MODE.store(practice::MODE_WATER, Relaxed);
            }

            let mut cd_ms = (practice::COOLDOWN_MS.load(Relaxed) as i32)
                .clamp(practice::COOLDOWN_MIN_MS, practice::COOLDOWN_MAX_MS);
            unsafe { igSetNextItemWidth(WIDGET_WIDTH_EM * em) };
            if unsafe {
                igSliderInt(
                    t.cooldown_label.as_ptr(),
                    &mut cd_ms,
                    practice::COOLDOWN_MIN_MS,
                    practice::COOLDOWN_MAX_MS,
                    t.cooldown_fmt.as_ptr(),
                    ImGuiSliderFlags::None,
                )
            } {
                let snapped = ((cd_ms + 50) / 100 * 100).clamp(practice::COOLDOWN_MIN_MS, practice::COOLDOWN_MAX_MS);
                practice::COOLDOWN_MS.store(snapped as u32, Relaxed);
            }

            unsafe { igUnindent(INDENT_EM * em) };
        }
    }

    // 2) 怒气状态(常驻可见: 低头固定打桩与自动攻击模式均可自由测试「挑战者」与怒气倍率)
    let enraged = practice::RAGE_ENRAGED.load(Relaxed);
    imgui::text(t.rage_label);
    imgui::same_line(rage_col, -1.0);
    if imgui::radio_button(t.rage_normal, !enraged) {
        practice::RAGE_ENRAGED.store(false, Relaxed);
    }
    imgui::same_line(0.0, -1.0);
    if imgui::radio_button(t.rage_enraged, enraged) {
        practice::RAGE_ENRAGED.store(true, Relaxed);
    }

    if practice::TRACKED_ENEMY.load(Relaxed) != 0 {
        colored_text(COLOR_ACTIVE, t.status_active);
    } else {
        colored_text(COLOR_MUTED, t.status_standby);
        colored_text(COLOR_MUTED, t.quest_hint);
    }
}

fn draw_hitzones_panel(lang: usize, t: &Text, em: f32) {
    let mut enabled = hitzone::CUSTOM_ENABLED.load(Relaxed);
    if imgui::checkbox(t.custom_hitzones, &mut enabled) {
        hitzone::CUSTOM_ENABLED.store(enabled, Relaxed);
    }

    if !enabled {
        colored_text(COLOR_MUTED, t.hz_default_hint);
        return;
    }

    unsafe { igIndent(INDENT_EM * em) };

    let col = (if lang == text::ZH { HZ_COL_ZH_EM } else { HZ_COL_EN_EM }) * em;
    let btn_size = ImVec2 { x: 0.0, y: 0.0 };

    // 1) 一键预设行(当前完全匹配的预设使用蓝底着重色)
    let matched_preset = hitzone::active_preset();
    unsafe { igAlignTextToFramePadding() };
    imgui::text(t.hz_preset_label);
    imgui::same_line(col, -1.0);
    for (idx, &label) in t.hz_presets.iter().enumerate() {
        if idx > 0 {
            imgui::same_line(0.0, -1.0);
        }
        let active = matched_preset == Some(idx);
        if active {
            unsafe {
                igPushStyleColor_U32(ImGuiCol::Button, COLOR_PRESET_BTN);
                igPushStyleColor_U32(ImGuiCol::ButtonHovered, COLOR_PRESET_HOVER);
                igPushStyleColor_U32(ImGuiCol::ButtonActive, COLOR_PRESET_ACTIVE);
            }
        }
        let clicked = imgui::button(label, btn_size);
        if active {
            unsafe { igPopStyleColor(3) };
        }
        if clicked {
            hitzone::apply_preset(idx);
        }
    }

    // 2) 部位选择行(5 个实战受击部位单选)
    let part = (SELECTED_PART.load(Relaxed) as usize).min(hitzone::PART_COUNT - 1);
    imgui::text(t.hz_part_label);
    imgui::same_line(col, -1.0);
    for (idx, &label) in t.hz_parts.iter().enumerate() {
        if idx > 0 {
            imgui::same_line(0.0, -1.0);
        }
        if imgui::radio_button(label, part == idx) {
            SELECTED_PART.store(idx as u8, Relaxed);
        }
    }

    // 3) 8 项肉质紧凑等宽滑块(斩/打/弹 + 火/水/雷/冰/龙, 十字键 ±1 微调)
    for (i, &hz_col) in hitzone::EDIT_COLS.iter().enumerate() {
        let mut val = hitzone::get(part, hz_col) as i32;
        unsafe { igSetNextItemWidth(WIDGET_WIDTH_EM * em) };
        if slider::int(t.hz_cols[i], &mut val, 0, hitzone::HZ_MAX) {
            hitzone::set(part, hz_col, val);
        }
    }

    // 4) 部位快捷操作(同步到全部部位 / 重置本部位)与单行提示
    if imgui::button(t.hz_copy_all, btn_size) {
        hitzone::copy_part_to_all(part);
    }
    imgui::same_line(0.0, -1.0);
    if imgui::button(t.hz_reset_part, btn_size) {
        hitzone::reset_part(part);
    }
    colored_text(COLOR_MUTED, t.hz_wex_hint);

    unsafe { igUnindent(INDENT_EM * em) };
}

fn draw_hyper_panel(t: &Text) {
    let btn_size = ImVec2 { x: 0.0, y: 0.0 };
    if imgui::button(t.hyper_all_on, btn_size) {
        body::set_all_hyper(true);
    }
    imgui::same_line(0.0, -1.0);
    if imgui::button(t.hyper_all_off, btn_size) {
        body::set_all_hyper(false);
    }

    for (idx, &label) in t.hyper_parts.iter().enumerate() {
        if idx > 0 {
            imgui::same_line(0.0, -1.0);
        }
        let mut on = body::is_hyper(idx);
        if imgui::checkbox(label, &mut on) {
            body::set_hyper(idx, on);
        }
    }
    colored_text(COLOR_MUTED, t.hyper_hint);
}

fn draw_pos_panel(lang: usize, t: &Text, em: f32) {
    let mut custom_pos = body::CUSTOM_POS_ENABLED.load(Relaxed);
    if imgui::checkbox(t.custom_pos, &mut custom_pos) {
        body::CUSTOM_POS_ENABLED.store(custom_pos, Relaxed);
    }
    imgui::same_line(0.0, -1.0);
    let mut show_boxes = body::SHOW_HURTBOXES.load(Relaxed);
    if imgui::checkbox(t.show_hurtboxes, &mut show_boxes) {
        body::SHOW_HURTBOXES.store(show_boxes, Relaxed);
    }

    if !custom_pos {
        colored_text(COLOR_MUTED, t.pos_default_hint);
        return;
    }

    unsafe { igIndent(INDENT_EM * em) };

    let col = (if lang == text::ZH { HZ_COL_ZH_EM } else { HZ_COL_EN_EM }) * em;
    let btn_size = ImVec2 { x: 0.0, y: 0.0 };

    // 1) 位置一键预设(原版归零 / 抬头低框, 激活项蓝底高亮)
    let matched = body::active_pos_preset();
    unsafe { igAlignTextToFramePadding() };
    imgui::text(t.pos_preset_label);
    imgui::same_line(col, -1.0);
    for (idx, &label) in t.pos_presets.iter().enumerate() {
        if idx > 0 {
            imgui::same_line(0.0, -1.0);
        }
        let active = matched == Some(idx);
        if active {
            unsafe {
                igPushStyleColor_U32(ImGuiCol::Button, COLOR_PRESET_BTN);
                igPushStyleColor_U32(ImGuiCol::ButtonHovered, COLOR_PRESET_HOVER);
                igPushStyleColor_U32(ImGuiCol::ButtonActive, COLOR_PRESET_ACTIVE);
            }
        }
        let clicked = imgui::button(label, btn_size);
        if active {
            unsafe { igPopStyleColor(3) };
        }
        if clicked {
            body::apply_pos_preset(idx);
        }
    }

    // 2) 部位选择行(与「部位肉质」共享当前选中部位, 使用独立控件 ID)
    let part = (SELECTED_PART.load(Relaxed) as usize).min(hitzone::PART_COUNT - 1);
    body::PREVIEW_PART.store(part as u8, Relaxed);
    imgui::text(t.pos_part_label);
    imgui::same_line(col, -1.0);
    for (idx, &label) in t.pos_parts.iter().enumerate() {
        if idx > 0 {
            imgui::same_line(0.0, -1.0);
        }
        if imgui::radio_button(label, part == idx) {
            SELECTED_PART.store(idx as u8, Relaxed);
            body::PREVIEW_PART.store(idx as u8, Relaxed);
        }
    }

    // 3) X / Y / Z / 半径偏移紧凑等宽滑块(十字键 ±1 精确微调)
    let ranges = [
        (body::POS_MIN, body::POS_MAX),
        (body::POS_MIN, body::POS_MAX),
        (body::POS_MIN, body::POS_MAX),
        (body::RAD_MIN, body::RAD_MAX),
    ];
    for (axis, &(min, max)) in ranges.iter().enumerate() {
        let mut val = body::get_pos(part, axis);
        unsafe { igSetNextItemWidth(WIDGET_WIDTH_EM * em) };
        if slider::int(t.pos_axes[axis], &mut val, min, max) {
            body::set_pos(part, axis, val);
        }
    }

    if imgui::button(t.pos_reset_part, btn_size) {
        body::reset_part_pos(part);
    }
    colored_text(COLOR_MUTED, t.pos_hint);

    unsafe { igUnindent(INDENT_EM * em) };
}

fn draw_stats_panel(t: &Text, em: f32, show_hud: bool) {
    let last = practice::LAST_HIT.load(Relaxed);
    let last_part = practice::LAST_HIT_PART.load(Relaxed) as usize;
    let total = practice::TOTAL_DAMAGE.load(Relaxed);
    let hits = practice::HIT_COUNT.load(Relaxed);

    let mut line = LineBuf::new();
    if last > 0 && last_part < hitzone::PART_COUNT {
        let _ = write!(
            line,
            "{}: {} [{}]   |   {}: {}   |   {}: {}",
            t.stats_last_hit, last, t.part_names[last_part], t.stats_total, total, t.stats_hits, hits
        );
    } else {
        let _ = write!(
            line,
            "{}: {}   |   {}: {}   |   {}: {}",
            t.stats_last_hit, last, t.stats_total, total, t.stats_hits, hits
        );
    }
    imgui::text(line.as_str());

    if imgui::button(t.reset_stats, ImVec2 { x: 0.0, y: 0.0 }) {
        practice::reset_stats();
    }

    if show_hud {
        let mut scale = (practice::HUD_SCALE.load(Relaxed) as i32)
            .clamp(practice::HUD_SCALE_MIN, practice::HUD_SCALE_MAX);
        unsafe { igSetNextItemWidth(WIDGET_WIDTH_EM * em) };
        if unsafe {
            igSliderInt(
                t.hud_scale_label.as_ptr(),
                &mut scale,
                practice::HUD_SCALE_MIN,
                practice::HUD_SCALE_MAX,
                t.hud_scale_fmt.as_ptr(),
                ImGuiSliderFlags::None,
            )
        } {
            practice::HUD_SCALE.store(
                scale.clamp(practice::HUD_SCALE_MIN, practice::HUD_SCALE_MAX) as u32,
                Relaxed,
            );
        }
    }
}

fn draw_footer(t: &Text, lang_setting: &AtomicU8) {
    let btn_size = ImVec2 { x: 0.0, y: 0.0 };
    if CONFIRM_RESET.load(Relaxed) {
        unsafe {
            igPushStyleColor_U32(ImGuiCol::Button, COLOR_DANGER_BTN);
            igPushStyleColor_U32(ImGuiCol::ButtonHovered, COLOR_DANGER_HOVER);
            igPushStyleColor_U32(ImGuiCol::ButtonActive, COLOR_DANGER_ACTIVE);
        }
        let confirmed = imgui::button(t.confirm_reset, btn_size);
        unsafe { igPopStyleColor(3) };
        if confirmed {
            reset_defaults(lang_setting);
            CONFIRM_RESET.store(false, Relaxed);
        }
        imgui::same_line(0.0, -1.0);
        if imgui::button(t.cancel, btn_size) {
            CONFIRM_RESET.store(false, Relaxed);
        }
    } else if imgui::button(t.reset_defaults, btn_size) {
        CONFIRM_RESET.store(true, Relaxed);
    }

    imgui::same_line(0.0, -1.0);
    unsafe { igAlignTextToFramePadding() };
    colored_text(COLOR_MUTED, t.saved_note);
}

fn reset_defaults(lang_setting: &AtomicU8) {
    practice::AUTO_ATTACKS.store(true, Relaxed);
    practice::ATTACK_MODE.store(practice::MODE_BOTH, Relaxed);
    practice::COOLDOWN_MS.store(practice::DEFAULT_COOLDOWN_MS as u32, Relaxed);
    practice::RAGE_ENRAGED.store(false, Relaxed);
    practice::HEAD_DOWN_POSE.store(true, Relaxed);
    practice::SHOW_HUD.store(true, Relaxed);
    practice::HUD_SCALE.store(practice::DEFAULT_HUD_SCALE as u32, Relaxed);
    hitzone::reset_all();
    body::reset_all();
    lang_setting.store(text::ZH as u8, Relaxed);
}

fn font_em() -> f32 {
    let sz = unsafe { igGetFontSize() };
    if sz.is_finite() && sz >= 8.0 { sz } else { 15.0 }
}

fn colored_text(color: u32, s: &str) {
    unsafe { igPushStyleColor_U32(ImGuiCol::Text, color) };
    imgui::text(s);
    unsafe { igPopStyleColor(1) };
}
