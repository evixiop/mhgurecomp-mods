//! 任务柜台与任务选择器挂钩（全量走 Forge 2.0.0 `forge_hook_create`，不写 `Patch`、不碰 VFP、不阻塞）。
//!
//! 共挂钩 6 个入口函数：
//! 1. `FN_UI_UPDATE` (`main+0x781e34`): 集会所/酒场按 `L` 进前一页「常接任务」；任意列表按 `Y` 登记/取消；
//!    常接页 `ZL/ZR` 调序、`-` / `B` 返回集会所；非阻塞驱动 DLC / `vq` / 按需任务异步加载；维护右下角提示栏。
//! 2. `FN_QLIST_FILL` (`main+0x54b994`): 常接模式下按分页填入最多 8 条已登记任务（兼容集会所/二名/DLC/村任务）。
//! 3. `FN_QLIST_UPDATE` (`main+0x54c130`): 常接页接取二名任务确认瞬间临时补齐 `category=0x11` 与 `deviant_id`，
//!    使原生特殊许可券校验与扣券完整生效。
//! 4. `FN_QLIST_DRAW` (`main+0x54d030`): 常接模式下将列表顶部标题栏设为原生字体的「常接任务」。
//! 5. `FN_COUNTER_ACCEPT` (`main+0x784e94`): 后台静默统计各任务接取次数并缓存任务名。
//! 6. `FN_QUEST_LOOKUP` (`main+0x3ba50c`): 为从常接页接取的跨区/村/DLC 任务提供按需解析兜底。

use core::ffi::c_void;
use core::ptr::{addr_of_mut, null_mut};
use core::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering::Relaxed};

use forge::log::prelude::*;

use crate::game::{self, QuestKind};
use crate::mem;
use crate::store::{
    self, ALLOW_VILLAGE, DEFAULT_OPEN_FAV, ENABLED, HIDE_LOCKED, SORT_MANUAL, SORT_MODE,
    TITLE_CAP, ToggleResult,
};
use crate::ingame_text as text;

/// `forge_hook_create` 返回的 `Hook` 记录静态槽（128 B 留足冗余，Forge 2.0.0 为 24 B）。
const HOOK_RECORD_BYTES: usize = 128;
const HOOK_COUNT: usize = 6;
const ARM_LDR_PC_M4: u32 = 0xE51F_F004;

const SLOT_UI_UPDATE: usize = 0;
const SLOT_QLIST_FILL: usize = 1;
const SLOT_QLIST_UPDATE: usize = 2;
const SLOT_QLIST_DRAW: usize = 3;
const SLOT_COUNTER_ACCEPT: usize = 4;
const SLOT_QUEST_LOOKUP: usize = 5;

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
static ORIG_FNS: [AtomicU32; HOOK_COUNT] = [
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
];
static ALL_HOOKS_OK: AtomicBool = AtomicBool::new(false);

// =========================================================================
// 运行时状态（仅游戏线程读写，使用原子量/受控静态槽，绝不加锁）
// =========================================================================

static IN_FAVORITES: AtomicBool = AtomicBool::new(false);
static IN_VILLAGE_MODE: AtomicBool = AtomicBool::new(false);
static GUIDE_ACTIVE: AtomicBool = AtomicBool::new(false);
static PENDING_REFRESH: AtomicBool = AtomicBool::new(false);
static HAS_PENDING_LOAD: AtomicBool = AtomicBool::new(false);
static REFRESH_RETRIES: AtomicU8 = AtomicU8::new(0);
static WAIT_FRAMES: AtomicU32 = AtomicU32::new(0);
static IN_LOOKUP_HOOK: AtomicBool = AtomicBool::new(false);

/// 当前开启柜台最近一次更新的帧计数（用于检测柜台关闭并清理资源与提示栏）。
static FRAME_COUNTER: AtomicU32 = AtomicU32::new(0);
static LAST_COUNTER_FRAME: AtomicU32 = AtomicU32::new(0);
static LAST_ACCEPTED_FROM_FAV: AtomicU32 = AtomicU32::new(0);

const DLC_IDLE: u8 = 0;
const DLC_LOADING: u8 = 1;
const DLC_DONE: u8 = 2;
const UI_STATE_DLC_LOAD: u8 = 4;
/// 异步等待 DLC / `vq` 完成的最大帧数（约 10 秒，60fps），避免在实机慢速 I/O 下过早放弃。
const MAX_WAIT_FRAMES: u32 = 600;

/// DLC 异步加载状态（按单次打开柜台会话管理：`0` 未尝试，`1` 加载中，`2` 本次会话已尝试/已就绪）。
static DLC_STATE: AtomicU8 = AtomicU8::new(DLC_IDLE);
/// 简/繁中文村任务文本包 `loc\arc\quest\vq` 自身引用（离集会所/酒场必释放，绝不带进狩猎）。
static VQ_ARC: AtomicU32 = AtomicU32::new(0);

/// 当前常接页持有的 DLC `rArchive*` 引用（防止 `sel+0xd970` 单槽覆盖释放前项导致野指针）。
static PAGE_DLC_ARCS: [AtomicU32; 8] = [
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
];

/// 当 `sel+0x24` 满 864 时用于临时托管按需加载的 `rQuestData*`，切页时释放。
static PAGE_EXTRA_RES: [AtomicU32; 8] = [
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
];

/// 本次柜台会话内 `call_dlc_load_arc` 仍返回 0 的配信任务（关柜台或 DLC 重载后清空）。
static SESSION_FAILED_DLC: [AtomicU32; 16] = [
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
];
static SESSION_FAILED_DLC_NEXT: AtomicU32 = AtomicU32::new(0);

/// 失败缓存（避免对不存在的 questData 每帧重复发起 `getResource`）。
static FAILED_LOADS: [AtomicU32; 16] = [
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
];
static FAILED_NEXT: AtomicU32 = AtomicU32::new(0);

/// 供 `getResource` 使用的静态 ASCII 路径缓冲区（仅游戏线程使用）。
static mut PATH_BUF: [u8; 64] = [0; 64];

pub fn hooks_ok() -> bool {
    ALL_HOOKS_OK.load(Relaxed)
}

pub fn request_refresh() {
    if IN_FAVORITES.load(Relaxed) {
        PENDING_REFRESH.store(true, Relaxed);
        REFRESH_RETRIES.store(0, Relaxed);
        WAIT_FRAMES.store(0, Relaxed);
    }
}

// =========================================================================
// 挂钩安装
// =========================================================================

fn check_prologue(offset: u32, expected: [u32; 2]) -> bool {
    let w0 = game::global_u32(offset);
    let w1 = game::global_u32(offset.wrapping_add(4));
    if (w0 == expected[0] && w1 == expected[1]) || w0 == ARM_LDR_PC_M4 {
        return true;
    }
    warn!(
        "[favorite_quests] main+{:x} prologue {:08x} {:08x}, expected {:08x} {:08x}",
        offset, w0, w1, expected[0], expected[1]
    );
    false
}

fn install_one(slot: usize, offset: u32, expected: [u32; 2], detour: *const c_void) -> bool {
    if !check_prologue(offset, expected) {
        return false;
    }
    let base = game::base();
    if base == 0 || base & 3 != 0 {
        return false;
    }
    let target = base.wrapping_add(offset);
    let mut orig: *const c_void = null_mut();
    let records = unsafe { &mut *addr_of_mut!(HOOK_RECORDS) };
    unsafe {
        hook_create(
            records[slot].as_mut_ptr().cast(),
            target as *const c_void,
            detour,
            &mut orig,
        );
    }
    if orig.is_null() {
        error!("[favorite_quests] forge_hook_create failed at main+{:x}", offset);
        return false;
    }
    let w0 = game::global_u32(offset);
    let w1 = game::global_u32(offset.wrapping_add(4));
    if w0 != ARM_LDR_PC_M4 || w1 != detour as u32 {
        error!(
            "[favorite_quests] hook verify failed at main+{:x}: got {:08x} {:08x}",
            offset, w0, w1
        );
        return false;
    }
    ORIG_FNS[slot].store(orig as u32, Relaxed);
    true
}

