#!/usr/bin/env python3
"""Shared Windows process-memory access helpers for yuzu debugging."""
import ctypes
import ctypes.wintypes as wt

PROCESS_QUERY_INFORMATION = 0x0400
PROCESS_VM_READ = 0x0010
PROCESS_VM_WRITE = 0x0020
PROCESS_VM_OPERATION = 0x0008
MEM_COMMIT = 0x1000
PAGE_READABLE = (0x02, 0x04, 0x08, 0x20, 0x40, 0x80)
PROTECT_READWRITE = 0x04


class MEMORY_BASIC_INFORMATION(ctypes.Structure):
    _fields_ = [
        ("BaseAddress", ctypes.c_void_p),
        ("AllocationBase", ctypes.c_void_p),
        ("AllocationProtect", wt.DWORD),
        ("RegionSize", ctypes.c_size_t),
        ("State", wt.DWORD),
        ("Protect", wt.DWORD),
        ("Type", wt.DWORD),
    ]


k32 = ctypes.WinDLL("kernel32", use_last_error=True)
k32.OpenProcess.restype = wt.HANDLE
k32.OpenProcess.argtypes = [wt.DWORD, wt.BOOL, wt.DWORD]
k32.VirtualQueryEx.restype = ctypes.c_size_t
k32.VirtualQueryEx.argtypes = [wt.HANDLE, ctypes.c_void_p,
                               ctypes.POINTER(MEMORY_BASIC_INFORMATION), ctypes.c_size_t]
k32.ReadProcessMemory.restype = wt.BOOL
k32.ReadProcessMemory.argtypes = [wt.HANDLE, ctypes.c_void_p, ctypes.c_void_p,
                                  ctypes.c_size_t, ctypes.POINTER(ctypes.c_size_t)]
k32.WriteProcessMemory.restype = wt.BOOL
k32.WriteProcessMemory.argtypes = [wt.HANDLE, ctypes.c_void_p, ctypes.c_void_p,
                                   ctypes.c_size_t, ctypes.POINTER(ctypes.c_size_t)]
k32.VirtualProtectEx.restype = wt.BOOL
k32.VirtualProtectEx.argtypes = [wt.HANDLE, ctypes.c_void_p, ctypes.c_size_t,
                                 wt.DWORD, ctypes.POINTER(wt.DWORD)]
k32.CloseHandle.argtypes = [wt.HANDLE]


def find_pid(name="yuzu.exe"):
    import subprocess
    out = subprocess.run(["tasklist", "/FI", f"IMAGENAME eq {name}", "/FO", "CSV", "/NH"],
                         capture_output=True, text=True).stdout
    for line in out.splitlines():
        parts = [p.strip('"') for p in line.split('","')]
        if len(parts) >= 2 and parts[0].lower() == name.lower():
            return int(parts[1])
    return None


class Process:
    def __init__(self, pid=None, name="yuzu.exe", write=False):
        self.pid = pid or find_pid(name)
        if not self.pid:
            raise RuntimeError("yuzu.exe is not running")
        self.can_write = False
        access = PROCESS_QUERY_INFORMATION | PROCESS_VM_READ
        if write:
            access |= PROCESS_VM_WRITE | PROCESS_VM_OPERATION
        self.handle = k32.OpenProcess(access, False, self.pid)
        if not self.handle and write:
            # A lower-privilege handle still lets us read; report no write support.
            self.handle = k32.OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ,
                                          False, self.pid)
            if self.handle:
                self.can_write = False
        elif self.handle and write:
            self.can_write = True
        if not self.handle:
            raise RuntimeError(f"OpenProcess failed, win32 error {ctypes.get_last_error()}")

    def close(self):
        if self.handle:
            k32.CloseHandle(self.handle)
            self.handle = None

    def write(self, addr, data):
        """Write into the target process, returning bytes written (0 on failure)."""
        if not self.can_write:
            return 0
        buf = ctypes.create_string_buffer(bytes(data), len(data))
        got = ctypes.c_size_t(0)
        ok = k32.WriteProcessMemory(self.handle, ctypes.c_void_p(addr), buf,
                                    len(data), ctypes.byref(got))
        return got.value if ok else 0

    def __enter__(self):
        return self

    def __exit__(self, *exc):
        self.close()

    def regions(self, min_size=0x1000, max_addr=0x7FFF_FFFF_0000):
        """Enumerate committed readable regions.

        VirtualQueryEx also succeeds for MEM_FREE regions, so a failure means
        the address is past the top of the user address space and the walk can
        stop immediately (retrying every 64 KiB would cost tens of seconds on
        a 64-bit process).
        """
        addr = 0x10000
        mbi = MEMORY_BASIC_INFORMATION()
        while addr < max_addr:
            if not k32.VirtualQueryEx(self.handle, ctypes.c_void_p(addr),
                                      ctypes.byref(mbi), ctypes.sizeof(mbi)):
                break
            base = int(mbi.BaseAddress or 0)
            size = int(mbi.RegionSize or 0)
            if size == 0:
                break
            if (mbi.State == MEM_COMMIT and (mbi.Protect & 0xFF) in PAGE_READABLE
                    and size >= min_size):
                yield base, size, int(mbi.Protect)
            addr = base + size

    def read(self, addr, size):
        buf = ctypes.create_string_buffer(max(size, 1))
        got = ctypes.c_size_t()
        ok = k32.ReadProcessMemory(self.handle, ctypes.c_void_p(addr), buf, size,
                                   ctypes.byref(got))
        return buf.raw[:got.value] if ok else b""
