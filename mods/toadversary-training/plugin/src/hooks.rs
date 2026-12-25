//! 9 个零冲突原生 Hook 的校验、安装与分发。
//!
//! 全部经由标准 `forge_hook_create` 安装(绝不使用代码 `Patch`), 每个 Hook 记录分配 128 B
//! 静态 sret 槽兼容 Forge 2.0.0(24 B)与更大布局。所有 Hook 点均避开 `custom-damage-text`
//! (`0x9D6F8`)、`monster-freeze`(`0xB0870` 等)、`all-rotating-quests`(`0x54AF8C`)与 `hyper-parts`(`0xCA41C`)。

use core::arch::naked_asm;
use core::ffi::{CStr, c_void};
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};

use forge::log::prelude::*;

use crate::body;
use crate::game::{self, DTI_ARCHIVE, ENEMY_PARAM_OFF, HOOK_EVIDENCE, TRAINING_QUEST_ID};
use crate::practice;
use crate::quest;

const RECORD_BYTES: usize = 128;
const HOOK_COUNT: usize = HOOK_EVIDENCE.len();

const IDX_RESOURCE_GET: usize = 0;
const IDX_DISCOVERY_CHECK: usize = 1;
const IDX_DISCOVERY_ALERT: usize = 2;
const IDX_COMBAT_UPDATE: usize = 3;
const IDX_UPDATE_DAMAGE: usize = 4;
const IDX_QUEST_GROUP_LOAD: usize = 5;
const IDX_CHECK_UNLOCKED: usize = 6;
const IDX_HYPER_HA_MULT: usize = 7;
const IDX_HYPER_SUP_MULT: usize = 8;

const PATH_ARENA_TOADVERSARY: &CStr = c"arc\\forge\\arena_toadversary";
const PATH_TOADVERSARY_VQ: &CStr = c"arc\\forge\\toadversary_vq";

/// 防止 `sResource::get` 内部递归伴随加载 `toadversary_vq` 时重入。
static IN_VQ_PRELOAD: AtomicBool = AtomicBool::new(false);
/// 捕获引擎实机传入的 `sResource*` 指针(与 `main+0x2126A64` 互为双保险)。
static CACHED_RESOURCE_MGR: AtomicU32 = AtomicU32::new(0);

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

static mut RECORDS: [[u32; RECORD_BYTES / 4]; HOOK_COUNT] = [[0; RECORD_BYTES / 4]; HOOK_COUNT];
static ORIGINALS: [AtomicU32; HOOK_COUNT] = [const { AtomicU32::new(0) }; HOOK_COUNT];
/// 供 PIC ARM 跳板直接 PC 相对寻址的原函数入口指针(`0x0CA76C` / `0x0CA810`)。
static ORIG_HYPER_HA: AtomicU32 = AtomicU32::new(0);
static ORIG_HYPER_SUP: AtomicU32 = AtomicU32::new(0);

// 8) / 9) Hard-float 返回 `s0` 的 PIC ARM 跳板(`main+0x0CA76C` & `main+0x0CA810`):
// - 直通路径(`check_hyper_*` 返回 0): 完整还原 `{r0-r3, lr}` 并经 `bx r12` 尾跳原函数, 全程不碰 VFP/NEON。
// - 覆盖路径(`check_hyper_*` 返回非 0 IEEE-754 位): `vmov s0, r0` 返回硬浮点 `f32` 倍率。
#[unsafe(naked)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hook_hyper_ha_mult() {
    naked_asm!(
        "push {{r0-r3, r12, lr}}",
        "bl {check_ha}",
        "cmp r0, #0",
        "beq 1f",
        "vmov s0, r0",
        "add sp, sp, #20",
        "pop {{pc}}",
        "1: ldr r12, 3f",
        "2: add r12, pc, r12",
        "ldr r12, [r12]",
        "cmp r12, #0",
        "beq 4f",
        "str r12, [sp, #16]",
        "pop {{r0-r3, r12, lr}}",
        "bx r12",
        "4: movw r0, #0x0000",
        "movt r0, #0x3F80",
        "vmov s0, r0",
        "add sp, sp, #20",
        "pop {{pc}}",
        "3: .word {orig_ha} - (2b + 8)",
        check_ha = sym body::check_hyper_ha,
        orig_ha = sym ORIG_HYPER_HA,
    );
}

