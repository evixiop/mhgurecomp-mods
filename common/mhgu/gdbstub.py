#!/usr/bin/env python3
"""GDB remote-serial-protocol client for the yuzu GDB stub.

yuzu (EA 4176) ships a GDB stub that understands the standard packets used
here: `?`, `g`, `p`, `m`, `M`, `Z0..Z4`, `z0..z4`, `c`, `s`, `qXfer:libraries`,
`qXfer:features`, `qXfer:threads`, plus the debugger extension `get mappings`
and `get info`.

Watchpoints (`Z2` write, `Z3` read, `Z4` access) are the important part: they
let us find which guest instruction consumes a memory field, which is exactly
what static analysis cannot answer for MT Framework.

Command line examples
---------------------
  python gdbstub_client.py info
  python gdbstub_client.py read 0x40028F4C 64
  python gdbstub_client.py regs
  python gdbstub_client.py watch 0x40028F4C --mode read --size 4 --max-hits 5
  python gdbstub_client.py trace --addr 0x40028F4C --mode read --seconds 20
"""

import argparse
import json
import os
import re
import socket
import struct
import sys
import threading
import time

HOST = "127.0.0.1"
PORT = 6543
from mhgu import paths

NSO = str(paths.NSO)
DEBUG_DIR = str(paths.DEBUG)


# ------------------------------------------------------------------ transport
class GdbError(RuntimeError):
    pass


