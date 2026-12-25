//! 配装器 ImGui 界面（Forge 侧栏入口 + 独立配装窗口）。
//!
//! 严格遵循 AGENTS.md §3.15 与 Forge 2.0.0 标准 ImGui 符号：
//! * 未读取存档前禁用「打开配装器」，退回标题画面自动收起窗口；
//! * 侧栏顶层 `tree_node("Armor Set Builder")`，三段式紧凑分层，默认折叠选项面板；
//! * 独立窗口按 8 大属性选技能 + 10 页 × 8 套分页表 + 详情卡 + 自定义名称 + 自动选空位（满槽时提示覆盖确认）；
//! * 所有状态均驻留 ImGui 渲染线程，游戏内存读取与登记通过 `game.rs` 无锁邮箱与主线程通信。

use alloc::ffi::CString;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use forge::imgui::{self, Id};
use forge::sys::imgui::{
    ImGuiChildFlags, ImGuiCol, ImGuiCond, ImGuiInputTextFlags, ImGuiSelectableFlags,
    ImGuiTableColumnFlags, ImGuiTableFlags, ImGuiTableRowFlags, ImGuiTreeNodeFlags,
    ImGuiWindowFlags, ImVec2, ImVec4,
};

use crate::db::{Database, LoadState, NUM_CATEGORIES, SKILL_TORSO_UP};
use crate::game::{self, HunterSnapshot, MYSET_NAME_LEN, RegisterOutcome, RegisterRequest};
use crate::solver::{
    BuildResult, ExtraSearchStatus, ExtraSkillHit, ExtraSkillSession, MAX_PAGES, MAX_TARGETS,
    Query, SETS_PER_PAGE, SolverSession, SolverStatus,
};
use crate::text::Text;

// 语义配色（蓝=当前选中/激活，绿=确认/成功，红=覆盖警告/失败，黄=提示告警，柔灰=辅助说明）
const COL_ACTIVE_BTN: ImVec4 = ImVec4 { x: 0.18, y: 0.44, z: 0.78, w: 1.0 };
const COL_ACTIVE_HOV: ImVec4 = ImVec4 { x: 0.24, y: 0.52, z: 0.88, w: 1.0 };
const COL_CONFIRM_BTN: ImVec4 = ImVec4 { x: 0.16, y: 0.54, z: 0.28, w: 1.0 };
const COL_CONFIRM_HOV: ImVec4 = ImVec4 { x: 0.22, y: 0.64, z: 0.34, w: 1.0 };
const COL_DANGER_BTN: ImVec4 = ImVec4 { x: 0.74, y: 0.20, z: 0.20, w: 1.0 };
const COL_DANGER_HOV: ImVec4 = ImVec4 { x: 0.86, y: 0.26, z: 0.26, w: 1.0 };
const COL_OK: ImVec4 = ImVec4 { x: 0.42, y: 0.90, z: 0.48, w: 1.0 };
const COL_WARN: ImVec4 = ImVec4 { x: 0.96, y: 0.80, z: 0.30, w: 1.0 };
const COL_ERR: ImVec4 = ImVec4 { x: 0.96, y: 0.40, z: 0.38, w: 1.0 };
const COL_MUTED: ImVec4 = ImVec4 { x: 0.68, y: 0.70, z: 0.74, w: 1.0 };

const FEEDBACK_FRAMES: u32 = 240;

#[derive(Clone, Copy)]
pub struct Settings {
    pub language_zh: bool,
    pub include_neset: bool,
    pub include_deviants: bool,
    pub avoid_negative: bool,
    pub sort_mode: u8, // 0 = 满级防御, 1 = 最多余孔
    /// 武器孔数设置：`0` = 自动读取当前武器孔数，`1..=4` = 手动指定 `0..=3` 孔。
    pub weapon_slots_mode: u8,
}

impl Settings {
    pub const fn default() -> Self {
        Self {
            language_zh: true,
            include_neset: true,
            include_deviants: true,
            avoid_negative: false,
            sort_mode: 0,
            weapon_slots_mode: 0,
        }
    }

    #[inline]
    pub fn effective_weapon_slots(&self, snap: &HunterSnapshot) -> u8 {
        if self.weapon_slots_mode >= 1 && self.weapon_slots_mode <= 4 {
            self.weapon_slots_mode - 1
        } else if !snap.is_prowler {
            snap.weapon_slots.min(3)
        } else {
            0
        }
    }
}

pub struct UiState {
    pub settings: Settings,
    pub window_open: bool,
    pub db_state: LoadState,
    pub db: Option<Database>,
    pub solver: SolverSession,
    pub extra: ExtraSkillSession,
    pub extra_panel_open: bool,
    pub extra_expanded: bool,
    /// 追加检索分类过滤：`0` = 全部，`1` = 仅可升级，`2..=9` = 对应 8 大属性分类 `0..=7`。
    pub extra_filter: u8,

    // 选技能状态
    pub active_cat: usize,
    pub selected_trees: [u8; MAX_TARGETS],
    pub selected_reqs: [i8; MAX_TARGETS],
    pub selected_act_ids: [u16; MAX_TARGETS],
    pub selected_cnt: usize,

    // 分页与选中项（10 页 × 8 套）
    pub page: usize,
    pub selected_result: Option<usize>,

    // 自定义组合名、满槽覆盖目标槽与二次确认反馈
    pub custom_name_buf: [u8; MYSET_NAME_LEN],
    pub overwrite_slot: u16, // 0-based，仅在无空位时生效
    pub confirm_reg_idx: Option<usize>,
    pub feedback_msg: String,
    pub feedback_color: ImVec4,
    pub feedback_timer: u32,
}

impl UiState {
    pub fn new() -> Self {
        Self {
            settings: Settings::default(),
            window_open: false,
            db_state: LoadState::NotLoaded,
            db: None,
            solver: SolverSession::new(),
            extra: ExtraSkillSession::new(),
            extra_panel_open: false,
            extra_expanded: false,
            extra_filter: 0,
            active_cat: 0,
            selected_trees: [0; MAX_TARGETS],
            selected_reqs: [0; MAX_TARGETS],
            selected_act_ids: [0; MAX_TARGETS],
            selected_cnt: 0,
            page: 0,
            selected_result: None,
            custom_name_buf: [0; MYSET_NAME_LEN],
            overwrite_slot: 0,
            confirm_reg_idx: None,
            feedback_msg: String::new(),
            feedback_color: COL_OK,
            feedback_timer: 0,
        }
    }

    pub fn ensure_db_loaded(&mut self) {
        if self.db_state != LoadState::NotLoaded {
            return;
        }
        match Database::load_from_romfs() {
            Some(d) => {
                self.db = Some(d);
                self.db_state = LoadState::Loaded;
            }
            None => {
                self.db_state = LoadState::Failed;
            }
        }
    }

    /// 每帧在 `forge_onImGuiFreeRender` 推进增量搜索并接收主线程登记结果。
    pub fn tick_render_thread(&mut self, zh: bool) {
        if self.feedback_timer > 0 {
            self.feedback_timer -= 1;
        }
        if let Some(outcome) = game::take_register_outcome() {
            self.apply_outcome(outcome, zh);
        }
        // 退回标题画面等未读档状态时自动收起配装器
        let snap = game::read_hunter_snapshot();
        if !snap.save_loaded && self.window_open {
            self.window_open = false;
            self.confirm_reg_idx = None;
            if self.solver.status == SolverStatus::Running {
                self.solver.reset();
            }
            self.extra.reset();
            self.extra_panel_open = false;
            self.extra_expanded = false;
            return;
        }
        if self.window_open && self.solver.status == SolverStatus::Running {
            if let Some(ref db) = self.db {
                self.solver.step(db, 3000);
                if self.solver.status == SolverStatus::Done {
                    self.page = 0;
                    self.selected_result = if self.solver.results.is_empty() { None } else { Some(0) };
                    self.confirm_reg_idx = None;
                }
            }
        } else if self.window_open && self.extra.status == ExtraSearchStatus::Running {
            if let Some(ref db) = self.db {
                self.extra.step(db, 2500);
            }
        }
    }

