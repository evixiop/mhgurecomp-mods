//! 任务内狩猎统计: 记录一局狩猎内所有攻击的打点分布(弱点/非弱点/固定异常、各肉质与部位明细、会心率)
//! 以及物理伤害、属性伤害(含五属性明细)与异常伤害占比。
//!
//! - **游戏内实时窗口**: 在任务内实时显示本局统计(支持开关、位置 X/Y 与大小缩放; 固定单一整数字号, 不刷图集);
//!   怪物死亡或任务进入结算后停止累计伤害, 但只要还没离开任务地图, 本局数据与窗口就继续正常显示。
//! - **上一局复盘(Forge 菜单与日志)**: 通过只读轮询 `DEPART (main+0x188AD90)` 检测任务阶段, 只在猎人回到集会所
//!   (任务对象空闲)时把本局归档为 `last_hunt` 并输出结构化复盘日志 `[dmgtext] hunt_stats ...`; 即使关闭游戏内悬浮窗也持续后台记录。
//! - 全部运行在绘制线程上, 零堆分配、零 panic、不读 `menu_language` 或 `crate::text`(悬浮窗语言随招式名语言)。

use core::fmt::Write;
use core::ptr::null_mut;

use forge::log::prelude::*;
use forge::sys::imgui::{
    igGetBackgroundDrawList_Nil, igGetFont, ImDrawFlags, ImDrawList, ImDrawList_AddRect, ImDrawList_AddRectFilled,
    ImDrawList_AddText_FontPtr, ImFont, ImFont_CalcTextSizeA, ImVec2,
};

use crate::body_parts;
use crate::config::Settings;
use crate::game::{self, AFFINITY_CRITICAL, AFFINITY_FEEBLE, WEAK_HITZONE};
use crate::hit::{
    self, Hit, ProcEvent, CHAL_LV1, CHAL_LV2, CHAL_NONE, CHAL_PROWLER, ELEM_DRAGON, ELEM_FIRE, ELEM_ICE, ELEM_THUNDER,
    ELEM_WATER, FLAG_BLAST, FLAG_ENRAGED, FLAG_HITZONE, FLAG_HP_KNOWN, FLAG_LOCAL, FLAG_NO_ROSTER, FLAG_PINNED,
    FLAG_POISON, PROC_AMMO_SAVER, PROC_HEAVY_POLISH, PROC_RS_DB_BUILTIN, PROC_RS_SKILL_HALF, PROC_RS_SKILL_RNG,
    PROC_SHARPEN, SHARPEN_ART_READINESS, SHARPEN_ITEM_SNS_OIL, SHARPEN_ITEM_WHETSTONE, SHARPEN_KINSECT, SHARPEN_OTHER,
    SHARPEN_SKILL_BLADESCALE, SHARPEN_SKILL_BLADESCALE_COMBO, SHARPEN_SKILL_CHAL_SHEATH, SHARPEN_SOURCE_COUNT,
    SHARPEN_STYLE_ALCHEMY, SHARPEN_STYLE_VALOR_DB, SHARPEN_WEAPON_SEREGIOS,
};
use crate::lang;
use crate::mem;
use crate::popup;
use crate::queue;
use crate::style;
use crate::Owned;

/// 磨刀来源三大分类下标表(技能磨刀 / 风格自带磨刀 / 武器·狩技·道具磨刀)。
pub const SHARPEN_SKILL_SRCS: [usize; 3] = [
    SHARPEN_SKILL_BLADESCALE as usize,
    SHARPEN_SKILL_CHAL_SHEATH as usize,
    SHARPEN_SKILL_BLADESCALE_COMBO as usize,
];
pub const SHARPEN_STYLE_SRCS: [usize; 2] = [SHARPEN_STYLE_VALOR_DB as usize, SHARPEN_STYLE_ALCHEMY as usize];
pub const SHARPEN_OTHER_SRCS: [usize; 6] = [
    SHARPEN_WEAPON_SEREGIOS as usize,
    SHARPEN_ART_READINESS as usize,
    SHARPEN_ITEM_SNS_OIL as usize,
    SHARPEN_KINSECT as usize,
    SHARPEN_ITEM_WHETSTONE as usize,
    SHARPEN_OTHER as usize,
];

/// 单个任务内最多追踪多少种独立打点桶(怪物形态 × 部位 × 肉质/固定/毒/爆破); 超出时合入 `overflow`。
pub const MAX_SPOTS: usize = 32;
/// 游戏内实时悬浮窗最多展示前几条部位打点明细(8 条足以完整展示常规大型怪物全部部位)。
const HUD_TOP_SPOTS: usize = 8;
/// 无真实部位(例如毒伤)时的 `part` 占位值。
pub const SPOT_NO_PART: u8 = 0xFF;
/// 字体加载后图集预热帧数(与 `popup.rs` / `debug_hud.rs` 一致)。
const WARMUP_FRAMES: u32 = 3;
/// 基准字号(1080p, `stats_size = 100%`)。
const BASE_PX: f32 = 18.0;
/// 在集会所调整悬浮窗位置/大小时的临时定位预览时长(ms)。
const HUB_PREVIEW_MS: u32 = 3000;

/// 无肉质打点桶的特殊 `zone` 分类码(`has_zone == false`)。
pub const SPOT_FIXED: u8 = 0;
pub const SPOT_POISON: u8 = 1;
pub const SPOT_BLAST: u8 = 2;

/// 一局狩猎的结束状态。
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    InProgress,
    Cleared,
    SubCleared,
    Failed,
    Abandoned,
    Ended,
}

impl Outcome {
    pub fn log_tag(self) -> &'static str {
        match self {
            Self::InProgress => "in_progress",
            Self::Cleared => "clear",
            Self::SubCleared => "subclear",
            Self::Failed => "fail",
            Self::Abandoned => "abandon",
            Self::Ended => "ended",
        }
    }
}

/// 单类打点桶: 按 `(em_type, part, has_zone, zone)` 独立统计每个具体部位的命中与伤害;
/// 毒伤等无部位伤害用 `em_type = 0, part = SPOT_NO_PART` 合并归类。
#[derive(Clone, Copy)]
pub struct SpotBucket {
    pub em_type: u16,
    pub part: u8,
    pub has_zone: bool,
    pub zone: u8,
    pub hits: u32,
    pub crit_hits: u32,
    pub dmg: u32,
    pub phys_dmg: u32,
    pub elem_dmg: u32,
}

impl SpotBucket {
    pub const EMPTY: Self = Self {
        em_type: 0,
        part: SPOT_NO_PART,
        has_zone: false,
        zone: 0,
        hits: 0,
        crit_hits: 0,
        dmg: 0,
        phys_dmg: 0,
        elem_dmg: 0,
    };

    pub fn is_weak(self) -> bool {
        self.has_zone && self.zone >= WEAK_HITZONE
    }
}

/// 单局狩猎的完整统计快照(纯值类型, 可安全复制到菜单/日志渲染, 零堆分配)。
#[derive(Clone, Copy)]
pub struct HuntSummary {
    pub quest_id: u32,
    pub weapon_id: Option<u8>,
    pub started_ms: u32,
    pub ended_ms: u32,
    /// 权威游戏任务耗时(秒, 来自 `sQuest+0x1C/+0xCC` 与 `sMain+0x38`, 与最终任务结算时间一致;
    /// 自动随暂停菜单/换区读盘/回家玉/过场动画停表; 无时限任务或未读到时为 `None`, 回退 `NOW_MS`)。
    pub quest_secs: Option<u32>,
    pub outcome: Outcome,
    pub total_hits: u32,
    pub attack_hits: u32,
    pub crit_hits: u32,
    pub feeble_hits: u32,
    pub total_dmg: u32,
    pub phys_dmg: u32,
    pub elem_dmg: u32,
    pub status_dmg: u32,
    pub poison_dmg: u32,
    pub poison_hits: u32,
    pub blast_dmg: u32,
    pub blast_hits: u32,
    /// 火 / 水 / 雷 / 冰 / 龙 五属性累计伤害。
    pub elem_by_kind: [u32; 5],
    pub weak_hits: u32,
    pub weak_dmg: u32,
    pub non_weak_hits: u32,
    pub non_weak_dmg: u32,
    pub no_zone_hits: u32,
    pub no_zone_dmg: u32,
    /// 大型怪物处于怒态(`enemy_param+0x518 == 1`, 对应挑战者技能生效期)下的命中次数与累计伤害。
    pub enraged_hits: u32,
    pub enraged_dmg: u32,
    /// 挑战者实装等级(`CHAL_NONE` 未配 / `CHAL_LV1` / `CHAL_LV2` / `CHAL_PROWLER`)。
    pub chal_level: u8,
    /// 挑战者有效计时窗口总时长与生效时长(ms, 自动随任务暂停/换区/回家玉停表)。
    pub active_ms: u32,
    pub chal_active_ms: u32,
    /// 挑战者生效期间(或未配时同区存在发怒大型怪期间)的本机命中次数与累计伤害。
    pub chal_hits: u32,
    pub chal_dmg: u32,
    /// 弹药节约(节弹): 检定次数、免耗次数、累计省弹/瓶数。
    pub ammo_checks: u32,
    pub ammo_procs: u32,
    pub ammo_saved: u32,
    /// 技能利刃(含二名魂/人剑一体): -1 概率检定次数/免耗次数、多点半耗次数、累计省斩点数。
    pub rs_skill_checks: u32,
    pub rs_skill_procs: u32,
    pub rs_skill_half_hits: u32,
    pub rs_skill_saved: u32,
    /// 双刀自带 50% 免耗斩味(`hit+0x30 & 0x1000`): 检定次数、免耗次数、累计省斩点数。
    pub rs_db_checks: u32,
    pub rs_db_procs: u32,
    pub rs_db_saved: u32,
    /// 刚刃打磨免耗生效期: 免耗次数、累计省斩点数(独立计数, 不混入利刃 50% 触发率)。
    pub heavy_polish_procs: u32,
    pub heavy_polish_saved: u32,
    /// 磨刀/回斩按来源分类统计(下标 = `hit::SHARPEN_*`): 触发次数与实际恢复斩味点数。
    pub sharpen_counts: [u32; SHARPEN_SOURCE_COUNT],
    pub sharpen_pts: [u32; SHARPEN_SOURCE_COUNT],
    pub spots: [SpotBucket; MAX_SPOTS],
    pub spot_len: usize,
    pub overflow_hits: u32,
    pub overflow_dmg: u32,
}

