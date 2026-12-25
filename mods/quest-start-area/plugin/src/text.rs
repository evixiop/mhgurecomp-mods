//! 菜单与浮层提示文字（英文 / 中文两张表）及 28 张地图官方译名。
//!
//! 中文表只能在压入中文字体之后画（见 `common/forge/menu_font.rs`）；英文表必须是纯 ASCII，用 Forge
//! 自带的拉丁字体画。两张表里带 `###` 的标签，`###` 之后的 ImGui ID 相同：切换语言不影响控件状态。
//! 改了这里的中文后要重新运行 `scripts/build_menu_font.py`（测试会检查字体是否覆盖）。
//! 提示里的 `12` 与 `areas::AREA_MAX` 一致（测试会检查）。

use core::ffi::CStr;

use crate::areas::{CautionKind, MAP_COUNT, SkipReason, Verdict};

/// 语言下标（也是 INI `language` 的值）。
pub const EN: usize = 0;
pub const ZH: usize = 1;

pub struct Text {
    pub enabled: &'static CStr,
    pub chinese: &'static CStr,
    /// 顶部提示文字（`text_colored` 要 `CStr`）。
    pub warning: &'static CStr,
    /// 超过地图上限时不覆盖的说明（含 `AREA_MAX`）。
    pub limit: &'static str,
    pub area: &'static CStr,
    pub toast: &'static CStr,
    pub toast_scale: &'static CStr,
    pub force_type2: &'static CStr,
    pub diagnostic: &'static CStr,
    /// 设置改动后自动写盘的提示。
    pub autosave: &'static str,
    pub slider_hint: &'static str,
    pub no_quest: &'static str,
    pub quest_pending: &'static str,
    pub current_quest_prefix: &'static str,
    pub day: &'static str,
    pub night: &'static str,
    pub type2_tag: &'static str,
    pub valid_range_prefix: &'static str,
    pub toast_area_prefix: &'static str,
    pub status_reachable: &'static str,
    pub status_caution: &'static str,
    pub status_unreachable: &'static str,
    pub status_skipped: &'static str,
    pub disabled_note: &'static str,
    pub reason_one_way: &'static str,
    pub reason_no_exit: &'static str,
    pub reason_fortress_p2: &'static str,
    pub reason_forced_t2: &'static str,
    pub reason_over_limit: &'static str,
    pub reason_unsupported: &'static str,
    pub reason_type2_off: &'static str,
    pub reason_unknown_type: &'static str,
}

static EN_TEXT: Text = Text {
    enabled: c"Enabled###quest_start_area_enabled",
    chinese: c"Chinese menu###quest_start_area_language",
    warning: c"Out-of-range areas are auto-skipped; caution zones carry risk.",
    limit: "Area above the map's limit is ignored (max 12)",
    area: c"Area ID###quest_start_area_area",
    toast: c"Accept-time toast###quest_start_area_toast",
    toast_scale: c"Toast scale (%)###quest_start_area_toast_scale",
    force_type2: c"Force type 2 quests (risky)###quest_start_area_type2",
    diagnostic: c"Diagnostic log###quest_start_area_diag",
    autosave: "Changes are saved automatically.",
    slider_hint: "Sliders: D-pad / arrow keys step by 1; hold the confirm button (or Enter, Ctrl+click) to type a number.",
    no_quest: "Accepted quest: none",
    quest_pending: "Accepted quest: data loading...",
    current_quest_prefix: "Quest: ",
    day: "Day",
    night: "Night",
    type2_tag: "Type 2",
    valid_range_prefix: "Valid 0-",
    toast_area_prefix: "Start Area ",
    status_reachable: "Reachable",
    status_caution: "Reachable (caution)",
    status_unreachable: "UNREACHABLE (keeps default)",
    status_skipped: "Skipped (keeps default)",
    disabled_note: "Plugin disabled (keeps default)",
    reason_one_way: "One-way secret area (can jump out, cannot re-enter)",
    reason_no_exit: "Combat zone with no walk-back exit (Farcaster/cart only)",
    reason_fortress_p2: "Fortress phase-2 zone (mind gate progression)",
    reason_forced_t2: "Forced type 2 override (risky)",
    reason_over_limit: "Exceeds this map's area range",
    reason_unsupported: "Map not supported",
    reason_type2_off: "Type 2 quest (enable Force type 2 to override)",
    reason_unknown_type: "Unknown quest start type",
};