    fn apply_outcome(&mut self, outcome: RegisterOutcome, zh: bool) {
        self.confirm_reg_idx = None;
        match outcome {
            RegisterOutcome::None => return,
            RegisterOutcome::Ok {
                slot_1based,
                overwritten,
                armors_created,
                charm_created,
                decos_added,
            } => {
                self.feedback_color = COL_OK;
                self.feedback_msg = if zh {
                    format!(
                        "已{}至组合槽 #{:02}（新生成 {} 防具{}，补 {} 颗珠；请去箱子确认并手动存档）",
                        if overwritten { "覆盖保存" } else { "登记" },
                        slot_1based,
                        armors_created,
                        if charm_created { " + 1 护石" } else { "" },
                        decos_added
                    )
                } else {
                    format!(
                        "{} Set #{:02} (+{} new armors{}, +{} decos; save game to keep)",
                        if overwritten { "Overwrote" } else { "Registered" },
                        slot_1based,
                        armors_created,
                        if charm_created { " +1 charm" } else { "" },
                        decos_added
                    )
                };
            }
            RegisterOutcome::ErrVersionMismatch => {
                self.feedback_color = COL_ERR;
                self.feedback_msg = String::from(if zh {
                    "游戏版本不匹配，登记已中止"
                } else {
                    "Version mismatch; registration aborted"
                });
            }
            RegisterOutcome::ErrNotInVillage => {
                self.feedback_color = COL_WARN;
                self.feedback_msg = String::from(if zh {
                    "请在村庄或集会所内执行一键登记"
                } else {
                    "Return to Village or Hub to register"
                });
            }
            RegisterOutcome::ErrProwler => {
                self.feedback_color = COL_WARN;
                self.feedback_msg = String::from(if zh {
                    "猎猫模式下无法登记猎人装备组合"
                } else {
                    "Switch from Prowler to Hunter first"
                });
            }
            RegisterOutcome::ErrSavedataBusy => {
                self.feedback_color = COL_WARN;
                self.feedback_msg = String::from(if zh {
                    "存档读写进行中，请稍候重试"
                } else {
                    "Save system busy; retry in a moment"
                });
            }
            RegisterOutcome::ErrNoEmptyMySet => {
                self.feedback_color = COL_WARN;
                self.feedback_msg = String::from(if zh {
                    "没有空位组合槽，请在下方选择槽位确认覆盖保存"
                } else {
                    "No empty slot; pick a slot below to overwrite"
                });
            }
            RegisterOutcome::ErrBoxFull { need, free } => {
                self.feedback_color = COL_ERR;
                self.feedback_msg = if zh {
                    format!("装备箱空位不足：生成新装备需 {} 格，当前仅剩 {} 格", need, free)
                } else {
                    format!("Equip box full: need {} slots, free {}", need, free)
                };
            }
            RegisterOutcome::ErrWeaponClassChanged => {
                self.feedback_color = COL_WARN;
                self.feedback_msg = String::from(if zh {
                    "当前手持武器的剑/枪类型与本方案不符，请更换武器或重新配装"
                } else {
                    "Equipped weapon class mismatches this set; swap weapon or re-search"
                });
            }
            RegisterOutcome::ErrWeaponSlotsInsufficient { need, have } => {
                self.feedback_color = COL_WARN;
                self.feedback_msg = if zh {
                    format!("当前手持武器仅 {} 孔，此方案武器槽需 {} 孔（请先更换武器再登记）", have, need)
                } else {
                    format!("Equipped weapon has {}s, but this set needs {} weapon slots", have, need)
                };
            }
            RegisterOutcome::ErrAddEquipFailed => {
                self.feedback_color = COL_ERR;
                self.feedback_msg = String::from(if zh {
                    "生成防具或护石失败，请检查装备箱状态"
                } else {
                    "Failed to create armor or charm in box"
                });
            }
            RegisterOutcome::ErrAddDecoFailed => {
                self.feedback_color = COL_ERR;
                self.feedback_msg = String::from(if zh {
                    "道具箱空间不足，无法补足所需装饰珠"
                } else {
                    "Item box full: cannot add required decorations"
                });
            }
            RegisterOutcome::ErrGameNotReady => {
                self.feedback_color = COL_WARN;
                self.feedback_msg = String::from(if zh {
                    "请先读取存档进入游戏后再使用登记功能"
                } else {
                    "Load a save file first"
                });
            }
        }
        self.feedback_timer = FEEDBACK_FRAMES;
    }

    fn toggle_skill(&mut self, tree_id: u8, req_pts: i8, act_id: u16) {
        self.extra.reset();
        self.extra_panel_open = false;
        self.extra_expanded = false;
        for i in 0..self.selected_cnt {
            if self.selected_trees[i] == tree_id {
                if self.selected_act_ids[i] == act_id {
                    self.remove_skill_at(i);
                } else {
                    self.selected_reqs[i] = req_pts;
                    self.selected_act_ids[i] = act_id;
                }
                self.confirm_reg_idx = None;
                return;
            }
        }
        if self.selected_cnt < MAX_TARGETS {
            let idx = self.selected_cnt;
            self.selected_trees[idx] = tree_id;
            self.selected_reqs[idx] = req_pts;
            self.selected_act_ids[idx] = act_id;
            self.selected_cnt += 1;
            self.confirm_reg_idx = None;
        }
    }

    fn remove_skill_at(&mut self, idx: usize) {
        if idx >= self.selected_cnt {
            return;
        }
        self.extra.reset();
        self.extra_panel_open = false;
        self.extra_expanded = false;
        for j in idx..self.selected_cnt - 1 {
            self.selected_trees[j] = self.selected_trees[j + 1];
            self.selected_reqs[j] = self.selected_reqs[j + 1];
            self.selected_act_ids[j] = self.selected_act_ids[j + 1];
        }
        self.selected_cnt -= 1;
        self.confirm_reg_idx = None;
    }

    fn clear_skills(&mut self) {
        self.selected_cnt = 0;
        self.solver.reset();
        self.extra.reset();
        self.extra_panel_open = false;
        self.extra_expanded = false;
        self.extra_filter = 0;
        self.page = 0;
        self.selected_result = None;
        self.confirm_reg_idx = None;
    }

    fn fill_auto_skill_name(&mut self, zh: bool) {
        let Some(ref db) = self.db else {
            return;
        };
        let mut s = String::new();
        for i in 0..self.selected_cnt {
            let nm = db.act_name_by_id(self.selected_act_ids[i], zh);
            if nm.is_empty() {
                continue;
            }
            let sep = if s.is_empty() { "" } else { "+" };
            let next_len = s.len() + sep.len() + nm.len();
            if next_len >= MYSET_NAME_LEN {
                // 能塞下多少完整字符就塞多少（至少第一个技能截断保留）
                if s.is_empty() {
                    let mut cut = (MYSET_NAME_LEN - 1).min(nm.len());
                    while cut > 0 && !nm.is_char_boundary(cut) {
                        cut -= 1;
                    }
                    s.push_str(&nm[..cut]);
                }
                break;
            }
            s.push_str(sep);
            s.push_str(nm);
        }
        set_name_buf(&mut self.custom_name_buf, &s);
    }

    fn start_search(&mut self, snap: &HunterSnapshot) {
        let Some(ref db) = self.db else {
            return;
        };
        if self.selected_cnt == 0 || !snap.save_loaded {
            return;
        }
        self.extra.reset();
        self.extra_panel_open = false;
        self.extra_expanded = false;
        self.extra_filter = 0;

        let mut q = Query::empty();
        q.count = self.selected_cnt;
        q.tree_ids = self.selected_trees;
        q.req_pts = self.selected_reqs;
        q.weapon_slots = self.settings.effective_weapon_slots(snap);
        q.is_female = snap.is_female;
        q.is_gunner = !snap.is_prowler && snap.is_gunner;
        q.include_neset = self.settings.include_neset;
        q.include_deviants = self.settings.include_deviants;
        q.avoid_negative = self.settings.avoid_negative;
        q.sort_mode = self.settings.sort_mode;

        self.page = 0;
        self.selected_result = None;
        self.confirm_reg_idx = None;
        self.solver.start(db, q);
        if self.solver.status == SolverStatus::Done && !self.solver.results.is_empty() {
            self.selected_result = Some(0);
        }
    }

    fn start_extra_search(&mut self) {
        let Some(ref db) = self.db else {
            return;
        };
        if self.solver.status != SolverStatus::Done || self.solver.results.is_empty() {
            return;
        }
        self.extra.start(db, self.solver.query, &self.solver.results);
        self.extra_panel_open = true;
        self.extra_expanded = false;
        self.extra_filter = 0;
    }

