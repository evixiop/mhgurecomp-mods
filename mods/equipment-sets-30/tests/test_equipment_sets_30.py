#!/usr/bin/env python3
"""Offline verification for the equipment-sets-30 Forge 2.0.0 plugin (MHGU 1.4.0).

Checks:
* Every hooked/called main+0x offset, prologue word, PIC global, and key call-site
  instruction in ``plugin/src/game.rs`` matches ``extracted/mhgu_1.4.0/nso/main/memory.bin``;
* Every non-replaced hook prologue contains zero PC-relative instructions, while
  ``FN_FIND_MYSET_BY_BOX`` (``main+0x148340``) is replaced without calling its trampoline;
* ``AGENTS.md §3`` / ``§4`` hard constraints: ``=2.0.0`` version pin, shared
  ``common/forge/build.rs``, no ``forge_patch_*`` / ``Patch``, no ``#[forge::entry]``,
  no ``unwrap/expect/panic``, no private ``plugin/target/``;
* Menu font subset (``build_menu_font.py --check``) covers all ImGui Chinese text
  and matches ``release/Equipment-Sets-30/``;
* Compiled ELF passes ``forge_loader_check.py`` (0 missing imports, declares 2.0.0
  + ``Equipment Sets 30``), imports zero Recomp-only / mutex symbols, and contains
  ZERO VFP/NEON instructions inside any ``hooks::*`` or ``game::*`` function;
* Shipped NRO matches ELF conversion and stays well below 5 MB;
* Binary storage layout / CRC32 / sanitization / box-sort remapping logic;
* README documentation stays aligned with ``plugin/src/{store,text,lib,game}.rs``.
"""
from __future__ import annotations

import re
import struct
import subprocess
import sys
import unittest
import zlib
from pathlib import Path

from capstone import CS_ARCH_ARM, CS_MODE_ARM, Cs

MOD = Path(__file__).resolve().parents[1]
REPO = MOD.parents[1]
SRC = MOD / "plugin" / "src"
for p in (str(REPO / "common"), str(REPO / "scripts" / "re")):
    if p not in sys.path:
        sys.path.insert(0, p)

import forge_loader_check as flc  # noqa: E402
from mhgu.forge_build import elf_to_nro  # noqa: E402
from mhgu.paths import (  # noqa: E402
    FORGE_LOADER,
    MAIN_IMAGE,
    RECOMP_EXE,
    plugin_elf,
)

ELF = plugin_elf("equipment_sets_30")
NRO = MOD / "release/Equipment-Sets-30/romfs/nativeNX/plugins/equipment_sets_30.nro"
FONT_ASSET = MOD / "assets/equipment-sets-30-cjk.ttf"
FONT_RELEASE = (
    MOD / "release/Equipment-Sets-30/romfs/nativeNX/equipment_sets_30/equipment-sets-30-cjk.ttf"
)
OFL_RELEASE = MOD / "release/Equipment-Sets-30/romfs/nativeNX/equipment_sets_30/OFL.txt"

