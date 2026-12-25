#!/usr/bin/env python3
"""Read the diagnostic log written by the DIAG cheat entry.

The DIAG entry hooks nn::fs::CommitSaveData through a tracer at
main+0x13F1E00, which stores the return address and the argument at
main+0x13F1E18. This prints both, converted to module offsets.

    python mods/quest-reset/scripts/read_diag_log.py
"""
import os
import struct

from mhgu import paths
from mhgu.yuzu_mem import Process

NSO = str(paths.NSO)
MODULE = 0x204000
DIAG_CODE = 0x13F1E00
DIAG_STRIDE = 0x30
HOOKS = ("CommitSaveData", "WriteFile", "FlushFile")


def main():
    with open(os.path.join(NSO, "main", "text.bin"), "rb") as f:
        text = f.read()
    pattern = text[0x2000:0x2080]

    proc = Process(write=False)
    try:
        candidates = []
        for base, size, _ in proc.regions(min_size=0x100000):
            chunk = 8 << 20
            for off in range(0, size, chunk):
                data = proc.read(base + off, min(chunk, size - off))
                i = data.find(pattern)
                while i >= 0:
                    candidates.append(base + off + i - 0x2000)
                    i = data.find(pattern, i + 1)
        print(f"{len(candidates)} candidate module copies")

        any_hit = False
        for host in candidates:
            code = proc.read(host + DIAG_CODE, 0x20)
            if not code or code[:4].hex() != "18108fe2":
                continue
            print(f"\ncopy at host 0x{host:X} (tracer installed)")
            for index, name in enumerate(HOOKS):
                base = DIAG_CODE + index * DIAG_STRIDE
                log = proc.read(host + base + 0x20, 12)
                if len(log) != 12:
                    continue
                lr, arg, count = struct.unpack("<III", log)
                if not count:
                    print(f"  {name:16s} never called")
                    continue
                any_hit = True
                off = lr - MODULE
                where = f"main+0x{off:06X}" if 0 <= off < 0x2000000 else "?"
                print(f"  {name:16s} x{count}  lr=0x{lr:08X} ({where})  r0=0x{arg:08X}")
        if not any_hit:
            print("\nno fs write call recorded yet - answer the save page and re-run")
    finally:
        proc.close()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
