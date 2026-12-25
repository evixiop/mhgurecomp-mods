//! 只读解析当前已接任务的 `QuestData` 全部 5 个大型怪物槽位，判定固定体型任务与超合法范围配置。
//!
//! 复用与 `mods/quest-start-area/plugin/src/quest.rs` 相同的 `sQuest` / `sMhResource` / `rQuestData`
//! 只读查找路径，全程经 `common/forge/mem.rs::mapped_integer`（`svcQueryMemory`）守卫、纯整数读取、
//! 零 VFP/NEON、零内存写入。不挂钩 `main+0x784E94`，通过轮询 `sQuest+0xD68` 发现接任务事件，
//! 与 `quest-start-area` 及其他插件 100% 无 hook 冲突。
//!
//! 逆向依据（MHGU 1.4.0，均由 `tests/test_monster_size.py` 对 `memory.bin` 复核）：
//! - `*sQuest`：`main+0x188AE38`（GOT `main+0x1838D74`），`sQuest+0xD68` 为当前已接任务 ID；
//!   `sQuest+0xA4` 为进行中任务的 `QuestData*`（`main+0x3AA178`）；
//!   `sQuest+0x12D4 + i * 0x10` 为 5 个 Boss 槽的 `spawn_id`（`main+0x3A8F1C..0x3A8F80`，匹配 `param+0x1B6`）；
//! - `*sMhResource`：`main+0x18571E8`（GOT `main+0x1838D78`）；
//! - 内存 `QuestData`（`rQuestData::get(0)` 返回，大小 `0x110`）：
//!   - `+0x08`: `quest_id (u32)`（`main+0x3ABD58`）
//!   - `+0x0C`: `quest_type (u8)`，`4` = 连续狩猎（`main+0x3ABD38`）
//!   - `+0x64 + i * 0x0E`（`i = 0..5`，每槽 14 字节，`main+0x3AA1C0..0x3AA320` 与 `0x3AAE44..0x3AAECC`）：
//!     - `+0x00`: `em_type (u16)`
//!     - `+0x02`: `sub_type (u8)`
//!     - `+0x04`: `restore_count (u8)`
//!     - `+0x0A`: `scale (u16)`
//!     - `+0x0C`: `scale_table (u8)`（`0` 或 `>= 52` 为固定体型；`1..=51` 查 `species::YURE_MASKS` 随机表）

use crate::mem;
use crate::species;

/// `main+0x188AE38`：`*sQuest` 全局指针槽。
pub const S_QUEST_PTR: u32 = 0x188AE38;
/// `main+0x18571E8`：`*sMhResource` 全局指针槽。
pub const S_MH_RESOURCE_PTR: u32 = 0x18571E8;

/// `sQuest` 内部偏移。
pub const S_QUEST_LIST_PTR: u32 = 0x24;
pub const S_QUEST_LIST_COUNT: u32 = 0x28;
/// 进行中任务的内存 `QuestData*`（任务外为 0，`main+0x3AA178`）。
pub const S_QUEST_ACTIVE_DATA: u32 = 0xA4;
pub const S_QUEST_ID: u32 = 0xD68;
/// 进行中任务 5 个 Boss 槽的 `spawn_id` 表（步长 `0x10`，`main+0x3A8F1C..0x3A8F80`）。
pub const S_QUEST_SPAWN_IDS: u32 = 0x12D4;
pub const S_QUEST_SPAWN_STRIDE: u32 = 0x10;
pub const S_QUEST_DLC_SLOTS: [u32; 4] = [0xD7E4, 0xD7E8, 0xD7EC, 0xD7F0];
pub const S_QUEST_EVENT_ARC: u32 = 0xD96C;

/// `param+0x1B6`: 怪物实体的 `spawn_id (u16)`（`main+0x684C4`、`main+0x3A61A0`）。
pub const PARAM_SPAWN_ID: u32 = 0x1B6;
/// `main+0x3A8F08`: `spawn_id <= 9999` 才属于 QuestData Boss 槽。
const MAX_BOSS_SPAWN_ID: u16 = 9999;

/// 连续狩猎重生时固定 +2%（其余怪物 +5%）的 6 只 MHX 二名（`main+0xA69A8` & `0xA6B44`）。
const HUNT_A_THON_PLUS2_EM: [u16; 6] = [0x0401, 0x0402, 0x0420, 0x042D, 0x043C, 0x0442];

