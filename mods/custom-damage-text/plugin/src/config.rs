//! 设置及其持久化(`savedata:/custom_damage_text.ini`)。
//!
//! ```ini
//! [display]
//! enabled = 1
//! names = 2            ; 0 不显示招式名 / 1 只显示特色招式 / 2 全部
//! burst_mode = compact ; compact 逐跳紧凑 / companion 伴生整合 / accumulate 同部位累加
//! fold_burst_names = 1 ; 高频同招式连击折叠重复招式名(仅首击/刷新时显示, 其余仅画伤害数字)
//! name_source = custom ; default 仅默认名称表 / custom 叠加 user_names.tsv
//! others = 1           ; 是否显示队友、随从等其它来源的伤害
//! split_element_damage = 0 ; 实验性: 显示物理/属性拆分
//! split_style = full   ; full 完整 (物:12/属:3) / compact 紧凑 (12+3)
//! language = zh        ; auto / en / zh
//! layout = stacked     ; stacked 上下堆叠 / inline 左右并排
//! size = 100           ; 总字号, 百分比
//! number_size = 100    ; 伤害数字字号, 百分比
//! name_size = 100      ; 招式名字号, 百分比(100% = 1080p 下 24 px)
//! split_size = 100     ; 物理/属性拆分字号, 百分比(完整 100% = 24 px / 紧凑 100% = 20 px)
//! duration_ms = 1100
//! rise = 36            ; 上升距离, 1080p 下的像素
//! opacity = 95         ; 飘字最大不透明度, 百分比(40..100)
//! fade_in = 1          ; 是否启用淡入动画
//! fade_in_ms = 50      ; 淡入时长, 毫秒(0..500)
//! fade_out = 1         ; 是否启用淡出动画
//! fade_out_ms = 300    ; 淡出时长, 毫秒(0..2000)
//! outline = 1          ; 0 无 / 1 微阴影 / 2 细 / 3 粗
//!
//! [colors]
//! color_name = E2E4E8
//! color_crit_weak = FF6D1A
//! color_weak = FFD000
//! color_feeble_weak = 9A5BFF
//! color_crit = FF3B7F
//! color_normal = F7F9FC
//! color_feeble = 3888E8
//! show_crit_weak = 1
//! show_weak = 1
//! show_feeble_weak = 1
//! show_crit = 1
//! show_normal = 1
//! show_feeble = 1
//!
//! [presets]
//! preset = 名称|FF3B30,FF7EB6,B45CFF,FFF0A6,FFFFFF,4E82D6,F4F6FA
//!
//! [stats]
//! stats_hud = 0        ; 游戏内实时统计窗口(打点分布 / 物理属性伤害占比)
//! stats_others = 0     ; 是否把其他猎人/随从的伤害计入任务统计
//! stats_x = 2          ; 统计窗口横坐标, 屏幕宽度百分比(0..100)
//! stats_y = 52         ; 统计窗口纵坐标, 屏幕高度百分比(0..100)
//! stats_size = 100     ; 统计窗口字号缩放, 百分比(50..200)
//!
//! [debug]
//! diagnostic = 0
//! debug_hud = 0        ; 屏幕调试显示(空挥/命中招式 key 与字段)
//! debug_x = 2          ; 调试面板横坐标, 屏幕宽度百分比(0..100)
//! debug_y = 12         ; 调试面板纵坐标, 屏幕高度百分比(0..100)
//! debug_size = 100     ; 调试面板字号缩放, 百分比(50..200)
//!
//! [menu]
//! menu_language = 1    ; Forge 菜单语言: 0 英文 / 1 中文
//! ```
//!
//! 值在读取时逐项夹到合法范围; 缺的键、解析不了的值用默认值, 不认识的键忽略(完全兼容 0.5.0 旧配置)。
//! 写盘有防抖: 菜单里拖滑块每帧都在改值, 而每次写盘都要挂载并提交存档分区。
//!
//! **两个语言设置互相独立**: `language` 是招式名语言(`lang::Choice`, 飘字用), `menu_language` 是
//! Forge 菜单语言(`text::EN` / `text::ZH`, 只有 `menu.rs` 用)。键名不同、字段不同, 解析和写盘
//! 各管各的; 菜单里切换一个不会改另一个。`menu_language` 追加在文件最后, 旧配置缺这个键时用默认值。

use alloc::string::String;
use alloc::vec::Vec;
use core::ffi::CStr;
use core::fmt::Write;

