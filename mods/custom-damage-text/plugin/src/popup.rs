//! 飘字: 把队列里的命中画成带招式名与 6 档命中层次的浮动伤害文本。
//!
//! 全部在绘制线程上运行(Forge 的每帧回调)。一条飘字的一生:
//! 出队 → 可选伴生整合/同部位累加 → 进 [`Board`] → 首次投影锁锚、缓存文字宽度与避中心扇形槽位 →
//! 每帧平滑上浮与新锐旧透衰减 → 到时或拥挤优先退让移除。
//!
//! 性能约束(`docs/PERFORMANCE.md`):
//! - 一条飘字的字号在其整个生命周期内恒定, 动画只动位置和透明度;
//! - 招式名字号不随命中档位波动(本机/他人各 1 个整数字号), 大幅减少 CJK 字形烘焙;
//! - 紧凑物属拆分 `(12+3)` 与伴生/累加角标纯 ASCII 走数字字体, 零额外 CJK 图集开销;
//! - 每条飘字的文字测量宽度按布局签名缓存, 正常生命周期内只调一次 `CalcTextSizeA`。

use alloc::vec::Vec;
use core::ffi::{c_void, CStr};
use core::ptr::null_mut;

use forge::sys::imgui::{
    igGetBackgroundDrawList_Nil, igGetFont, igGetIO_Nil, igSetAllocatorFunctions, igSetCurrentContext, ImDrawList,
    ImDrawList_AddText_FontPtr, ImFont, ImFontAtlas_AddFontFromFileTTF, ImFont_CalcTextSizeA, ImVec2,
};

use crate::camera::Camera;
use crate::config::{Settings, NAMES_ALL, NAMES_OFF};
use crate::debug_hud;
use crate::diag;
use crate::files;
use crate::game::{AFFINITY_CRITICAL, AFFINITY_FEEBLE, OWNER_KIND_SHOT};
use crate::hit::{
    Hit, FLAG_BLAST, FLAG_HITZONE, FLAG_HUNTER, FLAG_LOCAL, FLAG_NO_ROSTER, FLAG_PINNED, FLAG_POISON, FLAG_POSITION,
};
use crate::hunt_stats;
use crate::lang;
use crate::names;
use crate::queue;
use crate::style::{self, BurstMode, Layout, SplitStyle, Tone, ToneVisible};
use crate::Owned;

const NUMBER_FONT: &CStr = c"app:/nativeNX/dmgtext/dmgtext-num.ttf";
const NAME_FONT: &CStr = c"app:/nativeNX/dmgtext/dmgtext-name.ttf";

/// 同时存在的飘字上限; 满了以后新的顶掉最旧的。
const CAPACITY: usize = 64;
/// 伤害数字在 1080p、总字号 100%、伤害数字字号 100%、普通命中时的像素高度。
const BASE_PX: f32 = 40.0;
/// 招式名在 1080p、总字号 100%、招式名字号 100% 时的像素高度(60% 黄金比例 = 24 px)。
const BASE_NAME_PX: f32 = 24.0;
/// 物理/属性拆分紧凑格式 `(12+3)` 在 1080p、100% 时的基准高度(纯 ASCII 走数字字体)。
const BASE_SPLIT_COMPACT_PX: f32 = 20.0;
/// 物理/属性拆分完整格式 `(物:12/属:3)` 在 1080p、100% 时的基准高度。
const BASE_SPLIT_FULL_PX: f32 = 24.0;
/// 不是本机玩家打出的伤害的缩小倍数与柔化透明度倍率。
const OTHERS_SCALE: f32 = 0.78;
const OTHERS_ALPHA: f32 = 0.72;
/// 招式名相对伤害数字的柔和透明度倍率(视觉降权, 突出主数字)。
const NAME_ALPHA_RATIO: f32 = 0.86;
/// 预览飘字(`pinned`)纵向排布行数(6 档六连预览)。
const PREVIEW_ROWS: usize = 6;
/// 菜单 "六连预览" 的固定停留时长(ms), 方便对比配色与排版。
const BURST_PREVIEW_MS: u32 = 4000;
/// 调整字号或颜色时的自动预览停留时长(ms)。
const STYLE_PREVIEW_MS: u32 = 1000;
/// 字体加载之后先空这么多帧, 等图集重建。
const WARMUP_FRAMES: u32 = 3;
/// 屏幕边缘安全留白(1080p 基准像素), 避免飘字被裁切出画外。
const EDGE_MARGIN_PX: f32 = 8.0;
/// 同招式高频连击折叠招式名的时间窗口(ms)。
const NAME_FOLD_WINDOW_MS: u32 = 600;
/// 同招式折叠单步判定半径(1080p 基准): 命中链式跟随移动轨迹(覆盖超长鬼人突进与贯通弹), 同时避免跨屏双点误折。
const NAME_FOLD_STEP_PX: f32 = 320.0;
const NAME_FOLD_OTHER_TARGET_PX: f32 = 240.0;
/// 独立折名缓存槽数: 不因旧飘字提前退让而级联重置招式名折叠。
const MOVE_FOLD_SLOTS: usize = 16;
/// 伴生整合模式: 紧跟主攻击的伴生追击判定窗口(ms), 如双剑饿狼/盾斧瓶爆小跳。
const COMPANION_WINDOW_MS: u32 = 95;
/// 同部位累加模式: 同攻击者同怪物同部位且同弱点判定的滚动合并窗口(ms)。
const ACCUM_WINDOW_MS: u32 = 220;
/// 旧飘字淡出因子低于此阈值时让出槽位, 允许新命中及时回到打点正中。
const SLOT_YIELD_FADE_OUT: f32 = 0.45;
/// `sqrt(SLOT_YIELD_FADE_OUT)` (`sqrt(0.45) ≈ 0.6708204`), 用于按当前淡出时长(ms)动态计算让槽时刻(`dur - sqrt(0.45) * fade_out_ms`)。
const SLOT_YIELD_SQRT: f32 = 0.6708204;
/// 局部拥挤加速淡出或核心复写退让的平滑淡出时长(ms)。
const CROWD_FADE_MS: u32 = 180;
/// 加速淡出降到 `SLOT_YIELD_FADE_OUT` 时对应的已过比例(`1 - sqrt(0.45)`)。
const CROWD_SOLID_FRAC: f32 = 0.3292;
/// 同一打点局部簇同时保有的非退场飘字舒适上限; 超出时按视觉优先级批量退让最旧低优先飘字。
const LOCAL_CROWD_LIMIT: usize = 6;
/// 极端超密集突发连击(>10 条同簇)时的应急最短停留门槛(ms)。
const EXTREME_DWELL_MS: u32 = 120;

/// 紧凑扇形环绕候选槽: 首击锁死打点 `(0, 0)`, 后续连击优先上方与左右斜上方展开,
/// 配合宽招式名 T 形翼下插槽 `(±1.0, 0.2)` 与屏幕中心安全区柔和偏置, 避免糊住刀光特效与猎人身体。
const FAN_SLOTS: [(f32, f32); 38] = [
    (0.0, 0.0),
    (0.0, -1.0),
    (1.0, -0.45),
    (-1.0, -0.45),
    (1.0, 0.2),
    (-1.0, 0.2),
    (0.0, 1.0),
    (0.0, -1.75),
    (1.0, -1.2),
    (-1.0, -1.2),
    (0.0, -2.0),
    (1.35, -0.45),
    (-1.35, -0.45),
    (1.35, 0.25),
    (-1.35, 0.25),
    (1.0, 1.0),
    (-1.0, 1.0),
    (1.65, -1.0),
    (-1.65, -1.0),
    (1.65, 0.0),
    (-1.65, 0.0),
    (0.0, -2.65),
    (1.0, -2.0),
    (-1.0, -2.0),
    (1.65, 0.85),
    (-1.65, 0.85),
    (2.0, -0.45),
    (-2.0, -0.45),
    (2.0, 0.35),
    (-2.0, 0.35),
    (2.0, -1.25),
    (-2.0, -1.25),
    (1.5, -1.8),
    (-1.5, -1.8),
    (0.0, 1.55),
    (1.0, 1.55),
    (-1.0, 1.55),
    (2.0, 1.0),
];

/// 极端超密集连击满簇兜底: 仅在打点紧邻上方/核心复用最旧槽位, 绝不飞散至屏幕边缘或向下糊住猎人。
const CORE_RECLAIM_SLOTS: [(f32, f32); 8] = [
    (0.0, 0.0),
    (0.0, -1.0),
    (1.0, -0.45),
    (-1.0, -0.45),
    (1.0, 0.2),
    (-1.0, 0.2),
    (0.0, 1.0),
    (0.0, -1.75),
];

const STATUS_NONE: u8 = 0;
const STATUS_POISON: u8 = 1;
const STATUS_BLAST: u8 = 2;

struct Fonts {
    number: *mut ImFont,
    name: *mut ImFont,
}

/// 只在绘制线程上读写。
static FONTS: Owned<Fonts> = Owned::new(Fonts { number: null_mut(), name: null_mut() });

/// 两只字体是否加载成功 `(数字, 名字)`。
pub fn fonts_loaded() -> (bool, bool) {
    let fonts = unsafe { &*FONTS.get() };
    (!fonts.number.is_null(), !fonts.name.is_null())
}

/// 招式名字体指针(绘制线程供调试面板/边缘招式条复用, 缺失时为空)。
pub fn name_font_ptr() -> *mut ImFont {
    unsafe { (*FONTS.get()).name }
}

