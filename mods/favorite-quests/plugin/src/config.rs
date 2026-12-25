//! 本地配置文件 `savedata:/favorite_quests.ini` 的无 panic 读写。
//!
//! 遵循 `AGENTS.md §3.3`：
//! - 读文件直接走 `MtFile` 字节读取 + 自写解析器（不用 `forge::config::ini::Reader`，避免首节前键或 BOM panic）；
//! - 坏文件/非 UTF-8 保持原样不覆盖，仅回退默认值；
//! - 挂载 `savedata:` 后离开作用域成对 `unmount()`（触发 `CommitSaveData`）。
//!
//! 文件格式示例：
//! ```ini
//! [general]
//! enabled = 1
//! default_open = 0
//! sort_mode = 0
//! allow_village = 1
//! hide_locked = 1
//! language = 1
//!
//! [favorites]
//! quests = 10701,41816,1011401
//!
//! [counts]
//! 10701 = 12
//! 41816 = 5
//! ```

use alloc::collections::BTreeMap;
use alloc::ffi::CString;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use core::sync::atomic::Ordering::Relaxed;

use forge::config::ini::{Ini, Writer};
use forge::fs::savedata;
use forge::log::prelude::*;
use forge::mt::fs::{MtFile, OpenMode};
use forge::mt::object::Object;

use crate::store::{
    self, ALLOW_VILLAGE, DEFAULT_OPEN_FAV, ENABLED, HIDE_LOCKED, LANG_EN, LANG_ZH, LANGUAGE,
    QuestStore, SORT_BY_COUNT, SORT_MANUAL, SORT_MODE,
};

const FILE_NAME: &str = "favorite_quests.ini";
const MAX_FILE: usize = 16 * 1024;

struct Mount(());

impl Mount {
    fn new() -> Option<Self> {
        savedata::mount().then(|| Self(()))
    }

    fn path(&self) -> String {
        format!("{}:/{}", savedata::mount_point(), FILE_NAME)
    }
}

impl Drop for Mount {
    fn drop(&mut self) {
        savedata::unmount();
    }
}

/// 启动时加载配置与常接列表；缺失或空文件时写入默认模板。
pub fn load() {
    let Some(mount) = Mount::new() else {
        warn!("[favorite_quests] savedata unavailable, using defaults");
        return;
    };
    let path = mount.path();
    match read_file(&path) {
        ReadState::Text(text) => {
            store::with_store_mut(|s| apply_ini(&text, s));
            info!("[favorite_quests] loaded {}", path);
        }
        ReadState::Missing => {
            info!("[favorite_quests] {} missing, writing defaults", path);
            let _ = write_file(&path);
        }
        ReadState::Unusable(why) => {
            warn!("[favorite_quests] {} ignored ({}); file left untouched", path, why);
        }
    }
}

/// 保存全部设置、常接列表与接取计数到 `savedata:/favorite_quests.ini` 并提交。
pub fn save() -> bool {
    let Some(mount) = Mount::new() else {
        warn!("[favorite_quests] save skipped: savedata unavailable");
        return false;
    };
    write_file(&mount.path())
}

