//! 任务出发地覆盖 — MHGU 1.4.0 Forge 2.0.0 插件。
//!
//! ## 工作机制
//!
//! 1. **接任务即时检查（`main+0x784E94`）**：柜台接任务（`main+0x54C860`）与多人任务板参战
//!    （`main+0x77F44C`）都会调用 `main+0x784E94`。插件在此 hook 中安全只读解析 `sQuest` 里的
//!    `QuestData`（`raw_map` 与 `area_type`，见 [`quest`]），立刻按完整地图区域表（见 [`areas`]）
//!    检查当前选定的出发区域是否可达，并在绘制线程弹出屏幕顶部浮层 Toast + 输出 Forge 日志。
//! 2. **菜单实时状态**：在村/集会所打开 Forge 菜单 `Quest Start Area` 时，实时读取当前已接任务，
//!    拖动区域滑条即可即时看到对当前任务的可达性判定（绿 = 可达、黄 = 注意/特殊区、红 = 不可达）。
//! 3. **出发地覆盖（`main+0x3AD988`）**：使用与接任务检查完全一致的 [`areas::evaluate`] 规则；
//!    超出该地图有效范围或 `area_type == 2` 未强制启用时保留游戏原值，避免加载不存在的区域导致卡死。
//!
//! ## 安全边界（未实机验证）
//!
//! - 完整地图表已对全部 28 张地图的 `aYY.arc`、`SIS`、碰撞和 `mapUI` 四处资源交叉核对（`m02` 支持到
//!   12 区、`m04` 到 9 区、`m06` 到 10 区、斗技场/古龙图支持 `0..=1`、`m26` 要塞支持 `0..=2`）。
//! - 单向秘境（`m03` 9、`m07` 10、`m08` 11、`m22` 11）、无徒步回营出口战斗区（`m09`/`m10`/`m15`/
//!   `m17`~`m21`/`m25`/`m27` 1 区）、要塞 2 区（`m26`）与 `type == 2` 强制覆盖都会在提示中明确标出。
#![no_std]

extern crate alloc;

mod areas;
#[path = "../../../../common/forge/autosave.rs"]
mod autosave;
mod config;
#[path = "../../../../common/forge/menu_font.rs"]
mod font;
#[allow(dead_code)]
#[path = "../../../../common/forge/mem.rs"]
mod mem;
#[path = "../../../../common/forge/plugin_init.rs"]
mod plugin_init;
mod quest;
#[path = "../../../../common/forge/slider.rs"]
mod slider;
mod text;
mod toast;

use alloc::ffi::CString;
use alloc::format;
use core::ffi::{CStr, c_void};
use core::ptr::{addr_of_mut, read_volatile};
use core::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering::Acquire, Ordering::Relaxed, Ordering::Release};

use forge::log::prelude::*;
use forge::sys::imgui::{ImVec4, igGetIO_Nil};
use forge::sys::init::PluginInitParams;

use crate::areas::Verdict;
use crate::quest::QuestInfo;
use crate::toast::ToastState;

static MAIN_BASE: AtomicU32 = AtomicU32::new(0);
static ENABLED: AtomicBool = AtomicBool::new(false);
static DIAG: AtomicBool = AtomicBool::new(false);
static TOAST_ENABLED: AtomicBool = AtomicBool::new(config::TOAST_DEFAULT);
static TOAST_SCALE: AtomicU32 = AtomicU32::new(config::TOAST_SCALE_DEFAULT);
static AREA: AtomicU32 = AtomicU32::new(0);
/// 菜单里调整浮层缩放时触发短时预览，便于即时确认字号。
static PREVIEW_SEQ: AtomicU32 = AtomicU32::new(0);
/// 是否强制覆盖 type==2 任务（有额外风险）。
static FORCE_TYPE2: AtomicBool = AtomicBool::new(false);
/// 菜单语言（`text::EN` / `text::ZH`）。
static LANGUAGE: AtomicU8 = AtomicU8::new(config::LANGUAGE_DEFAULT as u8);

/// 接任务 hook → 绘制线程的无锁通知槽（先写 QID/META，最后 Release 递增 SEQ）。
static ACCEPT_SEQ: AtomicU32 = AtomicU32::new(0);
static ACCEPT_QID: AtomicU32 = AtomicU32::new(0);
static ACCEPT_META: AtomicU32 = AtomicU32::new(0);

