//! 招式名: 精确上下文(`MoveCtx`)优先 + 20 字节 FNV-1a 64 回退查表。
//!
//! 名字按五层优先级合并(高 → 低):
//! 1. `romfs/nativeNX/dmgtext/user_names.tsv` 中的精确覆写(`ctx:8位上下文ID` > `16位key`, 更新模组不覆盖);
//! 2. `user_names.tsv` 中的 `@原名` 批量改名(一行即可改掉同一招式的全部关联上下文与 key);
//! 3. `romfs/nativeNX/dmgtext/move_names.tsv` 默认运行时表(用户修改或新增的行覆盖下层; 未修改的默认行不覆盖精确上下文);
//! 4. 编译进插件的精确上下文表 [`crate::moves::ACT_OVERRIDES`] / [`crate::moves::EXACT_MOVES`](零键冲突, 覆盖近战 + 远程/炮击/瓶爆/猎虫/猎猫);
//! 5. 编译进插件的 FNV 回退表 [`crate::moves::MOVES`](`scripts/dmgtext_moves.py` 的生成物)。
//!
//! 运行时表文本保存在绘制线程拥有的 `String` 缓冲区内, 菜单点击「加载默认名称表 / 加载自定义名称表」时
//! 整体替换并释放旧内存, 零 `Box::leak`、零悬垂引用。

use alloc::string::String;
use alloc::vec::Vec;
use core::ffi::CStr;

use forge::log::prelude::*;

use crate::files;
use crate::game::{
    self, CTX_KIND_PLAYER_HDP, CTX_KIND_PROWLER_HDP, CTX_KIND_SHELL_HDS, KEY_BYTES, WEAPON_AIROU_COM, WEAPON_COM,
    WEAPON_PROWLER,
};
use crate::moves::{ACT_OVERRIDES, EXACT_MOVES, EXACT_NAMES, MOVES};
use crate::Owned;

const TABLE_PATH: &CStr = c"app:/nativeNX/dmgtext/move_names.tsv";
const USER_PATH: &CStr = c"app:/nativeNX/dmgtext/user_names.tsv";
/// 单张运行时表的大小上限(默认整表约 55 KB)。
const TABLE_LIMIT: usize = 512 * 1024;

/// 命中构建入口捕获的精确上下文(8 字节整数, 随队列无锁传递)。
///
/// - `ctx0 = (kind << 24) | (source_id << 16) | (hit_idx & 0xFFFF)`
/// - `ctx1 = (table_kind << 24) | (act_flags << 16) | (act_no & 0xFFFF)`
///   其中 `act_flags` bit0 = 读到玩家动作, bit1 = `act_st == 0x0010` (武器动作), bit2 = 发射物 `sh_idx` 有效。
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub struct MoveCtx {
    pub ctx0: u32,
    pub ctx1: u32,
}

impl MoveCtx {
    pub const NONE: Self = Self { ctx0: 0, ctx1: 0 };
    pub const ACT_FLAG_VALID: u8 = 1 << 0;
    pub const ACT_FLAG_WEAPON: u8 = 1 << 1;
    pub const ACT_FLAG_SHELL_SH: u8 = 1 << 2;

    pub const fn new(kind: u8, source_id: u8, table_kind: u8, hit_idx: u16, act_flags: u8, act_no: u16) -> Self {
        Self {
            ctx0: ((kind as u32) << 24) | ((source_id as u32) << 16) | (hit_idx as u32),
            ctx1: ((table_kind as u32) << 24) | ((act_flags as u32) << 16) | (act_no as u32),
        }
    }

    pub const fn from_words(ctx0: u32, ctx1: u32) -> Self {
        Self { ctx0, ctx1 }
    }

    pub const fn kind(self) -> u8 {
        (self.ctx0 >> 24) as u8
    }

    pub const fn source_id(self) -> u8 {
        (self.ctx0 >> 16) as u8
    }

    pub const fn hit_idx(self) -> u16 {
        self.ctx0 as u16
    }

    pub const fn table_kind(self) -> u8 {
        (self.ctx1 >> 24) as u8
    }

    pub const fn act_flags(self) -> u8 {
        (self.ctx1 >> 16) as u8
    }

    pub const fn act_no(self) -> u16 {
        self.ctx1 as u16
    }

