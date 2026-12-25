//! Toadversary Training — MHGU 1.4.0 跨平台 Forge 2.0.0 插件。
//!
//! 将原版替换村 4★ `0000404` 且与 `custom-damage-text` / `monster-freeze` 冲突的 `arena_training.nro`
//! 重构为独立增量训练任务 `0030109`(村任务 → 训练任务 → 猎人训练 → 机关蛙训练场):
//! - 不修改任何原版 `.arc` 归档, 全平台(Switch / Ryujinx + Forge 2.0.0 / MHGURecomp)通用
//! - 改用 `cEnemy::updateDamage` (`main+0x97DDC`) 统计伤害与保障不死, 与所有常用插件零冲突
//! - 支持 5 个实战部位的物理/五属性肉质实时自定义与一键预设, 下一击即刻生效
//! - 自带双语 Forge 2.0.0 菜单、右上角伤害统计浮窗与 `savedata:/toadversary_training.ini` 自动持久化
#![no_std]

extern crate alloc;

#[path = "../../../../common/forge/autosave.rs"]
mod autosave;
mod body;
#[path = "../../../../common/forge/config.rs"]
mod config;
#[path = "../../../../common/forge/menu_font.rs"]
mod font;
mod game;
mod hitzone;
mod hooks;
mod hud;
#[allow(dead_code)]
#[path = "../../../../common/forge/mem.rs"]
mod mem;
mod menu;
#[path = "../../../../common/forge/plugin_init.rs"]
mod plugin_init;
mod practice;
mod quest;
#[path = "../../../../common/forge/slider.rs"]
mod slider;
mod text;

use core::ffi::{CStr, c_void};
use core::sync::atomic::{AtomicU8, Ordering::Relaxed};

use forge::log::prelude::*;
use forge::sys::init::PluginInitParams;

const CONFIG_FILE: &str = "toadversary_training.ini";
const FONT_PATH: &CStr = c"app:/nativeNX/toadversary_training/toadversary-cjk.ttf";
const LANGUAGE_DEFAULT: usize = text::ZH;
/// 11 个基础/状态项 + 1 个自定义肉质开关 + 5 部位 × 8 肉质项 + 5 部位 × 4 位置项 = 72 项。
const CONFIG_COUNT: usize = 12 + hitzone::PART_COUNT * 8 + hitzone::PART_COUNT * body::AXIS_COUNT;

static LANGUAGE: AtomicU8 = AtomicU8::new(LANGUAGE_DEFAULT as u8);
static AUTOSAVE: autosave::Autosave = autosave::Autosave::new();

fn default_entries() -> [config::Entry; CONFIG_COUNT] {
    let mut entries: [config::Entry; CONFIG_COUNT] = [("", 0); CONFIG_COUNT];
    entries[0] = ("auto_attacks", 1);
    entries[1] = ("attack_mode", practice::MODE_BOTH as i32);
    entries[2] = ("cooldown_ms", practice::DEFAULT_COOLDOWN_MS);
    entries[3] = ("show_hud", 1);
    entries[4] = ("hud_scale", practice::DEFAULT_HUD_SCALE);
    entries[5] = ("language", LANGUAGE_DEFAULT as i32);
    entries[6] = ("rage_state", 0);
    entries[7] = ("head_down", 1);
    entries[8] = ("hyper_mask", 0);
    entries[9] = ("custom_part_pos", 0);
    entries[10] = ("show_hurtboxes", 0);
    entries[11] = ("custom_hitzones", 1);
    let mut idx = 12;
    for p in 0..hitzone::PART_COUNT {
        for (i, &col) in hitzone::EDIT_COLS.iter().enumerate() {
            entries[idx] = (hitzone::CONFIG_KEYS[p][i], hitzone::DEFAULT_ROWS[p][col] as i32);
            idx += 1;
        }
    }
    for p in 0..hitzone::PART_COUNT {
        for a in 0..body::AXIS_COUNT {
            entries[idx] = (body::POS_CONFIG_KEYS[p][a], body::DEFAULT_POS_OFFSETS[p][a]);
            idx += 1;
        }
    }
    entries
}