    fn apply_extra_hit_and_search(&mut self, hit: ExtraSkillHit, snap: &HunterSnapshot) {
        let mut updated = false;
        for i in 0..self.selected_cnt {
            if self.selected_trees[i] == hit.tree_id {
                self.selected_reqs[i] = hit.req_pts;
                self.selected_act_ids[i] = hit.skill_id;
                updated = true;
                break;
            }
        }
        if !updated && self.selected_cnt < MAX_TARGETS {
            let idx = self.selected_cnt;
            self.selected_trees[idx] = hit.tree_id;
            self.selected_reqs[idx] = hit.req_pts;
            self.selected_act_ids[idx] = hit.skill_id;
            self.selected_cnt += 1;
        }
        self.start_search(snap);
    }
}

fn set_name_buf(dst: &mut [u8; MYSET_NAME_LEN], text: &str) {
    for b in dst.iter_mut() {
        *b = 0;
    }
    let mut len = text.len().min(MYSET_NAME_LEN - 1);
    while len > 0 && !text.is_char_boundary(len) {
        len -= 1;
    }
    dst[..len].copy_from_slice(&text.as_bytes()[..len]);
    dst[MYSET_NAME_LEN - 1] = 0;
}

/// 渲染 Forge 主菜单内的紧凑侧栏节（`tree_node("Armor Set Builder")` 内部）。
pub fn render_sidebar(
    state: &mut UiState,
    t: &Text,
    zh: bool,
    font_missing: bool,
    save_fn: impl FnOnce(),
) {
    let snap = game::read_hunter_snapshot();
    let can_open = snap.save_loaded;
    if !can_open && state.window_open {
        state.window_open = false;
    }

    // 1. 顶部快捷栏（未读取存档前禁止点击打开配装器）
    let was_open = state.window_open;
    let open_label = if was_open { t.close_builder } else { t.open_builder };
    imgui::begin_disabled(!can_open);
    if was_open {
        imgui::push_style_color(ImGuiCol::Button, COL_ACTIVE_BTN);
        imgui::push_style_color(ImGuiCol::ButtonHovered, COL_ACTIVE_HOV);
    }
    if imgui::button(open_label, ImVec2 { x: 0.0, y: 0.0 }) && can_open {
        state.window_open = !state.window_open;
        if state.window_open {
            state.ensure_db_loaded();
            game::request_immediate_sample();
        }
    }
    if was_open {
        imgui::pop_style_color(2);
    }
    imgui::end_disabled();

    imgui::same_line(0.0, 12.0);
    imgui::checkbox(t.chinese, &mut state.settings.language_zh);

    if !can_open {
        text_col(COL_WARN, t.save_required);
    }
    if state.settings.language_zh && font_missing {
        text_col(COL_WARN, t.font_missing);
    }
    if !game::fns_verified() {
        text_col(COL_ERR, t.ver_mismatch);
    }
    if state.db_state == LoadState::Failed {
        text_col(COL_ERR, t.db_missing);
    }

    if can_open {
        render_hunter_line(&snap, t, zh);
    }

    // 2. 全宽可折叠选项面板（默认折叠，严格用 tree_node_ex 不用 CollapsingHeader）
    let flags = ImGuiTreeNodeFlags::Framed | ImGuiTreeNodeFlags::SpanAvailWidth;
    if imgui::tree_node_ex(t.options_section, flags) {
        imgui::checkbox(t.include_neset, &mut state.settings.include_neset);
        imgui::checkbox(t.include_deviants, &mut state.settings.include_deviants);
        imgui::checkbox(t.avoid_negative, &mut state.settings.avoid_negative);
        let mut sort = state.settings.sort_mode as i32;
        if imgui::radio_button_int(t.sort_def, &mut sort, 0) {
            state.settings.sort_mode = 0;
        }
        imgui::same_line(0.0, 12.0);
        if imgui::radio_button_int(t.sort_slots, &mut sort, 1) {
            state.settings.sort_mode = 1;
        }
        if render_weapon_slots_bar(&mut state.settings, &snap, t, zh, "sb") {
            state.extra.reset();
            state.extra_panel_open = false;
        }
        imgui::tree_pop();
    }

    // 3. 底部维护栏
    imgui::separator();
    if imgui::button(t.save_now, ImVec2 { x: 0.0, y: 0.0 }) {
        save_fn();
    }
    imgui::same_line(0.0, 10.0);
    imgui::align_text_to_frame_padding();
    text_col(
        COL_MUTED,
        if zh {
            "全合法护石内置 ・ 10页×8套"
        } else {
            "All legal charms | 10p x 8"
        },
    );
}

/// 渲染独立配装器窗口（仅在存档已读取、Forge 菜单打开且 `state.window_open` 为真时调用）。
pub fn render_builder_window(state: &mut UiState, t: &Text, zh: bool) {
    if !state.window_open {
        return;
    }
    let snap = game::read_hunter_snapshot();
    if !snap.save_loaded {
        state.window_open = false;
        return;
    }
    state.ensure_db_loaded();

    imgui::set_next_window_size(ImVec2 { x: 1080.0, y: 720.0 }, ImGuiCond::FirstUseEver);
    let mut open = state.window_open;
    let shown = imgui::begin(t.win_title, Some(&mut open), ImGuiWindowFlags::None);
    state.window_open = open;
    if !shown {
        imgui::end();
        return;
    }

    if state.db_state != LoadState::Loaded || state.db.is_none() {
        text_col(COL_ERR, t.db_missing);
        imgui::end();
        return;
    }

    render_hunter_line(&snap, t, zh);
    if render_weapon_slots_bar(&mut state.settings, &snap, t, zh, "win") {
        state.extra.reset();
        state.extra_panel_open = false;
    }
    if snap.is_prowler {
        text_col(COL_WARN, t.prowler_warn);
    } else if !snap.in_village || snap.in_quest {
        text_col(COL_WARN, t.not_village_warn);
    }

    imgui::separator();
    render_selected_bar(state, t, zh, &snap);
    imgui::separator();

    let split_flags = ImGuiTableFlags::Resizable | ImGuiTableFlags::BordersInnerV;
    if imgui::begin_table(
        c"asb_main_split",
        2,
        split_flags,
        ImVec2 { x: 0.0, y: 0.0 },
        0.0,
    ) {
        imgui::table_setup_column(c"left", ImGuiTableColumnFlags::WidthStretch, 0.32, 0);
        imgui::table_setup_column(c"right", ImGuiTableColumnFlags::WidthStretch, 0.68, 0);
        imgui::table_next_row(ImGuiTableRowFlags::None, 0.0);

        imgui::table_set_column_index(0);
        render_skill_picker(state, t, zh);

        imgui::table_set_column_index(1);
        render_results_pane(state, t, zh, &snap);

        imgui::end_table();
    }

    imgui::end();
}

fn render_hunter_line(snap: &HunterSnapshot, t: &Text, zh: bool) {
    if !snap.save_loaded {
        text_col(COL_MUTED, t.save_required);
        return;
    }
    let cls = if snap.is_prowler {
        if zh { "猎猫" } else { "Prowler" }
    } else if snap.is_gunner {
        if zh { "枪手" } else { "Gunner" }
    } else if zh {
        "剑士"
    } else {
        "Blade"
    };
    let sex = if snap.is_female {
        if zh { "女" } else { "F" }
    } else if zh {
        "男"
    } else {
        "M"
    };
    let style = t.style_names.get(snap.style as usize).copied().unwrap_or("-");
    let empty_slot = match snap.first_empty_myset {
        Some(i) => format!("#{:02} ({}/{})", i + 1, snap.myset_used, snap.myset_total),
        None => format!(
            "{} ({}/{})",
            if zh { "已满" } else { "Full" },
            snap.myset_used,
            snap.myset_total
        ),
    };
    let line = if zh {
        format!(
            "当前猎人：{} ・ {} ・ 武器 {} 孔 ・ 风格：{} ・ 下个空组合槽：{} ・ 装备箱空位：{}",
            cls, sex, snap.weapon_slots, style, empty_slot, snap.box_free
        )
    } else {
        format!(
            "Hunter: {} ({}) | Weapon {}s | Style: {} | Next Empty Set: {} | Box Free: {}",
            cls, sex, snap.weapon_slots, style, empty_slot, snap.box_free
        )
    };
    imgui::text(&line);
}