/// Forge 初始化完 ImGui 之后回调一次: 接上它的上下文和分配器, 加载两只字体。
pub fn init(ctx: *mut c_void, alloc: *mut c_void, free: *mut c_void) {
    if ctx.is_null() {
        return;
    }
    unsafe {
        igSetCurrentContext(ctx.cast());
        if !alloc.is_null() && !free.is_null() {
            // SAFETY: 两个指针是 Forge 传来的 ImGui 分配函数; `Option<fn>` 与裸指针同布局。
            igSetAllocatorFunctions(core::mem::transmute(alloc), core::mem::transmute(free), null_mut());
        }
    }
    let fonts = unsafe { &mut *FONTS.get() };
    fonts.number = load_font(NUMBER_FONT);
    fonts.name = load_font(NAME_FONT);
}

/// 只用默认配置加载(大小 0、不传 `ImFontConfig` 和字形范围): 自己传这些结构体会和加载器里的
/// ImGui 对不上。字体必须是 TrueType (`glyf`) 轮廓。
fn load_font(path: &CStr) -> *mut ImFont {
    if !files::exists(path) {
        return null_mut();
    }
    let io = unsafe { igGetIO_Nil() };
    if io.is_null() {
        return null_mut();
    }
    unsafe { ImFontAtlas_AddFontFromFileTTF((*io).Fonts, path.as_ptr(), 0.0, core::ptr::null(), core::ptr::null()) }
}

/// 单条飘字缓存的文字测量结果, 布局签名不变时无需每帧重复调 `CalcTextSizeA`。
#[derive(Clone, Copy)]
struct Metrics {
    sig: u64,
    number_px: f32,
    name_px: f32,
    badge_px: f32,
    split_px: f32,
    number_w: f32,
    name_w: f32,
    badge_w: f32,
    split_w: f32,
}

impl Metrics {
    const EMPTY: Self = Self {
        sig: 0,
        number_px: 0.0,
        name_px: 0.0,
        badge_px: 0.0,
        split_px: 0.0,
        number_w: 0.0,
        name_w: 0.0,
        badge_w: 0.0,
        split_w: 0.0,
    };
}

/// 独立的招式名折叠状态槽: 防止旧飘字因局部拥挤退让后触发恶性反折叠循环。
#[derive(Clone, Copy)]
struct MoveFoldEntry {
    owner: u32,
    local: bool,
    target: u32,
    name_hash: u64,
    shown_ms: u32,
    anchor_x: f32,
    anchor_y: f32,
}

impl MoveFoldEntry {
    const EMPTY: Self = Self {
        owner: 0,
        local: false,
        target: 0,
        name_hash: 0,
        shown_ms: 0,
        anchor_x: 0.0,
        anchor_y: 0.0,
    };
}

#[derive(Clone, Copy)]
struct Popup {
    born_ms: u32,
    /// 非零时覆盖全局 `duration_ms`(六连预览 4000ms、样式预览 1000ms、高频自适应压缩时长)。
    duration_ms: u32,
    /// 局部打点拥挤或核心槽被复用时启动的平滑加速淡出起始时刻。
    retire_ms: Option<u32>,
    damage: u16,
    phys_dmg: u16,
    elem_dmg: u16,
    elem_kind: u8,
    /// 伴生整合模式下附着于主飘字的追击总伤害(如双剑饿狼 `[+3]`)。
    companion_dmg: u16,
    /// 同部位累加模式下的连击段数(`>= 2` 时显示 `xN`)。
    hit_count: u16,
    status_kind: u8,
    tone: Tone,
    /// 攻击者对象指针(同攻手同招式连击折叠与高频聚合用, 避免误折叠队友)。
    owner: u32,
    /// 受击怪物对象指针与部位号(用于同目标折名、伴生整合与同部位累加)。
    target: u32,
    part: u8,
    /// 本机玩家打出的。
    local: bool,
    /// 测试飘字: 固定画在屏幕中间。
    pinned: bool,
    /// 字号/颜色调整触发的 1 秒自动预览(连续拖动时原地续期, 不刷屏)。
    style_preview: bool,
    /// 原地续期/累加刷新时跳过淡入阶段, 避免连续刷新时闪烁(兼容任意淡入时长)。
    skip_fade_in: bool,
    /// 首次绘制时锁定的同招式连击折叠决策(`Some(true)` 表示省略重复招式名)。
    name_folded: Option<bool>,
    /// 首次投影锁定的归一化屏幕锚点 `(x / display.0, y / display.1)`, 杜绝突进/转视角半空互撞。
    screen_anchor: Option<(f32, f32)>,
    /// 相对命中点的逻辑偏移 `(dx_1080, dy_1080)`; 首次画出时由 [`pick_slot`] 定下, 之后不变。
    slot: Option<(f32, f32)>,
    /// 预览飘字行满时的备用轮转序号。
    spare: u8,
    /// 猎人攻击的招式键; 每帧按当前名称表动态解析, 支持热重载与零泄漏内存管理。
    name_key: Option<u64>,
    /// 命中构建入口捕获的精确上下文(优先于 FNV 键, 消除键冲突并覆盖远程/炮击/瓶爆/猎虫/猎猫)。
    name_ctx: names::MoveCtx,
    pos: [f32; 3],
    metrics: Metrics,
}

struct Board {
    popups: Vec<Popup>,
    reader: queue::Reader,
    move_folds: [MoveFoldEntry; MOVE_FOLD_SLOTS],
    move_fold_cursor: usize,
    /// 累计出队条数; 也用来给挤满的飘字轮流分行。
    serial: u32,
    /// 没有命中位置而丢掉的条数。
    unplaced: u32,
    tests: u32,
}

/// 只在绘制线程上读写。
static BOARD: Owned<Board> = Owned::new(Board {
    popups: Vec::new(),
    reader: queue::Reader::new(),
    move_folds: [MoveFoldEntry::EMPTY; MOVE_FOLD_SLOTS],
    move_fold_cursor: 0,
    serial: 0,
    unplaced: 0,
    tests: 0,
});

impl Board {
    fn add(&mut self, popup: Popup) {
        if self.popups.capacity() == 0 {
            self.popups.reserve_exact(CAPACITY);
        }
        if self.popups.len() >= CAPACITY {
            self.popups.remove(0);
        }
        self.popups.push(popup);
    }

    fn match_and_chain_fold(
        &mut self,
        owner: u32,
        local: bool,
        target: u32,
        name_hash: u64,
        born_ms: u32,
        x: f32,
        y: f32,
        ui: f32,
    ) -> bool {
        let same_r = NAME_FOLD_STEP_PX * ui;
        let other_r = NAME_FOLD_OTHER_TARGET_PX * ui;
        for entry in &mut self.move_folds {
            if entry.name_hash == 0 || entry.name_hash != name_hash {
                continue;
            }
            if !same_attacker(owner, local, entry.owner, entry.local) {
                continue;
            }
            if born_ms.wrapping_sub(entry.shown_ms) > NAME_FOLD_WINDOW_MS {
                continue;
            }
            let same_target = target != 0 && entry.target != 0 && target == entry.target;
            let radius = if same_target { same_r } else { other_r };
            if distance(x, entry.anchor_x) <= radius && distance(y, entry.anchor_y) <= radius {
                // 链式更新轨迹锚点(保持 shown_ms 不变): 连续突进/贯通横穿全屏仍保持折名, 到 600 ms 照常刷新。
                entry.anchor_x = x;
                entry.anchor_y = y;
                return true;
            }
        }
        false
    }

    fn record_fold(&mut self, owner: u32, local: bool, target: u32, name_hash: u64, shown_ms: u32, x: f32, y: f32) {
        if name_hash == 0 {
            return;
        }
        // 复用同攻击者同招式旧槽或轮转写入
        let existing = self.move_folds.iter().position(|entry| {
            entry.name_hash == name_hash
                && same_attacker(owner, local, entry.owner, entry.local)
                && (target == 0 || entry.target == target)
        });
        let idx = match existing {
            Some(i) => i,
            None => {
                let i = self.move_fold_cursor % MOVE_FOLD_SLOTS;
                self.move_fold_cursor = self.move_fold_cursor.wrapping_add(1);
                i
            }
        };
        if let Some(slot) = self.move_folds.get_mut(idx) {
            *slot = MoveFoldEntry { owner, local, target, name_hash, shown_ms, anchor_x: x, anchor_y: y };
        }
    }

