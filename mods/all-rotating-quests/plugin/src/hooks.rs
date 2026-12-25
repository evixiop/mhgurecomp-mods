//! MHGU 1.4.0 (`main` Build ID `FB08F1D20FD1204F`) 随机/轮换任务常驻显示挂钩。
//!
//! 全量使用 Forge 2.0.0 `forge_hook_create`，不写代码 `Patch`、不触碰 VFP/NEON、不加锁、不修改存档。
//!
//! 原理：
//! - MHGU 1.4.0 在 `main+0x162cde4` 有一张 51 项 (`0x33`) 表，每项 8 字节 `{u32 qid, u8 prob, u8 mode, u16 param}`；
//! - 存档 `sSavedata + 0x35d4` 存放 8 字节 (64-bit) 位图，低 51 位逐一控制上述 51 个任务当前是否显示；
//! - 全游戏仅 3 处业务代码读取该位图：
//!   1. `FN_QUEST_VISIBLE` (`main+0x54af8c`)：单任务可见性判定（等级/星级菜单、以及 Favorite-Quests 等调用）；
//!   2. `FN_QLIST_FILL` (`main+0x54b994`)：`cUIOQuestListHelper::fill_page`（内联查位图，填充任务列表页）；
//!   3. `FN_COUNT_VISIBLE` (`main+0x54d9ec`)：内联查位图，统计分类内可见任务数。
//! - 本插件挂钩以上 3 处入口：在调用原函数前临时将“已解锁条件成立的 41 项随机/轮换古龙任务”对应位 OR 为 1，
//!   原函数返回后立即恢复原位图（LIFO 重入安全），因此零存档污染、读档即生效、菜单可即时开关。
//! - 其余 10 项非随机剧情/一次性互斥任务（村3★ 四天王初见 4 对 `idx 0..=7`、村10★ 初见天彗龙 `idx 35`、`q=1005`、
//!   村7★ 一次性骸龙采集 `idx 50`、`q=730`）永不改动，完整保留原版剧情与任务列表无重复。

use core::ffi::c_void;
use core::ptr::{addr_of_mut, null_mut};
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};

use forge::log::prelude::*;

use crate::mem;

// =========================================================================
// 1. MHGU 1.4.0 地址与指令字证据（相对 `forge::mem::text_addr()`）
// =========================================================================

/// `sSavedata*` 全局指针槽：`+0x42c` 任务通关位图，`+0x35d4` 8 字节随机/轮换任务位图。
pub const G_SAVEDATA: u32 = 0x189_7F78;
/// `sQuestOpen*` 全局指针槽：`FN_IS_CLEARED` 内部读取 `+0xb4` 任务表。
pub const G_QUEST_OPEN: u32 = 0x188_AD90;
/// 51 项随机/互斥任务静态表（每项 8 字节）。
pub const TABLE_RANDOM_QUESTS: u32 = 0x162_CDE4;

pub const SAVEDATA_CLEAR_OFF: u32 = 0x42C;
pub const SAVEDATA_CLEAR_CHECK_LEN: u32 = 0x100;
pub const SAVEDATA_ROTATE_MASK_OFF: u32 = 0x35D4;

/// `is_quest_visible(quest_id, filter, counter_data) -> u32`
pub const FN_QUEST_VISIBLE: u32 = 0x54_AF8C;
pub const PROLOGUE_QUEST_VISIBLE: [u32; 2] = [0xE92D_4830, 0xE1A0_5002];

/// `cUIOQuestListHelper::fill_page(qlist, cd, page_idx, mode, use_cache) -> u32`
pub const FN_QLIST_FILL: u32 = 0x54_B994;
pub const PROLOGUE_QLIST_FILL: [u32; 2] = [0xE92D_4FF0, 0xE24D_D04C];

/// `count_visible_quests(category) -> u32`
pub const FN_COUNT_VISIBLE: u32 = 0x54_D9EC;
pub const PROLOGUE_COUNT_VISIBLE: [u32; 2] = [0xE92D_4FF0, 0xE24D_D00C];

