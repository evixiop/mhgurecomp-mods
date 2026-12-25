//! Forge 插件中文菜单字体, 供多个插件共用。插件在 `src/lib.rs` 里这样引用(不复制):
//!
//! ```ignore
//! #[path = "../../../../common/forge/menu_font.rs"]
//! mod font;
//!
//! /// 插件 romfs 里的中文字体(`scripts/build_menu_font.py` 生成)。
//! const FONT_PATH: &CStr = c"app:/nativeNX/<目录>/<名字>-cjk.ttf";
//!
//! #[unsafe(no_mangle)]
//! pub extern "C" fn forge_onImGuiInit(ctx: *mut c_void, _alloc: *mut c_void, _free: *mut c_void) {
//!     font::init(ctx, FONT_PATH, "<日志标签>");
//! }
//! ```
//!
//! Forge 加载器只给 ImGui 装一只拉丁字体(没有中日韩字形), 中文菜单靠插件自带的子集字体
//! (`common/mhgu/menu_font.py` 从 cat-food-lock 的 Noto Sans SC 子集裁出)。要点:
//!
//! * 字体必须是 TrueType 轮廓(`glyf`); stb_truetype 画不出 CID-keyed CFF。
//! * 只用 `ImFont::load(path)`(默认配置 + 按需烘焙), 不自己传字体配置或字形范围: 绑定结构与
//!   加载器里的 ImGui 对不上时, 每个字都会退化成 notdef 方框。
//! * 压入时固定用加载时的菜单基准字号, 字号不随帧变化。
//!
//! 字体缺失或还没进图集时 [`push`] 返回 false, 调用方改用英文表, 不会画出乱码。
//! 每个插件各自编译一份本文件, 下面的静态变量是插件私有的。
#![allow(dead_code)]

use core::ffi::{CStr, c_void};
use core::sync::atomic::{AtomicBool, Ordering::Relaxed};

use forge::imgui::{self, ImFont};
use forge::log::prelude::*;
use forge::sys::imgui::{igGetFrameCount, igGetStyle, igSetCurrentContext};

/// 拿不到 Forge 菜单字号时的兜底值。
const FALLBACK_SIZE: f32 = 15.0;

// 只在 ImGui 线程上读写: `forge_onImGuiInit` 写一次, 之后菜单回调只读。
static mut FONT: Option<ImFont> = None;
static mut SIZE: f32 = FALLBACK_SIZE;
/// 图集重建完成的帧号; 在此之前新字体还没有字形。
static mut READY_FRAME: i32 = i32::MAX;
static INITIALIZED: AtomicBool = AtomicBool::new(false);

/// 由 `forge_onImGuiInit` 调用: 设置 ImGui 上下文后装中文字体。`tag` 只用于日志。
pub fn init(ctx: *mut c_void, path: &CStr, tag: &str) {
    if !ctx.is_null() {
        unsafe { igSetCurrentContext(ctx.cast()) };
    }
    let font = ImFont::load(path);
    let style = unsafe { igGetStyle() };
    let size = if style.is_null() { 0.0 } else { unsafe { (*style).FontSizeBase } };
    let size = if size > 0.0 { size } else { FALLBACK_SIZE };
    match font {
        Some(_) => info!("[{}] cjk font loaded, base size {:.1}", tag, size),
        None => warn!("[{}] cjk font missing, menu shown in English", tag),
    }
    unsafe {
        FONT = font;
        SIZE = size;
        READY_FRAME = igGetFrameCount().saturating_add(2);
    }
    INITIALIZED.store(true, Relaxed);
}

/// 已经尝试加载过、但没有字体文件。
pub fn missing() -> bool {
    INITIALIZED.load(Relaxed) && unsafe { FONT }.is_none()
}

/// 字体已加载且已进图集(可以画中文)。
pub fn ready() -> bool {
    unsafe { FONT }.is_some() && unsafe { igGetFrameCount() } >= unsafe { READY_FRAME }
}

/// 字体就位时压入(固定基准字号); 返回是否需要 [`pop`]。
pub fn push() -> bool {
    let Some(font) = (unsafe { FONT }) else {
        return false;
    };
    // 刚加进来的字体要到下一次重建图集才有字形, 这之前先别用。
    if unsafe { igGetFrameCount() } < unsafe { READY_FRAME } {
        return false;
    }
    imgui::push_font(&font, Some(unsafe { SIZE }));
    true
}

pub fn pop(pushed: bool) {
    if pushed {
        imgui::pop_font();
    }
}