    fn accept(
        &mut self,
        hit: &Hit,
        name_key: Option<u64>,
        duration_ms: u32,
        style_preview: bool,
        burst_mode: BurstMode,
    ) {
        let pinned = hit.flags & FLAG_PINNED != 0;
        if !pinned && hit.flags & FLAG_POSITION == 0 {
            self.unplaced = self.unplaced.wrapping_add(1);
            return;
        }
        let tone = Tone::classify(hit.affinity, hit.flags & FLAG_HITZONE != 0, hit.zone);
        let status_kind = if hit.flags & FLAG_POISON != 0 {
            STATUS_POISON
        } else if hit.flags & FLAG_BLAST != 0 {
            STATUS_BLAST
        } else {
            STATUS_NONE
        };
        let is_status = status_kind != STATUS_NONE;
        let local = hit.flags & (FLAG_LOCAL | FLAG_NO_ROSTER) != 0;
        let (phys_dmg, elem_dmg) = match split_damage(hit.damage, hit.phys_raw, hit.elem_raw) {
            Some((p, e)) => (p, e),
            None => (hit.damage, 0),
        };
        let elem_kind = if elem_dmg > 0 { hit.elem_kind } else { 0 };

        // P1 高频聚合模式(仅作用于实战非异常命中, 绝不改变伤害统计与诊断日志)
        if !pinned && !is_status && hit.damage > 0 {
            match burst_mode {
                BurstMode::Accumulate => {
                    if let Some(host) = self.popups.iter_mut().rev().find(|p| {
                        !p.pinned
                            && p.status_kind == STATUS_NONE
                            && p.retire_ms.is_none()
                            && same_attacker(hit.owner, local, p.owner, p.local)
                            && hit.target != 0
                            && p.target == hit.target
                            && p.part == hit.part
                            && p.tone.is_weak() == tone.is_weak()
                            && hit.time_ms.wrapping_sub(p.born_ms) <= ACCUM_WINDOW_MS
                    }) {
                        host.damage = host.damage.saturating_add(hit.damage);
                        host.phys_dmg = host.phys_dmg.saturating_add(phys_dmg);
                        host.elem_dmg = host.elem_dmg.saturating_add(elem_dmg);
                        if elem_kind != 0 {
                            host.elem_kind = elem_kind;
                        }
                        host.hit_count = host.hit_count.saturating_add(1);
                        host.tone = host.tone.max_priority(tone);
                        // 原地累加刷新时跳过淡入避免闪烁, 并保留完整累加窗口与停留时长
                        host.born_ms = hit.time_ms;
                        host.skip_fade_in = true;
                        host.retire_ms = None;
                        host.metrics.sig = 0;
                        return;
                    }
                }
                BurstMode::Companion => {
                    if let Some(host) = self.popups.iter_mut().rev().find(|p| {
                        if p.pinned
                            || p.status_kind != STATUS_NONE
                            || p.retire_ms.is_some()
                            || !same_attacker(hit.owner, local, p.owner, p.local)
                            || hit.target == 0
                            || p.target != hit.target
                            || hit.time_ms.wrapping_sub(p.born_ms) > COMPANION_WINDOW_MS
                        {
                            return false;
                        }
                        let sub_damage = (hit.damage as u32) * 2 <= (p.damage as u32);
                        let diff_sub_move = p.part == hit.part
                            && p.name_key != name_key
                            && (hit.damage as u32) * 3 <= (p.damage as u32) * 2;
                        sub_damage || diff_sub_move
                    }) {
                        host.companion_dmg = host.companion_dmg.saturating_add(hit.damage);
                        host.metrics.sig = 0;
                        return;
                    }
                }
                BurstMode::Compact => {}
            }
        }

        let popup = Popup {
            born_ms: hit.time_ms,
            duration_ms,
            retire_ms: None,
            damage: hit.damage,
            phys_dmg,
            elem_dmg,
            elem_kind,
            companion_dmg: 0,
            hit_count: 1,
            status_kind,
            tone,
            owner: hit.owner,
            target: hit.target,
            part: hit.part,
            local,
            pinned,
            style_preview,
            skip_fade_in: false,
            name_folded: None,
            screen_anchor: None,
            slot: None,
            spare: (self.serial % PREVIEW_ROWS as u32) as u8,
            name_key,
            name_ctx: if name_key.is_some() { hit.ctx } else { names::MoveCtx::NONE },
            pos: [f32::from_bits(hit.pos[0]), f32::from_bits(hit.pos[1]), f32::from_bits(hit.pos[2])],
            metrics: Metrics::EMPTY,
        };
        self.serial = self.serial.wrapping_add(1);
        self.add(popup);
    }
}

/// 这次命中是否应查招式名: 只有猎人的攻击才有。
fn hunter_key(hit: &Hit, key: u64) -> Option<u64> {
    if hit.flags & (FLAG_POISON | FLAG_BLAST) != 0 {
        return None;
    }
    let hunter = hit.flags & FLAG_HUNTER != 0
        // 玩家表读不到时退一步: 攻击者类别是"猎人直接攻击", 或者主人类别为 0 的发射物。
        || hit.flags & FLAG_NO_ROSTER != 0
            && (hit.owner_kind == 0 || hit.owner_kind == OWNER_KIND_SHOT && hit.shot_kind == 0);
    hunter.then_some(key)
}

fn status_name(kind: u8) -> Option<names::Name<'static>> {
    match kind {
        STATUS_POISON => Some(names::Name { en: "Poison", zh: "毒", plain: false }),
        STATUS_BLAST => Some(names::Name { en: "Blast", zh: "爆破", plain: false }),
        _ => None,
    }
}

fn hit_status_name(flags: u32) -> Option<names::Name<'static>> {
    if flags & FLAG_POISON != 0 {
        status_name(STATUS_POISON)
    } else if flags & FLAG_BLAST != 0 {
        status_name(STATUS_BLAST)
    } else {
        None
    }
}

const TEST_VARIANTS: [(u16, u16, u16, u8, u8); 6] = [
    (1024, 860, 164, AFFINITY_CRITICAL, 65), // 弱点（会心）
    (128, 108, 20, 0, 65),                   // 弱点（不会心）
    (42, 34, 8, AFFINITY_FEEBLE, 65),        // 弱点（负会心）
    (486, 410, 76, AFFINITY_CRITICAL, 30),   // 非弱点（会心）
    (57, 45, 12, 0, 30),                     // 非弱点（不会心）
    (19, 15, 4, AFFINITY_FEEBLE, 30),        // 非弱点（负会心）
];

fn push_test_variant(
    board: &mut Board,
    now_ms: u32,
    variant: usize,
    name_key: Option<u64>,
    duration_ms: u32,
    style_preview: bool,
) {
    let (damage, phys_raw, elem_raw, affinity, zone) = TEST_VARIANTS[variant % TEST_VARIANTS.len()];
    let hit = Hit {
        time_ms: now_ms,
        frame: 0,
        damage,
        flags: FLAG_PINNED | FLAG_HUNTER | FLAG_LOCAL | FLAG_HITZONE,
        affinity,
        zone,
        pos: [0; 3],
        key: [0; crate::game::KEY_BYTES],
        ctx: names::MoveCtx::NONE,
        part: 0,
        mode: 0,
        owner_kind: 0,
        shot_kind: 0,
        raw: damage,
        scaled: damage,
        owner: 0,
        target: 0,
        em_type: 0,
        phys_raw,
        elem_raw,
        elem_kind: crate::hit::ELEM_FIRE,
        hp_rem: 0,
    };
    board.accept(&hit, name_key, duration_ms, style_preview, BurstMode::Compact);
}

/// 菜单的 "Test popup": 在屏幕中间放一条样例, 按自定义颜色顺序依次展示当前已勾选的命中档位。
pub fn spawn_test(now_ms: u32, show: ToneVisible) {
    let board = unsafe { &mut *BOARD.get() };
    let total = TEST_VARIANTS.len();
    for _ in 0..total {
        let variant = (board.tests as usize) % total;
        board.tests = board.tests.wrapping_add(1);
        let (_, _, _, affinity, zone) = TEST_VARIANTS[variant];
        if show.shows(Tone::classify(affinity, true, zone)) {
            push_test_variant(board, now_ms, variant, names::sample_key(0), 0, false);
            return;
        }
    }
}

/// 菜单的 "Burst preview": 先清空之前的预览飘字, 再一次性在屏幕中间按自定义颜色顺序叠出全部 6 档命中样例(固定停留 4 秒)。
pub fn spawn_burst_test(now_ms: u32) {
    let board = unsafe { &mut *BOARD.get() };
    board.popups.retain(|popup| !popup.pinned);
    for variant in 0..TEST_VARIANTS.len() {
        push_test_variant(board, now_ms, variant, names::sample_key(variant), BURST_PREVIEW_MS, false);
    }
}

/// 样式调整(字号 / 单档颜色 / 不透明度 / 描边)自动预览 1 秒:
/// 若已有同档自动预览存活则原地续期(跳过淡入不闪烁, 停止拖动后 1 秒平滑淡出), 否则替换旧预览。
pub fn spawn_style_preview(now_ms: u32, variant: usize) {
    let board = unsafe { &mut *BOARD.get() };
    let (damage, phys_raw, elem_raw, affinity, zone) = TEST_VARIANTS[variant % TEST_VARIANTS.len()];
    let tone = Tone::classify(affinity, true, zone);
    let only_matching_preview = board.popups.iter().filter(|p| p.pinned).count() == 1
        && board.popups.iter().any(|p| p.style_preview && p.tone == tone);
    if only_matching_preview {
        if let Some(existing) = board.popups.iter_mut().find(|p| p.style_preview && p.tone == tone) {
            existing.damage = damage;
            existing.phys_dmg = phys_raw;
            existing.elem_dmg = elem_raw;
            existing.born_ms = now_ms;
            existing.duration_ms = STYLE_PREVIEW_MS;
            existing.skip_fade_in = true;
            existing.retire_ms = None;
            existing.name_folded = None;
            existing.slot = None;
            return;
        }
    }
    board.popups.retain(|popup| !popup.pinned);
    push_test_variant(board, now_ms, variant, names::sample_key(0), STYLE_PREVIEW_MS, true);
}

/// 调整字号、招式名颜色、不透明度或描边时自动预览 1 秒: 选用首个已勾选可见的命中档位(均隐藏时回退 0 号档)。
pub fn spawn_style_preview_visible(now_ms: u32, show: ToneVisible) {
    let variant = TEST_VARIANTS
        .iter()
        .position(|&(_, _, _, affinity, zone)| show.shows(Tone::classify(affinity, true, zone)))
        .unwrap_or(0);
    spawn_style_preview(now_ms, variant);
}