/// `is_quest_cleared(savedata + 0x42c, quest_id) -> u32`（纯整数函数，仅调用不挂钩）
pub const FN_IS_CLEARED: u32 = 0x52_3DA4;
pub const PROLOGUE_IS_CLEARED: [u32; 2] = [0xE92D_41F0, 0xE1A0_8000];

/// 静态表锚点校验：`(index, expected_quest_id, expected_meta_u32)`。
/// `meta_u32 = prob | (mode << 8) | (param << 16)`。
pub const TABLE_ANCHORS: [(u32, u32, u32); 5] = [
    (0, 308, 0x002C_0164),    // 村3★ 斩龙初见 (mode=1, param=44, prob=100)
    (8, 618, 0x0009_0332),    // 村6★ 麒麟#2 (mode=3, param=9 -> 619, prob=50)
    (35, 1005, 0x0004_0700),  // 村10★ 初见天彗龙 (mode=7, param=4, prob=0)
    (46, 11401, 0x0003_0719), // G4★ 天彗龙首战 (mode=7, param=3, prob=25)
    (50, 730, 0x0000_0600),   // 村7★ 一次性骸龙采集 (mode=6, param=0, prob=0)
];

// =========================================================================
// 2. 41 项随机/轮换任务位图掩码（严格对应 `main+0x162cde4` 51 项表）
// =========================================================================

/// 低 32 位 (`idx 0..=31`) 无条件常驻位：`idx 9..=31`（23 项：村6★/集3★/集6★/集7★/村9★/村10★ 麒麟与钢霞炎）。
/// 不含 `idx 0..=7`（村3★ 四天王剧情互斥）与 `idx 8`（`q=618`，需先通关 `619`）。
pub const UNCOND_LO: u32 = 0xFFFF_FE00;

/// 高 32 位 (`idx 32..=50`) 无条件常驻位：`idx 32..=34`（G3★ 麒麟×3）、`idx 40..=45`（G4★ 钢霞炎×6）、
/// `idx 46`（G4★ 天彗龙首战 `11401`），共 10 项。
/// 不含 `idx 35`（村10★ 初见天彗龙 `1005`）、`idx 36..=39`（需先通关 `1005`）、
/// `idx 47..=49`（需先通关 `11401`）与 `idx 50`（村7★ 一次性 `730`）。
pub const UNCOND_HI: u32 = 0x0000_7F07;

/// `idx 8` (`q=618` 村6★ 麒麟#2)：需先通关 `619` 后常驻。
pub const COND_618_LO: u32 = 1 << 8;
/// `idx 36..=39` (`q=1053/1022/1021/1020` 村10★ 天彗龙 4 张可重复地图)：需先通关初见 `1005` 后全常驻。
pub const COND_V10_VALSTRAX_HI: u32 = 0x0000_00F0;
/// `idx 47..=49` (`q=11459/11458/11460` G4★ 天彗龙其余 3 张地图)：需先通关 `11401` 后全常驻。
pub const COND_G4_VALSTRAX_HI: u32 = 0x0003_8000;

pub const PREREQ_V6_KIRIN: u32 = 619;
pub const PREREQ_V10_VALSTRAX: u32 = 1005;
pub const PREREQ_G4_VALSTRAX: u32 = 11401;

// =========================================================================
// 3. Hook 基础设施与状态
// =========================================================================

const HOOK_RECORD_BYTES: usize = 128;
const HOOK_COUNT: usize = 3;
const ARM_LDR_PC_M4: u32 = 0xE51F_F004;

const SLOT_QUEST_VISIBLE: usize = 0;
const SLOT_QLIST_FILL: usize = 1;
const SLOT_COUNT_VISIBLE: usize = 2;

#[allow(clashing_extern_declarations)]
unsafe extern "C" {
    #[link_name = "forge_hook_create"]
    fn hook_create(
        out: *mut c_void,
        target: *const c_void,
        detour: *const c_void,
        original: *mut *const c_void,
    );
}

static mut HOOK_RECORDS: [[u32; HOOK_RECORD_BYTES / 4]; HOOK_COUNT] =
    [[0; HOOK_RECORD_BYTES / 4]; HOOK_COUNT];
static ORIG_FNS: [AtomicU32; HOOK_COUNT] = [
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
];
static BASE: AtomicU32 = AtomicU32::new(0);
static INSTALLED: AtomicBool = AtomicBool::new(false);
pub static ENABLED: AtomicBool = AtomicBool::new(true);

