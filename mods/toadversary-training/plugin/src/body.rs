//! 机关蛙狞猛部位状态、原生狞猛黑红雾特效(`effect\cm\cm202_100`)、
//! 各部位受击判定框位置(`rBodyData`)实时同步与世界受击框快照。
//!
//! 1. **狞猛部位(`HYPER_MASK`)**：
//!    - `em062` 没有原版 `rEmDouMouKaData` 资源, 不能往 `enemy+0xCA80` 塞假指针(析构函数 `main+0x0C9E4C`
//!      会对其调用 `sResource::release`)。
//!    - 数值侧: 挂钩狩技槽倍率(`main+0x0CA76C`)与猎猫支援槽倍率(`main+0x0CA810`), 命中勾选部位时置位
//!      `*out_is_hyper = 1` 并按原版公式返回 `1.5f` (近战/猎猫) 或 `1.05f` (远程 `0.7f * 1.5f`), 同时借
//!      `main+0x17BE30` 初始化 `sHit+0x2850` 使 `main+0x17BDFC` 原生触发蓄槽闪光。
//!    - 视觉侧: 通过伴随包 `arc\forge\toadversary_fx.arc` 载入 `effect\cm\cm202_100` 与 `toadversary_hyper`
//!      PEL(Group 2 `eid 1300..1306`), 按勾选项借原生 `main+0x06FF74` (`FN_SPAWN_COMMON_EFFECT`) 在对应部位
//!      骨骼上持续生成黑红狞猛雾气, 取消勾选或移动部位位置时即时回收/同步偏移。
//!    - 部位区分: 始终将机关蛙有效受击框的 `rec[8]` 同步为 `part (0..=4)`, 既使头部与腹部狞猛独立生效,
//!      也让 `param+0x488` 部位伤害槽能精确回显每击「命中部位」。
//!
//! 2. **各部位位置偏移(`PART_POS`)**：
//!    - 通过 `main+0x0710B0` (`uEnemy::getBodyData`) 获取活动 `rBodyData` 44 字节受击框数组, 首次快照原版
//!      坐标与半径后实时叠加偏移; 默认预设「低头可打」将头部下移 `Y=-155`、前移 `Z=+55`(200% 体型下位于
//!      `Y≈8..268, Z≈182..574`, 明显探出推挤框与腹部前端, 任意近战武器皆可轻松命中头部)。
//!    - 同步采集 `sHit` 每帧算出的真实世界受击框(`param+0x500` + `sHit+0x1C` 步长 `0x20`), 供 `hud.rs`
//!      绘制 3D 受击框预览与实时位置反馈。

use core::ffi::{CStr, c_void};
use core::sync::atomic::Ordering::{Acquire, Relaxed, Release};
use core::sync::atomic::{AtomicBool, AtomicI32, AtomicU8, AtomicU32, fence};

use forge::log::prelude::*;

use crate::game::{self, BDD_RECORD_SIZE};
use crate::hitzone::PART_COUNT;
use crate::hooks;
use crate::mem;
use crate::practice;

/// 5 个实战部位全开掩码(`bit 0..=4`: 头部 / 腹部 / 背壳 / 前肢 / 后肢)。
pub const HYPER_MASK_ALL: u8 = (1 << PART_COUNT) - 1;

/// 原版 `rEmDouMouKaData` 狞猛狩技倍率位表示: 近战/猎猫 `1.5f`, 远程 `0.7f * 1.5f = 1.05f`。
const HYPER_MULT_BLADE_BITS: u32 = 0x3FC0_0000; // 1.5f
const HYPER_MULT_GUNNER_BITS: u32 = 0x3F86_6666; // 1.05f

/// 每个部位受击判定框相对偏移的允许范围(局部骨骼坐标单位, 200% 体型下 1 单位 = 2 世界单位)。
pub const POS_MIN: i32 = -350;
pub const POS_MAX: i32 = 350;
pub const RAD_MIN: i32 = -60;
pub const RAD_MAX: i32 = 150;
const MIN_EFFECTIVE_RADIUS: f32 = 5.0;

pub const AXIS_X: usize = 0;
pub const AXIS_Y: usize = 1;
pub const AXIS_Z: usize = 2;
pub const AXIS_R: usize = 3;
pub const AXIS_COUNT: usize = 4;

pub const POS_PRESET_VANILLA: usize = 0;
pub const POS_PRESET_COUNT: usize = 2;

/// 预设 0(默认): 原版归零 — 全部部位与 3D 骨骼模型 1:1 对齐(配合默认「低头最低点」姿态可直接命中 3D 头部)。
pub const DEFAULT_POS_OFFSETS: [[i32; AXIS_COUNT]; PART_COUNT] = [[0; AXIS_COUNT]; PART_COUNT];

/// 预设 1: 抬头低框 — 仅将头部受击框下移 155、前移 55(适合选用「默认抬头」姿态时近战打头)。
pub const LOW_HEAD_BOX_OFFSETS: [[i32; AXIS_COUNT]; PART_COUNT] = [
    [0, -155, 55, 0], // 0: 头部
    [0, 0, 0, 0],     // 1: 腹部
    [0, 0, 0, 0],     // 2: 背壳
    [0, 0, 0, 0],     // 3: 前肢
    [0, 0, 0, 0],     // 4: 后肢
];

