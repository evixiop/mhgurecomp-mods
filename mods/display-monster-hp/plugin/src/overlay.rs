//! 悬浮窗: 每只大型怪物一行 `Monster N   当前 / 最大  百分比`, 下面一条血条。
//!
//! 画在背景绘制列表上(Forge 菜单在它上面), 只用 Forge 当前的字体(拉丁字形, 文本都是 ASCII)。
//! 字号只随用户的 Scale 设置变化, 不做逐帧动画(见 custom-damage-text/docs/PERFORMANCE.md)。

use core::ptr::null_mut;

use forge::sys::imgui::{
    ImDrawFlags, ImDrawList, ImDrawList_AddRectFilled, ImDrawList_AddText_FontPtr, ImFont, ImFont_CalcTextSizeA,
    ImVec2, igGetBackgroundDrawList_Nil, igGetFont, igGetIO_Nil,
};

use crate::Monster;
use crate::text::{self, Line};

pub struct Style {
    /// 左上角位置, 屏幕宽 / 高的比例(0..=1)。
    pub x: f32,
    pub y: f32,
    pub scale: f32,
    pub bar: bool,
    pub percent: bool,
    pub background: bool,
}

/// 1280x720 基准下的尺寸(像素)。
const FONT_PX: f32 = 15.0;
const MIN_WIDTH: f32 = 250.0;
const PAD: f32 = 6.0;
const GAP: f32 = 5.0;
/// 左侧 `Monster N` 与右侧血量文本之间的最小水平间隔(1280x720 基准)。
const COL_GAP: f32 = 24.0;
const BAR_PX: f32 = 5.0;

