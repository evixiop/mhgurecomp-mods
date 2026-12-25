//! 扩展装备组合存储、配置持久化与无锁跨线程同步（`savedata:/equipment_sets_30_slot{0|1|2}.bin`）。
//!
//! 线程模型（零锁、零竞态、hook 内绝不做文件 I/O）：
//! * 游戏线程独占读写 `EXT_MYSETS`（200 条 × 136 B = 27,200 B）。
//! * 游戏读取存档槽 `S`（`0..=2`）时，hook 清空 `EXT_MYSETS`、递增 `LOAD_GEN` 并投递 `PENDING_LOAD_SLOT = S`。
//! * ImGui 每帧回调（`forge_onImGuiFreeRender`）在确认 `sSavedata` 完全空闲后，读取二进制文件并校验 CRC32，
//!   写入 `LOAD_STAGING_BUF` 后发布 `LOAD_STAGING_READY = true`。
//! * 下一次任意游戏线程 hook 进入时通过 `sync_pending_load()` 用纯整数拷贝将 `LOAD_STAGING_BUF` 同步进 `EXT_MYSETS`。
//! * 游戏保存存档槽 `S` 时，hook 先 `sync_pending_load()`，再用纯整数拷贝把 `EXT_MYSETS` 快照到 `SAVE_STAGING_BUF`，
//!   投递 `PENDING_SAVE_SLOT = S`；待游戏异步写盘完成且 `sSavedata` 归于空闲后，ImGui 回调挂载 `savedata:` 落盘并提交。

use alloc::ffi::CString;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use core::mem::MaybeUninit;
use core::ptr::{addr_of, addr_of_mut, read_volatile, write_volatile};
use core::sync::atomic::{
    AtomicBool, AtomicU8, AtomicU32,
    Ordering::{Acquire, Relaxed, Release},
};

use forge::fs::{self, savedata};
use forge::log::prelude::*;
use forge::mt::fs::{MtFile, OpenMode};
use forge::mt::object::Object;

use crate::autosave;
use crate::config as ini_config;
use crate::game::{
    self, EMPTY_MYSET, EXT_SETS, HunterMySetInfo, MAX_PAGES, MYSET_SIZE, SETS_PER_PAGE,
    VANILLA_PAGES, VANILLA_SETS,
};

// =========================================================================
// 常量与二进制文件格式
// =========================================================================

pub const CONFIG_FILE: &str = "equipment_sets_30.ini";
pub const BIN_MAGIC: [u8; 4] = *b"MHEQ";
pub const BIN_VERSION: u32 = 1;
pub const BIN_HEADER_SIZE: usize = 16;
pub const BIN_PAYLOAD_SIZE: usize = EXT_SETS * MYSET_SIZE; // 27,200 B
pub const BIN_FILE_SIZE: usize = BIN_HEADER_SIZE + BIN_PAYLOAD_SIZE; // 27,216 B

pub const SLOT_NONE: u8 = 0xFF;
pub const LANG_EN: u32 = 0;
pub const LANG_ZH: u32 = 1;

pub const IO_IDLE: u8 = 0;
pub const IO_LOADED: u8 = 1;
pub const IO_SAVED: u8 = 2;
pub const IO_SAVING: u8 = 3;
pub const IO_LOADING: u8 = 4;
pub const IO_FRESH: u8 = 5;
pub const IO_ERROR: u8 = 6;

// 游戏保存依次异步写 `system` 与 `system_backup`（中间间隔 1~2 帧）；等待连续 10 帧空闲（约 0.17s@60fps）
// 确保两份原版存档均已完成写盘与卸载，再写入本插件扩展槽文件。
const SAVE_QUIET_FRAMES: u8 = 10;

// =========================================================================
// 配置与运行状态原子量
// =========================================================================

pub static ENABLED: AtomicBool = AtomicBool::new(true);
pub static TARGET_PAGES: AtomicU32 = AtomicU32::new(MAX_PAGES as u32);
pub static LANGUAGE: AtomicU32 = AtomicU32::new(LANG_ZH);

pub static ACTIVE_SLOT: AtomicU8 = AtomicU8::new(SLOT_NONE);
pub static IO_STATUS: AtomicU8 = AtomicU8::new(IO_IDLE);
pub static DIRTY_UNSAVED: AtomicBool = AtomicBool::new(false);
pub static EXT_USED_COUNT: AtomicU32 = AtomicU32::new(0);