impl HuntSummary {
    pub const EMPTY: Self = Self {
        quest_id: 0,
        weapon_id: None,
        started_ms: 0,
        ended_ms: 0,
        quest_secs: None,
        outcome: Outcome::InProgress,
        total_hits: 0,
        attack_hits: 0,
        crit_hits: 0,
        feeble_hits: 0,
        total_dmg: 0,
        phys_dmg: 0,
        elem_dmg: 0,
        status_dmg: 0,
        poison_dmg: 0,
        poison_hits: 0,
        blast_dmg: 0,
        blast_hits: 0,
        elem_by_kind: [0; 5],
        weak_hits: 0,
        weak_dmg: 0,
        non_weak_hits: 0,
        non_weak_dmg: 0,
        no_zone_hits: 0,
        no_zone_dmg: 0,
        enraged_hits: 0,
        enraged_dmg: 0,
        chal_level: CHAL_NONE,
        active_ms: 0,
        chal_active_ms: 0,
        chal_hits: 0,
        chal_dmg: 0,
        ammo_checks: 0,
        ammo_procs: 0,
        ammo_saved: 0,
        rs_skill_checks: 0,
        rs_skill_procs: 0,
        rs_skill_half_hits: 0,
        rs_skill_saved: 0,
        rs_db_checks: 0,
        rs_db_procs: 0,
        rs_db_saved: 0,
        heavy_polish_procs: 0,
        heavy_polish_saved: 0,
        sharpen_counts: [0; SHARPEN_SOURCE_COUNT],
        sharpen_pts: [0; SHARPEN_SOURCE_COUNT],
        spots: [SpotBucket::EMPTY; MAX_SPOTS],
        spot_len: 0,
        overflow_hits: 0,
        overflow_dmg: 0,
    };

    pub fn has_challenger_stats(&self) -> bool {
        self.chal_level != CHAL_NONE || self.chal_active_ms > 0 || self.chal_hits > 0 || self.chal_dmg > 0
    }

    pub fn has_razor_sharp_stats(&self) -> bool {
        self.rs_skill_checks > 0 || self.rs_skill_half_hits > 0 || self.rs_db_checks > 0 || self.heavy_polish_procs > 0
    }

    pub fn has_proc_save_stats(&self) -> bool {
        self.ammo_checks > 0 || self.has_razor_sharp_stats()
    }

    pub fn sharpen_group_count(&self, srcs: &[usize]) -> u32 {
        let mut total = 0u32;
        for &idx in srcs {
            if let Some(&c) = self.sharpen_counts.get(idx) {
                total = total.saturating_add(c);
            }
        }
        total
    }

    pub fn total_sharpen_count(&self) -> u32 {
        let mut total = 0u32;
        for &c in &self.sharpen_counts {
            total = total.saturating_add(c);
        }
        total
    }

    pub fn total_sharpen_pts(&self) -> u32 {
        let mut total = 0u32;
        for &p in &self.sharpen_pts {
            total = total.saturating_add(p);
        }
        total
    }

    pub fn has_proc_activity(&self) -> bool {
        self.has_proc_save_stats() || self.total_sharpen_count() > 0
    }

    /// 返回按命中次数降序(次关键字: 伤害降序、有肉质优先、肉质降序)排好的打点下标。
    pub fn sorted_spot_indices(&self) -> ([usize; MAX_SPOTS], usize) {
        let mut order = [0usize; MAX_SPOTS];
        let len = self.spot_len.min(MAX_SPOTS);
        for idx in 0..len {
            order[idx] = idx;
        }
        let mut i = 1;
        while i < len {
            let cur = order[i];
            let mut j = i;
            while j > 0 && spot_beats(&self.spots[cur], &self.spots[order[j - 1]]) {
                order[j] = order[j - 1];
                j -= 1;
            }
            order[j] = cur;
            i += 1;
        }
        (order, len)
    }

    pub fn duration_secs(&self, now_ms: u32) -> u32 {
        if let Some(secs) = self.quest_secs {
            return secs;
        }
        if self.started_ms == 0 && self.ended_ms == 0 {
            return 0;
        }
        let end = match self.outcome {
            Outcome::InProgress => now_ms,
            _ => self.ended_ms,
        };
        end.wrapping_sub(self.started_ms) / 1000
    }
}

fn spot_beats(a: &SpotBucket, b: &SpotBucket) -> bool {
    if a.hits != b.hits {
        return a.hits > b.hits;
    }
    if a.dmg != b.dmg {
        return a.dmg > b.dmg;
    }
    if a.has_zone != b.has_zone {
        return a.has_zone;
    }
    if a.zone != b.zone {
        return a.zone > b.zone;
    }
    if a.part != b.part {
        return a.part < b.part;
    }
    a.em_type < b.em_type
}

/// 四舍五入千分比 `0..=1000`(用于格式化 `XX.X%`), `total == 0` 时安全返回 0。
/// 避免 `u64::saturating_add`(LLVM 在 ARMv7 NEON 下会降级为 `vqadd.u64`, 兼容解释器不支持 64 位饱和加)。
pub fn permille_u32(part: u32, total: u32) -> u32 {
    if total == 0 {
        return 0;
    }
    let total64 = total as u64;
    let scaled = ((part as u64) * 1000 + total64 / 2) / total64;
    scaled.min(1000) as u32
}

/// 武器短码(ASCII, 供日志与菜单复盘使用)。
pub fn weapon_code(id: u8) -> &'static str {
    match id {
        0 => "we00",
        1 => "we01",
        2 => "we02",
        3 => "we03",
        4 => "we04",
        6 => "we06",
        7 => "we07",
        8 => "we08",
        9 => "we09",
        10 => "we10",
        11 => "we11",
        12 => "we12",
        13 => "we13",
        14 => "we14",
        15 => "we15",
        _ => "we??",
    }
}

struct QuestProbe {
    quest_data: u32,
    phase: u32,
    status: u8,
    quest_id: u32,
    quest_elapsed_secs: Option<u32>,
    remain_ticks: i32,
    fps: i32,
    use_quest_clock: bool,
}

struct ChalProbe {
    valid: bool,
    level: u8,
    active: bool,
}

/// 按怪物对象地址追踪是否已打出过击杀线伤害(用来拦截骑乘/空中/特殊动画期间 1 HP 锁血的重复无效伤害)。
const MAX_TARGET_TRACK: usize = 8;

#[derive(Clone, Copy)]
struct TargetHp {
    target: u32,
    depleted: bool,
}

impl TargetHp {
    const EMPTY: Self = Self { target: 0, depleted: false };
}

struct State {
    current: HuntSummary,
    last: Option<HuntSummary>,
    ever_saw_depart: bool,
    /// 当前是否处在有效任务地图内(进行中或已冻结待离图; 不含集会所与读盘 `phase == 0`)。
    on_map: bool,
    /// `DEPART` 当前是否已挂载任务数据且尚未进入结算/离图(`quest_data != 0 && !is_ending`)。
    /// 供 `record_hit` 兜底: 若某特殊任务出现预期外的 `phase`/`status`, 真实命中仍可自动解除归档开始统计。
    quest_loaded: bool,
    probe_quest_data: u32,
    probe_quest_id: u32,
    probe_quest_secs: Option<u32>,
    probe_remain_ticks: Option<i32>,
    /// 用户局中手动点「清空本局统计」时记录的基准游戏耗时(秒); 新开局归 0。
    quest_clock_base: u32,
    /// 挑战者有效计时基准: 上一帧 `sQuest+0x1C` 剩余 tick、余数、以及无时限任务下的 `now_ms`。
    last_remain_ticks: Option<i32>,
    tick_rem_ms: u32,
    last_tick_now_ms: Option<u32>,
    /// 当前帧本机玩家是否处于挑战者生效态(或未配时同区存在发怒大型怪)。
    chal_active_now: bool,
    proc_reader: queue::ProcReader,
    /// 怪物死亡/任务进入结算或离开地图后为 true: 不再累计新的命中。
    current_frozen: bool,
    /// 冻结发生时的帧号; 只接纳该帧之前已入队的命中(保住最后一击)。
    freeze_frame: u32,
    last_quest_data: u32,
    last_quest_id: u32,
    current_archived: bool,
    preview_until_ms: Option<u32>,
    targets: [TargetHp; MAX_TARGET_TRACK],
    target_next: usize,
}

/// 只在绘制线程上读写。
static STATE: Owned<State> = Owned::new(State {
    current: HuntSummary::EMPTY,
    last: None,
    ever_saw_depart: false,
    on_map: false,
    quest_loaded: false,
    probe_quest_data: 0,
    probe_quest_id: 0,
    probe_quest_secs: None,
    probe_remain_ticks: None,
    quest_clock_base: 0,
    last_remain_ticks: None,
    tick_rem_ms: 0,
    last_tick_now_ms: None,
    chal_active_now: false,
    proc_reader: queue::ProcReader::new(),
    current_frozen: false,
    freeze_frame: 0,
    last_quest_data: 0,
    last_quest_id: 0,
    current_archived: false,
    preview_until_ms: None,
    targets: [TargetHp::EMPTY; MAX_TARGET_TRACK],
    target_next: 0,
});

fn reset_targets(state: &mut State) {
    state.targets = [TargetHp::EMPTY; MAX_TARGET_TRACK];
    state.target_next = 0;
}

/// 依据命中前的怪物剩余有效血量(`hp - pending_dmg - phase_floor`)计算本击实际扣除的血量:
/// - 斩杀或触及阶段锁血下限溢出(伤害 > 剩余有效 HP): 封顶为剩余有效 HP, 使整局总伤与怪物实际扣血一致;
/// - 死后残留命中或阶段锁血期命中(`hp_rem == 0`, 如老山龙 1 区 50% / 击退 25%、阁螳螂/墟城阶段锁血)
///   以及骑乘/不可击杀 1 HP 锁血期(`hp_rem == 1` 且此前已打到下限): 计 0 并跳过;
/// - 阶段解锁或怪物回血(`hp_rem > 1`): 自动解除 `depleted` 标记并恢复统计。
fn effective_damage(state: &mut State, hit: &Hit) -> u32 {
    let raw = hit.damage as u32;
    if hit.flags & FLAG_HP_KNOWN == 0 {
        return raw;
    }
    let rem = hit.hp_rem as u32;
    let slot_idx = if hit.target == 0 {
        None
    } else if let Some(idx) = state.targets.iter().position(|t| t.target == hit.target) {
        Some(idx)
    } else if let Some(idx) = state.targets.iter().position(|t| t.target == 0) {
        state.targets[idx] = TargetHp { target: hit.target, depleted: false };
        Some(idx)
    } else {
        let idx = state.target_next % MAX_TARGET_TRACK;
        state.target_next = idx + 1;
        state.targets[idx] = TargetHp { target: hit.target, depleted: false };
        Some(idx)
    };
    if rem > 1 {
        if let Some(idx) = slot_idx {
            state.targets[idx].depleted = raw >= rem;
        }
        return raw.min(rem);
    }
    if rem == 0 {
        if let Some(idx) = slot_idx {
            state.targets[idx].depleted = true;
        }
        return 0;
    }
    // rem == 1: 若此前已对该目标打出击杀线伤害, 说明处于 1 HP 锁血(骑乘/换区/特殊招式), 不重复计伤。
    if let Some(idx) = slot_idx {
        if state.targets[idx].depleted {
            return 0;
        }
        if raw >= rem {
            state.targets[idx].depleted = true;
        }
    }
    raw.min(rem)
}

