/// 命中捕获与技能/斩味事件捕获: 游戏线程的 hook, 把"攻击命中"变成 [`Hit`], 把"节弹 / 利刃省斩 / 磨刀回斩"变成 [`ProcEvent`]。
///
/// 所有 hook 都跑在游戏线程上。这里不加锁、不写日志、不碰文件、不用浮点/NEON;
/// 跨线程的数据只有 [`crate::queue`] 和几个原子量。指针每次都重新读、重新确认可读。

use core::ffi::c_void;
use core::mem::transmute;
use core::sync::atomic::Ordering::Relaxed;
use core::sync::atomic::{AtomicBool, AtomicU32};

use crate::game;
use crate::hooks::{self, Original};
use crate::mem;
use crate::names::MoveCtx;
use crate::queue;

/// 攻击者是猎人(4 个玩家槽之一)。
pub const FLAG_HUNTER: u32 = 1 << 0;
/// 攻击者是本机玩家。
pub const FLAG_LOCAL: u32 = 1 << 1;
/// 这一击吃物理肉质且已查到部位表项: `zone` 为有效肉质值(0..=255)。
pub const FLAG_HITZONE: u32 = 1 << 2;
/// 读到了命中位置。
pub const FLAG_POSITION: u32 = 1 << 3;
/// 玩家表读不到(不在任务里, 或者偏移失效): 分不清攻击者是谁。
pub const FLAG_NO_ROSTER: u32 = 1 << 4;
/// 菜单的测试飘字: 画在屏幕中间, 不需要相机。
pub const FLAG_PINNED: u32 = 1 << 5;
/// 中毒单跳伤害(来自 `POISON_UPDATE`, 不经过 `HIT_DISPATCH`)。
pub const FLAG_POISON: u32 = 1 << 6;
/// 爆破触发伤害(来自 `BLAST_PROC`, 不经过 `HIT_DISPATCH`)。
pub const FLAG_BLAST: u32 = 1 << 7;
/// 命中瞬间目标大型怪物处于怒态(`enemy_param+0x518 == 1`, 与挑战者技能判定 `main+0x8172C` 一致)。
pub const FLAG_ENRAGED: u32 = 1 << 8;
/// 命中前读到了有效的怪物剩余血量(`hp_rem` 可用于统计层扣血封顶, 排除斩杀溢出与锁血冗余伤害)。
pub const FLAG_HP_KNOWN: u32 = 1 << 9;

/// 五属性种类(显示顺序: 火/水/雷/冰/龙; 游戏 `TYPE_DAMAGE` 码为 5 火 / 6 水 / 7 雷 / 8 龙 / 9 冰)。
pub const ELEM_NONE: u8 = 0;
pub const ELEM_FIRE: u8 = 1;
pub const ELEM_WATER: u8 = 2;
pub const ELEM_THUNDER: u8 = 3;
pub const ELEM_ICE: u8 = 4;
pub const ELEM_DRAGON: u8 = 5;

/// 技能/斩味/磨刀队列事件类别(`ProcEvent::kind`)。
pub const PROC_AMMO_SAVER: u8 = 1;
pub const PROC_RS_SKILL_RNG: u8 = 2;
pub const PROC_RS_SKILL_HALF: u8 = 3;
pub const PROC_RS_DB_BUILTIN: u8 = 4;
pub const PROC_HEAVY_POLISH: u8 = 5;
pub const PROC_SHARPEN: u8 = 6;

/// 磨刀/回斩来源细分(`ProcEvent::sub`, 当 `kind == PROC_SHARPEN`):
/// 0..=2 技能磨刀, 3..=4 风格自带磨刀, 5..=10 武器/狩技/道具/其他磨刀。
pub const SHARPEN_SKILL_BLADESCALE: u8 = 0;
pub const SHARPEN_SKILL_CHAL_SHEATH: u8 = 1;
pub const SHARPEN_SKILL_BLADESCALE_COMBO: u8 = 2;
pub const SHARPEN_STYLE_VALOR_DB: u8 = 3;
pub const SHARPEN_STYLE_ALCHEMY: u8 = 4;
pub const SHARPEN_WEAPON_SEREGIOS: u8 = 5;
pub const SHARPEN_ART_READINESS: u8 = 6;
pub const SHARPEN_ITEM_SNS_OIL: u8 = 7;
pub const SHARPEN_KINSECT: u8 = 8;
pub const SHARPEN_ITEM_WHETSTONE: u8 = 9;
pub const SHARPEN_OTHER: u8 = 10;
pub const SHARPEN_SOURCE_COUNT: usize = 11;

/// 挑战者实装等级(`hunt_stats::HuntSummary::chal_level`)。
pub const CHAL_NONE: u8 = 0;
pub const CHAL_LV1: u8 = 1;
pub const CHAL_LV2: u8 = 2;
pub const CHAL_PROWLER: u8 = 3;

/// 技能触发/磨刀事件队列里的一条记录。
#[derive(Clone, Copy)]
pub struct ProcEvent {
    pub frame: u32,
    pub kind: u8,
    pub sub: u8,
    pub flag: u8,
    pub value: u16,
}

impl ProcEvent {
    pub fn from_words(words: &[u32; queue::PROC_WORDS]) -> Self {
        Self {
            frame: words[0],
            kind: words[1] as u8,
            sub: (words[1] >> 8) as u8,
            flag: (words[1] >> 16) as u8,
            value: words[2] as u16,
        }
    }
}

/// 空挥/空射调试队列里的一条记录(仅调试屏幕显示或诊断日志开启时入队)。
#[derive(Clone, Copy)]
pub struct Swing {
    pub time_ms: u32,
    pub frame: u32,
    pub seq: u16,
    pub mv: u16,
    pub owner_kind: u8,
    pub shot_kind: u8,
    pub has_act: bool,
    pub act_st: u16,
    pub act_no: u16,
    pub key: [u8; game::KEY_BYTES],
    pub ctx: MoveCtx,
}

impl Swing {
    pub fn from_words(words: &[u32; queue::SWING_WORDS]) -> Self {
        let mut key = [0u8; game::KEY_BYTES];
        for (bytes, word) in key.chunks_exact_mut(4).zip(&words[5..10]) {
            bytes.copy_from_slice(&word.to_le_bytes());
        }
        Self {
            time_ms: words[0],
            frame: words[1],
            seq: words[2] as u16,
            mv: (words[2] >> 16) as u16,
            owner_kind: words[3] as u8,
            shot_kind: (words[3] >> 8) as u8,
            has_act: (words[3] >> 24) != 0,
            act_st: words[4] as u16,
            act_no: (words[4] >> 16) as u16,
            key,
            ctx: MoveCtx::from_words(words[10], words[11]),
        }
    }
}

/// 队列里的一条命中。世界坐标以 `f32` 位模式保存, 肉质为精确整数。
#[derive(Clone, Copy)]
pub struct Hit {
    /// 入队时刻(插件的毫秒时钟)。
    pub time_ms: u32,
    /// 入队时的帧号(绘制线程每帧 +1, 见 [`FRAME`])。只给诊断日志用: 两次命中隔了几帧。
    pub frame: u32,
    /// 显示的伤害: 乘过怪物全体防御率的值(见 [`shown_damage`])。
    pub damage: u16,
    pub flags: u32,
    /// 会心结果: 0 / [`game::AFFINITY_FEEBLE`] / [`game::AFFINITY_CRITICAL`]。
    pub affinity: u8,
    /// 生效的物理肉质(0..=255, 例如 45 / 65); 仅 `flags & FLAG_HITZONE != 0` 时有效。
    pub zone: u8,
    /// 命中点世界坐标的 `f32` 位模式。
    pub pos: [u32; 3],
    /// 招式键的 20 个输入字节, 顺序同 [`game::KEY_FIELDS`]。
    pub key: [u8; game::KEY_BYTES],
    /// 判定构建入口捕获的精确上下文(未命中缓存时为 [`MoveCtx::NONE`])。
    pub ctx: MoveCtx,
    // 以下只给诊断日志用。
    pub part: u8,
    pub mode: u8,
    pub owner_kind: u8,
    pub shot_kind: u8,
    /// `part_damage` 的 `damage` 参数和返回值。
    pub raw: u16,
    pub scaled: u16,
    pub owner: u32,
    /// 部位伤害的目标对象地址(hook 参数, 不读它指向的内存)。
    pub target: u32,
    /// 怪物形态 `(variant << 8) | species`(`actor+0xB5F0` 低 16 位, 读不到为 0)。
    pub em_type: u16,
    /// `TYPE_DAMAGE` 报告的未乘防御率物理/属性伤害整数(用于实验性物理+属性拆分显示)。
    pub phys_raw: u16,
    pub elem_raw: u16,
    /// 属性种类(0 无 / 1 火 / 2 水 / 3 雷 / 4 冰 / 5 龙)。
    pub elem_kind: u8,
    /// 本次命中生效前目标怪物的剩余有效血量(扣除本帧此前待结算部位伤害, 封顶 65535);
    /// 仅 `flags & FLAG_HP_KNOWN != 0` 时有效。
    pub hp_rem: u16,
}

impl Hit {
    /// [`report`] 写进队列的布局的逆。
    pub fn from_words(words: &[u32; queue::WORDS]) -> Self {
        let mut key = [0u8; game::KEY_BYTES];
        for (bytes, word) in key.chunks_exact_mut(4).zip(&words[6..11]) {
            bytes.copy_from_slice(&word.to_le_bytes());
        }
        Self {
            time_ms: words[0],
            frame: words[15],
            damage: words[1] as u16,
            flags: ((words[1] >> 16) & 0xFF) | (((words[19] >> 16) & 0xFF) << 8),
            affinity: (words[1] >> 24) as u8,
            zone: words[2] as u8,
            elem_kind: (words[2] >> 8) as u8,
            hp_rem: (words[2] >> 16) as u16,
            pos: [words[3], words[4], words[5]],
            key,
            ctx: MoveCtx::from_words(words[16], words[17]),
            part: words[11] as u8,
            mode: (words[11] >> 8) as u8,
            owner_kind: (words[11] >> 16) as u8,
            shot_kind: (words[11] >> 24) as u8,
            raw: words[12] as u16,
            scaled: (words[12] >> 16) as u16,
            owner: words[13],
            target: words[14],
            phys_raw: words[18] as u16,
            elem_raw: (words[18] >> 16) as u16,
            em_type: words[19] as u16,
        }
    }
}

