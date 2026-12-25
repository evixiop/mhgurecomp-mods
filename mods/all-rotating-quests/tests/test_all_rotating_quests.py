#!/usr/bin/env python3
"""All Rotating Quests 离线验证测试。

用法:
    D:/Software/miniconda/envs/mh/python.exe mods/all-rotating-quests/tests/test_all_rotating_quests.py -v
"""
from __future__ import annotations

import re
import struct
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "common"))

from mhgu.menu_font import check as check_font  # noqa: E402
from mhgu.paths import MAIN_IMAGE, mod_dir, plugin_elf  # noqa: E402

MOD = mod_dir("all-rotating-quests")
HOOKS_RS = MOD / "plugin/src/hooks.rs"
LIB_RS = MOD / "plugin/src/lib.rs"
TEXT_RS = MOD / "plugin/src/text.rs"
MOD_README = MOD / "README.md"
REL_README = MOD / "release/All-Rotating-Quests/README.md"

sys.path.insert(0, str(MOD / "scripts"))
from build_menu_font import FONT  # noqa: E402


def parse_const_u32(src: str, name: str) -> int:
    m = re.search(rf"pub\s+const\s+{re.escape(name)}\s*:\s*u32\s*=\s*([^;]+);", src)
    assert m is not None, f"missing const {name}"
    expr = m.group(1).strip().replace("_", "")
    if "<<" in expr:
        a, b = expr.split("<<", 1)
        return int(a.strip(), 0) << int(b.strip(), 0)
    return int(expr, 0)


def parse_prologue(src: str, name: str) -> tuple[int, int]:
    m = re.search(rf"pub\s+const\s+{re.escape(name)}\s*:\s*\[u32;\s*2\]\s*=\s*\[\s*([^,]+),\s*([^\]]+)\];", src)
    assert m is not None, f"missing prologue {name}"
    return (int(m.group(1).strip().replace("_", ""), 0), int(m.group(2).strip().replace("_", ""), 0))


def parse_anchors(src: str) -> list[tuple[int, int, int]]:
    m = re.search(r"pub\s+const\s+TABLE_ANCHORS\s*:[^=]+=\s*\[(.*?)\];", src, re.S)
    assert m is not None, "missing TABLE_ANCHORS"
    out = []
    for idx_s, qid_s, meta_s in re.findall(r"\(\s*(\d+)\s*,\s*(\d+)\s*,\s*(0x[0-9a-fA-F_]+)\s*\)", m.group(1)):
        out.append((int(idx_s), int(qid_s), int(meta_s.replace("_", ""), 0)))
    return out


def parse_single_quest_map(src: str) -> dict[int, tuple[int, int, int]]:
    m = re.search(r"fn\s+single_quest_bit\s*\([^)]*\)[^{]*\{(.*?)^\}", src, re.S | re.M)
    assert m is not None, "missing single_quest_bit"
    body = m.group(1)
    prereqs = {
        "0": 0,
        "PREREQ_V6_KIRIN": parse_const_u32(src, "PREREQ_V6_KIRIN"),
        "PREREQ_V10_VALSTRAX": parse_const_u32(src, "PREREQ_V10_VALSTRAX"),
        "PREREQ_G4_VALSTRAX": parse_const_u32(src, "PREREQ_G4_VALSTRAX"),
    }
    mapping: dict[int, tuple[int, int, int]] = {}
    for q_s, w_s, sh_s, pre_s in re.findall(
        r"(\d+)\s*=>\s*Some\(\s*\(\s*([01])\s*,\s*1\s*<<\s*(\d+)\s*,\s*([A-Z0-9_]+)\s*\)\s*\)",
        body,
    ):
        qid = int(q_s)
        assert qid not in mapping, f"duplicate quest_id {qid}"
        mapping[qid] = (int(w_s), 1 << int(sh_s), prereqs[pre_s])
    return mapping


def decode_ldr_pc_got(mem: bytes, ldr_off: int, use_off: int) -> int:
    w = struct.unpack_from("<I", mem, ldr_off)[0]
    imm = w & 0xFFF
    lit = struct.unpack_from("<i", mem, ldr_off + 8 + imm)[0]
    got_entry = (use_off + 8 + lit) & 0xFFFFFFFF
    return struct.unpack_from("<I", mem, got_entry)[0]