#[unsafe(naked)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hook_hyper_sup_mult() {
    naked_asm!(
        "push {{r0-r3, r12, lr}}",
        "bl {check_sup}",
        "cmp r0, #0",
        "beq 1f",
        "vmov s0, r0",
        "add sp, sp, #20",
        "pop {{pc}}",
        "1: ldr r12, 3f",
        "2: add r12, pc, r12",
        "ldr r12, [r12]",
        "cmp r12, #0",
        "beq 4f",
        "str r12, [sp, #16]",
        "pop {{r0-r3, r12, lr}}",
        "bx r12",
        "4: movw r0, #0x0000",
        "movt r0, #0x3F80",
        "vmov s0, r0",
        "add sp, sp, #20",
        "pop {{pc}}",
        "3: .word {orig_sup} - (2b + 8)",
        check_sup = sym body::check_hyper_sup,
        orig_sup = sym ORIG_HYPER_SUP,
    );
}

/// 校验全部辅助函数与 9 个 Hook 目标前两条指令字后安装 Hook; 任何不匹配则记录错误并跳过。
pub fn install(base: u32) -> bool {
    if practice::READY.load(Relaxed) || base == 0 || base & 3 != 0 {
        return false;
    }
    if !game::verify_helpers(base) {
        error!("[toadversary_training] helper instruction check failed (unsupported game version)");
        return false;
    }
    for &(offset, w0, w1) in &HOOK_EVIDENCE {
        if !game::verify_pair(base, offset, w0, w1) {
            error!(
                "[toadversary_training] hook target main+{:#x} instruction mismatch; skipping install",
                offset
            );
            return false;
        }
    }

    practice::BASE.store(base, Relaxed);
    let detours: [*const c_void; HOOK_COUNT] = [
        hook_resource_get as *const c_void,
        hook_discovery_check as *const c_void,
        hook_discovery_alert as *const c_void,
        hook_combat_update as *const c_void,
        hook_update_damage as *const c_void,
        hook_quest_group_load as *const c_void,
        hook_check_unlocked as *const c_void,
        hook_hyper_ha_mult as *const c_void,
        hook_hyper_sup_mult as *const c_void,
    ];

    let records = unsafe { &mut *core::ptr::addr_of_mut!(RECORDS) };
    for (idx, &(offset, _, _)) in HOOK_EVIDENCE.iter().enumerate() {
        unsafe {
            hook_create(
                records[idx].as_mut_ptr().cast(),
                (base.wrapping_add(offset)) as *const c_void,
                detours[idx],
                ORIGINALS[idx].as_ptr().cast(),
            );
        }
        let orig_val = ORIGINALS[idx].load(Relaxed);
        if orig_val == 0 {
            error!("[toadversary_training] forge_hook_create failed at main+{:#x}", offset);
            return false;
        }
        if idx == IDX_HYPER_HA_MULT {
            ORIG_HYPER_HA.store(orig_val, Relaxed);
        } else if idx == IDX_HYPER_SUP_MULT {
            ORIG_HYPER_SUP.store(orig_val, Relaxed);
        }
    }

    practice::READY.store(true, Relaxed);
    true
}

#[inline(always)]
fn orig(idx: usize) -> usize {
    ORIGINALS[idx].load(Relaxed) as usize
}

#[inline]
pub fn cached_resource_mgr() -> u32 {
    CACHED_RESOURCE_MGR.load(Relaxed)
}

