"""找 `x*3 + 0x24..0x26` 的写入(猫饭三技能槽填充点)。"""

from mhgu.image import disassembler, main_image

IMG = main_image()
md = disassembler()


def main() -> None:
    insns = list(md.disasm(IMG, 0))
    for index, insn in enumerate(insns[:-8]):
        if insn.mnemonic != "add" or "lsl #1" not in insn.op_str:
            continue
        # add rX, rY, rY, lsl #1  ->  registers[1] == registers[2]
        ops = [o.strip() for o in insn.op_str.split(",")]
        if len(ops) < 2:
            continue
        for follow in insns[index + 1 : index + 8]:
            if follow.mnemonic in ("strb", "ldrb") and any(
                follow.op_str.endswith(f"#{imm}") for imm in ("0x24", "0x25", "0x26")
            ):
                print(f"{insn.address:08X}  {insn.mnemonic} {insn.op_str}")
                print(f"        {follow.address:08X}  {follow.mnemonic} {follow.op_str}")
                break


if __name__ == "__main__":
    main()