pub fn install() -> bool {
    let ok0 = install_one(
        SLOT_UI_UPDATE,
        game::FN_UI_UPDATE,
        game::FN_UI_UPDATE_WORDS,
        detour_ui_update as *const c_void,
    );
    let ok1 = install_one(
        SLOT_QLIST_FILL,
        game::FN_QLIST_FILL,
        game::FN_QLIST_FILL_WORDS,
        detour_qlist_fill as *const c_void,
    );
    let ok2 = install_one(
        SLOT_QLIST_UPDATE,
        game::FN_QLIST_UPDATE,
        game::FN_QLIST_UPDATE_WORDS,
        detour_qlist_update as *const c_void,
    );
    let ok3 = install_one(
        SLOT_QLIST_DRAW,
        game::FN_QLIST_DRAW,
        game::FN_QLIST_DRAW_WORDS,
        detour_qlist_draw as *const c_void,
    );
    let ok4 = install_one(
        SLOT_COUNTER_ACCEPT,
        game::FN_COUNTER_ACCEPT,
        game::FN_COUNTER_ACCEPT_WORDS,
        detour_counter_accept as *const c_void,
    );
    let ok5 = install_one(
        SLOT_QUEST_LOOKUP,
        game::FN_QUEST_LOOKUP,
        game::FN_QUEST_LOOKUP_WORDS,
        detour_quest_lookup as *const c_void,
    );
    let all = ok0 && ok1 && ok2 && ok3 && ok4 && ok5;
    ALL_HOOKS_OK.store(all, Relaxed);
    all
}

// =========================================================================
// 资源生命周期与异步加载管理（绝不自旋阻塞、绝不带 vq 进狩猎）
// =========================================================================

fn release_page_refs() {
    for slot in &PAGE_DLC_ARCS {
        let arc = slot.swap(0, Relaxed);
        if arc != 0 {
            game::call_res_release(arc);
        }
    }
    for slot in &PAGE_EXTRA_RES {
        let res = slot.swap(0, Relaxed);
        if res != 0 {
            game::call_res_release(res);
        }
    }
}

fn release_vq_arc() {
    let arc = VQ_ARC.swap(0, Relaxed);
    if arc != 0 {
        game::call_res_release(arc);
        info!("[favorite_quests] released loc\\arc\\quest\\vq");
    }
}

fn is_failed_load(q: u32) -> bool {
    for slot in &FAILED_LOADS {
        if slot.load(Relaxed) == q {
            return true;
        }
    }
    false
}

fn mark_failed_load(q: u32) {
    if is_failed_load(q) {
        return;
    }
    let idx = (FAILED_NEXT.fetch_add(1, Relaxed) as usize) % FAILED_LOADS.len();
    FAILED_LOADS[idx].store(q, Relaxed);
}

fn clear_session_failed_dlc() {
    for slot in &SESSION_FAILED_DLC {
        slot.store(0, Relaxed);
    }
    SESSION_FAILED_DLC_NEXT.store(0, Relaxed);
}

fn is_session_failed_dlc(q: u32) -> bool {
    for slot in &SESSION_FAILED_DLC {
        if slot.load(Relaxed) == q {
            return true;
        }
    }
    false
}

fn mark_session_failed_dlc(q: u32) {
    if is_session_failed_dlc(q) {
        return;
    }
    let idx = (SESSION_FAILED_DLC_NEXT.fetch_add(1, Relaxed) as usize) % SESSION_FAILED_DLC.len();
    SESSION_FAILED_DLC[idx].store(q, Relaxed);
}

/// 若 `[dlc_mgr + 0xfa8]` 已由柜台构造分配但仍全零，则按需静默启动 `FN_DLC_START` 载入配信列表。
/// 返回 `true` 表示配信列表当前仍在异步加载中。
fn start_dlc_load_if_needed() -> bool {
    if game::dlc_list_has_entries() {
        if DLC_STATE.load(Relaxed) == DLC_IDLE {
            DLC_STATE.store(DLC_DONE, Relaxed);
        }
        return false;
    }
    let state = DLC_STATE.load(Relaxed);
    if state == DLC_LOADING {
        return true;
    }
    if state == DLC_IDLE {
        if game::dlc_buf_ptr() == 0 {
            return false;
        }
        if game::dlc_loader_can_start() {
            if game::call_dlc_start() {
                DLC_STATE.store(DLC_LOADING, Relaxed);
                WAIT_FRAMES.store(0, Relaxed);
                return true;
            }
        } else if game::dlc_loader_busy() {
            return true;
        } else {
            // `loader+0x69 != 0`（额外数据不可用），本次柜台会话不再重复触发。
            DLC_STATE.store(DLC_DONE, Relaxed);
        }
    }
    false
}

fn write_path_cstr(bytes: &[u8]) -> *const u8 {
    let buf = unsafe { &mut *addr_of_mut!(PATH_BUF) };
    let n = bytes.len().min(buf.len() - 1);
    let mut i = 0;
    while i < n {
        buf[i] = bytes[i];
        i += 1;
    }
    buf[n] = 0;
    buf.as_ptr()
}

fn format_quest_data_path(q: u32) -> *const u8 {
    // "loc\quest\questData\questData_XXXXXXX\0" (37 bytes + NUL)
    const PREFIX: &[u8] = b"loc\\quest\\questData\\questData_";
    let buf = unsafe { &mut *addr_of_mut!(PATH_BUF) };
    let mut i = 0;
    while i < PREFIX.len() {
        buf[i] = PREFIX[i];
        i += 1;
    }
    let mut rem = q;
    let mut d = 7usize;
    while d > 0 {
        d -= 1;
        buf[PREFIX.len() + d] = b'0' + (rem % 10) as u8;
        rem /= 10;
    }
    buf[PREFIX.len() + 7] = 0;
    buf.as_ptr()
}

/// 简/繁中文下显示村任务前确保 `loc\arc\quest\vq` 已加载完毕；返回 true 表示文本包已就绪（或无需）。
fn ensure_vq_ready() -> bool {
    let lang = game::current_language();
    if lang != game::LANG_CHS && lang != game::LANG_CHT {
        return true;
    }
    let mut arc = VQ_ARC.load(Relaxed);
    if arc == 0 {
        let path = write_path_cstr(b"loc\\arc\\quest\\vq");
        arc = game::call_get_resource(game::DTI_ARCHIVE, path, 2);
        if arc == 0 {
            return true; // 找不到包时退回英文散文件，不阻塞
        }
        VQ_ARC.store(arc, Relaxed);
    }
    let flags = game::read_u32(arc.wrapping_add(game::RES_FLAGS)).unwrap_or(0);
    (flags & 1) != 0
}

fn extract_rquest_from_arc(arc: u32) -> u32 {
    if arc == 0 {
        return 0;
    }
    let count = game::read_u32(arc.wrapping_add(game::ARC_COUNT)).unwrap_or(0);
    if count == 0 {
        return 0;
    }
    let entries = game::read_u32(arc.wrapping_add(game::ARC_ENTRIES)).unwrap_or(0);
    if entries == 0 {
        return 0;
    }
    game::read_u32(entries.wrapping_add(count.wrapping_sub(1).wrapping_mul(4))).unwrap_or(0)
}

