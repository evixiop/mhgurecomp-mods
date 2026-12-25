//! Monster Size — MHGU 1.4.0 Forge 插件: 大型怪物体型实时显示、按种金冠预设、超范围与固定体型任务弹窗提醒。
//!
//! 1. 每 [`SCAN_INTERVAL`] 帧(菜单改动后立即)扫描怪物 manager 的 10 个槽位，识别大型怪物
//!    (`actor+0xB5F7 == 0`) 及其物种 (`actor+0xB5F0` 低 16 位 `em_type`)，按稳定序号或全局预设写入
//!    `param+0x1B0`（随机体型倍率 `f32`，游戏每帧 `main+0xA5E74` 同步模型缩放，讨伐/捕获时
//!    `main+0x3A617C` 直接读取该值记录公会名片长度与大小冠）。物种基础倍率 `param+0x1AC` 不动。
//! 2. 同步只读轮询 `sQuest+0xD68` 与内存 `QuestData`（见 [`quest`]，不挂钩 `accept_quest`，
//!    与 `quest-start-area` 零冲突），在接取固定体型任务或设置超出合法范围时，通过参考
//!    `quest-start-area` 的屏幕顶部浮层横幅（见 [`toast`]）与菜单内彩色告警即时提醒。
//!
//! 地址与指令字证据见 `../README.md` 与 `../docs/MONSTER_SIZE_AUDIT.md`。
#![no_std]

extern crate alloc;

#[path = "../../../../common/forge/autosave.rs"]
mod autosave;
#[path = "../../../../common/forge/config.rs"]
mod config;
#[path = "../../../../common/forge/mem.rs"]
mod mem;
#[path = "../../../../common/forge/menu_font.rs"]
mod font;
#[path = "../../../../common/forge/plugin_init.rs"]
mod plugin_init;
#[path = "../../../../common/forge/slider.rs"]
mod slider;
mod quest;
mod species;
mod text;
mod toast;

use alloc::ffi::CString;
use alloc::format;
use core::ffi::{CStr, c_void};
use core::ptr::{addr_of_mut, read_volatile};
use core::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering::Relaxed};

use forge::imgui;
use forge::log::prelude::*;
use forge::sys::imgui::{
    ImGuiComboFlags, ImGuiSelectableFlags, ImVec2, ImVec4, igGetIO_Nil, igSetItemDefaultFocus,
};
use forge::sys::init::PluginInitParams;

use crate::quest::QuestSizeInfo;
use crate::toast::{AlertKind, AlertPayload, ToastState};

/// `main+0x1851FE0`: 怪物 manager 指针。
const MANAGER_ROOT: u32 = 0x1851FE0;
const SLOTS: u32 = 0x1C;
const SLOT_COUNT: usize = 10;
/// `actor+0xB5F0`: 完整 `em_type` (`(variant << 8) | species`)，位于 `CLASS_FLAG + 1` 映射检查范围内。
const EM_TYPE: u32 = 0xB5F0;
/// `actor+0xB5F7`: actor 分类字节，0 = 大型怪物。
const CLASS_FLAG: u32 = 0xB5F7;
const PARAM_POINTER: u32 = 0x1428;
/// `param+0x1B0`: 随机体型倍率 (`f32`)。
const SCALE: u32 = 0x1B0;

/// 可单独设置的大型怪物序号数。
const TARGETS: usize = 4;
/// 菜单实时展示的场内大型怪物上限（MHGU 单任务最多 5 个 Boss 槽）。
const LIVE_CAP: usize = 5;
const PERCENT_MIN: i32 = 10;
const PERCENT_MAX: i32 = 300;
const SCAN_INTERVAL: u32 = 10;
/// 配信/活动任务接取后异步加载 `QuestData` 的最大重试帧数。
const PENDING_RETRY_FRAMES: u32 = 90;
/// 未接任务且未进场时用于自定义 % 越界检查的常规合法上下限（全 79 冠种常规随机表并集 88%–130%）；
/// 接任务或进场后改按对应物种全任务合法范围 `SpeciesInfo::legal_min..=legal_max`（含 15 日版联动，共 12 冠种扩展）判定。
const COMMON_LEGAL_MIN: u8 = 88;
const COMMON_LEGAL_MAX: u8 = 130;

/// 安装前核对的指令字(与原金手指的守卫相同)。
pub const EVIDENCE: [(u32, u32); 4] = [
    (0x5CEC8, 0xE590001C), // ldr r0, [r0, #0x1C]      manager 槽位表
    (0xBE5D4, 0xE3011428), // movw r1, #0x1428         actor -> param 指针
    (0xBE5E0, 0xED901A6C), // vldr s2, [r0, #0x1B0]    随机体型倍率
    (0xBE5E4, 0xEE200A01), // vmul.f32 s0, s0, s2      param+0x1AC * param+0x1B0
];

/// `em_type`、结算记录、内存 `QuestData` 体型槽与 `spawn_id` 槽匹配的附加指令字证据。
pub const EM_TYPE_EVIDENCE: [(u32, u32); 10] = [
    (0x6FB24, 0xE30B05F0),  // movw r0, #0xB5F0         actor -> em_type 偏移
    (0x6FB34, 0xE7857000),  // str r7, [r5, r0]         写入 actor+0xB5F0 = em_type
    (0x6FB4C, 0xE30B15F7),  // movw r1, #0xB5F7         actor -> class_flag 偏移
    (0x684C4, 0xE30011B6),  // movw r1, #0x1B6          param -> spawn_id 偏移
    (0x3A61B8, 0xED961A6C), // vldr s2, [r6, #0x1B0]    结算体型记录读取 param+0x1B0
    (0x3A8F1C, 0xE30122D4), // movw r2, #0x12D4         sQuest Boss 槽 0 spawn_id
    (0x3AA178, 0xE59010A4), // ldr r1, [r0, #0xA4]      sQuest 进行中 QuestData*
    (0x3AA1C0, 0xE1D126BE), // ldrh r2, [r1, #0x6E]     QuestData 槽 0 scale (+0x6E)
    (0x3AA1CC, 0xE5D12070), // ldrb r2, [r1, #0x70]     QuestData 槽 0 scale_table (+0x70)
    (0x3ABD38, 0xE1D700DC), // ldrsb r0, [r7, #0xC]     QuestData quest_type (+0x0C)
];