// ---------------------------------------------------------------- 精确上下文缓存(游戏线程, 无锁纯整数)

/// 2 路组相联上下文缓存: 128 槽 × 16 字节 = 2 KB `.bss`, 足够同时容纳 4 名猎人 + 几十枚飞行中弹道/炮击/瓶爆。
const CTX_SLOTS: usize = 128;
const CTX_VALID: u32 = 1 << 31;

struct CtxSlot {
    hit_ptr: AtomicU32,
    seq_valid: AtomicU32,
    ctx0: AtomicU32,
    ctx1: AtomicU32,
}

impl CtxSlot {
    const fn new() -> Self {
        Self {
            hit_ptr: AtomicU32::new(0),
            seq_valid: AtomicU32::new(0),
            ctx0: AtomicU32::new(0),
            ctx1: AtomicU32::new(0),
        }
    }
}

static CTX_CACHE: [CtxSlot; CTX_SLOTS] = [const { CtxSlot::new() }; CTX_SLOTS];
static CTX_HAND: AtomicU32 = AtomicU32::new(0);

#[inline(always)]
fn ctx_bucket(hit: u32) -> usize {
    (((hit >> 4) ^ (hit >> 11)) as usize) & (CTX_SLOTS - 2)
}

#[inline(never)]
fn ctx_store(hit: u32, seq: u16, ctx0: u32, ctx1: u32) {
    if hit == 0 || ctx0 == 0 {
        return;
    }
    let base = ctx_bucket(hit);
    let way = if CTX_CACHE[base].hit_ptr.load(Relaxed) == hit {
        0
    } else if CTX_CACHE[base + 1].hit_ptr.load(Relaxed) == hit {
        1
    } else if CTX_CACHE[base].seq_valid.load(Relaxed) == 0 {
        0
    } else if CTX_CACHE[base + 1].seq_valid.load(Relaxed) == 0 {
        1
    } else {
        let h = CTX_HAND.load(Relaxed).wrapping_add(1);
        CTX_HAND.store(h, Relaxed);
        (h & 1) as usize
    };
    let slot = &CTX_CACHE[base + way];
    slot.seq_valid.store(0, Relaxed);
    slot.hit_ptr.store(hit, Relaxed);
    slot.ctx0.store(ctx0, Relaxed);
    slot.ctx1.store(ctx1, Relaxed);
    slot.seq_valid.store(CTX_VALID | seq as u32, Relaxed);
}

#[inline(never)]
fn ctx_lookup(hit: u32, seq: u16) -> (u32, u32) {
    if hit == 0 {
        return (0, 0);
    }
    let base = ctx_bucket(hit);
    let want = CTX_VALID | seq as u32;
    let s0 = &CTX_CACHE[base];
    if s0.hit_ptr.load(Relaxed) == hit && s0.seq_valid.load(Relaxed) == want {
        return (s0.ctx0.load(Relaxed), s0.ctx1.load(Relaxed));
    }
    let s1 = &CTX_CACHE[base + 1];
    if s1.hit_ptr.load(Relaxed) == hit && s1.seq_valid.load(Relaxed) == want {
        return (s1.ctx0.load(Relaxed), s1.ctx1.load(Relaxed));
    }
    (0, 0)
}

// ---------------------------------------------------------------- 进行中的命中分发

/// 嵌套深度上限。正常情况下只有 1 层; 超出的层不记录, 游戏照常运行。
const DEPTH: usize = 4;
const ZONED: u32 = 1;
const REPORTED: u32 = 2;
const HIT_OK: u32 = 4;
const PARAM_OK: u32 = 8;
const HP_KNOWN: u32 = 16;
const ENRAGED: u32 = 32;

/// 一次还没返回的命中分发。字段用原子量只是为了让编译器逐字读写(不生成 NEON 拷贝),
/// 它们只在游戏线程上访问。
struct Pending {
    hit: AtomicU32,
    target: AtomicU32,
    param: AtomicU32,
    em_type: AtomicU32,
    pos: AtomicU32,
    zone: AtomicU32,
    hp_rem: AtomicU32,
    state: AtomicU32,
    shown: AtomicU32,
    part_mode: AtomicU32,
    dmg_ret: AtomicU32,
    phys_raw: AtomicU32,
    elem_raw: AtomicU32,
    elem_kind: AtomicU32,
}

impl Pending {
    const fn new() -> Self {
        Self {
            hit: AtomicU32::new(0),
            target: AtomicU32::new(0),
            param: AtomicU32::new(0),
            em_type: AtomicU32::new(0),
            pos: AtomicU32::new(0),
            zone: AtomicU32::new(0),
            hp_rem: AtomicU32::new(0),
            state: AtomicU32::new(0),
            shown: AtomicU32::new(0),
            part_mode: AtomicU32::new(0),
            dmg_ret: AtomicU32::new(0),
            phys_raw: AtomicU32::new(0),
            elem_raw: AtomicU32::new(0),
            elem_kind: AtomicU32::new(ELEM_NONE as u32),
        }
    }
}

static STACK: [Pending; DEPTH] = [const { Pending::new() }; DEPTH];
static DEPTH_NOW: AtomicU32 = AtomicU32::new(0);

/// main 模块基址, [`install`] 时写入。
static TEXT: AtomicU32 = AtomicU32::new(0);
/// 绘制线程维护的毫秒时钟, 入队时盖时间戳用。
pub static NOW_MS: AtomicU32 = AtomicU32::new(0);
/// 绘制线程的帧号, 入队时盖上, 诊断日志据此算两次命中隔了几帧。
pub static FRAME: AtomicU32 = AtomicU32::new(0);
/// 是否捕获空挥/空射事件进调试队列(由绘制线程同步 `settings.debug_hud || settings.diagnostic`)。
static SWING_CAPTURE: AtomicBool = AtomicBool::new(false);

pub fn set_swing_capture(enabled: bool) {
    SWING_CAPTURE.store(enabled, Relaxed);
}

static DISPATCH: Original = Original::new();
static AFFINITY: Original = Original::new();
static PART_DAMAGE: Original = Original::new();
static PLAYER_HIT_APPLY: Original = Original::new();
static SHELL_HIT_SETUP: Original = Original::new();
static PROWLER_HIT_APPLY: Original = Original::new();
static TYPE_DAMAGE: Original = Original::new();
static POISON_UPDATE: Original = Original::new();
static BLAST_PROC: Original = Original::new();
static AMMO_CONSUME: Original = Original::new();
static SHARPNESS_CHANGE: Original = Original::new();
static CHALLENGE_SHEATH: Original = Original::new();
static ROLL_SHARPEN: Original = Original::new();
static ABS_READINESS: Original = Original::new();
static WHETSTONE_ACT: Original = Original::new();
static VALOR_DB_SHARPEN: Original = Original::new();

/// 磨刀调用上下文(只在游戏线程读写; 区分技能 / 风格 / 武器 / 狩技 / 道具磨刀)。
const SHARP_CTX_NONE: u32 = 0;
const SHARP_CTX_CHAL_SHEATH: u32 = 1;
const SHARP_CTX_ROLL: u32 = 2;
const SHARP_CTX_READINESS: u32 = 3;
const SHARP_CTX_WHETSTONE: u32 = 4;
const SHARP_CTX_VALOR_DB: u32 = 5;
static SHARP_CTX: AtomicU32 = AtomicU32::new(SHARP_CTX_NONE);

pub fn install(text: u32) {
    TEXT.store(text, Relaxed);
    unsafe {
        hooks::install(0, text, game::HIT_DISPATCH, on_dispatch as *const c_void, &DISPATCH);
        hooks::install(1, text, game::AFFINITY, on_affinity as *const c_void, &AFFINITY);
        hooks::install(2, text, game::PART_DAMAGE, on_part_damage as *const c_void, &PART_DAMAGE);
        hooks::install(5, text, game::PLAYER_HIT_APPLY, on_player_hit_apply as *const c_void, &PLAYER_HIT_APPLY);
        hooks::install(6, text, game::SHELL_HIT_SETUP, on_shell_hit_setup as *const c_void, &SHELL_HIT_SETUP);
        hooks::install(7, text, game::PROWLER_HIT_APPLY, on_prowler_hit_apply as *const c_void, &PROWLER_HIT_APPLY);
        hooks::install(8, text, game::TYPE_DAMAGE, on_type_damage as *const c_void, &TYPE_DAMAGE);
        hooks::install(9, text, game::POISON_UPDATE, on_poison_update as *const c_void, &POISON_UPDATE);
        hooks::install(10, text, game::BLAST_PROC, on_blast_proc as *const c_void, &BLAST_PROC);
        hooks::install(11, text, game::AMMO_CONSUME, on_ammo_consume as *const c_void, &AMMO_CONSUME);
        hooks::install(12, text, game::SHARPNESS_CHANGE, on_sharpness_change as *const c_void, &SHARPNESS_CHANGE);
        hooks::install(13, text, game::CHALLENGE_SHEATH, on_challenge_sheath as *const c_void, &CHALLENGE_SHEATH);
        hooks::install(14, text, game::ROLL_SHARPEN, on_roll_sharpen as *const c_void, &ROLL_SHARPEN);
        hooks::install(15, text, game::ABS_READINESS, on_abs_readiness as *const c_void, &ABS_READINESS);
        hooks::install(16, text, game::WHETSTONE_ACT, on_whetstone_act as *const c_void, &WHETSTONE_ACT);
        hooks::install(17, text, game::VALOR_DB_SHARPEN, on_valor_db_sharpen as *const c_void, &VALOR_DB_SHARPEN);
    }
}

// ---------------------------------------------------------------- detour

