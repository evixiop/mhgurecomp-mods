//! Forge 菜单里的 "Custom Damage Text" 一节。
//!
//! 文字来自 [`crate::text`] 的英文 / 中文两张表; 控件 ID 是 `###custom_damage_text_<名字>`, 两张表
//! 相同: 切换菜单语言不影响控件状态, 也不会和别的插件的同名控件串在一起。节标题保持 ASCII。
//!
//! 菜单语言(`menu_language`, "Chinese menu" 开关)和招式名语言(`language`, `Name language` 单选)
//! 是两个独立设置: 前者只决定这里用哪张表, 后者只决定飘字里的招式名; 这里分别读写, 互不改动。
//! 中文表只在中文菜单字体压入之后使用; 字体缺失或图集还没重建时画英文表, 不会画出乱码。

use core::ffi::CStr;
use core::fmt::Write;

use forge::imgui;
use forge::sys::imgui::{
    igAlignTextToFramePadding, igColorEdit3, igGetFontSize, igGetStyle, igIndent, igInputTextWithHint, igPopID,
    igPopStyleColor, igPushID_Int, igPushStyleColor_U32, igSeparator, igSeparatorText, igSetNextItemWidth, igSpacing,
    igUnindent, ImGuiCol, ImGuiColorEditFlags, ImGuiInputTextFlags, ImGuiTreeNodeFlags, ImVec2,
};

use crate::config::{self, Disk, Settings};
use crate::debug_hud;
use crate::font;
use crate::hunt_stats::{
    self, HuntSummary, Outcome, PartNameFmt, Pct, SHARPEN_OTHER_SRCS, SHARPEN_SKILL_SRCS, SHARPEN_STYLE_SRCS,
    SPOT_BLAST, SPOT_NO_PART, SPOT_POISON,
};
use crate::lang::{self, Choice, Detected};
use crate::names;
use crate::popup;
use crate::style::{self, BurstMode, Layout, Palette, SplitStyle};
use crate::text::{self, Text};
use crate::Owned;

/// 统一的紧凑控件宽度(滑块 / 颜色条 / 预设名输入框对齐一致, 单位 em)。
const WIDGET_WIDTH_EM: f32 = 12.0;
/// 面板内单选行与预设行标签的对齐列宽(单位 em, 含顶层节点 + 面板两级树缩进)。
const LABEL_COL_ZH_EM: f32 = 9.8;
const LABEL_COL_EN_EM: f32 = 11.4;
/// 子项缩进宽度(单位 em)。
const INDENT_EM: f32 = 1.2;
/// 一级可折叠分类面板标志: 带框全宽树节点(需配对 `tree_pop`, 零新增 Forge FFI 符号)。
const PANEL_FLAGS: ImGuiTreeNodeFlags =
    ImGuiTreeNodeFlags(ImGuiTreeNodeFlags::Framed.0 | ImGuiTreeNodeFlags::SpanAvailWidth.0);
const PANEL_OPEN_FLAGS: ImGuiTreeNodeFlags = ImGuiTreeNodeFlags(
    ImGuiTreeNodeFlags::Framed.0
        | ImGuiTreeNodeFlags::SpanAvailWidth.0
        | ImGuiTreeNodeFlags::DefaultOpen.0,
);
/// 操作反馈提示(加载名称表 / 恢复默认)的停留时长(ms)。
const NOTICE_MS: u32 = 4000;

/// 新增自定义预设时的名称输入缓冲(只在绘制线程访问, NUL 结尾)。
static PRESET_NAME: Owned<[u8; 64]> = Owned::new([0; 64]);
/// 记住上次非关闭的招式名范围(`NAMES_SIGNATURE` / `NAMES_ALL`), 方便配色条勾选框关闭后再一键恢复。
static LAST_NAMES_FILTER: Owned<i32> = Owned::new(config::NAMES_ALL);
/// 点击「恢复默认」后的二次确认状态(折叠顶层菜单、取消或确认后复位)。
static CONFIRM_RESET: Owned<bool> = Owned::new(false);

#[derive(Clone, Copy, PartialEq, Eq)]
enum NameNotice {
    None,
    Default(u32),
    Custom(u32),
}

/// 加载默认/自定义名称表后的短时提示状态(只在绘制线程访问)。
static NAME_NOTICE: Owned<NameNotice> = Owned::new(NameNotice::None);
/// 确认恢复默认后的短时提示时刻(只在绘制线程访问)。
static RESET_NOTICE: Owned<Option<u32>> = Owned::new(None);
/// 最近应用/保存的自定义预设下标(用于高亮当前编辑中的预设及「覆盖保存」按钮)。
static ACTIVE_CUSTOM_PRESET: Owned<Option<usize>> = Owned::new(None);

#[derive(Clone, Copy, PartialEq, Eq)]
enum PresetNotice {
    None,
    Added(usize, u32),
    Overwritten(usize, u32),
}

/// 新增/覆盖自定义预设后的短时提示状态(只在绘制线程访问)。
static PRESET_NOTICE: Owned<PresetNotice> = Owned::new(PresetNotice::None);
/// 点击「输出复盘到日志」后的短时提示状态(是否写入成功, 显示时刻; 只在绘制线程访问)。
static STATS_LOG_NOTICE: Owned<Option<(bool, u32)>> = Owned::new(None);

/// 栈上的一行文字; 超长的部分截断。
struct Line {
    bytes: [u8; 512],
    len: usize,
}

impl Line {
    fn new() -> Self {
        Self { bytes: [0; 512], len: 0 }
    }

    fn as_str(&self) -> &str {
        // 只按字符边界截断, 所以一定是合法 UTF-8。
        core::str::from_utf8(self.bytes.get(..self.len).unwrap_or(&[])).unwrap_or("")
    }
}

impl Write for Line {
    fn write_str(&mut self, text: &str) -> core::fmt::Result {
        for ch in text.chars() {
            let mut utf8 = [0u8; 4];
            let encoded = ch.encode_utf8(&mut utf8).as_bytes();
            let Some(room) = self.bytes.get_mut(self.len..self.len + encoded.len()) else { break };
            room.copy_from_slice(encoded);
            self.len += encoded.len();
        }
        Ok(())
    }
}

/// 栈上的 NUL 结尾标签缓冲区(避免动态自定义预设按钮每帧堆分配)。
struct LabelBuf {
    bytes: [u8; 64],
    len: usize,
}

impl LabelBuf {
    fn new() -> Self {
        Self { bytes: [0; 64], len: 0 }
    }

    fn as_cstr(&self) -> &CStr {
        CStr::from_bytes_until_nul(&self.bytes).unwrap_or(c"")
    }
}

