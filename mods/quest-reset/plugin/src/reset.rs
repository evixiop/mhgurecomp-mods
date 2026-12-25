//! 任务重开状态机与"立即回集会所", 逐条对应 `../../FB08F1D20FD1204F.txt`:
//!
//! * `[立即放弃任务ZR+ZL+↑]` → [`hub`]: `departure+0xD0`(u16) = 0, `+0x50` = 6;
//! * `[一键重置当前任务 L+R+→]` 三段 → [`restart`](阶段 0b)、[`tick`](阶段 0a / 1 / 2)。
//!
//! 与金手指的差别(都只为不崩溃, 不改游戏可见的行为):
//! * 写之前确认对象已映射; 指针链(`**flow`、计时器、阶段 2 对象)任何一环不可读就不写;
//! * 阶段 1/2 只推进**本插件发起**的重开, 不碰游戏或别的金手指留下的 `D68/D65`;
//! * 两个清猫饭 BL 用 Forge 补丁开关(见 `code.rs`), 重开结束(`quest+0xD68` 被游戏清 0)或
//!   超时后关闭;
//! * 空闲且未上锁时每帧不读任何游戏内存;
//! * **执行过"回集会所"、或重开没正常结束后上锁**(见 [`hold`]): 回集会所后 `departure` 会残留
//!   `+0x4C == 1 / +0x50 == 2`("任务进行中"), 守卫被骗过, 重开会写进集会所 = 卡死(2026-11-23
//!   Windows-MHGURecomp 实测)。上锁期间两条命令都拒绝, 直到看到 `quest`/`departure` 指针或
//!   `departure+0xE0` 变化(游戏换了任务会话)才解锁; 菜单也可手动解锁。

use core::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering::Relaxed};

use forge::log::prelude::*;

use crate::code;
use crate::game::{self, r8, r16, r32, w8, w16, w32};

// quest 对象
/// 重开在途时 = 原任务 ID(来自 `departure+0xE0`); 游戏开始新任务时清 0。
const Q_ID: u32 = 0xD68;
/// 金手指自己的步骤字节: 1 → 2 → 13。
const Q_STEP: u32 = 0xD65;
const Q_STATE: u32 = 0x1E0;
// departure 对象
const D_PHASE: u32 = 0x4C;
const D_50: u32 = 0x50;
const D_51: u32 = 0x51;
const D_A4: u32 = 0xA4;
const D_COUNTDOWN: u32 = 0xD0;
const D_QUEST_ID: u32 = 0xE0;
// cQuestScene 对象(*(*TIMER_HOLDER + 0x3830))
const S_END_STEP: u32 = 0x06;
const S_SUBSTEP: u32 = 0x07;
const S_TIMER: u32 = 0xBC;
const S_MODE: u32 = 0xC4;

/// 600 帧: 金手指写进 `departure+0xD0` 的值, 也是阶段 1 计时窗口的上限。
const WAIT: u32 = 600;
/// 重开在途超过这么多帧(约 5 分钟 @60)仍没结束就放弃, 把清猫饭的 BL 还原。
const TIMEOUT_FRAMES: u32 = 60 * 60 * 5;

pub const IDLE: u8 = 0;
pub const RESTARTING: u8 = 1;
pub const RESTARTING_NO_MEAL: u8 = 2;
pub const DONE: u8 = 3;
pub const HUB: u8 = 4;
pub const NOT_IN_QUEST: u8 = 5;
pub const NOT_RUNNING: u8 = 6;
pub const BUSY: u8 = 7;
pub const TIMED_OUT: u8 = 8;
pub const LOCKED: u8 = 9;
pub const REARMED: u8 = 10;

