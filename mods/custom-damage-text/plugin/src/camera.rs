//! 相机: 抓游戏主画面的 view / projection 矩阵, 把世界坐标投到屏幕上。
//!
//! ```text
//! 视口渲染 main+0xB8909C(viewport, ctx)                进入时把 viewport 记为"当前视口", 返回时恢复
//!   └─ 相机提交 main+0x885844(ctx, &view, &proj, &rect)   返回后把三块数据拷进快照
//! ```
//!
//! 相机提交有 29 个调用点(阴影、小地图、UI 里的模型…), 一帧里会调用很多次。只认视口渲染里发出的:
//! 视口的相机对象(`viewport+0x24`)虚表是 `main+0x1730D0C` 的那次是主画面, 进 [`Slot::Main`];
//! 其余的如果是透视投影、矩形从原点开始且接近 16:9, 进 [`Slot::Other`], 只在主相机缺席时兜底。
//!
//! 矩阵约定: `clip = [x y z 1] · view · proj`, 元素 `(行 i, 列 j)` 在下标 `i*4+j`, 平移在第 4 行。
//! 证据是相机提交函数自己怎么读这两个矩阵(`docs/EVIDENCE.md` §相机)。

use core::ffi::c_void;
use core::mem::transmute;
use core::sync::atomic::Ordering::{Acquire, Relaxed, Release};
use core::sync::atomic::{fence, AtomicU32};

use crate::game;
use crate::hooks::{self, Original};
use crate::mem;

/// 快照的字数: view 16 + proj 16 + 矩形 4。
const WORDS: usize = 36;
/// 快照超过这么多帧没更新就不再用(过场和菜单里游戏不提交主相机)。
const STALE_FRAMES: u32 = 3;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Slot {
    Main = 0,
    Other = 1,
}

/// 一个相机快照, 用顺序锁保护: `seq` 为奇数表示正在写。
struct Shot {
    seq: AtomicU32,
    /// 写入时的帧号 + 1; 0 表示从未写过。
    stamp: AtomicU32,
    words: [AtomicU32; WORDS],
}

static SHOTS: [Shot; 2] =
    [const { Shot { seq: AtomicU32::new(0), stamp: AtomicU32::new(0), words: [const { AtomicU32::new(0) }; WORDS] } }; 2];

/// 正在渲染的视口对象; 不在视口渲染函数里时为 0。
static VIEWPORT: AtomicU32 = AtomicU32::new(0);
static TEXT: AtomicU32 = AtomicU32::new(0);
/// 绘制线程维护的帧号, 写快照时盖戳用。
pub static FRAME: AtomicU32 = AtomicU32::new(0);

// 诊断用的计数。
/// 视口渲染里的相机提交次数。
pub static SUBMITS: AtomicU32 = AtomicU32::new(0);
/// 最近一个不是主相机的相机对象的虚表(相对 main); 主相机一直抓不到时, 它就是要核对的线索。
pub static OTHER_VTABLE: AtomicU32 = AtomicU32::new(0);

static VIEW_RENDER: Original = Original::new();
static CAMERA_SUBMIT: Original = Original::new();

pub fn install(text: u32) {
    TEXT.store(text, Relaxed);
    unsafe {
        hooks::install(3, text, game::VIEW_RENDER, on_view_render as *const c_void, &VIEW_RENDER);
        hooks::install(4, text, game::CAMERA_SUBMIT, on_camera_submit as *const c_void, &CAMERA_SUBMIT);
    }
}

// ---------------------------------------------------------------- detour

type Fn4 = unsafe extern "C" fn(u32, u32, u32, u32) -> u32;

/// 游戏函数只用 `r0`、`r1`, 没有栈参数; `r2`、`r3` 照样转发。
unsafe extern "C" fn on_view_render(viewport: u32, ctx: u32, a2: u32, a3: u32) -> u32 {
    let Some(original) = (unsafe { transmute::<usize, Option<Fn4>>(VIEW_RENDER.addr()) }) else { return 0 };
    let outer = VIEWPORT.swap(viewport, Relaxed);
    let result = unsafe { original(viewport, ctx, a2, a3) };
    VIEWPORT.store(outer, Relaxed);
    result
}

