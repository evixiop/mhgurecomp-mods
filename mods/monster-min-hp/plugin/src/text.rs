//! 菜单文字(英文 / 中文两张表)。
//!
//! 中文表只能在压入中文字体之后画(见 `font`); 英文表必须是 ASCII, 用 Forge 自带的拉丁字体画。
//! 两张表里带 `###` 的标签, `###` 之后的 ImGui ID 相同: 切换语言不影响勾选状态。
//! 改了这里的中文要重新运行 `scripts/build_menu_font.py`(测试会检查字体是否覆盖)。

use core::ffi::CStr;

use crate::RECORDS;

/// 语言下标(也是 INI `language` 的值)。
pub const EN: usize = 0;
pub const ZH: usize = 1;

pub struct Text {
    pub not_installed: &'static str,
    pub enabled: &'static CStr,
    pub chinese: &'static CStr,
    /// 任务记录第 k + 1 只的勾选框。
    pub monsters: [&'static CStr; RECORDS],
    pub numbering: &'static str,
    pub timing: &'static str,
    /// 设置改动后自动写盘的提示。
    pub autosave: &'static str,
}

static EN_TEXT: Text = Text {
    not_installed: "Not installed: unsupported main build (see Forge log).",
    enabled: c"Enabled###mmh_enabled",
    chinese: c"Chinese menu###mmh_language",
    monsters: [
        c"Quest monster 1###mmh_monster1",
        c"Quest monster 2###mmh_monster2",
        c"Quest monster 3###mmh_monster3",
        c"Quest monster 4###mmh_monster4",
        c"Quest monster 5###mmh_monster5",
    ],
    numbering: "Numbered by quest record, not by map order.",
    timing: "Applies when a quest rolls HP: set before departure.",
    autosave: "Changes are saved automatically.",
};

static ZH_TEXT: Text = Text {
    not_installed: "未安装：main 版本不受支持（见 Forge 日志）。",
    enabled: c"启用###mmh_enabled",
    chinese: c"中文菜单###mmh_language",
    monsters: [
        c"任务怪物 1###mmh_monster1",
        c"任务怪物 2###mmh_monster2",
        c"任务怪物 3###mmh_monster3",
        c"任务怪物 4###mmh_monster4",
        c"任务怪物 5###mmh_monster5",
    ],
    numbering: "按任务记录编号，不是地图上的顺序。",
    timing: "任务抽取血量时生效：请在出发前设置。",
    autosave: "改动会自动保存。",
};

/// 下标 = 语言。
pub static TEXTS: [&Text; 2] = [&EN_TEXT, &ZH_TEXT];