fn render_selected_bar(state: &mut UiState, t: &Text, zh: bool, snap: &HunterSnapshot) {
    let running = state.solver.status == SolverStatus::Running;
    let extra_running = state.extra.status == ExtraSearchStatus::Running;
    if running {
        if imgui::button(t.btn_stop, ImVec2 { x: 0.0, y: 0.0 }) {
            state.solver.status = SolverStatus::Done;
        }
    } else {
        let can_search = state.selected_cnt > 0 && snap.save_loaded && !snap.is_prowler;
        imgui::begin_disabled(!can_search);
        imgui::push_style_color(ImGuiCol::Button, COL_ACTIVE_BTN);
        imgui::push_style_color(ImGuiCol::ButtonHovered, COL_ACTIVE_HOV);
        if imgui::button(t.btn_search, ImVec2 { x: 0.0, y: 0.0 }) {
            state.start_search(snap);
        }
        imgui::pop_style_color(2);
        imgui::end_disabled();
    }

    imgui::same_line(0.0, 6.0);
    if extra_running {
        imgui::push_style_color(ImGuiCol::Button, COL_DANGER_BTN);
        imgui::push_style_color(ImGuiCol::ButtonHovered, COL_DANGER_HOV);
        if imgui::button(t.btn_stop_extra, ImVec2 { x: 0.0, y: 0.0 }) {
            state.extra.status = ExtraSearchStatus::Done;
        }
        imgui::pop_style_color(2);
    } else {
        let can_extra = !running
            && state.solver.status == SolverStatus::Done
            && !state.solver.results.is_empty()
            && snap.save_loaded
            && !snap.is_prowler;
        imgui::begin_disabled(!can_extra);
        imgui::push_style_color(ImGuiCol::Button, COL_CONFIRM_BTN);
        imgui::push_style_color(ImGuiCol::ButtonHovered, COL_CONFIRM_HOV);
        if imgui::button(t.btn_extra_search, ImVec2 { x: 0.0, y: 0.0 }) {
            state.start_extra_search();
        }
        imgui::pop_style_color(2);
        imgui::end_disabled();
    }

    imgui::same_line(0.0, 6.0);
    if imgui::button(t.btn_clear, ImVec2 { x: 0.0, y: 0.0 }) {
        state.clear_skills();
    }

    imgui::same_line(0.0, 12.0);
    imgui::align_text_to_frame_padding();
    if state.selected_cnt == 0 {
        text_col(
            COL_MUTED,
            if zh {
                "请在左侧按属性选择目标技能（最多 8 个）"
            } else {
                "Pick target skills by category on the left (up to 8)"
            },
        );
    } else {
        let mut remove_idx: Option<usize> = None;
        if let Some(ref db) = state.db {
            for i in 0..state.selected_cnt {
                if i > 0 {
                    imgui::same_line(0.0, 5.0);
                }
                let name = db.act_name_by_id(state.selected_act_ids[i], zh);
                let label = format!("{} x###asb_sel_{}", name, i);
                if let Ok(cl) = CString::new(label) {
                    imgui::push_style_color(ImGuiCol::Button, COL_ACTIVE_BTN);
                    imgui::push_style_color(ImGuiCol::ButtonHovered, COL_ACTIVE_HOV);
                    if imgui::small_button(&cl) {
                        remove_idx = Some(i);
                    }
                    imgui::pop_style_color(2);
                }
            }
        }
        if let Some(idx) = remove_idx {
            state.remove_skill_at(idx);
        }
    }

    if running {
        let frac = (state.solver.results.len() as f32 / 80.0).min(1.0);
        let txt = if zh {
            format!(
                "搜索中... 已命中 {} 套（已探 {} 节点）",
                state.solver.results.len(),
                state.solver.nodes_visited
            )
        } else {
            format!(
                "Searching... {} sets ({} nodes)",
                state.solver.results.len(),
                state.solver.nodes_visited
            )
        };
        if let Ok(cs) = CString::new(txt) {
            imgui::progress_bar(frac, ImVec2 { x: -1.0, y: 0.0 }, Some(&cs));
        }
    } else if extra_running {
        let tot = state.extra.total_candidates.max(1);
        let frac = (state.extra.tested_candidates as f32 / tot as f32).min(1.0);
        let txt = if zh {
            format!(
                "追加检索中... {}/{} ・ 已发现 {} 项可追加技能",
                state.extra.tested_candidates,
                state.extra.total_candidates,
                state.extra.hits.len()
            )
        } else {
            format!(
                "Checking extra skills... {}/{} | {} found",
                state.extra.tested_candidates,
                state.extra.total_candidates,
                state.extra.hits.len()
            )
        };
        if let Ok(cs) = CString::new(txt) {
            imgui::progress_bar(frac, ImVec2 { x: -1.0, y: 0.0 }, Some(&cs));
        }
    }
}

fn render_weapon_slots_bar(
    settings: &mut Settings,
    snap: &HunterSnapshot,
    t: &Text,
    zh: bool,
    id_suffix: &str,
) -> bool {
    let mut changed = false;
    imgui::align_text_to_frame_padding();
    imgui::text(if zh { "武器孔数设置:" } else { "Weapon Slots:" });

    for mode in 0u8..=4 {
        imgui::same_line(0.0, 4.0);
        let active = settings.weapon_slots_mode == mode;
        if active {
            imgui::push_style_color(ImGuiCol::Button, COL_ACTIVE_BTN);
            imgui::push_style_color(ImGuiCol::ButtonHovered, COL_ACTIVE_HOV);
        }
        let clicked = if mode == 0 {
            let lbl = if snap.save_loaded && !snap.is_prowler {
                if zh {
                    format!("自动({}孔)###asb_ws_{}_0", snap.weapon_slots, id_suffix)
                } else {
                    format!("Auto({}s)###asb_ws_{}_0", snap.weapon_slots, id_suffix)
                }
            } else {
                let base = t.wslots_auto.to_str().unwrap_or("Auto");
                let visible = base.split("###").next().unwrap_or(base);
                format!("{}###asb_ws_{}_0", visible, id_suffix)
            };
            CString::new(lbl).map_or(false, |cl| imgui::small_button(&cl))
        } else {
            let slots = mode - 1;
            let lbl = if zh {
                format!("{}孔###asb_ws_{}_{}", slots, id_suffix, mode)
            } else {
                format!("{}s###asb_ws_{}_{}", slots, id_suffix, mode)
            };
            CString::new(lbl).map_or(false, |cl| imgui::small_button(&cl))
        };
        if active {
            imgui::pop_style_color(2);
        }
        if clicked && settings.weapon_slots_mode != mode {
            settings.weapon_slots_mode = mode;
            changed = true;
        }
    }

    if settings.weapon_slots_mode >= 1 && snap.save_loaded && !snap.is_prowler {
        let want = settings.weapon_slots_mode - 1;
        if want > snap.weapon_slots {
            imgui::same_line(0.0, 8.0);
            let note = if zh {
                format!("（当前武器 {} 孔，登记时需换至足孔武器）", snap.weapon_slots)
            } else {
                format!("(equipped {}s; swap weapon if needed)", snap.weapon_slots)
            };
            text_col(COL_WARN, &note);
        }
    }

    changed
}