const POS_PRESETS: [&[[i32; AXIS_COUNT]; PART_COUNT]; POS_PRESET_COUNT] = [
    &DEFAULT_POS_OFFSETS,
    &LOW_HEAD_BOX_OFFSETS,
];

/// 20 个部位位置 INI 配置键(按 part 0..5 × [dx, dy, dz, dr] 顺序)。
pub const POS_CONFIG_KEYS: [[&str; AXIS_COUNT]; PART_COUNT] = [
    ["p0_dx", "p0_dy", "p0_dz", "p0_dr"],
    ["p1_dx", "p1_dy", "p1_dz", "p1_dr"],
    ["p2_dx", "p2_dy", "p2_dz", "p2_dr"],
    ["p3_dx", "p3_dy", "p3_dz", "p3_dr"],
    ["p4_dx", "p4_dy", "p4_dz", "p4_dr"],
];

/// 狞猛黑红雾伴随归档与 PEL 路径(待机关蛙刷出、`arena_toadversary.arc` 全量就绪后再同步载入, 退出任务时释放)。
const PATH_FX_ARCHIVE: &CStr = c"arc\\forge\\toadversary_fx";
const PATH_HYPER_PEL: &CStr = c"effect\\pel\\em\\toadversary_hyper";
const HYPER_PEL_GROUP: u32 = 2;
const HYPER_FX_SLOT_COUNT: usize = 7;

/// 7 条狞猛黑红雾槽位定义(与 `scripts/build_quest_assets.py::HYPER_PEL_SLOTS` 逐项一致)。
struct HyperSlotDef {
    eid: u16,
    part: u8,
    base_off: [f32; 3],
}

const HYPER_SLOTS: [HyperSlotDef; HYPER_FX_SLOT_COUNT] = [
    HyperSlotDef { eid: 1300, part: 0, base_off: [0.5, -5.0, 62.0] },    // 头部 (j=208)
    HyperSlotDef { eid: 1301, part: 1, base_off: [0.0, 30.0, 86.4] },    // 腹部 (j=205)
    HyperSlotDef { eid: 1302, part: 2, base_off: [0.0, 95.0, -115.0] },  // 背壳 (j=205)
    HyperSlotDef { eid: 1303, part: 3, base_off: [75.0, 0.0, 22.0] },    // 左前肢 (j=217)
    HyperSlotDef { eid: 1304, part: 3, base_off: [-75.0, 0.0, 22.0] },   // 右前肢 (j=218)
    HyperSlotDef { eid: 1305, part: 4, base_off: [0.0, -6.0, 42.0] },    // 左后肢 (j=222)
    HyperSlotDef { eid: 1306, part: 4, base_off: [0.0, -6.0, 42.0] },    // 右后肢 (j=226)
];

/// 狞猛部位 5-bit 掩码(默认 0 = 全关)。
static HYPER_MASK: AtomicU8 = AtomicU8::new(0);
/// 是否启用自定义部位受击框偏移(默认关闭, 保持与 3D 骨骼模型尤其是「低头最低点」姿态 1:1 对齐)。
pub static CUSTOM_POS_ENABLED: AtomicBool = AtomicBool::new(false);
/// 常驻显示 3D 部位受击框叠加层(关闭时, 展开菜单「部位位置」面板仍自动预览)。
pub static SHOW_HURTBOXES: AtomicBool = AtomicBool::new(false);
/// 菜单「部位位置」面板当前是否处于展开态(由 ImGui 线程写入, 触发 3D 受击框自动预览)。
pub static POS_PANEL_OPEN: AtomicBool = AtomicBool::new(false);
/// 当前菜单选中的编辑部位(`0..5`, 用于高亮对应 3D 受击框与标签)。
pub static PREVIEW_PART: AtomicU8 = AtomicU8::new(0);

struct PartPos([AtomicI32; AXIS_COUNT]);

impl PartPos {
    const fn from_vals(v: [i32; AXIS_COUNT]) -> Self {
        Self([
            AtomicI32::new(v[0]),
            AtomicI32::new(v[1]),
            AtomicI32::new(v[2]),
            AtomicI32::new(v[3]),
        ])
    }
}

static PART_POS: [PartPos; PART_COUNT] = [
    PartPos::from_vals(DEFAULT_POS_OFFSETS[0]),
    PartPos::from_vals(DEFAULT_POS_OFFSETS[1]),
    PartPos::from_vals(DEFAULT_POS_OFFSETS[2]),
    PartPos::from_vals(DEFAULT_POS_OFFSETS[3]),
    PartPos::from_vals(DEFAULT_POS_OFFSETS[4]),
];

#[inline]
pub fn hyper_mask() -> u8 {
    HYPER_MASK.load(Relaxed) & HYPER_MASK_ALL
}

#[inline]
pub fn set_hyper_mask(mask: u8) {
    HYPER_MASK.store(mask & HYPER_MASK_ALL, Relaxed);
}

#[inline]
pub fn is_hyper(part: usize) -> bool {
    part < PART_COUNT && (hyper_mask() & (1 << part)) != 0
}

