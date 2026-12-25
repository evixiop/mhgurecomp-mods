//! MHGU 1.4.0 游戏内地址、结构体布局与原生辅助调用封装。
//!
//! 全部地址均为 `main+0x偏移`（与 `extracted/mhgu_1.4.0/nso/main/memory.bin` 文件偏移一致），
//! 运行时通过 `forge::mem::text_addr()` 动态相加，绝不硬编码任何平台加载基址。
//!
//! 所有在 hook 内访问游戏内存的辅助函数均使用纯整数/volatile 实现，避免 LLVM 生成 VFP/NEON 指令。

use core::mem::{offset_of, size_of};
use core::ptr::{read_volatile, write_volatile};
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};

use crate::mem;

// =========================================================================
// 装备组合常量（原版 5 页×8 = 40 套 -> 扩展至最高 30 页×8 = 240 套）
// =========================================================================

pub const SETS_PER_PAGE: usize = 8;
pub const VANILLA_PAGES: usize = 5;
pub const VANILLA_SETS: usize = VANILLA_PAGES * SETS_PER_PAGE; // 40
pub const MAX_PAGES: usize = 30;
pub const MAX_SETS: usize = MAX_PAGES * SETS_PER_PAGE; // 240 (< 0xFF 哨兵值)
pub const EXT_SETS: usize = MAX_SETS - VANILLA_SETS; // 200

pub const OTOMO_SETS: usize = 24;
pub const OTOMO_MYSET_SIZE: usize = 0x44;
pub const MYSET_SIZE: usize = 0x88;
pub const MYSET_NAME_LEN: usize = 0x2A;
pub const MAX_HUNTER_BOX_SLOTS: usize = 2000; // 0x7D0
pub const EMPTY_BOX_IDX: u16 = 0xFFFF;
pub const NOT_FOUND_MYSET: u32 = 0xFF;

// `sEquipBox` 内部偏移
pub const EQUIPBOX_SORT_TABLE_OFF: u32 = 0x03_5B80; // [new_idx * 8] -> u32 old_idx
pub const EQUIPBOX_HUNTER_MYSET_OFF: u32 = 0x03_E04C; // HunterMySetInfo[40]
pub const EQUIPBOX_OTOMO_MYSET_OFF: u32 = 0x03_F58C; // OtomoMySetInfo[24]

// `uUIItemBox` 内部 `cBoxCursor` (+0x2D0) 偏移
pub const UI_CURSOR_TOTAL_PAGES_OFF: u32 = 0x2EA; // u16
pub const UI_CURSOR_TOTAL_ITEMS_OFF: u32 = 0x2EC; // u16

// `sSavedata` (文件存储服务单例) 内部偏移
// 说明：`+0xF1C` 为游戏与所有 Forge 插件共用的挂载引用计数（部分插件挂载后不卸载，会长期 >= 1），
// 不能用作空闲判断；真正表示游戏异步读写任务在途的是 `+0x20`（busy）与 `+0xE94`（工作线程投递标志），
// 见 `sSavedata::startWrite` (`main+0x8775f4`) 与 `sSavedata::shutdown` (`main+0x878bc4`)。
pub const SAVEDATA_SVC_BUSY_OFF: u32 = 0x0020; // u32: 0=空闲, 非0=异步读写进行中
pub const SAVEDATA_SVC_JOB_PENDING_OFF: u32 = 0x0E94; // u32: 0=无待处理投递, 非0=工作线程握手在途

// `sFlag` / 存档进度标志（装备箱扩容位）
pub const SAVEDATA_FLAGS_EXPAND_A_OFF: u32 = 0x0958; // bits 21, 22
pub const SAVEDATA_FLAGS_EXPAND_B_OFF: u32 = 0x3614; // bits 0, 1, 2

// =========================================================================
// `main+0x偏移` 全局单例与原生辅助函数
// =========================================================================

pub const G_EQUIPBOX: u32 = 0x0185_6FE8;
pub const G_SAVEDATA_FLAGS: u32 = 0x0189_7F78;
pub const G_MSG_MGR: u32 = 0x0189_9220;
pub const G_SAVEDATA_SVC: u32 = 0x0212_0320;

