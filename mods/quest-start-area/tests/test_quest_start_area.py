#!/usr/bin/env python3
"""quest-start-area 离线测试：用 memory.bin、romfs 与编译产物 ELF 复核全部地址、指令字、完整地图表与零 VFP。

用法: python mods/quest-start-area/tests/test_quest_start_area.py -v
缺 extracted/ 或未本地构建 ELF 时对应镜像/文件用例跳过。
"""
from __future__ import annotations

import re
import struct
import sys
import unittest
import zlib
from pathlib import Path

MOD = Path(__file__).resolve().parents[1]
ROOT = MOD.parents[1]
sys.path.insert(0, str(ROOT / "common"))
sys.path.insert(0, str(ROOT / "scripts/re"))
from mhgu.menu_font import code_only  # noqa: E402
from mhgu.paths import MAIN_IMAGE, ROMFS, plugin_elf  # noqa: E402

SRC = MOD / "plugin/src"
AREAS_RS = SRC / "areas.rs"
QUEST_RS = SRC / "quest.rs"
LIB_RS = SRC / "lib.rs"
CARGO_TOML = MOD / "plugin/Cargo.toml"
ELF = plugin_elf("quest_start_area")

HOOK_START = 0x3AD988
HOOK_ACCEPT = 0x784E94
START_TABLE = 0x1753B60
MAP_COUNT = 28

# memory.bin 地址 -> 指令字（见 README.md 与 areas.rs / quest.rs 文档）
INSNS = {
    # calc_start_area
    0x3AD988: 0xE92D4BF0,  # push {r4-r8, sb, fp, lr}
    0x3AD9A0: 0xE1D601D0,  # ldrsb r0, [r6, #0x10]
    0x3AD9DC: 0xE6EF7074,  # uxtb r7, r4
    0x3AD9E0: 0xE357001B,  # cmp r7, #0x1b
    0x3AD9E8: 0xE1D601D1,  # ldrsb r0, [r6, #0x11]
    # accept_quest & callers
    0x784E94: 0xE92D41F0,  # push {r4-r8, lr}
    0x784EC8: 0xE5806D68,  # str r6, [r0, #0xd68]
    0x784ECC: 0xEBF0E0CB,  # bl #0x3bd200
    0x784EE0: 0xEBF0D464,  # bl #0x3ba078
    0x54C860: 0xEB08E18B,  # Quest Counter -> bl #0x784e94
    0x77F44C: 0xEB001690,  # Quest Board -> bl #0x784e94
    # sQuest / sMhResource / rQuestData lookup
    0x3BA50C: 0xE92D48F0,  # sQuest::find_quest_res
    0x39B848: 0xE1A02000,  # rQuestData::get(index)
    0x152C68: 0xE92D4070,  # sMhResource::find_loaded
}

# 三处 PC 相对取表: (literal 地址, add pc 指令地址)
TABLE_REFS = ((0x3ADBC0, 0x3ADA28), (0x3ADBB4, 0x3ADA4C), (0x3ADBC8, 0x3ADB84))

# PIC GOT 单例解析: (ldr pc 指令, ldr [pc, rX] 指令, 期望 BSS 地址)
SINGLETON_REFS = (
    (0x784E9C, 0x784EB0, 0x188AE38),  # sQuest in accept_quest
    (0x3BA428, 0x3BA430, 0x188AE38),  # sQuest in 0x3BA3C8
    (0x3BA47C, 0x3BA494, 0x18571E8),  # sMhResource in 0x3BA3C8
)


def parse_rust_map_table() -> list[tuple[int, int | None, int | None, int | None] | None]:
    text = code_only(AREAS_RS)
    body = text.split("MAP_TABLE", 1)[1].split("];", 1)[0]
    body = body.split("=", 1)[1]
    out: list[tuple[int, int | None, int | None, int | None] | None] = []
    rx = re.compile(
        r"None|map\(\s*(\d+)\s*,\s*(None|Some\(\d+\))\s*,\s*(None|Some\(\d+\))\s*,\s*(None|Some\(\d+\))\s*\)"
    )

    def opt(tok: str) -> int | None:
        return None if tok == "None" else int(tok[5:-1])

    for m in rx.finditer(body):
        if m.group(0) == "None":
            out.append(None)
        else:
            out.append((int(m.group(1)), opt(m.group(2)), opt(m.group(3)), opt(m.group(4))))
    return out


