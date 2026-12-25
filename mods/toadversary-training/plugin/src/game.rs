//! MHGU 1.4.0 游戏地址偏移、指令字证据、安全内存访问与 hard-float 调用封装。
//!
//! 全部偏移均相对 `forge::mem::text_addr()`(`main+0x偏移`), 严禁写死平台加载基址。
//! 每个 Hook 目标与直接调用的游戏函数都在安装前核对前两条指令字(其中 `FN_EN_SPEED` 兼容
//! `monster-freeze` 在入口安装 Hook, 核对函数体偏移 `0x0B0890` 的稳定指令字)。

use core::arch::asm;
use core::ffi::c_void;
use core::ptr::{read_volatile, write_volatile};

use crate::mem;

/// 新增的训练任务 ID: 位于「村任务 → 训练任务 → 猎人训练」, 紧跟原版 0030107 且避开 30101..30108 教程分支。
pub const TRAINING_QUEST_ID: u32 = 30109;
/// 斗技场(Arena)地图 ID。
pub const ARENA_MAP_ID: u8 = 9;
/// 机关蛙动画资产标识(`*(anim + 0xE8) == 0x3F`, 来自 `arena_toadversary.arc`)。
pub const TOADVERSARY_ANIM_MARKER: u8 = 0x3F;
/// 水球弹体 ID (`0x18D`)。
pub const WATER_SHELL_ID: u32 = 0x18D;

// --- 9 个零冲突 Hook 点(与 custom-damage-text / monster-freeze / all-rotating-quests / hyper-parts 无任何重叠) ---

pub const HOOK_RESOURCE_GET: u32 = 0xBCAD18;
pub const HOOK_DISCOVERY_CHECK: u32 = 0x07F0CC;
pub const HOOK_DISCOVERY_ALERT: u32 = 0x0BCB9C;
pub const HOOK_COMBAT_UPDATE: u32 = 0x16B15C;
pub const HOOK_ENEMY_UPDATE_DAMAGE: u32 = 0x097DDC;
pub const HOOK_QUEST_GROUP_LOAD: u32 = 0x39BB30;
pub const HOOK_CHECK_QUEST_UNLOCKED: u32 = 0x3B2174;
/// 狞猛部位狩技槽倍率(`r0=enemy, r1=part_group, r2=out_is_hyper, r3=is_gunner -> s0=f32`)。
pub const HOOK_HYPER_HA_MULT: u32 = 0x0CA76C;
/// 狞猛部位猎猫支援槽倍率(`r0=enemy, r1=part_group, r2=out_is_hyper -> s0=f32`)。
pub const HOOK_HYPER_SUP_MULT: u32 = 0x0CA810;

// --- 直接调用的游戏辅助函数 ---

pub const FN_QUEST_GROUP_ALLOC: u32 = 0x37A5EC;
pub const FN_QUEST_GROUP_FREE: u32 = 0x37A628;
pub const FN_QUEST_GROUP_CTOR: u32 = 0x37A654;
pub const FN_QUEST_GROUP_DTOR: u32 = 0x37A684;
pub const FN_EN_SPEED: u32 = 0x0B0870;
pub const FN_EN_SPEED_BODY_CHECK: u32 = 0x0B0890;
pub const FN_EN_MOTION: u32 = 0x0AFDA4;
pub const FN_EN_HITBOX: u32 = 0x07DC2C;
pub const FN_EN_CANCEL_ACTION: u32 = 0x07E084;
pub const FN_SET_RAGE_STATE: u32 = 0x0BCE6C;
pub const FN_GET_BODY_DATA: u32 = 0x0710B0;
pub const FN_HYPER_GAUGE_VFX_INIT: u32 = 0x17BE30;
pub const FN_SHELL_ALLOC: u32 = 0x3F94A8;
pub const FN_SHELL_PREPARE: u32 = 0x48C388;
pub const FN_SHELL_SPAWN: u32 = 0x48C4F0;
pub const FN_SHELL_KILL: u32 = 0x4A247C;
/// 只读证据: `get_hitzone_ptr(enemy, part)` (`[param + 0x418 + part*4]`)、五属性字节偏移、怒气/挑战者与受击框构建。
pub const EV_GET_HZ_PTR: u32 = 0x0BAB60;
pub const EV_HZ_ELEM_FIRE: u32 = 0x176F44;
pub const EV_HZ_ELEM_WATER: u32 = 0x176F8C;
pub const EV_HZ_ELEM_ICE: u32 = 0x176FD4;
pub const EV_HZ_ELEM_THUNDER: u32 = 0x17701C;
pub const EV_HZ_ELEM_DRAGON: u32 = 0x177060;
pub const EV_CHALLENGER_RAGE: u32 = 0x069538;
pub const EV_IS_ENRAGED: u32 = 0x08172C;
pub const EV_HURTBOX_BUILD: u32 = 0x16AE14;

