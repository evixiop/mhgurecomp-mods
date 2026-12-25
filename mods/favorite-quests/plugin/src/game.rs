//! MHGU 1.4.0 (main Build ID `FB08F1D20FD1204F`) 任务柜台与任务选择器底层地址及安全封装。
//!
//! 所有偏移均为 `main+0x...`（相对 main `.text` 基址，MHGURecomp 运行时为 `0x00200000 + offset`）。
//! 全部在 `extracted/mhgu_1.4.0/nso/main/memory.bin` 中经反汇编与离线测试核验。
#![allow(dead_code)]

use core::sync::atomic::{AtomicU32, Ordering::Relaxed};

use crate::mem;

// =========================================================================
// 1. 全局指针（main+0x...，存放对应单例指针的静态槽）
// =========================================================================

/// `sGameControl *`：`+0x4c` area_type（0 集会所, 1..6 村, 7 集会酒场），`+0xa5` 语言（7 繁中, 8 简中）。
pub const G_GAMECONTROL: u32 = 0x188_CA48;
/// `sFestaPad *`：`+0x6bfc` 本帧新按下按键掩码，`+0x6c34` 方向连发掩码。
pub const G_SPAD: u32 = 0x188_C670;
/// `sQuestSelector *`：`+0x24` `rQuestData**[0x360]`，`+0x28` 数量，`+0xd68` 当前接取任务号。
pub const G_SELECTOR: u32 = 0x188_AE38;
/// `sSavedata *`：`+0x42c` 通关标记子结构；二名特殊许可券查询也使用此单例。
pub const G_SAVEDATA: u32 = 0x189_7F78;
/// `sResource *`：vtable `+0x30` = `getResource(mgr, dti, path, mode)`。
pub const G_RESOURCES: u32 = 0x212_6A64;
/// DLC 管理器指针（`+0xfa8` 为 `eventQuestList` 160×0x1c00 槽缓冲区，由柜台构造 `0x3e3f0` 分配清零、
/// 柜台析构 `0x3687c` 释放，仅在 `FN_DLC_START`/`FN_DLC_TICK` -> `0x36bdc` 读入 `system` 后才写入条目）。
pub const G_DLC_MGR: u32 = 0x184_E318;
/// DLC 异步读取器指针（`+0x68` 忙标志，`+0x69` 额外数据不可用/错误标志）。
pub const G_DLC_LOADER: u32 = 0x188_C76C;

/// `rQuestData` / `rArchive` 的 `MtDti` 静态对象地址（直接传地址，非解引用）。
pub const DTI_QUESTDATA: u32 = 0x188_AB98;
pub const DTI_ARCHIVE: u32 = 0x212_4DF0;

// =========================================================================
// 2. 函数入口（main+0x...）与首两字指令指纹
// =========================================================================

/// `uUIQuestCounter::update(ui)` (vtable slot 9)
pub const FN_UI_UPDATE: u32 = 0x781E34;
pub const FN_UI_UPDATE_WORDS: [u32; 2] = [0xE92D_4010, 0xE1A0_4000];

/// `cUIOQuestListHelper::fill_page(qlist_ui, counter_data, page_idx, mode, use_cache) -> total`
pub const FN_QLIST_FILL: u32 = 0x54B994;
pub const FN_QLIST_FILL_WORDS: [u32; 2] = [0xE92D_4FF0, 0xE24D_D04C];

/// `cUIOQuestListHelper::update(qlist_ui, counter_data, mode) -> result`
pub const FN_QLIST_UPDATE: u32 = 0x54C130;
pub const FN_QLIST_UPDATE_WORDS: [u32; 2] = [0xE92D_4FF0, 0xE24D_D00C];

/// `cUIOQuestListHelper::draw(qlist_ui, counter_data)`
pub const FN_QLIST_DRAW: u32 = 0x54D030;
pub const FN_QLIST_DRAW_WORDS: [u32; 2] = [0xE92D_4FF0, 0xE24D_D06C];

/// `uUIQuestCounter::accept_quest(counter_data, quest_id, mode)`
pub const FN_COUNTER_ACCEPT: u32 = 0x784E94;
pub const FN_COUNTER_ACCEPT_WORDS: [u32; 2] = [0xE92D_41F0, 0xE1A0_4000];

