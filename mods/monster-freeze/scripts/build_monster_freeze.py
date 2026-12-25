#!/usr/bin/env python3
"""Regenerate the archived DMNT position latch used by historical regressions."""

import argparse
import hashlib
import json
from pathlib import Path
import re
import struct

from mhgu.paths import ROOT, MAIN_NSO, mod_dir

MOD = mod_dir("monster-freeze")
CHEAT = MOD / "reverse/monster_freeze.position_latch.FB08F1D20FD1204F.txt"
NSO = MAIN_NSO
BUILD_ID = "FB08F1D20FD1204F"
IMAGE_SHA256 = "24c208c395c65727b21b5fa91af8381396e70cf421b0fcfee0345d8743298110"

MANAGER_ROOT = 0x1851FE0
SLOTS, SLOT_COUNT, CLASS_FLAG, MOTION_COUNT = 0x1C, 10, 0xB5F7, 0x4A4
SHOULDERS, UP, DOWN = 0xC0, 0x2000, 0x8000
TITLE = "MHGU 1.4.0 - Freeze L+R+Up / restore L+R+Down"
RUNTIME_TITLE = "MHGU 1.4.0 - Position latch runtime (required)"
HOOK_TITLE = "MHGU 1.4.0 - Position latch hooks (required)"

# These are Type 1 equality guards, not instructions to patch the executable.
ORIGINAL = {
    0x5CEC8: 0xE590001C,
    0x951178: 0x159454A4,
    0x957490: 0xE59944A4,
    0x539BA0: 0xE3A01001,
}

# The dispatch wrappers below call the native functions, never skip them.
UPDATE_SITES = (0xC0777C, 0xC07980, 0xC07990, 0xC079B0, 0xC07AA0, 0xC07AC0)
MOTION_SITE, CONSTRUCTOR_SITE = 0x954640, 0x6D8C4
TRANSFORM_SITE = 0x6F5A4
EVIDENCE = ORIGINAL | dict.fromkeys(UPDATE_SITES, 0xE12FFF31) | {
    MOTION_SITE: 0xE92D4FF0,
    CONSTRUCTOR_SITE: 0xE92D4FF0,
    TRANSFORM_SITE: 0xE92D4830,
    0xC2814: 0xE5912040,  # Parameter XYZ -> actor's motion/root position.
    0xC2818: 0xE7802003,
    0xC2864: 0xE5821040,  # Motion/root position -> parameter XYZ.
    0x71AF4: 0xE5840040,  # Motion/root position -> displayed actor XYZ.
    0x8A8540: 0xE58430E0,  # Write world-matrix row 3 translation X (+0xE0).
    0x8A8548: 0xE58430E4,  # Write world-matrix row 3 translation Y (+0xE4).
    0x8A8550: 0xE58430E8,  # Write world-matrix row 3 translation Z (+0xE8).
}

# Only the verified, zero-filled gap after .text is used; never allocate in BSS.
CAVE, CAVE_END = 0x13F1E00, 0x13F2000
STATE, MARKER, OWNER = 0x13F1FB0, 0x13F1FB0, 0x13F1FB4
RECORDS, RECORD_SIZE = 0x13F1FC0, 0x20
MAGIC = 0x504F5331  # POS1; deliberately incompatible with the old full freeze.
PAYLOAD_MAGIC = 0x504F5330
PARAM_POINTER, POSITION, ROOT_POSITION = 0x1428, 0x40, 0x1370
WORLD_TRANSLATION = (0xE0, 0xE4, 0xE8)


