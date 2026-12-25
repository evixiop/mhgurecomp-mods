//! main 代码段挂钩。全部经 Forge 2.0.0 的 `forge_hook_create` 一次性安装, 运行时只改原子开关。
//!
//! 不再使用 `forge_patch_*`: 在 MHGURecomp(内置 Forge 2.0.0)中, 对函数体内部或 PLT 桩的
//! `forge_patch_create` 会被忽略(`code patch at main+0x... cannot apply to recompiled code: ignored`);
//! 而 `forge_hook_create` 在函数入口直接挂钩、在函数体内部通过 `hook_inside` 将所在函数切入解释器/JIT,
//! 在 Switch / yuzu Forge 2.0.0 上同样写入 `ldr pc, [pc, #-4]` + 目标地址并刷缓存。
//!
//! 两个挂钩在 `forge_onInit` 里核对原指令字后一次性安装:
//!
//! | 槽 | 位置 | 作用 |
//! | --- | --- | --- |
//! | 0 | `main+0x38BB20` (函数 `main+0x38B904` 内) | 覆盖 `0x38BB20..0x38BB2F` 两次清猫饭 `BL 0x4D0070`; `MEAL_ON` 时跳过清猫饭并跳回 `0x38BB30` |
//! | 1 | `main+0x13F0DB4` (`CommitSaveData` PLT 桩) | `COMMIT_ON` 时直接返回 `0`; 否则直调安装前从 GOT `main+0x1838580` 读出的真实 `CommitSaveData`(不执行搬移后的 PC 相对指令) |

use core::arch::global_asm;
use core::ffi::c_void;
use core::ptr::{addr_of_mut, null_mut};
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};

use forge::log::prelude::*;

use crate::game;

/// `forge_hook_create` 返回的 `Hook` 记录静态槽; 128 B 留足冗余(Forge 2.0.0 为 24 B)。
pub const HOOK_RECORD_BYTES: usize = 128;
const ARM_LDR_PC_M4: u32 = 0xE51F_F004;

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

static mut HOOK_RECORDS: [[u32; HOOK_RECORD_BYTES / 4]; 2] = [[0; HOOK_RECORD_BYTES / 4]; 2];
static COMMIT_TARGET: AtomicU32 = AtomicU32::new(0);

static MEAL_READY: AtomicBool = AtomicBool::new(false);
static MEAL_ON: AtomicBool = AtomicBool::new(false);
static COMMIT_READY: AtomicBool = AtomicBool::new(false);
static COMMIT_ON: AtomicBool = AtomicBool::new(false);

// `main+0x38BB20` 内联跳板:
// 入口 r0 = `0x4D31AC` 返回的第一猫饭槽指针, r4 = 容器指针地址(callee-saved),
// 0x38BB20..0x38BB2F 原本执行两次 BL(r0-r3/r12/lr/CPSR 本就由调用者保存), 无分支落入 0x38BB24..0x38BB2F。
// 跳板调用整数-only 的 `quest_reset_meal_dispatch(first_slot, holder_r4)` 完成或跳过两次清空,
// 返回 `base + 0x38BB30` 后 `bx r0` 接回原函数。
global_asm!(
    ".arm",
    ".align 2",
    ".global quest_reset_meal_trampoline",
    "quest_reset_meal_trampoline:",
    "    mov r1, r4",
    "    bl quest_reset_meal_dispatch",
    "    bx r0",
);

unsafe extern "C" {
    fn quest_reset_meal_trampoline();
}

#[unsafe(no_mangle)]
extern "C" fn quest_reset_meal_dispatch(first_slot: u32, holder_r4: u32) -> u32 {
    let base = game::base();
    let skip = MEAL_ON.load(Relaxed);
    let clear: extern "C" fn(u32) =
        unsafe { core::mem::transmute(base.wrapping_add(game::CLEAR_MEAL_FN) as usize) };
    let slot2: extern "C" fn(u32) -> u32 =
        unsafe { core::mem::transmute(base.wrapping_add(game::MEAL_SLOT2_FN) as usize) };
    if !skip {
        clear(first_slot);
    }
    let obj = unsafe { game::r32(holder_r4) };
    let second_slot = slot2(obj);
    if !skip {
        clear(second_slot);
    }
    base.wrapping_add(game::MEAL_RESUME)
}

