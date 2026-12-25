//! ImGui 菜单中 / 英双语文案表。
//!
//! 修改中文文案后请重新运行：
//! `D:\Software\miniconda\envs\mh\python.exe -B mods/equipment-sets-30/scripts/build_menu_font.py`

use core::ffi::CStr;

pub const EN: usize = 0;
pub const ZH: usize = 1;

pub struct Text {
    pub hook_warn: &'static str,
    pub enabled: &'static CStr,
    pub chinese: &'static CStr,
    pub font_missing: &'static str,
    pub pages_slider: &'static CStr,
    pub pages_hint: &'static str,
    pub slot_label: &'static str,
    pub slot_none: &'static str,
    pub sets_used_label: &'static str,
    pub status_label: &'static str,
    pub status_idle: &'static str,
    pub status_loaded: &'static str,
    pub status_saved: &'static str,
    pub status_saving: &'static str,
    pub status_loading: &'static str,
    pub status_fresh: &'static str,
    pub status_error: &'static str,
    pub dirty_hint: &'static str,
    pub sync_note: &'static str,
    pub btn_save_cfg: &'static CStr,
}

const TABLES: [Text; 2] = [
    Text {
        hook_warn: "Warning: some hooks failed (game version mismatch?)",
        enabled: c"Enabled##eq30_en",
        chinese: c"Chinese##eq30_zh",
        font_missing: "CJK font missing; displaying English.",
        pages_slider: c"Total Pages (5-30)##eq30_pages",
        pages_hint: "Takes effect next time you open Equipment Sets (8 sets/page).",
        slot_label: "Save Slot",
        slot_none: "Not loaded / New Game",
        sets_used_label: "Registered Sets (Vanilla + Extended)",
        status_label: "Extended Data",
        status_idle: "Idle",
        status_loaded: "Loaded",
        status_saved: "Saved",
        status_saving: "Saving...",
        status_loading: "Loading...",
        status_fresh: "Ready (no extended file yet)",
        status_error: "I/O Error (check log)",
        dirty_hint: "Unsaved extended changes - save your game to persist.",
        sync_note: "Pages 6-30 save & load automatically with your game save (no vanilla save edits).",
        btn_save_cfg: c"Save Config Now##eq30_cfg",
    },
    Text {
        hook_warn: "警告：部分挂钩未安装成功（请确认游戏为 MHGU 1.4.0）",
        enabled: c"启用插件##eq30_en",
        chinese: c"中文##eq30_zh",
        font_missing: "缺少中文字体文件，已回退为英文显示。",
        pages_slider: c"装备组合总页数 (5-30)##eq30_pages",
        pages_hint: "下次打开装备组合界面时生效（每页 8 套，默认 30 页 / 240 套）。",
        slot_label: "当前存档槽",
        slot_none: "未读档 / 新存档",
        sets_used_label: "已用组合数（原版 + 扩展）",
        status_label: "扩展数据状态",
        status_idle: "待机",
        status_loaded: "已随存档读取",
        status_saved: "已随存档保存",
        status_saving: "正在保存...",
        status_loading: "正在读取...",
        status_fresh: "就绪（首次存档时创建扩展文件）",
        status_error: "读写失败（请查看日志）",
        dirty_hint: "扩展页有未保存改动，请在游戏中正常存档以落盘。",
        sync_note: "页 6~30 随游戏存档自动读写，不修改原版存档格式，兼容装备箱整理与出售。",
        btn_save_cfg: c"立即保存插件配置##eq30_cfg",
    },
];

pub fn table(lang: usize) -> &'static Text {
    &TABLES[if lang == ZH { ZH } else { EN }]
}
