//! 常接任务列表、接取频次统计与设置状态（无锁、无 panic）。
//!
//! 线程模型：
//! - 标量设置（开关/默认页/排序模式/语言等）使用原子量；
//! - 列表与频次表（`STORE`）仅在游戏线程修改（`forge_onInit`、柜台 hook、`forge_onImGuiFreeRender`）；
//! - ImGui 菜单（`forge_onImGuiRender`）通过无锁命令槽（`MenuCmd`）提交增删/排序请求，由下一帧
//!   `forge_onImGuiFreeRender` 执行，并读取当前只读视图，完全不引入互斥锁。
#![allow(dead_code)]

use core::ptr::addr_of_mut;
use core::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering::Relaxed};

use crate::game::{self, QuestKind};

pub const MAX_FAVORITES: usize = 64;
pub const MAX_HISTORY: usize = 128;
pub const TITLE_CAP: usize = 64;

pub const SORT_MANUAL: u8 = 0;
pub const SORT_BY_COUNT: u8 = 1;

pub const LANG_EN: u8 = 0;
pub const LANG_ZH: u8 = 1;

// =========================================================================
// 原子设置（ImGui 菜单与游戏 hook 共享）
// =========================================================================

pub static ENABLED: AtomicBool = AtomicBool::new(true);
/// 默认 false：按用户偏好默认打开集会所，按 L 进入前一页「常接任务」；
/// 菜单开启后，打开柜台（且列表非空）直接落到常接任务页。
pub static DEFAULT_OPEN_FAV: AtomicBool = AtomicBool::new(false);
/// `SORT_MANUAL` (0) = 手动登记顺序，`SORT_BY_COUNT` (1) = 按接取次数降序。
pub static SORT_MODE: AtomicU8 = AtomicU8::new(SORT_MANUAL);
/// 是否允许在常接页显示/登记村任务（默认 true，支持全范围任务）。
pub static ALLOW_VILLAGE: AtomicBool = AtomicBool::new(true);
/// 是否在常接页自动隐藏当前存档尚未解锁的任务（默认 true）。
pub static HIDE_LOCKED: AtomicBool = AtomicBool::new(true);
/// ImGui 菜单语言（默认中文，缺少字体时自动回退英文）。
pub static LANGUAGE: AtomicU8 = AtomicU8::new(LANG_ZH);

// =========================================================================
// 菜单 -> 游戏线程 无锁命令槽
// =========================================================================

pub const CMD_NONE: u8 = 0;
pub const CMD_ADD_QUEST: u8 = 1;
pub const CMD_REMOVE_QUEST: u8 = 2;
pub const CMD_MOVE_UP: u8 = 3;
pub const CMD_MOVE_DOWN: u8 = 4;
pub const CMD_MOVE_TOP: u8 = 5;
pub const CMD_CLEAR_FAVS: u8 = 6;
pub const CMD_CLEAR_HISTORY: u8 = 7;

static PENDING_CMD: AtomicU8 = AtomicU8::new(CMD_NONE);
static PENDING_ARG: AtomicU32 = AtomicU32::new(0);

pub fn post_cmd(op: u8, arg: u32) {
    PENDING_ARG.store(arg, Relaxed);
    PENDING_CMD.store(op, Relaxed);
}

pub fn take_cmd() -> Option<(u8, u32)> {
    let op = PENDING_CMD.swap(CMD_NONE, Relaxed);
    if op == CMD_NONE {
        None
    } else {
        Some((op, PENDING_ARG.load(Relaxed)))
    }
}

// =========================================================================
// 核心数据结构
// =========================================================================

#[derive(Clone, Copy)]
pub struct TitleBuf {
    bytes: [u8; TITLE_CAP],
    len: u8,
}

impl TitleBuf {
    pub const EMPTY: Self = Self { bytes: [0; TITLE_CAP], len: 0 };

