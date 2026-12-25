#!/usr/bin/env python3
"""Build the MHGU 1.4.0 quest-reset / no-save text cheats.

Output format: DMNT/Yuzu "text cheat" (Atmosphere dmnt:cheat and yuzu-4176).
Target: main Build ID FB08F1D20FD1204F (v1.4.0), ARM32.

Two entries are produced:

  * Quest reset (L+R+Right) -- rewrite the in-quest state that the original
    DeepDuckFantasy "reset current quest" entry wrote, then neutralize the two
    BLs at main+0x38BB20 / main+0x38BB2C so the Felyne meal survives the
    restart. The original instructions are put back on every tick where no
    reset is in flight (quest+0xD68 == 0), and only when the running image
    actually differs, so an idle tick performs no code write at all (no JIT
    cache invalidation 12 times a second).
  * No save (L+R+Minus / L+R+Plus) -- replace the import thunk of
    nn::fs::CommitSaveData at main+0x13F0DB4 with "mov r0, #0 ; bx lr", so the
    game keeps running as if the save succeeded while nothing is committed.
    L+R+Plus writes the three original thunk words back.

Usage:
    python mods/quest-reset/scripts/build_quest_reset.py            # write the workspace file
    python mods/quest-reset/scripts/build_quest_reset.py --check    # verify the file matches
"""

from __future__ import annotations

import sys

from mhgu.paths import CHEAT_FILE, ROOT, mod_dir

MOD_NAME = "Quest-Reset"
# 不再随 release/ 发布: 插件(plugin/)取代了这两条金手指, 两者同时装会重复触发 L+R+Right、
# 抢同一组代码字。这里只保留为参考实现与离线 VM 测试的对象。
OUTPUT = mod_dir("quest-reset") / "legacy" / "cheats" / CHEAT_FILE

MAIN = 0  # MemoryAccessType::MainNso (module-relative address)

QUEST = 0x0188AE38          # global pointer: in-quest state object
DEPART = 0x0188AD90         # global pointer: departure/session object
FLOW = 0x01838BE0           # global pointer-to-pointer: game flow object
TIMER_HOLDER = 0x02126498   # global pointer: *(+0x3830)+0xBC = abandon wait timer (stage 1)
STAGE2_OBJECT = 0x018979F0  # global pointer: +0x1E0 / +0x1E4 / +0x384 (stage 2)

HOOK_A = 0x0038BB20     # BL that clears the object window at +0x20
HOOK_B = 0x0038BB2C     # BL that clears the object window at +0x30
HOOK_A_WORD = 0xEB051152
HOOK_B_WORD = 0xEB05114F
ARM_NOP = 0xE1A00000
MEAL_CLEAR = 0x004D0070       # 12-byte clear helper both hooks call
MEAL_ACCESSOR_A = 0x004D31AC  # r0 += 0x1C, called right before HOOK_A
MEAL_ACCESSOR_B = 0x004D31BC  # r0 += 0x2C, called right before HOOK_B

PLT_FIRST = 0x013EFD58   # first 12-byte import thunk of main
COMMIT = 0x013F0DB4      # thunk of nn::fs::CommitSaveData(const char*), PLT index 349
COMMIT_GOT = 0x01838580  # GOT slot the thunk jumps through
COMMIT_WORDS = (0xE28FC604, 0xE28CCA47, 0xE5BCF7C4)
COMMIT_PATCH = (0xE3A00000, 0xE12FFF1E, ARM_NOP)  # mov r0,#0 ; bx lr ; nop

# Note: main+0x27745C turned out NOT to be the save dialog (with all four of
# its call sites replaced by nops the page still appears), so this file no
# longer touches it. See README "The Save Your Game Progress? Page".

COND = {"GT": 1, "GE": 2, "LT": 3, "LE": 4, "EQ": 5, "NE": 6}
ADD = 0
IMM, REG_REL = 2, 2
STATIC_VALUE = 4