/// 同线程嵌套调用深度，仅在最外层（depth == 0）更新 ImGui 诊断快照。
static GUARD_DEPTH: AtomicU32 = AtomicU32::new(0);

/// ImGui 诊断快照（仅由游戏线程写原子量，ImGui 渲染线程只读）。
static HAS_SNAPSHOT: AtomicBool = AtomicBool::new(false);
static LAST_ACTIVE_SLOTS: AtomicU32 = AtomicU32::new(0);
static LAST_VANILLA_SHOWN: AtomicU32 = AtomicU32::new(0);
static LAST_BOOSTED: AtomicU32 = AtomicU32::new(0);

pub fn is_installed() -> bool {
    INSTALLED.load(Relaxed)
}

pub fn snapshot() -> Option<(u32, u32, u32)> {
    if !HAS_SNAPSHOT.load(Relaxed) {
        return None;
    }
    Some((
        LAST_VANILLA_SHOWN.load(Relaxed),
        LAST_ACTIVE_SLOTS.load(Relaxed),
        LAST_BOOSTED.load(Relaxed),
    ))
}

// =========================================================================
// 4. 安全内存读写与原生前置通关查询（纯整数，不碰 VFP/NEON）
// =========================================================================

#[inline]
fn read_u32(addr: u32) -> Option<u32> {
    if addr == 0 || addr & 3 != 0 || !mem::mapped_integer(addr, 4, false) {
        return None;
    }
    Some(unsafe { mem::rd(addr) })
}

#[inline]
fn global_u32(offset: u32) -> Option<u32> {
    let base = BASE.load(Relaxed);
    if base == 0 {
        return None;
    }
    read_u32(base.checked_add(offset)?)
}

fn savedata_ptr() -> Option<u32> {
    let ptr = global_u32(G_SAVEDATA)?;
    if ptr == 0 || ptr & 3 != 0 {
        return None;
    }
    Some(ptr)
}

/// 安全调用 `FN_IS_CLEARED(savedata + 0x42c, quest_id)`；任一前置指针未就绪时保守返回 `false`。
fn is_quest_cleared(savedata: u32, quest_id: u32) -> bool {
    let base = BASE.load(Relaxed);
    if base == 0 {
        return false;
    }
    let Some(clear_buf) = savedata.checked_add(SAVEDATA_CLEAR_OFF) else {
        return false;
    };
    if !mem::mapped_integer(clear_buf, SAVEDATA_CLEAR_CHECK_LEN, false) {
        return false;
    }
    let Some(qo) = global_u32(G_QUEST_OPEN) else {
        return false;
    };
    if qo == 0 || qo & 3 != 0 {
        return false;
    }
    let Some(list_ptr_addr) = qo.checked_add(0xB4) else {
        return false;
    };
    if !mem::mapped_integer(list_ptr_addr, 4, false) {
        return false;
    }
    let f: extern "C" fn(u32, u32) -> u32 =
        unsafe { core::mem::transmute(base.wrapping_add(FN_IS_CLEARED) as usize) };
    (f(clear_buf, quest_id) & 0xFF) != 0
}

