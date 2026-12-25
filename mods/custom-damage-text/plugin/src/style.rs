//! 飘字视觉样式、配色方案、排版模式与缓动曲线。
//!
//! 本模块只包含纯数据与纯数学计算, 不访问全局状态、不读菜单语言(与 `text.rs` 完全隔离),
//! 便于保持绘制逻辑清晰且零 panic。

use crate::game::{AFFINITY_CRITICAL, AFFINITY_FEEBLE, WEAK_HITZONE};
use crate::hit::{ELEM_DRAGON, ELEM_FIRE, ELEM_ICE, ELEM_THUNDER, ELEM_WATER};

/// 24 位 RGB 打包值的上限(`0x00RRGGBB`)。
pub const RGB_MAX: u32 = 0x00FF_FFFF;

/// 6 档命中质量: 弱点 / 非弱点 × 会心 / 不会心 / 负会心。
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// 弱点（会心）: 肉质 >= 45 且正会心(最高优先级视觉焦点)。
    CritWeak,
    /// 弱点（不会心）: 肉质 >= 45 且不会心。
    Weak,
    /// 弱点（负会心）: 肉质 >= 45 且负会心。
    FeebleWeak,
    /// 非弱点（会心）: 非弱点且正会心。
    Critical,
    /// 非弱点（不会心）: 非弱点且不会心。
    Normal,
    /// 非弱点（负会心）: 非弱点且负会心。
    Feeble,
}

impl Tone {
    /// 按游戏会心结果与真实物理肉质归档。
    pub fn classify(affinity: u8, has_hitzone: bool, zone: u8) -> Self {
        let weak = has_hitzone && zone >= WEAK_HITZONE;
        if affinity == AFFINITY_FEEBLE {
            return if weak { Self::FeebleWeak } else { Self::Feeble };
        }
        match (affinity == AFFINITY_CRITICAL, weak) {
            (true, true) => Self::CritWeak,
            (true, false) => Self::Critical,
            (false, true) => Self::Weak,
            (false, false) => Self::Normal,
        }
    }

    pub const fn is_critical(self) -> bool {
        matches!(self, Self::Critical | Self::CritWeak)
    }

    pub const fn is_weak(self) -> bool {
        matches!(self, Self::CritWeak | Self::Weak | Self::FeebleWeak)
    }

    /// 视觉与连击汇总优先级(越高越优先保留与展示)。
    pub const fn priority(self) -> u8 {
        match self {
            Self::CritWeak => 5,
            Self::Weak => 4,
            Self::Critical => 3,
            Self::Normal => 2,
            Self::FeebleWeak => 1,
            Self::Feeble => 0,
        }
    }

    pub const fn max_priority(self, other: Self) -> Self {
        if other.priority() > self.priority() { other } else { self }
    }

    /// 伤害数字相对基准字号的倍率(仅数字按档位缩放, 汉字招式名保持恒定字号以节省图集)。
    pub const fn number_scale(self) -> f32 {
        match self {
            Self::CritWeak => 1.20,
            Self::Critical => 1.12,
            Self::Weak => 1.05,
            Self::Normal => 1.00,
            Self::FeebleWeak => 0.95,
            Self::Feeble => 0.92,
        }
    }

    /// 从当前调色板取出 `(r, g, b)`。
    pub fn rgb(self, palette: &Palette) -> (u8, u8, u8) {
        let packed = match self {
            Self::CritWeak => palette.crit_weak,
            Self::Weak => palette.weak,
            Self::FeebleWeak => palette.feeble_weak,
            Self::Critical => palette.crit,
            Self::Normal => palette.normal,
            Self::Feeble => palette.feeble,
        };
        rgb_bytes(packed)
    }
}

/// 7 项配色(`0x00RRGGBB`): 招式名 + 弱点(会心 / 不会心 / 负会心) + 非弱点(会心 / 不会心 / 负会心)。
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    pub name: u32,
    pub crit_weak: u32,
    pub weak: u32,
    pub feeble_weak: u32,
    pub crit: u32,
    pub normal: u32,
    pub feeble: u32,
}

