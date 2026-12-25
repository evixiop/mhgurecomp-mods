//! MHGU 1.4.0 游戏内存只读快照与“自动生成全新满级装备/护石/装饰珠 + 登记组合槽”事务。
//!
//! 所有地址均为 `main+0x偏移`（与 `extracted/mhgu_1.4.0/nso/main/memory.bin` 一致），
//! 运行时通过 `forge::mem::text_addr()` 动态相加，绝不硬编码平台基址。
//!
//! 本插件不修改任何游戏代码指令、不安装代码补丁；全部写入动作经由主线程 `forge_onUpdate`
//! 在村庄/集会所安全区且 `sSavedata` 空闲时执行，并通过游戏原生 `sEquipBox::addEquip`、
//! `sItemBox::addItem` 与 `sEquipBox::getHunterMySetInfo` 完成（天然兼容 `equipment-sets-30` 扩展槽）。

use core::mem::{offset_of, size_of};
use core::ptr::{read_volatile, write_volatile};
use core::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering};

use forge::log::prelude::*;

use crate::mem;
use crate::solver::LegalCharm;

// =========================================================================
// 常量与偏移（全部经 extracted/mhgu_1.4.0/nso/main/memory.bin 核验）
// =========================================================================

pub const MYSET_SIZE: usize = 0x88;
pub const MYSET_NAME_LEN: usize = 0x2A;
pub const MAX_HUNTER_BOX_SLOTS: usize = 2000;
pub const MAX_MYSET_SCAN: usize = 240; // 兼容原版 40 与 equipment-sets-30 的 240
pub const EMPTY_BOX_IDX: u16 = 0xFFFF;
const EQUIP_ENTRY_SIZE: u32 = 0x2C;
const EQUIPBOX_HUNTER_ITEMS_OFF: u32 = 0x001C;
const PROWLER_WEAPON_TYPE: u8 = 0x0F;
const ARM_LDR_PC_M4: u32 = 0xE51F_F004;
const NEED_NEW_EQUIP_SLOTS: u8 = 6; // 每次登记固定生成 5 件全新满级防具 + 1 颗全新合法护石

// 全局单例（main+偏移，.bss 中存放指针）
pub const G_EQUIPBOX: u32 = 0x0185_6FE8;
pub const G_ITEMBOX: u32 = 0x0185_8438;
pub const G_PLAYER_MGR: u32 = 0x0188_5B58;
pub const G_QUEST: u32 = 0x0188_CA48;
pub const G_SAVEDATA_FLAGS: u32 = 0x0189_7F78;
pub const G_MSG_MGR: u32 = 0x0189_9220;
pub const G_SAVEDATA_SVC: u32 = 0x0212_0320;

// `sFlag` / `sSavedata` / `uPlayer` / `cPlEquip` 内部偏移
const SAVEDATA_FLAGS_EXPAND_A_OFF: u32 = 0x0958;
const SAVEDATA_FLAGS_EXPAND_B_OFF: u32 = 0x3614;
const SAVEDATA_SVC_BUSY_OFF: u32 = 0x0020;
const SAVEDATA_SVC_JOB_PENDING_OFF: u32 = 0x0E94;

const PLAYER_PLEQUIP_PTR_OFF: u32 = 0x13C4;
const PLEQUIP_BOX_IDX_OFF: u32 = 0x0008; // [u16; 7]: 武器/头/胸/腕/腰/脚/护石
const PLEQUIP_ARTS_OFF: u32 = 0x0240; // [u16; 3]: 3 个狩技 ID
const PLEQUIP_ARTS_SP_OFF: u32 = 0x0246; // u16: bits 0..3 为 3 个狩技 SP 标志
const PLEQUIP_WEAPON_TYPE_OFF: u32 = 0x04D4; // u8: 0x0F = 猎猫
const PLEQUIP_SEX_OFF: u32 = 0x04D8; // u8: 0 = 男, 1 = 女
const PLEQUIP_STYLE_OFF: u32 = 0x04D9; // u8: 狩猎风格 0=公会,1=强袭,2=空战,3=武士道,4=炼金,5=勇气

// 原生函数地址与前两条指令字指纹（11 处）
pub const FN_GET_PLAYER: u32 = 0x0027_6278;
pub const PROLOGUE_GET_PLAYER: [u32; 2] = [0xE92D_4010, 0xE1A0_4000];

pub const FN_IS_IN_QUEST: u32 = 0x003F_8634;
pub const PROLOGUE_IS_IN_QUEST: [u32; 2] = [0xE590_001C, 0xE240_0005];

pub const FN_IS_IN_VILLAGE: u32 = 0x003F_8678;
pub const PROLOGUE_IS_IN_VILLAGE: [u32; 2] = [0xE590_001C, 0xE240_1002];

pub const FN_EQUIP_GET_MAX_SLOTS: u32 = 0x000D_B5C4;
pub const PROLOGUE_EQUIP_GET_MAX_SLOTS: [u32; 2] = [0xE92D_4830, 0xE1A0_5000];

pub const FN_EQUIP_IS_GUNNER: u32 = 0x000D_AF44;
pub const PROLOGUE_EQUIP_IS_GUNNER: [u32; 2] = [0xE1D0_00B4, 0xE200_001F];

pub const FN_EQUIPBOX_ADD_EQUIP: u32 = 0x0014_3160;
pub const PROLOGUE_EQUIPBOX_ADD_EQUIP: [u32; 2] = [0xE92D_41F0, 0xE1A0_4002];

pub const FN_GET_HUNTER_MYSET: u32 = 0x0014_6408;
pub const PROLOGUE_GET_HUNTER_MYSET: [u32; 2] = [0xE081_2201, 0xE351_0028];

