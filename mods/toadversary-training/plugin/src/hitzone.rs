//! 机关蛙各部位肉质自定义状态、预设表与实时内存同步。
//!
//! 根据 `arena_toadversary.arc` 的 `em062_00_bodydata`、`em062_00_dttune` 与 `em062_00.mod` 骨骼坐标,
//! 机关蛙共有 5 个实战受击部位(`part 0..=4`), 游戏内全部物理/属性/弱特/弹刀/气绝计算均通过
//! `main+0x0BAB60` 读取 `*(u32*)(param + 0x418 + part * 4)` 指向的 10 字节肉质表项:
//!
//!   `[0]=斩, [1]=打, [2]=弹, [3]=火, [4]=水, [5]=冰, [6]=雷, [7]=龙, [8]=气绝, [9]=减气`
//!
//! (注意: MHGU 1.4.0 中字节 5 为冰 `0x176FC4..0x176FD4`、字节 6 为雷 `0x17700C..0x17701C`。)
//!
//! 自定义启用时, 本模块将 `param + 0x418 + part * 4` 指向插件静态原子表 `CUSTOM_ROWS[part]`
//! (不改写原版 `rEnemyDtTune` 资产内存), 菜单调整任意滑块后下一击立即生效, 且同时被游戏伤害公式
//! 与 `Custom-Damage-Text` 弱点判定原生读取; 关闭自定义时立即还原原始 `dttune` 指针。

use core::sync::atomic::{AtomicBool, AtomicU8, Ordering::Relaxed};

use crate::game::{self, PARAM_HZ_PTRS_OFF};
use crate::mem;

/// 机关蛙实战有效受击部位数: 0=头部, 1=腹部, 2=背壳, 3=前肢, 4=后肢。
pub const PART_COUNT: usize = 5;
/// 每部位肉质表项字节数(含 8 个伤害肉质 + 气绝 + 减气)。
pub const ROW_BYTES: usize = 10;
/// 菜单可调肉质上限(0..=100)。
pub const HZ_MAX: i32 = 100;

// MHGU 1.4.0 10 字节肉质表项精确字节偏移
pub const COL_CUT: usize = 0;
pub const COL_IMPACT: usize = 1;
pub const COL_SHOT: usize = 2;
pub const COL_FIRE: usize = 3;
pub const COL_WATER: usize = 4;
pub const COL_ICE: usize = 5;
pub const COL_THUNDER: usize = 6;
pub const COL_DRAGON: usize = 7;
pub const COL_STUN: usize = 8;
pub const COL_EXHAUST: usize = 9;

/// 菜单显示与配置遍历顺序: 斩/打/弹 + 火/水/雷/冰/龙(注意雷=6、冰=5)。
pub const EDIT_COLS: [usize; 8] = [
    COL_CUT,
    COL_IMPACT,
    COL_SHOT,
    COL_FIRE,
    COL_WATER,
    COL_THUNDER,
    COL_ICE,
    COL_DRAGON,
];

/// 原版机关蛙(`em062_00_dttune` `0x08C..0x0BE`)的 5 部位默认肉质。
pub const DEFAULT_ROWS: [[u8; ROW_BYTES]; PART_COUNT] = [
    // 0: 头部 (KO=100)
    [55, 50, 45, 0, 30, 20, 15, 0, 100, 100],
    // 1: 腹部 / 躯干
    [45, 45, 35, 0, 20, 15, 10, 0, 0, 100],
    // 2: 背壳
    [38, 30, 30, 0, 10, 5, 5, 0, 0, 100],
    // 3: 前肢
    [30, 30, 25, 0, 15, 10, 10, 0, 0, 100],
    // 4: 后肢
    [36, 36, 20, 0, 10, 10, 5, 0, 0, 100],
];