/// 直接调用原版未挂钩的 `sResource::get(res, dti, path, flags)`(供 `body` 加载 `toadversary_fx` 与 `toadversary_hyper` PEL)。
pub unsafe fn call_resource_get(
    res: *mut c_void,
    dti: *const c_void,
    path: *const c_void,
    flags: u32,
) -> *mut c_void {
    let target = orig(IDX_RESOURCE_GET);
    if target == 0 || res.is_null() || dti.is_null() || path.is_null() {
        return core::ptr::null_mut();
    }
    let native: unsafe extern "C" fn(*mut c_void, *const c_void, *const c_void, u32) -> *mut c_void =
        unsafe { core::mem::transmute(target) };
    unsafe { native(res, dti, path, flags) }
}

/// 1) `sResource::get(res, dti, path, flags)`:
/// - 训练任务 `0030109` 期间将 `arc\enemy\em062_00` 重定向到 `arc\forge\arena_toadversary`
/// - 村任务/集会所加载 `*quest\vq` 时同步预加载迷你包 `arc\forge\toadversary_vq`
/// - 直接查询 `questData_0030109` 未命中时兜底同步加载 `arc\forge\toadversary_vq` 并重试
#[unsafe(no_mangle)]
pub extern "C" fn hook_resource_get(
    res: *mut c_void,
    dti: *const c_void,
    path: *const c_void,
    flags: u32,
) -> *mut c_void {
    let target = orig(IDX_RESOURCE_GET);
    if target == 0 {
        return core::ptr::null_mut();
    }
    let native: extern "C" fn(*mut c_void, *const c_void, *const c_void, u32) -> *mut c_void =
        unsafe { core::mem::transmute(target) };

    if !practice::READY.load(Relaxed) || path.is_null() {
        return native(res, dti, path, flags);
    }
    if !res.is_null() && CACHED_RESOURCE_MGR.load(Relaxed) == 0 {
        CACHED_RESOURCE_MGR.store(res as u32, Relaxed);
    }

    let base = practice::BASE.load(Relaxed);
    let archive_dti = base.wrapping_add(DTI_ARCHIVE) as *const c_void;

    let mut buf = [core::mem::MaybeUninit::<u8>::uninit(); 128];
    let len = game::read_c_path(path, &mut buf);
    let slice = unsafe { core::slice::from_raw_parts(buf.as_ptr().cast::<u8>(), len) };

    if dti == archive_dti {
        if quest::is_em062_archive(slice) && game::is_training_quest_loading_or_active(base) {
            return native(res, dti, PATH_ARENA_TOADVERSARY.as_ptr().cast(), flags);
        }
        let result = native(res, dti, path, flags);
        if !result.is_null() && quest::is_vq_archive(slice) && !IN_VQ_PRELOAD.swap(true, Relaxed) {
            // flags=1 同步加载 2 KB 迷你包, 让 questData_0030109 与 7 语 GMD 立刻注册进 sResource 哈希表
            let _ = native(res, archive_dti, PATH_TOADVERSARY_VQ.as_ptr().cast(), 1);
            IN_VQ_PRELOAD.store(false, Relaxed);
        }
        return result;
    }

    let result = native(res, dti, path, flags);
    if result.is_null() && quest::is_training_quest_data(slice) && !IN_VQ_PRELOAD.swap(true, Relaxed) {
        let _ = native(res, archive_dti, PATH_TOADVERSARY_VQ.as_ptr().cast(), 1);
        IN_VQ_PRELOAD.store(false, Relaxed);
        return native(res, dti, path, flags);
    }
    result
}

/// 2) `main+0x07F0CC`: 屏蔽机关蛙的发现/咆哮威慑判定。
#[unsafe(no_mangle)]
pub extern "C" fn hook_discovery_check(enemy: u32) -> u32 {
    let target = orig(IDX_DISCOVERY_CHECK);
    if target == 0 {
        return 0;
    }
    if practice::READY.load(Relaxed) && enemy != 0 && enemy == practice::TRACKED_ENEMY.load(Relaxed) {
        let base = practice::BASE.load(Relaxed);
        if game::is_in_training_quest(base) && game::is_toadversary_anim(enemy) {
            return 0;
        }
    }
    let native: extern "C" fn(u32) -> u32 = unsafe { core::mem::transmute(target) };
    native(enemy)
}

