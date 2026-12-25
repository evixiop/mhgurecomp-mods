//! MHGU 1.4.0 装备组合 30 页扩展挂钩实现（全量 `forge_hook_create`，无代码 `Patch`、无 VFP/NEON、无阻塞）。
//!
//! 共挂钩 25 个函数（1 处 UI 分页初始化 + 21 处 `sEquipBox` 装备组合/箱维护 + 3 处存档读写/继承同步）：
//! 1. `FN_UI_ENTER_EQUIP_SETS` (`main+0x714be4`): 覆盖 `cBoxCursor` 总页数/总条目数（默认 30 页 / 240 套）。
//! 2. `FN_EQUIPBOX_CTOR` / `FN_EQUIPBOX_INIT_MYSET` / `FN_CONVERT_PAST_SAVE`: 同步初始化扩展区。
//! 3. `FN_EQUIPBOX_POST_SORT` / `FN_EQUIPBOX_ON_DELETE` / `FN_EQUIPBOX_SWAP_BOX` / `FN_CLEAR_DECOS_FOR_BOX` /
//!    `FN_UPDATE_TRANSMOG_COL` / `FN_FIND_MYSET_BY_BOX`: 保持装备箱整理、移动、出售、卸珠、幻化着彩与扩展区完全同步。
//! 4. `FN_GET_HUNTER_MYSET` / `FN_CHECK_EQUIP_MYSET` / `FN_EQUIP_HUNTER_MYSET` / `FN_HAS_ANY_EQUIP` /
//!    `FN_REGISTER_MYSET` / `FN_CLEAR_HUNTER_MYSET` / `FN_CHECK_MYSET_DECOS` / `FN_HAS_ANY_SET_EQUIP` /
//!    `FN_HAS_ANY_SET_REG` / `FN_IS_MYSET_REG` / `FN_SET_MYSET_NAME` / `FN_SWAP_MYSETS` / `FN_UNREGISTER_MYSET`:
//!    为下标 `40..239`（页 6~30）提供透明代理；复杂装备/登记/检查逻辑借用原版槽 0 暂存并立即还原，零重实现偏差。
//! 5. `FN_SAVE_COMMIT_SLOT` / `FN_LOAD_SLOT_STREAM`: 与游戏原版 3 个存档槽事务级同步保存与读取。

use core::ffi::c_void;
use core::mem::MaybeUninit;
use core::ptr::{addr_of_mut, null_mut, read_volatile, write_volatile};
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};

use forge::log::prelude::*;

use crate::game::{
    self, EMPTY_BOX_IDX, EMPTY_MYSET, EQUIPBOX_OTOMO_MYSET_OFF, EQUIPBOX_SORT_TABLE_OFF, EXT_SETS,
    HunterMySetInfo, MAX_HUNTER_BOX_SLOTS, MAX_SETS, MYSET_NAME_LEN, NOT_FOUND_MYSET,
    OTOMO_MYSET_SIZE, OTOMO_SETS, SETS_PER_PAGE, UI_CURSOR_TOTAL_ITEMS_OFF,
    UI_CURSOR_TOTAL_PAGES_OFF, VANILLA_SETS,
};
use crate::mem;
use crate::store::{self, SLOT_NONE};

const HOOK_RECORD_BYTES: usize = 128;
const HOOK_COUNT: usize = 25;
const ARM_LDR_PC_M4: u32 = 0xE51F_F004;

const SLOT_UI_ENTER_EQUIP_SETS: usize = 0;
const SLOT_EQUIPBOX_CTOR: usize = 1;
const SLOT_EQUIPBOX_INIT_MYSET: usize = 2;
const SLOT_EQUIPBOX_POST_SORT: usize = 3;
const SLOT_EQUIPBOX_ON_DELETE: usize = 4;
const SLOT_EQUIPBOX_SWAP_BOX: usize = 5;
const SLOT_GET_HUNTER_MYSET: usize = 6;
const SLOT_CHECK_EQUIP_MYSET: usize = 7;
const SLOT_EQUIP_HUNTER_MYSET: usize = 8;
const SLOT_HAS_ANY_EQUIP: usize = 9;
const SLOT_REGISTER_MYSET: usize = 10;
const SLOT_CLEAR_HUNTER_MYSET: usize = 11;
const SLOT_CHECK_MYSET_DECOS: usize = 12;
const SLOT_CLEAR_DECOS_FOR_BOX: usize = 13;
const SLOT_HAS_ANY_SET_EQUIP: usize = 14;
const SLOT_HAS_ANY_SET_REG: usize = 15;
const SLOT_IS_MYSET_REG: usize = 16;
const SLOT_SET_MYSET_NAME: usize = 17;
const SLOT_SWAP_MYSETS: usize = 18;
const SLOT_FIND_MYSET_BY_BOX: usize = 19;
const SLOT_UNREGISTER_MYSET: usize = 20;
const SLOT_UPDATE_TRANSMOG_COL: usize = 21;
const SLOT_SAVE_COMMIT_SLOT: usize = 22;
const SLOT_LOAD_SLOT_STREAM: usize = 23;
const SLOT_CONVERT_PAST_SAVE: usize = 24;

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