    pub const fn is_valid(self) -> bool {
        self.kind() != 0
    }

    pub const fn has_weapon_act(self) -> bool {
        self.act_flags() & (Self::ACT_FLAG_VALID | Self::ACT_FLAG_WEAPON)
            == (Self::ACT_FLAG_VALID | Self::ACT_FLAG_WEAPON)
    }

    pub const fn has_shell_sh(self) -> bool {
        self.act_flags() & Self::ACT_FLAG_SHELL_SH != 0
    }

    pub const fn has_act_override(self) -> bool {
        self.has_weapon_act() || self.has_shell_sh()
    }

    /// 归一化为 `EXACT_MOVES` / `ACT_OVERRIDES` 的 32 位查表键。
    pub const fn exact_id(self) -> Option<u32> {
        let idx = (self.hit_idx() & 0x0FFF) as u32;
        match self.kind() {
            CTX_KIND_PLAYER_HDP => {
                let tk = (self.table_kind() & 0x0F) as u32;
                let src = if tk == 0 {
                    if self.source_id() == WEAPON_PROWLER { WEAPON_AIROU_COM } else { WEAPON_COM }
                } else {
                    self.source_id()
                };
                Some(((CTX_KIND_PLAYER_HDP as u32) << 24) | ((src as u32) << 16) | (tk << 12) | idx)
            }
            CTX_KIND_PROWLER_HDP => {
                Some(((CTX_KIND_PLAYER_HDP as u32) << 24) | ((WEAPON_PROWLER as u32) << 16) | (1 << 12) | idx)
            }
            CTX_KIND_SHELL_HDS => {
                Some(((CTX_KIND_SHELL_HDS as u32) << 24) | ((self.source_id() as u32) << 16) | idx)
            }
            _ => None,
        }
    }

    pub const fn pack_act_flags(has_act: bool, act_st: u16) -> u8 {
        if !has_act {
            0
        } else if act_st == game::ACT_ST_WEAPON {
            Self::ACT_FLAG_VALID | Self::ACT_FLAG_WEAPON
        } else {
            Self::ACT_FLAG_VALID
        }
    }
}

/// 一个招式的显示名(生命周期绑定于内置常量或绘制线程当前名称表)。
#[derive(Clone, Copy)]
pub struct Name<'a> {
    pub en: &'a str,
    /// 可能为空; 为空时中文界面也显示英文名。
    pub zh: &'a str,
    /// `true` = 普通攻击(离线标注); `false` = 特色招式(狩技、风格专属动作、支援行动)。
    pub plain: bool,
}

impl<'a> Name<'a> {
    pub fn text(&self, chinese: bool) -> &'a str {
        if chinese && !self.zh.is_empty() { self.zh } else { self.en }
    }
}

/// 指向所属 `String` 缓冲区的字节切片范围, 避免自引用结构体与 `Box::leak`。
#[derive(Clone, Copy)]
struct Span {
    start: u32,
    len: u32,
}

impl Span {
    const EMPTY: Self = Self { start: 0, len: 0 };

    fn from_subslice(buf: &str, part: &str) -> Self {
        if part.is_empty() {
            return Self::EMPTY;
        }
        let base = buf.as_ptr() as usize;
        let ptr = part.as_ptr() as usize;
        if ptr >= base && ptr.saturating_add(part.len()) <= base.saturating_add(buf.len()) {
            Self { start: (ptr - base) as u32, len: part.len() as u32 }
        } else {
            Self::EMPTY
        }
    }

    fn slice<'a>(self, buf: &'a str) -> &'a str {
        if self.len == 0 {
            return "";
        }
        let start = self.start as usize;
        let end = start.saturating_add(self.len as usize);
        buf.get(start..end).unwrap_or("")
    }
}

/// 按 `key` 匹配的运行时行。`en` / `zh` 为空、`plain` 为 `None` 表示"沿用下层值"。
#[derive(Clone, Copy)]
struct KeyRow {
    key: u64,
    en: Span,
    zh: Span,
    plain: Option<bool>,
}

/// 按精确上下文 ID (`ctx:XXXXXXXX`) 匹配的运行时行。
#[derive(Clone, Copy)]
struct CtxRow {
    ctx_id: u32,
    en: Span,
    zh: Span,
    plain: Option<bool>,
}