fn render_skill_picker(state: &mut UiState, t: &Text, zh: bool) {
    for row in 0..2 {
        for col in 0..4 {
            let ci = row * 4 + col;
            if ci >= NUM_CATEGORIES {
                break;
            }
            if col > 0 {
                imgui::same_line(0.0, 4.0);
            }
            let active = state.active_cat == ci;
            if active {
                imgui::push_style_color(ImGuiCol::Button, COL_ACTIVE_BTN);
                imgui::push_style_color(ImGuiCol::ButtonHovered, COL_ACTIVE_HOV);
            }
            if imgui::button(t.cat_names[ci], ImVec2 { x: 84.0, y: 0.0 }) {
                state.active_cat = ci;
            }
            if active {
                imgui::pop_style_color(2);
            }
        }
    }

    imgui::spacing();

    let mut clicked: Option<(u8, i8, u16)> = None;
    let avail = imgui::get_content_region_avail();
    let child_h = (avail.y - 4.0).max(160.0);
    if imgui::begin_child(
        Id::Str(c"asb_skill_list"),
        ImVec2 { x: 0.0, y: child_h },
        ImGuiChildFlags::Borders,
        ImGuiWindowFlags::None,
    ) {
        if let Some(ref db) = state.db {
            let cat = state.active_cat as u8;
            for st in &db.skill_trees {
                if st.id == 0 || st.id == SKILL_TORSO_UP || st.category != cat {
                    continue;
                }
                let mut acts: [(u16, i8); 4] = [(0, 0); 4];
                let mut acnt = 0usize;
                for sa in &db.skill_acts {
                    if sa.tree_id == st.id && !sa.is_negative && acnt < 4 {
                        acts[acnt] = (sa.skill_id, sa.req_pts);
                        acnt += 1;
                    }
                }
                if acnt == 0 {
                    continue;
                }

                let tname = db.tree_name(st.id, zh);
                imgui::align_text_to_frame_padding();
                text_col(COL_MUTED, tname);

                for idx in 0..acnt {
                    let (sid, req) = acts[idx];
                    imgui::same_line(0.0, 5.0);
                    let is_sel = (0..state.selected_cnt).any(|k| state.selected_act_ids[k] == sid);
                    let aname = db.act_name_by_id(sid, zh);
                    let lbl = format!("{}###asb_a_{}", aname, sid);
                    if let Ok(cl) = CString::new(lbl) {
                        if is_sel {
                            imgui::push_style_color(ImGuiCol::Button, COL_ACTIVE_BTN);
                            imgui::push_style_color(ImGuiCol::ButtonHovered, COL_ACTIVE_HOV);
                        }
                        if imgui::small_button(&cl) {
                            clicked = Some((st.id, req, sid));
                        }
                        if is_sel {
                            imgui::pop_style_color(2);
                        }
                    }
                }
            }
        }
    }
    imgui::end_child();

    if let Some((tid, req, sid)) = clicked {
        state.toggle_skill(tid, req, sid);
    }
}

fn render_results_pane(state: &mut UiState, t: &Text, zh: bool, snap: &HunterSnapshot) {
    let total_res = state.solver.results.len();
    let total_pages = state.solver.total_pages();
    if total_pages > 0 && state.page >= total_pages {
        state.page = total_pages - 1;
    }

    // 1. 顶部 10 页分页条（每页 8 套）
    imgui::begin_disabled(state.page == 0 || total_pages == 0);
    if imgui::small_button(t.prev_page) && state.page > 0 {
        state.page -= 1;
        state.confirm_reg_idx = None;
    }
    imgui::end_disabled();

    for p in 0..MAX_PAGES {
        imgui::same_line(0.0, 3.0);
        let has_page = p < total_pages;
        let is_cur = has_page && state.page == p;
        imgui::begin_disabled(!has_page);
        if is_cur {
            imgui::push_style_color(ImGuiCol::Button, COL_ACTIVE_BTN);
            imgui::push_style_color(ImGuiCol::ButtonHovered, COL_ACTIVE_HOV);
        }
        let lbl = format!("{}###asb_p{}", p + 1, p);
        if let Ok(cl) = CString::new(lbl) {
            if imgui::small_button(&cl) {
                state.page = p;
                state.confirm_reg_idx = None;
            }
        }
        if is_cur {
            imgui::pop_style_color(2);
        }
        imgui::end_disabled();
    }

    imgui::same_line(0.0, 3.0);
    imgui::begin_disabled(total_pages == 0 || state.page + 1 >= total_pages);
    if imgui::small_button(t.next_page) && state.page + 1 < total_pages {
        state.page += 1;
        state.confirm_reg_idx = None;
    }
    imgui::end_disabled();

    imgui::same_line(0.0, 8.0);
    let summary = if zh {
        format!(
            "共 {} 套 ({}/{}页)",
            total_res,
            if total_pages == 0 { 0 } else { state.page + 1 },
            total_pages
        )
    } else {
        format!(
            "{} sets (P{}/{})",
            total_res,
            if total_pages == 0 { 0 } else { state.page + 1 },
            total_pages
        )
    };
    text_col(COL_MUTED, &summary);

    // 按当前窗口实际剩余高度与实时字号/行高自适应分配三大区域：
    // 1) 追加检索结果区（展开时可一键放大占满右侧）
    // 2) 当前页 8 套结果表格（优先完整展示全部 8 行，不压缩成 2 行）
    // 3) 选中方案详情卡（按真实内容行数贴合高度，避免底部大块黑空挤占上方列表）
    let show_extra = state.extra_panel_open && state.extra.status != ExtraSearchStatus::Idle;
    let avail_y = imgui::get_content_region_avail().y.max(300.0);
    let em = imgui::get_text_line_height().max(12.0);
    let line_h = imgui::get_text_line_height_with_spacing().max(em + 4.0);
    let frame_h = imgui::get_frame_height_with_spacing().max(line_h + 4.0);
    let cell_pad_y = unsafe { (*forge::sys::imgui::igGetStyle()).CellPadding.y };
    let row_h = em + cell_pad_y * 2.0 + 2.0;
    let table_ideal = row_h * 9.3 + 10.0; // 表头 + 8 套完整无滚动

    if show_extra && state.extra_expanded {
        let full_h = (avail_y - 4.0).max(240.0);
        render_extra_skills_panel(state, t, zh, snap, full_h);
        return;
    }

    let (extra_h, table_h, detail_h) = if show_extra {
        let detail_ideal = line_h * 11.5 + frame_h * 3.0 + 22.0;
        let dh = detail_ideal.min(avail_y * 0.38).max(175.0);
        let upper = (avail_y - dh - 10.0).max(240.0);
        let th = table_ideal.min(upper * 0.54).max(150.0);
        let eh = (upper - th - 4.0).max(150.0);
        (eh, th, dh)
    } else {
        let detail_min = (line_h * 11.5 + frame_h * 2.6 + 20.0).min(avail_y * 0.45);
        let th = table_ideal
            .min((avail_y - detail_min - 6.0).max(avail_y * 0.48))
            .max(180.0);
        let dh = (avail_y - th - 6.0).max(170.0);
        (0.0, th, dh)
    };

    // 1.5 追加检索结果面板（仅在点击「追加检索」后展开，点击任意技能直接追加并重搜）
    if show_extra {
        render_extra_skills_panel(state, t, zh, snap, extra_h);
    }

    // 2. 当前页 8 套结果表格
    let tbl_flags = ImGuiTableFlags::Borders
        | ImGuiTableFlags::RowBg
        | ImGuiTableFlags::ScrollY
        | ImGuiTableFlags::Resizable;
    if imgui::begin_table(
        c"asb_res_tbl",
        5,
        tbl_flags,
        ImVec2 { x: 0.0, y: table_h },
        0.0,
    ) {
        imgui::table_setup_scroll_freeze(0, 1);
        imgui::table_setup_column(t.col_rank, ImGuiTableColumnFlags::WidthFixed, (em * 2.2).max(28.0), 0);
        imgui::table_setup_column(t.col_def, ImGuiTableColumnFlags::WidthFixed, (em * 3.8).max(48.0), 0);
        imgui::table_setup_column(t.col_armors, ImGuiTableColumnFlags::WidthStretch, 0.60, 0);
        imgui::table_setup_column(t.col_charm, ImGuiTableColumnFlags::WidthStretch, 0.40, 0);
        imgui::table_setup_column(t.col_free, ImGuiTableColumnFlags::WidthFixed, (em * 2.8).max(34.0), 0);
        imgui::table_headers_row();

        if let Some(ref db) = state.db {
            let start = state.page * SETS_PER_PAGE;
            let end = (start + SETS_PER_PAGE).min(total_res);
            for idx in start..end {
                let res = &state.solver.results[idx];
                imgui::table_next_row(ImGuiTableRowFlags::None, 0.0);

                imgui::table_set_column_index(0);
                let is_sel = state.selected_result == Some(idx);
                let r_lbl = format!("{:02}###asb_row_{}", idx + 1, idx);
                if let Ok(cl) = CString::new(r_lbl) {
                    if imgui::selectable(
                        &cl,
                        is_sel,
                        ImGuiSelectableFlags::SpanAllColumns,
                        ImVec2 { x: 0.0, y: 0.0 },
                    ) {
                        state.selected_result = Some(idx);
                        state.confirm_reg_idx = None;
                    }
                }

                imgui::table_set_column_index(1);
                let dtxt = format!("{}", res.total_def);
                imgui::text(&dtxt);

                imgui::table_set_column_index(2);
                let arm_summary = format!(
                    "{} / {} / {} / {} / {}",
                    db.armor_name(res.armor_idx[0], zh),
                    db.armor_name(res.armor_idx[1], zh),
                    db.armor_name(res.armor_idx[2], zh),
                    db.armor_name(res.armor_idx[3], zh),
                    db.armor_name(res.armor_idx[4], zh),
                );
                imgui::text(&arm_summary);

                imgui::table_set_column_index(3);
                let ch_txt = format_charm_short(db, res, zh);
                imgui::text(&ch_txt);

                imgui::table_set_column_index(4);
                let ftxt = format!("{}", res.free_slots);
                imgui::text(&ftxt);
            }
        }
        imgui::end_table();
    }

    // 3. 选中方案详情卡 + 自定义名称 + 自动选空位 / 无空位覆盖登记
    let rem_detail_h = (imgui::get_content_region_avail().y - 4.0).max(detail_h.min(170.0));
    if imgui::begin_child(
        Id::Str(c"asb_detail"),
        ImVec2 { x: 0.0, y: rem_detail_h },
        ImGuiChildFlags::Borders,
        ImGuiWindowFlags::None,
    ) {
        if let Some(sel_idx) = state.selected_result {
            if sel_idx < state.solver.results.len() {
                render_selected_detail(state, sel_idx, t, zh, snap);
            }
        } else if state.solver.status == SolverStatus::Done && total_res == 0 && state.selected_cnt > 0 {
            text_col(
                COL_WARN,
                if zh {
                    "未找到同时满足所有目标技能的合法配装，请减少技能或调低档位。"
                } else {
                    "No legal set satisfies all selected skills; try fewer or lower tiers."
                },
            );
        } else {
            text_col(
                COL_MUTED,
                if zh {
                    "点击上方任意配装行查看满级防具、合法护石、装饰珠明细并一键登记。"
                } else {
                    "Select a set above to inspect details and register to a set slot."
                },
            );
        }
    }
    imgui::end_child();
}

