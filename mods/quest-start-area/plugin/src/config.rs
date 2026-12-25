//! 本地配置文件 `savedata:/quest_start_area.ini`。
//!
//! 首次运行自动生成模板; 菜单里改了设置, 静置后自动写回(见 `common/forge/autosave.rs`)。
//!
//! ```ini
//! [general]
//! enabled = 0
//! diagnostic = 0
//! area = 0
//! language = 1
//! toast = 1
//! toast_scale = 100
//! ```
//!
//! area = 任务出发区域 ID (0 ~ 12, 见 `areas::AREA_MAX`; 运行时再按地图限制)。
//! language = 菜单语言(0 = 英文, 1 = 中文, 默认中文)。旧配置文件没有这个键时按默认值,
//! 未知值警告后按默认值。
//! toast = 接任务时是否弹出屏幕浮层提示(0 = 关, 1 = 开, 默认 1)。旧配置文件没有这个键时默认开启。
//! toast_scale = 浮层字体缩放百分比(50 ~ 250, 默认 100)。旧配置文件没有这个键时按默认值。
//!
//! 读文件不用 forge 的 `Reader::read`: 它遇到首个 `[section]` 之前的键(包括带 BOM 的首行)会
//! panic, 插件是 `panic = "abort"`。做法与 `mods/cat-food-lock/plugin/src/config.rs` 相同:
//! `MtFile` 读字节、自己解析; 只有文件不存在或为空时才写模板, 坏文件不覆盖。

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

use crate::areas::AREA_MAX;
use crate::text;

const FILE_NAME: &str = "quest_start_area.ini";
const MAX_FILE: usize = 4 * 1024;

/// `language` 的默认值: 中文菜单(字体缺失时自动退回英文)。
pub const LANGUAGE_DEFAULT: usize = text::ZH;

/// `toast` 的默认值: 接任务时在屏幕顶部弹出浮层提示。
pub const TOAST_DEFAULT: bool = true;

/// `toast_scale` 范围与默认值（百分比，相对 720p 基准字号自动按屏幕高度缩放）。
pub const TOAST_SCALE_MIN: i32 = 50;
pub const TOAST_SCALE_MAX: i32 = 250;
pub const TOAST_SCALE_DEFAULT: u32 = 100;

/// 从文件读到的设置。
pub struct Settings {
    pub enabled: bool,
    pub diagnostic: bool,
    pub area: u32,
    /// 菜单语言(`text::EN` / `text::ZH`)。
    pub language: usize,
    /// 接任务时是否显示屏幕浮层 Toast。
    pub toast: bool,
    /// 屏幕浮层字体缩放百分比（50 ~ 250，默认 100）。
    pub toast_scale: u32,
}

/// 解析整数值: 允许行尾注释(`;` 或 `#`)。
fn parse_int(text: &str) -> Option<i32> {
    let end = text.find([';', '#']).unwrap_or(text.len());
    text[..end].trim().parse::<i32>().ok()
}

fn config_path() -> Option<String> {
    if !savedata::mount() {
        return None;
    }
    Some(format!("{}:/{}", savedata::mount_point(), FILE_NAME))
}

/// 读配置; 文件不存在时写入模板并返回模板内容。
pub fn load() -> Option<Settings> {
    let path = config_path()?;
    let ini = match read_file(&path) {
        FileState::Text(text) => parse_ini(&text),
        FileState::Missing => {
            info!("[quest_area] no {} yet, writing defaults", FILE_NAME);
            let template = default_ini();
            if let Err(err) = Writer::write(&path, &template) {
                info!("[quest_area] config write failed: {}", err);
            }
            template
        }
        FileState::Unusable(reason) => {
            warn!("[quest_area] {} ignored ({}), using defaults; file left untouched", path, reason);
            default_ini()
        }
    };

    let map = ini.get_map();
    let general = map.get("general");
    let get = |key: &str| -> Option<&String> {
        general.and_then(|section| section.get(key)).and_then(|value| value.as_ref())
    };
    let number = |key: &str, fallback: i32| -> i32 {
        get(key).and_then(|value| parse_int(value)).unwrap_or(fallback)
    };

    let area = number("area", 0);
    if !(0..=AREA_MAX as i32).contains(&area) {
        warn!("[quest_area] config area {} out of range 0..={}, clamped", area, AREA_MAX);
    }
    let language = match number("language", LANGUAGE_DEFAULT as i32) {
        0 => text::EN,
        1 => text::ZH,
        other => {
            warn!("[quest_area] language = {} unknown (0 = English, 1 = Chinese); using default", other);
            LANGUAGE_DEFAULT
        }
    };
    let toast_scale = number("toast_scale", TOAST_SCALE_DEFAULT as i32);
    if !(TOAST_SCALE_MIN..=TOAST_SCALE_MAX).contains(&toast_scale) {
        warn!(
            "[quest_area] config toast_scale {} out of range {}..={}, clamped",
            toast_scale, TOAST_SCALE_MIN, TOAST_SCALE_MAX
        );
    }
    let settings = Settings {
        enabled: number("enabled", 0) != 0,
        diagnostic: number("diagnostic", 0) != 0,
        area: area.clamp(0, AREA_MAX as i32) as u32,
        language,
        toast: number("toast", i32::from(TOAST_DEFAULT)) != 0,
        toast_scale: toast_scale.clamp(TOAST_SCALE_MIN, TOAST_SCALE_MAX) as u32,
    };

    info!(
        "[quest_area] config loaded: area {}, enabled {}, language {}, toast {}, toast_scale {}%",
        settings.area, settings.enabled, settings.language, settings.toast, settings.toast_scale
    );
    Some(settings)
}