impl Write for LabelBuf {
    fn write_str(&mut self, text: &str) -> core::fmt::Result {
        let limit = self.bytes.len().saturating_sub(1);
        for ch in text.chars() {
            let mut utf8 = [0u8; 4];
            let encoded = ch.encode_utf8(&mut utf8).as_bytes();
            if self.len + encoded.len() > limit {
                break;
            }
            if let Some(room) = self.bytes.get_mut(self.len..self.len + encoded.len()) {
                room.copy_from_slice(encoded);
                self.len += encoded.len();
            }
        }
        if let Some(nul) = self.bytes.get_mut(self.len) {
            *nul = 0;
        }
        Ok(())
    }
}

fn cbuf_str(buf: &[u8]) -> &str {
    let len = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    core::str::from_utf8(buf.get(..len).unwrap_or(&[])).unwrap_or("")
}

/// 紧凑控件宽度(按当前菜单字号缩放, 避免滑动条/选色条/输入框默认占满窗口显得参差不齐)。
fn compact_width(em: f32) -> f32 {
    let font_px = unsafe { igGetFontSize() };
    let base = if font_px.is_finite() && font_px > 0.0 { font_px } else { 15.0 };
    base * em
}

fn panel(title: &CStr, default_open: bool) -> bool {
    imgui::tree_node_ex(title, if default_open { PANEL_OPEN_FLAGS } else { PANEL_FLAGS })
}

fn end_panel() {
    unsafe { igSpacing() };
    imgui::tree_pop();
}

fn sub_section(title: &CStr, add_space: bool) {
    unsafe {
        if add_space {
            igSpacing();
        }
        igSeparatorText(title.as_ptr());
    }
}

fn label_col(lang: usize, extra_indent_em: f32) -> f32 {
    let base = if lang == text::ZH { LABEL_COL_ZH_EM } else { LABEL_COL_EN_EM };
    compact_width(base + extra_indent_em)
}

fn colored_text(color: u32, text: &str) {
    unsafe { igPushStyleColor_U32(ImGuiCol::Text, color) };
    imgui::text(text);
    unsafe { igPopStyleColor(1) };
}

fn muted_text(text: &str) {
    colored_text(style::rgba(168, 178, 194, 1.0), text);
}

fn slider(label: &CStr, value: &mut i32, range: (i32, i32, i32)) {
    unsafe { igSetNextItemWidth(compact_width(WIDGET_WIDTH_EM)) };
    crate::slider::int(label, value, range.0, range.1);
}

/// 同行前置复选框后的滑块宽度: 扣除复选框正方形(`FrameHeight`)与 `ItemSpacing.x`, 使右边缘与普通 12em 滑块严格齐平。
fn checkbox_slider_width() -> f32 {
    let font_px = unsafe { igGetFontSize() };
    let base = if font_px.is_finite() && font_px > 0.0 { font_px } else { 15.0 };
    let total = base * WIDGET_WIDTH_EM;
    let style = unsafe { igGetStyle() };
    let (pad_y, gap_x) = if !style.is_null() {
        let py = unsafe { (*style).FramePadding.y };
        let sx = unsafe { (*style).ItemSpacing.x };
        (
            if py.is_finite() && py > 0.0 { py } else { base * 0.2 },
            if sx.is_finite() && sx > 0.0 { sx } else { base * 0.5 },
        )
    } else {
        (base * 0.2, base * 0.5)
    };
    let checkbox_w = base + pad_y * 2.0;
    (total - checkbox_w - gap_x).max(base * 6.0)
}

/// 带开关的紧凑滑块行: 勾选时与上方 12em 滑块左右严格齐边, 取消勾选时原地显示柔灰关闭说明(不留锯齿缩进与死滑块)。
fn toggle_slider(
    toggle_label: &CStr,
    enabled: &mut bool,
    off_label: &str,
    slider_label: &CStr,
    value: &mut i32,
    range: (i32, i32, i32),
) {
    imgui::checkbox(toggle_label, enabled);
    imgui::same_line(0.0, -1.0);
    if *enabled {
        unsafe { igSetNextItemWidth(checkbox_slider_width()) };
        crate::slider::int(slider_label, value, range.0, range.1);
    } else {
        unsafe { igAlignTextToFramePadding() };
        muted_text(off_label);
    }
}

fn button(label: &CStr) -> bool {
    imgui::button(label, ImVec2 { x: 0.0, y: 0.0 })
}

fn tinted_button(label: &CStr, normal: u32, hovered: u32, active: u32) -> bool {
    unsafe {
        igPushStyleColor_U32(ImGuiCol::Button, normal);
        igPushStyleColor_U32(ImGuiCol::ButtonHovered, hovered);
        igPushStyleColor_U32(ImGuiCol::ButtonActive, active);
    }
    let clicked = button(label);
    unsafe { igPopStyleColor(3) };
    clicked
}

fn danger_button(label: &CStr) -> bool {
    tinted_button(
        label,
        style::rgba(184, 56, 48, 1.0),
        style::rgba(212, 72, 64, 1.0),
        style::rgba(156, 42, 36, 1.0),
    )
}

fn active_preset_button(label: &CStr) -> bool {
    tinted_button(
        label,
        style::rgba(54, 108, 168, 1.0),
        style::rgba(68, 128, 194, 1.0),
        style::rgba(44, 90, 142, 1.0),
    )
}

fn save_preset_button(label: &CStr) -> bool {
    tinted_button(
        label,
        style::rgba(44, 132, 86, 1.0),
        style::rgba(56, 158, 104, 1.0),
        style::rgba(36, 108, 70, 1.0),
    )
}

fn separator() {
    unsafe { igSeparator() };
}

fn radio_row(label: &str, col: f32, labels: &[&CStr], values: &[i32], current: &mut i32) {
    unsafe { igAlignTextToFramePadding() };
    imgui::text(label);
    for (index, (&item, &value)) in labels.iter().zip(values).enumerate() {
        imgui::same_line(if index == 0 { col } else { 0.0 }, -1.0);
        imgui::radio_button_int(item, current, value);
    }
}

fn burst_mode_index(mode: BurstMode) -> usize {
    match mode {
        BurstMode::Compact => 0,
        BurstMode::Companion => 1,
        BurstMode::Accumulate => 2,
    }
}

fn color_edit(label: &CStr, packed: &mut u32) -> bool {
    let mut col = style::rgb_to_f32(*packed);
    unsafe { igSetNextItemWidth(compact_width(WIDGET_WIDTH_EM)) };
    if unsafe { igColorEdit3(label.as_ptr(), col.as_mut_ptr(), ImGuiColorEditFlags(0)) } {
        *packed = style::f32_to_rgb(col);
        true
    } else {
        false
    }
}

fn color_row(toggle_label: &CStr, show: &mut bool, color_label: &CStr, packed: &mut u32) {
    imgui::checkbox(toggle_label, show);
    imgui::same_line(0.0, -1.0);
    let _ = color_edit(color_label, packed);
}

fn outcome_index(outcome: Outcome) -> usize {
    match outcome {
        Outcome::InProgress => 0,
        Outcome::Cleared => 1,
        Outcome::SubCleared => 2,
        Outcome::Failed => 3,
        Outcome::Abandoned => 4,
        Outcome::Ended => 5,
    }
}