KEY_RESET = 0x40C0      # L + R + D-pad Right
KEY_SAVE_ON = 0x08C0    # L + R + Minus
KEY_SAVE_OFF = 0x04C0   # L + R + Plus


def vm_int(width: int, value: int) -> list[int]:
    if width == 8:
        return [(value >> 32) & 0xFFFFFFFF, value & 0xFFFFFFFF]
    return [value & 0xFFFFFFFF]


def store_static(width: int, address: int, value: int, mem_type: int = MAIN, reg: int = 0) -> list[int]:
    """0TMR00AA AAAAAAAA YYYYYYYY (YYYYYYYY)."""
    return [(width << 24) | (mem_type << 20) | (reg << 16) | ((address >> 32) & 0xFF),
            address & 0xFFFFFFFF] + vm_int(width, value)


def if_memory(width: int, cond: str, address: int, value: int, mem_type: int = MAIN) -> list[int]:
    """1TMC00AA AAAAAAAA YYYYYYYY (YYYYYYYY)."""
    return [(1 << 28) | (width << 24) | (mem_type << 20) | (COND[cond] << 16) | ((address >> 32) & 0xFF),
            address & 0xFFFFFFFF] + vm_int(width, value)


def endif() -> list[int]:
    return [0x20000000]


def endifs(count: int) -> list[int]:
    """Close `count` nested conditional blocks."""
    return endif() * count


def load_reg(value: int, reg: int) -> list[int]:
    """400R0000 VVVVVVVV VVVVVVVV."""
    return [(4 << 28) | (reg << 16), (value >> 32) & 0xFFFFFFFF, value & 0xFFFFFFFF]


def load_mem(width: int, reg: int, address: int, from_reg: bool = False, mem_type: int = MAIN) -> list[int]:
    """5TMRI0AA AAAAAAAA."""
    return [(5 << 28) | (width << 24) | (mem_type << 20) | (reg << 16) | (int(from_reg) << 12),
            address & 0xFFFFFFFF]


def store_reg_static(width: int, reg: int, value: int) -> list[int]:
    """6T0RIor0 VVVVVVVV VVVVVVVV."""
    return [(6 << 28) | (width << 24) | (reg << 16), (value >> 32) & 0xFFFFFFFF, value & 0xFFFFFFFF]


def keypress(mask: int) -> list[int]:
    """8kkkkkkk."""
    return [(8 << 28) | (mask & 0x0FFFFFFF)]


def arith_reg_imm(width: int, dst: int, src: int, value: int, op: int = ADD) -> list[int]:
    """9TCRSIs0 VVVVVVVV (VVVVVVVV)."""
    return [(9 << 28) | (width << 24) | (op << 20) | (dst << 16) | (src << 12) | (1 << 8)] + vm_int(width, value)


def store_reg_offset(width: int, src: int, address_reg: int, offset: int) -> list[int]:
    """ATSRIOxa aaaaaaaa with O = immediate offset."""
    return [(10 << 28) | (width << 24) | (src << 20) | (address_reg << 16) | (IMM << 8) | ((offset >> 32) & 0xF),
            offset & 0xFFFFFFFF]


def if_reg_memory(width: int, cond: str, value_reg: int, address_reg: int, offset: int) -> list[int]:
    """C0TcS2Ra aaaaaaaa -- register versus [address_reg + offset]."""
    return [(0xC0 << 24) | (width << 20) | (COND[cond] << 16) | (value_reg << 12) | (REG_REL << 8) |
            (address_reg << 4) | ((offset >> 32) & 0xF), offset & 0xFFFFFFFF]


def if_reg_value(width: int, cond: str, value_reg: int, value: int) -> list[int]:
    """C0TcS4## VVVVVVVV (VVVVVVVV) -- register versus immediate."""
    return [(0xC0 << 24) | (width << 20) | (COND[cond] << 16) | (value_reg << 12) | (STATIC_VALUE << 8)] + \
        vm_int(width, value)


