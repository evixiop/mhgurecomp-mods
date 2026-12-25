//! 诊断日志(菜单里的 "Diagnostic log")。全部在绘制线程上输出, hook 里不写日志。
//!
//! - 每次命中一行: 伤害、来源、招式键、键的 9 个输入字段、查到的名字。补新招式名时把 `key=`
//!   后面的 16 位十六进制抄进 `move_names.tsv` 即可;
//!   `frame=` / `t=` 是入队时的帧号和插件毫秒时钟, 紧跟在 `dmg=` 后面(行尾会被 Forge 的 512 字节
//!   缓冲区截掉), 相邻两行相减就是两次命中隔了几帧、几毫秒; `at=` 是命中点 XYZ(没读到为 `-`),
//!   `target=` 是部位伤害的目标对象地址。这些都是 hook 本来就有的值, 不多读内存;
//! - 每次空挥/空射输出三行: `[dmgtext] swing ...`(武器/动作/动作值/key/9 字段) + 两行可直接
//!   复制修改的招式名模板(`[dmgtext] user_names.tsv: ...` 与 `[dmgtext] move_names.tsv: ...`);
//! - 每 5 秒一行统计: 相机状态、飘字数量、丢失条数。

use core::sync::atomic::Ordering::Relaxed;

use forge::log::prelude::*;

use crate::camera::{self, Camera, Slot};
use crate::game::KEY_BYTES;
use crate::hit::{
    Hit, Swing, FLAG_BLAST, FLAG_HITZONE, FLAG_HUNTER, FLAG_LOCAL, FLAG_NO_ROSTER, FLAG_POISON, FLAG_POSITION,
};
use crate::names::{MoveCtx, Name};
use crate::popup::Stats;
use crate::Owned;

/// 一帧最多输出多少行命中: 多段攻击同一帧打出十几下时, 日志不拖慢游戏。
const LINES_PER_FRAME: u32 = 8;
const STATS_PERIOD_MS: u32 = 5000;

struct State {
    frame: u32,
    lines: u32,
    /// 因为上面的限制没有输出的命中数。
    skipped: u32,
    swing_frame: u32,
    swing_lines: u32,
    stats_ms: u32,
    hits: u32,
}

/// 只在绘制线程上读写。
static STATE: Owned<State> =
    Owned::new(State { frame: 0, lines: 0, skipped: 0, swing_frame: 0, swing_lines: 0, stats_ms: 0, hits: 0 });

/// 招式键的 9 个输入字段, 按哈希顺序; 标签是字段在命中对象里的偏移。
pub struct Fields<'a>(pub &'a [u8; KEY_BYTES]);

impl core::fmt::Display for Fields<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let b = self.0;
        let word = |at: usize| u16::from_le_bytes([b[at], b[at + 1]]);
        let long = |at: usize| u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]]);
        write!(
            f,
            "6c:{:02x} 57:{:02x} 9c:{:04x} a6:{:04x} a8:{:04x} 40:{:04x} 52:{:04x} 94:{:08x} 98:{:08x}",
            b[0],
            b[1],
            word(2),
            word(4),
            word(6),
            word(8),
            word(10),
            long(12),
            long(16)
        )
    }
}

/// 一个 `f32` 位模式: 有限且绝对值 < 1e6 时显示两位小数, 否则(多半不是坐标)显示 `#` 加十六进制。
/// 不让垃圾值打出几十位数字, 把一行挤出 Forge 512 字节的日志缓冲区。
struct F(u32);

impl core::fmt::Display for F {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let value = f32::from_bits(self.0);
        if value.is_finite() && value > -1.0e6 && value < 1.0e6 {
            write!(f, "{:.2}", value)
        } else {
            write!(f, "#{:08X}", self.0)
        }
    }
}

/// 三个 `f32` 位模式, `x,y,z`; `ok == false`(没读到)时显示 `-`。
struct Xyz<'a>(bool, &'a [u32; 3]);

impl core::fmt::Display for Xyz<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Xyz(ok, v) = self;
        if *ok { write!(f, "{},{},{}", F(v[0]), F(v[1]), F(v[2])) } else { f.write_str("-") }
    }
}

/// 精确上下文 ID (`XXXXXXXX`); 无上下文时显示 `-`。
struct CtxId(MoveCtx);

impl core::fmt::Display for CtxId {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self.0.exact_id() {
            Some(id) => write!(f, "{:08X}", id),
            None => f.write_str("-"),
        }
    }
}

fn elem_label(kind: u8) -> &'static str {
    match kind {
        crate::hit::ELEM_FIRE => "fire",
        crate::hit::ELEM_WATER => "water",
        crate::hit::ELEM_THUNDER => "thunder",
        crate::hit::ELEM_ICE => "ice",
        crate::hit::ELEM_DRAGON => "dragon",
        _ => "-",
    }
}

