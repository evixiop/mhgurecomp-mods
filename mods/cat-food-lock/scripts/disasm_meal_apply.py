"""反汇编 main+0x1A5D5C 附近, 找出吃饭时三个技能 ID 的来源。"""
from mhgu.image import print_disasm

BASE = 0x1A5D5C


if __name__ == "__main__":
    print_disasm(BASE, 0x1C0, thumb=False)
