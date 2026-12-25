//! Hyper Parts — MHGU 1.4.0 Forge 插件: 按怪物形态和分组指定任务开局的狞猛部位。
//!
//! 原生选择器 `main+0xCA2B4(this)` 对 2 个分组各选一个 DouMouKaID 写进分组槽
//! `this + 0xCA88 + 20 * group`: 槽为 0(开局或 reset 清空)时先查 `rEmDouMouKaData` 的
//! `BuiFirstRandomFlag`(`ip + 0x24`), 为 0 时跳过 RNG 直接取该组第 0 项, 非 0 时按随机数取模;
//! 槽非 0 则轮换到下一个候选。最后在 `main+0xCA41C/0xCA420` 执行 `ldrb r1, [r0, #4]` / `strb r1, [sb]`。
//!
//! 替换必须发生在随机数已消耗、写槽之前, 因此通过 `forge_hook_create` 在函数内部的
//! `main+0xCA41C` 安装内联挂钩(写入 `ldr pc, [pc, #-4]` + 跳板地址):
//! - 在 MHGURecomp(内置 Forge 2.0.0)中,`forge_patch_create` 会忽略非函数入口的代码补丁,
//!   而 `forge_hook_create` 的 `hook_inside` 会将所在函数 `main+0xCA2B4` 切入解释器/JIT 使跳板生效;
//! - 在 Switch/yuzu Forge 1.4.x/1.5.x/2.0.0 中,`forge_hook_create` 同样向该处写入跳转并刷缓存。
//! `Hook` sret 预留 128 B 静态槽, 同时兼容 1.4.x(64 B)与 1.5.x/2.0.0(24 B)布局。
//! 跳板先做原来的 `ldrb`, 调 [`pick`] 决定写哪个 ID, 再做原来的 `strb` 并跳回 `main+0xCA424`。
//! [`pick`] 与原金手指代码洞(`main+0x13F1F00`, 归档在 `reverse/cheats/`)逐条等价:
//! 只在槽为 0 时介入, 资源候选表里找不到 `id|组|部位` 签名就保留原生结果。不占代码洞, 随机种子消耗与原生一致。
//!
//! 额外校验:
//! - 菜单内基于解包 `rEmDouMouKaData` 生成的 `init_ranks` / `first_random` / `fixed_init`,
//!   当玩家选出不符合原生开局的部位(如轰龙/迅龙/冰牙龙的固定开局被改动, 或金狮子/夜鸟
//!   选了不同位阶的组合)时立即高亮提醒;
//! - 任务内 `choose()` 顺手核对实时资源 `[ip + 0x24]`(`BuiFirstRandomFlag`)与位阶命中情况,
//!   若覆盖了原生固定开局或所选部位不在当前位阶, 通过原子槽通知绘制线程写日志并弹出屏幕提醒。
//!
//! 地址与指令字证据见 ../README.md。
#![no_std]

extern crate alloc;

#[path = "../../../../common/forge/autosave.rs"]
mod autosave;
#[path = "../../../../common/forge/config.rs"]
mod config;
#[path = "../../../../common/forge/menu_font.rs"]
mod font;
#[allow(dead_code)]
#[path = "../../../../common/forge/mem.rs"]
mod mem;
#[path = "../../../../common/forge/plugin_init.rs"]
mod plugin_init;
mod parts;
mod text;

use alloc::string::String;
use core::ffi::{CStr, c_void};
use core::ptr::{addr_of_mut, null_mut, read_unaligned, read_volatile};
use core::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering::{Acquire, Relaxed, Release}};

use forge::imgui;
use forge::log::prelude::*;
use forge::sys::init::PluginInitParams;
use forge::sys::imgui::{
    ImDrawFlags, ImDrawList_AddRectFilled, ImDrawList_AddText_FontPtr, ImFont_CalcTextSizeA, ImGuiChildFlags,
    ImGuiCol, ImGuiComboFlags, ImGuiInputTextFlags, ImGuiSelectableFlags, ImGuiTreeNodeFlags, ImGuiWindowFlags,
    ImVec2, igGetBackgroundDrawList_Nil, igGetFont, igGetIO_Nil, igGetStyle, igPopStyleColor, igPushStyleColor_U32,
};

use parts::{Candidate, FORM_COUNT, FORMS};

/// `forge_hook_create` 返回的 `Hook` 记录静态槽; 128 B 同时覆盖 Forge 1.4.x(64 B)与 1.5.x/2.0.0(24 B)。
const HOOK_RECORD_BYTES: usize = 128;

#[allow(clashing_extern_declarations)]
unsafe extern "C" {
    #[link_name = "forge_hook_create"]
    fn hook_create(
        out: *mut c_void,
        target: *const c_void,
        detour: *const c_void,
        original: *mut *const c_void,
    );
}

/// 被替换的两条指令: `ldrb r1, [r0, #4]` / `strb r1, [sb]`。
const SITE: u32 = 0xCA41C;
/// 跳板执行完原指令后的返回点。
const RESUME: u32 = 0xCA424;
/// `this + 0xB5F0`: 怪物形态(u16, 与 `parts::Form::type_id` 比较)。
const FORM_FIELD: u32 = 0xB5F0;
/// `cEmDouMouKaData + 0x24`: `BuiFirstRandomFlag`(u8, 0 = 开局固定取该组首项, 非 0 = 随机)。
const FIRST_RANDOM_FIELD: u32 = 0x24;
/// 狞猛资源(选择器里的 `ip`)里候选指针数组的偏移; 数量在 `+0x48`(选择器的 `r6`)。
const CANDIDATE_LIST: u32 = 0x54;
/// 候选项 `+4` 起的 3 字节: `id`, `group`, `part`。
const ENTRY_SIGNATURE: u32 = 4;
/// 防御: 资源候选数的上限(实际不超过十几个)。
const MAX_CANDIDATES: u32 = 0x100;

/// 警告文字颜色(ImGui ABGR: 亮琥珀黄, 深色菜单 / 屏幕背景上清晰可读)。
const WARN_COLOR: u32 = 0xFF38_B8FF;
/// 屏幕提醒底色与左边框色。
const TOAST_BG: u32 = 0xD814_1418;
const TOAST_SHADOW: u32 = 0xE600_0000;
/// 屏幕提醒停留时长(秒)。
const TOAST_SECONDS: f32 = 8.0;
/// `已配置形态` 超过该行数后改用固定高度滚动子区域, 避免配置较多时菜单重新变长。
const CONFIGURED_SCROLL_THRESHOLD: usize = 8;
const CONFIGURED_CHILD_HEIGHT: f32 = 200.0;
/// 菜单筛选框文本缓冲长度(字节)。
const FILTER_BUF_LEN: usize = 64;