// --- 游戏全局单例与数据段偏移 ---

pub const GLOBAL_ENEMY_MGR: u32 = 0x1851FE0;
pub const GLOBAL_PLAYER_MGR: u32 = 0x1885B58;
pub const GLOBAL_QUEST: u32 = 0x188AD90;
pub const GLOBAL_QUEST_MGR: u32 = 0x188AE38;
pub const GLOBAL_SHELL_MGR: u32 = 0x1892550;
pub const VTABLE_WATER_SPAWN: u32 = 0x17554E8;
/// `rArchive` DTI(位于 `.bss` 段)。
pub const DTI_ARCHIVE: u32 = 0x2124DF0;
/// `sTime` 全局实例(位于 `.bss` 段, `+0x68` 为帧增量 `f32`)。
pub const GLOBAL_TIME: u32 = 0x2126764;

// --- 结构体内部字段偏移 ---

pub const QUEST_STATE_OFF: u32 = 0x50;
pub const QUEST_DATA_PTR_OFF: u32 = 0xA4;
pub const QUEST_DATA_ID_OFF: u32 = 0x08;
pub const QUEST_DATA_MAP_OFF: u32 = 0x10;
pub const QUEST_MGR_PENDING_ID_OFF: u32 = 0xD68;

pub const QUEST_GROUP_COUNT_OFF: u32 = 0x64;
pub const QUEST_GROUP_ARR_OFF: u32 = 0x6C;
pub const QUEST_GROUP_ENTRY_SIZE: u32 = 12;

pub const PLAYER_MGR_LOCAL_OFF: u32 = 0x1C;
pub const ACTOR_POS_OFF: u32 = 0x40;
pub const ACTOR_ACTIVE_OFF: u32 = 0x1054;

pub const ENEMY_MGR_SLOTS_OFF: u32 = 0x1C;
pub const ENEMY_SLOT_COUNT: usize = 10;
pub const ENEMY_JOINTS_OFF: u32 = 0x494;
pub const ENEMY_ANIM_OFF: u32 = 0x498;
pub const ENEMY_MOTION_ID_OFF: u32 = 0x4B4;
pub const ENEMY_MOTION_FRAME_OFF: u32 = 0x500;
pub const ENEMY_MOTION_SPEED_OFF: u32 = 0x50C;
pub const ENEMY_PARAM_OFF: u32 = 0x1428;
pub const ENEMY_TIMER_OFF: u32 = 0x7300;
pub const JOINT_STRIDE: u32 = 0xA0;
pub const ANIM_MARKER_OFF: u32 = 0xE8;
pub const ANIM_MUZZLE_JOINT_OFF: u32 = 0xD3;

