//! 机关蛙训练场行为逻辑、水球弹道发射与伤害统计状态。
//!
//! 全部坐标/动作/时序参数均反汇编自原版 `arena_training.nro`, 并在此基础上增加:
//! - 菜单可调攻击间隔(`cooldown_ms`, 默认 3600 ms = 108 帧 @ 30fps)
//! - 通过 `cEnemy::updateDamage` (`main+0x97DDC`) 零冲突统计伤害并保障不死
//! - 每次读写游戏对象均经过 `mapped_integer` 校验, 杜绝 `[forge] [WARN]` 与实机空指针崩溃

use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering::Relaxed};

use crate::body;
use crate::game::*;
use crate::hitzone;
use crate::mem;

// --- 机关蛙核心常量(来自 arena_training.nro 反汇编) ---

const LOCK_POS: [f32; 3] = [1127.0, 15.0, 813.0];
const DEFAULT_YAW: u32 = 0x84FA;
const TURN_RATE_PER_FRAME: f32 = 1450.0;
const ARENA_ENGAGE_DIST_SQ: f32 = 2_190_400.0; // 1480^2
const STOMP_DIST_SQ: f32 = 656_100.0;          // 810^2

const MOTION_IDLE: u16 = 0x2C;
const MOTION_STOMP_A: u16 = 0x2D;
const MOTION_STOMP_B: u16 = 0x2E;
const MOTION_WATER: u16 = 0x2F;

const STOMP_A_YAW_OFFSET: u32 = 0xD2B0;
const STOMP_B_YAW_OFFSET: u32 = 0x2D50;
const STOMP_A_HIT_ROW: u32 = 0x23;
const STOMP_B_HIT_ROW: u32 = 0x24;

const STOMP_FIRE_FRAME: f32 = 74.0;
const STOMP_END_FRAME: f32 = 160.0;
const WATER_FIRE_FRAME: f32 = 51.0;
const WATER_END_FRAME: f32 = 129.0;
/// `MOTION_WATER (0x2F)` 头部最低点帧(200% 实机头部中心 `Y=181.7, Z=572.9`, 下沿 `Y=56.9`, 与实机低头打点一致)。
pub const HEAD_DOWN_FRAME: f32 = 49.0;

pub const MODE_BOTH: u8 = 0;
pub const MODE_STOMP: u8 = 1;
pub const MODE_WATER: u8 = 2;

pub const DEFAULT_COOLDOWN_MS: i32 = 3600;
pub const COOLDOWN_MIN_MS: i32 = 1000;
pub const COOLDOWN_MAX_MS: i32 = 8000;
pub const DEFAULT_HUD_SCALE: i32 = 100;
pub const HUD_SCALE_MIN: i32 = 50;
pub const HUD_SCALE_MAX: i32 = 200;

/// 不死保底血量比例: 当 `max_hp >= 1000` 时 `0.001f` 保底 >= 1 HP; 否则 `0.05f` 保底 >= 1 HP。
const MIN_HP_RATIO_LARGE_BITS: u32 = 0x3A83_126F; // 0.001f
const MIN_HP_RATIO_SMALL_BITS: u32 = 0x3D4C_CCCD; // 0.05f

// --- 跨线程可读写的原子配置与运行态 ---

pub static READY: AtomicBool = AtomicBool::new(false);
pub static BASE: AtomicU32 = AtomicU32::new(0);

pub static AUTO_ATTACKS: AtomicBool = AtomicBool::new(true);
pub static ATTACK_MODE: AtomicU8 = AtomicU8::new(MODE_BOTH);
pub static COOLDOWN_MS: AtomicU32 = AtomicU32::new(DEFAULT_COOLDOWN_MS as u32);
pub static RAGE_ENRAGED: AtomicBool = AtomicBool::new(false);
/// 头部姿态: `true` = 维持 `Motion 0x2F` 最低点帧(`49.0`)静止不动便于近战打头; `false` = 默认抬头待机(`0x2C`)。
pub static HEAD_DOWN_POSE: AtomicBool = AtomicBool::new(true);
pub static SHOW_HUD: AtomicBool = AtomicBool::new(true);
pub static HUD_SCALE: AtomicU32 = AtomicU32::new(DEFAULT_HUD_SCALE as u32);

/// 当前在训练场内追踪到的机关蛙对象指针(0 表示不在训练场或未刷新)。
pub static TRACKED_ENEMY: AtomicU32 = AtomicU32::new(0);
/// 当前帧本地猎人是否处于激活状态(供 HUD 判断何时显示)。
pub static PLAYER_ACTIVE: AtomicBool = AtomicBool::new(false);