pub const FN_ITEMBOX_GET_COUNT: u32 = 0x0019_9048;
pub const PROLOGUE_ITEMBOX_GET_COUNT: [u32; 2] = [0xE92D_4FF0, 0xE24D_D004];

pub const FN_ITEMBOX_ADD_ITEM: u32 = 0x0019_90DC;
pub const PROLOGUE_ITEMBOX_ADD_ITEM: [u32; 2] = [0xE92D_4FF0, 0xE24D_D014];

pub const FN_GET_MSG: u32 = 0x0055_BC4C;
pub const PROLOGUE_GET_MSG: [u32; 2] = [0xE590_005C, 0xE590_0000];

pub const FN_SNPRINTF: u32 = 0x0054_FA40;
pub const PROLOGUE_SNPRINTF: [u32; 2] = [0xE24D_D004, 0xE92D_4800];

const MSG_COMMON_TABLE: u32 = 1;
const MSG_ID_DEFAULT_SET_FMT: u32 = 0x85; // "设置%02d" / "Set %02d"
const MSG_ID_EMPTY_NAME: u32 = 0x94; // "---"

// =========================================================================
// 结构体布局（与内存逐字节对齐）
// =========================================================================

/// `cEquipData`（`0x2C` = 44 字节），与 `0x0DABA4` / `0x0DADF0` / `0x14BBA8` 逐字节一致。
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct RawEquipData {
    pub vtable: u32,
    /// bits 0..5 = `equip_type` (1..5=防具, 6=护石, 7..21=武器)；
    /// bits 5..10 = `level` (0-based，满级 = `max_level_0based`)；
    /// bits 10..15 = 幻化等级 (0)；bit 15 = 保留位。
    pub field4: u16,
    /// 防具: `armorSeriesData` 索引 (`1..1286`)；护石: `amuletData` 索引 (`1..10`)。
    pub equip_id: u16,
    pub transmog_id: u16,
    pub deco: [u16; 3],
    /// 护石专用字节：`[0]=s1`, `[1]=s2`, `[2]=p1 as u8`, `[3]=p2 as u8`,
    /// `[4]=slots`, `[6..8]=(0x0161 + tier) as u16 LE`。防具全 0。
    pub extra: [u8; 24],
    pub skill_cache: u32,
}

const _: () = assert!(size_of::<RawEquipData>() == EQUIP_ENTRY_SIZE as usize);
const _: () = assert!(offset_of!(RawEquipData, field4) == 0x04);
const _: () = assert!(offset_of!(RawEquipData, equip_id) == 0x06);
const _: () = assert!(offset_of!(RawEquipData, deco) == 0x0A);
const _: () = assert!(offset_of!(RawEquipData, extra) == 0x10);
const _: () = assert!(offset_of!(RawEquipData, skill_cache) == 0x28);

impl RawEquipData {
    pub const fn zeroed() -> Self {
        Self {
            vtable: 0,
            field4: 0,
            equip_id: 0,
            transmog_id: 0,
            deco: [0; 3],
            extra: [0; 24],
            skill_cache: 0,
        }
    }

    pub const fn make_armor(part: u8, series_id: u16, max_level_0based: u8) -> Self {
        let mut e = Self::zeroed();
        let ty = ((part + 1) as u16) & 0x1F;
        let lv = (max_level_0based as u16) & 0x1F;
        e.field4 = ty | (lv << 5);
        e.equip_id = series_id;
        e
    }

    pub const fn make_charm(charm: LegalCharm) -> Self {
        let mut e = Self::zeroed();
        e.field4 = 6; // equip_type = 6 (Talisman)
        e.equip_id = charm.amulet_id as u16;
        e.extra[0] = charm.s1;
        e.extra[1] = charm.s2;
        e.extra[2] = charm.p1 as u8;
        e.extra[3] = charm.p2 as u8;
        e.extra[4] = charm.slots;
        let appraisal_item = 0x0161u16.wrapping_add(charm.tier as u16);
        let b = appraisal_item.to_le_bytes();
        e.extra[6] = b[0];
        e.extra[7] = b[1];
        e
    }
}

/// 猎人装备组合条目结构体（`0x88` = 136 字节，与 `equipment-sets-30` 逐字节一致）。
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct HunterMySetInfo {
    pub name: [u8; MYSET_NAME_LEN],
    pub equip_box_index: [u16; 7],
    pub equip_deco: [[u16; 3]; 7],
    pub _pad62: [u8; 2],
    pub armor_colors: [u32; 5],
    pub color_flags: [u8; 5],
    pub default_color_flags: [u8; 5],
    pub style: u8,
    pub special_arts: [u8; 3],
    pub arts_extra: u8,
    pub _pad87: u8,
}

const _: () = assert!(size_of::<HunterMySetInfo>() == MYSET_SIZE);
const _: () = assert!(offset_of!(HunterMySetInfo, equip_box_index) == 0x2A);
const _: () = assert!(offset_of!(HunterMySetInfo, equip_deco) == 0x38);
const _: () = assert!(offset_of!(HunterMySetInfo, default_color_flags) == 0x7D);
const _: () = assert!(offset_of!(HunterMySetInfo, style) == 0x82);
const _: () = assert!(offset_of!(HunterMySetInfo, special_arts) == 0x83);
const _: () = assert!(offset_of!(HunterMySetInfo, arts_extra) == 0x86);

