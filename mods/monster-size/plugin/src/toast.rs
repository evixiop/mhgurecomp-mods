//! 怪物体型超范围 / 固定体型任务弹出提醒（屏幕顶部居中浮层横幅，绘制于 ImGui 背景列表）。
//!
//! 实现风格与性能约束参考 `mods/quest-start-area/plugin/src/toast.rs`：
//! 仅在 `#[forge::imgui_free_render]` 绘制线程调用；字号按屏幕高度（相对 720p）与用户的
//! `toast_scale` 缩放并取整，淡出时只改透明度不改字号。

use alloc::format;
use alloc::string::String;
use core::ptr::null_mut;

use forge::sys::imgui::{
    ImDrawFlags, ImDrawList_AddRectFilled, ImDrawList_AddText_FontPtr, ImFont_CalcTextSizeA, ImGuiIO, ImVec2,
    igGetBackgroundDrawList_Nil, igGetFont,
};

use crate::font;
use crate::quest::LockKind;
use crate::species;
use crate::text;

/// 720p 基准下的浮层字号（像素）；1080p 下 100% 约 39 px，1440p 约 52 px。
pub const BASE_PX: f32 = 26.0;
const MIN_PX: f32 = 14.0;
const PAD_X_BASE: f32 = 16.0;
const PAD_Y_BASE: f32 = 10.0;
const GAP_BASE: f32 = 6.0;
const BAR_W_BASE: f32 = 6.0;
const ROUNDING_BASE: f32 = 6.0;
const TOP_MARGIN_BASE: f32 = 28.0;

pub const SCALE_MIN: i32 = 50;
pub const SCALE_MAX: i32 = 250;
pub const SCALE_DEFAULT: i32 = 100;