type DispatchFn = unsafe extern "C" fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32;
type AffinityFn = unsafe extern "C" fn(u32, u32, u32, u32, u32, u32) -> u32;
type PartDamageFn = unsafe extern "C" fn(u32, u32, u32, u32) -> u32;
type PlayerHitApplyFn = unsafe extern "C" fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32;
type ShellHitSetupFn = unsafe extern "C" fn(u32, u32, u32, u32, u32, u32, u32) -> u32;
type ProwlerHitApplyFn = unsafe extern "C" fn(u32, u32, u32, u32, u32) -> u32;
type TypeDamageFn = unsafe extern "C" fn(u32, u32, u32, u32, u32, u32) -> u32;
type ActorFn = unsafe extern "C" fn(u32) -> u32;
type Player2Fn = unsafe extern "C" fn(u32, u32) -> u32;
type Player3Fn = unsafe extern "C" fn(u32, u32, u32) -> u32;

/// 游戏函数读 4 个寄存器参数和 4 个栈参数(main+0x170988, +0x170AB4), 全部原样转发。
unsafe extern "C" fn on_dispatch(ctx: u32, hit: u32, target: u32, pos: u32, s0: u32, s1: u32, s2: u32, s3: u32) -> u32 {
    let Some(original) = (unsafe { transmute::<usize, Option<DispatchFn>>(DISPATCH.addr()) }) else { return 0 };
    let pushed = enter(hit, target, pos);
    let result = unsafe { original(ctx, hit, target, pos, s0, s1, s2, s3) };
    leave(pushed);
    result
}

/// 6 个整数参数: `(ctx, hit, target, zone_info, attacker, &out_crit_mult)`。
/// 全部猎人与猎猫/随从攻击都在 [`PART_DAMAGE`] 之前经过它; 返回后读真实物理肉质。
unsafe extern "C" fn on_affinity(ctx: u32, hit: u32, target: u32, zone_info: u32, attacker: u32, out_mult: u32) -> u32 {
    let Some(original) = (unsafe { transmute::<usize, Option<AffinityFn>>(AFFINITY.addr()) }) else { return 0 };
    let result = unsafe { original(ctx, hit, target, zone_info, attacker, out_mult) };
    note_affinity_zone(hit, target, zone_info, attacker);
    result
}

unsafe extern "C" fn on_part_damage(target: u32, part: u32, damage: u32, mode: u32) -> u32 {
    let Some(original) = (unsafe { transmute::<usize, Option<PartDamageFn>>(PART_DAMAGE.addr()) }) else { return 0 };
    let snap = snapshot_part_target(target);
    let result = unsafe { original(target, part, damage, mode) };
    record_part_damage(target, part, damage, mode, result, snap);
    result
}

/// 6 个整数参数: `(target, part, dmg_type, phys, elem, mode)`。
/// 位于 `PART_DAMAGE` 之后、`HIT_DISPATCH` 返回之前; 无额外内存查询, 只把物理/属性分量暂存进 `Pending`。
unsafe extern "C" fn on_type_damage(target: u32, part: u32, dmg_type: u32, phys: u32, elem: u32, mode: u32) -> u32 {
    let Some(original) = (unsafe { transmute::<usize, Option<TypeDamageFn>>(TYPE_DAMAGE.addr()) }) else { return 0 };
    let result = unsafe { original(target, part, dmg_type, phys, elem, mode) };
    note_type_damage(target, dmg_type, phys, elem);
    result
}

/// 怪物中毒周期更新 `(actor)`: 返回后读 `param+0x5D66`, 非零即本帧发生一次毒跳伤。
unsafe extern "C" fn on_poison_update(actor: u32) -> u32 {
    let Some(original) = (unsafe { transmute::<usize, Option<ActorFn>>(POISON_UPDATE.addr()) }) else { return 0 };
    let result = unsafe { original(actor) };
    after_poison_update(actor);
    result
}

/// 怪物爆破触发 `(actor)`: 对比调用前后 `param+0x488 + part*2` 的差值得到本次真实爆破伤害。
unsafe extern "C" fn on_blast_proc(actor: u32) -> u32 {
    let Some(original) = (unsafe { transmute::<usize, Option<ActorFn>>(BLAST_PROC.addr()) }) else { return 0 };
    let before = read_blast_before(actor);
    let result = unsafe { original(actor) };
    after_blast_proc(actor, before);
    result
}

/// 猎人近战、通用攻击、近战狩技及 `0x2B7520` 狩技壳判定构建
/// `(player, owner, shot_owner, owner_kind, hit, table_kind, hit_idx, flags)`。
unsafe extern "C" fn on_player_hit_apply(
    player: u32,
    owner: u32,
    shot_owner: u32,
    owner_kind: u32,
    hit: u32,
    table_kind: u32,
    hit_idx: u32,
    flags: u32,
) -> u32 {
    let Some(original) = (unsafe { transmute::<usize, Option<PlayerHitApplyFn>>(PLAYER_HIT_APPLY.addr()) }) else {
        return 0;
    };
    let before = read_hit_state(hit);
    let result = unsafe { original(player, owner, shot_owner, owner_kind, hit, table_kind, hit_idx, flags) };
    after_player_apply(player, shot_owner, hit, table_kind, hit_idx, before, SWING_CAPTURE.load(Relaxed));
    result
}

/// 弹道/炮击/弓箭/瓶爆/猎虫/猎猫壳判定构建 `(shell, slot_idx, hit_idx, sub_idx, +3 栈参数)`。
/// 怪物壳(虚表不在 `SHELL_VTABLES`)在调试关闭时仅做 1 次虚表读即跳过。
unsafe extern "C" fn on_shell_hit_setup(
    shell: u32,
    slot_idx: u32,
    hit_idx: u32,
    sub_idx: u32,
    s0: u32,
    s1: u32,
    s2: u32,
) -> u32 {
    let Some(original) = (unsafe { transmute::<usize, Option<ShellHitSetupFn>>(SHELL_HIT_SETUP.addr()) }) else {
        return 0;
    };
    let capture = SWING_CAPTURE.load(Relaxed);
    let shell_id = read_shell_id(shell);
    let hit = if (shell_id.is_some() || capture) && slot_idx < game::SHELL_HIT_SLOTS {
        shell.checked_add(game::SHELL_HIT_BASE + slot_idx * game::HIT_STRIDE)
    } else {
        None
    };
    let before = hit.and_then(read_hit_state);
    let result = unsafe { original(shell, slot_idx, hit_idx, sub_idx, s0, s1, s2) };
    if let Some(hit) = hit {
        after_shell_setup(shell, hit, shell_id, hit_idx, sub_idx, before, capture);
    }
    result
}

/// 猎猫(`we15`)/随从近战与狩技判定构建 `(owner, hit, hit_idx, flags, s0)`。
unsafe extern "C" fn on_prowler_hit_apply(owner: u32, hit: u32, hit_idx: u32, flags: u32, s0: u32) -> u32 {
    let Some(original) = (unsafe { transmute::<usize, Option<ProwlerHitApplyFn>>(PROWLER_HIT_APPLY.addr()) }) else {
        return 0;
    };
    let before = read_hit_state(hit);
    let result = unsafe { original(owner, hit, hit_idx, flags, s0) };
    after_prowler_apply(owner, hit, hit_idx, before, SWING_CAPTURE.load(Relaxed));
    result
}

/// 弹药/瓶子消耗与节弹判定 `(player, item_id, delta) -> u32`。
unsafe extern "C" fn on_ammo_consume(player: u32, item_id: u32, delta: u32) -> u32 {
    let Some(original) = (unsafe { transmute::<usize, Option<Player3Fn>>(AMMO_CONSUME.addr()) }) else { return 0 };
    let check = before_ammo_consume(player, delta as i32);
    let result = unsafe { original(player, item_id, delta) };
    if let Some((saved, amount)) = check {
        push_proc(PROC_AMMO_SAVER, 0, saved as u8, amount);
    }
    result
}

/// 斩味增减核心 `(player, delta, ignore_skills) -> u32`。
unsafe extern "C" fn on_sharpness_change(player: u32, delta: u32, ignore_skills: u32) -> u32 {
    let Some(original) = (unsafe { transmute::<usize, Option<Player3Fn>>(SHARPNESS_CHANGE.addr()) }) else { return 0 };
    let before = before_sharpness_change(player);
    let result = unsafe { original(player, delta, ignore_skills) };
    if let Some((equip_mgr, weapon_type, sharp_before)) = before {
        after_sharpness_change(player, equip_mgr, weapon_type, sharp_before, delta as i32, ignore_skills);
    }
    result
}

/// 挑战者的收刀上下文标记 `(player) -> u32`。
unsafe extern "C" fn on_challenge_sheath(player: u32) -> u32 {
    let Some(original) = (unsafe { transmute::<usize, Option<ActorFn>>(CHALLENGE_SHEATH.addr()) }) else { return 0 };
    let prev = SHARP_CTX.load(Relaxed);
    SHARP_CTX.store(SHARP_CTX_CHAL_SHEATH, Relaxed);
    let result = unsafe { original(player) };
    SHARP_CTX.store(prev, Relaxed);
    result
}

/// 翻滚磨刀上下文标记(刃鳞打磨 / 千刃龙武器 / 两者叠加) `(player, kind) -> u32`。
unsafe extern "C" fn on_roll_sharpen(player: u32, kind: u32) -> u32 {
    let Some(original) = (unsafe { transmute::<usize, Option<Player2Fn>>(ROLL_SHARPEN.addr()) }) else { return 0 };
    let prev = SHARP_CTX.load(Relaxed);
    SHARP_CTX.store(SHARP_CTX_ROLL, Relaxed);
    let result = unsafe { original(player, kind) };
    SHARP_CTX.store(prev, Relaxed);
    result
}

/// 绝对回避【临战】上下文标记 `(player) -> u32`。
unsafe extern "C" fn on_abs_readiness(player: u32) -> u32 {
    let Some(original) = (unsafe { transmute::<usize, Option<ActorFn>>(ABS_READINESS.addr()) }) else { return 0 };
    let prev = SHARP_CTX.load(Relaxed);
    SHARP_CTX.store(SHARP_CTX_READINESS, Relaxed);
    let result = unsafe { original(player) };
    SHARP_CTX.store(prev, Relaxed);
    result
}

/// 砥石类磨刀动作上下文标记(炼金砥石 vs 普通砥石/鲹鱼/随身砥石) `(player) -> u32`。
unsafe extern "C" fn on_whetstone_act(player: u32) -> u32 {
    let Some(original) = (unsafe { transmute::<usize, Option<ActorFn>>(WHETSTONE_ACT.addr()) }) else { return 0 };
    let prev = SHARP_CTX.load(Relaxed);
    SHARP_CTX.store(SHARP_CTX_WHETSTONE, Relaxed);
    let result = unsafe { original(player) };
    SHARP_CTX.store(prev, Relaxed);
    result
}

