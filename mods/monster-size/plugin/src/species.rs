//! MHGU 1.4.0 全部 94 只大型怪物体型基准、大小金银冠阈值及 52 张随机表精确掩码。
//!
//! 由 `mods/monster-size/scripts/export_size_data.py` 从 `em_size_scale_data.rEmSizeCalcTblElement`、
//! `em_size_yure_data.rEmSizeYureTbl` 与 `main/memory.bin` (`main+0x1597EA4`、`main+0x55FF98`、`main+0x3A7640`) 自动生成，请勿手改。

/// 无大小冠固定体型大型怪物（`main+0x3A7640` 跳过体型记录）。
pub const FLAG_NO_CROWN: u8 = 1 << 0;
/// 结算时归入原种公会名片的变种（`main+0x55FF98`：激昂/怒食/猛爆/浑沌）。
pub const FLAG_MERGED: u8 = 1 << 1;
/// 全任务合法集合含 `Q0011105` `×1.5` 离散扩展（野猪王 `132..=187%` 且 `(pct - 132) % 3 != 2`）。
pub const FLAG_HAS_X15: u8 = 1 << 2;

/// 体型预设模式编号（0 = 自定义/按序号，1..=7 = 预设）。
pub const MODE_CUSTOM: u8 = 0;
pub const MODE_NATIVE: u8 = 1;
pub const MODE_LEGAL_MIN: u8 = 2;
pub const MODE_SMALL_GOLD: u8 = 3;
pub const MODE_STANDARD: u8 = 4;
pub const MODE_LARGE_SILVER: u8 = 5;
pub const MODE_LARGE_GOLD: u8 = 6;
pub const MODE_LEGAL_MAX: u8 = 7;
pub const MODE_COUNT: usize = 8;

/// `em_size_yure_data.rEmSizeYureTbl` 52 张随机表的百分比范围（`88..=130%`，43 位恰好装入 `u64`）。
pub const YURE_BASE: u8 = 88;
pub const YURE_MAX: u8 = 130;
pub const YURE_TABLE_COUNT: usize = 52;

/// 每张 `rEmSizeYureTbl[i]` 中权重 `> 0` 的精确百分比位掩码（bit `pct - 88`）。
pub static YURE_MASKS: [u64; YURE_TABLE_COUNT] = [
    0x00000001000, // tbl  0: 100..=100%
    0x0000001FF00, // tbl  1: 96..=104%
    0x0003FFFFFFC, // tbl  2: 90..=117%
    0x00FFFFFFFFC, // tbl  3: 90..=123%
    0x03FFFFFFFFF, // tbl  4: 88..=125%
    0x03FFFFFFFFF, // tbl  5: 88..=125%
    0x0003FFFFFFC, // tbl  6: 90..=117%
    0x03FFFFFFFFF, // tbl  7: 88..=125%
    0x0003FFFFFFC, // tbl  8: 90..=117%
    0x03FFFFFFFFF, // tbl  9: 88..=125%
    0x00FFFFFFE00, // tbl 10: 97..=123%
    0x03FFFFFFF80, // tbl 11: 95..=125%
    0x03FFFFFFF80, // tbl 12: 95..=125%
    0x0003FFFFFFC, // tbl 13: 90..=117%
    0x00FFFFFFFFC, // tbl 14: 90..=123%
    0x03FFFFFFFFF, // tbl 15: 88..=125%
    0x03FFFFFFFFF, // tbl 16: 88..=125%
    0x00000FFFFFC, // tbl 17: 90..=111%
    0x0000FFFFFFF, // tbl 18: 88..=115%
    0x00000FFFFFC, // tbl 19: 90..=111%
    0x0001FFFFFFF, // tbl 20: 88..=116%
    0x0001FFFFFFF, // tbl 21: 88..=116%
    0x7FFFFFFFFFF, // tbl 22: 88..=130%
    0x7FFFFFFFFFF, // tbl 23: 88..=130%
    0x0000001FF00, // tbl 24: 96..=104%
    0x0000007FF00, // tbl 25: 96..=106%
    0x000003FFF80, // tbl 26: 95..=109%
    0x000007FFF80, // tbl 27: 95..=110%
    0x000007FFC00, // tbl 28: 98..=110%
    0x000FFFFFE00, // tbl 29: 97..=119%
    0x00FFFFFFF80, // tbl 30: 95..=123%
    0x03FFFFFFF80, // tbl 31: 95..=125%
    0x000007FFC00, // tbl 32: 98..=110%
    0x0001FFFFE00, // tbl 33: 97..=116%
    0x000FFFFFF80, // tbl 34: 95..=119%
    0x001FFFFFF80, // tbl 35: 95..=120%
    0x03FFFFFFFFF, // tbl 36: 88..=125%
    0x0000FFFFFFF, // tbl 37: 88..=115%
    0x7FFFFFFFFFF, // tbl 38: 88..=130%
    0x7FFFFFFFF07, // tbl 39: 88..=130% (gaps: 91..=95%)
    0x000007FFF80, // tbl 40: 95..=110%
    0x000007FFF80, // tbl 41: 95..=110%
    0x03FFFFFFF80, // tbl 42: 95..=125%
    0x03FFFFFFF80, // tbl 43: 95..=125%
    0x001FFFFFF80, // tbl 44: 95..=120%
    0x001FFFFFF80, // tbl 45: 95..=120%
    0x000FFFFFFFF, // tbl 46: 88..=119%
    0x000FFFFFFFF, // tbl 47: 88..=119%
    0x0000FFFFF80, // tbl 48: 95..=115%
    0x0000FFFFF80, // tbl 49: 95..=115%
    0x03FFFC00000, // tbl 50: 110..=125%
    0x0000000FFFF, // tbl 51: 88..=103%
];