#[inline]
pub fn set_hyper(part: usize, on: bool) {
    if part >= PART_COUNT {
        return;
    }
    let bit = 1u8 << part;
    let cur = hyper_mask();
    let next = if on { cur | bit } else { cur & !bit };
    HYPER_MASK.store(next, Relaxed);
}

pub fn set_all_hyper(on: bool) {
    HYPER_MASK.store(if on { HYPER_MASK_ALL } else { 0 }, Relaxed);
}

#[inline]
pub fn get_pos(part: usize, axis: usize) -> i32 {
    if part >= PART_COUNT || axis >= AXIS_COUNT {
        return 0;
    }
    PART_POS[part].0[axis].load(Relaxed)
}

#[inline]
pub fn set_pos(part: usize, axis: usize, value: i32) {
    if part >= PART_COUNT || axis >= AXIS_COUNT {
        return;
    }
    let clamped = if axis == AXIS_R {
        value.clamp(RAD_MIN, RAD_MAX)
    } else {
        value.clamp(POS_MIN, POS_MAX)
    };
    PART_POS[part].0[axis].store(clamped, Relaxed);
}

pub fn apply_pos_preset(preset_idx: usize) {
    let Some(table) = POS_PRESETS.get(preset_idx) else {
        return;
    };
    for p in 0..PART_COUNT {
        for a in 0..AXIS_COUNT {
            set_pos(p, a, table[p][a]);
        }
    }
}

pub fn reset_part_pos(part: usize) {
    if part >= PART_COUNT {
        return;
    }
    for a in 0..AXIS_COUNT {
        set_pos(part, a, DEFAULT_POS_OFFSETS[part][a]);
    }
}

pub fn active_pos_preset() -> Option<usize> {
    for (idx, table) in POS_PRESETS.iter().enumerate() {
        let mut matched = true;
        'outer: for p in 0..PART_COUNT {
            for a in 0..AXIS_COUNT {
                if get_pos(p, a) != table[p][a] {
                    matched = false;
                    break 'outer;
                }
            }
        }
        if matched {
            return Some(idx);
        }
    }
    None
}

pub fn reset_all() {
    set_all_hyper(false);
    CUSTOM_POS_ENABLED.store(false, Relaxed);
    apply_pos_preset(POS_PRESET_VANILLA);
    SHOW_HURTBOXES.store(false, Relaxed);
}

// --- 纯整数狞猛倍率判定(由 hooks.rs 的 ARM 跳板调用, 严禁出现 VFP/NEON 指令) ---

/// 供 `hook_hyper_ha_mult` (`main+0x0CA76C`) 调用的纯整数分支:
/// 返回 `0` 表示直通原函数; 非 `0` 表示已写入 `*out_is_hyper = 1`, 返回值为 `s0` 的 IEEE-754 位表示。
#[unsafe(no_mangle)]
pub extern "C" fn check_hyper_ha(enemy: u32, part_group: u32, out_is_hyper: u32, is_gunner: u32) -> u32 {
    if !practice::READY.load(Relaxed) || enemy == 0 || enemy != practice::TRACKED_ENEMY.load(Relaxed) {
        return 0;
    }
    if part_group >= PART_COUNT as u32 {
        return 0;
    }
    let mask = HYPER_MASK.load(Relaxed) & HYPER_MASK_ALL;
    if (mask & (1u8 << (part_group as u8))) == 0 {
        return 0;
    }
    if out_is_hyper != 0 {
        let _ = game::write_u8(out_is_hyper, 1);
    }
    if is_gunner != 0 { HYPER_MULT_GUNNER_BITS } else { HYPER_MULT_BLADE_BITS }
}

/// 供 `hook_hyper_sup_mult` (`main+0x0CA810`) 调用的纯整数分支:
/// 返回 `0` 表示直通原函数; 非 `0` 表示已写入 `*out_is_hyper = 1`, 返回值为 `1.5f` 位表示。
#[unsafe(no_mangle)]
pub extern "C" fn check_hyper_sup(enemy: u32, part_group: u32, out_is_hyper: u32) -> u32 {
    if !practice::READY.load(Relaxed) || enemy == 0 || enemy != practice::TRACKED_ENEMY.load(Relaxed) {
        return 0;
    }
    if part_group >= PART_COUNT as u32 {
        return 0;
    }
    let mask = HYPER_MASK.load(Relaxed) & HYPER_MASK_ALL;
    if (mask & (1u8 << (part_group as u8))) == 0 {
        return 0;
    }
    if out_is_hyper != 0 {
        let _ = game::write_u8(out_is_hyper, 1);
    }
    HYPER_MULT_BLADE_BITS
}

// --- 活动 `rBodyData` 受击框实时快照与同步 ---

pub const MAX_BDD_RECORDS: usize = 24;

#[derive(Clone, Copy)]
struct BddOrig {
    rec_idx: u16,
    offset: u32,
    part: u8,
    shape: u8,
    orig_rad: f32,
    orig_p1: [f32; 3],
    orig_p2: [f32; 3],
}