static ACTIVE: AtomicBool = AtomicBool::new(false);
/// 上锁时记下的会话: (quest 指针, departure 指针, `departure+0xE0`)。
static HELD: AtomicBool = AtomicBool::new(false);
static HELD_QUEST: AtomicU32 = AtomicU32::new(0);
static HELD_DEPART: AtomicU32 = AtomicU32::new(0);
static HELD_ID: AtomicU32 = AtomicU32::new(0);
/// 上锁后是否看到过 `departure` 离开"进行中"(4C/50 不是 1/2)。
static HELD_LEFT: AtomicBool = AtomicBool::new(false);
static FRAMES: AtomicU32 = AtomicU32::new(0);
/// 最近看到的 `quest+0xD65`, 给菜单显示(菜单线程不读游戏内存)。
static STEP: AtomicU8 = AtomicU8::new(0);
static STATUS: AtomicU8 = AtomicU8::new(IDLE);
/// 当前在途的重开是否从任务完成后触发(仍留在任务地图 `cQuestScene`)。
static POST_CLEAR: AtomicBool = AtomicBool::new(false);
/// 重开 DLC 任务(`101xxxx`/`111xxxx`/`102xxxx`/`112xxxx`)时在阶段 0b 保存的静态头:
/// 回集会所时 `main+0xFD90 -> 0x3B6290 -> 0x3AE60` 会清零 `DLC_FIX_BUF[0..8]` 与
/// `DLC_CHL_BUF[0..8]` 并释放 `quest+0xD96C`, 但不覆盖 `+8..` 的 ARC 原始载荷;
/// 阶段 2 在触发重新出发前恢复缓冲头并调用 `main+0x3AE90` 重建 `quest+0xD96C`。
static SAVED_DLC_ID: AtomicU32 = AtomicU32::new(0);
static SAVED_DLC_SIZE: AtomicU32 = AtomicU32::new(0);
static SAVED_CHL_ID: AtomicU32 = AtomicU32::new(0);
static SAVED_CHL_WORD1: AtomicU32 = AtomicU32::new(0);
/// 当前重开周期是否已在 `main+0xFD90` 清零后完成过一次早期恢复。
static DLC_RESTORED: AtomicBool = AtomicBool::new(false);

pub fn active() -> bool {
    ACTIVE.load(Relaxed)
}

pub fn step() -> u8 {
    STEP.load(Relaxed)
}

pub fn status() -> u8 {
    STATUS.load(Relaxed)
}

pub fn status_text(status: u8) -> &'static str {
    match status {
        RESTARTING => "Restarting: quest abandoned, meal kept. Keep playing.",
        RESTARTING_NO_MEAL => "Restarting (meal hooks unavailable: meal will be cleared).",
        DONE => "Restart finished: the quest started again.",
        HUB => "Abandoned: returning to the hub / village.",
        NOT_IN_QUEST => "Refused: not in a quest.",
        NOT_RUNNING => "Refused: quest is not running (starting, ending or results).",
        BUSY => "Refused: a restart is already in flight.",
        TIMED_OUT => "Restart timed out; meal hooks restored. Locked until a new quest.",
        LOCKED => "Refused: locked since the last abandon; unlocks when a new quest starts.",
        REARMED => "Unlocked: a new quest session was seen.",
        _ => "Idle.",
    }
}

pub fn held() -> bool {
    HELD.load(Relaxed)
}

/// 菜单的手动解锁(只改原子量)。
pub fn unlock() {
    HELD.store(false, Relaxed);
}

/// 当前会话: quest、departure 都已映射时返回 (quest, departure, `departure+0xE0`)。
fn session() -> Option<(u32, u32, u32)> {
    let quest = game::quest()?;
    let depart = game::departure()?;
    Some((quest, depart, unsafe { r32(depart + D_QUEST_ID) }))
}

fn held_session() -> Option<(u32, u32, u32)> {
    Some((HELD_QUEST.load(Relaxed), HELD_DEPART.load(Relaxed), HELD_ID.load(Relaxed)))
}

/// 记下当前会话并上锁; 没有会话就不必上锁。只在游戏线程调用。
fn hold() {
    let Some((quest, depart, id)) = session() else {
        HELD.store(false, Relaxed);
        return;
    };
    HELD_QUEST.store(quest, Relaxed);
    HELD_DEPART.store(depart, Relaxed);
    HELD_ID.store(id, Relaxed);
    HELD_LEFT.store(false, Relaxed);
    HELD.store(true, Relaxed);
    let (phase, b50) = unsafe { (r32(depart + D_PHASE), r8(depart + D_50)) };
    info!(
        "[quest_reset] locked: quest {:08x} departure {:08x} id {:x} phase {} +0x50 {}",
        quest, depart, id, phase, b50
    );
}