def parse_sis_exits(raw: bytes) -> list[int]:
    """解析 SIS v6 文件中的 arr1（区域切换触发器）目标区域列表。"""
    pos = 0
    magic, ver = struct.unpack_from("<4sI", raw, pos)
    assert magic == b"SIS\x00" and ver == 6
    pos += 8 + 16  # header + default spawn (3f + u32)
    (c0,) = struct.unpack_from("<I", raw, pos)
    pos += 4 + c0 * 28
    (c1,) = struct.unpack_from("<I", raw, pos)
    pos += 4
    exits = []
    for _ in range(c1):
        _fid, _x, _y, _z, attr, _r1, _r2 = struct.unpack_from("<4fI2f", raw, pos)
        pos += 28
        exits.append((attr >> 8) & 0xFF)
    return exits


def arc_entries(path: Path) -> tuple[bytes, list[tuple[str, int, int, int]]]:
    data = path.read_bytes()
    _magic, _ver, count = struct.unpack_from("<4sHH", data, 0)
    off = 12 if data[8:12] == b"\x00\x00\x00\x00" else 8
    ents = []
    for _ in range(count):
        name = data[off:off + 64].split(b"\x00", 1)[0].decode("ascii", "replace")
        thash, csz, _usz, foff = struct.unpack_from("<IIII", data, off + 64)
        ents.append((name, thash, csz, foff))
        off += 80
    return data, ents


@unittest.skipUnless(MAIN_IMAGE.exists(), "需要 extracted/ 里的 memory.bin")
class ImageTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.img = MAIN_IMAGE.read_bytes()

    def u32(self, off: int) -> int:
        return struct.unpack_from("<I", self.img, off)[0]

    def test_instructions(self):
        for addr, word in INSNS.items():
            self.assertEqual(self.u32(addr), word, hex(addr))
        src = LIB_RS.read_text(encoding="utf-8")
        for name, off in (("CALC_START_AREA_PROLOGUE", HOOK_START), ("ACCEPT_QUEST_PROLOGUE", HOOK_ACCEPT)):
            w0, w1 = self.u32(off), self.u32(off + 4)
            self.assertIn(f"const {name}: [u32; 2] = [0x{w0:08X}, 0x{w1:08X}];", src)

    def test_start_table_address(self):
        for lit, add in TABLE_REFS:
            self.assertEqual(add + 8 + self.u32(lit), START_TABLE, hex(lit))

    def test_singleton_got_addresses(self):
        for ldr_pc, ldr_got, expected_bss in SINGLETON_REFS:
            w = self.u32(ldr_pc)
            imm = w & 0xFFF
            if not (w & (1 << 23)):
                imm = -imm
            lit_val = self.u32(ldr_pc + 8 + imm)
            got = (ldr_got + 8 + lit_val) & 0xFFFFFFFF
            bss = self.u32(got)
            self.assertEqual(bss, expected_bss, f"site {ldr_pc:#x} -> got {got:#x}")

        qsrc = QUEST_RS.read_text(encoding="utf-8")
        self.assertIn("pub const S_QUEST_PTR: u32 = 0x188AE38;", qsrc)
        self.assertIn("pub const S_MH_RESOURCE_PTR: u32 = 0x18571E8;", qsrc)

    def test_native_start_areas_are_within_full_table(self):
        """游戏自身随机出发表 main+0x1753B60 里的所有区域都必须落入完整地图表范围内。"""
        table = parse_rust_map_table()
        for m in range(MAP_COUNT):
            for k in range(3):
                p = self.u32(START_TABLE + m * 12 + k * 4)
                while p and self.img[p] != 0xFF:
                    area = self.img[p + 1]
                    self.assertIsNotNone(table[m], f"map {m} missing in MAP_TABLE")
                    self.assertLessEqual(area, table[m][0], f"map {m} native area {area} > table max")
                    p += 2