/// `sQuestSelector::lookup_quest_data(sel, quest_id) -> rQuestData*`
pub const FN_QUEST_LOOKUP: u32 = 0x3BA50C;
pub const FN_QUEST_LOOKUP_WORDS: [u32; 2] = [0xE92D_48F0, 0xE1A0_4001];

/// 进入任务列表页初始化：`cUIOQuestListHelper::enter(qlist_ui, counter_data, mode)`
pub const FN_QLIST_ENTER: u32 = 0x54B834;
pub const FN_QLIST_ENTER_WORDS: [u32; 2] = [0xE92D_48F0, 0xE24D_D008];

/// 重新构建等级菜单：`uUIQuestCounter::build_rank_rows(ui, counter_data)`
pub const FN_UI_ROWS: u32 = 0x783074;
pub const FN_UI_ROWS_WORDS: [u32; 2] = [0xE92D_4FF0, 0xE24D_D024];

/// 设置 GUI 控件文字：`setText(ui_panel, widget_id, text_slot, utf8_cstr)`
pub const FN_UI_SETTEXT: u32 = 0x56EA08;
/// 获取右下角按键提示栏 `cUIOUnderKeyAssign*`
pub const FN_GUIDE_GET: u32 = 0x65E758;
/// 向右下角按键提示栏追加一条扩展提示并重绘：`guide_add(icon_id, utf8_cstr)`
pub const FN_GUIDE_ADD: u32 = 0x65E8CC;
/// 重绘右下角按键提示栏：`guide_show(guide, preset, flags, redraw)`
pub const FN_GUIDE_SHOW: u32 = 0x6439EC;
/// 播放 UI 音效：`play_se(kind, se_id)`
pub const FN_PLAY_SE: u32 = 0x54F260;
/// 检查任务是否已在本存档解锁：`is_quest_unlocked(quest_id, 0xff, 0) -> bool`
pub const FN_QUEST_UNLOCKED: u32 = 0x54AF8C;
/// 检查任务是否已通关：`is_quest_cleared(savedata + 0x42c, quest_id) -> u8`
pub const FN_IS_CLEARED: u32 = 0x523DA4;
/// 检查当前猎人/猎喵身份是否可接该任务：`can_accept_mode(quest_id, player_ptr) -> u32`
pub const FN_CAN_ACCEPT_MODE: u32 = 0x54C06C;
/// 从 `rQuestData*` 取得 `cQuestData*`：`get_quest_data(rquest, 0) -> cQuestData*`
pub const FN_GET_QUEST_DATA: u32 = 0x39B848;
/// 从 `cQuestData*` 取得当前语言的任务名字符串：`get_quest_title(cquest) -> const char*`
pub const FN_GET_QUEST_TITLE: u32 = 0x3B57D0;
/// 释放 `rResource*` 的一个引用计数：`release_resource(res)`
pub const FN_RES_RELEASE: u32 = 0x887660;
/// 按任务号从 `eventQuestList.bin` 构造/获取 DLC 任务 `rArchive*`：`load_dlc_arc(dlc_mgr, quest_id) -> rArchive*`
pub const FN_DLC_LOAD_ARC: u32 = 0x03A2C0;
/// 启动 DLC 列表异步加载：`dlc_start(dlc_loader)`
pub const FN_DLC_START: u32 = 0x3DFA2C;
/// 推进 DLC 列表异步加载一步：`dlc_tick(dlc_loader)`
pub const FN_DLC_TICK: u32 = 0x3E6434;

// =========================================================================
// 3. 结构体偏移与常量
// =========================================================================

pub const GC_AREA_TYPE: u32 = 0x4C;
pub const GC_LANGUAGE: u32 = 0xA5;
pub const AREA_HUB: u8 = 0;
pub const AREA_PUB: u8 = 7;
pub const LANG_CHT: u8 = 7;
pub const LANG_CHS: u8 = 8;

pub const PAD_TRG: u32 = 0x6BFC;
pub const PAD_BIT_MINUS: u32 = 0x0001;
pub const PAD_BIT_PLUS: u32 = 0x0008;
pub const PAD_BIT_L: u32 = 0x0100;
pub const PAD_BIT_R: u32 = 0x0200;
pub const PAD_BIT_ZL: u32 = 0x0400;
pub const PAD_BIT_ZR: u32 = 0x0800;
pub const PAD_BIT_X: u32 = 0x1000;
pub const PAD_BIT_A: u32 = 0x2000;
pub const PAD_BIT_B: u32 = 0x4000;
pub const PAD_BIT_Y: u32 = 0x8000;