impl BddOrig {
    const fn empty() -> Self {
        Self {
            rec_idx: 0,
            offset: 0,
            part: 0,
            shape: 0,
            orig_rad: 0.0,
            orig_p1: [0.0; 3],
            orig_p2: [0.0; 3],
        }
    }
}

pub struct BodyCache {
    bdd_ptr: u32,
    count: usize,
    entries: [BddOrig; MAX_BDD_RECORDS],
}

impl BodyCache {
    pub const fn new() -> Self {
        Self {
            bdd_ptr: 0,
            count: 0,
            entries: [BddOrig::empty(); MAX_BDD_RECORDS],
        }
    }

    pub fn clear(&mut self) {
        self.bdd_ptr = 0;
        self.count = 0;
        clear_world_hurtboxes();
    }

    fn snapshot(&mut self, bdd_ptr: u32) {
        self.bdd_ptr = bdd_ptr;
        self.count = 0;
        for idx in 0..MAX_BDD_RECORDS {
            let off = (idx as u32) * BDD_RECORD_SIZE;
            let Some(rec) = bdd_ptr.checked_add(off) else {
                break;
            };
            if !mem::mapped_integer(rec, BDD_RECORD_SIZE, true) {
                break;
            }
            let Some(j1) = game::read_u16(rec) else {
                break;
            };
            if j1 == 0xFFFF {
                break;
            }
            let shape = game::read_u16(rec + 0x04).unwrap_or(0);
            let part = game::read_u16(rec + 0x06).unwrap_or(0xFF);
            let flags_hi = game::read_u8(rec + 0x0A).unwrap_or(0);
            // 跳过根挂载框(j1 == 255)、隐藏翻滚框(flags_hi & 0x80)与超出 5 个实战部位的条目
            if j1 == 255 || (flags_hi & 0x80) != 0 || (part as usize) >= PART_COUNT {
                continue;
            }
            let Some(orig_rad) = game::read_f32(rec + 0x10) else {
                continue;
            };
            let Some(orig_p1) = game::read_vec3(rec + 0x14) else {
                continue;
            };
            let Some(orig_p2) = game::read_vec3(rec + 0x20) else {
                continue;
            };
            if self.count < MAX_BDD_RECORDS {
                self.entries[self.count] = BddOrig {
                    rec_idx: idx as u16,
                    offset: off,
                    part: part as u8,
                    shape: shape as u8,
                    orig_rad,
                    orig_p1,
                    orig_p2,
                };
                self.count += 1;
            }
        }
        info!(
            "[toadversary_training] rBodyData snapshot ready: ptr={:#x} active_boxes={}",
            bdd_ptr, self.count
        );
    }
}

/// 每帧在 `practice::tick` 中同步 `rBodyData` 受击框坐标、半径、`rec[8]` 部位组号与 `sHit` 实时世界受击框快照。
pub fn sync_enemy(base: u32, enemy: u32, param: u32, shit_ctx: u32, cache: &mut BodyCache) {
    let bdd_ptr = unsafe { game::call_get_body_data(base, enemy) };
    if bdd_ptr == 0 {
        return;
    }
    if cache.bdd_ptr != bdd_ptr {
        cache.snapshot(bdd_ptr);
    }

    let use_custom_pos = CUSTOM_POS_ENABLED.load(Relaxed);

    for i in 0..cache.count {
        let e = cache.entries[i];
        let Some(rec) = bdd_ptr.checked_add(e.offset) else {
            continue;
        };
        if !mem::mapped_integer(rec, BDD_RECORD_SIZE, true) {
            continue;
        }
        let p = e.part as usize;

        // 1) 始终将 rec[8] 同步为 part(0..4), 独立区分头部/腹部用于狞猛部位与「命中部位」统计
        if game::read_u8(rec + 0x08) != Some(e.part) {
            let _ = game::write_u8(rec + 0x08, e.part);
        }

        // 2) 同步半径与 p1/p2 局部偏移(未启用自定义偏移时始终保持原版 0 偏移与 3D 骨骼对齐)
        let (dx, dy, dz, dr) = if use_custom_pos {
            (
                get_pos(p, AXIS_X) as f32,
                get_pos(p, AXIS_Y) as f32,
                get_pos(p, AXIS_Z) as f32,
                get_pos(p, AXIS_R) as f32,
            )
        } else {
            (0.0, 0.0, 0.0, 0.0)
        };

        let rad_raw = e.orig_rad + dr;
        let want_rad = if rad_raw < MIN_EFFECTIVE_RADIUS { MIN_EFFECTIVE_RADIUS } else { rad_raw };
        if game::read_u32(rec + 0x10) != Some(want_rad.to_bits()) {
            let _ = game::write_f32(rec + 0x10, want_rad);
        }

        let want_p1 = [e.orig_p1[0] + dx, e.orig_p1[1] + dy, e.orig_p1[2] + dz];
        if let Some(cur_p1) = game::read_vec3(rec + 0x14) {
            if cur_p1[0].to_bits() != want_p1[0].to_bits()
                || cur_p1[1].to_bits() != want_p1[1].to_bits()
                || cur_p1[2].to_bits() != want_p1[2].to_bits()
            {
                let _ = game::write_vec3(rec + 0x14, want_p1);
            }
        }

        if e.shape == 2 {
            let want_p2 = [e.orig_p2[0] + dx, e.orig_p2[1] + dy, e.orig_p2[2] + dz];
            if let Some(cur_p2) = game::read_vec3(rec + 0x20) {
                if cur_p2[0].to_bits() != want_p2[0].to_bits()
                    || cur_p2[1].to_bits() != want_p2[1].to_bits()
                    || cur_p2[2].to_bits() != want_p2[2].to_bits()
                {
                    let _ = game::write_vec3(rec + 0x20, want_p2);
                }
            }
        }
    }

    // 3) 仅在需要绘制 3D 受击框时采集 `sHit` 实时世界坐标(平时零开销)
    if SHOW_HURTBOXES.load(Relaxed) || POS_PANEL_OPEN.load(Relaxed) {
        capture_world_hurtboxes(param, shit_ctx, cache);
    } else if WORLD_BOX_COUNT.load(Relaxed) != 0 {
        clear_world_hurtboxes();
    }
}