pub static LAST_HIT: AtomicU32 = AtomicU32::new(0);
/// 最近一次命中的部位索引(`0..5`, `0xFF` 表示尚未命中或无部位直伤)。
pub static LAST_HIT_PART: AtomicU8 = AtomicU8::new(0xFF);
pub static TOTAL_DAMAGE: AtomicU32 = AtomicU32::new(0);
pub static HIT_COUNT: AtomicU32 = AtomicU32::new(0);

pub fn reset_stats() {
    LAST_HIT.store(0, Relaxed);
    LAST_HIT_PART.store(0xFF, Relaxed);
    TOTAL_DAMAGE.store(0, Relaxed);
    HIT_COUNT.store(0, Relaxed);
}

pub fn cooldown_frames() -> f32 {
    let ms = (COOLDOWN_MS.load(Relaxed) as i32).clamp(COOLDOWN_MIN_MS, COOLDOWN_MAX_MS);
    (ms as f32) * (30.0 / 1000.0)
}

/// 仅由游戏线程的 `HOOK_COMBAT_UPDATE` 访问的训练状态机。
struct Machine {
    enemy: u32,
    cooldown: f32,
    yaw: u32,
    target_yaw: u32,
    active_shell: u32,
    aim_pos: [f32; 3],
    desired_motion: u16,
    last_mode: u8,
    attack_fired: bool,
    water_ready: bool,
    stomp_flip: bool,
    hyper_vfx_tried: bool,
    holding_head_down: bool,
    orig_hz_ptrs: [u32; hitzone::PART_COUNT],
    body_cache: body::BodyCache,
    hyper_fx: body::HyperFxState,
}

impl Machine {
    const fn new() -> Self {
        Self {
            enemy: 0,
            cooldown: 108.0,
            yaw: DEFAULT_YAW,
            target_yaw: DEFAULT_YAW,
            active_shell: 0,
            aim_pos: LOCK_POS,
            desired_motion: MOTION_IDLE,
            last_mode: MODE_BOTH,
            attack_fired: false,
            water_ready: false,
            stomp_flip: false,
            hyper_vfx_tried: false,
            holding_head_down: false,
            orig_hz_ptrs: [0; hitzone::PART_COUNT],
            body_cache: body::BodyCache::new(),
            hyper_fx: body::HyperFxState::new(),
        }
    }

    fn reset(&mut self, base: u32, clear_stats: bool) {
        self.enemy = 0;
        self.cooldown = cooldown_frames();
        self.yaw = DEFAULT_YAW;
        self.target_yaw = DEFAULT_YAW;
        self.active_shell = 0;
        self.aim_pos = LOCK_POS;
        self.desired_motion = MOTION_IDLE;
        self.last_mode = ATTACK_MODE.load(Relaxed).min(MODE_WATER);
        self.attack_fired = false;
        self.water_ready = false;
        self.stomp_flip = false;
        self.hyper_vfx_tried = false;
        self.holding_head_down = false;
        self.orig_hz_ptrs = [0; hitzone::PART_COUNT];
        self.body_cache.clear();
        self.hyper_fx.reset(base);
        TRACKED_ENEMY.store(0, Relaxed);
        PLAYER_ACTIVE.store(false, Relaxed);
        if clear_stats {
            reset_stats();
        }
    }
}

struct SyncCell<T>(UnsafeCell<T>);
unsafe impl<T> Sync for SyncCell<T> {}

static MACHINE: SyncCell<Machine> = SyncCell(UnsafeCell::new(Machine::new()));

/// 将目标向量 `(dx, dz)` 近似转为 MHGU 16-bit 朝向角(与 `arena_training.nro` `0x0FF0` 逐指令一致)。
pub fn heading_to_target(dx: f32, dz: f32) -> u32 {
    let a = if dx < 0.0 { -dx } else { dx };
    let b = if dz < 0.0 { -dz } else { dz };
    let mn = if a < b { a } else { b };
    let mx_raw = if a > b { a } else { b };
    let mx = if mx_raw > 0.001 { mx_raw } else { 0.001 };
    let r = mn / mx;
    let mut ang = (r * (8192.0 + (1.0 - r) * 2847.0)) as u32;
    if a > b {
        ang = 0x4000u32.wrapping_sub(ang);
    }
    if dz < 0.0 {
        ang = 0x8000u32.wrapping_sub(ang);
    }
    if dx < 0.0 {
        ang = 0u32.wrapping_sub(ang);
    }
    ang & 0xFFFF
}