/// 上锁期间每帧, 两种情况解锁:
/// * 会话变了(指针或 `+0xE0` 不同, 或对象没了);
/// * 同一组对象, 但 `departure` 先离开"进行中"、又回到 1/2(同一个任务再出发一次)。
fn watch_hold() {
    let now = session();
    if now == held_session() {
        let Some((_, depart, _)) = now else { return };
        let running = unsafe { r32(depart + D_PHASE) == 1 && r8(depart + D_50) == 2 };
        if !running {
            HELD_LEFT.store(true, Relaxed);
            return;
        }
        if !HELD_LEFT.load(Relaxed) {
            return;
        }
    }
    HELD.store(false, Relaxed);
    match now {
        Some((quest, depart, id)) => {
            let (phase, b50) = unsafe { (r32(depart + D_PHASE), r8(depart + D_50)) };
            info!(
                "[quest_reset] session changed: quest {:08x} departure {:08x} id {:x} phase {} +0x50 {}",
                quest, depart, id, phase, b50
            );
        }
        None => info!("[quest_reset] session changed: quest / departure object gone"),
    }
    report(REARMED);
}

fn report(status: u8) -> u8 {
    STATUS.store(status, Relaxed);
    info!("[quest_reset] {}", status_text(status));
    status
}

fn clear_saved_dlc() {
    SAVED_DLC_ID.store(0, Relaxed);
    SAVED_DLC_SIZE.store(0, Relaxed);
    SAVED_CHL_ID.store(0, Relaxed);
    SAVED_CHL_WORD1.store(0, Relaxed);
    DLC_RESTORED.store(false, Relaxed);
}

/// 阶段 0b 捕获 DLC 任务缓冲头; 普通任务直接放行并清空缓存。
/// 若 DLC 缓冲缺失或损坏, 拒绝重开以免回集会所后在任务加载状态 3 卡死。
fn capture_dlc(quest_id: u32) -> bool {
    if !game::is_dlc_quest(quest_id) {
        clear_saved_dlc();
        return true;
    }
    if !game::dlc_helpers_ready() || game::dlc_mgr().is_none() {
        warn!(
            "[quest_reset] DLC quest {:07} refused: DLC helpers or manager unavailable",
            quest_id
        );
        clear_saved_dlc();
        return false;
    }
    let Some(fix_buf) = game::dlc_fix_buf(false) else {
        warn!("[quest_reset] DLC quest {:07} refused: fix buffer unmapped", quest_id);
        clear_saved_dlc();
        return false;
    };
    let (fix_id, fix_size, magic) =
        unsafe { (r32(fix_buf), r32(fix_buf + 4), r32(fix_buf + 8)) };
    if fix_id != quest_id
        || !(12..=game::DLC_FIX_MAX_SIZE).contains(&fix_size)
        || magic != game::ARC_MAGIC
    {
        warn!(
            "[quest_reset] DLC quest {:07} refused: fix buf id {:07} size {} magic {:08x}",
            quest_id, fix_id, fix_size, magic
        );
        clear_saved_dlc();
        return false;
    }
    let (chl_id, chl_w1) = match game::dlc_chl_buf(false) {
        Some(chl_buf) => unsafe {
            let id = r32(chl_buf);
            if id == quest_id { (id, r32(chl_buf + 4)) } else { (0, 0) }
        },
        None => (0, 0),
    };
    SAVED_DLC_ID.store(fix_id, Relaxed);
    SAVED_DLC_SIZE.store(fix_size, Relaxed);
    SAVED_CHL_ID.store(chl_id, Relaxed);
    SAVED_CHL_WORD1.store(chl_w1, Relaxed);
    DLC_RESTORED.store(false, Relaxed);
    info!(
        "[quest_reset] captured DLC quest {:07} ({} B, chl {:07})",
        fix_id, fix_size, chl_id
    );
    true
}