/// 勇气双刀冲刺 GP 磨刀上下文标记 `(player) -> u32`。
unsafe extern "C" fn on_valor_db_sharpen(player: u32) -> u32 {
    let Some(original) = (unsafe { transmute::<usize, Option<ActorFn>>(VALOR_DB_SHARPEN.addr()) }) else { return 0 };
    let prev = SHARP_CTX.load(Relaxed);
    SHARP_CTX.store(SHARP_CTX_VALOR_DB, Relaxed);
    let result = unsafe { original(player) };
    SHARP_CTX.store(prev, Relaxed);
    result
}

// ---------------------------------------------------------------- detour 调用的函数

/// 在原函数之前运行: 只有几次整数存取。`pos` 现在不读, 留到 [`report`] 确认可读之后。
#[inline(never)]
fn enter(hit: u32, target: u32, pos: u32) -> bool {
    let depth = DEPTH_NOW.load(Relaxed);
    let Some(pending) = STACK.get(depth as usize) else { return false };
    pending.hit.store(hit, Relaxed);
    pending.target.store(target, Relaxed);
    pending.param.store(0, Relaxed);
    pending.em_type.store(0, Relaxed);
    pending.pos.store(pos, Relaxed);
    pending.zone.store(0, Relaxed);
    pending.hp_rem.store(0, Relaxed);
    pending.state.store(0, Relaxed);
    pending.shown.store(0, Relaxed);
    pending.part_mode.store(0, Relaxed);
    pending.dmg_ret.store(0, Relaxed);
    pending.phys_raw.store(0, Relaxed);
    pending.elem_raw.store(0, Relaxed);
    pending.elem_kind.store(ELEM_NONE as u32, Relaxed);
    DEPTH_NOW.store(depth + 1, Relaxed);
    true
}

#[inline(never)]
fn leave(pushed: bool) {
    let depth = DEPTH_NOW.load(Relaxed);
    if pushed && depth > 0 {
        if let Some(pending) = STACK.get((depth - 1) as usize) {
            if pending.state.load(Relaxed) & REPORTED != 0 {
                flush_pending(pending);
            }
        }
        DEPTH_NOW.store(depth - 1, Relaxed);
    }
}

fn innermost() -> Option<&'static Pending> {
    STACK.get((DEPTH_NOW.load(Relaxed) as usize).checked_sub(1)?)
}

const PHYSICAL_FLAGS: u32 =
    game::HIT_FLAG_SHOT | game::HIT_FLAG_MELEE | game::HIT_FLAG_SPECIAL_MELEE | game::HIT_FLAG_KINSECT;

/// 按游戏弱点特效逻辑(main+0x1788D0..+0x17892C)读取本次命中的真实物理肉质(0..=255)。
#[inline(never)]
fn note_affinity_zone(hit: u32, target: u32, zone_info: u32, attacker: u32) {
    let Some(pending) = innermost() else { return };
    if pending.hit.load(Relaxed) != hit {
        return;
    }
    if !mem::readable(hit, game::HIT_SPAN) {
        return;
    }
    let state = pending.state.load(Relaxed);
    pending.state.store(state | HIT_OK, Relaxed);
    let hit_flags = unsafe { mem::peek32(hit + game::HIT_FLAGS) };
    if hit_flags & PHYSICAL_FLAGS == 0 {
        return;
    }
    if !mem::readable(zone_info, 8) {
        return;
    }
    let part_idx = unsafe { mem::peek8(zone_info + game::ZONE_INFO_PART) } as u32;
    if part_idx >= game::ENEMY_FAST_PARTS {
        return;
    }
    let Some(table) = target.checked_add(game::ENEMY_HZ_TABLE).and_then(mem::read32) else { return };
    // 单次可读校验同时覆盖肉质指针表(+0x418)、HP(+0x370)、待结算伤害(+0x488)与怒态(+0x518),
    // 让紧随其后的 PART_DAMAGE 快照零额外查询; 若布局被截断则回退单槽查询。
    let entry_ptr = match table.checked_add(game::ENEMY_PARAM_HP) {
        Some(status_base) if mem::readable(status_base, game::ENEMY_PARAM_STATUS_SPAN) => {
            pending.param.store(table, Relaxed);
            pending.state.store(pending.state.load(Relaxed) | PARAM_OK, Relaxed);
            unsafe { mem::peek32(table + game::ENEMY_HZ_PTRS + part_idx * 4) }
        }
        _ => {
            let Some(slot) = table.checked_add(game::ENEMY_HZ_PTRS + part_idx * 4) else { return };
            let Some(ptr) = mem::read32(slot) else { return };
            ptr
        }
    };
    if !mem::readable(entry_ptr, 4) {
        return;
    }

    // SAFETY: 刚确认 [entry_ptr, entry_ptr + 4) 可读; 前 3 字节依次为 [斩, 打, 弹]。
    let (cut_hz, imp_hz, shot_hz) = unsafe {
        (mem::peek8(entry_ptr) as u32, mem::peek8(entry_ptr + 1) as u32, mem::peek8(entry_ptr + 2) as u32)
    };

    let hz = if hit_flags & game::HIT_FLAG_SHOT != 0 {
        shot_hz
    } else if hit_flags & game::HIT_FLAG_MELEE != 0 {
        if cut_hz == imp_hz {
            cut_hz
        } else {
            let weights = attacker.checked_add(game::PLAYER_DAMAGE_WEIGHTS).and_then(mem::read32).unwrap_or(100);
            let cut_w = weights & 0xFF;
            let imp_w = (weights >> 8) & 0xFF;
            if imp_w == 0 {
                cut_hz
            } else if cut_w == 0 {
                imp_hz
            } else if cut_hz * cut_w > imp_hz * imp_w {
                cut_hz
            } else {
                imp_hz
            }
        }
    } else if hit_flags & game::HIT_FLAG_KINSECT != 0 {
        if unsafe { mem::peek8(hit + game::HIT_SUBFLAGS) } & 2 != 0 { cut_hz } else { imp_hz }
    } else {
        // HIT_FLAG_SPECIAL_MELEE: 斩/打取较高者。
        if cut_hz >= imp_hz { cut_hz } else { imp_hz }
    };

    pending.zone.store(hz & 0xFF, Relaxed);
    pending.state.store(pending.state.load(Relaxed) | ZONED, Relaxed);
}

/// 要显示的数字。
fn shown_damage(damage: u32, mode: u32, result: u32) -> u16 {
    let (raw, scaled) = (damage as i16, result as i16);
    if scaled > 0 && mode != game::PART_MODE_BREAK {
        scaled as u16
    } else if raw > 0 {
        raw as u16
    } else {
        0
    }
}

/// `PART_DAMAGE` 之前采集的目标怪物快照: `(em_type, hp_known, hp_rem, enraged)`。
struct TargetSnap {
    em_type: u16,
    hp_known: bool,
    hp_rem: u16,
    enraged: bool,
}

impl TargetSnap {
    const EMPTY: Self = Self { em_type: 0, hp_known: false, hp_rem: 0, enraged: false };
}

/// 纯整数计算阶段锁血下限 `trunc((f32)max_hp * f32::from_bits(ratio_bits))`, 与游戏 `main+0x98C08..0x98C1C`
/// (`vcvt.f32.s32` + `vmul.f32` + `vcvt.s32.f32`) 逐位一致且绝不生成 VFP/NEON 指令。
/// `ratio_bits` 为负数(`-1.0f`)、零、次正规数或 NaN/Inf 时返回 `0`(未锁血)。
fn hp_floor_from_ratio_bits(max_hp: i32, ratio_bits: u32) -> i32 {
    if max_hp <= 0 {
        return 0;
    }
    let sign = ratio_bits >> 31;
    let exp = (ratio_bits >> 23) & 0xFF;
    let frac = ratio_bits & 0x7F_FFFF;
    if sign != 0 || exp == 0 || exp == 0xFF {
        return 0;
    }
    if exp >= 127 {
        return max_hp;
    }
    let mant = (1u64 << 23) | (frac as u64);
    let shift = 150 - exp;
    if shift >= 64 {
        return 0;
    }
    // MHGU 怪物最大血量远小于 2^24 (16,777,216), `(f32)max_hp` 无舍入误差; 按 IEEE-754 单精度
    // 向最近偶数舍入到 24 位有效数字后再截断取整, 与硬件 `vmul.f32 + vcvt.s32.f32` 保持逐位一致。
    let prod = (max_hp as u64) * mant;
    let bits = 64 - prod.leading_zeros();
    let res = if bits > 24 {
        let drop = bits - 24;
        let mut hi = prod >> drop;
        let rem = prod & ((1u64 << drop) - 1);
        let half = 1u64 << (drop - 1);
        if rem > half || (rem == half && (hi & 1) != 0) {
            hi += 1;
        }
        if drop >= shift {
            hi << (drop - shift)
        } else {
            let s = shift - drop;
            if s >= 64 { 0 } else { hi >> s }
        }
    } else {
        prod >> shift
    };
    let max_u64 = max_hp as u64;
    if res >= max_u64 { max_hp } else { res as i32 }
}