/// `sMhResource` 内部偏移（`main+0x152C68`）。
pub const S_RES_COUNT: u32 = 0x40;
pub const S_RES_ARRAY: u32 = 0x4C;
const RES_CAT_QUEST: u32 = 2;
const RES_SUB_QUEST: u32 = 1;

/// `rArchive` / `rQuestData` / `QuestData` 偏移。
const R_ARCHIVE_ENTRIES: u32 = 0x64;
const R_ARCHIVE_COUNT: u32 = 0x68;
const R_QUEST_FLAGS: u32 = 0x50;
const R_QUEST_COUNT: u32 = 0x64;
const R_QUEST_ENTRIES: u32 = 0x6C;

pub const QDATA_ID: u32 = 0x08;
pub const QDATA_QUEST_TYPE: u32 = 0x0C;
pub const QDATA_BOSS_BASE: u32 = 0x64;
pub const QDATA_BOSS_STRIDE: u32 = 0x0E;
pub const QDATA_BOSS_COUNT: usize = 5;
const QDATA_READ_LEN: u32 = QDATA_BOSS_BASE + (QDATA_BOSS_COUNT as u32) * QDATA_BOSS_STRIDE; // 0xAA

const MAX_RES_SCAN: u32 = 1024;
const MAX_QUEST_SCAN: u32 = 2048;
/// `em_size_yure_data.rEmSizeYureTbl` 共有 52 张表（0..51）。
const YURE_TABLE_COUNT: u8 = 52;

/// 单个任务大型怪物槽位的体型锁定方式。
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LockKind {
    /// 走 `rEmSizeYureTbl[1..51]` 随机表（非固定体型）。
    Random,
    /// `scale_table == 0` 固定单一比例（含猛爆碎龙 ×1.4）。
    Fixed,
    /// 连续狩猎（`quest_type == 4` 且 `restore_count > 1`）固定逐波递增。
    HuntAThon,
    /// 怪物类初始化代码硬编码覆盖 `param+0x1B0`。
    Hardcoded,
}

#[derive(Clone, Copy)]
pub struct BossSlot {
    /// 原始 `QuestData` Boss 槽编号（`0..5`），用于通过 `sQuest+0x12D4` + `param+0x1B6` 精确匹配场内怪物。
    pub slot_index: u8,
    pub em_type: u16,
    pub sub_type: u8,
    pub restore_count: u8,
    pub scale_table: u8,
    pub lock_kind: LockKind,
    /// 若已锁定，表示首只（或固定）百分比；随机表时为 0。
    pub locked_pct: u16,
}

impl BossSlot {
    pub const EMPTY: Self = Self {
        slot_index: 0xFF,
        em_type: 0,
        sub_type: 0,
        restore_count: 0,
        scale_table: 0,
        lock_kind: LockKind::Random,
        locked_pct: 0,
    };

    #[inline]
    pub const fn is_locked(self) -> bool {
        !matches!(self.lock_kind, LockKind::Random)
    }

    /// 精确判断该任务槽位在原版 MHGU 1.4.0 中能否自然出现 `pct`（%）。
    pub fn can_roll_pct(self, pct: u32) -> bool {
        match self.lock_kind {
            LockKind::Hardcoded | LockKind::Fixed => pct == self.locked_pct as u32,
            LockKind::HuntAThon => {
                let step = if HUNT_A_THON_PLUS2_EM.contains(&self.em_type) { 2u32 } else { 5u32 };
                let cap = species::find(self.em_type)
                    .map(|s| s.std_max as u32)
                    .filter(|&v| v > 0)
                    .unwrap_or(100);
                let waves = (self.restore_count as u32).clamp(1, 5);
                let mut cur = self.locked_pct as u32;
                for w in 0..waves {
                    if cur == pct {
                        return true;
                    }
                    if w + 1 < waves {
                        cur = (cur + step).min(cap);
                    }
                }
                false
            }
            LockKind::Random => species::yure_contains(self.scale_table, self.em_type, self.sub_type, pct),
        }
    }

