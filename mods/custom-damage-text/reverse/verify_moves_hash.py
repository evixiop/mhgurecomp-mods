#!/usr/bin/env python3
"""用 Unicorn 模拟插件查表函数 plugin+0x550, 验证招式键 = FNV-1a 64。

0x550(obj, use_cn) 先对 obj 的一段固定偏移做 64 位哈希, 再对 .data 0xD0D0 的
362 条记录(按 64 位键升序)做二分查找。本脚本在第一次比较处(plugin+0x770)
截获算得的键 (r0:r3), 并用 Python 复算候选算法, 输出比对结果。

用法: python verify_moves_hash.py
"""
from __future__ import annotations

import os
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
DEPS = HERE.parent / '.test-deps'
if hasattr(os, 'add_dll_directory') and (DEPS / 'unicorn' / 'lib').is_dir():
    os.add_dll_directory(str(DEPS / 'unicorn' / 'lib'))
sys.path.insert(0, str(DEPS))

import unicorn
from unicorn import Uc, UC_ARCH_ARM, UC_MODE_ARM, UC_MODE_LITTLE_ENDIAN, UcError
from unicorn.arm_const import UC_ARM_REG_LR, UC_ARM_REG_R0, UC_ARM_REG_R1, UC_ARM_REG_R3, UC_ARM_REG_SP

ROOT = HERE.parent
NRO = ROOT / 'original' / 'damage_text_original.nro'

FNV_OFFSET_BASIS = 0xCBF29CE484222325
FNV_PRIME = 0x100000001B3
MASK64 = (1 << 64) - 1

# 0x550 读取的字节序列(按指令顺序, 小端): (偏移, 字节数)
FIELD_SEQUENCE = (
    (0x6C, 1), (0x57, 1),
    (0x9C, 2), (0xA6, 2), (0xA8, 2), (0x40, 2), (0x52, 2),
    (0x94, 4), (0x98, 4),
)

LOOKUP_FN = 0x550
CAPTURE_PC = 0x770  # 第一次 subs/sbcs 比较, 此处 r3=键低 32, r0=键高 32
SENTINEL_LR = 0x30FF0


def fnv1a64(data: bytes) -> int:
    h = FNV_OFFSET_BASIS
    for b in data:
        h = ((h ^ b) * FNV_PRIME) & MASK64
    return h


def fnv1_64(data: bytes) -> int:
    h = FNV_OFFSET_BASIS
    for b in data:
        h = ((h * FNV_PRIME) & MASK64) ^ b
    return h


def seq_bytes(obj: bytes, sequence=FIELD_SEQUENCE) -> bytes:
    out = bytearray()
    for offset, size in sequence:
        out += obj[offset:offset + size]
    return bytes(out)


def emulate_key(nro: bytes, obj: bytes) -> int | None:
    mu = Uc(UC_ARCH_ARM, UC_MODE_ARM | UC_MODE_LITTLE_ENDIAN)
    mu.mem_map(0, 0x10000)
    mu.mem_write(0, nro)
    mu.mem_map(0x20000, 0x1000)  # 伪对象
    mu.mem_write(0x20000, obj)
    mu.mem_map(0x30000, 0x1000)  # 栈
    mu.reg_write(UC_ARM_REG_SP, 0x30F00)
    mu.reg_write(UC_ARM_REG_LR, SENTINEL_LR)
    mu.reg_write(UC_ARM_REG_R0, 0x20000)
    mu.reg_write(UC_ARM_REG_R1, 0)  # use_cn = 0

    captured: dict[str, int] = {}

    def on_code(mu: Uc, address: int, size: int, user) -> None:
        captured['r0'] = mu.reg_read(UC_ARM_REG_R0)
        captured['r3'] = mu.reg_read(UC_ARM_REG_R3)
        mu.emu_stop()

    mu.hook_add(unicorn.UC_HOOK_CODE, on_code, begin=CAPTURE_PC, end=CAPTURE_PC)
    try:
        mu.emu_start(LOOKUP_FN, SENTINEL_LR, count=200_000)
    except UcError as exc:
        print(f'  [emu] 运行出错: {exc}')
        return None
    if 'r0' not in captured:
        print('  [emu] 未到达捕获点(函数提前退出?)')
        return None
    return (captured['r0'] << 32) | captured['r3']


def main() -> None:
    nro = NRO.read_bytes()
    ok = True
    for seed in (0x11, 0x5A, 0xE7):
        obj = bytes(((i * 7 + seed) ^ (i >> 3)) & 0xFF for i in range(0x200))
        key = emulate_key(nro, obj)
        if key is None:
            ok = False
            print(f'seed={seed:#04x}: 模拟失败')
            continue
        seq = seq_bytes(obj)
        expected = fnv1a64(seq)
        control = fnv1_64(seq)
        ok &= expected == key
        print(
            f'seed={seed:#04x}: emu={key:#018x} | FNV-1a64={expected:#018x} match={expected == key}'
            f' | FNV-1(对照) match={control == key}'
        )
        print(f'  字节序列({len(seq)}B): {seq.hex()}')
    print('==> 结论:', '通过: 查表键 = FNV-1a 64(按 FIELD_SEQUENCE 顺序, 小端)' if ok else '不通过: 需进一步分析')


if __name__ == '__main__':
    main()
