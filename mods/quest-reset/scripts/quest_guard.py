#!/usr/bin/env python3
"""Print the quest-reset guard fields of the running MHGU process.

Run this while standing in a quest (not in the hub) and send the output back.
It shows every value the cheat compares, together with the value it expects,
so the check that keeps the chord from firing is visible at a glance. It also
shows whether the code patches are currently applied.

    python mods/quest-reset/scripts/quest_guard.py

Read-only: the process is opened with PROCESS_VM_READ only.
"""
import json
import os
import struct
import sys

from mhgu import paths
from mhgu.yuzu_mem import Process

# Single source of truth for every address: the cheat builder next to this file.
from build_quest_reset import (ARM_NOP as NOP, COMMIT, COMMIT_PATCH, COMMIT_WORDS, DEPART, FLOW,
                               HOOK_A, HOOK_A_WORD, HOOK_B, HOOK_B_WORD, QUEST,
                               STAGE2_OBJECT as BLOCK_A, TIMER_HOLDER as BLOCK_B)

NSO = str(paths.NSO)
COMMIT_WORD = COMMIT_WORDS[0]     # original first word of the CommitSaveData thunk
COMMIT_PATCHED = COMMIT_PATCH[0]  # mov r0, #0 (entry 2 active)

DATA_POINTER_SLOT = 0x172F000


def resolve_main(proc, text):
    """Find the loaded main module among yuzu's guest memory mirrors.

    yuzu maps the guest address space twice; the module bytes look identical in
    both, but only one mirror has the game heap committed. Prefer a copy whose
    quest global points at readable memory.
    """
    sig = text[0x40:0x80]
    candidates = []
    for base, size, _ in proc.regions(min_size=0x100000):
        chunk = 8 << 20
        for off in range(0, size, chunk):
            data = proc.read(base + off, min(chunk, size - off))
            i = data.find(sig)
            while i >= 0:
                cand = base + off + i - 0x40
                word = proc.read(cand + DATA_POINTER_SLOT, 4)
                if len(word) == 4:
                    guest_main = struct.unpack("<I", word)[0] - DATA_POINTER_SLOT
                    if guest_main > 0:
                        candidates.append((cand, guest_main, cand - guest_main))
                i = data.find(sig, i + 1)

    for host, guest_main, guest_base in candidates:
        quest_raw = proc.read(guest_base + guest_main + QUEST, 4)
        if len(quest_raw) != 4:
            continue
        quest = int.from_bytes(quest_raw, "little")
        if quest and proc.read(guest_base + quest, 4):
            return host, guest_main, guest_base

    if candidates:
        return candidates[0]
    raise RuntimeError("main module not found in process memory")


class Guest:
    def __init__(self):
        with open(os.path.join(NSO, "main", "text.bin"), "rb") as f:
            text = f.read()
        self.proc = Process(write=False)
        self.host_main, self.guest_main, self.guest_base = resolve_main(self.proc, text)

    def close(self):
        self.proc.close()

    def read(self, addr, size):
        """Module-relative address, like in the cheat file: module base + offset."""
        return self.proc.read(self.guest_base + self.guest_main + addr, size)

    def uread(self, addr, size):
        """Absolute guest address, for heap object fields."""
        return self.proc.read(self.guest_base + addr, size)

    def u8(self, addr):
        data = self.read(addr, 1)
        return data[0] if len(data) == 1 else None

    def u32(self, addr):
        data = self.read(addr, 4)
        return int.from_bytes(data, "little") if len(data) == 4 else None

    def a8(self, addr):
        data = self.uread(addr, 1)
        return data[0] if len(data) == 1 else None

    def a32(self, addr):
        data = self.uread(addr, 4)
        return int.from_bytes(data, "little") if len(data) == 4 else None


def show(label, value, expected=None, ok=None):
    mark = "" if ok is None else ("  OK" if ok else "  <== MISMATCH")
    want = "" if expected is None else f" (cheat expects {expected})"
    print(f"  {label:<20} {str(value):<12}{want}{mark}")


def extras(guest):
    """Fields used by the original file's three follow-up blocks."""
    parts = []
    quest = guest.u32(QUEST)
    depart = guest.u32(DEPART)
    if quest and guest.a32(quest) is not None:
        parts.append(f"q1E0={_hex(guest.a32(quest + 0x1E0))}")
    if depart and guest.a32(depart) is not None:
        parts.append(f"dA4={_hex(guest.a32(depart + 0xA4))}")
    a = guest.u32(BLOCK_A)
    if a and guest.a32(a) is not None:
        parts.append(f"A={_hex(guest.a32(a + 0x1E0))}/{_hex(guest.a32(a + 0x1E4))}"
                     f"/b384={_hex(guest.a8(a + 0x384))}")
    b = guest.u32(BLOCK_B)
    if b:
        c = guest.a32(b + 0x3830)
        if c:
            parts.append(f"C1BC={_hex(guest.a32(c + 0xBC))}")
    return " ".join(parts)


def _hex(value):
    return "?" if value is None else hex(value)


