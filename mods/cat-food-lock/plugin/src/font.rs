//! Forge 菜单里的中文显示。
//!
//! Forge 加载器只给 ImGui 装一只拉丁字体(`app:/nativeNX/forge/fonts/Roboto-Medium.ttf`,
//! 896 个字形, 没有中日韩), 所以中文预设名要靠插件自带字体:
//!
//! ```text
//! app:/nativeNX/catfood/catfood-cjk.ttf
//! ```
//!
//! 注意两点, 否则文字会变成乱码:
//!
//! * 字体必须是 TrueType 轮廓(`glyf`)。stb_truetype 画不出 Noto 那种 CID-keyed CFF。
//! * 加载只能用 `ImFont::load(path)`(ImGui 默认配置 + 按需烘焙)。自己传
//!   `ImFontConfig`/`GlyphRanges` 时, 绑定结构与加载器里的 ImGui 对不上会让范围表被
//!   误读成空, 每个字退化成 notdef 方框(`AdvanceX = 0`、包围盒全都一样)。
//!
//! `custom-damage-text` 加载日文字体走的也是 `load()`。
//!
//! 字体文件缺失时调用方退回 `P0 - preset`, 不会画出乱码。
//!
//! 中文菜单(`text.rs` 的中文表)也用这只字体: 它是 ASCII + GB2312 全集, 菜单用到的字都在里面,
//! 不再另做子集、也不再装第二只字体。菜单在 [`push_menu`] / [`pop`] 之间画中文表;
//! 字体缺失或还没进图集时 [`push_menu`] 返回 false, 菜单改画英文表。

use core::ffi::{c_void, CStr};
use core::sync::atomic::{AtomicBool, Ordering::Relaxed};

use forge::imgui::{self, ImFont};
use forge::log::prelude::*;
use forge::sys::imgui::{igGetStyle, igSetCurrentContext};

/// 插件 romfs 里的中文字体(TrueType 轮廓)。
const FONT_PATH: &CStr = c"app:/nativeNX/catfood/catfood-cjk.ttf";
/// 拿不到 Forge 菜单字号时的兜底值。
const FALLBACK_SIZE: f32 = 15.0;

static mut FONT: Option<ImFont> = None;
/// 装载时的菜单基准字号(ImGui 1.92 的 `PushFont` 要显式给)。
static mut SIZE: f32 = 0.0;
/// 图集重建完成的帧号; 在此之前新字体还没有字形, 先用 ASCII 标签顶着。
static mut READY_FRAME: i32 = 0;
/// `init` 已经跑过(区分"还没初始化"和"字体文件缺失")。
static INITIALIZED: AtomicBool = AtomicBool::new(false);

/// 由 `forge_onImGuiInit` 调用: 设置 ImGui 上下文后装中文字体。
pub fn init(ctx: *mut c_void) {
    unsafe { igSetCurrentContext(ctx.cast()) };

    let font = ImFont::load(FONT_PATH);
    let size = unsafe { (*igGetStyle()).FontSizeBase };
    let size = if size > 0.0 { size } else { FALLBACK_SIZE };
    match font {
        Some(_) => info!("[foodlock] cjk font loaded, base size {:.1}", size),
        None => warn!("[foodlock] cjk font missing, preset names limited to ascii"),
    }
    unsafe {
        FONT = font;
        SIZE = size;
        READY_FRAME = forge::sys::imgui::igGetFrameCount().saturating_add(2);
    }
    INITIALIZED.store(true, Relaxed);
}

/// 已经尝试加载过、但没有字体文件(菜单据此显示一行 ASCII 提示)。
pub fn missing() -> bool {
    INITIALIZED.load(Relaxed) && unsafe { FONT }.is_none()
}

/// 整个菜单改用中文表前调用: 字体就位且已进图集时压入(固定基准字号), 返回是否需要 [`pop`]。
pub fn push_menu() -> bool {
    match unsafe { FONT } {
        Some(font) if unsafe { forge::sys::imgui::igGetFrameCount() >= READY_FRAME } => {
            let size = unsafe { SIZE };
            imgui::push_font(&font, Some(if size > 0.0 { size } else { FALLBACK_SIZE }));
            true
        }
        _ => false,
    }
}

/// 名字里出现非 ASCII 且字体就位时压入中文字体; 返回是否需要 [`pop`]。
pub fn push(name: &str) -> bool {
    if name.is_ascii() {
        return false;
    }
    match unsafe { FONT } {
        Some(font) if drawable(name) => {
            let size = unsafe { SIZE };
            imgui::push_font(&font, Some(if size > 0.0 { size } else { FALLBACK_SIZE }));
            true
        }
        _ => false,
    }
}

pub fn pop(pushed: bool) {
    if pushed {
        imgui::pop_font();
    }
}

/// 这个名字能不能画出来: 纯 ASCII, 或者中文字体已就位。
pub fn drawable(name: &str) -> bool {
    if name.is_ascii() {
        return true;
    }
    if unsafe { FONT }.is_none() {
        return false;
    }
    // 刚加进来的字体要到下一次重建图集才有字形, 这之前先别画。
    unsafe { forge::sys::imgui::igGetFrameCount() >= READY_FRAME }
}
