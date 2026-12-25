//! 指针可读性检查: `svcQueryMemory`(svc 0x6)。
//!
//! 游戏在吃猫饭 / 场景切换时才创建技能表对象, 指针随时可能为 0;
//! 每帧写一次内存, 写之前必须确认目标页可读, 否则会直接把游戏打崩。

use core::arch::asm;
use core::mem::{MaybeUninit, size_of};
use core::ptr::write_volatile;

const MAX_BLOCKS: usize = 16;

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

/// `[ptr, ptr + len)` 是否全部可读(纯整数清零, 阻止编译器生成 NEON/VFP 指令)。
/// 范围跨内存块时逐块检查(属性不同的相邻页是两块), 通常只需一次 svc。
pub fn readable(ptr: u32, len: u32) -> bool {
    let Some(last) = ptr.checked_add(len) else { return false };
    if ptr == 0 {
        return false;
    }
    let mut cursor = ptr;
    for _ in 0..MAX_BLOCKS {
        let mut storage = MaybeUninit::<MemoryInfo>::uninit();
        for index in 0..size_of::<MemoryInfo>() / size_of::<u32>() {
            unsafe { write_volatile(storage.as_mut_ptr().cast::<u32>().add(index), 0) };
        }
        // SAFETY: svcQueryMemory 只写 info, 不访问 cursor 指向的内存。
        if unsafe { query_memory(storage.as_mut_ptr(), cursor) } != 0 {
            return false;
        }
        let info = unsafe { storage.assume_init_ref() };
        if info.size == 0 {
            return false;
        }
        let start = info.addr as u32;
        let end = u32::try_from(info.addr + info.size).unwrap_or(u32::MAX);
        if cursor < start || cursor >= end || end <= start {
            return false;
        }
        // kind > 1: 非 Unmapped/Reserved; perm bit0: 用户态可读。
        if info.kind <= 1 || info.perm & 1 == 0 {
            return false;
        }
        if last <= end {
            return true;
        }
        cursor = end;
    }
    false
}

/// svcQueryMemory(32 位 ABI): r0 = &MemoryInfo, r2 = 地址; 返回 r0 = Result, r1 = PageInfo。
unsafe fn query_memory(info: *mut MemoryInfo, address: u32) -> u32 {
    let result: u32;
    unsafe {
        asm!("svc #6", inout("r0") info => result, out("r1") _,
             in("r2") address, options(nostack));
    }
    result
}