    /// 判断当前配置 `target_pct` 是否会覆盖该固定体型槽位的原生体型。
    #[inline]
    pub fn will_override(self, target_pct: Option<u32>) -> bool {
        match self.lock_kind {
            LockKind::Random => false,
            LockKind::HuntAThon => target_pct.is_some(),
            LockKind::Fixed | LockKind::Hardcoded => target_pct.is_some_and(|p| p != self.locked_pct as u32),
        }
    }

    /// 返回该随机体型槽位的可选体型摘要；固定体型槽返回 `None`。
    #[inline]
    pub fn yure_summary(self) -> Option<species::YureRangeSummary> {
        if self.is_locked() {
            return None;
        }
        species::yure_summary(self.scale_table, self.em_type, self.sub_type)
    }

    /// 判断该随机体型槽位是否存在中段缺口（如 39 号表无 `91–95%`）、特殊倍率（`×1.5`）或窄于该物种常规随机区间。
    pub fn is_restricted_random(self) -> bool {
        let Some(sum) = self.yure_summary() else {
            return false;
        };
        if sum.gap_start != 0 || sum.mult_x10 != 0 {
            return true;
        }
        let Some(info) = species::find(self.em_type) else {
            return false;
        };
        if info.is_no_crown() || info.small_gold == 0 {
            return false;
        }
        sum.min_pct > info.std_min as u16 || sum.max_pct < info.std_max as u16
    }
}

/// 从内存 `QuestData` 提取的任务级体型信息。
#[derive(Clone, Copy)]
pub struct QuestSizeInfo {
    pub quest_id: u32,
    pub records_gc: bool,
    pub boss_count: u8,
    pub bosses: [BossSlot; QDATA_BOSS_COUNT],
}

impl QuestSizeInfo {
    pub fn active_bosses(&self) -> &[BossSlot] {
        let n = (self.boss_count as usize).min(QDATA_BOSS_COUNT);
        &self.bosses[..n]
    }

    pub fn locked_count(&self) -> usize {
        self.active_bosses().iter().filter(|b| b.is_locked()).count()
    }

    pub fn restricted_random_count(&self) -> usize {
        self.active_bosses().iter().filter(|b| b.is_restricted_random()).count()
    }

    /// 优先挑出含中段缺口或倍率修饰的受限随机槽位，其次取首个窄表槽位（供菜单任务状态行展示）。
    pub fn first_restricted_random(&self) -> Option<BossSlot> {
        let mut best: Option<(u8, BossSlot)> = None;
        for &boss in self.active_bosses() {
            if !boss.is_restricted_random() {
                continue;
            }
            let prio = match boss.yure_summary() {
                Some(s) if s.gap_start != 0 => 3,
                Some(s) if s.mult_x10 != 0 => 2,
                _ => 1,
            };
            if best.is_none_or(|(bp, _)| prio > bp) {
                best = Some((prio, boss));
            }
        }
        best.map(|(_, b)| b)
    }

    /// 按精确 `slot_index`（若已知）或唯一 `em_type` 查找对应的 `BossSlot`。
    pub fn find_boss_slot(&self, slot_index: Option<u8>, em_type: u16) -> Option<BossSlot> {
        let active = self.active_bosses();
        if let Some(si) = slot_index {
            if let Some(&b) = active.iter().find(|b| b.slot_index == si && b.em_type == em_type) {
                return Some(b);
            }
        }
        let mut found: Option<BossSlot> = None;
        for &b in active {
            if b.em_type == em_type {
                if found.is_some() {
                    return None;
                }
                found = Some(b);
            }
        }
        found
    }

    /// 检查随机体型槽位是否**不能**自然抽到 `pct`；若不能，返回触发该限制的 `BossSlot`。
    /// 固定体型槽位由 `LockedQuest` 独立告警，此处返回 `None` 避免同槽重复叠加。
    pub fn check_random_slot_unavailable(&self, slot_index: Option<u8>, em_type: u16, pct: u32) -> Option<BossSlot> {
        let active = self.active_bosses();
        if let Some(si) = slot_index {
            if let Some(&b) = active.iter().find(|b| b.slot_index == si && b.em_type == em_type) {
                return (!b.is_locked() && !b.can_roll_pct(pct)).then_some(b);
            }
        }
        let mut first_random: Option<BossSlot> = None;
        for &b in active {
            if b.em_type != em_type {
                continue;
            }
            if b.is_locked() || b.can_roll_pct(pct) {
                return None;
            }
            if first_random.is_none() {
                first_random = Some(b);
            }
        }
        first_random
    }
}