/// 在 Forge 菜单里展示单局狩猎的完整统计(上一局复盘 / 本局实时共用)。
fn draw_hunt_summary(t: &Text, s: &HuntSummary, now_ms: u32, chinese: bool) {
    let mut line = Line::new();
    let _ = line.write_str(t.stats_outcomes[outcome_index(s.outcome)]);
    if s.quest_id != 0 {
        let _ = write!(line, " | {}{}", t.stats_meta_quest, s.quest_id);
    }
    if let Some(weapon_id) = s.weapon_id {
        let _ = write!(line, " | {}", hunt_stats::weapon_code(weapon_id));
    }
    let dur = s.duration_secs(now_ms);
    if dur > 0 {
        let _ = write!(line, " | {}{:02}:{:02}", t.stats_meta_dur, dur / 60, dur % 60);
    }
    colored_text(style::rgba(154, 214, 255, 1.0), line.as_str());

    let crit_pm = hunt_stats::permille_u32(s.crit_hits, s.attack_hits);
    let feeble_pm = hunt_stats::permille_u32(s.feeble_hits, s.attack_hits);
    let mut line = Line::new();
    let _ = write!(
        line,
        "{}{} | {}{} | {}{}/{} ({}) | {}{} ({})",
        t.stats_meta_hits,
        s.total_hits,
        t.stats_meta_total,
        s.total_dmg,
        t.stats_meta_crit,
        s.crit_hits,
        s.attack_hits,
        Pct(crit_pm),
        t.stats_meta_feeble,
        s.feeble_hits,
        Pct(feeble_pm),
    );
    imgui::text(line.as_str());

    let phys_pm = hunt_stats::permille_u32(s.phys_dmg, s.total_dmg);
    let elem_pm = hunt_stats::permille_u32(s.elem_dmg, s.total_dmg);
    let status_pm = hunt_stats::permille_u32(s.status_dmg, s.total_dmg);
    let mut line = Line::new();
    let _ = write!(
        line,
        "{}{} ({}) | {}{} ({})",
        t.stats_dmg_phys,
        s.phys_dmg,
        Pct(phys_pm),
        t.stats_dmg_elem,
        s.elem_dmg,
        Pct(elem_pm),
    );
    if s.status_dmg > 0 {
        let _ = write!(line, " | {}{} ({})", t.stats_dmg_status, s.status_dmg, Pct(status_pm));
    }
    imgui::text(line.as_str());

    let has_elem_detail = s.elem_by_kind.iter().any(|&val| val > 0);
    if has_elem_detail || s.poison_dmg > 0 || s.blast_dmg > 0 {
        let mut line = Line::new();
        let mut first = true;
        for (&label, &val) in t.stats_elems.iter().zip(&s.elem_by_kind) {
            if val > 0 {
                if !first {
                    let _ = line.write_str(" | ");
                }
                first = false;
                let _ = write!(line, "{}{}", label, val);
            }
        }
        if s.poison_dmg > 0 {
            if !first {
                let _ = line.write_str(" | ");
            }
            first = false;
            let _ = write!(line, "{}{} ({}{})", t.stats_status_poison, s.poison_dmg, s.poison_hits, t.stats_hits_unit);
        }
        if s.blast_dmg > 0 {
            if !first {
                let _ = line.write_str(" | ");
            }
            let _ = write!(line, "{}{} ({}{})", t.stats_status_blast, s.blast_dmg, s.blast_hits, t.stats_hits_unit);
        }
        muted_text(line.as_str());
    }

    let weak_hit_pm = hunt_stats::permille_u32(s.weak_hits, s.total_hits);
    let weak_dmg_pm = hunt_stats::permille_u32(s.weak_dmg, s.total_dmg);
    let non_hit_pm = hunt_stats::permille_u32(s.non_weak_hits, s.total_hits);
    let non_dmg_pm = hunt_stats::permille_u32(s.non_weak_dmg, s.total_dmg);
    let mut line = Line::new();
    let _ = write!(
        line,
        "{}{}{} ({}, {}{} {}) | {}{}{} ({}, {}{} {})",
        t.stats_hz_weak,
        s.weak_hits,
        t.stats_hits_unit,
        Pct(weak_hit_pm),
        s.weak_dmg,
        t.stats_dmg_unit,
        Pct(weak_dmg_pm),
        t.stats_hz_non_weak,
        s.non_weak_hits,
        t.stats_hits_unit,
        Pct(non_hit_pm),
        s.non_weak_dmg,
        t.stats_dmg_unit,
        Pct(non_dmg_pm),
    );
    if s.no_zone_hits > 0 {
        let fix_hit_pm = hunt_stats::permille_u32(s.no_zone_hits, s.total_hits);
        let fix_dmg_pm = hunt_stats::permille_u32(s.no_zone_dmg, s.total_dmg);
        let _ = write!(
            line,
            " | {}{}{} ({}, {}{} {})",
            t.stats_hz_fixed,
            s.no_zone_hits,
            t.stats_hits_unit,
            Pct(fix_hit_pm),
            s.no_zone_dmg,
            t.stats_dmg_unit,
            Pct(fix_dmg_pm),
        );
    }
    imgui::text(line.as_str());

    let enr_hit_pm = hunt_stats::permille_u32(s.enraged_hits, s.total_hits);
    let enr_dmg_pm = hunt_stats::permille_u32(s.enraged_dmg, s.total_dmg);
    let calm_hits = s.total_hits.saturating_sub(s.enraged_hits);
    let calm_dmg = s.total_dmg.saturating_sub(s.enraged_dmg);
    let calm_hit_pm = hunt_stats::permille_u32(calm_hits, s.total_hits);
    let calm_dmg_pm = hunt_stats::permille_u32(calm_dmg, s.total_dmg);
    let mut line = Line::new();
    let _ = write!(
        line,
        "{}{}{} ({}, {}{} {}) | {}{}{} ({}, {}{} {})",
        t.stats_rage_enraged,
        s.enraged_hits,
        t.stats_hits_unit,
        Pct(enr_hit_pm),
        s.enraged_dmg,
        t.stats_dmg_unit,
        Pct(enr_dmg_pm),
        t.stats_rage_calm,
        calm_hits,
        t.stats_hits_unit,
        Pct(calm_hit_pm),
        calm_dmg,
        t.stats_dmg_unit,
        Pct(calm_dmg_pm),
    );
    imgui::text(line.as_str());

    draw_hunt_skill_stats(t, s);

    let (order, len) = s.sorted_spot_indices();
    for &idx in order.get(..len).unwrap_or(&[]) {
        let spot = s.spots[idx];
        let hit_pm = hunt_stats::permille_u32(spot.hits, s.total_hits);
        let dmg_pm = hunt_stats::permille_u32(spot.dmg, s.total_dmg);
        let mut line = Line::new();
        let color = if spot.is_weak() {
            style::rgba(255, 204, 92, 1.0)
        } else if spot.has_zone {
            style::rgba(218, 224, 236, 1.0)
        } else {
            style::rgba(196, 174, 240, 1.0)
        };
        if spot.has_zone {
            let spot_crit_pm = hunt_stats::permille_u32(spot.crit_hits, spot.hits);
            let _ = write!(
                line,
                "{} ({}{}{}) | {}{} ({}) | {}{} ({}) | {}{} / {}{} | {}{}",
                PartNameFmt { em_type: spot.em_type, part: spot.part, chinese },
                t.stats_spot_hz,
                spot.zone,
                if spot.is_weak() { t.stats_spot_weak_tag } else { "" },
                spot.hits,
                t.stats_hits_unit,
                Pct(hit_pm),
                spot.dmg,
                t.stats_dmg_unit,
                Pct(dmg_pm),
                t.stats_dmg_phys,
                spot.phys_dmg,
                t.stats_dmg_elem,
                spot.elem_dmg,
                t.stats_meta_crit,
                Pct(spot_crit_pm),
            );
        } else {
            let label = match spot.zone {
                SPOT_POISON => t.stats_spot_poison,
                SPOT_BLAST => t.stats_spot_blast,
                _ => t.stats_spot_fixed,
            };
            if spot.part != SPOT_NO_PART {
                let _ = write!(
                    line,
                    "{} ({})",
                    PartNameFmt { em_type: spot.em_type, part: spot.part, chinese },
                    label,
                );
            } else {
                let _ = line.write_str(label);
            }
            let _ = write!(
                line,
                " | {}{} ({}) | {}{} ({})",
                spot.hits,
                t.stats_hits_unit,
                Pct(hit_pm),
                spot.dmg,
                t.stats_dmg_unit,
                Pct(dmg_pm),
            );
        }
        colored_text(color, line.as_str());
    }
    if s.overflow_hits > 0 {
        let hit_pm = hunt_stats::permille_u32(s.overflow_hits, s.total_hits);
        let dmg_pm = hunt_stats::permille_u32(s.overflow_dmg, s.total_dmg);
        let mut line = Line::new();
        let _ = write!(
            line,
            "{} | {}{} ({}) | {}{} ({})",
            t.stats_spot_other,
            s.overflow_hits,
            t.stats_hits_unit,
            Pct(hit_pm),
            s.overflow_dmg,
            t.stats_dmg_unit,
            Pct(dmg_pm),
        );
        muted_text(line.as_str());
    }
}