pub fn current_snapshot() -> HuntSummary {
    unsafe { (*STATE.get()).current }
}

pub fn last_snapshot() -> Option<HuntSummary> {
    unsafe { (*STATE.get()).last }
}

pub fn clear_current(now_ms: u32) {
    let state = unsafe { &mut *STATE.get() };
    let qid = state.current.quest_id;
    let weapon = state.current.weapon_id;
    let chal_level = state.current.chal_level;
    state.quest_clock_base = state.probe_quest_secs.unwrap_or(0);
    state.last_remain_ticks = state.probe_remain_ticks;
    state.tick_rem_ms = 0;
    state.last_tick_now_ms = Some(now_ms);
    state.current = HuntSummary {
        quest_id: qid,
        weapon_id: weapon,
        chal_level,
        started_ms: now_ms,
        quest_secs: state.probe_quest_secs.map(|_| 0),
        ..HuntSummary::EMPTY
    };
    reset_targets(state);
}

/// 在集会所调整统计悬浮窗位置/大小时触发短时定位预览。
pub fn touch_hud_preview(now_ms: u32) {
    let state = unsafe { &mut *STATE.get() };
    state.preview_until_ms = Some(now_ms.wrapping_add(HUB_PREVIEW_MS));
}

/// 手动将复盘数据输出到 Forge 日志(优先输出上一局; 若暂无上一局但本局已有命中或技能记录则输出本局)。
pub fn log_review() -> bool {
    let state = unsafe { &*STATE.get() };
    if let Some(last) = state.last {
        log_summary(&last, 0);
        return true;
    }
    if state.current.total_hits > 0 || state.current.has_proc_activity() {
        log_summary(&state.current, crate::hit::NOW_MS.load(core::sync::atomic::Ordering::Relaxed));
        return true;
    }
    false
}

fn read_live_weapon() -> Option<u8> {
    let player = hit::local_player_ptr()?;
    let text = hit::main_base();
    mem::read32(player).and_then(|vt| game::weapon_from_vtable(vt.wrapping_sub(text)))
}

fn read_game_fps(main_base: u32) -> i32 {
    mem::read32(main_base.wrapping_add(game::SMAIN))
        .and_then(|smain| smain.checked_add(game::SMAIN_FPS))
        .and_then(mem::read32)
        .map(f32::from_bits)
        .filter(|&fps| fps.is_finite() && (1.0..=240.0).contains(&fps))
        .map_or(30, |fps| fps as i32)
}

fn probe_quest(main_base: u32) -> Option<QuestProbe> {
    if main_base == 0 {
        return None;
    }
    let depart = mem::read32(main_base.wrapping_add(game::DEPART))?;
    if depart == 0 || !mem::readable(depart, game::DEPART_SPAN) {
        return None;
    }
    // SAFETY: 刚确认 [depart, depart + DEPART_SPAN) 可读(含 +0x1C/+0x4C/+0x50/+0xA4/+0xCC/+0xE0)。
    let (remain_ticks, phase, status, quest_data, limit_min, quest_id) = unsafe {
        (
            mem::peek32(depart + game::DEPART_REMAIN_TICKS) as i32,
            mem::peek32(depart + game::DEPART_PHASE),
            mem::peek8(depart + game::DEPART_STATUS),
            mem::peek32(depart + game::DEPART_QUEST_DATA),
            mem::peek32(depart + game::DEPART_LIMIT_MIN) as i32,
            mem::peek32(depart + game::DEPART_QUEST_ID),
        )
    };
    let unlimited = depart.checked_add(game::DEPART_UNLIMITED).and_then(mem::read8).unwrap_or(0) != 0;
    let fps = read_game_fps(main_base);
    let use_quest_clock = !unlimited && limit_min > 0 && remain_ticks >= 0;
    let quest_elapsed_secs = if use_quest_clock {
        let limit_ticks = limit_min.saturating_mul(60).saturating_mul(fps);
        if remain_ticks <= limit_ticks {
            Some(((limit_ticks - remain_ticks) / fps) as u32)
        } else {
            None
        }
    } else {
        None
    };
    Some(QuestProbe { quest_data, phase, status, quest_id, quest_elapsed_secs, remain_ticks, fps, use_quest_clock })
}

/// 检测同区域是否存在存活且发怒的大型怪物(镜像游戏 `main+0x694D0`, 供未实装挑战者时统计潜在覆盖率)。
fn has_enraged_large_in_area(main_base: u32, player: u32) -> Option<bool> {
    if main_base == 0 {
        return None;
    }
    let player_area = player.checked_add(game::ACTOR_AREA_ID).and_then(mem::read8)?;
    let mgr = mem::read32(main_base.wrapping_add(game::ENEMY_MANAGER))?;
    if mgr == 0 {
        return None;
    }
    let slots = mgr.checked_add(game::ENEMY_SLOTS)?;
    if !mem::readable(slots, game::ENEMY_SLOT_COUNT * 4) {
        return None;
    }
    for i in 0..game::ENEMY_SLOT_COUNT {
        let enemy = unsafe { mem::peek32(slots + i * 4) };
        if enemy == 0 {
            continue;
        }
        if enemy.checked_add(game::ENEMY_ACTIVE).and_then(mem::read8).unwrap_or(0) == 0 {
            continue;
        }
        if enemy.checked_add(game::ENEMY_IS_LARGE).and_then(mem::read8) != Some(1) {
            continue;
        }
        if enemy.checked_add(game::ACTOR_AREA_ID).and_then(mem::read8) != Some(player_area) {
            continue;
        }
        let Some(param) = enemy.checked_add(game::ENEMY_HZ_TABLE).and_then(mem::read32) else { continue };
        if param == 0 {
            continue;
        }
        let alive = param.checked_add(game::ENEMY_PARAM_ALIVE_FLAG).and_then(mem::read8).unwrap_or(0) & 1 != 0;
        let enraged = param.checked_add(game::ENEMY_PARAM_RAGE_STATE).and_then(mem::read8) == Some(1);
        if alive && enraged {
            return Some(true);
        }
    }
    Some(false)
}

/// 读取本机玩家的挑战者状态:
/// - 已实装挑战者(+1/+2/含挑战者二名魂/猎猫挑战者): 直接读游戏运行时 Buff 位 `player+0x2840 & (1 << 26)`;
/// - 未实装挑战者: 扫描 `sEnemy` 同区存活发怒大型怪, 作为潜在覆盖率参考(无 `sEnemy` 时返回 `valid = false`)。
fn probe_challenger(main_base: u32) -> ChalProbe {
    let Some(player) = hit::local_player_ptr() else {
        return ChalProbe { valid: false, level: CHAL_NONE, active: false };
    };
    let level = hit::challenger_level(player);
    if level != CHAL_NONE {
        let buff0 = player.checked_add(game::PLAYER_BUFF_FLAGS_0).and_then(mem::read32).unwrap_or(0);
        return ChalProbe { valid: true, level, active: (buff0 & game::BUFF0_CHALLENGER) != 0 };
    }
    match has_enraged_large_in_area(main_base, player) {
        Some(active) => ChalProbe { valid: true, level: CHAL_NONE, active },
        None => ChalProbe { valid: false, level: CHAL_NONE, active: false },
    }
}

fn apply_proc_event(cur: &mut HuntSummary, ev: ProcEvent) {
    match ev.kind {
        PROC_AMMO_SAVER => {
            cur.ammo_checks = cur.ammo_checks.saturating_add(1);
            if ev.flag != 0 {
                cur.ammo_procs = cur.ammo_procs.saturating_add(1);
                cur.ammo_saved = cur.ammo_saved.saturating_add(ev.value as u32);
            }
        }
        PROC_RS_SKILL_RNG => {
            cur.rs_skill_checks = cur.rs_skill_checks.saturating_add(1);
            if ev.flag != 0 {
                cur.rs_skill_procs = cur.rs_skill_procs.saturating_add(1);
                cur.rs_skill_saved = cur.rs_skill_saved.saturating_add(ev.value as u32);
            }
        }
        PROC_RS_SKILL_HALF => {
            cur.rs_skill_half_hits = cur.rs_skill_half_hits.saturating_add(1);
            cur.rs_skill_saved = cur.rs_skill_saved.saturating_add(ev.value as u32);
        }
        PROC_RS_DB_BUILTIN => {
            cur.rs_db_checks = cur.rs_db_checks.saturating_add(1);
            if ev.flag != 0 {
                cur.rs_db_procs = cur.rs_db_procs.saturating_add(1);
                cur.rs_db_saved = cur.rs_db_saved.saturating_add(ev.value as u32);
            }
        }
        PROC_HEAVY_POLISH => {
            cur.heavy_polish_procs = cur.heavy_polish_procs.saturating_add(1);
            cur.heavy_polish_saved = cur.heavy_polish_saved.saturating_add(ev.value as u32);
        }
        PROC_SHARPEN => {
            let idx = ev.sub as usize;
            if let Some(count) = cur.sharpen_counts.get_mut(idx) {
                *count = count.saturating_add(1);
            }
            if let Some(pts) = cur.sharpen_pts.get_mut(idx) {
                *pts = pts.saturating_add(ev.value as u32);
            }
        }
        _ => {}
    }
}

fn drain_procs(state: &mut State, now_ms: u32) {
    let mut words = [0u32; queue::PROC_WORDS];
    while state.proc_reader.pop(&mut words) {
        let ev = ProcEvent::from_words(&words);
        if state.current_archived {
            if state.quest_loaded && !state.current_frozen {
                state.quest_clock_base = 0;
                state.last_remain_ticks = state.probe_remain_ticks;
                state.tick_rem_ms = 0;
                state.last_tick_now_ms = Some(now_ms);
                state.current = HuntSummary {
                    quest_id: state.probe_quest_id,
                    weapon_id: read_live_weapon(),
                    started_ms: now_ms,
                    quest_secs: state.probe_quest_secs,
                    outcome: Outcome::InProgress,
                    ..HuntSummary::EMPTY
                };
                state.current_archived = false;
                state.on_map = true;
                state.last_quest_data = state.probe_quest_data;
                state.last_quest_id = state.probe_quest_id;
                reset_targets(state);
            } else {
                continue;
            }
        }
        if state.current_frozen && ev.frame.wrapping_sub(state.freeze_frame) < 0x8000_0000 {
            continue;
        }
        if state.current.started_ms == 0 {
            state.current.started_ms = now_ms;
        }
        if state.current.weapon_id.is_none() {
            state.current.weapon_id = read_live_weapon();
        }
        apply_proc_event(&mut state.current, ev);
    }
}

fn outcome_from_status(status: u8) -> Outcome {
    match status {
        3 | 4 => Outcome::Cleared,
        7 => Outcome::SubCleared,
        5 => Outcome::Failed,
        6 => Outcome::Abandoned,
        _ => Outcome::Ended,
    }
}