/// 单任务快速匹配表：返回 `(word_index, bit_mask, prereq_qid)`；非 41 项轮换任务返回 `None`。
#[inline]
fn single_quest_bit(quest_id: u32) -> Option<(u32, u32, u32)> {
    match quest_id {
        // 村6★ 麒麟#2（需通关 619）
        618 => Some((0, 1 << 8, PREREQ_V6_KIRIN)),
        // 村6★ 麒麟#1 与高难度钢/霞/炎
        619 => Some((0, 1 << 9, 0)),
        633 => Some((0, 1 << 10, 0)),
        634 => Some((0, 1 << 11, 0)),
        635 => Some((0, 1 << 12, 0)),
        // 集3★ 麒麟×2 与钢/霞/炎
        10329 => Some((0, 1 << 13, 0)),
        10330 => Some((0, 1 << 14, 0)),
        10331 => Some((0, 1 << 15, 0)),
        10332 => Some((0, 1 << 16, 0)),
        10333 => Some((0, 1 << 17, 0)),
        // 集6★ 麒麟×3
        10641 => Some((0, 1 << 18, 0)),
        10642 => Some((0, 1 << 19, 0)),
        10643 => Some((0, 1 << 20, 0)),
        // 集7★ 钢/霞/炎双地图轮换×6
        10756 => Some((0, 1 << 21, 0)),
        10757 => Some((0, 1 << 22, 0)),
        10758 => Some((0, 1 << 23, 0)),
        10759 => Some((0, 1 << 24, 0)),
        10760 => Some((0, 1 << 25, 0)),
        10761 => Some((0, 1 << 26, 0)),
        // 村9★ 麒麟×2 与村10★ 高难度钢/霞/炎
        915 => Some((0, 1 << 27, 0)),
        937 => Some((0, 1 << 28, 0)),
        1009 => Some((0, 1 << 29, 0)),
        1045 => Some((0, 1 << 30, 0)),
        1011 => Some((0, 1 << 31, 0)),
        // G3★ 麒麟×3
        11316 => Some((1, 1 << 0, 0)),
        11318 => Some((1, 1 << 1, 0)),
        11317 => Some((1, 1 << 2, 0)),
        // 村10★ 天彗龙 4 张可重复地图（需通关初见 1005）
        1053 => Some((1, 1 << 4, PREREQ_V10_VALSTRAX)),
        1022 => Some((1, 1 << 5, PREREQ_V10_VALSTRAX)),
        1021 => Some((1, 1 << 6, PREREQ_V10_VALSTRAX)),
        1020 => Some((1, 1 << 7, PREREQ_V10_VALSTRAX)),
        // G4★ 钢/霞/炎双地图轮换×6
        11413 => Some((1, 1 << 8, 0)),
        11412 => Some((1, 1 << 9, 0)),
        11414 => Some((1, 1 << 10, 0)),
        11415 => Some((1, 1 << 11, 0)),
        11417 => Some((1, 1 << 12, 0)),
        11416 => Some((1, 1 << 13, 0)),
        // G4★ 天彗龙首战及通关后其余 3 张地图
        11401 => Some((1, 1 << 14, 0)),
        11459 => Some((1, 1 << 15, PREREQ_G4_VALSTRAX)),
        11458 => Some((1, 1 << 16, PREREQ_G4_VALSTRAX)),
        11460 => Some((1, 1 << 17, PREREQ_G4_VALSTRAX)),
        _ => None,
    }
}

/// 计算当前存档应当常驻置 1 的 64-bit 掩码 `(add_lo, add_hi)`。
fn compute_full_mask(savedata: u32) -> (u32, u32) {
    let mut add_lo = UNCOND_LO;
    let mut add_hi = UNCOND_HI;
    if is_quest_cleared(savedata, PREREQ_V6_KIRIN) {
        add_lo |= COND_618_LO;
    }
    if is_quest_cleared(savedata, PREREQ_V10_VALSTRAX) {
        add_hi |= COND_V10_VALSTRAX_HI;
    }
    if is_quest_cleared(savedata, PREREQ_G4_VALSTRAX) {
        add_hi |= COND_G4_VALSTRAX_HI;
    }
    (add_lo, add_hi)
}

/// 临时合并 `sSavedata + 0x35d4` 并在作用域结束时精确还原原值（支持同线程重入）。
struct BitmaskGuard {
    mask_addr: u32,
    orig_lo: u32,
    orig_hi: u32,
    dirty: bool,
    entered: bool,
}

impl BitmaskGuard {
    fn none() -> Self {
        Self { mask_addr: 0, orig_lo: 0, orig_hi: 0, dirty: false, entered: false }
    }