static mut HOOK_RECORDS: [[u32; HOOK_RECORD_BYTES / 4]; HOOK_COUNT] =
    [[0; HOOK_RECORD_BYTES / 4]; HOOK_COUNT];
static ORIG_FNS: [AtomicU32; HOOK_COUNT] = [const { AtomicU32::new(0) }; HOOK_COUNT];
static ALL_HOOKS_OK: AtomicBool = AtomicBool::new(false);
static INSTALLED_COUNT: AtomicU32 = AtomicU32::new(0);

/// 装备箱整理时使用的 `old_idx -> new_idx` 静态映射表（4 KB，置于 .bss，仅游戏线程在 `0x149AE0` 使用）。
static mut SORT_OLD_TO_NEW: MaybeUninit<[u16; MAX_HUNTER_BOX_SLOTS]> = MaybeUninit::zeroed();

pub fn hooks_ok() -> bool {
    ALL_HOOKS_OK.load(Relaxed)
}

pub fn installed_count() -> u32 {
    INSTALLED_COUNT.load(Relaxed)
}

pub fn total_hooks() -> u32 {
    HOOK_COUNT as u32
}

// =========================================================================
// 安装与前两字指令校验
// =========================================================================

fn check_prologue(offset: u32, expected: [u32; 2]) -> bool {
    let w0 = game::global_u32(offset);
    let w1 = game::global_u32(offset.wrapping_add(4));
    if (w0 == expected[0] && w1 == expected[1]) || w0 == ARM_LDR_PC_M4 {
        return true;
    }
    warn!(
        "[equipment_sets_30] main+{:x} prologue {:08x} {:08x}, expected {:08x} {:08x}",
        offset, w0, w1, expected[0], expected[1]
    );
    false
}

fn install_one(
    slot: usize,
    offset: u32,
    expected: [u32; 2],
    detour: *const c_void,
    need_original: bool,
) -> bool {
    if !check_prologue(offset, expected) {
        return false;
    }
    let target = game::addr(offset) as *const c_void;
    let out = unsafe { addr_of_mut!(HOOK_RECORDS[slot]).cast::<c_void>() };
    let mut orig: *const c_void = null_mut();
    let orig_ptr = if need_original {
        &mut orig as *mut *const c_void
    } else {
        null_mut()
    };
    unsafe { hook_create(out, target, detour, orig_ptr) };
    if need_original && orig.is_null() {
        warn!("[equipment_sets_30] hook failed at main+{:x}", offset);
        return false;
    }
    ORIG_FNS[slot].store(orig as u32, Relaxed);
    true
}

#[inline]
fn orig_addr(slot: usize) -> usize {
    ORIG_FNS[slot].load(Relaxed) as usize
}