#[unsafe(no_mangle)]
extern "C" fn quest_reset_commit_detour(mount_name: *const u8) -> u32 {
    if COMMIT_ON.load(Relaxed) {
        return 0;
    }
    let target = COMMIT_TARGET.load(Relaxed) as usize;
    if target == 0 {
        return 0;
    }
    let native: extern "C" fn(*const u8) -> u32 = unsafe { core::mem::transmute(target) };
    native(mount_name)
}

fn check_words(pairs: &[(u32, u32)]) -> bool {
    for &(offset, expected) in pairs {
        let actual = game::global(offset);
        if actual != expected {
            warn!(
                "[quest_reset] main+{:x} is {:08x}, expected {:08x}; hook disabled",
                offset, actual, expected
            );
            return false;
        }
    }
    true
}

fn install_hook(slot: usize, offset: u32, detour: *const c_void) -> bool {
    let base = game::base();
    if base == 0 || base & 3 != 0 {
        return false;
    }
    let target = base.wrapping_add(offset);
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
        error!("[quest_reset] forge_hook_create failed at main+{:x}", offset);
        return false;
    }
    let w0 = game::global(offset);
    let w1 = game::global(offset + 4);
    if w0 != ARM_LDR_PC_M4 || w1 != detour as u32 {
        error!(
            "[quest_reset] hook verify failed at main+{:x}: got {:08x} {:08x}, want {:08x} {:08x}",
            offset, w0, w1, ARM_LDR_PC_M4, detour as u32
        );
        return false;
    }
    true
}

fn install_meal() -> bool {
    let evidence = [
        (game::HOOK_A, game::HOOK_A_WORD),
        (game::HOOK_MID_LDR, game::HOOK_MID_LDR_WORD),
        (game::HOOK_MID_SLOT2, game::HOOK_MID_SLOT2_WORD),
        (game::HOOK_B, game::HOOK_B_WORD),
    ];
    if !check_words(&evidence) {
        return false;
    }
    install_hook(0, game::HOOK_A, quest_reset_meal_trampoline as *const c_void)
}

fn install_commit() -> bool {
    let evidence = [
        (game::COMMIT, game::COMMIT_WORDS[0]),
        (game::COMMIT + 4, game::COMMIT_WORDS[1]),
        (game::COMMIT + 8, game::COMMIT_WORDS[2]),
    ];
    if !check_words(&evidence) {
        return false;
    }
    let got_target = game::global(game::COMMIT_GOT);
    if got_target < 0x1_0000 || got_target & 3 != 0 {
        error!(
            "[quest_reset] CommitSaveData GOT main+{:x} invalid: {:08x}",
            game::COMMIT_GOT, got_target
        );
        return false;
    }
    COMMIT_TARGET.store(got_target, Relaxed);
    install_hook(1, game::COMMIT, quest_reset_commit_detour as *const c_void)
}

/// 一次性安装两个代码挂钩; 返回 (保猫饭可用, 不存档可用)。
pub fn install() -> (bool, bool) {
    let meal = install_meal();
    let commit = install_commit();
    MEAL_READY.store(meal, Relaxed);
    COMMIT_READY.store(commit, Relaxed);
    (meal, commit)
}

pub fn meal_ready() -> bool {
    MEAL_READY.load(Relaxed)
}

pub fn commit_ready() -> bool {
    COMMIT_READY.load(Relaxed)
}

/// 打开 / 关闭跳过两次清猫饭; 挂钩不可用时返回 false。
pub fn meal(on: bool) -> bool {
    if !meal_ready() {
        return false;
    }
    MEAL_ON.store(on, Relaxed);
    true
}

/// 打开 / 关闭"不存档"。
pub fn commit(off: bool) {
    if commit_ready() && COMMIT_ON.swap(off, Relaxed) != off {
        info!("[quest_reset] no save {}", if off { "on" } else { "off" });
    }
}