pub const PARAM_VEL_OFF: u32 = 0x10;
pub const PARAM_POS_OFF: u32 = 0x40;
pub const PARAM_PITCH_OFF: u32 = 0x50;
pub const PARAM_YAW_OFF: u32 = 0x54;
pub const PARAM_IMMORTAL_OFF: u32 = 0x1A8;
pub const PARAM_KIND_OFF: u32 = 0x1B6;
pub const PARAM_HP_OFF: u32 = 0x370;
pub const PARAM_MAX_HP_OFF: u32 = 0x374;
pub const PARAM_MIN_HP_RATIO_OFF: u32 = 0x380;
/// 8 个部位的肉质表项指针数组(`main+0x0BAB60` 读取 `[param + 0x418 + part*4]`)。
pub const PARAM_HZ_PTRS_OFF: u32 = 0x418;
pub const PARAM_PART_DMG_OFF: u32 = 0x488;
pub const PARAM_PART_COUNT: usize = 8;
/// 怪物怒气累计值(`u16`)、怒气剩余帧/时间(`f32`)、怒气状态(`u8`: 0=不怒, 1=怒, 2=疲劳)。
pub const PARAM_RAGE_BUILDUP_OFF: u32 = 0x510;
pub const PARAM_RAGE_TIMER_OFF: u32 = 0x514;
pub const PARAM_RAGE_STATE_OFF: u32 = 0x518;
pub const PARAM_DIRECT_DMG_OFF: u32 = 0x5D66;

/// `sHit` 狞猛狩技槽闪光特效依赖句柄与实例偏移(`main+0x17BE30` / `0x17BDFC`)。
pub const SHIT_EFL_RES_A_OFF: u32 = 0x2834;
pub const SHIT_EFL_RES_B_OFF: u32 = 0x2838;
pub const SHIT_HYPER_VFX_OFF: u32 = 0x2850;
/// `rBodyData` 每条受击判定框记录字节数(`main+0x16AE3C`: stride 0x2C = 44 B)。
pub const BDD_RECORD_SIZE: u32 = 44;

pub const SHELL_MGR_READY_OFF: u32 = 0x650;
pub const SHELL_MGR_LIST_OFF: u32 = 0x6D8C;
pub const SHELL_MGR_SLOTS: usize = 144;
pub const SHELL_POS2_OFF: u32 = 0x1000;
pub const SHELL_VEL_OFF: u32 = 0x1010;
pub const SHELL_PARAM_OFF: u32 = 0x136C;
pub const TIME_DELTA_OFF: u32 = 0x68;

/// 9 个 Hook 入口的前两条 MHGU 1.4.0 指令字(安装每个 Hook 前必须逐字匹配)。
pub const HOOK_EVIDENCE: [(u32, u32, u32); 9] = [
    (HOOK_RESOURCE_GET, 0xE92D4FF0, 0xE24DD054),
    (HOOK_DISCOVERY_CHECK, 0xE92D4FF0, 0xE24DD00C),
    (HOOK_DISCOVERY_ALERT, 0xE92D4070, 0xE1A05000),
    (HOOK_COMBAT_UPDATE, 0xE92D4FF0, 0xE24DD00C),
    (HOOK_ENEMY_UPDATE_DAMAGE, 0xE92D4FF0, 0xE24DD004),
    (HOOK_QUEST_GROUP_LOAD, 0xE92D41F0, 0xE24DD018),
    (HOOK_CHECK_QUEST_UNLOCKED, 0xE92D4800, 0xE24DD008),
    (HOOK_HYPER_HA_MULT, 0xE92D4830, 0xE3A05000),
    (HOOK_HYPER_SUP_MULT, 0xE92D4830, 0xE3A03000),
];

