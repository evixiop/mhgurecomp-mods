"""找引用 table 类名字符串(pc 相对 add / ldr 字面量)的代码位置。"""
import struct

from mhgu.image import main_image

IMG = main_image()
LO, HI = 0x1557EF0, 0x1558160


def main() -> None:
    for offset in range(0, len(IMG) - 4, 4):
        (word,) = struct.unpack_from("<I", IMG, offset)
        # add Rd, pc, #imm  (0xE28F0000)
        if (word & 0xFFFFF000) == 0xE28F0000:
            target = offset + 8 + (word & 0xFFF)
            if LO <= target <= HI:
                print(f"{offset:08X}  add r{(word >> 12) & 0xF}, pc, #{word & 0xFFF:#x} -> {target:08X}")
        # ldr  Rd, [pc, #imm]  (0xE59F0000)
        elif (word & 0xFFFFF000) == 0xE59F0000:
            slot = offset + 8 + (word & 0xFFF)
            if slot + 4 > len(IMG):
                continue
            (value,) = struct.unpack_from("<I", IMG, slot)
            if LO <= value <= HI:
                print(f"{offset:08X}  ldr r{(word >> 12) & 0xF}, [pc, #{word & 0xFFF:#x}] -> {value:08X}")


if __name__ == "__main__":
    main()