const CONFIG: &str = "monster_size.ini";
/// 配置数组里 `language` 的下标: 放在 `monster1..4` 之后，兼容旧版 INI 键顺序。
const LANGUAGE_KEY: usize = TARGETS + 1;
const GLOBAL_MODE_KEY: usize = LANGUAGE_KEY + 1;
const SLOT_MODE_BASE: usize = GLOBAL_MODE_KEY + 1;
const SKIP_NOCROWN_KEY: usize = SLOT_MODE_BASE + TARGETS;
const TOAST_KEY: usize = SKIP_NOCROWN_KEY + 1;
const TOAST_SCALE_KEY: usize = TOAST_KEY + 1;
const CONFIG_COUNT: usize = TOAST_SCALE_KEY + 1;

/// `language` 的默认值: 中文菜单(字体缺失时自动退回英文)。
const LANGUAGE_DEFAULT: usize = text::ZH;
const DEFAULTS: [config::Entry; CONFIG_COUNT] = [
    ("enabled", 1),
    ("monster1", 50),
    ("monster2", 200),
    ("monster3", 0),
    ("monster4", 0),
    ("language", LANGUAGE_DEFAULT as i32),
    ("global_mode", species::MODE_CUSTOM as i32),
    ("mode1", species::MODE_CUSTOM as i32),
    ("mode2", species::MODE_CUSTOM as i32),
    ("mode3", species::MODE_CUSTOM as i32),
    ("mode4", species::MODE_CUSTOM as i32),
    ("skip_nocrown", 1),
    ("toast", 1),
    ("toast_scale", toast::SCALE_DEFAULT),
];

/// 插件 romfs 里的中文菜单字体(`scripts/build_menu_font.py` 生成)。
const FONT_PATH: &CStr = c"app:/nativeNX/monster_size/monster-size-cjk.ttf";

/// 菜单语言(`text::EN` / `text::ZH`)。
static LANGUAGE: AtomicU8 = AtomicU8::new(LANGUAGE_DEFAULT as u8);

/// Forge 加载器在 ImGui 初始化后回调这里(`forge_onImGuiInit`); 用来装中文菜单字体。
#[unsafe(no_mangle)]
pub extern "C" fn forge_onImGuiInit(ctx: *mut c_void, _alloc: *mut c_void, _free: *mut c_void) {
    font::init(ctx, FONT_PATH, "monster_size");
}

/// main 基址; 0 表示未安装。
static BASE: AtomicU32 = AtomicU32::new(0);
static ENABLED: AtomicBool = AtomicBool::new(true);
/// 跳过老山龙/黑龙/骸龙/阁螳螂等无冠固定体型巨兽（默认开启，防止脚本/碰撞异常）。
static SKIP_NOCROWN: AtomicBool = AtomicBool::new(true);
/// 超范围 / 固定体型任务弹出提醒总开关（默认开启）。
static TOAST_ENABLED: AtomicBool = AtomicBool::new(true);
/// 提醒框字体缩放百分比（50..=250，默认 100）。
static TOAST_SCALE: AtomicU32 = AtomicU32::new(toast::SCALE_DEFAULT as u32);
/// 菜单里调整提醒框缩放时递增（不使用 fetch_*，由菜单写、绘制线程读）。
static PREVIEW_SEQ: AtomicU32 = AtomicU32::new(0);
/// 全局模式: 0 = 按序号单独设置，1..=7 = 全部大型怪物统一预设。
static GLOBAL_MODE: AtomicU8 = AtomicU8::new(species::MODE_CUSTOM);
/// 每个序号的预设模式: 0 = 自定义 %，1..=7 = 预设。
static SLOT_MODE: [AtomicU8; TARGETS] = [const { AtomicU8::new(species::MODE_CUSTOM) }; TARGETS];
/// 每个序号的自定义百分比, 0 = 原生。
static PERCENT: [AtomicU32; TARGETS] = [const { AtomicU32::new(0) }; TARGETS];
/// 对应的 f32 位模式, 在菜单 / 配置里算好, 扫描只搬整数。
static BITS: [AtomicU32; TARGETS] = [const { AtomicU32::new(0) }; TARGETS];
/// 设置有变化, 下一帧立即扫描。
static DIRTY: AtomicBool = AtomicBool::new(true);
static ACTIVE: AtomicU32 = AtomicU32::new(0);
/// 菜单打开心跳计数：打开菜单时即便插件处于关闭状态，也继续只读刷新任务与场内怪物实时信息。
static MENU_WATCH: AtomicU8 = AtomicU8::new(0);

/// 未匹配到 `QuestData` Boss 槽位时的占位标记（`0..5` 为有效槽位）。
const BOSS_SLOT_UNKNOWN: u8 = 0x7F;

/// 传给菜单线程的无锁实时快照（菜单不直接解引用游戏内存）。
struct LiveSnapshot {
    /// 0 = 空；否则 `(1 << 31) | ((boss_slot as u32 & 0x7F) << 24) | ((ordinal as u32) << 16) | (em_type as u32)`。
    header: AtomicU32,
    native_bits: AtomicU32,
    current_bits: AtomicU32,
    modified: AtomicBool,
}

impl LiveSnapshot {
    const fn empty() -> Self {
        Self {
            header: AtomicU32::new(0),
            native_bits: AtomicU32::new(0),
            current_bits: AtomicU32::new(0),
            modified: AtomicBool::new(false),
        }
    }

    fn clear(&self) {
        self.header.store(0, Relaxed);
        self.native_bits.store(0, Relaxed);
        self.current_bits.store(0, Relaxed);
        self.modified.store(false, Relaxed);
    }

    fn publish(&self, boss_slot: u8, ordinal: u8, em_type: u16, native: u32, current: u32, modified: bool) {
        self.native_bits.store(native, Relaxed);
        self.current_bits.store(current, Relaxed);
        self.modified.store(modified, Relaxed);
        self.header.store(
            0x8000_0000 | (((boss_slot & 0x7F) as u32) << 24) | ((ordinal as u32) << 16) | (em_type as u32),
            Relaxed,
        );
    }
}

static LIVE: [LiveSnapshot; LIVE_CAP] = [const { LiveSnapshot::empty() }; LIVE_CAP];

#[derive(Clone, Copy)]
struct Record {
    /// 0 = 空。
    actor: u32,
    param: u32,
    em_type: u16,
    /// `param+0x1B6` (`spawn_id`)，用于与 `sQuest+0x12D4` 匹配精确 `QuestData` Boss 槽位。
    spawn_id: u16,
    /// 匹配到的 `QuestData` Boss 槽位（`0..5`），`BOSS_SLOT_UNKNOWN` 表示未匹配。
    boss_slot: u8,
    /// 稳定序号 (0..SLOT_COUNT)，存活期间不因其他怪物离场而跳号。
    ordinal: u8,
    /// 改写前的原生 `param+0x1B0` 位模式。
    native: u32,
    /// 最近一次写入的位模式；0 = 当前未改写（保持原生）。
    written: u32,
}

