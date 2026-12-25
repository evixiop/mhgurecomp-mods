//! 机关蛙训练场右上角伤害统计浮窗 + 3D 部位受击框实时叠加层。
//!
//! 1. 伤害统计浮窗: 展示「上次伤害 [命中部位] / 总计 / 命中」, 仅在训练任务 0030109 且开启「伤害浮窗」时绘制。
//! 2. 3D 部位受击框预览: 零 Hook 直接读取 `sCamera` (`main+0x2126504`) 主视口 `view`/`proj` 矩阵,
//!    将 `sHit` 实时计算的 15 个真实世界球/胶囊受击框投影到背景绘制列表(位于菜单之下), 在展开「部位位置」
//!    面板或开启「显示受击框」时即时可见, 拖动 X/Y/Z/半径滑块即可肉眼确认头部与其他部位的准确落点。

use core::fmt::Write;
use core::ptr::null_mut;
use core::sync::atomic::Ordering::Relaxed;

use forge::sys::imgui::{
    ImDrawFlags, ImDrawList, ImDrawList_AddCircle, ImDrawList_AddCircleFilled, ImDrawList_AddLine,
    ImDrawList_AddRectFilled, ImDrawList_AddText_FontPtr, ImFont, ImFont_CalcTextSizeA, ImVec2,
    igGetBackgroundDrawList_Nil, igGetFont, igGetIO_Nil,
};

use crate::body::{self, WorldHurtbox};
use crate::font;
use crate::game;
use crate::hitzone::PART_COUNT;
use crate::mem;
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

/// 5 个部位受击框基础 RGB(以 `0x00BBGGRR` 存放, 按选中/非选中态分别叠加透明度):
/// 头部=亮青, 腹部=暖橙, 背壳=柔紫, 前肢=翠绿, 后肢=天蓝。
const PART_BGR: [u32; PART_COUNT] = [
    0x00FF_E840, // 0: 头部 (Cyan)
    0x0050_B4FF, // 1: 腹部 (Amber)
    0x00F0_88C8, // 2: 背壳 (Violet)
    0x0078_E068, // 3: 前肢 (Green)
    0x00FF_A860, // 4: 后肢 (Sky Blue)
];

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
        || practice::TRACKED_ENEMY.load(Relaxed) == 0
        || !practice::PLAYER_ACTIVE.load(Relaxed)
    {
        return;
    }

    let want_hud = practice::SHOW_HUD.load(Relaxed);
    let want_boxes = body::SHOW_HURTBOXES.load(Relaxed) || body::POS_PANEL_OPEN.load(Relaxed);
    if !want_hud && !want_boxes {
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
        let t = text::TEXTS[lang];
        if want_boxes {
            draw_hurtboxes(list, font_ptr, screen_w, screen_h, t);
        }
        if want_hud {
            draw_damage_hud(list, font_ptr, screen_w, screen_h, t);
        }
    }
    font::pop(pushed);
}

fn draw_damage_hud(list: *mut ImDrawList, font_ptr: *mut ImFont, screen_w: f32, screen_h: f32, t: &text::Text) {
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
    let last_part = practice::LAST_HIT_PART.load(Relaxed) as usize;
    let total = practice::TOTAL_DAMAGE.load(Relaxed);
    let hits = practice::HIT_COUNT.load(Relaxed);

    let mut line1 = LineBuf::new();
    if last > 0 && last_part < PART_COUNT {
        let _ = write!(line1, "{}  {}  [{}]", t.hud_last_hit, last, t.part_names[last_part]);
    } else {
        let _ = write!(line1, "{}  {}", t.hud_last_hit, last);
    }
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
    draw_text_shadow(list, font_ptr, px, x + pad_x, y + pad_y, shadow_off, COLOR_TEXT, line1.as_str());
    draw_text_shadow(list, font_ptr, px, x + pad_x, y + pad_y + px + gap, shadow_off, COLOR_TEXT, line2.as_str());
}

// --- 零 Hook 3D 部位受击框叠加层(直读 sCamera 主视口 + sHit 世界坐标快照) ---

struct MainCamera {
    vp: [f32; 16],
    right: [f32; 3],
}