/// 运行时提醒类型(打包在 `LAST_ALERT` 的 bit 30..31)。
const ALERT_NONE: u32 = 0;
const ALERT_FIXED_OVERRIDE: u32 = 1;
const ALERT_RANK_MISMATCH: u32 = 2;

/// 安装前核对的指令字(覆盖选择器入口 `0xCA2B4` 与内联挂钩点 `0xCA41C` 各前两条指令, 外加跳板及 `BuiFirstRandomFlag` 依赖)。
pub const EVIDENCE: [(u32, u32); 15] = [
    (0xCA2B4, 0xE92D4FF0), // push {r4-r11, lr}               选择器入口 w0
    (0xCA2B8, 0xE24DD044), // sub sp, sp, #0x44               选择器入口 w1
    (0xCA2C4, 0xE7D70000), // ldrb r0, [r7, r0]                r7 = this
    (0xCA2E8, 0xE59C6048), // ldr r6, [ip, #0x48]              r6 = 候选数, ip = 资源
    (0xCA370, 0x078B110A), // streq r1, [fp, sl, lsl #2]
    (0xCA388, 0xE0879100), // add sb, r7, r0, lsl #2           sb = this + 20 * r8 (+0xCA88)
    (0xCA38C, 0xE30C0A88), // movw r0, #0xca88
    (0xCA3D4, 0xE5DC0024), // ldrb r0, [ip, #0x24]             BuiFirstRandomFlag
    (0xCA3D8, 0xE3A04000), // mov r4, #0                       固定时取组内第 0 项
    (0xCA3DC, 0xE3500000), // cmp r0, #0
    (0xCA3E0, 0x0A00000A), // beq #0xca410
    (0xCA414, 0xE59C1054), // ldr r1, [ip, #0x54]              候选指针数组
    (0xCA41C, 0xE5D01004), // ldrb r1, [r0, #4]                被替换
    (0xCA420, 0xE5C91000), // strb r1, [sb]                    被替换
    (0xCA588, 0xE3580002), // cmp r8, #2                       r8 = 分组 0/1
];

const CONFIG: &str = "hyper_parts.ini";
/// 配置数组里形态键的起点: 前面是 `enabled`、`language`。
const FORM_KEYS: usize = 2;
const KEYS: usize = FORM_KEYS + 2 * FORM_COUNT;
/// `language` 的默认值: 中文菜单(字体缺失时自动退回英文)。
const LANGUAGE_DEFAULT: usize = text::ZH;
/// 原金手指 `000-三怪示例`: 雄火龙 头+脚B、雷狼龙 手B+尾、电龙 头+翼B。
const DEFAULTS: [(&str, i32); 6] = [
    ("em002_00_g0", 1), ("em002_00_g1", 3),
    ("em057_00_g0", 2), ("em057_00_g1", 4),
    ("em081_00_g0", 1), ("em081_00_g1", 3),
];

static INSTALLED: AtomicBool = AtomicBool::new(false);
static ENABLED: AtomicBool = AtomicBool::new(true);
/// 菜单语言(`text::EN` / `text::ZH`)。
static LANGUAGE: AtomicU8 = AtomicU8::new(LANGUAGE_DEFAULT as u8);
/// 跳板的返回地址 `main + RESUME`; 跳板经 PC 相对地址读取。
static RETURN_TO: AtomicU32 = AtomicU32::new(0);
/// `forge_hook_create` 写回的 hook 记录, 仅在初始化时写入。
static mut HOOK_RECORD: [u32; HOOK_RECORD_BYTES / 4] = [0; HOOK_RECORD_BYTES / 4];
/// 下标 `2 * 形态 + 分组`; 0 = 原生, 否则是该组的 DouMouKaID。
static SELECTION: [AtomicU8; 2 * FORM_COUNT] = [const { AtomicU8::new(0) }; 2 * FORM_COUNT];
/// 本次运行中实际替换的次数(菜单显示, 用于实机核对)。
static APPLIED: AtomicU32 = AtomicU32::new(0);
/// 当前菜单里选中编辑的怪物形态下标(`0..FORM_COUNT`)。
static SELECTED_FORM: AtomicU8 = AtomicU8::new(0);
/// 本次运行最近一次在选择器里见到的狞猛怪物形态下标(`u8::MAX` = 尚未见到)。
static LAST_SEEN_FORM: AtomicU8 = AtomicU8::new(u8::MAX);
/// 菜单怪物筛选输入框缓冲(只在 ImGui 绘制线程访问)。
static mut FILTER_BUF: [u8; FILTER_BUF_LEN] = [0; FILTER_BUF_LEN];
/// 按分组保存最近一次运行时提醒(单字打包, 无锁无竞态), 供绘制线程弹出提醒与写日志。
static LAST_ALERT: [AtomicU32; 2] = [AtomicU32::new(0), AtomicU32::new(0)];
static ALERT_SEQ: [AtomicU32; 2] = [AtomicU32::new(0), AtomicU32::new(0)];

/// 单个形态的静态校验结果(菜单与 INI 加载复用)。
#[derive(Clone, Copy, PartialEq, Eq)]
struct FormWarning {
    /// 组 0 / 组 1 选了原生开局不可能出现的候选(`init_ranks == 0`)。
    non_init: [bool; 2],
    /// 组 0 与组 1 均已选且各自可开局, 但属于不同位阶(上位 vs G 位), 无法同局生效。
    rank_conflict: bool,
}

impl FormWarning {
    const fn any(self) -> bool {
        self.non_init[0] || self.non_init[1] || self.rank_conflict
    }
}

/// 绘制线程私有的屏幕提醒状态(只在 `tick` 访问)。
struct ToastState {
    seen_seq: [u32; 2],
    packed: [u32; 2],
    remaining: [f32; 2],
}

static mut TOAST: ToastState = ToastState {
    seen_seq: [0; 2],
    packed: [0; 2],
    remaining: [0.0; 2],
};

