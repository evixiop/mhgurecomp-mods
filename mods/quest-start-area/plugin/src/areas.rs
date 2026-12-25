//! 全 28 张地图的真实有效区域表与可达性判定。
//!
//! 每张地图的有效区域由 `romfs` 四处数据交叉核对一致（`tests/test_quest_start_area.py` 复核）：
//! - `arc/stage/mXXd/aYY.arc`（以及存在昼夜变体的 `mXXn/aYY.arc`）
//! - `loc/arc/stage/map_com/mXX.arc` 里的 `SIS`（`mXXaYYd-info`，含默认出生坐标与区域切换触发器）
//! - `loc/arc/stage/map_com/mXX.arc` 里的地面碰撞（`a-g00`）
//! - `chS/arc/stage/mapUI/mXXd/aYY_ui_chS.arc`
//!
//! 相对旧版仅取游戏随机出发表 `main+0x1753B60` 的最大值，完整地图表：
//! - 放开了 `m02` 森丘 12 区、`m04` 溪流 9 区、`m06` 孤岛 9~10 区；
//! - 补齐了原出发表为 `NULL` 的单区斗技场/古龙图（`m09`/`m10`/`m15`/`m25`/`m27`：`0..=1`）和要塞（`m26`：`0..=2`）；
//! - 保留了对 `m26` 3 区的拦截（`a03.arc` 存在但无 `SIS`/碰撞/`mapUI`）与 `m00` 的拦截（无任务使用且 0 区无 `SIS`）；
//! - 基于 `SIS` 出入口有向图额外标注了单向秘境区、无徒步回营出口的战斗区和要塞后半区。
//!
//! `main+0x3AD988` 的地图下标计算（MHGU 1.4.0）：
//!
//! ```text
//! 3ad9a0 e1d601d0  ldrsb r0, [r6, #0x10]      ; quest+0x10 (有符号; >= 100 表示夜晚)
//!                  ... r0 % 100, 再 % 28 ...
//! 3ad9dc e6ef7074  uxtb  r7, r4               ; r7 = 地图下标
//! 3ad9e0 e357001b  cmp   r7, #0x1b            ; 地图下标 > 27 → 返回 0
//! 3ad9e8 e1d601d1  ldrsb r0, [r6, #0x11]      ; 区域类型: 0=营地, 1=随机, 2=特殊固定
//! ```

/// 地图数（`CMP R7, #0x1B` → 下标 `0..=27`）。
pub const MAP_COUNT: usize = 28;

/// 所有地图里的最大有效区域 ID（`m02` 山林/森丘的 12 区）。
pub const AREA_MAX: u32 = 12;

/// 单张地图的静态区域元数据。
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct MapInfo {
    /// 合法且资源齐全的最大区域 ID（有效范围为 `0..=max_area`）。
    pub max_area: u8,
    /// `SIS` 中从营地 0 徒步不可达、但出生后可跳出的单向秘境区。
    pub one_way_secret: Option<u8>,
    /// `SIS` 中无徒步区域切换出口的战斗区（仅能靠回家玉/猫车回营地）。
    pub no_exit_area: Option<u8>,
    /// 阶段受限的特殊区域（`m26` 要塞 2 区：老山龙后半段区域）。
    pub phase_gated_area: Option<u8>,
}

const fn map(
    max_area: u8,
    one_way_secret: Option<u8>,
    no_exit_area: Option<u8>,
    phase_gated_area: Option<u8>,
) -> Option<MapInfo> {
    Some(MapInfo {
        max_area,
        one_way_secret,
        no_exit_area,
        phase_gated_area,
    })
}

/// 完整 28 张地图的区域表（下标 0..=27）。`None` = `m00`（测试图，无任务使用，不覆盖）。
pub const MAP_TABLE: [Option<MapInfo>; MAP_COUNT] = [
    None,                           // 0:  unused (m00)
    map(11, None, None, None),      // 1:  古代森林 / Jurassic Frontier
    map(12, None, None, None),      // 2:  山林(森丘) / Verdant Hills
    map(9, Some(9), None, None),    // 3:  雪山 / Arctic Ridge (9 = 单向秘境)
    map(9, None, None, None),       // 4:  溪流 / Misty Peaks
    map(11, None, None, None),      // 5:  旧沙漠 / Dunes
    map(10, None, None, None),      // 6:  孤岛 / Deserted Island
    map(10, Some(10), None, None),  // 7:  沼泽 / Marshlands (10 = 单向秘境)
    map(11, Some(11), None, None),  // 8:  火山 / Volcano (11 = 单向秘境)
    map(1, None, Some(1), None),    // 9:  斗技场 / Arena
    map(1, None, Some(1), None),    // 10: 立体斗技场 / Slayground
    map(10, None, None, None),      // 11: 原生林 / Primal Forest
    map(10, None, None, None),      // 12: 地底火山 / Volcanic Hollow
    map(10, None, None, None),      // 13: 遗迹平原 / Ancestral Steppe
    map(9, None, None, None),       // 14: 冰海 / Frozen Seaway
    map(1, None, Some(1), None),    // 15: 水上斗技场 / Water Arena
    map(1, None, None, None),       // 16: 禁入区域 / Sanctuary (1 区可徒步回营地)
    map(1, None, Some(1), None),    // 17: 塔之秘境 / Forlorn Arena
    map(1, None, Some(1), None),    // 18: 灵峰 / Sacred Pinnacle
    map(1, None, Some(1), None),    // 19: 熔岩岛 / Ingle Isle
    map(1, None, Some(1), None),    // 20: 极圈 / Polar Field
    map(1, None, Some(1), None),    // 21: 龙之坟场 / Wyvern's End
    map(11, Some(11), None, None),  // 22: 沙漠 / Desert (11 = 单向秘境)
    map(10, None, None, None),      // 23: 密林 / Jungle
    map(9, None, None, None),       // 24: 无人山岭 / Ruined Pinnacle
    map(1, None, Some(1), None),    // 25: 修雷德城 / Castle Schrade
    map(2, None, None, Some(2)),    // 26: 要塞 / Fortress (3 区无 SIS/碰撞, 2 区为后半段)
    map(1, None, Some(1), None),    // 27: 要塞废墟 / Forlorn Citadel
];