/// 调整停留时长或上升距离时自动预览: 清空旧预览并按当前 `duration_ms` 与 `rise` 从头播放完整上浮动画。
pub fn spawn_motion_preview(now_ms: u32, show: ToneVisible) {
    let variant = TEST_VARIANTS
        .iter()
        .position(|&(_, _, _, affinity, zone)| show.shows(Tone::classify(affinity, true, zone)))
        .unwrap_or(0);
    let board = unsafe { &mut *BOARD.get() };
    board.popups.retain(|popup| !popup.pinned);
    push_test_variant(board, now_ms, variant, names::sample_key(0), 0, true);
}

/// 切换配色预设(原生/曙光/自定义预设)时自动预览 1 秒: 先清空旧预览, 同屏叠出全部已勾选档位。
pub fn spawn_preset_preview(now_ms: u32) {
    let board = unsafe { &mut *BOARD.get() };
    board.popups.retain(|popup| !popup.pinned);
    for variant in 0..TEST_VARIANTS.len() {
        push_test_variant(board, now_ms, variant, names::sample_key(variant), STYLE_PREVIEW_MS, true);
    }
}

/// 一帧的统计, 交给诊断日志。
#[derive(Clone, Copy, Default)]
pub struct Stats {
    pub alive: u32,
    pub drawn: u32,
    pub lost: u32,
    pub unplaced: u32,
}

/// 单条飘字的精确 2D 视觉几何(Stacked 模式下数字盒与上方招式名盒分离为 T 形包围,
/// 避免宽招式名下方两侧留出大片空白死区)。
#[derive(Clone, Copy)]
struct Geom {
    half_w: f32,
    top_ext: f32,
    bot_ext: f32,
    /// 仅 Stacked + 实际绘制招式名时 > 0.0; 纵坐标范围为 `[cy - name_top_ext, cy + name_bot_off]`。
    name_half_w: f32,
    name_top_ext: f32,
    name_bot_off: f32,
}

impl Geom {
    fn outer_half_w(&self) -> f32 {
        self.half_w.max(self.name_half_w)
    }

    fn outer_top_ext(&self) -> f32 {
        if self.name_half_w > 0.0 { self.top_ext.max(self.name_top_ext) } else { self.top_ext }
    }
}

/// 这一帧已摆放的一条飘字的几何、新鲜度与优先级信息(供防重叠、优先退让与高频压缩)。
#[derive(Clone, Copy)]
struct Placed {
    popup_idx: usize,
    born_ms: u32,
    damage: u16,
    tone: Tone,
    local: bool,
    pinned: bool,
    retiring: bool,
    blocks_slot: bool,
    cx: f32,
    cy: f32,
    solid_end_cy: f32,
    solid_rem_ms: f32,
    half_w: f32,
    top_ext: f32,
    bot_ext: f32,
    name_half_w: f32,
    name_top_ext: f32,
    name_bot_off: f32,
}

impl Placed {
    const ZERO: Self = Self {
        popup_idx: 0,
        born_ms: 0,
        damage: 0,
        tone: Tone::Normal,
        local: false,
        pinned: false,
        retiring: false,
        blocks_slot: false,
        cx: 0.0,
        cy: 0.0,
        solid_end_cy: 0.0,
        solid_rem_ms: 0.0,
        half_w: 0.0,
        top_ext: 0.0,
        bot_ext: 0.0,
        name_half_w: 0.0,
        name_top_ext: 0.0,
        name_bot_off: 0.0,
    };
}

/// 辅助文本(招式名 / 物属后缀 / 角标)自动比主数字轻一档描边, 避免亮特效区糊成黑团。
fn secondary_outline(outline: i32) -> i32 {
    match outline {
        0 => 0,
        1 => 1,
        2 => 1,
        _ => 2,
    }
}

/// 布局签名: 任一影响字号、文字、名称表版本或字体的参数变化时自动令宽度缓存失效。
fn layout_signature(settings: &Settings, chinese: bool, display_h: f32, has_num: bool, has_name: bool) -> u64 {
    let h = style::whole(display_h).max(1.0) as u64;
    let names_gen = names::generation() as u64;
    let mut hash = 0xCBF2_9CE4_8422_2325u64;
    let parts = [
        settings.size as u64,
        settings.number_size as u64,
        settings.name_size as u64,
        settings.split_size as u64,
        settings.names as u64,
        chinese as u64,
        has_num as u64,
        has_name as u64,
        h,
        names_gen,
        settings.fold_burst_names as u64,
        settings.split_element_damage as u64,
        settings.split_style as u64,
    ];
    for value in parts {
        hash ^= value;
        hash = hash.wrapping_mul(0x0000_0100_0000_01B3);
    }
    hash | 1 // 非零, 区分 Metrics::EMPTY
}