static LOAD_GEN: AtomicU32 = AtomicU32::new(1);
static PENDING_LOAD_SLOT: AtomicU8 = AtomicU8::new(SLOT_NONE);
static PENDING_LOAD_GEN: AtomicU32 = AtomicU32::new(0);
static LOAD_STAGING_READY: AtomicBool = AtomicBool::new(false);
static LOAD_STAGING_GEN: AtomicU32 = AtomicU32::new(0);

static PENDING_SAVE_SLOT: AtomicU8 = AtomicU8::new(SLOT_NONE);
static PENDING_SAVE_WAIT: AtomicU8 = AtomicU8::new(0);
static SAVE_WRITING: AtomicBool = AtomicBool::new(false);

// 仅游戏线程读写的实时扩展区（页 6~30，下标 40..239 -> 本地 0..199）；置于 .bss 减小 .nro 体积，
// 在 `forge_onInit` 调用 `init_storage()` 初始化为空条目。
static mut EXT_MYSETS: MaybeUninit<[HunterMySetInfo; EXT_SETS]> = MaybeUninit::zeroed();
// 跨线程单生产者单消费者暂存区（合计 54.4 KB，置于 .bss）。
static mut LOAD_STAGING_BUF: MaybeUninit<[HunterMySetInfo; EXT_SETS]> = MaybeUninit::zeroed();
static mut SAVE_STAGING_BUF: MaybeUninit<[HunterMySetInfo; EXT_SETS]> = MaybeUninit::zeroed();

/// 在 `forge_onInit` 调用：用空条目模板初始化 `.bss` 中的扩展组合区。
pub fn init_storage() {
    reset_all_ext_from(None, true);
}

// =========================================================================
// 配置读写（复用 common/forge/config.rs + autosave.rs）
// =========================================================================

pub fn load_config() {
    let entries = ini_config::load(
        CONFIG_FILE,
        [
            ("enabled", 1),
            ("pages", MAX_PAGES as i32),
            ("language", LANG_ZH as i32),
        ],
    );
    ENABLED.store(entries[0].1 != 0, Relaxed);
    let pages = entries[1].1.clamp(VANILLA_PAGES as i32, MAX_PAGES as i32) as u32;
    TARGET_PAGES.store(pages, Relaxed);
    LANGUAGE.store(if entries[2].1 == 0 { LANG_EN } else { LANG_ZH }, Relaxed);
}

pub fn save_config() -> bool {
    let entries = [
        ("enabled", i32::from(ENABLED.load(Relaxed))),
        ("pages", target_pages() as i32),
        ("language", LANGUAGE.load(Relaxed) as i32),
    ];
    ini_config::save(CONFIG_FILE, &entries)
}

pub fn config_fingerprint() -> u32 {
    autosave::fingerprint([
        i32::from(ENABLED.load(Relaxed)),
        target_pages() as i32,
        LANGUAGE.load(Relaxed) as i32,
    ])
}

#[inline]
pub fn target_pages() -> usize {
    (TARGET_PAGES.load(Relaxed) as usize).clamp(VANILLA_PAGES, MAX_PAGES)
}

/// 当前 UI 允许显示的总页数（关闭插件时回落为原版 5 页）。
#[inline]
pub fn visible_pages() -> usize {
    if ENABLED.load(Relaxed) {
        target_pages()
    } else {
        VANILLA_PAGES
    }
}

/// 当前 UI 可见范围内属于扩展区（页 6 起）的条目数。
#[inline]
pub fn visible_ext_sets() -> usize {
    visible_pages()
        .saturating_mul(SETS_PER_PAGE)
        .saturating_sub(VANILLA_SETS)
        .min(EXT_SETS)
}

// =========================================================================
// 游戏线程接口（纯整数、无锁、不碰 VFP/NEON）
// =========================================================================

#[inline]
pub fn ext_slot_ptr(ext_idx: usize) -> *mut HunterMySetInfo {
    debug_assert!(ext_idx < EXT_SETS);
    unsafe { addr_of_mut!(EXT_MYSETS).cast::<HunterMySetInfo>().add(ext_idx) }
}

/// 若 ImGui 线程已完成当前存档槽的磁盘读取，在游戏线程原子地拷入 `EXT_MYSETS`。
pub fn sync_pending_load() {
    if !LOAD_STAGING_READY.load(Acquire) {
        return;
    }
    if LOAD_STAGING_READY.swap(false, Acquire) {
        let staged_gen = LOAD_STAGING_GEN.load(Relaxed);
        let cur_gen = LOAD_GEN.load(Relaxed);
        if staged_gen == cur_gen {
            let mut i = 0usize;
            while i < EXT_SETS {
                unsafe {
                    let src = addr_of!(LOAD_STAGING_BUF)
                        .cast::<HunterMySetInfo>()
                        .add(i);
                    let dst = ext_slot_ptr(i);
                    game::copy_entry_integer(dst, src);
                }
                i += 1;
            }
            refresh_ext_used_count();
            DIRTY_UNSAVED.store(false, Relaxed);
        }
    }
}