/// 当前猎人运行态快照（由 `forge_onUpdate` 定期采集，UI 只读展示）。
#[derive(Clone, Copy)]
pub struct HunterSnapshot {
    pub valid: bool,
    /// 已读取存档并进入游戏（村庄/集会所或任务中；标题画面/选档界面为 `false`）。
    pub save_loaded: bool,
    pub in_village: bool,
    pub in_quest: bool,
    pub is_prowler: bool,
    pub is_female: bool,
    pub is_gunner: bool,
    pub weapon_box_idx: u16,
    pub weapon_slots: u8,
    pub style: u8,
    pub special_arts: [u8; 3],
    pub arts_extra: u8,
    pub box_capacity: u16,
    pub box_free: u16,
    pub myset_total: u16,
    pub myset_used: u16,
    pub first_empty_myset: Option<u16>,
    /// 当组合槽已满且用户挑选覆盖槽位时，该目标槽当前的名称快照（UTF-8 NUL 结尾）。
    pub overwrite_preview_slot: u16,
    pub overwrite_preview_name: [u8; MYSET_NAME_LEN],
}

impl HunterSnapshot {
    pub const fn invalid() -> Self {
        Self {
            valid: false,
            save_loaded: false,
            in_village: false,
            in_quest: false,
            is_prowler: false,
            is_female: false,
            is_gunner: false,
            weapon_box_idx: EMPTY_BOX_IDX,
            weapon_slots: 0,
            style: 0,
            special_arts: [0; 3],
            arts_extra: 0,
            box_capacity: 0,
            box_free: 0,
            myset_total: 0,
            myset_used: 0,
            first_empty_myset: None,
            overwrite_preview_slot: 0,
            overwrite_preview_name: [0; MYSET_NAME_LEN],
        }
    }

    pub fn overwrite_preview_str(&self) -> &str {
        let end = self
            .overwrite_preview_name
            .iter()
            .position(|&b| b == 0)
            .unwrap_or(MYSET_NAME_LEN);
        core::str::from_utf8(&self.overwrite_preview_name[..end]).unwrap_or("")
    }
}

/// 跨线程（UI → `forge_onUpdate` 主线程）传递的纯值一键登记请求（零堆引用、零锁）。
#[derive(Clone, Copy)]
pub struct RegisterRequest {
    /// 5 件防具的 `(series_id, max_level_0based)`（下标 0..5 = 头/胸/腕/腰/脚）。
    pub armors: [(u16, u8); 5],
    pub charm: LegalCharm,
    pub decos: [[u16; 3]; 7],
    pub deco_counts: [u8; 7],
    /// 本套方案实际在武器上镶嵌装饰珠所需的孔数（`0..=3`）。
    pub need_weapon_slots: u8,
    pub want_gunner: bool,
    /// `None` = 自动查找首个空位组合槽；`Some(idx)` = 覆盖指定槽位（仅当 `allow_overwrite` 为真）。
    pub target_slot: Option<u16>,
    pub allow_overwrite: bool,
    /// 自定义组合名称（UTF-8 NUL 结尾；为空或 `"---"` 时回退游戏默认编号名）。
    pub custom_name: [u8; MYSET_NAME_LEN],
}

impl RegisterRequest {
    pub const fn empty() -> Self {
        Self {
            armors: [(0, 0); 5],
            charm: LegalCharm {
                tier: 0,
                amulet_id: 0,
                s1: 0,
                p1: 0,
                s2: 0,
                p2: 0,
                slots: 0,
            },
            decos: [[0; 3]; 7],
            deco_counts: [0; 7],
            need_weapon_slots: 0,
            want_gunner: false,
            target_slot: None,
            allow_overwrite: false,
            custom_name: [0; MYSET_NAME_LEN],
        }
    }
}

/// 一键登记结果。
#[derive(Clone, Copy)]
pub enum RegisterOutcome {
    None,
    Ok {
        /// 1-based 组合槽编号（如 `1..=240`）。
        slot_1based: u16,
        overwritten: bool,
        armors_created: u8,
        charm_created: bool,
        decos_added: u16,
    },
    ErrVersionMismatch,
    ErrNotInVillage,
    ErrProwler,
    ErrSavedataBusy,
    ErrNoEmptyMySet,
    ErrBoxFull {
        need: u8,
        free: u16,
    },
    ErrWeaponClassChanged,
    ErrWeaponSlotsInsufficient {
        need: u8,
        have: u8,
    },
    ErrAddEquipFailed,
    ErrAddDecoFailed,
    ErrGameNotReady,
}

// =========================================================================
// 线程间无锁邮箱（UI 渲染线程 <-> 游戏主线程 forge_onUpdate）
// =========================================================================

const REQ_IDLE: u8 = 0;
const REQ_PENDING: u8 = 1;
const REQ_DONE: u8 = 2;

static REQ_STATE: AtomicU8 = AtomicU8::new(REQ_IDLE);
static mut PENDING_REQ: RegisterRequest = RegisterRequest::empty();
static mut LAST_OUTCOME: RegisterOutcome = RegisterOutcome::None;

static SNAP_SEQ: AtomicU32 = AtomicU32::new(0);
static mut SHARED_SNAP: HunterSnapshot = HunterSnapshot::invalid();
static SAMPLE_TICK: AtomicU32 = AtomicU32::new(0);
static OVERWRITE_PREVIEW_IDX: AtomicU32 = AtomicU32::new(0);

/// UI 线程设置想预览原名的目标覆盖槽下标（0-based）。
pub fn set_overwrite_preview_slot(idx: u16) {
    let prev = OVERWRITE_PREVIEW_IDX.swap(idx as u32, Ordering::Relaxed);
    if prev != idx as u32 {
        request_immediate_sample();
    }
}