/// 从已确认 `[param + ENEMY_PARAM_HP, param + ENEMY_PARAM_HP + ENEMY_PARAM_STATUS_SPAN)` 可读的
/// `enemy_param` 读取当前剩余有效血量(扣除本帧待结算伤害与 `param+0x380` 阶段锁血下限)与怒态;
/// `include_poison` 为 true 时在接近下限时一并扣除本帧待结算毒伤。
///
/// # Safety
/// 调用方必须先确认 `[param + ENEMY_PARAM_HP, param + ENEMY_PARAM_HP + ENEMY_PARAM_STATUS_SPAN)` 可读。
unsafe fn peek_param_hp_and_rage(param: u32, include_poison: bool) -> (bool, u16, bool) {
    let hp = unsafe { mem::peek32(param + game::ENEMY_PARAM_HP) } as i32;
    let max_hp = unsafe { mem::peek32(param + game::ENEMY_PARAM_MAX_HP) } as i32;
    let ratio_bits = unsafe { mem::peek32(param + game::ENEMY_PARAM_MIN_HP_RATIO) };
    let enraged = unsafe { mem::peek8(param + game::ENEMY_PARAM_RAGE_STATE) } == 1;
    if max_hp <= 0 {
        return (false, 0, enraged);
    }
    let floor = hp_floor_from_ratio_bits(max_hp, ratio_bits);
    let mut pending_dmg = 0i32;
    let mut part = 0u32;
    while part < game::ENEMY_FAST_PARTS {
        let slot = unsafe { mem::peek16(param + game::ENEMY_PARAM_PART_DMG + part * 2) } as i16 as i32;
        if slot > 0 {
            pending_dmg = pending_dmg.wrapping_add(slot);
        }
        part += 1;
    }
    // 仅在怪物接近当前下限(斩杀线或阶段锁血线)时才去查 +0x5D66 待结算毒伤, 常规输出阶段零额外内存查询。
    let avail_before_poison = if hp > pending_dmg { hp.wrapping_sub(pending_dmg) } else { 0 };
    if include_poison && avail_before_poison > floor && avail_before_poison.wrapping_sub(floor) <= 1000 {
        if let Some(poison_addr) = param.checked_add(game::ENEMY_PARAM_POISON_DMG) {
            if mem::readable(poison_addr, 2) {
                let p = unsafe { mem::peek16(poison_addr) } as i16 as i32;
                if p > 0 {
                    pending_dmg = pending_dmg.wrapping_add(p);
                }
            }
        }
    }
    let rem = if hp > pending_dmg {
        let after = hp.wrapping_sub(pending_dmg);
        if after > floor { after.wrapping_sub(floor).min(0xFFFF) as u16 } else { 0 }
    } else {
        0
    };
    (true, rem, enraged)
}

/// 读 `uEnemy` 的形态 ID(`actor+0xB5F0`)、并复用单次范围检查读出 `actor+0x1428` (`enemy_param`)。
#[inline(never)]
fn read_enemy_form_and_param(target: u32) -> (u16, u32) {
    if target.checked_add(game::ENEMY_FORM_SPAN).is_none() || !mem::readable(target, game::ENEMY_FORM_SPAN) {
        return (0, 0);
    }
    // SAFETY: 刚确认 [target, target + ENEMY_FORM_SPAN) 可读; ENEMY_HZ_TABLE(0x1428) 与 ENEMY_FORM(0xB5F0) 均在范围内。
    unsafe { (mem::peek16(target + game::ENEMY_FORM), mem::peek32(target + game::ENEMY_HZ_TABLE)) }
}

/// 判断 `actor+0xB5F0` 低 16 位是否为小型怪(`class == 1`, `main+0x6FB48` `ubfx r0, r7, #0xc, #1`)。
#[inline]
fn is_small_enemy(em_type: u16) -> bool {
    em_type & 0xF000 == 0x1000 && (em_type & 0xFF) != 0
}

/// 在 `PART_DAMAGE` 修改 `param+0x488` 之前采集目标形态、本帧剩余血量与怒态。
#[inline(never)]
fn snapshot_part_target(target: u32) -> TargetSnap {
    let Some(pending) = innermost() else { return TargetSnap::EMPTY };
    let state = pending.state.load(Relaxed);
    if state & REPORTED != 0 || pending.target.load(Relaxed) != target {
        return TargetSnap::EMPTY;
    }
    let (em_type, form_param) = read_enemy_form_and_param(target);
    let (hp_known, hp_rem, raged) = if state & PARAM_OK != 0 {
        let param = pending.param.load(Relaxed);
        if param != 0 {
            // SAFETY: 同一命中分发内的 `note_affinity_zone` 刚确认过该 `param` 状态段可读。
            unsafe { peek_param_hp_and_rage(param, true) }
        } else {
            (false, 0, false)
        }
    } else if form_param != 0 {
        match form_param.checked_add(game::ENEMY_PARAM_HP) {
            Some(base) if mem::readable(base, game::ENEMY_PARAM_STATUS_SPAN) => {
                // SAFETY: 刚确认状态段可读。
                unsafe { peek_param_hp_and_rage(form_param, true) }
            }
            _ => (false, 0, false),
        }
    } else {
        (false, 0, false)
    };
    TargetSnap { em_type, hp_known, hp_rem, enraged: raged && !is_small_enemy(em_type) }
}

#[inline(never)]
fn record_part_damage(target: u32, part: u32, damage: u32, mode: u32, result: u32, snap: TargetSnap) {
    let Some(pending) = innermost() else { return };
    let state = pending.state.load(Relaxed);
    // 一次命中分发只出一条飘字; 部位伤害也可能来自别处(目标对不上)。
    if state & REPORTED != 0 || pending.target.load(Relaxed) != target {
        return;
    }
    let shown = shown_damage(damage, mode, result);
    if shown == 0 {
        return;
    }
    pending.shown.store(shown as u32, Relaxed);
    pending.part_mode.store((part & 0xFF) | ((mode & 0xFF) << 8), Relaxed);
    pending.dmg_ret.store((damage & 0xFFFF) | ((result & 0xFFFF) << 16), Relaxed);
    pending.em_type.store(snap.em_type as u32, Relaxed);
    pending.hp_rem.store(snap.hp_rem as u32, Relaxed);
    let mut next_state = state | REPORTED;
    if snap.hp_known {
        next_state |= HP_KNOWN;
    }
    if snap.enraged {
        next_state |= ENRAGED;
    }
    pending.state.store(next_state, Relaxed);
}

fn elem_kind_from_dmg_type(dmg_type: u32) -> u8 {
    match dmg_type {
        game::DMG_TYPE_FIRE => ELEM_FIRE,
        game::DMG_TYPE_WATER => ELEM_WATER,
        game::DMG_TYPE_THUNDER => ELEM_THUNDER,
        game::DMG_TYPE_ICE => ELEM_ICE,
        game::DMG_TYPE_DRAGON => ELEM_DRAGON,
        _ => ELEM_NONE,
    }
}

#[inline(never)]
fn note_type_damage(target: u32, dmg_type: u32, phys: u32, elem: u32) {
    let Some(pending) = innermost() else { return };
    if pending.state.load(Relaxed) & REPORTED == 0 || pending.target.load(Relaxed) != target {
        return;
    }
    let phys_i = phys as i32;
    if dmg_type <= 4 || dmg_type == game::DMG_TYPE_PHYS_SPECIAL {
        if phys_i > 0 {
            pending.phys_raw.store((phys_i as u32).min(0xFFFF), Relaxed);
        }
    } else if (game::DMG_TYPE_ELEM_MIN..=game::DMG_TYPE_ELEM_MAX).contains(&dmg_type) {
        let kind = elem_kind_from_dmg_type(dmg_type);
        if phys_i > 0 && pending.phys_raw.load(Relaxed) == 0 {
            pending.phys_raw.store((phys_i as u32).min(0xFFFF), Relaxed);
        }
        let elem_i = elem as i32;
        if elem_i > 0 {
            let e = (elem_i as u32).min(0xFFFF);
            if e > pending.elem_raw.load(Relaxed) {
                pending.elem_raw.store(e, Relaxed);
                pending.elem_kind.store(kind as u32, Relaxed);
            }
        }
    }
}

#[inline(never)]
fn flush_pending(pending: &Pending) {
    let shown = pending.shown.load(Relaxed);
    let hit = pending.hit.load(Relaxed);
    let state = pending.state.load(Relaxed);
    if shown == 0 || (state & HIT_OK == 0 && !mem::readable(hit, game::HIT_SPAN)) {
        return;
    }

    // SAFETY: 刚确认 [hit, hit + HIT_SPAN) 可读, 下面的偏移都在这个范围里(含 HIT_SEQ = 0x34)。
    let (owner_kind, shot_kind, affinity, seq) = unsafe {
        (
            mem::peek8(hit + game::HIT_OWNER_KIND),
            mem::peek8(hit + game::HIT_SHOT_KIND),
            mem::peek8(hit + game::HIT_AFFINITY),
            mem::peek16(hit + game::HIT_SEQ),
        )
    };
    let owner_at = if owner_kind == game::OWNER_KIND_SHOT { game::HIT_SHOT_OWNER } else { game::HIT_OWNER };
    let owner = unsafe { mem::peek32(hit + owner_at) };
    let (ctx0, ctx1) = ctx_lookup(hit, seq);

    let mut flags = attacker_flags(owner);
    if state & ZONED != 0 {
        flags |= FLAG_HITZONE;
    }
    if state & ENRAGED != 0 {
        flags |= FLAG_ENRAGED;
    }
    if state & HP_KNOWN != 0 {
        flags |= FLAG_HP_KNOWN;
    }
    let pos = pending.pos.load(Relaxed);
    let has_pos = mem::readable(pos, 12);
    if has_pos {
        flags |= FLAG_POSITION;
    }
    let part_mode = pending.part_mode.load(Relaxed);
    let dmg_ret = pending.dmg_ret.load(Relaxed);
    let split = (pending.phys_raw.load(Relaxed) & 0xFFFF) | ((pending.elem_raw.load(Relaxed) & 0xFFFF) << 16);

    let entry = queue::begin();
    entry.put(0, NOW_MS.load(Relaxed));
    entry.put(1, shown | (flags & 0xFF) << 16 | (affinity as u32) << 24);
    entry.put(
        2,
        (pending.zone.load(Relaxed) & 0xFF)
            | ((pending.elem_kind.load(Relaxed) & 0xFF) << 8)
            | ((pending.hp_rem.load(Relaxed) & 0xFFFF) << 16),
    );
    for index in 0..3u32 {
        // 命中点是调用者栈上的 3 个 f32; 按位拷贝, 不当浮点数用。
        entry.put(3 + index as usize, if has_pos { unsafe { mem::peek32(pos + index * 4) } } else { 0 });
    }
    // 招式键的 20 个字节, 每 4 个拼成一个小端字。
    let (mut word, mut count) = (0u32, 0usize);
    for (offset, size) in game::KEY_FIELDS {
        for index in 0..size {
            word |= (unsafe { mem::peek8(hit + offset + index) } as u32) << (count % 4 * 8);
            count += 1;
            if count % 4 == 0 {
                entry.put(6 + count / 4 - 1, word);
                word = 0;
            }
        }
    }
    entry.put(11, part_mode | (owner_kind as u32) << 16 | (shot_kind as u32) << 24);
    entry.put(12, dmg_ret);
    entry.put(13, owner);
    entry.put(14, pending.target.load(Relaxed));
    entry.put(15, FRAME.load(Relaxed));
    entry.put(16, ctx0);
    entry.put(17, ctx1);
    entry.put(18, split);
    entry.put(19, (pending.em_type.load(Relaxed) & 0xFFFF) | (((flags >> 8) & 0xFF) << 16));
    entry.commit();
}