impl Palette {
    /// 原生风格: 招式名浅象牙白, 弱点 红/粉红/鲜紫, 非弱点 淡金/纯白/钢蓝。
    pub const NATIVE: Self = Self {
        name: 0x00F4_F6FA,
        crit_weak: 0x00FF_3B30,
        weak: 0x00FF_7EB6,
        feeble_weak: 0x00B4_5CFF,
        crit: 0x00FF_F0A6,
        normal: 0x00FF_FFFF,
        feeble: 0x004E_82D6,
    };

    /// 曙光风格(默认): 招式名冷灰白, 弱点 绯橙/亮金黄/紫靛, 非弱点 玫红/纯白/沉青蓝。
    pub const SUNBREAK: Self = Self {
        name: 0x00E2_E4E8,
        crit_weak: 0x00FF_6D1A,
        weak: 0x00FF_D000,
        feeble_weak: 0x009A_5BFF,
        crit: 0x00FF_3B7F,
        normal: 0x00F7_F9FC,
        feeble: 0x0038_88E8,
    };

    pub fn clamped(self) -> Self {
        Self {
            name: self.name.min(RGB_MAX),
            crit_weak: self.crit_weak.min(RGB_MAX),
            weak: self.weak.min(RGB_MAX),
            feeble_weak: self.feeble_weak.min(RGB_MAX),
            crit: self.crit.min(RGB_MAX),
            normal: self.normal.min(RGB_MAX),
            feeble: self.feeble.min(RGB_MAX),
        }
    }
}

/// 6 档命中显示开关: 取消勾选某档时, 直接隐藏该命中类型的伤害飘字。
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ToneVisible {
    pub crit_weak: bool,
    pub weak: bool,
    pub feeble_weak: bool,
    pub crit: bool,
    pub normal: bool,
    pub feeble: bool,
}

impl ToneVisible {
    /// 默认启用全部 6 档命中显示。
    pub const DEFAULT: Self = Self {
        crit_weak: true,
        weak: true,
        feeble_weak: true,
        crit: true,
        normal: true,
        feeble: true,
    };

    pub const fn shows(self, tone: Tone) -> bool {
        match tone {
            Tone::CritWeak => self.crit_weak,
            Tone::Weak => self.weak,
            Tone::FeebleWeak => self.feeble_weak,
            Tone::Critical => self.crit,
            Tone::Normal => self.normal,
            Tone::Feeble => self.feeble,
        }
    }
}

/// 招式名与伤害数字的排版方式。
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    /// 上下堆叠: 招式名轻盈居于伤害数字正上方, 伤害数字锚定在命中点正中, 横向更紧凑。
    Stacked = 0,
    /// 左右并排: 经典 `招式名 伤害!` 单行基线对齐。
    Inline = 1,
}

impl Layout {
    pub const fn from_index(index: i32) -> Self {
        match index {
            1 => Self::Inline,
            _ => Self::Stacked,
        }
    }

    pub fn from_text(text: &str) -> Option<Self> {
        match text {
            "stacked" | "0" => Some(Self::Stacked),
            "inline" | "1" => Some(Self::Inline),
            _ => None,
        }
    }

    pub const fn as_text(self) -> &'static str {
        match self {
            Self::Stacked => "stacked",
            Self::Inline => "inline",
        }
    }
}

/// 物理/属性拆分后缀的显示格式。
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SplitStyle {
    /// 紧凑格式: `(12+3)` 纯 ASCII(复用数字字体, 宽度压缩约 65%, 五属性着色)。
    Compact = 0,
    /// 完整格式: 中文 `(物:12/属:3)` / 英文 `(P:12/E:3)`。
    Full = 1,
}

