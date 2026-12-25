//! 游戏地址与对象访问。只对 MHGU 1.4.0 (main Build ID FB08F1D20FD1204F) 成立,
//! 全部取自 DeepDuckFantasy 金手指(`../../FB08F1D20FD1204F.txt`), 证据与语义见 `../../README.md`。
//! 常量与 `../../scripts/build_quest_reset.py` 逐个相同, `tests/test_quest_reset_plugin.py` 会核对。
//!
//! 规则(AGENTS.md §3):
//! * 指针每次重新解析, 读写前用 `svcQueryMemory` 确认整段已映射且可写;
//! * **不直接写 main 的代码段**: text 段对插件只有读/执行权限, 直接写就是访问违例 = 游戏闪退。
//!   挂钩指令一律走 Forge 的 `forge_hook_create`(见 `code.rs`, 不再用 `forge_patch_*`)。

use core::ptr::{read_volatile, write_volatile};
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};

use forge::log::prelude::*;

use crate::mem;

/// 全局指针: 任务内状态对象(`quest`)。
pub const QUEST: u32 = 0x0188_AE38;
/// 全局指针: 出发 / 会话对象(`departure`)。
pub const DEPART: u32 = 0x0188_AD90;
/// 全局指针的指针: 游戏流程对象, `**flow + 0x1B88`。
pub const FLOW: u32 = 0x0183_8BE0;
/// 全局指针: `*(+0x3830) + 0xBC` = 放弃任务动画前的等待计时(u16)。
pub const TIMER_HOLDER: u32 = 0x0212_6498;
/// 全局指针: 阶段 2 用到的对象(`+0x1E0` / `+0x1E4` / `+0x384`)。
pub const STAGE2_OBJECT: u32 = 0x0189_79F0;
/// 全局指针: DLC 管理器(`*G_DLC_MGR`, GOT `main+0x1838DB4`)。
pub const G_DLC_MGR: u32 = 0x0184_E318;
/// 静态缓冲区: 当前接取的 DLC 任务包(`+0` u32 quest_id, `+4` u32 arc_size, `+8..+0x1C00` 原始 ARC 字节; GOT `main+0x1839468`)。
pub const DLC_FIX_BUF: u32 = 0x0184_E31C;
/// `DLC_FIX_BUF` 中原始 ARC 载荷的最大字节数(`0x1C00 - 8`)。
pub const DLC_FIX_MAX_SIZE: u32 = 0x1BF8;
/// 静态缓冲区: 挑战 DLC 附加数据(`+0` u32 quest_id, `+4` u32 header word1, `+8..+0x800` 载荷; GOT `main+0x183946C`)。
pub const DLC_CHL_BUF: u32 = 0x0184_FF1C;
/// MT Framework ARC 文件头魔数 `"ARC\0"`(小端 `0x0043_5241`)。
pub const ARC_MAGIC: u32 = 0x0043_5241;
/// `sQuestSelector + 0xD96C`: `mpQuestArchiveFixDL`(`rArchive*`), 供 `NowLoading` 与任务查询使用。
pub const Q_DLC_ARC: u32 = 0xD96C;
/// `DLC_MGR::create_fix_arc(dlc_mgr) -> rArchive*`: 从 `DLC_FIX_BUF` 同步构造 DLC 任务 `rArchive*`(+1 引用计数)。
pub const FN_DLC_CREATE_ARC: u32 = 0x0003_AE90;
pub const FN_DLC_CREATE_ARC_WORDS: [u32; 2] = [0xE92D_4830, 0xE24D_D028];
/// `MtResource::release(res)`: 释放一个 `rResource*` 引用计数。
pub const FN_RES_RELEASE: u32 = 0x0088_7660;
pub const FN_RES_RELEASE_WORDS: [u32; 2] = [0xE1A0_1000, 0xE59F_0010];
const ARM_LDR_PC_M4: u32 = 0xE51F_F004;

/// 回村时清空猫饭窗口的两个 `BL main+0x4D0070` 与其间取第二槽指令; 重开期间跳过两个清空调用。
pub const HOOK_A: u32 = 0x0038_BB20;
pub const HOOK_A_WORD: u32 = 0xEB05_1152;
pub const HOOK_MID_LDR: u32 = 0x0038_BB24;
pub const HOOK_MID_LDR_WORD: u32 = 0xE594_0000;
pub const HOOK_MID_SLOT2: u32 = 0x0038_BB28;
pub const HOOK_MID_SLOT2_WORD: u32 = 0xEB05_1DA3;
pub const HOOK_B: u32 = 0x0038_BB2C;
pub const HOOK_B_WORD: u32 = 0xEB05_114F;
pub const MEAL_RESUME: u32 = 0x0038_BB30;
pub const CLEAR_MEAL_FN: u32 = 0x004D_0070;
pub const MEAL_SLOT2_FN: u32 = 0x004D_31BC;
pub const ARM_NOP: u32 = 0xE1A0_0000;

