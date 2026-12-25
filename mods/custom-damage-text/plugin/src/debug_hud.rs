//! 屏幕调试面板: 空挥武器 / 空射弹道 / 命中怪物时在屏幕上实时展示招式 `key`、当前名称、动作值、
//! 9 个哈希字段以及当前武器与动作编号, 方便直接对照维护 `user_names.tsv` / `move_names.tsv`。
//!
//! 全部在绘制线程上运行; 关闭 `settings.debug_hud` 时零绘制、零内存查询、零字宽测量。
//! 不读取菜单语言(`menu_language` / `crate::text`), 语言随飘字招式名语言(`lang::chinese`)。

use core::fmt::Write;
use core::ptr::null_mut;

use forge::sys::imgui::{
    igGetBackgroundDrawList_Nil, igGetFont, ImDrawFlags, ImDrawList, ImDrawList_AddRect, ImDrawList_AddRectFilled,
    ImDrawList_AddText_FontPtr, ImFont, ImFont_CalcTextSizeA, ImVec2,
};

use crate::config::Settings;
use crate::diag;
use crate::game::{self, KEY_BYTES, OWNER_KIND_SHOT};
use crate::hit::{self, Hit, Swing, FLAG_HITZONE, FLAG_LOCAL, FLAG_NO_ROSTER};
use crate::lang;
use crate::mem;
use crate::names;
use crate::popup;
use crate::queue::{self, SwingReader};
use crate::style;
use crate::Owned;

/// 保留最近多少条空挥/命中记录(第 0 条展开显示完整字段, 其余压缩成单行连招历史)。
const HISTORY: usize = 6;
/// 字体加载后的图集预热帧数(与 `popup.rs` 一致)。
const WARMUP_FRAMES: u32 = 3;
/// 基准字号(1080p, `debug_size = 100%`)。
const BASE_PX: f32 = 18.0;
/// 一次空挥后若在这么多毫秒内产生了相同 `key` 的命中, 直接把最新一条空挥升级为命中, 避免重复两行。
const UPGRADE_WINDOW_MS: u32 = 1500;
/// 相同非零 `seq` 在这么多毫秒内去重, 避免同一判定框重复刷屏。
const DEDUP_WINDOW_MS: u32 = 500;
/// 面板最多显示的行数: 标题(1) + 最新招式详情(3) + 历史记录(HISTORY - 1)。
const MAX_LINES: usize = 4 + (HISTORY - 1);

#[derive(Clone, Copy, PartialEq, Eq)]
enum EventKind {
    Swing,
    Shot,
    Hit,
}

#[derive(Clone, Copy)]
struct Entry {
    kind: EventKind,
    time_ms: u32,
    key: u64,
    ctx: names::MoveCtx,
    key_bytes: [u8; KEY_BYTES],
    mv: u16,
    seq: u16,
    damage: u16,
    affinity: u8,
    has_hitzone: bool,
    zone: u8,
    part: u8,
    has_act: bool,
    act_st: u16,
    act_no: u16,
}

impl Entry {
    const EMPTY: Self = Self {
        kind: EventKind::Swing,
        time_ms: 0,
        key: 0,
        ctx: names::MoveCtx::NONE,
        key_bytes: [0; KEY_BYTES],
        mv: 0,
        seq: 0,
        damage: 0,
        affinity: 0,
        has_hitzone: false,
        zone: 0,
        part: 0,
        has_act: false,
        act_st: 0,
        act_no: 0,
    };
}

struct State {
    reader: SwingReader,
    entries: [Entry; HISTORY],
    len: usize,
    last_swing: Option<(u16, u64, u32)>,
}

/// 只在绘制线程上读写。
static STATE: Owned<State> = Owned::new(State {
    reader: SwingReader::new(),
    entries: [Entry::EMPTY; HISTORY],
    len: 0,
    last_swing: None,
});