pub fn install() -> bool {
    let specs: [(usize, u32, [u32; 2], *const c_void, bool); HOOK_COUNT] = [
        (
            SLOT_UI_ENTER_EQUIP_SETS,
            game::FN_UI_ENTER_EQUIP_SETS,
            game::PROLOGUE_UI_ENTER_EQUIP_SETS,
            detour_ui_enter_equip_sets as *const c_void,
            true,
        ),
        (
            SLOT_EQUIPBOX_CTOR,
            game::FN_EQUIPBOX_CTOR,
            game::PROLOGUE_EQUIPBOX_CTOR,
            detour_equipbox_ctor as *const c_void,
            true,
        ),
        (
            SLOT_EQUIPBOX_INIT_MYSET,
            game::FN_EQUIPBOX_INIT_MYSET,
            game::PROLOGUE_EQUIPBOX_INIT_MYSET,
            detour_equipbox_init_myset as *const c_void,
            true,
        ),
        (
            SLOT_EQUIPBOX_POST_SORT,
            game::FN_EQUIPBOX_POST_SORT,
            game::PROLOGUE_EQUIPBOX_POST_SORT,
            detour_equipbox_post_sort as *const c_void,
            true,
        ),
        (
            SLOT_EQUIPBOX_ON_DELETE,
            game::FN_EQUIPBOX_ON_DELETE,
            game::PROLOGUE_EQUIPBOX_ON_DELETE,
            detour_equipbox_on_delete as *const c_void,
            true,
        ),
        (
            SLOT_EQUIPBOX_SWAP_BOX,
            game::FN_EQUIPBOX_SWAP_BOX,
            game::PROLOGUE_EQUIPBOX_SWAP_BOX,
            detour_equipbox_swap_box as *const c_void,
            true,
        ),
        (
            SLOT_GET_HUNTER_MYSET,
            game::FN_GET_HUNTER_MYSET,
            game::PROLOGUE_GET_HUNTER_MYSET,
            detour_get_hunter_myset as *const c_void,
            true,
        ),
        (
            SLOT_CHECK_EQUIP_MYSET,
            game::FN_CHECK_EQUIP_MYSET,
            game::PROLOGUE_CHECK_EQUIP_MYSET,
            detour_check_equip_myset as *const c_void,
            true,
        ),
        (
            SLOT_EQUIP_HUNTER_MYSET,
            game::FN_EQUIP_HUNTER_MYSET,
            game::PROLOGUE_EQUIP_HUNTER_MYSET,
            detour_equip_hunter_myset as *const c_void,
            true,
        ),
        (
            SLOT_HAS_ANY_EQUIP,
            game::FN_HAS_ANY_EQUIP,
            game::PROLOGUE_HAS_ANY_EQUIP,
            detour_has_any_equip as *const c_void,
            true,
        ),
        (
            SLOT_REGISTER_MYSET,
            game::FN_REGISTER_MYSET,
            game::PROLOGUE_REGISTER_MYSET,
            detour_register_myset as *const c_void,
            true,
        ),
        (
            SLOT_CLEAR_HUNTER_MYSET,
            game::FN_CLEAR_HUNTER_MYSET,
            game::PROLOGUE_CLEAR_HUNTER_MYSET,
            detour_clear_hunter_myset as *const c_void,
            true,
        ),
        (
            SLOT_CHECK_MYSET_DECOS,
            game::FN_CHECK_MYSET_DECOS,
            game::PROLOGUE_CHECK_MYSET_DECOS,
            detour_check_myset_decos as *const c_void,
            true,
        ),
        (
            SLOT_CLEAR_DECOS_FOR_BOX,
            game::FN_CLEAR_DECOS_FOR_BOX,
            game::PROLOGUE_CLEAR_DECOS_FOR_BOX,
            detour_clear_decos_for_box as *const c_void,
            true,
        ),
        (
            SLOT_HAS_ANY_SET_EQUIP,
            game::FN_HAS_ANY_SET_EQUIP,
            game::PROLOGUE_HAS_ANY_SET_EQUIP,
            detour_has_any_set_equip as *const c_void,
            true,
        ),
        (
            SLOT_HAS_ANY_SET_REG,
            game::FN_HAS_ANY_SET_REG,
            game::PROLOGUE_HAS_ANY_SET_REG,
            detour_has_any_set_reg as *const c_void,
            true,
        ),
        (
            SLOT_IS_MYSET_REG,
            game::FN_IS_MYSET_REG,
            game::PROLOGUE_IS_MYSET_REG,
            detour_is_myset_reg as *const c_void,
            true,
        ),
        (
            SLOT_SET_MYSET_NAME,
            game::FN_SET_MYSET_NAME,
            game::PROLOGUE_SET_MYSET_NAME,
            detour_set_myset_name as *const c_void,
            true,
        ),
        (
            SLOT_SWAP_MYSETS,
            game::FN_SWAP_MYSETS,
            game::PROLOGUE_SWAP_MYSETS,
            detour_swap_mysets as *const c_void,
            true,
        ),
        (
            // `0x148340` 第 2 字为 PC 相对 `beq #0x148398`，禁止经 JIT 跳板调用原函数，完整替代。
            SLOT_FIND_MYSET_BY_BOX,
            game::FN_FIND_MYSET_BY_BOX,
            game::PROLOGUE_FIND_MYSET_BY_BOX,
            detour_find_myset_by_box as *const c_void,
            false,
        ),
        (
            SLOT_UNREGISTER_MYSET,
            game::FN_UNREGISTER_MYSET,
            game::PROLOGUE_UNREGISTER_MYSET,
            detour_unregister_myset as *const c_void,
            true,
        ),
        (
            SLOT_UPDATE_TRANSMOG_COL,
            game::FN_UPDATE_TRANSMOG_COL,
            game::PROLOGUE_UPDATE_TRANSMOG_COL,
            detour_update_transmog_col as *const c_void,
            true,
        ),
        (
            SLOT_SAVE_COMMIT_SLOT,
            game::FN_SAVE_COMMIT_SLOT,
            game::PROLOGUE_SAVE_COMMIT_SLOT,
            detour_save_commit_slot as *const c_void,
            true,
        ),
        (
            SLOT_LOAD_SLOT_STREAM,
            game::FN_LOAD_SLOT_STREAM,
            game::PROLOGUE_LOAD_SLOT_STREAM,
            detour_load_slot_stream as *const c_void,
            true,
        ),
        (
            SLOT_CONVERT_PAST_SAVE,
            game::FN_CONVERT_PAST_SAVE,
            game::PROLOGUE_CONVERT_PAST_SAVE,
            detour_convert_past_save as *const c_void,
            true,
        ),
    ];

    // 先检查全部 25 处前两字指令，避免半安装状态破坏一致性。
    let mut i = 0;
    while i < HOOK_COUNT {
        let (_, offset, expected, _, _) = specs[i];
        if !check_prologue(offset, expected) {
            ALL_HOOKS_OK.store(false, Relaxed);
            INSTALLED_COUNT.store(0, Relaxed);
            return false;
        }
        i += 1;
    }

    let mut ok_cnt = 0u32;
    let mut j = 0;
    while j < HOOK_COUNT {
        let (slot, offset, expected, detour, need_orig) = specs[j];
        if install_one(slot, offset, expected, detour, need_orig) {
            ok_cnt += 1;
        }
        j += 1;
    }
    INSTALLED_COUNT.store(ok_cnt, Relaxed);
    let all_ok = ok_cnt == HOOK_COUNT as u32;
    ALL_HOOKS_OK.store(all_ok, Relaxed);
    all_ok
}