    fn apply(savedata: u32, add_lo: u32, add_hi: u32, record_diag: bool) -> Self {
        let Some(mask_addr) = savedata.checked_add(SAVEDATA_ROTATE_MASK_OFF) else {
            return Self::none();
        };
        if !mem::mapped_integer(mask_addr, 8, true) {
            return Self::none();
        }
        let prev_depth = GUARD_DEPTH.fetch_add(1, Relaxed);
        let orig_lo = unsafe { mem::rd(mask_addr) };
        let orig_hi = unsafe { mem::rd(mask_addr.wrapping_add(4)) };

        if record_diag && prev_depth == 0 {
            let active = add_lo.count_ones().wrapping_add(add_hi.count_ones());
            let vanilla = (orig_lo & add_lo)
                .count_ones()
                .wrapping_add((orig_hi & add_hi).count_ones());
            let boosted = active.saturating_sub(vanilla);
            LAST_ACTIVE_SLOTS.store(active, Relaxed);
            LAST_VANILLA_SHOWN.store(vanilla, Relaxed);
            LAST_BOOSTED.store(boosted, Relaxed);
            HAS_SNAPSHOT.store(true, Relaxed);
        }

        let new_lo = orig_lo | add_lo;
        let new_hi = orig_hi | add_hi;
        let dirty = new_lo != orig_lo || new_hi != orig_hi;
        if dirty {
            if new_lo != orig_lo {
                unsafe { mem::wr(mask_addr, new_lo) };
            }
            if new_hi != orig_hi {
                unsafe { mem::wr(mask_addr.wrapping_add(4), new_hi) };
            }
        }
        Self { mask_addr, orig_lo, orig_hi, dirty, entered: true }
    }

    fn for_full(record_diag: bool) -> Self {
        if !ENABLED.load(Relaxed) {
            return Self::none();
        }
        let Some(savedata) = savedata_ptr() else {
            return Self::none();
        };
        let (add_lo, add_hi) = compute_full_mask(savedata);
        Self::apply(savedata, add_lo, add_hi, record_diag)
    }

    fn for_single(quest_id: u32) -> Self {
        if !ENABLED.load(Relaxed) {
            return Self::none();
        }
        let Some((word, bit, prereq)) = single_quest_bit(quest_id) else {
            return Self::none();
        };
        let Some(savedata) = savedata_ptr() else {
            return Self::none();
        };
        if prereq != 0 && !is_quest_cleared(savedata, prereq) {
            return Self::none();
        }
        let (add_lo, add_hi) = if word == 0 { (bit, 0) } else { (0, bit) };
        Self::apply(savedata, add_lo, add_hi, false)
    }
}

impl Drop for BitmaskGuard {
    fn drop(&mut self) {
        if self.dirty {
            unsafe {
                mem::wr(self.mask_addr, self.orig_lo);
                mem::wr(self.mask_addr.wrapping_add(4), self.orig_hi);
            }
        }
        if self.entered {
            GUARD_DEPTH.fetch_sub(1, Relaxed);
        }
    }
}

// =========================================================================
// 5. 3 个挂钩入口函数（全整数参数，不碰 VFP/NEON）
// =========================================================================

extern "C" fn detour_quest_visible(quest_id: u32, filter: u32, counter_data: u32) -> u32 {
    let orig_addr = ORIG_FNS[SLOT_QUEST_VISIBLE].load(Relaxed);
    if orig_addr == 0 {
        return 0;
    }
    let _guard = BitmaskGuard::for_single(quest_id);
    let orig: extern "C" fn(u32, u32, u32) -> u32 = unsafe { core::mem::transmute(orig_addr as usize) };
    orig(quest_id, filter, counter_data)
}

extern "C" fn detour_qlist_fill(qlist: u32, cd: u32, page_idx: u32, mode: u32, use_cache: u32) -> u32 {
    let orig_addr = ORIG_FNS[SLOT_QLIST_FILL].load(Relaxed);
    if orig_addr == 0 {
        return 0;
    }
    let _guard = BitmaskGuard::for_full(true);
    let orig: extern "C" fn(u32, u32, u32, u32, u32) -> u32 =
        unsafe { core::mem::transmute(orig_addr as usize) };
    orig(qlist, cd, page_idx, mode, use_cache)
}

extern "C" fn detour_count_visible(category: u32) -> u32 {
    let orig_addr = ORIG_FNS[SLOT_COUNT_VISIBLE].load(Relaxed);
    if orig_addr == 0 {
        return 0;
    }
    let _guard = BitmaskGuard::for_full(false);
    let orig: extern "C" fn(u32) -> u32 = unsafe { core::mem::transmute(orig_addr as usize) };
    orig(category)
}