/// 菜单点击「清空调试记录」时清空历史。
pub fn clear() {
    let state = unsafe { &mut *STATE.get() };
    state.len = 0;
    state.last_swing = None;
}

fn push_front(state: &mut State, entry: Entry) {
    let count = state.len.min(HISTORY - 1);
    let mut i = count;
    while i > 0 {
        state.entries[i] = state.entries[i - 1];
        i -= 1;
    }
    state.entries[0] = entry;
    state.len = (state.len + 1).min(HISTORY);
}

/// 由 `popup::frame` 在出队命中时调用(仅在 `settings.debug_hud` 开启时记录本机/未知猎人命中)。
pub fn record_hit(hit: &Hit, key: u64) {
    if hit.flags & (FLAG_LOCAL | FLAG_NO_ROSTER) == 0 {
        return;
    }
    let state = unsafe { &mut *STATE.get() };
    let has_hitzone = hit.flags & FLAG_HITZONE != 0;
    let base_mv = u16::from_le_bytes([hit.key[2], hit.key[3]]);
    if state.len > 0 {
        let top = &mut state.entries[0];
        let same_move = top.key == key || (hit.ctx.is_valid() && top.ctx == hit.ctx);
        if top.kind != EventKind::Hit
            && same_move
            && hit.time_ms.wrapping_sub(top.time_ms) <= UPGRADE_WINDOW_MS
        {
            top.kind = EventKind::Hit;
            top.time_ms = hit.time_ms;
            if hit.ctx.is_valid() {
                top.ctx = hit.ctx;
            }
            top.damage = hit.damage;
            top.affinity = hit.affinity;
            top.has_hitzone = has_hitzone;
            top.zone = hit.zone;
            top.part = hit.part;
            return;
        }
    }
    push_front(
        state,
        Entry {
            kind: EventKind::Hit,
            time_ms: hit.time_ms,
            key,
            ctx: hit.ctx,
            key_bytes: hit.key,
            mv: base_mv,
            seq: 0,
            damage: hit.damage,
            affinity: hit.affinity,
            has_hitzone,
            zone: hit.zone,
            part: hit.part,
            has_act: false,
            act_st: 0,
            act_no: 0,
        },
    );
}

fn accept_swing(
    state: &mut State,
    swing: &Swing,
    record_hud: bool,
    log_diag: bool,
    frame: u32,
    cached_weapon: &mut Option<Option<u8>>,
) {
    let key = names::key_of(&swing.key);
    if let Some((last_seq, last_key, last_ms)) = state.last_swing {
        if swing.seq != 0
            && last_seq == swing.seq
            && last_key == key
            && swing.time_ms.wrapping_sub(last_ms) < DEDUP_WINDOW_MS
        {
            return;
        }
    }
    state.last_swing = Some((swing.seq, key, swing.time_ms));
    if log_diag {
        let weapon = *cached_weapon.get_or_insert_with(read_live_weapon);
        let code = weapon.map_or("-", |id| weapon_label(id, false).0);
        names::with_name_ctx(key, swing.ctx, |name| diag::swing(swing, key, code, name.as_ref(), frame));
    }
    if !record_hud {
        return;
    }
    let kind = if swing.owner_kind == OWNER_KIND_SHOT { EventKind::Shot } else { EventKind::Swing };
    let mv = if swing.mv != 0 { swing.mv } else { u16::from_le_bytes([swing.key[2], swing.key[3]]) };
    push_front(
        state,
        Entry {
            kind,
            time_ms: swing.time_ms,
            key,
            ctx: swing.ctx,
            key_bytes: swing.key,
            mv,
            seq: swing.seq,
            damage: 0,
            affinity: 0,
            has_hitzone: false,
            zone: 0,
            part: 0,
            has_act: swing.has_act,
            act_st: swing.act_st,
            act_no: swing.act_no,
        },
    );
}