    pub fn as_str(&self) -> &str {
        let len = (self.len as usize).min(TITLE_CAP);
        core::str::from_utf8(&self.bytes[..len]).unwrap_or("")
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn set_bytes(&mut self, src: &[u8]) {
        if src.is_empty() {
            return;
        }
        let mut len = src.len().min(TITLE_CAP);
        // 逐字节复制避免 LLVM 自动生成 NEON 指令。
        let mut i = 0;
        while i < len {
            self.bytes[i] = src[i];
            i += 1;
        }
        while len > 0 && core::str::from_utf8(&self.bytes[..len]).is_err() {
            len -= 1;
        }
        self.len = len as u8;
    }
}

#[derive(Clone, Copy)]
pub struct FavEntry {
    pub quest_id: u32,
    pub title: TitleBuf,
}

impl FavEntry {
    pub const EMPTY: Self = Self { quest_id: 0, title: TitleBuf::EMPTY };
}

#[derive(Clone, Copy)]
pub struct HistEntry {
    pub quest_id: u32,
    pub count: u32,
    pub title: TitleBuf,
}

impl HistEntry {
    pub const EMPTY: Self = Self { quest_id: 0, count: 0, title: TitleBuf::EMPTY };
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ToggleResult {
    Added,
    Removed,
    Full,
    Invalid,
}

pub struct QuestStore {
    pub favs: [FavEntry; MAX_FAVORITES],
    pub fav_len: usize,
    pub hist: [HistEntry; MAX_HISTORY],
    pub hist_len: usize,
}

impl QuestStore {
    pub const fn new() -> Self {
        Self {
            favs: [FavEntry::EMPTY; MAX_FAVORITES],
            fav_len: 0,
            hist: [HistEntry::EMPTY; MAX_HISTORY],
            hist_len: 0,
        }
    }

    pub fn find_fav(&self, quest_id: u32) -> Option<usize> {
        let mut i = 0;
        while i < self.fav_len {
            if self.favs[i].quest_id == quest_id {
                return Some(i);
            }
            i += 1;
        }
        None
    }

    pub fn is_favorite(&self, quest_id: u32) -> bool {
        self.find_fav(quest_id).is_some()
    }

    pub fn has_dlc_favorites(&self) -> bool {
        let mut i = 0;
        while i < self.fav_len {
            if game::classify_quest(self.favs[i].quest_id) == QuestKind::DlcEvent {
                return true;
            }
            i += 1;
        }
        false
    }

    pub fn find_hist(&self, quest_id: u32) -> Option<usize> {
        let mut i = 0;
        while i < self.hist_len {
            if self.hist[i].quest_id == quest_id {
                return Some(i);
            }
            i += 1;
        }
        None
    }

    pub fn accept_count(&self, quest_id: u32) -> u32 {
        self.find_hist(quest_id).map(|i| self.hist[i].count).unwrap_or(0)
    }

    pub fn cached_title(&self, quest_id: u32) -> &str {
        if let Some(i) = self.find_fav(quest_id) {
            let s = self.favs[i].title.as_str();
            if !s.is_empty() {
                return s;
            }
        }
        if let Some(i) = self.find_hist(quest_id) {
            return self.hist[i].title.as_str();
        }
        ""
    }

    pub fn update_title(&mut self, quest_id: u32, title: &[u8]) {
        if quest_id == 0 || title.is_empty() {
            return;
        }
        if let Some(i) = self.find_fav(quest_id) {
            self.favs[i].title.set_bytes(title);
        }
        if let Some(i) = self.find_hist(quest_id) {
            self.hist[i].title.set_bytes(title);
        }
    }

    pub fn add_favorite(&mut self, quest_id: u32, title: &[u8]) -> ToggleResult {
        if !game::is_registrable(quest_id) {
            return ToggleResult::Invalid;
        }
        if let Some(i) = self.find_fav(quest_id) {
            if !title.is_empty() {
                self.favs[i].title.set_bytes(title);
            }
            return ToggleResult::Added;
        }
        if self.fav_len >= MAX_FAVORITES {
            return ToggleResult::Full;
        }
        let mut entry = FavEntry { quest_id, title: TitleBuf::EMPTY };
        if !title.is_empty() {
            entry.title.set_bytes(title);
        } else if let Some(hi) = self.find_hist(quest_id) {
            entry.title = self.hist[hi].title;
        }
        self.favs[self.fav_len] = entry;
        self.fav_len += 1;
        ToggleResult::Added
    }

    pub fn remove_favorite(&mut self, quest_id: u32) -> bool {
        let Some(idx) = self.find_fav(quest_id) else {
            return false;
        };
        let mut i = idx;
        while i + 1 < self.fav_len {
            self.favs[i] = self.favs[i + 1];
            i += 1;
        }
        self.fav_len -= 1;
        self.favs[self.fav_len] = FavEntry::EMPTY;
        true
    }

    pub fn toggle_favorite(&mut self, quest_id: u32, title: &[u8]) -> ToggleResult {
        if !game::is_registrable(quest_id) {
            return ToggleResult::Invalid;
        }
        if self.remove_favorite(quest_id) {
            ToggleResult::Removed
        } else {
            self.add_favorite(quest_id, title)
        }
    }

