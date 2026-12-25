//! 本地配置文件 `savedata:/cat_food_lock.ini`（旧版 `food_skill_lock.ini` 首次启动时自动迁移）。
//!
//! 首次运行自动生成模板; 菜单里改了设置或增删改预设, 静置后自动写回(见 `common/forge/autosave.rs`)。
//! 文件是普通 INI, 也可以直接用文本编辑器改。
//!
//! ```ini
//! [general]
//! enabled = 1
//! diagnostic = 0
//! active = 0              ; 上次使用的预设下标
//! skill1 = 59
//! skill2 = 53
//! skill3 = 49
//! meal = -1               ; 餐品ID, -1 = 不改动当前饭餐
//!
//! [preset.0]
//! name = default
//! skill1 = 59
//! skill2 = 53
//! skill3 = 49
//! meal = -1
//! ```
//!
//! 餐品ID = 食堂列表里的位置(与游戏内看到的顺序一致)。
//!
//! 读文件不用 forge 的 `Reader::read`: 它在第一个 `[section]` 之前遇到属性行(包括首行带 UTF-8
//! BOM 的情况)会 `unwrap()` panic、短读会 `assert_eq!` panic —— 插件是 `panic = "abort"`, 游戏直接崩;
//! 遇到非 UTF-8(记事本"ANSI"存成 GBK)会报错, 以前一报错就用模板覆盖用户的文件。这里用同样的
//! `MtFile` 读字节、自己解析; 只有文件不存在(或为空)时才写模板。写文件仍用 forge 的 `Writer`。

use core::sync::atomic::{AtomicU32, Ordering::Relaxed};

use alloc::collections::BTreeMap;
use alloc::ffi::CString;
use alloc::format;
use alloc::string::String;
use alloc::vec;

use forge::config::ini::{Ini, Writer};
use forge::mt::fs::{MtFile, OpenMode};
use forge::mt::object::Object;
use forge::fs::savedata;
use forge::log::prelude::*;

/// 最多读入/保存多少个 `[preset.N]`。
pub const MAX_PRESETS: usize = 16;
const FILE_NAME: &str = "cat_food_lock.ini";
const LEGACY_FILE_NAME: &str = "food_skill_lock.ini";
pub const NAME_LEN: usize = 48;
/// 餐品ID = -1 表示"不改动当前饭餐"。
pub const MEAL_NONE: i32 = -1;
/// 餐品ID = -2 表示"自动选攻击效果最高的一项"。
pub const MEAL_AUTO: i32 = -2;
/// 最大的餐品ID(食堂列表共 99 项)。
pub const MEAL_MAX: i32 = 98;
/// 默认餐品: 攻击最高(攻击大7) + 龙耐小3, 体力50 / 耐力50(菜谱项原值25)。
/// 见 `data/meals.tsv` / `docs/MEALS.md`(表内 82)。
pub const MEAL_DEFAULT: i32 = 16;
/// `language` 的默认值: 中文菜单(`text::ZH`; 字体缺失时自动退回英文)。
/// 只管 Forge 菜单的语言, 与预设名(`[preset.N] name`)无关: 预设名照原样显示。
pub const LANGUAGE_DEFAULT: usize = crate::text::ZH;

#[derive(Clone, Copy)]
pub struct Preset {
    name: [u8; NAME_LEN],
    name_len: u8,
    pub skills: [u8; 3],
    /// 餐品ID(食堂列表序号), [`MEAL_NONE`] = 不改饭餐。
    pub meal: i32,
}

impl Preset {
    pub const EMPTY: Self = Self {
        name: [0; NAME_LEN],
        name_len: 0,
        skills: [0x3B, 0x35, 0x31],
        meal: MEAL_NONE,
    };

    pub fn name(&self) -> &str {
        core::str::from_utf8(&self.name[..self.name_len as usize]).unwrap_or("")
    }

    fn set_name(&mut self, value: &str) {
        // 按字符边界截断并剔除控制字符(防止换行破坏 INI 结构)。
        let mut len = 0;
        for ch in value.trim().chars() {
            if ch.is_control() {
                continue;
            }
            let size = ch.len_utf8();
            if len + size > NAME_LEN {
                break;
            }
            self.name[len..len + size].copy_from_slice(ch.encode_utf8(&mut [0u8; 4]).as_bytes());
            len += size;
        }
        self.name_len = len as u8;
    }
}