/// 单张随机表（含怪物初始化倍率修饰）的可选体型摘要，供提醒与菜单展示。
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct YureRangeSummary {
    pub min_pct: u16,
    pub max_pct: u16,
    /// 若表内存在零权重中段缺口（如 39 号表 `91..=95%`），记录缺口起止百分比；否则均为 0。
    pub gap_start: u8,
    pub gap_end: u8,
    /// 怪物初始化乘法倍率 ×10（`0` = 无，`15` = 野猪王 ×1.5，`14` = 猛爆碎龙 ×1.4）。
    pub mult_x10: u8,
}

/// 精确判断 `rEmSizeYureTbl[scale_table]`（含 `0x001E/sub=1` ×1.5 与 `0x053F` ×1.4）能否抽到 `pct`。
pub fn yure_contains(scale_table: u8, em_type: u16, sub_type: u8, pct: u32) -> bool {
    let idx = scale_table as usize;
    if idx == 0 || idx >= YURE_TABLE_COUNT {
        return false;
    }
    let mask = YURE_MASKS[idx];
    if em_type == 0x001E && sub_type == 1 {
        let min_scaled = (YURE_BASE as u32 * 3) / 2;
        let max_scaled = (YURE_MAX as u32 * 3) / 2;
        if pct < min_scaled || pct > max_scaled {
            return false;
        }
        let b0 = (pct * 2) / 3;
        for b in b0..=(b0 + 1) {
            if b >= YURE_BASE as u32
                && b <= YURE_MAX as u32
                && ((mask >> (b - YURE_BASE as u32)) & 1) != 0
                && (b * 3) / 2 == pct
            {
                return true;
            }
        }
        return false;
    }
    if em_type == 0x053F {
        for k in 0..=(YURE_MAX - YURE_BASE) as u32 {
            if ((mask >> k) & 1) != 0 && ((YURE_BASE as u32 + k) * 140) / 100 == pct {
                return true;
            }
        }
        return false;
    }
    if pct < YURE_BASE as u32 || pct > YURE_MAX as u32 {
        return false;
    }
    ((mask >> (pct - YURE_BASE as u32)) & 1) != 0
}

