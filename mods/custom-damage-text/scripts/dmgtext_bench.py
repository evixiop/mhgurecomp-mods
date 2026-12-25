#!/usr/bin/env python3
"""Offline cost model: synthetic combat through a plugin NRO, its ImGui calls through Forge's real ImGui.

The plugin runs under the Unicorn harness (dmgtext_emu.py), which records every CalcTextSizeA and
AddText call.  Those calls are then replayed frame by frame on the actual ImGui build inside Forge's
`subsdk9`, also under Unicorn, so the numbers include glyph rasterization, atlas repacks and vertex
generation exactly as that build performs them.  See docs/PERFORMANCE.md for what they do and do
not mean; in short, they count ARM instructions, not time on a Switch.

    python scripts/dmgtext_bench.py --loader <forge>/exefs/subsdk9
    python scripts/dmgtext_bench.py --loader <subsdk9> --nro old.nro --hits-per-s 12 --players 4
    python scripts/dmgtext_bench.py --nro new.nro                      # plugin-side numbers only
    python scripts/dmgtext_bench.py --loader <subsdk9> --shot out.png --shot-at 1.0

Needs the extracted game data for the attack records (MHGU_EXTRACTED).
"""
from __future__ import annotations

import argparse
import collections
import json
import math
import os
import random
import statistics
import struct
import sys
from pathlib import Path

import lz4.block

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'scripts'))

import dmgtext_actions as actions  # noqa: E402
import dmgtext_emu as fe  # noqa: E402
from unicorn import (UC_ARCH_ARM, UC_HOOK_BLOCK, UC_HOOK_CODE, UC_HOOK_MEM_INVALID,  # noqa: E402
                     UC_MODE_ARM, UC_PROT_ALL, Uc, UcError)
from unicorn import arm_const as A  # noqa: E402
from unicorn.arm_const import UC_CPU_ARM_MAX  # noqa: E402

APP = 'app:/nativeNX/dmgtext/'
RUNTIME = ROOT / 'release/Custom-Damage-Text/romfs/nativeNX/dmgtext'
# 菜单控件 ID(`###` 之后, 见 plugin/src/text.rs; 模拟器按 ID 匹配, 与菜单语言无关)。
OUTLINE_LABELS = {0: 'custom_damage_text_outline_none', 1: 'custom_damage_text_outline_thin',
                  2: 'custom_damage_text_outline_thick'}

BASE = 0x10000000
STUB = 0x07000000
STUB_SIZE = 0x40000
RETURN = STUB + STUB_SIZE - 0x10
STACK_TOP = 0x06100000
STACK_SIZE = 0x400000
HEAP = 0x20000000
HEAP_SIZE = 0x10000000
BX_LR = 0xE12FFF1E

# ImGui 1.92.8, 32-bit field offsets (see mhgu-forge-sys imgui_bindings.rs).
IO_BACKEND_FLAGS, IO_DISPLAY_SIZE, IO_DELTA_TIME, IO_FONTS = 0x04, 0x08, 0x18, 0x2C
RENDERER_HAS_VTX_OFFSET, RENDERER_HAS_TEXTURES = 8, 16
ATLAS_TEX_DATA, ATLAS_TEX_LIST = 0x30, 0x34
TEX_STATUS, TEX_ID, TEX_SIZE, TEX_PIXELS, TEX_UPDATES, TEX_UNUSED_FRAMES = 0x04, 0x10, 0x1C, 0x28, 0x3C, 0x48
TEX_OK, TEX_DESTROYED, TEX_WANT_CREATE, TEX_WANT_UPDATES, TEX_WANT_DESTROY = 0, 1, 2, 3, 4
DRAW_LIST_VTX = 24
VERT_SIZE = 20


def align(value: int, unit: int = 0x1000) -> int:
    return (value + unit - 1) & ~(unit - 1)


def f32(value: float) -> int:
    return struct.unpack('<I', struct.pack('<f', value))[0]


def as_f32(bits: int) -> float:
    return struct.unpack('<f', struct.pack('<I', bits & 0xFFFFFFFF))[0]