def branch_word(address, target, *, link=False, condition=14):
    displacement = target - address - 8
    if displacement % 4 or not -(1 << 25) <= displacement < (1 << 25):
        raise ValueError("Unrepresentable ARM branch")
    return condition << 28 | (0x0B000000 if link else 0x0A000000) | (displacement // 4 & 0xFFFFFF)


def arm_immediate(value):
    for rotation in range(16):
        shift = rotation * 2
        rotated = ((value << shift) | (value >> (32 - shift if shift else 32))) & 0xFFFFFFFF
        if rotated <= 255:
            return rotation << 8 | rotated
    raise ValueError(f"Unrepresentable ARM immediate: {value:X}")


class ArmCode:
    def __init__(self):
        self.words, self.labels, self.fixups = [], {}, []

    @property
    def address(self):
        return CAVE + 4 * len(self.words)

    def emit(self, *words):
        self.words.extend(words)

    def label(self, name):
        self.labels[name] = self.address

    def branch(self, label, *, link=False, condition=14):
        self.fixups.append((len(self.words), "branch", label, link, condition))
        self.emit(0)

    def address_of(self, register, target):
        self.fixups.append((len(self.words), "adr", target, register, 0))
        self.emit(0)

    def load_word(self, register, target):
        self.fixups.append((len(self.words), "ldr", target, register, 0))
        self.emit(0)

    def finish(self):
        for index, kind, target, argument, condition in self.fixups:
            target = self.labels[target] if isinstance(target, str) else target
            address = CAVE + 4 * index
            if kind == "branch":
                word = branch_word(address, target, link=argument, condition=condition)
            else:
                displacement = target - address - 8
                if kind == "adr":
                    word = (0xE28F0000 if displacement >= 0 else 0xE24F0000)
                    word |= argument << 12 | arm_immediate(abs(displacement))
                else:
                    if abs(displacement) > 4095:
                        raise ValueError("ARM literal is out of reach")
                    word = (0xE59F0000 if displacement >= 0 else 0xE51F0000)
                    word |= argument << 12 | abs(displacement)
            self.words[index] = word
        if self.address > STATE:
            raise ValueError("Position latch overlaps its instance records")
        return tuple(self.words), dict(self.labels)


def native_latch():
    """Call every update; pin only live, explicitly selected actor instances."""
    code = ArmCode()
    code.label("pin")
    code.emit(0xE92D407F, 0xE10F6000)  # Save r0-r6/LR and incoming flags.
    code.address_of(4, RECORDS)
    code.emit(0xE5943000, 0xE1500003)
    code.branch("record", condition=0)
    code.emit(0xE2844020, 0xE5943000, 0xE1500003)
    code.branch("done", condition=1)
    code.label("record")
    code.load_word(3, "manager_delta")
    manager_add = code.address
    code.emit(0xE08F3003, 0xE5933000, 0xE3530000)
    code.branch("done", condition=0)
    code.load_word(1, OWNER)
    code.emit(0xE1530001)
    code.branch("done", condition=1)
    code.emit(0xE283301C, 0xE3A0500A)
    code.label("slot")
    code.emit(0xE4931004, 0xE1510000)
    code.branch("live", condition=0)
    code.emit(0xE2555001)
    code.branch("slot", condition=1)
    code.branch("done")
    code.label("live")
    code.emit(0xE590300C, 0xE2033007, 0xE3530002)
    code.branch("done", condition=1)
    code.emit(0xE3013428, 0xE7902003, 0xE3520000)
    code.branch("done", condition=0)
    code.emit(0xE5943004, 0xE3530000)
    code.branch("identity", condition=1)
    # Capture once, before the first update can change the displayed position.
    code.emit(0xE5842004, 0xE2803040, 0xE893002A,
              0xE5841008, 0xE584300C, 0xE5845010)
    code.branch("apply")
    code.label("identity")
    code.emit(0xE1530002)
    code.branch("done", condition=1)
    code.emit(0xE2844008, 0xE894002A)
    code.label("apply")
    # Mirror only XYZ and the motion count, not pose, health or hit-queue state.
    code.emit(0xE2804040, 0xE884002A, 0xE3014370, 0xE0804004,
              0xE884002A, 0xE882002A, 0xE2822040, 0xE882002A,
              0xE58010E0, 0xE58030E4, 0xE58050E8,
              0xE3A01000, 0xE58014A4)
    code.label("done")
    code.emit(0xE128F006, 0xE8BD407F, 0xE12FFF1E)

    code.label("update")
    code.emit(0xE92D4010, 0xE1A04000)
    code.branch("pin", link=True)
    code.emit(0xE12FFF31, 0xE92D4001, 0xE1A00004)
    code.branch("pin", link=True)
    code.emit(0xE8BD4001, 0xE8BD4010, 0xE12FFF1E)

    # Clamp inputs before native transform/hit-volume work, not just afterwards.
    code.label("transform")
    code.emit(0xE92D5000)
    code.branch("pin", link=True)
    code.emit(0xE8BD5000, EVIDENCE[TRANSFORM_SITE])
    code.branch(TRANSFORM_SITE + 4)

    # A new enemy may reuse the same actor AND parameter allocation addresses.
    code.label("constructor")
    code.emit(0xE92D100E, 0xE10FC000)
    code.address_of(1, RECORDS)
    code.emit(0xE3A02000, 0xE5913000, 0xE1500003, 0x05812000,
              0xE5913020, 0xE1500003, 0x05812020,
              0xE128F00C, 0xE8BD100E, EVIDENCE[CONSTRUCTOR_SITE])
    code.branch(CONSTRUCTOR_SITE + 4)
    if len(code.words) % 2:
        code.emit(0xE1A00000)
    code.label("manager_delta")
    code.emit((MANAGER_ROOT - manager_add - 8) & 0xFFFFFFFF, 0)
    return code.finish()


def patched_sites():
    _, labels = native_latch()
    return {**{site: branch_word(site, labels["update"], link=True) for site in UPDATE_SITES},
            TRANSFORM_SITE: branch_word(TRANSFORM_SITE, labels["transform"]),
            CONSTRUCTOR_SITE: branch_word(CONSTRUCTOR_SITE, labels["constructor"])}


def entry(title, commands):
    words = sum(map(len, commands))
    if words > 256 or not 0 < len(title) <= 63:
        raise ValueError(f"Invalid DMNT entry capacity/title: {title} ({words} words)")
    return f"[{title}]\n" + "".join(
        " ".join(f"{word:08X}" for word in command) + "\n" for command in commands
    )


def runtime_commands():
    payload, _ = native_latch()
    # Reject any occupied padding, including an older helper with no marker.
    commands = [(0x40000000, 0, 0)]
    commands += [(0x14050000, site, word) for site, word in ORIGINAL.items()]
    commands += [(0x14050000, MARKER, 0),
                (0x400B0000, 0, 0), (0x400D0000, 0, 0), (0x400F0000, 0, CAVE),
                (0x30000000, (CAVE_END - CAVE) // 4), (0xC046B10F,),
                (0x400D0000, 0, 1), (0x20000000,),
                (0x740F0000, 4), (0x31000000,), (0xC045D400, 0)]
    # Reset the portable R0 loop counter before Type0 main-relative writes.
    commands += [(0x40000000, 0, 0)]
    commands += [(0x08000000, CAVE + 4 * index, payload[index + 1], payload[index])
                 for index in range(0, len(payload), 2)]
    commands += [(0x04000000, MARKER, PAYLOAD_MAGIC)]
    commands += [(0x20000000,)] * (2 + len(ORIGINAL))
    return commands


def hook_commands():
    patches = patched_sites()
    guards = ORIGINAL | {site: EVIDENCE[site] for site in patches}
    commands = [(0x40000000, 0, 0), (0x14050000, MARKER, PAYLOAD_MAGIC)]
    commands += [(0x14050000, site, word) for site, word in guards.items()]
    commands += [(0x04000000, site, word) for site, word in patches.items()]
    commands += [(0x04000000, MARKER, MAGIC)]
    commands += [(0x20000000,)] * (1 + len(guards))
    return commands


def control_commands():
    # R0 is the loop counter; static writes need the separate zero register R8.
    commands = [(0x40000000, 0, 0), (0x40080000, 0, 0), (0x14050000, MARKER, MAGIC)]
    commands += [(0x14050000, site, word) for site, word in ORIGINAL.items()]
    commands += [(0x14050000, site, word) for site, word in patched_sites().items()]
    commands += [(0x400B0000, 0, 2), (0x80000000 | SHOULDERS,),
                 (0x80000000 | UP,), (0x400B0000, 0, 0), (0x20000000,),
                 (0x80000000 | DOWN,), (0x400B0000, 0, 1), (0x20000000,), (0x20000000,),
                 (0x540F0000, MANAGER_ROOT), (0x949FF000,),
                 (0xC046F000, OWNER),
                 (0x04080000, RECORDS, 0), (0x04080000, RECORDS + RECORD_SIZE, 0),
                 (0xA4F00400, OWNER), (0x20000000,),
                 (0xC046F400, 0), (0x740F0000, SLOTS),
                 (0x400C0000, 0, 0), (0x400A0000, 0, 0), (0x40090000, 0, 0),
                 (0x30000000, SLOT_COUNT), (0x949EF000,), (0x540E1000, 0),
                 (0x949EE000,), (0xC046E400, 0)]
    for ordinal, seen in ((0, 10), (1, 9)):
        record = RECORDS + ordinal * RECORD_SIZE
        commands += [(0xC045E000, record), (0x40000000 | seen << 16, 0, 1),
                     (0xC045B400, 1), (0x04080000, record, 0),
                     (0x949DE000,), (0x740D0000, MOTION_COUNT), (0xA4BD0000,),
                     (0x20000000,), (0x20000000,)]
    commands += [(0x949DE000,), (0x510D1000, CLASS_FLAG), (0xC015D400, 0),
                 (0x949DE000,), (0x540D1000, 0xC), (0x945DD100, 7), (0xC045D400, 2),
                 (0x949DE000,), (0x540D1000, PARAM_POINTER), (0xC046D400, 0),
                 (0xC043C400, 2), (0x740C0000, 1),
                 (0xC045B400, 0), (0xC046E000, RECORDS),
                 (0xC046E000, RECORDS + RECORD_SIZE),
                 (0x540D0000, RECORDS), (0xC045D400, 0)]
    for ordinal, seen in ((0, 10), (1, 9)):
        record = RECORDS + ordinal * RECORD_SIZE
        if ordinal:
            commands += [(0x21000000,), (0x540D0000, record), (0xC045D400, 0)]
        commands += [(0x04080000, record + 4, 0),
                     (0xA4E00400, record), (0x40000000 | seen << 16, 0, 1),
                     (0x949DE000,), (0x740D0000, MOTION_COUNT), (0xA4BD0000,)]
    commands += [(0x20000000,)] * 5
    commands += [(0xC045B400, 1), (0xC046B2E0, MOTION_COUNT),
                 (0x949DE000,), (0x740D0000, MOTION_COUNT), (0xA4BD0000,)]
    commands += [(0x20000000,)] * 7
    commands += [(0x740F0000, 4), (0x31000000,)]
    for ordinal, seen in ((0, 10), (1, 9)):
        record = RECORDS + ordinal * RECORD_SIZE
        commands += [(0xC0450400 | seen << 12, 0),
                     (0x540D0000, record), (0xC046D400, 0),
                     (0x04080000, record, 0), (0x20000000,), (0x20000000,)]
    commands += [(0x20000000,)] * (2 + len(patched_sites()) + len(ORIGINAL))
    return commands


def build_cheat():
    return "\n".join((entry(RUNTIME_TITLE, runtime_commands()),
                      entry(HOOK_TITLE, hook_commands()), entry(TITLE, control_commands())))


def build_original_cheat():
    """Preserve the supplied original opcodes, including its literal restore=1."""
    commands = [
        (0x40000000, 0, 0),
        (0x80000000 | SHOULDERS,),
        (0x400B0000, 0, 2),
        (0x80000000 | UP,),
        (0x400B0000, 0, 0),
        (0x20000000,),
        (0x80000000 | DOWN,),
        (0x400B0000, 0, 1),
        (0x20000000,),
        (0xC044B400, 1),
        *((0x14050000, address, word) for address, word in ORIGINAL.items()),
        (0x540F0000, MANAGER_ROOT),
        (0x949FF000,),
        (0xC046F400, 0),
        (0x740F0000, SLOTS),
        (0x400C0000, 0, 0),
        (0x30000000, SLOT_COUNT),
        (0x949EF000,),
        (0x540E1000, 0),
        (0xC046E400, 0),
        (0x949DE000,),
        (0x510D1000, CLASS_FLAG),
        (0xC015D400, 0),
        (0xC043C400, 2),
        (0x740C0000, 1),
        (0xC046B2E0, MOTION_COUNT),
        (0x740E0000, MOTION_COUNT),
        (0xA4BE0000,),
        *((0x20000000,) for _ in range(4)),
        (0x740F0000, 4),
        (0x31000000,),
        *((0x20000000,) for _ in range(7)),
    ]
    return entry(TITLE, commands)


def installation_entries(raw):
    """Compare complete entries, allowing CRLF and harmless name changes."""
    try:
        text = raw.decode("ascii")
    except UnicodeDecodeError as error:
        raise ValueError("Installed cheat must be ASCII without a BOM") from error
    entries = []
    for line in text.splitlines():
        line = line.strip()
        if not line:
            continue
        if line.startswith(("[", "{")):
            closing = "]" if line[0] == "[" else "}"
            if line[-1] != closing or not 0 < len(line[1:-1]) <= 63:
                raise ValueError("Invalid installed cheat title")
            entries.append([])
        else:
            tokens = line.split()
            if not entries or not all(re.fullmatch(r"[0-9A-Fa-f]{8}", token) for token in tokens):
                raise ValueError("Invalid installed cheat opcode line")
            entries[-1].extend(int(token, 16) for token in tokens)
    return entries


def check_installation(raw, expected):
    actual = installation_entries(raw)
    wanted = installation_entries(expected.encode("ascii"))
    if len(actual) != len(wanted):
        raise ValueError("Install all three position-latch entries; remove the old "
                         "motion/full-freeze entries and replace the entire file")
    if actual != wanted:
        raise ValueError("Installed cheat differs from the checked generator; replace the full file")


def check_source():
    metadata = json.loads((NSO / "metadata.json").read_text(encoding="utf-8"))
    image = (NSO / "memory.bin").read_bytes()
    if (metadata["cheat_build_id"] != BUILD_ID or metadata["architecture"] != "AArch32"
            or hashlib.sha256(image).hexdigest() != IMAGE_SHA256):
        raise ValueError("Unsupported MHGU executable")
    for address, word in EVIDENCE.items():
        if struct.unpack_from("<I", image, address)[0] != word:
            raise ValueError(f"Unexpected native word at main+{address:08X}")
    if any(image[CAVE:CAVE_END]):
        raise ValueError("Position-latch padding is occupied")
    return image


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--check", action="store_true", help="Verify without changing files")
    mode.add_argument("--check-installed", type=Path, metavar="FILE",
                      help="Read-only verification of the installed position-latch cheat")
    args = parser.parse_args()
    try:
        check_source()
        text = build_cheat()
        if args.check_installed:
            check_installation(args.check_installed.read_bytes(), text)
            print("PASS: installed position-latch entries match the checked generator")
        elif args.check:
            if CHEAT.read_bytes() != text.encode("ascii"):
                raise ValueError("Archived cheat differs from the checked generator")
            print("PASS: native evidence and archived position-latch cheat")
        else:
            CHEAT.write_text(text, encoding="ascii", newline="\n")
            print(f"Generated {CHEAT.relative_to(ROOT).as_posix()}")
    except (OSError, KeyError, ValueError) as error:
        parser.error(str(error))


if __name__ == "__main__":
    main()