def decode_add_pc_target(mem: bytes, ldr_off: int, add_off: int) -> int:
    w = struct.unpack_from("<I", mem, ldr_off)[0]
    imm = w & 0xFFF
    lit = struct.unpack_from("<i", mem, ldr_off + 8 + imm)[0]
    return (add_off + 8 + lit) & 0xFFFFFFFF


class StaticSourceTests(unittest.TestCase):
    def test_bitmask_partition_and_single_map_consistency(self):
        src = HOOKS_RS.read_text(encoding="utf-8")
        uncond_lo = parse_const_u32(src, "UNCOND_LO")
        uncond_hi = parse_const_u32(src, "UNCOND_HI")
        cond_618_lo = parse_const_u32(src, "COND_618_LO")
        cond_v10_hi = parse_const_u32(src, "COND_V10_VALSTRAX_HI")
        cond_g4_hi = parse_const_u32(src, "COND_G4_VALSTRAX_HI")

        story_lo = 0x0000_00FF  # idx 0..=7
        story_hi = (1 << (35 - 32)) | (1 << (50 - 32))  # idx 35, 50

        # 互不重叠
        self.assertEqual(uncond_lo & cond_618_lo, 0)
        self.assertEqual((uncond_lo | cond_618_lo) & story_lo, 0)
        self.assertEqual(uncond_hi & cond_v10_hi, 0)
        self.assertEqual(uncond_hi & cond_g4_hi, 0)
        self.assertEqual(cond_v10_hi & cond_g4_hi, 0)
        self.assertEqual((uncond_hi | cond_v10_hi | cond_g4_hi) & story_hi, 0)

        # 恰好覆盖全部 51 位 (0..=50)
        self.assertEqual(uncond_lo | cond_618_lo | story_lo, 0xFFFF_FFFF)
        self.assertEqual(uncond_hi | cond_v10_hi | cond_g4_hi | story_hi, 0x0007_FFFF)

        # 41 项轮换 + 10 项剧情 = 51
        rotating_count = (
            uncond_lo.bit_count()
            + uncond_hi.bit_count()
            + cond_618_lo.bit_count()
            + cond_v10_hi.bit_count()
            + cond_g4_hi.bit_count()
        )
        self.assertEqual(rotating_count, 41)
        self.assertEqual(story_lo.bit_count() + story_hi.bit_count(), 10)

        # single_quest_bit 映射与掩码位完全一致
        qmap = parse_single_quest_map(src)
        self.assertEqual(len(qmap), 41)
        rebuilt_lo, rebuilt_hi = 0, 0
        for _qid, (word, bit, _prereq) in qmap.items():
            if word == 0:
                self.assertEqual(rebuilt_lo & bit, 0)
                rebuilt_lo |= bit
            else:
                self.assertEqual(rebuilt_hi & bit, 0)
                rebuilt_hi |= bit
        self.assertEqual(rebuilt_lo, uncond_lo | cond_618_lo)
        self.assertEqual(rebuilt_hi, uncond_hi | cond_v10_hi | cond_g4_hi)

    def test_font_coverage_and_release_sync(self):
        self.assertEqual(check_font(FONT), [])

    def test_readme_documents_version_config_and_addresses(self):
        for readme in (MOD_README, REL_README):
            self.assertTrue(readme.is_file(), f"missing {readme}")
            txt = readme.read_text(encoding="utf-8")
            for token in ("1.4.0", "2.0.0", "All Rotating Quests", "all_rotating_quests.ini", "enabled", "language"):
                self.assertIn(token, txt, f"{readme} missing {token}")
        main_txt = MOD_README.read_text(encoding="utf-8")
        for addr in ("0x54af8c", "0x54b994", "0x54d9ec", "0x523da4", "0x162cde4", "0x35d4"):
            self.assertIn(addr, main_txt.lower(), f"README missing evidence address {addr}")