impl SplitStyle {
    pub const fn from_index(index: i32) -> Self {
        match index {
            1 => Self::Full,
            _ => Self::Compact,
        }
    }

    pub fn from_text(text: &str) -> Option<Self> {
        match text {
            "compact" | "0" => Some(Self::Compact),
            "full" | "1" => Some(Self::Full),
            _ => None,
        }
    }

    pub const fn as_text(self) -> &'static str {
        match self {
            Self::Compact => "compact",
            Self::Full => "full",
        }
    }
}

/// 高频武器连击处理模式。
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BurstMode {
    /// 逐跳紧凑: 每击独立跳字, 配合避中心扇形排布、新锐旧透与高频快速退场。
    Compact = 0,
    /// 伴生整合: 紧跟主招式的同部位低伤伴生追击(如双剑饿狼/瓶爆小跳)附着于主数字旁 `[+N]`, 不抢独立槽位。
    Companion = 1,
    /// 同部位累加: 短窗口内同攻击者打中同怪物同部位且同弱点判定的连续伤害原地累加并标注 `xN`。
    Accumulate = 2,
}

impl BurstMode {
    pub const fn from_index(index: i32) -> Self {
        match index {
            1 => Self::Companion,
            2 => Self::Accumulate,
            _ => Self::Compact,
        }
    }

    pub fn from_text(text: &str) -> Option<Self> {
        match text {
            "compact" | "0" => Some(Self::Compact),
            "companion" | "1" => Some(Self::Companion),
            "accumulate" | "2" => Some(Self::Accumulate),
            _ => None,
        }
    }

    pub const fn as_text(self) -> &'static str {
        match self {
            Self::Compact => "compact",
            Self::Companion => "companion",
            Self::Accumulate => "accumulate",
        }
    }
}

/// 五属性对应的紧凑拆分强调色(火/水/雷/冰/龙), 未知或无属性返回 `None`。
pub const fn elem_rgb(elem_kind: u8) -> Option<(u8, u8, u8)> {
    match elem_kind {
        ELEM_FIRE => Some((255, 134, 72)),
        ELEM_WATER => Some((96, 192, 255)),
        ELEM_THUNDER => Some((255, 232, 92)),
        ELEM_ICE => Some((136, 236, 255)),
        ELEM_DRAGON => Some((206, 128, 255)),
        _ => None,
    }
}

/// 解包 `0x00RRGGBB` 为 `(r, g, b)`。
pub fn rgb_bytes(packed: u32) -> (u8, u8, u8) {
    let v = packed.min(RGB_MAX);
    (((v >> 16) & 0xFF) as u8, ((v >> 8) & 0xFF) as u8, (v & 0xFF) as u8)
}

/// `0x00RRGGBB` -> ImGui `ColorEdit3` 所需的 `[r, g, b]` (`0.0..=1.0`)。
pub fn rgb_to_f32(packed: u32) -> [f32; 3] {
    let (r, g, b) = rgb_bytes(packed);
    [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0]
}

/// ImGui `ColorEdit3` 的 `[r, g, b]` -> `0x00RRGGBB`。
pub fn f32_to_rgb(col: [f32; 3]) -> u32 {
    let channel = |v: f32| -> u32 {
        let clamped = if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.0 };
        (clamped * 255.0 + 0.5) as u32
    };
    (channel(col[0]) << 16) | (channel(col[1]) << 8) | channel(col[2])
}

/// 解析 6 位十六进制颜色(`FF8A24` 或 `0xFF8A24`, 不区分大小写)。
pub fn parse_hex_rgb(text: &str) -> Option<u32> {
    let hex = text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")).unwrap_or(text);
    if hex.len() != 6 {
        return None;
    }
    u32::from_str_radix(hex, 16).ok().map(|v| v.min(RGB_MAX))
}