pub const SEL_LIST: u32 = 0x24;
pub const SEL_COUNT: u32 = 0x28;
pub const SEL_ACCEPTED_QUEST: u32 = 0xD68;
pub const SEL_LIST_MAX: u32 = 0x360;

pub const RES_FLAGS: u32 = 0x50;
pub const ARC_ENTRIES: u32 = 0x64;
pub const ARC_COUNT: u32 = 0x68;
pub const DLC_LIST_BUF: u32 = 0xFA8;
/// `dlc_mgr + 0xfa8` 活动任务槽数（`0x3a5e8: cmp fp, #0xa0`）与单槽步长（`0x3a354: (fp*7)<<10 = 0x1c00`）。
pub const DLC_EVENT_SLOTS: u32 = 0xA0;
pub const DLC_EVENT_STRIDE: u32 = 0x1C00;
pub const DLC_EVENT_BUF_BYTES: u32 = DLC_EVENT_SLOTS * DLC_EVENT_STRIDE; // 0x118000
pub const DLC_LOADER_BUSY: u32 = 0x68;
/// `dlc_loader + 0x69`：非零时 `FN_DLC_START` (`0x3dfa64`) 会切入 state `0x0e` 弹错误框，不可后台静默调用。
pub const DLC_LOADER_ERR: u32 = 0x69;
pub const SAVEDATA_CLEAR_OFF: u32 = 0x42C;

// `uUIQuestCounter` 布局
pub const UI_DATA_OFF: u32 = 0x3C; // counter_data = ui + 0x3C
pub const UI_QLIST_OFF: u32 = 0x13DC; // cUIOQuestListHelper = ui + 0x13DC
pub const UI_HELP_OPEN_OFF: u32 = 0x2438; // u8: Target/Help 覆盖层是否打开

// 相对 `counter_data` (`ui + 0x3C`) 的字段偏移
pub const CD_STATE: u32 = 0x00; // u8: 0 init, 1 等级菜单, 2 星级菜单, 5 任务列表, 11 二名列表
pub const CD_SUBSTATE: u32 = 0x01; // u8: state 5 下 1=浏览列表, 4=接取确认框
pub const CD_CATEGORY: u32 = 0x07; // u8: 0x11 二名, 0x13 猎喵(按B直返state 1)
pub const CD_SEL_IDX: u32 = 0x08; // i16: 当前页光标 0..7
pub const CD_PAGE_COUNT: u32 = 0x0A; // u16: 当前页有效条目数 0..8
pub const CD_QUEST_IDS: u32 = 0x0C; // u32[8]: 当前页 8 个任务号
pub const CD_ACCEPT_QID: u32 = 0x2C; // u32: 待确认接取的任务号
pub const CD_PLAYER_PTR: u32 = 0x34; // u32: cPlayer* (用于猎人/猎喵判定)
pub const CD_QUEST_PTRS: u32 = 0x38; // rQuestData*[8]: 当前页 8 个资源指针
pub const CD_SELECTED_RANK: u32 = 0x59; // u8: 0村下, 1集下, 2村上, 3集上, 4G级
pub const CD_IS_ARENA: u32 = 0x69; // u8: 1 = 斗技大会柜台
pub const CD_ACCEPTABLE: u32 = 0x114C; // u8[8]: 每项是否可接
pub const CD_CLEARED: u32 = 0x1154; // u8[8]: 每项通关标记
pub const CD_RANK_TYPES: u32 = 0x1171; // u8[5]: 等级菜单5行类型(集会所首行0, 村首行4)
pub const CD_DEVIANT_SEL: u32 = 0x1179; // u8: 二名菜单选中下标
pub const CD_DEVIANT_TABLE: u32 = 0x117A; // 6字节每项: +2 u16券数, +4 u8 deviant_id(0..17)

