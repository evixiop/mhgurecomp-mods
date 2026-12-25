//! 设置的自动保存, 供多个插件共用。插件在 `src/lib.rs` 里这样引用(不复制):
//!
//! ```ignore
//! #[path = "../../../../common/forge/autosave.rs"]
//! mod autosave;
//! ```
//!
//! 不在每个菜单控件上打"改过"标记, 而是每帧给"要写进配置文件的值"算一个指纹: 和上次写盘(或读配置)
//! 时不同, 并且连续 [`QUIET_FRAMES`] 帧不再变化, 才调用一次保存。拖滑块时每帧都在改值, 静置后只写
//! 一次; 每次写盘都要挂载并提交存档分区, 不能每帧写。
//!
//! 只在 Forge 的每帧回调(`#[forge::imgui_free_render]`, 与菜单回调同一个绘制线程)里调用 `tick`;
//! 不加锁、不分配。写失败不重试(写函数自己会打警告), 设置照常在本次运行里生效, 下一次改动再写。
//! 没调用过 [`Autosave::synced`](例如版本不符、插件没装上)时什么都不写。

use core::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};

/// 最后一次改动之后静置的帧数(30 fps 约 1.5 s)。
pub const QUIET_FRAMES: u32 = 45;

pub struct Autosave {
    /// 文件里(上次写成功或读配置时)的指纹。
    saved: AtomicU32,
    /// 上一帧看到的指纹。
    seen: AtomicU32,
    /// 静置倒计时; 0 = 没有要写的。
    wait: AtomicU32,
    ready: AtomicBool,
}

impl Autosave {
    pub const fn new() -> Self {
        Self { saved: AtomicU32::new(0), seen: AtomicU32::new(0), wait: AtomicU32::new(0), ready: AtomicBool::new(false) }
    }

    /// 读完配置并套用之后调用一次: 此刻的值就是文件里的值, 不需要写。
    pub fn synced(&self, print: u32) {
        self.saved.store(print, Relaxed);
        self.seen.store(print, Relaxed);
        self.wait.store(0, Relaxed);
        self.ready.store(true, Relaxed);
    }

    /// 每帧调用。`print` 是当前值的 [`fingerprint`]; `save` 写盘并返回是否成功。
    pub fn tick(&self, print: u32, save: impl FnOnce() -> bool) {
        if !self.ready.load(Relaxed) {
            return;
        }
        if self.seen.swap(print, Relaxed) != print {
            // 又改了: 重新计时; 改回文件里的值就不用写了。
            let wait = if print == self.saved.load(Relaxed) { 0 } else { QUIET_FRAMES };
            self.wait.store(wait, Relaxed);
            return;
        }
        let wait = self.wait.load(Relaxed);
        if wait == 0 {
            return;
        }
        self.wait.store(wait - 1, Relaxed);
        if wait == 1 && save() {
            self.saved.store(print, Relaxed);
        }
    }
}

/// 一组整数值的指纹(FNV-1a)。
pub fn fingerprint(values: impl IntoIterator<Item = i32>) -> u32 {
    let mut hash = 0x811C_9DC5u32;
    for value in values {
        for byte in value.to_le_bytes() {
            hash = (hash ^ byte as u32).wrapping_mul(0x0100_0193);
        }
    }
    hash
}