// --- 机关蛙狞猛黑红雾特效(`effect\cm\cm202_100`)生命周期管理 ---

pub struct HyperFxState {
    /// `arc\forge\toadversary_fx` 的 `rArchive*`(持有引用保障本局 `cm202_100` 驻留, 退出任务时释放)。
    fx_arc: u32,
    /// `effect\pel\em\toadversary_hyper` 的 `rEffectList*`(持有引用以实时同步偏移, 退出任务时释放)。
    pel_res: u32,
    /// `sEffect::registerPel` 返回的句柄(退出任务时注销)。
    pel_handle: u32,
    /// 本只机关蛙是否已尝试加载 PEL(找不到伴随包时只报一次警告不刷屏)。
    pel_tried: bool,
    /// 7 个槽位当前存活的 `cEffect*` 句柄(`0` = 未生成)。
    handles: [u32; HYPER_FX_SLOT_COUNT],
    /// 记录本槽位生成失败状态, 避免异常时每帧刷屏告警(取消勾选后重新勾选会自动重试)。
    spawn_failed: [bool; HYPER_FX_SLOT_COUNT],
    /// 每个槽位生成时使用的部位 `(dx, dy, dz)` 偏移(用户拖动滑块后节流重建并跟随新位置)。
    spawned_pos: [[i32; 3]; HYPER_FX_SLOT_COUNT],
    /// 拖动位置滑块时的特效重建冷却帧数(开关勾选即时生效, 拖动位置每 6 帧重建一次防止粒子池拥堵)。
    pos_sync_cd: u8,
}

impl HyperFxState {
    pub const fn new() -> Self {
        Self {
            fx_arc: 0,
            pel_res: 0,
            pel_handle: 0,
            pel_tried: false,
            handles: [0; HYPER_FX_SLOT_COUNT],
            spawn_failed: [false; HYPER_FX_SLOT_COUNT],
            spawned_pos: [[0; 3]; HYPER_FX_SLOT_COUNT],
            pos_sync_cd: 0,
        }
    }

    /// 退出训练场或机关蛙重建时清理本地句柄, 按逆依赖顺序安全注销 PEL 并释放资源引用。
    /// 注: 场景销毁阶段引擎会自动销毁所有存活 `cEffect`, 此处不再解引用旧 `cEffect*` 避免悬空指针。
    pub fn reset(&mut self, base: u32) {
        self.handles = [0; HYPER_FX_SLOT_COUNT];
        self.spawn_failed = [false; HYPER_FX_SLOT_COUNT];
        self.spawned_pos = [[0; 3]; HYPER_FX_SLOT_COUNT];
        self.pel_tried = false;
        self.pos_sync_cd = 0;

        if self.pel_handle != 0 && base != 0 {
            let emgr = game::read_ptr(base, game::GLOBAL_EFFECT_MGR);
            if emgr != 0 && mem::mapped_integer(self.pel_handle, 8, false) {
                unsafe { game::call_effect_unregister_pel(base, emgr, self.pel_handle) };
            }
            self.pel_handle = 0;
        }
        if self.pel_res != 0 && base != 0 {
            if mem::mapped_integer(self.pel_res, 0x10, false) {
                unsafe { game::call_resource_release(base, self.pel_res) };
            }
            self.pel_res = 0;
        }
        if self.fx_arc != 0 && base != 0 {
            if mem::mapped_integer(self.fx_arc, 0x10, false) {
                unsafe { game::call_resource_release(base, self.fx_arc) };
            }
            self.fx_arc = 0;
        }
    }