/// 按原名(`en` ASCII 大小写不敏感 / `zh` 精确匹配)批量改名的一条规则。
#[derive(Clone, Copy)]
struct AliasRow {
    target: Span,
    en: Span,
    zh: Span,
}

/// 招式名称表来源(菜单 / 配置持久化)。
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// 仅使用默认名称表(内置表 + `move_names.tsv`), 不加载 `user_names.tsv`。
    Default = 0,
    /// 加载默认名称表 + 个人自定义表 `user_names.tsv`(若存在)。
    Custom = 1,
}

impl Source {
    pub fn from_text(text: &str) -> Option<Self> {
        match text {
            "default" | "0" => Some(Self::Default),
            "custom" | "1" => Some(Self::Custom),
            _ => None,
        }
    }

    pub const fn as_text(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Custom => "custom",
        }
    }
}

/// [`load`] 对单张表的读取结果, 菜单和日志都用它。
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// 还没读(第一帧之前)。
    Pending,
    /// 文件不存在, 未覆盖。
    BuiltIn,
    /// 读到了有效规则; 值是生效条数。
    Loaded(u32),
    /// 文件存在但没用上(太大 / 不是 UTF-8 / 没有一行能解析)。
    Rejected,
}

struct Store {
    extra_buf: String,
    extra_rows: Vec<KeyRow>,
    extra_status: Status,
    user_buf: String,
    user_rows: Vec<KeyRow>,
    user_ctx_rows: Vec<CtxRow>,
    user_aliases: Vec<AliasRow>,
    user_status: Status,
    /// 每次加载/重载递增, 供 `popup.rs` 立即失效文字宽度缓存。
    generation: u32,
}

impl Store {
    const fn new() -> Self {
        Self {
            extra_buf: String::new(),
            extra_rows: Vec::new(),
            extra_status: Status::Pending,
            user_buf: String::new(),
            user_rows: Vec::new(),
            user_ctx_rows: Vec::new(),
            user_aliases: Vec::new(),
            user_status: Status::Pending,
            generation: 0,
        }
    }
}

/// 运行时名称表存储; 只在绘制线程上读写。
static STORE: Owned<Store> = Owned::new(Store::new());

/// 招式键: 20 个输入字节的 FNV-1a 64。
pub fn key_of(bytes: &[u8; KEY_BYTES]) -> u64 {
    let mut hash: u64 = 0xCBF2_9CE4_8422_2325;
    for &byte in bytes {
        hash = (hash ^ byte as u64).wrapping_mul(0x0000_0100_0000_01B3);
    }
    hash
}

/// 在绘制线程安全借用当前名称表查找招式名(精确上下文优先, 失败回退 FNV 键)。
pub fn with_name_ctx<R>(key: u64, ctx: MoveCtx, f: impl FnOnce(Option<Name<'_>>) -> R) -> R {
    let store = unsafe { &*STORE.get() };
    f(resolve(store, key, ctx))
}

fn lookup_exact(ctx: MoveCtx) -> Option<Name<'static>> {
    let ctx_id = ctx.exact_id()?;
    if ctx.has_act_override() {
        let act_no = ctx.act_no();
        if let Ok(idx) = ACT_OVERRIDES.binary_search_by_key(&(ctx_id, act_no), |entry| (entry.ctx_id, entry.act_no)) {
            if let Some(entry) = ACT_OVERRIDES.get(idx) {
                return Some(Name { en: entry.en, zh: entry.zh, plain: entry.plain });
            }
        }
    }
    let idx = EXACT_MOVES.binary_search_by_key(&ctx_id, |entry| entry.ctx_id).ok()?;
    let entry = EXACT_MOVES.get(idx)?;
    let pair = EXACT_NAMES.get(entry.name_idx as usize)?;
    Some(Name { en: pair.en, zh: pair.zh, plain: entry.plain })
}