pub const FN_GET_MSG: u32 = 0x0055_BC4C; // (msg_mgr, table=1, msg_id) -> *const u8
pub const FN_SNPRINTF: u32 = 0x0054_FA40; // (dst, cap, fmt, arg0) -> i32

pub const MSG_COMMON_TABLE: u32 = 1;
pub const MSG_ID_DEFAULT_SET_FMT: u32 = 0x85; // "设置%02d" / "Set %02d"
pub const MSG_ID_EMPTY_NAME: u32 = 0x94; // "---"

// =========================================================================
// 挂钩目标（25 处，全部校验前两条指令字）
// =========================================================================

pub const FN_UI_ENTER_EQUIP_SETS: u32 = 0x0071_4BE4;
pub const PROLOGUE_UI_ENTER_EQUIP_SETS: [u32; 2] = [0xE92D_41F0, 0xE24D_D008];

pub const FN_EQUIPBOX_CTOR: u32 = 0x0014_133C;
pub const PROLOGUE_EQUIPBOX_CTOR: [u32; 2] = [0xE92D_4BF0, 0xE1A0_8000];

pub const FN_EQUIPBOX_INIT_MYSET: u32 = 0x0014_1B70;
pub const PROLOGUE_EQUIPBOX_INIT_MYSET: [u32; 2] = [0xE92D_4FF0, 0xE24D_D004];

pub const FN_EQUIPBOX_POST_SORT: u32 = 0x0014_9AE0;
pub const PROLOGUE_EQUIPBOX_POST_SORT: [u32; 2] = [0xE92D_4FF0, 0xE24D_D00C];

pub const FN_EQUIPBOX_ON_DELETE: u32 = 0x0014_36C0;
pub const PROLOGUE_EQUIPBOX_ON_DELETE: [u32; 2] = [0xE92D_48F0, 0xE1A0_6001];

pub const FN_EQUIPBOX_SWAP_BOX: u32 = 0x0014_3CC4;
pub const PROLOGUE_EQUIPBOX_SWAP_BOX: [u32; 2] = [0xE92D_4010, 0xE351_0000];

pub const FN_GET_HUNTER_MYSET: u32 = 0x0014_6408;
pub const PROLOGUE_GET_HUNTER_MYSET: [u32; 2] = [0xE081_2201, 0xE351_0028];

pub const FN_CHECK_EQUIP_MYSET: u32 = 0x0014_6424;
pub const PROLOGUE_CHECK_EQUIP_MYSET: [u32; 2] = [0xE92D_4FF0, 0xE24D_D00C];

pub const FN_EQUIP_HUNTER_MYSET: u32 = 0x0014_6560;
pub const PROLOGUE_EQUIP_HUNTER_MYSET: [u32; 2] = [0xE92D_4FF0, 0xE24D_DF6F];

pub const FN_HAS_ANY_EQUIP: u32 = 0x0014_6BA0;
pub const PROLOGUE_HAS_ANY_EQUIP: [u32; 2] = [0xE1A0_3000, 0xE30F_CFFF];

pub const FN_REGISTER_MYSET: u32 = 0x0014_6CB8;
pub const PROLOGUE_REGISTER_MYSET: [u32; 2] = [0xE92D_4FF0, 0xE24D_D014];

pub const FN_CLEAR_HUNTER_MYSET: u32 = 0x0014_7250;
pub const PROLOGUE_CLEAR_HUNTER_MYSET: [u32; 2] = [0xE92D_4070, 0xE1A0_5001];

pub const FN_CHECK_MYSET_DECOS: u32 = 0x0014_74FC;
pub const PROLOGUE_CHECK_MYSET_DECOS: [u32; 2] = [0xE92D_4FF0, 0xE24D_D0FC];

pub const FN_CLEAR_DECOS_FOR_BOX: u32 = 0x0014_7B80;
pub const PROLOGUE_CLEAR_DECOS_FOR_BOX: [u32; 2] = [0xE92D_4800, 0xE280_0084];

pub const FN_HAS_ANY_SET_EQUIP: u32 = 0x0014_7E10;
pub const PROLOGUE_HAS_ANY_SET_EQUIP: [u32; 2] = [0xE92D_4800, 0xE30F_EFFF];

