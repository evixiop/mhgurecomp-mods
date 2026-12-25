//! Custom Damage Text —— MHGU 1.4.0 国际版的 Forge 插件: 打中怪物时在命中点飘出
//! 带招式名与 6 档命中层次(弱点 / 非弱点 × 会心 / 不会心 / 负会心)的浮动伤害文本。
//!
//! ```text
//! 游戏线程(hook)                              绘制线程(Forge 每帧回调)
//! hit     命中分发 / 会心肉质 / 部位伤害 ── queue ──┐  lib::forge_onImGuiFreeRender
//! camera  视口渲染 / 相机提交 ────────── 快照 ─────┤    config  读写设置
//!                                                ├─→ popup + style  收命中、查名字、投影、画字
//!                                                │    diag    诊断日志
//!                                                └─→ menu    Forge 菜单(forge_onImGuiRender)
//! ```
//!
//! - [`game`] 是唯一写游戏偏移的地方, 证据在 `docs/EVIDENCE.md`;
//! - [`hit`]、[`camera`] 是全部五个 hook, 里面只做整数运算, 不加锁、不写日志、不碰文件;
//! - [`moves`] 是 `scripts/dmgtext_moves.py` 的生成物, 不要手改;
//! - 其余模块只在绘制线程上运行, 可以用浮点、分配内存、读写文件。
//!
//! 插件是 `panic = "abort"`: 任何 panic 都会让游戏卡死。处理游戏内存、文件内容、用户配置的代码
//! 不用 `unwrap` / `expect` / 可能越界的下标。
#![no_std]

extern crate alloc;

mod body_parts;
mod camera;
mod config;
mod debug_hud;
mod diag;
mod files;
#[path = "../../../../common/forge/menu_font.rs"]
mod font;
mod game;
mod hit;
mod hooks;
mod hunt_stats;
mod lang;
mod menu;
mod mem;
mod moves;
mod names;
#[path = "../../../../common/forge/plugin_init.rs"]
mod plugin_init;
mod popup;
mod queue;
#[path = "../../../../common/forge/slider.rs"]
mod slider;
mod style;
mod text;

use core::cell::UnsafeCell;
use core::ffi::{CStr, c_void};
use core::sync::atomic::Ordering::Relaxed;
use core::sync::atomic::{AtomicBool, AtomicU32};

use forge::log::prelude::*;
use forge::sys::imgui::igGetIO_Nil;
use forge::sys::init::PluginInitParams;

/// 只被一个线程访问的全局状态。
///
/// 插件没有 TLS、也不能加锁。每个 `Owned` 都在定义处注明归哪个线程; 跨线程的数据一律用原子量
/// ([`queue`]、[`camera`] 的快照)。
pub(crate) struct Owned<T>(UnsafeCell<T>);

// SAFETY: 见上; 访问者保证不跨线程。
unsafe impl<T> Sync for Owned<T> {}

impl<T> Owned<T> {
    pub(crate) const fn new(value: T) -> Self {
        Self(UnsafeCell::new(value))
    }

    pub(crate) fn get(&self) -> *mut T {
        self.0.get()
    }
}

/// main 模块基址。
static TEXT: AtomicU32 = AtomicU32::new(0);
/// 五个 hook 是否装上了; 没装上时插件什么都不做, 菜单里说明原因。
static INSTALLED: AtomicBool = AtomicBool::new(false);
/// 毫秒时钟和帧号, 由每帧回调推进。
static NOW_MS: AtomicU32 = AtomicU32::new(0);
static FRAME: AtomicU32 = AtomicU32::new(0);
/// 毫秒时钟不足 1 ms 的部分(微秒)。只在绘制线程上读写。
static CLOCK_US: AtomicU32 = AtomicU32::new(0);

/// 把这一帧的 `DeltaTime` 换成整毫秒, 余下的微秒留到下一帧: 144 fps 的 6.94 ms 不会被截成 6 ms,
/// 飘字的时长与帧率无关。暂停(0)、负数、NaN 都不推进时钟, 飘字停在原处; 掉帧、读盘卡顿时一帧
/// 最多算 250 ms, 飘字不会因为一次卡顿整批过期。
fn advance_clock(delta: f32) -> u32 {
    let micros = if delta.is_finite() && delta > 0.0 { (delta.min(0.25) * 1_000_000.0) as u32 } else { 0 };
    let total = CLOCK_US.load(Relaxed) + micros;
    CLOCK_US.store(total % 1000, Relaxed);
    total / 1000
}

/// 加载器先调用它, 读插件要求的 Forge 版本(`2.0.0`)与插件显示名。
///
/// # Safety
/// `params` 由加载器提供, 指向有效的 `PluginInitParams`。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn forge_onLoad(params: *mut PluginInitParams) {
    unsafe { plugin_init::on_load(params, "Custom Damage Text") };
}