def restore_hook(address: int, original: int) -> list[int]:
    """Write the original instruction back only if the running image differs."""
    return if_memory(4, "NE", address, original) + store_static(4, address, original) + endif()


def add_reg(width: int, reg: int, value: int) -> list[int]:
    """7T0RC000 VVVVVVVV -- register += immediate."""
    return [(7 << 28) | (width << 24) | (reg << 16) | (ADD << 12), value & 0xFFFFFFFF]


def quest_reset_entry() -> list[int]:
    """Faithful port of the DeepDuckFantasy entry: a three-tick state machine.

    Stage 0 restores the two meal-table clears whenever no reset is in flight
    (`quest+0xD68 == 0`) and, on the chord, converts the current quest into a
    "restart" request. Unlike the original, the restore is conditional on the
    word actually being patched: the game-visible behaviour is identical, but
    idle ticks no longer rewrite (and invalidate) the two code words.

    Stages 1 and 2 are top-level siblings, not nested inside stage 0: they run
    on every tick and carry the request through the game's own abandon/return
    sequence. Stage 1 fires once the game reaches `departure+0x4C == 4` and
    clears the 16-bit wait timer that gates the animation; stage 2 fires after
    the departure object goes idle again and marks the quest finished
    (`quest+0x1E0 = 4`), which is what makes the game re-issue the quest
    without the abandon sequence or the save prompt.
    """
    words: list[int] = []

    # -- stage 0a: put the meal clears back while nothing is in flight,
    #    writing only when the running image differs
    words += load_mem(4, 13, QUEST)                 # r13 = *quest
    words += load_reg(0, 14)
    words += if_reg_memory(4, "EQ", 14, 13, 0xD68)  # quest->D68 == 0
    words += restore_hook(HOOK_A, HOOK_A_WORD)
    words += restore_hook(HOOK_B, HOOK_B_WORD)
    words += endif()

    # -- stage 0b: the chord turns the quest into a restart request
    words += keypress(KEY_RESET)
    words += load_mem(4, 13, DEPART)                # r13 = *departure
    words += load_reg(1, 14)
    words += if_reg_memory(4, "EQ", 14, 13, 0x4C)   # departure->4C == 1
    words += load_reg(2, 14)
    words += if_reg_memory(1, "EQ", 14, 13, 0x50)   # departure->50 == 2
    words += load_reg(0, 14)
    words += if_reg_memory(1, "EQ", 14, 13, 0x51)   # departure->51 == 0
    words += load_mem(4, 12, QUEST)                 # r12 = *quest
    words += if_reg_memory(4, "EQ", 14, 12, 0xD68)  # quest->D68 == 0
    words += if_reg_memory(1, "EQ", 14, 12, 0xD65)  # quest->D65 == 0
    words += load_mem(4, 15, DEPART)
    words += load_mem(4, 15, 0xE0, from_reg=True)   # r15 = departure->E0
    words += if_reg_value(4, "NE", 15, 0)           # && departure->E0 != 0
    words += store_static(4, HOOK_A, ARM_NOP)       # skip both clears: keep the meal
    words += store_static(4, HOOK_B, ARM_NOP)
    words += store_reg_offset(4, 15, 12, 0xD68)     # quest->D68 = departure->E0
    words += arith_reg_imm(4, 14, 12, 0xD65)
    words += store_reg_static(1, 14, 1)             # quest->D65 = 1
    words += arith_reg_imm(4, 14, 13, 0xD0)
    words += store_reg_static(4, 14, 0x258)         # departure->D0 = 600
    words += load_mem(4, 14, FLOW)
    words += load_mem(4, 14, 0, from_reg=True)
    words += add_reg(8, 14, 0x1B88)
    words += store_reg_static(1, 14, 2)             # flow->1B88 = 2
    words += arith_reg_imm(4, 14, 13, 0x51)
    words += store_reg_static(1, 14, 6)             # departure->51 = 6
    words += arith_reg_imm(4, 14, 13, 0x50)
    words += store_reg_static(1, 14, 6)             # departure->50 = 6
    words += arith_reg_imm(4, 14, 13, 0x4C)
    words += store_reg_static(4, 14, 3)             # departure->4C = 3
    words += endifs(7)                              # closes stage 0b

    # -- stage 1: clear the wait timer, advance D65 to 2
    words += load_mem(4, 12, QUEST)
    words += load_reg(0, 15)
    words += if_reg_memory(4, "NE", 15, 12, 0xD68)  # quest->D68 != 0
    words += load_reg(1, 15)
    words += if_reg_memory(1, "EQ", 15, 12, 0xD65)  # quest->D65 == 1
    words += load_mem(4, 13, DEPART)
    words += load_reg(4, 14)
    words += if_reg_memory(4, "EQ", 14, 13, 0x4C)   # departure->4C == 4
    words += load_mem(4, 14, TIMER_HOLDER)
    words += load_mem(4, 14, 0x3830, from_reg=True)
    words += load_reg(0, 15)
    words += if_reg_memory(2, "LT", 15, 14, 0xBC)   # 0 < timer
    words += load_reg(0x258, 15)
    words += if_reg_memory(2, "GE", 15, 14, 0xBC)   # timer <= 600
    words += add_reg(8, 14, 0xBC)
    words += store_reg_static(2, 14, 0)             # timer = 0
    words += arith_reg_imm(4, 14, 12, 0xD65)
    words += store_reg_static(1, 14, 2)             # quest->D65 = 2
    words += endifs(5)

    # -- stage 2: mark the quest finished so the game re-issues it
    words += load_mem(4, 12, QUEST)
    words += load_reg(0, 15)
    words += if_reg_memory(4, "NE", 15, 12, 0xD68)  # quest->D68 != 0
    words += load_reg(2, 15)
    words += if_reg_memory(1, "EQ", 15, 12, 0xD65)  # quest->D65 == 2
    words += load_mem(4, 13, DEPART)
    words += load_reg(0, 15)
    words += if_reg_memory(4, "EQ", 15, 13, 0xA4)
    words += if_reg_memory(4, "EQ", 15, 13, 0x4C)
    words += if_reg_memory(1, "EQ", 15, 13, 0x50)
    words += if_reg_memory(1, "EQ", 15, 13, 0x51)
    words += if_reg_memory(4, "EQ", 15, 12, 0x1E0)
    words += load_mem(4, 14, STAGE2_OBJECT)
    words += load_reg(1, 15)
    words += if_reg_memory(4, "EQ", 15, 14, 0x1E0)
    words += load_reg(0x20, 15)
    words += if_reg_memory(4, "EQ", 15, 14, 0x1E4)
    words += load_reg(0, 15)
    words += if_reg_memory(1, "NE", 15, 14, 0x384)
    words += arith_reg_imm(4, 14, 12, 0xD65)
    words += store_reg_static(1, 14, 0x0D)          # quest->D65 = 13
    words += load_mem(4, 14, STAGE2_OBJECT)
    words += add_reg(8, 14, 0x1E4)
    words += store_reg_static(4, 14, 8)             # obj->1E4 = 8
    words += load_mem(4, 14, STAGE2_OBJECT)
    words += add_reg(8, 14, 0x1E0)
    words += store_reg_static(4, 14, 2)             # obj->1E0 = 2
    words += arith_reg_imm(4, 14, 12, 0x1E0)
    words += store_reg_static(4, 14, 4)             # quest->1E0 = 4
    words += endifs(10)
    return words