fn merge_fields<'a>(
    base: Option<Name<'a>>,
    en: &'a str,
    zh: &'a str,
    plain: Option<bool>,
    default_plain: bool,
) -> Option<Name<'a>> {
    match base {
        Some(base) => Some(Name {
            en: if en.is_empty() { base.en } else { en },
            zh: if zh.is_empty() { base.zh } else { zh },
            plain: plain.unwrap_or(base.plain),
        }),
        // 下层没有的键: 至少要有一个名字; 只写了中文时两种语言都显示它。
        None => {
            if en.is_empty() && zh.is_empty() {
                None
            } else {
                Some(Name { en: if en.is_empty() { zh } else { en }, zh, plain: plain.unwrap_or(default_plain) })
            }
        }
    }
}

fn merge_key<'a>(base: Option<Name<'a>>, row: Option<&KeyRow>, buf: &'a str, default_plain: bool) -> Option<Name<'a>> {
    match row {
        Some(row) => merge_fields(base, row.en.slice(buf), row.zh.slice(buf), row.plain, default_plain),
        None => base,
    }
}

fn merge_ctx<'a>(base: Option<Name<'a>>, row: Option<&CtxRow>, buf: &'a str, default_plain: bool) -> Option<Name<'a>> {
    match row {
        Some(row) => merge_fields(base, row.en.slice(buf), row.zh.slice(buf), row.plain, default_plain),
        None => base,
    }
}

/// 判断 `move_names.tsv` 的某一行是否与内置 `MOVES` 完全一致(即用户未改动该行)。
fn row_matches_builtin(row: &KeyRow, buf: &str, built_in: Option<Name<'_>>) -> bool {
    let Some(base) = built_in else {
        return false;
    };
    let en = row.en.slice(buf);
    let zh = row.zh.slice(buf);
    (en.is_empty() || en == base.en)
        && (zh.is_empty() || zh == base.zh)
        && (row.plain.is_none() || row.plain == Some(base.plain))
}

fn resolve<'a>(store: &'a Store, key: u64, ctx: MoveCtx) -> Option<Name<'a>> {
    let built_in_fnv = MOVES
        .binary_search_by_key(&key, |entry| entry.key)
        .ok()
        .and_then(|index| MOVES.get(index))
        .map(|entry| Name { en: entry.en, zh: entry.zh, plain: entry.plain });

    let built_in_exact = lookup_exact(ctx);

    let extra = store
        .extra_rows
        .binary_search_by_key(&key, |row| row.key)
        .ok()
        .and_then(|index| store.extra_rows.get(index));

    // 默认随包发布的 move_names.tsv 中与内置 MOVES 完全相同的行不得覆盖精确上下文查表结果;
    // 若用户编辑了 move_names.tsv 或新增了内置表里没有的 key, 则照常覆盖。
    let base = match (built_in_exact, extra) {
        (Some(exact), Some(row)) if !row_matches_builtin(row, &store.extra_buf, built_in_fnv) => {
            merge_key(Some(exact), Some(row), &store.extra_buf, true)
        }
        (Some(exact), _) => Some(exact),
        (None, row) => merge_key(built_in_fnv, row, &store.extra_buf, true),
    };

    // 第 2 层: user_names.tsv 的 `@原名` 批量替换(匹配下层的 en 或 zh, 按出现顺序叠加, 后者覆盖前者)。
    let aliased = match base {
        Some(orig) if !store.user_aliases.is_empty() => {
            let mut out = orig;
            for alias in &store.user_aliases {
                let target = alias.target.slice(&store.user_buf);
                let matched = (!orig.zh.is_empty() && orig.zh == target) || orig.en.eq_ignore_ascii_case(target);
                if matched {
                    let en = alias.en.slice(&store.user_buf);
                    let zh = alias.zh.slice(&store.user_buf);
                    if !en.is_empty() {
                        out.en = en;
                    }
                    if !zh.is_empty() {
                        out.zh = zh;
                    }
                }
            }
            Some(out)
        }
        other => other,
    };

    // 第 1 层: user_names.tsv 的精确 16 位 key 覆写, 以及更精确的 `ctx:XXXXXXXX` 上下文覆写。
    // 用户在 user_names.tsv 里手动新增未知 key/ctx 且未写 source 时, 默认归为 signature(保证"仅特色招式"模式也可见)。
    let user_key = store
        .user_rows
        .binary_search_by_key(&key, |row| row.key)
        .ok()
        .and_then(|index| store.user_rows.get(index));
    let by_key = merge_key(aliased, user_key, &store.user_buf, false);

    let user_ctx = ctx.exact_id().and_then(|cid| {
        store
            .user_ctx_rows
            .binary_search_by_key(&cid, |row| row.ctx_id)
            .ok()
            .and_then(|index| store.user_ctx_rows.get(index))
    });
    merge_ctx(by_key, user_ctx, &store.user_buf, false)
}