class ForgeImGui:
    """Forge's `subsdk9` under Unicorn, with just enough libc to run ImGui."""

    def __init__(self, path: Path):
        image = Path(path).read_bytes()
        if image[:4] != b'NSO0':
            raise SystemExit(f'{path}: not an NSO')
        flags = struct.unpack_from('<I', image, 0xC)[0]
        segments = [struct.unpack_from('<III', image, 0x10 + i * 0x10) for i in range(3)]
        sizes = struct.unpack_from('<III', image, 0x60)
        bss = struct.unpack_from('<I', image, 0x3C)[0]
        top = max(address + size for _, address, size in segments) + bss
        self.uc = uc = Uc(UC_ARCH_ARM, UC_MODE_ARM)
        uc.ctl_set_cpu_model(UC_CPU_ARM_MAX)
        uc.mem_map(BASE, align(top) + 0x10000, UC_PROT_ALL)
        for i, (offset, address, size) in enumerate(segments):
            raw = image[offset:offset + sizes[i]]
            if flags >> i & 1:
                raw = lz4.block.decompress(raw, uncompressed_size=size)
            uc.mem_write(BASE + address, raw)
        uc.mem_map(STUB, STUB_SIZE, UC_PROT_ALL)
        uc.mem_write(STUB, struct.pack('<I', BX_LR) * (STUB_SIZE // 4))
        uc.mem_map(STACK_TOP - STACK_SIZE, STACK_SIZE, UC_PROT_ALL)
        uc.mem_map(HEAP, HEAP_SIZE, UC_PROT_ALL)
        uc.reg_write(A.UC_ARM_REG_C1_C0_2, uc.reg_read(A.UC_ARM_REG_C1_C0_2) | (0xF << 20))
        uc.reg_write(A.UC_ARM_REG_FPEXC, 0x40000000)
        self.bump = HEAP
        self.free_lists: dict[int, list[int]] = collections.defaultdict(list)
        self.block_size: dict[int, int] = {}
        self.live = self.live_peak = 0
        self.stubs: dict[str, int] = {}
        self.names: dict[int, str] = {}
        self.stub_next = STUB
        self.symbols: dict[str, int] = {}
        self.instructions = 0
        self.last_cost = 0
        self.fault: str | None = None
        self._link()
        uc.hook_add(UC_HOOK_CODE, self._on_stub, begin=STUB, end=STUB + STUB_SIZE - 1)
        uc.hook_add(UC_HOOK_BLOCK, self._on_block)
        uc.hook_add(UC_HOOK_MEM_INVALID, self._on_invalid)

    # -- memory ----------------------------------------------------------------
    def read(self, address: int, size: int) -> bytes:
        return bytes(self.uc.mem_read(address, size))

    def read_u32(self, address: int) -> int:
        return struct.unpack('<I', self.read(address, 4))[0]

    def write_u32(self, address: int, value: int) -> None:
        self.uc.mem_write(address, struct.pack('<I', value & 0xFFFFFFFF))

    def write_f32(self, address: int, value: float) -> None:
        self.uc.mem_write(address, struct.pack('<f', value))

    def cstr(self, address: int) -> bytes:
        out = bytearray()
        while (byte := self.read(address + len(out), 1)) != b'\0':
            out += byte
        return bytes(out)

    def alloc(self, size: int, data: bytes | None = None) -> int:
        address = self.bump
        self.bump = align(self.bump + max(size, 1), 16)
        if data:
            self.uc.mem_write(address, data)
        return address

    def malloc(self, size: int) -> int:
        size = align(max(size, 1), 16)
        pool = self.free_lists[size]
        pointer = pool.pop() if pool else self.alloc(size)
        self.block_size[pointer] = size
        self.live += size
        self.live_peak = max(self.live_peak, self.live)
        return pointer

    def free(self, pointer: int) -> None:
        size = self.block_size.pop(pointer, 0)
        if size:
            self.free_lists[size].append(pointer)
            self.live -= size

    # -- loading ---------------------------------------------------------------
    def stub(self, name: str) -> int:
        if name not in self.stubs:
            self.stubs[name] = self.stub_next
            self.names[self.stub_next] = name
            self.stub_next += 4
        return self.stubs[name]

    def _link(self) -> None:
        mod = self.read_u32(BASE + 4)
        if self.read(BASE + mod, 4) != b'MOD0':
            raise SystemExit('no MOD0 header')
        cursor = BASE + mod + struct.unpack('<i', self.read(BASE + mod + 4, 4))[0]
        tags = {}
        while True:
            tag, value = struct.unpack('<II', self.read(cursor, 8))
            cursor += 8
            if tag == 0:
                break
            tags[tag] = value
        symtab, strtab = BASE + tags[6], BASE + tags[5]
        symbols = []
        for index in range(self.read_u32(BASE + tags[4] + 4)):
            name, value, _size, _info, _other, section = struct.unpack('<IIIBBH', self.read(symtab + 16 * index, 16))
            text = self.cstr(strtab + name).decode()
            symbols.append((text, value, section))
            if text and section:
                self.symbols[text] = BASE + value

        def apply(table: int, size: int) -> None:
            for offset in range(0, size, 8):
                target, info = struct.unpack('<II', self.read(BASE + table + offset, 8))
                kind, index = info & 0xFF, info >> 8
                target += BASE
                if kind == 23:  # R_ARM_RELATIVE
                    self.write_u32(target, self.read_u32(target) + BASE)
                    continue
                name, value, section = symbols[index]
                resolved = BASE + value if section else self.stub(name)
                if kind == 2:  # R_ARM_ABS32
                    resolved += self.read_u32(target)
                elif kind not in (21, 22):
                    raise SystemExit(f'unsupported relocation {kind}')
                self.write_u32(target, resolved)

        apply(tags[17], tags[18])
        if 23 in tags:
            apply(tags[23], tags[2])

    # -- execution -------------------------------------------------------------
    def _on_invalid(self, uc, access, address, size, value, _):
        self.fault = f'invalid access {access} at {address:#x} (pc={uc.reg_read(A.UC_ARM_REG_PC):#x})'
        return False

    def _on_block(self, uc, address, size, _):
        self.instructions += size // 4

    def _on_stub(self, uc, address, size, _):
        if address == RETURN:
            return
        name = self.names.get(address)
        if name is None:
            return
        handler = getattr(self, f'_imp_{name}', None)
        if handler is None:
            self.fault = f'unhandled import {name}'
            uc.emu_stop()
            return
        result = handler()
        if result is not None:
            uc.reg_write(A.UC_ARM_REG_R0, result & 0xFFFFFFFF)

    def args(self, count: int) -> list[int]:
        registers = [self.uc.reg_read(getattr(A, f'UC_ARM_REG_R{i}')) for i in range(min(count, 4))]
        sp = self.uc.reg_read(A.UC_ARM_REG_SP)
        return registers + [self.read_u32(sp + 4 * i) for i in range(max(0, count - 4))]

    def call(self, name: str, *args: int) -> int:
        uc = self.uc
        sp = (STACK_TOP - 0x100 - 4 * max(0, len(args) - 4)) & ~7
        for index, value in enumerate(args[4:]):
            self.write_u32(sp + 4 * index, value)
        for index, value in enumerate(args[:4]):
            uc.reg_write(getattr(A, f'UC_ARM_REG_R{index}'), value & 0xFFFFFFFF)
        uc.reg_write(A.UC_ARM_REG_SP, sp)
        uc.reg_write(A.UC_ARM_REG_LR, RETURN)
        start = self.instructions
        self.fault = None
        try:
            uc.emu_start(self.symbols[name], RETURN, count=3_000_000_000)
        except UcError as exc:
            raise SystemExit(f'{name}: {exc}; {self.fault}') from None
        if self.fault:
            raise SystemExit(f'{name}: {self.fault}')
        self.last_cost = self.instructions - start
        return uc.reg_read(A.UC_ARM_REG_R0)

    # -- imports ImGui reaches --------------------------------------------------
    def _imp_cb_alloc(self):
        return self.malloc(self.args(1)[0])

    def _imp_cb_free(self):
        self.free(self.args(1)[0])

    _imp_malloc = _imp_cb_alloc
    _imp_free = _imp_cb_free

    def _imp_calloc(self):
        count, size = self.args(2)
        pointer = self.malloc(count * size)
        self.uc.mem_write(pointer, bytes(count * size))
        return pointer

    def _imp_memcpy(self):
        dst, src, size = self.args(3)
        if size:
            self.uc.mem_write(dst, self.read(src, size))
        self.instructions += size // 4  # a word-at-a-time copy, roughly
        return dst

    _imp_memmove = _imp_memcpy

    def _imp_memset(self):
        dst, value, size = self.args(3)
        if size:
            self.uc.mem_write(dst, bytes([value & 0xFF]) * size)
        self.instructions += size // 4
        return dst

    def _compare(self, left: bytes, right: bytes) -> int:
        return 0 if left == right else (-1 if left < right else 1)

    def _imp_memcmp(self):
        a, b, size = self.args(3)
        return self._compare(self.read(a, size), self.read(b, size))

    def _imp_strcmp(self):
        a, b = self.args(2)
        return self._compare(self.cstr(a), self.cstr(b))

    def _imp_strncmp(self):
        a, b, size = self.args(3)
        return self._compare(self.cstr(a)[:size], self.cstr(b)[:size])

    def _imp_strlen(self):
        return len(self.cstr(self.args(1)[0]))

    def _imp_memchr(self):
        pointer, value, size = self.args(3)
        index = self.read(pointer, size).find(bytes([value & 0xFF]))
        return pointer + index if index >= 0 else 0

    def _imp_strchr(self):
        pointer, value = self.args(2)
        index = self.cstr(pointer).find(bytes([value & 0xFF]))
        return pointer + index if index >= 0 else 0

    def _imp_strrchr(self):
        pointer, value = self.args(2)
        index = self.cstr(pointer).rfind(bytes([value & 0xFF]))
        return pointer + index if index >= 0 else 0

    def _imp_strstr(self):
        pointer, needle = self.args(2)
        index = self.cstr(pointer).find(self.cstr(needle))
        return pointer + index if index >= 0 else 0

    def _imp_strncpy(self):
        dst, src, size = self.args(3)
        self.uc.mem_write(dst, self.cstr(src)[:size].ljust(size, b'\0'))
        return dst

    def _imp_vsnprintf(self):  # only window names and debug text; their content does not matter here
        dst, size = self.args(2)
        if size:
            self.uc.mem_write(dst, b'\0')
        return 0

    _imp_snprintf = _imp_vsnprintf

    def _imp_toupper(self):
        value = self.args(1)[0]
        return value - 32 if 97 <= value <= 122 else value

    def _imp_qsort(self):
        count = self.args(2)[1]
        if count > 1:
            self.fault = f'qsort of {count} items is not implemented'
            self.uc.emu_stop()

    def _imp___assert_fail(self):
        expression, file_name, line = self.args(3)
        self.fault = f'assert {self.cstr(expression)!r} at {self.cstr(file_name)!r}:{line}'
        self.uc.emu_stop()

    def _imp_abort(self):
        self.fault = 'abort()'
        self.uc.emu_stop()

    def _imp___aeabi_fmul(self):
        a, b = self.args(2)
        return f32(as_f32(a) * as_f32(b))

    def _imp___aeabi_fdiv(self):
        a, b = self.args(2)
        divisor = as_f32(b)
        return f32(as_f32(a) / divisor if divisor else math.inf)

    def _imp___aeabi_f2iz(self):
        return int(as_f32(self.args(1)[0])) & 0xFFFFFFFF

    def _imp___aeabi_fcmpun(self):
        a, b = self.args(2)
        return int(math.isnan(as_f32(a)) or math.isnan(as_f32(b)))

    def _imp_fopen(self):  # imgui.ini: behave as if it does not exist
        return 0

    def _imp_getenv(self):
        return 0

    def _imp___sync_synchronize(self):
        return None


class Replay:
    """One ImGui context with the plugin's fonts, driven a frame at a time."""

    def __init__(self, loader: Path, width: int, height: int):
        self.vm = vm = ForgeImGui(loader)
        vm.call('igSetAllocatorFunctions', vm.stub('cb_alloc'), vm.stub('cb_free'), 0)
        vm.call('igSetCurrentContext', vm.call('igCreateContext', 0))
        io = vm.call('igGetIO_Nil')
        self.atlas = vm.read_u32(io + IO_FONTS)
        vm.write_u32(io + IO_BACKEND_FLAGS,
                     vm.read_u32(io + IO_BACKEND_FLAGS) | RENDERER_HAS_VTX_OFFSET | RENDERER_HAS_TEXTURES)
        vm.write_f32(io + IO_DISPLAY_SIZE, float(width))
        vm.write_f32(io + IO_DISPLAY_SIZE + 4, float(height))
        vm.write_f32(io + IO_DELTA_TIME, 1 / 60)
        self.fonts = {}
        for name in ('dmgtext-num.ttf', 'dmgtext-name.ttf'):
            data = (ROOT / 'plugin/assets' / name).read_bytes()
            self.fonts[name] = vm.call('ImFontAtlas_AddFontFromMemoryTTF', self.atlas, vm.alloc(len(data), data),
                                       len(data), 0, 0, 0)
        self.strings: dict[str, tuple[int, int]] = {}
        self.out = vm.alloc(8)
        self.upload_bytes = 0
        self.texture_creates = 0
        self.begin_frame()
        self.end_frame()

    def text(self, text: str) -> tuple[int, int]:
        if text not in self.strings:
            raw = text.encode('utf-8')
            pointer = self.vm.alloc(len(raw) + 1, raw + b'\0')
            self.strings[text] = (pointer, pointer + len(raw))
        return self.strings[text]

    def begin_frame(self) -> None:
        self.vm.call('igNewFrame')
        self.draw_list = self.vm.call('igGetBackgroundDrawList_Nil')

    def end_frame(self) -> None:
        self.vm.call('igRender')
        self._renderer_backend()

    def _renderer_backend(self) -> None:
        """What a renderer backend does with the texture requests once a frame has been rendered."""
        vm = self.vm
        count, _capacity, data = struct.unpack('<iiI', vm.read(self.atlas + ATLAS_TEX_LIST, 12))
        for index in range(count):
            texture = vm.read_u32(data + index * 4)
            status = vm.read_u32(texture + TEX_STATUS)
            width, height, depth = struct.unpack('<iii', vm.read(texture + TEX_SIZE, 12))
            if status == TEX_WANT_CREATE:
                vm.uc.mem_write(texture + TEX_ID, struct.pack('<Q', 1))
                vm.write_u32(texture + TEX_STATUS, TEX_OK)
                self.texture_creates += 1
                self.upload_bytes += width * height * depth
            elif status == TEX_WANT_UPDATES:
                updates, _capacity, rects = struct.unpack('<iiI', vm.read(texture + TEX_UPDATES, 12))
                for rect in range(updates):
                    _x, _y, w, h = struct.unpack('<HHHH', vm.read(rects + rect * 8, 8))
                    self.upload_bytes += w * h * depth
                vm.write_u32(texture + TEX_STATUS, TEX_OK)
            elif status == TEX_WANT_DESTROY and vm.read_u32(texture + TEX_UNUSED_FRAMES) > 0:
                vm.uc.mem_write(texture + TEX_ID, struct.pack('<Q', 0))
                vm.write_u32(texture + TEX_STATUS, TEX_DESTROYED)

    def measure(self, font: str, size: float, text: str) -> int:
        begin, end = self.text(text)
        self.vm.call('ImFont_CalcTextSizeA', self.out, self.fonts[font], f32(size), f32(1e30), f32(0.0), begin, end, 0)
        return self.vm.last_cost

    def draw(self, call: dict) -> int:
        begin, end = self.text(call['text'])
        self.vm.call('ImDrawList_AddText_FontPtr', self.draw_list, self.fonts[call['font']], f32(call['px']),
                     f32(call['x']), f32(call['y']), call['color'], begin, end, 0, 0)
        return self.vm.last_cost

    def atlas_size(self) -> tuple[int, int, int]:
        texture = self.vm.read_u32(self.atlas + ATLAS_TEX_DATA)
        return struct.unpack('<iii', self.vm.read(texture + TEX_SIZE, 12))

    def screenshot(self, path: Path, width: int, height: int, background=(48, 62, 58)) -> None:
        """Rasterize the background draw list's text quads the way a bilinear GPU sampler would.

        Call between the frame's draws and end_frame(): ImGui rebuilds nothing until the next
        NewFrame, but a backend may not have consumed an atlas repack yet.
        """
        import numpy as np
        from PIL import Image

        vm = self.vm
        texture = vm.read_u32(self.atlas + ATLAS_TEX_DATA)
        tex_w, tex_h, depth = struct.unpack('<iii', vm.read(texture + TEX_SIZE, 12))
        if depth != 4:
            raise SystemExit(f'expected an RGBA32 atlas, got {depth} bytes per pixel')
        pixels = np.frombuffer(vm.read(vm.read_u32(texture + TEX_PIXELS), tex_w * tex_h * 4),
                               dtype=np.uint8).reshape(tex_h, tex_w, 4)
        coverage = pixels[:, :, 3].astype(np.float32) / 255.0
        canvas = np.empty((height, width, 3), dtype=np.float32)
        canvas[:] = background
        count, _capacity, data = struct.unpack('<iiI', vm.read(self.draw_list + DRAW_LIST_VTX, 12))
        vertices = vm.read(data, count * VERT_SIZE)
        for quad in range(0, count, 4):
            x0, y0, u0, v0, _ = struct.unpack_from('<ffffI', vertices, quad * VERT_SIZE)
            x1, y1, u1, v1, col = struct.unpack_from('<ffffI', vertices, (quad + 2) * VERT_SIZE)
            left, right = max(0, math.floor(x0)), min(width, math.ceil(x1))
            top, bottom = max(0, math.floor(y0)), min(height, math.ceil(y1))
            if left >= right or top >= bottom:
                continue
            xs = (np.arange(left, right) + 0.5 - x0) / (x1 - x0) * (u1 - u0) + u0
            ys = (np.arange(top, bottom) + 0.5 - y0) / (y1 - y0) * (v1 - v0) + v0
            sx, sy = xs * tex_w - 0.5, ys * tex_h - 0.5
            x_lo, y_lo = np.clip(np.floor(sx).astype(int), 0, tex_w - 1), np.clip(np.floor(sy).astype(int), 0, tex_h - 1)
            x_hi, y_hi = np.clip(x_lo + 1, 0, tex_w - 1), np.clip(y_lo + 1, 0, tex_h - 1)
            fx, fy = (sx - np.floor(sx))[None, :], (sy - np.floor(sy))[:, None]
            sampled = ((coverage[np.ix_(y_lo, x_lo)] * (1 - fx) + coverage[np.ix_(y_lo, x_hi)] * fx) * (1 - fy)
                       + (coverage[np.ix_(y_hi, x_lo)] * (1 - fx) + coverage[np.ix_(y_hi, x_hi)] * fx) * fy)
            alpha = sampled[:, :, None] * ((col >> 24) / 255.0)
            color = np.array([col & 0xFF, (col >> 8) & 0xFF, (col >> 16) & 0xFF], dtype=np.float32)
            region = canvas[top:bottom, left:right]
            region += (color - region) * alpha
        Image.fromarray(np.clip(canvas + 0.5, 0, 255).astype(np.uint8)).save(path)


def runtime_files() -> dict[str, bytes]:
    """What the plugin finds under app:/nativeNX/dmgtext/: both fonts and the shipped move_names.tsv."""
    files = {APP + 'dmgtext-num.ttf': b'font', APP + 'dmgtext-name.ttf': b'font'}
    table = RUNTIME / 'move_names.tsv'
    if table.is_file():
        files[APP + 'move_names.tsv'] = table.read_bytes()
    return files


def attack_records(weapons: set[str], seed: int, count: int) -> list[list[tuple[int, bytes]]]:
    """Hit-object slots `(offset, bytes)` for `count` distinct named attacks of the given weapons."""
    by_key = {}
    for row in actions.usable_rows(actions.build()):
        if row['weapon'] in weapons:
            by_key.setdefault(row['key'], row)
    rows = sorted(by_key.values(), key=lambda row: (row['weapon'], row['index']))
    random.Random(seed).shuffle(rows)
    picked = []
    for row in rows[:count]:
        data = (actions.HDP_DIR / f"pl_{row['weapon']}_hitdata.rHitDataPlayer").read_bytes()
        picked.append(actions.object_slots(data[16 + 56 * row['index']:16 + 56 * (row['index'] + 1)]))
    return picked


def run(args: argparse.Namespace) -> dict:
    emu = fe.Plugin(args.nro, files=runtime_files())
    emu.set_language(args.lang.encode())
    emu.set_display(float(args.width), float(args.height))
    emu.boot()
    if args.outline != 1:
        emu.menu(**{OUTLINE_LABELS[args.outline]: True})
    plugin_instructions = [0]

    def count_plugin(_uc, _address, size, _user):
        plugin_instructions[0] += size // 4

    # Only the plugin's own code: stubs standing in for Forge / ImGui / the game are not counted.
    emu.uc.hook_add(UC_HOOK_BLOCK, count_plugin, None, fe.PLUGIN, fe.PLUGIN + emu._plugin_size)
    view, proj = fe.translation(), fe.perspective(aspect=args.width / args.height)
    rect = (0, 0, args.width, args.height)

    attacks = attack_records(set(args.weapons.split(',')), args.seed, args.moves)
    weights = [1 / (rank + 1) for rank in range(len(attacks))]
    rng = random.Random(args.seed)
    replay = Replay(args.loader, args.width, args.height) if args.loader else None

    frame_costs, plugin_frame, plugin_hit, draw_counts, glyph_counts = [], [], [], [], []
    sizes, rasters = set(), set()
    frames = int(args.seconds * args.fps)
    pending = 0.0
    for frame in range(frames):
        emu.submit_camera(view, proj, rect)
        pending += args.hits_per_s / args.fps
        while pending >= 1.0:
            pending -= 1.0
            # Same draw order as before the 0.5.0 rewrite: attack, local, crit, hitzone, damage, position.
            slots = rng.choices(attacks, weights)[0]
            local = rng.random() < 1 / args.players
            affinity = 2 if rng.random() < args.crit else 0
            hz, dmg = rng.choice((0.3, 0.45, 0.6)), rng.randint(args.min_dmg, args.max_dmg)
            position = (rng.uniform(-1.5, 1.5), rng.uniform(-0.8, 1.2), rng.uniform(3.5, 6.0))
            hit = emu.hit_object(owner=emu.players[0 if local else 1], affinity=affinity)
            for offset, blob in slots:
                emu.write(hit + offset, blob)
            emu.write(hit + 0x54, bytes([affinity]))  # the record slots must not decide the crit byte
            before = plugin_instructions[0]
            emu.strike(dmg, pos=position, hit=hit, hitzone=hz)
            plugin_hit.append(plugin_instructions[0] - before)
        draw_start, measure_start = len(emu.draws), len(emu.measures)
        before = plugin_instructions[0]
        emu.frame(1 / args.fps)
        plugin_frame.append(plugin_instructions[0] - before)
        draws, measures = emu.draws[draw_start:], emu.measures[measure_start:]
        draw_counts.append(len(draws))
        glyph_counts.append(sum(len(draw['text']) for draw in draws))
        for draw in draws:
            size = int(draw['px'] + 0.5)  # ImGui bakes glyphs per rounded size
            sizes.add((draw['font'], size))
            rasters.update((draw['font'], size, char) for char in draw['text'])
        if replay:
            replay.begin_frame()
            cost = sum(replay.measure(*call) for call in measures) + sum(replay.draw(draw) for draw in draws)
            if args.shot and frame == min(int(args.shot_at * args.fps), frames - 1):
                replay.screenshot(args.shot, args.width, args.height)
            replay.end_frame()
            frame_costs.append(cost)

    summary = {
        'nro': Path(args.nro).name,
        'outline': args.outline,
        'frames': frames,
        'hits': len(plugin_hit),
        'plugin_instructions_per_frame': round(statistics.mean(plugin_frame)),
        'plugin_instructions_per_hit': round(statistics.mean(plugin_hit)) if plugin_hit else 0,
        'addtext_calls_per_frame': round(statistics.mean(draw_counts), 1),
        'glyph_quads_per_frame': round(statistics.mean(glyph_counts), 1),
        'baked_font_sizes': len(sizes),
        'distinct_glyph_rasters': len(rasters),
    }
    if replay:
        ordered = sorted(frame_costs)
        summary.update({
            'imgui_instructions_per_frame_mean': round(statistics.mean(frame_costs)),
            'imgui_instructions_per_frame_p50': ordered[len(ordered) // 2],
            'imgui_instructions_per_frame_p99': ordered[int(len(ordered) * 0.99)],
            'imgui_instructions_per_frame_max': ordered[-1],
            'frames_over_2M_instructions': sum(cost > 2_000_000 for cost in frame_costs),
            'frames_over_5M_instructions': sum(cost > 5_000_000 for cost in frame_costs),
            'atlas_size': replay.atlas_size(),
            'atlas_texture_creates': replay.texture_creates,
            'atlas_upload_mb': round(replay.upload_bytes / 1e6, 2),
            'imgui_heap_peak_mb': round(replay.vm.live_peak / 1e6, 2),
        })
    return summary


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('--loader', type=Path, help="Forge's exefs/subsdk9; without it only plugin-side numbers")
    parser.add_argument('--nro', type=Path, default=ROOT / 'plugin/custom_damage_text.nro')
    parser.add_argument('--seconds', type=float, default=30)
    parser.add_argument('--fps', type=int, default=60)
    parser.add_argument('--hits-per-s', type=float, default=3)
    parser.add_argument('--players', type=int, default=1, help='1 in N hits comes from the local player')
    parser.add_argument('--crit', type=float, default=0.3)
    parser.add_argument('--moves', type=int, default=16, help='distinct attacks; hits follow 1/rank')
    parser.add_argument('--weapons', default='we07', help='comma-separated, e.g. we07,we11')
    parser.add_argument('--min-dmg', type=int, default=15)
    parser.add_argument('--max-dmg', type=int, default=420)
    parser.add_argument('--lang', default='zh-Hans')
    parser.add_argument('--width', type=int, default=1920)
    parser.add_argument('--height', type=int, default=1080)
    parser.add_argument('--seed', type=int, default=7)
    parser.add_argument('--outline', type=int, choices=(0, 1, 2), default=1,
                        help='menu outline: 0 none / 1 thin (default) / 2 thick')
    parser.add_argument('--shot', type=Path, help='also save one frame as a PNG (needs --loader)')
    parser.add_argument('--shot-at', type=float, default=1.0, help='time of that frame, in seconds')
    args = parser.parse_args()
    if not actions.HDP_DIR.is_dir():
        raise SystemExit(f'{actions.HDP_DIR} not found; set MHGU_EXTRACTED')
    if args.shot and not args.loader:
        raise SystemExit('--shot needs --loader')
    print(json.dumps(run(args), indent=2))


if __name__ == '__main__':
    main()
