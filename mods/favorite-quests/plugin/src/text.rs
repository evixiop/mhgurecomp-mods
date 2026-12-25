//! 中 / 英双语 ImGui 菜单文案（全部汉字由 `scripts/build_menu_font.py` 自动裁入子集字体）。

use core::ffi::CStr;

pub const EN: usize = 0;
pub const ZH: usize = 1;

pub struct Text {
    pub enabled: &'static CStr,
    pub chinese: &'static CStr,
    pub default_open: &'static CStr,
    pub sort_by_count: &'static CStr,
    pub allow_village: &'static CStr,
    pub hide_locked: &'static CStr,
    pub save_now: &'static CStr,
    pub hint_controls: &'static str,
    pub hint_reorder: &'static str,
    pub fav_header: &'static str,
    pub fav_empty: &'static str,
    pub btn_top: &'static str,
    pub btn_up: &'static str,
    pub btn_down: &'static str,
    pub btn_del: &'static str,
    pub btn_clear_favs: &'static CStr,
    pub hist_header: &'static str,
    pub hist_empty: &'static str,
    pub btn_add_fav: &'static str,
    pub tag_added: &'static str,
    pub btn_clear_hist: &'static CStr,
    pub autosave: &'static str,
    pub hook_warn: &'static str,
    pub font_missing: &'static str,
}

const TEXT_EN: Text = Text {
    enabled: c"Enabled##fq_en",
    chinese: c"Chinese##fq_lang",
    default_open: c"Open Favorites by default##fq_def",
    sort_by_count: c"Sort by accept count##fq_sort",
    allow_village: c"Allow Village quests in Favorites##fq_vil",
    hide_locked: c"Hide locked quests##fq_lock",
    save_now: c"Save now##fq_save",
    hint_controls: "Hub/Pub counter: L = Favorites | Quest list: Y = Favorite / Unfavorite",
    hint_reorder: "In Favorites (manual sort): ZL/ZR = Move Up/Down, B or - = Back to Hub",
    fav_header: "Registered Favorites",
    fav_empty: "(none yet - press Y on any quest in the counter)",
    btn_top: "Top",
    btn_up: "Up",
    btn_down: "Dn",
    btn_del: "X",
    btn_clear_favs: c"Clear Favorites##fq_clrfav",
    hist_header: "Most Accepted Quests (auto-tracked)",
    hist_empty: "(no quests accepted yet)",
    btn_add_fav: "+Fav",
    tag_added: "[Fav]",
    btn_clear_hist: c"Clear History##fq_clrhist",
    autosave: "Changes auto-save to savedata:/favorite_quests.ini",
    hook_warn: "Warning: some quest counter hooks failed to install (wrong game version?)",
    font_missing: "Chinese font missing, showing English",
};

const TEXT_ZH: Text = Text {
    enabled: c"启用插件##fq_en",
    chinese: c"中文##fq_lang",
    default_open: c"打开柜台默认直接进入常接任务页##fq_def",
    sort_by_count: c"按接取次数降序排列常接任务##fq_sort",
    allow_village: c"常接任务页允许显示村任务##fq_vil",
    hide_locked: c"自动隐藏当前存档未解锁任务##fq_lock",
    save_now: c"立即保存##fq_save",
    hint_controls: "集会所/酒场柜台：按 L 进前一页「常接任务」；任意任务列表按 Y 登记/取消",
    hint_reorder: "常接页内：B 或 - 返回集会所；手动排序时 ZL/ZR 可上下调序",
    fav_header: "已登记的常接任务",
    fav_empty: "（暂无，请在任务柜台列表选中任务按 Y 登记）",
    btn_top: "顶",
    btn_up: "上",
    btn_down: "下",
    btn_del: "删",
    btn_clear_favs: c"清空常接列表##fq_clrfav",
    hist_header: "高频接取记录（后台静默统计）",
    hist_empty: "（尚未记录到接取的任务）",
    btn_add_fav: "登记",
    tag_added: "已登记",
    btn_clear_hist: c"清空统计记录##fq_clrhist",
    autosave: "改动静置约1.5秒后自动保存到 savedata:/favorite_quests.ini",
    hook_warn: "警告：部分任务柜台挂钩安装失败（请确认游戏为 MHGU 1.4.0）",
    font_missing: "缺少中文字体，当前以英文显示",
};

pub fn table(lang: usize) -> &'static Text {
    if lang == ZH { &TEXT_ZH } else { &TEXT_EN }
}