use forge::log::prelude::*;

use crate::files;
use crate::lang::Choice;
use crate::names;
use crate::style::{self, BurstMode, Layout, Palette, SplitStyle, ToneVisible};
use crate::text;
use crate::Owned;

const FILE_NAME: &str = "custom_damage_text.ini";
const FILE_LIMIT: usize = 8 * 1024;
/// 最后一次改动之后等这么久才写盘。
const SAVE_DELAY_MS: u32 = 1500;
/// 写盘失败后的重试间隔; 连续失败 [`SAVE_RETRIES`] 次后放弃, 直到下一次改动。
const RETRY_DELAY_MS: u32 = 10_000;
const SAVE_RETRIES: u8 = 3;

pub const NAMES_OFF: i32 = 0;
pub const NAMES_SIGNATURE: i32 = 1;
pub const NAMES_ALL: i32 = 2;

/// `(最小, 最大, 默认)`。菜单滑块和读配置共用。
pub const SIZE: (i32, i32, i32) = (50, 200, 100);
pub const NUMBER_SIZE: (i32, i32, i32) = (50, 200, 100);
pub const NAME_SIZE: (i32, i32, i32) = (50, 200, 100);
pub const SPLIT_SIZE: (i32, i32, i32) = (50, 200, 100);
pub const DURATION_MS: (i32, i32, i32) = (500, 5000, 1100);
pub const RISE: (i32, i32, i32) = (0, 200, 36);
pub const OPACITY: (i32, i32, i32) = (40, 100, 95);
pub const FADE_IN_MS: (i32, i32, i32) = (0, 500, 50);
pub const FADE_OUT_MS: (i32, i32, i32) = (0, 2000, 300);
pub const OUTLINE: (i32, i32, i32) = (0, 3, 1);
pub const STATS_X: (i32, i32, i32) = (0, 100, 2);
pub const STATS_Y: (i32, i32, i32) = (0, 100, 52);
pub const STATS_SIZE: (i32, i32, i32) = (50, 200, 100);
pub const DEBUG_X: (i32, i32, i32) = (0, 100, 2);
pub const DEBUG_Y: (i32, i32, i32) = (0, 100, 12);
pub const DEBUG_SIZE: (i32, i32, i32) = (50, 200, 100);

/// 菜单语言的配置键。招式名语言已经占用了 `language`, 这里用不同的名字, 两者互不覆盖。
pub const MENU_LANGUAGE_KEY: &str = "menu_language";
/// 菜单语言默认值: 中文菜单(中文菜单字体缺失时自动退回英文)。
pub const MENU_LANGUAGE_DEFAULT: usize = text::ZH;
/// 自定义配色预设上限与单个名称最大 UTF-8 字节数。
pub const MAX_CUSTOM_PRESETS: usize = 16;
pub const PRESET_NAME_MAX: usize = 32;

/// 用户新增的自定义配色预设(默认两套预设是只读常量, 不可删除)。
#[derive(Clone, PartialEq, Eq)]
pub struct CustomPreset {
    /// 可为空(空时在菜单按序号显示为 `自定义 N` / `Custom N`)。
    pub name: String,
    pub palette: Palette,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    pub enabled: bool,
    pub names: i32,
    pub burst_mode: BurstMode,
    pub fold_burst_names: bool,
    pub name_source: names::Source,
    pub others: bool,
    /// 实验性开关: 有属性伤害时分离显示物理与属性分量。
    pub split_element_damage: bool,
    /// 物属拆分显示格式: 完整 `(物:12/属:3)`(默认) / 紧凑 `(12+3)`。
    pub split_style: SplitStyle,
    /// 招式名语言(INI `language`); 只影响飘字, 与 [`Settings::menu_language`] 无关。
    pub language: Choice,
    pub layout: Layout,
    pub size: i32,
    pub number_size: i32,
    pub name_size: i32,
    pub split_size: i32,
    pub duration_ms: i32,
    pub rise: i32,
    pub opacity: i32,
    pub fade_in: bool,
    pub fade_in_ms: i32,
    pub fade_out: bool,
    pub fade_out_ms: i32,
    pub outline: i32,
    pub palette: Palette,
    pub show_tones: ToneVisible,
    pub stats_hud: bool,
    pub stats_others: bool,
    pub stats_x: i32,
    pub stats_y: i32,
    pub stats_size: i32,
    pub diagnostic: bool,
    pub debug_hud: bool,
    pub debug_x: i32,
    pub debug_y: i32,
    pub debug_size: i32,
    /// Forge 菜单语言(INI `menu_language`, `text::EN` = 0 / `text::ZH` = 1); 只影响菜单文字。
    pub menu_language: usize,
}