impl Record {
    const EMPTY: Self = Self {
        actor: 0,
        param: 0,
        em_type: 0,
        spawn_id: 0xFFFF,
        boss_slot: BOSS_SLOT_UNKNOWN,
        ordinal: 0,
        native: 0,
        written: 0,
    };
}

struct State {
    owner: u32,
    frame: u32,
    records: [Record; SLOT_COUNT],
    accepted_qid: u32,
    accepted_quest: Option<QuestSizeInfo>,
    pending_qid: u32,
    pending_ticks: u32,
    current_alert: AlertPayload,
    last_notified: AlertPayload,
    seen_preview_seq: u32,
    toast: ToastState,
}

// 只在 ImGui / 游戏绘制线程回调（tick / menu）里顺序访问。
static mut STATE: State = State {
    owner: 0,
    frame: 0,
    records: [Record::EMPTY; SLOT_COUNT],
    accepted_qid: 0,
    accepted_quest: None,
    pending_qid: 0,
    pending_ticks: 0,
    current_alert: AlertPayload::EMPTY,
    last_notified: AlertPayload::EMPTY,
    seen_preview_seq: 0,
    toast: ToastState::new(),
};

#[derive(Clone, Copy)]
struct LiveActor {
    actor: u32,
    param: u32,
    em_type: u16,
    spawn_id: u16,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn forge_onLoad(params: *mut PluginInitParams) {
    unsafe { plugin_init::on_load(params, "Monster Size") };
}

fn verify_evidence(base: u32, table: &[(u32, u32)]) -> bool {
    for &(offset, word) in table {
        let Some(addr) = base.checked_add(offset) else {
            return false;
        };
        if !mem::mapped_integer(addr, 4, false) {
            error!("[monster_size] main+{:#x} unmapped; not installed", offset);
            return false;
        }
        let found = unsafe { read_volatile(addr as *const u32) };
        if found != word {
            error!(
                "[monster_size] main+{:#x} is {:08x}, expected {:08x}; not installed",
                offset, found, word
            );
            return false;
        }
    }
    true
}

#[unsafe(no_mangle)]
pub extern "C" fn forge_onInit() {
    let _ = forge::log::init();
    let base = forge::mem::text_addr();
    if base == 0 || base & 3 != 0 {
        error!("[monster_size] invalid main text base {:08x}; not installed", base);
        return;
    }
    if !verify_evidence(base, &EVIDENCE) || !verify_evidence(base, &EM_TYPE_EVIDENCE) {
        return;
    }
    let Some(mgr_addr) = base.checked_add(MANAGER_ROOT) else {
        return;
    };
    if !mem::mapped_integer(mgr_addr, 4, false) {
        error!("[monster_size] main+{:#x} unmapped; not installed", MANAGER_ROOT);
        return;
    }

    let values = config::load(CONFIG, DEFAULTS);
    ENABLED.store(values[0].1 != 0, Relaxed);
    for (index, entry) in values[1..=TARGETS].iter().enumerate() {
        set_percent(index, entry.1);
    }
    let language = match values[LANGUAGE_KEY].1 {
        0 => text::EN,
        1 => text::ZH,
        other => {
            warn!("[monster_size] language = {} unknown (0 = English, 1 = Chinese); using default", other);
            LANGUAGE_DEFAULT
        }
    };
    LANGUAGE.store(language as u8, Relaxed);
    GLOBAL_MODE.store(clamp_mode(values[GLOBAL_MODE_KEY].1), Relaxed);
    for index in 0..TARGETS {
        SLOT_MODE[index].store(clamp_mode(values[SLOT_MODE_BASE + index].1), Relaxed);
    }
    SKIP_NOCROWN.store(values[SKIP_NOCROWN_KEY].1 != 0, Relaxed);
    TOAST_ENABLED.store(values[TOAST_KEY].1 != 0, Relaxed);
    TOAST_SCALE.store(values[TOAST_SCALE_KEY].1.clamp(toast::SCALE_MIN, toast::SCALE_MAX) as u32, Relaxed);

    BASE.store(base, Relaxed);
    AUTOSAVE.synced(settings_print());
    info!(
        "[monster_size] loaded at {:08x}, enabled {}, global_mode {}, toast {}",
        base,
        ENABLED.load(Relaxed),
        GLOBAL_MODE.load(Relaxed),
        TOAST_ENABLED.load(Relaxed)
    );
}

fn clamp_mode(value: i32) -> u8 {
    value.clamp(0, (species::MODE_COUNT - 1) as i32) as u8
}

fn set_percent(index: usize, percent: i32) {
    let percent = if percent <= 0 { 0 } else { percent.clamp(PERCENT_MIN, PERCENT_MAX) };
    PERCENT[index].store(percent as u32, Relaxed);
    BITS[index].store((percent as f32 / 100.0).to_bits(), Relaxed);
    DIRTY.store(true, Relaxed);
}

fn set_global_mode(mode: u8) {
    GLOBAL_MODE.store(mode.min((species::MODE_COUNT - 1) as u8), Relaxed);
    DIRTY.store(true, Relaxed);
}

fn set_slot_mode(index: usize, mode: u8) {
    if index < TARGETS {
        SLOT_MODE[index].store(mode.min((species::MODE_COUNT - 1) as u8), Relaxed);
        DIRTY.store(true, Relaxed);
    }
}

/// 根据当前全局/单槽模式与怪物物种，解析目标百分比 (`10..=300`)；`None` = 保持 / 恢复原生。
fn target_pct_for(ordinal: u8, em_type: u16, enabled: bool) -> Option<u32> {
    if !enabled {
        return None;
    }
    let info = species::find(em_type);
    if SKIP_NOCROWN.load(Relaxed) && info.is_some_and(species::SpeciesInfo::is_no_crown) {
        return None;
    }
    let gmode = GLOBAL_MODE.load(Relaxed);
    if gmode != species::MODE_CUSTOM {
        return match gmode {
            species::MODE_STANDARD => Some(100),
            species::MODE_NATIVE => None,
            _ => info.and_then(|s| s.resolve_preset(gmode)),
        };
    }
    let idx = ordinal as usize;
    if idx >= TARGETS {
        return None;
    }
    let smode = SLOT_MODE[idx].load(Relaxed);
    if smode == species::MODE_CUSTOM {
        let pct = PERCENT[idx].load(Relaxed);
        return (pct != 0).then_some(pct);
    }
    match smode {
        species::MODE_STANDARD => Some(100),
        species::MODE_NATIVE => None,
        _ => info.and_then(|s| s.resolve_preset(smode)),
    }
}

/// 根据目标百分比返回 `param+0x1B0` 的 `f32` 位模式。
fn target_bits(ordinal: u8, em_type: u16, enabled: bool) -> Option<u32> {
    let pct = target_pct_for(ordinal, em_type, enabled)?;
    // 自定义模式直接复用预计算位模式，预设模式临时换算。
    if GLOBAL_MODE.load(Relaxed) == species::MODE_CUSTOM {
        let idx = ordinal as usize;
        if idx < TARGETS && SLOT_MODE[idx].load(Relaxed) == species::MODE_CUSTOM {
            return Some(BITS[idx].load(Relaxed));
        }
    }
    Some((pct as f32 / 100.0).to_bits())
}

/// 综合评估当前已接任务、场内大型怪物与配置：检测**超全任务合法范围**、**本任务无此体型**与**固定体型任务**。
fn evaluate_alerts(quest: Option<&QuestSizeInfo>, records: &[Record; SLOT_COUNT], enabled: bool) -> AlertPayload {
    let mut alert = AlertPayload::EMPTY;
    if let Some(q) = quest {
        alert.quest_id = q.quest_id;
        alert.records_gc = q.records_gc;
        // 1. 检测固定体型任务（优先挑出有冠种或将被当前配置覆盖的锁定槽）
        for (idx, boss) in q.active_bosses().iter().enumerate() {
            if !boss.is_locked() {
                continue;
            }
            let ord = records
                .iter()
                .find(|r| r.actor != 0 && r.boss_slot == boss.slot_index && r.em_type == boss.em_type)
                .map_or(idx as u8, |r| r.ordinal);
            let target = target_pct_for(ord, boss.em_type, enabled);
            let will_override = boss.will_override(target);
            let is_crown = species::find(boss.em_type).is_some_and(|s| !s.is_no_crown());
            let prev_is_crown = alert.lock_em_type != 0
                && species::find(alert.lock_em_type).is_some_and(|s| !s.is_no_crown());
            let should_pick = alert.lock_count == 0
                || (will_override && !alert.lock_will_override)
                || (is_crown && !prev_is_crown && will_override == alert.lock_will_override);
            alert.lock_count = alert.lock_count.saturating_add(1);
            if should_pick {
                alert.lock_em_type = boss.em_type;
                alert.lock_pct = boss.locked_pct;
                alert.lock_kind = boss.lock_kind;
                alert.lock_will_override = will_override;
            } else if will_override {
                alert.lock_will_override = true;
            }
        }
    }

    // 2. 检测超出全任务合法范围（红）或超出当前任务随机表/中段缺口（橙），仅在启用时检查
    let mut has_global_oor = false;
    let mut has_quest_unavail = false;
    fn record_global_oor(
        alert: &mut AlertPayload,
        has_global_oor: &mut bool,
        ordinal: u8,
        em_type: u16,
        pct: u32,
        min: u8,
        max: u8,
    ) {
        if !*has_global_oor {
            *has_global_oor = true;
            alert.oor_ordinal = ordinal;
            alert.oor_em_type = em_type;
            alert.oor_target_pct = pct.min(u16::MAX as u32) as u16;
            alert.oor_min = min;
            alert.oor_max = max;
            alert.oor_scale_table = 0;
            alert.oor_sub_type = 0;
            alert.oor_count = 1;
        } else {
            alert.oor_count = alert.oor_count.saturating_add(1);
        }
    }
    fn record_quest_unavail(
        alert: &mut AlertPayload,
        has_global_oor: bool,
        has_quest_unavail: &mut bool,
        ordinal: u8,
        boss: crate::quest::BossSlot,
        pct: u32,
    ) {
        if has_global_oor {
            return;
        }
        if !*has_quest_unavail {
            *has_quest_unavail = true;
            alert.oor_ordinal = ordinal;
            alert.oor_em_type = boss.em_type;
            alert.oor_target_pct = pct.min(u16::MAX as u32) as u16;
            if let Some(sum) = boss.yure_summary() {
                alert.oor_min = sum.min_pct.min(u8::MAX as u16) as u8;
                alert.oor_max = sum.max_pct.min(u8::MAX as u16) as u8;
            }
            alert.oor_scale_table = boss.scale_table;
            alert.oor_sub_type = boss.sub_type;
            alert.oor_count = 1;
        } else {
            alert.oor_count = alert.oor_count.saturating_add(1);
        }
    }

    if enabled {
        let has_live = records.iter().any(|r| r.actor != 0);
        if has_live {
            for ord in 0..SLOT_COUNT as u8 {
                if let Some(rec) = records.iter().find(|r| r.actor != 0 && r.ordinal == ord) {
                    if let Some(pct) = target_pct_for(rec.ordinal, rec.em_type, true) {
                        if let Some((min, max)) = quest::is_out_of_legal_range(rec.em_type, pct) {
                            record_global_oor(&mut alert, &mut has_global_oor, rec.ordinal, rec.em_type, pct, min, max);
                        } else if let Some(q) = quest {
                            let si = (rec.boss_slot < quest::QDATA_BOSS_COUNT as u8).then_some(rec.boss_slot);
                            if let Some(boss) = q.check_random_slot_unavailable(si, rec.em_type, pct) {
                                record_quest_unavail(
                                    &mut alert,
                                    has_global_oor,
                                    &mut has_quest_unavail,
                                    rec.ordinal,
                                    boss,
                                    pct,
                                );
                            }
                        }
                    }
                }
            }
        } else if let Some(q) = quest {
            for (idx, &boss) in q.active_bosses().iter().enumerate() {
                if let Some(pct) = target_pct_for(idx as u8, boss.em_type, true) {
                    if let Some((min, max)) = quest::is_out_of_legal_range(boss.em_type, pct) {
                        record_global_oor(&mut alert, &mut has_global_oor, idx as u8, boss.em_type, pct, min, max);
                    } else if !boss.is_locked() && !boss.can_roll_pct(pct) {
                        record_quest_unavail(
                            &mut alert,
                            has_global_oor,
                            &mut has_quest_unavail,
                            idx as u8,
                            boss,
                            pct,
                        );
                    }
                }
            }
        } else if GLOBAL_MODE.load(Relaxed) == species::MODE_CUSTOM {
            // 未接任务且未进场时，按全冠种常规合法范围 (88-130%) 检查自定义 %
            for idx in 0..TARGETS {
                if SLOT_MODE[idx].load(Relaxed) != species::MODE_CUSTOM {
                    continue;
                }
                let pct = PERCENT[idx].load(Relaxed);
                if pct != 0 && (pct < COMMON_LEGAL_MIN as u32 || pct > COMMON_LEGAL_MAX as u32) {
                    record_global_oor(
                        &mut alert,
                        &mut has_global_oor,
                        idx as u8,
                        0,
                        pct,
                        COMMON_LEGAL_MIN,
                        COMMON_LEGAL_MAX,
                    );
                }
            }
        }
    }

    alert.kind = match (has_global_oor, has_quest_unavail, alert.lock_count > 0) {
        (true, _, true) => AlertKind::OutOfRangeAndLocked,
        (true, _, false) => AlertKind::OutOfRange,
        (false, true, true) => AlertKind::QuestUnavailableAndLocked,
        (false, true, false) => AlertKind::QuestUnavailable,
        (false, false, true) => AlertKind::LockedQuest,
        (false, false, false) => AlertKind::None,
    };
    alert
}

/// 识别大型怪物并读取 `(param, em_type, spawn_id)`；不是大型怪物或任一段不可访问时返回 `None`。
/// `actor+0xB5F0` (`EM_TYPE`) 与 `actor+0x1428` (`PARAM_POINTER`) 均位于 `[actor, actor+0xB5F8)` 内；
/// `param+0x1B0` (`SCALE`) 与 `param+0x1B6` (`PARAM_SPAWN_ID`) 均位于 `[param+0x1B0, param+0x1B8)` 内。
fn read_large_actor(actor: u32) -> Option<LiveActor> {
    if actor == 0 || actor & 3 != 0 || !mem::mapped(actor, CLASS_FLAG + 1, false) {
        return None;
    }
    if unsafe { mem::rd8(actor + CLASS_FLAG) } != 0 {
        return None;
    }
    let em_type = (unsafe { mem::rd(actor + EM_TYPE) } & 0xFFFF) as u16;
    let param = unsafe { mem::rd(actor + PARAM_POINTER) };
    let Some(scale_addr) = param.checked_add(SCALE) else {
        return None;
    };
    if param == 0 || param & 3 != 0 || !mem::mapped(scale_addr, 8, true) {
        return None;
    }
    let spawn_id = (unsafe { mem::rd(param + (quest::PARAM_SPAWN_ID & !3)) } >> 16) as u16;
    Some(LiveActor { actor, param, em_type, spawn_id })
}

fn clear_live_snapshots() {
    for slot in &LIVE {
        slot.clear();
    }
}

impl State {
    fn clear_records(&mut self) {
        self.records = [Record::EMPTY; SLOT_COUNT];
        ACTIVE.store(0, Relaxed);
        clear_live_snapshots();
    }