/// 怪物死亡或任务进入结算/离开地图: 停止累计伤害并固定结局, 但保留本局数据供实时窗口继续显示。
fn freeze_current(state: &mut State, outcome: Outcome, now_ms: u32) {
    if state.current_frozen || state.current_archived {
        return;
    }
    if state.current.outcome == Outcome::InProgress {
        state.current.outcome = outcome;
        if state.current.started_ms != 0 && state.current.ended_ms == 0 {
            state.current.ended_ms = now_ms;
        }
    }
    state.current_frozen = true;
    state.freeze_frame = hit::FRAME.load(core::sync::atomic::Ordering::Relaxed);
}

/// 回到集会所(或直接开始新任务)时把本局归档为上一局; 0 命中不覆盖已有复盘。
fn archive_current(state: &mut State, outcome: Outcome, now_ms: u32) {
    if state.current_archived {
        return;
    }
    let mut snapshot = state.current;
    if snapshot.outcome == Outcome::InProgress {
        snapshot.outcome = outcome;
        if snapshot.ended_ms == 0 {
            snapshot.ended_ms = now_ms;
        }
    }
    if snapshot.total_hits > 0 {
        state.last = Some(snapshot);
        log_summary(&snapshot, now_ms);
    }
    state.current = HuntSummary::EMPTY;
    state.current_frozen = false;
    state.freeze_frame = 0;
    state.current_archived = true;
    reset_targets(state);
}

/// 每帧在消费命中队列前调用: 轮询 `DEPART` 检测任务阶段, 采样挑战者覆盖计时, 并消费节弹/利刃/磨刀事件队列。
pub fn tick(main_base: u32, now_ms: u32) {
    let state = unsafe { &mut *STATE.get() };
    let probe_opt = probe_quest(main_base);
    let mut is_active = false;
    let mut is_playing_phase = false;
    if let Some(ref probe) = probe_opt {
        state.ever_saw_depart = true;
        let has_quest_data = probe.quest_data != 0;
        is_active = has_quest_data && matches!(probe.phase, 1 | 2) && matches!(probe.status, 2 | 8);
        is_playing_phase = has_quest_data && probe.phase == 1 && probe.status == 2;
        let is_ending = has_quest_data && (matches!(probe.phase, 3 | 4 | 5) || matches!(probe.status, 3..=7));
        // 结算画面 / 离图收尾: quest_data 已清空但 phase 仍在 3..=5 或 status 仍在 3..=7。
        let in_results = !has_quest_data && (matches!(probe.phase, 3 | 4 | 5) || matches!(probe.status, 3..=7));
        // 回到集会所空闲: quest_data 已清空且不在结算画面(兼容 quest-reset 立即放弃后的残留字段)。
        let at_hub = !has_quest_data && !in_results;

        state.quest_loaded = has_quest_data && !is_ending;
        state.probe_quest_data = probe.quest_data;
        state.probe_quest_id = probe.quest_id;
        state.probe_quest_secs = probe.quest_elapsed_secs;
        state.probe_remain_ticks = probe.use_quest_clock.then_some(probe.remain_ticks);

        // 关键: 真实游戏在任务读盘(NowLoading)期间就会先把 quest_data 置为非零且 status = 2、phase = 0,
        // 进图首帧 sQuest::update 才把 phase 从 0 切到 1。因此读盘期不能提前污染 on_map/last_quest_data,
        // 且只要 current_archived 为 true, 进入 is_active 就必须视为新开局并解除归档。
        let session_changed = is_active
            && (state.current_archived
                || !state.on_map
                || state.current_frozen
                || (state.last_quest_data != 0 && state.last_quest_data != probe.quest_data)
                || (state.last_quest_id != 0 && probe.quest_id != 0 && state.last_quest_id != probe.quest_id));

        if session_changed {
            if state.current.total_hits > 0 && !state.current_archived {
                archive_current(state, Outcome::Ended, now_ms);
            }
            state.quest_clock_base = 0;
            state.last_remain_ticks = state.probe_remain_ticks;
            state.tick_rem_ms = 0;
            state.last_tick_now_ms = Some(now_ms);
            state.chal_active_now = false;
            state.current = HuntSummary {
                quest_id: probe.quest_id,
                weapon_id: read_live_weapon(),
                started_ms: now_ms,
                quest_secs: probe.quest_elapsed_secs,
                outcome: Outcome::InProgress,
                ..HuntSummary::EMPTY
            };
            state.current_frozen = false;
            state.freeze_frame = 0;
            state.current_archived = false;
            state.on_map = true;
            state.last_quest_data = probe.quest_data;
            state.last_quest_id = probe.quest_id;
            reset_targets(state);
        } else if has_quest_data {
            if !state.current_archived && (state.on_map || is_ending || state.current.total_hits > 0) {
                if state.current.quest_id == 0 && probe.quest_id != 0 {
                    state.current.quest_id = probe.quest_id;
                }
                if !state.current_frozen {
                    if let Some(secs) = probe.quest_elapsed_secs {
                        state.current.quest_secs = Some(secs.saturating_sub(state.quest_clock_base));
                    }
                }
                if is_ending {
                    freeze_current(state, outcome_from_status(probe.status), now_ms);
                }
                state.on_map = true;
                state.last_quest_data = probe.quest_data;
                if probe.quest_id != 0 {
                    state.last_quest_id = probe.quest_id;
                }
            } else {
                state.on_map = false;
            }
        } else {
            if state.on_map && !state.current_frozen {
                if let Some(secs) = probe.quest_elapsed_secs {
                    state.current.quest_secs = Some(secs.saturating_sub(state.quest_clock_base));
                }
                let outcome = if matches!(probe.status, 3..=7) {
                    outcome_from_status(probe.status)
                } else {
                    Outcome::Ended
                };
                freeze_current(state, outcome, now_ms);
            }
            state.on_map = false;
            if at_hub {
                if !state.current_archived {
                    archive_current(state, Outcome::Ended, now_ms);
                }
                state.last_quest_data = 0;
                state.last_quest_id = 0;
                state.quest_clock_base = 0;
                state.last_remain_ticks = None;
                state.tick_rem_ms = 0;
                state.last_tick_now_ms = None;
                state.chal_active_now = false;
            }
        }
    }

    // 采样挑战者状态与时长覆盖(暂停/换区/回家玉自动停表)
    let chal = probe_challenger(main_base);
    state.chal_active_now = chal.valid && chal.active;
    let can_tick_chal =
        !state.current_archived && !state.current_frozen && (!state.ever_saw_depart || (state.on_map && is_active));
    if can_tick_chal && chal.valid {
        if chal.level != CHAL_NONE {
            state.current.chal_level = chal.level;
        }
        let dt_ms = if let Some(ref probe) = probe_opt {
            if probe.use_quest_clock {
                let dt = match state.last_remain_ticks {
                    Some(prev) if prev > probe.remain_ticks && probe.fps > 0 => {
                        let delta_ticks = (prev - probe.remain_ticks) as u64;
                        let fps = probe.fps as u64;
                        let num = delta_ticks * 1000 + state.tick_rem_ms as u64;
                        state.tick_rem_ms = (num % fps) as u32;
                        (num / fps).min(u32::MAX as u64) as u32
                    }
                    _ => 0,
                };
                state.last_remain_ticks = Some(probe.remain_ticks);
                state.last_tick_now_ms = Some(now_ms);
                dt
            } else if is_playing_phase {
                let dt = match state.last_tick_now_ms {
                    Some(prev_ms) => {
                        let raw = now_ms.wrapping_sub(prev_ms);
                        if raw < 10_000 { raw } else { 0 }
                    }
                    None => 0,
                };
                state.last_tick_now_ms = Some(now_ms);
                dt
            } else {
                state.last_tick_now_ms = Some(now_ms);
                0
            }
        } else {
            let dt = match state.last_tick_now_ms {
                Some(prev_ms) => {
                    let raw = now_ms.wrapping_sub(prev_ms);
                    if raw < 10_000 { raw } else { 0 }
                }
                None => 0,
            };
            state.last_tick_now_ms = Some(now_ms);
            dt
        };
        if dt_ms > 0 {
            state.current.active_ms = state.current.active_ms.saturating_add(dt_ms);
            if chal.active {
                state.current.chal_active_ms = state.current.chal_active_ms.saturating_add(dt_ms);
            }
        }
    } else {
        if let Some(ref probe) = probe_opt {
            if probe.use_quest_clock {
                state.last_remain_ticks = Some(probe.remain_ticks);
            }
        }
        state.last_tick_now_ms = Some(now_ms);
    }

    // 消费本帧及此前入队的节弹/利刃/磨刀事件
    drain_procs(state, now_ms);
}