fn selector_contains_res(sel: u32, res: u32) -> bool {
    let list = game::read_u32(sel.wrapping_add(game::SEL_LIST)).unwrap_or(0);
    let n = game::read_u32(sel.wrapping_add(game::SEL_COUNT)).unwrap_or(0).min(game::SEL_LIST_MAX);
    if list == 0 {
        return false;
    }
    let mut i = 0;
    while i < n {
        if game::read_u32(list.wrapping_add(i * 4)).unwrap_or(0) == res {
            return true;
        }
        i += 1;
    }
    false
}

/// 将按需加载的 `rQuestData*` 并入 `sQuestSelector` 列表（若未满）；
/// 若已满则返回 `Some(res)` 交由调用方暂管于 `PAGE_EXTRA_RES`，否则返回 `None`。
fn track_loaded_quest_res(sel: u32, res: u32, allow_page_hold: bool) -> u32 {
    if sel == 0 || res == 0 {
        return 0;
    }
    if selector_contains_res(sel, res) {
        // `getResource` 增加了一次 refcount；sel 已持有，归还本次多余引用避免泄漏。
        game::call_res_release(res);
        return 0;
    }
    let list = game::read_u32(sel.wrapping_add(game::SEL_LIST)).unwrap_or(0);
    let n = game::read_u32(sel.wrapping_add(game::SEL_COUNT)).unwrap_or(0);
    if list != 0 && n < game::SEL_LIST_MAX {
        if game::write_u32(list.wrapping_add(n * 4), res) {
            let _ = game::write_u32(sel.wrapping_add(game::SEL_COUNT), n + 1);
            return 0;
        }
    }
    if allow_page_hold {
        res
    } else {
        game::call_res_release(res);
        0
    }
}

struct ResolveOut {
    rq: u32,
    pending: bool,
    dlc_arc: u32,
    extra_res: u32,
}

/// 解析某个常接任务的 `rQuestData*`（非阻塞，不直接改写 `PAGE_DLC_ARCS` / `PAGE_EXTRA_RES`，
/// 由调用方在整页解析完毕后再替换并释放旧页引用，避免刷新时无谓解压/提前释放）。
fn resolve_quest_for_page(sel: u32, q: u32, dlc_ready: bool) -> ResolveOut {
    let empty = ResolveOut { rq: 0, pending: false, dlc_arc: 0, extra_res: 0 };
    let kind = game::classify_quest(q);
    if kind == QuestKind::Unsupported {
        return empty;
    }

    // 1. DLC 活动任务：先确认 `[dlc_mgr + 0xfa8]` 已有真实条目（而非柜台刚分配的全零缓冲区），
    //    再调用 `FN_DLC_LOAD_ARC` 并由当前页独立持有 `rArchive*` 引用计数。
    if kind == QuestKind::DlcEvent {
        if !dlc_ready {
            let loading = start_dlc_load_if_needed();
            return ResolveOut { pending: loading, ..empty };
        }
        if !game::dlc_buf_contains(q) {
            return empty;
        }
        let arc = game::call_dlc_load_arc(q);
        if arc == 0 {
            return empty;
        }
        let arc_flags = game::read_u32(arc.wrapping_add(game::RES_FLAGS)).unwrap_or(0);
        if arc_flags & 1 == 0 {
            return ResolveOut { rq: 0, pending: true, dlc_arc: arc, extra_res: 0 };
        }
        let rq = extract_rquest_from_arc(arc);
        if rq == 0 {
            game::call_res_release(arc);
            return empty;
        }
        let flags = game::read_u32(rq.wrapping_add(game::RES_FLAGS)).unwrap_or(0);
        if flags & 1 == 0 {
            return ResolveOut { rq: 0, pending: true, dlc_arc: arc, extra_res: 0 };
        }
        if game::call_get_quest_data(rq) != 0 {
            return ResolveOut { rq, pending: false, dlc_arc: arc, extra_res: 0 };
        }
        game::call_res_release(arc);
        return empty;
    }

    // 2. 村任务且简/繁中文：必须先等 `loc\arc\quest\vq` 载入完毕，再查/载 questData，
    //    否则会读到英文散文件。
    if kind == QuestKind::Village && !ensure_vq_ready() {
        return ResolveOut { pending: true, ..empty };
    }

    // 3. 先查游戏原生的 `FN_QUEST_LOOKUP`（走原始 trampoline，避免触发自己的 lookup hook）。
    let orig_lookup = ORIG_FNS[SLOT_QUEST_LOOKUP].load(Relaxed);
    if orig_lookup != 0 && sel != 0 {
        let f: extern "C" fn(u32, u32) -> u32 = unsafe { core::mem::transmute(orig_lookup as usize) };
        let rq = f(sel, q);
        if rq != 0 {
            let flags = game::read_u32(rq.wrapping_add(game::RES_FLAGS)).unwrap_or(0);
            if flags & 1 == 0 {
                return ResolveOut { pending: true, ..empty };
            }
            return if game::call_get_quest_data(rq) != 0 {
                ResolveOut { rq, ..empty }
            } else {
                empty
            };
        }
    }

    // 4. 列表里没有（如集会所里的村任务、低上位集会所里的 G 级任务）：按需异步加载 `questData_%07u`。
    if is_failed_load(q) {
        return empty;
    }
    let path = format_quest_data_path(q);
    let res = game::call_get_resource(game::DTI_QUESTDATA, path, 2);
    if res == 0 {
        mark_failed_load(q);
        return empty;
    }
    let held = track_loaded_quest_res(sel, res, true);
    let flags = game::read_u32(res.wrapping_add(game::RES_FLAGS)).unwrap_or(0);
    if flags & 1 == 0 {
        ResolveOut { rq: 0, pending: true, dlc_arc: 0, extra_res: held }
    } else if game::call_get_quest_data(res) != 0 {
        ResolveOut { rq: res, pending: false, dlc_arc: 0, extra_res: held }
    } else {
        if held != 0 {
            game::call_res_release(held);
        }
        empty
    }
}

// =========================================================================
// 右下角按键提示栏同步（只操作本插件的标签，绝不干扰 villagehub / 游戏原生提示）
// =========================================================================

fn sync_guide(want_icon: u32, want_label: *const u8) {
    let want_ptr = want_label as u32;
    if want_ptr == 0 && !GUIDE_ACTIVE.load(Relaxed) {
        return;
    }
    let kg = game::call_guide_get();
    if kg == 0 || !mem::mapped_integer(kg, game::GUIDE_EXTRA + 32, true) {
        GUIDE_ACTIVE.store(false, Relaxed);
        return;
    }

    let mut have = false;
    let mut removed = false;
    let mut has_room = false;
    let mut i = 0u32;
    while i < 4 {
        let entry = kg.wrapping_add(game::GUIDE_EXTRA + i * 8);
        let icon = game::read_u32(entry).unwrap_or(u32::MAX);
        let label = game::read_u32(entry.wrapping_add(4)).unwrap_or(0);
        if icon == u32::MAX {
            has_room = true;
            i += 1;
            continue;
        }
        if !text::is_our_guide_label(label) {
            i += 1;
            continue;
        }
        if want_ptr != 0 && icon == want_icon && label == want_ptr && !have {
            have = true;
        } else {
            let _ = game::write_u32(entry, u32::MAX);
            let _ = game::write_u32(entry.wrapping_add(4), 0);
            removed = true;
            has_room = true;
        }
        i += 1;
    }

    if want_ptr != 0 && !have && has_room {
        game::call_guide_add(want_icon, want_label);
        have = true;
    } else if removed {
        let preset = game::read_u32(kg.wrapping_add(game::GUIDE_PRESET)).unwrap_or(0);
        let flags = game::read_u32(kg.wrapping_add(game::GUIDE_FLAGS)).unwrap_or(0);
        game::call_guide_show(kg, preset, flags, 1);
    }
    GUIDE_ACTIVE.store(have, Relaxed);
}