/// 每帧一次: 收命中、淘汰过期的、画剩下的。
pub fn frame(settings: &Settings, now_ms: u32, frame: u32, display: (f32, f32), camera: Option<&Camera>) -> Stats {
    let board = unsafe { &mut *BOARD.get() };

    // "Enabled" 只管画不画: 队列照常清空, 诊断日志与任务统计照常更新。
    let mut words = [0u32; queue::WORDS];
    let mut taken = 0;
    // 一帧最多收一圈; 生产者再快也不会让这个循环停不下来。
    while taken < queue::SLOTS as u32 && board.reader.pop(&mut words) {
        let hit = Hit::from_words(&words);
        let key = names::key_of(&hit.key);
        let name_key = hunter_key(&hit, key);
        if settings.diagnostic {
            match name_key {
                Some(k) => names::with_name_ctx(k, hit.ctx, |name| diag::hit(&hit, key, name.as_ref(), frame)),
                None => {
                    let sname = hit_status_name(hit.flags);
                    diag::hit(&hit, key, sname.as_ref(), frame);
                }
            }
        }
        if settings.debug_hud {
            debug_hud::record_hit(&hit, key);
        }
        hunt_stats::record_hit(&hit, settings, now_ms);
        board.accept(&hit, name_key, 0, false, settings.burst_mode);
        taken += 1;
    }

    let default_duration = settings.duration_ms.max(1) as u32;
    let crowd_retire_ms = settings.effective_fade_out_ms().min(CROWD_FADE_MS);
    board.popups.retain(|popup| {
        let dur = if popup.duration_ms > 0 { popup.duration_ms } else { default_duration };
        if now_ms.wrapping_sub(popup.born_ms) >= dur {
            return false;
        }
        if let Some(start) = popup.retire_ms {
            if now_ms.wrapping_sub(start) >= crowd_retire_ms {
                return false;
            }
        }
        true
    });

    let mut stats = Stats {
        alive: board.popups.len() as u32,
        drawn: 0,
        lost: board.reader.lost,
        unplaced: board.unplaced,
    };
    if !settings.enabled || frame < WARMUP_FRAMES || !(display.0 >= 1.0 && display.1 >= 1.0) {
        return stats;
    }
    let list = unsafe { igGetBackgroundDrawList_Nil() };
    let fonts = unsafe { &*FONTS.get() };
    // 缺字体时退到 Forge 当前的字体(只有拉丁字形): 数字照常, 名字改用英文。
    let fallback = unsafe { igGetFont() };
    let name_font = if fonts.name.is_null() { fallback } else { fonts.name };
    let number_font = if !fonts.number.is_null() { fonts.number } else { name_font };
    if list.is_null() || name_font.is_null() || number_font.is_null() {
        return stats;
    }
    let chinese = !fonts.name.is_null() && lang::chinese(settings.language);
    let ui = (display.1 / 1080.0).clamp(0.5, 3.0);
    let pen = Pen { list };
    let num_outline = settings.outline;
    let aux_outline = secondary_outline(settings.outline);
    let max_opacity = settings.opacity as f32 / 100.0;
    let fade_in_ms = settings.effective_fade_in_ms() as f32;
    let fade_out_ms = settings.effective_fade_out_ms() as f32;
    let sig = layout_signature(settings, chinese, display.1, !fonts.number.is_null(), !fonts.name.is_null());

    // 基准尺寸与紧凑留白: 预览单列沿用全高行距, 实战连击按每条飘字精确包围盒与避中心紧凑半径排布。
    let base_local = settings.size as f32 / 100.0 * ui;
    let num_scale = settings.number_size as f32 / 100.0;
    let max_num_px = style::whole(BASE_PX * base_local * num_scale * Tone::CritWeak.number_scale()).max(8.0);
    let local_name_px = style::whole(BASE_NAME_PX * base_local * settings.name_size as f32 / 100.0).max(8.0);
    let edge_margin = style::whole(EDGE_MARGIN_PX * ui).max(4.0);
    let pad_x = style::whole(4.0 * ui).max(2.0);
    let pad_y = style::whole(3.0 * ui).max(2.0);
    let max_outline = outline_reach(max_num_px, num_outline);
    let preview_row_step = match settings.layout {
        Layout::Stacked if settings.names != NAMES_OFF => {
            style::whole(max_num_px * 0.72 + local_name_px * 1.06 + max_outline * 2.0 + pad_y)
        }
        _ => style::whole(max_num_px * 0.92 + max_outline * 2.0 + pad_y),
    }
    .max(12.0);

    let mut placed = [Placed::ZERO; CAPACITY];
    let mut count = 0usize;
    let mut retire_marks = [false; CAPACITY];

    // 逐条处理(借助独立下标借用 `board.popups[idx]` 与 `board.move_folds`, 避免借用冲突)。
    let popup_len = board.popups.len();
    for popup_idx in 0..popup_len {
        let (local, pinned, status_kind, tone, name_key, name_ctx) = {
            let p = &board.popups[popup_idx];
            (p.local, p.pinned, p.status_kind, p.tone, p.name_key, p.name_ctx)
        };
        let is_status = status_kind != STATUS_NONE;
        if (!local && !settings.others) || (!is_status && !settings.show_tones.shows(tone)) {
            continue;
        }

        // 屏幕锚点: 实战飘字仅在相机有效时绘制, 首次投影后锁定归一化屏幕坐标防止突进/转视角半空互撞。
        let anchor = if pinned {
            let y_ratio = if settings.layout == Layout::Stacked { 0.38 } else { 0.42 };
            Some((display.0 * 0.5, display.1 * y_ratio))
        } else if let Some(cam) = camera {
            let p = &mut board.popups[popup_idx];
            match p.screen_anchor {
                Some((nx, ny)) => Some((nx * display.0, ny * display.1)),
                None => cam.project(p.pos, display).map(|(ax, ay)| {
                    p.screen_anchor = Some((ax / display.0, ay / display.1));
                    (ax, ay)
                }),
            }
        } else {
            None
        };
        let Some((x, y)) = anchor else { continue };

        let mut draw_popup = |resolved: Option<names::Name<'_>>| {
            let (p_owner, p_target, p_born_ms, p_folded) = {
                let p = &board.popups[popup_idx];
                (p.owner, p.target, p.born_ms, p.name_folded)
            };
            let raw_name = resolved
                .filter(|name| {
                    is_status || settings.names == NAMES_ALL || (settings.names != NAMES_OFF && !name.plain)
                })
                .map(|name| name.text(chinese));
            let raw_hash = raw_name.map_or(0, hash_text);
            let folded = if !settings.fold_burst_names || pinned || is_status || raw_name.is_none() {
                false
            } else if let Some(decided) = p_folded {
                decided
            } else {
                let duplicate = board.match_and_chain_fold(p_owner, local, p_target, raw_hash, p_born_ms, x, y, ui);
                if !duplicate {
                    board.record_fold(p_owner, local, p_target, raw_hash, p_born_ms, x, y);
                }
                board.popups[popup_idx].name_folded = Some(duplicate);
                duplicate
            };
            let name = if folded { None } else { raw_name };

            let popup = &mut board.popups[popup_idx];
            let mut dur = (if popup.duration_ms > 0 { popup.duration_ms } else { default_duration }) as f32;
            let age = now_ms.wrapping_sub(popup.born_ms) as f32;

            let mut digits = [0u8; 16];
            let mut badge_buf = [0u8; 16];
            let mut split_buf = [0u8; 32];
            let number = format_damage(popup.damage, popup.tone.is_critical(), &mut digits);
            let badge_text = format_burst_badge(popup.hit_count, popup.companion_dmg, &mut badge_buf);
            let split_text = if settings.split_element_damage && popup.elem_dmg > 0 {
                Some(format_split_detail(popup.phys_dmg, popup.elem_dmg, settings.split_style, chinese, &mut split_buf))
            } else {
                None
            };
            let split_font = match settings.split_style {
                SplitStyle::Compact => number_font,
                SplitStyle::Full => name_font,
            };

            // 仅在首次绘制或设置/分辨率/名称表重载/聚合刷新时测量文字宽度(其余帧 0 次 CalcTextSizeA)。
            if popup.metrics.sig != sig {
                let actor_scale = base_local * if popup.local { 1.0 } else { OTHERS_SCALE };
                let number_px = style::whole(BASE_PX * actor_scale * num_scale * popup.tone.number_scale()).max(8.0);
                // 招式名字号固定按本机/他人两档计算, 不随会心/弱点翻倍烘焙汉字图集。
                let name_px = style::whole(BASE_NAME_PX * actor_scale * settings.name_size as f32 / 100.0).max(8.0);
                let badge_px = style::whole(BASE_SPLIT_COMPACT_PX * actor_scale).max(8.0);
                let split_base = match settings.split_style {
                    SplitStyle::Compact => BASE_SPLIT_COMPACT_PX,
                    SplitStyle::Full => BASE_SPLIT_FULL_PX,
                };
                let split_px = style::whole(split_base * actor_scale * settings.split_size as f32 / 100.0).max(8.0);
                let number_w = measure(number_font, number_px, number);
                let name_w = name.map_or(0.0, |text| measure(name_font, name_px, text));
                let badge_w = badge_text.map_or(0.0, |text| measure(number_font, badge_px, text));
                let split_w = split_text.map_or(0.0, |text| measure(split_font, split_px, text));
                popup.metrics = Metrics { sig, number_px, name_px, badge_px, split_px, number_w, name_w, badge_w, split_w };
            }
            let Metrics { number_px, name_px, badge_px, split_px, number_w, name_w, badge_w, split_w, .. } = popup.metrics;
            let badge_gap = if badge_w > 0.0 { style::whole(number_px * 0.08).max(2.0) } else { 0.0 };
            let split_gap = if split_w > 0.0 { style::whole(number_px * 0.08).max(2.0) } else { 0.0 };
            let num_block_w = number_w + badge_gap + badge_w + split_gap + split_w;
            let badge_top_ext = if badge_w > 0.0 { badge_px * 0.74 - number_px * 0.30 } else { 0.0 };
            let split_top_ext = if split_w > 0.0 { split_px * 0.74 - number_px * 0.30 } else { 0.0 };

            // 精确视觉包围盒(Stacked 模式下数字盒与上方招式名盒分离为 T 形, 含分层描边厚度)。
            let inline_gap = style::whole(number_px * 0.24).max(4.0);
            let num_pad = outline_reach(number_px, num_outline);
            let name_pad = outline_reach(name_px, aux_outline);
            let inline_w = name_w + inline_gap + num_block_w;
            let geom = match (settings.layout, name) {
                (Layout::Stacked, Some(_)) => Geom {
                    half_w: num_block_w * 0.5 + num_pad,
                    top_ext: (number_px * 0.38).max(badge_top_ext).max(split_top_ext) + num_pad,
                    bot_ext: number_px * 0.42 + num_pad,
                    name_half_w: name_w * 0.5 + name_pad,
                    name_top_ext: number_px * 0.22 + name_px * 1.02 + name_pad,
                    name_bot_off: -(number_px * 0.22 + name_px * 0.10) + name_pad,
                },
                (Layout::Inline, Some(_)) => Geom {
                    half_w: inline_w * 0.5 + num_pad,
                    top_ext: (number_px * 0.40)
                        .max(name_px * 0.74 - number_px * 0.30)
                        .max(badge_top_ext)
                        .max(split_top_ext)
                        + num_pad,
                    bot_ext: number_px * 0.42 + num_pad,
                    name_half_w: 0.0,
                    name_top_ext: 0.0,
                    name_bot_off: 0.0,
                },
                (_, None) => Geom {
                    half_w: num_block_w * 0.5 + num_pad,
                    top_ext: (number_px * 0.38).max(badge_top_ext).max(split_top_ext) + num_pad,
                    bot_ext: number_px * 0.40 + num_pad,
                    name_half_w: 0.0,
                    name_top_ext: 0.0,
                    name_bot_off: 0.0,
                },
            };
            let outer_half_w = geom.outer_half_w();
            let outer_top_ext = geom.outer_top_ext();
            let min_cx = edge_margin + outer_half_w;
            let max_cx = (display.0 - edge_margin - outer_half_w).max(min_cx);
            let min_cy = edge_margin + outer_top_ext;
            let max_cy = (display.1 - edge_margin - geom.bot_ext).max(min_cy);

            let step_y = if geom.name_half_w > 0.0 {
                style::whole(geom.name_top_ext + geom.bot_ext + pad_y).max(12.0)
            } else {
                style::whole(number_px.max(geom.top_ext + geom.bot_ext) + pad_y).max(12.0)
            };
            let step_x = style::whole(geom.half_w * 2.0 + pad_x).max(style::whole(number_px * 1.25 + pad_x));
            // 无论是否折名、是否开启物理/属性拆分, 横向扩散半径严格按数字字号封顶, 防止飘字飞离打点。
            let max_dx = style::whole(max_num_px * 3.0)
                .max(style::whole(outer_half_w * 1.35 + pad_x))
                .min(style::whole(max_num_px * 3.8));
            let max_dy_up = style::whole((max_num_px * 3.2).max(step_y * 2.8));
            let max_dy_down = style::whole((max_num_px * 1.6).max(step_y * 1.4));

            // 高频自适应停留压缩: 仅在局部 500 ms 内爆发 >= 4 击时生效, 慢速单发武器保持 100% 原始时长。
            if popup.slot.is_none() && !pinned && !is_status && popup.duration_ms == 0 {
                let burst_rx = max_dx + max_num_px;
                let burst_ry = max_dy_up + max_num_px;
                let recent_burst = placed
                    .get(..count)
                    .unwrap_or(&[])
                    .iter()
                    .filter(|other| {
                        !other.pinned
                            && !other.retiring
                            && now_ms.wrapping_sub(other.born_ms) <= 500
                            && distance(x, other.cx) <= burst_rx
                            && distance(y, other.cy) <= burst_ry
                    })
                    .count();
                if recent_burst >= 4 && !popup.tone.is_critical() && !popup.tone.is_weak() {
                    let compressed = ((default_duration as f32 * 0.65) as u32).max(520).min(default_duration);
                    popup.duration_ms = compressed;
                    dur = compressed as f32;
                } else if recent_burst >= 6 {
                    let compressed = ((default_duration as f32 * 0.78) as u32).max(620).min(default_duration);
                    popup.duration_ms = compressed;
                    dur = compressed as f32;
                }
            }

            let item_fade_in_ms = if popup.skip_fade_in { 0.0 } else { fade_in_ms };
            let base_alpha = effective_alpha(age, dur, item_fade_in_ms, fade_out_ms, now_ms, popup.retire_ms);
            if base_alpha <= 0.0 {
                return;
            }
            let fade_out = fade_out_factor(age, dur, fade_out_ms, now_ms, popup.retire_ms);
            let solid_rem_ms = solid_remaining_ms(age, dur, fade_out_ms, now_ms, popup.retire_ms);
            let life = age / dur;

            let rise = style::rise_offset(life, settings.rise as f32, ui);
            let base_y = y - rise;

            // 偏移只在第一次画出来时定一次: 首击锚定打点, 后续连击避开屏幕中心向打点上方与两侧扇形展开。
            let (dx, dy, is_new_slot, reclaimed) = match popup.slot {
                Some((dx_1080, dy_1080)) => (dx_1080 * ui, dy_1080 * ui, false, false),
                None => {
                    let pick = pick_slot(
                        placed.get(..count).unwrap_or(&[]),
                        SlotQuery {
                            x,
                            y,
                            base_y,
                            display_w: display.0,
                            display_h: display.1,
                            max_num_px,
                            now_ms,
                            age,
                            dur,
                            solid_rem_ms,
                            rise_px: settings.rise as f32,
                            ui,
                            geom,
                            step_x,
                            step_y,
                            preview_row_step,
                            max_dx,
                            max_dy_up,
                            max_dy_down,
                            pad_x,
                            pad_y,
                            min_cx,
                            max_cx,
                            min_cy,
                            max_cy,
                            pinned,
                            spare: popup.spare,
                        },
                    );
                    popup.slot = Some((pick.offset.0 / ui, pick.offset.1 / ui));
                    (pick.offset.0, pick.offset.1, true, pick.reclaimed)
                }
            };

            // 屏幕边缘安全夹取: 命中点接近画面边界时保留可读文字, 不裁切到画外。
            let cx = (x + dx).clamp(min_cx, max_cx);
            let cy = (base_y + dy).clamp(min_cy, max_cy);
            let solid_end_life = ((age + solid_rem_ms) / dur).clamp(0.0, 1.0);
            let solid_end_cy =
                (y - style::rise_offset(solid_end_life, settings.rise as f32, ui) + dy).clamp(min_cy, max_cy);

            // 高频局部拥挤批量优先退让: 修复旧版 462 ms 门槛过高与每次仅退 1 条的问题;
            // 同时保护本机玩家高价值弱点会心, 队友/随从不抢占退让本机飘字。
            if is_new_slot && !pinned {
                let crowd_rx = max_dx + max_num_px;
                let crowd_ry = max_dy_up + max_num_px;
                let min_dwell_ms = (dur * 0.22).clamp(180.0, 320.0) as u32;
                let mut local_count = 0usize;
                if let Some(existing) = placed.get_mut(..count) {
                    for other in existing.iter_mut() {
                        if other.pinned || !other.blocks_slot {
                            continue;
                        }
                        if reclaimed && geom_overlaps(cx, cy, &geom, other, other.cy, pad_x, pad_y) {
                            if !local && other.local {
                                continue;
                            }
                            if let Some(mark) = retire_marks.get_mut(other.popup_idx) {
                                *mark = true;
                            }
                            other.retiring = true;
                            continue;
                        }
                        if !other.retiring
                            && distance(cx, other.cx) <= crowd_rx
                            && distance(cy, other.cy) <= crowd_ry
                        {
                            local_count += 1;
                        }
                    }

                    if local_count >= LOCAL_CROWD_LIMIT {
                        let excess = local_count + 1 - LOCAL_CROWD_LIMIT;
                        let dwell = if local_count >= LOCAL_CROWD_LIMIT + 4 { EXTREME_DWELL_MS } else { min_dwell_ms };
                        for _ in 0..excess {
                            let mut victim: Option<(usize, u32)> = None;
                            for (placed_idx, other) in existing.iter().enumerate() {
                                if other.pinned || !other.blocks_slot || other.retiring {
                                    continue;
                                }
                                if !local && other.local {
                                    continue;
                                }
                                if distance(cx, other.cx) > crowd_rx || distance(cy, other.cy) > crowd_ry {
                                    continue;
                                }
                                let other_age = now_ms.wrapping_sub(other.born_ms);
                                if other_age < dwell {
                                    continue;
                                }
                                // 淘汰优先级: 队友/随从 > 非弱点低伤 > 普通 > 弱点会心; 同档越老越先退。
                                let mut score = other_age;
                                if !other.local {
                                    score = score.saturating_add(10_000);
                                }
                                if !other.tone.is_weak() && !other.tone.is_critical() {
                                    score = score.saturating_add(2_000);
                                } else if !other.tone.is_critical() {
                                    score = score.saturating_add(800);
                                }
                                if other.damage < 15 {
                                    score = score.saturating_add(500);
                                }
                                let better = match victim {
                                    Some((_, best)) => score > best,
                                    None => true,
                                };
                                if better {
                                    victim = Some((placed_idx, score));
                                }
                            }
                            if let Some((placed_idx, _)) = victim {
                                if let Some(other) = existing.get_mut(placed_idx) {
                                    if let Some(mark) = retire_marks.get_mut(other.popup_idx) {
                                        *mark = true;
                                    }
                                    other.retiring = true;
                                }
                            } else {
                                break;
                            }
                        }
                    }
                }
            }

            if let Some(slot) = placed.get_mut(count) {
                let retiring = popup.retire_ms.is_some();
                *slot = Placed {
                    popup_idx,
                    born_ms: popup.born_ms,
                    damage: popup.damage,
                    tone: popup.tone,
                    local: popup.local,
                    pinned: popup.pinned,
                    retiring,
                    blocks_slot: fade_out >= SLOT_YIELD_FADE_OUT,
                    cx,
                    cy,
                    solid_end_cy,
                    solid_rem_ms,
                    half_w: geom.half_w,
                    top_ext: geom.top_ext,
                    bot_ext: geom.bot_ext,
                    name_half_w: geom.name_half_w,
                    name_top_ext: geom.name_top_ext,
                    name_bot_off: geom.name_bot_off,
                };
                count += 1;
            }

            // 新锐旧透 + 全局不透明度 + 他人柔和降权(预览或关闭淡出时保持 1.0, 避免关闭淡出后仍出现中段变淡)。
            let age_scale = if pinned || fade_out_ms <= 0.0 { 1.0 } else { style::age_dim(age, dur) };
            let actor_alpha = if local || pinned { 1.0 } else { OTHERS_ALPHA };
            let alpha = (base_alpha * age_scale * actor_alpha * max_opacity).clamp(0.0, 1.0);
            if alpha <= 0.0 {
                return;
            }

            let num_rgb = popup.tone.rgb(&settings.palette);
            let num_ink = style::outline_ink(num_rgb);
            let num_color = style::rgba(num_rgb.0, num_rgb.1, num_rgb.2, alpha);
            let num_shadow_scale = if num_outline == 1 { 0.72 } else { 0.84 };
            let num_shadow = style::rgba(num_ink.0, num_ink.1, num_ink.2, alpha * num_shadow_scale);

            let num_top = style::whole(cy - number_px * 0.5);
            let num_left = match (settings.layout, name) {
                (Layout::Stacked, Some(text)) => {
                    let n_rgb = style::rgb_bytes(settings.palette.name);
                    let n_ink = style::outline_ink(n_rgb);
                    let n_alpha = if pinned { alpha } else { alpha * NAME_ALPHA_RATIO };
                    let n_color = style::rgba(n_rgb.0, n_rgb.1, n_rgb.2, n_alpha);
                    let n_shadow = style::rgba(n_ink.0, n_ink.1, n_ink.2, n_alpha * 0.66);
                    let name_left = style::whole(cx - name_w * 0.5);
                    let name_top = style::whole(num_top + number_px * 0.283 - name_px * 1.06);
                    pen.text(aux_outline, name_font, name_px, (name_left, name_top), n_color, n_shadow, text);
                    style::whole(cx - num_block_w * 0.5)
                }
                (Layout::Inline, Some(text)) => {
                    let n_rgb = style::rgb_bytes(settings.palette.name);
                    let n_ink = style::outline_ink(n_rgb);
                    let n_alpha = if pinned { alpha } else { alpha * NAME_ALPHA_RATIO };
                    let n_color = style::rgba(n_rgb.0, n_rgb.1, n_rgb.2, n_alpha);
                    let n_shadow = style::rgba(n_ink.0, n_ink.1, n_ink.2, n_alpha * 0.66);
                    let left = style::whole(cx - inline_w * 0.5);
                    let name_top = style::whole(num_top + (number_px - name_px) * 0.801);
                    pen.text(aux_outline, name_font, name_px, (left, name_top), n_color, n_shadow, text);
                    style::whole(left + name_w + inline_gap)
                }
                (_, None) => style::whole(cx - num_block_w * 0.5),
            };

            pen.text(num_outline, number_font, number_px, (num_left, num_top), num_color, num_shadow, number);
            let mut cursor_x = num_left + number_w;
            if let Some(badge) = badge_text {
                let badge_left = style::whole(cursor_x + badge_gap);
                let badge_top = style::whole(num_top + (number_px - badge_px) * 0.801);
                let b_alpha = alpha * 0.92;
                let b_color = style::rgba(num_rgb.0, num_rgb.1, num_rgb.2, b_alpha);
                let b_shadow = style::rgba(num_ink.0, num_ink.1, num_ink.2, b_alpha * 0.68);
                pen.text(aux_outline, number_font, badge_px, (badge_left, badge_top), b_color, b_shadow, badge);
                cursor_x += badge_gap + badge_w;
            }
            if let Some(detail) = split_text {
                let split_left = style::whole(cursor_x + split_gap);
                let split_top = style::whole(num_top + (number_px - split_px) * 0.801);
                let s_rgb = match settings.split_style {
                    SplitStyle::Compact => style::elem_rgb(popup.elem_kind).unwrap_or(num_rgb),
                    SplitStyle::Full => num_rgb,
                };
                let s_ink = style::outline_ink(s_rgb);
                let s_alpha = alpha * 0.92;
                let s_color = style::rgba(s_rgb.0, s_rgb.1, s_rgb.2, s_alpha);
                let s_shadow = style::rgba(s_ink.0, s_ink.1, s_ink.2, s_alpha * 0.68);
                pen.text(aux_outline, split_font, split_px, (split_left, split_top), s_color, s_shadow, detail);
            }

            stats.drawn += 1;
        };

        if let Some(sname) = status_name(status_kind) {
            draw_popup(Some(sname));
        } else {
            match name_key {
                Some(key) => names::with_name_ctx(key, name_ctx, draw_popup),
                None => draw_popup(None),
            }
        }
    }
    for (popup, &mark) in board.popups.iter_mut().zip(&retire_marks) {
        if mark && popup.retire_ms.is_none() {
            popup.retire_ms = Some(now_ms);
        }
    }
    stats
}