#[inline(never)]
fn after_poison_update(actor: u32) {
    let Some(param) = actor.checked_add(game::ENEMY_HZ_TABLE).and_then(mem::read32) else { return };
    let Some(addr) = param.checked_add(game::ENEMY_PARAM_POISON_DMG) else { return };
    if !mem::readable(addr, 2) {
        return;
    }
    let dmg = unsafe { mem::peek16(addr) };
    if dmg == 0 || dmg >= 0x8000 {
        return;
    }
    let (hp_known, hp_rem, enraged) = match param.checked_add(game::ENEMY_PARAM_HP) {
        Some(base) if mem::readable(base, game::ENEMY_PARAM_STATUS_SPAN) => {
            // SAFETY: 刚确认状态段可读; 本次就是毒伤写入, 不重复扣 `param+0x5D66`。
            unsafe { peek_param_hp_and_rage(param, false) }
        }
        _ => (false, 0, false),
    };
    push_status_hit(actor, dmg, 0, FLAG_POISON, hp_known, hp_rem, enraged);
}

#[inline(never)]
fn read_blast_before(actor: u32) -> Option<(u32, u32, u16, bool, u16, bool)> {
    let param = actor.checked_add(game::ENEMY_HZ_TABLE).and_then(mem::read32)?;
    let part_addr = param.checked_add(game::ENEMY_PARAM_BLAST_PART)?;
    if !mem::readable(part_addr, 1) {
        return None;
    }
    let part = unsafe { mem::peek8(part_addr) } as u32;
    if part >= game::ENEMY_FAST_PARTS {
        return None;
    }
    if let Some(base) = param.checked_add(game::ENEMY_PARAM_HP) {
        if mem::readable(base, game::ENEMY_PARAM_STATUS_SPAN) {
            // SAFETY: 刚确认状态段可读, 覆盖 `ENEMY_PARAM_PART_DMG + part*2`、HP 与怒态。
            let prev = unsafe { mem::peek16(param + game::ENEMY_PARAM_PART_DMG + part * 2) };
            let (hp_known, hp_rem, enraged) = unsafe { peek_param_hp_and_rage(param, true) };
            return Some((param, part, prev, hp_known, hp_rem, enraged));
        }
    }
    let slot = param.checked_add(game::ENEMY_PARAM_PART_DMG + part * 2)?;
    if !mem::readable(slot, 2) {
        return None;
    }
    Some((param, part, unsafe { mem::peek16(slot) }, false, 0, false))
}

#[inline(never)]
fn after_blast_proc(actor: u32, before: Option<(u32, u32, u16, bool, u16, bool)>) {
    let Some((param, part, prev, hp_known, hp_rem, enraged)) = before else { return };
    let Some(slot) = param.checked_add(game::ENEMY_PARAM_PART_DMG + part * 2) else { return };
    if !mem::readable(slot, 2) {
        return;
    }
    let after = unsafe { mem::peek16(slot) };
    let dmg = after.wrapping_sub(prev);
    if dmg == 0 || dmg >= 0x8000 {
        return;
    }
    push_status_hit(actor, dmg, part, FLAG_BLAST, hp_known, hp_rem, enraged);
}

#[inline(never)]
fn push_status_hit(
    actor: u32,
    dmg: u16,
    part: u32,
    status_flag: u32,
    hp_known: bool,
    hp_rem: u16,
    enraged: bool,
) {
    let pos_addr = actor.checked_add(game::ENEMY_POS);
    let has_pos = matches!(pos_addr, Some(addr) if mem::readable(addr, 12));
    let (em_type, _) = read_enemy_form_and_param(actor);
    let mut flags = FLAG_LOCAL | status_flag;
    if has_pos {
        flags |= FLAG_POSITION;
    }
    if enraged && !is_small_enemy(em_type) {
        flags |= FLAG_ENRAGED;
    }
    if hp_known {
        flags |= FLAG_HP_KNOWN;
    }
    let d = dmg as u32;
    let entry = queue::begin();
    entry.put(0, NOW_MS.load(Relaxed));
    entry.put(1, d | (flags & 0xFF) << 16);
    entry.put(2, (hp_rem as u32) << 16);
    if let Some(addr) = pos_addr {
        if has_pos {
            entry.put(3, unsafe { mem::peek32(addr) });
            entry.put(4, unsafe { mem::peek32(addr + 4) });
            entry.put(5, unsafe { mem::peek32(addr + 8) });
        } else {
            entry.put(3, 0);
            entry.put(4, 0);
            entry.put(5, 0);
        }
    } else {
        entry.put(3, 0);
        entry.put(4, 0);
        entry.put(5, 0);
    }
    entry.put(6, 0);
    entry.put(7, 0);
    entry.put(8, 0);
    entry.put(9, 0);
    entry.put(10, 0);
    entry.put(11, part & 0xFF);
    entry.put(12, d | (d << 16));
    entry.put(13, 0);
    entry.put(14, actor);
    entry.put(15, FRAME.load(Relaxed));
    entry.put(16, 0);
    entry.put(17, 0);
    entry.put(18, 0);
    entry.put(19, (em_type as u32) | (((flags >> 8) & 0xFF) << 16));
    entry.commit();
}

#[inline(never)]
fn read_hit_state(hit: u32) -> Option<(u8, u16)> {
    if !mem::readable(hit, game::HIT_SPAN) {
        return None;
    }
    // SAFETY: 刚确认 [hit, hit + HIT_SPAN) 可读。
    Some(unsafe { (mem::peek8(hit + game::HIT_ACTIVE), mem::peek16(hit + game::HIT_SEQ)) })
}

#[inline(never)]
fn read_weapon_id(player: u32) -> Option<u8> {
    let text = TEXT.load(Relaxed);
    let vt = mem::read32(player)?;
    game::weapon_from_vtable(vt.wrapping_sub(text))
}

#[inline(never)]
fn read_shell_id(shell: u32) -> Option<u8> {
    let text = TEXT.load(Relaxed);
    let vt = mem::read32(shell)?;
    game::shell_from_vtable(vt.wrapping_sub(text))
}

#[inline(never)]
fn read_shell_sh_idx(shell: u32) -> Option<u8> {
    let param = shell.checked_add(game::SHELL_SETUP_PARAM).and_then(mem::read32)?;
    if param == 0 {
        return None;
    }
    param.checked_add(game::SHELL_SETUP_SH_IDX).and_then(mem::read8)
}

#[inline(never)]
fn read_player_act(actor: u32) -> (bool, u16, u16) {
    match actor.checked_add(game::PLAYER_ACT_ST) {
        Some(addr) if mem::readable(addr, 6) => unsafe {
            (true, mem::peek16(addr), mem::peek16(actor + game::PLAYER_ACT_NO))
        },
        _ => (false, 0, 0),
    }
}

fn hit_was_setup(before: Option<(u8, u16)>, active: u8, seq: u16) -> bool {
    match before {
        Some((prev_active, prev_seq)) => seq != prev_seq || (prev_active == 0 && active != 0),
        None => active != 0,
    }
}

/// 猎人近战/通用/狩技/`0x2B7520` 壳判定构建后: 写 `CTX_CACHE`, 调试开启时顺带入空挥队列。
#[inline(never)]
fn after_player_apply(
    player: u32,
    shot_owner: u32,
    hit: u32,
    table_kind: u32,
    hit_idx: u32,
    before: Option<(u8, u16)>,
    capture: bool,
) {
    if !mem::readable(hit, game::HIT_SPAN) {
        return;
    }
    // SAFETY: 刚确认 [hit, hit + HIT_SPAN) 可读。
    let (active, seq, owner_kind, shot_kind, hit_owner, hit_shot_owner) = unsafe {
        (
            mem::peek8(hit + game::HIT_ACTIVE),
            mem::peek16(hit + game::HIT_SEQ),
            mem::peek8(hit + game::HIT_OWNER_KIND),
            mem::peek8(hit + game::HIT_SHOT_KIND),
            mem::peek32(hit + game::HIT_OWNER),
            mem::peek32(hit + game::HIT_SHOT_OWNER),
        )
    };
    if !hit_was_setup(before, active, seq) {
        return;
    }
    // `0x2B72D4` 会把真正的玩家对象写进 `hit+0x70`(即便 `owner_kind == 2` 时 `hit+0x0C` 是壳对象)。
    let actor = if owner_kind == game::OWNER_KIND_SHOT {
        if hit_shot_owner != 0 {
            hit_shot_owner
        } else if shot_owner != 0 {
            shot_owner
        } else {
            player
        }
    } else if hit_owner != 0 {
        hit_owner
    } else {
        player
    };

    let weapon_id = read_weapon_id(player).or_else(|| if actor != player { read_weapon_id(actor) } else { None });
    let (has_act, act_st, act_no) = if weapon_id.is_some() || capture {
        read_player_act(actor)
    } else {
        (false, 0, 0)
    };

    let (ctx0, ctx1) = match weapon_id {
        Some(wid) => {
            let ctx = MoveCtx::new(
                game::CTX_KIND_PLAYER_HDP,
                wid,
                table_kind as u8,
                hit_idx as u16,
                MoveCtx::pack_act_flags(has_act, act_st),
                act_no,
            );
            ctx_store(hit, seq, ctx.ctx0, ctx.ctx1);
            (ctx.ctx0, ctx.ctx1)
        }
        None => (0, 0),
    };

    if !capture {
        return;
    }
    let flags = attacker_flags(actor);
    let fallback_ok = flags & FLAG_NO_ROSTER != 0
        && (owner_kind == 0 || (owner_kind == game::OWNER_KIND_SHOT && shot_kind == 0));
    if flags & FLAG_LOCAL == 0 && !fallback_ok {
        return;
    }
    push_swing(hit, has_act, act_st, act_no, owner_kind, shot_kind, ctx0, ctx1);
}

