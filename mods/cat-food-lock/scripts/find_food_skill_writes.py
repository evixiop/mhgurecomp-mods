"""在 main 镜像里找 `strb Rd, [Rn, #0xF0/0xF1/0xF2]`, 定位猫饭技能写入点。

ARM 指令编码: `strb Rd, [Rn, #imm12]` = 0xE5C00000 | (Rn<<16) | (Rd<<12) | imm12
"""
from mhgu.image import strb_imm, words

TARGETS = (0xF0, 0xF1, 0xF2)


def hits():
    for offset, word in words():
        decoded = strb_imm(word)
        if decoded and decoded[2] in TARGETS:
            rd, rn, imm = decoded
            yield offset, imm, rn, rd


if __name__ == "__main__":
    found = list(hits())
    print(f"{len(found)} hit(s)")
    for offset, imm, rn, rd in found:
        print(f"{offset:08X}  strb r{rd}, [r{rn}, #{imm:#x}]")