/// 读取当前帧缩放增量(`sTime+0x68`), 缺省 `1.0`, 钳制在 `[0.0, 4.0]`。
fn frame_delta(base: u32) -> f32 {
    let time_mgr = read_ptr(base, GLOBAL_TIME);
    if time_mgr == 0 {
        return 1.0;
    }
    let dt = read_f32(time_mgr + TIME_DELTA_OFF).unwrap_or(1.0);
    if !dt.is_finite() || dt < 0.0 {
        0.0
    } else if dt > 4.0 {
        4.0
    } else {
        dt
    }
}

/// 在 `sEnemy` 10 个槽位中查找激活的机关蛙(`anim+0xE8 == 0x3F`, `hp > 0`, `kind <= 9999`)。
fn find_toadversary(base: u32) -> Option<(u32, u32, u32)> {
    let mgr = read_ptr(base, GLOBAL_ENEMY_MGR);
    if mgr == 0 || !mem::mapped_integer(mgr + ENEMY_MGR_SLOTS_OFF, (ENEMY_SLOT_COUNT * 4) as u32, false) {
        return None;
    }
    for i in 0..ENEMY_SLOT_COUNT {
        let Some(enemy) = read_u32(mgr + ENEMY_MGR_SLOTS_OFF + (i as u32) * 4) else {
            continue;
        };
        if enemy == 0 {
            continue;
        }
        if read_u8(enemy + ACTOR_ACTIVE_OFF) != Some(1) {
            continue;
        }
        let Some(anim) = read_u32(enemy + ENEMY_ANIM_OFF) else {
            continue;
        };
        if anim == 0 || read_u8(anim + ANIM_MARKER_OFF) != Some(TOADVERSARY_ANIM_MARKER) {
            continue;
        }
        let Some(param) = read_u32(enemy + ENEMY_PARAM_OFF) else {
            continue;
        };
        if param == 0 {
            continue;
        }
        let Some(kind) = read_u16(param + PARAM_KIND_OFF) else {
            continue;
        };
        let Some(hp) = read_i32(param + PARAM_HP_OFF) else {
            continue;
        };
        if kind <= 9999 && hp > 0 {
            return Some((enemy, param, anim));
        }
    }
    None
}

/// 读取本地猎人坐标(若处于激活态)。
fn local_player_pos(base: u32) -> Option<[f32; 3]> {
    let pmgr = read_ptr(base, GLOBAL_PLAYER_MGR);
    if pmgr == 0 {
        return None;
    }
    let player = read_u32(pmgr + PLAYER_MGR_LOCAL_OFF)?;
    if player == 0 || read_u8(player + ACTOR_ACTIVE_OFF) != Some(1) {
        return None;
    }
    read_vec3(player + ACTOR_POS_OFF)
}

/// 若此前发射的水球仍在 `sShell` 活动表中且归属本机关蛙, 立即销毁之。
fn kill_active_shell(base: u32, enemy: u32, shell_slot: &mut u32) {
    let shell = *shell_slot;
    if shell == 0 {
        return;
    }
    *shell_slot = 0;
    let smgr = read_ptr(base, GLOBAL_SHELL_MGR);
    if smgr == 0 {
        return;
    }
    let list_base = smgr + SHELL_MGR_LIST_OFF;
    if !mem::mapped_integer(list_base, (SHELL_MGR_SLOTS * 4) as u32, false) {
        return;
    }
    let mut found = false;
    for i in 0..SHELL_MGR_SLOTS {
        if read_u32(list_base + (i as u32) * 4) == Some(shell) {
            found = true;
            break;
        }
    }
    if !found {
        return;
    }
    let Some(sparam) = read_u32(shell + SHELL_PARAM_OFF) else {
        return;
    };
    if sparam == 0 {
        return;
    }
    if read_u32(sparam + 4) == Some(WATER_SHELL_ID) && read_u32(sparam + 0x0C) == Some(enemy) {
        unsafe { call_shell_kill(base, shell) };
    }
}

/// 为水球弹体准备共享资源(`sShell+0x650 != 0` 表示已就绪)。
fn ensure_water_ready(base: u32, enemy: u32) -> bool {
    let smgr = read_ptr(base, GLOBAL_SHELL_MGR);
    if smgr == 0 {
        return false;
    }
    unsafe { call_shell_prepare(base, smgr, enemy, WATER_SHELL_ID) };
    read_u32(smgr + SHELL_MGR_READY_OFF).unwrap_or(0) != 0
}