/// 各类提醒的显示时长（秒）。
const DURATION_PREVIEW: f32 = 3.0;
const DURATION_LOCKED: f32 = 5.5;
const DURATION_QUEST_UNAVAIL: f32 = 5.5;
const DURATION_OOR: f32 = 5.5;
const DURATION_BOTH: f32 = 6.5;
/// 末尾淡出时长（秒）。
const FADE_OUT: f32 = 0.6;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AlertKind {
    None,
    PreviewOk,
    LockedQuest,
    QuestUnavailable,
    QuestUnavailableAndLocked,
    OutOfRange,
    OutOfRangeAndLocked,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct AlertPayload {
    pub kind: AlertKind,
    /// 0 表示未接任务/通用配置检查；非 0 为当前任务 ID。
    pub quest_id: u32,
    /// 首个超范围 / 本任务无此体型项（`oor_em_type == 0` 表示通用常规范围 88-130% 检查）。
    pub oor_ordinal: u8,
    pub oor_em_type: u16,
    pub oor_target_pct: u16,
    pub oor_min: u8,
    pub oor_max: u8,
    /// 若为 `QuestUnavailable*`，保存触发槽位的 `scale_table` 与 `sub_type` 以便精确展示本任务区间/缺口。
    pub oor_scale_table: u8,
    pub oor_sub_type: u8,
    pub oor_count: u8,
    /// 首个固定体型槽位。
    pub lock_em_type: u16,
    pub lock_pct: u16,
    pub lock_kind: LockKind,
    pub lock_count: u8,
    pub lock_will_override: bool,
    pub records_gc: bool,
}

impl AlertPayload {
    pub const EMPTY: Self = Self {
        kind: AlertKind::None,
        quest_id: 0,
        oor_ordinal: 0,
        oor_em_type: 0,
        oor_target_pct: 0,
        oor_min: 88,
        oor_max: 130,
        oor_scale_table: 0,
        oor_sub_type: 0,
        oor_count: 0,
        lock_em_type: 0,
        lock_pct: 0,
        lock_kind: LockKind::Random,
        lock_count: 0,
        lock_will_override: false,
        records_gc: true,
    };

    pub const fn preview_ok() -> Self {
        let mut p = Self::EMPTY;
        p.kind = AlertKind::PreviewOk;
        p
    }

    #[inline]
    pub const fn is_warning(self) -> bool {
        matches!(
            self.kind,
            AlertKind::LockedQuest
                | AlertKind::QuestUnavailable
                | AlertKind::QuestUnavailableAndLocked
                | AlertKind::OutOfRange
                | AlertKind::OutOfRangeAndLocked
        )
    }
}

/// 浮层弹窗状态（仅在 ImGui 绘制线程读写）。
pub struct ToastState {
    pub remaining: f32,
    pub payload: AlertPayload,
}

impl ToastState {
    pub const fn new() -> Self {
        Self { remaining: 0.0, payload: AlertPayload::EMPTY }
    }

    pub fn show(&mut self, payload: AlertPayload) {
        self.payload = payload;
        self.remaining = match payload.kind {
            AlertKind::None => 0.0,
            AlertKind::PreviewOk => DURATION_PREVIEW,
            AlertKind::LockedQuest => DURATION_LOCKED,
            AlertKind::QuestUnavailable => DURATION_QUEST_UNAVAIL,
            AlertKind::OutOfRange => DURATION_OOR,
            AlertKind::QuestUnavailableAndLocked | AlertKind::OutOfRangeAndLocked => DURATION_BOTH,
        };
    }

    pub fn advance(&mut self, dt: f32) {
        if self.remaining > 0.0 {
            self.remaining = (self.remaining - dt).max(0.0);
        }
    }
}

/// 提醒严重度对应 RGB：预览绿、固定体型任务黄、本任务无此体型橙、超全任务合法范围红。
pub fn alert_rgb(kind: AlertKind) -> (u8, u8, u8) {
    match kind {
        AlertKind::PreviewOk | AlertKind::None => (95, 225, 130),
        AlertKind::LockedQuest => (250, 205, 70),
        AlertKind::QuestUnavailable | AlertKind::QuestUnavailableAndLocked => (255, 155, 55),
        AlertKind::OutOfRange | AlertKind::OutOfRangeAndLocked => (245, 90, 80),
    }
}

/// 格式化物种全任务合法区间（含孤立活动极值与野猪王 ×1.5 离散段，不把中段断层误显示为连续区间）。
pub fn format_global_legal(info: &species::SpeciesInfo, lang: usize) -> String {
    let t = text::TEXTS[lang];
    if info.extra_pct != 0 {
        if info.extra_pct < info.std_min {
            format!("{}%, {}-{}%", info.extra_pct, info.std_min, info.std_max)
        } else {
            format!("{}-{}%, {}%", info.std_min, info.std_max, info.extra_pct)
        }
    } else if info.has_x15() {
        format!("{}-{}%, 132-187% {}1.5", info.std_min, info.std_max, t.mult_sign)
    } else {
        format!("{}-{}%", info.legal_min, info.legal_max)
    }
}

/// 格式化单张随机表（含中段缺口或 ×1.5 / ×1.4 修饰）的本任务可选体型摘要。
pub fn format_quest_range(summary: species::YureRangeSummary, lang: usize) -> String {
    let t = text::TEXTS[lang];
    if summary.gap_start != 0 {
        let lo_end = summary.gap_start.saturating_sub(1);
        let hi_start = summary.gap_end.saturating_add(1);
        let gap_txt = if summary.gap_start == summary.gap_end {
            format!("{}%", summary.gap_start)
        } else {
            format!("{}-{}%", summary.gap_start, summary.gap_end)
        };
        format!(
            "{}-{}%, {}-{}%, {}{}",
            summary.min_pct, lo_end, hi_start, summary.max_pct, t.toast_no_gap_prefix, gap_txt
        )
    } else if summary.mult_x10 == 15 {
        format!("{}-{}% {}1.5", summary.min_pct, summary.max_pct, t.mult_sign)
    } else if summary.mult_x10 == 14 {
        format!("{}-{}% {}1.4", summary.min_pct, summary.max_pct, t.mult_sign)
    } else {
        format!("{}-{}%", summary.min_pct, summary.max_pct)
    }
}

fn species_name(em_type: u16, lang: usize) -> &'static str {
    let t = text::TEXTS[lang];
    match species::find(em_type) {
        Some(info) => {
            if lang == text::ZH {
                info.name_zh
            } else {
                info.name_en
            }
        }
        None => t.unknown_monster,
    }
}

fn lock_kind_tag(kind: LockKind, lang: usize) -> &'static str {
    let t = text::TEXTS[lang];
    match kind {
        LockKind::Hardcoded => t.lock_tag_hardcoded,
        LockKind::HuntAThon => t.lock_tag_huntathon,
        LockKind::Fixed | LockKind::Random => t.lock_tag_fixed,
    }
}

/// 格式化单条提醒的 2 行文本（供浮层弹窗与菜单告警复用）。
pub fn format_lines(p: AlertPayload, lang: usize) -> (String, String) {
    let t = text::TEXTS[lang];
    match p.kind {
        AlertKind::None | AlertKind::PreviewOk => {
            (String::from(t.toast_preview_title), String::from(t.toast_preview_detail))
        }
        AlertKind::OutOfRange => {
            let title = if p.records_gc {
                String::from(t.toast_oor_title_gc)
            } else {
                String::from(t.toast_oor_title_nogc)
            };
            let detail = format_oor_part(p, lang, true);
            (title, detail)
        }
        AlertKind::QuestUnavailable => {
            let title = String::from(t.toast_quest_unavail_title);
            let detail = format_quest_unavail_part(p, lang);
            (title, detail)
        }
        AlertKind::QuestUnavailableAndLocked => {
            let title = String::from(t.toast_quest_unavail_both_title);
            let detail = format!(
                "{} | {}",
                format_quest_unavail_part(p, lang),
                format_locked_part(p, lang, false)
            );
            (title, detail)
        }
        AlertKind::LockedQuest => {
            let title = if p.lock_will_override {
                String::from(t.toast_locked_override_title)
            } else {
                String::from(t.toast_locked_title)
            };
            let detail = format_locked_part(p, lang, true);
            (title, detail)
        }
        AlertKind::OutOfRangeAndLocked => {
            let title = String::from(t.toast_both_title);
            let detail = format!("{} | {}", format_oor_part(p, lang, false), format_locked_part(p, lang, false));
            (title, detail)
        }
    }
}