fn render_selected_detail(
    state: &mut UiState,
    sel_idx: usize,
    t: &Text,
    zh: bool,
    snap: &HunterSnapshot,
) {
    let mut trigger_req: Option<RegisterRequest> = None;
    let mut want_auto_name = false;
    let mut want_clear_name = false;

    if let Some(ref db) = state.db {
        let res = &state.solver.results[sel_idx];

        // 标题行：防御 + 五耐性 + 余孔
        let hdr = if zh {
            format!(
                "方案 #{:02} | 满级总防 {} | 耐性 火{:+} 水{:+} 雷{:+} 冰{:+} 龙{:+} | 剩余空孔 {}",
                sel_idx + 1,
                res.total_def,
                res.res_total[0],
                res.res_total[1],
                res.res_total[2],
                res.res_total[3],
                res.res_total[4],
                res.free_slots,
            )
        } else {
            format!(
                "Set #{:02} | Max Def {} | Res F{:+} W{:+} T{:+} I{:+} D{:+} | Free Slots {}",
                sel_idx + 1,
                res.total_def,
                res.res_total[0],
                res.res_total[1],
                res.res_total[2],
                res.res_total[3],
                res.res_total[4],
                res.free_slots,
            )
        };
        imgui::text(&hdr);

        let w_decos = format_decos_list(db, &res.decos[0], res.deco_counts[0], zh);
        let w_line = if state.solver.query.weapon_slots == res.weapon_used_slots {
            if zh {
                format!("  武器: [需要 {} 孔]  {}", res.weapon_used_slots, w_decos)
            } else {
                format!("  Weapon: [Uses {}s]  {}", res.weapon_used_slots, w_decos)
            }
        } else if zh {
            format!(
                "  武器: [按 {} 孔配装 / 实际用 {} 孔]  {}",
                state.solver.query.weapon_slots, res.weapon_used_slots, w_decos
            )
        } else {
            format!(
                "  Weapon: [Searched {}s / Uses {}s]  {}",
                state.solver.query.weapon_slots, res.weapon_used_slots, w_decos
            )
        };
        imgui::text(&w_line);

        for p in 0..5 {
            let a = &db.armors[res.armor_idx[p] as usize];
            let dstr = format_decos_list(db, &res.decos[p + 1], res.deco_counts[p + 1], zh);
            let line = format!(
                "  {}: {} (Lv.{} / {}防 / {}孔)  {}",
                t.part_names[p],
                db.armor_name(res.armor_idx[p], zh),
                a.max_level_0based + 1,
                a.max_def,
                a.slots,
                dstr
            );
            imgui::text(&line);
        }

        let c_decos = format_decos_list(db, &res.decos[6], res.deco_counts[6], zh);
        let c_line = if zh {
            format!("  护石: {}  {}", format_charm_full(db, res, zh), c_decos)
        } else {
            format!("  Charm: {}  {}", format_charm_full(db, res, zh), c_decos)
        };
        imgui::text(&c_line);

        // 发动技能总览
        let mut pos_list = Vec::new();
        let mut neg_list = Vec::new();
        for &(sid, is_neg) in &res.activated_skills {
            let nm = db.act_name_by_id(sid, zh);
            if !nm.is_empty() {
                if is_neg {
                    neg_list.push(nm);
                } else {
                    pos_list.push(nm);
                }
            }
        }
        let sk_line = if zh {
            format!("发动技能: {}", pos_list.join(" / "))
        } else {
            format!("Skills: {}", pos_list.join(" / "))
        };
        text_col(COL_OK, &sk_line);
        if !neg_list.is_empty() {
            let nl = if zh {
                format!("负面技能: {}", neg_list.join(" / "))
            } else {
                format!("Negative: {}", neg_list.join(" / "))
            };
            text_col(COL_ERR, &nl);
        }

        imgui::separator();

        // 自定义组合名称输入栏（支持键盘输入 + 一键按技能命名 + 清空）
        imgui::align_text_to_frame_padding();
        imgui::text(if zh { "组合名称:" } else { "Set Name:" });
        imgui::same_line(0.0, 6.0);
        let hint_str = t.set_name_hint.to_str().unwrap_or("");
        let name_w = (imgui::calc_text_size(hint_str, false, 0.0).x + 28.0)
            .clamp(220.0, 420.0);
        imgui::set_next_item_width(name_w);
        let _ = imgui::input_text_with_hint(
            c"###asb_set_name",
            t.set_name_hint,
            &mut state.custom_name_buf,
            ImGuiInputTextFlags::None,
        );
        state.custom_name_buf[MYSET_NAME_LEN - 1] = 0;

        imgui::same_line(0.0, 6.0);
        if imgui::small_button(t.btn_auto_name) {
            want_auto_name = true;
        }
        imgui::same_line(0.0, 4.0);
        if imgui::small_button(t.btn_clear_name) {
            want_clear_name = true;
        }

        // 若无空位，展示覆盖槽位选择器与原名称提示
        let is_full = snap.first_empty_myset.is_none() && snap.myset_total > 0;
        if is_full {
            if state.overwrite_slot >= snap.myset_total {
                state.overwrite_slot = 0;
            }
            game::set_overwrite_preview_slot(state.overwrite_slot);

            text_col(
                COL_WARN,
                &if zh {
                    format!("组合槽已满 ({}/{})，无空位可自动保存，请选择覆盖目标槽位：", snap.myset_used, snap.myset_total)
                } else {
                    format!("All set slots full ({}/{}). Pick a slot to overwrite:", snap.myset_used, snap.myset_total)
                },
            );
            if imgui::small_button(c"-8###asb_ov_m8") {
                state.overwrite_slot = state.overwrite_slot.saturating_sub(8);
                state.confirm_reg_idx = None;
                game::set_overwrite_preview_slot(state.overwrite_slot);
            }
            imgui::same_line(0.0, 3.0);
            if imgui::small_button(c"-1###asb_ov_m1") {
                state.overwrite_slot = state.overwrite_slot.saturating_sub(1);
                state.confirm_reg_idx = None;
                game::set_overwrite_preview_slot(state.overwrite_slot);
            }
            imgui::same_line(0.0, 6.0);
            let old_nm = if snap.overwrite_preview_slot == state.overwrite_slot {
                snap.overwrite_preview_str()
            } else {
                "..."
            };
            let ov_txt = if zh {
                format!("目标槽 #{:02}（原名: {}）", state.overwrite_slot + 1, old_nm)
            } else {
                format!("Target #{:02} (current: {})", state.overwrite_slot + 1, old_nm)
            };
            imgui::text(&ov_txt);
            imgui::same_line(0.0, 6.0);
            if imgui::small_button(c"+1###asb_ov_p1") {
                if state.overwrite_slot + 1 < snap.myset_total {
                    state.overwrite_slot += 1;
                    state.confirm_reg_idx = None;
                    game::set_overwrite_preview_slot(state.overwrite_slot);
                }
            }
            imgui::same_line(0.0, 3.0);
            if imgui::small_button(c"+8###asb_ov_p8") {
                state.overwrite_slot = (state.overwrite_slot + 8).min(snap.myset_total - 1);
                state.confirm_reg_idx = None;
                game::set_overwrite_preview_slot(state.overwrite_slot);
            }
        }

        // 若当前手持武器孔数或剑/枪类型不满足本方案要求，提前提示
        let weapon_class_ok = snap.is_gunner == state.solver.query.is_gunner;
        let weapon_slots_ok = snap.weapon_slots >= res.weapon_used_slots;
        if !weapon_class_ok {
            text_col(
                COL_WARN,
                if zh {
                    "当前手持武器剑/枪类型与本方案不符，请更换武器或重新配装。"
                } else {
                    "Equipped weapon class mismatches this build; swap weapon or re-search."
                },
            );
        } else if !weapon_slots_ok {
            let msg = if zh {
                format!(
                    "当前手持武器仅 {} 孔，本方案武器槽实际需 {} 孔，请先更换武器后再登记。",
                    snap.weapon_slots, res.weapon_used_slots
                )
            } else {
                format!(
                    "Equipped weapon has {}s, but this build uses {} weapon slots; equip a suitable weapon first.",
                    snap.weapon_slots, res.weapon_used_slots
                )
            };
            text_col(COL_WARN, &msg);
        }

        // 一键登记 / 覆盖保存按钮（二次确认防误触；总是生成全新 5 防具 + 1 护石）
        let busy = game::register_busy();
        let ready_to_reg = game::fns_verified()
            && snap.save_loaded
            && snap.in_village
            && !snap.in_quest
            && !snap.is_prowler
            && weapon_class_ok
            && weapon_slots_ok
            && snap.myset_total > 0
            && !busy;

        let build_req = |allow_overwrite: bool, target_slot: Option<u16>| -> RegisterRequest {
            let mut arm_pairs = [(0u16, 0u8); 5];
            for p in 0..5 {
                let a = &db.armors[res.armor_idx[p] as usize];
                arm_pairs[p] = (a.series_id, a.max_level_0based);
            }
            RegisterRequest {
                armors: arm_pairs,
                charm: res.charm,
                decos: res.decos,
                deco_counts: res.deco_counts,
                need_weapon_slots: res.weapon_used_slots,
                want_gunner: state.solver.query.is_gunner,
                target_slot,
                allow_overwrite,
                custom_name: state.custom_name_buf,
            }
        };

        if state.confirm_reg_idx == Some(sel_idx) {
            let (conf_lbl, btn_col, hov_col, req_to_send) = if let Some(empty_idx) = snap.first_empty_myset {
                let lbl = if zh {
                    format!("确认生成新装备并保存到空位 #{:02}###asb_reg_yes", empty_idx + 1)
                } else {
                    format!("Confirm New Gear & Save to Empty #{:02}###asb_reg_yes", empty_idx + 1)
                };
                (lbl, COL_CONFIRM_BTN, COL_CONFIRM_HOV, build_req(false, None))
            } else {
                let ov = state.overwrite_slot;
                let lbl = if zh {
                    format!("确认覆盖保存至组合槽 #{:02}（生成新装备）###asb_reg_yes", ov + 1)
                } else {
                    format!("Confirm Overwrite Set #{:02} (New Gear)###asb_reg_yes", ov + 1)
                };
                (lbl, COL_DANGER_BTN, COL_DANGER_HOV, build_req(true, Some(ov)))
            };

            imgui::begin_disabled(!ready_to_reg);
            imgui::push_style_color(ImGuiCol::Button, btn_col);
            imgui::push_style_color(ImGuiCol::ButtonHovered, hov_col);
            if let Ok(cl) = CString::new(conf_lbl) {
                if imgui::button(&cl, ImVec2 { x: 0.0, y: 0.0 }) {
                    trigger_req = Some(req_to_send);
                }
            }
            imgui::pop_style_color(2);
            imgui::end_disabled();

            imgui::same_line(0.0, 8.0);
            if imgui::button(t.btn_cancel, ImVec2 { x: 0.0, y: 0.0 }) {
                state.confirm_reg_idx = None;
            }
        } else {
            let (btn_lbl, btn_col, hov_col) = if let Some(empty_idx) = snap.first_empty_myset {
                let lbl = if zh {
                    format!("一键生成并登记至空位槽 #{:02}###asb_reg_arm", empty_idx + 1)
                } else {
                    format!("Create New Gear & Save to Empty #{:02}###asb_reg_arm", empty_idx + 1)
                };
                (lbl, COL_ACTIVE_BTN, COL_ACTIVE_HOV)
            } else {
                let ov = state.overwrite_slot;
                let lbl = if zh {
                    format!("无空位：覆盖保存至槽 #{:02}###asb_reg_arm", ov + 1)
                } else {
                    format!("Full: Overwrite Slot #{:02}###asb_reg_arm", ov + 1)
                };
                (lbl, COL_DANGER_BTN, COL_DANGER_HOV)
            };
            imgui::begin_disabled(!ready_to_reg);
            imgui::push_style_color(ImGuiCol::Button, btn_col);
            imgui::push_style_color(ImGuiCol::ButtonHovered, hov_col);
            if let Ok(cl) = CString::new(btn_lbl) {
                if imgui::button(&cl, ImVec2 { x: 0.0, y: 0.0 }) {
                    state.confirm_reg_idx = Some(sel_idx);
                }
            }
            imgui::pop_style_color(2);
            imgui::end_disabled();
        }
    }

    if want_auto_name {
        state.fill_auto_skill_name(zh);
    }
    if want_clear_name {
        state.custom_name_buf = [0; MYSET_NAME_LEN];
    }

    if let Some(req) = trigger_req {
        if game::submit_register(req) {
            state.confirm_reg_idx = None;
            state.feedback_color = COL_MUTED;
            state.feedback_msg = String::from(if zh {
                "正在主线程生成全新装备与护石并保存..."
            } else {
                "Creating fresh gear & saving set on game thread..."
            });
            state.feedback_timer = FEEDBACK_FRAMES;
        }
    }

    if state.feedback_timer > 0 && !state.feedback_msg.is_empty() {
        imgui::same_line(0.0, 10.0);
        imgui::align_text_to_frame_padding();
        text_col(state.feedback_color, &state.feedback_msg);
    }
}