fn current_entries() -> [config::Entry; CONFIG_COUNT] {
    let mut entries: [config::Entry; CONFIG_COUNT] = [("", 0); CONFIG_COUNT];
    entries[0] = ("auto_attacks", practice::AUTO_ATTACKS.load(Relaxed) as i32);
    entries[1] = ("attack_mode", practice::ATTACK_MODE.load(Relaxed) as i32);
    entries[2] = ("cooldown_ms", practice::COOLDOWN_MS.load(Relaxed) as i32);
    entries[3] = ("show_hud", practice::SHOW_HUD.load(Relaxed) as i32);
    entries[4] = ("hud_scale", practice::HUD_SCALE.load(Relaxed) as i32);
    entries[5] = ("language", LANGUAGE.load(Relaxed) as i32);
    entries[6] = ("rage_state", practice::RAGE_ENRAGED.load(Relaxed) as i32);
    entries[7] = ("head_down", practice::HEAD_DOWN_POSE.load(Relaxed) as i32);
    entries[8] = ("hyper_mask", body::hyper_mask() as i32);
    entries[9] = ("custom_part_pos", body::CUSTOM_POS_ENABLED.load(Relaxed) as i32);
    entries[10] = ("show_hurtboxes", body::SHOW_HURTBOXES.load(Relaxed) as i32);
    entries[11] = ("custom_hitzones", hitzone::CUSTOM_ENABLED.load(Relaxed) as i32);
    let mut idx = 12;
    for p in 0..hitzone::PART_COUNT {
        for (i, &col) in hitzone::EDIT_COLS.iter().enumerate() {
            entries[idx] = (hitzone::CONFIG_KEYS[p][i], hitzone::get(p, col) as i32);
            idx += 1;
        }
    }
    for p in 0..hitzone::PART_COUNT {
        for a in 0..body::AXIS_COUNT {
            entries[idx] = (body::POS_CONFIG_KEYS[p][a], body::get_pos(p, a));
            idx += 1;
        }
    }
    entries
}

fn load_config() {
    let loaded = config::load(CONFIG_FILE, default_entries());

    practice::AUTO_ATTACKS.store(loaded[0].1 != 0, Relaxed);
    let mode = match loaded[1].1 {
        0 => practice::MODE_BOTH,
        1 => practice::MODE_STOMP,
        2 => practice::MODE_WATER,
        other => {
            warn!("[toadversary_training] unknown attack_mode={}, using default Both", other);
            practice::MODE_BOTH
        }
    };
    practice::ATTACK_MODE.store(mode, Relaxed);
    practice::COOLDOWN_MS.store(
        loaded[2].1.clamp(practice::COOLDOWN_MIN_MS, practice::COOLDOWN_MAX_MS) as u32,
        Relaxed,
    );
    practice::SHOW_HUD.store(loaded[3].1 != 0, Relaxed);
    practice::HUD_SCALE.store(
        loaded[4].1.clamp(practice::HUD_SCALE_MIN, practice::HUD_SCALE_MAX) as u32,
        Relaxed,
    );

    let lang = match loaded[5].1 {
        0 => text::EN,
        1 => text::ZH,
        other => {
            warn!("[toadversary_training] unknown language={}, using default Chinese", other);
            LANGUAGE_DEFAULT
        }
    };
    LANGUAGE.store(lang as u8, Relaxed);

    practice::RAGE_ENRAGED.store(loaded[6].1 != 0, Relaxed);
    practice::HEAD_DOWN_POSE.store(loaded[7].1 != 0, Relaxed);
    body::set_hyper_mask((loaded[8].1.max(0) as u8) & body::HYPER_MASK_ALL);
    body::CUSTOM_POS_ENABLED.store(loaded[9].1 != 0, Relaxed);
    body::SHOW_HURTBOXES.store(loaded[10].1 != 0, Relaxed);
    hitzone::CUSTOM_ENABLED.store(loaded[11].1 != 0, Relaxed);

    let mut idx = 12;
    for p in 0..hitzone::PART_COUNT {
        for &col in &hitzone::EDIT_COLS {
            hitzone::set(p, col, loaded[idx].1);
            idx += 1;
        }
    }
    for p in 0..hitzone::PART_COUNT {
        for a in 0..body::AXIS_COUNT {
            body::set_pos(p, a, loaded[idx].1);
            idx += 1;
        }
    }
}

fn settings_print() -> u32 {
    let entries = current_entries();
    autosave::fingerprint(entries.iter().map(|&(_, v)| v))
}

fn save_config() -> bool {
    let entries = current_entries();
    config::save(CONFIG_FILE, &entries)
}

#[unsafe(no_mangle)]
pub extern "C" fn forge_onImGuiInit(ctx: *mut c_void, _alloc: *mut c_void, _free: *mut c_void) {
    font::init(ctx, FONT_PATH, "toadversary_training");
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn forge_onLoad(params: *mut PluginInitParams) {
    unsafe { plugin_init::on_load(params, "Toadversary Training") };
}

#[unsafe(no_mangle)]
pub extern "C" fn forge_onInit() {
    if practice::READY.load(Relaxed) {
        return;
    }
    let _ = forge::log::init();
    let base = forge::mem::text_addr();
    if hooks::install(base) {
        load_config();
        AUTOSAVE.synced(settings_print());
        info!("[toadversary_training] loaded (Training quest 0030109)");
    } else {
        error!("[toadversary_training] install skipped (unsupported instructions or hook failure)");
    }
}

#[forge::imgui_free_render]
fn tick() {
    if !practice::READY.load(Relaxed) {
        return;
    }
    AUTOSAVE.tick(settings_print(), save_config);
    hud::draw(LANGUAGE.load(Relaxed) as usize);
}

#[forge::imgui_render]
fn render_menu() {
    menu::draw(&LANGUAGE);
}