static ZH_TEXT: Text = Text {
    enabled: c"启用###quest_start_area_enabled",
    chinese: c"中文菜单###quest_start_area_language",
    warning: c"提示：超出地图范围会自动跳过，特殊区域仍有风险！",
    limit: "超过该地图上限的区域会被忽略（最大 12）",
    area: c"区域 ID###quest_start_area_area",
    toast: c"接任务时屏幕浮层提示###quest_start_area_toast",
    toast_scale: c"浮层字体缩放 (%)###quest_start_area_toast_scale",
    force_type2: c"强制覆盖类型 2 任务（高风险）###quest_start_area_type2",
    diagnostic: c"诊断日志###quest_start_area_diag",
    autosave: "改动会自动保存。",
    slider_hint: "滑动条：十字键 / 方向键每次 ±1；长按确认键（或 Enter、Ctrl+点击）可直接输入数字。",
    no_quest: "当前未接任务",
    quest_pending: "已接任务：数据加载中……",
    current_quest_prefix: "已接任务：",
    day: "昼",
    night: "夜",
    type2_tag: "类型2",
    valid_range_prefix: "有效区域 0~",
    toast_area_prefix: "出发区域 ",
    status_reachable: "可达",
    status_caution: "可达（注意）",
    status_unreachable: "不可达（将保留默认）",
    status_skipped: "将跳过（保留默认）",
    disabled_note: "插件未启用（不会覆盖）",
    reason_one_way: "单向秘境（跳下后无法从营地返回）",
    reason_no_exit: "无徒步回营出口（仅能回家玉或猫车返回）",
    reason_fortress_p2: "要塞后半区（注意阶段与门禁机制）",
    reason_forced_t2: "强制覆盖类型 2 任务（高风险）",
    reason_over_limit: "超出该地图有效区域范围",
    reason_unsupported: "不支持该地图",
    reason_type2_off: "类型 2 任务（未启用强制覆盖）",
    reason_unknown_type: "未知的任务出发类型",
};

/// 地图英文名（官方 MHGU 名称，纯 ASCII）。
pub static MAP_NAMES_EN: [&str; MAP_COUNT] = [
    "Unknown",
    "Jurassic Frontier",
    "Verdant Hills",
    "Arctic Ridge",
    "Misty Peaks",
    "Dunes",
    "Deserted Island",
    "Marshlands",
    "Volcano",
    "Arena",
    "Slayground",
    "Primal Forest",
    "Volcanic Hollow",
    "Ancestral Steppe",
    "Frozen Seaway",
    "Water Arena",
    "Sanctuary",
    "Forlorn Arena",
    "Sacred Pinnacle",
    "Ingle Isle",
    "Polar Field",
    "Wyvern's End",
    "Desert",
    "Jungle",
    "Ruined Pinnacle",
    "Castle Schrade",
    "Fortress",
    "Forlorn Citadel",
];

/// 地图简体中文名（与游戏简中文本一致）。
pub static MAP_NAMES_ZH: [&str; MAP_COUNT] = [
    "未知地图",
    "古代森林",
    "山林（森丘）",
    "雪山",
    "溪流",
    "旧沙漠",
    "孤岛",
    "沼泽",
    "火山",
    "斗技场",
    "立体斗技场",
    "原生林",
    "地底火山",
    "遗迹平原",
    "冰海",
    "水上斗技场",
    "禁入区域",
    "塔之秘境",
    "灵峰",
    "熔岩岛",
    "极圈",
    "龙之坟场",
    "沙漠",
    "密林",
    "无人山岭",
    "修雷德城",
    "要塞",
    "要塞废墟",
];

/// 下标 = 语言。
pub static TEXTS: [&Text; 2] = [&EN_TEXT, &ZH_TEXT];

/// 按语言取地图名（越界回退下标 0）。
pub fn map_name(lang: usize, map: Option<usize>) -> &'static str {
    let idx = map.filter(|&m| m < MAP_COUNT).unwrap_or(0);
    if lang == ZH {
        MAP_NAMES_ZH[idx]
    } else {
        MAP_NAMES_EN[idx]
    }
}

/// 判定结果短标题。
pub fn verdict_label(t: &Text, verdict: Verdict) -> &'static str {
    match verdict {
        Verdict::Reachable => t.status_reachable,
        Verdict::Caution(_) => t.status_caution,
        Verdict::Skipped(SkipReason::Type2Disabled) => t.status_skipped,
        Verdict::Skipped(_) => t.status_unreachable,
    }
}

/// 判定结果的补充说明（正常可达时返回 `None`）。
pub fn verdict_detail(t: &Text, verdict: Verdict) -> Option<&'static str> {
    match verdict {
        Verdict::Reachable => None,
        Verdict::Caution(CautionKind::OneWaySecret) => Some(t.reason_one_way),
        Verdict::Caution(CautionKind::NoWalkExit) => Some(t.reason_no_exit),
        Verdict::Caution(CautionKind::FortressPhase2) => Some(t.reason_fortress_p2),
        Verdict::Caution(CautionKind::ForcedType2) => Some(t.reason_forced_t2),
        Verdict::Skipped(SkipReason::OverMapLimit { .. }) => Some(t.reason_over_limit),
        Verdict::Skipped(SkipReason::UnsupportedMap) => Some(t.reason_unsupported),
        Verdict::Skipped(SkipReason::Type2Disabled) => Some(t.reason_type2_off),
        Verdict::Skipped(SkipReason::UnknownAreaType) => Some(t.reason_unknown_type),
    }
}