/// 内置表里第 `nth` 个带中文名的不同特色招式的 `key`(测试飘字与六连预览用, 自动吃用户自定义改名)。
pub fn sample_key(nth: usize) -> Option<u64> {
    let mut seen = 0usize;
    let mut first = None;
    let mut prev_zh = "";
    for entry in MOVES.iter() {
        if entry.plain || entry.zh.is_empty() {
            continue;
        }
        if first.is_none() {
            first = Some(entry.key);
        }
        if entry.zh == prev_zh {
            continue;
        }
        prev_zh = entry.zh;
        if seen == nth {
            return Some(entry.key);
        }
        seen += 1;
    }
    first
}

pub fn built_in_count() -> usize {
    MOVES.len()
}

pub fn status() -> Status {
    unsafe { (*STORE.get()).extra_status }
}

pub fn user_status() -> Status {
    unsafe { (*STORE.get()).user_status }
}

pub fn generation() -> u32 {
    unsafe { (*STORE.get()).generation }
}

/// 按 `source` 读取并记录名称表加载状态(第一帧或菜单切换/加载名称表时调用)。
pub fn load_and_log(source: Source) {
    let (move_status, user_status) = load(source);
    match move_status {
        Status::Loaded(rows) => info!("[dmgtext] move_names.tsv sets {} names", rows),
        Status::Rejected => warn!("[dmgtext] move_names.tsv ignored (too large, not UTF-8 or no valid row)"),
        _ => info!("[dmgtext] no move_names.tsv, using the built-in table"),
    }
    if source == Source::Default {
        info!("[dmgtext] using default move names only (user_names.tsv skipped)");
        return;
    }
    match user_status {
        Status::Loaded(rules) => info!("[dmgtext] user_names.tsv applies {} rules", rules),
        Status::Rejected => warn!("[dmgtext] user_names.tsv ignored (too large, not UTF-8 or no valid rule)"),
        _ => {}
    }
}

/// 读取名称表: `Source::Default` 仅加载默认表(`move_names.tsv`), `Source::Custom` 额外叠加 `user_names.tsv`。
pub fn load(source: Source) -> (Status, Status) {
    let (extra_buf, extra_rows, extra_status) = load_move_table();
    let (user_buf, user_rows, user_ctx_rows, user_aliases, user_status) = match source {
        Source::Default => (String::new(), Vec::new(), Vec::new(), Vec::new(), Status::BuiltIn),
        Source::Custom => load_user_table(),
    };
    let store = unsafe { &mut *STORE.get() };
    store.extra_buf = extra_buf;
    store.extra_rows = extra_rows;
    store.extra_status = extra_status;
    store.user_buf = user_buf;
    store.user_rows = user_rows;
    store.user_ctx_rows = user_ctx_rows;
    store.user_aliases = user_aliases;
    store.user_status = user_status;
    store.generation = store.generation.wrapping_add(1);
    (extra_status, user_status)
}

fn read_utf8_file(path: &CStr) -> Result<Option<String>, ()> {
    if !files::exists(path) {
        return Ok(None);
    }
    match files::read(path, TABLE_LIMIT) {
        files::Loaded::Missing => Ok(None),
        files::Loaded::TooLarge => Err(()),
        files::Loaded::Bytes(bytes) => {
            let trimmed = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes);
            match core::str::from_utf8(trimmed) {
                Ok(text) => Ok(Some(String::from(text))),
                Err(_) => Err(()),
            }
        }
    }
}

fn load_move_table() -> (String, Vec<KeyRow>, Status) {
    let text = match read_utf8_file(TABLE_PATH) {
        Ok(Some(text)) => text,
        Ok(None) => return (String::new(), Vec::new(), Status::BuiltIn),
        Err(()) => return (String::new(), Vec::new(), Status::Rejected),
    };
    let rows = parse_move_tsv(&text);
    if rows.is_empty() {
        (String::new(), Vec::new(), Status::Rejected)
    } else {
        let count = rows.len() as u32;
        (text, rows, Status::Loaded(count))
    }
}

