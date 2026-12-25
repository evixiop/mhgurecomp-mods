//! 只读解析当前已接任务的 `QuestData`（`raw_map` 与 `area_type`）。
//!
//! 所有指针解引用之前都经 `common/forge/mem.rs::mapped_integer`（`svcQueryMemory`）校验可读性，
//! 全程纯整数指令、零 VFP/NEON、零内存写入，既可在 `accept_quest` hook（游戏线程）中调用，
//! 也可在 ImGui 绘制线程按需调用。
//!
//! 逆向依据（MHGU 1.4.0，均由 `tests/test_quest_start_area.py` 对 `memory.bin` 复核）：
//! - `sQuest` 单例指针槽：`main+0x188AE38`（GOT `main+0x1838D74`，`0x784E9C` / `0x3BA428`）
//! - `sMhResource` 单例指针槽：`main+0x18571E8`（GOT `main+0x1838D78`，`0x3BA47C`）
//! - `sQuest+0xD68`：当前已接任务 ID（`u32`，0 = 未接任务；写入于 `main+0x784EC8`）
//! - `main+0x3BA50C`（`sQuest::find_quest_res`）的三路查找顺序：
//!   1. 活动/配信任务（`(quest_id / 1_000_000) % 10 == 1`）先查 `sQuest+0xD7E4..=0xD7F0` 四槽（`0x3BA5E4`）；
//!   2. 再查 `rArchive*`：活动/配信任务取 `sQuest+0xD96C`（`0x3BA4B0`，接任务时由 `0x3BA078` 加载），
//!      常规任务扫 `sMhResource+0x4C` 数组（长度 `+0x40`，`0x152C68`）找 `(+8==2, +0xC==1, +0x10==quest_id)` 的 `+4`；
//!      从 `rArchive*` 取 `entries[count - 1]`（`+0x64` 数组、`+0x68` 长度，`0x3BA544..0x3BA558`）得 `rQuestData*`；
//!   3. 最后扫 `sQuest+0x24` 数组（长度 `+0x28`，`0x3BA56C..0x3BA5D4`）找 `(flags@+0x50 & 1) != 0` 且匹配 `quest_id` 的 `rQuestData*`。
//! - `main+0x39B848`（`rQuestData::get(0)`）：检查 `[rQuestData+0x64] > 0`，返回 `[rQuestData+0x6C]` 即 `QuestData*`。
//! - `QuestData` 字段：`+0x08` = `quest_id (u32)`，`+0x10` = `raw_map (i8)`，`+0x11` = `area_type (i8)`。

use crate::mem;

/// `main+0x188AE38`：`*sQuest` 全局指针槽。
pub const S_QUEST_PTR: u32 = 0x188AE38;
/// `main+0x18571E8`：`*sMhResource` 全局指针槽。
pub const S_MH_RESOURCE_PTR: u32 = 0x18571E8;

/// `sQuest` 内部偏移。
pub const S_QUEST_LIST_PTR: u32 = 0x24;
pub const S_QUEST_LIST_COUNT: u32 = 0x28;
pub const S_QUEST_ID: u32 = 0xD68;
pub const S_QUEST_DLC_SLOTS: [u32; 4] = [0xD7E4, 0xD7E8, 0xD7EC, 0xD7F0];
pub const S_QUEST_EVENT_ARC: u32 = 0xD96C;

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

const QDATA_ID: u32 = 0x08;
const QDATA_RAW_MAP: u32 = 0x10;
const QDATA_AREA_TYPE: u32 = 0x11;
const QDATA_HEADER_LEN: u32 = 0x14;

/// 防止异常指针导致长循环的安全上限。
const MAX_RES_SCAN: u32 = 1024;
const MAX_QUEST_SCAN: u32 = 2048;

/// 从 `QuestData` 读出的最小任务信息。
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct QuestInfo {
    pub quest_id: u32,
    pub raw_map: i8,
    pub area_type: i8,
}