/// 直接调用辅助函数与肉质/怒气/受击框布局的 MHGU 1.4.0 指令字证据。
/// `FN_EN_SPEED` 校验函数体 `+0x20`(`0x0B0890`)以兼容 `monster-freeze` 挂钩 `0x0B0870` 入口。
pub const HELPER_EVIDENCE: [(u32, u32, u32); 24] = [
    (FN_QUEST_GROUP_ALLOC, 0xE92D4070, 0xE1A05000),
    (FN_QUEST_GROUP_FREE, 0xE92D4010, 0xE1A04000),
    (FN_QUEST_GROUP_CTOR, 0xE92D4800, 0xEBF2C4A4),
    (FN_QUEST_GROUP_DTOR, 0xEAF2C49F, 0xE92D4010),
    (FN_EN_SPEED_BODY_CHECK, 0xED800AE6, 0xEEB00A48),
    (FN_EN_MOTION, 0xE92D48F0, 0xED2D8B06),
    (FN_EN_HITBOX, 0xE92D4FF0, 0xE24DD004),
    (FN_EN_CANCEL_ACTION, 0xE3011428, 0xE3A02000),
    (FN_SET_RAGE_STATE, 0xE92D4830, 0xE1A04000),
    (FN_GET_BODY_DATA, 0xE30715CC, 0xE7900001),
    (FN_HYPER_GAUGE_VFX_INIT, 0xE92D48F0, 0xE28DB010),
    (FN_SHELL_ALLOC, 0xE92D4070, 0xE1A05000),
    (FN_SHELL_PREPARE, 0xE92D4010, 0xE1A0E000),
    (FN_SHELL_SPAWN, 0xE92D41F0, 0xE24DD008),
    (FN_SHELL_KILL, 0xE30113AE, 0xE3A020FF),
    (EV_GET_HZ_PTR, 0xE3510008, 0x3A000002),
    (EV_HZ_ELEM_FIRE, 0xE5D02003, 0xE1A00004),
    (EV_HZ_ELEM_WATER, 0xE5D02004, 0xE1A00004),
    (EV_HZ_ELEM_ICE, 0xE5D02005, 0xE1A00004),
    (EV_HZ_ELEM_THUNDER, 0xE5D02006, 0xE1A00004),
    (EV_HZ_ELEM_DRAGON, 0xE5D02007, 0xE1A00004),
    (EV_CHALLENGER_RAGE, 0xEB00607B, 0xE3500001),
    (EV_IS_ENRAGED, 0xE3011428, 0xE7900001),
    (EV_HURTBOX_BUILD, 0xEBFC18A5, 0xE3500000),
];

/// 校验 `[base + offset, base + offset + 8)` 是否可读且等于预期两条指令字。
pub fn verify_pair(base: u32, offset: u32, w0: u32, w1: u32) -> bool {
    let Some(addr) = base.checked_add(offset) else {
        return false;
    };
    if !mem::mapped_integer(addr, 8, false) {
        return false;
    }
    let got0 = unsafe { read_volatile(addr as *const u32) };
    let got1 = unsafe { read_volatile((addr + 4) as *const u32) };
    got0 == w0 && got1 == w1
}

/// 校验全部直接调用辅助函数均为预期的 MHGU 1.4.0 代码。
pub fn verify_helpers(base: u32) -> bool {
    for &(offset, w0, w1) in &HELPER_EVIDENCE {
        if !verify_pair(base, offset, w0, w1) {
            return false;
        }
    }
    // FN_EN_SPEED 入口既允许原版指令, 也允许已被其他插件(如 monster-freeze)用 `ldr pc, [pc, #-4]` 挂钩。
    let Some(speed_addr) = base.checked_add(FN_EN_SPEED) else {
        return false;
    };
    if !mem::mapped_integer(speed_addr, 4, false) {
        return false;
    }
    let w0 = unsafe { read_volatile(speed_addr as *const u32) };
    w0 == 0xE92D4070 || w0 == 0xE51FF004
}

// --- 安全内存读写辅助(全部经 mapped_integer 校验, 禁止越界读导致 [forge] [WARN] 或实机崩溃) ---

#[inline]
pub fn read_u32(addr: u32) -> Option<u32> {
    if !mem::mapped_integer(addr, 4, false) {
        return None;
    }
    Some(unsafe { read_volatile(addr as *const u32) })
}

#[inline]
pub fn read_i32(addr: u32) -> Option<i32> {
    read_u32(addr).map(|v| v as i32)
}

#[inline]
pub fn read_u16(addr: u32) -> Option<u16> {
    if !mem::mapped_integer(addr, 2, false) {
        return None;
    }
    Some(unsafe { read_volatile(addr as *const u16) })
}

#[inline]
pub fn read_i16(addr: u32) -> Option<i16> {
    read_u16(addr).map(|v| v as i16)
}