fn format_charm_short(db: &Database, res: &BuildResult, zh: bool) -> String {
    let ch = res.charm;
    let s1 = if ch.s1 != 0 {
        format!("{}{:+}", db.tree_name(ch.s1, zh), ch.p1)
    } else {
        String::new()
    };
    let s2 = if ch.s2 != 0 {
        format!(" {}{:+}", db.tree_name(ch.s2, zh), ch.p2)
    } else {
        String::new()
    };
    let sl = match ch.slots {
        3 => "OOO",
        2 => "OO-",
        1 => "O--",
        _ => "---",
    };
    format!("{}{} {}", s1, s2, sl)
}

fn format_charm_full(db: &Database, res: &BuildResult, zh: bool) -> String {
    format!(
        "{} [{}]",
        db.amulet_name(res.charm.amulet_id, zh),
        format_charm_short(db, res, zh)
    )
}

fn format_decos_list(db: &Database, decos: &[u16; 3], cnt: u8, zh: bool) -> String {
    let n = (cnt as usize).min(3);
    if n == 0 {
        return String::new();
    }
    let mut parts = Vec::with_capacity(n);
    for i in 0..n {
        if decos[i] != 0 {
            parts.push(db.deco_name(decos[i], zh));
        }
    }
    if parts.is_empty() {
        String::new()
    } else {
        format!("[{}]", parts.join(", "))
    }
}