// 进入时: r0 = 候选项, r6 = 候选数, r7 = this, r8 = 分组, sb = 分组槽, ip = 资源, sp 8 字节对齐。
// 除 r1(= 写进槽的 ID, 原代码随后会用到)外, 返回时所有通用寄存器与 NZCVQ 标志不变; 不碰 VFP。
core::arch::global_asm!(
    ".pushsection .text.hyper_parts_trampoline, \"ax\", %progbits",
    ".arm",
    ".balign 4",
    ".global hyper_parts_trampoline",
    ".hidden hyper_parts_trampoline",
    ".type hyper_parts_trampoline, %function",
    "hyper_parts_trampoline:",
    "    ldrb r1, [r0, #4]",              // 原 main+0xCA41C
    "    sub sp, sp, #8",                 // [sp] = 返回地址, [sp + 4] = 对齐
    "    push {{r0, r2, r3, r12, lr}}",
    "    mrs r0, apsr",
    "    push {{r0}}",
    "    push {{r6, r8}}",                // pick 的第 5、6 个参数: 候选数, 分组
    "    mov r0, r9",
    "    mov r2, r7",
    "    mov r3, r12",
    "    bl {pick}",                      // r1 仍是原生 ID
    "    mov r1, r0",
    "    ldr r0, 3f",
    "2:  add r0, pc, r0",
    "    ldr r0, [r0]",
    "    str r0, [sp, #32]",
    "    add sp, sp, #8",
    "    pop {{r0}}",
    "    msr APSR_nzcvq, r0",
    "    pop {{r0, r2, r3, r12, lr}}",
    "    strb r1, [r9]",                  // 原 main+0xCA420
    "    ldr pc, [sp], #8",               // -> main+0xCA424
    "3:  .word {ret} - (2b + 8)",
    ".size hyper_parts_trampoline, . - hyper_parts_trampoline",
    ".popsection",
    pick = sym pick,
    ret = sym RETURN_TO,
);

unsafe extern "C" {
    fn hyper_parts_trampoline();
}

/// 插件 romfs 里的中文菜单字体(`scripts/build_menu_font.py` 生成)。
const FONT_PATH: &core::ffi::CStr = c"app:/nativeNX/hyper_parts/hyper-parts-cjk.ttf";