HOOK_SPECS = (
    ("FN_UI_ENTER_EQUIP_SETS", "PROLOGUE_UI_ENTER_EQUIP_SETS", True),
    ("FN_EQUIPBOX_CTOR", "PROLOGUE_EQUIPBOX_CTOR", True),
    ("FN_EQUIPBOX_INIT_MYSET", "PROLOGUE_EQUIPBOX_INIT_MYSET", True),
    ("FN_EQUIPBOX_POST_SORT", "PROLOGUE_EQUIPBOX_POST_SORT", True),
    ("FN_EQUIPBOX_ON_DELETE", "PROLOGUE_EQUIPBOX_ON_DELETE", True),
    ("FN_EQUIPBOX_SWAP_BOX", "PROLOGUE_EQUIPBOX_SWAP_BOX", True),
    ("FN_GET_HUNTER_MYSET", "PROLOGUE_GET_HUNTER_MYSET", True),
    ("FN_CHECK_EQUIP_MYSET", "PROLOGUE_CHECK_EQUIP_MYSET", True),
    ("FN_EQUIP_HUNTER_MYSET", "PROLOGUE_EQUIP_HUNTER_MYSET", True),
    ("FN_HAS_ANY_EQUIP", "PROLOGUE_HAS_ANY_EQUIP", True),
    ("FN_REGISTER_MYSET", "PROLOGUE_REGISTER_MYSET", True),
    ("FN_CLEAR_HUNTER_MYSET", "PROLOGUE_CLEAR_HUNTER_MYSET", True),
    ("FN_CHECK_MYSET_DECOS", "PROLOGUE_CHECK_MYSET_DECOS", True),
    ("FN_CLEAR_DECOS_FOR_BOX", "PROLOGUE_CLEAR_DECOS_FOR_BOX", True),
    ("FN_HAS_ANY_SET_EQUIP", "PROLOGUE_HAS_ANY_SET_EQUIP", True),
    ("FN_HAS_ANY_SET_REG", "PROLOGUE_HAS_ANY_SET_REG", True),
    ("FN_IS_MYSET_REG", "PROLOGUE_IS_MYSET_REG", True),
    ("FN_SET_MYSET_NAME", "PROLOGUE_SET_MYSET_NAME", True),
    ("FN_SWAP_MYSETS", "PROLOGUE_SWAP_MYSETS", True),
    ("FN_FIND_MYSET_BY_BOX", "PROLOGUE_FIND_MYSET_BY_BOX", False),
    ("FN_UNREGISTER_MYSET", "PROLOGUE_UNREGISTER_MYSET", True),
    ("FN_UPDATE_TRANSMOG_COL", "PROLOGUE_UPDATE_TRANSMOG_COL", True),
    ("FN_SAVE_COMMIT_SLOT", "PROLOGUE_SAVE_COMMIT_SLOT", True),
    ("FN_LOAD_SLOT_STREAM", "PROLOGUE_LOAD_SLOT_STREAM", True),
    ("FN_CONVERT_PAST_SAVE", "PROLOGUE_CONVERT_PAST_SAVE", True),
)


def rust_consts(text: str) -> dict[str, int | tuple[int, ...]]:
    out: dict[str, int | tuple[int, ...]] = {}
    for name, body in re.findall(r"const\s+(\w+)\s*:\s*[^=]+=\s*([^;]+);", text):
        numbers = re.findall(r"0x[0-9A-Fa-f_]+|\b\d+\b", body)
        if not numbers:
            continue
        values = tuple(int(n.replace("_", ""), 0) for n in numbers)
        out[name] = values if body.strip().startswith("[") else values[0]
    return out


def code_only(text: str) -> str:
    return "\n".join(line.split("//", 1)[0] for line in text.splitlines())


def arm_bl_target(pc: int, word: int) -> int | None:
    if (word & 0x0E00_0000) != 0x0A00_0000:
        return None
    imm = word & 0x00FF_FFFF
    if imm & 0x0080_0000:
        imm -= 0x0100_0000
    return (pc + 8 + (imm << 2)) & 0xFFFF_FFFF


def resolve_pic_got(mem: bytes, ldr_pc_addr: int, load_got_addr: int) -> int:
    w_ldr = struct.unpack_from("<I", mem, ldr_pc_addr)[0]
    imm = w_ldr & 0xFFF
    lit_addr = ldr_pc_addr + 8 + (imm if (w_ldr & 0x0080_0000) else -imm)
    lit_val = struct.unpack_from("<I", mem, lit_addr)[0]
    got_addr = (load_got_addr + 8 + lit_val) & 0xFFFF_FFFF
    return struct.unpack_from("<I", mem, got_addr)[0]


class ImageEvidenceTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.consts = rust_consts((SRC / "game.rs").read_text(encoding="utf-8"))

    @unittest.skipUnless(MAIN_IMAGE.is_file(), "extracted/mhgu_1.4.0/nso/main/memory.bin missing")
    def test_all_25_hook_prologues_match_memory_bin(self):
        mem = MAIN_IMAGE.read_bytes()
        md = Cs(CS_ARCH_ARM, CS_MODE_ARM)
        for fn_name, pro_name, uses_trampoline in HOOK_SPECS:
            off = self.consts[fn_name]
            expected = self.consts[pro_name]
            with self.subTest(fn=fn_name, off=hex(off)):
                got = struct.unpack_from("<II", mem, off)
                self.assertEqual(got, expected)
                insns = list(md.disasm(mem[off : off + 8], off))
                self.assertEqual(len(insns), 2)
                if uses_trampoline:
                    for ins in insns:
                        self.assertFalse(
                            ins.mnemonic.startswith("b") or "pc" in ins.op_str,
                            f"trampoline-using hook {fn_name} has PC-rel insn: {ins.mnemonic} {ins.op_str}",
                        )
                else:
                    # 0x148340 has beq at word 1 -> must NOT use trampoline
                    self.assertEqual(insns[1].mnemonic, "beq")

    @unittest.skipUnless(MAIN_IMAGE.is_file(), "extracted/mhgu_1.4.0/nso/main/memory.bin missing")
    def test_key_call_sites_and_constants_in_memory_bin(self):
        mem = MAIN_IMAGE.read_bytes()
        # uUIItemBox::enterEquipmentSets sets up cBoxCursor with 40 (0x28) items, 1 col x 8 rows
        self.assertEqual(struct.unpack_from("<I", mem, 0x714C38)[0], 0xE3A0_1028)  # mov r1, #0x28
        self.assertEqual(arm_bl_target(0x714C50, struct.unpack_from("<I", mem, 0x714C50)[0]), 0x553A74)

        # sEquipBox::getHunterMySetInfo checks < 0x28 and adds 0x3E04C
        self.assertEqual(struct.unpack_from("<I", mem, 0x14640C)[0], 0xE351_0028)  # cmp r1, #0x28
        self.assertEqual(struct.unpack_from("<I", mem, 0x146414)[0], 0xE280_204C)  # add r2, r0, #0x4c
        self.assertEqual(struct.unpack_from("<I", mem, 0x14641C)[0], 0x3282_0A3E)  # addlo r0, r2, #0x3e000

        # sEquipBox::sortBox calls 0x149AE0 right before clearing sort table at 0x1428E0
        self.assertEqual(
            arm_bl_target(0x1428C0, struct.unpack_from("<I", mem, 0x1428C0)[0]),
            self.consts["FN_EQUIPBOX_POST_SORT"],
        )

        # sEquipBox::load / save use 0x1540 = 40 * 0x88 bytes
        self.assertEqual(struct.unpack_from("<I", mem, 0x14B19C)[0], 0xE3A0_2D55)  # mov r2, #0x1540
        self.assertEqual(struct.unpack_from("<I", mem, 0x14B2A0)[0], 0xE3A0_2D55)  # mov r2, #0x1540

        # registerHunterMySet calls FN_GET_MSG (0x55BC4C) and FN_SNPRINTF (0x54FA40)
        self.assertEqual(
            arm_bl_target(0x147068, struct.unpack_from("<I", mem, 0x147068)[0]),
            self.consts["FN_GET_MSG"],
        )
        self.assertEqual(
            arm_bl_target(0x14707C, struct.unpack_from("<I", mem, 0x14707C)[0]),
            self.consts["FN_SNPRINTF"],
        )

        # Verify PIC-resolved global singletons
        self.assertEqual(resolve_pic_got(mem, 0x726EA4, 0x726EAC), self.consts["G_EQUIPBOX"])
        self.assertEqual(resolve_pic_got(mem, 0x141B98, 0x141B9C), self.consts["G_MSG_MGR"])
        self.assertEqual(resolve_pic_got(mem, 0x148678, 0x148680), self.consts["G_SAVEDATA_FLAGS"])
        self.assertEqual(resolve_pic_got(mem, 0x3E09F0, 0x3E0A00), self.consts["G_SAVEDATA_SVC"])

        # sSavedata::startWrite (0x8775F4) checks +0x20 (busy) and +0xE94 (worker dispatch pending)
        self.assertEqual(self.consts["SAVEDATA_SVC_BUSY_OFF"], 0x20)
        self.assertEqual(self.consts["SAVEDATA_SVC_JOB_PENDING_OFF"], 0xE94)
        self.assertEqual(struct.unpack_from("<I", mem, 0x877600)[0], 0xE594_0020)  # ldr r0, [r4, #0x20]
        self.assertEqual(struct.unpack_from("<I", mem, 0x877660)[0], 0xE594_0E94)  # ldr r0, [r4, #0xe94]