/// 阶段 2 在 `Q_STATE = 4` 前恢复 DLC 缓冲头并重建 `quest+0xD96C`(`mpQuestArchiveFixDL`),
/// 使 `NowLoading` (`main+0x5C5E74`) 正常显示任务文本且任务加载状态 3 (`main+0x72D8`/`0x8CFC`) 不卡死。
fn restore_dlc(quest: u32) -> bool {
    let saved_id = SAVED_DLC_ID.load(Relaxed);
    if saved_id == 0 {
        return true;
    }
    let saved_size = SAVED_DLC_SIZE.load(Relaxed);
    let saved_chl_id = SAVED_CHL_ID.load(Relaxed);
    let saved_chl_w1 = SAVED_CHL_WORD1.load(Relaxed);

    let current_id = unsafe { r32(quest + Q_ID) };
    if current_id != saved_id {
        error!(
            "[quest_reset] DLC restore aborted: quest+0xD68 is {:07}, expected {:07}",
            current_id, saved_id
        );
        return false;
    }
    let (Some(fix_buf), Some(arc_slot), Some(dlc_mgr)) =
        (game::dlc_fix_buf(true), game::quest_dlc_arc_slot(quest), game::dlc_mgr())
    else {
        error!(
            "[quest_reset] DLC quest {:07} restore aborted: buffer, slot or manager unavailable",
            saved_id
        );
        return false;
    };
    if !game::dlc_helpers_ready() {
        error!("[quest_reset] DLC quest {:07} restore aborted: helpers unavailable", saved_id);
        return false;
    }
    let magic = unsafe { r32(fix_buf + 8) };
    if magic != game::ARC_MAGIC {
        error!(
            "[quest_reset] DLC quest {:07} restore aborted: ARC magic {:08x}",
            saved_id, magic
        );
        return false;
    }
    unsafe {
        w32(fix_buf, saved_id);
        w32(fix_buf + 4, saved_size);
    }
    let mut chl_written = None;
    if saved_chl_id == saved_id
        && let Some(chl_buf) = game::dlc_chl_buf(true)
    {
        unsafe {
            w32(chl_buf, saved_chl_id);
            w32(chl_buf + 4, saved_chl_w1);
        }
        chl_written = Some(chl_buf);
    }
    let old_arc = unsafe { r32(arc_slot) };
    if old_arc != 0 {
        game::call_res_release(old_arc);
        unsafe { w32(arc_slot, 0) };
    }
    let arc = game::call_dlc_create_arc(dlc_mgr);
    if arc == 0 {
        unsafe {
            w32(fix_buf, 0);
            w32(fix_buf + 4, 0);
            if let Some(chl_buf) = chl_written {
                w32(chl_buf, 0);
                w32(chl_buf + 4, 0);
            }
        }
        error!(
            "[quest_reset] DLC quest {:07} create_fix_arc returned 0; aborted in hub",
            saved_id
        );
        return false;
    }
    unsafe { w32(arc_slot, arc) };
    DLC_RESTORED.store(true, Relaxed);
    info!(
        "[quest_reset] restored DLC quest {:07} (arc {:08x}, {} B)",
        saved_id, arc, saved_size
    );
    true
}

/// 在回集会所后尽早确保 DLC 缓冲与 `quest+0xD96C` 就位:
/// * `force == false`(阶段 2 等待期间每帧): 在 `main+0xFD90` / `0xFDC4` 清零 `DLC_FIX_BUF[0]`
///   (或早期恢复后 `quest+0xD96C` 再被清零)的当帧立即恢复, 抢在集会所加载完成触发 MHGURecomp
///   `[vqhub]` 从散文件加载无简/繁中 `rQuestData` 占位之前完成;
/// * `force == true`(阶段 2 即将写 `Q_STATE = 4` 前): 最终兜底确认 `DLC_FIX_BUF[0]` 与
///   `quest+0xD96C` 均有效, 否则安全中止在集会所。
fn ensure_dlc_restored(quest: u32, force: bool) -> bool {
    let saved_id = SAVED_DLC_ID.load(Relaxed);
    if saved_id == 0 {
        return true;
    }
    let (Some(fix_buf), Some(arc_slot)) =
        (game::dlc_fix_buf(false), game::quest_dlc_arc_slot(quest))
    else {
        return !force;
    };
    let (fix_id, cur_arc) = unsafe { (r32(fix_buf), r32(arc_slot)) };
    if fix_id == saved_id && cur_arc != 0 {
        return true;
    }
    if !force && fix_id == saved_id && !DLC_RESTORED.load(Relaxed) {
        // `main+0xFD90` 尚未执行, 仍在离开任务途中, 继续等待。
        return true;
    }
    restore_dlc(quest)
}

/// 任务已完成(主目标达成或副任务达成)且仍在任务地图(`cQuestScene`, `departure+0xA4 != 0`)。
/// 排除任务失败(`+0x50 == 5`)、已放弃(`+0x50 == 6`)、任务中切区(`+0x4C == 2`, `+0x50 == 8`)
/// 与结算画面(`+0xA4 == 0`)。
unsafe fn is_cleared_in_quest(depart: u32) -> bool {
    unsafe {
        if r32(depart + D_A4) == 0 {
            return false;
        }
        if !matches!(r32(depart + D_PHASE), 3 | 4) {
            return false;
        }
        let b50 = r8(depart + D_50);
        let b51 = r8(depart + D_51);
        (matches!(b50, 3 | 4) && b51 == 4) || (matches!(b50, 7 | 4) && b51 == 7)
    }
}