class MainImageEvidenceTests(unittest.TestCase):
    mem: bytes

    @classmethod
    def setUpClass(cls):
        if not MAIN_IMAGE.is_file():
            raise unittest.SkipTest(f"缺少解包主镜像 {MAIN_IMAGE}（未放置 extracted/）")
        cls.mem = MAIN_IMAGE.read_bytes()

    def u32(self, off: int) -> int:
        return struct.unpack_from("<I", self.mem, off)[0]

    def test_function_prologues_match_image(self):
        src = HOOKS_RS.read_text(encoding="utf-8")
        checks = (
            ("FN_QUEST_VISIBLE", "PROLOGUE_QUEST_VISIBLE"),
            ("FN_QLIST_FILL", "PROLOGUE_QLIST_FILL"),
            ("FN_COUNT_VISIBLE", "PROLOGUE_COUNT_VISIBLE"),
            ("FN_IS_CLEARED", "PROLOGUE_IS_CLEARED"),
        )
        for fn_name, pro_name in checks:
            off = parse_const_u32(src, fn_name)
            w0, w1 = parse_prologue(src, pro_name)
            self.assertEqual((self.u32(off), self.u32(off + 4)), (w0, w1), fn_name)

        # 同时核验随机重摇函数入口及 RNG 调用点
        self.assertEqual((self.u32(0x54B1C4), self.u32(0x54B1C8)), (0xE92D4FF0, 0xE24DD054))
        w_bl = self.u32(0x54B2F4)
        self.assertEqual(w_bl & 0x0F000000, 0x0B000000)
        imm24 = w_bl & 0xFFFFFF
        if imm24 & 0x800000:
            imm24 -= 0x1000000
        self.assertEqual((0x54B2F4 + 8 + (imm24 << 2)) & 0xFFFFFFFF, 0x3F8344)

    def test_globals_and_bitmask_offset_in_all_three_readers(self):
        src = HOOKS_RS.read_text(encoding="utf-8")
        g_savedata = parse_const_u32(src, "G_SAVEDATA")
        g_quest_open = parse_const_u32(src, "G_QUEST_OPEN")
        table_off = parse_const_u32(src, "TABLE_RANDOM_QUESTS")
        mask_off = parse_const_u32(src, "SAVEDATA_ROTATE_MASK_OFF")

        self.assertEqual(decode_ldr_pc_got(self.mem, 0x54B080, 0x54B088), g_savedata)
        self.assertEqual(decode_ldr_pc_got(self.mem, 0x54B010, 0x54B018), g_quest_open)
        self.assertEqual(decode_ldr_pc_got(self.mem, 0x523DAC, 0x523DB8), g_quest_open)

        # 三处读取点均引用同一个静态表 main+0x162cde4 且均用 movw #0x35d4 读位图
        self.assertEqual(decode_add_pc_target(self.mem, 0x54B034, 0x54B040), table_off)
        self.assertEqual(decode_add_pc_target(self.mem, 0x54BCB4, 0x54BCB8), table_off)
        self.assertEqual(decode_add_pc_target(self.mem, 0x54DA4C, 0x54DA50), table_off)

        for movw_off in (0x54B094, 0x54BE08, 0x54DAE8):
            w = self.u32(movw_off)
            self.assertEqual(w & 0x0FF00000, 0x03000000, f"expected movw at {movw_off:#x}")
            imm = ((w & 0xF0000) >> 4) | (w & 0xFFF)
            self.assertEqual(imm, mask_off, f"movw imm mismatch at {movw_off:#x}")

    def test_all_51_table_entries_match_masks_anchors_and_single_map(self):
        src = HOOKS_RS.read_text(encoding="utf-8")
        table_off = parse_const_u32(src, "TABLE_RANDOM_QUESTS")
        uncond_lo = parse_const_u32(src, "UNCOND_LO")
        uncond_hi = parse_const_u32(src, "UNCOND_HI")
        cond_618_lo = parse_const_u32(src, "COND_618_LO")
        cond_v10_hi = parse_const_u32(src, "COND_V10_VALSTRAX_HI")
        cond_g4_hi = parse_const_u32(src, "COND_G4_VALSTRAX_HI")
        qmap = parse_single_quest_map(src)

        # 核验启动锚点
        for idx, qid, meta in parse_anchors(src):
            self.assertEqual(self.u32(table_off + idx * 8), qid, f"anchor[{idx}] qid")
            self.assertEqual(self.u32(table_off + idx * 8 + 4), meta, f"anchor[{idx}] meta")

        # 逐条核对全部 51 项
        for i in range(0x33):
            qid, prob, mode, param = struct.unpack_from("<IBBH", self.mem, table_off + i * 8)
            word = i >> 5
            bit = 1 << (i & 31)
            is_story = mode in (1, 2, 6) or (mode == 7 and prob == 0)
            if is_story:
                self.assertNotIn(qid, qmap, f"story entry [{i}] q={qid} must not be forced")
                if word == 0:
                    self.assertEqual((uncond_lo | cond_618_lo) & bit, 0)
                else:
                    self.assertEqual((uncond_hi | cond_v10_hi | cond_g4_hi) & bit, 0)
                continue

            self.assertIn(qid, qmap, f"rotating entry [{i}] q={qid} missing from single_quest_bit")
            got_w, got_bit, got_prereq = qmap[qid]
            self.assertEqual((got_w, got_bit), (word, bit), f"bit mismatch for [{i}] q={qid}")
            if mode in (0, 4, 5):
                self.assertEqual(got_prereq, 0)
                self.assertNotEqual((uncond_lo if word == 0 else uncond_hi) & bit, 0)
            elif mode == 3:
                prereq_qid = self.u32(table_off + param * 8)
                self.assertEqual(got_prereq, prereq_qid)
                self.assertNotEqual(cond_618_lo & bit, 0)
            elif mode == 7:
                if param > 0:
                    # G4 天彗龙首战头项 (prob=25)
                    self.assertEqual(qid, 11401)
                    self.assertEqual(got_prereq, 0)
                    self.assertNotEqual(uncond_hi & bit, 0)
                elif 36 <= i <= 39:
                    self.assertEqual(got_prereq, 1005)
                    self.assertNotEqual(cond_v10_hi & bit, 0)
                elif 47 <= i <= 49:
                    self.assertEqual(got_prereq, 11401)
                    self.assertNotEqual(cond_g4_hi & bit, 0)
                else:
                    self.fail(f"unexpected mode=7 entry [{i}] q={qid}")
            else:
                self.fail(f"unexpected mode={mode} at [{i}]")