fn write_menu_sharpen_group(line: &mut Line, t: &Text, title: &str, s: &HuntSummary, srcs: &[usize]) {
    if s.sharpen_group_count(srcs) == 0 {
        return;
    }
    let _ = write!(line, " | {}", title);
    let mut first = true;
    for &idx in srcs {
        let count = s.sharpen_counts[idx];
        if count == 0 {
            continue;
        }
        if !first {
            let _ = line.write_str(", ");
        }
        first = false;
        let name = t.stats_sharpen_sources.get(idx).copied().unwrap_or("");
        let _ = write!(line, "{}{}(+{})", name, count, s.sharpen_pts[idx]);
    }
}

fn draw_hunt_skill_stats(t: &Text, s: &HuntSummary) {
    if s.has_challenger_stats() {
        let label = t.stats_chal_labels.get(s.chal_level as usize).copied().unwrap_or(t.stats_chal_labels[0]);
        let time_pm = hunt_stats::permille_u32(s.chal_active_ms, s.active_ms);
        let hit_pm = hunt_stats::permille_u32(s.chal_hits, s.total_hits);
        let dmg_pm = hunt_stats::permille_u32(s.chal_dmg, s.total_dmg);
        let mut line = Line::new();
        let _ = write!(
            line,
            "{} | {}{} ({}/{}s)",
            label,
            t.stats_chal_time,
            Pct(time_pm),
            s.chal_active_ms / 1000,
            s.active_ms / 1000,
        );
        if s.total_hits > 0 {
            let _ = write!(
                line,
                " | {}{} ({}) | {}{} ({})",
                s.chal_hits,
                t.stats_hits_unit,
                Pct(hit_pm),
                s.chal_dmg,
                t.stats_dmg_unit,
                Pct(dmg_pm),
            );
        }
        colored_text(style::rgba(255, 168, 102, 1.0), line.as_str());
    }
    if s.ammo_checks > 0 {
        let pm = hunt_stats::permille_u32(s.ammo_procs, s.ammo_checks);
        let mut line = Line::new();
        let _ = write!(
            line,
            "{}{}/{} ({}) | {}{}{}",
            t.stats_ammo_saver,
            s.ammo_procs,
            s.ammo_checks,
            Pct(pm),
            t.stats_ammo_saved,
            s.ammo_saved,
            t.stats_ammo_unit,
        );
        colored_text(style::rgba(134, 232, 206, 1.0), line.as_str());
    }
    if s.has_razor_sharp_stats() {
        let mut line = Line::new();
        let _ = line.write_str(t.stats_rs_title);
        if s.rs_skill_checks > 0 || s.rs_skill_half_hits > 0 {
            if s.rs_skill_checks > 0 && s.rs_skill_half_hits > 0 {
                let pm = hunt_stats::permille_u32(s.rs_skill_procs, s.rs_skill_checks);
                let _ = write!(
                    line,
                    " | {}{}/{} ({}, {}{}, {}{})",
                    t.stats_rs_skill,
                    s.rs_skill_procs,
                    s.rs_skill_checks,
                    Pct(pm),
                    t.stats_rs_half,
                    s.rs_skill_half_hits,
                    t.stats_saved_prefix,
                    s.rs_skill_saved,
                );
            } else if s.rs_skill_checks > 0 {
                let pm = hunt_stats::permille_u32(s.rs_skill_procs, s.rs_skill_checks);
                let _ = write!(
                    line,
                    " | {}{}/{} ({}, {}{})",
                    t.stats_rs_skill,
                    s.rs_skill_procs,
                    s.rs_skill_checks,
                    Pct(pm),
                    t.stats_saved_prefix,
                    s.rs_skill_saved,
                );
            } else {
                let _ = write!(
                    line,
                    " | {}{}{} ({}{})",
                    t.stats_rs_skill,
                    t.stats_rs_half,
                    s.rs_skill_half_hits,
                    t.stats_saved_prefix,
                    s.rs_skill_saved,
                );
            }
        }
        if s.rs_db_checks > 0 {
            let pm = hunt_stats::permille_u32(s.rs_db_procs, s.rs_db_checks);
            let _ = write!(
                line,
                " | {}{}/{} ({}, {}{})",
                t.stats_rs_db,
                s.rs_db_procs,
                s.rs_db_checks,
                Pct(pm),
                t.stats_saved_prefix,
                s.rs_db_saved,
            );
        }
        if s.heavy_polish_procs > 0 {
            let _ = write!(
                line,
                " | {}{} ({}{})",
                t.stats_rs_polish,
                s.heavy_polish_procs,
                t.stats_saved_prefix,
                s.heavy_polish_saved,
            );
        }
        colored_text(style::rgba(134, 232, 206, 1.0), line.as_str());
    }
    if s.total_sharpen_count() > 0 {
        let mut line = Line::new();
        let _ = line.write_str(t.stats_sharpen_title);
        write_menu_sharpen_group(&mut line, t, t.stats_sharpen_skill, s, &SHARPEN_SKILL_SRCS);
        write_menu_sharpen_group(&mut line, t, t.stats_sharpen_style, s, &SHARPEN_STYLE_SRCS);
        write_menu_sharpen_group(&mut line, t, t.stats_sharpen_other, s, &SHARPEN_OTHER_SRCS);
        colored_text(style::rgba(176, 212, 255, 1.0), line.as_str());
    }
}

