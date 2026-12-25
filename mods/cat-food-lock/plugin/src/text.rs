//! 菜单文字(英文 / 中文两张表)。
//!
//! 中文表只能在压入中文字体之后画(见 `common/forge/menu_font.rs`); 英文表必须是 ASCII, 用 Forge
//! 自带的拉丁字体画。两张表里带 `###` 的标签, `###` 之后的 ImGui ID 相同: 切换语言不影响控件状态。
//! 字体是 `assets/catfood-cjk.ttf`(ASCII + GB2312 全集), 这里的中文必须在其中;
//! `scripts/build_menu_font.py --check` 和测试会检查。

use core::ffi::CStr;

/// 语言下标(也是 INI `language` 的值)。
pub const EN: usize = 0;
pub const ZH: usize = 1;

pub struct Text {
    pub enabled: &'static CStr,
    pub chinese: &'static CStr,
    /// 预设名为空(或画不出来)时按钮上的替代词: `P0 - preset`。
    pub preset: &'static str,
    pub preset_name: &'static CStr,
    pub preset_name_hint: &'static CStr,
    pub preset_add: &'static CStr,
    pub preset_full: &'static CStr,
    pub preset_update: &'static str,
    pub preset_delete: &'static str,
    pub preset_auto_meal: &'static str,
    pub preset_keep_meal: &'static str,
    /// 新预设自动命名用的简短效果名与档位。
    pub preset_short_effects: [&'static str; 7],
    pub preset_short_tiers: [&'static str; 3],
    pub skill_slots: [&'static CStr; 3],
    /// 未知技能 ID(> 0x41)的后缀与说明。
    pub skill_unknown_suffix: &'static str,
    pub skill_unknown_desc: &'static CStr,
    pub meal: &'static CStr,
    /// 餐品滑条下面那行: 自动 / 不改动 / 菜谱表还没就绪。
    pub meal_state: [&'static str; 3],
    /// 餐品名称行前缀(`餐品：` / `Meal: `)。
    pub meal_name_prefix: &'static str,
    /// 自动模式生效时的前缀(`自动 → #` / `Auto -> #`)。
    pub meal_auto_prefix: &'static str,
    /// 体力 / 耐力前缀。
    pub meal_hp_prefix: &'static str,
    pub meal_sta_prefix: &'static str,
    /// 推车摊基础套餐(仅体力/耐力, 无攻防/耐性字节)的提示。
    pub meal_no_effect: &'static CStr,
    /// 体力/耐力/效果全 0 的空占位项提示。
    pub meal_empty_slot: &'static CStr,
    /// 7 种食事效果名称: 攻 / 防 / 火 / 水 / 雷 / 冰 / 龙。
    pub meal_effects: [&'static str; 7],
    /// 效果档位与加号: 小 / 中 / 大(阈值取自 `main+0x1A74A4..0x1A77B0`)。
    pub meal_tiers: [&'static str; 3],
    pub diagnostic: &'static CStr,
    /// 设置改动后自动写盘的提示。
    pub autosave: &'static str,
    pub slider_hint: &'static str,
}

static EN_TEXT: Text = Text {
    enabled: c"Enabled###cat_food_lock_enabled",
    chinese: c"Chinese menu###cat_food_lock_language",
    preset: "preset",
    preset_name: c"Preset name###cat_food_lock_preset_name",
    preset_name_hint: c"Leave blank for auto name",
    preset_add: c"Save as new preset###cat_food_lock_preset_add",
    preset_full: c"Preset limit reached (16/16)",
    preset_update: "Update",
    preset_delete: "Del",
    preset_auto_meal: "Auto",
    preset_keep_meal: "Keep",
    preset_short_effects: ["Atk", "Def", "Fire", "Water", "Thun", "Ice", "Drag"],
    preset_short_tiers: ["S", "M", "L"],
    skill_slots: [
        c"Skill slot 1###cat_food_lock_skill1",
        c"Skill slot 2###cat_food_lock_skill2",
        c"Skill slot 3###cat_food_lock_skill3",
    ],
    skill_unknown_suffix: " (Unknown)",
    skill_unknown_desc: c"Unknown skill ID (valid range: 0x00..0x41)",
    meal: c"Meal id (-2 auto, -1 keep)###cat_food_lock_meal",
    meal_state: ["auto: highest attack meal", "keep current meal", "meal table not ready"],
    meal_name_prefix: "Meal: ",
    meal_auto_prefix: "Auto -> #",
    meal_hp_prefix: "HP +",
    meal_sta_prefix: "  Sta +",
    meal_no_effect: c"No Atk/Def/Res bonus",
    meal_empty_slot: c"(Empty slot, no effect)",
    meal_effects: ["Attack", "Defense", "Fire Res", "Water Res", "Thunder Res", "Ice Res", "Dragon Res"],
    meal_tiers: [" (S) +", " (M) +", " (L) +"],
    diagnostic: c"Diagnostic log###cat_food_lock_diagnostic",
    autosave: "Changes are saved automatically.",
    slider_hint: "Sliders: D-pad / arrow keys step by 1; hold the confirm button (or Enter, Ctrl+click) to type a number.",
};

static ZH_TEXT: Text = Text {
    enabled: c"启用###cat_food_lock_enabled",
    chinese: c"中文菜单###cat_food_lock_language",
    preset: "预设",
    preset_name: c"预设名###cat_food_lock_preset_name",
    preset_name_hint: c"留空则自动命名",
    preset_add: c"存为新预设###cat_food_lock_preset_add",
    preset_full: c"预设已达上限 (16/16)",
    preset_update: "覆盖",
    preset_delete: "删除",
    preset_auto_meal: "自动",
    preset_keep_meal: "不改饭",
    preset_short_effects: ["攻", "防", "火耐", "水耐", "雷耐", "冰耐", "龙耐"],
    preset_short_tiers: ["小", "中", "大"],
    skill_slots: [
        c"技能槽 1###cat_food_lock_skill1",
        c"技能槽 2###cat_food_lock_skill2",
        c"技能槽 3###cat_food_lock_skill3",
    ],
    skill_unknown_suffix: "（未知）",
    skill_unknown_desc: c"未知技能 ID（有效范围：0x00..0x41）",
    meal: c"餐品ID (-2 自动, -1 不改动)###cat_food_lock_meal",
    meal_state: ["自动：攻击加成最高的餐品", "不改动当前饭餐", "菜谱表尚未就绪"],
    meal_name_prefix: "餐品：",
    meal_auto_prefix: "自动 → #",
    meal_hp_prefix: "体力 +",
    meal_sta_prefix: "  耐力 +",
    meal_no_effect: c"无攻防/耐性加成",
    meal_empty_slot: c"（空占位项，无效果）",
    meal_effects: ["攻击", "防御", "火耐性", "水耐性", "雷耐性", "冰耐性", "龙耐性"],
    meal_tiers: ["【小】+", "【中】+", "【大】+"],
    diagnostic: c"诊断日志###cat_food_lock_diagnostic",
    autosave: "改动会自动保存。",
    slider_hint: "滑动条：十字键 / 方向键每次 ±1；长按确认键（或 Enter、Ctrl+点击）可直接输入数字。",
};

/// 下标 = 语言。
pub static TEXTS: [&Text; 2] = [&EN_TEXT, &ZH_TEXT];