/// 在 `popup::frame` 出队每条命中时调用(绘制线程), 更新本局打点与物理/属性/异常统计。
pub fn record_hit(hit: &Hit, settings: &Settings, now_ms: u32) {
    if hit.damage == 0 || hit.flags & FLAG_PINNED != 0 {
        return;
    }
    if !settings.stats_others && hit.flags & (FLAG_LOCAL | FLAG_NO_ROSTER) == 0 {
        return;
    }
    let state = unsafe { &mut *STATE.get() };
    // 走完归档后不再记录; 但若当前已确认挂载在未结算的任务地图上却仍处于归档态(例如特殊任务相态),
    // 真实命中会自动解除归档开新局, 避免静默丢数据。
    if state.current_archived {
        if state.quest_loaded && !state.current_frozen {
            state.quest_clock_base = 0;
            state.current = HuntSummary {
                quest_id: state.probe_quest_id,
                weapon_id: read_live_weapon(),
                started_ms: now_ms,
                quest_secs: state.probe_quest_secs,
                outcome: Outcome::InProgress,
                ..HuntSummary::EMPTY
            };
            state.current_archived = false;
            state.on_map = true;
            state.last_quest_data = state.probe_quest_data;
            state.last_quest_id = state.probe_quest_id;
            reset_targets(state);
        } else {
            return;
        }
    }
    // 怪物死亡/结算后只接纳冻结那一帧之前已入队的命中(保住最后一击)。
    if state.current_frozen && hit.frame.wrapping_sub(state.freeze_frame) < 0x8000_0000 {
        return;
    }
    let dmg = effective_damage(state, hit);
    if dmg == 0 {
        return;
    }
    let cur = &mut state.current;
    if cur.total_hits == 0 {
        if cur.started_ms == 0 {
            cur.started_ms = now_ms;
        }
        if cur.weapon_id.is_none() {
            cur.weapon_id = read_live_weapon();
        }
    } else if cur.weapon_id.is_none() {
        cur.weapon_id = read_live_weapon();
    }

    cur.total_hits = cur.total_hits.saturating_add(1);
    cur.total_dmg = cur.total_dmg.saturating_add(dmg);
    if hit.flags & FLAG_ENRAGED != 0 {
        cur.enraged_hits = cur.enraged_hits.saturating_add(1);
        cur.enraged_dmg = cur.enraged_dmg.saturating_add(dmg);
    }
    if state.chal_active_now && hit.flags & (FLAG_LOCAL | FLAG_NO_ROSTER) != 0 {
        cur.chal_hits = cur.chal_hits.saturating_add(1);
        cur.chal_dmg = cur.chal_dmg.saturating_add(dmg);
    }

    let is_poison = hit.flags & FLAG_POISON != 0;
    let is_blast = hit.flags & FLAG_BLAST != 0;
    let spot_em_type = if is_poison { 0 } else { hit.em_type };
    let spot_part = if is_poison { SPOT_NO_PART } else { hit.part };
    let (phys, elem, spot_has_zone, spot_zone, is_crit) = if is_poison {
        cur.status_dmg = cur.status_dmg.saturating_add(dmg);
        cur.poison_dmg = cur.poison_dmg.saturating_add(dmg);
        cur.poison_hits = cur.poison_hits.saturating_add(1);
        cur.no_zone_hits = cur.no_zone_hits.saturating_add(1);
        cur.no_zone_dmg = cur.no_zone_dmg.saturating_add(dmg);
        (0u32, 0u32, false, SPOT_POISON, false)
    } else if is_blast {
        cur.status_dmg = cur.status_dmg.saturating_add(dmg);
        cur.blast_dmg = cur.blast_dmg.saturating_add(dmg);
        cur.blast_hits = cur.blast_hits.saturating_add(1);
        cur.no_zone_hits = cur.no_zone_hits.saturating_add(1);
        cur.no_zone_dmg = cur.no_zone_dmg.saturating_add(dmg);
        (0u32, 0u32, false, SPOT_BLAST, false)
    } else {
        cur.attack_hits = cur.attack_hits.saturating_add(1);
        let is_crit = hit.affinity == AFFINITY_CRITICAL;
        if is_crit {
            cur.crit_hits = cur.crit_hits.saturating_add(1);
        } else if hit.affinity == AFFINITY_FEEBLE {
            cur.feeble_hits = cur.feeble_hits.saturating_add(1);
        }
        let dmg_u16 = dmg.min(0xFFFF) as u16;
        let (phys_u16, elem_u16) = match popup::split_damage(dmg_u16, hit.phys_raw, hit.elem_raw) {
            Some((p, e)) => (p, e),
            None => (dmg_u16, 0),
        };
        let (phys, elem) = (phys_u16 as u32, elem_u16 as u32);
        cur.phys_dmg = cur.phys_dmg.saturating_add(phys);
        cur.elem_dmg = cur.elem_dmg.saturating_add(elem);
        if elem > 0 {
            let elem_idx = match hit.elem_kind {
                ELEM_FIRE => Some(0),
                ELEM_WATER => Some(1),
                ELEM_THUNDER => Some(2),
                ELEM_ICE => Some(3),
                ELEM_DRAGON => Some(4),
                _ => None,
            };
            if let Some(idx) = elem_idx {
                if let Some(slot) = cur.elem_by_kind.get_mut(idx) {
                    *slot = slot.saturating_add(elem);
                }
            }
        }
        if hit.flags & FLAG_HITZONE != 0 {
            if hit.zone >= WEAK_HITZONE {
                cur.weak_hits = cur.weak_hits.saturating_add(1);
                cur.weak_dmg = cur.weak_dmg.saturating_add(dmg);
            } else {
                cur.non_weak_hits = cur.non_weak_hits.saturating_add(1);
                cur.non_weak_dmg = cur.non_weak_dmg.saturating_add(dmg);
            }
            (phys, elem, true, hit.zone, is_crit)
        } else {
            cur.no_zone_hits = cur.no_zone_hits.saturating_add(1);
            cur.no_zone_dmg = cur.no_zone_dmg.saturating_add(dmg);
            (phys, elem, false, SPOT_FIXED, is_crit)
        }
    };

    let mut found = None;
    for idx in 0..cur.spot_len.min(MAX_SPOTS) {
        let slot = &cur.spots[idx];
        if slot.em_type == spot_em_type
            && slot.part == spot_part
            && slot.has_zone == spot_has_zone
            && slot.zone == spot_zone
        {
            found = Some(idx);
            break;
        }
    }
    let slot_idx = match found {
        Some(idx) => Some(idx),
        None if cur.spot_len < MAX_SPOTS => {
            let idx = cur.spot_len;
            cur.spots[idx] = SpotBucket {
                em_type: spot_em_type,
                part: spot_part,
                has_zone: spot_has_zone,
                zone: spot_zone,
                hits: 0,
                crit_hits: 0,
                dmg: 0,
                phys_dmg: 0,
                elem_dmg: 0,
            };
            cur.spot_len = idx + 1;
            Some(idx)
        }
        None => None,
    };
    if let Some(idx) = slot_idx {
        if let Some(slot) = cur.spots.get_mut(idx) {
            slot.hits = slot.hits.saturating_add(1);
            if is_crit {
                slot.crit_hits = slot.crit_hits.saturating_add(1);
            }
            slot.dmg = slot.dmg.saturating_add(dmg);
            slot.phys_dmg = slot.phys_dmg.saturating_add(phys);
            slot.elem_dmg = slot.elem_dmg.saturating_add(elem);
        }
    } else {
        cur.overflow_hits = cur.overflow_hits.saturating_add(1);
        cur.overflow_dmg = cur.overflow_dmg.saturating_add(dmg);
    }
}

// ---------------------------------------------------------------- 复盘日志输出

/// 按怪物形态与原生部位号格式化部位名; 小型怪返回 `小型怪` / `Small Monster`,
/// 未知大型形态/越界部位退回 `部位 N` / `Part N`, 无部位(`SPOT_NO_PART`)为 `-`。
#[derive(Clone, Copy)]
pub struct PartNameFmt {
    pub em_type: u16,
    pub part: u8,
    pub chinese: bool,
}

impl core::fmt::Display for PartNameFmt {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if self.part == SPOT_NO_PART {
            return f.write_str("-");
        }
        match body_parts::part_name(self.em_type, self.part, self.chinese) {
            Some(name) => f.write_str(name),
            None if self.chinese => write!(f, "部位 {}", self.part),
            None => write!(f, "Part {}", self.part),
        }
    }
}

pub struct Pct(pub u32);

impl core::fmt::Display for Pct {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}.{}%", self.0 / 10, self.0 % 10)
    }
}

struct ElemDetailFmt([u32; 5]);

impl core::fmt::Display for ElemDetailFmt {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        const NAMES: [&str; 5] = ["fire", "water", "thunder", "ice", "dragon"];
        let mut first = true;
        for (name, &val) in NAMES.iter().zip(&self.0) {
            if val > 0 {
                if !first {
                    f.write_str(",")?;
                }
                first = false;
                write!(f, "{}:{}", name, val)?;
            }
        }
        if first {
            f.write_str("-")?;
        }
        Ok(())
    }
}

/// 向 Forge 日志输出结构化复盘摘要(每行严格远小于 Forge 512 字节单行缓冲)。
pub fn log_summary(s: &HuntSummary, now_ms: u32) {
    let phys_pm = permille_u32(s.phys_dmg, s.total_dmg);
    let elem_pm = permille_u32(s.elem_dmg, s.total_dmg);
    let status_pm = permille_u32(s.status_dmg, s.total_dmg);
    let crit_pm = permille_u32(s.crit_hits, s.attack_hits);
    let feeble_pm = permille_u32(s.feeble_hits, s.attack_hits);
    let weapon = s.weapon_id.map_or("-", weapon_code);
    info!(
        "[dmgtext] hunt_stats summary outcome={} quest={} weapon={} dur={}s hits={} atk={} dmg={} phys={}({}) elem={}({}) status={}({}) crit={}/{}({}) feeble={}({})",
        s.outcome.log_tag(),
        s.quest_id,
        weapon,
        s.duration_secs(now_ms),
        s.total_hits,
        s.attack_hits,
        s.total_dmg,
        s.phys_dmg,
        Pct(phys_pm),
        s.elem_dmg,
        Pct(elem_pm),
        s.status_dmg,
        Pct(status_pm),
        s.crit_hits,
        s.attack_hits,
        Pct(crit_pm),
        s.feeble_hits,
        Pct(feeble_pm),
    );
    let weak_hit_pm = permille_u32(s.weak_hits, s.total_hits);
    let weak_dmg_pm = permille_u32(s.weak_dmg, s.total_dmg);
    let non_hit_pm = permille_u32(s.non_weak_hits, s.total_hits);
    let non_dmg_pm = permille_u32(s.non_weak_dmg, s.total_dmg);
    let fix_hit_pm = permille_u32(s.no_zone_hits, s.total_hits);
    let fix_dmg_pm = permille_u32(s.no_zone_dmg, s.total_dmg);
    let enr_hit_pm = permille_u32(s.enraged_hits, s.total_hits);
    let enr_dmg_pm = permille_u32(s.enraged_dmg, s.total_dmg);
    info!(
        "[dmgtext] hunt_stats hitzone weak={}({},dmg={},{}) non_weak={}({},dmg={},{}) fixed={}({},dmg={},{}) enraged={}({},dmg={},{}) elem_detail={} poison={}/{} blast={}/{}",
        s.weak_hits,
        Pct(weak_hit_pm),
        s.weak_dmg,
        Pct(weak_dmg_pm),
        s.non_weak_hits,
        Pct(non_hit_pm),
        s.non_weak_dmg,
        Pct(non_dmg_pm),
        s.no_zone_hits,
        Pct(fix_hit_pm),
        s.no_zone_dmg,
        Pct(fix_dmg_pm),
        s.enraged_hits,
        Pct(enr_hit_pm),
        s.enraged_dmg,
        Pct(enr_dmg_pm),
        ElemDetailFmt(s.elem_by_kind),
        s.poison_hits,
        s.poison_dmg,
        s.blast_hits,
        s.blast_dmg,
    );
    let (order, len) = s.sorted_spot_indices();
    for (rank, &idx) in order.get(..len).unwrap_or(&[]).iter().enumerate() {
        let spot = s.spots[idx];
        let hit_pm = permille_u32(spot.hits, s.total_hits);
        let dmg_pm = permille_u32(spot.dmg, s.total_dmg);
        let spot_crit_pm = permille_u32(spot.crit_hits, spot.hits);
        if spot.has_zone {
            let tag = if spot.zone >= WEAK_HITZONE { "(weak)" } else { "" };
            info!(
                "[dmgtext] hunt_stats spot #{} part={} hz={}{} hits={}({}) dmg={}({}) phys={} elem={} crit={}({})",
                rank + 1,
                PartNameFmt { em_type: spot.em_type, part: spot.part, chinese: false },
                spot.zone,
                tag,
                spot.hits,
                Pct(hit_pm),
                spot.dmg,
                Pct(dmg_pm),
                spot.phys_dmg,
                spot.elem_dmg,
                spot.crit_hits,
                Pct(spot_crit_pm),
            );
        } else {
            let kind = match spot.zone {
                SPOT_POISON => "poison",
                SPOT_BLAST => "blast",
                _ => "fixed",
            };
            info!(
                "[dmgtext] hunt_stats spot #{} part={} kind={} hits={}({}) dmg={}({})",
                rank + 1,
                PartNameFmt { em_type: spot.em_type, part: spot.part, chinese: false },
                kind,
                spot.hits,
                Pct(hit_pm),
                spot.dmg,
                Pct(dmg_pm),
            );
        }
    }
    if s.overflow_hits > 0 {
        info!(
            "[dmgtext] hunt_stats spot_other hits={}({}) dmg={}({})",
            s.overflow_hits,
            Pct(permille_u32(s.overflow_hits, s.total_hits)),
            s.overflow_dmg,
            Pct(permille_u32(s.overflow_dmg, s.total_dmg)),
        );
    }
    if s.has_challenger_stats() || s.has_proc_save_stats() {
        let mut line = Buf::EMPTY;
        let _ = line.write_str("[dmgtext] hunt_stats skills");
        if s.has_challenger_stats() {
            let tag = match s.chal_level {
                CHAL_LV1 => "lv1",
                CHAL_LV2 => "lv2",
                CHAL_PROWLER => "cat",
                _ => "est",
            };
            let time_pm = permille_u32(s.chal_active_ms, s.active_ms);
            let hit_pm = permille_u32(s.chal_hits, s.total_hits);
            let dmg_pm = permille_u32(s.chal_dmg, s.total_dmg);
            let _ = write!(
                line,
                " chal={}(time={}s/{}s,{},hits={},{},dmg={},{})",
                tag,
                s.chal_active_ms / 1000,
                s.active_ms / 1000,
                Pct(time_pm),
                s.chal_hits,
                Pct(hit_pm),
                s.chal_dmg,
                Pct(dmg_pm),
            );
        }
        if s.ammo_checks > 0 {
            let pm = permille_u32(s.ammo_procs, s.ammo_checks);
            let _ = write!(line, " ammo={}/{}({},saved={})", s.ammo_procs, s.ammo_checks, Pct(pm), s.ammo_saved);
        }
        if s.rs_skill_checks > 0 || s.rs_skill_half_hits > 0 {
            let pm = permille_u32(s.rs_skill_procs, s.rs_skill_checks);
            let _ = write!(
                line,
                " rs_skill={}/{}({},half={},saved={})",
                s.rs_skill_procs,
                s.rs_skill_checks,
                Pct(pm),
                s.rs_skill_half_hits,
                s.rs_skill_saved,
            );
        }
        if s.rs_db_checks > 0 {
            let pm = permille_u32(s.rs_db_procs, s.rs_db_checks);
            let _ = write!(line, " rs_db={}/{}({},saved={})", s.rs_db_procs, s.rs_db_checks, Pct(pm), s.rs_db_saved);
        }
        if s.heavy_polish_procs > 0 {
            let _ = write!(line, " heavy_polish={}(saved={})", s.heavy_polish_procs, s.heavy_polish_saved);
        }
        info!("{}", line.as_str());
    }
    let sharp_total = s.total_sharpen_count();
    if sharp_total > 0 {
        let mut line = Buf::EMPTY;
        let _ = write!(line, "[dmgtext] hunt_stats sharpen total={}(+{})", sharp_total, s.total_sharpen_pts());
        write_sharpen_log_group(&mut line, "skill", s, &SHARPEN_SKILL_SRCS);
        write_sharpen_log_group(&mut line, "style", s, &SHARPEN_STYLE_SRCS);
        write_sharpen_log_group(&mut line, "other", s, &SHARPEN_OTHER_SRCS);
        info!("{}", line.as_str());
    }
}