/// 从机关蛙口部骨骼发射水球, 并按抛物线弹道校准初速度 `vy` 指向猎人位置。
fn spawn_water_projectile(base: u32, enemy: u32, param: u32, anim: u32, aim_yaw: u32, aim: [f32; 3]) -> u32 {
    let smgr = read_ptr(base, GLOBAL_SHELL_MGR);
    if smgr == 0 {
        return 0;
    }
    let Some(joints) = read_u32(enemy + ENEMY_JOINTS_OFF) else {
        return 0;
    };
    if joints == 0 {
        return 0;
    }
    let Some(muzzle_idx) = read_u8(anim + ANIM_MUZZLE_JOINT_OFF) else {
        return 0;
    };
    if muzzle_idx == 0xFF {
        return 0;
    }
    let muzzle_addr = joints + (muzzle_idx as u32) * JOINT_STRIDE + 0x40;
    let Some(muzzle) = read_vec3(muzzle_addr) else {
        return 0;
    };

    let spawn_param = unsafe { call_shell_alloc(base, 0x30, 0x10) };
    if spawn_param == 0 || !mem::mapped_integer(spawn_param, 0x30, true) {
        return 0;
    }
    // 填充 0x30 字节 spawn_param(全整数写, 避免编译器生成 NEON 向量清空)
    let _ = write_u32(spawn_param, base.wrapping_add(VTABLE_WATER_SPAWN));
    let _ = write_u32(spawn_param + 0x04, WATER_SHELL_ID);
    let _ = write_u32(spawn_param + 0x08, 0);
    let _ = write_u32(spawn_param + 0x0C, enemy);
    for off in (0x10..0x2C).step_by(4) {
        let _ = write_u32(spawn_param + off, 0);
    }
    let _ = write_u16(spawn_param + 0x2C, 0);
    let _ = write_u16(spawn_param + 0x2E, 0xFFFF);

    // 临时将怪物位置与朝向替换为口部骨骼与瞄准角, 调用原生生成后再立即还原
    let saved_pos = read_vec3(enemy + ACTOR_POS_OFF).unwrap_or(LOCK_POS);
    let saved_pitch = read_u32(param + PARAM_PITCH_OFF).unwrap_or(0);
    let saved_yaw = read_u32(param + PARAM_YAW_OFF).unwrap_or(DEFAULT_YAW);

    let _ = write_vec3(enemy + ACTOR_POS_OFF, muzzle);
    let _ = write_u32(param + PARAM_PITCH_OFF, 0);
    let _ = write_u32(param + PARAM_YAW_OFF, aim_yaw);

    let shell = unsafe { call_shell_spawn(base, smgr, spawn_param) };

    let _ = write_u32(param + PARAM_PITCH_OFF, saved_pitch);
    let _ = write_u32(param + PARAM_YAW_OFF, saved_yaw);
    let _ = write_vec3(enemy + ACTOR_POS_OFF, saved_pos);

    if shell == 0 {
        return 0;
    }

    // 同步弹体起点并解算抛物线垂直初速度 vy
    let _ = write_vec3(shell + ACTOR_POS_OFF, muzzle);
    let _ = write_vec3(shell + SHELL_POS2_OFF, muzzle);
    if let Some([vx, _, vz]) = read_vec3(shell + SHELL_VEL_OFF) {
        let denom_raw = vx * vx + vz * vz;
        let denom = if denom_raw.is_finite() && denom_raw > 1.0 { denom_raw } else { 1.0 };
        let dot = (aim[0] - muzzle[0]) * vx + (aim[2] - muzzle[2]) * vz;
        let mut t = dot / denom;
        if !t.is_finite() || t < 5.0 {
            t = 5.0;
        } else if t > 34.0 {
            t = 34.0;
        }
        let vy = (aim[1] + 50.0 - muzzle[1]) / t + 0.5 * 1.5 * t;
        if vy.is_finite() {
            let _ = write_f32(shell + SHELL_VEL_OFF + 4, vy);
        }
    }
    shell
}