fn write_file(path: &str) -> bool {
    let mut ini = Ini::new(BTreeMap::new());
    ini.set("general", "enabled", String::from(if ENABLED.load(Relaxed) { "1" } else { "0" }));
    ini.set(
        "general",
        "default_open",
        String::from(if DEFAULT_OPEN_FAV.load(Relaxed) { "1" } else { "0" }),
    );
    ini.set("general", "sort_mode", format!("{}", SORT_MODE.load(Relaxed)));
    ini.set(
        "general",
        "allow_village",
        String::from(if ALLOW_VILLAGE.load(Relaxed) { "1" } else { "0" }),
    );
    ini.set(
        "general",
        "hide_locked",
        String::from(if HIDE_LOCKED.load(Relaxed) { "1" } else { "0" }),
    );
    ini.set("general", "language", format!("{}", LANGUAGE.load(Relaxed)));

    store::with_store(|s| {
        let mut joined = String::new();
        let mut i = 0;
        while i < s.fav_len {
            if i > 0 {
                joined.push(',');
            }
            let _ = core::fmt::Write::write_fmt(&mut joined, format_args!("{}", s.favs[i].quest_id));
            i += 1;
        }
        ini.set("favorites", "quests", joined);

        let mut j = 0;
        while j < s.hist_len {
            let h = s.hist[j];
            if h.quest_id != 0 && h.count > 0 {
                let key = format!("{}", h.quest_id);
                ini.set("counts", &key, format!("{}", h.count));
            }
            j += 1;
        }
    });

    match Writer::write(path, &ini) {
        Ok(()) => {
            info!("[favorite_quests] saved {}", path);
            true
        }
        Err(err) => {
            warn!("[favorite_quests] {} write failed: {}", path, err);
            false
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Section {
    General,
    Favorites,
    Counts,
    Other,
}

fn strip_comment(s: &str) -> &str {
    s.split([';', '#']).next().unwrap_or("").trim()
}

pub fn apply_ini(text: &str, store: &mut QuestStore) {
    let mut sec = Section::General;
    store.clear_favorites();
    store.clear_history();

    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with([';', '#']) {
            continue;
        }
        if let Some(rest) = line.strip_prefix('[') {
            let name = rest.split(']').next().unwrap_or("").trim();
            sec = if name.eq_ignore_ascii_case("general") {
                Section::General
            } else if name.eq_ignore_ascii_case("favorites") {
                Section::Favorites
            } else if name.eq_ignore_ascii_case("counts") {
                Section::Counts
            } else {
                Section::Other
            };
            continue;
        }

        match sec {
            Section::General => {
                let Some((k, v)) = line.split_once('=') else { continue };
                let Ok(num) = strip_comment(v).parse::<i32>() else { continue };
                match k.trim() {
                    "enabled" => ENABLED.store(num != 0, Relaxed),
                    "default_open" => DEFAULT_OPEN_FAV.store(num != 0, Relaxed),
                    "sort_mode" => {
                        let m = if num == SORT_BY_COUNT as i32 { SORT_BY_COUNT } else { SORT_MANUAL };
                        SORT_MODE.store(m, Relaxed);
                    }
                    "allow_village" => ALLOW_VILLAGE.store(num != 0, Relaxed),
                    "hide_locked" => HIDE_LOCKED.store(num != 0, Relaxed),
                    "language" => {
                        let l = if num == LANG_EN as i32 { LANG_EN } else { LANG_ZH };
                        LANGUAGE.store(l, Relaxed);
                    }
                    _ => {}
                }
            }
            Section::Favorites => {
                let val = if let Some((_, v)) = line.split_once('=') { strip_comment(v) } else { strip_comment(line) };
                for token in val.split([',', ' ', '\t']) {
                    let t = token.trim();
                    if t.is_empty() {
                        continue;
                    }
                    if let Ok(qid) = t.parse::<u32>() {
                        let _ = store.add_favorite(qid, &[]);
                    }
                }
            }
            Section::Counts => {
                let Some((k, v)) = line.split_once('=') else { continue };
                let (Ok(qid), Ok(cnt)) = (k.trim().parse::<u32>(), strip_comment(v).parse::<u32>()) else {
                    continue;
                };
                store.set_count(qid, cnt, &[]);
            }
            Section::Other => {}
        }
    }
}

enum ReadState {
    Text(String),
    Missing,
    Unusable(&'static str),
}

fn read_file(path: &str) -> ReadState {
    let Ok(cpath) = CString::new(path) else {
        return ReadState::Unusable("bad path");
    };
    let Ok(file) = MtFile::open(&cpath, OpenMode::Read) else {
        return ReadState::Missing;
    };
    let size = file.size();
    let mut buf = vec![0u8; size.min(MAX_FILE)];
    let read = if buf.is_empty() { 0 } else { file.read(&mut buf) };
    file.close();
    file.destroy();
    if size > MAX_FILE {
        return ReadState::Unusable("file larger than 16 KB");
    }
    buf.truncate(read.min(buf.len()));
    let bytes = buf.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&buf[..]);
    if bytes.iter().all(u8::is_ascii_whitespace) {
        return ReadState::Missing;
    }
    match core::str::from_utf8(bytes) {
        Ok(text) => ReadState::Text(String::from(text)),
        Err(_) => ReadState::Unusable("not UTF-8"),
    }
}