@unittest.skipUnless((ROMFS / "arc/stage/m01d").is_dir(), "需要 extracted/ 里的 romfs")
class RomfsMapTableTest(unittest.TestCase):
    def test_full_map_table_matches_romfs(self):
        """逐地图核对 aYY.arc、SIS、碰撞、mapUI 与 SIS 连通图，确认 MAP_TABLE 完全一致。"""
        table = parse_rust_map_table()
        self.assertEqual(len(table), MAP_COUNT)

        stage_root = ROMFS / "arc/stage"
        com_root = ROMFS / "loc/arc/stage/map_com"
        ui_root = ROMFS / "chS/arc/stage/mapUI"

        max_across_all = 0
        for m in range(MAP_COUNT):
            d_dir = stage_root / f"m{m:02d}d"
            a_arcs = {
                int(mo.group(1))
                for f in d_dir.iterdir()
                if (mo := re.fullmatch(r"a(\d+)\.arc", f.name))
            }
            n_dir = stage_root / f"m{m:02d}n"
            if n_dir.is_dir():
                n_arcs = {
                    int(mo.group(1))
                    for f in n_dir.iterdir()
                    if (mo := re.fullmatch(r"a(\d+)\.arc", f.name))
                }
                self.assertEqual(a_arcs, n_arcs, f"m{m:02d} day/night area mismatch")

            com_p = (stage_root / "map_com/m00.arc") if m == 0 else (com_root / f"m{m:02d}.arc")
            data, ents = arc_entries(com_p)
            sis_exits: dict[int, list[int]] = {}
            col_areas: set[int] = set()
            for name, th, csz, foff in ents:
                if th == 0x065375D5 and (mo := re.search(r"a(\d+)[dn]-info", name)):
                    sis_exits[int(mo.group(1))] = parse_sis_exits(zlib.decompress(data[foff:foff + csz]))
                elif th == 0x51FC779F and "a-g00" in name and "shell" not in name and (mo := re.search(r"a(\d+)[dn]", name)):
                    col_areas.add(int(mo.group(1)))

            ui_dir = ui_root / f"m{m:02d}d"
            ui_areas = (
                {
                    int(mo.group(1))
                    for f in ui_dir.iterdir()
                    if (mo := re.fullmatch(r"a(\d+)_ui_chS\.arc", f.name))
                }
                if ui_dir.is_dir()
                else set()
            )

            valid = a_arcs & set(sis_exits.keys()) & col_areas & ui_areas
            if m == 0:
                self.assertEqual(valid, set())
                self.assertIsNone(table[0])
                continue

            # 验证有效区域是连续的 0..=max_area
            max_a = max(valid)
            self.assertEqual(valid, set(range(max_a + 1)), f"m{m:02d} non-contiguous valid areas: {sorted(valid)}")
            max_across_all = max(max_across_all, max_a)

            # m26 3 区确实有 a03.arc 但缺少 SIS/碰撞/mapUI
            if m == 26:
                self.assertIn(3, a_arcs)
                self.assertNotIn(3, valid)

            # BFS 检查从营地 0 的可达性（单向秘境）与无出口战斗区
            vis = {0}
            queue = [0]
            while queue:
                u = queue.pop(0)
                for v in sis_exits.get(u, ()):
                    if v in valid and v not in vis:
                        vis.add(v)
                        queue.append(v)
            one_way = sorted(a for a in valid if a not in vis)
            no_exit = sorted(a for a in valid if not sis_exits.get(a))

            self.assertLessEqual(len(one_way), 1, f"m{m:02d} multiple one-way areas: {one_way}")
            self.assertLessEqual(len(no_exit), 1, f"m{m:02d} multiple no-exit areas: {no_exit}")

            entry = table[m]
            self.assertIsNotNone(entry, f"m{m:02d} should be Some in MAP_TABLE")
            rust_max, rust_secret, rust_no_exit, rust_phase = entry
            self.assertEqual(rust_max, max_a, f"m{m:02d} max_area")
            self.assertEqual(rust_secret, one_way[0] if one_way else None, f"m{m:02d} one_way_secret")
            self.assertEqual(rust_no_exit, no_exit[0] if no_exit else None, f"m{m:02d} no_exit_area")
            self.assertEqual(rust_phase, 2 if m == 26 else None, f"m{m:02d} phase_gated_area")

        area_max = int(re.search(r"pub const AREA_MAX: u32 = (\d+);", AREAS_RS.read_text(encoding="utf-8")).group(1))
        self.assertEqual(area_max, max_across_all)
        self.assertEqual(area_max, 12)