/// Forge 加载器在 ImGui 初始化后回调这里(`forge_onImGuiInit`); 用来装中文菜单字体。
#[unsafe(no_mangle)]
pub extern "C" fn forge_onImGuiInit(ctx: *mut core::ffi::c_void, _alloc: *mut core::ffi::c_void, _free: *mut core::ffi::c_void) {
    font::init(ctx, FONT_PATH, "hyper_parts");
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn forge_onLoad(params: *mut PluginInitParams) {
    unsafe { plugin_init::on_load(params, "Hyper Parts") };
}

#[unsafe(no_mangle)]
pub extern "C" fn forge_onInit() {
    let _ = forge::log::init();
    let base = forge::mem::text_addr();
    if base == 0 || base & 3 != 0 {
        error!("[hyper_parts] invalid main text base {:08x}; not installed", base);
        return;
    }
    for (offset, word) in EVIDENCE {
        let Some(addr) = base.checked_add(offset) else {
            return;
        };
        if !mem::mapped_integer(addr, 4, false) {
            error!("[hyper_parts] main+{:#x} unmapped; not installed", offset);
            return;
        }
        let found = unsafe { read_volatile(addr as *const u32) };
        if found != word {
            error!(
                "[hyper_parts] main+{:#x} is {:08x}, expected {:08x}; not installed (old hyper cheat active?)",
                offset, found, word
            );
            return;
        }
    }
    load_config();
    RETURN_TO.store(base + RESUME, Relaxed);
    let target = hyper_parts_trampoline as *const () as usize as u32;
    let mut original: *const c_void = core::ptr::null();
    unsafe {
        hook_create(
            addr_of_mut!(HOOK_RECORD).cast(),
            (base + SITE) as *const c_void,
            target as *const c_void,
            &mut original,
        );
    }
    let patched_w0 = unsafe { read_volatile((base + SITE) as *const u32) };
    let patched_w1 = unsafe { read_volatile((base + SITE + 4) as *const u32) };
    if original.is_null() || patched_w0 != 0xE51F_F004 || patched_w1 != target {
        error!(
            "[hyper_parts] hook at main+{:#x} failed (orig={:p}, words={:08x}/{:08x}); not installed",
            SITE, original, patched_w0, patched_w1
        );
        return;
    }
    INSTALLED.store(true, Relaxed);
    AUTOSAVE.synced(settings_print());
    let configured = SELECTION.iter().filter(|s| s.load(Relaxed) != 0).count();
    info!(
        "[hyper_parts] loaded at {:08x}, hook main+{:#x} -> {:08x} (orig {:p}), {} groups configured",
        base, SITE, target, original, configured
    );
}

const fn pack_alert(reason: u32, form_index: usize, group: usize, chosen: u8, native: u8) -> u32 {
    ((reason & 0x3) << 30)
        | (((group as u32) & 0x1) << 29)
        | (((form_index as u32) & 0xFF) << 16)
        | ((chosen as u32) << 8)
        | native as u32
}

const fn unpack_alert(packed: u32) -> (u32, usize, usize, u8, u8) {
    (
        (packed >> 30) & 0x3,
        ((packed >> 16) & 0xFF) as usize,
        ((packed >> 29) & 0x1) as usize,
        ((packed >> 8) & 0xFF) as u8,
        (packed & 0xFF) as u8,
    )
}

fn push_alert(reason: u32, form_index: usize, group: usize, chosen: u8, native: u8) {
    if group < 2 {
        LAST_ALERT[group].store(pack_alert(reason, form_index, group, chosen, native), Release);
        ALERT_SEQ[group].fetch_add(1, Release);
    }
}

/// 跳板调用: 返回写进分组槽的 ID。只用整数寄存器, 不加锁、不写文件。
extern "C" fn pick(slot: u32, native: u32, this: u32, resource: u32, count: u32, group: u32) -> u32 {
    match choose(slot, native, this, resource, count, group) {
        Some(id) => {
            APPLIED.fetch_add(1, Relaxed);
            id as u32
        }
        None => native,
    }
}

/// 与原代码洞相同的判断。读的地址都是同一次选择器调用里原代码读过的:
/// 槽(`main+0xCA394`)、`BuiFirstRandomFlag`(`main+0xCA3D4`, `resource + 0x24`)、
/// 候选数组与候选项(`main+0xCA414/0xCA418`); `this + 0xB5F0` 在 `this` 对象内。
fn choose(slot: u32, native: u32, this: u32, resource: u32, count: u32, group: u32) -> Option<u8> {
    if !ENABLED.load(Relaxed) || group > 1 {
        return None;
    }
    if !mem::mapped_integer(slot, 1, false)
        || !mem::mapped_integer(this.wrapping_add(FORM_FIELD), 2, false)
        || !mem::mapped_integer(resource.wrapping_add(FIRST_RANDOM_FIELD), CANDIDATE_LIST + 4 - FIRST_RANDOM_FIELD, false)
    {
        return None;
    }
    // 非 0 = 战斗中的轮换, 保持原生。
    if unsafe { read_volatile(slot as *const u8) } != 0 {
        return None;
    }
    let type_id = unsafe { read_volatile(this.wrapping_add(FORM_FIELD) as *const u16) };
    let index = FORMS.iter().position(|form| form.type_id == type_id)?;
    LAST_SEEN_FORM.store(index as u8, Relaxed);
    let group = group as usize;
    let id = SELECTION.get(2 * index + group)?.load(Relaxed);
    if id == 0 {
        return None;
    }
    let part = candidate(FORMS.get(index)?.groups.get(group)?, id)?.part;
    let signature = (part as u32) << 16 | (group as u32) << 8 | id as u32;
    let list = unsafe { read_volatile(resource.wrapping_add(CANDIDATE_LIST) as *const u32) };
    let n = count.min(MAX_CANDIDATES);
    if list == 0 || list & 3 != 0 || n == 0 || !mem::mapped_integer(list, 4 * n, false) {
        return None;
    }
    for k in 0..n {
        let entry = unsafe { read_volatile(list.wrapping_add(4 * k) as *const u32) };
        if entry == 0 || !mem::mapped_integer(entry.wrapping_add(ENTRY_SIGNATURE), 4, false) {
            continue;
        }
        let word = unsafe { read_unaligned(entry.wrapping_add(ENTRY_SIGNATURE) as *const u32) };
        if word & 0x00FF_FFFF == signature {
            let first_random = unsafe { read_volatile(resource.wrapping_add(FIRST_RANDOM_FIELD) as *const u8) };
            if first_random == 0 && (id as u32) != native {
                push_alert(ALERT_FIXED_OVERRIDE, index, group, id, native as u8);
            }
            return Some(id);
        }
    }
    push_alert(ALERT_RANK_MISMATCH, index, group, id, native as u8);
    None
}

fn candidate(group: &[Candidate], id: u8) -> Option<&Candidate> {
    group.iter().find(|c| c.id == id)
}

fn form_selection(index: usize) -> [u8; 2] {
    [
        SELECTION[2 * index].load(Relaxed),
        SELECTION[2 * index + 1].load(Relaxed),
    ]
}

fn check_form(form: &parts::Form, sel: [u8; 2]) -> FormWarning {
    let mut non_init = [false; 2];
    let mut init_masks = [0u8; 2];
    for g in 0..2 {
        if sel[g] != 0 {
            if let Some(c) = candidate(form.groups[g], sel[g]) {
                if c.init_ranks == 0 {
                    non_init[g] = true;
                } else {
                    init_masks[g] = c.init_ranks;
                }
            }
        }
    }
    let rank_conflict =
        sel[0] != 0 && sel[1] != 0 && !non_init[0] && !non_init[1] && (init_masks[0] & init_masks[1]) == 0;
    FormWarning { non_init, rank_conflict }
}

fn invalid_form_count() -> usize {
    FORMS.iter().enumerate().filter(|(i, f)| check_form(f, form_selection(*i)).any()).count()
}

fn reset_invalid_selections() {
    for (index, form) in FORMS.iter().enumerate() {
        let warn = check_form(form, form_selection(index));
        if warn.rank_conflict {
            SELECTION[2 * index].store(0, Relaxed);
            SELECTION[2 * index + 1].store(0, Relaxed);
            continue;
        }
        for g in 0..2 {
            if warn.non_init[g] {
                SELECTION[2 * index + g].store(0, Relaxed);
            }
        }
    }
}

fn load_config() {
    let mut entries: [config::Entry; KEYS] = [("enabled", 1); KEYS];
    entries[1] = ("language", LANGUAGE_DEFAULT as i32);
    for (index, form) in FORMS.iter().enumerate() {
        for group in 0..2 {
            let key = form.keys[group];
            let value = DEFAULTS.iter().find(|d| d.0 == key).map_or(0, |d| d.1);
            entries[FORM_KEYS + 2 * index + group] = (key, value);
        }
    }
    let values = config::load(CONFIG, entries);
    ENABLED.store(values[0].1 != 0, Relaxed);
    let language = match values[1].1 {
        0 => text::EN,
        1 => text::ZH,
        other => {
            warn!("[hyper_parts] language = {} unknown (0 = English, 1 = Chinese); using default", other);
            LANGUAGE_DEFAULT
        }
    };
    LANGUAGE.store(language as u8, Relaxed);
    for (index, form) in FORMS.iter().enumerate() {
        for group in 0..2 {
            let (key, value) = values[FORM_KEYS + 2 * index + group];
            let valid = value == 0
                || u8::try_from(value).ok().and_then(|id| candidate(form.groups[group], id)).is_some();
            if !valid {
                warn!("[hyper_parts] {} = {} is not a candidate of this group; using native", key, value);
            }
            SELECTION[2 * index + group].store(if valid { value as u8 } else { 0 }, Relaxed);
        }
        let sel = form_selection(index);
        let warning = check_form(form, sel);
        for g in 0..2 {
            if warning.non_init[g] {
                warn!(
                    "[hyper_parts] {} = {} is non-vanilla at quest start (vanilla fixed to ID {})",
                    form.keys[g], sel[g], form.fixed_init[g]
                );
            }
        }
        if warning.rank_conflict {
            warn!(
                "[hyper_parts] {} = {} and {} = {} belong to different ranks (HR vs G)",
                form.keys[0], sel[0], form.keys[1], sel[1]
            );
        }
    }
    let initial = FORMS
        .iter()
        .enumerate()
        .find(|(i, f)| check_form(f, form_selection(*i)).any())
        .or_else(|| {
            FORMS.iter().enumerate().find(|(i, _)| {
                let s = form_selection(*i);
                s[0] != 0 || s[1] != 0
            })
        })
        .map_or(0, |(i, _)| i);
    SELECTED_FORM.store(initial as u8, Relaxed);
}

/// 设置改动后自动写盘(见 `common/forge/autosave.rs`)。
static AUTOSAVE: autosave::Autosave = autosave::Autosave::new();

/// 写进配置文件的那些值的指纹。
fn settings_print() -> u32 {
    autosave::fingerprint(
        [ENABLED.load(Relaxed) as i32, LANGUAGE.load(Relaxed) as i32]
            .into_iter()
            .chain(SELECTION.iter().map(|s| s.load(Relaxed) as i32)),
    )
}

fn part_short(form: &parts::Form, group: usize, id: u8, lang: usize) -> String {
    match candidate(form.groups[group], id) {
        Some(c) => alloc::format!("{}: {}", c.id, c.short_names[lang]),
        None => alloc::format!("ID {}", id),
    }
}

fn format_alert(packed: u32, lang: usize) -> Option<String> {
    let (reason, form_index, group, chosen, native) = unpack_alert(packed);
    if reason == ALERT_NONE || group > 1 {
        return None;
    }
    let form = FORMS.get(form_index)?;
    let t = text::TEXTS[lang];
    let mon = form.names[lang];
    let chosen_s = part_short(form, group, chosen, lang);
    let native_s = part_short(form, group, native, lang);
    match reason {
        ALERT_FIXED_OVERRIDE => Some(alloc::format!(
            "{}{}{}{}{}{}{}{}{}",
            t.toast_prefix, mon, t.toast_group, group, t.toast_fixed_mid, native_s,
            t.toast_fixed_arrow, chosen_s, t.toast_fixed_suffix,
        )),
        ALERT_RANK_MISMATCH => Some(alloc::format!(
            "{}{}{}{}{}{}{}{}{}",
            t.toast_prefix, mon, t.toast_group, group, t.toast_rank_mid, chosen_s,
            t.toast_rank_arrow, native_s, t.toast_rank_suffix,
        )),
        _ => None,
    }
}

/// 每帧(绘制线程): 设置改过且静置后写一次盘; 有运行时非原生初始值提醒时在屏幕上方画短时横幅。
/// 不读游戏内存。
#[forge::imgui_free_render]
fn tick() {
    AUTOSAVE.tick(settings_print(), save_config);
    let toast = unsafe { &mut *addr_of_mut!(TOAST) };
    let io = unsafe { igGetIO_Nil() };
    let dt = if !io.is_null() {
        let d = unsafe { (*io).DeltaTime };
        if d.is_finite() && d > 0.0 && d <= 0.25 { d } else { 1.0 / 30.0 }
    } else {
        1.0 / 30.0
    };
    let mut active = false;
    for g in 0..2 {
        let seq = ALERT_SEQ[g].load(Acquire);
        if seq != toast.seen_seq[g] {
            toast.seen_seq[g] = seq;
            let packed = LAST_ALERT[g].load(Acquire);
            toast.packed[g] = packed;
            toast.remaining[g] = TOAST_SECONDS;
            if let Some(msg) = format_alert(packed, text::EN) {
                warn!("{}", msg);
            }
        } else if toast.remaining[g] > 0.0 {
            toast.remaining[g] = (toast.remaining[g] - dt).max(0.0);
        }
        if toast.remaining[g] > 0.0 {
            active = true;
        }
    }
    if active {
        draw_toast(toast, io);
    }
}

fn draw_toast(toast: &ToastState, io: *mut forge::sys::imgui::ImGuiIO) {
    if io.is_null() {
        return;
    }
    let (screen_w, screen_h) = unsafe { ((*io).DisplaySize.x, (*io).DisplaySize.y) };
    if !(screen_w >= 1.0 && screen_h >= 1.0) {
        return;
    }
    let list = unsafe { igGetBackgroundDrawList_Nil() };
    if list.is_null() {
        return;
    }
    let pushed = LANGUAGE.load(Relaxed) as usize == text::ZH && font::push();
    let lang = if pushed { text::ZH } else { text::EN };
    let font_ptr = unsafe { igGetFont() };
    let style = unsafe { igGetStyle() };
    let px = if !style.is_null() {
        let s = unsafe { (*style).FontSizeBase };
        if s > 0.0 { s } else { 15.0 }
    } else {
        15.0
    };
    if !font_ptr.is_null() {
        let mut lines: [Option<String>; 2] = [None, None];
        let mut count = 0usize;
        let mut max_w = 0.0f32;
        for g in 0..2 {
            if toast.remaining[g] > 0.0 {
                if let Some(line) = format_alert(toast.packed[g], lang) {
                    let r = line.as_bytes().as_ptr_range();
                    let sz = unsafe {
                        ImFont_CalcTextSizeA(font_ptr, px, f32::MAX, 0.0, r.start.cast(), r.end.cast(), null_mut())
                    };
                    if sz.x.is_finite() && sz.x > max_w {
                        max_w = sz.x;
                    }
                    lines[count] = Some(line);
                    count += 1;
                }
            }
        }
        if count > 0 {
            let pad_x = 12.0f32;
            let pad_y = 8.0f32;
            let gap = 4.0f32;
            let bar_w = 4.0f32;
            let box_w = (max_w + pad_x * 2.0 + bar_w).min(screen_w - 16.0);
            let box_h = pad_y * 2.0 + px * (count as f32) + gap * ((count - 1) as f32);
            let x0 = ((screen_w - box_w) * 0.5).max(8.0);
            let y0 = 24.0f32;
            unsafe {
                ImDrawList_AddRectFilled(
                    list,
                    ImVec2 { x: x0, y: y0 },
                    ImVec2 { x: x0 + box_w, y: y0 + box_h },
                    TOAST_BG,
                    4.0,
                    ImDrawFlags::None,
                );
                ImDrawList_AddRectFilled(
                    list,
                    ImVec2 { x: x0, y: y0 },
                    ImVec2 { x: x0 + bar_w, y: y0 + box_h },
                    WARN_COLOR,
                    0.0,
                    ImDrawFlags::None,
                );
            }
            for (row, line) in lines.iter().flatten().enumerate() {
                let tx = x0 + bar_w + pad_x;
                let ty = y0 + pad_y + (row as f32) * (px + gap);
                let r = line.as_bytes().as_ptr_range();
                unsafe {
                    ImDrawList_AddText_FontPtr(
                        list,
                        font_ptr,
                        px,
                        ImVec2 { x: tx + 1.0, y: ty + 1.0 },
                        TOAST_SHADOW,
                        r.start.cast(),
                        r.end.cast(),
                        0.0,
                        core::ptr::null(),
                    );
                    ImDrawList_AddText_FontPtr(
                        list,
                        font_ptr,
                        px,
                        ImVec2 { x: tx, y: ty },
                        WARN_COLOR,
                        r.start.cast(),
                        r.end.cast(),
                        0.0,
                        core::ptr::null(),
                    );
                }
            }
        }
    }
    font::pop(pushed);
}

fn save_config() -> bool {
    let mut entries: [config::Entry; KEYS] = [("enabled", ENABLED.load(Relaxed) as i32); KEYS];
    entries[1] = ("language", LANGUAGE.load(Relaxed) as i32);
    for (index, form) in FORMS.iter().enumerate() {
        for group in 0..2 {
            entries[FORM_KEYS + 2 * index + group] =
                (form.keys[group], SELECTION[2 * index + group].load(Relaxed) as i32);
        }
    }
    config::save(CONFIG, &entries)
}

fn warn_text(s: &str) {
    unsafe { igPushStyleColor_U32(ImGuiCol::Text, WARN_COLOR) };
    imgui::text(s);
    unsafe { igPopStyleColor(1) };
}

fn form_state(form: &parts::Form, sel: [u8; 2]) -> (FormWarning, bool, usize) {
    let warning = check_form(form, sel);
    let configured = sel[0] != 0 || sel[1] != 0;
    let state = if warning.any() { 2 } else if configured { 1 } else { 0 };
    (warning, configured, state)
}

/// 在栈缓冲里构造以 `\0` 结尾、无 panic 的 `CStr`(按 UTF-8 字符边界截断, 内嵌 NUL 替换为 `?`)。
fn stack_cstr<'a>(buf: &'a mut [u8], content: &str) -> &'a CStr {
    let bytes = content.as_bytes();
    let cap = buf.len().saturating_sub(1);
    let mut end = bytes.len().min(cap);
    while end > 0 && !content.is_char_boundary(end) {
        end -= 1;
    }
    let mut i = 0;
    while i < end {
        buf[i] = if bytes[i] == 0 { b'?' } else { bytes[i] };
        i += 1;
    }
    buf[end] = 0;
    CStr::from_bytes_until_nul(&buf[..=end]).unwrap_or(c"")
}