impl Settings {
    pub const DEFAULT: Self = Self {
        enabled: true,
        names: NAMES_ALL,
        burst_mode: BurstMode::Compact,
        fold_burst_names: true,
        name_source: names::Source::Custom,
        others: true,
        split_element_damage: false,
        split_style: SplitStyle::Full,
        language: Choice::Chinese,
        layout: Layout::Stacked,
        size: SIZE.2,
        number_size: NUMBER_SIZE.2,
        name_size: NAME_SIZE.2,
        split_size: SPLIT_SIZE.2,
        duration_ms: DURATION_MS.2,
        rise: RISE.2,
        opacity: OPACITY.2,
        fade_in: true,
        fade_in_ms: FADE_IN_MS.2,
        fade_out: true,
        fade_out_ms: FADE_OUT_MS.2,
        outline: OUTLINE.2,
        palette: Palette::SUNBREAK,
        show_tones: ToneVisible::DEFAULT,
        stats_hud: false,
        stats_others: false,
        stats_x: STATS_X.2,
        stats_y: STATS_Y.2,
        stats_size: STATS_SIZE.2,
        diagnostic: false,
        debug_hud: false,
        debug_x: DEBUG_X.2,
        debug_y: DEBUG_Y.2,
        debug_size: DEBUG_SIZE.2,
        menu_language: MENU_LANGUAGE_DEFAULT,
    };

    /// 把每一项夹回合法范围(滑块允许 Ctrl+点击输入任意值, 配置文件也可能被手改)。
    pub fn clamped(mut self) -> Self {
        if self.menu_language != text::EN && self.menu_language != text::ZH {
            self.menu_language = MENU_LANGUAGE_DEFAULT;
        }
        self.names = self.names.clamp(NAMES_OFF, NAMES_ALL);
        self.size = self.size.clamp(SIZE.0, SIZE.1);
        self.number_size = self.number_size.clamp(NUMBER_SIZE.0, NUMBER_SIZE.1);
        self.name_size = self.name_size.clamp(NAME_SIZE.0, NAME_SIZE.1);
        self.split_size = self.split_size.clamp(SPLIT_SIZE.0, SPLIT_SIZE.1);
        self.duration_ms = self.duration_ms.clamp(DURATION_MS.0, DURATION_MS.1);
        self.rise = self.rise.clamp(RISE.0, RISE.1);
        self.opacity = self.opacity.clamp(OPACITY.0, OPACITY.1);
        self.fade_in_ms = self.fade_in_ms.clamp(FADE_IN_MS.0, FADE_IN_MS.1);
        self.fade_out_ms = self.fade_out_ms.clamp(FADE_OUT_MS.0, FADE_OUT_MS.1);
        self.outline = self.outline.clamp(OUTLINE.0, OUTLINE.1);
        self.palette = self.palette.clamped();
        self.stats_x = self.stats_x.clamp(STATS_X.0, STATS_X.1);
        self.stats_y = self.stats_y.clamp(STATS_Y.0, STATS_Y.1);
        self.stats_size = self.stats_size.clamp(STATS_SIZE.0, STATS_SIZE.1);
        self.debug_x = self.debug_x.clamp(DEBUG_X.0, DEBUG_X.1);
        self.debug_y = self.debug_y.clamp(DEBUG_Y.0, DEBUG_Y.1);
        self.debug_size = self.debug_size.clamp(DEBUG_SIZE.0, DEBUG_SIZE.1);
        self
    }

    /// 实际生效的淡入时长(ms); 关闭淡入开关或设为 0 时返回 0。
    pub const fn effective_fade_in_ms(self) -> u32 {
        if self.fade_in && self.fade_in_ms > 0 { self.fade_in_ms as u32 } else { 0 }
    }

    /// 实际生效的末尾淡出时长(ms); 关闭淡出开关或设为 0 时返回 0。
    pub const fn effective_fade_out_ms(self) -> u32 {
        if self.fade_out && self.fade_out_ms > 0 { self.fade_out_ms as u32 } else { 0 }
    }
}