fn read_main_camera(base: u32) -> Option<MainCamera> {
    let cam_mgr = game::read_ptr(base, game::GLOBAL_CAMERA);
    if cam_mgr == 0 {
        return None;
    }
    let want_vtable = base.wrapping_add(game::MAIN_CAMERA_VTABLE);
    for i in 0..game::CAMERA_VP_COUNT {
        let slot = cam_mgr.wrapping_add(i * game::CAMERA_VP_STRIDE);
        if game::read_u8(slot + game::CAMERA_SLOT_ACTIVE_OFF).unwrap_or(0) == 0
            || game::read_u8(slot + game::CAMERA_SLOT_HIDDEN_OFF) != Some(0)
        {
            continue;
        }
        let vp_obj = slot.wrapping_add(game::CAMERA_SLOT_VP_OFF);
        let Some(cam_obj) = game::read_u32(vp_obj + game::VP_CAMERA_OFF) else {
            continue;
        };
        if cam_obj == 0 || game::read_u32(cam_obj) != Some(want_vtable) {
            continue;
        }
        if !mem::mapped_integer(vp_obj + game::VP_VIEW_OFF, 128, false) {
            return None;
        }
        let mut view = [0.0f32; 16];
        let mut proj = [0.0f32; 16];
        for idx in 0..16 {
            view[idx] = game::read_f32(vp_obj + game::VP_VIEW_OFF + (idx as u32) * 4)?;
            proj[idx] = game::read_f32(vp_obj + game::VP_PROJ_OFF + (idx as u32) * 4)?;
        }
        let vp = mat4_mul(&view, &proj);
        if vp.iter().any(|v| !v.is_finite()) {
            return None;
        }
        // 相机右方向在 view 矩阵第 0 列 (row-vector 约定: [view[0], view[4], view[8]])
        let right = [view[0], view[4], view[8]];
        return Some(MainCamera { vp, right });
    }
    None
}

fn mat4_mul(a: &[f32; 16], b: &[f32; 16]) -> [f32; 16] {
    let mut out = [0.0f32; 16];
    for r in 0..4 {
        for c in 0..4 {
            let mut sum = 0.0;
            for k in 0..4 {
                sum += a[r * 4 + k] * b[k * 4 + c];
            }
            out[r * 4 + c] = sum;
        }
    }
    out
}

impl MainCamera {
    fn project(&self, p: [f32; 3], sw: f32, sh: f32) -> Option<(f32, f32)> {
        let m = &self.vp;
        let w = p[0] * m[3] + p[1] * m[7] + p[2] * m[11] + m[15];
        if !(w > 1.0e-3) {
            return None;
        }
        let x = (p[0] * m[0] + p[1] * m[4] + p[2] * m[8] + m[12]) / w;
        let y = (p[0] * m[1] + p[1] * m[5] + p[2] * m[9] + m[13]) / w;
        if !(x.abs() < 2.2 && y.abs() < 2.2) {
            return None;
        }
        Some(((0.5 + x * 0.5) * sw, (0.5 - y * 0.5) * sh))
    }

    fn screen_radius(&self, center: [f32; 3], world_rad: f32, center_px: (f32, f32), sw: f32, sh: f32) -> f32 {
        let edge = [
            center[0] + self.right[0] * world_rad,
            center[1] + self.right[1] * world_rad,
            center[2] + self.right[2] * world_rad,
        ];
        let Some(ep) = self.project(edge, sw, sh) else {
            return 0.0;
        };
        let dx = ep.0 - center_px.0;
        let dy = ep.1 - center_px.1;
        sqrt_approx(dx * dx + dy * dy).clamp(3.0, sh * 0.65)
    }
}