/// 弹道/炮击/弓箭/瓶爆/猎虫/猎猫壳判定构建后: 写 `CTX_CACHE`, 调试开启时顺带入空挥队列。
#[inline(never)]
fn after_shell_setup(
    shell: u32,
    hit: u32,
    shell_id: Option<u8>,
    hit_idx: u32,
    sub_idx: u32,
    before: Option<(u8, u16)>,
    capture: bool,
) {
    if !mem::readable(hit, game::HIT_SPAN) {
        return;
    }
    // SAFETY: 刚确认 [hit, hit + HIT_SPAN) 可读。
    let (active, seq, owner_kind, shot_kind, owner) = unsafe {
        (
            mem::peek8(hit + game::HIT_ACTIVE),
            mem::peek16(hit + game::HIT_SEQ),
            mem::peek8(hit + game::HIT_OWNER_KIND),
            mem::peek8(hit + game::HIT_SHOT_KIND),
            mem::peek32(hit + game::HIT_SHOT_OWNER),
        )
    };
    if !hit_was_setup(before, active, seq) || owner_kind != game::OWNER_KIND_SHOT {
        return;
    }
    let (ctx0, ctx1) = match shell_id {
        Some(sid) => {
            let (sh_flags, sh_no) = match read_shell_sh_idx(shell) {
                Some(sh) => (MoveCtx::ACT_FLAG_SHELL_SH, sh as u16),
                None => (0, 0),
            };
            let ctx = MoveCtx::new(game::CTX_KIND_SHELL_HDS, sid, sub_idx as u8, hit_idx as u16, sh_flags, sh_no);
            ctx_store(hit, seq, ctx.ctx0, ctx.ctx1);
            (ctx.ctx0, ctx.ctx1)
        }
        None => (0, 0),
    };
    if !capture {
        return;
    }
    let flags = attacker_flags(owner);
    if flags & FLAG_LOCAL == 0 && !(flags & FLAG_NO_ROSTER != 0 && shot_kind == 0) {
        return;
    }
    let (has_act, act_st, act_no) = read_player_act(owner);
    push_swing(hit, has_act, act_st, act_no, owner_kind, shot_kind, ctx0, ctx1);
}

/// 猎猫(`we15`)/随从近战判定构建后: 写 `CTX_CACHE`, 调试开启时顺带入空挥队列(仅本机猎猫)。
#[inline(never)]
fn after_prowler_apply(owner: u32, hit: u32, hit_idx: u32, before: Option<(u8, u16)>, capture: bool) {
    if !mem::readable(hit, game::HIT_SPAN) {
        return;
    }
    // SAFETY: 刚确认 [hit, hit + HIT_SPAN) 可读。
    let (active, seq, owner_kind, shot_kind, hit_owner) = unsafe {
        (
            mem::peek8(hit + game::HIT_ACTIVE),
            mem::peek16(hit + game::HIT_SEQ),
            mem::peek8(hit + game::HIT_OWNER_KIND),
            mem::peek8(hit + game::HIT_SHOT_KIND),
            mem::peek32(hit + game::HIT_OWNER),
        )
    };
    if !hit_was_setup(before, active, seq) {
        return;
    }
    let ctx = MoveCtx::new(game::CTX_KIND_PROWLER_HDP, game::WEAPON_PROWLER, 1, hit_idx as u16, 0, 0);
    ctx_store(hit, seq, ctx.ctx0, ctx.ctx1);
    if !capture {
        return;
    }
    let actor = if hit_owner != 0 { hit_owner } else { owner };
    let flags = attacker_flags(actor);
    if flags & FLAG_LOCAL == 0 {
        return;
    }
    let (has_act, act_st, act_no) = read_player_act(actor);
    push_swing(hit, has_act, act_st, act_no, owner_kind, shot_kind, ctx.ctx0, ctx.ctx1);
}

/// 把刚确认可读的 `hit` 写入空挥队列(与 [`report`] 使用完全相同的 `KEY_FIELDS` 字节顺序)。
#[allow(clippy::too_many_arguments)]
fn push_swing(
    hit: u32,
    has_act: bool,
    act_st: u16,
    act_no: u16,
    owner_kind: u8,
    shot_kind: u8,
    ctx0: u32,
    ctx1: u32,
) {
    let (seq, mv) = unsafe { (mem::peek16(hit + game::HIT_SEQ), mem::peek16(hit + game::HIT_MV)) };
    let entry = queue::begin_swing();
    entry.put(0, NOW_MS.load(Relaxed));
    entry.put(1, FRAME.load(Relaxed));
    entry.put(2, seq as u32 | (mv as u32) << 16);
    entry.put(3, owner_kind as u32 | (shot_kind as u32) << 8 | (has_act as u32) << 24);
    entry.put(4, act_st as u32 | (act_no as u32) << 16);
    let (mut word, mut count) = (0u32, 0usize);
    for (offset, size) in game::KEY_FIELDS {
        for index in 0..size {
            word |= (unsafe { mem::peek8(hit + offset + index) } as u32) << (count % 4 * 8);
            count += 1;
            if count % 4 == 0 {
                entry.put(5 + count / 4 - 1, word);
                word = 0;
            }
        }
    }
    entry.put(10, ctx0);
    entry.put(11, ctx1);
    entry.commit();
}

/// main 模块基址(供绘制线程把虚表指针换算为相对偏移)。
pub fn main_base() -> u32 {
    TEXT.load(Relaxed)
}

// ---------------------------------------------------------------- 节弹 / 利刃 / 磨刀 / 挑战者辅助(纯整数)

#[inline(always)]
fn is_gunner_weapon(weapon_type: u8) -> bool {
    let d = weapon_type.wrapping_sub(4);
    d < 7 && ((0x47u32 >> d) & 1) != 0
}

/// 校验 `equip_mgr -> skill_obj -> bitset[11]` 可读并返回位图基址(2 次内存查询覆盖全部猎人技能)。
pub fn read_skill_bitset_base(equip_mgr: u32) -> Option<u32> {
    if equip_mgr == 0 {
        return None;
    }
    let skill_obj = equip_mgr.checked_add(game::EQUIP_SKILL_OBJ).and_then(mem::read32)?;
    if skill_obj == 0 {
        return None;
    }
    let base = skill_obj.checked_add(game::SKILL_BITSET)?;
    mem::readable(base, game::SKILL_BITSET_WORDS * 4).then_some(base)
}

/// # Safety
/// 调用方必须先通过 [`read_skill_bitset_base`] 确认 `[base, base + SKILL_BITSET_WORDS * 4)` 可读,
/// 且 `skill_id < SKILL_BITSET_WORDS * 32`。
#[inline(always)]
unsafe fn bitset_has(base: u32, skill_id: u32) -> bool {
    let word = unsafe { mem::peek32(base + (skill_id >> 5) * 4) };
    (word & (1u32 << (skill_id & 31))) != 0
}

#[inline(always)]
unsafe fn bitset_has_razor_sharp(base: u32) -> bool {
    unsafe {
        bitset_has(base, game::SKILL_RAZOR_SHARP)
            || bitset_has(base, game::SKILL_STONEFIST_SOUL)
            || bitset_has(base, game::SKILL_STONEFIST_SOUL_X)
            || bitset_has(base, game::SKILL_MANTIS_SHARP)
            || bitset_has(base, game::SKILL_NIGHTCLOAK_SOUL)
            || bitset_has(base, game::SKILL_NIGHTCLOAK_SOUL_X)
    }
}

#[inline(always)]
unsafe fn bitset_has_bladescale(base: u32) -> bool {
    unsafe { bitset_has(base, game::SKILL_BLADESCALE_HONE) || bitset_has(base, game::SKILL_RUSTRAZOR_SOUL_X) }
}

/// 读取玩家实装的挑战者等级: `CHAL_NONE / CHAL_LV1 / CHAL_LV2 / CHAL_PROWLER`(绘制线程每帧调用一次)。
pub fn challenger_level(player: u32) -> u8 {
    let Some(net_flags) = player.checked_add(game::PLAYER_NET_FLAGS).and_then(mem::read32) else {
        return CHAL_NONE;
    };
    let Some(equip_mgr) = player.checked_add(game::PLAYER_EQUIP_MGR).and_then(mem::read32) else {
        return CHAL_NONE;
    };
    if equip_mgr == 0 {
        return CHAL_NONE;
    }
    if net_flags & game::PLAYER_NET_PROWLER != 0 {
        let Some(base) = equip_mgr.checked_add(game::EQUIP_OTOMO_SKILLS) else { return CHAL_NONE };
        if !mem::readable(base, game::EQUIP_OTOMO_SKILL_SLOTS) {
            return CHAL_NONE;
        }
        let mut idx = 0u32;
        while idx < game::EQUIP_OTOMO_SKILL_SLOTS {
            if unsafe { mem::peek8(base + idx) } == game::OTOMO_SKILL_CHALLENGER {
                return CHAL_PROWLER;
            }
            idx += 1;
        }
        return CHAL_NONE;
    }
    let Some(base) = read_skill_bitset_base(equip_mgr) else { return CHAL_NONE };
    // SAFETY: `read_skill_bitset_base` 已确认整个 11 字技能位图可读。
    unsafe {
        if bitset_has(base, game::SKILL_CHALLENGER_2)
            || bitset_has(base, game::SKILL_DEADEYE_SOUL)
            || bitset_has(base, game::SKILL_DEADEYE_SOUL_X)
            || bitset_has(base, game::SKILL_SOULSEER_SOUL_X)
        {
            CHAL_LV2
        } else if bitset_has(base, game::SKILL_CHALLENGER_1) || bitset_has(base, game::SKILL_SOULSEER_SOUL) {
            CHAL_LV1
        } else {
            CHAL_NONE
        }
    }
}

#[inline(never)]
fn push_proc(kind: u8, sub: u8, flag: u8, value: u16) {
    let entry = queue::begin_proc();
    entry.put(0, FRAME.load(Relaxed));
    entry.put(1, (kind as u32) | ((sub as u32) << 8) | ((flag as u32) << 16));
    entry.put(2, value as u32);
    entry.commit();
}