/// 去掉标题里的 `###id` 后缀供 `begin_combo` 预览显示(ImGui `BeginCombo` 不会自动隐藏 `preview_value` 里的 `###`)。
fn preview_cstr<'a>(buf: &'a mut [u8], title: &CStr) -> &'a CStr {
    let visible = title
        .to_str()
        .ok()
        .map_or("", |s| s.split("###").next().unwrap_or(s));
    stack_cstr(buf, visible)
}

fn cbuf_str(buf: &[u8]) -> &str {
    let nul = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    core::str::from_utf8(&buf[..nul]).unwrap_or("")
}

fn contains_ascii_ci(haystack: &str, needle: &str) -> bool {
    let h = haystack.as_bytes();
    let n = needle.as_bytes();
    if n.is_empty() {
        return true;
    }
    if n.len() > h.len() {
        return false;
    }
    let mut i = 0;
    let limit = h.len() - n.len();
    while i <= limit {
        let mut matched = true;
        let mut j = 0;
        while j < n.len() {
            if !h[i + j].eq_ignore_ascii_case(&n[j]) {
                matched = false;
                break;
            }
            j += 1;
        }
        if matched {
            return true;
        }
        i += 1;
    }
    false
}

/// 空白分词匹配: ASCII 词匹配 `emXXX_YY`/英文名/全拼/拼音首字母(忽略大小写), 非 ASCII 词匹配中文怪名。
fn matches_filter(form: &parts::Form, query: &str) -> bool {
    let q = query.trim();
    if q.is_empty() {
        return true;
    }
    for token in q.split_whitespace() {
        let hit = if token.is_ascii() {
            contains_ascii_ci(form.search, token)
        } else {
            form.names[text::ZH].contains(token)
        };
        if !hit {
            return false;
        }
    }
    true
}