/// 预设 1: 崛起木桩风格(头软壳硬, 全属性友好)。
const PRESET_RISE_ROWS: [[u8; ROW_BYTES]; PART_COUNT] = [
    [100, 100, 80, 30, 30, 30, 30, 30, 100, 100],
    [60, 60, 50, 25, 25, 25, 25, 25, 0, 100],
    [20, 20, 15, 10, 10, 10, 10, 10, 0, 100],
    [50, 50, 40, 20, 20, 20, 20, 20, 0, 100],
    [45, 45, 35, 20, 20, 20, 20, 20, 0, 100],
];

/// 预设 2: 弱点特效临界(全物理 45, 全属性 25)。
const PRESET_WEAKSPOT_ROWS: [[u8; ROW_BYTES]; PART_COUNT] = [
    [45, 45, 45, 25, 25, 25, 25, 25, 100, 100],
    [45, 45, 45, 25, 25, 25, 25, 25, 0, 100],
    [45, 45, 45, 25, 25, 25, 25, 25, 0, 100],
    [45, 45, 45, 25, 25, 25, 25, 25, 0, 100],
    [45, 45, 45, 25, 25, 25, 25, 25, 0, 100],
];

pub const PRESET_COUNT: usize = 3;
pub const PRESET_DEFAULT: usize = 0;

const PRESETS: [&[[u8; ROW_BYTES]; PART_COUNT]; PRESET_COUNT] = [
    &DEFAULT_ROWS,
    &PRESET_RISE_ROWS,
    &PRESET_WEAKSPOT_ROWS,
];

/// 40 个部位肉质 INI 配置键(按 part 0..5 × EDIT_COLS 顺序)。
pub const CONFIG_KEYS: [[&str; 8]; PART_COUNT] = [
    ["p0_cut", "p0_imp", "p0_shot", "p0_fire", "p0_water", "p0_thunder", "p0_ice", "p0_dragon"],
    ["p1_cut", "p1_imp", "p1_shot", "p1_fire", "p1_water", "p1_thunder", "p1_ice", "p1_dragon"],
    ["p2_cut", "p2_imp", "p2_shot", "p2_fire", "p2_water", "p2_thunder", "p2_ice", "p2_dragon"],
    ["p3_cut", "p3_imp", "p3_shot", "p3_fire", "p3_water", "p3_thunder", "p3_ice", "p3_dragon"],
    ["p4_cut", "p4_imp", "p4_shot", "p4_fire", "p4_water", "p4_thunder", "p4_ice", "p4_dragon"],
];

/// 是否启用自定义部位肉质覆盖(默认开启)。
pub static CUSTOM_ENABLED: AtomicBool = AtomicBool::new(true);

/// 供游戏线程直接读取的 5×10 连续原子字节表(`AtomicU8` 与 `u8` 内存布局完全等价, 零锁且无数据竞争)。
#[repr(C)]
struct Row([AtomicU8; ROW_BYTES]);

impl Row {
    const fn from_bytes(b: [u8; ROW_BYTES]) -> Self {
        Self([
            AtomicU8::new(b[0]),
            AtomicU8::new(b[1]),
            AtomicU8::new(b[2]),
            AtomicU8::new(b[3]),
            AtomicU8::new(b[4]),
            AtomicU8::new(b[5]),
            AtomicU8::new(b[6]),
            AtomicU8::new(b[7]),
            AtomicU8::new(b[8]),
            AtomicU8::new(b[9]),
        ])
    }
}

static CUSTOM_ROWS: [Row; PART_COUNT] = [
    Row::from_bytes(DEFAULT_ROWS[0]),
    Row::from_bytes(DEFAULT_ROWS[1]),
    Row::from_bytes(DEFAULT_ROWS[2]),
    Row::from_bytes(DEFAULT_ROWS[3]),
    Row::from_bytes(DEFAULT_ROWS[4]),
];

#[inline]
pub fn row_ptr(part: usize) -> u32 {
    if part >= PART_COUNT {
        return 0;
    }
    CUSTOM_ROWS[part].0.as_ptr() as u32
}