/// UI 线程提交一键登记请求；若前一次请求仍在处理则返回 `false`。
pub fn submit_register(req: RegisterRequest) -> bool {
    if REQ_STATE.load(Ordering::Acquire) == REQ_PENDING {
        return false;
    }
    unsafe { PENDING_REQ = req };
    REQ_STATE.store(REQ_PENDING, Ordering::Release);
    true
}

/// UI 线程查询登记请求是否已完成；完成时消费并返回结果。
pub fn take_register_outcome() -> Option<RegisterOutcome> {
    if REQ_STATE.load(Ordering::Acquire) != REQ_DONE {
        return None;
    }
    let out = unsafe { LAST_OUTCOME };
    REQ_STATE.store(REQ_IDLE, Ordering::Release);
    Some(out)
}

pub fn register_busy() -> bool {
    REQ_STATE.load(Ordering::Acquire) == REQ_PENDING
}

/// UI 线程无锁读取最新的猎人快照（seq-lock 读）。
pub fn read_hunter_snapshot() -> HunterSnapshot {
    for _ in 0..4 {
        let s1 = SNAP_SEQ.load(Ordering::Acquire);
        if (s1 & 1) != 0 {
            continue;
        }
        let copy = unsafe { SHARED_SNAP };
        let s2 = SNAP_SEQ.load(Ordering::Acquire);
        if s1 == s2 {
            return copy;
        }
    }
    HunterSnapshot::invalid()
}

fn publish_snapshot(snap: HunterSnapshot) {
    let seq = SNAP_SEQ.load(Ordering::Relaxed);
    SNAP_SEQ.store(seq.wrapping_add(1), Ordering::Release);
    unsafe { SHARED_SNAP = snap };
    SNAP_SEQ.store(seq.wrapping_add(2), Ordering::Release);
}

/// 由 `forge_onUpdate`（游戏主线程）调用：处理一键登记请求，并在菜单/窗口活跃时定期采样猎人状态。
pub fn tick_main_thread(active: bool) {
    if REQ_STATE.load(Ordering::Acquire) == REQ_PENDING {
        let req = unsafe { PENDING_REQ };
        let out = execute_register(&req);
        unsafe { LAST_OUTCOME = out };
        publish_snapshot(sample_hunter());
        REQ_STATE.store(REQ_DONE, Ordering::Release);
        return;
    }
    if !active {
        return;
    }
    let tick = SAMPLE_TICK.fetch_add(1, Ordering::Relaxed);
    if tick % 15 == 0 {
        publish_snapshot(sample_hunter());
    }
}

/// 强制下一帧在主线程立即刷新快照（例如刚打开 Forge 菜单或切换覆盖目标槽时）。
pub fn request_immediate_sample() {
    SAMPLE_TICK.store(0, Ordering::Relaxed);
}

// =========================================================================
// 基址、版本校验与内存安全访问
// =========================================================================

static BASE: AtomicU32 = AtomicU32::new(0);
static FNS_VERIFIED: AtomicBool = AtomicBool::new(false);

pub fn init(base: u32) -> bool {
    BASE.store(base, Ordering::Relaxed);
    let checks: [(u32, [u32; 2], bool); 11] = [
        (FN_GET_PLAYER, PROLOGUE_GET_PLAYER, false),
        (FN_IS_IN_QUEST, PROLOGUE_IS_IN_QUEST, false),
        (FN_IS_IN_VILLAGE, PROLOGUE_IS_IN_VILLAGE, false),
        (FN_EQUIP_GET_MAX_SLOTS, PROLOGUE_EQUIP_GET_MAX_SLOTS, false),
        (FN_EQUIP_IS_GUNNER, PROLOGUE_EQUIP_IS_GUNNER, false),
        (FN_EQUIPBOX_ADD_EQUIP, PROLOGUE_EQUIPBOX_ADD_EQUIP, false),
        (FN_GET_HUNTER_MYSET, PROLOGUE_GET_HUNTER_MYSET, true),
        (FN_ITEMBOX_GET_COUNT, PROLOGUE_ITEMBOX_GET_COUNT, false),
        (FN_ITEMBOX_ADD_ITEM, PROLOGUE_ITEMBOX_ADD_ITEM, false),
        (FN_GET_MSG, PROLOGUE_GET_MSG, false),
        (FN_SNPRINTF, PROLOGUE_SNPRINTF, false),
    ];
    let mut ok = true;
    for (off, exp, allow_hooked) in checks {
        let w0 = read_u32_safe(addr(off)).unwrap_or(0);
        let w1 = read_u32_safe(addr(off.wrapping_add(4))).unwrap_or(0);
        let matched = (w0 == exp[0] && w1 == exp[1]) || (allow_hooked && w0 == ARM_LDR_PC_M4);
        if !matched {
            warn!(
                "[armor_set_builder] main+{:x} prologue {:08x} {:08x}, expected {:08x} {:08x}",
                off, w0, w1, exp[0], exp[1]
            );
            ok = false;
        }
    }
    FNS_VERIFIED.store(ok, Ordering::Relaxed);
    ok
}

pub fn fns_verified() -> bool {
    FNS_VERIFIED.load(Ordering::Relaxed)
}

#[inline]
pub fn addr(offset: u32) -> u32 {
    BASE.load(Ordering::Relaxed).wrapping_add(offset)
}

#[inline]
fn read_u32_safe(a: u32) -> Option<u32> {
    if a == 0 || !mem::mapped(a, 4, false) {
        return None;
    }
    Some(unsafe { mem::rd(a) })
}

#[inline]
fn read_u16_safe(a: u32) -> Option<u16> {
    if a == 0 || !mem::mapped(a, 2, false) {
        return None;
    }
    Some(unsafe { read_volatile(a as *const u16) })
}