/// 3) `main+0x0BCB9C`: 阻止机关蛙进入常规发现/追击警觉态。
#[unsafe(no_mangle)]
pub extern "C" fn hook_discovery_alert(enemy: u32, arg1: u32) -> u32 {
    let target = orig(IDX_DISCOVERY_ALERT);
    if target == 0 {
        return 0;
    }
    if practice::READY.load(Relaxed)
        && enemy != 0
        && arg1 != 0
        && enemy == practice::TRACKED_ENEMY.load(Relaxed)
    {
        let base = practice::BASE.load(Relaxed);
        if game::is_in_training_quest(base) && game::is_toadversary_anim(enemy) {
            if let Some(param) = game::read_u32(enemy + ENEMY_PARAM_OFF) {
                return param;
            }
        }
    }
    let native: extern "C" fn(u32, u32) -> u32 = unsafe { core::mem::transmute(target) };
    native(enemy, arg1)
}

/// 4) `main+0x16B15C`: 每帧战斗更新, 执行机关蛙训练场状态机(`ctx` 即 `sHit`)。
#[unsafe(no_mangle)]
pub extern "C" fn hook_combat_update(ctx: *mut c_void) {
    let target = orig(IDX_COMBAT_UPDATE);
    if target == 0 {
        return;
    }
    if practice::READY.load(Relaxed) {
        practice::tick(practice::BASE.load(Relaxed), ctx as u32);
    }
    let native: extern "C" fn(*mut c_void) = unsafe { core::mem::transmute(target) };
    native(ctx);
}

/// 5) `main+0x097DDC` (`cEnemy::updateDamage`): 零冲突统计伤害与保持机关蛙不死(不碰 VFP/NEON)。
#[unsafe(no_mangle)]
pub extern "C" fn hook_update_damage(enemy: u32) {
    let target = orig(IDX_UPDATE_DAMAGE);
    if target == 0 {
        return;
    }
    let snap = if practice::READY.load(Relaxed) {
        practice::before_update_damage(enemy)
    } else {
        None
    };
    let native: extern "C" fn(u32) = unsafe { core::mem::transmute(target) };
    native(enemy);
    if let Some(snap) = snap {
        practice::after_update_damage(snap);
    }
}

/// 6) `main+0x39BB30` (`rQuestGroup::load`): 在原版列表末尾追加训练任务 `0030109`。
#[unsafe(no_mangle)]
pub extern "C" fn hook_quest_group_load(group: u32, stream: *mut c_void) -> u32 {
    let target = orig(IDX_QUEST_GROUP_LOAD);
    if target == 0 {
        return 0;
    }
    let native: extern "C" fn(u32, *mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    let ok = native(group, stream);
    if ok != 0 && practice::READY.load(Relaxed) {
        if quest::inject_quest_group(practice::BASE.load(Relaxed), group) {
            info!("[toadversary_training] registered training quest 0030109 in rQuestGroup");
        }
    }
    ok
}

/// 7) `main+0x3B2174` (`check_quest_unlocked` 包装层): 始终放行 `0030109`, 不与 `0x54AF8C` 冲突。
#[unsafe(no_mangle)]
pub extern "C" fn hook_check_unlocked(mgr: *mut c_void, quest_id: u32) -> u32 {
    if practice::READY.load(Relaxed) && quest_id == TRAINING_QUEST_ID {
        return 1;
    }
    let target = orig(IDX_CHECK_UNLOCKED);
    if target == 0 {
        return 0;
    }
    let native: extern "C" fn(*mut c_void, u32) -> u32 = unsafe { core::mem::transmute(target) };
    native(mgr, quest_id)
}