/// 描边颜色: 亮色字采用同色系深墨描边, 极暗/黑色字自动改用浅灰白描边以保证暗背景下清晰可见。
pub fn outline_ink(rgb: (u8, u8, u8)) -> (u8, u8, u8) {
    let luma = (77u32 * rgb.0 as u32 + 150u32 * rgb.1 as u32 + 29u32 * rgb.2 as u32) >> 8;
    if luma < 64 {
        (232, 236, 242)
    } else {
        (rgb.0 / 7, rgb.1 / 7, rgb.2 / 7)
    }
}

/// ImGui 的颜色格式是 `0xAABBGGRR`。
pub fn rgba(r: u8, g: u8, b: u8, alpha: f32) -> u32 {
    let a = (alpha.clamp(0.0, 1.0) * 255.0 + 0.5) as u32;
    a << 24 | (b as u32) << 16 | (g as u32) << 8 | r as u32
}

/// 四舍五入到整数像素(`core` 里没有 `round`)。
pub fn whole(value: f32) -> f32 {
    if value >= 0.0 { (value + 0.5) as i32 as f32 } else { (value - 0.5) as i32 as f32 }
}

/// 三次缓出上升曲线: 命中瞬间利落上弹, 随后平缓悬停便于阅读。
pub fn rise_offset(life: f32, rise_px: f32, ui: f32) -> f32 {
    let rem = 1.0 - life.clamp(0.0, 1.0);
    rise_px * ui * (1.0 - rem * rem * rem)
}

/// 新锐旧透阶梯系数: 命中后前 220 ms 保持 1.0 锐利焦点, 随后平滑退至 0.62 轻透余韵层以透出刀光特效。
pub fn age_dim(age_ms: f32, duration_ms: f32) -> f32 {
    const FRESH_END_MS: f32 = 220.0;
    const DIM_END_MS: f32 = 520.0;
    const DIM_FLOOR: f32 = 0.62;
    if !(age_ms > FRESH_END_MS && duration_ms > FRESH_END_MS) {
        return 1.0;
    }
    let span = (DIM_END_MS - FRESH_END_MS).min((duration_ms * 0.45).max(120.0));
    let t = ((age_ms - FRESH_END_MS) / span).clamp(0.0, 1.0);
    1.0 - (1.0 - DIM_FLOOR) * t * (2.0 - t)
}

/// 正常生命周期末尾的淡出系数(0.0..=1.0): `fade_out_ms <= 0.0` 时末尾不淡出(保持 1.0 直至过期)。
/// 若 `fade_out_ms > duration_ms`, 自动按 `duration_ms` 夹取。
pub fn fade_out_curve(age_ms: f32, duration_ms: f32, fade_out_ms: f32) -> f32 {
    if !(age_ms >= 0.0 && duration_ms > 0.0) || age_ms >= duration_ms {
        return 0.0;
    }
    if fade_out_ms <= 0.0 {
        return 1.0;
    }
    let span = fade_out_ms.min(duration_ms);
    let out_v = ((duration_ms - age_ms) / span).clamp(0.0, 1.0);
    out_v * out_v
}

/// 平滑透明度曲线: 可配置毫秒二次缓出淡入 -> 清晰停留 -> 可配置毫秒二次平滑淡出。
/// `fade_in_ms <= 0.0` 时立即满不透明度出现; `fade_out_ms <= 0.0` 时末尾不淡出。
pub fn fade_alpha(age_ms: f32, duration_ms: f32, fade_in_ms: f32, fade_out_ms: f32) -> f32 {
    if !(age_ms >= 0.0 && duration_ms > 0.0) || age_ms >= duration_ms {
        return 0.0;
    }
    let fade_in = if fade_in_ms <= 0.0 {
        1.0
    } else {
        let span = fade_in_ms.min(duration_ms);
        let in_u = (age_ms / span).clamp(0.0, 1.0);
        1.0 - (1.0 - in_u) * (1.0 - in_u)
    };
    let fade_out = fade_out_curve(age_ms, duration_ms, fade_out_ms);
    fade_in.min(fade_out).clamp(0.0, 1.0)
}