/// 每帧调用: 同步空挥捕获开关、排空空挥队列、写诊断日志并在开启时绘制屏幕调试面板。
pub fn frame(settings: &Settings, frame: u32, display: (f32, f32)) {
    let capture = settings.debug_hud || settings.diagnostic;
    hit::set_swing_capture(capture);
    let state = unsafe { &mut *STATE.get() };

    let mut words = [0u32; queue::SWING_WORDS];
    let mut taken = 0;
    let mut cached_weapon: Option<Option<u8>> = None;
    while taken < queue::SWING_SLOTS && state.reader.pop(&mut words) {
        if capture {
            let swing = Swing::from_words(&words);
            accept_swing(state, &swing, settings.debug_hud, settings.diagnostic, frame, &mut cached_weapon);
        }
        taken += 1;
    }

    if !settings.debug_hud || frame < WARMUP_FRAMES || !(display.0 >= 1.0 && display.1 >= 1.0) {
        return;
    }
    let list = unsafe { igGetBackgroundDrawList_Nil() };
    let name_font = popup::name_font_ptr();
    let fallback = unsafe { igGetFont() };
    let font = if name_font.is_null() { fallback } else { name_font };
    if list.is_null() || font.is_null() {
        return;
    }

    let has_cjk = !name_font.is_null();
    let chinese = has_cjk && lang::chinese(settings.language);
    let ui = (display.1 / 1080.0).clamp(0.5, 3.0);
    // 整个调试面板固定使用唯一整数字号, 避免 ImGui 重复烘焙图集。
    let px = style::whole(BASE_PX * ui * settings.debug_size as f32 / 100.0).clamp(10.0, 48.0);

    let mut rows = [Row::EMPTY; MAX_LINES];
    let mut count = 0usize;

    // 1. 标题行: 当前武器与动作状态
    let live = read_live_player();
    let mut header = Row::with_color(style::rgba(154, 214, 255, 1.0));
    write_header(&mut header.buf, live, chinese);
    rows[count] = header;
    count += 1;

    // 2. 空态提示或最近空挥/命中详情 + 连招历史
    if state.len == 0 {
        let mut hint = Row::with_color(style::rgba(200, 208, 220, 0.92));
        let _ = hint.buf.write_str(if chinese {
            "空挥武器或命中怪物，即显示招式 Key 与字段"
        } else {
            "Swing a weapon or hit a monster to show move key & fields"
        });
        rows[count] = hint;
        count += 1;
    } else {
        let top = state.entries[0];
        let top_color = match top.kind {
            EventKind::Hit => style::rgba(126, 242, 154, 1.0),
            EventKind::Shot => style::rgba(127, 212, 255, 1.0),
            EventKind::Swing => style::rgba(255, 224, 102, 1.0),
        };
        let mut line_a = Row::with_color(top_color);
        let mut line_b = Row::with_color(style::rgba(255, 255, 255, 1.0));
        let mut line_c = Row::with_color(style::rgba(184, 198, 216, 0.95));

        names::with_name_ctx(top.key, top.ctx, |resolved| {
            write_top_meta(&mut line_a.buf, &top, resolved.as_ref(), chinese);
            write_top_name(&mut line_b.buf, resolved.as_ref(), chinese, has_cjk);
        });
        write_top_fields(&mut line_c.buf, &top);

        rows[count] = line_a;
        rows[count + 1] = line_b;
        rows[count + 2] = line_c;
        count += 3;

        for idx in 1..state.len {
            if count >= MAX_LINES {
                break;
            }
            let entry = state.entries[idx];
            let mut hist = Row::with_color(style::rgba(210, 218, 230, 0.88));
            names::with_name_ctx(entry.key, entry.ctx, |resolved| {
                write_history_line(&mut hist.buf, idx + 1, &entry, resolved.as_ref(), chinese);
            });
            rows[count] = hist;
            count += 1;
        }
    }

    let pad_x = style::whole(10.0 * ui).max(4.0);
    let pad_y = style::whole(8.0 * ui).max(4.0);
    let line_h = style::whole(px * 1.28).max(px + 2.0);
    let gap_y = style::whole(4.0 * ui).max(2.0);
    let mut max_w = 0.0f32;
    for row in rows.get(..count).unwrap_or(&[]) {
        let w = measure(font, px, row.buf.as_str());
        if w > max_w {
            max_w = w;
        }
    }
    let extra_gaps = if state.len > 1 { gap_y * 2.0 } else { gap_y };
    let panel_w = style::whole(max_w + pad_x * 2.0).max(style::whole(120.0 * ui));
    let panel_h = style::whole(count as f32 * line_h + pad_y * 2.0 + extra_gaps);

    let margin = style::whole(8.0 * ui).max(4.0);
    let max_x = (display.0 - margin - panel_w).max(margin);
    let max_y = (display.1 - margin - panel_h).max(margin);
    let panel_x = style::whole((display.0 * settings.debug_x as f32 / 100.0).clamp(margin, max_x));
    let panel_y = style::whole((display.1 * settings.debug_y as f32 / 100.0).clamp(margin, max_y));
    let rounding = style::whole(6.0 * ui).max(2.0);

    add_rect_filled(list, (panel_x, panel_y), (panel_x + panel_w, panel_y + panel_h), style::rgba(12, 16, 24, 0.80), rounding);
    add_rect(list, (panel_x, panel_y), (panel_x + panel_w, panel_y + panel_h), style::rgba(140, 175, 220, 0.55), rounding, 1.0);

    let text_x = style::whole(panel_x + pad_x);
    let mut y = style::whole(panel_y + pad_y);
    for (idx, row) in rows.get(..count).unwrap_or(&[]).iter().enumerate() {
        if idx == 1 || (state.len > 1 && idx == 4) {
            y = style::whole(y + gap_y);
        }
        draw_text(list, font, px, (text_x, y), row.color, row.buf.as_str());
        y = style::whole(y + line_h);
    }
}