impl QuestInfo {
    /// 打包进 16 位原子值：`raw_map (low 8)` | `area_type (high 8)`（与 `quest_id` 配合使用）。
    pub fn pack_meta(self) -> u32 {
        ((self.raw_map as u8) as u32) | (((self.area_type as u8) as u32) << 8)
    }

    pub fn unpack(quest_id: u32, packed_meta: u32) -> Self {
        Self {
            quest_id,
            raw_map: (packed_meta & 0xFF) as u8 as i8,
            area_type: ((packed_meta >> 8) & 0xFF) as u8 as i8,
        }
    }
}

#[inline(always)]
fn read_u32(addr: u32) -> Option<u32> {
    if !mem::mapped_integer(addr, 4, false) {
        return None;
    }
    Some(unsafe { mem::rd(addr) })
}

/// 从 `rQuestData*` 读取第 0 条 `QuestData`，并验证 `quest_id` 精确匹配。
fn quest_data_from_res(r_quest_data: u32, expected_id: u32, require_ready_flag: bool) -> Option<QuestInfo> {
    if r_quest_data == 0 {
        return None;
    }
    if !mem::mapped_integer(r_quest_data, 0x70, false) {
        return None;
    }
    if require_ready_flag && (unsafe { mem::rd8(r_quest_data + R_QUEST_FLAGS) } & 1) == 0 {
        return None;
    }
    let count = unsafe { mem::rd(r_quest_data + R_QUEST_COUNT) };
    if count == 0 {
        return None;
    }
    let entries = unsafe { mem::rd(r_quest_data + R_QUEST_ENTRIES) };
    if entries == 0 || !mem::mapped_integer(entries, QDATA_HEADER_LEN, false) {
        return None;
    }
    let qid = unsafe { mem::rd(entries + QDATA_ID) };
    if qid != expected_id {
        return None;
    }
    let raw_map = unsafe { mem::rd8(entries + QDATA_RAW_MAP) } as i8;
    let area_type = unsafe { mem::rd8(entries + QDATA_AREA_TYPE) } as i8;
    Some(QuestInfo {
        quest_id: qid,
        raw_map,
        area_type,
    })
}

/// 从 `rArchive*` 取尾部资源 `entries[count - 1]`（与 `main+0x3BA544..0x3BA558` 一致）。
fn quest_data_from_archive(r_archive: u32, expected_id: u32) -> Option<QuestInfo> {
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

/// 扫描 `sMhResource` 已加载资源表找 `(cat=2, sub=1, quest_id)`（对应 `main+0x152C68`）。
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

/// 按 `main+0x3BA50C` + `0x39B848` 相同路径只读查找 `quest_id` 对应的 `QuestInfo`。
pub fn read_quest_info(main_base: u32, quest_id: u32) -> Option<QuestInfo> {
    if quest_id == 0 {
        return None;
    }
    let s_quest = read_u32(main_base.checked_add(S_QUEST_PTR)?)?;
    if s_quest == 0 {
        return None;
    }
    let is_event = (quest_id / 1_000_000) % 10 == 1;

    // 1. 活动/配信任务 4 个预设槽（main+0x3BA5E4）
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
        // 2a. 刚接取的活动/配信任务档（sQuest+0xD96C，由 main+0x3BA078 加载）
        if let Some(arc_addr) = s_quest.checked_add(S_QUEST_EVENT_ARC) {
            if let Some(arc) = read_u32(arc_addr) {
                if let Some(info) = quest_data_from_archive(arc, quest_id) {
                    return Some(info);
                }
            }
        }
    } else {
        // 2b. 常规任务：sMhResource 中已加载的 q%07d.arc（main+0x152C68）
        if let Some(arc) = find_archive_in_mh_resource(main_base, quest_id) {
            if let Some(info) = quest_data_from_archive(arc, quest_id) {
                return Some(info);
            }
        }
    }

    // 3. sQuest+0x24 已加载任务数组（main+0x3BA56C..0x3BA5D4）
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

    // 保底：防止非典型 quest_id 落在另一路缓存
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