fn sharpen_log_tag(src: usize) -> &'static str {
    match src as u8 {
        SHARPEN_SKILL_BLADESCALE => "bladescale",
        SHARPEN_SKILL_CHAL_SHEATH => "chal_sheath",
        SHARPEN_SKILL_BLADESCALE_COMBO => "bladescale_seregios",
        SHARPEN_STYLE_VALOR_DB => "valor_db",
        SHARPEN_STYLE_ALCHEMY => "alchemy_whet",
        SHARPEN_WEAPON_SEREGIOS => "seregios",
        SHARPEN_ART_READINESS => "readiness",
        SHARPEN_ITEM_SNS_OIL => "sns_oil",
        SHARPEN_KINSECT => "kinsect",
        SHARPEN_ITEM_WHETSTONE => "whetstone",
        _ => "other",
    }
}

fn write_sharpen_log_group(buf: &mut Buf, group: &str, s: &HuntSummary, srcs: &[usize]) {
    if s.sharpen_group_count(srcs) == 0 {
        return;
    }
    let _ = write!(buf, " {}=", group);
    let mut first = true;
    for &idx in srcs {
        let count = s.sharpen_counts[idx];
        if count == 0 {
            continue;
        }
        if !first {
            let _ = buf.write_str(",");
        }
        first = false;
        let _ = write!(buf, "{}:{}(+{})", sharpen_log_tag(idx), count, s.sharpen_pts[idx]);
    }
}

// ---------------------------------------------------------------- 游戏内实时悬浮窗

/// 面板最多行数: 标题(1) + 物/属行(1) + 打点总览(1) + 打点明细(HUD_TOP_SPOTS) + 其余汇总(1) + 挑战者/节弹利刃/磨刀(3)。
const MAX_HUD_LINES: usize = 7 + HUD_TOP_SPOTS;

#[derive(Clone, Copy)]
struct Buf {
    bytes: [u8; 512],
    len: usize,
}

impl Buf {
    const EMPTY: Self = Self { bytes: [0; 512], len: 0 };

    fn as_str(&self) -> &str {
        core::str::from_utf8(self.bytes.get(..self.len).unwrap_or(&[])).unwrap_or("")
    }
}

impl Write for Buf {
    fn write_str(&mut self, text: &str) -> core::fmt::Result {
        for ch in text.chars() {
            let mut utf8 = [0u8; 4];
            let encoded = ch.encode_utf8(&mut utf8).as_bytes();
            let Some(room) = self.bytes.get_mut(self.len..self.len + encoded.len()) else { break };
            room.copy_from_slice(encoded);
            self.len += encoded.len();
        }
        Ok(())
    }
}

#[derive(Clone, Copy)]
struct Row {
    buf: Buf,
    color: u32,
    /// 本行之后是否附带一条比例进度条(0 无 / 1 物理属性条 / 2 打点弱点条)。
    bar_kind: u8,
}

impl Row {
    const EMPTY: Self = Self { buf: Buf::EMPTY, color: 0, bar_kind: 0 };

    const fn with_color(color: u32, bar_kind: u8) -> Self {
        Self { buf: Buf::EMPTY, color, bar_kind }
    }
}

fn hub_preview_active(state: &mut State, now_ms: u32) -> bool {
    let Some(until) = state.preview_until_ms else {
        return false;
    };
    if now_ms.wrapping_sub(until) < 0x8000_0000 {
        state.preview_until_ms = None;
        false
    } else {
        true
    }
}