/// 若配信/活动任务在接任务瞬间异步尚未加载完，记录待重试 ID 与剩余帧数（常规任务不会触发）。
static PENDING_QID: AtomicU32 = AtomicU32::new(0);
static PENDING_TICKS: AtomicU32 = AtomicU32::new(0);
const PENDING_RETRY_FRAMES: u32 = 90;

/// 浮层 Toast 状态（仅在 ImGui 绘制线程读写）。
static mut TOAST: ToastState = ToastState::new();

/// 插件 romfs 里的中文菜单字体（`scripts/build_menu_font.py` 生成）。
const FONT_PATH: &CStr = c"app:/nativeNX/quest_start_area/quest-start-area-cjk.ttf";

/// Forge 加载器在 ImGui 初始化后回调这里（`forge_onImGuiInit`）；用来装中文菜单字体。
#[unsafe(no_mangle)]
pub extern "C" fn forge_onImGuiInit(ctx: *mut c_void, _alloc: *mut c_void, _free: *mut c_void) {
    font::init(ctx, FONT_PATH, "quest_area");
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn forge_onLoad(params: *mut PluginInitParams) {
    unsafe { plugin_init::on_load(params, "Quest Start Area") };
}

const CALC_START_AREA_OFFSET: u32 = 0x3AD988;
const CALC_START_AREA_PROLOGUE: [u32; 2] = [0xE92D4BF0, 0xE1A06001];
const ACCEPT_QUEST_OFFSET: u32 = 0x784E94;
const ACCEPT_QUEST_PROLOGUE: [u32; 2] = [0xE92D41F0, 0xE1A04000];

fn check_prologue(base: u32, offset: u32, expected: [u32; 2], label: &str) -> bool {
    let Some(addr) = base.checked_add(offset) else {
        return false;
    };
    if !mem::mapped_integer(addr, 8, false) {
        warn!("[quest_area] {} main+{:x} unmapped; hook skipped", label, offset);
        return false;
    }
    let w0 = unsafe { read_volatile(addr as *const u32) };
    let w1 = unsafe { read_volatile((addr + 4) as *const u32) };
    if w0 != expected[0] || w1 != expected[1] {
        warn!(
            "[quest_area] {} main+{:x} prologue {:08x} {:08x}, expected {:08x} {:08x}; hook skipped",
            label, offset, w0, w1, expected[0], expected[1]
        );
        return false;
    }
    true
}

#[unsafe(no_mangle)]
pub extern "C" fn forge_onInit() {
    let _ = forge::log::init();
    let base = forge::mem::text_addr();
    if base == 0 || base & 3 != 0 {
        error!("[quest_area] invalid main text base {:08x}; not installed", base);
        return;
    }
    MAIN_BASE.store(base as u32, Relaxed);
    let ok_calc = if check_prologue(base, CALC_START_AREA_OFFSET, CALC_START_AREA_PROLOGUE, "calc_start_area") {
        forge::install_hook!(base, calc_start_area);
        true
    } else {
        false
    };
    let ok_accept = if check_prologue(base, ACCEPT_QUEST_OFFSET, ACCEPT_QUEST_PROLOGUE, "accept_quest") {
        forge::install_hook!(base, accept_quest);
        true
    } else {
        false
    };
    apply_config();
    AUTOSAVE.synced(settings_print());
    info!(
        "[quest_area] loaded at {:08x}, hooks={}/{}, area {}, enabled {}, toast {}",
        base,
        ok_calc,
        ok_accept,
        AREA.load(Relaxed),
        ENABLED.load(Relaxed),
        TOAST_ENABLED.load(Relaxed)
    );
    info!(
        "[quest_area] full map table active (max {}); accept-time check enabled",
        areas::AREA_MAX
    );
}

fn apply_config() {
    let Some(settings) = config::load() else {
        info!("[quest_area] no savedata, using built-in defaults");
        return;
    };
    ENABLED.store(settings.enabled, Relaxed);
    DIAG.store(settings.diagnostic, Relaxed);
    AREA.store(settings.area, Relaxed);
    LANGUAGE.store(settings.language as u8, Relaxed);
    TOAST_ENABLED.store(settings.toast, Relaxed);
    TOAST_SCALE.store(settings.toast_scale, Relaxed);
}

/// `main+0x784E94`：接任务 / 参战统一入口。
/// 先执行原函数使 `sQuest+0xD68 = quest_id` 且配信任务完成加载，再只读解析 `QuestData` 通知绘制线程。
/// 全程纯整数操作，不触碰 VFP/NEON、不分配堆内存、不阻塞游戏线程。
#[forge::hook(offset = 0x784E94)]
fn accept_quest(ui: u32, quest_id: u32, flags: u32) -> u32 {
    let ret = original!(ui, quest_id, flags);
    if quest_id != 0 {
        let base = MAIN_BASE.load(Relaxed);
        if base != 0 {
            if let Some(info) = quest::read_quest_info(base, quest_id) {
                PENDING_QID.store(0, Relaxed);
                PENDING_TICKS.store(0, Relaxed);
                publish_accepted(info);
            } else {
                PENDING_TICKS.store(PENDING_RETRY_FRAMES, Relaxed);
                PENDING_QID.store(quest_id, Release);
            }
        }
    }
    ret
}

#[inline(always)]
fn publish_accepted(info: QuestInfo) {
    ACCEPT_QID.store(info.quest_id, Relaxed);
    ACCEPT_META.store(info.pack_meta(), Relaxed);
    ACCEPT_SEQ.fetch_add(1, Release);
}

/// `main+0x3AD988`：计算任务出发区域。
#[forge::hook(offset = 0x3AD988)]
fn calc_start_area(sb: u32, quest_data: u32) -> u32 {
    let default_area = original!(sb, quest_data);

    if !ENABLED.load(Relaxed) || quest_data == 0 {
        return default_area;
    }
    if !mem::mapped_integer(quest_data, 0x12, false) {
        return default_area;
    }

    let raw_map = unsafe { read_volatile((quest_data + 0x10) as *const i8) };
    let area_type = unsafe { read_volatile((quest_data + 0x11) as *const i8) };
    let target = AREA.load(Relaxed);
    let force_type2 = FORCE_TYPE2.load(Relaxed);
    let verdict = areas::evaluate(raw_map, area_type, target, force_type2);

    if verdict.should_override() {
        if DIAG.load(Relaxed) {
            info!(
                "[quest_area] override: {} -> {} (map byte {}, type {}, verdict {:?})",
                default_area, target, raw_map, area_type, verdict
            );
        }
        target
    } else {
        if DIAG.load(Relaxed) {
            info!(
                "[quest_area] skipped: area {} (map byte {}, type {}, reason {:?}), keeping {}",
                target, raw_map, area_type, verdict, default_area
            );
        }
        default_area
    }
}

/// 设置改动后自动写盘（见 `common/forge/autosave.rs`）。
static AUTOSAVE: autosave::Autosave = autosave::Autosave::new();

/// 写进配置文件的那些值的指纹（`FORCE_TYPE2` 不进配置文件，不算）。
fn settings_print() -> u32 {
    autosave::fingerprint([
        ENABLED.load(Relaxed) as i32,
        DIAG.load(Relaxed) as i32,
        AREA.load(Relaxed) as i32,
        LANGUAGE.load(Relaxed) as i32,
        TOAST_ENABLED.load(Relaxed) as i32,
        TOAST_SCALE.load(Relaxed) as i32,
    ])
}

/// 每帧（绘制线程）：自动保存配置、处理接任务即时检查通知并绘制浮层 Toast。空闲帧不读游戏内存。
#[forge::imgui_free_render]
fn tick() {
    AUTOSAVE.tick(settings_print(), save_config);

    // 若刚接的是异步加载中的配信/活动任务，短暂重试解析 QuestData（空闲帧 PENDING_QID == 0 不读内存）
    let pending = PENDING_QID.load(Acquire);
    if pending != 0 {
        let base = MAIN_BASE.load(Relaxed);
        if base != 0 {
            if let Some(info) = quest::read_quest_info(base, pending) {
                PENDING_QID.store(0, Relaxed);
                PENDING_TICKS.store(0, Relaxed);
                publish_accepted(info);
            } else {
                let left = PENDING_TICKS.load(Relaxed);
                if left <= 1 {
                    PENDING_QID.store(0, Relaxed);
                    PENDING_TICKS.store(0, Relaxed);
                    if ENABLED.load(Relaxed) || DIAG.load(Relaxed) {
                        warn!(
                            "[quest_area] accepted quest {}, QuestData unavailable at accept time; will check at departure",
                            pending
                        );
                    }
                } else {
                    PENDING_TICKS.store(left - 1, Relaxed);
                }
            }
        }
    }

    let toast = unsafe { &mut *addr_of_mut!(TOAST) };
    let io = unsafe { igGetIO_Nil() };
    let dt = if !io.is_null() {
        let d = unsafe { (*io).DeltaTime };
        if d.is_finite() && d > 0.0 && d <= 0.25 { d } else { 1.0 / 30.0 }
    } else {
        1.0 / 30.0
    };

    let seq = ACCEPT_SEQ.load(Acquire);
    let preview_seq = PREVIEW_SEQ.load(Acquire);
    if seq != toast.seen_seq {
        toast.seen_seq = seq;
        toast.seen_preview_seq = preview_seq;
        let qid = ACCEPT_QID.load(Relaxed);
        let meta = ACCEPT_META.load(Relaxed);
        let info = QuestInfo::unpack(qid, meta);
        let target = AREA.load(Relaxed);
        let force_type2 = FORCE_TYPE2.load(Relaxed);
        let verdict = areas::evaluate(info.raw_map, info.area_type, target, force_type2);
        let enabled = ENABLED.load(Relaxed);

        if enabled {
            log_accept_check(info, target, verdict);
            if TOAST_ENABLED.load(Relaxed) {
                toast.show(info, target, verdict);
            }
        } else if DIAG.load(Relaxed) {
            let map = areas::map_index(info.raw_map);
            let name = text::map_name(text::EN, map);
            info!(
                "[quest_area] accepted quest {} ({}, map byte {}, type {}) while plugin disabled",
                info.quest_id, name, info.raw_map, info.area_type
            );
        }
    } else if preview_seq != toast.seen_preview_seq {
        toast.seen_preview_seq = preview_seq;
        if TOAST_ENABLED.load(Relaxed) {
            let base = MAIN_BASE.load(Relaxed);
            let qid = if base != 0 { quest::accepted_quest_id(base) } else { 0 };
            let info = if qid != 0 {
                quest::read_quest_info(base, qid)
            } else {
                None
            }
            .unwrap_or(QuestInfo {
                quest_id: 0,
                raw_map: 1,
                area_type: 0,
            });
            let target = AREA.load(Relaxed);
            let force_type2 = FORCE_TYPE2.load(Relaxed);
            let verdict = areas::evaluate(info.raw_map, info.area_type, target, force_type2);
            toast.show_preview(info, target, verdict);
        }
    } else {
        toast.advance(dt);
    }

    if toast.remaining > 0.0 {
        let want_zh = LANGUAGE.load(Relaxed) as usize == text::ZH;
        let scale_pct = TOAST_SCALE.load(Relaxed);
        toast::draw(toast, io, want_zh, scale_pct);
    }
}

/// 接任务即时检查的 Forge 英文日志（始终英文，与仓库规范一致）。
fn log_accept_check(info: QuestInfo, target: u32, verdict: Verdict) {
    let t = text::TEXTS[text::EN];
    let map = areas::map_index(info.raw_map);
    let name = text::map_name(text::EN, map);
    let time = if areas::is_night(info.raw_map) { t.night } else { t.day };
    let max_opt = map.and_then(areas::area_limit);
    let label = text::verdict_label(t, verdict);
    let detail = text::verdict_detail(t, verdict).unwrap_or("ok");

    match verdict {
        Verdict::Reachable => info!(
            "[quest_area] accept check: quest {} ({} {}, valid 0..={:?}, type {}) -> area {}: {}",
            info.quest_id, name, time, max_opt, info.area_type, target, label
        ),
        Verdict::Caution(_) | Verdict::Skipped(_) => warn!(
            "[quest_area] accept check: quest {} ({} {}, valid 0..={:?}, type {}) -> area {}: {} ({})",
            info.quest_id, name, time, max_opt, info.area_type, target, label, detail
        ),
    }
}

fn save_config() -> bool {
    let settings = config::Settings {
        enabled: ENABLED.load(Relaxed),
        diagnostic: DIAG.load(Relaxed),
        area: AREA.load(Relaxed),
        language: LANGUAGE.load(Relaxed) as usize,
        toast: TOAST_ENABLED.load(Relaxed),
        toast_scale: TOAST_SCALE.load(Relaxed),
    };
    config::save(&settings)
}

#[forge::imgui_render]
fn menu() {
    // 节标题保持 ASCII，与 Forge 菜单里其他插件一致。
    if !forge::imgui::tree_node(c"Quest Start Area") {
        return;
    }
    // 选了中文且字体就位才用中文表；否则（字体缺失 / 图集还没重建）画英文，不出乱码。
    let pushed = LANGUAGE.load(Relaxed) as usize == text::ZH && font::push();
    menu_body(if pushed { text::ZH } else { text::EN });
    font::pop(pushed);
    forge::imgui::tree_pop();
}

fn menu_body(lang: usize) {
    let t = text::TEXTS[lang];

    let mut enabled = ENABLED.load(Relaxed);
    if forge::imgui::checkbox(t.enabled, &mut enabled) {
        ENABLED.store(enabled, Relaxed);
    }
    forge::imgui::same_line(0.0, -1.0);
    let mut chinese = LANGUAGE.load(Relaxed) as usize == text::ZH;
    if forge::imgui::checkbox(t.chinese, &mut chinese) {
        LANGUAGE.store(if chinese { text::ZH } else { text::EN } as u8, Relaxed);
    }
    if chinese && font::missing() {
        forge::imgui::text("Chinese font quest-start-area-cjk.ttf missing; menu shown in English.");
    }

    forge::imgui::text_colored(
        ImVec4 {
            x: 1.0,
            y: 0.78,
            z: 0.3,
            w: 1.0,
        },
        t.warning,
    );
    forge::imgui::text(t.limit);

    let mut area = AREA.load(Relaxed) as i32;
    if slider::int(t.area, &mut area, 0, areas::AREA_MAX as i32) {
        AREA.store(area.clamp(0, areas::AREA_MAX as i32) as u32, Relaxed);
    }

    let mut force = FORCE_TYPE2.load(Relaxed);
    if forge::imgui::checkbox(t.force_type2, &mut force) {
        FORCE_TYPE2.store(force, Relaxed);
    }

    let mut toast_on = TOAST_ENABLED.load(Relaxed);
    if forge::imgui::checkbox(t.toast, &mut toast_on) {
        TOAST_ENABLED.store(toast_on, Relaxed);
    }
    if toast_on {
        let mut toast_scale = TOAST_SCALE.load(Relaxed) as i32;
        if slider::int(t.toast_scale, &mut toast_scale, config::TOAST_SCALE_MIN, config::TOAST_SCALE_MAX) {
            TOAST_SCALE.store(
                toast_scale.clamp(config::TOAST_SCALE_MIN, config::TOAST_SCALE_MAX) as u32,
                Relaxed,
            );
            PREVIEW_SEQ.fetch_add(1, Release);
        }
    }

    let mut diag = DIAG.load(Relaxed);
    if forge::imgui::checkbox(t.diagnostic, &mut diag) {
        DIAG.store(diag, Relaxed);
    }

    // 实时显示当前已接任务的地图范围与所选区域的可达性（仅菜单展开时读取 sQuest）。
    draw_current_quest_status(lang, enabled, AREA.load(Relaxed), force);

    forge::imgui::text(t.slider_hint);
    forge::imgui::text(t.autosave);
}

fn draw_current_quest_status(lang: usize, enabled: bool, target: u32, force_type2: bool) {
    let t = text::TEXTS[lang];
    let base = MAIN_BASE.load(Relaxed);
    if base == 0 {
        return;
    }
    let qid = quest::accepted_quest_id(base);
    if qid == 0 {
        forge::imgui::text(t.no_quest);
        return;
    }
    let Some(info) = quest::read_quest_info(base, qid) else {
        forge::imgui::text(t.quest_pending);
        return;
    };

    let summary = toast::format_map_summary(info, lang);
    let line = format!("{}{}", t.current_quest_prefix, summary);
    forge::imgui::text(&line);

    if !enabled {
        forge::imgui::text(t.disabled_note);
        return;
    }

    let verdict = areas::evaluate(info.raw_map, info.area_type, target, force_type2);
    let (r, g, b) = toast::verdict_rgb(verdict);
    let colon = if lang == text::ZH { "：" } else { ": " };
    let status = match text::verdict_detail(t, verdict) {
        Some(detail) => format!(
            "{}{}{}{} ({})",
            t.toast_area_prefix,
            target,
            colon,
            text::verdict_label(t, verdict),
            detail
        ),
        None => format!(
            "{}{}{}{}",
            t.toast_area_prefix,
            target,
            colon,
            text::verdict_label(t, verdict)
        ),
    };
    if let Ok(cstatus) = CString::new(status.as_str()) {
        forge::imgui::text_colored(
            ImVec4 {
                x: r as f32 / 255.0,
                y: g as f32 / 255.0,
                z: b as f32 / 255.0,
                w: 1.0,
            },
            &cstatus,
        );
    } else {
        forge::imgui::text(&status);
    }
}
