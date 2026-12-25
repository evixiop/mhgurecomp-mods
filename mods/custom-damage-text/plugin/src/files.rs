//! 文件读写。全部经过游戏的 `MtFile`(Forge 插件没有别的文件接口), 任何失败都变成返回值。
//!
//! - `app:`(romfs)只读: 字体、招式名表;
//! - `savedata:` 可写: 配置。挂载和卸载成对出现, 卸载时存档分区会被提交, 调用者要自己节流。
//!
//! 不用 forge 的 `MtFile::open`: 它打开失败时不销毁刚创建的对象。这里通过同一张虚表自己调用。

use alloc::vec;
use alloc::vec::Vec;
use core::ffi::{c_void, CStr};
use core::mem::transmute;

use forge::mt::dti::MtDti;
use forge::sys::fs::{forge_fs_fileExists, forge_fs_getSaveDataMountPoint, forge_fs_mountSaveData, forge_fs_unmountSaveData};

// MtFile 的虚表槽位(与 mhgu-forge 1.4.1 `mt/fs.rs` 一致)。
const VT_DESTROY: usize = 1;
const VT_OPEN: usize = 6;
const VT_CLOSE: usize = 7;
const VT_READ: usize = 8;
const VT_WRITE: usize = 12;
const VT_SIZE: usize = 15;
// MtFile 的打开方式。
const MODE_READ: i32 = 0x11;
const MODE_WRITE: i32 = 0x13;

/// 一个打开的 `MtFile`; 离开作用域时关闭并销毁。
struct File(*mut c_void);

impl File {
    fn open(path: &CStr, mode: i32) -> Option<Self> {
        let object = MtDti::find("MtFile")?.new::<forge::mt::fs::MtFile>()? as *mut _ as *mut c_void;
        let open: unsafe extern "C" fn(*mut c_void, *const u8, i32, bool) -> bool = unsafe { transmute(method(object, VT_OPEN)) };
        if unsafe { open(object, path.as_ptr().cast(), mode, false) } {
            Some(Self(object))
        } else {
            destroy(object);
            None
        }
    }

    fn size(&self) -> usize {
        let size: unsafe extern "C" fn(*mut c_void) -> usize = unsafe { transmute(method(self.0, VT_SIZE)) };
        unsafe { size(self.0) }
    }

    fn read(&self, buffer: &mut [u8]) -> usize {
        let read: unsafe extern "C" fn(*mut c_void, *mut u8, usize) -> usize = unsafe { transmute(method(self.0, VT_READ)) };
        unsafe { read(self.0, buffer.as_mut_ptr(), buffer.len()) }
    }

    fn write(&self, bytes: &[u8]) -> usize {
        let write: unsafe extern "C" fn(*mut c_void, *const u8, usize) -> usize = unsafe { transmute(method(self.0, VT_WRITE)) };
        unsafe { write(self.0, bytes.as_ptr(), bytes.len()) }
    }
}

impl Drop for File {
    fn drop(&mut self) {
        let close: unsafe extern "C" fn(*mut c_void) = unsafe { transmute(method(self.0, VT_CLOSE)) };
        unsafe { close(self.0) };
        destroy(self.0);
    }
}

/// 虚表第 `index` 项。`object` 是游戏刚构造出来的 MtFile。
fn method(object: *mut c_void, index: usize) -> *const c_void {
    unsafe { *(*(object as *const *const *const c_void)).add(index) }
}

fn destroy(object: *mut c_void) {
    let destroy: unsafe extern "C" fn(*mut c_void) = unsafe { transmute(method(object, VT_DESTROY)) };
    unsafe { destroy(object) };
}

pub enum Loaded {
    Bytes(Vec<u8>),
    /// 文件不存在、打不开或者是空的。
    Missing,
    /// 超过调用者给的上限, 没有读。
    TooLarge,
}

pub fn exists(path: &CStr) -> bool {
    unsafe { forge_fs_fileExists(path.as_ptr()) }
}

/// 读整个文件, 最多 `limit` 字节。
pub fn read(path: &CStr, limit: usize) -> Loaded {
    let Some(file) = File::open(path, MODE_READ) else { return Loaded::Missing };
    let size = file.size();
    if size > limit {
        return Loaded::TooLarge;
    }
    if size == 0 {
        return Loaded::Missing;
    }
    let mut bytes = vec![0u8; size];
    let got = file.read(&mut bytes);
    bytes.truncate(got.min(size));
    if bytes.is_empty() { Loaded::Missing } else { Loaded::Bytes(bytes) }
}

/// 覆盖写整个文件; 返回是否全部写入。
pub fn write(path: &CStr, bytes: &[u8]) -> bool {
    let Some(file) = File::open(path, MODE_WRITE) else { return false };
    file.write(bytes) == bytes.len()
}

/// 存档分区的一次挂载; 离开作用域时卸载(= 提交)。
pub struct SaveData(());

impl SaveData {
    pub fn mount() -> Option<Self> {
        if unsafe { forge_fs_mountSaveData() } { Some(Self(())) } else { None }
    }

    /// `<挂载点>:/<name>`, 带结尾的 NUL。挂载点通常是 `savedata`。
    pub fn path(&self, name: &str) -> Option<Vec<u8>> {
        let mount = unsafe { forge_fs_getSaveDataMountPoint() };
        if mount.is_null() {
            return None;
        }
        let mount = unsafe { CStr::from_ptr(mount) }.to_bytes();
        if mount.is_empty() || name.as_bytes().contains(&0) {
            return None;
        }
        let mut path = Vec::with_capacity(mount.len() + name.len() + 3);
        path.extend_from_slice(mount);
        path.extend_from_slice(b":/");
        path.extend_from_slice(name.as_bytes());
        path.push(0);
        Some(path)
    }
}

impl Drop for SaveData {
    fn drop(&mut self) {
        unsafe { forge_fs_unmountSaveData() };
    }
}