/// 锁定机关蛙在斗技场指定位置、回满血并维持不死标记。
fn pin_toadversary(enemy: u32, param: u32) {
    let _ = write_vec3(enemy + ACTOR_POS_OFF, LOCK_POS);
    let _ = write_vec3(param + PARAM_POS_OFF, LOCK_POS);
    let _ = write_vec3(param + PARAM_VEL_OFF, [0.0, 0.0, 0.0]);
    let _ = write_u32(param + PARAM_PITCH_OFF, 0);
    let _ = write_f32(enemy + ENEMY_TIMER_OFF, 60.0);

    if let Some(max_hp) = read_i32(param + PARAM_MAX_HP_OFF) {
        if max_hp > 0 {
            let _ = write_i32(param + PARAM_HP_OFF, max_hp);
            let ratio_bits = if max_hp >= 1000 { MIN_HP_RATIO_LARGE_BITS } else { MIN_HP_RATIO_SMALL_BITS };
            let _ = write_u32(param + PARAM_MIN_HP_RATIO_OFF, ratio_bits);
        }
    }
    if let Some(flags) = read_u8(param + PARAM_IMMORTAL_OFF) {
        if flags & 1 == 0 {
            let _ = write_u8(param + PARAM_IMMORTAL_OFF, flags | 1);
        }
    }
}

/// 同步机关蛙怒气状态(`0` = 不怒, `1` = 怒): 状态变化时走引擎原生 `setRageState`,
/// 每帧锁死计时器/怒气积蓄值, 确保「挑战者」技能与怒气倍率即时生效且不会随受击或超时跳变。
fn sync_rage_state(base: u32, enemy: u32, param: u32) {
    let want: u8 = if RAGE_ENRAGED.load(Relaxed) { 1 } else { 0 };
    if read_u8(param + PARAM_RAGE_STATE_OFF) != Some(want) {
        unsafe { call_set_rage_state(base, enemy, want as u32) };
    }
    let _ = write_u8(param + PARAM_RAGE_STATE_OFF, want);
    if want == 1 {
        let _ = write_f32(param + PARAM_RAGE_TIMER_OFF, 9999.0);
    } else {
        let _ = write_f32(param + PARAM_RAGE_TIMER_OFF, 0.0);
        let _ = write_u16(param + PARAM_RAGE_BUILDUP_OFF, 0);
    }
}

/// 当任意狞猛部位启用且猎人已就绪时, 为 `sHit+0x2850` 一次性初始化狞猛蓄槽闪光特效句柄。
fn ensure_hyper_gauge_vfx(base: u32, shit_ctx: u32, player_ready: bool, tried: &mut bool) {
    if *tried || !player_ready || shit_ctx == 0 || body::hyper_mask() == 0 {
        return;
    }
    let res_a = read_u32(shit_ctx + SHIT_EFL_RES_A_OFF).unwrap_or(0);
    let res_b = read_u32(shit_ctx + SHIT_EFL_RES_B_OFF).unwrap_or(0);
    if res_a == 0 || res_b == 0 {
        return;
    }
    *tried = true;
    if read_u32(shit_ctx + SHIT_HYPER_VFX_OFF) == Some(0) {
        unsafe { call_hyper_gauge_vfx_init(base, shit_ctx) };
    }
}