fn draw_name_notice(t: &Text, now_ms: u32) {
    let notice = unsafe { *NAME_NOTICE.get() };
    let (is_default, shown_at) = match notice {
        NameNotice::None => return,
        NameNotice::Default(at) => (true, at),
        NameNotice::Custom(at) => (false, at),
    };
    if now_ms.wrapping_sub(shown_at) >= NOTICE_MS {
        unsafe { *NAME_NOTICE.get() = NameNotice::None };
        return;
    }
    let mut line = Line::new();
    let color = if is_default {
        match names::status() {
            names::Status::Loaded(rows) => {
                let _ = write!(
                    line,
                    "{}{}{}{}{}",
                    t.notice_default_prefix,
                    names::built_in_count(),
                    t.notice_default_with_table,
                    rows,
                    t.notice_suffix,
                );
                style::rgba(126, 242, 154, 1.0)
            }
            names::Status::Rejected => {
                let _ = write!(line, "{}{}{}", t.notice_default_prefix, names::built_in_count(), t.notice_default_table_bad);
                style::rgba(255, 212, 102, 1.0)
            }
            names::Status::BuiltIn | names::Status::Pending => {
                let _ = write!(
                    line,
                    "{}{}{}",
                    t.notice_default_prefix,
                    names::built_in_count(),
                    t.notice_default_builtin_only,
                );
                style::rgba(126, 242, 154, 1.0)
            }
        }
    } else {
        match names::user_status() {
            names::Status::Loaded(rules) => {
                let _ = write!(line, "{}{}{}", t.notice_custom_loaded, rules, t.notice_suffix);
                style::rgba(126, 242, 154, 1.0)
            }
            names::Status::BuiltIn | names::Status::Pending => {
                let _ = line.write_str(t.notice_custom_missing);
                style::rgba(255, 212, 102, 1.0)
            }
            names::Status::Rejected => {
                let _ = line.write_str(t.notice_custom_invalid);
                style::rgba(255, 128, 120, 1.0)
            }
        }
    };
    colored_text(color, line.as_str());
}

fn draw_preset_notice(t: &Text, now_ms: u32) {
    let notice = unsafe { *PRESET_NOTICE.get() };
    let (prefix, index, shown_at) = match notice {
        PresetNotice::None => return,
        PresetNotice::Added(index, at) => (t.notice_preset_added, index, at),
        PresetNotice::Overwritten(index, at) => (t.notice_preset_overwritten, index, at),
    };
    if now_ms.wrapping_sub(shown_at) >= NOTICE_MS {
        unsafe { *PRESET_NOTICE.get() = PresetNotice::None };
        return;
    }
    let mut raw_name = [0u8; config::PRESET_NAME_MAX];
    let Some((name_len, _)) = config::copy_custom_preset(index, &mut raw_name) else {
        unsafe { *PRESET_NOTICE.get() = PresetNotice::None };
        return;
    };
    let name = core::str::from_utf8(raw_name.get(..name_len).unwrap_or(&[])).unwrap_or("");
    let mut line = Line::new();
    let _ = line.write_str(prefix);
    if name.is_empty() {
        let _ = write!(line, "{}{}", t.custom_preset_prefix, index + 1);
    } else {
        let _ = line.write_str(name);
    }
    colored_text(style::rgba(126, 242, 154, 1.0), line.as_str());
}

/// Forge 菜单回调。`installed` = 八个 hook 是否装上了。
pub fn menu(now_ms: u32, installed: bool) {
    // 节标题保持 ASCII, 与 Forge 菜单里其他插件一致。
    if !imgui::tree_node(c"Custom Damage Text") {
        unsafe { *CONFIRM_RESET.get() = false };
        return;
    }
    // 选了中文菜单且字体就位才用中文表; 否则(字体缺失 / 图集还没重建)画英文, 不出乱码。
    let pushed = config::current().menu_language == text::ZH && font::push();
    menu_body(if pushed { text::ZH } else { text::EN }, now_ms, installed);
    font::pop(pushed);
    imgui::tree_pop();
}