/// 用纯整数初始化全部 200 条扩展组合为与原版完全一致的空条目（可选传入原版槽 0 模板）。
pub fn reset_all_ext_from(template: Option<*const HunterMySetInfo>, clear_slot: bool) {
    let src = template.unwrap_or(&EMPTY_MYSET as *const HunterMySetInfo);
    let mut i = 0usize;
    while i < EXT_SETS {
        unsafe { game::copy_entry_integer(ext_slot_ptr(i), src) };
        i += 1;
    }
    LOAD_GEN.fetch_add(1, Release);
    LOAD_STAGING_READY.store(false, Release);
    PENDING_LOAD_SLOT.store(SLOT_NONE, Release);
    EXT_USED_COUNT.store(0, Relaxed);
    DIRTY_UNSAVED.store(false, Relaxed);
    if clear_slot {
        ACTIVE_SLOT.store(SLOT_NONE, Relaxed);
        IO_STATUS.store(IO_IDLE, Relaxed);
    }
}

/// 游戏加载存档槽 `slot`（`0..=2`）后调用：立刻清零旧内存并排队异步读取对应 `.bin` 文件。
pub fn schedule_load_slot(slot: u8) {
    if slot >= 3 {
        return;
    }
    let mut i = 0usize;
    while i < EXT_SETS {
        unsafe { game::copy_entry_integer(ext_slot_ptr(i), &EMPTY_MYSET) };
        i += 1;
    }
    let generation = LOAD_GEN.fetch_add(1, Release).wrapping_add(1);
    LOAD_STAGING_READY.store(false, Release);
    ACTIVE_SLOT.store(slot, Relaxed);
    EXT_USED_COUNT.store(0, Relaxed);
    DIRTY_UNSAVED.store(false, Relaxed);
    PENDING_LOAD_GEN.store(generation, Release);
    PENDING_LOAD_SLOT.store(slot, Release);
    IO_STATUS.store(IO_LOADING, Relaxed);
}

/// 游戏保存存档槽 `slot`（`0..=2`）后调用：立刻快照当前 `EXT_MYSETS` 并排队落盘。
pub fn schedule_save_slot(slot: u8) {
    if slot >= 3 {
        return;
    }
    sync_pending_load();
    ACTIVE_SLOT.store(slot, Relaxed);
    if PENDING_LOAD_SLOT.load(Acquire) < 3 {
        // 对应槽位尚未完成首次读盘，绝不用空白内存覆盖磁盘已有扩展文件。
        return;
    }
    if IO_STATUS.load(Relaxed) == IO_ERROR && !DIRTY_UNSAVED.load(Relaxed) {
        // 先前读盘失败且玩家未修改任何扩展组合，保留磁盘原文件不覆盖。
        return;
    }
    if SAVE_WRITING.load(Acquire) {
        // 极罕见：ImGui 线程正在写上一次文件，跳过快照覆盖，留待本次写完后保持状态。
        return;
    }
    let mut i = 0usize;
    while i < EXT_SETS {
        unsafe {
            let src = ext_slot_ptr(i);
            let dst = addr_of_mut!(SAVE_STAGING_BUF)
                .cast::<HunterMySetInfo>()
                .add(i);
            game::copy_entry_integer(dst, src);
        }
        i += 1;
    }
    PENDING_SAVE_WAIT.store(SAVE_QUIET_FRAMES, Relaxed);
    PENDING_SAVE_SLOT.store(slot, Release);
    IO_STATUS.store(IO_SAVING, Relaxed);
}

/// 重新统计 `EXT_MYSETS` 中已使用的扩展组合数（供 ImGui 状态栏显示）。
pub fn refresh_ext_used_count() {
    let mut count = 0u32;
    let mut i = 0usize;
    while i < EXT_SETS {
        let entry = unsafe { &*ext_slot_ptr(i) };
        if entry.has_any_equip() || !entry.is_default_empty_name_bytes(b"---") {
            count += 1;
        }
        i += 1;
    }
    EXT_USED_COUNT.store(count, Relaxed);
}

pub fn mark_ext_modified() {
    DIRTY_UNSAVED.store(true, Relaxed);
    refresh_ext_used_count();
}

// =========================================================================
// ImGui 线程 I/O 调度（在 `forge_onImGuiFreeRender` 调用）
// =========================================================================