/// 每帧由 `HOOK_COMBAT_UPDATE` (`main+0x16B15C`) 调用。
pub fn tick(base: u32, shit_ctx: u32) {
    let m = unsafe { &mut *MACHINE.0.get() };

    if !is_in_training_quest(base) {
        if m.enemy != 0 || TRACKED_ENEMY.load(Relaxed) != 0 {
            m.reset(base, true);
        }
        return;
    }

    let player_pos = local_player_pos(base);
    PLAYER_ACTIVE.store(player_pos.is_some(), Relaxed);

    let Some((enemy, param, anim)) = find_toadversary(base) else {
        if m.enemy != 0 || TRACKED_ENEMY.load(Relaxed) != 0 {
            m.reset(base, true);
        }
        return;
    };

    if m.enemy != enemy {
        m.reset(base, true);
        m.enemy = enemy;
        TRACKED_ENEMY.store(enemy, Relaxed);
    }

    // 锁定位置、清速度、回血与不死标志, 并同步各部位肉质、怒气状态、狞猛特效(含黑红雾)与受击框位置
    pin_toadversary(enemy, param);
    hitzone::sync_enemy(param, &mut m.orig_hz_ptrs);
    sync_rage_state(base, enemy, param);
    ensure_hyper_gauge_vfx(base, shit_ctx, player_pos.is_some(), &mut m.hyper_vfx_tried);
    body::sync_enemy(base, enemy, param, shit_ctx, &mut m.body_cache);
    m.hyper_fx.sync(base, enemy);

    let dt = frame_delta(base);
    let head_down = HEAD_DOWN_POSE.load(Relaxed);
    let auto = AUTO_ATTACKS.load(Relaxed);
    let mode = ATTACK_MODE.load(Relaxed).min(MODE_WATER);
    let mode_changed = m.last_mode != mode;
    m.last_mode = mode;

    let cur_motion = read_u16(enemy + ENEMY_MOTION_ID_OFF).unwrap_or(MOTION_IDLE);
    let cur_frame = read_f32(enemy + ENEMY_MOTION_FRAME_OFF).unwrap_or(0.0);

    // 1) 「低头固定（不动）」模式: 始终定格在 Motion 0x2F 最低点帧(49.0)与固定朝向,
    //    模型与原生受击框 1:1 对齐且完全静止不动(不会起身、转向或触发自动攻击)。
    if head_down {
        if m.desired_motion != MOTION_IDLE {
            unsafe { call_en_cancel_action(base, enemy) };
        }
        kill_active_shell(base, enemy, &mut m.active_shell);
        m.desired_motion = MOTION_IDLE;
        m.attack_fired = false;
        m.cooldown = cooldown_frames();
        m.target_yaw = DEFAULT_YAW;
        apply_yaw_and_motion(base, enemy, param, m, cur_motion, cur_frame, dt, false, true);
        return;
    }

    // 2) 「默认抬头（可动）」模式: 关闭自动攻击、猎人未就绪或切换攻击模式时, 立即中止当前动作并复位到待机
    let Some(ppos) = player_pos.filter(|_| auto && !mode_changed) else {
        if m.desired_motion != MOTION_IDLE {
            unsafe { call_en_cancel_action(base, enemy) };
        }
        kill_active_shell(base, enemy, &mut m.active_shell);
        m.desired_motion = MOTION_IDLE;
        m.attack_fired = false;
        m.cooldown = cooldown_frames();
        if !auto {
            m.target_yaw = DEFAULT_YAW;
        } else {
            m.target_yaw = m.yaw;
        }
        apply_yaw_and_motion(base, enemy, param, m, cur_motion, cur_frame, dt, auto, false);
        return;
    };

    // 状态机: 待机倒计时 -> 选招 -> 播放并触发判定/水球 -> 收招回待机
    if m.desired_motion == MOTION_IDLE {
        let mut next_cd = m.cooldown - dt;
        if !next_cd.is_finite() || next_cd < 0.0 {
            next_cd = 0.0;
        }
        m.cooldown = next_cd;

        let dx = ppos[0] - LOCK_POS[0];
        let dz = ppos[2] - LOCK_POS[2];
        let dist_sq = dx * dx + dz * dz;

        if dist_sq < ARENA_ENGAGE_DIST_SQ && next_cd == 0.0 {
            let aim_yaw = heading_to_target(dx, dz);
            let want_water = match mode {
                MODE_STOMP => false,
                MODE_WATER => true,
                _ => dist_sq > STOMP_DIST_SQ,
            };

            if want_water && (m.water_ready || ensure_water_ready(base, enemy)) {
                m.water_ready = true;
                m.desired_motion = MOTION_WATER;
                m.target_yaw = aim_yaw;
                m.aim_pos = ppos;
                m.attack_fired = false;
            } else {
                // 践踏 A / B 交替出招, 补偿动画自身偏转角
                let use_a = m.stomp_flip;
                m.stomp_flip = !use_a;
                if use_a {
                    m.desired_motion = MOTION_STOMP_A;
                    m.target_yaw = aim_yaw.wrapping_add(STOMP_A_YAW_OFFSET) & 0xFFFF;
                } else {
                    m.desired_motion = MOTION_STOMP_B;
                    m.target_yaw = aim_yaw.wrapping_add(STOMP_B_YAW_OFFSET) & 0xFFFF;
                }
                m.aim_pos = ppos;
                m.attack_fired = false;
            }
        }
    } else if !m.holding_head_down && cur_motion == m.desired_motion {
        match m.desired_motion {
            MOTION_STOMP_A | MOTION_STOMP_B => {
                if !m.attack_fired && cur_frame >= STOMP_FIRE_FRAME {
                    m.attack_fired = true;
                    let row = if m.desired_motion == MOTION_STOMP_A { STOMP_A_HIT_ROW } else { STOMP_B_HIT_ROW };
                    unsafe {
                        let _ = call_en_hitbox(base, enemy, row);
                    }
                }
                if cur_frame >= STOMP_END_FRAME {
                    m.desired_motion = MOTION_IDLE;
                    m.attack_fired = false;
                    m.cooldown = cooldown_frames();
                }
            }
            MOTION_WATER => {
                if !m.attack_fired && cur_frame >= WATER_FIRE_FRAME {
                    m.attack_fired = true;
                    kill_active_shell(base, enemy, &mut m.active_shell);
                    let dx = m.aim_pos[0] - LOCK_POS[0];
                    let dz = m.aim_pos[2] - LOCK_POS[2];
                    let aim_yaw = heading_to_target(dx, dz);
                    m.active_shell = spawn_water_projectile(base, enemy, param, anim, aim_yaw, m.aim_pos);
                }
                if cur_frame >= WATER_END_FRAME {
                    m.desired_motion = MOTION_IDLE;
                    m.attack_fired = false;
                    m.cooldown = cooldown_frames();
                }
            }
            _ => {
                m.desired_motion = MOTION_IDLE;
                m.attack_fired = false;
                m.cooldown = cooldown_frames();
            }
        }
    }

    apply_yaw_and_motion(base, enemy, param, m, cur_motion, cur_frame, dt, auto, false);
}