class GdbClient:
    def __init__(self, host=HOST, port=PORT, timeout=20.0, no_ack=True):
        self.sock = socket.create_connection((host, port), timeout=timeout)
        self.sock.settimeout(timeout)
        self.buf = bytearray()
        self.log = []
        self.no_ack = False
        self._lock = threading.Lock()
        if no_ack:
            try:
                self.send("QStartNoAckMode")
                self.no_ack = True
            except GdbError:
                self.no_ack = False

    # -- low level ---------------------------------------------------
    def _recv_packet(self, timeout=None):
        deadline = time.time() + (timeout if timeout is not None else 3600)
        while True:
            while b"#" in self.buf and len(self.buf) >= self.buf.index(b"#") + 3:
                i = self.buf.index(b"#")
                payload = bytes(self.buf[1:i])
                self.buf = self.buf[i + 3 :]
                if not self.no_ack:
                    self.sock.sendall(b"+")
                return payload.decode("latin-1")
            if time.time() > deadline:
                raise TimeoutError("gdb packet timeout")
            chunk = self.sock.recv(65536)
            if not chunk:
                raise GdbError("stub closed the connection")
            self.buf += chunk

    def send(self, payload, timeout=None):
        data = payload.encode("latin-1")
        frame = b"$" + data + b"#" + f"{sum(data) & 0xFF:02x}".encode()
        self.log.append(payload)
        self.sock.sendall(frame)
        reply = self._recv_packet(timeout)
        if reply.startswith("E") and len(reply) <= 3:
            raise GdbError(f"stub error for {payload[:40]!r}: {reply}")
        return reply

    # -- helpers -----------------------------------------------------
    def qxfer(self, obj, annex="", chunk=0x400):
        out = b""
        offset = 0
        while True:
            pkt = f"qXfer:{obj}:read:{annex}:{offset:x},{chunk:x}"
            reply = self.send(pkt)
            if not reply:
                break
            kind, body = reply[0], reply[1:]
            out += body.encode("latin-1")
            if kind == "l":
                break
            offset += len(body)
            if kind not in ("m", "l"):
                raise GdbError(f"bad qXfer reply {reply[:8]!r}")
        return out

    def read_mem(self, addr, length):
        out = bytearray()
        while len(out) < length:
            n = min(0x400, length - len(out))
            r = self.send(f"m{addr + len(out):x},{n:x}")
            # Valid uppercase hex (for example UTF-8 E9...) can start with E.
            if re.fullmatch(r"E[0-9a-fA-F]{2}", r):
                raise GdbError(f"memory read failed at 0x{addr + len(out):X}")
            try:
                chunk = bytes.fromhex(r)
            except ValueError as exc:
                raise GdbError(
                    f"invalid memory reply at 0x{addr + len(out):X}"
                ) from exc
            if len(chunk) != n:
                raise GdbError(
                    f"short memory reply at 0x{addr + len(out):X}: {len(chunk)}/{n}"
                )
            out += chunk
        return bytes(out)

    def write_mem(self, addr, data):
        for i in range(0, len(data), 0x400):
            chunk = data[i : i + 0x400]
            self.send(f"M{addr + i:x},{len(chunk):x}:{chunk.hex()}")

    def read_regs(self):
        raw = bytes.fromhex(self.send("g"))
        return raw

    def reg(self, name):
        layout = self.arch_layout()
        if name not in layout:
            raise KeyError(name)
        off, size = layout[name]
        raw = self.read_regs()
        return int.from_bytes(raw[off : off + size], "little")

    def arch_layout(self):
        """Parse the target description for register offsets."""
        if getattr(self, "_layout", None):
            return self._layout
        xml = self.qxfer("features", "target.xml").decode("utf-8", "replace")
        layout = {}
        bits = 32
        off = 0
        for m in re.finditer(r'<reg name="([^"]+)"(?:[^>]*?)bitsize="(\d+)"', xml):
            name, b = m.group(1), int(m.group(2))
            layout[name] = (off, b // 8)
            off += b // 8
        # yuzu nests include files; fall back to a fixed AArch32 layout
        if "r0" not in layout:
            layout = {}
            off = 0
            for i in range(16):
                layout[f"r{i}"] = (off, 4)
                off += 4
            layout["cpsr"] = (off, 4)
        self._layout = layout
        self._xml = xml
        return layout

    def stop_reason(self):
        return self.send("?")

    def continue_(self):
        """`c` returns only when the target stops again."""
        self.sock.sendall(b"$c#63")
        return self._recv_packet()

    def step(self):
        self.sock.sendall(b"$s#73")
        return self._recv_packet()

    def interrupt(self):
        self.sock.sendall(b"\x03")
        return self._recv_packet()

    def set_watch(self, addr, size=4, mode="write"):
        z = {"write": "2", "read": "3", "access": "4"}[mode]
        return self.send(f"Z{z},{addr:x},{size}")

    def clear_watch(self, addr, size=4, mode="write"):
        z = {"write": "2", "read": "3", "access": "4"}[mode]
        return self.send(f"z{z},{addr:x},{size}")

    def libraries(self):
        xml = self.qxfer("libraries").decode("utf-8", "replace")
        libs = []
        for m in re.finditer(r'<library name="([^"]*)">(.*?)</library>', xml, re.S):
            segs = [
                int(x, 16)
                for x in re.findall(r'<segment address="(0x[0-9a-fA-F]+)"', m.group(2))
            ]
            libs.append({"name": m.group(1), "segments": segs})
        return libs

    def threads(self):
        xml = self.qxfer("threads").decode("utf-8", "replace")
        return [
            {"id": int(m.group(1), 16), "core": int(m.group(2)), "name": m.group(3)}
            for m in re.finditer(
                r'<thread id="([0-9a-fA-Fx]+)" core="(\d+)" '
                r'name="([^"]*)">',
                xml,
            )
        ]

    def close(self):
        try:
            self.send("D")
        except Exception:
            pass
        try:
            self.sock.close()
        except Exception:
            pass


# ------------------------------------------------------------------ analysis
def parse_stop(reply):
    """Decode a stop reply into {signal, thread, watch..., pc?}."""
    out = {"raw": reply}
    if not reply or reply[0] not in ("T", "S"):
        out["signal"] = None
        return out
    sig = int(reply[1:3], 16)
    out["signal"] = sig
    body = reply[3:]
    parts = [p for p in body.split(";") if p]
    for p in parts:
        if ":" in p:
            k, v = p.split(":", 1)
        else:
            k, v = p, ""
        try:
            out[k] = int(v, 16)
        except ValueError:
            out[k] = v
    return out


def find_module(offset):
    """Map a guest address to (module, module_relative_offset) using metadata."""
    path = os.path.join(DEBUG_DIR, "guest_modules.json")
    mods = {"main": 0x204000}
    if os.path.isfile(path):
        with open(path, encoding="utf-8") as f:
            data = json.load(f)
        for name, info in data.get("modules", {}).items():
            mods[name] = info["base"]
    for name, base in mods.items():
        try:
            meta = json.load(
                open(os.path.join(NSO, name, "metadata.json"), encoding="utf-8")
            )
        except OSError:
            continue
        span = meta["bss_offset"] + meta["bss_size"]
        if base <= offset < base + span:
            return name, offset - base
    return None, None


def describe_addr(addr):
    mod, off = find_module(addr)
    return f"{mod}+0x{off:X}" if mod else f"0x{addr:08X}"


def disasm_at(mod, off, count=24, back=8, thumb=False):
    import capstone

    with open(os.path.join(NSO, mod, "text.bin"), "rb") as f:
        text = f.read()
    lo = max(off - back * 4, 0)
    mode = capstone.CS_MODE_THUMB if thumb else capstone.CS_MODE_ARM
    md = capstone.Cs(capstone.CS_ARCH_ARM, mode | capstone.CS_MODE_LITTLE_ENDIAN)
    lines = []
    for insn in md.disasm(text[lo : off + count * 4], lo):
        mark = " >>" if insn.address == off else "   "
        lines.append(
            f"{mark} {off:08X}  {insn.bytes.hex():<10} {insn.mnemonic:<8} {insn.op_str}"
        )
    return "\n".join(lines)


def guess_backtrace(client, max_frames=8):
    regs = {
        n: client.reg(n)
        for n in (
            "r0",
            "r1",
            "r2",
            "r3",
            "r4",
            "r5",
            "r6",
            "r7",
            "r8",
            "r9",
            "r10",
            "r11",
            "r12",
            "sp",
            "lr",
            "pc",
        )
    }
    out = [
        f"pc={regs['pc']:08X} ({describe_addr(regs['pc'])})",
        f"sp={regs['sp']:08X} lr={regs['lr']:08X} ({describe_addr(regs['lr'])})",
    ]
    sp = regs["sp"]
    try:
        stack = client.read_mem(sp, 0x400)
    except GdbError:
        stack = b""
    lr = regs["lr"]
    out.append(f"  frame 0: lr -> {describe_addr(lr)}")
    for i in range(0, len(stack) - 3, 4):
        v = struct.unpack_from("<I", stack, i)[0]
        mod, _ = find_module(v)
        if mod == "main" and v >= 0x204000:
            out.append(f"  stack+0x{i:03X}: 0x{v:08X} ({describe_addr(v)})")
            if len(out) > max_frames + 4:
                break
    return "\n".join(out), regs


# ------------------------------------------------------------------ commands
def cmd_info(c, args=None):
    print("qSupported:", c.send("qSupported:multiprocess+;swbreak+;hwbreak+"))
    print("stop reason:", c.stop_reason())
    libs = c.libraries()
    print(f"\nlibraries ({len(libs)}):")
    for lib in libs:
        print(
            f"  {lib['name'] or '<anon>'}  "
            f"{' '.join(f'0x{s:08X}' for s in lib['segments'])}"
        )
    try:
        th = c.threads()
        print(f"\nthreads ({len(th)}):")
        for t in th:
            print(f"  id=0x{t['id']:X} core={t['core']} {t['name']}")
    except GdbError as exc:
        print("threads unavailable:", exc)
    print("\nmappings:")
    print(c.send("get mappings", timeout=30))
    print("\ninfo:")
    print(c.send("get info", timeout=30))
    if getattr(c, "_xml", None):
        print("\ntarget.xml:")
        print(c._xml[:4000])


def cmd_read(c, args):
    n = int(args.len, 0) if args.len else 64
    data = c.read_mem(int(args.addr, 0), n)
    base = int(args.addr, 0)
    for off in range(0, len(data), 16):
        chunk = data[off : off + 16]
        hexpart = " ".join(f"{b:02X}" for b in chunk)
        txt = "".join(chr(b) if 32 <= b < 127 else "." for b in chunk)
        print(f"{base + off:08X}  {hexpart:<48}  {txt}")


def cmd_regs(c, args):
    bt, regs = guess_backtrace(c)
    print(bt)
    print()
    for k in sorted(regs):
        print(f"  {k:4s} = 0x{regs[k]:08X}")


def cmd_watch(c, args):
    addr = int(args.addr, 0)
    size = int(args.size)
    mode = args.mode
    hits = 0
    print(f"set {mode} watchpoint at 0x{addr:08X} size={size}")
    print("reply:", c.set_watch(addr, size, mode))
    # currently stopped; resume
    t0 = time.time()
    reply = c.continue_()
    while reply is not None:
        stop = parse_stop(reply)
        hits += 1
        print(f"\n--- hit {hits} after {time.time() - t0:.2f}s ---")
        print("stop:", reply)
        bt, regs = guess_backtrace(c)
        print(bt)
        pc = regs["pc"]
        mod, off = find_module(pc)
        if mod:
            print(f"\ndisassembly around pc ({mod}+0x{off:X}):")
            print(disasm_at(mod, off, count=20, back=10))
            print(f"\nmodule offset to patch: {mod}+0x{off:X}")
        if hits >= args.max_hits:
            print("\nclearing watchpoint")
            break
        reply = c.continue_()
    print("reply:", c.clear_watch(addr, size, mode))


def cmd_trace(c, args):
    addr = int(args.addr, 0)
    size = int(args.size)
    mode = args.mode
    seconds = args.seconds
    out_dir = os.path.join(DEBUG_DIR, "traces")
    os.makedirs(out_dir, exist_ok=True)
    path = os.path.join(out_dir, time.strftime(f"trace_{mode}_%H%M%S.jsonl"))
    print(f"tracing {mode} at 0x{addr:08X} for {seconds}s -> {path}")
    c.set_watch(addr, size, mode)
    t0 = time.time()
    reply = c.continue_()
    seen = {}
    with open(path, "w", encoding="utf-8") as f:
        while time.time() - t0 < seconds:
            stop = parse_stop(reply)
            bt, regs = guess_backtrace(c, max_frames=4)
            rec = {
                "t": round(time.time() - t0, 4),
                "stop": stop,
                "pc": regs["pc"],
                "pc_desc": describe_addr(regs["pc"]),
                "lr": regs["lr"],
                "sp": regs["sp"],
                "r0": regs["r0"],
                "r1": regs["r1"],
                "r2": regs["r2"],
                "backtrace": bt,
            }
            f.write(json.dumps(rec, ensure_ascii=False) + "\n")
            f.flush()
            key = (regs["pc"], regs["lr"])
            seen[key] = seen.get(key, 0) + 1
            if seen[key] == 1:
                print(
                    f"  {rec['t']:7.3f}s pc={regs['pc']:08X} "
                    f"({rec['pc_desc']}) lr={regs['lr']:08X}"
                )
            reply = c.continue_()
    c.interrupt()
    c.clear_watch(addr, size, mode)
    print(f"\ndistinct (pc,lr) pairs: {len(seen)}")
    for (pc, lr), n in sorted(seen.items(), key=lambda kv: -kv[1])[:20]:
        print(f"  x{n:<6} pc={pc:08X} ({describe_addr(pc)}) lr={lr:08X}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("command", choices=("info", "read", "regs", "watch", "trace"))
    ap.add_argument("--addr")
    ap.add_argument("--len")
    ap.add_argument("--size", default="4")
    ap.add_argument("--mode", default="read", choices=("read", "write", "access"))
    ap.add_argument("--max-hits", type=int, default=5)
    ap.add_argument("--seconds", type=float, default=15.0)
    ap.add_argument("--host", default=HOST)
    ap.add_argument("--port", type=int, default=PORT)
    args = ap.parse_args()

    try:
        c = GdbClient(args.host, args.port)
    except OSError as exc:
        raise SystemExit(
            f"cannot connect to {args.host}:{args.port} ({exc}).\n"
            "Enable Debugging > Enable GDB Stub in yuzu and relaunch the game."
        )
    try:
        fn = {
            "info": cmd_info,
            "read": cmd_read,
            "regs": cmd_regs,
            "watch": cmd_watch,
            "trace": cmd_trace,
        }[args.command]
        if args.command in ("read", "regs", "watch", "trace"):
            print("firmware/app stop state:", args.command == "regs")
        fn(c, args)
    finally:
        c.close()


if __name__ == "__main__":
    main()