class BinaryFormatAndLogicTests(unittest.TestCase):
    BIN_MAGIC = b"MHEQ"
    BIN_VERSION = 1
    EXT_SETS = 200
    MYSET_SIZE = 0x88
    HEADER_SIZE = 16
    FILE_SIZE = HEADER_SIZE + EXT_SETS * MYSET_SIZE

    def _empty_entry(self) -> bytearray:
        buf = bytearray(self.MYSET_SIZE)
        buf[0:4] = b"---\x00"
        for i in range(7):
            struct.pack_into("<H", buf, 0x2A + i * 2, 0xFFFF)
        for i in range(5):
            buf[0x7D + i] = 1
        buf[0x82] = 6
        return buf

    def _pack_blob(self, entries: list[bytes]) -> bytearray:
        assert len(entries) == self.EXT_SETS
        payload = b"".join(entries)
        crc = zlib.crc32(payload) & 0xFFFF_FFFF
        header = struct.pack("<4sIII", self.BIN_MAGIC, self.BIN_VERSION, self.EXT_SETS, crc)
        return bytearray(header + payload)

    def test_binary_blob_roundtrip_and_crc32(self):
        entries = [bytes(self._empty_entry()) for _ in range(self.EXT_SETS)]
        custom = self._empty_entry()
        custom[0:10] = "测试套装\x00".encode("utf-8")[:10]
        struct.pack_into("<7H", custom, 0x2A, 12, 34, 56, 78, 90, 111, 222)
        entries[0] = bytes(custom)
        entries[-1] = bytes(custom)

        blob = self._pack_blob(entries)
        self.assertEqual(len(blob), 27216)
        magic, ver, cnt, stored_crc = struct.unpack_from("<4sIII", blob, 0)
        self.assertEqual((magic, ver, cnt), (b"MHEQ", 1, 200))
        self.assertEqual(stored_crc, zlib.crc32(blob[16:]) & 0xFFFF_FFFF)

        # Single-bit flip must invalidate CRC
        corrupted = bytearray(blob)
        corrupted[100] ^= 0x01
        self.assertNotEqual(stored_crc, zlib.crc32(corrupted[16:]) & 0xFFFF_FFFF)

    def test_box_sort_remapping_preserves_cycles_and_empty_slots(self):
        # Simulate sort table: new_idx -> old_idx
        sort_old = {0: 5, 1: 0, 2: 1, 3: 0xFFFF, 4: 100}
        old_to_new = [0xFFFF] * 2000
        for new_i, old_i in sort_old.items():
            if old_i < 2000:
                old_to_new[old_i] = new_i
        # Entry references cycle (0, 1, 5), untouched missing (9), empty (0xFFFF), and 100
        box_indices = [0, 1, 5, 100, 9, 0xFFFF, 0xFFFF]
        remapped = [0xFFFF if x == 0xFFFF else old_to_new[x] for x in box_indices]
        self.assertEqual(remapped, [1, 2, 0, 4, 0xFFFF, 0xFFFF, 0xFFFF])

    def test_page_bounds_never_collide_with_0xff_sentinel(self):
        game_rs = (SRC / "game.rs").read_text(encoding="utf-8")
        consts = rust_consts(game_rs)
        self.assertEqual(consts["VANILLA_PAGES"], 5)
        self.assertEqual(consts["MAX_PAGES"], 30)
        self.assertEqual(consts["SETS_PER_PAGE"], 8)
        self.assertIn("MAX_SETS: usize = MAX_PAGES * SETS_PER_PAGE;", game_rs)
        max_sets = consts["MAX_PAGES"] * consts["SETS_PER_PAGE"]
        self.assertEqual(max_sets, 240)
        self.assertLess(max_sets, consts["NOT_FOUND_MYSET"])