fn apply_yaw_and_motion(
    base: u32,
    enemy: u32,
    param: u32,
    m: &mut Machine,
    cur_motion: u16,
    cur_frame: f32,
    dt: f32,
    auto: bool,
    head_down: bool,
) {
    // 朝向平滑插值(每帧最大转向 1450 单位; 低头固定模式下 m.yaw == DEFAULT_YAW 零漂移)
    let max_step = (dt * TURN_RATE_PER_FRAME) as i32;
    if max_step >= 0 {
        let diff = (m.target_yaw.wrapping_sub(m.yaw) as i16) as i32;
        let step = diff.clamp(-max_step, max_step);
        m.yaw = m.yaw.wrapping_add(step as u32) & 0xFFFF;
    }
    let _ = write_u32(param + PARAM_YAW_OFF, m.yaw);

    // 头部姿态 = 低头固定（不动）: 直接零混合定格在 Motion 0x2F 第 49.0 帧(同时锁定 prev/cur 帧与 speed=0)
    if head_down {
        if !m.holding_head_down || cur_motion != MOTION_WATER {
            unsafe { call_en_motion_at(base, enemy, MOTION_WATER as u32, HEAD_DOWN_FRAME) };
            let _ = write_f32(enemy + ENEMY_MOTION_PREV_FRAME_OFF, HEAD_DOWN_FRAME);
            let _ = write_f32(enemy + ENEMY_MOTION_FRAME_OFF, HEAD_DOWN_FRAME);
            unsafe { call_en_speed(base, enemy, 0.0) };
            m.holding_head_down = true;
            return;
        }
        let prev_frame = read_f32(enemy + ENEMY_MOTION_PREV_FRAME_OFF).unwrap_or(HEAD_DOWN_FRAME);
        let drift_cur = cur_frame - HEAD_DOWN_FRAME;
        let drift_prev = prev_frame - HEAD_DOWN_FRAME;
        if !cur_frame.is_finite()
            || !prev_frame.is_finite()
            || drift_cur > 0.05
            || drift_cur < -0.05
            || drift_prev > 0.05
            || drift_prev < -0.05
        {
            let _ = write_f32(enemy + ENEMY_MOTION_PREV_FRAME_OFF, HEAD_DOWN_FRAME);
            let _ = write_f32(enemy + ENEMY_MOTION_FRAME_OFF, HEAD_DOWN_FRAME);
        }
        let cur_speed = read_f32(enemy + ENEMY_MOTION_SPEED_OFF).unwrap_or(-1.0);
        if cur_speed != 0.0f32 {
            unsafe { call_en_speed(base, enemy, 0.0) };
        }
        return;
    }

    // 从低头定格切回「默认抬头（可动）」或切换动作: 从第 0 帧重启目标动作
    let leaving_head_down = m.holding_head_down;
    m.holding_head_down = false;
    if leaving_head_down || cur_motion != m.desired_motion {
        unsafe { call_en_motion(base, enemy, m.desired_motion as u32) };
    }

    let desired_speed = if auto { 1.0f32 } else { 0.0f32 };
    let cur_speed = read_f32(enemy + ENEMY_MOTION_SPEED_OFF).unwrap_or(-1.0);
    if cur_speed != desired_speed {
        unsafe { call_en_speed(base, enemy, desired_speed) };
    }
}

// --- 伤害统计与不死结算(在 cEnemy::updateDamage hook 中调用, 纯整数操作, 不碰 VFP) ---