fn format_oor_part(p: AlertPayload, lang: usize, with_hint: bool) -> String {
    let t = text::TEXTS[lang];
    let more = if p.oor_count > 1 {
        format!(" (+{})", p.oor_count - 1)
    } else {
        String::new()
    };
    let core = if p.oor_em_type != 0 {
        let name = species_name(p.oor_em_type, lang);
        let range_txt = match species::find(p.oor_em_type) {
            Some(info) => format_global_legal(info, lang),
            None => format!("{}-{}%", p.oor_min, p.oor_max),
        };
        format!(
            "#{} {} {}{}% ({}{}){}",
            p.oor_ordinal + 1,
            name,
            t.toast_target_prefix,
            p.oor_target_pct,
            t.thresh_legal,
            range_txt,
            more
        )
    } else {
        format!(
            "{}#{} {}{}% ({}{}-{}%){}",
            t.toast_slot_prefix,
            p.oor_ordinal + 1,
            t.toast_target_prefix,
            p.oor_target_pct,
            t.toast_common_legal,
            p.oor_min,
            p.oor_max,
            more
        )
    };
    if with_hint {
        format!("{} | {}", core, t.toast_oor_hint)
    } else {
        core
    }
}

fn format_quest_unavail_part(p: AlertPayload, lang: usize) -> String {
    let t = text::TEXTS[lang];
    let name = species_name(p.oor_em_type, lang);
    let more = if p.oor_count > 1 {
        format!(" (+{})", p.oor_count - 1)
    } else {
        String::new()
    };
    let range_txt = match species::yure_summary(p.oor_scale_table, p.oor_em_type, p.oor_sub_type) {
        Some(sum) => format_quest_range(sum, lang),
        None => format!("{}-{}%", p.oor_min, p.oor_max),
    };
    format!(
        "#{} {} {}{}% ({}{}){}",
        p.oor_ordinal + 1,
        name,
        t.toast_target_prefix,
        p.oor_target_pct,
        t.toast_quest_range_prefix,
        range_txt,
        more
    )
}

fn format_locked_part(p: AlertPayload, lang: usize, with_qid: bool) -> String {
    let t = text::TEXTS[lang];
    let name = species_name(p.lock_em_type, lang);
    let tag = lock_kind_tag(p.lock_kind, lang);
    let more = if p.lock_count > 1 {
        format!(" (+{})", p.lock_count - 1)
    } else {
        String::new()
    };
    let boss = format!("{} {}% ({}){}", name, p.lock_pct, tag, more);
    if with_qid && p.quest_id != 0 {
        format!("Q{:07} | {}", p.quest_id, boss)
    } else {
        format!("{}{}", t.toast_locked_prefix, boss)
    }
}