/// `nn::fs::CommitSaveData` 的导入桩(PLT 第 349 项)及其 GOT 槽(`main+0x1838580`)。
pub const COMMIT: u32 = 0x013F_0DB4;
pub const COMMIT_GOT: u32 = 0x0183_8580;
pub const COMMIT_WORDS: [u32; 3] = [0xE28F_C604, 0xE28C_CA47, 0xE5BC_F7C4];
#[allow(dead_code)]
pub const COMMIT_PATCH: [u32; 3] = [0xE3A0_0000, 0xE12F_FF1E, ARM_NOP];

/// quest 对象要用到 `+0xD68`(u32)。
const QUEST_LEN: u32 = 0xD6C;
/// departure 对象要用到 `+0xE0`(u32)。
const DEPART_LEN: u32 = 0xE4;
/// `cQuestScene` 对象要用到 `+0xC4`(u32)。
const SCENE_LEN: u32 = 0xC8;

static BASE: AtomicU32 = AtomicU32::new(0);
static DLC_HELPERS_OK: AtomicBool = AtomicBool::new(false);

pub fn set_base(base: u32) {
    BASE.store(base, Relaxed);
}

pub fn base() -> u32 {
    BASE.load(Relaxed)
}

fn check_helper_prologue(offset: u32, expected: [u32; 2]) -> bool {
    let w0 = global(offset);
    let w1 = global(offset.wrapping_add(4));
    if (w0 == expected[0] && w1 == expected[1]) || w0 == ARM_LDR_PC_M4 {
        return true;
    }
    warn!(
        "[quest_reset] DLC helper main+{:x} is {:08x} {:08x}, expected {:08x} {:08x}",
        offset, w0, w1, expected[0], expected[1]
    );
    false
}

/// 在 `forge_onInit` 核对 DLC 恢复所需的两个原版游戏函数入口指令字。
pub fn init_dlc_helpers() -> bool {
    let ok = base() != 0
        && check_helper_prologue(FN_DLC_CREATE_ARC, FN_DLC_CREATE_ARC_WORDS)
        && check_helper_prologue(FN_RES_RELEASE, FN_RES_RELEASE_WORDS);
    DLC_HELPERS_OK.store(ok, Relaxed);
    ok
}

pub fn dlc_helpers_ready() -> bool {
    DLC_HELPERS_OK.load(Relaxed)
}

/// 与 `main+0x3BA080` / `main+0x3BA3D4` 相同的 DLC 任务判定: `(quest_id / 1_000_000) % 10 == 1`
/// (覆盖活动任务 `101xxxx`/`111xxxx` 与挑战任务 `102xxxx`/`112xxxx`)。
pub fn is_dlc_quest(quest_id: u32) -> bool {
    (quest_id / 1_000_000) % 10 == 1
}

/// main 模块里的字(.text/.data/.bss 随模块常驻映射, 可直接读)。
pub fn global(offset: u32) -> u32 {
    let base = base();
    if base == 0 {
        return 0;
    }
    unsafe { read_volatile(base.wrapping_add(offset) as *const u32) }
}

fn plausible(ptr: u32) -> bool {
    ptr >= 0x1_0000 && ptr & 3 == 0
}

/// `ptr` 起 `len` 字节可读写才返回。
fn object(ptr: u32, len: u32) -> Option<u32> {
    (plausible(ptr) && mem::mapped(ptr, len, true)).then_some(ptr)
}

/// `[holder + offset]` 里存的指针(holder 本身只需可读)。
fn deref(holder: u32, offset: u32) -> Option<u32> {
    if !plausible(holder) {
        return None;
    }
    let cell = holder.checked_add(offset)?;
    if !mem::mapped(cell, 4, false) {
        return None;
    }
    let value = unsafe { mem::rd(cell) };
    plausible(value).then_some(value)
}

pub fn quest() -> Option<u32> {
    object(global(QUEST), QUEST_LEN)
}

pub fn departure() -> Option<u32> {
    object(global(DEPART), DEPART_LEN)
}

/// `**flow + 0x1B88` 的地址。
pub fn flow_flag() -> Option<u32> {
    let object = deref(global(FLOW), 0)?;
    let flag = object.checked_add(0x1B88)?;
    mem::mapped(flag, 1, true).then_some(flag)
}