pub fn tick_io() {
    // 1. 优先处理待读取存档槽（进入村庄加载黑屏阶段即完成，远早于打开装备箱）
    let load_slot = PENDING_LOAD_SLOT.load(Acquire);
    if load_slot < 3 {
        if !game::savedata_service_idle() {
            return;
        }
        let generation = PENDING_LOAD_GEN.load(Acquire);
        if PENDING_LOAD_SLOT
            .compare_exchange(load_slot, SLOT_NONE, Acquire, Relaxed)
            .is_ok()
        {
            perform_load_from_disk(load_slot, generation);
        }
        return;
    }

    // 2. 处理游戏保存后的扩展组合落盘（等游戏 `sSavedata` 完全空闲再静默 2 帧）
    let save_slot = PENDING_SAVE_SLOT.load(Acquire);
    if save_slot < 3 {
        if !game::savedata_service_idle() {
            PENDING_SAVE_WAIT.store(SAVE_QUIET_FRAMES, Relaxed);
            return;
        }
        let wait = PENDING_SAVE_WAIT.load(Relaxed);
        if wait > 0 {
            PENDING_SAVE_WAIT.store(wait - 1, Relaxed);
            return;
        }
        if PENDING_SAVE_SLOT
            .compare_exchange(save_slot, SLOT_NONE, Acquire, Relaxed)
            .is_ok()
        {
            perform_save_to_disk(save_slot);
        }
    }
}

struct SaveMount(());

impl SaveMount {
    fn new() -> Option<Self> {
        savedata::mount().then(|| Self(()))
    }

    fn slot_path(&self, slot: u8) -> String {
        format!(
            "{}:/equipment_sets_30_slot{}.bin",
            savedata::mount_point(),
            slot
        )
    }
}

impl Drop for SaveMount {
    fn drop(&mut self) {
        savedata::unmount();
    }
}

fn perform_load_from_disk(slot: u8, generation: u32) {
    let Some(mount) = SaveMount::new() else {
        warn!("[equipment_sets_30] load slot {}: savedata unavailable", slot);
        IO_STATUS.store(IO_ERROR, Relaxed);
        return;
    };
    let path = mount.slot_path(slot);
    if !fs::file_exists(&path) {
        info!(
            "[equipment_sets_30] slot {} has no extended file yet ({}), starting empty",
            slot, path
        );
        IO_STATUS.store(IO_FRESH, Relaxed);
        return;
    }
    let Ok(cpath) = CString::new(path.as_str()) else {
        IO_STATUS.store(IO_ERROR, Relaxed);
        return;
    };
    let Ok(file) = MtFile::open(&cpath, OpenMode::Read) else {
        warn!(
            "[equipment_sets_30] slot {} failed to open existing file {}",
            slot, path
        );
        IO_STATUS.store(IO_ERROR, Relaxed);
        return;
    };
    let size = file.size();
    if size != BIN_FILE_SIZE {
        file.close();
        file.destroy();
        warn!(
            "[equipment_sets_30] slot {} file {} size {} != {}, ignored (left untouched)",
            slot, path, size, BIN_FILE_SIZE
        );
        IO_STATUS.store(IO_ERROR, Relaxed);
        return;
    }
    let mut raw = vec![0u8; BIN_FILE_SIZE];
    let n = file.read(&mut raw);
    file.close();
    file.destroy();
    drop(mount);

    if n != BIN_FILE_SIZE {
        warn!(
            "[equipment_sets_30] slot {} short read {}/{}",
            slot, n, BIN_FILE_SIZE
        );
        IO_STATUS.store(IO_ERROR, Relaxed);
        return;
    }
    if !validate_binary_blob(&raw) {
        warn!(
            "[equipment_sets_30] slot {} checksum/header invalid, ignored (file left untouched)",
            slot
        );
        IO_STATUS.store(IO_ERROR, Relaxed);
        return;
    }

    let payload = &raw[BIN_HEADER_SIZE..];
    let mut used = 0u32;
    let mut i = 0usize;
    while i < EXT_SETS {
        let mut entry = HunterMySetInfo::empty();
        let off = i * MYSET_SIZE;
        unsafe {
            let dst = (&mut entry as *mut HunterMySetInfo).cast::<u8>();
            let mut b = 0usize;
            while b < MYSET_SIZE {
                write_volatile(dst.add(b), payload[off + b]);
                b += 1;
            }
        }
        entry.sanitize();
        if entry.has_any_equip() || !entry.is_default_empty_name_bytes(b"---") {
            used += 1;
        }
        unsafe {
            let dst = addr_of_mut!(LOAD_STAGING_BUF)
                .cast::<HunterMySetInfo>()
                .add(i);
            game::copy_entry_integer(dst, &entry);
        }
        i += 1;
    }

    LOAD_STAGING_GEN.store(generation, Release);
    LOAD_STAGING_READY.store(true, Release);
    EXT_USED_COUNT.store(used, Relaxed);
    DIRTY_UNSAVED.store(false, Relaxed);
    IO_STATUS.store(IO_LOADED, Relaxed);
    info!(
        "[equipment_sets_30] loaded slot {} ({}/{} extended sets used)",
        slot, used, EXT_SETS
    );
}