/// 持久化的进度, 菜单里显示。
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Disk {
    /// 还没读过配置(第一帧之前)。
    Pending,
    /// 没有配置文件, 用的是默认值。
    Defaults,
    /// 内存里的设置与文件一致。
    Synced,
    /// 有改动等待写盘。
    Dirty,
    /// 存档分区挂不上或写失败; 设置只在本次运行有效。
    Failed,
}

struct State {
    settings: Settings,
    presets: Vec<CustomPreset>,
    disk: Disk,
    /// 最后一次改动 / 失败的时刻。
    touched_ms: u32,
    failures: u8,
}

/// 只在绘制线程上读写(每帧回调和菜单回调是同一个线程)。
static STATE: Owned<State> = Owned::new(State {
    settings: Settings::DEFAULT,
    presets: Vec::new(),
    disk: Disk::Pending,
    touched_ms: 0,
    failures: 0,
});

pub fn current() -> Settings {
    unsafe { (*STATE.get()).settings }
}

pub fn disk() -> Disk {
    unsafe { (*STATE.get()).disk }
}

pub fn custom_preset_count() -> usize {
    unsafe { (*STATE.get()).presets.len() }
}

/// 复制第 `index` 套自定义预设的名称(至多 [`PRESET_NAME_MAX`] 字节)与调色板到调用方栈缓冲区, 避免跨调用借用。
pub fn copy_custom_preset(index: usize, name_out: &mut [u8; PRESET_NAME_MAX]) -> Option<(usize, Palette)> {
    let state = unsafe { &*STATE.get() };
    let preset = state.presets.get(index)?;
    let bytes = preset.name.as_bytes();
    let len = bytes.len().min(name_out.len());
    if let (Some(dst), Some(src)) = (name_out.get_mut(..len), bytes.get(..len)) {
        dst.copy_from_slice(src);
    }
    Some((len, preset.palette))
}

/// 保存自定义配色预设的结果。
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PresetSave {
    /// 新增成功, 值为新预设下标。
    Added(usize),
    /// 覆盖同名已有预设成功, 值为被覆盖预设下标。
    Overwritten(usize),
    /// 已达上限且没有同名预设可覆盖。
    Full,
}

/// 保存一套自定义配色预设: 非空名称与已有预设同名时直接原地覆盖, 否则在未满上限时追加; 并触发防抖写盘。
pub fn save_custom_preset(raw_name: &str, palette: Palette, now_ms: u32) -> PresetSave {
    let state = unsafe { &mut *STATE.get() };
    let name = sanitize_preset_name(raw_name);
    let palette = palette.clamped();
    if !name.is_empty() {
        if let Some((index, preset)) = state.presets.iter_mut().enumerate().find(|(_, p)| p.name == name) {
            preset.palette = palette;
            mark_dirty(state, now_ms);
            return PresetSave::Overwritten(index);
        }
    }
    if state.presets.len() >= MAX_CUSTOM_PRESETS {
        return PresetSave::Full;
    }
    let index = state.presets.len();
    state.presets.push(CustomPreset { name, palette });
    mark_dirty(state, now_ms);
    PresetSave::Added(index)
}

/// 用当前调色板原地覆盖第 `index` 套自定义配色预设(保留原名称, 越界时返回 `false`), 并触发防抖写盘。
pub fn overwrite_custom_preset(index: usize, palette: Palette, now_ms: u32) -> bool {
    let state = unsafe { &mut *STATE.get() };
    let Some(preset) = state.presets.get_mut(index) else {
        return false;
    };
    preset.palette = palette.clamped();
    mark_dirty(state, now_ms);
    true
}

/// 删除第 `index` 套自定义配色预设(越界时返回 `false`), 并触发防抖写盘。
pub fn delete_custom_preset(index: usize, now_ms: u32) -> bool {
    let state = unsafe { &mut *STATE.get() };
    if index >= state.presets.len() {
        return false;
    }
    state.presets.remove(index);
    mark_dirty(state, now_ms);
    true
}

fn mark_dirty(state: &mut State, now_ms: u32) {
    state.disk = Disk::Dirty;
    state.touched_ms = now_ms;
    state.failures = 0;
}

/// 菜单改了设置: 立即生效, 稍后写盘。
pub fn update(settings: Settings, now_ms: u32) {
    let state = unsafe { &mut *STATE.get() };
    let settings = settings.clamped();
    if settings != state.settings {
        state.settings = settings;
        mark_dirty(state, now_ms);
    }
}