def summary(guest):
    quest = guest.u32(QUEST)
    depart = guest.u32(DEPART)
    if not quest or not depart:
        return f"quest={'null' if not quest else hex(quest)} departure=" \
               f"{'null' if not depart else hex(depart)}  -> no quest object, not in a quest"
    if guest.a32(quest) is None or guest.a32(depart) is None:
        return f"quest=0x{quest:X} departure=0x{depart:X}  -> objects not mapped, " \
               f"not in a quest (title / village / menu)"
    # Exactly the fields stage 0b of the cheat compares - nothing else.
    expected = ((QUEST, quest, "+0xD68", 0xD68, 4, 0), (QUEST, quest, "+0xD65", 0xD65, 1, 0),
                (DEPART, depart, "d+0x4C", 0x4C, 4, 1), (DEPART, depart, "d+0x50", 0x50, 1, 2),
                (DEPART, depart, "d+0x51", 0x51, 1, 0))
    parts, bad = [], 0
    for _, obj, label, off, size, want in expected:
        value = guest.a32(obj + off) if size == 4 else guest.a8(obj + off)
        ok = value == want
        bad += 0 if ok else 1
        parts.append(f"{label}={'?' if value is None else hex(value) if size == 4 else value}"
                     + ("" if ok else "!"))
    carried = guest.a32(depart + 0xE0)
    if not carried:
        bad += 1
        parts.append("E0=0!")
    commit = guest.u32(COMMIT)
    state = "no-save ON" if commit == COMMIT_PATCHED else "no-save off"
    return " ".join(parts) + f"  [{bad} mismatch]  {state}  " + extras(guest)


def watch(interval=1.0):
    """Poll until the game enters a quest; print a one-line summary each second."""
    import time

    guest = Guest()
    try:
        print(f"guest main = 0x{guest.guest_main:X}; polling every {interval:.0f}s, Ctrl+C to stop")
        last = None
        while True:
            line = summary(guest)
            if line != last:
                print(time.strftime("[%H:%M:%S] ") + line, flush=True)
                last = line
            time.sleep(interval)
    except KeyboardInterrupt:
        print("\nstopped")
    finally:
        guest.close()


def main():
    if "--watch" in sys.argv:
        watch()
        return
    guest = Guest()
    try:
        print(f"host main   = 0x{guest.host_main:X}")
        print(f"guest main  = 0x{guest.guest_main:X}")
        print(f"guest base  = 0x{guest.guest_base:X}")

        quest = guest.u32(QUEST)
        depart = guest.u32(DEPART)
        print(f"\n*quest      (main+0x{QUEST:07X}) = {quest if quest is None else hex(quest)}")
        print(f"*departure  (main+0x{DEPART:07X}) = {depart if depart is None else hex(depart)}")

        failures = 0
        print("\n-- quest object --")
        if not quest:
            print("  pointer is null -> the guard stops here")
            failures += 1
        elif guest.a32(quest) is None:
            print("  page is not mapped -> the quest object does not exist (title / village / menu)")
            failures += 1
        else:
            for label, off, size, expected in (
                ("+0xD68 quest id", 0xD68, 4, 0),
                ("+0xD65 flags", 0xD65, 1, 0),
            ):
                value = guest.a32(quest + off) if size == 4 else guest.a8(quest + off)
                ok = value == expected
                failures += 0 if ok else 1
                shown = "None" if value is None else (hex(value) if size == 4 else value)
                show(label, shown, hex(expected) if size == 4 else expected, ok)

        print("\n-- departure object --")
        if not depart:
            print("  pointer is null -> the guard stops here")
            failures += 1
        elif guest.a32(depart) is None:
            print("  page is not mapped -> the departure object does not exist")
            failures += 1
        else:
            for label, off, size, expected in (
                ("+0x4C phase", 0x4C, 4, 1),
                ("+0x50", 0x50, 1, 2),
                ("+0x51", 0x51, 1, 0),
            ):
                value = guest.a32(depart + off) if size == 4 else guest.a8(depart + off)
                ok = value == expected
                failures += 0 if ok else 1
                shown = "None" if value is None else (hex(value) if size == 4 else value)
                show(label, shown, hex(expected) if size == 4 else expected, ok)
            carried = guest.a32(depart + 0xE0)
            ok = bool(carried)
            failures += 0 if ok else 1
            show("+0xE0 quest id", "None" if carried is None else hex(carried), "non-zero", ok)
            timer = guest.a32(depart + 0xD0)
            show("+0xD0 countdown", "None" if timer is None else hex(timer))

        print("\n-- code patches --")
        hook_a = guest.u32(HOOK_A)
        hook_b = guest.u32(HOOK_B)
        show("0x38BB20 hook", f"{hook_a:08X}" if hook_a is not None else "None",
             f"{HOOK_A_WORD:08X} / {NOP:08X}")
        show("0x38BB2C hook", f"{hook_b:08X}" if hook_b is not None else "None",
             f"{HOOK_B_WORD:08X} / {NOP:08X}")
        commit = guest.u32(COMMIT)
        show("0x13F0DB4 commit", f"{commit:08X}" if commit is not None else "None",
             f"{COMMIT_WORD:08X} saving / {COMMIT_PATCHED:08X} no-save")

        flow = guest.u32(FLOW)
        if flow:
            holder = guest.a32(flow)
            show("**flow object", "None" if not holder else hex(holder))

        print()
        if failures:
            print(f"{failures} guard value(s) differ -> L+R+Right cannot fire right now.")
        else:
            print("All guard values match -> L+R+Right should fire on the next tick.")
    finally:
        guest.close()


if __name__ == "__main__":
    main()
