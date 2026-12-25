//! 菜单文字(英文 / 中文两张表)。
//!
//! 中文表只能在压入中文字体之后画(见 `common/forge/menu_font.rs`); 英文表必须是 ASCII, 用 Forge
//! 自带的拉丁字体画。两张表里带 `###` 的标签, `###` 之后的 ImGui ID 相同: 切换语言不影响控件状态。
//! 改了这里的中文要重新运行 `scripts/build_menu_font.py`(测试会检查字体是否覆盖)。

use core::ffi::CStr;

/// 语言下标(也是 INI `language` 的值)。
pub const EN: usize = 0;
pub const ZH: usize = 1;

pub struct Text {
    pub not_installed: &'static str,
    pub enabled: &'static CStr,
    pub chinese: &'static CStr,
    pub diagnostic: &'static CStr,
    pub freeze: &'static CStr,
    pub restore: &'static CStr,
    /// 下标 = 当前锁定的怪物数(0..=2)。
    pub latched: [&'static str; 3],
    pub no_manager: &'static str,
    pub no_scan: &'static str,
    /// 上次扫描: `[0]` 槽位数 `[1]` 可冻结数 `[2]`。
    pub scan: [&'static str; 3],
    pub keys: &'static str,
    pub caution: &'static str,
}

static EN_TEXT: Text = Text {
    not_installed: "Not installed: check Forge log; remove old freeze cheats and restart.",
    enabled: c"Enable###monster_freeze_enabled",
    chinese: c"Chinese menu###monster_freeze_language",
    diagnostic: c"Diagnostic log###monster_freeze_diagnostic",
    freeze: c"Freeze first two###monster_freeze_freeze",
    restore: c"Restore###monster_freeze_restore",
    latched: ["Latched monsters: 0", "Latched monsters: 1", "Latched monsters: 2"],
    no_manager: "Monster manager: not present (not in a quest).",
    no_scan: "Monster manager: present; no freeze or restore yet.",
    scan: ["Last scan: ", " slot(s) occupied, ", " large monster(s) eligible."],
    keys: "L + R + Up: freeze; L + R + Down: restore. Changes are saved automatically.",
    caution: "Restore before changing areas or ending the quest. Offline single-player.",
};

static ZH_TEXT: Text = Text {
    not_installed: "未安装：请查看 Forge 日志；删掉旧的冻结金手指后重启游戏。",
    enabled: c"启用###monster_freeze_enabled",
    chinese: c"中文菜单###monster_freeze_language",
    diagnostic: c"诊断日志###monster_freeze_diagnostic",
    freeze: c"冻结前两只###monster_freeze_freeze",
    restore: c"恢复###monster_freeze_restore",
    latched: ["已锁定怪物：0", "已锁定怪物：1", "已锁定怪物：2"],
    no_manager: "怪物管理器：不存在（不在任务中）。",
    no_scan: "怪物管理器：存在；还没有冻结或恢复过。",
    scan: ["上次扫描：占用 ", " 个槽位，", " 只大型怪物可冻结。"],
    keys: "L + R + 上：冻结；L + R + 下：恢复。改动会自动保存。",
    caution: "换区域或结束任务前请先恢复。仅限离线单人。",
};

/// 下标 = 语言。
pub static TEXTS: [&Text; 2] = [&EN_TEXT, &ZH_TEXT];