class BuiltElfSafetyTests(unittest.TestCase):
    def test_hook_detours_contain_no_vfp_or_neon(self):
        elf = plugin_elf("all_rotating_quests")
        if not elf.is_file():
            self.skipTest(f"未构建 {elf}")
        try:
            import capstone  # type: ignore
        except ImportError:
            self.skipTest("缺少 capstone 模块")

        data = elf.read_bytes()
        shoff = struct.unpack_from("<I", data, 0x20)[0]
        shentsize = struct.unpack_from("<H", data, 0x2E)[0]
        shnum = struct.unpack_from("<H", data, 0x30)[0]
        secs = [struct.unpack_from("<10I", data, shoff + i * shentsize) for i in range(shnum)]
        symtab = next((s for s in secs if s[1] == 2), None)  # SHT_SYMTAB
        if symtab is None:
            self.skipTest("ELF 已剥离 .symtab")
        strtab = secs[symtab[6]]
        text_sec = next((s for s in secs if s[1] == 1 and (s[2] & 4)), None)
        assert text_sec is not None
        text_vaddr, text_off = text_sec[3], text_sec[4]

        md = capstone.Cs(capstone.CS_ARCH_ARM, capstone.CS_MODE_ARM)
        checked = 0
        for j in range(symtab[5] // 16):
            n_off, val, sz, info, _other, shndx = struct.unpack_from("<3I2BH", data, symtab[4] + j * 16)
            if (info & 0xF) != 2 or sz == 0 or shndx == 0:
                continue
            end = data.index(b"\0", strtab[4] + n_off)
            sym = data[strtab[4] + n_off : end].decode(errors="replace")
            if not any(
                k in sym
                for k in (
                    "detour_quest_visible",
                    "detour_qlist_fill",
                    "detour_count_visible",
                    "BitmaskGuard",
                    "compute_full_mask",
                    "is_quest_cleared",
                    "mapped_impl",
                )
            ):
                continue
            checked += 1
            file_off = text_off + ((val & ~1) - text_vaddr)
            code = data[file_off : file_off + sz]
            for ins in md.disasm(code, val & ~1):
                self.assertFalse(
                    ins.mnemonic.startswith("v"),
                    f"hook 路径 {sym} 含 VFP/NEON 指令: {ins.address:#x} {ins.mnemonic} {ins.op_str}",
                )
        self.assertGreaterEqual(checked, 3, "未能定位到 3 个 hook detour 符号")


if __name__ == "__main__":
    unittest.main()