#[inline]
pub fn read_u8(addr: u32) -> Option<u8> {
    if !mem::mapped_integer(addr, 1, false) {
        return None;
    }
    Some(unsafe { read_volatile(addr as *const u8) })
}

#[inline]
pub fn read_f32(addr: u32) -> Option<f32> {
    read_u32(addr).map(f32::from_bits)
}

#[inline]
pub fn read_vec3(addr: u32) -> Option<[f32; 3]> {
    if !mem::mapped_integer(addr, 12, false) {
        return None;
    }
    unsafe {
        let x = f32::from_bits(read_volatile(addr as *const u32));
        let y = f32::from_bits(read_volatile((addr + 4) as *const u32));
        let z = f32::from_bits(read_volatile((addr + 8) as *const u32));
        Some([x, y, z])
    }
}

#[inline]
pub fn write_u32(addr: u32, value: u32) -> bool {
    if !mem::mapped_integer(addr, 4, true) {
        return false;
    }
    unsafe { write_volatile(addr as *mut u32, value) };
    true
}

#[inline]
pub fn write_i32(addr: u32, value: i32) -> bool {
    write_u32(addr, value as u32)
}

#[inline]
pub fn write_u16(addr: u32, value: u16) -> bool {
    if !mem::mapped_integer(addr, 2, true) {
        return false;
    }
    unsafe { write_volatile(addr as *mut u16, value) };
    true
}

#[inline]
pub fn write_u8(addr: u32, value: u8) -> bool {
    if !mem::mapped_integer(addr, 1, true) {
        return false;
    }
    unsafe { write_volatile(addr as *mut u8, value) };
    true
}

#[inline]
pub fn write_f32(addr: u32, value: f32) -> bool {
    write_u32(addr, value.to_bits())
}

#[inline]
pub fn write_vec3(addr: u32, value: [f32; 3]) -> bool {
    if !mem::mapped_integer(addr, 12, true) {
        return false;
    }
    unsafe {
        write_volatile(addr as *mut u32, value[0].to_bits());
        write_volatile((addr + 4) as *mut u32, value[1].to_bits());
        write_volatile((addr + 8) as *mut u32, value[2].to_bits());
    }
    true
}

#[inline]
pub fn read_ptr(base: u32, global_offset: u32) -> u32 {
    let Some(slot) = base.checked_add(global_offset) else {
        return 0;
    };
    read_u32(slot).unwrap_or(0)
}

// --- 任务判定 ---

/// 当前是否正处于 0030109 训练任务(斗技场 map 9)的实机战斗中(`sQuest+0x50 == 2`)。
pub fn is_in_training_quest(base: u32) -> bool {
    let quest = read_ptr(base, GLOBAL_QUEST);
    if quest == 0 {
        return false;
    }
    if read_u8(quest + QUEST_STATE_OFF) != Some(2) {
        return false;
    }
    let Some(qdata) = read_u32(quest + QUEST_DATA_PTR_OFF) else {
        return false;
    };
    if qdata == 0 {
        return false;
    }
    read_u32(qdata + QUEST_DATA_ID_OFF) == Some(TRAINING_QUEST_ID)
        && read_u8(qdata + QUEST_DATA_MAP_OFF) == Some(ARENA_MAP_ID)
}

/// 当前是否正在加载或处于 0030109 训练任务(含加载界面阶段 `sQuestMgr+0xD68 == 30109`)。
pub fn is_training_quest_loading_or_active(base: u32) -> bool {
    let quest = read_ptr(base, GLOBAL_QUEST);
    if quest != 0 {
        if let Some(qdata) = read_u32(quest + QUEST_DATA_PTR_OFF) {
            if qdata != 0 && read_u32(qdata + QUEST_DATA_ID_OFF) == Some(TRAINING_QUEST_ID) {
                return true;
            }
        }
    }
    let qmgr = read_ptr(base, GLOBAL_QUEST_MGR);
    if qmgr != 0 && read_u32(qmgr + QUEST_MGR_PENDING_ID_OFF) == Some(TRAINING_QUEST_ID) {
        return true;
    }
    false
}