// =========================================================================
// 槽 0 暂存代理辅助（借用 `mHunterMySetInfo[0]` 执行原版复杂逻辑，不碰 VFP/NEON）
// =========================================================================

fn with_staged_slot0<R>(
    equip_box: u32,
    ext_idx: usize,
    write_back: bool,
    f: impl FnOnce() -> R,
) -> Option<R> {
    if ext_idx >= EXT_SETS {
        return None;
    }
    let slot0 = game::vanilla_slot_ptr(equip_box, 0)?;
    let ext_ptr = store::ext_slot_ptr(ext_idx);
    let mut backup = MaybeUninit::<HunterMySetInfo>::uninit();
    unsafe {
        game::copy_entry_integer(backup.as_mut_ptr(), slot0);
        game::copy_entry_integer(slot0, ext_ptr);
    }
    let res = f();
    unsafe {
        if write_back {
            game::copy_entry_integer(ext_ptr, slot0);
        }
        game::copy_entry_integer(slot0, backup.as_ptr());
    }
    Some(res)
}

fn clear_ext_slot(equip_box: u32, ext_idx: usize) {
    if ext_idx >= EXT_SETS {
        return;
    }
    let clear_orig = orig_addr(SLOT_CLEAR_HUNTER_MYSET);
    if clear_orig != 0 {
        let f: unsafe extern "C" fn(u32, u32) = unsafe { core::mem::transmute(clear_orig) };
        if with_staged_slot0(equip_box, ext_idx, true, || unsafe { f(equip_box, 0) }).is_some() {
            store::mark_ext_modified();
            return;
        }
    }
    unsafe { game::copy_entry_integer(store::ext_slot_ptr(ext_idx), &EMPTY_MYSET) };
    store::mark_ext_modified();
}

// =========================================================================
// 1. UI 进入装备组合菜单（`uUIItemBox` `main+0x714be4`）
// =========================================================================

extern "C" fn detour_ui_enter_equip_sets(ui: u32) {
    store::sync_pending_load();
    let f: unsafe extern "C" fn(u32) =
        unsafe { core::mem::transmute(orig_addr(SLOT_UI_ENTER_EQUIP_SETS)) };
    unsafe { f(ui) };

    if ui == 0 {
        return;
    }
    let pages = store::visible_pages() as u16;
    let items = (pages as usize * SETS_PER_PAGE) as u16;
    let pages_addr = ui.wrapping_add(UI_CURSOR_TOTAL_PAGES_OFF);
    let items_addr = ui.wrapping_add(UI_CURSOR_TOTAL_ITEMS_OFF);
    if mem::mapped_integer(pages_addr, 4, true) {
        unsafe {
            write_volatile(pages_addr as *mut u16, pages);
            write_volatile(items_addr as *mut u16, items);
        }
    }
}

// =========================================================================
// 2. `sEquipBox` 生命周期（构造、初始化、旧作继承）
// =========================================================================

extern "C" fn detour_equipbox_ctor(equip_box: u32) -> u32 {
    let f: unsafe extern "C" fn(u32) -> u32 =
        unsafe { core::mem::transmute(orig_addr(SLOT_EQUIPBOX_CTOR)) };
    let ret = unsafe { f(equip_box) };
    store::reset_all_ext_from(None, true);
    ret
}

extern "C" fn detour_equipbox_init_myset(equip_box: u32) {
    let f: unsafe extern "C" fn(u32) =
        unsafe { core::mem::transmute(orig_addr(SLOT_EQUIPBOX_INIT_MYSET)) };
    unsafe { f(equip_box) };
    let tmpl = game::vanilla_slot_ptr(equip_box, 0).map(|p| p as *const HunterMySetInfo);
    store::reset_all_ext_from(tmpl, true);
}

extern "C" fn detour_convert_past_save(equip_box: u32, past_save: u32) {
    let f: unsafe extern "C" fn(u32, u32) =
        unsafe { core::mem::transmute(orig_addr(SLOT_CONVERT_PAST_SAVE)) };
    unsafe { f(equip_box, past_save) };
    store::reset_all_ext_from(None, false);
}

// =========================================================================
// 3. 装备箱同步（整理、出售删除、互换槽位、卸珠、幻化着彩、查询占用）
// =========================================================================