fn load_user_table() -> (String, Vec<KeyRow>, Vec<CtxRow>, Vec<AliasRow>, Status) {
    let text = match read_utf8_file(USER_PATH) {
        Ok(Some(text)) => text,
        Ok(None) => return (String::new(), Vec::new(), Vec::new(), Vec::new(), Status::BuiltIn),
        Err(()) => return (String::new(), Vec::new(), Vec::new(), Vec::new(), Status::Rejected),
    };
    let (rows, ctx_rows, aliases, has_content) = parse_user_rules(&text);
    let total = rows.len().saturating_add(ctx_rows.len()).saturating_add(aliases.len());
    if total == 0 {
        if has_content {
            (String::new(), Vec::new(), Vec::new(), Vec::new(), Status::Rejected)
        } else {
            (String::new(), Vec::new(), Vec::new(), Vec::new(), Status::Loaded(0))
        }
    } else {
        (text, rows, ctx_rows, aliases, Status::Loaded(total as u32))
    }
}

/// 解析默认表 `key<TAB>source<TAB>en<TAB>zh`。表头、空行、`#` 注释、键不是十六进制的行都跳过;
/// 同一个键出现多次时后面的行生效。`source` 是 `signature` / `plain`, 写别的表示沿用内置值。
fn parse_move_tsv(text: &str) -> Vec<KeyRow> {
    let mut rows: Vec<KeyRow> = Vec::new();
    for line in text.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut fields = line.split('\t');
        let Some(key) = fields.next().and_then(|field| u64::from_str_radix(field.trim(), 16).ok()) else {
            continue;
        };
        let source = fields.next().unwrap_or("").trim();
        let en = fields.next().unwrap_or("").trim();
        let zh = fields.next().unwrap_or("").trim();
        let plain = match source {
            "signature" => Some(false),
            "plain" => Some(true),
            _ => None,
        };
        rows.push(KeyRow {
            key,
            en: Span::from_subslice(text, en),
            zh: Span::from_subslice(text, zh),
            plain,
        });
    }
    dedup_keys(rows)
}

/// 解析个人覆盖文件 `user_names.tsv`:
///
/// 1. `@原名 = 新名字` / `@原名 = 新英文 | 新中文` / `@原名<TAB>新英文<TAB>新中文` — 按原名批量替换全部关联招式;
/// 2. `16位key<TAB>source<TAB>en<TAB>zh` 或 `16位key = 新名字` / `16位key = 新英文 | 新中文` — 按 FNV key 覆写;
/// 3. `ctx:8位上下文ID = 新名字` / `ctx:8位上下文ID<TAB>source<TAB>en<TAB>zh` — 按精确上下文 ID 覆写单条判定。
fn parse_user_rules(text: &str) -> (Vec<KeyRow>, Vec<CtxRow>, Vec<AliasRow>, bool) {
    let mut rows: Vec<KeyRow> = Vec::new();
    let mut ctx_rows: Vec<CtxRow> = Vec::new();
    let mut aliases: Vec<AliasRow> = Vec::new();
    let mut has_content = false;

    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with(';') {
            continue;
        }
        if trimmed.starts_with("key\t") || trimmed.starts_with("ctx_id\t") {
            continue;
        }
        has_content = true;
        if let Some(rest) = trimmed.strip_prefix('@') {
            if let Some((target, en, zh)) = parse_alias_line(rest) {
                aliases.push(AliasRow {
                    target: Span::from_subslice(text, target),
                    en: Span::from_subslice(text, en),
                    zh: Span::from_subslice(text, zh),
                });
            }
            continue;
        }
        if line.contains('\t') {
            let mut fields = line.split('\t');
            let first = fields.next().unwrap_or("").trim();
            let source = fields.next().unwrap_or("").trim();
            let en = fields.next().unwrap_or("").trim();
            let zh = fields.next().unwrap_or("").trim();
            let plain = match source {
                "signature" => Some(false),
                "plain" => Some(true),
                _ => None,
            };
            if en.is_empty() && zh.is_empty() && plain.is_none() {
                continue;
            }
            if let Some(ctx_id) = parse_ctx_id(first) {
                ctx_rows.push(CtxRow {
                    ctx_id,
                    en: Span::from_subslice(text, en),
                    zh: Span::from_subslice(text, zh),
                    plain,
                });
            } else if let Some(key) = parse_hex_key(first) {
                rows.push(KeyRow {
                    key,
                    en: Span::from_subslice(text, en),
                    zh: Span::from_subslice(text, zh),
                    plain,
                });
            }
        } else if let Some((lhs, rhs)) = trimmed.split_once('=') {
            let lhs = lhs.trim();
            let (en, zh) = split_replacement(rhs.trim(), true);
            if en.is_empty() && zh.is_empty() {
                continue;
            }
            if let Some(ctx_id) = parse_ctx_id(lhs) {
                ctx_rows.push(CtxRow {
                    ctx_id,
                    en: Span::from_subslice(text, en),
                    zh: Span::from_subslice(text, zh),
                    plain: None,
                });
            } else if let Some(key) = parse_hex_key(lhs) {
                rows.push(KeyRow {
                    key,
                    en: Span::from_subslice(text, en),
                    zh: Span::from_subslice(text, zh),
                    plain: None,
                });
            }
        }
    }

    (dedup_keys(rows), dedup_ctxs(ctx_rows), aliases, has_content)
}