/// 每帧绘制任务内实时统计悬浮窗; 未开启时零绘制、零字宽测量。
pub fn frame(settings: &Settings, now_ms: u32, frame: u32, display: (f32, f32)) {
    if !settings.stats_hud || frame < WARMUP_FRAMES || !(display.0 >= 1.0 && display.1 >= 1.0) {
        return;
    }
    let state = unsafe { &mut *STATE.get() };
    let (summary, is_preview) = if !state.ever_saw_depart || state.on_map {
        (state.current, false)
    } else if hub_preview_active(state, now_ms) {
        (state.current, true)
    } else {
        return;
    };

    let list = unsafe { igGetBackgroundDrawList_Nil() };
    let name_font = popup::name_font_ptr();
    let fallback = unsafe { igGetFont() };
    let font = if name_font.is_null() { fallback } else { name_font };
    if list.is_null() || font.is_null() {
        return;
    }

    let has_cjk = !name_font.is_null();
    let chinese = has_cjk && lang::chinese(settings.language);
    let ui = (display.1 / 1080.0).clamp(0.5, 3.0);
    // 整个悬浮窗固定使用唯一整数字号, 避免 ImGui 重复烘焙图集。
    let px = style::whole(BASE_PX * ui * settings.stats_size as f32 / 100.0).clamp(10.0, 48.0);

    let mut rows = [Row::EMPTY; MAX_HUD_LINES];
    let mut count = 0usize;

    // 1. 标题行
    let mut header = Row::with_color(style::rgba(154, 214, 255, 1.0), 0);
    write_hud_header(&mut header.buf, &summary, is_preview, chinese);
    rows[count] = header;
    count += 1;

    if summary.total_hits == 0 {
        let mut hint = Row::with_color(style::rgba(200, 208, 220, 0.92), 0);
        let _ = hint.buf.write_str(if chinese {
            "命中怪物后实时统计打点与物/属伤害占比"
        } else {
            "Hit a monster to track hitspots & phys/elem ratio"
        });
        rows[count] = hint;
        count += 1;
    } else {
        // 2. 物理 / 属性 / 异常伤害占比 + 比例条
        let mut dmg_row = Row::with_color(style::rgba(244, 246, 250, 1.0), 1);
        write_hud_damage_split(&mut dmg_row.buf, &summary, chinese);
        rows[count] = dmg_row;
        count += 1;

        // 3. 弱点 / 非弱点 / 固定异常打点汇总 + 比例条
        let mut hz_row = Row::with_color(style::rgba(244, 246, 250, 1.0), 2);
        write_hud_hitzone_summary(&mut hz_row.buf, &summary, chinese);
        rows[count] = hz_row;
        count += 1;

        // 4. 打点明细 Top N
        let (order, len) = summary.sorted_spot_indices();
        let show = len.min(HUD_TOP_SPOTS);
        for &idx in order.get(..show).unwrap_or(&[]) {
            if count >= MAX_HUD_LINES {
                break;
            }
            let spot = summary.spots[idx];
            let color = if spot.is_weak() {
                style::rgba(255, 204, 92, 1.0)
            } else if spot.has_zone {
                style::rgba(210, 218, 232, 0.95)
            } else {
                style::rgba(196, 174, 240, 0.95)
            };
            let mut row = Row::with_color(color, 0);
            write_hud_spot_line(&mut row.buf, &spot, &summary, chinese);
            rows[count] = row;
            count += 1;
        }
        let mut extra_hits = summary.overflow_hits;
        let mut extra_dmg = summary.overflow_dmg;
        for &idx in order.get(show..len).unwrap_or(&[]) {
            extra_hits = extra_hits.saturating_add(summary.spots[idx].hits);
            extra_dmg = extra_dmg.saturating_add(summary.spots[idx].dmg);
        }
        if extra_hits > 0 && count < MAX_HUD_LINES {
            let mut other = Row::with_color(style::rgba(170, 180, 198, 0.90), 0);
            let hit_pm = permille_u32(extra_hits, summary.total_hits);
            let dmg_pm = permille_u32(extra_dmg, summary.total_dmg);
            let _ = if chinese {
                write!(other.buf, "其他打点  {}次({})  {}伤({})", extra_hits, Pct(hit_pm), extra_dmg, Pct(dmg_pm))
            } else {
                write!(other.buf, "Other spots  {} ({})  {} ({})", extra_hits, Pct(hit_pm), extra_dmg, Pct(dmg_pm))
            };
            rows[count] = other;
            count += 1;
        }
    }

    // 5. 挑战者覆盖 / 节弹·利刃省斩 / 磨刀回斩(仅在相关或触发时显示, 无死行)
    if !is_preview {
        if summary.has_challenger_stats() && count < MAX_HUD_LINES {
            let mut row = Row::with_color(style::rgba(255, 168, 102, 1.0), 0);
            write_hud_challenger_line(&mut row.buf, &summary, chinese);
            rows[count] = row;
            count += 1;
        }
        if summary.has_proc_save_stats() && count < MAX_HUD_LINES {
            let mut row = Row::with_color(style::rgba(134, 232, 206, 1.0), 0);
            write_hud_proc_save_line(&mut row.buf, &summary, chinese);
            rows[count] = row;
            count += 1;
        }
        if summary.total_sharpen_count() > 0 && count < MAX_HUD_LINES {
            let mut row = Row::with_color(style::rgba(176, 212, 255, 1.0), 0);
            write_hud_sharpen_line(&mut row.buf, &summary, chinese);
            rows[count] = row;
            count += 1;
        }
    }

    let pad_x = style::whole(10.0 * ui).max(4.0);
    let pad_y = style::whole(8.0 * ui).max(4.0);
    let line_h = style::whole(px * 1.28).max(px + 2.0);
    let gap_y = style::whole(4.0 * ui).max(2.0);
    let bar_h = style::whole(6.0 * ui).max(3.0);
    let bar_block = bar_h + gap_y;

    let mut max_w = 0.0f32;
    let mut bar_count = 0usize;
    for row in rows.get(..count).unwrap_or(&[]) {
        let w = measure(font, px, row.buf.as_str());
        if w > max_w {
            max_w = w;
        }
        if row.bar_kind != 0 {
            bar_count += 1;
        }
    }
    let min_w = style::whole(220.0 * ui);
    let content_w = max_w.max(min_w);
    let panel_w = style::whole(content_w + pad_x * 2.0);
    let extra_gaps = if count > 1 { gap_y } else { 0.0 };
    let panel_h = style::whole(count as f32 * line_h + bar_count as f32 * bar_block + pad_y * 2.0 + extra_gaps);

    let margin = style::whole(8.0 * ui).max(4.0);
    let max_x = (display.0 - margin - panel_w).max(margin);
    let max_y = (display.1 - margin - panel_h).max(margin);
    let panel_x = style::whole((display.0 * settings.stats_x as f32 / 100.0).clamp(margin, max_x));
    let panel_y = style::whole((display.1 * settings.stats_y as f32 / 100.0).clamp(margin, max_y));
    let rounding = style::whole(6.0 * ui).max(2.0);

    add_rect_filled(
        list,
        (panel_x, panel_y),
        (panel_x + panel_w, panel_y + panel_h),
        style::rgba(12, 16, 24, 0.80),
        rounding,
    );
    add_rect(
        list,
        (panel_x, panel_y),
        (panel_x + panel_w, panel_y + panel_h),
        style::rgba(140, 175, 220, 0.55),
        rounding,
        1.0,
    );

    let text_x = style::whole(panel_x + pad_x);
    let mut y = style::whole(panel_y + pad_y);
    for (idx, row) in rows.get(..count).unwrap_or(&[]).iter().enumerate() {
        if idx == 1 {
            y = style::whole(y + gap_y);
        }
        draw_text(list, font, px, (text_x, y), row.color, row.buf.as_str());
        y = style::whole(y + line_h);
        if row.bar_kind == 1 {
            draw_three_bar(
                list,
                (text_x, y),
                content_w,
                bar_h,
                (summary.phys_dmg, summary.elem_dmg, summary.status_dmg),
                (
                    style::rgba(242, 208, 107, 0.95),
                    style::rgba(82, 209, 255, 0.95),
                    style::rgba(192, 123, 255, 0.95),
                ),
            );
            y = style::whole(y + bar_block);
        } else if row.bar_kind == 2 {
            draw_three_bar(
                list,
                (text_x, y),
                content_w,
                bar_h,
                (summary.weak_hits, summary.non_weak_hits, summary.no_zone_hits),
                (
                    style::rgba(255, 138, 61, 0.95),
                    style::rgba(109, 137, 176, 0.95),
                    style::rgba(160, 168, 184, 0.90),
                ),
            );
            y = style::whole(y + bar_block);
        }
    }
}

fn write_hud_header(buf: &mut Buf, s: &HuntSummary, is_preview: bool, chinese: bool) {
    if chinese {
        let _ = buf.write_str(if is_preview { "任务统计(预览)" } else { "任务统计" });
    } else {
        let _ = buf.write_str(if is_preview { "Hunt Stats (Preview)" } else { "Hunt Stats" });
    }
    if s.total_hits > 0 {
        let crit_pm = permille_u32(s.crit_hits, s.attack_hits);
        let enr_dmg_pm = permille_u32(s.enraged_dmg, s.total_dmg);
        let _ = if chinese {
            write!(buf, " | {}击  总伤 {}  会心 {}  怒 {}", s.total_hits, s.total_dmg, Pct(crit_pm), Pct(enr_dmg_pm))
        } else {
            write!(
                buf,
                " | {} hits  Dmg {}  Crit {}  Enr {}",
                s.total_hits,
                s.total_dmg,
                Pct(crit_pm),
                Pct(enr_dmg_pm),
            )
        };
    }
}

fn write_hud_damage_split(buf: &mut Buf, s: &HuntSummary, chinese: bool) {
    let phys_pm = permille_u32(s.phys_dmg, s.total_dmg);
    let elem_pm = permille_u32(s.elem_dmg, s.total_dmg);
    let _ = if chinese {
        write!(buf, "物理 {}({})  属性 {}({})", s.phys_dmg, Pct(phys_pm), s.elem_dmg, Pct(elem_pm))
    } else {
        write!(buf, "Phys {}({})  Elem {}({})", s.phys_dmg, Pct(phys_pm), s.elem_dmg, Pct(elem_pm))
    };
    if s.status_dmg > 0 {
        let status_pm = permille_u32(s.status_dmg, s.total_dmg);
        let _ = if chinese {
            write!(buf, "  异常 {}({})", s.status_dmg, Pct(status_pm))
        } else {
            write!(buf, "  Status {}({})", s.status_dmg, Pct(status_pm))
        };
    }
}

fn write_hud_hitzone_summary(buf: &mut Buf, s: &HuntSummary, chinese: bool) {
    let weak_hit_pm = permille_u32(s.weak_hits, s.total_hits);
    let weak_dmg_pm = permille_u32(s.weak_dmg, s.total_dmg);
    let non_hit_pm = permille_u32(s.non_weak_hits, s.total_hits);
    let _ = if chinese {
        write!(
            buf,
            "打点 弱点 {}次({}/{}伤)  非弱 {}次({})",
            s.weak_hits,
            Pct(weak_hit_pm),
            Pct(weak_dmg_pm),
            s.non_weak_hits,
            Pct(non_hit_pm),
        )
    } else {
        write!(
            buf,
            "Spots Weak {} ({}/{} dmg)  Non-weak {} ({})",
            s.weak_hits,
            Pct(weak_hit_pm),
            Pct(weak_dmg_pm),
            s.non_weak_hits,
            Pct(non_hit_pm),
        )
    };
    if s.no_zone_hits > 0 {
        let _ = if chinese {
            write!(buf, "  固定/异 {}次", s.no_zone_hits)
        } else {
            write!(buf, "  Fixed/St {}", s.no_zone_hits)
        };
    }
}

fn write_hud_spot_line(buf: &mut Buf, spot: &SpotBucket, s: &HuntSummary, chinese: bool) {
    let hit_pm = permille_u32(spot.hits, s.total_hits);
    let dmg_pm = permille_u32(spot.dmg, s.total_dmg);
    if spot.has_zone {
        if chinese {
            let tag = if spot.zone >= WEAK_HITZONE { "[弱]" } else { "" };
            let _ = write!(
                buf,
                "{} 肉质{}{}  {}次({})  {}伤({})",
                PartNameFmt { em_type: spot.em_type, part: spot.part, chinese: true },
                spot.zone,
                tag,
                spot.hits,
                Pct(hit_pm),
                spot.dmg,
                Pct(dmg_pm),
            );
        } else {
            let tag = if spot.zone >= WEAK_HITZONE { "[W]" } else { "" };
            let _ = write!(
                buf,
                "{} HZ {}{}  {} ({})  {} ({})",
                PartNameFmt { em_type: spot.em_type, part: spot.part, chinese: false },
                spot.zone,
                tag,
                spot.hits,
                Pct(hit_pm),
                spot.dmg,
                Pct(dmg_pm),
            );
        }
    } else if chinese {
        let label = match spot.zone {
            SPOT_POISON => "毒伤",
            SPOT_BLAST => "爆破",
            _ => "固定/无肉质",
        };
        if spot.part != SPOT_NO_PART {
            let _ = write!(
                buf,
                "{} {}  {}次({})  {}伤({})",
                PartNameFmt { em_type: spot.em_type, part: spot.part, chinese: true },
                label,
                spot.hits,
                Pct(hit_pm),
                spot.dmg,
                Pct(dmg_pm),
            );
        } else {
            let _ = write!(buf, "{}  {}次({})  {}伤({})", label, spot.hits, Pct(hit_pm), spot.dmg, Pct(dmg_pm));
        }
    } else {
        let label = match spot.zone {
            SPOT_POISON => "Poison",
            SPOT_BLAST => "Blast",
            _ => "Fixed/NoHZ",
        };
        if spot.part != SPOT_NO_PART {
            let _ = write!(
                buf,
                "{} {}  {} ({})  {} ({})",
                PartNameFmt { em_type: spot.em_type, part: spot.part, chinese: false },
                label,
                spot.hits,
                Pct(hit_pm),
                spot.dmg,
                Pct(dmg_pm),
            );
        } else {
            let _ = write!(buf, "{}  {} ({})  {} ({})", label, spot.hits, Pct(hit_pm), spot.dmg, Pct(dmg_pm));
        }
    }
}