class SourceTest(unittest.TestCase):
    def test_hook_offsets_and_install(self):
        lib = LIB_RS.read_text(encoding="utf-8")
        for off in (HOOK_START, HOOK_ACCEPT):
            self.assertIn(f"offset = {off:#X}".replace("0X", "0x"), lib)
        self.assertIn("forge::install_hook!(base, calc_start_area);", lib)
        self.assertIn("forge::install_hook!(base, accept_quest);", lib)

    def test_table_length_and_area_max(self):
        table = parse_rust_map_table()
        self.assertEqual(len(table), MAP_COUNT)
        area_max = int(re.search(r"pub const AREA_MAX: u32 = (\d+);", AREAS_RS.read_text(encoding="utf-8")).group(1))
        self.assertEqual(area_max, max(e[0] for e in table if e is not None))

    def test_version_lock_and_no_code_patch(self):
        cargo = CARGO_TOML.read_text(encoding="utf-8")
        self.assertIn('version = "=2.0.0"', cargo)
        for path in SRC.glob("*.rs"):
            body = code_only(path)
            for forbidden in ("forge_patch_", "forge::patch", "Patch::", "forge::entry"):
                self.assertNotIn(forbidden, body, f"{path.name}: {forbidden}")

    def test_no_forge_reader(self):
        self.assertNotIn("Reader::read(&", (SRC / "config.rs").read_text(encoding="utf-8"))

    def test_no_panic_paths(self):
        paths = (
            LIB_RS,
            AREAS_RS,
            QUEST_RS,
            SRC / "toast.rs",
            SRC / "config.rs",
            SRC / "text.rs",
            ROOT / "common/forge/menu_font.rs",
            ROOT / "common/forge/mem.rs",
            ROOT / "common/forge/plugin_init.rs",
            ROOT / "common/forge/slider.rs",
        )
        for path in paths:
            text = code_only(path)
            for word in (".unwrap()", ".expect(", "panic!", "assert!", "unreachable!", "Reader::read("):
                self.assertNotIn(word, text, f"{path.name}: {word}")

    def test_menu_labels_from_text_table(self):
        """控件标签都在 text.rs 里，英文 / 中文各一条，`###` 之后的 ID 相同。"""
        text = (SRC / "text.rs").read_text(encoding="utf-8")
        for widget in ("enabled", "language", "area", "toast", "toast_scale", "type2", "diag"):
            self.assertEqual(text.count(f'###quest_start_area_{widget}"'), 2, widget)


@unittest.skipUnless(ELF.is_file(), "libquest_start_area.so 未在本地构建")
class ElfTest(unittest.TestCase):
    def test_zero_vfp_in_hooks(self):
        """两个 hook（calc_start_area / accept_quest）及其调用的纯整数路径绝不能含 VFP/NEON 指令。"""
        import forge_loader_check as flc
        from capstone import CS_ARCH_ARM, CS_MODE_ARM, Cs

        data = ELF.read_bytes()
        secs = flc.sections(data)
        syms = flc.elf_symbols(data, secs, 2)  # SHT_SYMTAB
        md = Cs(CS_ARCH_ARM, CS_MODE_ARM)

        # 检查 hook 函数体及 quest/areas 辅助函数
        want_substrings = ("calc_start_area", "accept_quest", "read_quest_info", "evaluate")
        checked = 0
        for s in syms:
            if s["size"] == 0:
                continue
            name = s["name"]
            if not any(sub in name for sub in want_substrings):
                continue
            # 仅检查代码段（.text）内的函数符号
            sec = next((x for x in secs if x["sname"] == ".text" and x["addr"] <= s["value"] < x["addr"] + x["size"]), None)
            if sec is None:
                continue
            checked += 1
            off = sec["off"] + (s["value"] - sec["addr"])
            for ins in md.disasm(data[off:off + s["size"]], s["value"]):
                self.assertFalse(
                    ins.mnemonic.startswith(("v", "f")),
                    f"VFP/NEON in {name} @ {ins.address:#x}: {ins.mnemonic} {ins.op_str}",
                )
        self.assertGreaterEqual(checked, 2, "expected to find at least calc_start_area and accept_quest in ELF")


if __name__ == "__main__":
    unittest.main()
