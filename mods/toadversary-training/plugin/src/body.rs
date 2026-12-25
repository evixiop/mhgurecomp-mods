//! 机关蛙狞猛部位状态与各部位受击判定框位置(`rBodyData`)实时同步。
//!
//! 1. **狞猛部位(`HYPER_MASK`)**：
//!    - `em062` 没有原版 `rEmDouMouKaData` 资源, 不能往 `enemy+0xCA80` 塞假指针(析构函数 `main+0x0C9E4C`
//!      会对其调用 `sResource::release`)。
//!    - 本模块直接挂钩狩技槽倍率(`main+0x0CA76C`)与猎猫支援槽倍率(`main+0x0CA810`), 命中勾选的狞猛部位时
//!      置位 `*out_is_hyper = 1` 并按原版公式返回 `1.5f` (近战/猎猫) 或 `1.05f` (远程 `0.7f * 1.5f`), 同时借
//!      `main+0x17BE30` 初始化 `sHit+0x2850` 使 `main+0x17BDFC` 原生触发蓄槽闪光特效。
//!    - 原版 `em062_00_bodydata` 中头部(`part=0`)与腹部(`part=1`)的 `+0x08` 均为 `1`, 开启任一狞猛部位时
//!      将有效部位记录的 `+0x08` 同步为 `part (0..=4)` 以实现头部与腹部完全独立开关; 全部关闭时还原原值。
//!
//! 2. **各部位位置偏移(`PART_POS`)**：
//!    - `em062_00.mod` 全部 13 根受击骨骼均为单位旋转阵(`+X` 左、`+Y` 上、`+Z` 前), 通过 `main+0x0710B0`
//!      (`uEnemy::getBodyData`)获取活动 `rBodyData` 44 字节受击框数组, 首次快照原版坐标与半径后实时叠加偏移。
//!    - 因训练任务 `0030109` 采用 200% 体型, 原版头部受击框悬空在 `Y≈298..547` 处近战无法打到; 默认预设
//!      「低头可打」将头部下移 `Y=-130`、前移 `Z=+30`(200% 实机约 `Y=37..287`), 一键即可切回「原版位置」。

use core::sync::atomic::{AtomicI32, AtomicU8, Ordering::Relaxed};

use crate::game::{self, BDD_RECORD_SIZE};
use crate::hitzone::PART_COUNT;
use crate::mem;
use crate::practice;

/// 5 个实战部位全开掩码(`bit 0..=4`: 头部 / 腹部 / 背壳 / 前肢 / 后肢)。
pub const HYPER_MASK_ALL: u8 = (1 << PART_COUNT) - 1;

/// 原版 `rEmDouMouKaData` 狞猛狩技倍率位表示: 近战/猎猫 `1.5f`, 远程 `0.7f * 1.5f = 1.05f`。
const HYPER_MULT_BLADE_BITS: u32 = 0x3FC0_0000; // 1.5f
const HYPER_MULT_GUNNER_BITS: u32 = 0x3F86_6666; // 1.05f

/// 每个部位受击判定框相对偏移的允许范围(局部骨骼坐标单位, 200% 体型下 1 单位 = 2 世界单位)。
pub const POS_MIN: i32 = -250;
pub const POS_MAX: i32 = 250;
pub const RAD_MIN: i32 = -60;
pub const RAD_MAX: i32 = 120;
const MIN_EFFECTIVE_RADIUS: f32 = 5.0;

pub const AXIS_X: usize = 0;
pub const AXIS_Y: usize = 1;
pub const AXIS_Z: usize = 2;
pub const AXIS_R: usize = 3;
pub const AXIS_COUNT: usize = 4;

pub const POS_PRESET_LOW_HEAD: usize = 0;
pub const POS_PRESET_COUNT: usize = 2;