// =========================================================================
// 柜台页面切换与刷新
// =========================================================================

fn clear_counter_page_slots(cd: u32) {
    let _ = game::write_u16(cd.wrapping_add(game::CD_PAGE_COUNT), 0);
    let mut i = 0u32;
    while i < 8 {
        let _ = game::write_u32(cd.wrapping_add(game::CD_QUEST_IDS + i * 4), 0);
        let _ = game::write_u32(cd.wrapping_add(game::CD_QUEST_PTRS + i * 4), 0);
        let _ = game::write_u8(cd.wrapping_add(game::CD_ACCEPTABLE + i), 0);
        let _ = game::write_u8(cd.wrapping_add(game::CD_CLEARED + i), 0);
        i += 1;
    }
}

/// 按当前过滤设置与 DLC 可用状态收集可展示的常接任务列表（确保不含必然缺失的空洞项）。
fn collect_visible_quests(dlc_ready: bool) -> ([u32; store::MAX_FAVORITES], usize) {
    let sort_mode = SORT_MODE.load(Relaxed);
    let allow_village = ALLOW_VILLAGE.load(Relaxed);
    let hide_locked = HIDE_LOCKED.load(Relaxed);

    let (mut visible, raw_total) = store::with_store(|s| {
        s.collect_visible(sort_mode, allow_village, hide_locked, |q| {
            // DLC 活动任务不做村/普通锁过滤；其余检查存档解锁状态。
            if game::classify_quest(q) == QuestKind::DlcEvent {
                true
            } else {
                game::call_quest_unlocked(q)
            }
        })
    });

    // 无论 `hide_locked` 开或关，剔除已确认缺失的配信任务或永久加载失败的任务，
    // 防止 `cd+0x38[i] == 0` 触发 `cUIOQuestList::draw` (`main+0x617228`) 提前中断渲染。
    let mut kept = 0usize;
    let mut i = 0usize;
    while i < raw_total {
        let q = visible[i];
        let keep = match game::classify_quest(q) {
            QuestKind::DlcEvent => !dlc_ready || (game::dlc_buf_contains(q) && !is_session_failed_dlc(q)),
            _ => !is_failed_load(q),
        };
        if keep {
            visible[kept] = q;
            kept += 1;
        }
        i += 1;
    }
    (visible, kept)
}

fn commit_page_refs(new_dlc: [u32; 8], new_extra: [u32; 8]) {
    let mut i = 0usize;
    while i < 8 {
        let old_arc = PAGE_DLC_ARCS[i].swap(new_dlc[i], Relaxed);
        if old_arc != 0 {
            game::call_res_release(old_arc);
        }
        let old_res = PAGE_EXTRA_RES[i].swap(new_extra[i], Relaxed);
        if old_res != 0 {
            game::call_res_release(old_res);
        }
        i += 1;
    }
}

#[inline(never)]
fn fill_favorites_page(cd: u32, page_idx: u32) -> u32 {
    if cd == 0 || !mem::mapped_integer(cd, 0x1180, true) {
        return 0;
    }
    clear_counter_page_slots(cd);

    // 若常接列表含配信任务且 `[dlc_mgr + 0xfa8]` 尚未载入内容，立刻静默启动一次读取。
    if store::with_store(|s| s.has_dlc_favorites())
        && !game::dlc_list_has_entries()
        && DLC_STATE.load(Relaxed) == DLC_IDLE
    {
        let _ = start_dlc_load_if_needed();
    }
    let dlc_ready = game::dlc_list_has_entries() || DLC_STATE.load(Relaxed) == DLC_DONE;
    let (visible, total) = collect_visible_quests(dlc_ready);

    let mut new_dlc = [0u32; 8];
    let mut new_extra = [0u32; 8];
    let mut pending_extra = [0u32; 8];
    let mut pending_extra_len = 0usize;

    if total == 0 {
        commit_page_refs(new_dlc, new_extra);
        let still_loading = DLC_STATE.load(Relaxed) == DLC_LOADING;
        HAS_PENDING_LOAD.store(still_loading, Relaxed);
        PENDING_REFRESH.store(still_loading, Relaxed);
        return 0;
    }

    let sel = game::global_u32(game::G_SELECTOR);
    let player_ptr = game::read_u32(cd.wrapping_add(game::CD_PLAYER_PTR)).unwrap_or(0);
    let start = (page_idx as usize).saturating_mul(8);
    let mut out_slot = 0usize;
    let mut any_pending = false;
    let mut any_repack = false;

    let mut i = 0usize;
    while i < 8 && start + i < total {
        let q = visible[start + i];
        let res = resolve_quest_for_page(sel, q, dlc_ready);
        if res.rq != 0 {
            // 缓存读到的真实任务名供 ImGui 菜单展示。
            let mut title_tmp = [0u8; TITLE_CAP];
            let tlen = game::read_quest_title_into(res.rq, &mut title_tmp);
            if tlen > 0 {
                store::with_store_mut(|s| s.update_title(q, &title_tmp[..tlen]));
            }
            // 紧凑写入连续槽位 `0..out_slot`，绝不在中间留 `cd+0x38[k] == 0` 空洞，
            // 防止 `cUIOQuestList::draw` (`main+0x617228`) 遇空指针隐藏后续全部行。
            let s_u32 = out_slot as u32;
            let _ = game::write_u32(cd.wrapping_add(game::CD_QUEST_IDS + s_u32 * 4), q);
            let _ = game::write_u32(cd.wrapping_add(game::CD_QUEST_PTRS + s_u32 * 4), res.rq);
            let cleared = game::call_is_cleared(q);
            let _ = game::write_u8(cd.wrapping_add(game::CD_CLEARED + s_u32), cleared);
            let acceptable = if player_ptr == 0 {
                1
            } else {
                game::call_can_accept_mode(q, player_ptr)
            };
            let _ = game::write_u8(cd.wrapping_add(game::CD_ACCEPTABLE + s_u32), acceptable);
            new_dlc[out_slot] = res.dlc_arc;
            new_extra[out_slot] = res.extra_res;
            out_slot += 1;
        } else {
            if res.dlc_arc != 0 {
                // 未就绪的 DLC arc 暂存尾槽等待，无 pending 时立即释放。
                if res.pending && pending_extra_len < 8 {
                    pending_extra[pending_extra_len] = res.dlc_arc;
                    pending_extra_len += 1;
                } else {
                    game::call_res_release(res.dlc_arc);
                }
            }
            if res.extra_res != 0 {
                if res.pending && pending_extra_len < 8 {
                    pending_extra[pending_extra_len] = res.extra_res;
                    pending_extra_len += 1;
                } else {
                    game::call_res_release(res.extra_res);
                }
            }
            if res.pending {
                any_pending = true;
            } else if game::classify_quest(q) == QuestKind::DlcEvent && dlc_ready {
                mark_session_failed_dlc(q);
                any_repack = true;
            }
        }
        i += 1;
    }

    // 把仍在异步加载中的暂管资源放进 `new_extra` 的空闲尾槽，避免被立刻释放打断加载。
    let mut p = 0usize;
    let mut dst = out_slot;
    while p < pending_extra_len {
        while dst < 8 && new_extra[dst] != 0 {
            dst += 1;
        }
        if dst < 8 {
            new_extra[dst] = pending_extra[p];
            dst += 1;
        } else {
            game::call_res_release(pending_extra[p]);
        }
        p += 1;
    }

    // 先保有新页引用再释放旧页引用：同页刷新/调序可直接命中 `sResource` 缓存，零重复解压。
    commit_page_refs(new_dlc, new_extra);

    let _ = game::write_u16(cd.wrapping_add(game::CD_PAGE_COUNT), out_slot as u16);
    HAS_PENDING_LOAD.store(any_pending, Relaxed);
    if any_pending || any_repack {
        PENDING_REFRESH.store(true, Relaxed);
    } else {
        PENDING_REFRESH.store(false, Relaxed);
        REFRESH_RETRIES.store(0, Relaxed);
        WAIT_FRAMES.store(0, Relaxed);
    }
    total as u32
}