pub fn draw(monsters: &[Monster], style: &Style) {
    if monsters.is_empty() {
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
    let font = unsafe { igGetFont() };
    if list.is_null() || font.is_null() {
        return;
    }

    let ui = (screen_h / 720.0).clamp(0.5, 4.0) * style.scale.clamp(0.5, 3.0);
    let px = whole(FONT_PX * ui).max(8.0);
    let pad = whole(PAD * ui).max(2.0);
    let gap = whole(GAP * ui).max(2.0);
    let col_gap = whole(COL_GAP * ui).max(4.0);
    let bar = if style.bar { whole(BAR_PX * ui).max(2.0) } else { 0.0 };
    let bar_gap = if style.bar { whole(2.0 * ui).max(1.0) } else { 0.0 };
    let pen = Pen { list, font, px };

    let mut line = Line::new();
    let mut inner_width = (whole(MIN_WIDTH * ui) - pad * 2.0).max(0.0);
    for (index, monster) in monsters.iter().enumerate() {
        format_label(&mut line, index + 1);
        let left_w = pen.measure(line.as_str());

        format_hp(&mut line, monster, style.percent);
        let mut right_w = pen.measure(line.as_str());
        if monster.hp != monster.max {
            // 按满血宽度预留空间, 避免掉血后位数减少导致面板和血条跟着抖动。
            let full = Monster { hp: monster.max, max: monster.max };
            format_hp(&mut line, &full, style.percent);
            right_w = right_w.max(pen.measure(line.as_str()));
        }

        inner_width = inner_width.max(ceil_px(left_w) + col_gap + ceil_px(right_w));
    }

    let width = whole((inner_width + pad * 2.0).min(screen_w));
    let row = px + bar_gap + bar;
    let count = monsters.len() as f32;
    let height = pad * 2.0 + row * count + gap * (count - 1.0);

    let left = whole((style.x * screen_w).clamp(0.0, (screen_w - width).max(0.0)));
    let top = whole((style.y * screen_h).clamp(0.0, (screen_h - height).max(0.0)));

    if style.background {
        pen.rect((left, top), (left + width, top + height), rgba(0, 0, 0, 0.45), pad * 0.5);
    }

    let inner_left = left + pad;
    let inner_right = left + width - pad;
    for (index, monster) in monsters.iter().enumerate() {
        let y = top + pad + index as f32 * (row + gap);
        let ratio = text::permille(monster) as f32 / 1000.0;
        let (r, g, b) = tone(ratio);

        format_label(&mut line, index + 1);
        let left_w = pen.measure(line.as_str());
        pen.text((inner_left, y), rgba(255, 255, 255, 1.0), line.as_str());

        format_hp(&mut line, monster, style.percent);
        let right_text = line.as_str();
        let right_w = pen.measure(right_text);
        let right_x = (inner_right - ceil_px(right_w)).max(inner_left + ceil_px(left_w) + col_gap);
        pen.text((right_x, y), rgba(r, g, b, 1.0), right_text);

        if style.bar {
            let bar_top = y + px + bar_gap;
            let bar_w = inner_right - inner_left;
            pen.rect((inner_left, bar_top), (inner_right, bar_top + bar), rgba(40, 40, 40, 0.85), 0.0);
            let fill = whole(bar_w * ratio.clamp(0.0, 1.0));
            if fill > 0.0 {
                pen.rect((inner_left, bar_top), (inner_left + fill, bar_top + bar), rgba(r, g, b, 1.0), 0.0);
            }
        }
    }
}

fn format_label(line: &mut Line, ordinal: usize) {
    line.clear();
    let _ = core::fmt::Write::write_fmt(line, format_args!("Monster {}", ordinal));
}

fn format_hp(line: &mut Line, monster: &Monster, show_percent: bool) {
    line.clear();
    text::numbers(line, monster);
    if show_percent {
        let _ = core::fmt::Write::write_str(line, "  ");
        text::percent(line, monster);
    }
}

/// 血量越低越红: >50% 绿, >25% 黄, 其余红。
fn tone(ratio: f32) -> (u8, u8, u8) {
    if ratio > 0.5 {
        (110, 220, 110)
    } else if ratio > 0.25 {
        (245, 205, 70)
    } else {
        (240, 80, 64)
    }
}

struct Pen {
    list: *mut ImDrawList,
    font: *mut ImFont,
    px: f32,
}

impl Pen {
    /// 先画 1 像素黑色阴影再画本色, 浅色背景上也看得清。
    fn text(&self, at: (f32, f32), color: u32, text: &str) {
        let shadow = rgba(0, 0, 0, 0.9);
        let reach = whole(self.px / 15.0).max(1.0);
        self.raw((at.0 + reach, at.1 + reach), shadow, text);
        self.raw(at, color, text);
    }

    fn raw(&self, at: (f32, f32), color: u32, text: &str) {
        let range = text.as_bytes().as_ptr_range();
        unsafe {
            ImDrawList_AddText_FontPtr(
                self.list,
                self.font,
                self.px,
                ImVec2 { x: at.0, y: at.1 },
                color,
                range.start.cast(),
                range.end.cast(),
                0.0,
                core::ptr::null(),
            );
        }
    }

    fn rect(&self, min: (f32, f32), max: (f32, f32), color: u32, rounding: f32) {
        unsafe {
            ImDrawList_AddRectFilled(
                self.list,
                ImVec2 { x: min.0, y: min.1 },
                ImVec2 { x: max.0, y: max.1 },
                color,
                rounding,
                ImDrawFlags::None,
            );
        }
    }

    fn measure(&self, text: &str) -> f32 {
        let range = text.as_bytes().as_ptr_range();
        let size = unsafe {
            ImFont_CalcTextSizeA(self.font, self.px, f32::MAX, 0.0, range.start.cast(), range.end.cast(), null_mut())
        };
        if size.x.is_finite() && size.x > 0.0 { size.x } else { 0.0 }
    }
}

/// 四舍五入到整数像素(`core` 里没有 `round`)。
fn whole(value: f32) -> f32 {
    if value >= 0.0 { (value + 0.5) as i32 as f32 } else { (value - 0.5) as i32 as f32 }
}

/// 向上取整到非负整数像素(`core` 里没有 `ceil`)。
fn ceil_px(value: f32) -> f32 {
    if !(value > 0.0) {
        return 0.0;
    }
    let floor = value as i32 as f32;
    if value > floor { floor + 1.0 } else { floor }
}

/// ImGui 的颜色是 `0xAABBGGRR`。
fn rgba(r: u8, g: u8, b: u8, alpha: f32) -> u32 {
    let a = (alpha.clamp(0.0, 1.0) * 255.0 + 0.5) as u32;
    a << 24 | (b as u32) << 16 | (g as u32) << 8 | r as u32
}
