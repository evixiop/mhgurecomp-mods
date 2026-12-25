//! 内存块检查: `svcQueryMemory`(svc 0x6)。供 monster-size / display-monster-hp 共用(`#[path]` 引用, 不复制)。
//!
//! 怪物对象随任务 / 场景重建, 指针随时可能失效; 读写之前先确认整段范围已映射。

use core::arch::asm;
use core::mem::{MaybeUninit, size_of};
use core::ptr::{read_volatile, write_volatile};

#[repr(C)]
#[derive(Default)]
struct MemoryInfo {
    addr: u64,
    size: u64,
    kind: u32,
    attr: u32,
    perm: u32,
    ipc_refcount: u32,
    device_refcount: u32,
    padding: u32,
}

/// 一个对象最多跨这么多内存块(actor 约 12 页); 更多说明不是同一个对象。
const MAX_BLOCKS: usize = 16;

/// `[ptr, ptr + len)` 是否全部可读(`write` 时还要求可写)。
/// 范围跨内存块时逐块检查(属性不同的相邻页是两块), 通常只需一次 svc。
#[allow(dead_code)]
pub fn mapped(ptr: u32, len: u32, write: bool) -> bool {
    mapped_impl(ptr, len, write, false)
}

/// hook 内使用：通过 volatile 整数字写入清零，阻止 LLVM 用 NEON/VFP 初始化 MemoryInfo。
/// 与 mapped 的范围/权限检查相同；soft-float ABI 本身不会禁止编译器生成 NEON。
#[allow(dead_code)]
pub fn mapped_integer(ptr: u32, len: u32, write: bool) -> bool {
    mapped_impl(ptr, len, write, true)
}

#[inline(always)]
fn mapped_impl(ptr: u32, len: u32, write: bool, integer_only: bool) -> bool {
    let Some(last) = ptr.checked_add(len) else { return false };
    if ptr == 0 {
        return false;
    }
    let mut cursor = ptr;
    for _ in 0..MAX_BLOCKS {
        let mut storage = MaybeUninit::<MemoryInfo>::uninit();
        if integer_only {
            // 初始化所有字段和填充；每次写入都独立发生，不能合成向量 store。
            for index in 0..size_of::<MemoryInfo>() / size_of::<u32>() {
                unsafe { write_volatile(storage.as_mut_ptr().cast::<u32>().add(index), 0) };
            }
        } else {
            storage.write(MemoryInfo::default());
        }
        let result: u32;
        // svcQueryMemory(32 位 ABI): r0 = &MemoryInfo, r2 = 地址; 只写 info, 不访问 cursor。
        unsafe {
            asm!("svc #6", inout("r0") storage.as_mut_ptr() => result, out("r1") _,
                 in("r2") cursor, options(nostack));
        }
        // 两条初始化路径都完整初始化了结构；只借用，避免结构复制生成 NEON。
        let info = unsafe { storage.assume_init_ref() };
        let end = u32::try_from(info.addr + info.size).unwrap_or(u32::MAX);
        // kind > 1: 非 Unmapped/Reserved; perm bit0 可读, bit1 可写。
        if result != 0
            || info.kind <= 1
            || info.perm & 1 == 0
            || write && info.perm & 2 == 0
            || (cursor as u64) < info.addr
            || cursor >= end
        {
            return false;
        }
        if last <= end {
            return true;
        }
        cursor = end;
    }
    false
}

/// 调用者已用 [`mapped`] 确认范围。
pub unsafe fn rd(address: u32) -> u32 {
    unsafe { read_volatile(address as *const u32) }
}

pub unsafe fn rd8(address: u32) -> u8 {
    unsafe { read_volatile(address as *const u8) }
}

pub unsafe fn wr(address: u32, value: u32) {
    unsafe { write_volatile(address as *mut u32, value) }
}
