//! 命中队列: 游戏线程(hook)写, 绘制线程(每帧回调)读, 双方都不等待。
//!
//! 单生产者、单消费者的环形缓冲区。生产者先写槽、再推进 `HEAD`; 消费者拷出一条之后再看一眼
//! `HEAD`, 如果生产者这期间已经绕回到同一个槽, 这次拷贝作废重来。槽里全是原子字,
//! 所以即使"单生产者"的假设不成立, 最坏也只是读到一条拼凑的命中, 不会破坏内存。

use core::sync::atomic::Ordering::{Acquire, Relaxed, Release};
use core::sync::atomic::{fence, AtomicU32};

/// 一条命中的字数; 布局见 [`crate::hit::Hit`]。14=target, 15=frame, 16..18=精确上下文 MoveCtx,
/// 18=phys/elem, 19=怪物形态 `em_type`(低 16 位)。
pub const WORDS: usize = 20;
/// 槽数(2 的幂)。消费者落后超过 `SLOTS - 1` 条时最旧的被覆盖。
pub const SLOTS: usize = 64;

static RING: [[AtomicU32; WORDS]; SLOTS] = [const { [const { AtomicU32::new(0) }; WORDS] }; SLOTS];
/// 已经写完的条数(只增不减, 允许回绕)。
static HEAD: AtomicU32 = AtomicU32::new(0);

/// 正在写的一条。字一个一个存: 在 hook 里不构造数组。
pub struct Writer {
    slot: &'static [AtomicU32; WORDS],
    index: u32,
}

pub fn begin() -> Writer {
    let index = HEAD.load(Relaxed);
    // 上一次 commit 的 HEAD 必须先于这次改槽对消费者可见: 消费者正是靠拷完之后再看 HEAD
    // 发现"这个槽正在被下一圈覆盖"。Release 存储管不住它之后的写, 这里要一道屏障(dmb, 不碰 VFP)。
    fence(Release);
    Writer { slot: &RING[index as usize & (SLOTS - 1)], index }
}

impl Writer {
    #[inline(always)]
    pub fn put(&self, at: usize, value: u32) {
        if let Some(cell) = self.slot.get(at) {
            cell.store(value, Relaxed);
        }
    }

    pub fn commit(self) {
        HEAD.store(self.index.wrapping_add(1), Release);
    }
}

/// 消费者的位置; 只在绘制线程上使用。
pub struct Reader {
    next: u32,
    /// 被覆盖而没取到的条数。
    pub lost: u32,
}

impl Reader {
    pub const fn new() -> Self {
        Self { next: 0, lost: 0 }
    }

    /// 取下一条; 队列空时返回 `false`。
    pub fn pop(&mut self, out: &mut [u32; WORDS]) -> bool {
        const KEEP: u32 = SLOTS as u32 - 1;
        // 重试只发生在生产者正好绕回来的时候; 给个上限, 剩下的下一帧再取。
        for _ in 0..4 {
            let pending = HEAD.load(Acquire).wrapping_sub(self.next);
            if pending == 0 {
                return false;
            }
            if pending > KEEP {
                let skipped = pending - KEEP;
                self.lost = self.lost.wrapping_add(skipped);
                self.next = self.next.wrapping_add(skipped);
            }
            let slot = &RING[self.next as usize & (SLOTS - 1)];
            for (word, cell) in out.iter_mut().zip(slot) {
                *word = cell.load(Relaxed);
            }
            // 拷贝必须排在复查 HEAD 之前; 光靠复查那次 Acquire 读挡不住前面的读往后挪。
            fence(Acquire);
            if HEAD.load(Relaxed).wrapping_sub(self.next) <= KEEP {
                self.next = self.next.wrapping_add(1);
                return true;
            }
        }
        false
    }
}

// ---------------------------------------------------------------- 空挥调试队列

/// 一条空挥/空射事件的字数; 布局见 [`crate::hit::Swing`]。10..12=精确上下文 MoveCtx。
pub const SWING_WORDS: usize = 12;
/// 槽数(2 的幂)。仅调试显示开启时写入。
pub const SWING_SLOTS: usize = 16;