pub const FN_HAS_ANY_SET_REG: u32 = 0x0014_7ED8;
pub const PROLOGUE_HAS_ANY_SET_REG: [u32; 2] = [0xE92D_48F0, 0xE351_0000];

pub const FN_IS_MYSET_REG: u32 = 0x0014_7F94;
pub const PROLOGUE_IS_MYSET_REG: [u32; 2] = [0xE92D_4070, 0xE1A0_6002];

pub const FN_SET_MYSET_NAME: u32 = 0x0014_8044;
pub const PROLOGUE_SET_MYSET_NAME: [u32; 2] = [0xE92D_4010, 0xE351_0000];

pub const FN_SWAP_MYSETS: u32 = 0x0014_80B4;
pub const PROLOGUE_SWAP_MYSETS: [u32; 2] = [0xE92D_4BF0, 0xE24D_DE11];

// 注意：`0x148340` 第 2 条指令为 PC 相对分支 `beq #0x148398`，挂钩时传 `original = NULL`
// 直接完整替代（不在 Switch/Ryujinx Forge JIT 跳板里执行搬移后的分支指令）。
pub const FN_FIND_MYSET_BY_BOX: u32 = 0x0014_8340;
pub const PROLOGUE_FIND_MYSET_BY_BOX: [u32; 2] = [0xE351_0000, 0x0A00_0013];

pub const FN_UNREGISTER_MYSET: u32 = 0x0014_8410;
pub const PROLOGUE_UNREGISTER_MYSET: [u32; 2] = [0xE92D_41F0, 0xE1A0_4002];

pub const FN_UPDATE_TRANSMOG_COL: u32 = 0x0014_864C;
pub const PROLOGUE_UPDATE_TRANSMOG_COL: [u32; 2] = [0xE92D_4FF0, 0xE24D_D00C];

pub const FN_SAVE_COMMIT_SLOT: u32 = 0x003E_0980;
pub const PROLOGUE_SAVE_COMMIT_SLOT: [u32; 2] = [0xE92D_41F0, 0xE24D_D018];

pub const FN_LOAD_SLOT_STREAM: u32 = 0x003E_0DB8;
pub const PROLOGUE_LOAD_SLOT_STREAM: [u32; 2] = [0xE92D_4FF0, 0xE24D_DFA1];

pub const FN_CONVERT_PAST_SAVE: u32 = 0x0014_B2C8;
pub const PROLOGUE_CONVERT_PAST_SAVE: [u32; 2] = [0xE92D_4FF0, 0xE24D_D054];

// =========================================================================
// 猎人装备组合条目结构体（0x88 = 136 字节，与 `0x141B70` / `0x147250` 逐字节一致）
// =========================================================================

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct HunterMySetInfo {
    /// UTF-8 组合名称（最多 41 字节 + 末尾 NUL `name[0x29] = 0`；未登记为 `"---"`）。
    pub name: [u8; MYSET_NAME_LEN],
    /// 7 件装备的装备箱索引（武器/头/胸/腕/腰/脚/护石；`0xFFFF` 为空）。
    pub equip_box_index: [u16; 7],
    /// 7 件装备各自最多 3 个装饰珠槽位 ID（`0` 为空）。
    pub equip_deco: [[u16; 3]; 7],
    pub _pad62: [u8; 2],
    /// 5 件防具的着彩 RGBA 值。
    pub armor_colors: [u32; 5],
    /// 5 件防具的彩虹/特殊着彩标志。
    pub color_flags: [u8; 5],
    /// 5 件防具是否使用默认着彩（空条目初始化为 `1`）。
    pub default_color_flags: [u8; 5],
    /// 狩猎风格（空条目初始化为 `6`）。
    pub style: u8,
    /// 3 个狩技 ID。
    pub special_arts: [u8; 3],
    /// 附加标志字节（`0x86`）。
    pub arts_extra: u8,
    pub _pad87: u8,
}