fn menu_body(lang: usize, now_ms: u32, installed: bool) {
    let t = text::get(lang);
    if !installed {
        colored_text(style::rgba(255, 128, 120, 1.0), t.not_active);
        return;
    }
    let prev = config::current();
    let mut settings = prev;
    let mut preset_applied = false;
    let mut reset_applied = false;
    let col = label_col(lang, 0.0);
    let col_indented = label_col(lang, INDENT_EM);
    let indent = compact_width(INDENT_EM);

    // ---- 顶部快捷栏(常驻: 开关 + 语言 + 实时预览 + 字体缺失提醒) ----
    imgui::checkbox(t.enabled, &mut settings.enabled);
    imgui::same_line(0.0, -1.0);
    // 只切换菜单语言; 招式名语言(settings.language)不动。
    let mut chinese = settings.menu_language == text::ZH;
    if imgui::checkbox(t.chinese, &mut chinese) {
        settings.menu_language = if chinese { text::ZH } else { text::EN };
    }
    if settings.menu_language == text::ZH && font::missing() {
        colored_text(
            style::rgba(255, 212, 102, 1.0),
            "Chinese font custom-damage-text-cjk.ttf missing; menu shown in English.",
        );
    }
    if button(t.test_popup) {
        popup::spawn_test(now_ms, settings.show_tones);
    }
    imgui::same_line(0.0, -1.0);
    if button(t.burst_preview) {
        popup::spawn_burst_test(now_ms);
    }
    draw_font_alerts(t);
    unsafe { igSpacing() };

    // ---- 1. 基础与高频显示(默认展开, 首屏最常用开关) ----
    if panel(t.sec_basic, true) {
        imgui::checkbox(t.others, &mut settings.others);
        imgui::checkbox(t.split_element_damage, &mut settings.split_element_damage);
        if settings.split_element_damage {
            unsafe { igIndent(indent) };
            let mut split_style = settings.split_style as i32;
            radio_row(
                t.split_style,
                col_indented,
                &[t.split_styles[1], t.split_styles[0]],
                &[SplitStyle::Full as i32, SplitStyle::Compact as i32],
                &mut split_style,
            );
            settings.split_style = SplitStyle::from_index(split_style);
            unsafe { igUnindent(indent) };
        }
        let mut burst_mode = settings.burst_mode as i32;
        radio_row(t.burst_mode, col, &t.burst_modes, &[0, 1, 2], &mut burst_mode);
        settings.burst_mode = BurstMode::from_index(burst_mode);
        unsafe { igIndent(indent) };
        muted_text(t.burst_mode_hints[burst_mode_index(settings.burst_mode)]);
        unsafe { igUnindent(indent) };
        end_panel();
    }

    // ---- 2. 招式名与词库(默认折叠) ----
    if panel(t.sec_names, false) {
        let filters = [config::NAMES_OFF, config::NAMES_SIGNATURE, config::NAMES_ALL];
        radio_row(t.move_names, col, &t.names, &filters, &mut settings.names);
        if settings.names != config::NAMES_OFF {
            unsafe { *LAST_NAMES_FILTER.get() = settings.names };
            unsafe { igIndent(indent) };
            imgui::checkbox(t.fold_burst_names, &mut settings.fold_burst_names);
            unsafe { igUnindent(indent) };
        }

        // 招式名语言: 与菜单语言无关, 只影响飘字与统计/调试悬浮窗。
        let mut language = settings.language as i32;
        let choices = [Choice::Auto as i32, Choice::English as i32, Choice::Chinese as i32];
        radio_row(t.name_language, col, &t.name_languages, &choices, &mut language);
        settings.language = Choice::from_index(language);

        sub_section(t.sub_name_tables, true);
        if button(t.load_default_names) {
            settings.name_source = names::Source::Default;
            names::load_and_log(names::Source::Default);
            unsafe { *NAME_NOTICE.get() = NameNotice::Default(now_ms) };
        }
        imgui::same_line(0.0, -1.0);
        if button(t.load_custom_names) {
            settings.name_source = names::Source::Custom;
            names::load_and_log(names::Source::Custom);
            unsafe { *NAME_NOTICE.get() = NameNotice::Custom(now_ms) };
        }
        draw_name_notice(t, now_ms);
        draw_name_status(t, &settings);
        end_panel();
    }

    // ---- 3. 外观、字号与动效(默认折叠) ----
    if panel(t.sec_appearance, false) {
        let mut layout = settings.layout as i32;
        radio_row(t.layout, col, &t.layouts, &[0, 1], &mut layout);
        settings.layout = Layout::from_index(layout);

        radio_row(t.outline, col, &t.outlines, &[0, 1, 2, 3], &mut settings.outline);

        sub_section(t.sub_size, true);
        slider(t.size, &mut settings.size, config::SIZE);
        slider(t.number_size, &mut settings.number_size, config::NUMBER_SIZE);
        slider(t.name_size, &mut settings.name_size, config::NAME_SIZE);
        if settings.split_element_damage {
            slider(t.split_size, &mut settings.split_size, config::SPLIT_SIZE);
        }

        sub_section(t.sub_motion, true);
        slider(t.duration, &mut settings.duration_ms, config::DURATION_MS);
        slider(t.rise, &mut settings.rise, config::RISE);
        slider(t.opacity, &mut settings.opacity, config::OPACITY);
        toggle_slider(
            t.fade_in,
            &mut settings.fade_in,
            t.fade_in_off,
            t.fade_in_ms,
            &mut settings.fade_in_ms,
            config::FADE_IN_MS,
        );
        toggle_slider(
            t.fade_out,
            &mut settings.fade_out,
            t.fade_out_off,
            t.fade_out_ms,
            &mut settings.fade_out_ms,
            config::FADE_OUT_MS,
        );
        muted_text(t.slider_hint);
        end_panel();
    }

    // ---- 4. 配色与预设(默认折叠; 展开后内部「自定义颜色与显示」默认展开, 一键可达) ----
    if panel(t.sec_colors, false) {
        let custom_count = config::custom_preset_count();
        let active_preset = unsafe { *ACTIVE_CUSTOM_PRESET.get() }.filter(|&idx| idx < custom_count);

        // 2 套内置默认预设(不可删除; 命中当前配色时同步蓝底高亮)
        unsafe { igAlignTextToFramePadding() };
        imgui::text(t.default_presets);
        let presets = [Palette::NATIVE, Palette::SUNBREAK];
        for (index, (&label, preset)) in t.presets.iter().zip(presets).enumerate() {
            imgui::same_line(if index == 0 { col } else { 0.0 }, -1.0);
            let is_active = active_preset.is_none() && settings.palette == preset;
            let clicked = if is_active { active_preset_button(label) } else { button(label) };
            if clicked {
                settings.palette = preset;
                preset_applied = true;
                unsafe { *ACTIVE_CUSTOM_PRESET.get() = None };
            }
        }

        // 自定义预设列表(可应用、可覆盖保存当前配色、可删除)
        let mut overwrite_index = None;
        let mut delete_index = None;
        if custom_count > 0 {
            unsafe { igIndent(indent) };
            for index in 0..custom_count {
                let mut raw_name = [0u8; config::PRESET_NAME_MAX];
                let Some((name_len, palette)) = config::copy_custom_preset(index, &mut raw_name) else {
                    continue;
                };
                let name = core::str::from_utf8(raw_name.get(..name_len).unwrap_or(&[])).unwrap_or("");
                let mut label = LabelBuf::new();
                if name.is_empty() {
                    let _ = write!(label, "{}{}", t.custom_preset_prefix, index + 1);
                } else {
                    let _ = label.write_str(name);
                }
                let is_active = active_preset == Some(index);
                let is_modified = is_active && palette != settings.palette;
                unsafe { igPushID_Int(index as i32) };
                let clicked_apply = if is_active || (active_preset.is_none() && palette == settings.palette) {
                    active_preset_button(label.as_cstr())
                } else {
                    button(label.as_cstr())
                };
                if clicked_apply {
                    settings.palette = palette;
                    preset_applied = true;
                    unsafe { *ACTIVE_CUSTOM_PRESET.get() = Some(index) };
                }
                imgui::same_line(0.0, -1.0);
                let clicked_overwrite = if is_modified {
                    save_preset_button(t.overwrite_preset)
                } else {
                    button(t.overwrite_preset)
                };
                if clicked_overwrite {
                    overwrite_index = Some(index);
                }
                imgui::same_line(0.0, -1.0);
                if button(t.delete_preset) {
                    delete_index = Some(index);
                }
                unsafe { igPopID() };
            }
            unsafe { igUnindent(indent) };
        }
        if let Some(index) = overwrite_index {
            if config::overwrite_custom_preset(index, settings.palette, now_ms) {
                unsafe {
                    *ACTIVE_CUSTOM_PRESET.get() = Some(index);
                    *PRESET_NOTICE.get() = PresetNotice::Overwritten(index, now_ms);
                }
            }
        }
        if let Some(index) = delete_index {
            if config::delete_custom_preset(index, now_ms) {
                let active = unsafe { &mut *ACTIVE_CUSTOM_PRESET.get() };
                *active = match *active {
                    Some(cur) if cur == index => None,
                    Some(cur) if cur > index => Some(cur - 1),
                    other => other,
                };
                unsafe { *PRESET_NOTICE.get() = PresetNotice::None };
            }
        }

        // 新增自定义预设(输入框宽度与滑块、选色条统一; 同名非空预设自动原地覆盖)
        if config::custom_preset_count() < config::MAX_CUSTOM_PRESETS {
            let buf = unsafe { &mut *PRESET_NAME.get() };
            unsafe {
                igSetNextItemWidth(compact_width(WIDGET_WIDTH_EM));
                igInputTextWithHint(
                    t.preset_name_input.as_ptr(),
                    t.preset_name_hint.as_ptr(),
                    buf.as_mut_ptr().cast(),
                    buf.len(),
                    ImGuiInputTextFlags(0),
                    None,
                    core::ptr::null_mut(),
                );
            }
            imgui::same_line(0.0, -1.0);
            if button(t.add_preset) {
                let name = cbuf_str(buf);
                match config::save_custom_preset(name, settings.palette, now_ms) {
                    config::PresetSave::Added(index) => {
                        buf[0] = 0;
                        unsafe {
                            *ACTIVE_CUSTOM_PRESET.get() = Some(index);
                            *PRESET_NOTICE.get() = PresetNotice::Added(index, now_ms);
                        }
                    }
                    config::PresetSave::Overwritten(index) => {
                        buf[0] = 0;
                        unsafe {
                            *ACTIVE_CUSTOM_PRESET.get() = Some(index);
                            *PRESET_NOTICE.get() = PresetNotice::Overwritten(index, now_ms);
                        }
                    }
                    config::PresetSave::Full => {}
                }
            }
        } else {
            muted_text(t.preset_limit);
        }
        draw_preset_notice(t, now_ms);

        if imgui::tree_node_ex(t.custom_colors, ImGuiTreeNodeFlags::DefaultOpen) {
            muted_text(t.custom_colors_hint);
            let mut show_names = settings.names != config::NAMES_OFF;
            let was_showing_names = show_names;
            color_row(t.name_toggle, &mut show_names, t.name_color, &mut settings.palette.name);
            if show_names != was_showing_names {
                settings.names = if show_names {
                    let prev = unsafe { *LAST_NAMES_FILTER.get() };
                    if prev == config::NAMES_OFF { config::NAMES_ALL } else { prev }
                } else {
                    config::NAMES_OFF
                };
            }
            separator();
            color_row(
                t.color_toggles[0],
                &mut settings.show_tones.crit_weak,
                t.colors[0],
                &mut settings.palette.crit_weak,
            );
            color_row(t.color_toggles[1], &mut settings.show_tones.weak, t.colors[1], &mut settings.palette.weak);
            color_row(
                t.color_toggles[2],
                &mut settings.show_tones.feeble_weak,
                t.colors[2],
                &mut settings.palette.feeble_weak,
            );
            separator();
            color_row(t.color_toggles[3], &mut settings.show_tones.crit, t.colors[3], &mut settings.palette.crit);
            color_row(
                t.color_toggles[4],
                &mut settings.show_tones.normal,
                t.colors[4],
                &mut settings.palette.normal,
            );
            color_row(
                t.color_toggles[5],
                &mut settings.show_tones.feeble,
                t.colors[5],
                &mut settings.palette.feeble,
            );
            imgui::tree_pop();
        }
        end_panel();
    }

    // ---- 5. 任务统计(默认折叠; 展开后内部「本局实时统计」默认展开) ----
    if panel(t.sec_stats, false) {
        imgui::checkbox(t.stats_hud, &mut settings.stats_hud);
        imgui::same_line(0.0, -1.0);
        imgui::checkbox(t.stats_others, &mut settings.stats_others);
        if settings.stats_hud {
            unsafe { igIndent(indent) };
            slider(t.stats_x, &mut settings.stats_x, config::STATS_X);
            slider(t.stats_y, &mut settings.stats_y, config::STATS_Y);
            slider(t.stats_size, &mut settings.stats_size, config::STATS_SIZE);
            unsafe { igUnindent(indent) };
        }
        if settings.stats_hud
            && (!prev.stats_hud
                || settings.stats_x != prev.stats_x
                || settings.stats_y != prev.stats_y
                || settings.stats_size != prev.stats_size)
        {
            hunt_stats::touch_hud_preview(now_ms);
        }
        if button(t.stats_log_btn) {
            let ok = hunt_stats::log_review();
            unsafe { *STATS_LOG_NOTICE.get() = Some((ok, now_ms)) };
        }
        imgui::same_line(0.0, -1.0);
        if button(t.stats_clear_btn) {
            hunt_stats::clear_current(now_ms);
        }
        if let Some((ok, shown_at)) = unsafe { *STATS_LOG_NOTICE.get() } {
            if now_ms.wrapping_sub(shown_at) < NOTICE_MS {
                if ok {
                    colored_text(style::rgba(126, 242, 154, 1.0), t.notice_stats_logged);
                } else {
                    colored_text(style::rgba(255, 212, 102, 1.0), t.notice_stats_empty);
                }
            } else {
                unsafe { *STATS_LOG_NOTICE.get() = None };
            }
        }
        muted_text(t.stats_hud_hint);
        if imgui::tree_node_ex(t.stats_current_node, ImGuiTreeNodeFlags::DefaultOpen) {
            let cur = hunt_stats::current_snapshot();
            if cur.total_hits > 0 || cur.has_proc_activity() {
                draw_hunt_summary(t, &cur, now_ms, lang == text::ZH);
            } else {
                muted_text(t.stats_no_current);
            }
            imgui::tree_pop();
        }
        if imgui::tree_node(t.stats_last_node) {
            match hunt_stats::last_snapshot() {
                Some(last) => draw_hunt_summary(t, &last, now_ms, lang == text::ZH),
                None => muted_text(t.stats_no_last),
            }
            imgui::tree_pop();
        }
        end_panel();
    }

    // ---- 6. 调试与诊断(默认折叠) ----
    if panel(t.sec_debug, false) {
        imgui::checkbox(t.diagnostic, &mut settings.diagnostic);
        imgui::same_line(0.0, -1.0);
        imgui::checkbox(t.debug_hud, &mut settings.debug_hud);
        if settings.debug_hud {
            unsafe { igIndent(indent) };
            slider(t.debug_x, &mut settings.debug_x, config::DEBUG_X);
            slider(t.debug_y, &mut settings.debug_y, config::DEBUG_Y);
            slider(t.debug_size, &mut settings.debug_size, config::DEBUG_SIZE);
            if button(t.debug_clear) {
                debug_hud::clear();
            }
            unsafe { igUnindent(indent) };
        }
        end_panel();
    }

    // ---- 底部维护栏(常驻: 恢复默认 + 存档同步状态) ----
    unsafe { igSpacing() };
    separator();
    if button(t.reset) {
        unsafe {
            *CONFIRM_RESET.get() = true;
            *RESET_NOTICE.get() = None;
        }
    }
    imgui::same_line(0.0, -1.0);
    unsafe { igAlignTextToFramePadding() };
    draw_disk_status(t);
    if unsafe { *CONFIRM_RESET.get() } {
        unsafe { igIndent(indent) };
        colored_text(style::rgba(255, 212, 102, 1.0), t.reset_confirm_prompt);
        if danger_button(t.reset_confirm) {
            // 恢复飘字设置的默认值; 菜单语言是界面偏好, 保持不变(否则英文菜单一点就变成中文)。
            let prev_source = settings.name_source;
            settings = Settings { menu_language: settings.menu_language, ..Settings::DEFAULT };
            if settings.name_source != prev_source {
                names::load_and_log(settings.name_source);
            }
            reset_applied = true;
            unsafe {
                *ACTIVE_CUSTOM_PRESET.get() = None;
                *CONFIRM_RESET.get() = false;
                *RESET_NOTICE.get() = Some(now_ms);
            }
        }
        imgui::same_line(0.0, -1.0);
        if button(t.reset_cancel) {
            unsafe { *CONFIRM_RESET.get() = false };
        }
        unsafe { igUnindent(indent) };
    } else if let Some(shown_at) = unsafe { *RESET_NOTICE.get() } {
        if now_ms.wrapping_sub(shown_at) < NOTICE_MS {
            colored_text(style::rgba(126, 242, 154, 1.0), t.notice_reset_done);
        } else {
            unsafe { *RESET_NOTICE.get() = None };
        }
    }

    config::update(settings, now_ms);
    if settings.enabled && !reset_applied {
        trigger_style_preview(&prev, &settings, preset_applied, now_ms);
    }
    crate::hit::set_swing_capture(settings.debug_hud || settings.diagnostic);
}