fn write_hud_challenger_line(buf: &mut Buf, s: &HuntSummary, chinese: bool) {
    let label = match (s.chal_level, chinese) {
        (CHAL_LV1, true) => "挑战者+1",
        (CHAL_LV2, true) => "挑战者+2",
        (CHAL_PROWLER, true) => "挑战者(猫)",
        (_, true) => "挑战者(未配)",
        (CHAL_LV1, false) => "Challenger +1",
        (CHAL_LV2, false) => "Challenger +2",
        (CHAL_PROWLER, false) => "Challenger (Cat)",
        (_, false) => "Challenger (Est.)",
    };
    let time_pm = permille_u32(s.chal_active_ms, s.active_ms);
    let _ = if chinese {
        write!(buf, "{}  时长 {}({}/{}s)", label, Pct(time_pm), s.chal_active_ms / 1000, s.active_ms / 1000)
    } else {
        write!(buf, "{}  Time {}({}/{}s)", label, Pct(time_pm), s.chal_active_ms / 1000, s.active_ms / 1000)
    };
    if s.total_hits > 0 {
        let hit_pm = permille_u32(s.chal_hits, s.total_hits);
        let dmg_pm = permille_u32(s.chal_dmg, s.total_dmg);
        let _ = if chinese {
            write!(buf, "  命中 {}  伤害 {}", Pct(hit_pm), Pct(dmg_pm))
        } else {
            write!(buf, "  Hits {}  Dmg {}", Pct(hit_pm), Pct(dmg_pm))
        };
    }
}

fn write_hud_proc_save_line(buf: &mut Buf, s: &HuntSummary, chinese: bool) {
    let mut first = true;
    let sep = |buf: &mut Buf, first: &mut bool| {
        if !*first {
            let _ = buf.write_str("  ");
        }
        *first = false;
    };
    if s.ammo_checks > 0 {
        sep(buf, &mut first);
        let pm = permille_u32(s.ammo_procs, s.ammo_checks);
        let _ = if chinese {
            write!(buf, "节弹 {}/{}({},省{})", s.ammo_procs, s.ammo_checks, Pct(pm), s.ammo_saved)
        } else {
            write!(buf, "AmmoSaver {}/{}({},saved {})", s.ammo_procs, s.ammo_checks, Pct(pm), s.ammo_saved)
        };
    }
    if s.rs_skill_checks > 0 || s.rs_skill_half_hits > 0 {
        sep(buf, &mut first);
        if s.rs_skill_checks > 0 && s.rs_skill_half_hits > 0 {
            let pm = permille_u32(s.rs_skill_procs, s.rs_skill_checks);
            let _ = if chinese {
                write!(
                    buf,
                    "利刃[技能] {}/{}({})+半耗{}(省{})",
                    s.rs_skill_procs,
                    s.rs_skill_checks,
                    Pct(pm),
                    s.rs_skill_half_hits,
                    s.rs_skill_saved,
                )
            } else {
                write!(
                    buf,
                    "RazorSharp[Skill] {}/{}({})+half {}(saved {})",
                    s.rs_skill_procs,
                    s.rs_skill_checks,
                    Pct(pm),
                    s.rs_skill_half_hits,
                    s.rs_skill_saved,
                )
            };
        } else if s.rs_skill_checks > 0 {
            let pm = permille_u32(s.rs_skill_procs, s.rs_skill_checks);
            let _ = if chinese {
                write!(buf, "利刃[技能] {}/{}({},省{})", s.rs_skill_procs, s.rs_skill_checks, Pct(pm), s.rs_skill_saved)
            } else {
                write!(
                    buf,
                    "RazorSharp[Skill] {}/{}({},saved {})",
                    s.rs_skill_procs,
                    s.rs_skill_checks,
                    Pct(pm),
                    s.rs_skill_saved,
                )
            };
        } else {
            let _ = if chinese {
                write!(buf, "利刃[技能] 半耗{}次(省{})", s.rs_skill_half_hits, s.rs_skill_saved)
            } else {
                write!(buf, "RazorSharp[Skill] half {}(saved {})", s.rs_skill_half_hits, s.rs_skill_saved)
            };
        }
    }
    if s.rs_db_checks > 0 {
        sep(buf, &mut first);
        let pm = permille_u32(s.rs_db_procs, s.rs_db_checks);
        let _ = if chinese {
            write!(buf, "双刀自带 {}/{}({},省{})", s.rs_db_procs, s.rs_db_checks, Pct(pm), s.rs_db_saved)
        } else {
            write!(buf, "DB Built-in {}/{}({},saved {})", s.rs_db_procs, s.rs_db_checks, Pct(pm), s.rs_db_saved)
        };
    }
    if s.heavy_polish_procs > 0 {
        sep(buf, &mut first);
        let _ = if chinese {
            write!(buf, "刚刃免耗 {}次(省{})", s.heavy_polish_procs, s.heavy_polish_saved)
        } else {
            write!(buf, "HeavyPolish {}(saved {})", s.heavy_polish_procs, s.heavy_polish_saved)
        };
    }
}

fn hud_sharpen_name(src: usize, chinese: bool) -> &'static str {
    match (src as u8, chinese) {
        (SHARPEN_SKILL_BLADESCALE, true) => "刃鳞",
        (SHARPEN_SKILL_CHAL_SHEATH, true) => "挑战收刀",
        (SHARPEN_SKILL_BLADESCALE_COMBO, true) => "刃鳞+千刃",
        (SHARPEN_STYLE_VALOR_DB, true) => "勇双GP",
        (SHARPEN_STYLE_ALCHEMY, true) => "炼金砥石",
        (SHARPEN_WEAPON_SEREGIOS, true) => "千刃武器",
        (SHARPEN_ART_READINESS, true) => "临战",
        (SHARPEN_ITEM_SNS_OIL, true) => "片手刃药",
        (SHARPEN_KINSECT, true) => "红虫",
        (SHARPEN_ITEM_WHETSTONE, true) => "砥石",
        (_, true) => "其他",
        (SHARPEN_SKILL_BLADESCALE, false) => "Bladescale",
        (SHARPEN_SKILL_CHAL_SHEATH, false) => "ChalSheath",
        (SHARPEN_SKILL_BLADESCALE_COMBO, false) => "Bladescale+Seregios",
        (SHARPEN_STYLE_VALOR_DB, false) => "ValorDB",
        (SHARPEN_STYLE_ALCHEMY, false) => "AlchemyWhet",
        (SHARPEN_WEAPON_SEREGIOS, false) => "Seregios",
        (SHARPEN_ART_READINESS, false) => "Readiness",
        (SHARPEN_ITEM_SNS_OIL, false) => "SnSOil",
        (SHARPEN_KINSECT, false) => "Kinsect",
        (SHARPEN_ITEM_WHETSTONE, false) => "Whetstone",
        (_, false) => "Other",
    }
}

fn write_hud_sharpen_group(buf: &mut Buf, title: &str, s: &HuntSummary, srcs: &[usize], chinese: bool) {
    if s.sharpen_group_count(srcs) == 0 {
        return;
    }
    let _ = write!(buf, "  {}:", title);
    let mut first = true;
    for &idx in srcs {
        let count = s.sharpen_counts[idx];
        if count == 0 {
            continue;
        }
        if !first {
            let _ = buf.write_str("/");
        }
        first = false;
        let _ = write!(
            buf,
            "{}{}{}(+{})",
            hud_sharpen_name(idx, chinese),
            if chinese { "" } else { " " },
            count,
            s.sharpen_pts[idx],
        );
    }
}

fn write_hud_sharpen_line(buf: &mut Buf, s: &HuntSummary, chinese: bool) {
    let _ = buf.write_str(if chinese { "磨刀" } else { "Sharpen" });
    write_hud_sharpen_group(buf, if chinese { "技能" } else { "Skill" }, s, &SHARPEN_SKILL_SRCS, chinese);
    write_hud_sharpen_group(buf, if chinese { "风格" } else { "Style" }, s, &SHARPEN_STYLE_SRCS, chinese);
    write_hud_sharpen_group(buf, if chinese { "武/技/具" } else { "Other" }, s, &SHARPEN_OTHER_SRCS, chinese);
}

fn draw_three_bar(
    list: *mut ImDrawList,
    pos: (f32, f32),
    width: f32,
    height: f32,
    values: (u32, u32, u32),
    colors: (u32, u32, u32),
) {
    let total = (values.0 as u64) + (values.1 as u64) + (values.2 as u64);
    let (x, y) = pos;
    add_rect_filled(list, (x, y), (x + width, y + height), style::rgba(36, 42, 54, 0.90), 2.0);
    if total == 0 || width <= 1.0 {
        return;
    }
    let w0 = style::whole(width * (values.0 as f32 / total as f32));
    let w1 = style::whole(width * (values.1 as f32 / total as f32));
    let mut cursor = x;
    if values.0 > 0 && w0 > 0.0 {
        let end = (cursor + w0).min(x + width);
        add_rect_filled(list, (cursor, y), (end, y + height), colors.0, 1.0);
        cursor = end;
    }
    if values.1 > 0 && w1 > 0.0 && cursor < x + width {
        let end = (cursor + w1).min(x + width);
        add_rect_filled(list, (cursor, y), (end, y + height), colors.1, 1.0);
        cursor = end;
    }
    if values.2 > 0 && cursor < x + width {
        add_rect_filled(list, (cursor, y), (x + width, y + height), colors.2, 1.0);
    }
}

fn measure(font: *mut ImFont, px: f32, text: &str) -> f32 {
    let range = text.as_bytes().as_ptr_range();
    let size = unsafe {
        ImFont_CalcTextSizeA(font, px, f32::MAX, 0.0, range.start.cast(), range.end.cast(), null_mut())
    };
    if size.x.is_finite() { size.x } else { 0.0 }
}

fn add_rect_filled(list: *mut ImDrawList, p0: (f32, f32), p1: (f32, f32), color: u32, rounding: f32) {
    unsafe {
        ImDrawList_AddRectFilled(
            list,
            ImVec2 { x: p0.0, y: p0.1 },
            ImVec2 { x: p1.0, y: p1.1 },
            color,
            rounding,
            ImDrawFlags(0),
        );
    }
}

fn add_rect(list: *mut ImDrawList, p0: (f32, f32), p1: (f32, f32), color: u32, rounding: f32, thickness: f32) {
    unsafe {
        ImDrawList_AddRect(
            list,
            ImVec2 { x: p0.0, y: p0.1 },
            ImVec2 { x: p1.0, y: p1.1 },
            color,
            rounding,
            thickness,
            ImDrawFlags(0),
        );
    }
}

fn draw_text(list: *mut ImDrawList, font: *mut ImFont, px: f32, at: (f32, f32), color: u32, text: &str) {
    let range = text.as_bytes().as_ptr_range();
    unsafe {
        ImDrawList_AddText_FontPtr(
            list,
            font,
            px,
            ImVec2 { x: at.0, y: at.1 },
            color,
            range.start.cast(),
            range.end.cast(),
            0.0,
            core::ptr::null(),
        );
    }
}