/// 仅在尚未进入黑屏淡出(`substep <= 2`)或仍在模式 0 过渡前, 将 `S_TIMER`(有符号 i32) 清零。
unsafe fn skip_scene_timer(scene: u32) {
    unsafe {
        let mode = r32(scene + S_MODE);
        let end_step = r8(scene + S_END_STEP);
        let substep = r8(scene + S_SUBSTEP);
        let can_skip = mode == 0 || (mode == 2 && (end_step == 0 || (end_step == 1 && substep <= 2)));
        if can_skip && (r32(scene + S_TIMER) as i32) > 0 {
            w32(scene + S_TIMER, 0);
        }
    }
}

/// 阶段 0b: 当前任务改成"重开"请求。
pub fn restart(allow_after_clear: bool) -> u8 {
    report(try_restart(allow_after_clear))
}

fn try_restart(allow_after_clear: bool) -> u8 {
    if active() {
        return BUSY;
    }
    if held() {
        return LOCKED;
    }
    let (Some(quest), Some(depart)) = (game::quest(), game::departure()) else {
        return NOT_IN_QUEST;
    };
    let running = unsafe {
        r32(depart + D_PHASE) == 1 && r8(depart + D_50) == 2 && r8(depart + D_51) == 0
    };
    let post_clear = !running && allow_after_clear && unsafe { is_cleared_in_quest(depart) };
    if !running && !post_clear {
        return NOT_RUNNING;
    }
    let scene = if post_clear {
        let Some(scene) = game::quest_scene() else {
            return NOT_RUNNING;
        };
        if !matches!(unsafe { r32(scene + S_MODE) }, 0 | 2) {
            return NOT_RUNNING;
        }
        Some(scene)
    } else {
        None
    };
    unsafe {
        if r32(quest + Q_ID) != 0 || r8(quest + Q_STEP) != 0 {
            return BUSY;
        }
    }
    let carried = unsafe { r32(depart + D_QUEST_ID) };
    if carried == 0 {
        return NOT_RUNNING;
    }
    let Some(flag) = game::flow_flag() else {
        return NOT_RUNNING;
    };
    if !capture_dlc(carried) {
        return NOT_RUNNING;
    }
    let kept = code::meal(true);
    unsafe {
        w32(quest + Q_ID, carried);
        w8(quest + Q_STEP, 1);
        w32(depart + D_COUNTDOWN, if post_clear { 0 } else { WAIT });
        w8(flag, 2);
        w8(depart + D_51, 6);
        w8(depart + D_50, 6);
        if let Some(scene) = scene {
            skip_scene_timer(scene);
        } else {
            w32(depart + D_PHASE, 3);
        }
    }
    POST_CLEAR.store(post_clear, Relaxed);
    FRAMES.store(0, Relaxed);
    STEP.store(1, Relaxed);
    ACTIVE.store(true, Relaxed);
    if kept { RESTARTING } else { RESTARTING_NO_MEAL }
}

/// `[立即放弃任务]`: 正常放弃, 回集会所 / 村(猫饭照常清空)。
pub fn hub(allow_after_clear: bool) -> u8 {
    report(try_hub(allow_after_clear))
}

fn try_hub(allow_after_clear: bool) -> u8 {
    if active() {
        return BUSY;
    }
    if held() {
        return LOCKED;
    }
    let (Some(_), Some(depart)) = (game::quest(), game::departure()) else {
        return NOT_IN_QUEST;
    };
    let running = unsafe { r32(depart + D_PHASE) == 1 && r8(depart + D_50) == 2 };
    if running {
        unsafe {
            w16(depart + D_COUNTDOWN, 0);
            w8(depart + D_50, 6);
        }
    } else if allow_after_clear && unsafe { is_cleared_in_quest(depart) } {
        let Some(scene) = game::quest_scene() else {
            return NOT_RUNNING;
        };
        if !matches!(unsafe { r32(scene + S_MODE) }, 0 | 2) {
            return NOT_RUNNING;
        }
        unsafe {
            w32(depart + D_COUNTDOWN, 0);
            if let Some(flag) = game::flow_flag() {
                w8(flag, 2);
            }
            w8(depart + D_51, 6);
            w8(depart + D_50, 6);
            skip_scene_timer(scene);
        }
    } else {
        return NOT_RUNNING;
    }
    // 回到集会所后 departure 仍是 1/2, 守卫分不出; 上锁到下一个任务会话。
    hold();
    HUB
}