extern "C" fn detour_equipbox_post_sort(equip_box: u32) {
    store::sync_pending_load();
    if equip_box != 0 {
        let cap = game::hunter_box_capacity();
        let table_base = equip_box.wrapping_add(EQUIPBOX_SORT_TABLE_OFF);
        let table_bytes = (cap * 8) as u32;
        if mem::mapped_integer(table_base, table_bytes, false) {
            // 纯整数初始化映射表为 0xFFFF（禁止 NEON 矢量化）
            let map_ptr = addr_of_mut!(SORT_OLD_TO_NEW).cast::<u16>();
            let mut k = 0usize;
            while k < MAX_HUNTER_BOX_SLOTS {
                unsafe { write_volatile(map_ptr.add(k), EMPTY_BOX_IDX) };
                k += 1;
            }
            let mut new_idx = 0usize;
            while new_idx < cap {
                let old_idx = unsafe { mem::rd(table_base.wrapping_add((new_idx * 8) as u32)) };
                if (old_idx as usize) < MAX_HUNTER_BOX_SLOTS {
                    unsafe { write_volatile(map_ptr.add(old_idx as usize), new_idx as u16) };
                }
                new_idx += 1;
            }

            let mut changed = false;
            let mut i = 0usize;
            while i < EXT_SETS {
                let entry = unsafe { &mut *store::ext_slot_ptr(i) };
                let mut part = 0usize;
                while part < 7 {
                    let old = entry.equip_box_index[part];
                    if old != EMPTY_BOX_IDX {
                        let mapped = if (old as usize) < MAX_HUNTER_BOX_SLOTS {
                            unsafe { read_volatile(map_ptr.add(old as usize)) }
                        } else {
                            EMPTY_BOX_IDX
                        };
                        if mapped != old {
                            entry.equip_box_index[part] = mapped;
                            changed = true;
                        }
                    }
                    part += 1;
                }
                i += 1;
            }
            if changed {
                store::mark_ext_modified();
            }
        }
    }

    let f: unsafe extern "C" fn(u32) =
        unsafe { core::mem::transmute(orig_addr(SLOT_EQUIPBOX_POST_SORT)) };
    unsafe { f(equip_box) };
}

extern "C" fn detour_equipbox_on_delete(equip_box: u32, is_otomo: u32, box_idx: u32) {
    let f: unsafe extern "C" fn(u32, u32, u32) =
        unsafe { core::mem::transmute(orig_addr(SLOT_EQUIPBOX_ON_DELETE)) };
    unsafe { f(equip_box, is_otomo, box_idx) };

    if is_otomo != 0 || box_idx >= EMPTY_BOX_IDX as u32 {
        return;
    }
    store::sync_pending_load();
    let target = box_idx as u16;
    let mut i = 0usize;
    while i < EXT_SETS {
        let uses = unsafe { (&*store::ext_slot_ptr(i)).uses_box_idx(target) };
        if uses {
            clear_ext_slot(equip_box, i);
        }
        i += 1;
    }
}

extern "C" fn detour_equipbox_swap_box(equip_box: u32, is_otomo: u32, idx_a: u32, idx_b: u32) {
    let f: unsafe extern "C" fn(u32, u32, u32, u32) =
        unsafe { core::mem::transmute(orig_addr(SLOT_EQUIPBOX_SWAP_BOX)) };
    unsafe { f(equip_box, is_otomo, idx_a, idx_b) };

    if is_otomo != 0 || idx_a == idx_b {
        return;
    }
    store::sync_pending_load();
    let a = idx_a as u16;
    let b = idx_b as u16;
    let mut changed = false;
    let mut i = 0usize;
    while i < EXT_SETS {
        let entry = unsafe { &mut *store::ext_slot_ptr(i) };
        let mut part = 0usize;
        while part < 7 {
            let cur = entry.equip_box_index[part];
            if cur == a {
                entry.equip_box_index[part] = b;
                changed = true;
            } else if cur == b {
                entry.equip_box_index[part] = a;
                changed = true;
            }
            part += 1;
        }
        i += 1;
    }
    if changed {
        store::mark_ext_modified();
    }
}

extern "C" fn detour_clear_decos_for_box(equip_box: u32, box_idx: u32) {
    let f: unsafe extern "C" fn(u32, u32) =
        unsafe { core::mem::transmute(orig_addr(SLOT_CLEAR_DECOS_FOR_BOX)) };
    unsafe { f(equip_box, box_idx) };

    if box_idx >= EMPTY_BOX_IDX as u32 {
        return;
    }
    store::sync_pending_load();
    let target = box_idx as u16;
    let mut changed = false;
    let mut i = 0usize;
    while i < EXT_SETS {
        let entry = unsafe { &mut *store::ext_slot_ptr(i) };
        let mut part = 0usize;
        while part < 7 {
            if entry.equip_box_index[part] == target {
                entry.equip_deco[part][0] = 0;
                entry.equip_deco[part][1] = 0;
                entry.equip_deco[part][2] = 0;
                changed = true;
            }
            part += 1;
        }
        i += 1;
    }
    if changed {
        store::mark_ext_modified();
    }
}