    pub fn swap_favorites(&mut self, q_a: u32, q_b: u32) -> bool {
        if q_a == 0 || q_b == 0 || q_a == q_b {
            return false;
        }
        let (Some(ia), Some(ib)) = (self.find_fav(q_a), self.find_fav(q_b)) else {
            return false;
        };
        self.favs.swap(ia, ib);
        true
    }

    pub fn move_up(&mut self, quest_id: u32) -> bool {
        let Some(idx) = self.find_fav(quest_id) else { return false };
        if idx == 0 {
            return false;
        }
        self.favs.swap(idx - 1, idx);
        true
    }

    pub fn move_down(&mut self, quest_id: u32) -> bool {
        let Some(idx) = self.find_fav(quest_id) else { return false };
        if idx + 1 >= self.fav_len {
            return false;
        }
        self.favs.swap(idx, idx + 1);
        true
    }

    pub fn move_top(&mut self, quest_id: u32) -> bool {
        let Some(idx) = self.find_fav(quest_id) else { return false };
        if idx == 0 {
            return false;
        }
        let item = self.favs[idx];
        let mut i = idx;
        while i > 0 {
            self.favs[i] = self.favs[i - 1];
            i -= 1;
        }
        self.favs[0] = item;
        true
    }

    pub fn clear_favorites(&mut self) {
        let mut i = 0;
        while i < MAX_FAVORITES {
            self.favs[i] = FavEntry::EMPTY;
            i += 1;
        }
        self.fav_len = 0;
    }

    pub fn clear_history(&mut self) {
        let mut i = 0;
        while i < MAX_HISTORY {
            self.hist[i] = HistEntry::EMPTY;
            i += 1;
        }
        self.hist_len = 0;
    }

    pub fn set_count(&mut self, quest_id: u32, count: u32, title: &[u8]) {
        if !game::is_registrable(quest_id) || count == 0 {
            return;
        }
        if let Some(i) = self.find_hist(quest_id) {
            self.hist[i].count = count;
            if !title.is_empty() {
                self.hist[i].title.set_bytes(title);
            }
            return;
        }
        let slot = if self.hist_len < MAX_HISTORY {
            let s = self.hist_len;
            self.hist_len += 1;
            s
        } else {
            // 已满：淘汰接取次数最低的非收藏项（若全在收藏里则淘汰最低次数项）。
            let mut victim = 0usize;
            let mut victim_fav = self.is_favorite(self.hist[0].quest_id);
            let mut victim_cnt = self.hist[0].count;
            let mut i = 1;
            while i < MAX_HISTORY {
                let fav = self.is_favorite(self.hist[i].quest_id);
                let cnt = self.hist[i].count;
                let better = (victim_fav && !fav) || (victim_fav == fav && cnt < victim_cnt);
                if better {
                    victim = i;
                    victim_fav = fav;
                    victim_cnt = cnt;
                }
                i += 1;
            }
            if count < victim_cnt && !(victim_fav && !self.is_favorite(quest_id)) {
                return;
            }
            victim
        };
        let mut entry = HistEntry { quest_id, count, title: TitleBuf::EMPTY };
        if !title.is_empty() {
            entry.title.set_bytes(title);
        } else if let Some(fi) = self.find_fav(quest_id) {
            entry.title = self.favs[fi].title;
        }
        self.hist[slot] = entry;
    }

    pub fn record_accept(&mut self, quest_id: u32, title: &[u8]) {
        if !game::is_registrable(quest_id) {
            return;
        }
        let next = self.accept_count(quest_id).saturating_add(1);
        self.set_count(quest_id, next, title);
        if !title.is_empty() {
            self.update_title(quest_id, title);
        }
    }

