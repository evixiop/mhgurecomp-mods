//! 机关蛙训练场右上角伤害统计浮窗。
//!
//! 仅在训练任务 0030109 中存在激活的机关蛙与本地猎人、且菜单开启「伤害浮窗」时绘制。
//! 画在背景绘制列表上(位于 Forge 菜单之下), 字号固定由分辨率与 HUD 缩放决定, 不做逐帧字号变化。

use core::fmt::Write;
use core::ptr::null_mut;
use core::sync::atomic::Ordering::Relaxed;

use forge::sys::imgui::{
    ImDrawFlags, ImDrawList, ImDrawList_AddRectFilled, ImDrawList_AddText_FontPtr, ImFont, ImFont_CalcTextSizeA,
    ImVec2, igGetBackgroundDrawList_Nil, igGetFont, igGetIO_Nil,
};

use crate::font;
use crate::practice;
use crate::text;

const BASE_FONT_PX: f32 = 15.0;
const BASE_PAD_X: f32 = 10.0;
const BASE_PAD_Y: f32 = 7.0;
const BASE_LINE_GAP: f32 = 4.0;
const BASE_MIN_W: f32 = 214.0;
const BASE_MARGIN_RIGHT: f32 = 20.0;
const BASE_TOP_Y: f32 = 110.0;
const BASE_ROUNDING: f32 = 5.0;

/// 背景色 `0xE0140F0A` 与暖浅色字 `0xFFBDEAF7` (与原版训练场视觉风格一致, ImGui 颜色为 ABGR)。
const COLOR_BG: u32 = 0xE014_0F0A;
const COLOR_TEXT: u32 = 0xFFBD_EAF7;
const COLOR_SHADOW: u32 = 0xE600_0000;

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

pub fn draw(lang_setting: usize) {
    if !practice::READY.load(Relaxed)
        || !practice::SHOW_HUD.load(Relaxed)
        || practice::TRACKED_ENEMY.load(Relaxed) == 0
        || !practice::PLAYER_ACTIVE.load(Relaxed)
    {
        return;
    }

    let io = unsafe { igGetIO_Nil() };
    if io.is_null() {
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

    let pushed = lang_setting == text::ZH && font::push();
    let lang = if pushed { text::ZH } else { text::EN };
    let font_ptr = unsafe { igGetFont() };
    if !font_ptr.is_null() {
        draw_inner(list, font_ptr, screen_w, screen_h, text::TEXTS[lang]);
    }
    font::pop(pushed);
}

fn draw_inner(list: *mut ImDrawList, font_ptr: *mut ImFont, screen_w: f32, screen_h: f32, t: &text::Text) {
    let scale_pct = (practice::HUD_SCALE.load(Relaxed) as i32)
        .clamp(practice::HUD_SCALE_MIN, practice::HUD_SCALE_MAX) as f32
        / 100.0;
    let ui = (screen_h / 720.0).clamp(0.5, 4.0) * scale_pct;

    let px = whole(BASE_FONT_PX * ui).max(10.0);
    let pad_x = whole(BASE_PAD_X * ui).max(4.0);
    let pad_y = whole(BASE_PAD_Y * ui).max(3.0);
    let gap = whole(BASE_LINE_GAP * ui).max(2.0);
    let rounding = whole(BASE_ROUNDING * ui).max(2.0);

    let last = practice::LAST_HIT.load(Relaxed);
    let total = practice::TOTAL_DAMAGE.load(Relaxed);
    let hits = practice::HIT_COUNT.load(Relaxed);

    let mut line1 = LineBuf::new();
    let _ = write!(line1, "{}  {}", t.hud_last_hit, last);
    let mut line2 = LineBuf::new();
    let _ = write!(line2, "{}  {}     {}  {}", t.hud_total, total, t.hud_hits, hits);

    let w1 = measure(font_ptr, px, line1.as_str());
    let w2 = measure(font_ptr, px, line2.as_str());
    let text_w = if w1 > w2 { w1 } else { w2 };

    let min_w = whole(BASE_MIN_W * ui);
    let box_w = whole((ceil_px(text_w) + pad_x * 2.0).max(min_w)).min(screen_w);
    let box_h = whole(pad_y * 2.0 + px * 2.0 + gap);

    let margin_r = whole(BASE_MARGIN_RIGHT * (screen_h / 720.0).clamp(0.5, 4.0));
    let x = whole((screen_w - box_w - margin_r).max(8.0));
    let y = whole(BASE_TOP_Y * (screen_h / 720.0).clamp(0.5, 4.0)).min((screen_h - box_h).max(0.0));

    unsafe {
        ImDrawList_AddRectFilled(
            list,
            ImVec2 { x, y },
            ImVec2 { x: x + box_w, y: y + box_h },
            COLOR_BG,
            rounding,
            ImDrawFlags::None,
        );
    }

    let shadow_off = whole(px / 15.0).max(1.0);
    draw_text_shadow(list, font_ptr, px, x + pad_x, y + pad_y, shadow_off, line1.as_str());
    draw_text_shadow(list, font_ptr, px, x + pad_x, y + pad_y + px + gap, shadow_off, line2.as_str());
}

fn draw_text_shadow(
    list: *mut ImDrawList,
    font_ptr: *mut ImFont,
    px: f32,
    x: f32,
    y: f32,
    off: f32,
    s: &str,
) {
    let range = s.as_bytes().as_ptr_range();
    unsafe {
        ImDrawList_AddText_FontPtr(
            list,
            font_ptr,
            px,
            ImVec2 { x: x + off, y: y + off },
            COLOR_SHADOW,
            range.start.cast(),
            range.end.cast(),
            0.0,
            core::ptr::null(),
        );
        ImDrawList_AddText_FontPtr(
            list,
            font_ptr,
            px,
            ImVec2 { x, y },
            COLOR_TEXT,
            range.start.cast(),
            range.end.cast(),
            0.0,
            core::ptr::null(),
        );
    }
}

fn measure(font_ptr: *mut ImFont, px: f32, s: &str) -> f32 {
    let range = s.as_bytes().as_ptr_range();
    let sz = unsafe {
        ImFont_CalcTextSizeA(font_ptr, px, f32::MAX, 0.0, range.start.cast(), range.end.cast(), null_mut())
    };
    if sz.x.is_finite() && sz.x > 0.0 { sz.x } else { 0.0 }
}

fn whole(v: f32) -> f32 {
    if v >= 0.0 { (v + 0.5) as i32 as f32 } else { (v - 0.5) as i32 as f32 }
}

fn ceil_px(v: f32) -> f32 {
    if !(v > 0.0) {
        return 0.0;
    }
    let f = v as i32 as f32;
    if v > f { f + 1.0 } else { f }
}