fn select_form(index: usize) {
    if index < FORM_COUNT {
        SELECTED_FORM.store(index as u8, Relaxed);
        let filter_buf = unsafe { &mut *addr_of_mut!(FILTER_BUF) };
        filter_buf[0] = 0;
    }
}

#[forge::imgui_render]
fn menu() {
    // 节标题保持 ASCII, 与 Forge 菜单里其他插件一致。
    if !imgui::tree_node(c"Hyper Parts") {
        return;
    }
    // 选了中文且字体就位才用中文表; 否则(字体缺失 / 图集还没重建)画英文, 不出乱码。
    let pushed = LANGUAGE.load(Relaxed) as usize == text::ZH && font::push();
    menu_body(if pushed { text::ZH } else { text::EN });
    font::pop(pushed);
    imgui::tree_pop();
}

fn menu_body(lang: usize) {
    let t = text::TEXTS[lang];
    if !INSTALLED.load(Relaxed) {
        imgui::text(t.not_installed);
        return;
    }
    let mut enabled = ENABLED.load(Relaxed);
    if imgui::checkbox(t.enabled, &mut enabled) {
        ENABLED.store(enabled, Relaxed);
    }
    imgui::same_line(0.0, -1.0);
    let mut chinese = LANGUAGE.load(Relaxed) as usize == text::ZH;
    if imgui::checkbox(t.chinese, &mut chinese) {
        LANGUAGE.store(if chinese { text::ZH } else { text::EN } as u8, Relaxed);
    }
    if chinese && font::missing() {
        imgui::text("Chinese font hyper-parts-cjk.ttf missing; menu shown in English.");
    }
    imgui::text(t.hint);
    imgui::text(t.sides);
    imgui::text(&alloc::format!("{}{}", t.applied, APPLIED.load(Relaxed)));
    let seen = LAST_SEEN_FORM.load(Relaxed) as usize;
    if seen < FORM_COUNT {
        imgui::same_line(0.0, 12.0);
        let mut seen_buf = [0u8; 96];
        let seen_label = stack_cstr(
            &mut seen_buf,
            &alloc::format!("{}{}###hp_jump_seen", t.last_seen_prefix, FORMS[seen].names[lang]),
        );
        if imgui::small_button(seen_label) {
            select_form(seen);
        }
    }
    if imgui::button(t.all_native, ImVec2 { x: 0.0, y: 0.0 }) {
        SELECTION.iter().for_each(|s| s.store(0, Relaxed));
    }
    let bad_forms = invalid_form_count();
    if bad_forms > 0 {
        imgui::same_line(0.0, -1.0);
        if imgui::button(t.reset_invalid, ImVec2 { x: 0.0, y: 0.0 }) {
            reset_invalid_selections();
        }
    }
    imgui::same_line(0.0, -1.0);
    imgui::text(t.autosave);
    let bad_forms = invalid_form_count();
    if bad_forms > 0 {
        warn_text(&alloc::format!("{}{}{}", t.menu_warn_prefix, bad_forms, t.menu_warn_suffix));
    }

    imgui::separator();
    draw_monster_editor(lang);
    imgui::separator();
    draw_configured_forms(lang);
}

