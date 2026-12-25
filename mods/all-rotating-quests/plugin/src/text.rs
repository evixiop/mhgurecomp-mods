//! ImGui 菜单中英双语文本表（供 `scripts/build_menu_font.py` 自动扫描裁字）。

use core::ffi::CStr;

pub const EN: usize = 0;
pub const ZH: usize = 1;

pub struct Texts {
    pub enabled: &'static CStr,
    pub chinese: &'static CStr,
    pub save_now: &'static CStr,
    pub status_ok: &'static str,
    pub status_fail: &'static str,
    pub font_missing: &'static str,
    pub diag_waiting: &'static str,
    pub diag_prefix: &'static str,
    pub diag_mid: &'static str,
    pub saved_ok: &'static str,
    pub saved_fail: &'static str,
    pub note_scope: &'static str,
    pub note_safe: &'static str,
}

pub const TEXTS: [Texts; 2] = [
    Texts {
        enabled: c"Enabled###arq_en",
        chinese: c"Chinese###arq_zh",
        save_now: c"Save now###arq_save",
        status_ok: "Hooks: active (3/3)",
        status_fail: "Hooks not installed (version mismatch or load error)",
        font_missing: "CJK font missing, showing English",
        diag_waiting: "Status: open the quest counter to inspect current rotation",
        diag_prefix: "Vanilla rolled: ",
        diag_mid: ", shown by plugin: +",
        saved_ok: "Saved to savedata:/all_rotating_quests.ini",
        saved_fail: "Save failed (savedata unavailable)",
        note_scope: "Keeps all 41 unlocked rotating Elder Dragon quests always visible.",
        note_safe: "Save untouched; story variants preserved. Re-enter a star rank after toggling.",
    },
    Texts {
        enabled: c"启用插件###arq_en",
        chinese: c"中文###arq_zh",
        save_now: c"立即保存###arq_save",
        status_ok: "挂钩状态：正常 (3/3)",
        status_fail: "挂钩未安装（游戏版本不符或加载失败）",
        font_missing: "未找到中文字体，已回退英文菜单",
        diag_waiting: "当前状态：打开任务柜台后自动统计本轮出没情况",
        diag_prefix: "原版当前刷出：",
        diag_mid: "，本插件补显：+",
        saved_ok: "已保存到 savedata:/all_rotating_quests.ini",
        saved_fail: "保存失败（存档分区不可用）",
        note_scope: "仅常驻已解锁的 41 个随机/轮换古龙任务（麒麟/钢龙/霞龙/炎王龙/天彗龙）。",
        note_safe: "不修改存档，保留剧情互斥与一次性任务；开关切换后重进星级页生效。",
    },
];