/// 从集会所等级/星级菜单切入「常接任务」列表页（`UI_STATE = 5`）。
fn enter_favorites(ui: u32) {
    let cd = ui.wrapping_add(game::UI_DATA_OFF);
    let qlist = ui.wrapping_add(game::UI_QLIST_OFF);
    if !mem::mapped_integer(cd, 0x1180, true) || !mem::mapped_integer(qlist, 0x60, true) {
        return;
    }
    IN_FAVORITES.store(true, Relaxed);
    PENDING_REFRESH.store(false, Relaxed);
    HAS_PENDING_LOAD.store(false, Relaxed);
    REFRESH_RETRIES.store(0, Relaxed);
    WAIT_FRAMES.store(0, Relaxed);
    // `category = 0x13`（原生猎喵直达类别）：按 B 退出列表时原生直接回到 state 1（集会所等级菜单）。
    let _ = game::write_u8(cd.wrapping_add(game::CD_CATEGORY), 0x13);
    let _ = game::write_u16(cd.wrapping_add(game::CD_STATE), game::UI_STATE_QLIST as u16);
    game::call_qlist_enter(qlist, cd, 0);
}

/// 刷新当前常接页并尽量保留目标全局下标的光标与页码。
fn refresh_favorites_at(ui: u32, desired_global: usize) {
    let cd = ui.wrapping_add(game::UI_DATA_OFF);
    let qlist = ui.wrapping_add(game::UI_QLIST_OFF);
    if !mem::mapped_integer(cd, 0x1180, true) || !mem::mapped_integer(qlist, 0x60, true) {
        return;
    }
    let prev_sub = game::read_u8(cd.wrapping_add(game::CD_SUBSTATE)).unwrap_or(1);
    // 通过 `FN_QLIST_ENTER` 重新初始化原生分页器（总条目数、总页数、每页8项）。
    game::call_qlist_enter(qlist, cd, 0);
    let total = game::read_u16(qlist.wrapping_add(game::QL_TOTAL_ITEMS)).unwrap_or(0) as usize;
    if total > 0 {
        let clamped = desired_global.min(total - 1);
        let page = (clamped / 8) as u16;
        let cursor = (clamped % 8) as u8;
        if page > 0 {
            let _ = game::write_u16(qlist.wrapping_add(game::QL_CUR_PAGE), page);
            let _ = fill_favorites_page(cd, page as u32);
        }
        let _ = game::write_u8(qlist.wrapping_add(game::QL_CURSOR), cursor);
        let _ = game::write_u16(cd.wrapping_add(game::CD_SEL_IDX), cursor as u16);
    }
    if prev_sub == 1 {
        let _ = game::write_u8(cd.wrapping_add(game::CD_SUBSTATE), 1);
    }
}

/// 从常接任务页直接返回集会所等级菜单（`UI_STATE = 1`）。
fn exit_favorites_to_hub(ui: u32) {
    let cd = ui.wrapping_add(game::UI_DATA_OFF);
    IN_FAVORITES.store(false, Relaxed);
    PENDING_REFRESH.store(false, Relaxed);
    HAS_PENDING_LOAD.store(false, Relaxed);
    release_page_refs();
    let _ = game::write_u16(cd.wrapping_add(game::CD_STATE), game::UI_STATE_RANK as u16);
    game::call_ui_rows(ui, cd);
}

fn current_selected_quest(cd: u32) -> (u32, u32, usize) {
    let sel_idx = game::read_u16(cd.wrapping_add(game::CD_SEL_IDX)).unwrap_or(0) as i16;
    let page_cnt = game::read_u16(cd.wrapping_add(game::CD_PAGE_COUNT)).unwrap_or(0) as i16;
    if sel_idx < 0 || sel_idx >= 8 || sel_idx >= page_cnt {
        return (0, 0, 0);
    }
    let idx = sel_idx as usize;
    let q = game::read_u32(cd.wrapping_add(game::CD_QUEST_IDS + (idx as u32) * 4)).unwrap_or(0);
    let rq = game::read_u32(cd.wrapping_add(game::CD_QUEST_PTRS + (idx as u32) * 4)).unwrap_or(0);
    (q, rq, idx)
}

fn cache_quest_title(q: u32, rq: u32) -> ([u8; TITLE_CAP], usize) {
    let mut buf = [0u8; TITLE_CAP];
    let len = if rq != 0 { game::read_quest_title_into(rq, &mut buf) } else { 0 };
    if len > 0 {
        store::with_store_mut(|s| s.update_title(q, &buf[..len]));
    }
    (buf, len)
}

// =========================================================================
// 6 个 Hook 入口函数
// =========================================================================