/// 确认某个怪物对象是否挂着机关蛙动画资产(`*(anim + 0xE8) == 0x3F`)。
pub fn is_toadversary_anim(enemy: u32) -> bool {
    if enemy == 0 {
        return false;
    }
    let Some(anim) = read_u32(enemy + ENEMY_ANIM_OFF) else {
        return false;
    };
    anim != 0 && read_u8(anim + ANIM_MARKER_OFF) == Some(TOADVERSARY_ANIM_MARKER)
}

// --- Hard-float / 游戏原生函数调用封装 ---

/// 调用 `main+0x0B0870` (`FN_EN_SPEED(enemy, s0 = speed)`): 保存/恢复 VFP `d0..d7` 后按 hard-float 传入 `s0`。
pub unsafe fn call_en_speed(base: u32, enemy: u32, speed: f32) {
    let target = base.wrapping_add(FN_EN_SPEED);
    let speed_bits = speed.to_bits();
    unsafe {
        asm!(
            "vpush {{d0-d7}}",
            "vmov s0, r1",
            "blx r12",
            "vpop {{d0-d7}}",
            inout("r0") enemy => _,
            inout("r1") speed_bits => _,
            inout("r12") target => _,
            clobber_abi("C"),
        );
    }
}

/// 调用 `main+0x0AFDA4` (`FN_EN_MOTION(enemy, motion_id, 0, s0=0, s1=0, s2=0)`): hard-float 传入 `s0..s2`。
pub unsafe fn call_en_motion(base: u32, enemy: u32, motion_id: u32) {
    let target = base.wrapping_add(FN_EN_MOTION);
    let zero: u32 = 0;
    unsafe {
        asm!(
            "vpush {{d0-d7}}",
            "vmov s0, r2",
            "vmov s1, r2",
            "vmov s2, r2",
            "blx r12",
            "vpop {{d0-d7}}",
            inout("r0") enemy => _,
            inout("r1") motion_id => _,
            inout("r2") zero => _,
            inout("r12") target => _,
            clobber_abi("C"),
        );
    }
}

pub unsafe fn call_en_hitbox(base: u32, enemy: u32, row: u32) -> u32 {
    let f: unsafe extern "C" fn(u32, u32, u32, u32) -> u32 =
        unsafe { core::mem::transmute(base.wrapping_add(FN_EN_HITBOX) as usize) };
    unsafe { f(enemy, 0, row, 0x800) }
}

pub unsafe fn call_en_cancel_action(base: u32, enemy: u32) {
    let f: unsafe extern "C" fn(u32) =
        unsafe { core::mem::transmute(base.wrapping_add(FN_EN_CANCEL_ACTION) as usize) };
    unsafe { f(enemy) };
}

/// 调用 `main+0x0BCE6C` (`uEnemy::setRageState(enemy, state)`): 内部使用 `s0..s2`, 保存/恢复 `d0..d7`。
pub unsafe fn call_set_rage_state(base: u32, enemy: u32, state: u32) {
    let target = base.wrapping_add(FN_SET_RAGE_STATE);
    unsafe {
        asm!(
            "vpush {{d0-d7}}",
            "blx r12",
            "vpop {{d0-d7}}",
            inout("r0") enemy => _,
            inout("r1") state => _,
            inout("r12") target => _,
            clobber_abi("C"),
        );
    }
}

/// 调用 `main+0x0710B0` (`uEnemy::getBodyData(enemy)`): 返回怪物活动 `rBodyData` 44 字节受击框数组指针。
pub unsafe fn call_get_body_data(base: u32, enemy: u32) -> u32 {
    let f: unsafe extern "C" fn(u32) -> u32 =
        unsafe { core::mem::transmute(base.wrapping_add(FN_GET_BODY_DATA) as usize) };
    unsafe { f(enemy) }
}