/// 从文件读到的设置(启动时套用一次)。
pub struct Settings {
    pub enabled: bool,
    pub diagnostic: bool,
    pub active: usize,
    pub skills: [u8; 3],
    pub meal: i32,
    /// 菜单语言: 0 = 英文(`text::EN`), 1 = 中文(`text::ZH`)。
    pub language: usize,
}

static mut PRESETS: [Preset; MAX_PRESETS] = [Preset::EMPTY; MAX_PRESETS];
static mut PRESET_COUNT: usize = 0;
/// 预设增删改版本号, 纳入自动保存指纹(`settings_print`), 改动静置后自动写盘。
static PRESET_REV: AtomicU32 = AtomicU32::new(0);

pub fn presets() -> &'static [Preset] {
    unsafe { &PRESETS[..PRESET_COUNT] }
}

pub fn preset(index: usize) -> Option<&'static Preset> {
    presets().get(index)
}

pub fn preset_rev() -> u32 {
    PRESET_REV.load(Relaxed)
}

/// 追加一条新预设(满 `MAX_PRESETS` 时返回 None)。
pub fn add_preset(name: &str, skills: [u8; 3], meal: i32) -> Option<usize> {
    let index = unsafe {
        if PRESET_COUNT >= MAX_PRESETS {
            return None;
        }
        let mut item = Preset::EMPTY;
        item.set_name(name);
        item.skills = skills;
        item.meal = meal;
        let idx = PRESET_COUNT;
        PRESETS[idx] = item;
        PRESET_COUNT += 1;
        idx
    };
    PRESET_REV.fetch_add(1, Relaxed);
    info!(
        "[foodlock] preset {} added '{}': skills {:02x} {:02x} {:02x} meal {}",
        index, name, skills[0], skills[1], skills[2], meal
    );
    Some(index)
}

/// 用当前技能与餐品覆盖已有预设; `name` 为 `Some(非空)` 时一并重命名, 否则保留原名。
pub fn update_preset(index: usize, name: Option<&str>, skills: [u8; 3], meal: i32) -> bool {
    let ok = unsafe {
        if index >= PRESET_COUNT {
            return false;
        }
        let item = &mut PRESETS[index];
        if let Some(new_name) = name {
            if !new_name.trim().is_empty() {
                item.set_name(new_name);
            }
        }
        item.skills = skills;
        item.meal = meal;
        true
    };
    if ok {
        PRESET_REV.fetch_add(1, Relaxed);
        info!(
            "[foodlock] preset {} updated: skills {:02x} {:02x} {:02x} meal {}",
            index, skills[0], skills[1], skills[2], meal
        );
    }
    ok
}

/// 删除指定下标的预设, 后续项前移。
pub fn remove_preset(index: usize) -> bool {
    let ok = unsafe {
        if index >= PRESET_COUNT {
            return false;
        }
        for i in index..PRESET_COUNT - 1 {
            PRESETS[i] = PRESETS[i + 1];
        }
        PRESET_COUNT -= 1;
        PRESETS[PRESET_COUNT] = Preset::EMPTY;
        true
    };
    if ok {
        PRESET_REV.fetch_add(1, Relaxed);
        info!("[foodlock] preset {} removed", index);
    }
    ok
}

/// 解析整数值: 允许行尾注释(`;` 或 `#`)及 `0x` 十六进制前缀, 例如 `skill1 = 0x3B ; 骑乘`。
fn parse_int(text: &str) -> Option<i32> {
    let end = text.find([';', '#']).unwrap_or(text.len());
    let trimmed = text[..end].trim();
    if let Some(hex) = trimmed.strip_prefix("0x").or_else(|| trimmed.strip_prefix("0X")) {
        i32::from_str_radix(hex, 16).ok()
    } else {
        trimmed.parse::<i32>().ok()
    }
}