extern "C" fn detour_ui_update(ui: u32) {
    let orig_addr = ORIG_FNS[SLOT_UI_UPDATE].load(Relaxed);
    if orig_addr == 0 {
        return;
    }
    let orig: extern "C" fn(u32) = unsafe { core::mem::transmute(orig_addr as usize) };

    if ui == 0 || !mem::mapped_integer(ui, 0x2444, true) {
        orig(ui);
        return;
    }

    let now = FRAME_COUNTER.load(Relaxed);
    LAST_COUNTER_FRAME.store(now, Relaxed);

    if !ENABLED.load(Relaxed) {
        if IN_FAVORITES.load(Relaxed) {
            exit_favorites_to_hub(ui);
            sync_guide(0, core::ptr::null());
        }
        orig(ui);
        return;
    }

    let cd = ui.wrapping_add(game::UI_DATA_OFF);
    let qlist = ui.wrapping_add(game::UI_QLIST_OFF);
    let area = game::current_area_type().unwrap_or(0xFF);
    let in_hub = game::is_hub_area(area);
    let is_arena = game::read_u8(cd.wrapping_add(game::CD_IS_ARENA)).unwrap_or(0) != 0;
    let st_before = game::read_u8(cd.wrapping_add(game::CD_STATE)).unwrap_or(0xFF);
    let sub_before = game::read_u8(cd.wrapping_add(game::CD_SUBSTATE)).unwrap_or(0);
    let help_open = game::read_u8(ui.wrapping_add(game::UI_HELP_OPEN_OFF)).unwrap_or(0) != 0;

    // 柜台全新初始化（`uUIQuestCounter::init` 刚重新分配了全零 `[dlc_mgr + 0xfa8]`）：复位会话 DLC 状态。
    if st_before == game::UI_STATE_INIT {
        clear_session_failed_dlc();
        HAS_PENDING_LOAD.store(false, Relaxed);
        REFRESH_RETRIES.store(0, Relaxed);
        WAIT_FRAMES.store(0, Relaxed);
        if DLC_STATE.load(Relaxed) != DLC_LOADING {
            DLC_STATE.store(DLC_IDLE, Relaxed);
        }
    }

    // 非阻塞推进 DLC 异步加载；若玩家恰好在途进入原版活动任务加载态 (state 4, substate 0)，
    // 无缝把 `G_DLC_LOADER` 移交给原版 `0x54dda0`（substate 1）避免重复 `FN_DLC_START` 泄漏缓冲。
    if DLC_STATE.load(Relaxed) == DLC_LOADING {
        if st_before == UI_STATE_DLC_LOAD && sub_before == 0 {
            let _ = game::write_u8(cd.wrapping_add(game::CD_SUBSTATE), 1);
            DLC_STATE.store(DLC_DONE, Relaxed);
        } else if st_before != UI_STATE_DLC_LOAD && game::call_dlc_tick() {
            DLC_STATE.store(DLC_DONE, Relaxed);
            clear_session_failed_dlc();
            REFRESH_RETRIES.store(0, Relaxed);
            WAIT_FRAMES.store(0, Relaxed);
            if IN_FAVORITES.load(Relaxed) {
                PENDING_REFRESH.store(true, Relaxed);
            }
        }
    }

    // 检测当前是否在 MHGURecomp 的村任务模式下（集会所等级首行=0，村等级首行=4；星级菜单选定等级 0/2=村）。
    if in_hub && !is_arena {
        if st_before == game::UI_STATE_RANK {
            let r0 = game::read_u8(cd.wrapping_add(game::CD_RANK_TYPES)).unwrap_or(0);
            IN_VILLAGE_MODE.store(r0 == 4, Relaxed);
        } else if st_before == game::UI_STATE_STAR {
            let rk = game::read_u8(cd.wrapping_add(game::CD_SELECTED_RANK)).unwrap_or(1);
            IN_VILLAGE_MODE.store(rk == 0 || rk == 2, Relaxed);
        }
    } else {
        IN_VILLAGE_MODE.store(false, Relaxed);
    }

    // 若常接列表含配信任务，在进入集会所/酒场等级或星级菜单时立刻静默预读 `[dlc_mgr + 0xfa8]`，
    // 玩家按 L 进入常接任务页时可直接零延迟展示全部配信任务。
    if in_hub
        && !is_arena
        && !IN_VILLAGE_MODE.load(Relaxed)
        && (st_before == game::UI_STATE_RANK || st_before == game::UI_STATE_STAR)
        && DLC_STATE.load(Relaxed) == DLC_IDLE
        && store::with_store(|s| s.has_dlc_favorites())
    {
        let _ = start_dlc_load_if_needed();
    }

    // 若已离开 state 5（按 B 返回等级菜单，或接取任务进入 state 7/12/16），同步退出常接模式。
    if IN_FAVORITES.load(Relaxed) && st_before != game::UI_STATE_QLIST {
        IN_FAVORITES.store(false, Relaxed);
        PENDING_REFRESH.store(false, Relaxed);
        HAS_PENDING_LOAD.store(false, Relaxed);
        release_page_refs();
    }

    let trg = game::pad_trigger();

    // 1. 集会所/酒场、非村模式、等级/星级菜单下按 L -> 立即切入前一页「常接任务」
    //    必须在调用 `orig(ui)` 之前将 state 改为 5，使内层的 `villagehub:ui_update` 正常吃掉 L 边沿而不误切村任务！
    if in_hub
        && !is_arena
        && !IN_VILLAGE_MODE.load(Relaxed)
        && !help_open
        && (st_before == game::UI_STATE_RANK || st_before == game::UI_STATE_STAR)
        && (trg & game::PAD_BIT_L) != 0
    {
        enter_favorites(ui);
        game::call_play_se(1, 0x9A);
    }
    // 2. 在常接任务页内（主列表 substate=1，未弹确认框/帮助框）：处理 `-` 返回集会所、Y 取消登记、ZL/ZR 调序、异步刷新
    else if IN_FAVORITES.load(Relaxed)
        && st_before == game::UI_STATE_QLIST
        && sub_before == 1
        && !help_open
    {
        let cur_page = game::read_u16(qlist.wrapping_add(game::QL_CUR_PAGE)).unwrap_or(0) as usize;
        let (q, rq, cursor) = current_selected_quest(cd);
        let global_idx = cur_page.saturating_mul(8).saturating_add(cursor);

        if (trg & game::PAD_BIT_MINUS) != 0 {
            exit_favorites_to_hub(ui);
            game::call_play_se(0, 2);
        } else if (trg & game::PAD_BIT_Y) != 0 && q != 0 {
            let (title, tlen) = cache_quest_title(q, rq);
            let res = store::with_store_mut(|s| s.toggle_favorite(q, &title[..tlen]));
            match res {
                ToggleResult::Removed => {
                    game::call_play_se(0, 2);
                    refresh_favorites_at(ui, global_idx);
                }
                _ => game::call_play_se(0, 3),
            }
        } else if (trg & (game::PAD_BIT_ZL | game::PAD_BIT_ZR)) != 0 && q != 0 {
            if SORT_MODE.load(Relaxed) == SORT_MANUAL {
                // 按当前可见列表中的相邻项交换，避免中间夹杂隐藏项时按一次毫无视觉变化。
                let dlc_ready = game::dlc_list_has_entries() || DLC_STATE.load(Relaxed) == DLC_DONE;
                let (visible, total) = collect_visible_quests(dlc_ready);
                let mut vis_pos = None;
                let mut vi = 0usize;
                while vi < total {
                    if visible[vi] == q {
                        vis_pos = Some(vi);
                        break;
                    }
                    vi += 1;
                }
                let is_up = (trg & game::PAD_BIT_ZL) != 0;
                let moved_target = match vis_pos {
                    Some(pos) if is_up && pos > 0 => {
                        if store::with_store_mut(|s| s.swap_favorites(q, visible[pos - 1])) {
                            Some(pos - 1)
                        } else {
                            None
                        }
                    }
                    Some(pos) if !is_up && pos + 1 < total => {
                        if store::with_store_mut(|s| s.swap_favorites(q, visible[pos + 1])) {
                            Some(pos + 1)
                        } else {
                            None
                        }
                    }
                    _ => None,
                };
                if let Some(target) = moved_target {
                    game::call_play_se(0, 4);
                    refresh_favorites_at(ui, target);
                } else {
                    game::call_play_se(0, 3);
                }
            } else {
                game::call_play_se(0, 3);
            }
        } else if PENDING_REFRESH.load(Relaxed) {
            let vq_ok = {
                let arc = VQ_ARC.load(Relaxed);
                arc == 0 || (game::read_u32(arc.wrapping_add(game::RES_FLAGS)).unwrap_or(0) & 1) != 0
            };
            let dlc_ok = DLC_STATE.load(Relaxed) != DLC_LOADING && !game::dlc_loader_busy();
            if vq_ok && dlc_ok {
                let retries = REFRESH_RETRIES.fetch_add(1, Relaxed);
                if retries < 90 {
                    refresh_favorites_at(ui, global_idx);
                } else {
                    PENDING_REFRESH.store(false, Relaxed);
                    HAS_PENDING_LOAD.store(false, Relaxed);
                }
            } else if WAIT_FRAMES.fetch_add(1, Relaxed) >= MAX_WAIT_FRAMES {
                PENDING_REFRESH.store(false, Relaxed);
                HAS_PENDING_LOAD.store(false, Relaxed);
            }
        }
    }
    // 3. 在普通任务列表（state 5）或二名任务列表（state 11）中按 Y 一键登记 / 取消登记
    else if !is_arena
        && !help_open
        && (st_before == game::UI_STATE_QLIST || st_before == game::UI_STATE_DEVIANT_QLIST)
        && sub_before == 1
        && (trg & game::PAD_BIT_Y) != 0
    {
        let (q, rq, _) = current_selected_quest(cd);
        if q != 0 {
            let (title, tlen) = cache_quest_title(q, rq);
            let res = store::with_store_mut(|s| s.toggle_favorite(q, &title[..tlen]));
            match res {
                ToggleResult::Added => game::call_play_se(0, 6),
                ToggleResult::Removed => game::call_play_se(0, 2),
                ToggleResult::Full | ToggleResult::Invalid => game::call_play_se(0, 3),
            }
        }
    }

    // 调用内层（MHGURecomp villagehub + 原版 uUIQuestCounter::update）
    orig(ui);

    // 4. 可选：打开柜台默认直接落到「常接任务」页（默认关闭，用户可在 Forge 菜单开启）
    let st_after = game::read_u8(cd.wrapping_add(game::CD_STATE)).unwrap_or(0xFF);
    if st_before == game::UI_STATE_INIT
        && st_after == game::UI_STATE_RANK
        && in_hub
        && !is_arena
        && DEFAULT_OPEN_FAV.load(Relaxed)
    {
        let r0 = game::read_u8(cd.wrapping_add(game::CD_RANK_TYPES)).unwrap_or(0);
        let has_favs = store::with_store(|s| s.fav_len > 0);
        if r0 != 4 && has_favs {
            enter_favorites(ui);
        }
    }

    // 5. 同步右下角按键提示栏
    let st_now = game::read_u8(cd.wrapping_add(game::CD_STATE)).unwrap_or(0xFF);
    let sub_now = game::read_u8(cd.wrapping_add(game::CD_SUBSTATE)).unwrap_or(0);
    let help_now = game::read_u8(ui.wrapping_add(game::UI_HELP_OPEN_OFF)).unwrap_or(0) != 0;
    let lang = game::current_language();

    if st_now == game::UI_STATE_RANK {
        let r0 = game::read_u8(cd.wrapping_add(game::CD_RANK_TYPES)).unwrap_or(0);
        IN_VILLAGE_MODE.store(r0 == 4, Relaxed);
    } else if st_now == game::UI_STATE_STAR {
        let rk = game::read_u8(cd.wrapping_add(game::CD_SELECTED_RANK)).unwrap_or(1);
        IN_VILLAGE_MODE.store(rk == 0 || rk == 2, Relaxed);
    }

    if !is_arena && !help_now {
        if in_hub
            && !IN_VILLAGE_MODE.load(Relaxed)
            && (st_now == game::UI_STATE_RANK || st_now == game::UI_STATE_STAR)
        {
            sync_guide(game::ICON_PAD_L, text::guide_open_fav(lang));
        } else if (st_now == game::UI_STATE_QLIST || st_now == game::UI_STATE_DEVIANT_QLIST)
            && sub_now == 1
        {
            let (q, rq, _) = current_selected_quest(cd);
            if q != 0 && game::is_registrable(q) {
                // 顺便缓存浏览过的任务名（仅缓存空条目，避免高频写）
                if rq != 0 && store::with_store(|s| s.is_favorite(q) && s.cached_title(q).is_empty()) {
                    let _ = cache_quest_title(q, rq);
                }
                let is_fav = store::with_store(|s| s.is_favorite(q));
                sync_guide(game::ICON_PAD_Y, text::guide_toggle_fav(lang, is_fav));
            } else if IN_FAVORITES.load(Relaxed) {
                sync_guide(game::ICON_PAD_B, text::guide_back_hub(lang));
            } else {
                sync_guide(0, core::ptr::null());
            }
        } else if st_now != game::UI_STATE_INIT {
            sync_guide(0, core::ptr::null());
        }
    } else {
        sync_guide(0, core::ptr::null());
    }
}