/// 每帧: 推进在途的重开; 空闲时直接返回。
pub fn tick(diag: bool) {
    if !active() {
        if held() {
            watch_hold();
        }
        return;
    }
    let frames = FRAMES.fetch_add(1, Relaxed);
    if let Some(quest) = game::quest() {
        // 阶段 0a 的条件: 游戏清掉 D68 = 新任务已经开始, 还原两个 BL。
        if unsafe { r32(quest + Q_ID) } == 0 {
            finish(DONE);
            return;
        }
        let step = unsafe { r8(quest + Q_STEP) };
        if STEP.swap(step, Relaxed) != step && diag {
            info!("[quest_reset] step {} after {} frame(s)", step, frames);
        }
        match step {
            1 => stage1(quest),
            2 => stage2(quest),
            _ => {}
        }
    }
    if frames >= TIMEOUT_FRAMES {
        finish(TIMED_OUT);
    }
}

fn finish(status: u8) {
    code::meal(false);
    clear_saved_dlc();
    POST_CLEAR.store(false, Relaxed);
    ACTIVE.store(false, Relaxed);
    STEP.store(0, Relaxed);
    // 游戏自己清了 D68 = 新任务已开始, 可以继续用; 超时则不知道停在哪, 上锁。
    if status == DONE {
        HELD.store(false, Relaxed);
    } else {
        hold();
    }
    report(status);
}

/// 阶段 1: 放弃动画前的等待计时在 (0, 600] 时清零, 步骤 1 → 2。
/// 若为任务完成后触发(`POST_CLEAR`), 持续跳过 `cQuestScene` 计时直至进入淡出或离开任务地图(`departure+0xA4 == 0`)。
fn stage1(quest: u32) {
    let Some(depart) = game::departure() else { return };
    if POST_CLEAR.load(Relaxed) {
        if unsafe { r32(depart + D_A4) } == 0 {
            unsafe { w8(quest + Q_STEP, 2) };
            return;
        }
        let Some(scene) = game::quest_scene() else { return };
        unsafe {
            skip_scene_timer(scene);
            let mode = r32(scene + S_MODE);
            let end_step = r8(scene + S_END_STEP);
            let substep = r8(scene + S_SUBSTEP);
            if mode == 2 && (end_step >= 2 || (end_step == 1 && substep >= 3)) {
                w8(quest + Q_STEP, 2);
            }
        }
        return;
    }
    if unsafe { r32(depart + D_PHASE) } != 4 {
        return;
    }
    let Some(timer) = game::abandon_timer() else { return };
    let value = unsafe { r16(timer) } as u32;
    if value == 0 || value > WAIT {
        return;
    }
    unsafe {
        w16(timer, 0);
        w8(quest + Q_STEP, 2);
    }
}

/// 阶段 2:
/// * DLC 任务在 `main+0xFD90` 清零缓冲头当帧即刻早期恢复 `DLC_FIX_BUF` 与 `quest+0xD96C`,
///   避免集会所加载完成时触发 `[vqhub]` 占位无中文的散文件 `rQuestData`;
/// * 出发对象与集会所回到空闲后标记重新出发; 步骤 2 → 13。
fn stage2(quest: u32) {
    if !ensure_dlc_restored(quest, false) {
        unsafe {
            w32(quest + Q_ID, 0);
            w8(quest + Q_STEP, 0);
        }
        finish(TIMED_OUT);
        return;
    }
    let Some(depart) = game::departure() else { return };
    unsafe {
        if r32(depart + D_A4) != 0
            || r32(depart + D_PHASE) != 0
            || r8(depart + D_50) != 0
            || r8(depart + D_51) != 0
            || r32(quest + Q_STATE) != 0
        {
            return;
        }
    }
    let Some(object) = game::stage2_object() else { return };
    unsafe {
        if r32(object + 0x1E0) != 1 || r32(object + 0x1E4) != 0x20 || r8(object + 0x384) == 0 {
            return;
        }
    }
    if !ensure_dlc_restored(quest, true) {
        unsafe {
            w32(quest + Q_ID, 0);
            w8(quest + Q_STEP, 0);
        }
        finish(TIMED_OUT);
        return;
    }
    unsafe {
        w8(quest + Q_STEP, 0x0D);
        w32(object + 0x1E4, 8);
        w32(object + 0x1E0, 2);
        w32(quest + Q_STATE, 4);
    }
}