fn config_path() -> Option<String> {
    if !savedata::mount() {
        return None;
    }
    Some(format!("{}:/{}", savedata::mount_point(), FILE_NAME))
}

fn legacy_config_path() -> Option<String> {
    if !savedata::mount() {
        return None;
    }
    Some(format!("{}:/{}", savedata::mount_point(), LEGACY_FILE_NAME))
}

/// 读配置; 文件不存在(或为空)时先尝试从旧版 `food_skill_lock.ini` 迁移, 否则写入模板。
pub fn load() -> Option<Settings> {
    let path = config_path()?;
    let ini = match read_file(&path) {
        FileState::Text(text) => parse_ini(&text),
        FileState::Missing => {
            let migrated = legacy_config_path().and_then(|legacy| match read_file(&legacy) {
                FileState::Text(text) => Some(parse_ini(&text)),
                _ => None,
            });
            if let Some(legacy_ini) = migrated {
                info!("[foodlock] migrated {} -> {}", LEGACY_FILE_NAME, FILE_NAME);
                if let Err(err) = Writer::write(&path, &legacy_ini) {
                    info!("[foodlock] migrated config write failed: {}", err);
                }
                legacy_ini
            } else {
                info!("[foodlock] no {} yet, writing defaults", FILE_NAME);
                let template = default_ini();
                if let Err(err) = Writer::write(&path, &template) {
                    info!("[foodlock] config write failed: {}", err);
                }
                template
            }
        }
        FileState::Unusable(reason) => {
            // 不覆盖: 用户手写的文件只是编码/大小不对, 改好后下次启动还能读。
            warn!("[foodlock] {} ignored ({}), using defaults; file left untouched", path, reason);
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
    let skill = |key: &str, fallback: u8| -> u8 { number(key, fallback as i32).clamp(0, 255) as u8 };

    // 数值写了但解析不出来时给出提示(常见: 写入无法识别的字符)。
    for key in ["enabled", "diagnostic", "active", "skill1", "skill2", "skill3", "meal", "language"] {
        if let Some(text) = get(key) {
            if parse_int(text).is_none() {
                info!("[foodlock] config value `{} = {}` is not a number", key, text.as_str());
            }
        }
    }

    let settings = Settings {
        enabled: number("enabled", 1) != 0,
        diagnostic: number("diagnostic", 0) != 0,
        active: number("active", 0).clamp(0, MAX_PRESETS as i32 - 1) as usize,
        skills: [
            skill("skill1", 0x3B),
            skill("skill2", 0x35),
            skill("skill3", 0x31),
        ],
        meal: number("meal", MEAL_NONE),
        // 旧配置没有 language 时用默认值; 不是 0/1 时记一条 warn 再用默认值。
        language: match number("language", LANGUAGE_DEFAULT as i32) {
            0 => crate::text::EN,
            1 => crate::text::ZH,
            other => {
                warn!("[foodlock] language = {} unknown (0 = English, 1 = Chinese); using default", other);
                LANGUAGE_DEFAULT
            }
        },
    };

    unsafe {
        PRESET_COUNT = 0;
        for index in 0..MAX_PRESETS {
            let key = format!("preset.{index}");
            let Some(section) = map.get(key.as_str()) else { continue };
            let value = |name: &str| -> Option<&String> {
                section.get(name).and_then(|value| value.as_ref())
            };
            let number = |name: &str, fallback: i32| -> i32 {
                value(name).and_then(|text| parse_int(text)).unwrap_or(fallback)
            };
            let mut preset = Preset::EMPTY;
            preset.set_name(value("name").map(String::as_str).unwrap_or(""));
            preset.skills = [
                number("skill1", settings.skills[0] as i32).clamp(0, 255) as u8,
                number("skill2", settings.skills[1] as i32).clamp(0, 255) as u8,
                number("skill3", settings.skills[2] as i32).clamp(0, 255) as u8,
            ];
            preset.meal = number("meal", MEAL_NONE);
            PRESETS[PRESET_COUNT] = preset;
            PRESET_COUNT += 1;
        }
    }

    info!(
        "[foodlock] config loaded: {} preset(s), skills {:02x} {:02x} {:02x}, meal {}",
        unsafe { PRESET_COUNT },
        settings.skills[0],
        settings.skills[1],
        settings.skills[2],
        settings.meal
    );
    Some(settings)
}

/// 把当前状态写回配置文件。
pub fn save(settings: &Settings) -> bool {
    let Some(path) = config_path() else { return false };

    let mut ini = Ini::new(BTreeMap::new());
    ini.set("general", "enabled", bool_text(settings.enabled));
    ini.set("general", "diagnostic", bool_text(settings.diagnostic));
    ini.set("general", "active", format!("{}", settings.active));
    ini.set("general", "skill1", format!("{}", settings.skills[0]));
    ini.set("general", "skill2", format!("{}", settings.skills[1]));
    ini.set("general", "skill3", format!("{}", settings.skills[2]));
    ini.set("general", "meal", format!("{}", settings.meal));
    ini.set("general", "language", format!("{}", settings.language));

    for (index, preset) in presets().iter().enumerate() {
        let section = format!("preset.{index}");
        ini.set(&section, "name", String::from(preset.name()));
        ini.set(&section, "skill1", format!("{}", preset.skills[0]));
        ini.set(&section, "skill2", format!("{}", preset.skills[1]));
        ini.set(&section, "skill3", format!("{}", preset.skills[2]));
        ini.set(&section, "meal", format!("{}", preset.meal));
    }

    match Writer::write(&path, &ini) {
        Ok(()) => {
            info!("[foodlock] config saved to {}", path);
            true
        }
        Err(err) => {
            info!("[foodlock] config save failed: {}", err);
            false
        }
    }
}

fn bool_text(value: bool) -> String {
    String::from(if value { "1" } else { "0" })
}

/// 配置文件大小上限; 16 个预设也只有 2 KB 左右。
const MAX_FILE: usize = 16 * 1024;

enum FileState {
    /// 读到的 UTF-8 文本(已去掉 BOM)。
    Text(String),
    /// 文件打不开或为空: 写模板。
    Missing,
    /// 文件存在但不能用: 用默认值, 不覆盖。
    Unusable(&'static str),
}

/// 读整个文件。I/O 顺序与 forge `Reader::read` 相同(MtFile open → size → read → close → destroy),
/// 但任何异常都返回状态而不是 panic。
fn read_file(path: &str) -> FileState {
    let Ok(cpath) = CString::new(path) else { return FileState::Unusable("bad path") };
    let Ok(file) = MtFile::open(&cpath, OpenMode::Read) else { return FileState::Missing };
    let size = file.size();
    let mut buf = vec![0u8; size.min(MAX_FILE)];
    let read = if buf.is_empty() { 0 } else { file.read(&mut buf) };
    file.close();
    file.destroy();
    if size > MAX_FILE {
        return FileState::Unusable("file larger than 16 KB");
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

/// 宽松的 INI 解析: `[section]`、`key = value`、`key`(无值); `;` / `#` 开头的行是注释;
/// 第一个 `[section]` 之前的键归入 `[general]`。值里的行尾注释由 [`parse_int`] 处理, 这里原样保留,
/// 与 forge `Reader` 的结果一致。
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

/// 首次运行的模板: 一个默认预设(三个技能, 不改饭餐)。
fn default_ini() -> Ini {
    let mut ini = Ini::new(BTreeMap::new());
    ini.set("general", "enabled", String::from("1"));
    ini.set("general", "diagnostic", String::from("0"));
    ini.set("general", "active", String::from("0"));
    ini.set("general", "skill1", String::from("59"));
    ini.set("general", "skill2", String::from("53"));
    ini.set("general", "skill3", String::from("49"));
    ini.set("general", "meal", format!("{MEAL_DEFAULT}"));
    ini.set("general", "language", format!("{LANGUAGE_DEFAULT}"));

    ini.set("preset.0", "name", String::from("default"));
    ini.set("preset.0", "skill1", String::from("59"));
    ini.set("preset.0", "skill2", String::from("53"));
    ini.set("preset.0", "skill3", String::from("49"));
    ini.set("preset.0", "meal", format!("{MEAL_DEFAULT}"));
    ini
}
