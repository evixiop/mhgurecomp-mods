//! 安装 hook。
//!
//! 不用 `#[forge::hook]` 宏: 它生成的 detour 在函数体之前先调用一次加载器的
//! `forge_hook_getContext()`。游戏是 hard-float, [`crate::game::CAMERA_SUBMIT`] 的第 5 个参数在
//! `s0` 里, 而 `s0–s15` 是调用者保存的寄存器 —— 多调用一个外部函数就多一个把它冲掉的机会。
//! 这里直接调 `forge_hook_create`, detour 是普通的 `extern "C"` 函数, 调原函数之前只做整数运算
//! (`tests/test_dmgtext_plugin.py` 在模拟器里逐条指令检查)。
//!
//! `forge_hook_create` 按 AAPCS 把它的 `Hook` 结构体写进 `r0` 指向的内存(sret), 而这个结构体的大小
//! 随加载器版本变化: mhgu-forge-sys 1.4.1 是 64 字节(`reverse/deps/mhgu-forge-sys-1.4.1/src/hook.rs`),
//! 1.5.0 是 24 字节。`mhgu-forge = "=1.4.1"` 在 Cargo 里解析出的 sys 是 1.5.0(见 `Cargo.lock`),
//! 所以按 crate 里的 `Hook` 类型留空间, 在 1.4.x 加载器上会被写出界: 之前的写法栈上只留了
//! 24 字节, 加载器写满 64 字节冲掉了保存的 `lr`。这里把 sret 写成显式参数, 每个记录给
//! [`RECORD_BYTES`] 字节的静态存储, 两种布局都写不出界。插件从不读这些记录。

use core::ffi::c_void;
use core::sync::atomic::AtomicU32;
use core::sync::atomic::Ordering::Relaxed;

use crate::game::ENTRY_WORDS;
use crate::mem;
use crate::Owned;

/// 一条 hook 记录的存储; 比已知最大的 `Hook`(64 字节)再多留一倍。
pub const RECORD_BYTES: usize = 128;

#[allow(clashing_extern_declarations)]
unsafe extern "C" {
    /// 与 `forge::sys::hook::forge_hook_create` 是同一个导入, 返回值的 sret 指针写成第一个参数。
    #[link_name = "forge_hook_create"]
    fn hook_create(out: *mut c_void, target: *const c_void, detour: *const c_void, original: *mut *const c_void);
}

/// 原函数入口(Forge 生成的跳板地址); 0 = 还没安装。
pub struct Original(AtomicU32);

impl Original {
    pub const fn new() -> Self {
        Self(AtomicU32::new(0))
    }

    #[inline(always)]
    pub fn addr(&self) -> usize {
        self.0.load(Relaxed) as usize
    }
}

/// Forge 写回的 hook 记录; 插件不卸载 hook, 也不读它们。只在初始化时写。
static RECORDS: Owned<[[u32; RECORD_BYTES / 4]; ENTRY_WORDS.len()]> =
    Owned::new([[0; RECORD_BYTES / 4]; ENTRY_WORDS.len()]);

/// 全部入口的前两条指令都还是原样。
pub fn entries_intact(text: u32) -> bool {
    if text == 0 || text & 3 != 0 {
        return false;
    }
    ENTRY_WORDS.iter().all(|&(offset, words)| {
        mem::read32(text.wrapping_add(offset)) == Some(words[0])
            && mem::read32(text.wrapping_add(offset).wrapping_add(4)) == Some(words[1])
    })
}

/// 把 `text + offset` 处的函数换成 `detour`, 原函数入口写进 `original`。
///
/// # Safety
/// `detour` 的签名必须与游戏函数一致; `index` 每个 hook 用一个不同的值。
pub unsafe fn install(index: usize, text: u32, offset: u32, detour: *const c_void, original: &'static Original) {
    // 下标越界(不该发生)时写进栈上同样大小的备用槽。
    let mut spare = [0u32; RECORD_BYTES / 4];
    let out = match unsafe { (*RECORDS.get()).get_mut(index) } {
        Some(slot) => slot.as_mut_ptr(),
        None => spare.as_mut_ptr(),
    };
    unsafe { hook_create(out.cast(), text.wrapping_add(offset) as *const c_void, detour, original.0.as_ptr().cast()) };
}