/// 8 处硬编码覆盖 `param+0x1B0` 的 `(em_type, sub_type)`（详见 `docs/MONSTER_SIZE_AUDIT.md`）。
pub fn hardcoded_override_pct(em_type: u16, sub_type: u8) -> Option<u16> {
    match (em_type, sub_type) {
        (0x0004, 100) => Some(160), // 岩龙（塞尔达）
        (0x0005, 100) => Some(30),  // 铠龙（猎喵魂）
        (0x0007, 100) => Some(30),  // 角龙（USJ）
        (0x0015, 2) => Some(200),   // 桃毛兽王（猎喵斗技）
        (0x004F, 100) => Some(50),  // 夜鸟（USJ）
        (0x0052, 100) => Some(30),  // 泡狐龙（USJ）
        (0x0053, 100) => Some(20),  // 巨兽（再小也是巨兽）
        (0x0055, 100) => Some(160), // 跳狗龙王（超大狩猎委托）
        _ => None,
    }
}

/// 根据 `QuestData` 单槽字段判定该槽的体型规则与锁定状态。
pub fn classify_boss_slot(
    slot_index: u8,
    em_type: u16,
    sub_type: u8,
    restore_count: u8,
    raw_scale: u16,
    scale_table: u8,
    quest_type: u8,
) -> BossSlot {
    if let Some(pct) = hardcoded_override_pct(em_type, sub_type) {
        return BossSlot {
            slot_index,
            em_type,
            sub_type,
            restore_count,
            scale_table,
            lock_kind: LockKind::Hardcoded,
            locked_pct: pct,
        };
    }
    if scale_table == 0 || scale_table >= YURE_TABLE_COUNT {
        let mut pct = if raw_scale == 0 { 100u32 } else { raw_scale as u32 };
        // 猛爆碎龙 (0x053F) 在 main+0xF38488 固定乘以 1.4
        if em_type == 0x053F {
            pct = (pct * 140) / 100;
        }
        let kind = if quest_type == 4 && restore_count > 1 {
            LockKind::HuntAThon
        } else {
            LockKind::Fixed
        };
        return BossSlot {
            slot_index,
            em_type,
            sub_type,
            restore_count,
            scale_table,
            lock_kind: kind,
            locked_pct: pct.min(u16::MAX as u32) as u16,
        };
    }
    BossSlot {
        slot_index,
        em_type,
        sub_type,
        restore_count,
        scale_table,
        lock_kind: LockKind::Random,
        locked_pct: 0,
    }
}

/// 斗技大会/DLC挑战 (`cat==2`) 与训练任务 (`cat==3`) 不记录公会名片。
pub fn quest_records_gc(quest_id: u32) -> bool {
    let cat = (quest_id / 10_000) % 10;
    cat != 2 && cat != 3
}

/// 检查单只怪物的目标百分比是否超出其 MHGU 1.4.0 全任务合法集合
/// （含本体、国际版官方配信、15 日版联动配信、代码硬编码倍率及 9 物种中段断层校验；无冠种不计入名片越界）。
pub fn is_out_of_legal_range(em_type: u16, target_pct: u32) -> Option<(u8, u8)> {
    let info = species::find(em_type)?;
    if info.is_no_crown() || info.small_gold == 0 {
        return None;
    }
    if !info.is_globally_legal(target_pct) {
        Some((info.legal_min, info.legal_max))
    } else {
        None
    }
}

#[inline(always)]
fn read_u32(addr: u32) -> Option<u32> {
    if !mem::mapped_integer(addr, 4, false) {
        return None;
    }
    Some(unsafe { mem::rd(addr) })
}

#[inline(always)]
unsafe fn read_u16_le(addr: u32) -> u16 {
    let lo = unsafe { mem::rd8(addr) } as u16;
    let hi = unsafe { mem::rd8(addr + 1) } as u16;
    lo | (hi << 8)
}