def no_save_entry() -> list[int]:
    """Optional: make nn::fs::CommitSaveData succeed without committing.

    L + R + Minus patches the import thunk, L + R + Plus restores it. Both
    sides are idempotent: holding the chord only writes on the first tick.
    The "save your progress?" page itself still appears; answering it simply
    commits nothing while the patch is in place.
    """
    words: list[int] = []

    words += keypress(KEY_SAVE_ON)
    words += if_memory(4, "NE", COMMIT, COMMIT_PATCH[0])
    for offset, word in enumerate(COMMIT_PATCH):
        words += store_static(4, COMMIT + offset * 4, word)
    words += endif()
    words += endif()

    words += keypress(KEY_SAVE_OFF)
    words += if_memory(4, "NE", COMMIT, COMMIT_WORDS[0])
    for offset, word in enumerate(COMMIT_WORDS):
        words += store_static(4, COMMIT + offset * 4, word)
    words += endif()
    words += endif()
    return words


# --- temporary diagnostic ---------------------------------------------------
# Records who calls nn::fs::CommitSaveData. The tracer lives in the zero-filled
# rodata gap at main+0x13F1E00 (the same gap the monster-freeze cheat uses) and
# keeps itself position independent, so it needs no absolute address:
#
#   13F1E00  add r1, pc, #0x10    ; r1 = 13F1E18 (the log slots)
#   13F1E04  str lr, [r1]         ; log[0] = return address
#   13F1E08  str r0, [r1, #4]     ; log[1] = the save path argument
#   13F1E0C  mov r0, #0           ; pretend the commit succeeded
#   13F1E10  bx  lr
#   13F1E14  nop
#   13F1E18  log[0]
#   13F1E1C  log[1]
DIAG_CODE = 0x013F1E00
DIAG_STRIDE = 0x30
# Every write-side fs entry point worth watching. Read-path imports (OpenFile,
# ReadFile) are deliberately excluded: skipping them would break asset loading.
DIAG_HOOKS = (
    ("CommitSaveData", 0x013F0DB4),
    ("WriteFile", 0x013F0454),
    ("FlushFile", 0x013F0460),
)
# One position-independent block per hook, 0x30 bytes:
#   add r1, pc, #0x18   ; r1 = block + 0x20 (log)
#   str lr, [r1]        ; call site
#   str r0, [r1, #4]    ; first argument
#   ldr r2, [r1, #8]    ; counter
#   add r2, r2, #1
#   str r2, [r1, #8]
#   mov r0, #0          ; pretend success
#   bx  lr
DIAG_BLOCK = (0xE28F1018, 0xE581E000, 0xE5810004, 0xE5912008,
              0xE2822001, 0xE5812008, 0xE3A00000, 0xE12FFF1E)