fn perform_save_to_disk(slot: u8) {
    SAVE_WRITING.store(true, Release);
    let mut raw = vec![0u8; BIN_FILE_SIZE];
    let mut used = 0u32;
    let mut i = 0usize;
    while i < EXT_SETS {
        let entry = unsafe {
            let p = addr_of!(SAVE_STAGING_BUF).cast::<HunterMySetInfo>().add(i);
            let mut tmp = HunterMySetInfo::empty();
            game::copy_entry_integer(&mut tmp, p);
            tmp
        };
        if entry.has_any_equip() || !entry.is_default_empty_name_bytes(b"---") {
            used += 1;
        }
        let off = BIN_HEADER_SIZE + i * MYSET_SIZE;
        unsafe {
            let src = (&entry as *const HunterMySetInfo).cast::<u8>();
            let mut b = 0usize;
            while b < MYSET_SIZE {
                raw[off + b] = read_volatile(src.add(b));
                b += 1;
            }
        }
        i += 1;
    }
    SAVE_WRITING.store(false, Release);

    write_binary_header(&mut raw);

    let Some(mount) = SaveMount::new() else {
        warn!("[equipment_sets_30] save slot {}: savedata unavailable", slot);
        IO_STATUS.store(IO_ERROR, Relaxed);
        return;
    };
    let path = mount.slot_path(slot);
    let Ok(cpath) = CString::new(path.as_str()) else {
        IO_STATUS.store(IO_ERROR, Relaxed);
        return;
    };
    let Ok(file) = MtFile::open(&cpath, OpenMode::Write) else {
        warn!("[equipment_sets_30] failed to open {} for write", path);
        IO_STATUS.store(IO_ERROR, Relaxed);
        return;
    };
    let written = file.write(&raw);
    file.close();
    file.destroy();
    drop(mount);

    if written != BIN_FILE_SIZE {
        warn!(
            "[equipment_sets_30] short write {} ({}/{})",
            path, written, BIN_FILE_SIZE
        );
        IO_STATUS.store(IO_ERROR, Relaxed);
        return;
    }
    DIRTY_UNSAVED.store(false, Relaxed);
    IO_STATUS.store(IO_SAVED, Relaxed);
    info!(
        "[equipment_sets_30] saved slot {} -> {} ({}/{} extended sets used)",
        slot, path, used, EXT_SETS
    );
}

// =========================================================================
// 二进制头与 IEEE CRC32（0xEDB88320）
// =========================================================================

pub fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    let mut i = 0usize;
    while i < data.len() {
        crc ^= data[i] as u32;
        let mut bit = 0;
        while bit < 8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
            bit += 1;
        }
        i += 1;
    }
    !crc
}

pub fn write_binary_header(buf: &mut [u8]) {
    if buf.len() < BIN_HEADER_SIZE {
        return;
    }
    let checksum = crc32(&buf[BIN_HEADER_SIZE..]);
    buf[0..4].copy_from_slice(&BIN_MAGIC);
    buf[4..8].copy_from_slice(&BIN_VERSION.to_le_bytes());
    buf[8..12].copy_from_slice(&(EXT_SETS as u32).to_le_bytes());
    buf[12..16].copy_from_slice(&checksum.to_le_bytes());
}

pub fn validate_binary_blob(buf: &[u8]) -> bool {
    if buf.len() != BIN_FILE_SIZE {
        return false;
    }
    if buf[0..4] != BIN_MAGIC {
        return false;
    }
    let ver = u32::from_le_bytes([buf[4], buf[5], buf[6], buf[7]]);
    let cnt = u32::from_le_bytes([buf[8], buf[9], buf[10], buf[11]]);
    let stored_crc = u32::from_le_bytes([buf[12], buf[13], buf[14], buf[15]]);
    ver == BIN_VERSION && cnt == EXT_SETS as u32 && stored_crc == crc32(&buf[BIN_HEADER_SIZE..])
}