/// 调用 `main+0x17BE30` (`sHit::initHyperGaugeVfx(shit)`): 为 `sHit+0x2850` 初始化狞猛蓄槽闪光特效句柄。
pub unsafe fn call_hyper_gauge_vfx_init(base: u32, shit_ctx: u32) {
    let target = base.wrapping_add(FN_HYPER_GAUGE_VFX_INIT);
    unsafe {
        asm!(
            "vpush {{d0-d7}}",
            "blx r12",
            "vpop {{d0-d7}}",
            inout("r0") shit_ctx => _,
            inout("r12") target => _,
            clobber_abi("C"),
        );
    }
}

pub unsafe fn call_shell_alloc(base: u32, size: u32, align: u32) -> u32 {
    let f: unsafe extern "C" fn(u32, u32) -> u32 =
        unsafe { core::mem::transmute(base.wrapping_add(FN_SHELL_ALLOC) as usize) };
    unsafe { f(size, align) }
}

pub unsafe fn call_shell_prepare(base: u32, shell_mgr: u32, enemy: u32, shell_id: u32) {
    let f: unsafe extern "C" fn(u32, u32, u32) =
        unsafe { core::mem::transmute(base.wrapping_add(FN_SHELL_PREPARE) as usize) };
    unsafe { f(shell_mgr, enemy, shell_id) };
}

pub unsafe fn call_shell_spawn(base: u32, shell_mgr: u32, spawn_param: u32) -> u32 {
    let f: unsafe extern "C" fn(u32, u32, u32) -> u32 =
        unsafe { core::mem::transmute(base.wrapping_add(FN_SHELL_SPAWN) as usize) };
    unsafe { f(shell_mgr, spawn_param, 0) }
}

pub unsafe fn call_shell_kill(base: u32, shell: u32) {
    let f: unsafe extern "C" fn(u32) =
        unsafe { core::mem::transmute(base.wrapping_add(FN_SHELL_KILL) as usize) };
    unsafe { f(shell) };
}

pub unsafe fn call_quest_group_alloc(base: u32, size: u32, align: u32) -> u32 {
    let f: unsafe extern "C" fn(u32, u32) -> u32 =
        unsafe { core::mem::transmute(base.wrapping_add(FN_QUEST_GROUP_ALLOC) as usize) };
    unsafe { f(size, align) }
}

pub unsafe fn call_quest_group_free(base: u32, ptr: u32) {
    let f: unsafe extern "C" fn(u32) =
        unsafe { core::mem::transmute(base.wrapping_add(FN_QUEST_GROUP_FREE) as usize) };
    unsafe { f(ptr) };
}

pub unsafe fn call_quest_group_ctor(base: u32, entry: u32) {
    let f: unsafe extern "C" fn(u32) =
        unsafe { core::mem::transmute(base.wrapping_add(FN_QUEST_GROUP_CTOR) as usize) };
    unsafe { f(entry) };
}

pub unsafe fn call_quest_group_dtor(base: u32, entry: u32) {
    let f: unsafe extern "C" fn(u32) =
        unsafe { core::mem::transmute(base.wrapping_add(FN_QUEST_GROUP_DTOR) as usize) };
    unsafe { f(entry) };
}

/// 读取以 NUL 结尾的 ASCII 路径(最多 128 字节), 返回有效字节长度; 不可读时返回 0。
///
/// 仅在起始地址与跨 4 KB 页边界时调用 `mapped_integer`, 兼顾性能与跨页安全;
/// 写入 `MaybeUninit` 缓冲, 避免 `let mut buf = [0u8; 128]` 触发 LLVM 生成 NEON 清零指令。
pub fn read_c_path(ptr: *const c_void, buf: &mut [core::mem::MaybeUninit<u8>; 128]) -> usize {
    let addr = ptr as u32;
    if addr == 0 {
        return 0;
    }
    let mut len = 0usize;
    while len < buf.len() {
        let Some(cur) = addr.checked_add(len as u32) else {
            return 0;
        };
        if len == 0 || (cur & 0xFFF) == 0 {
            if !mem::mapped_integer(cur, 1, false) {
                return 0;
            }
        }
        let b = unsafe { read_volatile(cur as *const u8) };
        if b == 0 {
            return len;
        }
        buf[len].write(b);
        len += 1;
    }
    len
}