def diag_log(i: int) -> int:
    return DIAG_CODE + i * DIAG_STRIDE + 0x20


def diag_branch(block: int, thunk: int) -> int:
    """ARM `b block` encoded at `thunk`."""
    delta = (block - (thunk + 8)) // 4
    return 0xEA000000 | (delta & 0xFFFFFF)


def diag_entry() -> list[int]:
    """Temporary: log the call sites of the fs write entry points.

    Each tracer is installed once, guarded by the thunk not yet branching to
    it. Earlier revisions rewrote the blocks and zeroed the three log words on
    every tick, which wiped the log 12 times a second before it could be read.
    """
    words: list[int] = []
    for index, (_, thunk) in enumerate(DIAG_HOOKS):
        block = DIAG_CODE + index * DIAG_STRIDE
        branch = diag_branch(block, thunk)
        words += if_memory(4, "NE", thunk, branch)
        for offset, value in enumerate(DIAG_BLOCK):
            words += store_static(4, block + offset * 4, value)
        for offset in range(3):
            words += store_static(4, block + 0x20 + offset * 4, 0)
        words += store_static(4, thunk, branch)
        words += endif()
    return words


ENTRIES = (
    ("MHGU 1.4.0 Quest reset L+R+Right", quest_reset_entry),
    ("MHGU 1.4.0 No save L+R+Minus on / L+R+Plus off", no_save_entry),
)
DIAG_ENTRY = ("MHGU 1.4.0 DIAG log CommitSaveData caller", diag_entry)
DIAG_ENABLED = False   # keep the diagnostic entry out of the shipped file