/// 调整字号、动效或颜色时自动弹出预览:
/// - 点击任意默认/自定义配色预设(含重复点击当前预设): 立即同屏预览全部已勾选档位 1 秒;
/// - 单调某档伤害颜色: 精准预览该档 1 秒;
/// - 调整总字号 / 伤害数字字号 / 招式名字号 / 招式名颜色: 预览可见样例 1 秒(连续拖动原地续期);
/// - 调整停留时长 / 上升距离 / 淡入淡出: 按新动效设置从头播放完整上浮预览。
fn trigger_style_preview(prev: &Settings, next: &Settings, preset_applied: bool, now_ms: u32) {
    if preset_applied {
        popup::spawn_preset_preview(now_ms);
        return;
    }
    let tier_changed = [
        next.palette.crit_weak != prev.palette.crit_weak,
        next.palette.weak != prev.palette.weak,
        next.palette.feeble_weak != prev.palette.feeble_weak,
        next.palette.crit != prev.palette.crit,
        next.palette.normal != prev.palette.normal,
        next.palette.feeble != prev.palette.feeble,
    ];
    let changed_tiers = tier_changed.iter().filter(|&&changed| changed).count();
    if changed_tiers > 1 {
        popup::spawn_preset_preview(now_ms);
    } else if let Some(variant) = tier_changed.iter().position(|&changed| changed) {
        popup::spawn_style_preview(now_ms, variant);
    } else if next.palette.name != prev.palette.name
        || next.size != prev.size
        || next.number_size != prev.number_size
        || next.name_size != prev.name_size
        || next.split_size != prev.split_size
        || next.split_element_damage != prev.split_element_damage
        || next.split_style != prev.split_style
        || next.opacity != prev.opacity
        || next.outline != prev.outline
    {
        popup::spawn_style_preview_visible(now_ms, next.show_tones);
    } else if next.duration_ms != prev.duration_ms
        || next.rise != prev.rise
        || next.fade_in != prev.fade_in
        || next.fade_in_ms != prev.fade_in_ms
        || next.fade_out != prev.fade_out
        || next.fade_out_ms != prev.fade_out_ms
    {
        popup::spawn_motion_preview(now_ms, next.show_tones);
    }
}