const _: () = assert!(size_of::<HunterMySetInfo>() == MYSET_SIZE);
const _: () = assert!(offset_of!(HunterMySetInfo, name) == 0x00);
const _: () = assert!(offset_of!(HunterMySetInfo, equip_box_index) == 0x2A);
const _: () = assert!(offset_of!(HunterMySetInfo, equip_deco) == 0x38);
const _: () = assert!(offset_of!(HunterMySetInfo, armor_colors) == 0x64);
const _: () = assert!(offset_of!(HunterMySetInfo, color_flags) == 0x78);
const _: () = assert!(offset_of!(HunterMySetInfo, default_color_flags) == 0x7D);
const _: () = assert!(offset_of!(HunterMySetInfo, style) == 0x82);
const _: () = assert!(offset_of!(HunterMySetInfo, special_arts) == 0x83);
const _: () = assert!(offset_of!(HunterMySetInfo, arts_extra) == 0x86);

pub static EMPTY_MYSET: HunterMySetInfo = HunterMySetInfo::empty();

impl HunterMySetInfo {
    /// 与 `sEquipBox::initMySet` (`main+0x141b70`) / `clearHunterMySet` (`main+0x147250`) 完全一致的空条目。
    pub const fn empty() -> Self {
        let mut name = [0u8; MYSET_NAME_LEN];
        name[0] = b'-';
        name[1] = b'-';
        name[2] = b'-';
        Self {
            name,
            equip_box_index: [EMPTY_BOX_IDX; 7],
            equip_deco: [[0; 3]; 7],
            _pad62: [0; 2],
            armor_colors: [0; 5],
            color_flags: [0; 5],
            default_color_flags: [1; 5],
            style: 6,
            special_arts: [0; 3],
            arts_extra: 0,
            _pad87: 0,
        }
    }

    /// 是否有至少一件已登记的装备（与 `0x146BA0` 逻辑一致）。
    #[inline]
    pub fn has_any_equip(&self) -> bool {
        let mut i = 0;
        while i < 7 {
            if self.equip_box_index[i] != EMPTY_BOX_IDX {
                return true;
            }
            i += 1;
        }
        false
    }

    /// 是否包含指定装备箱槽位索引。
    #[inline]
    pub fn uses_box_idx(&self, box_idx: u16) -> bool {
        if box_idx == EMPTY_BOX_IDX {
            return false;
        }
        let mut i = 0;
        while i < 7 {
            if self.equip_box_index[i] == box_idx {
                return true;
            }
            i += 1;
        }
        false
    }

    /// 名称是否等于默认的 `"---"` 未登记占位名。
    #[inline]
    pub fn is_default_empty_name_bytes(&self, sentinel: &[u8]) -> bool {
        cstr_eq(&self.name, sentinel)
    }

    /// 加载外部数据后校验并修正潜在越界字段，保证绝不触发游戏越界读写。
    pub fn sanitize(&mut self) {
        self.name[MYSET_NAME_LEN - 1] = 0;
        let mut i = 0;
        while i < 7 {
            let idx = self.equip_box_index[i];
            if idx != EMPTY_BOX_IDX && (idx as usize) >= MAX_HUNTER_BOX_SLOTS {
                self.equip_box_index[i] = EMPTY_BOX_IDX;
            }
            i += 1;
        }
    }
}

/// 纯整数逐字拷贝 136 字节条目（34 个 `u32`），防止 LLVM 在 hook 路径生成 NEON `vld1`/`vst1`。
///
/// # Safety
/// `src` 与 `dst` 必须 4 字节对齐且各自指向至少 `MYSET_SIZE` 字节的有效可读/可写内存，且互不重叠。
#[inline(never)]
pub unsafe fn copy_entry_integer(dst: *mut HunterMySetInfo, src: *const HunterMySetInfo) {
    let d = dst.cast::<u32>();
    let s = src.cast::<u32>();
    let mut i = 0usize;
    while i < MYSET_SIZE / 4 {
        let v = unsafe { read_volatile(s.add(i)) };
        unsafe { write_volatile(d.add(i), v) };
        i += 1;
    }
}