    /// 在 `practice::tick` 中同步 7 个狞猛黑红雾槽位: 勾选即生成, 取消勾选即停播, 位置变动即跟随重建。
    pub fn sync(&mut self, base: u32, enemy: u32) {
        let mask = hyper_mask();
        if mask == 0 {
            self.kill_all_live(base);
            self.spawn_failed = [false; HYPER_FX_SLOT_COUNT];
            return;
        }

        if self.pel_handle == 0 {
            if self.pel_tried {
                return;
            }
            self.pel_tried = true;
            if !self.load_hyper_pel(base) {
                return;
            }
        }

        if self.pos_sync_cd > 0 {
            self.pos_sync_cd -= 1;
        }
        let mut respawned_for_pos = false;
        let use_custom_pos = CUSTOM_POS_ENABLED.load(Relaxed);

        for slot in 0..HYPER_FX_SLOT_COUNT {
            let def = &HYPER_SLOTS[slot];
            let want = (mask & (1u8 << def.part)) != 0;
            let p = def.part as usize;
            let cur_pos = if use_custom_pos {
                [get_pos(p, AXIS_X), get_pos(p, AXIS_Y), get_pos(p, AXIS_Z)]
            } else {
                [0, 0, 0]
            };

            if !want {
                if self.handles[slot] != 0 {
                    kill_effect_safe(base, self.handles[slot]);
                    self.handles[slot] = 0;
                }
                self.spawn_failed[slot] = false;
                continue;
            }

            // 已生成且部位偏移变化: 节流冷却到期后停旧重生, 让黑红雾紧跟移动后的受击框且不刷爆粒子池
            if self.handles[slot] != 0 && self.spawned_pos[slot] != cur_pos && self.pos_sync_cd == 0 {
                kill_effect_safe(base, self.handles[slot]);
                self.handles[slot] = 0;
                self.spawn_failed[slot] = false;
                respawned_for_pos = true;
            }

            if self.handles[slot] == 0 && !self.spawn_failed[slot] {
                self.update_pel_entry_offset(def.eid, [
                    def.base_off[0] + cur_pos[0] as f32,
                    def.base_off[1] + cur_pos[1] as f32,
                    def.base_off[2] + cur_pos[2] as f32,
                ]);
                let fx = spawn_hyper_smoke_slot(base, enemy, self.pel_handle, def.eid as u32);
                if fx != 0 {
                    self.handles[slot] = fx;
                    self.spawned_pos[slot] = cur_pos;
                    info!(
                        "[toadversary_training] spawned Hyper smoke slot={} eid={} fx={:#x}",
                        slot, def.eid, fx
                    );
                } else {
                    self.spawn_failed[slot] = true;
                    let orig_pel = game::read_u32(enemy + game::ENEMY_PEL_U_OFF).unwrap_or(0);
                    let parent = game::read_u32(enemy + game::ENEMY_EFFECT_PARAM_OFF + 0xD0).unwrap_or(0);
                    warn!(
                        "[toadversary_training] Hyper smoke spawn returned 0 (slot={} eid={} pel={:#x} orig_pel={:#x} parent={:#x})",
                        slot, def.eid, self.pel_handle, orig_pel, parent
                    );
                }
            }
        }

        if respawned_for_pos {
            self.pos_sync_cd = 6;
        }
    }

    fn kill_all_live(&mut self, base: u32) {
        for slot in 0..HYPER_FX_SLOT_COUNT {
            if self.handles[slot] != 0 {
                kill_effect_safe(base, self.handles[slot]);
                self.handles[slot] = 0;
            }
        }
    }

    fn load_hyper_pel(&mut self, base: u32) -> bool {
        let rmgr = {
            let cached = hooks::cached_resource_mgr();
            if cached != 0 { cached } else { game::read_ptr(base, game::GLOBAL_RESOURCE_MGR) }
        };
        let emgr = game::read_ptr(base, game::GLOBAL_EFFECT_MGR);
        if rmgr == 0 || emgr == 0 {
            warn!(
                "[toadversary_training] Hyper PEL skipped: rmgr={:#x} emgr={:#x}",
                rmgr, emgr
            );
            return false;
        }
        // 在机关蛙已刷出(`arena_toadversary.arc` 全量驻留)之后同步载入 `toadversary_fx.arc`,
        // 确保 `cm202_100` 引用的公共贴图/模型 100% 就绪, 退出任务时释放引用避免泄漏
        let arc_dti = base.wrapping_add(game::DTI_ARCHIVE) as *const c_void;
        let fx_arc = unsafe {
            hooks::call_resource_get(rmgr as *mut c_void, arc_dti, PATH_FX_ARCHIVE.as_ptr().cast(), 1)
        } as u32;
        info!(
            "[toadversary_training] loaded arc/forge/toadversary_fx: rmgr={:#x} arc={:#x}",
            rmgr, fx_arc
        );
        self.fx_arc = fx_arc;

        let dti = base.wrapping_add(game::DTI_EFFECT_LIST) as *const c_void;
        let res_ptr = unsafe {
            hooks::call_resource_get(rmgr as *mut c_void, dti, PATH_HYPER_PEL.as_ptr().cast(), 1)
        } as u32;
        if res_ptr == 0 {
            if self.fx_arc != 0 && mem::mapped_integer(self.fx_arc, 0x10, false) {
                unsafe { game::call_resource_release(base, self.fx_arc) };
                self.fx_arc = 0;
            }
            warn!(
                "[toadversary_training] toadversary_hyper PEL missing (rmgr={:#x}, dti={:#x}; check arc/forge/toadversary_fx.arc)",
                rmgr,
                dti as u32
            );
            return false;
        }
        let handle = unsafe { game::call_effect_register_pel(base, emgr, res_ptr) };
        if handle == 0 {
            unsafe { game::call_resource_release(base, res_ptr) };
            if self.fx_arc != 0 && mem::mapped_integer(self.fx_arc, 0x10, false) {
                unsafe { game::call_resource_release(base, self.fx_arc) };
                self.fx_arc = 0;
            }
            warn!("[toadversary_training] sEffect::registerPel failed for toadversary_hyper");
            return false;
        }
        self.pel_res = res_ptr;
        self.pel_handle = handle;
        info!(
            "[toadversary_training] Hyper black-red smoke PEL registered (res={:#x}, handle={:#x})",
            res_ptr, handle
        );
        true
    }