/// 返回 `rEmSizeYureTbl[scale_table]`（含怪物倍率修饰）的最小/最大比例与中段零权重缺口。
pub fn yure_summary(scale_table: u8, em_type: u16, sub_type: u8) -> Option<YureRangeSummary> {
    let idx = scale_table as usize;
    if idx == 0 || idx >= YURE_TABLE_COUNT {
        return None;
    }
    let mask = YURE_MASKS[idx];
    if mask == 0 {
        return None;
    }
    let lo = mask.trailing_zeros();
    let hi = 63 - mask.leading_zeros();
    let raw_min = YURE_BASE as u32 + lo;
    let raw_max = YURE_BASE as u32 + hi;
    if em_type == 0x001E && sub_type == 1 {
        return Some(YureRangeSummary {
            min_pct: ((raw_min * 3) / 2) as u16,
            max_pct: ((raw_max * 3) / 2) as u16,
            gap_start: 0,
            gap_end: 0,
            mult_x10: 15,
        });
    }
    if em_type == 0x053F {
        return Some(YureRangeSummary {
            min_pct: ((raw_min * 140) / 100) as u16,
            max_pct: ((raw_max * 140) / 100) as u16,
            gap_start: 0,
            gap_end: 0,
            mult_x10: 14,
        });
    }
    let span = hi - lo + 1;
    let full = ((1u64 << span) - 1) << lo;
    let missing = full & !mask;
    let (gap_start, gap_end) = if missing != 0 {
        ((YURE_BASE as u32 + missing.trailing_zeros()) as u8, (YURE_BASE as u32 + 63 - missing.leading_zeros()) as u8)
    } else {
        (0, 0)
    };
    Some(YureRangeSummary {
        min_pct: raw_min as u16,
        max_pct: raw_max as u16,
        gap_start,
        gap_end,
        mult_x10: 0,
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Crown {
    None = 0,
    SmallGold = 1,
    LargeSilver = 2,
    LargeGold = 3,
    NoCrownSpecies = 4,
}

#[derive(Clone, Copy)]
pub struct SpeciesInfo {
    /// `actor+0xB5F0` 低 16 位 (`(variant << 8) | species`)。
    pub em_type: u16,
    /// 游戏 `mTrueSize` 的精确 IEEE-754 `f32` 位模式（cm）；0 = 无体型（阁螳螂机甲）。
    pub base_cm_bits: u32,
    /// 小金冠阈值（`<=` 判小金，`main+0x673A4`）；无冠种为 0。
    pub small_gold: u8,
    /// 大银冠阈值（`>=` 判大银）；无冠种为 0。
    pub large_silver: u8,
    /// 大金冠阈值（`>=` 判大金）；无冠种为 0。
    pub large_gold: u8,
    /// 常规随机表下限 `mQuestSizeMin * 100`（供“最小合法”预设使用）；无冠种为 100。
    pub std_min: u8,
    /// 常规随机表上限 `mQuestSizeMax * 100`（供“最大合法”预设使用）；无冠种为 100。
    pub std_max: u8,
    /// 全任务可达合法下限（含官方配信、15 日版联动配信与代码硬编码，共 12 冠种扩展）；无冠种为 100。
    pub legal_min: u8,
    /// 全任务可达合法上限（含官方配信、15 日版联动配信与代码硬编码，共 12 冠种扩展）；无冠种为 100。
    pub legal_max: u8,
    /// 孤立合法活动/变种极值（如巨兽 `20`、铠龙/角龙/泡狐龙 `30`、夜鸟 `50`、碎龙 `140`、岩龙/跳狗龙王 `160`；0 = 无孤立点）。
    pub extra_pct: u8,
    pub flags: u8,
    pub name_en: &'static str,
    pub name_zh: &'static str,
}

impl SpeciesInfo {
    #[inline]
    pub const fn is_no_crown(&self) -> bool {
        self.flags & FLAG_NO_CROWN != 0
    }

    #[inline]
    pub const fn is_merged(&self) -> bool {
        self.flags & FLAG_MERGED != 0
    }

    #[inline]
    pub const fn has_x15(&self) -> bool {
        self.flags & FLAG_HAS_X15 != 0
    }

    /// 精确判断 `pct` 是否属于该物种在 MHGU 1.4.0 全正式任务中可达的合法公会名片体型（含 9 物种中段断层校验）。
    #[inline]
    pub const fn is_globally_legal(&self, pct: u32) -> bool {
        if self.is_no_crown() || self.small_gold == 0 {
            return true;
        }
        if self.extra_pct != 0 {
            return (pct >= self.std_min as u32 && pct <= self.std_max as u32)
                || pct == self.extra_pct as u32;
        }
        if self.has_x15() {
            if pct >= self.std_min as u32 && pct <= self.std_max as u32 {
                return true;
            }
            return pct >= 132 && pct <= 187 && (pct - 132) % 3 != 2;
        }
        pct >= self.legal_min as u32 && pct <= self.legal_max as u32
    }

    #[inline]
    pub fn base_cm(&self) -> f32 {
        f32::from_bits(self.base_cm_bits)
    }

    /// 精确复现 `main+0x67310`：`((float)pct / 100.0f) * mTrueSize`。
    #[inline]
    pub fn cm(&self, pct: u32) -> f32 {
        ((pct as f32) / 100.0_f32) * self.base_cm()
    }

    /// 精确复现 `main+0x67310` 金银冠判定。
    #[inline]
    pub fn crown(&self, pct: u32) -> Crown {
        if self.is_no_crown() || self.small_gold == 0 {
            return Crown::NoCrownSpecies;
        }
        if pct <= self.small_gold as u32 {
            Crown::SmallGold
        } else if pct >= self.large_gold as u32 {
            Crown::LargeGold
        } else if pct >= self.large_silver as u32 {
            Crown::LargeSilver
        } else {
            Crown::None
        }
    }

    /// 按预设模式解析该物种的目标百分比；`None` 表示保持/恢复原生。
    /// 最小/最大合法预设采用常规随机表区间 (`std_min..std_max`)，避免将巨兽/铠龙等一键设为极端活动尺寸。
    #[inline]
    pub fn resolve_preset(&self, mode: u8) -> Option<u32> {
        match mode {
            MODE_LEGAL_MIN => (!self.is_no_crown() && self.std_min > 0).then_some(self.std_min as u32),
            MODE_SMALL_GOLD => (!self.is_no_crown() && self.small_gold > 0).then_some(self.small_gold as u32),
            MODE_STANDARD => Some(100),
            MODE_LARGE_SILVER => (!self.is_no_crown() && self.large_silver > 0).then_some(self.large_silver as u32),
            MODE_LARGE_GOLD => (!self.is_no_crown() && self.large_gold > 0).then_some(self.large_gold as u32),
            MODE_LEGAL_MAX => (!self.is_no_crown() && self.std_max > 0).then_some(self.std_max as u32),
            _ => None,
        }
    }
}

/// 精确复现 `main+0x3A61B4`：`(u32)((scale + 0.001f) * 100.0f)`。
#[inline]
pub fn scale_to_pct(bits: u32) -> u32 {
    let s = f32::from_bits(bits);
    if !s.is_finite() || s <= 0.0_f32 {
        return 0;
    }
    let scaled = (s + 0.001_f32) * 100.0_f32;
    if scaled >= 9999.0_f32 { 9999 } else { scaled as u32 }
}

/// 按 `em_type` 升序排列的全部 94 只大型怪物，支持二分查找。
pub const SPECIES_COUNT: usize = 94;
pub static SPECIES: [SpeciesInfo; SPECIES_COUNT] = [
    SpeciesInfo { em_type: 0x0001, base_cm_bits: 0x44CEC99A, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Rathian", name_zh: "雌火龙" }, // 1654.30 cm
    SpeciesInfo { em_type: 0x0002, base_cm_bits: 0x44D5E99A, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 130, extra_pct: 0, flags: 0, name_en: "Rathalos", name_zh: "火龙" }, // 1711.30 cm
    SpeciesInfo { em_type: 0x0003, base_cm_bits: 0x4459F99A, small_gold: 90, large_silver: 109, large_gold: 114, std_min: 88, std_max: 116, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Khezu", name_zh: "白电" }, // 871.90 cm
    SpeciesInfo { em_type: 0x0004, base_cm_bits: 0x44B25000, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 160, extra_pct: 160, flags: 0, name_en: "Basarios", name_zh: "岩龙" }, // 1426.50 cm
    SpeciesInfo { em_type: 0x0005, base_cm_bits: 0x45032B33, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 30, legal_max: 125, extra_pct: 30, flags: 0, name_en: "Gravios", name_zh: "铠龙" }, // 2098.70 cm
    SpeciesInfo { em_type: 0x0007, base_cm_bits: 0x44F92000, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 30, legal_max: 125, extra_pct: 30, flags: 0, name_en: "Diablos", name_zh: "角龙" }, // 1993.00 cm
    SpeciesInfo { em_type: 0x0008, base_cm_bits: 0x4460A666, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Yian Kut-Ku", name_zh: "怪鸟" }, // 898.60 cm
    SpeciesInfo { em_type: 0x0009, base_cm_bits: 0x4477B99A, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Gypceros", name_zh: "毒怪鸟" }, // 990.90 cm
    SpeciesInfo { em_type: 0x000A, base_cm_bits: 0x45240D48, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Plesioth", name_zh: "水龙" }, // 2624.83 cm
    SpeciesInfo { em_type: 0x000B, base_cm_bits: 0x44097333, small_gold: 90, large_silver: 117, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Kirin", name_zh: "麒麟" }, // 549.80 cm
    SpeciesInfo { em_type: 0x000C, base_cm_bits: 0x45D97E52, small_gold: 0, large_silver: 0, large_gold: 0, std_min: 100, std_max: 100, legal_min: 100, legal_max: 100, extra_pct: 0, flags: 1, name_en: "Lao-Shan Lung", name_zh: "老山龙" }, // 6959.79 cm
    SpeciesInfo { em_type: 0x000D, base_cm_bits: 0x458074CD, small_gold: 0, large_silver: 0, large_gold: 0, std_min: 100, std_max: 100, legal_min: 100, legal_max: 100, extra_pct: 0, flags: 1, name_en: "Fatalis", name_zh: "黑龙" }, // 4110.60 cm
    SpeciesInfo { em_type: 0x000E, base_cm_bits: 0x44590CCD, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Velocidrome", name_zh: "蓝速龙王" }, // 868.20 cm
    SpeciesInfo { em_type: 0x000F, base_cm_bits: 0x44582000, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Gendrome", name_zh: "黄速龙王" }, // 864.50 cm
    SpeciesInfo { em_type: 0x0010, base_cm_bits: 0x4463ECCD, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Iodrome", name_zh: "红速龙王" }, // 911.70 cm
    SpeciesInfo { em_type: 0x0011, base_cm_bits: 0x44D1B333, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Cephadrome", name_zh: "砂龙王" }, // 1677.60 cm
    SpeciesInfo { em_type: 0x0012, base_cm_bits: 0x44AE7333, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Yian Garuga", name_zh: "黑狼鸟" }, // 1395.60 cm
    SpeciesInfo { em_type: 0x0013, base_cm_bits: 0x43F78000, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Daimyo Hermitaur", name_zh: "大名盾蟹" }, // 495.00 cm
    SpeciesInfo { em_type: 0x0014, base_cm_bits: 0x44157F5C, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Shogun Ceanataur", name_zh: "将军镰蟹" }, // 597.99 cm
    SpeciesInfo { em_type: 0x0015, base_cm_bits: 0x44760000, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Congalala", name_zh: "桃毛兽王" }, // 984.00 cm
    SpeciesInfo { em_type: 0x0016, base_cm_bits: 0x4456FA3D, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Blangonga", name_zh: "雪狮子王" }, // 859.91 cm
    SpeciesInfo { em_type: 0x0017, base_cm_bits: 0x44716666, small_gold: 90, large_silver: 117, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Rajang", name_zh: "金狮子" }, // 965.60 cm
    SpeciesInfo { em_type: 0x0018, base_cm_bits: 0x44E1299A, small_gold: 90, large_silver: 117, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Kushala Daora", name_zh: "钢龙" }, // 1801.30 cm
    SpeciesInfo { em_type: 0x0019, base_cm_bits: 0x44F92000, small_gold: 90, large_silver: 117, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Chameleos", name_zh: "霞龙" }, // 1993.00 cm
    SpeciesInfo { em_type: 0x001B, base_cm_bits: 0x44D9799A, small_gold: 90, large_silver: 117, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Teostra", name_zh: "炎王龙" }, // 1739.80 cm
    SpeciesInfo { em_type: 0x001E, base_cm_bits: 0x440D7666, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 187, extra_pct: 0, flags: 4, name_en: "Bulldrome", name_zh: "野猪王" }, // 565.85 cm
    SpeciesInfo { em_type: 0x0020, base_cm_bits: 0x44D8ECCD, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Tigrex", name_zh: "轰龙" }, // 1735.40 cm
    SpeciesInfo { em_type: 0x0021, base_cm_bits: 0x453E9000, small_gold: 0, large_silver: 0, large_gold: 0, std_min: 100, std_max: 100, legal_min: 100, legal_max: 100, extra_pct: 0, flags: 1, name_en: "Akantor", name_zh: "霸龙" }, // 3049.00 cm
    SpeciesInfo { em_type: 0x0022, base_cm_bits: 0x4458B000, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Giadrome", name_zh: "白速龙王" }, // 866.75 cm
    SpeciesInfo { em_type: 0x0024, base_cm_bits: 0x4501DAB8, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Lavasioth", name_zh: "熔岩龙" }, // 2077.67 cm
    SpeciesInfo { em_type: 0x0025, base_cm_bits: 0x44C84614, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Nargacuga", name_zh: "迅龙" }, // 1602.19 cm
    SpeciesInfo { em_type: 0x0026, base_cm_bits: 0x4547299A, small_gold: 0, large_silver: 0, large_gold: 0, std_min: 100, std_max: 100, legal_min: 100, legal_max: 100, extra_pct: 0, flags: 1, name_en: "Ukanlos", name_zh: "崩龙" }, // 3186.60 cm
    SpeciesInfo { em_type: 0x002A, base_cm_bits: 0x44E3B7AE, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Barioth", name_zh: "冰牙龙" }, // 1821.74 cm
    SpeciesInfo { em_type: 0x002B, base_cm_bits: 0x44FFD99A, small_gold: 90, large_silver: 120, large_gold: 128, std_min: 88, std_max: 130, legal_min: 88, legal_max: 130, extra_pct: 0, flags: 0, name_en: "Deviljho", name_zh: "恐暴龙" }, // 2046.80 cm
    SpeciesInfo { em_type: 0x002C, base_cm_bits: 0x44AFC614, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Barroth", name_zh: "土砂龙" }, // 1406.19 cm
    SpeciesInfo { em_type: 0x002D, base_cm_bits: 0x450256B8, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Uragaan", name_zh: "爆锤龙" }, // 2085.42 cm
    SpeciesInfo { em_type: 0x002E, base_cm_bits: 0x45258948, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Lagiacrus", name_zh: "海龙" }, // 2648.58 cm
    SpeciesInfo { em_type: 0x002F, base_cm_bits: 0x44C12A8F, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Royal Ludroth", name_zh: "水兽" }, // 1545.33 cm
    SpeciesInfo { em_type: 0x0031, base_cm_bits: 0x452B14F6, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Agnaktor", name_zh: "炎戈龙" }, // 2737.31 cm
    SpeciesInfo { em_type: 0x0032, base_cm_bits: 0x453387AE, small_gold: 0, large_silver: 0, large_gold: 0, std_min: 100, std_max: 100, legal_min: 100, legal_max: 100, extra_pct: 0, flags: 1, name_en: "Alatreon", name_zh: "煌黑龙" }, // 2872.48 cm
    SpeciesInfo { em_type: 0x0037, base_cm_bits: 0x45024333, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Duramboros", name_zh: "尾锤龙" }, // 2084.20 cm
    SpeciesInfo { em_type: 0x0038, base_cm_bits: 0x44FF0EB8, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Nibelsnarf", name_zh: "潜口龙" }, // 2040.46 cm
    SpeciesInfo { em_type: 0x0039, base_cm_bits: 0x44B5ECCD, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Zinogre", name_zh: "雷狼龙" }, // 1455.40 cm
    SpeciesInfo { em_type: 0x003A, base_cm_bits: 0x452337AE, small_gold: 0, large_silver: 0, large_gold: 0, std_min: 100, std_max: 100, legal_min: 100, legal_max: 100, extra_pct: 0, flags: 1, name_en: "Amatsu", name_zh: "岚龙" }, // 2611.48 cm
    SpeciesInfo { em_type: 0x003C, base_cm_bits: 0x440CA852, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Arzuros", name_zh: "青熊兽" }, // 562.63 cm
    SpeciesInfo { em_type: 0x003D, base_cm_bits: 0x4403D333, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Lagombi", name_zh: "白兔兽" }, // 527.30 cm
    SpeciesInfo { em_type: 0x003E, base_cm_bits: 0x442E2B85, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Volvidon", name_zh: "赤甲兽" }, // 696.68 cm
    SpeciesInfo { em_type: 0x003F, base_cm_bits: 0x44BE399A, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 140, extra_pct: 140, flags: 0, name_en: "Brachydios", name_zh: "碎龙" }, // 1521.80 cm
    SpeciesInfo { em_type: 0x0041, base_cm_bits: 0x445D8666, small_gold: 90, large_silver: 109, large_gold: 114, std_min: 88, std_max: 115, legal_min: 88, legal_max: 123, extra_pct: 0, flags: 0, name_en: "Kecha Wacha", name_zh: "奇猿狐" }, // 886.10 cm
    SpeciesInfo { em_type: 0x0042, base_cm_bits: 0x449E399A, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Tetsucabra", name_zh: "鬼蛙" }, // 1265.80 cm
    SpeciesInfo { em_type: 0x0043, base_cm_bits: 0x44BDF333, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Zamtrios", name_zh: "变形冰鲨" }, // 1519.60 cm
    SpeciesInfo { em_type: 0x0044, base_cm_bits: 0x457D7000, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Najarala", name_zh: "绞蛇龙" }, // 4055.00 cm
    SpeciesInfo { em_type: 0x0045, base_cm_bits: 0x44B4999A, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Seltas Queen", name_zh: "重甲虫" }, // 1444.80 cm
    SpeciesInfo { em_type: 0x0046, base_cm_bits: 0x4479B99A, small_gold: 90, large_silver: 112, large_gold: 118, std_min: 88, std_max: 119, legal_min: 88, legal_max: 119, extra_pct: 0, flags: 0, name_en: "Nerscylla", name_zh: "影蜘蛛" }, // 998.90 cm
    SpeciesInfo { em_type: 0x0047, base_cm_bits: 0x44DC1CCD, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Gore Magala", name_zh: "黑蚀龙" }, // 1760.90 cm
    SpeciesInfo { em_type: 0x0048, base_cm_bits: 0x44DE4333, small_gold: 90, large_silver: 117, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Shagaru Magala", name_zh: "天回龙" }, // 1778.10 cm
    SpeciesInfo { em_type: 0x004C, base_cm_bits: 0x4419F99A, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Seltas", name_zh: "穿甲虫" }, // 615.90 cm
    SpeciesInfo { em_type: 0x004D, base_cm_bits: 0x44D80333, small_gold: 90, large_silver: 109, large_gold: 114, std_min: 88, std_max: 115, legal_min: 88, legal_max: 115, extra_pct: 0, flags: 0, name_en: "Seregios", name_zh: "千刃龙" }, // 1728.10 cm
    SpeciesInfo { em_type: 0x004F, base_cm_bits: 0x4418EA3D, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 50, legal_max: 125, extra_pct: 50, flags: 0, name_en: "Malfestio", name_zh: "夜鸟" }, // 611.66 cm
    SpeciesInfo { em_type: 0x0050, base_cm_bits: 0x451EB7D7, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Glavenus", name_zh: "斩龙" }, // 2539.49 cm
    SpeciesInfo { em_type: 0x0051, base_cm_bits: 0x44DB6852, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Astalos", name_zh: "电龙" }, // 1755.26 cm
    SpeciesInfo { em_type: 0x0052, base_cm_bits: 0x44EBA3D7, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 30, legal_max: 125, extra_pct: 30, flags: 0, name_en: "Mizutsune", name_zh: "泡狐龙" }, // 1885.12 cm
    SpeciesInfo { em_type: 0x0053, base_cm_bits: 0x450E411F, small_gold: 90, large_silver: 109, large_gold: 114, std_min: 88, std_max: 115, legal_min: 20, legal_max: 115, extra_pct: 20, flags: 0, name_en: "Gammoth", name_zh: "巨兽" }, // 2276.07 cm
    SpeciesInfo { em_type: 0x0054, base_cm_bits: 0x45B5A6E1, small_gold: 0, large_silver: 0, large_gold: 0, std_min: 100, std_max: 100, legal_min: 100, legal_max: 100, extra_pct: 0, flags: 1, name_en: "Nakarkos", name_zh: "骸龙" }, // 5812.86 cm
    SpeciesInfo { em_type: 0x0055, base_cm_bits: 0x444753D7, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 160, extra_pct: 160, flags: 0, name_en: "Great Maccao", name_zh: "跳狗龙王" }, // 797.31 cm
    SpeciesInfo { em_type: 0x0056, base_cm_bits: 0x450DB59A, small_gold: 90, large_silver: 112, large_gold: 118, std_min: 88, std_max: 119, legal_min: 88, legal_max: 119, extra_pct: 0, flags: 0, name_en: "Valstrax", name_zh: "天彗龙" }, // 2267.35 cm
    SpeciesInfo { em_type: 0x0057, base_cm_bits: 0x00000000, small_gold: 0, large_silver: 0, large_gold: 0, std_min: 100, std_max: 100, legal_min: 100, legal_max: 100, extra_pct: 0, flags: 1, name_en: "Ahtal-Neset", name_zh: "阁螳螂-墟城(机甲)" }, // 0.00 cm
    SpeciesInfo { em_type: 0x0058, base_cm_bits: 0x4498F571, small_gold: 0, large_silver: 0, large_gold: 0, std_min: 100, std_max: 100, legal_min: 100, legal_max: 100, extra_pct: 0, flags: 1, name_en: "Ahtal-Ka", name_zh: "阁螳螂" }, // 1223.67 cm
    SpeciesInfo { em_type: 0x010D, base_cm_bits: 0x458074CD, small_gold: 0, large_silver: 0, large_gold: 0, std_min: 100, std_max: 100, legal_min: 100, legal_max: 100, extra_pct: 0, flags: 1, name_en: "Crimson Fatalis", name_zh: "红龙" }, // 4110.60 cm
    SpeciesInfo { em_type: 0x0201, base_cm_bits: 0x44CEC99A, small_gold: 97, large_silver: 117, large_gold: 123, std_min: 95, std_max: 125, legal_min: 95, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Gold Rathian", name_zh: "金火龙" }, // 1654.30 cm
    SpeciesInfo { em_type: 0x0202, base_cm_bits: 0x44D5E99A, small_gold: 97, large_silver: 117, large_gold: 123, std_min: 95, std_max: 125, legal_min: 95, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Silver Rathalos", name_zh: "银火龙" }, // 1711.30 cm
    SpeciesInfo { em_type: 0x020D, base_cm_bits: 0x4580B99A, small_gold: 0, large_silver: 0, large_gold: 0, std_min: 100, std_max: 100, legal_min: 100, legal_max: 100, extra_pct: 0, flags: 1, name_en: "Old Fatalis", name_zh: "祖龙" }, // 4119.20 cm
    SpeciesInfo { em_type: 0x0401, base_cm_bits: 0x45007AE1, small_gold: 96, large_silver: 105, large_gold: 109, std_min: 95, std_max: 110, legal_min: 95, legal_max: 110, extra_pct: 0, flags: 0, name_en: "Dreadqueen Rathian", name_zh: "紫毒姬雌火龙" }, // 2055.68 cm
    SpeciesInfo { em_type: 0x0402, base_cm_bits: 0x45009C7B, small_gold: 96, large_silver: 105, large_gold: 109, std_min: 95, std_max: 110, legal_min: 95, legal_max: 110, extra_pct: 0, flags: 0, name_en: "Dreadking Rathalos", name_zh: "黑炎王雄火龙" }, // 2057.78 cm
    SpeciesInfo { em_type: 0x0407, base_cm_bits: 0x4516959A, small_gold: 96, large_silver: 110, large_gold: 114, std_min: 95, std_max: 115, legal_min: 95, legal_max: 115, extra_pct: 0, flags: 0, name_en: "Bloodbath Diablos", name_zh: "鏖魔角龙" }, // 2409.35 cm
    SpeciesInfo { em_type: 0x0412, base_cm_bits: 0x44944A8F, small_gold: 97, large_silver: 117, large_gold: 123, std_min: 95, std_max: 125, legal_min: 95, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Deadeye Yian Garuga", name_zh: "独眼黑狼鸟" }, // 1186.33 cm
    SpeciesInfo { em_type: 0x0413, base_cm_bits: 0x44BAD75C, small_gold: 97, large_silver: 114, large_gold: 119, std_min: 95, std_max: 120, legal_min: 95, legal_max: 120, extra_pct: 0, flags: 0, name_en: "Stonefist Hermitaur", name_zh: "矛碎大名盾蟹" }, // 1494.73 cm
    SpeciesInfo { em_type: 0x0414, base_cm_bits: 0x442C1C29, small_gold: 96, large_silver: 110, large_gold: 114, std_min: 95, std_max: 115, legal_min: 95, legal_max: 115, extra_pct: 0, flags: 0, name_en: "Rustrazor Ceanataur", name_zh: "铠裂将军镰蟹" }, // 688.44 cm
    SpeciesInfo { em_type: 0x0420, base_cm_bits: 0x4504919A, small_gold: 96, large_silver: 105, large_gold: 109, std_min: 95, std_max: 110, legal_min: 95, legal_max: 110, extra_pct: 0, flags: 0, name_en: "Grimclaw Tigrex", name_zh: "荒钩爪轰龙" }, // 2121.10 cm
    SpeciesInfo { em_type: 0x0425, base_cm_bits: 0x44D4CA8F, small_gold: 97, large_silver: 117, large_gold: 123, std_min: 95, std_max: 125, legal_min: 95, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Silverwind Nargacuga", name_zh: "白疾风迅龙" }, // 1702.33 cm
    SpeciesInfo { em_type: 0x042D, base_cm_bits: 0x4525EBD7, small_gold: 96, large_silver: 105, large_gold: 109, std_min: 95, std_max: 110, legal_min: 95, legal_max: 110, extra_pct: 0, flags: 0, name_en: "Crystalbeard Uragaan", name_zh: "宝缠爆锤龙" }, // 2654.74 cm
    SpeciesInfo { em_type: 0x0439, base_cm_bits: 0x44BFCEB8, small_gold: 97, large_silver: 117, large_gold: 123, std_min: 95, std_max: 125, legal_min: 95, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Thunderlord Zinogre", name_zh: "金雷公雷狼龙" }, // 1534.46 cm
    SpeciesInfo { em_type: 0x043C, base_cm_bits: 0x444D95C3, small_gold: 96, large_silver: 105, large_gold: 109, std_min: 95, std_max: 110, legal_min: 95, legal_max: 110, extra_pct: 0, flags: 0, name_en: "Redhelm Arzuros", name_zh: "红盔青熊兽" }, // 822.34 cm
    SpeciesInfo { em_type: 0x043D, base_cm_bits: 0x441FDF5C, small_gold: 97, large_silver: 117, large_gold: 123, std_min: 95, std_max: 125, legal_min: 95, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Snowbaron Lagombi", name_zh: "大雪主白兔兽" }, // 639.49 cm
    SpeciesInfo { em_type: 0x0442, base_cm_bits: 0x44BD1D1F, small_gold: 96, large_silver: 105, large_gold: 109, std_min: 95, std_max: 110, legal_min: 95, legal_max: 110, extra_pct: 0, flags: 0, name_en: "Drilltusk Tetsucabra", name_zh: "岩穿鬼蛙" }, // 1512.91 cm
    SpeciesInfo { em_type: 0x044F, base_cm_bits: 0x44374148, small_gold: 97, large_silver: 117, large_gold: 123, std_min: 95, std_max: 125, legal_min: 95, legal_max: 125, extra_pct: 0, flags: 0, name_en: "Nightcloak Malfestio", name_zh: "胧隐夜鸟" }, // 733.02 cm
    SpeciesInfo { em_type: 0x0450, base_cm_bits: 0x45318D9A, small_gold: 97, large_silver: 114, large_gold: 119, std_min: 95, std_max: 120, legal_min: 95, legal_max: 120, extra_pct: 0, flags: 0, name_en: "Hellblade Glavenus", name_zh: "烬灭刃斩龙" }, // 2840.85 cm
    SpeciesInfo { em_type: 0x0451, base_cm_bits: 0x450AB6B8, small_gold: 96, large_silver: 105, large_gold: 109, std_min: 95, std_max: 110, legal_min: 95, legal_max: 110, extra_pct: 0, flags: 0, name_en: "Boltreaver Astalos", name_zh: "青电主电龙" }, // 2219.42 cm
    SpeciesInfo { em_type: 0x0452, base_cm_bits: 0x4517C800, small_gold: 97, large_silver: 110, large_gold: 114, std_min: 95, std_max: 115, legal_min: 95, legal_max: 115, extra_pct: 0, flags: 0, name_en: "Soulseer Mizutsune", name_zh: "天眼泡狐龙" }, // 2428.50 cm
    SpeciesInfo { em_type: 0x0453, base_cm_bits: 0x450E411F, small_gold: 97, large_silver: 110, large_gold: 114, std_min: 95, std_max: 115, legal_min: 95, legal_max: 115, extra_pct: 0, flags: 0, name_en: "Elderfrost Gammoth", name_zh: "银峰巨兽" }, // 2276.07 cm
    SpeciesInfo { em_type: 0x0517, base_cm_bits: 0x44716666, small_gold: 90, large_silver: 117, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 2, name_en: "Furious Rajang", name_zh: "金狮子(激昂)" }, // 965.60 cm
    SpeciesInfo { em_type: 0x052B, base_cm_bits: 0x44FFD99A, small_gold: 90, large_silver: 120, large_gold: 128, std_min: 88, std_max: 130, legal_min: 88, legal_max: 130, extra_pct: 0, flags: 2, name_en: "Savage Deviljho", name_zh: "恐暴龙(怒食)" }, // 2046.80 cm
    SpeciesInfo { em_type: 0x053F, base_cm_bits: 0x44BE399A, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 140, extra_pct: 140, flags: 2, name_en: "Raging Brachydios", name_zh: "碎龙(猛爆)" }, // 1521.80 cm
    SpeciesInfo { em_type: 0x0547, base_cm_bits: 0x44DC1CCD, small_gold: 90, large_silver: 115, large_gold: 123, std_min: 88, std_max: 125, legal_min: 88, legal_max: 125, extra_pct: 0, flags: 2, name_en: "Chaotic Gore Magala", name_zh: "黑蚀龙(浑沌)" }, // 1760.90 cm
];

/// 按 `actor+0xB5F0` 低 16 位二分查找物种表。
#[inline]
pub fn find(em_type: u16) -> Option<&'static SpeciesInfo> {
    let idx = SPECIES.binary_search_by_key(&em_type, |s| s.em_type).ok()?;
    SPECIES.get(idx)
}