/// 第一帧: 读配置文件。文件不存在、不是 UTF-8、太大时都用默认值, 而且不去动那个文件。
pub fn load() -> Disk {
    let state = unsafe { &mut *STATE.get() };
    state.disk = match read_file() {
        Some(text) => {
            let (settings, presets) = parse(&text);
            state.settings = settings;
            state.presets = presets;
            Disk::Synced
        }
        None => {
            state.presets.clear();
            Disk::Defaults
        }
    };
    state.disk
}

/// 每帧调用: 到点就把改动写盘。绝大多数帧只是比较两个数。
pub fn tick(now_ms: u32) {
    let state = unsafe { &mut *STATE.get() };
    let delay = match state.disk {
        Disk::Dirty => SAVE_DELAY_MS,
        Disk::Failed if state.failures < SAVE_RETRIES => RETRY_DELAY_MS,
        _ => return,
    };
    if now_ms.wrapping_sub(state.touched_ms) < delay {
        return;
    }
    if write_file(&render(&state.settings, &state.presets)) {
        state.disk = Disk::Synced;
        state.failures = 0;
    } else {
        state.disk = Disk::Failed;
        state.failures = state.failures.saturating_add(1);
        state.touched_ms = now_ms;
    }
}

fn read_file() -> Option<String> {
    let save = files::SaveData::mount()?;
    let path = save.path(FILE_NAME)?;
    let files::Loaded::Bytes(bytes) = files::read(CStr::from_bytes_with_nul(&path).ok()?, FILE_LIMIT) else {
        return None;
    };
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes);
    core::str::from_utf8(bytes).ok().map(String::from)
}

fn write_file(text: &str) -> bool {
    let Some(save) = files::SaveData::mount() else { return false };
    let Some(path) = save.path(FILE_NAME) else { return false };
    let Ok(path) = CStr::from_bytes_with_nul(&path) else { return false };
    files::write(path, text.as_bytes())
}

/// 清洗自定义预设名称: 去掉控制字符、INI 分隔/注释符(`;` `#` `|` `=`)并按 UTF-8 字符边界截断。
fn sanitize_preset_name(raw: &str) -> String {
    let mut out = String::new();
    for ch in raw.trim().chars() {
        if ch.is_control() || matches!(ch, ';' | '#' | '|' | '=') {
            continue;
        }
        if out.len() + ch.len_utf8() > PRESET_NAME_MAX {
            break;
        }
        out.push(ch);
    }
    let trimmed = out.trim();
    if trimmed.len() == out.len() { out } else { String::from(trimmed) }
}

/// 解析一条自定义配色预设: `名称|crit_weak,weak,feeble_weak,crit,normal,feeble[,name]`(兼容旧 6 色格式)。
fn parse_preset(value: &str) -> Option<CustomPreset> {
    let (raw_name, raw_colors) = value.split_once('|')?;
    let mut parts = raw_colors.split(',');
    let crit_weak = style::parse_hex_rgb(parts.next()?.trim())?;
    let weak = style::parse_hex_rgb(parts.next()?.trim())?;
    let feeble_weak = style::parse_hex_rgb(parts.next()?.trim())?;
    let crit = style::parse_hex_rgb(parts.next()?.trim())?;
    let normal = style::parse_hex_rgb(parts.next()?.trim())?;
    let feeble = style::parse_hex_rgb(parts.next()?.trim())?;
    let name = match parts.next() {
        Some(raw) => style::parse_hex_rgb(raw.trim())?,
        None => Palette::NATIVE.name,
    };
    if parts.next().is_some() {
        return None;
    }
    Some(CustomPreset {
        name: sanitize_preset_name(raw_name),
        palette: Palette { name, crit_weak, weak, feeble_weak, crit, normal, feeble }.clamped(),
    })
}