#[unsafe(no_mangle)]
pub extern "C" fn forge_onInit() {
    if INSTALLED.load(Relaxed) {
        return;
    }
    let _ = forge::log::init();
    let text = forge::mem::text_addr();
    TEXT.store(text, Relaxed);
    if !hooks::entries_intact(text) {
        error!(
            "[dmgtext] custom_damage_text {} disabled: not MHGU 1.4.0 (FB08F1D20FD1204F), or another plugin already hooks the same functions",
            env!("CARGO_PKG_VERSION")
        );
        return;
    }
    hit::install(text);
    camera::install(text);
    INSTALLED.store(true, Relaxed);
    info!(
        "[dmgtext] custom_damage_text {} loaded, main at {:08x}, {} built-in move names",
        env!("CARGO_PKG_VERSION"),
        text,
        names::built_in_count()
    );
}

/// 插件 romfs 里的中文菜单字体(`scripts/build_menu_font.py` 生成)。只在菜单的 push/pop 之间使用;
/// 飘字的两只字体(`dmgtext-num.ttf` / `dmgtext-name.ttf`)由 [`popup::init`] 照旧加载。
const FONT_PATH: &CStr = c"app:/nativeNX/custom_damage_text/custom-damage-text-cjk.ttf";

/// Forge 在自己的 ImGui 初始化之后回调一次(插件里唯一的 init 回调)。
///
/// 先照旧加载飘字的数字 / 名字字体(并接上 Forge 的上下文和分配器), 再加载中文菜单字体。
/// 三只字体都用默认参数加进 `io.Fonts`; 菜单字体缺失只让菜单退回英文, 不影响飘字。
#[unsafe(no_mangle)]
pub extern "C" fn forge_onImGuiInit(ctx: *mut c_void, alloc: *mut c_void, free: *mut c_void) {
    popup::init(ctx, alloc, free);
    let (number, name) = popup::fonts_loaded();
    let state = |loaded: bool| if loaded { "loaded" } else { "missing" };
    info!("[dmgtext] imgui ready, number font {}, name font {}", state(number), state(name));
    if ctx.is_null() {
        return;
    }
    font::init(ctx, FONT_PATH, "dmgtext");
}

/// Forge 菜单窗口里的一节。
#[unsafe(no_mangle)]
pub extern "C" fn forge_onImGuiRender() {
    menu::menu(NOW_MS.load(Relaxed), INSTALLED.load(Relaxed));
}

/// 每帧一次, 在 Forge 菜单窗口之外。插件所有"慢"的事情都在这里做。
#[unsafe(no_mangle)]
pub extern "C" fn forge_onImGuiFreeRender() {
    if !INSTALLED.load(Relaxed) {
        return;
    }
    let io = unsafe { igGetIO_Nil() };
    if io.is_null() {
        return;
    }
    let (delta, display) = unsafe { ((*io).DeltaTime, ((*io).DisplaySize.x, (*io).DisplaySize.y)) };
    let now = NOW_MS.load(Relaxed).wrapping_add(advance_clock(delta));
    let frame = FRAME.load(Relaxed).wrapping_add(1);
    NOW_MS.store(now, Relaxed);
    FRAME.store(frame, Relaxed);
    hit::NOW_MS.store(now, Relaxed);
    hit::FRAME.store(frame, Relaxed);
    camera::FRAME.store(frame, Relaxed);

    if frame == 1 {
        first_frame();
    }
    config::tick(now);
    let settings = config::current();
    hunt_stats::tick(TEXT.load(Relaxed), now);
    let camera = camera::current(frame);
    let stats = popup::frame(&settings, now, frame, display, camera.as_ref());
    debug_hud::frame(&settings, frame, display);
    hunt_stats::frame(&settings, now, frame, display);
    diag::stats(settings.diagnostic, now, camera.as_ref(), &stats);
}

/// 读文件、问游戏语言都放在第一帧: 插件初始化那一刻游戏的文件系统对象还没注册好。
fn first_frame() {
    match config::load() {
        config::Disk::Synced => info!("[dmgtext] settings loaded from savedata"),
        _ => info!("[dmgtext] no saved settings, using defaults"),
    }
    let settings = config::current();
    hit::set_swing_capture(settings.debug_hud || settings.diagnostic);
    names::load_and_log(settings.name_source);
    match lang::detect(TEXT.load(Relaxed)) {
        lang::Detected::Unknown => warn!("[dmgtext] game language unavailable, names default to English"),
        _ => info!("[dmgtext] game language {}", lang::code()),
    }
}