fn draw_hurtboxes(list: *mut ImDrawList, font_ptr: *mut ImFont, sw: f32, sh: f32, t: &text::Text) {
    let base = practice::BASE.load(Relaxed);
    let Some(cam) = read_main_camera(base) else {
        return;
    };
    let mut boxes = [WorldHurtbox::empty(); 16];
    let count = body::read_world_hurtboxes(&mut boxes);
    if count == 0 {
        return;
    }

    let menu_preview = body::POS_PANEL_OPEN.load(Relaxed);
    let selected = (body::PREVIEW_PART.load(Relaxed) as usize).min(PART_COUNT - 1);
    let ui = (sh / 720.0).clamp(0.5, 4.0);
    let label_px = whole(14.0 * ui).max(10.0);

    // 记录每个部位第一个成功投影的中心, 最后叠加一次部位文字标签(避免胶囊重复叠字)
    let mut label_pos: [Option<(f32, f32)>; PART_COUNT] = [None; PART_COUNT];

    // 先画非选中部位, 再画当前选中部位(保证选中高亮永远在最上层)
    for pass in 0..2 {
        for b in boxes.iter().take(count) {
            let p = b.part as usize;
            if p >= PART_COUNT {
                continue;
            }
            let is_sel = menu_preview && p == selected;
            if (pass == 0 && is_sel) || (pass == 1 && !is_sel) {
                continue;
            }

            let bgr = PART_BGR[p];
            let (stroke, fill, thick) = if is_sel {
                (0xF000_0000 | bgr, 0x2A00_0000 | bgr, 2.4 * ui)
            } else if menu_preview {
                (0x6600_0000 | bgr, 0x1000_0000 | bgr, 1.2 * ui)
            } else {
                (0xB800_0000 | bgr, 0x1C00_0000 | bgr, 1.6 * ui)
            };

            let Some(s1) = cam.project(b.p1, sw, sh) else {
                continue;
            };
            let r1 = cam.screen_radius(b.p1, b.rad, s1, sw, sh);
            if r1 <= 1.0 {
                continue;
            }

            if b.shape == 2 {
                if let Some(s2) = cam.project(b.p2, sw, sh) {
                    let r2 = cam.screen_radius(b.p2, b.rad, s2, sw, sh).max(3.0);
                    unsafe {
                        ImDrawList_AddCircleFilled(list, ImVec2 { x: s1.0, y: s1.1 }, r1, fill, 24);
                        ImDrawList_AddCircleFilled(list, ImVec2 { x: s2.0, y: s2.1 }, r2, fill, 24);
                        ImDrawList_AddCircle(list, ImVec2 { x: s1.0, y: s1.1 }, r1, stroke, 24, thick);
                        ImDrawList_AddCircle(list, ImVec2 { x: s2.0, y: s2.1 }, r2, stroke, 24, thick);
                    }
                    let dx = s2.0 - s1.0;
                    let dy = s2.1 - s1.1;
                    let len = sqrt_approx(dx * dx + dy * dy);
                    if len > 2.0 {
                        let nx = -dy / len;
                        let ny = dx / len;
                        unsafe {
                            ImDrawList_AddLine(
                                list,
                                ImVec2 { x: s1.0 + nx * r1, y: s1.1 + ny * r1 },
                                ImVec2 { x: s2.0 + nx * r2, y: s2.1 + ny * r2 },
                                stroke,
                                thick,
                            );
                            ImDrawList_AddLine(
                                list,
                                ImVec2 { x: s1.0 - nx * r1, y: s1.1 - ny * r1 },
                                ImVec2 { x: s2.0 - nx * r2, y: s2.1 - ny * r2 },
                                stroke,
                                thick,
                            );
                        }
                    }
                    if label_pos[p].is_none() {
                        label_pos[p] = Some(((s1.0 + s2.0) * 0.5, (s1.1 + s2.1) * 0.5));
                    }
                } else {
                    unsafe {
                        ImDrawList_AddCircleFilled(list, ImVec2 { x: s1.0, y: s1.1 }, r1, fill, 24);
                        ImDrawList_AddCircle(list, ImVec2 { x: s1.0, y: s1.1 }, r1, stroke, 24, thick);
                    }
                    if label_pos[p].is_none() {
                        label_pos[p] = Some(s1);
                    }
                }
            } else {
                unsafe {
                    ImDrawList_AddCircleFilled(list, ImVec2 { x: s1.0, y: s1.1 }, r1, fill, 24);
                    ImDrawList_AddCircle(list, ImVec2 { x: s1.0, y: s1.1 }, r1, stroke, 24, thick);
                }
                if label_pos[p].is_none() {
                    label_pos[p] = Some(s1);
                }
            }
        }
    }

    // 部位文字标签: 展开「部位位置」时显示选中部位与头部, 常驻开启时显示全部 5 部位
    let shadow_off = whole(label_px / 14.0).max(1.0);
    for (p, pos) in label_pos.iter().enumerate() {
        let Some((cx, cy)) = *pos else {
            continue;
        };
        if menu_preview && p != selected && p != 0 {
            continue;
        }
        let name = t.part_names[p];
        let w = measure(font_ptr, label_px, name);
        let col = 0xFF00_0000 | PART_BGR[p];
        draw_text_shadow(
            list,
            font_ptr,
            label_px,
            whole(cx - w * 0.5),
            whole(cy - label_px * 0.5),
            shadow_off,
            col,
            name,
        );
    }
}

fn draw_text_shadow(
    list: *mut ImDrawList,
    font_ptr: *mut ImFont,
    px: f32,
    x: f32,
    y: f32,
    off: f32,
    color: u32,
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
            color,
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

fn sqrt_approx(v: f32) -> f32 {
    if !(v > 0.0) || !v.is_finite() {
        return 0.0;
    }
    let mut x = f32::from_bits((v.to_bits() >> 1) + 0x1FC0_0000);
    for _ in 0..3 {
        x = 0.5 * (x + v / x);
    }
    x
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