/// 第 5 个参数是 `s0` 里的浮点数(main+0x885864 `vmov.f32 s16, s0`): 先原样调用原函数,
/// 自己的事放在后面, 而且全程不用浮点指令。
unsafe extern "C" fn on_camera_submit(ctx: u32, view: u32, proj: u32, rect: u32) -> u32 {
    let Some(original) = (unsafe { transmute::<usize, Option<Fn4>>(CAMERA_SUBMIT.addr()) }) else { return 0 };
    let result = unsafe { original(ctx, view, proj, rect) };
    capture(view, proj, rect);
    result
}

#[inline(never)]
fn capture(view: u32, proj: u32, rect: u32) {
    let viewport = VIEWPORT.load(Relaxed);
    // 只认视口渲染里发出的提交。这时三个指针都指向它栈上的局部变量(main+0xB8960C..),
    // 原函数刚读过; 视口对象和它的相机, 视口渲染函数自己在调用前也读过(main+0xB895B0..)。
    if viewport == 0 || view < 0x1_0000 || proj < 0x1_0000 || rect < 0x1_0000 {
        return;
    }
    SUBMITS.fetch_add(1, Relaxed);
    let text = TEXT.load(Relaxed);
    let camera = unsafe { mem::peek32(viewport + game::VIEWPORT_CAMERA) };
    let vtable = if camera < 0x1_0000 { 0 } else { unsafe { mem::peek32(camera) } };
    let slot = if vtable == text.wrapping_add(game::MAIN_CAMERA_VTABLE) {
        Slot::Main
    } else {
        OTHER_VTABLE.store(vtable.wrapping_sub(text), Relaxed);
        if !unsafe { looks_like_scene(proj, rect) } {
            return;
        }
        Slot::Other
    };

    let shot = &SHOTS[slot as usize];
    // 顺序锁写端: 奇数序号必须先于数据可见。Release 存储只约束它之前的访问, 所以另加屏障
    // (dmb, 整数指令, 不碰 VFP)。
    shot.seq.store(shot.seq.load(Relaxed).wrapping_add(1), Relaxed);
    fence(Release);
    for index in 0..16 {
        // 浮点数按位拷贝。
        shot.words[index].store(unsafe { mem::peek32(view + index as u32 * 4) }, Relaxed);
        shot.words[16 + index].store(unsafe { mem::peek32(proj + index as u32 * 4) }, Relaxed);
    }
    for index in 0..4 {
        shot.words[32 + index].store(unsafe { mem::peek32(rect + index as u32 * 4) }, Relaxed);
    }
    shot.stamp.store(FRAME.load(Relaxed).wrapping_add(1), Relaxed);
    shot.seq.store(shot.seq.load(Relaxed).wrapping_add(1), Release);
}

/// 兜底相机的条件: 透视投影(第 3 行把 z 送进 w, `proj[11] = ±1`、`proj[15] = 0`),
/// 矩形 `[left, top, right, bottom]` 从原点开始、够大、非方形阴影贴图且纵横比在常见屏幕范围(4:3 ~ 32:9,
/// 兼容 16:9 / 16:10 / 21:9 带鱼屏)。只比较位模式, 不做浮点运算。
unsafe fn looks_like_scene(proj: u32, rect: u32) -> bool {
    let (m11, m15) = unsafe { (mem::peek32(proj + 11 * 4), mem::peek32(proj + 15 * 4)) };
    let (left, top, right, bottom) =
        unsafe { (mem::peek32(rect), mem::peek32(rect + 4), mem::peek32(rect + 8), mem::peek32(rect + 12)) };
    m11 & 0x7FFF_FFFF == 0x3F80_0000
        && m15 & 0x7FFF_FFFF == 0
        && left == 0
        && top == 0
        && (640..=8192).contains(&right)
        && (360..=4320).contains(&bottom)
        && right != bottom
        && right * 3 >= bottom * 4
        && right * 9 <= bottom * 32
}

// ---------------------------------------------------------------- 绘制线程

/// 一份可以用来投影的相机。
#[derive(Clone, Copy)]
pub struct Camera {
    pub slot: Slot,
    /// `view · proj`。
    matrix: [f32; 16],
    /// 游戏的渲染矩形 `[left, top, right, bottom]`(诊断用)。
    pub rect: [u32; 4],
}

/// 缓存每个槽上次乘好的 `view · proj`, 相机快照序号不变时省去每帧 4×4 矩阵乘法。
struct Cache {
    valid: bool,
    seq: u32,
    camera: Camera,
}