/// 可达但需要提醒用户的特殊情况。
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum CautionKind {
    /// 单向秘境（可跳出，无法从营地徒步返回）。
    OneWaySecret,
    /// 无徒步回营出口的战斗区（仅能靠回家玉或猫车回营地）。
    NoWalkExit,
    /// 要塞 2 区（老山龙后半段区域，需注意阶段机制）。
    FortressPhase2,
    /// 用户勾选了强制覆盖 `area_type == 2` 任务。
    ForcedType2,
}

/// 不可覆盖（出发时保留游戏默认区域）的原因。
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum SkipReason {
    /// 目标区域超过该地图最大有效区域 ID。
    OverMapLimit { max: u8 },
    /// 地图下标无效或无资源表（如 `m00`）。
    UnsupportedMap,
    /// `area_type == 2` 且未勾选强制覆盖。
    Type2Disabled,
    /// 未知的 `area_type` 值（非 0 / 1 / 2）。
    UnknownAreaType,
}

/// 所选区域对某个任务的可达性判定结论（接任务检查、出发 hook、菜单实时状态共用）。
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Verdict {
    /// 正常可达，出发时会覆盖为目标区域。
    Reachable,
    /// 可达且出发时会覆盖，但属于特殊区域/强制模式。
    Caution(CautionKind),
    /// 不可达或按安全策略跳过，出发时保留游戏默认区域。
    Skipped(SkipReason),
}

impl Verdict {
    /// 出发 hook 是否应当用目标区域覆盖游戏返回值。
    pub fn should_override(self) -> bool {
        matches!(self, Self::Reachable | Self::Caution(_))
    }
}

/// 与游戏相同的地图下标计算：`((i8)quest[0x10] % 100) % 28`，截成 u8。
/// 返回 `None` 对应游戏里 `CMP R7, #0x1B; BHI` 的分支。
pub fn map_index(raw: i8) -> Option<usize> {
    let index = (((raw as i32) % 100) % MAP_COUNT as i32) as u8 as usize;
    (index < MAP_COUNT).then_some(index)
}

/// `raw_map >= 100` 表示夜晚变体（如 `101 = m01n`）。
pub fn is_night(raw: i8) -> bool {
    raw >= 100
}

/// 查询地图元数据。
pub fn map_info(map: usize) -> Option<MapInfo> {
    MAP_TABLE.get(map).copied().flatten()
}

/// 该地图允许的最大区域 ID。
pub fn area_limit(map: usize) -> Option<u32> {
    map_info(map).map(|info| u32::from(info.max_area))
}

/// 统一判定：给定任务头的 `raw_map`、`area_type` 与当前设置 `target` / `force_type2`，
/// 返回所选区域是否可达及是否会在出发时覆盖。
pub fn evaluate(raw_map: i8, area_type: i8, target: u32, force_type2: bool) -> Verdict {
    let Some(info) = map_index(raw_map).and_then(map_info) else {
        return Verdict::Skipped(SkipReason::UnsupportedMap);
    };
    if target > u32::from(info.max_area) {
        return Verdict::Skipped(SkipReason::OverMapLimit { max: info.max_area });
    }
    match area_type {
        0 | 1 => {}
        2 if force_type2 => return Verdict::Caution(CautionKind::ForcedType2),
        2 => return Verdict::Skipped(SkipReason::Type2Disabled),
        _ => return Verdict::Skipped(SkipReason::UnknownAreaType),
    }
    let area = target as u8;
    if info.one_way_secret == Some(area) {
        return Verdict::Caution(CautionKind::OneWaySecret);
    }
    if info.no_exit_area == Some(area) {
        return Verdict::Caution(CautionKind::NoWalkExit);
    }
    if info.phase_gated_area == Some(area) {
        return Verdict::Caution(CautionKind::FortressPhase2);
    }
    Verdict::Reachable
}