fn quest_data_from_entries(entries: u32, expected_id: u32) -> Option<QuestSizeInfo> {
    if entries == 0 || !mem::mapped_integer(entries, QDATA_READ_LEN, false) {
        return None;
    }
    let qid = unsafe { mem::rd(entries + QDATA_ID) };
    if qid != expected_id {
        return None;
    }
    let quest_type = unsafe { mem::rd8(entries + QDATA_QUEST_TYPE) };
    let mut bosses = [BossSlot::EMPTY; QDATA_BOSS_COUNT];
    let mut boss_count = 0usize;

    for i in 0..QDATA_BOSS_COUNT {
        let base = entries + QDATA_BOSS_BASE + (i as u32) * QDATA_BOSS_STRIDE;
        let em_type = unsafe { read_u16_le(base) };
        if em_type == 0 || (em_type & 0x1000) != 0 {
            continue;
        }
        let sub_type = unsafe { mem::rd8(base + 0x02) };
        let restore_count = unsafe { mem::rd8(base + 0x04) };
        let raw_scale = unsafe { read_u16_le(base + 0x0A) };
        let scale_table = unsafe { mem::rd8(base + 0x0C) };
        bosses[boss_count] = classify_boss_slot(
            i as u8,
            em_type,
            sub_type,
            restore_count,
            raw_scale,
            scale_table,
            quest_type,
        );
        boss_count += 1;
    }

    Some(QuestSizeInfo {
        quest_id: qid,
        records_gc: quest_records_gc(qid),
        boss_count: boss_count as u8,
        bosses,
    })
}

fn quest_data_from_res(r_quest_data: u32, expected_id: u32, require_ready_flag: bool) -> Option<QuestSizeInfo> {
    if r_quest_data == 0 || !mem::mapped_integer(r_quest_data, 0x70, false) {
        return None;
    }
    if require_ready_flag && (unsafe { mem::rd8(r_quest_data + R_QUEST_FLAGS) } & 1) == 0 {
        return None;
    }
    if unsafe { mem::rd(r_quest_data + R_QUEST_COUNT) } == 0 {
        return None;
    }
    let entries = unsafe { mem::rd(r_quest_data + R_QUEST_ENTRIES) };
    quest_data_from_entries(entries, expected_id)
}

fn quest_data_from_archive(r_archive: u32, expected_id: u32) -> Option<QuestSizeInfo> {
    if r_archive == 0 || !mem::mapped_integer(r_archive, 0x6C, false) {
        return None;
    }
    let count = unsafe { mem::rd(r_archive + R_ARCHIVE_COUNT) };
    if count == 0 {
        return None;
    }
    let entries = unsafe { mem::rd(r_archive + R_ARCHIVE_ENTRIES) };
    let tail_offset = count.checked_sub(1)?.checked_mul(4)?;
    let tail_slot = entries.checked_add(tail_offset)?;
    let r_quest_data = read_u32(tail_slot)?;
    quest_data_from_res(r_quest_data, expected_id, false)
}

fn find_archive_in_mh_resource(main_base: u32, quest_id: u32) -> Option<u32> {
    let slot = main_base.checked_add(S_MH_RESOURCE_PTR)?;
    let s_res = read_u32(slot)?;
    if s_res == 0 || !mem::mapped_integer(s_res, 0x50, false) {
        return None;
    }
    let count = unsafe { mem::rd(s_res + S_RES_COUNT) }.min(MAX_RES_SCAN);
    let array = unsafe { mem::rd(s_res + S_RES_ARRAY) };
    if count == 0 || array == 0 {
        return None;
    }
    for i in 0..count {
        let entry_ptr_addr = array.checked_add(i.checked_mul(4)?)?;
        let entry = read_u32(entry_ptr_addr)?;
        if entry == 0 || !mem::mapped_integer(entry, 0x14, false) {
            continue;
        }
        let arc = unsafe { mem::rd(entry + 0x04) };
        if arc == 0 {
            continue;
        }
        let cat = unsafe { mem::rd(entry + 0x08) };
        let sub = unsafe { mem::rd(entry + 0x0C) };
        let qid = unsafe { mem::rd(entry + 0x10) };
        if cat == RES_CAT_QUEST && sub == RES_SUB_QUEST && qid == quest_id {
            return Some(arc);
        }
    }
    None
}