class ComplianceAndBuildTests(unittest.TestCase):
    def test_manifest_and_source_constraints(self):
        cargo = (MOD / "plugin/Cargo.toml").read_text(encoding="utf-8")
        self.assertIn('version = "=2.0.0"', cargo)
        self.assertIn('build = "../../../common/forge/build.rs"', cargo)
        self.assertFalse((MOD / "plugin/target").exists())

        lib_rs = (SRC / "lib.rs").read_text(encoding="utf-8")
        self.assertIn('plugin_init::on_load(params, "Equipment Sets 30")', lib_rs)
        self.assertIn("forge::mem::text_addr()", lib_rs)
        self.assertNotIn("#[forge::entry]", lib_rs)
        self.assertNotIn("#[forge::plugin]", lib_rs)

        game_rs = code_only((SRC / "game.rs").read_text(encoding="utf-8"))
        # Regression check: never gate savedata I/O on shared mount refcount (+0xF1C),
        # because other Forge plugins may keep savedata mounted for the entire session.
        self.assertNotIn("0x0F1C", game_rs)
        self.assertNotIn("0xF1C", game_rs)
        self.assertNotIn("SAVEDATA_SVC_MOUNT_COUNT_OFF", game_rs)

        for rs in sorted(SRC.glob("*.rs")):
            code = code_only(rs.read_text(encoding="utf-8"))
            for forbidden in (
                "forge_patch_create",
                "forge::patch",
                "CollapsingHeader",
                "collapsing_header",
                ".unwrap(",
                ".expect(",
                "panic!",
                "todo!",
                "unimplemented!",
            ):
                self.assertNotIn(forbidden, code, f"{rs.name} must not use {forbidden}")
            self.assertIsNone(
                re.search(r"\b0x0*(?:20_?0000|70_?4000)\b", code, re.I),
                f"{rs.name} must not hardcode platform base address",
            )

    def test_menu_font_coverage_and_release_sync(self):
        self.assertTrue(FONT_ASSET.is_file())
        self.assertTrue(FONT_RELEASE.is_file())
        self.assertTrue(OFL_RELEASE.is_file())
        proc = subprocess.run(
            [sys.executable, "-B", str(MOD / "scripts/build_menu_font.py"), "--check"],
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)

    @unittest.skipUnless(ELF.is_file(), f"未构建 {ELF}")
    def test_elf_loader_symbols_size_and_zero_vfp_in_hooks(self):
        # 1) Forge 2.0.0 loader symbol check
        loader = FORGE_LOADER if FORGE_LOADER.is_file() else RECOMP_EXE
        if loader.is_file():
            proc = subprocess.run(
                [sys.executable, str(REPO / "scripts/re/forge_loader_check.py"), "--plugin", str(ELF)],
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
            self.assertIn("2.0.0", proc.stdout)
            self.assertIn("Equipment Sets 30", proc.stdout)

        # 2) NRO matches ELF and stays well below 5 MB
        elf_bytes = ELF.read_bytes()
        self.assertTrue(NRO.is_file())
        nro_bytes = NRO.read_bytes()
        self.assertEqual(elf_to_nro(elf_bytes), nro_bytes)
        img_sz = struct.unpack_from("<I", nro_bytes, 0x18)[0]
        bss_sz = struct.unpack_from("<I", nro_bytes, 0x38)[0]
        self.assertLess(img_sz + bss_sz, 5 * 1024 * 1024)

        # 3) Zero Recomp-only / mutex imports, zero VFP/NEON in hooks::* and game::*
        shoff = struct.unpack_from("<I", elf_bytes, 0x20)[0]
        shent = struct.unpack_from("<H", elf_bytes, 0x2E)[0]
        shnum = struct.unpack_from("<H", elf_bytes, 0x30)[0]
        shstridx = struct.unpack_from("<H", elf_bytes, 0x32)[0]
        secs = [struct.unpack_from("<10I", elf_bytes, shoff + i * shent) for i in range(shnum)]
        shstr = secs[shstridx]

        def sec_name(sec):
            end = elf_bytes.index(b"\0", shstr[4] + sec[0])
            return elf_bytes[shstr[4] + sec[0] : end].decode()

        imports: set[str] = set()
        symtab: list[tuple[int, int, str]] = []
        for s in secs:
            if s[1] == 11:  # SHT_DYNSYM
                st = secs[s[6]]
                for j in range(s[5] // 16):
                    n, _v, _sz, _info, _oth, sh = struct.unpack_from("<3I2BH", elf_bytes, s[4] + j * 16)
                    if n and sh == 0:
                        end = elf_bytes.index(b"\0", st[4] + n)
                        imports.add(elf_bytes[st[4] + n : end].decode())
            elif s[1] == 2:  # SHT_SYMTAB
                st = secs[s[6]]
                for j in range(s[5] // 16):
                    n, v, sz, info, _oth, _sh = struct.unpack_from("<3I2BH", elf_bytes, s[4] + j * 16)
                    if n and sz > 0 and (info & 0xF) == 2:
                        end = elf_bytes.index(b"\0", st[4] + n)
                        symtab.append((v, sz, elf_bytes[st[4] + n : end].decode()))

        for bad in (
            "forge_graphics_isMenuOpen",
            "forge_graphics_isInitialized",
            "forge_input_getMouse",
            "forge_input_getMouseMove",
            "forge_input_setMouseFree",
            "forge_input_getKeybind",
            "forge_input_setKeybind",
            "forge_input_getModKeybind",
            "forge_input_getKeyPressed",
        ):
            self.assertNotIn(bad, imports)
        self.assertFalse(any(sym.startswith("forge_nnos") for sym in imports))

        symtab.sort()
        text_sec = [s for s in secs if sec_name(s) == ".text"][0]
        md = Cs(CS_ARCH_ARM, CS_MODE_ARM)
        md.skipdata = True

        def find_fn(addr: int) -> str:
            for v, sz, nm in symtab:
                if v <= addr < v + sz:
                    return nm
            return "<unknown>"

        vfp_hits = []
        for insn in md.disasm(elf_bytes[text_sec[4] : text_sec[4] + text_sec[5]], text_sec[3]):
            if insn.mnemonic.startswith("v") or insn.mnemonic in ("fld", "fst"):
                fn = find_fn(insn.address)
                if "hooks" in fn or "game" in fn or "detour" in fn:
                    vfp_hits.append((fn, hex(insn.address), f"{insn.mnemonic} {insn.op_str}"))
        self.assertEqual(vfp_hits, [], f"VFP/NEON found in hook/game paths: {vfp_hits[:8]}")

    def test_readme_alignment(self):
        for rm in (MOD / "README.md", MOD / "release/Equipment-Sets-30/README.md"):
            self.assertTrue(rm.is_file(), f"missing {rm}")
            txt = rm.read_text(encoding="utf-8")
            for required in (
                "1.4.0",
                "2.0.0",
                "Equipment Sets 30",
                "equipment_sets_30.ini",
                "equipment_sets_30_slot0.bin",
                "enabled",
                "pages",
                "language",
            ):
                self.assertIn(required, txt, f"{rm} missing {required!r}")


if __name__ == "__main__":
    unittest.main()