/// 比较 NUL 结尾字节串（最多 `MYSET_NAME_LEN` 字节）是否与 `sentinel` 相等。
#[inline]
pub fn cstr_eq(buf: &[u8; MYSET_NAME_LEN], sentinel: &[u8]) -> bool {
    let mut i = 0usize;
    while i < sentinel.len() {
        if i >= MYSET_NAME_LEN || buf[i] != sentinel[i] {
            return false;
        }
        i += 1;
    }
    i < MYSET_NAME_LEN && buf[i] == 0
}

// =========================================================================
// 基址与游戏内存安全读取辅助
// =========================================================================

static BASE: AtomicU32 = AtomicU32::new(0);

pub fn set_base(base: u32) {
    BASE.store(base, Relaxed);
}

#[inline]
pub fn addr(offset: u32) -> u32 {
    BASE.load(Relaxed).wrapping_add(offset)
}

#[inline]
pub fn global_u32(offset: u32) -> u32 {
    let a = addr(offset);
    if !mem::mapped_integer(a, 4, false) {
        return 0;
    }
    unsafe { mem::rd(a) }
}

#[inline]
pub fn equip_box_ptr() -> u32 {
    global_u32(G_EQUIPBOX)
}

#[inline]
pub fn vanilla_slot_ptr(equip_box: u32, index: usize) -> Option<*mut HunterMySetInfo> {
    if equip_box == 0 || index >= VANILLA_SETS {
        return None;
    }
    let ptr = equip_box
        .wrapping_add(EQUIPBOX_HUNTER_MYSET_OFF)
        .wrapping_add((index * MYSET_SIZE) as u32);
    if !mem::mapped_integer(ptr, MYSET_SIZE as u32, true) {
        return None;
    }
    Some(ptr as *mut HunterMySetInfo)
}

/// 查询当前猎人装备箱容量（原版公式 `1000 + 200 * (扩容标记之和)`，上限 `2000`）。
pub fn hunter_box_capacity() -> usize {
    let flags = global_u32(G_SAVEDATA_FLAGS);
    if flags == 0
        || !mem::mapped_integer(flags.wrapping_add(SAVEDATA_FLAGS_EXPAND_A_OFF), 4, false)
        || !mem::mapped_integer(flags.wrapping_add(SAVEDATA_FLAGS_EXPAND_B_OFF), 4, false)
    {
        return MAX_HUNTER_BOX_SLOTS;
    }
    let a = unsafe { mem::rd(flags.wrapping_add(SAVEDATA_FLAGS_EXPAND_A_OFF)) };
    let b = unsafe { mem::rd(flags.wrapping_add(SAVEDATA_FLAGS_EXPAND_B_OFF)) };
    let expansions = ((a >> 21) & 1)
        + ((a >> 22) & 1)
        + (b & 1)
        + ((b >> 1) & 1)
        + ((b >> 2) & 1);
    let cap = 1000usize.saturating_add((expansions as usize) * 200);
    cap.min(MAX_HUNTER_BOX_SLOTS)
}

/// 游戏自带的 `sSavedata` 异步读写任务是否空闲（无在途读写/投递）。
///
/// 不检查 `+0xF1C`（共享挂载引用计数）：`sSavedata::mount` (`0x878DA0`) 与 `forge_fs_unmountSaveData`
/// 均带互斥锁维护引用计数，且其它 Forge 插件（如未配对 `unmount` 的插件）会使 `+0xF1C` 长期保持 >= 1。
pub fn savedata_service_idle() -> bool {
    let svc = global_u32(G_SAVEDATA_SVC);
    if svc == 0 {
        return false;
    }
    let busy_addr = svc.wrapping_add(SAVEDATA_SVC_BUSY_OFF);
    let pending_addr = svc.wrapping_add(SAVEDATA_SVC_JOB_PENDING_OFF);
    if !mem::mapped_integer(busy_addr, 4, false) || !mem::mapped_integer(pending_addr, 4, false) {
        return false;
    }
    let busy = unsafe { mem::rd(busy_addr) };
    let pending = unsafe { mem::rd(pending_addr) };
    busy == 0 && pending == 0
}

