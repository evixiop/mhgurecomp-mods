"""在厨房模块范围内找连续写入 +0x24/+0x25/+0x26 的指令(技能三元组)。"""
from mhgu.image import strb_imm, words

LO, HI = 0x1A0000, 0x1B0000


def strb_hits():
    for offset, word in words(lo=LO, hi=HI):
        decoded = strb_imm(word)
        if decoded and decoded[2] in (0x24, 0x25, 0x26, 0x27):
            rd, rn, imm = decoded
            yield offset, imm, rn, rd


if __name__ == "__main__":
    for offset, imm, rn, rd in strb_hits():
        print(f"{offset:08X}  strb r{rd}, [r{rn}, #{imm:#04x}]")