static SWING_RING: [[AtomicU32; SWING_WORDS]; SWING_SLOTS] =
    [const { [const { AtomicU32::new(0) }; SWING_WORDS] }; SWING_SLOTS];
static SWING_HEAD: AtomicU32 = AtomicU32::new(0);

pub struct SwingWriter {
    slot: &'static [AtomicU32; SWING_WORDS],
    index: u32,
}

pub fn begin_swing() -> SwingWriter {
    let index = SWING_HEAD.load(Relaxed);
    fence(Release);
    SwingWriter { slot: &SWING_RING[index as usize & (SWING_SLOTS - 1)], index }
}

impl SwingWriter {
    #[inline(always)]
    pub fn put(&self, at: usize, value: u32) {
        if let Some(cell) = self.slot.get(at) {
            cell.store(value, Relaxed);
        }
    }

    pub fn commit(self) {
        SWING_HEAD.store(self.index.wrapping_add(1), Release);
    }
}

pub struct SwingReader {
    next: u32,
}

impl SwingReader {
    pub const fn new() -> Self {
        Self { next: 0 }
    }

    pub fn pop(&mut self, out: &mut [u32; SWING_WORDS]) -> bool {
        const KEEP: u32 = SWING_SLOTS as u32 - 1;
        for _ in 0..4 {
            let pending = SWING_HEAD.load(Acquire).wrapping_sub(self.next);
            if pending == 0 {
                return false;
            }
            if pending > KEEP {
                self.next = self.next.wrapping_add(pending - KEEP);
            }
            let slot = &SWING_RING[self.next as usize & (SWING_SLOTS - 1)];
            for (word, cell) in out.iter_mut().zip(slot) {
                *word = cell.load(Relaxed);
            }
            fence(Acquire);
            if SWING_HEAD.load(Relaxed).wrapping_sub(self.next) <= KEEP {
                self.next = self.next.wrapping_add(1);
                return true;
            }
        }
        false
    }
}

// ---------------------------------------------------------------- 技能触发/磨刀事件队列

/// 一条技能触发/磨刀事件的字数; 布局见 [`crate::hit::ProcEvent`]。
pub const PROC_WORDS: usize = 3;
/// 槽数(2 的幂)。单帧至多几条弹药/斩味/磨刀事件, 64 槽充足。
pub const PROC_SLOTS: usize = 64;

static PROC_RING: [[AtomicU32; PROC_WORDS]; PROC_SLOTS] =
    [const { [const { AtomicU32::new(0) }; PROC_WORDS] }; PROC_SLOTS];
static PROC_HEAD: AtomicU32 = AtomicU32::new(0);

pub struct ProcWriter {
    slot: &'static [AtomicU32; PROC_WORDS],
    index: u32,
}

pub fn begin_proc() -> ProcWriter {
    let index = PROC_HEAD.load(Relaxed);
    fence(Release);
    ProcWriter { slot: &PROC_RING[index as usize & (PROC_SLOTS - 1)], index }
}

impl ProcWriter {
    #[inline(always)]
    pub fn put(&self, at: usize, value: u32) {
        if let Some(cell) = self.slot.get(at) {
            cell.store(value, Relaxed);
        }
    }

    pub fn commit(self) {
        PROC_HEAD.store(self.index.wrapping_add(1), Release);
    }
}

pub struct ProcReader {
    next: u32,
}

impl ProcReader {
    pub const fn new() -> Self {
        Self { next: 0 }
    }

    pub fn pop(&mut self, out: &mut [u32; PROC_WORDS]) -> bool {
        const KEEP: u32 = PROC_SLOTS as u32 - 1;
        for _ in 0..4 {
            let pending = PROC_HEAD.load(Acquire).wrapping_sub(self.next);
            if pending == 0 {
                return false;
            }
            if pending > KEEP {
                self.next = self.next.wrapping_add(pending - KEEP);
            }
            let slot = &PROC_RING[self.next as usize & (PROC_SLOTS - 1)];
            for (word, cell) in out.iter_mut().zip(slot) {
                *word = cell.load(Relaxed);
            }
            fence(Acquire);
            if PROC_HEAD.load(Relaxed).wrapping_sub(self.next) <= KEEP {
                self.next = self.next.wrapping_add(1);
                return true;
            }
        }
        false
    }
}