/// 完整替代 `0x148340`（因第 2 字为 PC 相对 `beq`，禁止经跳板执行原函数）。
extern "C" fn detour_find_myset_by_box(equip_box: u32, is_otomo: u32, box_idx: u32) -> u32 {
    if equip_box == 0 {
        return NOT_FOUND_MYSET;
    }
    let target = box_idx as u16;
    if is_otomo != 0 {
        let base = equip_box.wrapping_add(EQUIPBOX_OTOMO_MYSET_OFF);
        let bytes = (OTOMO_SETS * OTOMO_MYSET_SIZE) as u32;
        if !mem::mapped_integer(base, bytes, false) {
            return NOT_FOUND_MYSET;
        }
        let mut found = NOT_FOUND_MYSET;
        let mut i = 0usize;
        while i < OTOMO_SETS {
            let entry = base.wrapping_add((i * OTOMO_MYSET_SIZE) as u32);
            let w0 = unsafe { read_volatile(entry.wrapping_add(0x2A) as *const u16) };
            let w1 = unsafe { read_volatile(entry.wrapping_add(0x2C) as *const u16) };
            let w2 = unsafe { read_volatile(entry.wrapping_add(0x2E) as *const u16) };
            if w0 == target || w1 == target || w2 == target {
                found = i as u32;
            }
            i += 1;
        }
        return found;
    }

    store::sync_pending_load();
    let mut found = NOT_FOUND_MYSET;
    let mut i = 0usize;
    while i < VANILLA_SETS {
        if let Some(p) = game::vanilla_slot_ptr(equip_box, i) {
            if unsafe { (&*p).uses_box_idx(target) } {
                found = i as u32;
            }
        }
        i += 1;
    }
    let mut e = 0usize;
    while e < EXT_SETS {
        if unsafe { (&*store::ext_slot_ptr(e)).uses_box_idx(target) } {
            found = (VANILLA_SETS + e) as u32;
        }
        e += 1;
    }
    found
}

extern "C" fn detour_update_transmog_col(equip_box: u32, is_otomo: u32, box_idx: u32) {
    let f: unsafe extern "C" fn(u32, u32, u32) =
        unsafe { core::mem::transmute(orig_addr(SLOT_UPDATE_TRANSMOG_COL)) };
    unsafe { f(equip_box, is_otomo, box_idx) };

    if is_otomo != 0 || box_idx >= EMPTY_BOX_IDX as u32 {
        return;
    }
    store::sync_pending_load();
    let target = box_idx as u16;
    let mut changed = false;
    let mut i = 0usize;
    while i < EXT_SETS {
        if unsafe { (&*store::ext_slot_ptr(i)).uses_box_idx(target) } {
            if with_staged_slot0(equip_box, i, true, || unsafe {
                f(equip_box, 0, box_idx);
            })
            .is_some()
            {
                changed = true;
            }
        }
        i += 1;
    }
    if changed {
        store::mark_ext_modified();
    }
}

// =========================================================================
// 4. `sEquipBox` 装备组合读写与操作（下标 0..39 走原版，40..239 走扩展区）
// =========================================================================

extern "C" fn detour_get_hunter_myset(equip_box: u32, myset_no: u32) -> *mut HunterMySetInfo {
    store::sync_pending_load();
    let idx = myset_no as usize;
    if idx < VANILLA_SETS {
        let f: unsafe extern "C" fn(u32, u32) -> *mut HunterMySetInfo =
            unsafe { core::mem::transmute(orig_addr(SLOT_GET_HUNTER_MYSET)) };
        return unsafe { f(equip_box, myset_no) };
    }
    if idx < MAX_SETS {
        return store::ext_slot_ptr(idx - VANILLA_SETS);
    }
    null_mut()
}

extern "C" fn detour_check_equip_myset(equip_box: u32, myset_no: u32) -> u32 {
    store::sync_pending_load();
    let f: unsafe extern "C" fn(u32, u32) -> u32 =
        unsafe { core::mem::transmute(orig_addr(SLOT_CHECK_EQUIP_MYSET)) };
    let idx = myset_no as usize;
    if idx < VANILLA_SETS {
        return unsafe { f(equip_box, myset_no) };
    }
    if idx < MAX_SETS {
        return with_staged_slot0(equip_box, idx - VANILLA_SETS, false, || unsafe {
            f(equip_box, 0)
        })
        .unwrap_or(0);
    }
    0
}

extern "C" fn detour_equip_hunter_myset(equip_box: u32, myset_no: u32) -> u32 {
    store::sync_pending_load();
    let f: unsafe extern "C" fn(u32, u32) -> u32 =
        unsafe { core::mem::transmute(orig_addr(SLOT_EQUIP_HUNTER_MYSET)) };
    let idx = myset_no as usize;
    if idx < VANILLA_SETS {
        return unsafe { f(equip_box, myset_no) };
    }
    if idx < MAX_SETS {
        return with_staged_slot0(equip_box, idx - VANILLA_SETS, false, || unsafe {
            f(equip_box, 0)
        })
        .unwrap_or(0);
    }
    0
}

extern "C" fn detour_has_any_equip(equip_box: u32, is_otomo: u32, myset_no: u32) -> u32 {
    store::sync_pending_load();
    let idx = myset_no as usize;
    if is_otomo != 0 || idx < VANILLA_SETS {
        let f: unsafe extern "C" fn(u32, u32, u32) -> u32 =
            unsafe { core::mem::transmute(orig_addr(SLOT_HAS_ANY_EQUIP)) };
        return unsafe { f(equip_box, is_otomo, myset_no) };
    }
    if idx < MAX_SETS {
        let entry = unsafe { &*store::ext_slot_ptr(idx - VANILLA_SETS) };
        return u32::from(entry.has_any_equip());
    }
    0
}

