#!/usr/bin/env python3
"""Find the code that opens the "save your progress?" page.

Everything goes through the yuzu GDB stub, so no host-side module heuristics
are involved.

  1. poll `main+0x188AD90` until the departure object exists (i.e. you are in a
     quest);
  2. set a write watchpoint on `departure+0x4C` - the field that reaches 4 right
     before the page is shown;
  3. keep the emulator running and log every distinct (pc, lr) that writes it.

Usage:
    python mods/quest-reset/scripts/find_save_prompt.py [--wait 300] [--trace 75]

Run it, then trigger the reset in game.
"""
import argparse
import sys
import time

from mhgu import gdbstub as gdb

MODULE = 0x204000           # guest load address of main
QUEST_PTR = 0x188AE38
DEPART_PTR = 0x188AD90


class Stub:
    def __init__(self):
        self.c = gdb.GdbClient(no_ack=True)
        self.c.interrupt()

    def close(self):
        try:
            self.c.close()
        except Exception:
            pass

    def u32(self, addr):
        data = self.c.read_mem(addr, 4)
        return int.from_bytes(data, "little") if len(data) == 4 else None

    def u8(self, addr):
        data = self.c.read_mem(addr, 1)
        return data[0] if len(data) == 1 else None


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--wait", type=float, default=300.0, help="seconds to wait for a quest")
    ap.add_argument("--trace", type=float, default=75.0, help="seconds of tracing")
    ap.add_argument("--offset", default="0x4C")
    args = ap.parse_args()

    stub = Stub()
    try:
        deadline = time.time() + args.wait
        depart = 0
        print("waiting for a quest (enter one in game)...", flush=True)
        while time.time() < deadline:
            depart = stub.u32(MODULE + DEPART_PTR) or 0
            if depart and stub.u32(depart + 0x4C) is not None:
                break
            time.sleep(1.0)
        if not depart:
            print("timed out: no departure object", file=sys.stderr)
            return 1

        quest = stub.u32(MODULE + QUEST_PTR) or 0
        carried = stub.u32(depart + 0xE0)
        print(f"*quest     = 0x{quest:X}")
        print(f"*departure = 0x{depart:X}")
        print(f"  dep+0x4C = {stub.u32(depart + 0x4C)}  dep+0x50 = {stub.u8(depart + 0x50)}"
              f"  dep+0x51 = {stub.u8(depart + 0x51)}"
              f"  dep+0xE0 = {'None' if carried is None else hex(carried)}", flush=True)

        target = depart + int(args.offset, 0)
        print(f"\nwatching writes at 0x{target:X} for {args.trace:.0f}s")
        print(">>> trigger the reset now (L+R+Right) <<<\n", flush=True)

        stub.c.set_watch(target, 4, "write")
        t0 = time.time()
        reply = stub.c.continue_()
        seen = {}
        while time.time() - t0 < args.trace:
            try:
                _, regs = gdb.guess_backtrace(stub.c, max_frames=3)
            except Exception:
                regs = {}
            if regs:
                key = (regs.get("pc"), regs.get("lr"))
                seen[key] = seen.get(key, 0) + 1
                if seen[key] == 1:
                    print(f"  {time.time() - t0:6.2f}s pc={regs['pc']:08X} "
                          f"({gdb.describe_addr(regs['pc'])}) "
                          f"lr={regs['lr']:08X} ({gdb.describe_addr(regs['lr'])})",
                          flush=True)
            reply = stub.c.continue_()

        try:
            stub.c.interrupt()
        except Exception:
            pass
        stub.c.clear_watch(target, 4, "write")

        print(f"\ndistinct (pc, lr): {len(seen)}")
        for (pc, lr), n in sorted(seen.items(), key=lambda kv: -kv[1]):
            print(f"  x{n:<5} pc={pc:08X} in {gdb.describe_addr(pc)}")
            print(f"         lr={lr:08X} in {gdb.describe_addr(lr)}")
        print(f"\nvalue now: {stub.u32(target)}")
    finally:
        stub.close()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