struct Pen {
    list: *mut ImDrawList,
}

impl Pen {
    /// 画一段带同色系深墨描边/微阴影的文字:
    /// 0 无(1 次) / 1 微阴影(2 次: 右下微偏) / 2 细描边(5 次) / 3 粗描边(9 次), 每一笔落在整像素上。
    #[allow(clippy::too_many_arguments)]
    fn text(&self, outline: i32, font: *mut ImFont, px: f32, at: (f32, f32), color: u32, shadow: u32, text: &str) {
        const DIAGONAL: [(f32, f32); 4] = [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)];
        const AXIAL: [(f32, f32); 4] = [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)];
        let reach = style::whole(px / 18.0).max(1.0);
        if outline == 1 {
            self.raw(font, px, (at.0 + reach, at.1 + reach), shadow, text);
        } else if outline >= 2 {
            for (dx, dy) in DIAGONAL {
                self.raw(font, px, (at.0 + dx * reach, at.1 + dy * reach), shadow, text);
            }
            if outline >= 3 {
                let axial = style::whole(reach * 1.5);
                for (dx, dy) in AXIAL {
                    self.raw(font, px, (at.0 + dx * axial, at.1 + dy * axial), shadow, text);
                }
            }
        }
        self.raw(font, px, at, color, text);
    }

    fn raw(&self, font: *mut ImFont, px: f32, at: (f32, f32), color: u32, text: &str) {
        let range = text.as_bytes().as_ptr_range();
        unsafe {
            ImDrawList_AddText_FontPtr(
                self.list,
                font,
                px,
                ImVec2 { x: at.0, y: at.1 },
                color,
                range.start.cast(),
                range.end.cast(),
                0.0,
                core::ptr::null(),
            );
        }
    }
}