impl Cache {
    const fn empty() -> Self {
        Self { valid: false, seq: 0, camera: Camera { slot: Slot::Main, matrix: [0.0; 16], rect: [0; 4] } }
    }
}

/// 只在绘制线程上读写。
static CACHE: crate::Owned<[Cache; 2]> = crate::Owned::new([const { Cache::empty() }; 2]);

/// 当前可用的相机: 主相机优先, 其次兜底相机; 都过期则 `None`。
pub fn current(frame: u32) -> Option<Camera> {
    load(Slot::Main, frame).or_else(|| load(Slot::Other, frame))
}

fn load(slot: Slot, frame: u32) -> Option<Camera> {
    let shot = &SHOTS[slot as usize];
    let cache = unsafe { &mut (*CACHE.get())[slot as usize] };

    // 快路径: 序号未变且快照未过期, 直接返回缓存的合成矩阵。
    let seq_now = shot.seq.load(Acquire);
    let stamp_now = shot.stamp.load(Relaxed);
    fence(Acquire);
    if seq_now & 1 == 0
        && shot.seq.load(Relaxed) == seq_now
        && stamp_now != 0
        && frame.wrapping_add(1).wrapping_sub(stamp_now) <= STALE_FRAMES
        && cache.valid
        && cache.seq == seq_now
    {
        return Some(cache.camera);
    }

    let mut words = [0u32; WORDS];
    let mut stamp = 0;
    let mut seq = 0;
    let mut stable = false;
    for _ in 0..4 {
        let before = shot.seq.load(Acquire);
        for (word, cell) in words.iter_mut().zip(&shot.words) {
            *word = cell.load(Relaxed);
        }
        stamp = shot.stamp.load(Relaxed);
        // 顺序锁读端: 数据读完才能复查序号。
        fence(Acquire);
        if before & 1 == 0 && shot.seq.load(Relaxed) == before {
            seq = before;
            stable = true;
            break;
        }
    }
    if !stable || stamp == 0 || frame.wrapping_add(1).wrapping_sub(stamp) > STALE_FRAMES {
        return None;
    }
    let mut view = [0f32; 16];
    let mut proj = [0f32; 16];
    for index in 0..16 {
        view[index] = f32::from_bits(words[index]);
        proj[index] = f32::from_bits(words[16 + index]);
    }
    let matrix = multiply(&view, &proj);
    if matrix.iter().any(|value| !value.is_finite()) {
        return None;
    }
    let camera = Camera { slot, matrix, rect: [words[32], words[33], words[34], words[35]] };
    cache.valid = true;
    cache.seq = seq;
    cache.camera = camera;
    Some(camera)
}

/// 4×4 乘法 `a · b`, 元素 `(i, j)` 在下标 `i*4+j`。
fn multiply(a: &[f32; 16], b: &[f32; 16]) -> [f32; 16] {
    let mut out = [0f32; 16];
    for row in 0..4 {
        for col in 0..4 {
            let mut sum = 0.0;
            for inner in 0..4 {
                sum += a[row * 4 + inner] * b[inner * 4 + col];
            }
            out[row * 4 + col] = sum;
        }
    }
    out
}

impl Camera {
    /// 世界坐标 → 屏幕像素(原点在左上)。点在相机后方、或离画面太远时返回 `None`。
    pub fn project(&self, pos: [f32; 3], display: (f32, f32)) -> Option<(f32, f32)> {
        let m = &self.matrix;
        let [x, y, z] = pos;
        let clip_x = x * m[0] + y * m[4] + z * m[8] + m[12];
        let clip_y = x * m[1] + y * m[5] + z * m[9] + m[13];
        let clip_w = x * m[3] + y * m[7] + z * m[11] + m[15];
        if !(clip_w > 1.0e-4) {
            return None;
        }
        let (ndc_x, ndc_y) = (clip_x / clip_w, clip_y / clip_w);
        // 留一点余量: 命中点刚出画面时, 文字还有一半在画面里。
        if !(ndc_x.abs() < 1.5 && ndc_y.abs() < 1.5) {
            return None;
        }
        Some(((0.5 + ndc_x * 0.5) * display.0, (0.5 - ndc_y * 0.5) * display.1))
    }
}