/// 在 `AMMO_CONSUME` 执行前判定本次本机弹药/瓶子消耗是否受弹药节约(`0x8B`)检定及其结果。
#[inline(never)]
fn before_ammo_consume(player: u32, delta: i32) -> Option<(bool, u16)> {
    if delta >= 0 {
        return None;
    }
    let net_flags = player.checked_add(game::PLAYER_NET_FLAGS).and_then(mem::read32)?;
    if net_flags & game::PLAYER_NET_LOCAL == 0 {
        return None;
    }
    let equip_mgr = player.checked_add(game::PLAYER_EQUIP_MGR).and_then(mem::read32)?;
    let base = read_skill_bitset_base(equip_mgr)?;
    // SAFETY: `read_skill_bitset_base` 已确认整个 11 字技能位图可读。
    if !unsafe { bitset_has(base, game::SKILL_AMMO_SAVER) } {
        return None;
    }
    let rng = player.checked_add(game::PLAYER_ACTION_RNG).and_then(mem::read16)? as u32;
    let saved = (rng % 100) < 20;
    let amount = delta.wrapping_neg().clamp(1, 0xFFFF) as u16;
    Some((saved, amount))
}

/// 在 `SHARPNESS_CHANGE` 执行前校验本机近战猎人并读取当前斩味。
#[inline(never)]
fn before_sharpness_change(player: u32) -> Option<(u32, u8, Option<i32>)> {
    let net_flags = player.checked_add(game::PLAYER_NET_FLAGS).and_then(mem::read32)?;
    if net_flags & game::PLAYER_NET_LOCAL == 0 || net_flags & game::PLAYER_NET_PROWLER != 0 {
        return None;
    }
    let equip_mgr = player.checked_add(game::PLAYER_EQUIP_MGR).and_then(mem::read32)?;
    if equip_mgr == 0 {
        return None;
    }
    let weapon_type = equip_mgr.checked_add(game::EQUIP_WEAPON_TYPE).and_then(mem::read8)?;
    if is_gunner_weapon(weapon_type) {
        return None;
    }
    let sharp = player.checked_add(game::PLAYER_SHARPNESS).and_then(mem::read32).map(|v| v as i32);
    Some((equip_mgr, weapon_type, sharp))
}

/// 在 `SHARPNESS_CHANGE` 执行后记录双刀自带半耗 / 刚刃免耗 / 技能利刃 / 各来源磨刀事件。
#[inline(never)]
fn after_sharpness_change(
    player: u32,
    equip_mgr: u32,
    weapon_type: u8,
    sharp_before: Option<i32>,
    delta: i32,
    ignore_skills: u32,
) {
    let sharp_after = player.checked_add(game::PLAYER_SHARPNESS).and_then(mem::read32).map(|v| v as i32);

    // 1. 双刀自带 50% 免耗斩味(位于 `HIT_DISPATCH` 内 `0x1783F0..0x17842C`, 命中标志 `hit+0x30 & 0x1000`):
    //    `delta == 0` 表示双刀自带免耗成功(游戏未进入利刃判定); `delta < 0` 表示未触发, 随后继续评估刚刃/技能利刃。
    if delta <= 0 {
        if let Some(pending) = innermost() {
            let hit = pending.hit.load(Relaxed);
            let hit_ok = pending.state.load(Relaxed) & HIT_OK != 0 || (hit != 0 && mem::readable(hit, game::HIT_SPAN));
            if hit != 0 && hit_ok {
                // SAFETY: 已确认 `[hit, hit + HIT_SPAN)` 可读。
                let (owner_kind, hit_flags, bounce_lvl) = unsafe {
                    (
                        mem::peek8(hit + game::HIT_OWNER_KIND),
                        mem::peek32(hit + game::HIT_FLAGS),
                        mem::peek8(hit + game::HIT_BOUNCE_LEVEL),
                    )
                };
                if owner_kind == 0
                    && (hit_flags & game::HIT_FLAG_DB_HALF_SHARP) != 0
                    && (hit_flags & game::HIT_FLAG_NO_SHARP_LOSS) == 0
                {
                    if delta == 0 {
                        let saved_pts = if bounce_lvl == 0 && ignore_skills == 0 { 2u16 } else { 1u16 };
                        push_proc(PROC_RS_DB_BUILTIN, 0, 1, saved_pts);
                        return;
                    }
                    push_proc(PROC_RS_DB_BUILTIN, 0, 0, 0);
                }
            }
        }
    }

    if delta < 0 {
        let (Some(before), Some(after)) = (sharp_before, sharp_after) else { return };
        if before <= 0 {
            return;
        }
        let Some(base) = read_skill_bitset_base(equip_mgr) else { return };
        // 2. 刚刃打磨免耗优先于利刃(`main+0x2AD2D8..0x2AD30C`), 独立计数不污染利刃 50% 触发率。
        if unsafe { bitset_has(base, game::SKILL_HEAVY_POLISH) } {
            let buff1 = player.checked_add(game::PLAYER_BUFF_FLAGS_1).and_then(mem::read32).unwrap_or(0);
            if buff1 & game::BUFF1_HEAVY_POLISH != 0 {
                let saved = delta.wrapping_neg().clamp(1, 0xFFFF) as u16;
                push_proc(PROC_HEAVY_POLISH, 0, 1, saved);
                return;
            }
        }
        if ignore_skills != 0 {
            return;
        }
        // 3. 技能利刃(`0x55` 与全部含利刃二名魂/人剑一体, `main+0x2AD320..0x2AD3C0`)。
        if unsafe { bitset_has_razor_sharp(base) } {
            if delta == -1 {
                let saved = after >= before;
                push_proc(PROC_RS_SKILL_RNG, 0, saved as u8, if saved { 1 } else { 0 });
            } else {
                let loss = delta.wrapping_neg() as u32;
                let applied = loss / 2;
                let saved = loss.saturating_sub(applied).clamp(1, 0xFFFF) as u16;
                push_proc(PROC_RS_SKILL_HALF, 0, 1, saved);
            }
        }
        return;
    }

    if delta > 0 {
        let actual_gain = match (sharp_before, sharp_after) {
            (Some(b), Some(a)) if a > b => a.wrapping_sub(b).clamp(0, 0xFFFF) as u16,
            _ => 0,
        };
        let source = match SHARP_CTX.load(Relaxed) {
            SHARP_CTX_CHAL_SHEATH => SHARPEN_SKILL_CHAL_SHEATH,
            SHARP_CTX_ROLL => {
                if delta == 7 {
                    SHARPEN_SKILL_BLADESCALE_COMBO
                } else if read_skill_bitset_base(equip_mgr).is_some_and(|base| unsafe { bitset_has_bladescale(base) }) {
                    SHARPEN_SKILL_BLADESCALE
                } else {
                    SHARPEN_WEAPON_SEREGIOS
                }
            }
            SHARP_CTX_VALOR_DB => SHARPEN_STYLE_VALOR_DB,
            SHARP_CTX_WHETSTONE => {
                let item_id = player.checked_add(game::PLAYER_ITEM_ID).and_then(mem::read16).unwrap_or(0);
                if item_id as u32 == game::ITEM_ALCHEMY_WHETSTONE {
                    SHARPEN_STYLE_ALCHEMY
                } else {
                    SHARPEN_ITEM_WHETSTONE
                }
            }
            SHARP_CTX_READINESS => SHARPEN_ART_READINESS,
            _ => match weapon_type {
                game::WEAPON_SNS => SHARPEN_ITEM_SNS_OIL,
                game::WEAPON_IG => SHARPEN_KINSECT,
                _ => SHARPEN_OTHER,
            },
        };
        push_proc(PROC_SHARPEN, source, 1, actual_gain);
    }
}

/// 读取当前本机玩家对象指针(绘制线程给调试面板读当前武器与动作编号用)。
pub fn local_player_ptr() -> Option<u32> {
    let text = TEXT.load(Relaxed);
    if text == 0 {
        return None;
    }
    let manager = mem::read32(text.wrapping_add(game::PLAYER_MANAGER))?;
    let slots = manager.checked_add(game::PLAYER_SLOTS)?;
    if !mem::readable(slots, game::PLAYER_COUNT * 4) {
        return None;
    }
    let index = mem::read32(text.wrapping_add(game::LOCAL_INFO))
        .and_then(|info| info.checked_add(game::LOCAL_INDEX))
        .and_then(mem::read32)
        .filter(|&i| i < game::PLAYER_COUNT)
        .unwrap_or(0);
    let ptr = unsafe { mem::peek32(slots + index * 4) };
    (ptr != 0).then_some(ptr)
}

/// 攻击者是不是猎人、是不是本机玩家。两个全局指针每次重新读: 进出任务时对象会重建。
fn attacker_flags(owner: u32) -> u32 {
    let text = TEXT.load(Relaxed);
    // 两个全局变量在 main 的 .bss 里, 一直可读; 它们指向的堆对象要先查。
    let manager = unsafe { mem::peek32(text.wrapping_add(game::PLAYER_MANAGER)) };
    let Some(slots) = manager.checked_add(game::PLAYER_SLOTS) else { return FLAG_NO_ROSTER };
    if !mem::readable(slots, game::PLAYER_COUNT * 4) {
        return FLAG_NO_ROSTER;
    }
    if owner == 0 {
        return 0;
    }
    let mut flags = 0;
    for index in 0..game::PLAYER_COUNT {
        if unsafe { mem::peek32(slots + index * 4) } == owner {
            flags |= FLAG_HUNTER;
        }
    }
    let info = unsafe { mem::peek32(text.wrapping_add(game::LOCAL_INFO)) };
    let local = info.checked_add(game::LOCAL_INDEX).and_then(mem::read32);
    match local {
        Some(index) if index < game::PLAYER_COUNT => {
            if unsafe { mem::peek32(slots + index * 4) } == owner {
                flags |= FLAG_LOCAL;
            }
        }
        // 不知道本机是几号位: 单人游戏里猎人只有自己, 当成本机玩家。
        _ => {
            if flags & FLAG_HUNTER != 0 {
                flags |= FLAG_LOCAL;
            }
        }
    }
    flags
}