/// 飘字字体缺失告警(正常时零输出, 缺失时置顶醒目提示)。
fn draw_font_alerts(t: &Text) {
    let (number_font, name_font) = popup::fonts_loaded();
    if !name_font {
        colored_text(style::rgba(255, 128, 120, 1.0), t.name_font_missing);
    } else if !number_font {
        colored_text(style::rgba(255, 212, 102, 1.0), t.number_font_missing);
    }
}

/// 招式名语言与名称表状态(置于「招式名与词库」面板内, 就近反馈)。
fn draw_name_status(t: &Text, settings: &Settings) {
    let mut line = Line::new();
    let _ = line.write_str(t.shown_in);
    let _ = line.write_str(if lang::chinese(settings.language) { t.shown[1] } else { t.shown[0] });
    let _ = match (settings.language, lang::detected()) {
        (Choice::Auto, Detected::Chinese | Detected::Other) => {
            write!(line, "{}{}{}", t.game_language, lang::code(), t.close)
        }
        (Choice::Auto, _) => line.write_str(t.game_unknown),
        _ => line.write_str(t.forced),
    };
    muted_text(line.as_str());

    let mut line = Line::new();
    let _ = write!(line, "{}{}{}", t.names_prefix, names::built_in_count(), t.built_in);
    let _ = match names::status() {
        names::Status::Loaded(rows) => write!(line, "{}{}{}", t.table_sets, rows, t.table_rows),
        names::Status::Rejected => line.write_str(t.table_ignored),
        _ => Ok(()),
    };
    let _ = if settings.name_source == names::Source::Default {
        line.write_str(t.user_disabled)
    } else {
        match names::user_status() {
            names::Status::Loaded(rules) => write!(line, "{}{}{}", t.user_sets, rules, t.user_rows),
            names::Status::Rejected => line.write_str(t.user_ignored),
            _ => Ok(()),
        }
    };
    muted_text(line.as_str());
}

/// 配置文件保存状态(常驻底栏, 紧邻「恢复默认」按钮同行显示)。
fn draw_disk_status(t: &Text) {
    let disk = config::disk();
    let disk_color = match disk {
        Disk::Failed => style::rgba(255, 128, 120, 1.0),
        Disk::Dirty => style::rgba(255, 212, 102, 1.0),
        _ => style::rgba(168, 178, 194, 1.0),
    };
    colored_text(
        disk_color,
        match disk {
            Disk::Pending => t.disk[0],
            Disk::Defaults => t.disk[1],
            Disk::Synced => t.disk[2],
            Disk::Dirty => t.disk[3],
            Disk::Failed => t.disk[4],
        },
    );
}