// `cUIOQuestListHelper` (`ui + 0x13DC`) 布局
pub const QL_PAGER_OFF: u32 = 0x04;
pub const QL_CURSOR: u32 = 0x11; // u8: 页内光标 (pager+0x0d)
pub const QL_PAGE_SIZE: u32 = 0x12; // u8: 每页项数 (pager+0x0e)
pub const QL_CUR_PAGE: u32 = 0x14; // u16: 当前页号 (pager+0x10)
pub const QL_TOTAL_PAGES: u32 = 0x16; // u16: 总页数 (pager+0x12)
pub const QL_TOTAL_ITEMS: u32 = 0x18; // u16: 总条目数 (pager+0x14)
pub const QL_PANEL_PTR: u32 = 0x54; // cUIOQuestList 渲染面板指针

// `cUIOUnderKeyAssign` 布局（同 MHGURecomp villagehub.c）
pub const GUIDE_PRESET: u32 = 0x4C;
pub const GUIDE_FLAGS: u32 = 0x50;
pub const GUIDE_EXTRA: u32 = 0x228; // 4 x { u32 icon (-1 空), u32 label_ptr }
pub const ICON_PAD_Y: u32 = 0;
pub const ICON_PAD_B: u32 = 2;
pub const ICON_PAD_L: u32 = 4;
pub const ICON_PAD_R: u32 = 5;
pub const ICON_PAD_SELECT: u32 = 15; // Minus (-)

pub const UI_STATE_INIT: u8 = 0;
pub const UI_STATE_RANK: u8 = 1;
pub const UI_STATE_STAR: u8 = 2;
pub const UI_STATE_QLIST: u8 = 5;
pub const UI_STATE_DEVIANT_QLIST: u8 = 11;

static BASE: AtomicU32 = AtomicU32::new(0);

pub fn set_base(addr: u32) {
    BASE.store(addr, Relaxed);
}

#[inline(always)]
pub fn base() -> u32 {
    BASE.load(Relaxed)
}

#[inline(always)]
pub fn addr(offset: u32) -> u32 {
    base().wrapping_add(offset)
}

pub fn read_u32(ptr: u32) -> Option<u32> {
    if ptr == 0 || ptr & 3 != 0 || !mem::mapped_integer(ptr, 4, false) {
        return None;
    }
    Some(unsafe { mem::rd(ptr) })
}

pub fn read_u16(ptr: u32) -> Option<u16> {
    if ptr == 0 || ptr & 1 != 0 || !mem::mapped_integer(ptr, 2, false) {
        return None;
    }
    Some(unsafe { core::ptr::read_volatile(ptr as *const u16) })
}

pub fn read_u8(ptr: u32) -> Option<u8> {
    if ptr == 0 || !mem::mapped_integer(ptr, 1, false) {
        return None;
    }
    Some(unsafe { mem::rd8(ptr) })
}

pub fn write_u32(ptr: u32, val: u32) -> bool {
    if ptr == 0 || ptr & 3 != 0 || !mem::mapped_integer(ptr, 4, true) {
        return false;
    }
    unsafe { mem::wr(ptr, val) };
    true
}

pub fn write_u16(ptr: u32, val: u16) -> bool {
    if ptr == 0 || ptr & 1 != 0 || !mem::mapped_integer(ptr, 2, true) {
        return false;
    }
    unsafe { core::ptr::write_volatile(ptr as *mut u16, val) };
    true
}

pub fn write_u8(ptr: u32, val: u8) -> bool {
    if ptr == 0 || !mem::mapped_integer(ptr, 1, true) {
        return false;
    }
    unsafe { core::ptr::write_volatile(ptr as *mut u8, val) };
    true
}

/// 读取 `main + offset` 处的 u32（用于校验指令字或读取全局单例指针）。
pub fn global_u32(offset: u32) -> u32 {
    let b = base();
    if b == 0 {
        return 0;
    }
    read_u32(b.wrapping_add(offset)).unwrap_or(0)
}

pub fn is_hub_area(area: u8) -> bool {
    area == AREA_HUB || area == AREA_PUB
}

pub fn current_area_type() -> Option<u8> {
    let gc = global_u32(G_GAMECONTROL);
    read_u8(gc.wrapping_add(GC_AREA_TYPE))
}

pub fn current_language() -> u8 {
    let gc = global_u32(G_GAMECONTROL);
    read_u8(gc.wrapping_add(GC_LANGUAGE)).unwrap_or(1)
}

pub fn pad_trigger() -> u32 {
    let pad = global_u32(G_SPAD);
    read_u32(pad.wrapping_add(PAD_TRG)).unwrap_or(0)
}