fn text_width(s: &str) -> f32 {
    let w = imgui::calc_text_size(s, true, -1.0).x;
    if w.is_finite() && w > 0.0 { w } else { 0.0 }
}

fn cstr_text_width(s: &CStr) -> f32 {
    s.to_str().map_or(0.0, text_width)
}

/// 按给定最长文本像素宽度算出刚好容纳文本与右侧下拉箭头的 ImGui Combo 宽度。
fn combo_width_for_text(max_text_w: f32) -> f32 {
    let style = unsafe { igGetStyle() };
    let (pad_x, inner_x) = if !style.is_null() {
        unsafe { ((*style).FramePadding.x, (*style).ItemInnerSpacing.x) }
    } else {
        (4.0, 4.0)
    };
    let arrow_w = imgui::get_frame_height();
    let w = max_text_w + pad_x * 2.0 + arrow_w + inner_x;
    if w.is_finite() && w > 0.0 { w } else { 220.0 }
}

fn filter_input_width(lang: usize) -> f32 {
    let style = unsafe { igGetStyle() };
    let pad_x = if !style.is_null() { unsafe { (*style).FramePadding.x } } else { 4.0 };
    let hint_w = cstr_text_width(text::TEXTS[lang].filter_hint);
    let w = (hint_w + pad_x * 2.0 + 20.0).max(140.0);
    if w.is_finite() { w } else { 160.0 }
}

/// 怪物下拉框宽度: 取全部形态最长标题(含 `[!] ` 前缀)与无匹配提示中的最大值, 筛选时宽度不跳动。
fn monster_combo_width(lang: usize) -> f32 {
    let mut max_w = cstr_text_width(text::TEXTS[lang].no_match);
    for form in &FORMS {
        let w = cstr_text_width(form.titles[lang][2]);
        if w > max_w {
            max_w = w;
        }
    }
    combo_width_for_text(max_w)
}

/// 狞猛部位下拉框宽度: 由当前怪物两组候选(含「原生（随机）」)里最长的文本决定, 两组对齐且不截断。
fn form_parts_combo_width(form: &parts::Form, lang: usize) -> f32 {
    let mut max_w = cstr_text_width(text::TEXTS[lang].native);
    for group in 0..2 {
        for c in form.groups[group] {
            let w = cstr_text_width(c.labels[lang]);
            if w > max_w {
                max_w = w;
            }
        }
    }
    combo_width_for_text(max_w)
}

fn draw_monster_editor(lang: usize) {
    let t = text::TEXTS[lang];
    let filter_buf = unsafe { &mut *addr_of_mut!(FILTER_BUF) };
    filter_buf[FILTER_BUF_LEN - 1] = 0;

    // 同一行: 左侧筛选输入框, 右侧怪物下拉框(无 <> 按钮), 筛选非空时再于最右显示计数与清除按钮。
    imgui::set_next_item_width(filter_input_width(lang));
    imgui::input_text_with_hint(t.filter_label, t.filter_hint, filter_buf, ImGuiInputTextFlags::None);

    let mut matches = [0usize; FORM_COUNT];
    let mut match_count = 0usize;
    let query = cbuf_str(filter_buf).trim();
    let has_filter = !query.is_empty();
    if has_filter {
        for (index, form) in FORMS.iter().enumerate() {
            if matches_filter(form, query) {
                matches[match_count] = index;
                match_count += 1;
            }
        }
    } else {
        match_count = FORM_COUNT;
        for i in 0..FORM_COUNT {
            matches[i] = i;
        }
    }

    imgui::same_line(0.0, 12.0);
    let combo_w = monster_combo_width(lang);
    let mut selected = SELECTED_FORM.load(Relaxed) as usize;
    if match_count == 0 {
        imgui::begin_disabled(true);
        imgui::set_next_item_width(combo_w);
        if imgui::begin_combo(t.monster, t.no_match, ImGuiComboFlags::HeightLarge) {
            imgui::end_combo();
        }
        imgui::end_disabled();
    } else {
        let match_pos = matches[..match_count].iter().position(|&i| i == selected).unwrap_or(0);
        selected = matches[match_pos];
        SELECTED_FORM.store(selected as u8, Relaxed);

        let (_, _, cur_state) = form_state(&FORMS[selected], form_selection(selected));
        let mut preview_buf = [0u8; 96];
        let preview = preview_cstr(&mut preview_buf, FORMS[selected].titles[lang][cur_state]);
        imgui::set_next_item_width(combo_w);
        if imgui::begin_combo(t.monster, preview, ImGuiComboFlags::HeightLarge) {
            for &idx in &matches[..match_count] {
                let form = &FORMS[idx];
                let (_, _, state) = form_state(form, form_selection(idx));
                let is_selected = idx == selected;
                if state == 2 {
                    unsafe { igPushStyleColor_U32(ImGuiCol::Text, WARN_COLOR) };
                }
                let clicked = imgui::selectable(
                    form.titles[lang][state],
                    is_selected,
                    ImGuiSelectableFlags::None,
                    ImVec2 { x: 0.0, y: 0.0 },
                );
                if state == 2 {
                    unsafe { igPopStyleColor(1) };
                }
                if clicked {
                    selected = idx;
                    SELECTED_FORM.store(idx as u8, Relaxed);
                }
                if is_selected {
                    imgui::set_item_default_focus();
                }
            }
            imgui::end_combo();
        }
    }

    if has_filter {
        imgui::same_line(0.0, 8.0);
        imgui::text(&alloc::format!("{}/{}", match_count, FORM_COUNT));
        imgui::same_line(0.0, 6.0);
        if imgui::small_button(t.filter_clear) {
            filter_buf[0] = 0;
        }
    }

    if match_count == 0 {
        return;
    }

    let form = &FORMS[selected];
    let sel = form_selection(selected);
    let (warning, configured, _) = form_state(form, sel);
    if !form.first_random {
        let g0 = part_short(form, 0, form.fixed_init[0], lang);
        let g1 = part_short(form, 1, form.fixed_init[1], lang);
        imgui::text(&alloc::format!("{}{}{}{}", t.fixed_info_prefix, g0, t.fixed_info_mid, g1));
    }
    let parts_w = form_parts_combo_width(form, lang);
    for group in 0..2 {
        group_combo(form, &SELECTION[2 * selected + group], group, lang, parts_w);
        if warning.non_init[group] {
            let fixed = part_short(form, group, form.fixed_init[group], lang);
            let chosen = part_short(form, group, sel[group], lang);
            warn_text(&alloc::format!(
                "{}{}{}{}{}",
                t.warn_non_init_prefix, fixed, t.warn_non_init_mid, chosen, t.warn_non_init_suffix,
            ));
        }
    }
    if warning.rank_conflict {
        warn_text(t.warn_rank_conflict);
    }
    if configured && imgui::button(t.reset_current, ImVec2 { x: 0.0, y: 0.0 }) {
        SELECTION[2 * selected].store(0, Relaxed);
        SELECTION[2 * selected + 1].store(0, Relaxed);
    }
}