#[inline]
fn read_u8_safe(a: u32) -> Option<u8> {
    if a == 0 || !mem::mapped(a, 1, false) {
        return None;
    }
    Some(unsafe { mem::rd8(a) })
}

#[inline]
fn singleton(offset: u32, check_len: u32, write: bool) -> Option<u32> {
    let p = read_u32_safe(addr(offset))?;
    if p == 0 || !mem::mapped(p, check_len, write) {
        return None;
    }
    Some(p)
}

/// `sSavedata` 异步读写是否完全空闲。
pub fn savedata_service_idle() -> bool {
    let Some(svc) = read_u32_safe(addr(G_SAVEDATA_SVC)) else {
        return false;
    };
    if svc == 0 {
        return false;
    }
    let Some(busy) = read_u32_safe(svc.wrapping_add(SAVEDATA_SVC_BUSY_OFF)) else {
        return false;
    };
    let Some(pending) = read_u32_safe(svc.wrapping_add(SAVEDATA_SVC_JOB_PENDING_OFF)) else {
        return false;
    };
    busy == 0 && pending == 0
}

/// 查询当前猎人装备箱容量（`1000..=2000`）。
pub fn hunter_box_capacity() -> usize {
    let Some(flags) = read_u32_safe(addr(G_SAVEDATA_FLAGS)) else {
        return 1000;
    };
    let Some(a) = read_u32_safe(flags.wrapping_add(SAVEDATA_FLAGS_EXPAND_A_OFF)) else {
        return 1000;
    };
    let Some(b) = read_u32_safe(flags.wrapping_add(SAVEDATA_FLAGS_EXPAND_B_OFF)) else {
        return 1000;
    };
    let exp = ((a >> 21) & 1)
        + ((a >> 22) & 1)
        + (b & 1)
        + ((b >> 1) & 1)
        + ((b >> 2) & 1);
    (1000usize.saturating_add((exp as usize) * 200)).min(MAX_HUNTER_BOX_SLOTS)
}

#[inline]
fn box_slot_addr(equip_box: u32, idx: usize) -> u32 {
    equip_box
        .wrapping_add(EQUIPBOX_HUNTER_ITEMS_OFF)
        .wrapping_add((idx as u32).wrapping_mul(EQUIP_ENTRY_SIZE))
}

fn get_hunter_myset_ptr(equip_box: u32, idx: usize) -> Option<*mut HunterMySetInfo> {
    if !fns_verified() {
        return None;
    }
    let f: unsafe extern "C" fn(u32, u32) -> *mut HunterMySetInfo =
        unsafe { core::mem::transmute(addr(FN_GET_HUNTER_MYSET) as usize) };
    let ptr = unsafe { f(equip_box, idx as u32) };
    if ptr.is_null() || !mem::mapped(ptr as u32, MYSET_SIZE as u32, true) {
        return None;
    }
    Some(ptr)
}

fn get_common_msg_ptr(msg_id: u32) -> Option<*const u8> {
    let mgr = singleton(G_MSG_MGR, 0x60, false)?;
    let f_msg: unsafe extern "C" fn(u32, u32, u32) -> *const u8 =
        unsafe { core::mem::transmute(addr(FN_GET_MSG) as usize) };
    let ptr = unsafe { f_msg(mgr, MSG_COMMON_TABLE, msg_id) };
    if ptr.is_null() || !mem::mapped(ptr as u32, 1, false) {
        return None;
    }
    Some(ptr)
}

fn cstr_eq_bytes(buf: &[u8; MYSET_NAME_LEN], sentinel: &[u8]) -> bool {
    if sentinel.len() >= MYSET_NAME_LEN {
        return false;
    }
    for i in 0..sentinel.len() {
        if buf[i] != sentinel[i] {
            return false;
        }
    }
    buf[sentinel.len()] == 0
}

/// 名称是否为未登记占位名（空串、`---` 或当前语言 `CommonMsg[0x94]`）。
fn is_empty_myset_name(buf: &[u8; MYSET_NAME_LEN]) -> bool {
    if buf[0] == 0 || cstr_eq_bytes(buf, b"---") {
        return true;
    }
    let Some(ptr) = get_common_msg_ptr(MSG_ID_EMPTY_NAME) else {
        return false;
    };
    for i in 0..MYSET_NAME_LEN {
        let p = (ptr as u32).wrapping_add(i as u32);
        if !mem::mapped(p, 1, false) {
            return false;
        }
        let b = unsafe { mem::rd8(p) };
        if buf[i] != b {
            return false;
        }
        if b == 0 {
            return true;
        }
    }
    false
}

/// 直接检查 `HunterMySetInfo` 结构体本身是否为空位（7 件装备全 `0xFFFF` 且名称为空/`---`）。
///
/// 相比调用 `FN_HAS_ANY_EQUIP`/`FN_IS_MYSET_REG`（它们接受 3 参数 `(box, is_otomo, idx)`），
/// 直接读取 `getHunterMySetInfo` 返回的条目既零参数偏差，又天然同时支持原版 40 槽与 `equipment-sets-30` 240 槽。
fn is_myset_entry_empty(ptr: *const HunterMySetInfo) -> bool {
    let entry = unsafe { &*ptr };
    for &box_idx in &entry.equip_box_index {
        if box_idx != EMPTY_BOX_IDX {
            return false;
        }
    }
    is_empty_myset_name(&entry.name)
}