/// 读取游戏原生公共消息表（`CommonMsg`）中的字符串指针；不可用时返回 `None`。
pub fn get_common_msg_ptr(msg_id: u32) -> Option<*const u8> {
    let mgr = global_u32(G_MSG_MGR);
    if mgr == 0 || !mem::mapped_integer(mgr, 0x60, false) {
        return None;
    }
    let f: unsafe extern "C" fn(u32, u32, u32) -> *const u8 =
        unsafe { core::mem::transmute(addr(FN_GET_MSG) as usize) };
    let ptr = unsafe { f(mgr, MSG_COMMON_TABLE, msg_id) };
    if ptr.is_null() || !mem::mapped_integer(ptr as u32, 1, false) {
        return None;
    }
    Some(ptr)
}

/// 比较装备组合名称是否等于未登记默认名（优先读取游戏 `CommonMsg[0x94]`，兜底 `"---"`）。
pub fn is_empty_name(entry: &HunterMySetInfo) -> bool {
    let Some(ptr) = get_common_msg_ptr(MSG_ID_EMPTY_NAME) else {
        return entry.is_default_empty_name_bytes(b"---");
    };
    let mut i = 0usize;
    while i < MYSET_NAME_LEN {
        let p = (ptr as u32).wrapping_add(i as u32);
        if !mem::mapped_integer(p, 1, false) {
            return entry.is_default_empty_name_bytes(b"---");
        }
        let b = unsafe { mem::rd8(p) };
        if entry.name[i] != b {
            return false;
        }
        if b == 0 {
            return true;
        }
        i += 1;
    }
    false
}

/// 用游戏当前语言的 `CommonMsg[0x85]`（如 `"设置%02d"` / `"Set %02d"`）格式化默认组合名。
pub fn format_default_set_name(dst: &mut [u8; MYSET_NAME_LEN], set_number_1based: u32) {
    if let Some(fmt_ptr) = get_common_msg_ptr(MSG_ID_DEFAULT_SET_FMT) {
        let f: unsafe extern "C" fn(*mut u8, u32, *const u8, u32) -> i32 =
            unsafe { core::mem::transmute(addr(FN_SNPRINTF) as usize) };
        unsafe {
            f(
                dst.as_mut_ptr(),
                MYSET_NAME_LEN as u32,
                fmt_ptr,
                set_number_1based,
            );
        }
        dst[MYSET_NAME_LEN - 1] = 0;
        return;
    }
    // 极端兜底：纯 ASCII "Set NNN"（逐字节 volatile 写入，阻止 LLVM 生成 NEON 向量清零）
    let dst_ptr = dst.as_mut_ptr();
    let mut i = 0;
    while i < MYSET_NAME_LEN {
        unsafe { write_volatile(dst_ptr.add(i), 0) };
        i += 1;
    }
    let prefix = b"Set ";
    let mut pos = 0;
    while pos < prefix.len() {
        unsafe { write_volatile(dst_ptr.add(pos), prefix[pos]) };
        pos += 1;
    }
    let mut n = set_number_1based;
    let mut digits = [0u8; 10];
    let mut len = 0usize;
    if n == 0 {
        digits[0] = b'0';
        len = 1;
    } else {
        while n > 0 && len < digits.len() {
            digits[len] = b'0' + (n % 10) as u8;
            n /= 10;
            len += 1;
        }
    }
    if len == 1 && pos < MYSET_NAME_LEN - 2 {
        unsafe { write_volatile(dst_ptr.add(pos), b'0') };
        pos += 1;
    }
    while len > 0 && pos < MYSET_NAME_LEN - 1 {
        len -= 1;
        unsafe { write_volatile(dst_ptr.add(pos), digits[len]) };
        pos += 1;
    }
    unsafe { write_volatile(dst_ptr.add(pos), 0) };
}

/// 统计原版前 40 套（页 1~5）中已登记或含装备的条目数（用于 ImGui 状态展示）。
pub fn count_vanilla_used() -> usize {
    let equip_box = equip_box_ptr();
    if equip_box == 0 {
        return 0;
    }
    let mut count = 0usize;
    let mut i = 0usize;
    while i < VANILLA_SETS {
        if let Some(p) = vanilla_slot_ptr(equip_box, i) {
            let entry = unsafe { &*p };
            if entry.has_any_equip() || !entry.is_default_empty_name_bytes(b"---") {
                count += 1;
            }
        }
        i += 1;
    }
    count
}