    /// 在内存中更新 `rEffectList` Group 2 对应 `eid` 的局部偏移(`entry + 0x20`), 供下一次 `spawn` 立即生效。
    fn update_pel_entry_offset(&self, target_eid: u16, offset: [f32; 3]) {
        if self.pel_res == 0 {
            return;
        }
        let Some(count) = game::read_u32(self.pel_res + game::PEL_G2_COUNT_OFF) else {
            return;
        };
        let Some(arr) = game::read_u32(self.pel_res + game::PEL_G2_ARRAY_OFF) else {
            return;
        };
        if arr == 0 || count == 0 || count > 64 {
            return;
        }
        for i in 0..count {
            let Some(entry) = game::read_u32(arr + i * 4) else {
                continue;
            };
            if entry == 0 {
                continue;
            }
            if game::read_u16(entry + game::PEL_ENTRY_EID_OFF) == Some(target_eid) {
                let _ = game::write_vec3(entry + game::PEL_ENTRY_OFFSET_OFF, offset);
                return;
            }
        }
    }
}

/// 仿照原生 `0x0CA454..0x0CA49C`: 临时把 `enemy+0xB624` 切到 `toadversary_hyper` PEL 句柄,
/// 经 `FN_SPAWN_COMMON_EFFECT` (`0x06FF74`) 生成原生黑红雾 `cEffect`, 立即还原 `enemy+0xB624` 并置持续位。
fn spawn_hyper_smoke_slot(base: u32, enemy: u32, pel_handle: u32, eid: u32) -> u32 {
    if enemy == 0 || pel_handle == 0 {
        return 0;
    }
    let Some(orig_pel) = game::read_u32(enemy + game::ENEMY_PEL_U_OFF) else {
        return 0;
    };
    let active = game::read_u8(enemy + game::ACTOR_ACTIVE_OFF).unwrap_or(1);
    let param = enemy.wrapping_add(game::ENEMY_EFFECT_PARAM_OFF);
    if !mem::mapped_integer(param, 0xD8, true) {
        return 0;
    }

    let _ = game::write_u32(enemy + game::ENEMY_PEL_U_OFF, pel_handle);
    let _ = game::write_u32(enemy + game::ENEMY_EFFECT_PARAM_FLAG_OFF, 3);
    let _ = game::write_u8(enemy + game::ENEMY_EFFECT_PARAM_ACTIVE_OFF, active);

    let fx = unsafe { game::call_spawn_common_effect(base, enemy, HYPER_PEL_GROUP, eid, param) };

    let _ = game::write_u32(enemy + game::ENEMY_EFFECT_PARAM_FLAG_OFF, 0);
    let _ = game::write_u32(enemy + game::ENEMY_PEL_U_OFF, orig_pel);

    if fx != 0 {
        let _ = game::write_u8(fx + game::CEFFECT_PERSIST_OFF, 0);
    }
    fx
}

fn kill_effect_safe(base: u32, fx: u32) {
    if fx != 0 && mem::mapped_integer(fx, 0x40, true) {
        unsafe { game::call_effect_kill(base, fx, 0) };
    }
}

// --- 跨线程无锁世界受击框快照(供 hud.rs 绘制 3D 受击框叠加层) ---

/// 单条世界受击框快照(9 个 u32: `part | (shape << 8)`, `rad`, `p1.xyz`, `p2.xyz`)。
const WORDS_PER_BOX: usize = 8;
const MAX_WORLD_BOXES: usize = 16;

#[derive(Clone, Copy)]
pub struct WorldHurtbox {
    pub part: u8,
    pub shape: u8,
    pub rad: f32,
    pub p1: [f32; 3],
    pub p2: [f32; 3],
}

impl WorldHurtbox {
    pub const fn empty() -> Self {
        Self { part: 0, shape: 0, rad: 0.0, p1: [0.0; 3], p2: [0.0; 3] }
    }
}

static WORLD_BOX_SEQ: AtomicU32 = AtomicU32::new(0);
static WORLD_BOX_COUNT: AtomicU32 = AtomicU32::new(0);
static WORLD_BOX_WORDS: [AtomicU32; MAX_WORLD_BOXES * WORDS_PER_BOX] =
    [const { AtomicU32::new(0) }; MAX_WORLD_BOXES * WORDS_PER_BOX];

pub fn clear_world_hurtboxes() {
    WORLD_BOX_SEQ.store(WORLD_BOX_SEQ.load(Relaxed).wrapping_add(1), Relaxed);
    fence(Release);
    WORLD_BOX_COUNT.store(0, Relaxed);
    WORLD_BOX_SEQ.store(WORLD_BOX_SEQ.load(Relaxed).wrapping_add(1), Release);
}