    fn allocate_ordinal(&self) -> u8 {
        for cand in 0..SLOT_COUNT as u8 {
            if !self.records.iter().any(|r| r.actor != 0 && r.ordinal == cand) {
                return cand;
            }
        }
        SLOT_COUNT as u8
    }

    /// 轮询 `sQuest+0xD68` 同步当前已接任务，不挂钩 `accept_quest`。
    fn poll_quest(&mut self, base: u32) {
        let qid = quest::accepted_quest_id(base);
        if qid != self.accepted_qid {
            self.accepted_qid = qid;
            self.accepted_quest = None;
            self.pending_qid = 0;
            self.pending_ticks = 0;
            self.last_notified = AlertPayload::EMPTY;
            if qid != 0 {
                if let Some(info) = quest::read_quest_info(base, qid) {
                    self.accepted_quest = Some(info);
                } else {
                    self.pending_qid = qid;
                    self.pending_ticks = PENDING_RETRY_FRAMES;
                }
            }
        }
    }

    /// 配信/活动任务接取瞬间的短暂异步重试。
    fn poll_pending_quest(&mut self, base: u32) {
        if self.pending_qid == 0 {
            return;
        }
        if let Some(info) = quest::read_quest_info(base, self.pending_qid) {
            self.accepted_quest = Some(info);
            self.pending_qid = 0;
            self.pending_ticks = 0;
            DIRTY.store(true, Relaxed);
        } else if self.pending_ticks <= 1 {
            self.pending_qid = 0;
            self.pending_ticks = 0;
        } else {
            self.pending_ticks -= 1;
        }
    }