fn copy_myset_name(ptr: *const HunterMySetInfo) -> [u8; MYSET_NAME_LEN] {
    let mut out = [0u8; MYSET_NAME_LEN];
    let src = unsafe { &(*ptr).name };
    for i in 0..(MYSET_NAME_LEN - 1) {
        out[i] = src[i];
        if out[i] == 0 {
            break;
        }
    }
    out[MYSET_NAME_LEN - 1] = 0;
    out
}

/// 采集当前猎人的装备/性别/风格/武器孔/村庄状态与空组合槽快照（必须在游戏主线程调用）。
pub fn sample_hunter() -> HunterSnapshot {
    let mut snap = HunterSnapshot::invalid();
    if !fns_verified() {
        return snap;
    }
    let Some(q) = singleton(G_QUEST, 0x40, false) else {
        return snap;
    };
    let f_quest: unsafe extern "C" fn(u32) -> u32 =
        unsafe { core::mem::transmute(addr(FN_IS_IN_QUEST) as usize) };
    let f_vil: unsafe extern "C" fn(u32) -> u32 =
        unsafe { core::mem::transmute(addr(FN_IS_IN_VILLAGE) as usize) };
    snap.in_quest = unsafe { f_quest(q) == 1 };
    snap.in_village = unsafe { f_vil(q) == 1 };

    // 未进入村庄/集会所且未进入任务（标题画面、选档界面、过场读档）一律视为未读取存档
    if !snap.in_village && !snap.in_quest {
        return snap;
    }

    let Some(pmgr) = singleton(G_PLAYER_MGR, 0x40, false) else {
        return snap;
    };
    let f_pl: unsafe extern "C" fn(u32) -> u32 =
        unsafe { core::mem::transmute(addr(FN_GET_PLAYER) as usize) };
    let player = unsafe { f_pl(pmgr) };
    if player == 0 || !mem::mapped(player, 0x1400, false) {
        return snap;
    }
    let Some(pl_equip) = read_u32_safe(player.wrapping_add(PLAYER_PLEQUIP_PTR_OFF)) else {
        return snap;
    };
    if pl_equip == 0 || !mem::mapped(pl_equip, 0x520, false) {
        return snap;
    }

    let Some(wtype) = read_u8_safe(pl_equip.wrapping_add(PLEQUIP_WEAPON_TYPE_OFF)) else {
        return snap;
    };
    snap.is_prowler = wtype == PROWLER_WEAPON_TYPE;
    snap.is_female = read_u8_safe(pl_equip.wrapping_add(PLEQUIP_SEX_OFF)).unwrap_or(0) != 0;
    snap.style = read_u8_safe(pl_equip.wrapping_add(PLEQUIP_STYLE_OFF)).unwrap_or(0);
    for i in 0..3 {
        let art = read_u16_safe(pl_equip.wrapping_add(PLEQUIP_ARTS_OFF + (i as u32) * 2)).unwrap_or(0);
        snap.special_arts[i] = art as u8;
    }
    let sp_mask = read_u16_safe(pl_equip.wrapping_add(PLEQUIP_ARTS_SP_OFF)).unwrap_or(0);
    snap.arts_extra = (sp_mask & 0x7) as u8;
    snap.weapon_box_idx = read_u16_safe(pl_equip.wrapping_add(PLEQUIP_BOX_IDX_OFF)).unwrap_or(EMPTY_BOX_IDX);

    let Some(ebox) = singleton(G_EQUIPBOX, 0x15800, false) else {
        return snap;
    };
    let cap = hunter_box_capacity();
    snap.box_capacity = cap as u16;

    // 统计装备箱空位并读取当前手持武器的剑/枪与孔数
    let mut free_cnt: u16 = 0;
    for idx in 0..cap {
        let sa = box_slot_addr(ebox, idx);
        let f4 = unsafe { read_volatile((sa + 4) as *const u16) };
        if (f4 & 0x1F) == 0 {
            free_cnt = free_cnt.saturating_add(1);
        }
    }
    snap.box_free = free_cnt;

    if !snap.is_prowler && snap.weapon_box_idx != EMPTY_BOX_IDX && (snap.weapon_box_idx as usize) < cap {
        let wa = box_slot_addr(ebox, snap.weapon_box_idx as usize);
        let f_gun: unsafe extern "C" fn(u32) -> u32 =
            unsafe { core::mem::transmute(addr(FN_EQUIP_IS_GUNNER) as usize) };
        let f_slots: unsafe extern "C" fn(u32) -> u32 =
            unsafe { core::mem::transmute(addr(FN_EQUIP_GET_MAX_SLOTS) as usize) };
        snap.is_gunner = unsafe { f_gun(wa) != 0 };
        snap.weapon_slots = (unsafe { f_slots(wa) } as u8).min(3);
    }

    // 扫描全部可用装备组合槽（通过原生 getHunterMySetInfo，自动适配原版 40 / 扩展 240）
    let mut total: u16 = 0;
    let mut used: u16 = 0;
    let mut first_empty: Option<u16> = None;
    for idx in 0..MAX_MYSET_SCAN {
        let Some(ptr) = get_hunter_myset_ptr(ebox, idx) else {
            break;
        };
        total += 1;
        if is_myset_entry_empty(ptr) {
            if first_empty.is_none() {
                first_empty = Some(idx as u16);
            }
        } else {
            used += 1;
        }
    }
    snap.myset_total = total;
    snap.myset_used = used;
    snap.first_empty_myset = first_empty;

    // 同步读取当前覆盖预览槽的名称（无空位时给用户展示将被覆盖的组合名）
    if total > 0 {
        let want = (OVERWRITE_PREVIEW_IDX.load(Ordering::Relaxed) as u16).min(total - 1);
        snap.overwrite_preview_slot = want;
        if let Some(ptr) = get_hunter_myset_ptr(ebox, want as usize) {
            snap.overwrite_preview_name = copy_myset_name(ptr);
        }
    }

    snap.valid = true;
    snap.save_loaded = true;
    snap
}