// =========================================================================
// 4. 任务号分类（经 MHGU 1.4.0 全 1849 个 questData 核实）
// =========================================================================

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum QuestKind {
    Hub,         // mil=0, grp=1 / 11 (集会所下/上/G级、集会所猎喵)
    Deviant,     // mil=0, grp=4 (二名特殊许可 40101..41816)
    DlcEvent,    // mil=1, grp=1 / 11 (活动任务、猎喵活动任务)
    Village,     // mil=0, grp=0 / 3 / 10 / 13 (村、村训练、村猎喵)
    Unsupported, // 斗技大会 (grp=2/12)、挑战 DLC (102xxxx/112xxxx)、内部测试(grp=9) 等
}

pub fn classify_quest(q: u32) -> QuestKind {
    if q == 0 || q > 1_999_999 {
        return QuestKind::Unsupported;
    }
    let mil = q / 1_000_000;
    let grp = (q / 10_000) % 100;
    match (mil, grp) {
        (0, 1 | 11) => QuestKind::Hub,
        (0, 4) => {
            let dev = (q / 100) % 100;
            let lv = q % 100;
            if (1..=18).contains(&dev) && (1..=16).contains(&lv) {
                QuestKind::Deviant
            } else {
                QuestKind::Unsupported
            }
        }
        (0, 0 | 3 | 10 | 13) => QuestKind::Village,
        (1, 1 | 11) => QuestKind::DlcEvent,
        _ => QuestKind::Unsupported,
    }
}

pub fn is_registrable(q: u32) -> bool {
    classify_quest(q) != QuestKind::Unsupported
}

/// 二名编号 `0..=17`（仅对 `QuestKind::Deviant` 有效）。
pub fn deviant_index(q: u32) -> Option<u8> {
    if classify_quest(q) != QuestKind::Deviant {
        return None;
    }
    let dev = (q / 100) % 100;
    if (1..=18).contains(&dev) { Some((dev - 1) as u8) } else { None }
}

/// 生成简短分类标签（用于 ImGui 列表展示）。
pub fn kind_tag(q: u32, zh: bool) -> &'static str {
    match classify_quest(q) {
        QuestKind::Hub => {
            let star = (q / 100) % 100;
            if (q / 10_000) % 100 == 11 {
                if zh { "猎喵" } else { "Prowler" }
            } else if star >= 11 {
                "G"
            } else if star >= 4 {
                if zh { "上位" } else { "HR" }
            } else if zh {
                "下位"
            } else {
                "LR"
            }
        }
        QuestKind::Deviant => if zh { "二名" } else { "Deviant" },
        QuestKind::DlcEvent => if zh { "活动" } else { "Event" },
        QuestKind::Village => if zh { "村" } else { "Village" },
        QuestKind::Unsupported => "?",
    }
}

// =========================================================================
// 5. 游戏函数安全调用封装（全整数参数，不触碰 VFP）
// =========================================================================

pub fn call_qlist_enter(qlist_ui: u32, counter_data: u32, mode: u32) {
    let f: extern "C" fn(u32, u32, u32) = unsafe { core::mem::transmute(addr(FN_QLIST_ENTER) as usize) };
    f(qlist_ui, counter_data, mode);
}

pub fn call_ui_rows(ui: u32, counter_data: u32) {
    let f: extern "C" fn(u32, u32) = unsafe { core::mem::transmute(addr(FN_UI_ROWS) as usize) };
    f(ui, counter_data);
}

pub fn call_ui_settext(panel: u32, widget: u32, slot: u32, text: *const u8) {
    if panel == 0 || text.is_null() {
        return;
    }
    let f: extern "C" fn(u32, u32, u32, *const u8) =
        unsafe { core::mem::transmute(addr(FN_UI_SETTEXT) as usize) };
    f(panel, widget, slot, text);
}

pub fn call_guide_get() -> u32 {
    let f: extern "C" fn() -> u32 = unsafe { core::mem::transmute(addr(FN_GUIDE_GET) as usize) };
    f()
}

pub fn call_guide_add(icon: u32, label: *const u8) {
    if label.is_null() {
        return;
    }
    let f: extern "C" fn(u32, *const u8) = unsafe { core::mem::transmute(addr(FN_GUIDE_ADD) as usize) };
    f(icon, label);
}