fn hash_text(text: &str) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for &byte in text.as_bytes() {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    if hash == 0 { 1 } else { hash }
}

fn same_attacker(owner_a: u32, local_a: bool, owner_b: u32, local_b: bool) -> bool {
    if owner_a != 0 && owner_b != 0 {
        owner_a == owner_b
    } else {
        local_a == local_b
    }
}

fn crowd_fade_ms(fade_out_ms: f32) -> f32 {
    if fade_out_ms > 0.0 { fade_out_ms.min(CROWD_FADE_MS as f32) } else { 0.0 }
}

fn fade_out_factor(age: f32, dur: f32, fade_out_ms: f32, now_ms: u32, retire_ms: Option<u32>) -> f32 {
    let normal_out = style::fade_out_curve(age, dur, fade_out_ms);
    match retire_ms {
        Some(start) => {
            let span = crowd_fade_ms(fade_out_ms);
            if span <= 0.0 {
                return 0.0;
            }
            let elapsed = now_ms.wrapping_sub(start) as f32;
            let rem = (1.0 - elapsed / span).clamp(0.0, 1.0);
            normal_out * rem * rem
        }
        None => normal_out,
    }
}

fn effective_alpha(
    age: f32,
    dur: f32,
    fade_in_ms: f32,
    fade_out_ms: f32,
    now_ms: u32,
    retire_ms: Option<u32>,
) -> f32 {
    let base = style::fade_alpha(age, dur, fade_in_ms, fade_out_ms);
    match retire_ms {
        Some(start) => {
            let span = crowd_fade_ms(fade_out_ms);
            if span <= 0.0 {
                return 0.0;
            }
            let elapsed = now_ms.wrapping_sub(start) as f32;
            let rem = (1.0 - elapsed / span).clamp(0.0, 1.0);
            base * rem * rem
        }
        None => base,
    }
}

fn solid_remaining_ms(age: f32, dur: f32, fade_out_ms: f32, now_ms: u32, retire_ms: Option<u32>) -> f32 {
    let span = if fade_out_ms > 0.0 { fade_out_ms.min(dur) } else { 0.0 };
    let normal_rem = (dur - SLOT_YIELD_SQRT * span - age).max(0.0);
    match retire_ms {
        Some(start) => {
            let retire_span = crowd_fade_ms(fade_out_ms);
            if retire_span <= 0.0 {
                return 0.0;
            }
            let elapsed = now_ms.wrapping_sub(start) as f32;
            let retire_rem = (retire_span * CROWD_SOLID_FRAC - elapsed).max(0.0);
            normal_rem.min(retire_rem)
        }
        None => normal_rem,
    }
}

fn outline_reach(px: f32, outline: i32) -> f32 {
    if outline <= 0 {
        return 0.0;
    }
    let reach = style::whole(px / 18.0).max(1.0);
    if outline >= 3 { style::whole(reach * 1.5) } else { reach }
}

/// `no_std` 近似欧氏距离(纯乘加, 无 libm 依赖)。
fn approx_hypot(dx: f32, dy: f32) -> f32 {
    let ax = if dx < 0.0 { -dx } else { dx };
    let ay = if dy < 0.0 { -dy } else { dy };
    let (hi, lo) = if ax >= ay { (ax, ay) } else { (ay, ax) };
    hi * 0.9604 + lo * 0.3978
}

struct SlotQuery {
    x: f32,
    y: f32,
    base_y: f32,
    display_w: f32,
    display_h: f32,
    max_num_px: f32,
    now_ms: u32,
    age: f32,
    dur: f32,
    solid_rem_ms: f32,
    rise_px: f32,
    ui: f32,
    geom: Geom,
    step_x: f32,
    step_y: f32,
    preview_row_step: f32,
    max_dx: f32,
    max_dy_up: f32,
    max_dy_down: f32,
    pad_x: f32,
    pad_y: f32,
    min_cx: f32,
    max_cx: f32,
    min_cy: f32,
    max_cy: f32,
    pinned: bool,
    spare: u8,
}

struct SlotPick {
    offset: (f32, f32),
    reclaimed: bool,
}

#[allow(clippy::too_many_arguments)]
fn box_overlaps(
    cx1: f32,
    top1: f32,
    bot1: f32,
    hw1: f32,
    cx2: f32,
    top2: f32,
    bot2: f32,
    hw2: f32,
    pad_x: f32,
    pad_y: f32,
) -> bool {
    if distance(cx1, cx2) >= hw1 + hw2 + pad_x {
        return false;
    }
    !(bot1 + pad_y <= top2 || bot2 + pad_y <= top1)
}

fn geom_overlaps(cx: f32, cy: f32, geom: &Geom, other: &Placed, other_cy: f32, pad_x: f32, pad_y: f32) -> bool {
    if box_overlaps(
        cx,
        cy - geom.top_ext,
        cy + geom.bot_ext,
        geom.half_w,
        other.cx,
        other_cy - other.top_ext,
        other_cy + other.bot_ext,
        other.half_w,
        pad_x,
        pad_y,
    ) {
        return true;
    }
    let other_has_name = other.name_half_w > 0.0;
    let self_has_name = geom.name_half_w > 0.0;
    if other_has_name
        && box_overlaps(
            cx,
            cy - geom.top_ext,
            cy + geom.bot_ext,
            geom.half_w,
            other.cx,
            other_cy - other.name_top_ext,
            other_cy + other.name_bot_off,
            other.name_half_w,
            pad_x,
            pad_y,
        )
    {
        return true;
    }
    if self_has_name
        && box_overlaps(
            cx,
            cy - geom.name_top_ext,
            cy + geom.name_bot_off,
            geom.name_half_w,
            other.cx,
            other_cy - other.top_ext,
            other_cy + other.bot_ext,
            other.half_w,
            pad_x,
            pad_y,
        )
    {
        return true;
    }
    if self_has_name
        && other_has_name
        && box_overlaps(
            cx,
            cy - geom.name_top_ext,
            cy + geom.name_bot_off,
            geom.name_half_w,
            other.cx,
            other_cy - other.name_top_ext,
            other_cy + other.name_bot_off,
            other.name_half_w,
            pad_x,
            pad_y,
        )
    {
        return true;
    }
    false
}