extern "C" fn detour_qlist_fill(
    qlist_ui: u32,
    counter_data: u32,
    page_idx: u32,
    mode: u32,
    use_cache: u32,
) -> u32 {
    if ENABLED.load(Relaxed) && IN_FAVORITES.load(Relaxed) {
        return fill_favorites_page(counter_data, page_idx);
    }
    let orig_addr = ORIG_FNS[SLOT_QLIST_FILL].load(Relaxed);
    if orig_addr == 0 {
        return 0;
    }
    let orig: extern "C" fn(u32, u32, u32, u32, u32) -> u32 =
        unsafe { core::mem::transmute(orig_addr as usize) };
    orig(qlist_ui, counter_data, page_idx, mode, use_cache)
}

extern "C" fn detour_qlist_update(qlist_ui: u32, counter_data: u32, mode: u32) -> u32 {
    let orig_addr = ORIG_FNS[SLOT_QLIST_UPDATE].load(Relaxed);
    if orig_addr == 0 {
        return 0;
    }
    let orig: extern "C" fn(u32, u32, u32) -> u32 =
        unsafe { core::mem::transmute(orig_addr as usize) };

    if !ENABLED.load(Relaxed)
        || !IN_FAVORITES.load(Relaxed)
        || counter_data == 0
        || !mem::mapped_integer(counter_data, 0x1184, true)
    {
        return orig(qlist_ui, counter_data, mode);
    }

    // 当在常接页确认接取二名特殊许可任务（substate == 4）时，
    // 临时补齐 `category = 0x11` 与 `deviant_id`，使原生许可券检查与扣券完整运行。
    let sub = game::read_u8(counter_data.wrapping_add(game::CD_SUBSTATE)).unwrap_or(0);
    let accept_q = game::read_u32(counter_data.wrapping_add(game::CD_ACCEPT_QID)).unwrap_or(0);
    let dev_patch = if sub == 4 { game::deviant_index(accept_q) } else { None };

    if let Some(dev_id) = dev_patch {
        let old_cat = game::read_u8(counter_data.wrapping_add(game::CD_CATEGORY)).unwrap_or(0x13);
        let old_sel = game::read_u8(counter_data.wrapping_add(game::CD_DEVIANT_SEL)).unwrap_or(0);
        let mut old_row = [0u8; 6];
        let mut i = 0u32;
        while i < 6 {
            old_row[i as usize] =
                game::read_u8(counter_data.wrapping_add(game::CD_DEVIANT_TABLE + i)).unwrap_or(0);
            i += 1;
        }

        let _ = game::write_u8(counter_data.wrapping_add(game::CD_CATEGORY), 0x11);
        let _ = game::write_u8(counter_data.wrapping_add(game::CD_DEVIANT_SEL), 0);
        let _ = game::write_u8(counter_data.wrapping_add(game::CD_DEVIANT_TABLE + 4), dev_id);

        let ret = orig(qlist_ui, counter_data, mode);

        let _ = game::write_u8(counter_data.wrapping_add(game::CD_CATEGORY), old_cat);
        let _ = game::write_u8(counter_data.wrapping_add(game::CD_DEVIANT_SEL), old_sel);
        let mut j = 0u32;
        while j < 6 {
            let _ = game::write_u8(
                counter_data.wrapping_add(game::CD_DEVIANT_TABLE + j),
                old_row[j as usize],
            );
            j += 1;
        }
        ret
    } else {
        orig(qlist_ui, counter_data, mode)
    }
}