pub fn call_guide_show(guide: u32, preset: u32, flags: u32, redraw: u32) {
    if guide == 0 {
        return;
    }
    let f: extern "C" fn(u32, u32, u32, u32) =
        unsafe { core::mem::transmute(addr(FN_GUIDE_SHOW) as usize) };
    f(guide, preset, flags, redraw);
}

pub fn call_play_se(kind: u32, se_id: u32) {
    let f: extern "C" fn(u32, u32) = unsafe { core::mem::transmute(addr(FN_PLAY_SE) as usize) };
    f(kind, se_id);
}

pub fn call_quest_unlocked(q: u32) -> bool {
    let f: extern "C" fn(u32, u32, u32) -> u32 =
        unsafe { core::mem::transmute(addr(FN_QUEST_UNLOCKED) as usize) };
    (f(q, 0xFF, 0) & 0xFF) != 0
}

pub fn call_is_cleared(q: u32) -> u8 {
    let save = global_u32(G_SAVEDATA);
    if save == 0 || !mem::mapped_integer(save.wrapping_add(SAVEDATA_CLEAR_OFF), 4, false) {
        return 0;
    }
    let f: extern "C" fn(u32, u32) -> u32 = unsafe { core::mem::transmute(addr(FN_IS_CLEARED) as usize) };
    (f(save.wrapping_add(SAVEDATA_CLEAR_OFF), q) & 0xFF) as u8
}

pub fn call_can_accept_mode(q: u32, player_ptr: u32) -> u8 {
    let f: extern "C" fn(u32, u32) -> u32 =
        unsafe { core::mem::transmute(addr(FN_CAN_ACCEPT_MODE) as usize) };
    if (f(q, player_ptr) & 0xFF) != 0 { 1 } else { 0 }
}

pub fn call_get_quest_data(rquest: u32) -> u32 {
    if rquest == 0 {
        return 0;
    }
    let f: extern "C" fn(u32, u32) -> u32 =
        unsafe { core::mem::transmute(addr(FN_GET_QUEST_DATA) as usize) };
    f(rquest, 0)
}

pub fn call_get_quest_title(cquest: u32) -> u32 {
    if cquest == 0 {
        return 0;
    }
    let f: extern "C" fn(u32) -> u32 = unsafe { core::mem::transmute(addr(FN_GET_QUEST_TITLE) as usize) };
    f(cquest)
}

pub fn call_res_release(res: u32) {
    if res == 0 {
        return;
    }
    let f: extern "C" fn(u32) = unsafe { core::mem::transmute(addr(FN_RES_RELEASE) as usize) };
    f(res);
}

pub fn call_get_resource(dti_offset: u32, path_cstr: *const u8, mode: u32) -> u32 {
    let mgr = global_u32(G_RESOURCES);
    let Some(vt) = read_u32(mgr) else { return 0 };
    let Some(fn_ptr) = read_u32(vt.wrapping_add(0x30)) else { return 0 };
    if fn_ptr == 0 || path_cstr.is_null() {
        return 0;
    }
    let f: extern "C" fn(u32, u32, *const u8, u32) -> u32 = unsafe { core::mem::transmute(fn_ptr as usize) };
    f(mgr, addr(dti_offset), path_cstr, mode)
}

pub fn dlc_buf_ptr() -> u32 {
    let mgr = global_u32(G_DLC_MGR);
    if mgr == 0 {
        return 0;
    }
    read_u32(mgr.wrapping_add(DLC_LIST_BUF)).unwrap_or(0)
}

pub fn call_dlc_load_arc(q: u32) -> u32 {
    let mgr = global_u32(G_DLC_MGR);
    if mgr == 0 || read_u32(mgr.wrapping_add(DLC_LIST_BUF)).unwrap_or(0) == 0 {
        return 0;
    }
    let f: extern "C" fn(u32, u32) -> u32 = unsafe { core::mem::transmute(addr(FN_DLC_LOAD_ARC) as usize) };
    f(mgr, q)
}

pub fn dlc_loader_busy() -> bool {
    let loader = global_u32(G_DLC_LOADER);
    loader != 0 && read_u8(loader.wrapping_add(DLC_LOADER_BUSY)).unwrap_or(0) != 0
}