/// 宽松解析: 不区分节(各节键名不重复), `;` / `#` 之后是注释。
fn parse(text: &str) -> (Settings, Vec<CustomPreset>) {
    let mut settings = Settings::DEFAULT;
    let mut presets = Vec::new();
    for line in text.lines() {
        let line = line.split([';', '#']).next().unwrap_or("");
        let Some((key, value)) = line.split_once('=') else { continue };
        let (key, value) = (key.trim(), value.trim());
        if key == "language" {
            if let Some(choice) = Choice::from_text(value) {
                settings.language = choice;
            }
            continue;
        }
        if key == MENU_LANGUAGE_KEY {
            // 菜单语言: 只认 0 / 1; 别的值记一条 warn 后用默认值(不影响招式名语言 `language`)。
            settings.menu_language = match value.parse::<i32>() {
                Ok(0) => text::EN,
                Ok(1) => text::ZH,
                _ => {
                    warn!(
                        "[dmgtext] menu_language = {} unknown (0 = English, 1 = Chinese); using default",
                        value
                    );
                    MENU_LANGUAGE_DEFAULT
                }
            };
            continue;
        }
        match key {
            "burst_mode" => {
                if let Some(mode) = BurstMode::from_text(value) {
                    settings.burst_mode = mode;
                }
                continue;
            }
            "split_style" => {
                if let Some(split_style) = SplitStyle::from_text(value) {
                    settings.split_style = split_style;
                }
                continue;
            }
            "name_source" => {
                if let Some(source) = names::Source::from_text(value) {
                    settings.name_source = source;
                }
                continue;
            }
            "layout" => {
                if let Some(layout) = Layout::from_text(value) {
                    settings.layout = layout;
                }
                continue;
            }
            "outline" => {
                match value {
                    "none" => {
                        settings.outline = 0;
                        continue;
                    }
                    "shadow" => {
                        settings.outline = 1;
                        continue;
                    }
                    "thin" => {
                        settings.outline = 2;
                        continue;
                    }
                    "thick" => {
                        settings.outline = 3;
                        continue;
                    }
                    _ => {}
                }
            }
            "color_name" => {
                if let Some(rgb) = style::parse_hex_rgb(value) {
                    settings.palette.name = rgb;
                }
                continue;
            }
            "color_crit_weak" => {
                if let Some(rgb) = style::parse_hex_rgb(value) {
                    settings.palette.crit_weak = rgb;
                }
                continue;
            }
            "color_weak" => {
                if let Some(rgb) = style::parse_hex_rgb(value) {
                    settings.palette.weak = rgb;
                }
                continue;
            }
            "color_feeble_weak" => {
                if let Some(rgb) = style::parse_hex_rgb(value) {
                    settings.palette.feeble_weak = rgb;
                }
                continue;
            }
            "color_crit" => {
                if let Some(rgb) = style::parse_hex_rgb(value) {
                    settings.palette.crit = rgb;
                }
                continue;
            }
            "color_normal" => {
                if let Some(rgb) = style::parse_hex_rgb(value) {
                    settings.palette.normal = rgb;
                }
                continue;
            }
            "color_feeble" => {
                if let Some(rgb) = style::parse_hex_rgb(value) {
                    settings.palette.feeble = rgb;
                }
                continue;
            }
            "preset" => {
                if presets.len() < MAX_CUSTOM_PRESETS {
                    if let Some(preset) = parse_preset(value) {
                        presets.push(preset);
                    }
                }
                continue;
            }
            _ => {}
        }
        let Ok(number) = value.parse::<i32>() else { continue };
        match key {
            "enabled" => settings.enabled = number != 0,
            "names" => settings.names = number,
            "fold_burst_names" => settings.fold_burst_names = number != 0,
            "others" => settings.others = number != 0,
            "split_element_damage" => settings.split_element_damage = number != 0,
            "size" => settings.size = number,
            "number_size" => settings.number_size = number,
            "name_size" => settings.name_size = number,
            "split_size" => settings.split_size = number,
            "duration_ms" => settings.duration_ms = number,
            "rise" => settings.rise = number,
            "opacity" => settings.opacity = number,
            "fade_in" => settings.fade_in = number != 0,
            "fade_in_ms" => settings.fade_in_ms = number,
            "fade_out" => settings.fade_out = number != 0,
            "fade_out_ms" => settings.fade_out_ms = number,
            "fade_out_pct" => {
                // 兼容曾写出旧键 `fade_out_pct` 的配置: 按百分比折算为毫秒(以默认/当前停留时长近似)。
                let pct = number.clamp(0, 100);
                let dur = settings.duration_ms.clamp(DURATION_MS.0, DURATION_MS.1);
                settings.fade_out_ms = (dur * pct + 50) / 100;
            }
            "outline" => settings.outline = number,
            "show_crit_weak" => settings.show_tones.crit_weak = number != 0,
            "show_weak" => settings.show_tones.weak = number != 0,
            "show_feeble_weak" => settings.show_tones.feeble_weak = number != 0,
            "show_crit" => settings.show_tones.crit = number != 0,
            "show_normal" => settings.show_tones.normal = number != 0,
            "show_feeble" => settings.show_tones.feeble = number != 0,
            "stats_hud" => settings.stats_hud = number != 0,
            "stats_others" => settings.stats_others = number != 0,
            "stats_x" => settings.stats_x = number,
            "stats_y" => settings.stats_y = number,
            "stats_size" => settings.stats_size = number,
            "diagnostic" => settings.diagnostic = number != 0,
            "debug_hud" => settings.debug_hud = number != 0,
            "debug_x" => settings.debug_x = number,
            "debug_y" => settings.debug_y = number,
            "debug_size" => settings.debug_size = number,
            _ => {}
        }
    }
    (settings.clamped(), presets)
}