#[derive(Clone, Copy)]
struct LivePlayer {
    weapon: Option<u8>,
    act: Option<(u16, u16)>,
}

fn read_live_weapon() -> Option<u8> {
    let player = hit::local_player_ptr()?;
    let text = hit::main_base();
    mem::read32(player).and_then(|vt| game::weapon_from_vtable(vt.wrapping_sub(text)))
}

fn read_live_player() -> LivePlayer {
    let Some(player) = hit::local_player_ptr() else {
        return LivePlayer { weapon: None, act: None };
    };
    let text = hit::main_base();
    let weapon = mem::read32(player).and_then(|vt| game::weapon_from_vtable(vt.wrapping_sub(text)));
    let act = match player.checked_add(game::PLAYER_ACT_ST) {
        Some(addr) if mem::readable(addr, 6) => unsafe {
            Some((mem::peek16(addr), mem::peek16(player + game::PLAYER_ACT_NO)))
        },
        _ => None,
    };
    LivePlayer { weapon, act }
}

fn weapon_label(id: u8, chinese: bool) -> (&'static str, &'static str) {
    match id {
        0 => ("we00", if chinese { "大剑" } else { "Great Sword" }),
        1 => ("we01", if chinese { "片手剑" } else { "Sword & Shield" }),
        2 => ("we02", if chinese { "大锤" } else { "Hammer" }),
        3 => ("we03", if chinese { "长枪" } else { "Lance" }),
        4 => ("we04", if chinese { "重弩" } else { "Heavy Bowgun" }),
        6 => ("we06", if chinese { "轻弩" } else { "Light Bowgun" }),
        7 => ("we07", if chinese { "太刀" } else { "Long Sword" }),
        8 => ("we08", if chinese { "斩击斧" } else { "Switch Axe" }),
        9 => ("we09", if chinese { "铳枪" } else { "Gunlance" }),
        10 => ("we10", if chinese { "弓" } else { "Bow" }),
        11 => ("we11", if chinese { "双剑" } else { "Dual Blades" }),
        12 => ("we12", if chinese { "狩猎笛" } else { "Hunting Horn" }),
        13 => ("we13", if chinese { "操虫棍" } else { "Insect Glaive" }),
        14 => ("we14", if chinese { "盾斧" } else { "Charge Blade" }),
        15 => ("we15", if chinese { "猎猫" } else { "Prowler" }),
        _ => ("we??", if chinese { "未知" } else { "Unknown" }),
    }
}

