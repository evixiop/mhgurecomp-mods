//! 菜单文字(英文 / 中文两张表)。
//!
//! 中文表只能在压入中文字体之后画(见 `font`); 英文表必须是 ASCII, 用 Forge 自带的拉丁字体画。
//! 两张表里带 `###` 的标签, `###` 之后的 ImGui ID 相同: 切换语言不影响勾选 / 按钮的状态。
//! 改了这里的中文要重新运行 `scripts/build_menu_font.py`(测试会检查字体是否覆盖)。

use core::ffi::CStr;

/// 语言下标(`parts` 里 `labels` / `titles` / `combos` 的第一维, 也是 INI `language` 的值)。
pub const EN: usize = 0;
pub const ZH: usize = 1;

pub struct Text {
    pub not_installed: &'static str,
    pub enabled: &'static CStr,
    pub chinese: &'static CStr,
    pub hint: &'static str,
    pub sides: &'static str,
    /// 后面接本次运行的替换次数。
    pub applied: &'static str,
    /// 设置改动后自动写盘的提示。
    pub autosave: &'static str,
    pub all_native: &'static CStr,
    pub reset_invalid: &'static CStr,
    pub filter_label: &'static CStr,
    pub filter_hint: &'static CStr,
    pub filter_clear: &'static CStr,
    pub monster: &'static CStr,
    pub no_match: &'static CStr,
    pub reset_current: &'static CStr,
    pub configured_header: &'static str,
    pub none_configured: &'static str,
    pub group_short: [&'static str; 2],
    pub last_seen_prefix: &'static str,
    /// 下拉框里保留原生随机的一项。
    pub native: &'static CStr,
    pub no_candidates: [&'static str; 2],
    /// 菜单顶部总提醒: prefix + 数量 + suffix。
    pub menu_warn_prefix: &'static str,
    pub menu_warn_suffix: &'static str,
    /// 开局固定形态的说明行: prefix + 组0原生部位 + mid + 组1原生部位。
    pub fixed_info_prefix: &'static str,
    pub fixed_info_mid: &'static str,
    /// 组内选了非原生开局候选的提醒: prefix + 原生固定项 + mid + 所选项 + suffix。
    pub warn_non_init_prefix: &'static str,
    pub warn_non_init_mid: &'static str,
    pub warn_non_init_suffix: &'static str,
    /// 组 0 与组 1 跨位阶冲突(上位 vs G 位)的提醒。
    pub warn_rank_conflict: &'static str,
    /// 任务内运行时提醒(开局固定部位被改写): prefix + 怪名 + group_tag + 组号 + fixed_mid + 原生 + arrow + 所选 + suffix。
    pub toast_prefix: &'static str,
    pub toast_group: &'static str,
    pub toast_fixed_mid: &'static str,
    pub toast_fixed_arrow: &'static str,
    pub toast_fixed_suffix: &'static str,
    /// 任务内运行时提醒(所选部位不在当前位阶): prefix + 怪名 + group_tag + 组号 + rank_mid + 所选 + rank_arrow + 原生 + suffix。
    pub toast_rank_mid: &'static str,
    pub toast_rank_arrow: &'static str,
    pub toast_rank_suffix: &'static str,
}

static EN_TEXT: Text = Text {
    not_installed: "Not installed: unsupported main or old hyper cheat (see Forge log).",
    enabled: c"Enabled###hp_enabled",
    chinese: c"Chinese menu###hp_language",
    hint: "Initial hyper part per group; set before departure.",
    sides: "A/B = native part index, left/right not verified.",
    applied: "Applied this session: ",
    autosave: "Changes are saved automatically.",
    all_native: c"All native###hp_all_native",
    reset_invalid: c"Reset non-vanilla###hp_reset_invalid",
    filter_label: c"Filter###hp_filter",
    filter_hint: c"Name or em code",
    filter_clear: c"Clear###hp_filter_clear",
    monster: c"Monster###hp_monster",
    no_match: c"No matching monsters.",
    reset_current: c"Reset this form###hp_reset_form",
    configured_header: "Configured forms",
    none_configured: "No custom forms configured (all native).",
    group_short: ["G0 ", "G1 "],
    last_seen_prefix: "Last seen: ",
    native: c"Native",
    no_candidates: ["Group 0: no candidates", "Group 1: no candidates"],
    menu_warn_prefix: "Notice: ",
    menu_warn_suffix: " form(s) have non-vanilla initial hyper parts (see [!] items).",
    fixed_info_prefix: "Vanilla start fixed: G0 = ",
    fixed_info_mid: ", G1 = ",
    warn_non_init_prefix: "Notice: vanilla start is fixed to \"",
    warn_non_init_mid: "\"; \"",
    warn_non_init_suffix: "\" cannot occur at quest start.",
    warn_rank_conflict: "Notice: Group 0 and Group 1 belong to different ranks (HR vs G) and cannot both apply.",
    toast_prefix: "[Hyper Parts] Notice: ",
    toast_group: " G",
    toast_fixed_mid: " vanilla start is fixed to ",
    toast_fixed_arrow: ", overridden with non-vanilla ",
    toast_fixed_suffix: ".",
    toast_rank_mid: " configured ",
    toast_rank_arrow: " is not in this quest's rank; kept vanilla ",
    toast_rank_suffix: ".",
};

static ZH_TEXT: Text = Text {
    not_installed: "未安装：main 版本不符，或旧的狞猛金手指仍在生效（见 Forge 日志）。",
    enabled: c"启用###hp_enabled",
    chinese: c"中文菜单###hp_language",
    hint: "按分组指定任务开局的狞猛部位，请在出发前设置。",
    sides: "A/B 只区分原生部位索引，不代表已核实的左右。",
    applied: "本次运行已替换：",
    autosave: "改动会自动保存。",
    all_native: c"全部原生###hp_all_native",
    reset_invalid: c"清除非原生开局###hp_reset_invalid",
    filter_label: c"筛选###hp_filter",
    filter_hint: c"怪名 / 拼音 / 编号",
    filter_clear: c"清除###hp_filter_clear",
    monster: c"怪物###hp_monster",
    no_match: c"没有匹配的怪物。",
    reset_current: c"重置当前形态###hp_reset_form",
    configured_header: "已配置形态",
    none_configured: "暂无已配置形态（全部原生随机）。",
    group_short: ["组0 ", "组1 "],
    last_seen_prefix: "定位最近：",
    native: c"原生（随机）",
    no_candidates: ["组 0：无候选", "组 1：无候选"],
    menu_warn_prefix: "提醒：有 ",
    menu_warn_suffix: " 个形态配置了不符合原生开局的狞猛部位（见 [!] 项）。",
    fixed_info_prefix: "原生开局固定：组 0 = ",
    fixed_info_mid: "，组 1 = ",
    warn_non_init_prefix: "提醒：原生开局固定为「",
    warn_non_init_mid: "」，所选「",
    warn_non_init_suffix: "」不会在原生开局出现。",
    warn_rank_conflict: "提醒：组 0 与组 1 属于不同位阶（上位 / G 位），无法在同一任务中同时生效。",
    toast_prefix: "[Hyper Parts] 提醒：",
    toast_group: " 组 ",
    toast_fixed_mid: " 原生开局固定为「",
    toast_fixed_arrow: "」，已替换为非原生开局「",
    toast_fixed_suffix: "」。",
    toast_rank_mid: " 所选「",
    toast_rank_arrow: "」不在当前任务位阶中，已保留原生「",
    toast_rank_suffix: "」。",
};

/// 下标 = 语言。
pub static TEXTS: [&Text; 2] = [&EN_TEXT, &ZH_TEXT];
