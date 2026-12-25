use core::arch::asm;
use core::mem::MaybeUninit;
use core::ptr::{read_volatile, write_volatile};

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

pub struct Region {
    start: u64,
    end: u64,
    writable: bool,
}

impl Region {
    pub fn query(address: u32) -> Option<Self> {
        if address == 0 {
            return None;
        }
        // The kernel initializes MemoryInfo on success; zero-filling it can emit NEON.
        let mut output = MaybeUninit::<MemoryInfo>::uninit();
        let result: u32;
        unsafe {
            asm!("svc #6", inout("r0") output.as_mut_ptr() => result,
                 out("r1") _, in("r2") address, options(nostack));
        }
        if result != 0 {
            return None;
        }
        let info = unsafe { output.assume_init() };
        if info.kind <= 1 || info.perm & 1 == 0 {
            return None;
        }
        let end = info.addr.checked_add(info.size)?;
        let region = Self {
            start: info.addr,
            end,
            writable: info.perm & 2 != 0,
        };
        if region.contains(address, 1, false) {
            Some(region)
        } else {
            None
        }
    }

    pub fn contains(&self, address: u32, size: u32, write: bool) -> bool {
        address != 0
            && (!write || self.writable)
            && address as u64 >= self.start
            && address as u64 + size as u64 <= self.end
            && address as u64 + size as u64 <= 0x1_0000_0000
    }

    pub fn writable(&self) -> bool {
        self.writable
    }

    /// Block bounds as `[start, end)`, with an end at 4 GiB clamped to `u32::MAX`.
    pub fn bounds(&self) -> (u32, u32) {
        (self.start as u32, self.end.min(0xFFFF_FFFF) as u32)
    }
}

// Callers validate the complete object range before using these scalar accesses.
pub unsafe fn rd(address: u32) -> u32 {
    unsafe { read_volatile(address as *const u32) }
}

pub unsafe fn wr(address: u32, value: u32) {
    unsafe { write_volatile(address as *mut u32, value) }
}