extern "C" fn detour_register_myset(equip_box: u32, myset_no: u32) -> u32 {
    store::sync_pending_load();
    let f: unsafe extern "C" fn(u32, u32) -> u32 =
        unsafe { core::mem::transmute(orig_addr(SLOT_REGISTER_MYSET)) };
    let idx = myset_no as usize;
    if idx < VANILLA_SETS {
        return unsafe { f(equip_box, myset_no) };
    }
    if idx >= MAX_SETS {
        return 0;
    }
    let ext_idx = idx - VANILLA_SETS;
    let was_default = unsafe { game::is_empty_name(&*store::ext_slot_ptr(ext_idx)) };
    let ret = with_staged_slot0(equip_box, ext_idx, true, || unsafe { f(equip_box, 0) })
        .unwrap_or(0);
    if ret != 0 {
        // 原版对未命名槽位按 `slot + 1` 生成默认名（暂存槽 0 会写成"设置01"/"Set 01"），这里按实际编号重写。
        if was_default {
            let entry = unsafe { &mut *store::ext_slot_ptr(ext_idx) };
            game::format_default_set_name(&mut entry.name, (idx + 1) as u32);
        }
        store::mark_ext_modified();
    }
    ret
}

extern "C" fn detour_clear_hunter_myset(equip_box: u32, myset_no: u32) {
    store::sync_pending_load();
    let idx = myset_no as usize;
    if idx < VANILLA_SETS {
        let f: unsafe extern "C" fn(u32, u32) =
            unsafe { core::mem::transmute(orig_addr(SLOT_CLEAR_HUNTER_MYSET)) };
        unsafe { f(equip_box, myset_no) };
        return;
    }
    if idx < MAX_SETS {
        clear_ext_slot(equip_box, idx - VANILLA_SETS);
    }
}

extern "C" fn detour_check_myset_decos(equip_box: u32, myset_no: u32) -> u32 {
    store::sync_pending_load();
    let f: unsafe extern "C" fn(u32, u32) -> u32 =
        unsafe { core::mem::transmute(orig_addr(SLOT_CHECK_MYSET_DECOS)) };
    let idx = myset_no as usize;
    if idx < VANILLA_SETS {
        return unsafe { f(equip_box, myset_no) };
    }
    if idx < MAX_SETS {
        return with_staged_slot0(equip_box, idx - VANILLA_SETS, false, || unsafe {
            f(equip_box, 0)
        })
        .unwrap_or(1);
    }
    // 与原版 `0x147508` 越界分支一致：返回 1。
    1
}

extern "C" fn detour_has_any_set_equip(equip_box: u32, is_otomo: u32) -> u32 {
    store::sync_pending_load();
    let f: unsafe extern "C" fn(u32, u32) -> u32 =
        unsafe { core::mem::transmute(orig_addr(SLOT_HAS_ANY_SET_EQUIP)) };
    if unsafe { f(equip_box, is_otomo) } != 0 {
        return 1;
    }
    if is_otomo != 0 {
        return 0;
    }
    let limit = store::visible_ext_sets();
    let mut i = 0usize;
    while i < limit {
        if unsafe { (&*store::ext_slot_ptr(i)).has_any_equip() } {
            return 1;
        }
        i += 1;
    }
    0
}

extern "C" fn detour_has_any_set_reg(equip_box: u32, is_otomo: u32) -> u32 {
    store::sync_pending_load();
    let f: unsafe extern "C" fn(u32, u32) -> u32 =
        unsafe { core::mem::transmute(orig_addr(SLOT_HAS_ANY_SET_REG)) };
    if unsafe { f(equip_box, is_otomo) } != 0 {
        return 1;
    }
    if is_otomo != 0 {
        return 0;
    }
    let limit = store::visible_ext_sets();
    let mut i = 0usize;
    while i < limit {
        if !unsafe { game::is_empty_name(&*store::ext_slot_ptr(i)) } {
            return 1;
        }
        i += 1;
    }
    0
}

extern "C" fn detour_is_myset_reg(equip_box: u32, is_otomo: u32, myset_no: u32) -> u32 {
    store::sync_pending_load();
    let idx = myset_no as usize;
    if is_otomo != 0 || idx < VANILLA_SETS {
        let f: unsafe extern "C" fn(u32, u32, u32) -> u32 =
            unsafe { core::mem::transmute(orig_addr(SLOT_IS_MYSET_REG)) };
        return unsafe { f(equip_box, is_otomo, myset_no) };
    }
    if idx < MAX_SETS {
        return u32::from(!unsafe { game::is_empty_name(&*store::ext_slot_ptr(idx - VANILLA_SETS)) });
    }
    0
}

extern "C" fn detour_set_myset_name(equip_box: u32, is_otomo: u32, myset_no: u32, name_ptr: u32) {
    store::sync_pending_load();
    let idx = myset_no as usize;
    if is_otomo != 0 || idx < VANILLA_SETS {
        let f: unsafe extern "C" fn(u32, u32, u32, u32) =
            unsafe { core::mem::transmute(orig_addr(SLOT_SET_MYSET_NAME)) };
        unsafe { f(equip_box, is_otomo, myset_no, name_ptr) };
        return;
    }
    if idx >= MAX_SETS || name_ptr == 0 {
        return;
    }
    let dst = unsafe { (&mut *store::ext_slot_ptr(idx - VANILLA_SETS)).name.as_mut_ptr() };
    let mut i = 0usize;
    let mut ended = false;
    while i < MYSET_NAME_LEN - 1 {
        let b = if !ended && mem::mapped_integer(name_ptr.wrapping_add(i as u32), 1, false) {
            let v = unsafe { mem::rd8(name_ptr.wrapping_add(i as u32)) };
            if v == 0 {
                ended = true;
            }
            v
        } else {
            ended = true;
            0
        };
        unsafe { write_volatile(dst.add(i), b) };
        i += 1;
    }
    unsafe { write_volatile(dst.add(MYSET_NAME_LEN - 1), 0) };
    store::mark_ext_modified();
}