fn slot_conflicts_with(cx: f32, cy: f32, dy: f32, query: &SlotQuery, other: &Placed) -> bool {
    if !other.blocks_slot {
        return false;
    }
    if geom_overlaps(cx, cy, &query.geom, other, other.cy, query.pad_x, query.pad_y) {
        return true;
    }
    // 同时核对两者共同清晰存续末期: 防止后发但初速度更快的新飘字在上升途中追尾撞上前一条。
    let delta_ms = other.solid_rem_ms.min(query.solid_rem_ms);
    if delta_ms <= 0.0 || query.rise_px <= 0.0 {
        return false;
    }
    let end_life = ((query.age + delta_ms) / query.dur).clamp(0.0, 1.0);
    let end_cy =
        (query.y - style::rise_offset(end_life, query.rise_px, query.ui) + dy).clamp(query.min_cy, query.max_cy);
    let other_end_cy = if delta_ms >= other.solid_rem_ms {
        other.solid_end_cy
    } else {
        other.cy + (other.solid_end_cy - other.cy) * (delta_ms / other.solid_rem_ms)
    };
    geom_overlaps(cx, end_cy, &query.geom, other, other_end_cy, query.pad_x, query.pad_y)
}

fn slot_clear(placed: &[Placed], query: &SlotQuery, dx: f32, dy: f32) -> bool {
    let cx = (query.x + dx).clamp(query.min_cx, query.max_cx);
    let cy = (query.base_y + dy).clamp(query.min_cy, query.max_cy);
    placed.iter().all(|other| !slot_conflicts_with(cx, cy, dy, query, other))
}

/// 槽位代价打分: 紧贴打点距离为主, 叠加向下堆叠惩罚(避猎人)与屏幕中心安全区柔和排斥(让出刀光与中心视野)。
fn slot_cost(dx: f32, dy: f32, query: &SlotQuery) -> f32 {
    let cx = (query.x + dx).clamp(query.min_cx, query.max_cx);
    let cy = (query.base_y + dy).clamp(query.min_cy, query.max_cy);
    let dist = approx_hypot(dx, dy);
    let down_pen = if dy > 0.0 { dy * 1.05 } else { 0.0 };
    let nx = (cx - query.display_w * 0.50) / (query.display_w * 0.22).max(1.0);
    let ny = (cy - query.display_h * 0.54) / (query.display_h * 0.24).max(1.0);
    let r2 = nx * nx + ny * ny;
    let center_pen = if r2 < 1.0 { (1.0 - r2) * (query.max_num_px * 1.15) } else { 0.0 };
    dist + down_pen + center_pen
}

/// 为首次绘制的飘字挑选打点聚焦且避开屏幕中心的 2D 防重叠槽位:
/// - 预览飘字(`pinned`): 保持单列从上往下整齐排布;
/// - 实战首击: 直接落在命中点 `(0, 0)` 精准标示打点;
/// - 实战连击: 在受控半径的扇形候选槽中按综合代价选优(紧贴打点 + 优先上方与中心外侧);
///   超密集满簇时在打点紧邻核心复用最旧槽位并平滑退让旧字。
fn pick_slot(placed: &[Placed], query: SlotQuery) -> SlotPick {
    if query.pinned {
        for row in 0..PREVIEW_ROWS as i32 {
            let dy = row as f32 * query.preview_row_step;
            if slot_clear(placed, &query, 0.0, dy) {
                return SlotPick { offset: (0.0, dy), reclaimed: false };
            }
        }
        return SlotPick {
            offset: (0.0, (query.spare as usize % PREVIEW_ROWS) as f32 * query.preview_row_step),
            reclaimed: false,
        };
    }

    if slot_clear(placed, &query, 0.0, 0.0) {
        return SlotPick { offset: (0.0, 0.0), reclaimed: false };
    }

    let mut best: Option<((f32, f32), f32)> = None;
    for &(col_k, row_k) in &FAN_SLOTS[1..] {
        let dx = style::whole(col_k * query.step_x);
        let dy = style::whole(row_k * query.step_y);
        if dx.abs() > query.max_dx || dy < -query.max_dy_up || dy > query.max_dy_down {
            continue;
        }
        if !slot_clear(placed, &query, dx, dy) {
            continue;
        }
        let cost = slot_cost(dx, dy, &query);
        let better = match best {
            Some((_, best_cost)) => cost < best_cost,
            None => true,
        };
        if better {
            best = Some(((dx, dy), cost));
        }
    }
    if let Some((offset, _)) = best {
        return SlotPick { offset, reclaimed: false };
    }

    // 极端满簇兜底: 留在打点核心, 挑选所覆盖旧飘字最老的槽位(并由调用方平滑加速其淡出)。
    let mut best_offset = (0.0, 0.0);
    let mut best_min_age = 0u32;
    let mut found = false;
    for &(col_k, row_k) in &CORE_RECLAIM_SLOTS {
        let dx = style::whole(col_k * query.step_x).clamp(-query.max_dx, query.max_dx);
        let dy = style::whole(row_k * query.step_y).clamp(-query.max_dy_up, query.max_dy_down);
        let cx = (query.x + dx).clamp(query.min_cx, query.max_cx);
        let cy = (query.base_y + dy).clamp(query.min_cy, query.max_cy);
        let mut min_age = u32::MAX;
        for other in placed {
            if slot_conflicts_with(cx, cy, dy, &query, other) {
                let other_age = query.now_ms.wrapping_sub(other.born_ms);
                if other_age < min_age {
                    min_age = other_age;
                }
            }
        }
        if !found || min_age > best_min_age {
            best_offset = (dx, dy);
            best_min_age = min_age;
            found = true;
        }
    }
    SlotPick { offset: best_offset, reclaimed: true }
}

fn distance(a: f32, b: f32) -> f32 {
    if a > b { a - b } else { b - a }
}

fn measure(font: *mut ImFont, px: f32, text: &str) -> f32 {
    let range = text.as_bytes().as_ptr_range();
    let size = unsafe {
        ImFont_CalcTextSizeA(font, px, f32::MAX, 0.0, range.start.cast(), range.end.cast(), null_mut())
    };
    if size.x.is_finite() { size.x } else { 0.0 }
}

/// 按未乘防御率的 `(phys_raw, elem_raw)` 比例把最终显示伤害 `total` 拆成 `(phys, elem)`, 严格保证 `phys + elem == total`。
pub(crate) fn split_damage(total: u16, phys_raw: u16, elem_raw: u16) -> Option<(u16, u16)> {
    if elem_raw == 0 || total == 0 {
        return None;
    }
    let t = total as u32;
    let p = phys_raw as u32;
    let e = elem_raw as u32;
    if p == 0 {
        return Some((0, total));
    }
    let sum = p + e;
    if sum == t {
        return Some((phys_raw, elem_raw));
    }
    let mut elem = ((t * e + sum / 2) / sum).min(t) as u16;
    if elem == 0 && total > 1 {
        elem = 1;
    }
    let phys = total.saturating_sub(elem);
    Some((phys, elem))
}

fn push_bytes(bytes: &[u8], buffer: &mut [u8], len: &mut usize) {
    for &b in bytes {
        if let Some(slot) = buffer.get_mut(*len) {
            *slot = b;
            *len += 1;
        }
    }
}

fn push_u16(value: u16, buffer: &mut [u8], len: &mut usize) {
    let mut divisor = 10_000;
    let mut started = false;
    while divisor > 0 {
        let digit = (value / divisor % 10) as u8;
        if digit != 0 || started || divisor == 1 {
            started = true;
            if let Some(slot) = buffer.get_mut(*len) {
                *slot = b'0' + digit;
                *len += 1;
            }
        }
        divisor /= 10;
    }
}

/// `1234` 或会心 `1234!`。
fn format_damage(damage: u16, critical: bool, buffer: &mut [u8; 16]) -> &str {
    let mut len = 0;
    push_u16(damage, buffer, &mut len);
    if critical {
        push_bytes(b"!", buffer, &mut len);
    }
    core::str::from_utf8(buffer.get(..len).unwrap_or(&[])).unwrap_or("")
}

/// 高频整合角标: 同部位累加 `x3` 或伴生整合 `[+3]`(纯 ASCII, 复用数字字体)。
fn format_burst_badge(hit_count: u16, companion_dmg: u16, buffer: &mut [u8; 16]) -> Option<&str> {
    let mut len = 0;
    if hit_count >= 2 {
        push_bytes(b"x", buffer, &mut len);
        push_u16(hit_count, buffer, &mut len);
    } else if companion_dmg > 0 {
        push_bytes(b"[+", buffer, &mut len);
        push_u16(companion_dmg, buffer, &mut len);
        push_bytes(b"]", buffer, &mut len);
    } else {
        return None;
    }
    core::str::from_utf8(buffer.get(..len).unwrap_or(&[])).ok()
}

/// 物理/属性拆分后缀:
/// - 紧凑模式: `(44+11)`(纯 ASCII, 复用数字字体 + 五属性着色);
/// - 完整模式: 中文 `(物:44/属:11)`, 英文 `(P:44/E:11)`。
fn format_split_detail(
    phys: u16,
    elem: u16,
    split_style: SplitStyle,
    chinese: bool,
    buffer: &mut [u8; 32],
) -> &str {
    let mut len = 0;
    match split_style {
        SplitStyle::Compact => {
            push_bytes(b"(", buffer, &mut len);
            push_u16(phys, buffer, &mut len);
            push_bytes(b"+", buffer, &mut len);
            push_u16(elem, buffer, &mut len);
            push_bytes(b")", buffer, &mut len);
        }
        SplitStyle::Full => {
            push_bytes(if chinese { "(\u{7269}:".as_bytes() } else { b"(P:" }, buffer, &mut len);
            push_u16(phys, buffer, &mut len);
            push_bytes(if chinese { "/\u{5C5E}:".as_bytes() } else { b"/E:" }, buffer, &mut len);
            push_u16(elem, buffer, &mut len);
            push_bytes(b")", buffer, &mut len);
        }
    }
    core::str::from_utf8(buffer.get(..len).unwrap_or(&[])).unwrap_or("")
}