/// 仅当读取器存在、当前空闲且无 extdata 不可用标志（`+0x69 == 0`）时才可静默启动 `FN_DLC_START`。
pub fn dlc_loader_can_start() -> bool {
    let loader = global_u32(G_DLC_LOADER);
    if loader == 0 || !mem::mapped_integer(loader.wrapping_add(DLC_LOADER_BUSY), 2, false) {
        return false;
    }
    let busy = unsafe { mem::rd8(loader.wrapping_add(DLC_LOADER_BUSY)) };
    let err = unsafe { mem::rd8(loader.wrapping_add(DLC_LOADER_ERR)) };
    busy == 0 && err == 0
}

pub fn call_dlc_start() -> bool {
    let loader = global_u32(G_DLC_LOADER);
    if loader == 0 || !dlc_loader_can_start() {
        return false;
    }
    let f: extern "C" fn(u32) = unsafe { core::mem::transmute(addr(FN_DLC_START) as usize) };
    f(loader);
    true
}

pub fn call_dlc_tick() -> bool {
    let loader = global_u32(G_DLC_LOADER);
    if loader == 0 {
        return true;
    }
    let f: extern "C" fn(u32) = unsafe { core::mem::transmute(addr(FN_DLC_TICK) as usize) };
    f(loader);
    read_u8(loader.wrapping_add(DLC_LOADER_BUSY)).unwrap_or(0) == 0
}

/// 检查 `[dlc_mgr + 0xfa8]` 的 160 个活动任务槽中是否**已有真实条目**（非全零）。
///
/// 注意：`uUIQuestCounter::init` (`main+0x781ab8` -> `0x3e3f0`) 刚打开柜台就会分配并清零
/// `0x118000` 字节缓冲区，因此仅判指针非零会误判为“已就绪”。必须检查槽内容非空。
pub fn dlc_list_has_entries() -> bool {
    let buf = dlc_buf_ptr();
    if buf == 0 || buf & 3 != 0 || !mem::mapped_integer(buf, DLC_EVENT_BUF_BYTES, false) {
        return false;
    }
    let mut i = 0u32;
    while i < DLC_EVENT_SLOTS {
        let slot = buf.wrapping_add(i.wrapping_mul(DLC_EVENT_STRIDE));
        let qid = unsafe { mem::rd(slot) };
        if qid != 0 {
            let sz = unsafe { mem::rd(slot.wrapping_add(4)) };
            if sz != 0 {
                return true;
            }
        }
        i += 1;
    }
    false
}

/// 检查 `[dlc_mgr + 0xfa8]` 中是否包含指定配信任务号的有效 ARC 数据槽。
pub fn dlc_buf_contains(q: u32) -> bool {
    if q == 0 {
        return false;
    }
    let buf = dlc_buf_ptr();
    if buf == 0 || buf & 3 != 0 || !mem::mapped_integer(buf, DLC_EVENT_BUF_BYTES, false) {
        return false;
    }
    let mut i = 0u32;
    while i < DLC_EVENT_SLOTS {
        let slot = buf.wrapping_add(i.wrapping_mul(DLC_EVENT_STRIDE));
        let qid = unsafe { mem::rd(slot) };
        if qid == q {
            let sz = unsafe { mem::rd(slot.wrapping_add(4)) };
            if sz != 0 {
                return true;
            }
        }
        i += 1;
    }
    false
}

/// 从 `rQuestData*` 安全读取当前语言 UTF-8 任务名写入 `dst`，返回有效长度。
pub fn read_quest_title_into(rquest: u32, dst: &mut [u8]) -> usize {
    if rquest == 0 || dst.is_empty() {
        return 0;
    }
    let flags = read_u32(rquest.wrapping_add(RES_FLAGS)).unwrap_or(0);
    if flags & 1 == 0 {
        return 0;
    }
    let cq = call_get_quest_data(rquest);
    if cq == 0 {
        return 0;
    }
    let ptr = call_get_quest_title(cq);
    if ptr == 0 {
        return 0;
    }
    let mut len = 0usize;
    let cap = dst.len();
    while len < cap {
        let Some(b) = read_u8(ptr.wrapping_add(len as u32)) else { break };
        if b == 0 {
            break;
        }
        // 把换行/控制字符替换成空格，防止在 ImGui 单行文本中错位。
        dst[len] = if b < 0x20 { b' ' } else { b };
        len += 1;
    }
    // 按 UTF-8 字符边界回退截断，保证永远是合法 UTF-8。
    while len > 0 && core::str::from_utf8(&dst[..len]).is_err() {
        len -= 1;
    }
    len
}