fn write_header(buf: &mut Buf, live: LivePlayer, chinese: bool) {
    if chinese {
        let _ = buf.write_str("调试显示 | 武器: ");
    } else {
        let _ = buf.write_str("Debug HUD | Weapon: ");
    }
    match live.weapon {
        Some(id) => {
            let (code, name) = weapon_label(id, chinese);
            let _ = write!(buf, "{}({})", name, code);
        }
        None => {
            let _ = buf.write_str("-");
        }
    }
    if let Some((st, no)) = live.act {
        if chinese {
            let _ = write!(buf, "  动作: {:04X}/{:04X}", st, no);
        } else {
            let _ = write!(buf, "  Act: {:04X}/{:04X}", st, no);
        }
    }
}

fn write_top_meta(buf: &mut Buf, entry: &Entry, resolved: Option<&names::Name<'_>>, chinese: bool) {
    match entry.kind {
        EventKind::Swing => {
            let _ = buf.write_str(if chinese { "[空挥] " } else { "[Swing] " });
        }
        EventKind::Shot => {
            let _ = buf.write_str(if chinese { "[空射] " } else { "[Shot] " });
        }
        EventKind::Hit => {
            let _ = if chinese {
                write!(buf, "[命中 {}] ", entry.damage)
            } else {
                write!(buf, "[Hit {}] ", entry.damage)
            };
        }
    }
    let tag = match resolved {
        Some(name) if name.plain => if chinese { "普通" } else { "plain" },
        Some(_) => if chinese { "特色" } else { "sig" },
        None => if chinese { "未收录" } else { "unlisted" },
    };
    let _ = write!(buf, "KEY: {:016X}  [{}]  MV:{}", entry.key, tag, entry.mv);
    if entry.kind == EventKind::Hit {
        if entry.has_hitzone {
            let _ = if chinese {
                write!(buf, "  肉质:{} 部位:{}", entry.zone, entry.part)
            } else {
                write!(buf, "  hz:{} part:{}", entry.zone, entry.part)
            };
        } else {
            let _ = if chinese {
                write!(buf, "  部位:{}", entry.part)
            } else {
                write!(buf, "  part:{}", entry.part)
            };
        }
    } else if entry.seq != 0 {
        let _ = write!(buf, "  seq:{}", entry.seq);
    }
    if let Some(cid) = entry.ctx.exact_id() {
        let _ = write!(buf, "  CTX:{:08X}", cid);
    }
}

fn write_top_name(buf: &mut Buf, resolved: Option<&names::Name<'_>>, chinese: bool, has_cjk: bool) {
    match resolved {
        Some(name) if chinese => {
            if !name.zh.is_empty() {
                let _ = write!(buf, "招式: {}  |  EN: {}", name.zh, name.en);
            } else {
                let _ = write!(buf, "招式: (无中文)  |  EN: {}", name.en);
            }
        }
        Some(name) => {
            let _ = write!(buf, "Move: {}", name.en);
            if has_cjk && !name.zh.is_empty() {
                let _ = write!(buf, "  |  ZH: {}", name.zh);
            }
        }
        None => {
            let _ = buf.write_str(if chinese {
                "招式: 未收录（可复制上方 KEY 写入 user_names.tsv）"
            } else {
                "Move: unlisted (add KEY above to user_names.tsv)"
            });
        }
    }
}