fn format_default_set_name(dst: &mut [u8; MYSET_NAME_LEN], set_num_1based: u32) {
    for b in dst.iter_mut() {
        *b = 0;
    }
    if let Some(fmt_ptr) = get_common_msg_ptr(MSG_ID_DEFAULT_SET_FMT) {
        let f_sn: unsafe extern "C" fn(*mut u8, u32, *const u8, u32) -> i32 =
            unsafe { core::mem::transmute(addr(FN_SNPRINTF) as usize) };
        unsafe {
            f_sn(dst.as_mut_ptr(), MYSET_NAME_LEN as u32, fmt_ptr, set_num_1based);
        }
        dst[MYSET_NAME_LEN - 1] = 0;
        return;
    }
    let prefix = b"Set ";
    dst[..prefix.len()].copy_from_slice(prefix);
    let mut pos = prefix.len();
    let mut n = set_num_1based;
    let mut digs = [0u8; 8];
    let mut len = 0usize;
    if n == 0 {
        digs[0] = b'0';
        len = 1;
    } else {
        while n > 0 && len < digs.len() {
            digs[len] = b'0' + (n % 10) as u8;
            n /= 10;
            len += 1;
        }
    }
    if len == 1 && pos < MYSET_NAME_LEN - 2 {
        dst[pos] = b'0';
        pos += 1;
    }
    while len > 0 && pos < MYSET_NAME_LEN - 1 {
        len -= 1;
        dst[pos] = digs[len];
        pos += 1;
    }
    dst[pos] = 0;
}

/// 填充目标组合名：若玩家输入了有效的非空自定义名称（且非 `"---"`）则按 UTF-8 字符边界安全拷贝；
/// 否则使用游戏默认编号名（如 `"设置05"` / `"Set 05"`）。
fn apply_myset_name(dst: &mut [u8; MYSET_NAME_LEN], custom: &[u8; MYSET_NAME_LEN], set_num_1based: u32) {
    let end = custom.iter().position(|&b| b == 0).unwrap_or(MYSET_NAME_LEN);
    let raw_str = core::str::from_utf8(&custom[..end]).unwrap_or("").trim();
    if raw_str.is_empty() || raw_str == "---" {
        format_default_set_name(dst, set_num_1based);
        return;
    }
    let mut len = raw_str.len().min(MYSET_NAME_LEN - 1);
    while len > 0 && !raw_str.is_char_boundary(len) {
        len -= 1;
    }
    if len == 0 {
        format_default_set_name(dst, set_num_1based);
        return;
    }
    for b in dst.iter_mut() {
        *b = 0;
    }
    dst[..len].copy_from_slice(&raw_str.as_bytes()[..len]);
    dst[MYSET_NAME_LEN - 1] = 0;
}