    /// 收集当前可在「常接任务」页展示的任务号列表（按过滤条件与排序模式）。
    pub fn collect_visible<F: FnMut(u32) -> bool>(
        &self,
        sort_mode: u8,
        allow_village: bool,
        hide_locked: bool,
        mut is_unlocked: F,
    ) -> ([u32; MAX_FAVORITES], usize) {
        let mut out = [0u32; MAX_FAVORITES];
        let mut n = 0usize;
        let mut i = 0;
        while i < self.fav_len {
            let q = self.favs[i].quest_id;
            let kind = game::classify_quest(q);
            let keep = match kind {
                QuestKind::Unsupported => false,
                QuestKind::Village => allow_village,
                QuestKind::Hub | QuestKind::Deviant | QuestKind::DlcEvent => true,
            };
            if keep && (!hide_locked || is_unlocked(q)) {
                out[n] = q;
                n += 1;
            }
            i += 1;
        }
        if sort_mode == SORT_BY_COUNT && n > 1 {
            // 稳定插入排序：按接取次数降序，次数相同时保持手动登记顺序。
            let mut a = 1;
            while a < n {
                let key_q = out[a];
                let key_c = self.accept_count(key_q);
                let mut b = a;
                while b > 0 && self.accept_count(out[b - 1]) < key_c {
                    out[b] = out[b - 1];
                    b -= 1;
                }
                out[b] = key_q;
                a += 1;
            }
        }
        (out, n)
    }

    /// 收集高频接取榜（按次数降序，供 ImGui 菜单一键加入）。
    pub fn collect_top_history(&self) -> ([HistEntry; MAX_HISTORY], usize) {
        let mut out = [HistEntry::EMPTY; MAX_HISTORY];
        let n = self.hist_len;
        let mut i = 0;
        while i < n {
            out[i] = self.hist[i];
            i += 1;
        }
        let mut a = 1;
        while a < n {
            let key = out[a];
            let mut b = a;
            while b > 0
                && (out[b - 1].count < key.count
                    || (out[b - 1].count == key.count && out[b - 1].quest_id > key.quest_id))
            {
                out[b] = out[b - 1];
                b -= 1;
            }
            out[b] = key;
            a += 1;
        }
        (out, n)
    }

    /// 配置文件指纹（覆盖全部设置、收藏列表顺序与接取次数，供 Autosave 节流判定）。
    pub fn fingerprint(&self) -> u32 {
        let mut hash = 0x811C_9DC5u32;
        let mix = |h: &mut u32, v: u32| {
            for b in v.to_le_bytes() {
                *h = (*h ^ b as u32).wrapping_mul(0x0100_0193);
            }
        };
        mix(&mut hash, ENABLED.load(Relaxed) as u32);
        mix(&mut hash, DEFAULT_OPEN_FAV.load(Relaxed) as u32);
        mix(&mut hash, SORT_MODE.load(Relaxed) as u32);
        mix(&mut hash, ALLOW_VILLAGE.load(Relaxed) as u32);
        mix(&mut hash, HIDE_LOCKED.load(Relaxed) as u32);
        mix(&mut hash, LANGUAGE.load(Relaxed) as u32);
        mix(&mut hash, self.fav_len as u32);
        let mut i = 0;
        while i < self.fav_len {
            mix(&mut hash, self.favs[i].quest_id);
            i += 1;
        }
        mix(&mut hash, self.hist_len as u32);
        let mut j = 0;
        while j < self.hist_len {
            mix(&mut hash, self.hist[j].quest_id);
            mix(&mut hash, self.hist[j].count);
            j += 1;
        }
        hash
    }
}

static mut STORE: QuestStore = QuestStore::new();

/// 访问全局 `QuestStore`（仅在游戏线程调用，或在同线程 ImGui 回调只读访问）。
pub fn with_store<R>(f: impl FnOnce(&QuestStore) -> R) -> R {
    let ptr = addr_of_mut!(STORE) as *const QuestStore;
    f(unsafe { &*ptr })
}

/// 修改全局 `QuestStore`（仅在游戏线程调用）。
pub fn with_store_mut<R>(f: impl FnOnce(&mut QuestStore) -> R) -> R {
    let ptr = addr_of_mut!(STORE);
    f(unsafe { &mut *ptr })
}

/// 执行菜单提交的无锁命令（在 `forge_onImGuiFreeRender` 游戏线程里调用）。
pub fn process_pending_cmd() -> bool {
    let Some((op, arg)) = take_cmd() else {
        return false;
    };
    with_store_mut(|s| match op {
        CMD_ADD_QUEST => matches!(s.add_favorite(arg, &[]), ToggleResult::Added),
        CMD_REMOVE_QUEST => s.remove_favorite(arg),
        CMD_MOVE_UP => s.move_up(arg),
        CMD_MOVE_DOWN => s.move_down(arg),
        CMD_MOVE_TOP => s.move_top(arg),
        CMD_CLEAR_FAVS => {
            s.clear_favorites();
            true
        }
        CMD_CLEAR_HISTORY => {
            s.clear_history();
            true
        }
        _ => false,
    })
}