extern "C" fn detour_qlist_draw(qlist_ui: u32, counter_data: u32) {
    let orig_addr = ORIG_FNS[SLOT_QLIST_DRAW].load(Relaxed);
    if orig_addr == 0 {
        return;
    }
    let orig: extern "C" fn(u32, u32) = unsafe { core::mem::transmute(orig_addr as usize) };
    orig(qlist_ui, counter_data);

    if !ENABLED.load(Relaxed) || !IN_FAVORITES.load(Relaxed) || qlist_ui == 0 || counter_data == 0 {
        return;
    }
    let panel = game::read_u32(qlist_ui.wrapping_add(game::QL_PANEL_PTR)).unwrap_or(0);
    if panel == 0 {
        return;
    }
    let first_rq = game::read_u32(counter_data.wrapping_add(game::CD_QUEST_PTRS)).unwrap_or(0);
    let page_cnt = game::read_u16(counter_data.wrapping_add(game::CD_PAGE_COUNT)).unwrap_or(0);
    let empty = page_cnt == 0 || first_rq == 0;
    let loading = HAS_PENDING_LOAD.load(Relaxed) || DLC_STATE.load(Relaxed) == DLC_LOADING;
    let lang = game::current_language();
    game::call_ui_settext(panel, 0x0F, 4, text::ingame_header(lang, empty, loading));
}

extern "C" fn detour_counter_accept(counter_data: u32, quest_id: u32, mode: u32) {
    if ENABLED.load(Relaxed) && quest_id != 0 && (mode == 1 || mode == 2) && game::is_registrable(quest_id) {
        if IN_FAVORITES.load(Relaxed) {
            LAST_ACCEPTED_FROM_FAV.store(quest_id, Relaxed);
        }
        // 读取当前选中条目的任务名用于缓存。
        let mut title = [0u8; TITLE_CAP];
        let mut tlen = 0usize;
        if counter_data != 0 && mem::mapped_integer(counter_data, 0x58, false) {
            let (sel_q, sel_rq, _) = current_selected_quest(counter_data);
            if sel_q == quest_id && sel_rq != 0 {
                tlen = game::read_quest_title_into(sel_rq, &mut title);
            }
        }
        store::with_store_mut(|s| s.record_accept(quest_id, &title[..tlen]));
    }

    let orig_addr = ORIG_FNS[SLOT_COUNTER_ACCEPT].load(Relaxed);
    if orig_addr == 0 {
        return;
    }
    let orig: extern "C" fn(u32, u32, u32) = unsafe { core::mem::transmute(orig_addr as usize) };
    orig(counter_data, quest_id, mode);
}

extern "C" fn detour_quest_lookup(sel: u32, quest_id: u32) -> u32 {
    let orig_addr = ORIG_FNS[SLOT_QUEST_LOOKUP].load(Relaxed);
    if orig_addr == 0 {
        return 0;
    }
    let orig: extern "C" fn(u32, u32) -> u32 = unsafe { core::mem::transmute(orig_addr as usize) };
    let found = orig(sel, quest_id);
    if found != 0
        || !ENABLED.load(Relaxed)
        || sel == 0
        || !game::is_registrable(quest_id)
        || IN_LOOKUP_HOOK.swap(true, Relaxed)
    {
        return found;
    }

    let mut result = 0u32;
    let in_hub = game::current_area_type().map(game::is_hub_area).unwrap_or(false);
    let relevant = IN_FAVORITES.load(Relaxed)
        || LAST_ACCEPTED_FROM_FAV.load(Relaxed) == quest_id
        || store::with_store(|s| s.is_favorite(quest_id));

    if in_hub && relevant && !is_failed_load(quest_id) {
        match game::classify_quest(quest_id) {
            QuestKind::DlcEvent => {
                // 若当前页已持有该 DLC 的 rArchive*，直接复用。
                for slot in &PAGE_DLC_ARCS {
                    let arc = slot.load(Relaxed);
                    if arc == 0 || (game::read_u32(arc.wrapping_add(game::RES_FLAGS)).unwrap_or(0) & 1) == 0 {
                        continue;
                    }
                    let rq = extract_rquest_from_arc(arc);
                    if rq != 0 && (game::read_u32(rq.wrapping_add(game::RES_FLAGS)).unwrap_or(0) & 1) != 0 {
                        let cq = game::call_get_quest_data(rq);
                        if cq != 0 && game::read_u32(cq.wrapping_add(8)).unwrap_or(0) == quest_id {
                            result = rq;
                            break;
                        }
                    }
                }
            }
            QuestKind::Village | QuestKind::Hub | QuestKind::Deviant => {
                let kind = game::classify_quest(quest_id);
                if kind == QuestKind::Village {
                    let _ = ensure_vq_ready();
                }
                let path = format_quest_data_path(quest_id);
                let res = game::call_get_resource(game::DTI_QUESTDATA, path, 2);
                if res != 0 {
                    let _ = track_loaded_quest_res(sel, res, false);
                    result = orig(sel, quest_id);
                } else {
                    mark_failed_load(quest_id);
                }
            }
            QuestKind::Unsupported => {}
        }
    }

    IN_LOOKUP_HOOK.store(false, Relaxed);
    result
}

// =========================================================================
// 每帧清理（在 `forge_onImGuiFreeRender` 游戏线程调用）
// =========================================================================

pub fn tick_frame() {
    let now = FRAME_COUNTER.fetch_add(1, Relaxed).wrapping_add(1);

    // 1. 离开集会所/酒场（含出发进任务时 area_type 变 0xFF）：立即释放 vq 与全部页引用！
    let area = game::current_area_type().unwrap_or(0xFF);
    if !game::is_hub_area(area) {
        if IN_FAVORITES.swap(false, Relaxed) {
            PENDING_REFRESH.store(false, Relaxed);
            HAS_PENDING_LOAD.store(false, Relaxed);
        }
        // 若后台 DLC 读取仍在途，推进到完成以释放 `[loader + 0x28]` 临时 5 MB 缓冲再归零状态。
        if DLC_STATE.load(Relaxed) == DLC_LOADING {
            if game::call_dlc_tick() {
                DLC_STATE.store(DLC_IDLE, Relaxed);
                clear_session_failed_dlc();
            }
        } else if DLC_STATE.load(Relaxed) != DLC_IDLE {
            DLC_STATE.store(DLC_IDLE, Relaxed);
            clear_session_failed_dlc();
        }
        release_page_refs();
        release_vq_arc();
        LAST_ACCEPTED_FROM_FAV.store(0, Relaxed);
        if GUIDE_ACTIVE.load(Relaxed) {
            sync_guide(0, core::ptr::null());
        }
        return;
    }

    // 2. 柜台已关闭（连续 8 帧未触发 FN_UI_UPDATE）：清理提示栏、当前页临时引用并复位 DLC 会话状态。
    //    注意：此时仍在集会所/酒场，若刚接了中文村任务，`vq` 会保留到离开集会所/出发瞬间释放。
    let last = LAST_COUNTER_FRAME.load(Relaxed);
    if now.wrapping_sub(last) > 8 {
        if IN_FAVORITES.swap(false, Relaxed) {
            PENDING_REFRESH.store(false, Relaxed);
            HAS_PENDING_LOAD.store(false, Relaxed);
            release_page_refs();
        }
        if DLC_STATE.load(Relaxed) == DLC_LOADING {
            if game::call_dlc_tick() {
                DLC_STATE.store(DLC_IDLE, Relaxed);
                clear_session_failed_dlc();
            }
        } else if DLC_STATE.load(Relaxed) != DLC_IDLE {
            // `uUIQuestCounter::fini` (`main+0x781b64` -> `0x3687c`) 已释放 `[dlc_mgr + 0xfa8]`，
            // 下次打开柜台将重新分配全零缓冲，必须复位 `DLC_STATE` 以便重新加载。
            DLC_STATE.store(DLC_IDLE, Relaxed);
            clear_session_failed_dlc();
        }
        if GUIDE_ACTIVE.load(Relaxed) {
            sync_guide(0, core::ptr::null());
        }
    } else if DLC_STATE.load(Relaxed) == DLC_DONE && game::dlc_buf_ptr() == 0 {
        DLC_STATE.store(DLC_IDLE, Relaxed);
        clear_session_failed_dlc();
    }
}