/// 把当前状态写回配置文件。
pub fn save(settings: &Settings) -> bool {
    let Some(path) = config_path() else { return false };

    let mut ini = Ini::new(BTreeMap::new());
    ini.set("general", "enabled", bool_text(settings.enabled));
    ini.set("general", "diagnostic", bool_text(settings.diagnostic));
    ini.set("general", "area", format!("{}", settings.area));
    ini.set("general", "language", format!("{}", settings.language));
    ini.set("general", "toast", bool_text(settings.toast));
    ini.set("general", "toast_scale", format!("{}", settings.toast_scale));

    match Writer::write(&path, &ini) {
        Ok(()) => {
            info!("[quest_area] config saved to {}", path);
            true
        }
        Err(err) => {
            info!("[quest_area] config save failed: {}", err);
            false
        }
    }
}

enum FileState {
    Text(String),
    Missing,
    Unusable(&'static str),
}

fn read_file(path: &str) -> FileState {
    let Ok(cpath) = CString::new(path) else { return FileState::Unusable("bad path") };
    let Ok(file) = MtFile::open(&cpath, OpenMode::Read) else { return FileState::Missing };
    let size = file.size();
    let mut buf = vec![0u8; size.min(MAX_FILE)];
    let read = if buf.is_empty() { 0 } else { file.read(&mut buf) };
    file.close();
    file.destroy();
    if size > MAX_FILE {
        return FileState::Unusable("file larger than 4 KB");
    }
    buf.truncate(read.min(buf.len()));
    let bytes = buf.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&buf[..]);
    if bytes.iter().all(u8::is_ascii_whitespace) {
        return FileState::Missing;
    }
    match core::str::from_utf8(bytes) {
        Ok(text) => FileState::Text(String::from(text)),
        Err(_) => FileState::Unusable("not UTF-8; save the file as UTF-8"),
    }
}

/// 宽松 INI: 首个 `[section]` 之前的键归入 `[general]`; `;`/`#` 开头是注释。
fn parse_ini(text: &str) -> Ini {
    let mut map: BTreeMap<String, BTreeMap<String, Option<String>>> = BTreeMap::new();
    let mut section = String::from("general");
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with([';', '#']) {
            continue;
        }
        if let Some(name) = line.strip_prefix('[').and_then(|rest| rest.split_once(']')) {
            section = String::from(name.0.trim());
            map.entry(section.clone()).or_default();
            continue;
        }
        let (key, value) = match line.split_once('=') {
            Some((key, value)) => (key.trim(), Some(String::from(value.trim()))),
            None => (line, None),
        };
        map.entry(section.clone()).or_default().insert(String::from(key), value);
    }
    Ini::new(map)
}

fn bool_text(value: bool) -> String {
    String::from(if value { "1" } else { "0" })
}

/// 首次运行的模板。
fn default_ini() -> Ini {
    let mut ini = Ini::new(BTreeMap::new());
    ini.set("general", "enabled", String::from("0"));
    ini.set("general", "diagnostic", String::from("0"));
    ini.set("general", "area", String::from("0"));
    ini.set("general", "language", format!("{}", LANGUAGE_DEFAULT));
    ini.set("general", "toast", bool_text(TOAST_DEFAULT));
    ini.set("general", "toast_scale", format!("{}", TOAST_SCALE_DEFAULT));
    ini
}