pub struct DamageSnapshot {
    pub param: u32,
    pub hp_before: i32,
    pub max_hp: i32,
    pub queued_dmg: i32,
    pub queued_hits: u32,
    pub hit_part: u8,
}

/// 在原生 `cEnemy::updateDamage` 执行前采样待结算部位伤害与直伤, 并确保不死保底到位。
/// 纯整数读写, 不涉及任何浮点运算。
pub fn before_update_damage(enemy: u32) -> Option<DamageSnapshot> {
    if enemy == 0 || enemy != TRACKED_ENEMY.load(Relaxed) {
        return None;
    }
    let param = read_u32(enemy + ENEMY_PARAM_OFF)?;
    if param == 0 {
        return None;
    }
    let max_hp = read_i32(param + PARAM_MAX_HP_OFF)?;
    if max_hp <= 0 {
        return None;
    }
    let mut hp_before = read_i32(param + PARAM_HP_OFF).unwrap_or(max_hp);
    if hp_before <= 0 {
        hp_before = max_hp;
        let _ = write_i32(param + PARAM_HP_OFF, max_hp);
    }

    // 汇总 8 个部位槽([+0x488 + p*2])与直伤槽([+0x5D66])中的待结算伤害, 并记录主命中部位
    let mut queued_dmg: i32 = 0;
    let mut queued_hits: u32 = 0;
    let mut best_part: u8 = 0xFF;
    let mut best_part_dmg: i32 = 0;
    if mem::mapped_integer(param + PARAM_PART_DMG_OFF, (PARAM_PART_COUNT * 2) as u32, false) {
        for p in 0..PARAM_PART_COUNT {
            if let Some(d) = read_i16(param + PARAM_PART_DMG_OFF + (p as u32) * 2) {
                if d > 0 {
                    let di = d as i32;
                    queued_dmg = queued_dmg.saturating_add(di);
                    queued_hits = queued_hits.saturating_add(1);
                    if p < hitzone::PART_COUNT && di > best_part_dmg {
                        best_part_dmg = di;
                        best_part = p as u8;
                    }
                }
            }
        }
    }
    if let Some(direct) = read_i16(param + PARAM_DIRECT_DMG_OFF) {
        if direct > 0 {
            queued_dmg = queued_dmg.saturating_add(direct as i32);
            queued_hits = queued_hits.saturating_add(1);
        }
    }

    // 设置引擎原生不死位 + 最低血量比例(纯整数字写入, 即使一击超过 max_hp 也绝不致死)
    if let Some(flags) = read_u8(param + PARAM_IMMORTAL_OFF) {
        if flags & 1 == 0 {
            let _ = write_u8(param + PARAM_IMMORTAL_OFF, flags | 1);
        }
    }
    let ratio_bits = if max_hp >= 1000 { MIN_HP_RATIO_LARGE_BITS } else { MIN_HP_RATIO_SMALL_BITS };
    let _ = write_u32(param + PARAM_MIN_HP_RATIO_OFF, ratio_bits);

    Some(DamageSnapshot { param, hp_before, max_hp, queued_dmg, queued_hits, hit_part: best_part })
}

/// 在原生 `cEnemy::updateDamage` 返回后统计实际扣血并立即恢复满血。
pub fn after_update_damage(snap: DamageSnapshot) {
    let hp_after = read_i32(snap.param + PARAM_HP_OFF).unwrap_or(snap.hp_before);
    let _ = write_i32(snap.param + PARAM_HP_OFF, snap.max_hp);

    let hp_delta = snap.hp_before.saturating_sub(hp_after).max(0);
    // 若单次伤害触及最低保底血量(超杀), 采用排队伤害作为真实伤害值
    let floor_est = if snap.max_hp >= 1000 { snap.max_hp / 1000 } else { snap.max_hp / 20 };
    let dmg = if hp_after <= floor_est.max(1) && snap.queued_dmg > hp_delta {
        snap.queued_dmg
    } else if hp_delta > 0 {
        hp_delta
    } else {
        snap.queued_dmg
    };

    if dmg > 0 {
        let hits = if snap.queued_hits > 0 { snap.queued_hits } else { 1 };
        LAST_HIT.store(dmg as u32, Relaxed);
        if snap.hit_part < hitzone::PART_COUNT as u8 {
            LAST_HIT_PART.store(snap.hit_part, Relaxed);
        }
        TOTAL_DAMAGE.fetch_add(dmg as u32, Relaxed);
        HIT_COUNT.fetch_add(hits, Relaxed);
    }
}