/// 一次命中(出队时调用)。
pub fn hit(hit: &Hit, key: u64, name: Option<&Name<'_>>, frame: u32) {
    let state = unsafe { &mut *STATE.get() };
    state.hits = state.hits.wrapping_add(1);
    if state.frame != frame {
        state.frame = frame;
        state.lines = 0;
    }
    if state.lines >= LINES_PER_FRAME {
        state.skipped = state.skipped.wrapping_add(1);
        return;
    }
    state.lines += 1;
    // 肉质直接为整数(0..=255); 不吃物理肉质或未查到表项时显示 -1。
    let zone = if hit.flags & FLAG_HITZONE != 0 { hit.zone as i32 } else { -1 };
    let who = if hit.flags & FLAG_POISON != 0 {
        "poison"
    } else if hit.flags & FLAG_BLAST != 0 {
        "blast"
    } else if hit.flags & FLAG_NO_ROSTER != 0 {
        "unknown"
    } else if hit.flags & FLAG_LOCAL != 0 {
        "local"
    } else if hit.flags & FLAG_HUNTER != 0 {
        "hunter"
    } else {
        "other"
    };
    info!(
        "[dmgtext] hit dmg={} frame={} t={} raw={} ret={} part={} mode={} from={} kind={}/{} owner={:08x} affinity={} zone={} pos={} at={} target={:08x} key={:016X} ctx={} fields={} en=\"{}\" zh=\"{}\" phys={} elem={} etype={}",
        hit.damage,
        hit.frame,
        hit.time_ms,
        hit.raw as i16,
        hit.scaled as i16,
        hit.part,
        hit.mode,
        who,
        hit.owner_kind,
        hit.shot_kind,
        hit.owner,
        hit.affinity,
        zone,
        (hit.flags & FLAG_POSITION != 0) as u8,
        Xyz(hit.flags & FLAG_POSITION != 0, &hit.pos),
        hit.target,
        key,
        CtxId(hit.ctx),
        Fields(&hit.key),
        name.map_or("", |name| name.en),
        name.map_or("", |name| name.zh),
        hit.phys_raw,
        hit.elem_raw,
        elem_label(hit.elem_kind),
    );
}

/// 玩家动作大类/编号; 未读到时显示 `-`。
struct Act(bool, u16, u16);

impl core::fmt::Display for Act {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if self.0 { write!(f, "{:04X}/{:04X}", self.1, self.2) } else { f.write_str("-") }
    }
}

/// 一次空挥/空射(开启诊断日志时自动捕获输出; 附带可直接复制修改的 `user_names.tsv` 与 `move_names.tsv` 格式行)。
pub fn swing(swing: &Swing, key: u64, weapon: &str, name: Option<&Name<'_>>, frame: u32) {
    let state = unsafe { &mut *STATE.get() };
    if state.swing_frame != frame {
        state.swing_frame = frame;
        state.swing_lines = 0;
    }
    if state.swing_lines >= LINES_PER_FRAME {
        return;
    }
    state.swing_lines += 1;

    let (src, tsv_src, en, zh) = match name {
        Some(n) => {
            let s = if n.plain { "plain" } else { "signature" };
            (s, s, n.en, n.zh)
        }
        None => ("unlisted", "signature", "<EN>", "<ZH>"),
    };
    let mv = if swing.mv != 0 { swing.mv } else { u16::from_le_bytes([swing.key[2], swing.key[3]]) };
    info!(
        "[dmgtext] swing frame={} t={} weapon={} kind={}/{} seq={} mv={} act={} key={:016X} src={} ctx={} fields={} en=\"{}\" zh=\"{}\"",
        swing.frame,
        swing.time_ms,
        weapon,
        swing.owner_kind,
        swing.shot_kind,
        swing.seq,
        mv,
        Act(swing.has_act, swing.act_st, swing.act_no),
        key,
        src,
        CtxId(swing.ctx),
        Fields(&swing.key),
        name.map_or("", |n| n.en),
        name.map_or("", |n| n.zh),
    );
    info!("[dmgtext] user_names.tsv: {:016X} = {} | {}", key, en, zh);
    info!("[dmgtext] move_names.tsv: {:016X}\t{}\t{}\t{}", key, tsv_src, en, zh);
}

/// 每帧调用; 开着诊断时每 [`STATS_PERIOD_MS`] 输出一行。
pub fn stats(enabled: bool, now_ms: u32, camera: Option<&Camera>, stats: &Stats) {
    let state = unsafe { &mut *STATE.get() };
    if !enabled {
        state.stats_ms = now_ms;
        return;
    }
    if now_ms.wrapping_sub(state.stats_ms) < STATS_PERIOD_MS {
        return;
    }
    state.stats_ms = now_ms;
    let (slot, rect) = match camera {
        Some(camera) => (if camera.slot == Slot::Main { "main" } else { "fallback" }, camera.rect),
        None => ("none", [0; 4]),
    };
    info!(
        "[dmgtext] stats camera={} rect={},{},{},{} submits={} other_vtable=main+{:x} hits={} alive={} drawn={} lost={} unplaced={} unlogged={}",
        slot,
        rect[0],
        rect[1],
        rect[2],
        rect[3],
        camera::SUBMITS.load(Relaxed),
        camera::OTHER_VTABLE.load(Relaxed),
        state.hits,
        stats.alive,
        stats.drawn,
        stats.lost,
        stats.unplaced,
        state.skipped,
    );
}