fn render_extra_skills_panel(
    state: &mut UiState,
    t: &Text,
    zh: bool,
    snap: &HunterSnapshot,
    panel_h: f32,
) {
    let mut picked: Option<ExtraSkillHit> = None;
    let mut close_panel = false;
    let mut toggle_expand = false;

    if imgui::begin_child(
        Id::Str(c"asb_extra_box"),
        ImVec2 { x: 0.0, y: panel_h },
        ImGuiChildFlags::Borders,
        ImGuiWindowFlags::None,
    ) {
        let running = state.extra.status == ExtraSearchStatus::Running;
        let hit_cnt = state.extra.hits.len();
        if running {
            let hdr = if zh {
                format!(
                    "追加检索中 ({}/{})，已发现 {} 项（点击直接追加并重搜）：",
                    state.extra.tested_candidates, state.extra.total_candidates, hit_cnt
                )
            } else {
                format!(
                    "Checking extra skills ({}/{}), {} found (click to add & search):",
                    state.extra.tested_candidates, state.extra.total_candidates, hit_cnt
                )
            };
            text_col(COL_MUTED, &hdr);
        } else if hit_cnt == 0 {
            text_col(
                COL_WARN,
                if zh {
                    "当前条件已达上限，无法再追加更多技能。"
                } else {
                    "No additional skills can be added under current constraints."
                },
            );
        } else {
            let hdr = if zh {
                format!("可追加技能：共 {} 项（点击直接追加并重新配装）", hit_cnt)
            } else {
                format!("Extra skills available: {} (click to add & re-search)", hit_cnt)
            };
            text_col(COL_OK, &hdr);
        }
        imgui::same_line(0.0, 10.0);
        let exp_lbl = if state.extra_expanded {
            t.btn_restore_extra
        } else {
            t.btn_expand_extra
        };
        if imgui::small_button(exp_lbl) {
            toggle_expand = true;
        }
        imgui::same_line(0.0, 6.0);
        if imgui::small_button(t.btn_close_extra) {
            close_panel = true;
        }

        let style = unsafe { &*forge::sys::imgui::igGetStyle() };
        let btn_pad_x = style.FramePadding.x * 2.0 + 4.0;
        let item_gap = style.ItemSpacing.x.max(4.0);
        let max_w = (imgui::get_content_region_avail().x - style.ScrollbarSize - 6.0).max(200.0);

        // 分类快捷筛选行（全部 / 可升级 / 各有命中的属性类别），结果较多时一眼定位
        if hit_cnt > 0 {
            let up_cnt = state.extra.hits.iter().filter(|h| h.is_upgrade).count();
            let mut cat_cnts = [0usize; NUM_CATEGORIES];
            for h in &state.extra.hits {
                if !h.is_upgrade && (h.category as usize) < NUM_CATEGORIES {
                    cat_cnts[h.category as usize] += 1;
                }
            }
            // 若当前筛选分类无命中则回退全部
            if state.extra_filter == 1 && up_cnt == 0 {
                state.extra_filter = 0;
            } else if state.extra_filter >= 2 {
                let c = (state.extra_filter - 2) as usize;
                if c >= NUM_CATEGORIES || cat_cnts[c] == 0 {
                    state.extra_filter = 0;
                }
            }

            let mut cur_x = 0.0f32;
            let mut draw_filter_btn = |fid: u8, vis: &str| {
                let bw = imgui::calc_text_size(vis, false, 0.0).x + btn_pad_x;
                if cur_x > 0.0 && cur_x + bw <= max_w {
                    imgui::same_line(0.0, 4.0);
                    cur_x += bw + 4.0;
                } else {
                    cur_x = bw + 4.0;
                }
                let active = state.extra_filter == fid;
                if active {
                    imgui::push_style_color(ImGuiCol::Button, COL_ACTIVE_BTN);
                    imgui::push_style_color(ImGuiCol::ButtonHovered, COL_ACTIVE_HOV);
                }
                let lbl = format!("{}###asb_exf_{}", vis, fid);
                if let Ok(cl) = CString::new(lbl) {
                    if imgui::small_button(&cl) {
                        state.extra_filter = fid;
                    }
                }
                if active {
                    imgui::pop_style_color(2);
                }
            };

            let all_txt = if zh {
                format!("全部({})", hit_cnt)
            } else {
                format!("All({})", hit_cnt)
            };
            draw_filter_btn(0, &all_txt);

            if up_cnt > 0 {
                let up_txt = if zh {
                    format!("可升级({})", up_cnt)
                } else {
                    format!("Upgrades({})", up_cnt)
                };
                draw_filter_btn(1, &up_txt);
            }
            for cat in 0..NUM_CATEGORIES {
                if cat_cnts[cat] == 0 {
                    continue;
                }
                let cat_raw = t.cat_names[cat].to_str().unwrap_or("");
                let cat_vis = cat_raw.split("###").next().unwrap_or(cat_raw);
                let txt = format!("{}({})", cat_vis, cat_cnts[cat]);
                draw_filter_btn((cat + 2) as u8, &txt);
            }
            imgui::separator();
        }

        if let Some(ref db) = state.db {
            // 1. 优先展示可升级的已有技能（绿底高亮）
            let show_upgrades = state.extra_filter == 0 || state.extra_filter == 1;
            let has_upgrades = show_upgrades && state.extra.hits.iter().any(|h| h.is_upgrade);
            if has_upgrades {
                let tag = if zh { "可升级:" } else { "Upgrades:" };
                text_col(COL_OK, tag);
                let mut cur_x = imgui::calc_text_size(tag, false, 0.0).x + item_gap;
                for &hit in &state.extra.hits {
                    if !hit.is_upgrade {
                        continue;
                    }
                    let nm = db.act_name_by_id(hit.skill_id, zh);
                    let bw = imgui::calc_text_size(nm, false, 0.0).x + btn_pad_x;
                    if cur_x + bw <= max_w {
                        imgui::same_line(0.0, 4.0);
                        cur_x += bw + 4.0;
                    } else {
                        cur_x = bw + 4.0;
                    }
                    let lbl = format!("{}###asb_ex_{}", nm, hit.skill_id);
                    if let Ok(cl) = CString::new(lbl) {
                        imgui::push_style_color(ImGuiCol::Button, COL_CONFIRM_BTN);
                        imgui::push_style_color(ImGuiCol::ButtonHovered, COL_CONFIRM_HOV);
                        if imgui::small_button(&cl) {
                            picked = Some(hit);
                        }
                        imgui::pop_style_color(2);
                    }
                }
            }

            // 2. 按 8 大属性分组展示可新增的技能（真实像素宽度折行，绝不贴边裁切）
            for cat in 0..NUM_CATEGORIES {
                if state.extra_filter == 1
                    || (state.extra_filter >= 2 && (state.extra_filter - 2) as usize != cat)
                {
                    continue;
                }
                let any_in_cat = state
                    .extra
                    .hits
                    .iter()
                    .any(|h| !h.is_upgrade && h.category as usize == cat);
                if !any_in_cat {
                    continue;
                }
                let cat_raw = t.cat_names[cat].to_str().unwrap_or("");
                let cat_vis = cat_raw.split("###").next().unwrap_or(cat_raw);
                let tag = format!("{}:", cat_vis);
                text_col(COL_MUTED, &tag);
                let mut cur_x = imgui::calc_text_size(&tag, false, 0.0).x + item_gap;
                for &hit in &state.extra.hits {
                    if hit.is_upgrade || hit.category as usize != cat {
                        continue;
                    }
                    let nm = db.act_name_by_id(hit.skill_id, zh);
                    let bw = imgui::calc_text_size(nm, false, 0.0).x + btn_pad_x;
                    if cur_x + bw <= max_w {
                        imgui::same_line(0.0, 4.0);
                        cur_x += bw + 4.0;
                    } else {
                        cur_x = bw + 4.0;
                    }
                    let lbl = format!("{}###asb_ex_{}", nm, hit.skill_id);
                    if let Ok(cl) = CString::new(lbl) {
                        if imgui::small_button(&cl) {
                            picked = Some(hit);
                        }
                    }
                }
            }
        }
    }
    imgui::end_child();

    if toggle_expand {
        state.extra_expanded = !state.extra_expanded;
    }
    if close_panel {
        state.extra_panel_open = false;
        state.extra_expanded = false;
        if state.extra.status == ExtraSearchStatus::Running {
            state.extra.status = ExtraSearchStatus::Done;
        }
    }
    if let Some(hit) = picked {
        state.apply_extra_hit_and_search(hit, snap);
    }
}

fn text_col(col: ImVec4, s: &str) {
    if let Ok(cs) = CString::new(s) {
        imgui::text_colored(col, &cs);
    } else {
        imgui::text(s);
    }
}
