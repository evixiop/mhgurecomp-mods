//! 接任务即时浮层提示（屏幕顶部居中横幅，绘制于 ImGui 背景列表）。
//!
//! 仅在 `#[forge::imgui_free_render]` 绘制线程调用；字号按屏幕高度（相对 720p）与用户的
//! `toast_scale` 缩放并取整，淡出时只改透明度不改字号（见 `mods/custom-damage-text/docs/PERFORMANCE.md`）。

use alloc::format;
use alloc::string::String;
use core::ptr::null_mut;

use forge::sys::imgui::{
    ImDrawFlags, ImDrawList_AddRectFilled, ImDrawList_AddText_FontPtr, ImFont_CalcTextSizeA, ImGuiIO, ImVec2,
    igGetBackgroundDrawList_Nil, igGetFont,
};

use crate::areas::{self, SkipReason, Verdict};
use crate::font;
use crate::quest::QuestInfo;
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

/// 各类结论的显示时长（秒）。
const DURATION_OK: f32 = 3.5;
const DURATION_CAUTION: f32 = 5.5;
const DURATION_ERROR: f32 = 4.0;
const DURATION_PREVIEW: f32 = 3.0;
/// 末尾淡出时长（秒）。
const FADE_OUT: f32 = 0.6;

/// 单条浮层提示的状态（仅在绘制线程读写）。
pub struct ToastState {
    pub seen_seq: u32,
    pub seen_preview_seq: u32,
    pub remaining: f32,
    pub quest: QuestInfo,
    pub target_area: u32,
    pub verdict: Verdict,
}

impl ToastState {
    pub const fn new() -> Self {
        Self {
            seen_seq: 0,
            seen_preview_seq: 0,
            remaining: 0.0,
            quest: QuestInfo {
                quest_id: 0,
                raw_map: 0,
                area_type: 0,
            },
            target_area: 0,
            verdict: Verdict::Reachable,
        }
    }

    pub fn show(&mut self, quest: QuestInfo, target_area: u32, verdict: Verdict) {
        self.quest = quest;
        self.target_area = target_area;
        self.verdict = verdict;
        self.remaining = match verdict {
            Verdict::Reachable => DURATION_OK,
            Verdict::Caution(_) | Verdict::Skipped(SkipReason::Type2Disabled) => DURATION_CAUTION,
            Verdict::Skipped(_) => DURATION_ERROR,
        };
    }

    pub fn show_preview(&mut self, quest: QuestInfo, target_area: u32, verdict: Verdict) {
        self.quest = quest;
        self.target_area = target_area;
        self.verdict = verdict;
        self.remaining = DURATION_PREVIEW;
    }

    pub fn advance(&mut self, dt: f32) {
        if self.remaining > 0.0 {
            self.remaining = (self.remaining - dt).max(0.0);
        }
    }
}

/// 格式化地图与有效区域摘要（供浮层与 Forge 菜单共用）。
pub fn format_map_summary(quest: QuestInfo, lang: usize) -> String {
    let t = text::TEXTS[lang];
    let map = areas::map_index(quest.raw_map);
    let name = text::map_name(lang, map);
    let time = if areas::is_night(quest.raw_map) { t.night } else { t.day };
    let limit = map.and_then(areas::area_limit);
    let (sep_open, sep_close, sep_mid) = if lang == text::ZH {
        ("（", "）", " | ")
    } else {
        (" (", ")", " | ")
    };
    let mut out = match limit {
        Some(max) => format!("{}{}{}{}{}{}{}", name, sep_open, time, sep_close, sep_mid, t.valid_range_prefix, max),
        None => format!("{}{}{}{}", name, sep_open, time, sep_close),
    };
    if quest.area_type == 2 {
        out.push_str(sep_mid);
        out.push_str(t.type2_tag);
    }
    out
}

/// 在屏幕顶部居中画 2 行浮层横幅（自动按屏幕分辨率与 `scale_pct` 缩放）。
pub fn draw(state: &ToastState, io: *mut ImGuiIO, want_zh: bool, scale_pct: u32) {
    if state.remaining <= 0.0 || io.is_null() {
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
        let scale = (scale_pct.clamp(50, 250) as f32) / 100.0;
        let unit = ui * scale;
        let px = whole(BASE_PX * unit).max(MIN_PX);
        let pad_x = whole(PAD_X_BASE * unit).max(8.0);
        let pad_y = whole(PAD_Y_BASE * unit).max(6.0);
        let gap = whole(GAP_BASE * unit).max(3.0);
        let bar_w = whole(BAR_W_BASE * unit).max(3.0);
        let rounding = whole(ROUNDING_BASE * unit).max(2.0);
        let shadow_off = whole(px / 14.0).max(1.0);
        let side_margin = whole(16.0 * ui).max(8.0);

        let t = text::TEXTS[lang];
        let colon = if lang == text::ZH { "：" } else { ": " };
        let line1 = format!(
            "{}{}{}{}",
            t.toast_area_prefix,
            state.target_area,
            colon,
            text::verdict_label(t, state.verdict)
        );
        let summary = format_map_summary(state.quest, lang);
        let line2 = match text::verdict_detail(t, state.verdict) {
            Some(detail) => format!("{} | {}", summary, detail),
            None => summary,
        };

        let alpha = (state.remaining / FADE_OUT).clamp(0.0, 1.0);
        let accent = verdict_rgb(state.verdict);
        let bg_color = rgba(16, 18, 22, 0.84 * alpha);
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

/// 判定结果对应 RGB：正常绿、注意/类型2跳过黄、不可达红。
pub fn verdict_rgb(verdict: Verdict) -> (u8, u8, u8) {
    match verdict {
        Verdict::Reachable => (95, 225, 130),
        Verdict::Caution(_) | Verdict::Skipped(SkipReason::Type2Disabled) => (250, 205, 70),
        Verdict::Skipped(_) => (245, 90, 80),
    }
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
            ImVec2 {
                x: x + shadow_off,
                y: y + shadow_off,
            },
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