fn write_top_fields(buf: &mut Buf, entry: &Entry) {
    let _ = write!(buf, "fields: {}", diag::Fields(&entry.key_bytes));
    if entry.has_act {
        let _ = write!(buf, "  act:{:04X}/{:04X}", entry.act_st, entry.act_no);
    }
}

fn write_history_line(buf: &mut Buf, rank: usize, entry: &Entry, resolved: Option<&names::Name<'_>>, chinese: bool) {
    let _ = write!(buf, "#{} ", rank);
    match entry.kind {
        EventKind::Swing => {
            let _ = buf.write_str(if chinese { "[空挥] " } else { "[Swing] " });
        }
        EventKind::Shot => {
            let _ = buf.write_str(if chinese { "[空射] " } else { "[Shot] " });
        }
        EventKind::Hit => {
            let _ = if chinese {
                write!(buf, "[命中 {}] ", entry.damage)
            } else {
                write!(buf, "[Hit {}] ", entry.damage)
            };
        }
    }
    let _ = write!(buf, "{:016X}  ", entry.key);
    match resolved {
        Some(name) => {
            let shown = name.text(chinese);
            let _ = buf.write_str(shown);
        }
        None => {
            let _ = buf.write_str(if chinese { "<未收录>" } else { "<unlisted>" });
        }
    }
    let _ = write!(buf, "  MV:{}", entry.mv);
}

#[derive(Clone, Copy)]
struct Buf {
    bytes: [u8; 160],
    len: usize,
}

impl Buf {
    const EMPTY: Self = Self { bytes: [0; 160], len: 0 };

    fn as_str(&self) -> &str {
        core::str::from_utf8(self.bytes.get(..self.len).unwrap_or(&[])).unwrap_or("")
    }
}

impl Write for Buf {
    fn write_str(&mut self, text: &str) -> core::fmt::Result {
        for ch in text.chars() {
            let mut utf8 = [0u8; 4];
            let encoded = ch.encode_utf8(&mut utf8).as_bytes();
            let Some(room) = self.bytes.get_mut(self.len..self.len + encoded.len()) else { break };
            room.copy_from_slice(encoded);
            self.len += encoded.len();
        }
        Ok(())
    }
}

#[derive(Clone, Copy)]
struct Row {
    buf: Buf,
    color: u32,
}

impl Row {
    const EMPTY: Self = Self { buf: Buf::EMPTY, color: 0 };

    const fn with_color(color: u32) -> Self {
        Self { buf: Buf::EMPTY, color }
    }
}

fn measure(font: *mut ImFont, px: f32, text: &str) -> f32 {
    let range = text.as_bytes().as_ptr_range();
    let size = unsafe {
        ImFont_CalcTextSizeA(font, px, f32::MAX, 0.0, range.start.cast(), range.end.cast(), null_mut())
    };
    if size.x.is_finite() { size.x } else { 0.0 }
}

fn add_rect_filled(list: *mut ImDrawList, p0: (f32, f32), p1: (f32, f32), color: u32, rounding: f32) {
    unsafe {
        ImDrawList_AddRectFilled(
            list,
            ImVec2 { x: p0.0, y: p0.1 },
            ImVec2 { x: p1.0, y: p1.1 },
            color,
            rounding,
            ImDrawFlags(0),
        );
    }
}

fn add_rect(list: *mut ImDrawList, p0: (f32, f32), p1: (f32, f32), color: u32, rounding: f32, thickness: f32) {
    unsafe {
        ImDrawList_AddRect(
            list,
            ImVec2 { x: p0.0, y: p0.1 },
            ImVec2 { x: p1.0, y: p1.1 },
            color,
            rounding,
            thickness,
            ImDrawFlags(0),
        );
    }
}

fn draw_text(list: *mut ImDrawList, font: *mut ImFont, px: f32, at: (f32, f32), color: u32, text: &str) {
    let range = text.as_bytes().as_ptr_range();
    unsafe {
        ImDrawList_AddText_FontPtr(
            list,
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
