"""main 模块内存镜像与 ARM(A32) 指令工具。

镜像是 `extracted/mhgu_1.4.0/nso/main/memory.bin`: 段间零填充, 文件偏移即模块相对偏移
(运行时地址 = main 加载基址 + 偏移)。代码是 AArch32 小端, 分析时注意 ARM / Thumb 模式。
"""

from __future__ import annotations

import struct
from functools import lru_cache
from typing import Iterator

from .paths import MAIN_IMAGE

# 段边界(模块相对偏移, 结束不含)。来自 nso/main/metadata.json。
SECTIONS = (
    ("text", 0x0, 0x13F1DEC),
    ("rodata", 0x13F2000, 0x172EDFA),
    ("data", 0x172F000, 0x1851A88),
    ("bss", 0x1851A88, 0x214DC50),
)
TEXT_END = SECTIONS[0][2]


@lru_cache(maxsize=1)
def main_image() -> bytes:
    """读取并缓存 main 内存镜像。"""
    if not MAIN_IMAGE.is_file():
        raise SystemExit(f"缺少 {MAIN_IMAGE}; 先运行 scripts/extract/extract_mhgu.py 解包。")
    return MAIN_IMAGE.read_bytes()


def section(offset: int) -> str:
    """偏移所在段名; 不在任何段内返回 "?"。"""
    for name, start, end in SECTIONS:
        if start <= offset < end:
            return name
    return "?"


def u32(image: bytes, offset: int) -> int:
    return struct.unpack_from("<I", image, offset)[0]


def words(image: bytes | None = None, lo: int = 0, hi: int | None = None) -> Iterator[tuple[int, int]]:
    """按 4 字节对齐遍历 `[lo, hi)`, 产出 (偏移, 小端 u32)。"""
    image = main_image() if image is None else image
    hi = len(image) if hi is None else min(hi, len(image))
    for offset in range(lo & ~3, hi - 3, 4):
        yield offset, struct.unpack_from("<I", image, offset)[0]


def branch_target(offset: int, word: int) -> int | None:
    """A32 `b` / `bl`(cond 任意)的目标偏移; 不是 B/BL 返回 None。"""
    if (word & 0x0E000000) != 0x0A000000 or (word >> 28) == 0xF:
        return None
    imm = word & 0xFFFFFF
    if imm & 0x800000:
        imm -= 0x1000000
    return (offset + 8 + imm * 4) & 0xFFFFFFFF


def is_bl(word: int) -> bool:
    """无条件 `bl`(0xEBxxxxxx)。"""
    return (word & 0xFF000000) == 0xEB000000


def strb_imm(word: int) -> tuple[int, int, int] | None:
    """`strb Rd, [Rn, #+imm12]` 返回 (rd, rn, imm); 否则 None。"""
    if (word & 0xFFF00000) != 0xE5C00000:
        return None
    return (word >> 12) & 0xF, (word >> 16) & 0xF, word & 0xFFF


def disassembler(thumb: bool = False, *, skipdata: bool = False):
    """capstone ARM 反汇编器(小端)。"""
    from capstone import CS_ARCH_ARM, CS_MODE_ARM, CS_MODE_LITTLE_ENDIAN, CS_MODE_THUMB, Cs

    md = Cs(CS_ARCH_ARM, (CS_MODE_THUMB if thumb else CS_MODE_ARM) | CS_MODE_LITTLE_ENDIAN)
    md.skipdata = skipdata
    return md


def disasm(start: int, length: int, *, thumb: bool = False, image: bytes | None = None):
    """反汇编 `[start, start+length)`, 返回 capstone 指令列表(地址 = 模块偏移)。"""
    image = main_image() if image is None else image
    return list(disassembler(thumb).disasm(image[start:start + length], start))


def print_disasm(start: int, length: int, *, thumb: bool = False, image: bytes | None = None) -> None:
    for insn in disasm(start, length, thumb=thumb, image=image):
        print(f"{insn.address:08X}  {insn.mnemonic:<8} {insn.op_str}")