// =========================================================================
// 6. 证据核对与挂钩安装
// =========================================================================

fn verify_exact_words(offset: u32, expected: [u32; 2]) -> bool {
    let Some(w0) = global_u32(offset) else {
        error!("[all_rotating_quests] main+{:#x} unmapped", offset);
        return false;
    };
    let Some(w1) = global_u32(offset.wrapping_add(4)) else {
        error!("[all_rotating_quests] main+{:#x} unmapped", offset.wrapping_add(4));
        return false;
    };
    if w0 == expected[0] && w1 == expected[1] {
        return true;
    }
    error!(
        "[all_rotating_quests] main+{:#x} is {:08x} {:08x}, expected {:08x} {:08x}",
        offset, w0, w1, expected[0], expected[1]
    );
    false
}

fn check_hook_prologue(offset: u32, expected: [u32; 2]) -> bool {
    let Some(w0) = global_u32(offset) else {
        error!("[all_rotating_quests] main+{:#x} unmapped", offset);
        return false;
    };
    let Some(w1) = global_u32(offset.wrapping_add(4)) else {
        error!("[all_rotating_quests] main+{:#x} unmapped", offset.wrapping_add(4));
        return false;
    };
    if (w0 == expected[0] && w1 == expected[1]) || w0 == ARM_LDR_PC_M4 {
        return true;
    }
    error!(
        "[all_rotating_quests] main+{:#x} prologue {:08x} {:08x}, expected {:08x} {:08x}",
        offset, w0, w1, expected[0], expected[1]
    );
    false
}

fn verify_table_anchors() -> bool {
    for (idx, expected_qid, expected_meta) in TABLE_ANCHORS {
        let off = TABLE_RANDOM_QUESTS.wrapping_add(idx.wrapping_mul(8));
        if !verify_exact_words(off, [expected_qid, expected_meta]) {
            return false;
        }
    }
    true
}

fn install_one(slot: usize, offset: u32, expected: [u32; 2], detour: *const c_void) -> bool {
    if !check_hook_prologue(offset, expected) {
        return false;
    }
    let base = BASE.load(Relaxed);
    let Some(target) = base.checked_add(offset) else {
        return false;
    };
    let mut orig: *const c_void = null_mut();
    let records = unsafe { &mut *addr_of_mut!(HOOK_RECORDS) };
    unsafe {
        hook_create(
            records[slot].as_mut_ptr().cast(),
            target as *const c_void,
            detour,
            &mut orig,
        );
    }
    if orig.is_null() {
        error!("[all_rotating_quests] forge_hook_create failed at main+{:#x}", offset);
        return false;
    }
    ORIG_FNS[slot].store(orig as u32, Relaxed);
    true
}

pub fn install(base: u32) -> bool {
    if base == 0 || base & 3 != 0 {
        error!("[all_rotating_quests] invalid main text base {:08x}; not installed", base);
        return false;
    }
    BASE.store(base, Relaxed);

    // 校验 MHGU 1.4.0 非挂钩指纹与 51 项随机表锚点（即使其他插件先挂钩了 FN_QLIST_FILL 仍可严格识别版本）。
    if !verify_exact_words(FN_IS_CLEARED, PROLOGUE_IS_CLEARED) || !verify_table_anchors() {
        return false;
    }

    let ok0 = install_one(
        SLOT_QUEST_VISIBLE,
        FN_QUEST_VISIBLE,
        PROLOGUE_QUEST_VISIBLE,
        detour_quest_visible as *const c_void,
    );
    let ok1 = install_one(
        SLOT_QLIST_FILL,
        FN_QLIST_FILL,
        PROLOGUE_QLIST_FILL,
        detour_qlist_fill as *const c_void,
    );
    let ok2 = install_one(
        SLOT_COUNT_VISIBLE,
        FN_COUNT_VISIBLE,
        PROLOGUE_COUNT_VISIBLE,
        detour_count_visible as *const c_void,
    );
    let all = ok0 && ok1 && ok2;
    INSTALLED.store(all, Relaxed);
    if all {
        info!(
            "[all_rotating_quests] installed 3/3 hooks at base {:08x} (enabled={})",
            base,
            ENABLED.load(Relaxed)
        );
    }
    all
}
