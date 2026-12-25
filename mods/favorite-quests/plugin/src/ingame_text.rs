//! 游戏内原生 GUI 字符串（由游戏内置 `font_festa` 渲染，非 ImGui 子集字体）。
//!
//! 全部简/繁中字符均已核实覆盖 `extracted/mhgu_1.4.0/resources/assets/{chS,chT}`。
//! 所有字符串为静态常驻地址，供 `FN_UI_SETTEXT` 与 `FN_GUIDE_ADD` 安全持有指针。

use core::ffi::CStr;

use crate::game::{LANG_CHS, LANG_CHT};

pub const INGAME_HEADER_CHS: &CStr = c"常接任务";
pub const INGAME_HEADER_EMPTY_CHS: &CStr = c"常接任务 (暂无)";
pub const INGAME_HEADER_LOADING_CHS: &CStr = c"常接任务 (读取中...)";
pub const INGAME_HEADER_CHT: &CStr = c"常接任務";
pub const INGAME_HEADER_EMPTY_CHT: &CStr = c"常接任務 (暫無)";
pub const INGAME_HEADER_LOADING_CHT: &CStr = c"常接任務 (讀取中...)";
pub const INGAME_HEADER_EN: &CStr = c"Favorite Quests";
pub const INGAME_HEADER_EMPTY_EN: &CStr = c"Favorite Quests (Empty)";
pub const INGAME_HEADER_LOADING_EN: &CStr = c"Favorite Quests (Loading...)";

pub const GUIDE_OPEN_FAV_CHS: &CStr = c"常接任务";
pub const GUIDE_OPEN_FAV_CHT: &CStr = c"常接任務";
pub const GUIDE_OPEN_FAV_EN: &CStr = c"Favorite Quests";

pub const GUIDE_ADD_FAV_CHS: &CStr = c"登记常接";
pub const GUIDE_ADD_FAV_CHT: &CStr = c"登記常接";
pub const GUIDE_ADD_FAV_EN: &CStr = c"Favorite";

pub const GUIDE_DEL_FAV_CHS: &CStr = c"取消登记";
pub const GUIDE_DEL_FAV_CHT: &CStr = c"取消登記";
pub const GUIDE_DEL_FAV_EN: &CStr = c"Unfavorite";

pub const GUIDE_BACK_HUB_CHS: &CStr = c"集会所任务";
pub const GUIDE_BACK_HUB_CHT: &CStr = c"集會所任務";
pub const GUIDE_BACK_HUB_EN: &CStr = c"Hub Quests";

pub fn ingame_header(game_lang: u8, empty: bool, loading: bool) -> *const u8 {
    let s = if loading && empty {
        match game_lang {
            LANG_CHS => INGAME_HEADER_LOADING_CHS,
            LANG_CHT => INGAME_HEADER_LOADING_CHT,
            _ => INGAME_HEADER_LOADING_EN,
        }
    } else {
        match (game_lang, empty) {
            (LANG_CHS, false) => INGAME_HEADER_CHS,
            (LANG_CHS, true) => INGAME_HEADER_EMPTY_CHS,
            (LANG_CHT, false) => INGAME_HEADER_CHT,
            (LANG_CHT, true) => INGAME_HEADER_EMPTY_CHT,
            (_, false) => INGAME_HEADER_EN,
            (_, true) => INGAME_HEADER_EMPTY_EN,
        }
    };
    s.as_ptr().cast()
}

pub fn guide_open_fav(game_lang: u8) -> *const u8 {
    match game_lang {
        LANG_CHS => GUIDE_OPEN_FAV_CHS,
        LANG_CHT => GUIDE_OPEN_FAV_CHT,
        _ => GUIDE_OPEN_FAV_EN,
    }
    .as_ptr()
    .cast()
}

pub fn guide_toggle_fav(game_lang: u8, is_fav: bool) -> *const u8 {
    match (game_lang, is_fav) {
        (LANG_CHS, false) => GUIDE_ADD_FAV_CHS,
        (LANG_CHS, true) => GUIDE_DEL_FAV_CHS,
        (LANG_CHT, false) => GUIDE_ADD_FAV_CHT,
        (LANG_CHT, true) => GUIDE_DEL_FAV_CHT,
        (_, false) => GUIDE_ADD_FAV_EN,
        (_, true) => GUIDE_DEL_FAV_EN,
    }
    .as_ptr()
    .cast()
}

pub fn guide_back_hub(game_lang: u8) -> *const u8 {
    match game_lang {
        LANG_CHS => GUIDE_BACK_HUB_CHS,
        LANG_CHT => GUIDE_BACK_HUB_CHT,
        _ => GUIDE_BACK_HUB_EN,
    }
    .as_ptr()
    .cast()
}

/// 全部可能写入 `cUIOUnderKeyAssign` 扩展槽的本插件标签指针集合（清理时只动自己的槽，绝不动 villagehub 的槽）。
pub fn is_our_guide_label(ptr: u32) -> bool {
    let all: [*const u8; 12] = [
        GUIDE_OPEN_FAV_CHS.as_ptr().cast(),
        GUIDE_OPEN_FAV_CHT.as_ptr().cast(),
        GUIDE_OPEN_FAV_EN.as_ptr().cast(),
        GUIDE_ADD_FAV_CHS.as_ptr().cast(),
        GUIDE_ADD_FAV_CHT.as_ptr().cast(),
        GUIDE_ADD_FAV_EN.as_ptr().cast(),
        GUIDE_DEL_FAV_CHS.as_ptr().cast(),
        GUIDE_DEL_FAV_CHT.as_ptr().cast(),
        GUIDE_DEL_FAV_EN.as_ptr().cast(),
        GUIDE_BACK_HUB_CHS.as_ptr().cast(),
        GUIDE_BACK_HUB_CHT.as_ptr().cast(),
        GUIDE_BACK_HUB_EN.as_ptr().cast(),
    ];
    for p in all {
        if p as u32 == ptr {
            return true;
        }
    }
    false
}