def split_instructions(words: list[int]) -> list[list[int]]:
    """Group the flat word stream into instructions, validating the tree."""
    groups: list[list[int]] = []
    position = depth = 0
    while position < len(words):
        first = words[position]
        family = first >> 28
        width = (first >> 24) & 0xF
        size = 1
        if first >> 24 == 0xC0:
            compare_type = (first >> 8) & 0xF
            if compare_type == 4:
                size = 1 + (2 if (first >> 20) & 0xF == 8 else 1)
            elif compare_type in (0, 2):
                size = 2
            depth += 1
        elif family == 0:
            size = 3 if width != 8 else 4
        elif family == 1:
            size = 3 if width != 8 else 4
            depth += 1
        elif family == 2:
            if first == 0x21000000:
                depth += 1  # else keeps the block open
            else:
                if depth == 0:
                    raise ValueError("unmatched 20000000")
                depth -= 1
        elif family == 3:
            if (first >> 24) & 0xF == 0:
                size, depth = 2, depth + 1
            else:
                depth -= 1
        elif family in (4, 6):
            size = 3
        elif family in (5, 7):
            size = 2
        elif family == 8:
            depth += 1
        elif family == 9:
            # 9TCRSIs0: an immediate operand (I = 1) adds one value word, two at width 8
            size = 1 + ((2 if width == 8 else 1) if (first >> 8) & 0xF else 0)
        elif family == 10:
            size = 2 if ((first >> 8) & 0xF) in (2, 4, 5) else 1
        else:
            raise ValueError(f"unexpected opcode {first:08X}")
        groups.append(words[position:position + size])
        position += size
    if depth != 0:
        raise ValueError(f"{depth} conditional block(s) left open")
    return groups


def render(with_diag: bool = False) -> str:
    lines = []
    entries = ENTRIES + ((DIAG_ENTRY,) if (with_diag and DIAG_ENABLED) else ())
    for title, builder in entries:
        words = builder()
        lines.append(f"[{title}]")
        lines.extend(" ".join(f"{word:08X}" for word in group) for group in split_instructions(words))
    return "\n".join(lines) + "\n"


def validate(with_diag: bool = False) -> None:
    total = 0
    entries = ENTRIES + ((DIAG_ENTRY,) if (with_diag and DIAG_ENABLED) else ())
    for title, builder in entries:
        if len(title.encode("ascii")) > 63:
            raise ValueError(f"title too long: {title}")
        words = builder()
        if len(words) > 0x100:
            raise ValueError(f"{title}: {len(words)} words exceeds the 256-word entry limit")
        split_instructions(words)
        total += len(words)
    if total > 0x400:
        raise ValueError(f"{total} words exceeds the 1024-word program limit")


def main(argv: list[str]) -> int:
    with_diag = "--diag" in argv and DIAG_ENABLED
    validate(with_diag)
    text = render(with_diag)
    if "--check" in argv:
        if not OUTPUT.exists():
            print(f"missing {OUTPUT}", file=sys.stderr)
            return 1
        current = OUTPUT.read_text(encoding="utf-8")
        if current.replace("\r\n", "\n") != text:
            print("cheat file is stale; rerun without --check", file=sys.stderr)
            return 1
        print(f"OK {OUTPUT.relative_to(ROOT)} ({len(text.splitlines())} lines)")
        return 0
    OUTPUT.parent.mkdir(parents=True, exist_ok=True)
    OUTPUT.write_text(text, encoding="utf-8", newline="\n")
    print(f"wrote {OUTPUT.relative_to(ROOT)} ({len(text.splitlines())} lines)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