/// 预设 0(默认): 低头可打 — 仅将头部下移 130、前移 30, 其余部位保持原位。
pub const DEFAULT_POS_OFFSETS: [[i32; AXIS_COUNT]; PART_COUNT] = [
    [0, -130, 30, 0], // 0: 头部
    [0, 0, 0, 0],     // 1: 腹部
    [0, 0, 0, 0],     // 2: 背壳
    [0, 0, 0, 0],     // 3: 前肢
    [0, 0, 0, 0],     // 4: 后肢
];

/// 预设 1: 原版位置 — 全部部位归零。
pub const VANILLA_POS_OFFSETS: [[i32; AXIS_COUNT]; PART_COUNT] = [[0; AXIS_COUNT]; PART_COUNT];

const POS_PRESETS: [&[[i32; AXIS_COUNT]; PART_COUNT]; POS_PRESET_COUNT] = [
    &DEFAULT_POS_OFFSETS,
    &VANILLA_POS_OFFSETS,
];

/// 20 个部位位置 INI 配置键(按 part 0..5 × [dx, dy, dz, dr] 顺序)。
pub const POS_CONFIG_KEYS: [[&str; AXIS_COUNT]; PART_COUNT] = [
    ["p0_dx", "p0_dy", "p0_dz", "p0_dr"],
    ["p1_dx", "p1_dy", "p1_dz", "p1_dr"],
    ["p2_dx", "p2_dy", "p2_dz", "p2_dr"],
    ["p3_dx", "p3_dy", "p3_dz", "p3_dr"],
    ["p4_dx", "p4_dy", "p4_dz", "p4_dr"],
];

/// 狞猛部位 5-bit 掩码(默认 0 = 全关)。
static HYPER_MASK: AtomicU8 = AtomicU8::new(0);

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
        set_pos(part, a, VANILLA_POS_OFFSETS[part][a]);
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
    apply_pos_preset(POS_PRESET_LOW_HEAD);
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

const MAX_BDD_RECORDS: usize = 24;

#[derive(Clone, Copy)]
struct BddOrig {
    offset: u32,
    part: u8,
    shape: u8,
    orig_flinch: u8,
    orig_rad: f32,
    orig_p1: [f32; 3],
    orig_p2: [f32; 3],
}

impl BddOrig {
    const fn empty() -> Self {
        Self {
            offset: 0,
            part: 0,
            shape: 0,
            orig_flinch: 0,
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
            let flinch = game::read_u8(rec + 0x08).unwrap_or(0);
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
                    offset: off,
                    part: part as u8,
                    shape: shape as u8,
                    orig_flinch: flinch,
                    orig_rad,
                    orig_p1,
                    orig_p2,
                };
                self.count += 1;
            }
        }
    }
}

/// 每帧在 `practice::tick` 中同步 `rBodyData` 受击框坐标、半径与狞猛部位组号(`rec[8]`)。
pub fn sync_enemy(base: u32, enemy: u32, cache: &mut BodyCache) {
    let bdd_ptr = unsafe { game::call_get_body_data(base, enemy) };
    if bdd_ptr == 0 {
        return;
    }
    if cache.bdd_ptr != bdd_ptr {
        cache.snapshot(bdd_ptr);
    }

    let any_hyper = hyper_mask() != 0;
    for i in 0..cache.count {
        let e = cache.entries[i];
        let Some(rec) = bdd_ptr.checked_add(e.offset) else {
            continue;
        };
        if !mem::mapped_integer(rec, BDD_RECORD_SIZE, true) {
            continue;
        }
        let p = e.part as usize;

        // 1) 同步 rec[8]: 有狞猛部位开启时让 0..4 严格一一对应, 全部关闭时还原原版值
        let want_flinch = if any_hyper { e.part } else { e.orig_flinch };
        if game::read_u8(rec + 0x08) != Some(want_flinch) {
            let _ = game::write_u8(rec + 0x08, want_flinch);
        }

        // 2) 同步半径与 p1/p2 局部偏移(仅在数值变化时写入)
        let dx = get_pos(p, AXIS_X) as f32;
        let dy = get_pos(p, AXIS_Y) as f32;
        let dz = get_pos(p, AXIS_Z) as f32;
        let dr = get_pos(p, AXIS_R) as f32;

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
}