extern "C" fn detour_swap_mysets(equip_box: u32, is_otomo: u32, idx_a: u32, idx_b: u32) {
    store::sync_pending_load();
    let a = idx_a as usize;
    let b = idx_b as usize;
    if is_otomo != 0 || (a < VANILLA_SETS && b < VANILLA_SETS) {
        let f: unsafe extern "C" fn(u32, u32, u32, u32) =
            unsafe { core::mem::transmute(orig_addr(SLOT_SWAP_MYSETS)) };
        unsafe { f(equip_box, is_otomo, idx_a, idx_b) };
        return;
    }
    if a >= MAX_SETS || b >= MAX_SETS || a == b {
        return;
    }
    let ptr_a = if a < VANILLA_SETS {
        let Some(p) = game::vanilla_slot_ptr(equip_box, a) else {
            return;
        };
        p
    } else {
        store::ext_slot_ptr(a - VANILLA_SETS)
    };
    let ptr_b = if b < VANILLA_SETS {
        let Some(p) = game::vanilla_slot_ptr(equip_box, b) else {
            return;
        };
        p
    } else {
        store::ext_slot_ptr(b - VANILLA_SETS)
    };
    let mut tmp = MaybeUninit::<HunterMySetInfo>::uninit();
    unsafe {
        game::copy_entry_integer(tmp.as_mut_ptr(), ptr_a);
        game::copy_entry_integer(ptr_a, ptr_b);
        game::copy_entry_integer(ptr_b, tmp.as_ptr());
    }
    store::mark_ext_modified();
}

extern "C" fn detour_unregister_myset(equip_box: u32, is_otomo: u32, myset_no: u32) {
    store::sync_pending_load();
    let idx = myset_no as usize;
    if is_otomo != 0 || idx < VANILLA_SETS {
        let f: unsafe extern "C" fn(u32, u32, u32) =
            unsafe { core::mem::transmute(orig_addr(SLOT_UNREGISTER_MYSET)) };
        unsafe { f(equip_box, is_otomo, myset_no) };
        return;
    }
    if idx < MAX_SETS {
        let ext_idx = idx - VANILLA_SETS;
        let entry = unsafe { &*store::ext_slot_ptr(ext_idx) };
        if entry.has_any_equip() || !game::is_empty_name(entry) {
            clear_ext_slot(equip_box, ext_idx);
        }
    }
}

// =========================================================================
// 5. 存档保存与读取挂钩（`sFestaSaveData` `0x3E0980` / `0x3E0DB8`）
// =========================================================================

fn detect_slot_from_stream(festa_save: u32, stream: u32) -> u8 {
    if stream != 0 && mem::mapped_integer(stream, 0x10, false) {
        let cur = unsafe { mem::rd(stream.wrapping_add(0x08)) };
        let buf = unsafe { mem::rd(stream.wrapping_add(0x0C)) };
        if buf != 0 && cur >= buf && mem::mapped_integer(buf, 0x20, false) {
            let rel = cur.wrapping_sub(buf);
            let mut s = 0u32;
            while s < 3 {
                let off = unsafe { mem::rd(buf.wrapping_add(0x10 + s * 4)) };
                if off != 0 && rel == off {
                    return s as u8;
                }
                s += 1;
            }
        }
    }
    if festa_save != 0 && mem::mapped_integer(festa_save.wrapping_add(0x40), 4, false) {
        let slot = unsafe { mem::rd(festa_save.wrapping_add(0x40)) };
        if slot < 3 {
            return slot as u8;
        }
    }
    SLOT_NONE
}

extern "C" fn detour_save_commit_slot(festa_save: u32, slot_idx: u32) -> u32 {
    store::sync_pending_load();
    let f: unsafe extern "C" fn(u32, u32) -> u32 =
        unsafe { core::mem::transmute(orig_addr(SLOT_SAVE_COMMIT_SLOT)) };
    let ret = unsafe { f(festa_save, slot_idx) };
    if ret != 0 && slot_idx < 3 {
        store::schedule_save_slot(slot_idx as u8);
    }
    ret
}

extern "C" fn detour_load_slot_stream(festa_save: u32, stream: u32) {
    let slot = detect_slot_from_stream(festa_save, stream);
    let f: unsafe extern "C" fn(u32, u32) =
        unsafe { core::mem::transmute(orig_addr(SLOT_LOAD_SLOT_STREAM)) };
    unsafe { f(festa_save, stream) };
    if slot < 3 {
        store::schedule_load_slot(slot);
    }
}
