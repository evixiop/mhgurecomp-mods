//! savedata 里的单节整数 INI(`savedata:/<file>` 的 `[general]`), 供多个插件共用。
//!
//! 插件在 `src/lib.rs` 里这样引用(不复制):
//!
//! ```ignore
//! #[path = "../../../../common/forge/config.rs"]
//! mod config;
//! ```
//!
//! 需要 `mhgu-forge` 的默认特性 `mt`(MtFile)和 `config`(Writer), crate 根要有 `extern crate alloc;`。
//!
//! 读文件不用 forge 的 `Reader::read`: 它遇到首个 `[section]` 之前的键(包括带 BOM 的首行)会
//! panic, 插件是 `panic = "abort"`。这里用 `MtFile` 读字节、自己解析; 只认 `[general]`(或首节之前)
//! 里能解析成整数的已知键, 其余忽略。文件不存在或为空时写入默认值, 坏文件不覆盖。

use alloc::collections::BTreeMap;
use alloc::ffi::CString;
use alloc::format;
use alloc::string::String;
use alloc::vec;

use forge::config::ini::{Ini, Writer};
use forge::fs::savedata;
use forge::log::prelude::*;
use forge::mt::fs::{MtFile, OpenMode};
use forge::mt::object::Object;

const SECTION: &str = "general";
const MAX_FILE: usize = 4 * 1024;

/// `(键, 值)`。`load` 的参数是默认值, 返回值是文件覆盖后的结果, 顺序不变。
pub type Entry = (&'static str, i32);

/// 读 `savedata:/<file>`; 没有文件时写入 `defaults`。savedata 不可用时原样返回默认值。
pub fn load<const N: usize>(file: &str, defaults: [Entry; N]) -> [Entry; N] {
    let mut entries = defaults;
    let Some(mount) = Mount::new() else {
        warn!("[{}] savedata unavailable, using defaults", file);
        return entries;
    };
    match read(&mount.path(file)) {
        State::Text(text) => apply(&text, &mut entries),
        State::Missing => {
            info!("[{}] not found, writing defaults", file);
            write(&mount.path(file), &entries);
        }
        State::Unusable(reason) => warn!("[{}] ignored ({}), using defaults; file left untouched", file, reason),
    }
    entries
}

/// 把当前值写回 `savedata:/<file>` 并提交。
pub fn save(file: &str, entries: &[Entry]) -> bool {
    match Mount::new() {
        Some(mount) => write(&mount.path(file), entries),
        None => {
            warn!("[{}] not saved: savedata unavailable", file);
            false
        }
    }
}

/// 一次 savedata 挂载; 离开作用域时卸载 = 提交(`CommitSaveData`)。
///
/// 只 `mount` 不 `unmount` 时, 写进去的内容停在未提交状态: 游戏自己下次存档才会一起落盘,
/// 不存档就退出则全部丢弃(MHGURecomp 启动日志 `...ini.mhgu-tmp: removed an uncommitted save file`)。
/// 以前每次读写都 `mount` 一次、从不卸载, 菜单改的设置因此"自动保存了却没生效"。
/// 与 custom-damage-text 的 `files::SaveData` 相同: 挂载和卸载成对; 挂载失败时不卸载
/// (forge `savedata::unmount` 的前置条件)。
struct Mount(());

impl Mount {
    fn new() -> Option<Self> {
        // 不能用 `then_some(Self(()))`: 参数先构造, 挂载失败时这个值被丢弃 → Drop 里照样 unmount。
        savedata::mount().then(|| Self(()))
    }

    fn path(&self, file: &str) -> String {
        format!("{}:/{}", savedata::mount_point(), file)
    }
}

impl Drop for Mount {
    fn drop(&mut self) {
        savedata::unmount();
    }
}

fn write(path: &str, entries: &[Entry]) -> bool {
    let mut ini = Ini::new(BTreeMap::new());
    for &(key, value) in entries {
        ini.set(SECTION, key, format!("{}", value));
    }
    match Writer::write(path, &ini) {
        Ok(()) => {
            info!("[config] saved {}", path);
            true
        }
        Err(err) => {
            warn!("[config] {} write failed: {}", path, err);
            false
        }
    }
}

/// 宽松解析: `;`/`#` 开头或行尾是注释; 首个 `[section]` 之前的键归入 `[general]`。
fn apply(text: &str, entries: &mut [Entry]) {
    let mut general = true;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with([';', '#']) {
            continue;
        }
        if let Some(rest) = line.strip_prefix('[') {
            general = rest.split(']').next().map(str::trim) == Some(SECTION);
            continue;
        }
        let Some((key, value)) = line.split_once('=').filter(|_| general) else {
            continue;
        };
        let value = value.split([';', '#']).next().unwrap_or("").trim();
        if let (Some(entry), Ok(number)) =
            (entries.iter_mut().find(|entry| entry.0 == key.trim()), value.parse::<i32>())
        {
            entry.1 = number;
        }
    }
}

enum State {
    Text(String),
    Missing,
    Unusable(&'static str),
}

fn read(path: &str) -> State {
    let Ok(cpath) = CString::new(path) else { return State::Unusable("bad path") };
    let Ok(file) = MtFile::open(&cpath, OpenMode::Read) else { return State::Missing };
    let size = file.size();
    let mut buf = vec![0u8; size.min(MAX_FILE)];
    let read = if buf.is_empty() { 0 } else { file.read(&mut buf) };
    file.close();
    file.destroy();
    if size > MAX_FILE {
        return State::Unusable("file larger than 4 KB");
    }
    buf.truncate(read.min(buf.len()));
    let bytes = buf.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&buf[..]);
    if bytes.iter().all(u8::is_ascii_whitespace) {
        return State::Missing;
    }
    match core::str::from_utf8(bytes) {
        Ok(text) => State::Text(String::from(text)),
        Err(_) => State::Unusable("not UTF-8; save the file as UTF-8"),
    }
}