    fn scan(&mut self, base: u32, menu_visible: bool) {
        let enabled = ENABLED.load(Relaxed);
        let has_written = self.records.iter().any(|r| r.actor != 0 && r.written != 0);
        if !enabled && !has_written && !menu_visible {
            // 关闭、没有待恢复对象且菜单未打开：不做任何内存访问。
            if self.records.iter().any(|r| r.actor != 0) {
                self.clear_records();
            } else {
                ACTIVE.store(0, Relaxed);
            }
            return;
        }

        self.poll_quest(base);

        let Some(mgr_addr) = base.checked_add(MANAGER_ROOT) else {
            self.clear_records();
            return;
        };
        if !mem::mapped(mgr_addr, 4, false) {
            self.clear_records();
            return;
        }
        let manager = unsafe { mem::rd(mgr_addr) };
        if manager != self.owner {
            // 换任务 / 场景: 旧对象已不在, 记录作废(不写回)。
            self.records = [Record::EMPTY; SLOT_COUNT];
            self.owner = manager;
        }
        let Some(slots_addr) = manager.checked_add(SLOTS) else {
            self.clear_records();
            return;
        };
        if manager == 0 || manager & 3 != 0 || !mem::mapped(slots_addr, SLOT_COUNT as u32 * 4, false) {
            self.clear_records();
            return;
        }

        let mut live = [None::<LiveActor>; SLOT_COUNT];
        for index in 0..SLOT_COUNT {
            let actor = unsafe { mem::rd(slots_addr + index as u32 * 4) };
            live[index] = read_large_actor(actor);
        }

        // 1. 清理已离场/重建的记录；若游戏主动改写 param+0x1B0（如连续狩猎重生复用），更新原生值。
        for record in &mut self.records {
            if record.actor == 0 {
                continue;
            }
            let matched = live.iter().flatten().find(|a| {
                a.actor == record.actor && a.param == record.param && a.em_type == record.em_type
            });
            let Some(found) = matched else {
                *record = Record::EMPTY;
                continue;
            };
            if record.boss_slot == BOSS_SLOT_UNKNOWN || record.spawn_id != found.spawn_id {
                record.spawn_id = found.spawn_id;
                record.boss_slot = quest::find_boss_slot_index(base, found.spawn_id).unwrap_or(BOSS_SLOT_UNKNOWN);
            }
            let cur = unsafe { mem::rd(record.param + SCALE) };
            if record.written == 0 {
                record.native = cur;
            } else if cur != record.written {
                record.native = cur;
                record.written = 0;
            }
        }

        // 2. 为新出现的大型怪物分配最低空闲序号（存活期间保持稳定，不随其他怪物离场跳号）。
        for found in live.iter().flatten() {
            if self.records.iter().any(|r| r.actor == found.actor) {
                continue;
            }
            let Some(slot) = self.records.iter().position(|r| r.actor == 0) else {
                break;
            };
            let ordinal = self.allocate_ordinal();
            let boss_slot = quest::find_boss_slot_index(base, found.spawn_id).unwrap_or(BOSS_SLOT_UNKNOWN);
            let native = unsafe { mem::rd(found.param + SCALE) };
            self.records[slot] = Record {
                actor: found.actor,
                param: found.param,
                em_type: found.em_type,
                spawn_id: found.spawn_id,
                boss_slot,
                ordinal,
                native,
                written: 0,
            };
        }

        // 3. 按当前配置改写或恢复 param+0x1B0。
        let mut active = 0u32;
        for record in &mut self.records {
            if record.actor == 0 {
                continue;
            }
            match target_bits(record.ordinal, record.em_type, enabled) {
                Some(bits) => {
                    if record.written != bits {
                        unsafe { mem::wr(record.param + SCALE, bits) };
                        record.written = bits;
                    }
                    active += 1;
                }
                None => {
                    if record.written != 0 {
                        unsafe { mem::wr(record.param + SCALE, record.native) };
                        record.written = 0;
                    }
                }
            }
        }
        ACTIVE.store(active, Relaxed);

        // 4. 按稳定序号升序发布实时快照供菜单显示。
        let mut published = 0usize;
        for ord in 0..SLOT_COUNT as u8 {
            if published >= LIVE_CAP {
                break;
            }
            if let Some(rec) = self.records.iter().find(|r| r.actor != 0 && r.ordinal == ord) {
                let current = if rec.written != 0 { rec.written } else { rec.native };
                LIVE[published].publish(rec.boss_slot, rec.ordinal, rec.em_type, rec.native, current, rec.written != 0);
                published += 1;
            }
        }
        for slot in &LIVE[published..] {
            slot.clear();
        }
    }