/// `*(*TIMER_HOLDER + 0x3830) + 0xBC` 的地址(u16)。
pub fn abandon_timer() -> Option<u32> {
    let cell = deref(global(TIMER_HOLDER), 0x3830)?;
    let timer = cell.checked_add(0xBC)?;
    mem::mapped(timer, 2, true).then_some(timer)
}

/// `*(*TIMER_HOLDER + 0x3830)`: `cQuestScene` 对象(`+0x06`/`+0x07`/`+0xBC`/`+0xC4` 可读写)。
pub fn quest_scene() -> Option<u32> {
    let scene = deref(global(TIMER_HOLDER), 0x3830)?;
    mem::mapped(scene, SCENE_LEN, true).then_some(scene)
}

/// 阶段 2 的对象, 保证 `+0x1E0 .. +0x384` 可读写。
pub fn stage2_object() -> Option<u32> {
    let object = global(STAGE2_OBJECT);
    if !plausible(object) {
        return None;
    }
    let first = object.checked_add(0x1E0)?;
    mem::mapped(first, 0x385 - 0x1E0, true).then_some(object)
}

/// `*G_DLC_MGR`: DLC 管理器单例指针。
pub fn dlc_mgr() -> Option<u32> {
    let mgr = global(G_DLC_MGR);
    plausible(mgr).then_some(mgr)
}

/// `main + DLC_FIX_BUF`, 保证前 12 字节(`quest_id` / `arc_size` / `"ARC\0"`)已映射。
pub fn dlc_fix_buf(writable: bool) -> Option<u32> {
    let b = base();
    if !plausible(b) {
        return None;
    }
    let addr = b.checked_add(DLC_FIX_BUF)?;
    mem::mapped(addr, 12, writable).then_some(addr)
}

/// `main + DLC_CHL_BUF`, 保证前 8 字节(`quest_id` / header word1)已映射。
pub fn dlc_chl_buf(writable: bool) -> Option<u32> {
    let b = base();
    if !plausible(b) {
        return None;
    }
    let addr = b.checked_add(DLC_CHL_BUF)?;
    mem::mapped(addr, 8, writable).then_some(addr)
}

/// `quest + Q_DLC_ARC`(`sQuestSelector + 0xD96C`) 槽地址, 超出 `QUEST_LEN` 需单独检查映射。
pub fn quest_dlc_arc_slot(quest: u32) -> Option<u32> {
    if !plausible(quest) {
        return None;
    }
    let slot = quest.checked_add(Q_DLC_ARC)?;
    mem::mapped(slot, 4, true).then_some(slot)
}

/// 调用 `main+0x3AE90(dlc_mgr)` 从 `DLC_FIX_BUF` 同步创建 `rArchive*`(纯整数 ABI, 仅在游戏线程调用)。
pub fn call_dlc_create_arc(dlc_mgr: u32) -> u32 {
    let b = base();
    if !dlc_helpers_ready() || !plausible(b) || !plausible(dlc_mgr) {
        return 0;
    }
    let f: extern "C" fn(u32) -> u32 =
        unsafe { core::mem::transmute(b.wrapping_add(FN_DLC_CREATE_ARC) as usize) };
    f(dlc_mgr)
}

/// 调用 `main+0x887660(res)` 释放 `rResource*` 引用计数(纯整数 ABI, 仅在游戏线程调用)。
pub fn call_res_release(res: u32) {
    let b = base();
    if !dlc_helpers_ready() || !plausible(b) || !plausible(res) {
        return;
    }
    let f: extern "C" fn(u32) =
        unsafe { core::mem::transmute(b.wrapping_add(FN_RES_RELEASE) as usize) };
    f(res);
}

// ---- 字段读写: 调用者已经用上面的函数确认了范围

pub unsafe fn r32(address: u32) -> u32 {
    unsafe { read_volatile(address as *const u32) }
}

pub unsafe fn r16(address: u32) -> u16 {
    unsafe { read_volatile(address as *const u16) }
}

pub unsafe fn r8(address: u32) -> u8 {
    unsafe { read_volatile(address as *const u8) }
}

pub unsafe fn w32(address: u32, value: u32) {
    unsafe { write_volatile(address as *mut u32, value) }
}

pub unsafe fn w16(address: u32, value: u16) {
    unsafe { write_volatile(address as *mut u16, value) }
}

pub unsafe fn w8(address: u32, value: u8) {
    unsafe { write_volatile(address as *mut u8, value) }
}