/// 一键原子登记配装到组合槽（必须在游戏主线程 `forge_onUpdate` 执行）。
///
/// 流程：
/// 1. 核验存档已加载、在村庄/集会所安全区、非猎猫、存储空闲、当前武器满足剑/枪与孔数；
/// 2. 决定目标组合槽：优先自动选择首个空位；仅当无空位且 `req.allow_overwrite` 为真时允许覆盖指定槽位；
/// 3. 核验装备箱剩余空位 >= 6，始终生成 **5 件全新满级防具 + 1 颗全新合法护石**（不复用已有装备）；
/// 4. 核对道具箱 `sItemBox` 内未镶嵌装饰珠数量，不足部分通过 `sItemBox::addItem` 补足独立珠子库存；
/// 5. 写入目标 `HunterMySetInfo`（支持自定义组合名称，沿用玩家当前武器、风格、狩技）。
pub fn execute_register(req: &RegisterRequest) -> RegisterOutcome {
    if !fns_verified() {
        return RegisterOutcome::ErrVersionMismatch;
    }
    if !savedata_service_idle() {
        return RegisterOutcome::ErrSavedataBusy;
    }
    let snap = sample_hunter();
    if !snap.save_loaded {
        return RegisterOutcome::ErrGameNotReady;
    }
    if snap.in_quest || !snap.in_village {
        return RegisterOutcome::ErrNotInVillage;
    }
    if snap.is_prowler {
        return RegisterOutcome::ErrProwler;
    }
    if snap.is_gunner != req.want_gunner {
        return RegisterOutcome::ErrWeaponClassChanged;
    }
    if snap.weapon_slots < req.need_weapon_slots {
        return RegisterOutcome::ErrWeaponSlotsInsufficient {
            need: req.need_weapon_slots,
            have: snap.weapon_slots,
        };
    }
    let Some(ebox) = singleton(G_EQUIPBOX, 0x15800, true) else {
        return RegisterOutcome::ErrGameNotReady;
    };
    let Some(ibox) = singleton(G_ITEMBOX, 0x2400, true) else {
        return RegisterOutcome::ErrGameNotReady;
    };
    let cap = snap.box_capacity as usize;

    // 1. 解析目标组合槽（有空位优先自动选空位；无空位且允许覆盖时使用指定目标槽）
    let (myset_idx, overwritten) = if let Some(empty_idx) = snap.first_empty_myset {
        if req.allow_overwrite {
            if let Some(ov_idx) = req.target_slot {
                if ov_idx < snap.myset_total {
                    (ov_idx, true)
                } else {
                    (empty_idx, false)
                }
            } else {
                (empty_idx, false)
            }
        } else {
            (empty_idx, false)
        }
    } else if req.allow_overwrite {
        let Some(ov_idx) = req.target_slot else {
            return RegisterOutcome::ErrNoEmptyMySet;
        };
        if ov_idx >= snap.myset_total {
            return RegisterOutcome::ErrNoEmptyMySet;
        }
        (ov_idx, true)
    } else {
        return RegisterOutcome::ErrNoEmptyMySet;
    };

    let Some(myset_ptr) = get_hunter_myset_ptr(ebox, myset_idx as usize) else {
        return RegisterOutcome::ErrNoEmptyMySet;
    };

    // 2. 始终生成全新 5 件满级防具 + 1 颗合法护石：事前核验装备箱至少有 6 个空槽
    if snap.box_free < NEED_NEW_EQUIP_SLOTS as u16 {
        return RegisterOutcome::ErrBoxFull {
            need: NEED_NEW_EQUIP_SLOTS,
            free: snap.box_free,
        };
    }

    let f_add_equip: unsafe extern "C" fn(u32, u32, *const RawEquipData) -> u16 =
        unsafe { core::mem::transmute(addr(FN_EQUIPBOX_ADD_EQUIP) as usize) };

    let mut armor_box_ids = [EMPTY_BOX_IDX; 5];
    for p in 0..5 {
        let (sid, max_lv) = req.armors[p];
        if sid == 0 {
            return RegisterOutcome::ErrAddEquipFailed;
        }
        let raw = RawEquipData::make_armor(p as u8, sid, max_lv);
        let idx = unsafe { f_add_equip(ebox, 0, &raw as *const RawEquipData) };
        if idx == EMPTY_BOX_IDX || (idx as usize) >= cap {
            warn!("[armor_set_builder] addEquip failed for armor part={} sid={}", p, sid);
            return RegisterOutcome::ErrAddEquipFailed;
        }
        armor_box_ids[p] = idx;
    }

    let raw_charm = RawEquipData::make_charm(req.charm);
    let charm_box_idx = unsafe { f_add_equip(ebox, 0, &raw_charm as *const RawEquipData) };
    if charm_box_idx == EMPTY_BOX_IDX || (charm_box_idx as usize) >= cap {
        warn!("[armor_set_builder] addEquip failed for charm aid={}", req.charm.amulet_id);
        return RegisterOutcome::ErrAddEquipFailed;
    }

    // 3. 补足道具箱中本套所需的独立未镶嵌装饰珠（不拆已有装备上的珠子）
    let mut need_decos: [(u16, u16); 21] = [(0, 0); 21];
    let mut need_len = 0usize;
    for pi in 0..7 {
        let cnt = req.deco_counts[pi].min(3) as usize;
        for di in 0..cnt {
            let iid = req.decos[pi][di];
            if iid == 0 {
                continue;
            }
            if let Some(slot) = need_decos[..need_len].iter_mut().find(|x| x.0 == iid) {
                slot.1 += 1;
            } else if need_len < need_decos.len() {
                need_decos[need_len] = (iid, 1);
                need_len += 1;
            }
        }
    }

    let f_get_cnt: unsafe extern "C" fn(u32, u32) -> u32 =
        unsafe { core::mem::transmute(addr(FN_ITEMBOX_GET_COUNT) as usize) };
    let f_add_item: unsafe extern "C" fn(u32, u32, u32, u32) -> u32 =
        unsafe { core::mem::transmute(addr(FN_ITEMBOX_ADD_ITEM) as usize) };

    let mut decos_added: u16 = 0;
    for &(iid, req_cnt) in &need_decos[..need_len] {
        let in_box = unsafe { f_get_cnt(ibox, iid as u32) };
        if in_box < req_cnt as u32 {
            let delta = (req_cnt as u32) - in_box;
            let rc = unsafe { f_add_item(ibox, iid as u32, delta, 0) };
            if rc >= 5 {
                warn!("[armor_set_builder] addItem failed for deco {} x{} rc={}", iid, delta, rc);
                return RegisterOutcome::ErrAddDecoFailed;
            }
            decos_added = decos_added.saturating_add(delta as u16);
        }
    }

    // 4. 构造并写入目标 HunterMySetInfo（自定义名或默认名；沿用当前武器、风格、狩技）
    let mut entry = HunterMySetInfo {
        name: [0; MYSET_NAME_LEN],
        equip_box_index: [
            snap.weapon_box_idx,
            armor_box_ids[0],
            armor_box_ids[1],
            armor_box_ids[2],
            armor_box_ids[3],
            armor_box_ids[4],
            charm_box_idx,
        ],
        equip_deco: req.decos,
        _pad62: [0; 2],
        armor_colors: [0; 5],
        color_flags: [0; 5],
        default_color_flags: [1; 5],
        style: snap.style,
        special_arts: snap.special_arts,
        arts_extra: snap.arts_extra,
        _pad87: 0,
    };
    apply_myset_name(&mut entry.name, &req.custom_name, (myset_idx as u32) + 1);

    let dst_u32 = myset_ptr.cast::<u32>();
    let src_u32 = (&entry as *const HunterMySetInfo).cast::<u32>();
    for i in 0..(MYSET_SIZE / 4) {
        unsafe { write_volatile(dst_u32.add(i), read_volatile(src_u32.add(i))) };
    }

    let slot_1based = myset_idx + 1;
    info!(
        "[armor_set_builder] registered build to set #{} (overwrite={}): +5 armors, +1 charm, +{} decos",
        slot_1based, overwritten, decos_added
    );
    RegisterOutcome::Ok {
        slot_1based,
        overwritten,
        armors_created: 5,
        charm_created: true,
        decos_added,
    }
}