fn capture_world_hurtboxes(param: u32, shit_ctx: u32, cache: &BodyCache) {
    if param == 0 || shit_ctx == 0 || cache.count == 0 {
        clear_world_hurtboxes();
        return;
    }
    let Some(base_idx) = game::read_u32(param + game::PARAM_HURTBOX_BASE_OFF) else {
        return;
    };
    if base_idx >= game::SHIT_HURTBOX_MAX {
        return;
    }

    let mut out = [WorldHurtbox::empty(); MAX_WORLD_BOXES];
    let mut n = 0usize;
    for i in 0..cache.count {
        if n >= MAX_WORLD_BOXES {
            break;
        }
        let e = cache.entries[i];
        let slot_idx = base_idx.wrapping_add(e.rec_idx as u32);
        if slot_idx >= game::SHIT_HURTBOX_MAX {
            continue;
        }
        let slot = shit_ctx.wrapping_add(slot_idx * game::SHIT_HURTBOX_STRIDE);
        let Some(shape) = game::read_u8(slot + game::SHIT_HURTBOX_TYPE_OFF) else {
            continue;
        };
        if shape != 1 && shape != 2 {
            continue;
        }
        let Some(rad) = game::read_f32(slot + game::SHIT_HURTBOX_RAD_OFF) else {
            continue;
        };
        let Some(p1) = game::read_vec3(slot + game::SHIT_HURTBOX_P1_OFF) else {
            continue;
        };
        let p2 = if shape == 2 {
            game::read_vec3(slot + game::SHIT_HURTBOX_P2_OFF).unwrap_or(p1)
        } else {
            p1
        };
        if !rad.is_finite() || rad <= 0.5 || rad > 2500.0 || !p1[0].is_finite() || !p1[1].is_finite() || !p1[2].is_finite() {
            continue;
        }
        out[n] = WorldHurtbox { part: e.part, shape, rad, p1, p2 };
        n += 1;
    }

    WORLD_BOX_SEQ.store(WORLD_BOX_SEQ.load(Relaxed).wrapping_add(1), Relaxed);
    fence(Release);
    WORLD_BOX_COUNT.store(n as u32, Relaxed);
    for (idx, b) in out.iter().enumerate().take(n) {
        let base_w = idx * WORDS_PER_BOX;
        WORLD_BOX_WORDS[base_w].store((b.part as u32) | ((b.shape as u32) << 8), Relaxed);
        WORLD_BOX_WORDS[base_w + 1].store(b.rad.to_bits(), Relaxed);
        WORLD_BOX_WORDS[base_w + 2].store(b.p1[0].to_bits(), Relaxed);
        WORLD_BOX_WORDS[base_w + 3].store(b.p1[1].to_bits(), Relaxed);
        WORLD_BOX_WORDS[base_w + 4].store(b.p1[2].to_bits(), Relaxed);
        WORLD_BOX_WORDS[base_w + 5].store(b.p2[0].to_bits(), Relaxed);
        WORLD_BOX_WORDS[base_w + 6].store(b.p2[1].to_bits(), Relaxed);
        WORLD_BOX_WORDS[base_w + 7].store(b.p2[2].to_bits(), Relaxed);
    }
    WORLD_BOX_SEQ.store(WORLD_BOX_SEQ.load(Relaxed).wrapping_add(1), Release);
}

/// 在 ImGui 绘制线程无锁读取最新的引擎真实世界受击框快照。
pub fn read_world_hurtboxes(dst: &mut [WorldHurtbox; MAX_WORLD_BOXES]) -> usize {
    for _ in 0..4 {
        let before = WORLD_BOX_SEQ.load(Acquire);
        if before & 1 != 0 {
            continue;
        }
        let n = (WORLD_BOX_COUNT.load(Relaxed) as usize).min(MAX_WORLD_BOXES);
        for (idx, item) in dst.iter_mut().enumerate().take(n) {
            let base_w = idx * WORDS_PER_BOX;
            let meta = WORLD_BOX_WORDS[base_w].load(Relaxed);
            *item = WorldHurtbox {
                part: (meta & 0xFF) as u8,
                shape: ((meta >> 8) & 0xFF) as u8,
                rad: f32::from_bits(WORLD_BOX_WORDS[base_w + 1].load(Relaxed)),
                p1: [
                    f32::from_bits(WORLD_BOX_WORDS[base_w + 2].load(Relaxed)),
                    f32::from_bits(WORLD_BOX_WORDS[base_w + 3].load(Relaxed)),
                    f32::from_bits(WORLD_BOX_WORDS[base_w + 4].load(Relaxed)),
                ],
                p2: [
                    f32::from_bits(WORLD_BOX_WORDS[base_w + 5].load(Relaxed)),
                    f32::from_bits(WORLD_BOX_WORDS[base_w + 6].load(Relaxed)),
                    f32::from_bits(WORLD_BOX_WORDS[base_w + 7].load(Relaxed)),
                ],
            };
        }
        fence(Acquire);
        if WORLD_BOX_SEQ.load(Relaxed) == before {
            return n;
        }
    }
    0
}