fn render(settings: &Settings, presets: &[CustomPreset]) -> String {
    let mut text = String::new();
    // 写进 String 不会失败。
    let _ = write!(
        text,
        "[display]\n\
         enabled = {}\n\
         names = {}\n\
         burst_mode = {}\n\
         fold_burst_names = {}\n\
         name_source = {}\n\
         others = {}\n\
         split_element_damage = {}\n\
         split_style = {}\n\
         language = {}\n\
         layout = {}\n\
         size = {}\n\
         number_size = {}\n\
         name_size = {}\n\
         split_size = {}\n\
         duration_ms = {}\n\
         rise = {}\n\
         opacity = {}\n\
         fade_in = {}\n\
         fade_in_ms = {}\n\
         fade_out = {}\n\
         fade_out_ms = {}\n\
         outline = {}\n\
         \n\
         [colors]\n\
         color_name = {:06X}\n\
         color_crit_weak = {:06X}\n\
         color_weak = {:06X}\n\
         color_feeble_weak = {:06X}\n\
         color_crit = {:06X}\n\
         color_normal = {:06X}\n\
         color_feeble = {:06X}\n\
         show_crit_weak = {}\n\
         show_weak = {}\n\
         show_feeble_weak = {}\n\
         show_crit = {}\n\
         show_normal = {}\n\
         show_feeble = {}\n",
        settings.enabled as i32,
        settings.names,
        settings.burst_mode.as_text(),
        settings.fold_burst_names as i32,
        settings.name_source.as_text(),
        settings.others as i32,
        settings.split_element_damage as i32,
        settings.split_style.as_text(),
        settings.language.as_text(),
        settings.layout.as_text(),
        settings.size,
        settings.number_size,
        settings.name_size,
        settings.split_size,
        settings.duration_ms,
        settings.rise,
        settings.opacity,
        settings.fade_in as i32,
        settings.fade_in_ms,
        settings.fade_out as i32,
        settings.fade_out_ms,
        settings.outline,
        settings.palette.name,
        settings.palette.crit_weak,
        settings.palette.weak,
        settings.palette.feeble_weak,
        settings.palette.crit,
        settings.palette.normal,
        settings.palette.feeble,
        settings.show_tones.crit_weak as i32,
        settings.show_tones.weak as i32,
        settings.show_tones.feeble_weak as i32,
        settings.show_tones.crit as i32,
        settings.show_tones.normal as i32,
        settings.show_tones.feeble as i32,
    );
    if !presets.is_empty() {
        text.push_str("\n[presets]\n");
        for preset in presets {
            let p = preset.palette;
            let _ = writeln!(
                text,
                "preset = {}|{:06X},{:06X},{:06X},{:06X},{:06X},{:06X},{:06X}",
                preset.name, p.crit_weak, p.weak, p.feeble_weak, p.crit, p.normal, p.feeble, p.name,
            );
        }
    }
    let _ = write!(
        text,
        "\n\
         [stats]\n\
         stats_hud = {}\n\
         stats_others = {}\n\
         stats_x = {}\n\
         stats_y = {}\n\
         stats_size = {}\n\
         \n\
         [debug]\n\
         diagnostic = {}\n\
         debug_hud = {}\n\
         debug_x = {}\n\
         debug_y = {}\n\
         debug_size = {}\n\
         \n\
         [menu]\n\
         menu_language = {}\n",
        settings.stats_hud as i32,
        settings.stats_others as i32,
        settings.stats_x,
        settings.stats_y,
        settings.stats_size,
        settings.diagnostic as i32,
        settings.debug_hud as i32,
        settings.debug_x,
        settings.debug_y,
        settings.debug_size,
        settings.menu_language,
    );
    text
}