fn draw_configured_forms(lang: usize) {
    let t = text::TEXTS[lang];
    let mut configured_count = 0usize;
    let mut bad_forms = 0usize;
    for (index, form) in FORMS.iter().enumerate() {
        let (warning, configured, _) = form_state(form, form_selection(index));
        if configured {
            configured_count += 1;
        }
        if warning.any() {
            bad_forms += 1;
        }
    }
    let mut header_buf = [0u8; 96];
    let header_str = if bad_forms > 0 {
        alloc::format!(
            "{} ({}/{}, [!] {})###hp_configured",
            t.configured_header, configured_count, FORM_COUNT, bad_forms
        )
    } else {
        alloc::format!("{} ({}/{})###hp_configured", t.configured_header, configured_count, FORM_COUNT)
    };
    let header = stack_cstr(&mut header_buf, &header_str);
    if bad_forms > 0 {
        unsafe { igPushStyleColor_U32(ImGuiCol::Text, WARN_COLOR) };
    }
    let open = imgui::tree_node_ex(header, ImGuiTreeNodeFlags::DefaultOpen);
    if bad_forms > 0 {
        unsafe { igPopStyleColor(1) };
    }
    if !open {
        return;
    }
    if configured_count == 0 {
        imgui::text(t.none_configured);
    } else if configured_count > CONFIGURED_SCROLL_THRESHOLD {
        if imgui::begin_child(
            imgui::Id::Str(c"###hp_configured_list"),
            ImVec2 { x: 0.0, y: CONFIGURED_CHILD_HEIGHT },
            ImGuiChildFlags::Borders,
            ImGuiWindowFlags::None,
        ) {
            draw_configured_rows(lang);
        }
        imgui::end_child();
    } else {
        draw_configured_rows(lang);
    }
    imgui::tree_pop();
}

fn draw_configured_rows(lang: usize) {
    let t = text::TEXTS[lang];
    let current = SELECTED_FORM.load(Relaxed) as usize;
    let mut reset_idx: Option<usize> = None;
    let mut jump_idx: Option<usize> = None;
    let mut clr_buf = [0u8; 24];
    let mut row_buf = [0u8; 256];
    for (index, form) in FORMS.iter().enumerate() {
        let sel = form_selection(index);
        let (warning, configured, _) = form_state(form, sel);
        if !configured {
            continue;
        }
        let clr_label = stack_cstr(&mut clr_buf, &alloc::format!("X###hp_clr_{}", index));
        if imgui::small_button(clr_label) {
            reset_idx = Some(index);
        }
        imgui::same_line(0.0, 6.0);
        let mut summary = String::new();
        for g in 0..2 {
            if sel[g] == 0 {
                continue;
            }
            if !summary.is_empty() {
                summary.push_str(" / ");
            }
            summary.push_str(t.group_short[g]);
            match candidate(form.groups[g], sel[g]) {
                Some(c) => summary.push_str(c.short_names[lang]),
                None => summary.push_str(&alloc::format!("ID {}", sel[g])),
            }
        }
        let prefix = if warning.any() { "[!] " } else { "" };
        let row_str = alloc::format!(
            "{}{} ({}) - {}###hp_cfg_{}",
            prefix, form.names[lang], form.code, summary, index
        );
        let row_label = stack_cstr(&mut row_buf, &row_str);
        if warning.any() {
            unsafe { igPushStyleColor_U32(ImGuiCol::Text, WARN_COLOR) };
        }
        let clicked = imgui::selectable(
            row_label,
            index == current,
            ImGuiSelectableFlags::None,
            ImVec2 { x: 0.0, y: 0.0 },
        );
        if warning.any() {
            unsafe { igPopStyleColor(1) };
        }
        if clicked {
            jump_idx = Some(index);
        }
    }
    if let Some(idx) = reset_idx {
        SELECTION[2 * idx].store(0, Relaxed);
        SELECTION[2 * idx + 1].store(0, Relaxed);
    }
    if let Some(idx) = jump_idx {
        select_form(idx);
    }
}

fn group_combo(form: &parts::Form, selection: &AtomicU8, group: usize, lang: usize, width: f32) {
    let t = text::TEXTS[lang];
    let candidates = form.groups[group];
    if candidates.is_empty() {
        imgui::text(t.no_candidates[group]);
        return;
    }
    let current = selection.load(Relaxed);
    let preview = candidate(candidates, current).map_or(t.native, |c| c.labels[lang]);
    imgui::set_next_item_width(width);
    if !imgui::begin_combo(form.combos[lang][group], preview, ImGuiComboFlags(0)) {
        return;
    }
    let none = ImGuiSelectableFlags(0);
    if imgui::selectable(t.native, current == 0, none, ImVec2 { x: 0.0, y: 0.0 }) {
        selection.store(0, Relaxed);
    }
    if current == 0 {
        imgui::set_item_default_focus();
    }
    for c in candidates {
        let non_init = c.init_ranks == 0;
        let is_selected = current == c.id;
        if non_init {
            unsafe { igPushStyleColor_U32(ImGuiCol::Text, WARN_COLOR) };
        }
        let clicked = imgui::selectable(c.labels[lang], is_selected, none, ImVec2 { x: 0.0, y: 0.0 });
        if non_init {
            unsafe { igPopStyleColor(1) };
        }
        if clicked {
            selection.store(c.id, Relaxed);
        }
        if is_selected {
            imgui::set_item_default_focus();
        }
    }
    imgui::end_combo();
}
