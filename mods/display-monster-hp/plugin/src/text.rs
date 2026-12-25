//! 文字: Forge 菜单的英文 / 中文两张表, 以及不分配内存的短文本 [`Line`](菜单与悬浮窗共用)。
//!
//! 菜单表: 中文表只能在压入中文字体之后画(见 `common/forge/menu_font.rs`); 英文表必须是 ASCII, 用 Forge
//! 自带的拉丁字体画。两张表里带 `###` 的标签, `###` 之后的 ImGui ID 相同: 切换语言不影响控件状态。
//! 改了这里的中文要重新运行 `scripts/build_menu_font.py`(测试会检查字体是否覆盖)。
//!
//! 悬浮窗(`overlay.rs`)不用这两张表: 它画在背景绘制列表上, 用 Forge 当前的拉丁字体, 文本保持 ASCII
//! (`Monster 1  12345 / 20000  61.7%`)。

use core::ffi::CStr;
use core::fmt::{self, Write};

use crate::Monster;

/// 语言下标(也是 INI `language` 的值)。
pub const EN: usize = 0;
pub const ZH: usize = 1;

pub struct Text {
    pub not_installed: &'static str,
    pub enabled: &'static CStr,
    pub chinese: &'static CStr,
    pub bar: &'static CStr,
    pub percent: &'static CStr,
    pub background: &'static CStr,
    pub position_x: &'static CStr,
    pub position_y: &'static CStr,
    pub scale: &'static CStr,
    pub not_present: &'static str,
    pub no_monster: &'static str,
    /// 菜单怪物列表每行的前缀与编号后的分隔符: `<monster>N<separator>12345 / 20000 (61.7%)`。
    pub monster: &'static str,
    pub separator: &'static str,
    /// 设置改动后自动写盘的提示。
    pub autosave: &'static str,
    pub slider_hint: &'static str,
}

static EN_TEXT: Text = Text {
    not_installed: "Not installed: unsupported main build (see Forge log).",
    enabled: c"Enabled###display_monster_hp_enabled",
    chinese: c"Chinese menu###display_monster_hp_language",
    bar: c"HP bar###display_monster_hp_bar",
    percent: c"Percent###display_monster_hp_percent",
    background: c"Background###display_monster_hp_background",
    position_x: c"Position X (%)###display_monster_hp_x",
    position_y: c"Position Y (%)###display_monster_hp_y",
    scale: c"Scale (%)###display_monster_hp_scale",
    not_present: "Monster manager: not present (not in a quest).",
    no_monster: "No large monster in this area.",
    monster: "Monster ",
    separator: ": ",
    autosave: "Changes are saved automatically.",
    slider_hint: "Sliders: D-pad / arrow keys step by 1; hold the confirm button (or Enter, Ctrl+click) to type a number.",
};

static ZH_TEXT: Text = Text {
    not_installed: "未安装：main 版本不受支持（见 Forge 日志）。",
    enabled: c"启用###display_monster_hp_enabled",
    chinese: c"中文菜单###display_monster_hp_language",
    bar: c"血条###display_monster_hp_bar",
    percent: c"百分比###display_monster_hp_percent",
    background: c"背景###display_monster_hp_background",
    position_x: c"位置 X (%)###display_monster_hp_x",
    position_y: c"位置 Y (%)###display_monster_hp_y",
    scale: c"大小 (%)###display_monster_hp_scale",
    not_present: "不在任务中（没有怪物列表）。",
    no_monster: "当前区域没有大型怪物。",
    monster: "大型怪物 ",
    separator: "：",
    autosave: "改动会自动保存。",
    slider_hint: "滑动条：十字键 / 方向键每次 ±1；长按确认键（或 Enter、Ctrl+点击）可直接输入数字。",
};

/// 下标 = 语言。
pub static TEXTS: [&Text; 2] = [&EN_TEXT, &ZH_TEXT];

/// 一行文本的固定缓冲区; 写满后多余的字符丢弃。
pub struct Line {
    bytes: [u8; 64],
    len: usize,
}

impl Line {
    pub const fn new() -> Self {
        Self { bytes: [0; 64], len: 0 }
    }

    pub fn as_str(&self) -> &str {
        let bytes = self.bytes.get(..self.len).unwrap_or(&[]);
        match core::str::from_utf8(bytes) {
            Ok(text) => text,
            // 写满时可能截在多字节字符中间: 只取完整的部分。
            Err(err) => core::str::from_utf8(bytes.get(..err.valid_up_to()).unwrap_or(&[])).unwrap_or(""),
        }
    }

    pub fn clear(&mut self) {
        self.len = 0;
    }
}

impl Write for Line {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for &byte in s.as_bytes() {
            let Some(slot) = self.bytes.get_mut(self.len) else { return Err(fmt::Error) };
            *slot = byte;
            self.len += 1;
        }
        Ok(())
    }
}

/// 千分比(0..=1000), 用 64 位乘法避免溢出。
pub fn permille(monster: &Monster) -> u32 {
    if monster.max <= 0 {
        return 0;
    }
    let hp = monster.hp.clamp(0, monster.max) as u64;
    (hp * 1000 / monster.max as u64) as u32
}

/// `61.7%`
pub fn percent(line: &mut Line, monster: &Monster) {
    let value = permille(monster);
    let _ = write!(line, "{}.{}%", value / 10, value % 10);
}

/// `12345 / 20000`
pub fn numbers(line: &mut Line, monster: &Monster) {
    let _ = write!(line, "{} / {}", monster.hp, monster.max);
}

/// 菜单里的一行: `Monster 1: 12345 / 20000 (61.7%)` / `大型怪物 1：12345 / 20000 (61.7%)`。
/// 拼进去的只有文字表里的字面量和 ASCII 数字, 字体子集都覆盖。
pub fn monster_line(line: &mut Line, t: &Text, ordinal: usize, monster: &Monster, with_percent: bool) {
    let _ = write!(line, "{}{}{}", t.monster, ordinal, t.separator);
    numbers(line, monster);
    if with_percent {
        let _ = line.write_str(" (");
        percent(line, monster);
        let _ = line.write_str(")");
    }
}