#[inline]
pub fn get(part: usize, col: usize) -> u8 {
    if part >= PART_COUNT || col >= ROW_BYTES {
        return 0;
    }
    CUSTOM_ROWS[part].0[col].load(Relaxed)
}

#[inline]
pub fn set(part: usize, col: usize, value: i32) {
    if part >= PART_COUNT || col >= 8 {
        return;
    }
    CUSTOM_ROWS[part].0[col].store(value.clamp(0, HZ_MAX) as u8, Relaxed);
}

pub fn apply_preset(preset_idx: usize) {
    let Some(table) = PRESETS.get(preset_idx) else {
        return;
    };
    for p in 0..PART_COUNT {
        for &col in &EDIT_COLS {
            CUSTOM_ROWS[p].0[col].store(table[p][col], Relaxed);
        }
    }
}

pub fn reset_part(part: usize) {
    if part >= PART_COUNT {
        return;
    }
    for &col in &EDIT_COLS {
        CUSTOM_ROWS[part].0[col].store(DEFAULT_ROWS[part][col], Relaxed);
    }
}

pub fn copy_part_to_all(src_part: usize) {
    if src_part >= PART_COUNT {
        return;
    }
    let mut vals = [0u8; 8];
    for (i, &col) in EDIT_COLS.iter().enumerate() {
        vals[i] = CUSTOM_ROWS[src_part].0[col].load(Relaxed);
    }
    for p in 0..PART_COUNT {
        for (i, &col) in EDIT_COLS.iter().enumerate() {
            CUSTOM_ROWS[p].0[col].store(vals[i], Relaxed);
        }
    }
}

pub fn reset_all() {
    CUSTOM_ENABLED.store(true, Relaxed);
    apply_preset(PRESET_DEFAULT);
}

/// 若当前 5 部位 8 项伤害肉质完全匹配某个内置预设, 返回其下标(用于菜单蓝底高亮)。
pub fn active_preset() -> Option<usize> {
    for (idx, table) in PRESETS.iter().enumerate() {
        let mut matched = true;
        'outer: for p in 0..PART_COUNT {
            for &col in &EDIT_COLS {
                if CUSTOM_ROWS[p].0[col].load(Relaxed) != table[p][col] {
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

/// 每帧在 `practice::tick` 中将机关蛙的 `param + 0x418 + part*4` 指针与当前自定义状态同步。
/// 首次见到该怪物时先快照其原生 `dttune` 指针与气绝/减气字节, 关闭开关时自动恢复原生指针。
pub fn sync_enemy(param: u32, orig_ptrs: &mut [u32; PART_COUNT]) {
    let table_addr = param + PARAM_HZ_PTRS_OFF;
    if !mem::mapped_integer(table_addr, (PART_COUNT * 4) as u32, true) {
        return;
    }
    let enabled = CUSTOM_ENABLED.load(Relaxed);
    for p in 0..PART_COUNT {
        let slot = table_addr + (p as u32) * 4;
        let custom = row_ptr(p);
        let Some(cur) = game::read_u32(slot) else {
            continue;
        };
        if orig_ptrs[p] == 0 && cur != 0 && cur != custom {
            orig_ptrs[p] = cur;
            // 同步保留原生 dttune 中的气绝(+8)与减气(+9)字节
            if mem::mapped_integer(cur + COL_STUN as u32, 2, false) {
                if let Some(stun) = game::read_u8(cur + COL_STUN as u32) {
                    CUSTOM_ROWS[p].0[COL_STUN].store(stun, Relaxed);
                }
                if let Some(exh) = game::read_u8(cur + COL_EXHAUST as u32) {
                    CUSTOM_ROWS[p].0[COL_EXHAUST].store(exh, Relaxed);
                }
            }
        }

        if enabled {
            if cur != custom {
                let _ = game::write_u32(slot, custom);
            }
        } else if orig_ptrs[p] != 0 && cur == custom {
            let _ = game::write_u32(slot, orig_ptrs[p]);
        }
    }
}