    fn update_alerts(&mut self) {
        let enabled = ENABLED.load(Relaxed);
        let alert = evaluate_alerts(self.accepted_quest.as_ref(), &self.records, enabled);
        self.current_alert = alert;

        if enabled && alert.is_warning() {
            if alert != self.last_notified {
                self.last_notified = alert;
                let (l1, l2) = toast::format_lines(alert, text::EN);
                warn!("[monster_size] alert: {} | {}", l1, l2);
                if TOAST_ENABLED.load(Relaxed) {
                    self.toast.show(alert);
                }
            }
        } else {
            self.last_notified = AlertPayload::EMPTY;
        }
    }
}

/// 每帧回调(游戏线程)。不加锁、不写文件; 每 `SCAN_INTERVAL` 帧才做内存检查；负责推进和绘制提醒弹窗。
#[forge::imgui_free_render]
fn tick() {
    let base = BASE.load(Relaxed);
    if base == 0 {
        return;
    }
    AUTOSAVE.tick(settings_print(), save_config);
    let watch = MENU_WATCH.load(Relaxed);
    let menu_visible = watch > 0;
    if watch > 0 {
        MENU_WATCH.store(watch - 1, Relaxed);
    }

    let state = unsafe { &mut *addr_of_mut!(STATE) };
    state.poll_pending_quest(base);
    state.frame = state.frame.wrapping_add(1);

    let do_scan = DIRTY.load(Relaxed) || state.frame % SCAN_INTERVAL == 0;
    if do_scan {
        DIRTY.store(false, Relaxed);
        state.scan(base, menu_visible);
        state.update_alerts();
    }

    let io = unsafe { igGetIO_Nil() };
    let dt = if !io.is_null() {
        let d = unsafe { (*io).DeltaTime };
        if d.is_finite() && d > 0.0 && d <= 0.25 { d } else { 1.0 / 30.0 }
    } else {
        1.0 / 30.0
    };

    let preview_seq = PREVIEW_SEQ.load(Relaxed);
    if preview_seq != state.seen_preview_seq {
        state.seen_preview_seq = preview_seq;
        if TOAST_ENABLED.load(Relaxed) {
            if state.current_alert.is_warning() {
                state.toast.show(state.current_alert);
            } else {
                state.toast.show(AlertPayload::preview_ok());
            }
        }
    } else {
        state.toast.advance(dt);
    }

    if state.toast.remaining > 0.0 {
        let want_zh = LANGUAGE.load(Relaxed) as usize == text::ZH;
        let scale_pct = TOAST_SCALE.load(Relaxed);
        toast::draw(&state.toast, io, want_zh, scale_pct);
    }
}

/// 设置改动后自动写盘(见 `common/forge/autosave.rs`)。
static AUTOSAVE: autosave::Autosave = autosave::Autosave::new();

/// 写进配置文件的那些值的指纹。
fn settings_print() -> u32 {
    autosave::fingerprint(
        [
            ENABLED.load(Relaxed) as i32,
            LANGUAGE.load(Relaxed) as i32,
            GLOBAL_MODE.load(Relaxed) as i32,
            SKIP_NOCROWN.load(Relaxed) as i32,
            TOAST_ENABLED.load(Relaxed) as i32,
            TOAST_SCALE.load(Relaxed) as i32,
        ]
        .into_iter()
        .chain(PERCENT.iter().map(|p| p.load(Relaxed) as i32))
        .chain(SLOT_MODE.iter().map(|m| m.load(Relaxed) as i32)),
    )
}

fn save_config() -> bool {
    let mut entries = DEFAULTS;
    entries[0].1 = ENABLED.load(Relaxed) as i32;
    for (index, entry) in entries[1..=TARGETS].iter_mut().enumerate() {
        entry.1 = PERCENT[index].load(Relaxed) as i32;
    }
    entries[LANGUAGE_KEY].1 = LANGUAGE.load(Relaxed) as i32;
    entries[GLOBAL_MODE_KEY].1 = GLOBAL_MODE.load(Relaxed) as i32;
    for index in 0..TARGETS {
        entries[SLOT_MODE_BASE + index].1 = SLOT_MODE[index].load(Relaxed) as i32;
    }
    entries[SKIP_NOCROWN_KEY].1 = SKIP_NOCROWN.load(Relaxed) as i32;
    entries[TOAST_KEY].1 = TOAST_ENABLED.load(Relaxed) as i32;
    entries[TOAST_SCALE_KEY].1 = TOAST_SCALE.load(Relaxed) as i32;
    config::save(CONFIG, &entries)
}

fn mode_combo(label: &CStr, options: &[&CStr; species::MODE_COUNT], current: u8) -> Option<u8> {
    let cur = (current as usize).min(species::MODE_COUNT - 1);
    let mut selected_new = None;
    if imgui::begin_combo(label, options[cur], ImGuiComboFlags::None) {
        for (idx, &opt) in options.iter().enumerate() {
            let is_selected = idx == cur;
            if imgui::selectable(opt, is_selected, ImGuiSelectableFlags::None, ImVec2 { x: 0.0, y: 0.0 }) {
                selected_new = Some(idx as u8);
            }
            if is_selected {
                unsafe { igSetItemDefaultFocus() };
            }
        }
        imgui::end_combo();
    }
    selected_new
}

fn draw_colored_text(rgb: (u8, u8, u8), line: &str) {
    if let Ok(cs) = CString::new(line) {
        imgui::text_colored(
            ImVec4 { x: rgb.0 as f32 / 255.0, y: rgb.1 as f32 / 255.0, z: rgb.2 as f32 / 255.0, w: 1.0 },
            &cs,
        );
    } else {
        imgui::text(line);
    }
}

#[forge::imgui_render]
fn menu() {
    // 节标题保持 ASCII, 与 Forge 菜单里其他插件一致。
    if !imgui::tree_node(c"Monster Size") {
        return;
    }
    // 选了中文且字体就位才用中文表; 否则(字体缺失 / 图集还没重建)画英文, 不出乱码。
    let pushed = LANGUAGE.load(Relaxed) as usize == text::ZH && font::push();
    menu_body(if pushed { text::ZH } else { text::EN });
    font::pop(pushed);
    imgui::tree_pop();
}

fn menu_body(lang: usize) {
    let t = text::TEXTS[lang];
    if BASE.load(Relaxed) == 0 {
        imgui::text(t.not_installed);
        return;
    }
    if MENU_WATCH.load(Relaxed) == 0 {
        DIRTY.store(true, Relaxed);
    }
    MENU_WATCH.store(3, Relaxed);

    let mut enabled = ENABLED.load(Relaxed);
    if imgui::checkbox(t.enabled, &mut enabled) {
        ENABLED.store(enabled, Relaxed);
        DIRTY.store(true, Relaxed);
    }
    imgui::same_line(0.0, -1.0);
    let mut chinese = LANGUAGE.load(Relaxed) as usize == text::ZH;
    if imgui::checkbox(t.chinese, &mut chinese) {
        LANGUAGE.store(if chinese { text::ZH } else { text::EN } as u8, Relaxed);
    }
    imgui::same_line(0.0, -1.0);
    let mut skip_nc = SKIP_NOCROWN.load(Relaxed);
    if imgui::checkbox(t.skip_nocrown, &mut skip_nc) {
        SKIP_NOCROWN.store(skip_nc, Relaxed);
        DIRTY.store(true, Relaxed);
    }
    if chinese && font::missing() {
        imgui::text("Chinese font monster-size-cjk.ttf missing; menu shown in English.");
    }

    // 弹出提醒开关与缩放（参考 quest-start-area）
    let mut toast_on = TOAST_ENABLED.load(Relaxed);
    if imgui::checkbox(t.toast, &mut toast_on) {
        TOAST_ENABLED.store(toast_on, Relaxed);
    }
    if toast_on {
        let mut toast_scale = TOAST_SCALE.load(Relaxed) as i32;
        if slider::int(t.toast_scale, &mut toast_scale, toast::SCALE_MIN, toast::SCALE_MAX) {
            TOAST_SCALE.store(toast_scale.clamp(toast::SCALE_MIN, toast::SCALE_MAX) as u32, Relaxed);
            PREVIEW_SEQ.store(PREVIEW_SEQ.load(Relaxed).wrapping_add(1), Relaxed);
        }
    }

    // 快捷预设按钮
    let zero = ImVec2 { x: 0.0, y: 0.0 };
    imgui::text(t.quick_label);
    imgui::same_line(0.0, -1.0);
    if imgui::button(t.btn_per_slot, zero) {
        set_global_mode(species::MODE_CUSTOM);
    }
    imgui::same_line(0.0, -1.0);
    if imgui::button(t.btn_native, zero) {
        set_global_mode(species::MODE_NATIVE);
    }
    imgui::same_line(0.0, -1.0);
    if imgui::button(t.btn_small_gold, zero) {
        ENABLED.store(true, Relaxed);
        set_global_mode(species::MODE_SMALL_GOLD);
    }
    imgui::same_line(0.0, -1.0);
    if imgui::button(t.btn_large_gold, zero) {
        ENABLED.store(true, Relaxed);
        set_global_mode(species::MODE_LARGE_GOLD);
    }
    imgui::same_line(0.0, -1.0);
    if imgui::button(t.btn_standard, zero) {
        ENABLED.store(true, Relaxed);
        set_global_mode(species::MODE_STANDARD);
    }

    // 全局模式选择
    let gmode = GLOBAL_MODE.load(Relaxed);
    if let Some(new_mode) = mode_combo(t.global_mode, &t.global_modes, gmode) {
        set_global_mode(new_mode);
    }

    // 按序号单独设置
    if GLOBAL_MODE.load(Relaxed) == species::MODE_CUSTOM {
        for index in 0..TARGETS {
            let smode = SLOT_MODE[index].load(Relaxed);
            if let Some(new_mode) = mode_combo(t.slot_mode_labels[index], &t.slot_modes, smode) {
                set_slot_mode(index, new_mode);
            }
            if SLOT_MODE[index].load(Relaxed) == species::MODE_CUSTOM {
                let mut percent = PERCENT[index].load(Relaxed) as i32;
                if slider::int(t.monsters[index], &mut percent, 0, PERCENT_MAX) {
                    set_percent(index, percent);
                }
            }
        }
        imgui::text(t.slider_hint);
    }

    // 当前已接任务体型状态与彩色告警（参考 quest-start-area）
    imgui::separator();
    let state = unsafe { &*addr_of_mut!(STATE) };
    if state.accepted_qid == 0 {
        imgui::text(t.quest_none);
    } else if let Some(q) = state.accepted_quest {
        let locked_n = q.locked_count();
        let restr_n = q.restricted_random_count();
        if locked_n > 0 {
            let summary = format!(
                "{}Q{:07} | {}{}{}",
                t.quest_prefix, q.quest_id, t.quest_locked_prefix, locked_n, t.quest_locked_suffix
            );
            draw_colored_text(toast::alert_rgb(AlertKind::LockedQuest), &summary);
            if let Some(boss) = q.first_restricted_random() {
                let name = match species::find(boss.em_type) {
                    Some(info) => if lang == text::ZH { info.name_zh } else { info.name_en },
                    None => t.unknown_monster,
                };
                let range_txt = boss
                    .yure_summary()
                    .map(|s| toast::format_quest_range(s, lang))
                    .unwrap_or_default();
                let more = if restr_n > 1 { format!(" (+{})", restr_n - 1) } else { alloc::string::String::new() };
                let extra = format!(
                    "  {}{} {}{}{}",
                    t.quest_restricted_prefix, name, range_txt, more, t.quest_restricted_suffix
                );
                draw_colored_text(toast::alert_rgb(AlertKind::QuestUnavailable), &extra);
            }
        } else if let Some(boss) = q.first_restricted_random() {
            let name = match species::find(boss.em_type) {
                Some(info) => if lang == text::ZH { info.name_zh } else { info.name_en },
                None => t.unknown_monster,
            };
            let range_txt = boss
                .yure_summary()
                .map(|s| toast::format_quest_range(s, lang))
                .unwrap_or_default();
            let more = if restr_n > 1 { format!(" (+{})", restr_n - 1) } else { alloc::string::String::new() };
            let summary = format!(
                "{}Q{:07} | {}{} {}{}{}",
                t.quest_prefix,
                q.quest_id,
                t.quest_restricted_prefix,
                name,
                range_txt,
                more,
                t.quest_restricted_suffix
            );
            draw_colored_text(toast::alert_rgb(AlertKind::QuestUnavailable), &summary);
        } else {
            let summary = format!("{}Q{:07} | {}", t.quest_prefix, q.quest_id, t.quest_random);
            imgui::text(&summary);
        }
    } else {
        imgui::text(t.quest_loading);
    }

    if state.current_alert.is_warning() {
        let rgb = toast::alert_rgb(state.current_alert.kind);
        let (l1, l2) = toast::format_lines(state.current_alert, lang);
        draw_colored_text(rgb, &l1);
        draw_colored_text(rgb, &l2);
    }

    // 场内大型怪物实时体型与冠线展示
    imgui::separator();
    let header = format!(
        "{}{}{}",
        t.live_header_prefix,
        ACTIVE.load(Relaxed),
        t.live_header_suffix
    );
    imgui::text(&header);

    let mut shown = 0usize;
    for slot in &LIVE {
        let hdr = slot.header.load(Relaxed);
        if hdr == 0 {
            continue;
        }
        shown += 1;
        let boss_slot = ((hdr >> 24) & 0x7F) as u8;
        let si = (boss_slot < quest::QDATA_BOSS_COUNT as u8).then_some(boss_slot);
        let ord = ((hdr >> 16) & 0xFF) + 1;
        let em_type = (hdr & 0xFFFF) as u16;
        let cur_pct = species::scale_to_pct(slot.current_bits.load(Relaxed));
        let nat_pct = species::scale_to_pct(slot.native_bits.load(Relaxed));
        let modified = slot.modified.load(Relaxed);

        if let Some(info) = species::find(em_type) {
            let name = if lang == text::ZH { info.name_zh } else { info.name_en };
            let crown_idx = info.crown(cur_pct) as usize;
            let crown_tag = t.crowns[crown_idx.min(t.crowns.len() - 1)];
            let merged = if info.is_merged() { t.merged_note } else { "" };

            let line = if info.base_cm_bits == 0 {
                if modified {
                    format!("  #{} {}: {}% {} ({}{}%){}", ord, name, cur_pct, crown_tag, t.native_prefix, nat_pct, merged)
                } else {
                    format!("  #{} {}: {}% {}{}", ord, name, cur_pct, crown_tag, merged)
                }
            } else {
                let cur_cm = info.cm(cur_pct);
                if modified {
                    let nat_cm = info.cm(nat_pct);
                    format!(
                        "  #{} {}: {}% ({:.2} cm) {} ({}{}% / {:.2} cm){}",
                        ord, name, cur_pct, cur_cm, crown_tag, t.native_prefix, nat_pct, nat_cm, merged
                    )
                } else {
                    format!("  #{} {}: {}% ({:.2} cm) {}{}", ord, name, cur_pct, cur_cm, crown_tag, merged)
                }
            };
            if modified && quest::is_out_of_legal_range(em_type, cur_pct).is_some() {
                draw_colored_text(toast::alert_rgb(AlertKind::OutOfRange), &line);
            } else if modified
                && state
                    .accepted_quest
                    .is_some_and(|q| q.check_random_slot_unavailable(si, em_type, cur_pct).is_some())
            {
                draw_colored_text(toast::alert_rgb(AlertKind::QuestUnavailable), &line);
            } else {
                imgui::text(&line);
            }

            if !info.is_no_crown() && info.small_gold > 0 {
                let legal_txt = toast::format_global_legal(info, lang);
                let quest_extra = state
                    .accepted_quest
                    .and_then(|q| q.find_boss_slot(si, em_type))
                    .and_then(|b| b.yure_summary())
                    .filter(|s| {
                        s.gap_start != 0
                            || s.mult_x10 != 0
                            || info.extra_pct != 0
                            || info.has_x15()
                            || s.min_pct != info.legal_min as u16
                            || s.max_pct != info.legal_max as u16
                    })
                    .map(|s| format!("  {}{}", t.toast_quest_range_prefix, toast::format_quest_range(s, lang)))
                    .unwrap_or_default();
                let ref_line = format!(
                    "     {}{}%  {}{}%  {}{}%  {}{}{}",
                    t.thresh_sg,
                    info.small_gold,
                    t.thresh_ls,
                    info.large_silver,
                    t.thresh_lg,
                    info.large_gold,
                    t.thresh_legal,
                    legal_txt,
                    quest_extra
                );
                imgui::text(&ref_line);
            }
        } else {
            let line = if modified {
                format!(
                    "  #{} {} (0x{:04X}): {}% ({}{}%)",
                    ord, t.unknown_monster, em_type, cur_pct, t.native_prefix, nat_pct
                )
            } else {
                format!("  #{} {} (0x{:04X}): {}%", ord, t.unknown_monster, em_type, cur_pct)
            };
            imgui::text(&line);
        }
    }
    if shown == 0 {
        imgui::text(t.live_empty);
    }

    imgui::separator();
    imgui::text(t.native);
    imgui::text(t.numbering);
    imgui::text(t.autosave);
}