/// 读当前 `sQuest+0xD68`（0 表示无已接任务）。
pub fn accepted_quest_id(main_base: u32) -> u32 {
    let Some(slot) = main_base.checked_add(S_QUEST_PTR) else {
        return 0;
    };
    let Some(s_quest) = read_u32(slot) else {
        return 0;
    };
    if s_quest == 0 {
        return 0;
    }
    let Some(id_addr) = s_quest.checked_add(S_QUEST_ID) else {
        return 0;
    };
    read_u32(id_addr).unwrap_or(0)
}

/// 按 `main+0x3A8EF4` 相同逻辑，用 `param+0x1B6` (`spawn_id`) 匹配进行中任务的 `QuestData` Boss 槽 (`0..5`)。
pub fn find_boss_slot_index(main_base: u32, spawn_id: u16) -> Option<u8> {
    if spawn_id > MAX_BOSS_SPAWN_ID {
        return None;
    }
    let s_quest = read_u32(main_base.checked_add(S_QUEST_PTR)?)?;
    if s_quest == 0 {
        return None;
    }
    let active_data = read_u32(s_quest.checked_add(S_QUEST_ACTIVE_DATA)?)?;
    if active_data == 0 {
        return None;
    }
    let table_addr = s_quest.checked_add(S_QUEST_SPAWN_IDS)?;
    let table_len = (QDATA_BOSS_COUNT as u32) * S_QUEST_SPAWN_STRIDE;
    if !mem::mapped_integer(table_addr, table_len, false) {
        return None;
    }
    let needle = spawn_id as u32;
    for i in 0..QDATA_BOSS_COUNT as u32 {
        let sid = unsafe { mem::rd(table_addr + i * S_QUEST_SPAWN_STRIDE) };
        if sid == needle {
            return Some(i as u8);
        }
    }
    None
}

/// 按 `sQuest+0xA4`（任务内快路径）与 `main+0x3BA50C` + `0x39B848` 相同路径只读查找 `quest_id` 对应的 `QuestSizeInfo`。
pub fn read_quest_info(main_base: u32, quest_id: u32) -> Option<QuestSizeInfo> {
    if quest_id == 0 {
        return None;
    }
    let s_quest = read_u32(main_base.checked_add(S_QUEST_PTR)?)?;
    if s_quest == 0 {
        return None;
    }
    if let Some(active_addr) = s_quest.checked_add(S_QUEST_ACTIVE_DATA) {
        if let Some(entries) = read_u32(active_addr) {
            if let Some(info) = quest_data_from_entries(entries, quest_id) {
                return Some(info);
            }
        }
    }
    let is_event = (quest_id / 1_000_000) % 10 == 1;

    if is_event {
        for off in S_QUEST_DLC_SLOTS {
            if let Some(addr) = s_quest.checked_add(off) {
                if let Some(res) = read_u32(addr) {
                    if let Some(info) = quest_data_from_res(res, quest_id, false) {
                        return Some(info);
                    }
                }
            }
        }
        if let Some(arc_addr) = s_quest.checked_add(S_QUEST_EVENT_ARC) {
            if let Some(arc) = read_u32(arc_addr) {
                if let Some(info) = quest_data_from_archive(arc, quest_id) {
                    return Some(info);
                }
            }
        }
    } else if let Some(arc) = find_archive_in_mh_resource(main_base, quest_id) {
        if let Some(info) = quest_data_from_archive(arc, quest_id) {
            return Some(info);
        }
    }

    let list_ptr = read_u32(s_quest.checked_add(S_QUEST_LIST_PTR)?)?;
    let list_count = read_u32(s_quest.checked_add(S_QUEST_LIST_COUNT)?)? as i32;
    if list_ptr == 0 || list_count <= 0 {
        return None;
    }
    let count = (list_count as u32).min(MAX_QUEST_SCAN);
    for i in 0..count {
        let slot = list_ptr.checked_add(i.checked_mul(4)?)?;
        let res = read_u32(slot)?;
        if let Some(info) = quest_data_from_res(res, quest_id, true) {
            return Some(info);
        }
    }

    if !is_event {
        if let Some(arc_addr) = s_quest.checked_add(S_QUEST_EVENT_ARC) {
            if let Some(arc) = read_u32(arc_addr) {
                if let Some(info) = quest_data_from_archive(arc, quest_id) {
                    return Some(info);
                }
            }
        }
    }

    None
}