fn parse_hex_key(field: &str) -> Option<u64> {
    let hex = field.strip_prefix("0x").or_else(|| field.strip_prefix("0X")).unwrap_or(field);
    if hex.len() != 16 {
        return None;
    }
    u64::from_str_radix(hex, 16).ok()
}

fn parse_ctx_id(field: &str) -> Option<u32> {
    let rest = field.strip_prefix("ctx:").or_else(|| field.strip_prefix("CTX:"))?;
    let hex = rest.strip_prefix("0x").or_else(|| rest.strip_prefix("0X")).unwrap_or(rest);
    if hex.len() != 8 {
        return None;
    }
    u32::from_str_radix(hex, 16).ok()
}

fn parse_alias_line(rest: &str) -> Option<(&str, &str, &str)> {
    let (target, en, zh) = if rest.contains('\t') {
        let mut cols = rest.split('\t');
        let target = cols.next()?.trim();
        let c1 = cols.next()?.trim();
        if let Some(c2) = cols.next() {
            (target, c1, c2.trim())
        } else {
            let (en, zh) = split_replacement(c1, target.is_ascii());
            (target, en, zh)
        }
    } else if let Some((lhs, rhs)) = rest.split_once('=') {
        let target = lhs.trim();
        let (en, zh) = split_replacement(rhs.trim(), target.is_ascii());
        (target, en, zh)
    } else {
        return None;
    };
    if target.is_empty() || (en.is_empty() && zh.is_empty()) {
        return None;
    }
    Some((target, en, zh))
}

/// 解析右侧替换名: 含 `|` 时显式拆成 `(新英文, 新中文)`; 单值时按是否含非 ASCII 决定落进 `zh` 还是 `en`。
fn split_replacement(rhs: &str, target_is_ascii: bool) -> (&str, &str) {
    if let Some((left, right)) = rhs.split_once('|') {
        (left.trim(), right.trim())
    } else if rhs.is_empty() {
        ("", "")
    } else if !target_is_ascii || !rhs.is_ascii() {
        ("", rhs)
    } else {
        (rhs, "")
    }
}

/// 稳定排序, 并保留每个 `key` 最后出现的行。
fn dedup_keys(mut rows: Vec<KeyRow>) -> Vec<KeyRow> {
    rows.sort_by_key(|row| row.key);
    let mut unique: Vec<KeyRow> = Vec::with_capacity(rows.len());
    for row in rows {
        match unique.last_mut() {
            Some(last) if last.key == row.key => *last = row,
            _ => unique.push(row),
        }
    }
    unique
}

/// 稳定排序, 并保留每个 `ctx_id` 最后出现的行。
fn dedup_ctxs(mut rows: Vec<CtxRow>) -> Vec<CtxRow> {
    rows.sort_by_key(|row| row.ctx_id);
    let mut unique: Vec<CtxRow> = Vec::with_capacity(rows.len());
    for row in rows {
        match unique.last_mut() {
            Some(last) if last.ctx_id == row.ctx_id => *last = row,
            _ => unique.push(row),
        }
    }
    unique
}
