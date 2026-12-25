//! 读游戏内存: `svcQueryMemory`(svc 0x6)确认可读, 再按字读。
//!
//! 这里的函数会在 hook 里运行, 所以全部只用整数指令: 不清零结构体、不拷贝数组
//! (编译器会把这两件事变成 NEON 指令), 每个字单独 `read_volatile`。

use core::arch::asm;
use core::mem::MaybeUninit;
use core::ptr::{addr_of, read_volatile};

/// svcQueryMemory 的输出; 32 位进程也是这个 64 位布局。
#[repr(C)]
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

const PERM_READ: u32 = 1;
const PERM_EXECUTE: u32 = 4;
/// 低 64 KB 不会有对象: 空指针加字段偏移落在这里, 不必进内核。
const LOWEST: u32 = 0x1_0000;

/// `[ptr, ptr + len)` 整段可读。范围跨内存块时逐块查, 通常只进一次内核。
pub fn readable(ptr: u32, len: u32) -> bool {
    covered(ptr, len, PERM_READ)
}

/// `ptr` 处可读且可执行(调用别的模块的函数指针之前用)。
pub fn executable(ptr: u32) -> bool {
    covered(ptr, 4, PERM_READ | PERM_EXECUTE)
}

fn covered(ptr: u32, len: u32, need: u32) -> bool {
    if ptr < LOWEST || len == 0 {
        return false;
    }
    let Some(end) = ptr.checked_add(len) else { return false };
    let mut cursor = ptr;
    // 一个对象最多跨两三块; 给循环一个上限, 内核返回异常数据时不会转圈。
    for _ in 0..8 {
        let mut info = MaybeUninit::<MemoryInfo>::uninit();
        // SAFETY: 内核只写 `info`, 不访问 `cursor` 指向的内存。
        if unsafe { query_memory(info.as_mut_ptr(), cursor) } != 0 {
            return false;
        }
        // SAFETY: 返回 0 时内核已填好整个结构体。
        let (start, size, kind, perm) = unsafe {
            let info = info.as_ptr();
            (
                read_volatile(addr_of!((*info).addr)),
                read_volatile(addr_of!((*info).size)),
                read_volatile(addr_of!((*info).kind)),
                read_volatile(addr_of!((*info).perm)),
            )
        };
        let block_end = start.saturating_add(size);
        // kind 0 = 未映射, 1 = 保留。
        if size == 0 || (cursor as u64) < start || (cursor as u64) >= block_end || kind <= 1 || perm & need != need {
            return false;
        }
        if (end as u64) <= block_end {
            return true;
        }
        cursor = block_end as u32;
    }
    false
}

/// svcQueryMemory(32 位 ABI): `r0` = &MemoryInfo, `r2` = 地址; 返回 `r0` = 结果码, `r1` = PageInfo。
unsafe fn query_memory(info: *mut MemoryInfo, address: u32) -> u32 {
    let result: u32;
    unsafe {
        asm!(
            "svc #6",
            inout("r0") info => result,
            out("r1") _,
            inout("r2") address => _,
            out("r3") _,
            out("r12") _,
            options(nostack),
        );
    }
    result
}

/// 读一个 `u32`。
///
/// # Safety
/// 调用者保证 `addr..addr+4` 可读。
#[inline(always)]
pub unsafe fn peek32(addr: u32) -> u32 {
    unsafe { read_volatile(addr as *const u32) }
}

/// 读一个 `u16`。
///
/// # Safety
/// 调用者保证 `addr..addr+2` 可读。
#[inline(always)]
pub unsafe fn peek16(addr: u32) -> u16 {
    unsafe { read_volatile(addr as *const u16) }
}

/// 读一个 `u8`。
///
/// # Safety
/// 调用者保证 `addr` 可读。
#[inline(always)]
pub unsafe fn peek8(addr: u32) -> u8 {
    unsafe { read_volatile(addr as *const u8) }
}

/// 先确认可读再读一个 `u32`。
pub fn read32(addr: u32) -> Option<u32> {
    if readable(addr, 4) { Some(unsafe { peek32(addr) }) } else { None }
}

/// 先确认可读再读一个 `u16`。
pub fn read16(addr: u32) -> Option<u16> {
    if readable(addr, 2) { Some(unsafe { peek16(addr) }) } else { None }
}

/// 先确认可读再读一个 `u8`。
pub fn read8(addr: u32) -> Option<u8> {
    if readable(addr, 1) { Some(unsafe { peek8(addr) }) } else { None }
}