/// 在屏幕顶部居中画 2 行浮层横幅（自动按屏幕分辨率与 `scale_pct` 缩放）。
pub fn draw(state: &ToastState, io: *mut ImGuiIO, want_zh: bool, scale_pct: u32) {
    if state.remaining <= 0.0 || io.is_null() || matches!(state.payload.kind, AlertKind::None) {
        return;
    }
    let (screen_w, screen_h) = unsafe { ((*io).DisplaySize.x, (*io).DisplaySize.y) };
    if !(screen_w >= 1.0 && screen_h >= 1.0) {
        return;
    }
    let list = unsafe { igGetBackgroundDrawList_Nil() };
    if list.is_null() {
        return;
    }

    let pushed = want_zh && font::push();
    let lang = if pushed { text::ZH } else { text::EN };
    let font_ptr = unsafe { igGetFont() };

    if !font_ptr.is_null() {
        let ui = (screen_h / 720.0).clamp(0.5, 4.0);
        let scale = (scale_pct.clamp(SCALE_MIN as u32, SCALE_MAX as u32) as f32) / 100.0;
        let unit = ui * scale;
        let px = whole(BASE_PX * unit).max(MIN_PX);
        let pad_x = whole(PAD_X_BASE * unit).max(8.0);
        let pad_y = whole(PAD_Y_BASE * unit).max(6.0);
        let gap = whole(GAP_BASE * unit).max(3.0);
        let bar_w = whole(BAR_W_BASE * unit).max(3.0);
        let rounding = whole(ROUNDING_BASE * unit).max(2.0);
        let shadow_off = whole(px / 14.0).max(1.0);
        let side_margin = whole(16.0 * ui).max(8.0);

        let (line1, line2) = format_lines(state.payload, lang);

        let alpha = (state.remaining / FADE_OUT).clamp(0.0, 1.0);
        let accent = alert_rgb(state.payload.kind);
        let bg_color = rgba(16, 18, 22, 0.86 * alpha);
        let bar_color = rgba(accent.0, accent.1, accent.2, alpha);
        let title_color = rgba(accent.0, accent.1, accent.2, alpha);
        let body_color = rgba(235, 240, 245, alpha);
        let shadow_color = rgba(0, 0, 0, 0.9 * alpha);

        let max_text_w = (screen_w - side_margin * 2.0 - pad_x * 2.0 - bar_w).max(64.0);
        let (w1, h1) = measure(font_ptr, px, max_text_w, &line1);
        let (w2, h2) = measure(font_ptr, px, max_text_w, &line2);
        let max_w = if w1 > w2 { w1 } else { w2 };

        let box_w = whole((max_w + pad_x * 2.0 + bar_w).min((screen_w - side_margin * 2.0).max(64.0)));
        let box_h = whole(pad_y * 2.0 + h1 + gap + h2);
        let x0 = whole(((screen_w - box_w) * 0.5).max(side_margin));
        let y0 = whole((TOP_MARGIN_BASE * ui).clamp(8.0, (screen_h - box_h).max(8.0)));

        unsafe {
            ImDrawList_AddRectFilled(
                list,
                ImVec2 { x: x0, y: y0 },
                ImVec2 { x: x0 + box_w, y: y0 + box_h },
                bg_color,
                rounding,
                ImDrawFlags::None,
            );
            ImDrawList_AddRectFilled(
                list,
                ImVec2 { x: x0, y: y0 },
                ImVec2 { x: x0 + bar_w, y: y0 + box_h },
                bar_color,
                0.0,
                ImDrawFlags::None,
            );
        }

        let tx = whole(x0 + bar_w + pad_x);
        draw_line(list, font_ptr, px, max_text_w, shadow_off, tx, y0 + pad_y, title_color, shadow_color, &line1);
        draw_line(
            list,
            font_ptr,
            px,
            max_text_w,
            shadow_off,
            tx,
            whole(y0 + pad_y + h1 + gap),
            body_color,
            shadow_color,
            &line2,
        );
    }

    font::pop(pushed);
}

fn measure(font: *mut forge::sys::imgui::ImFont, px: f32, wrap_w: f32, s: &str) -> (f32, f32) {
    let r = s.as_bytes().as_ptr_range();
    let sz = unsafe { ImFont_CalcTextSizeA(font, px, f32::MAX, wrap_w, r.start.cast(), r.end.cast(), null_mut()) };
    let w = if sz.x.is_finite() { sz.x } else { 0.0 };
    let h = if sz.y.is_finite() && sz.y >= px { sz.y } else { px };
    (w, h)
}

#[allow(clippy::too_many_arguments)]
fn draw_line(
    list: *mut forge::sys::imgui::ImDrawList,
    font: *mut forge::sys::imgui::ImFont,
    px: f32,
    wrap_w: f32,
    shadow_off: f32,
    x: f32,
    y: f32,
    color: u32,
    shadow: u32,
    s: &str,
) {
    let r = s.as_bytes().as_ptr_range();
    unsafe {
        ImDrawList_AddText_FontPtr(
            list,
            font,
            px,
            ImVec2 { x: x + shadow_off, y: y + shadow_off },
            shadow,
            r.start.cast(),
            r.end.cast(),
            wrap_w,
            core::ptr::null(),
        );
        ImDrawList_AddText_FontPtr(
            list,
            font,
            px,
            ImVec2 { x, y },
            color,
            r.start.cast(),
            r.end.cast(),
            wrap_w,
            core::ptr::null(),
        );
    }
}

fn whole(value: f32) -> f32 {
    if value >= 0.0 {
        (value + 0.5) as i32 as f32
    } else {
        (value - 0.5) as i32 as f32
    }
}

/// ImGui 的颜色格式为 `0xAABBGGRR`。
fn rgba(r: u8, g: u8, b: u8, alpha: f32) -> u32 {
    let a = (alpha.clamp(0.0, 1.0) * 255.0 + 0.5) as u32;
    (a << 24) | ((b as u32) << 16) | ((g as u32) << 8) | (r as u32)
}
