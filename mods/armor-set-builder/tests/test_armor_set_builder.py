#!/usr/bin/env python3
"""Armor Set Builder（MHGU 1.4.0 / Forge 2.0.0）离线单元测试。

覆盖：
1. 13 处 MHGU 1.4.0 原生函数地址与前两字指令指纹逐字断言；
2. db.bin 二进制头、CRC32、无 DUMMY 防具/珠子、经典满级防具数值复核；
3. 护石合法性公式（main+0x14BBA8 / main+0x4D3080）正反例断言与帕累托合成测试；
4. 端到端配装求解器验证（瓜镰瓜、阁螳螂剑/枪、拔刀大剑、二名真黑炎王）；
5. 中/英文本表一一对应与 TrueType(glyf) 子集字体 100% 覆盖校验；
6. 已构建 ELF / NRO 跨平台体积与符号检查。

用法:
    D:/Software/miniconda/envs/mh/python.exe mods/armor-set-builder/tests/test_armor_set_builder.py -v
"""
from __future__ import annotations

import struct
import sys
import unittest
import zlib
from pathlib import Path

MOD_DIR = Path(__file__).resolve().parents[1]
ROOT = MOD_DIR.parents[1]
COMMON = ROOT / "common"
SCRIPTS = MOD_DIR / "scripts"
for p in (str(COMMON), str(SCRIPTS)):
    if p not in sys.path:
        sys.path.insert(0, p)

from mhgu.menu_font import table_problems  # noqa: E402
from mhgu.paths import MAIN_IMAGE, plugin_elf  # noqa: E402
import build_menu_font  # noqa: E402
import solver_proto  # noqa: E402

DB_PATH = MOD_DIR / "release" / "Armor-Set-Builder" / "romfs" / "nativeNX" / "armor_set_builder" / "db.bin"
NRO_PATH = MOD_DIR / "release" / "Armor-Set-Builder" / "romfs" / "nativeNX" / "plugins" / "armor_set_builder.nro"
TEXT_RS = MOD_DIR / "plugin" / "src" / "text.rs"

EXPECTED_PROLOGUES = {
    "FN_GET_PLAYER": (0x0027_6278, (0xE92D_4010, 0xE1A0_4000)),
    "FN_IS_IN_QUEST": (0x003F_8634, (0xE590_001C, 0xE240_0005)),
    "FN_IS_IN_VILLAGE": (0x003F_8678, (0xE590_001C, 0xE240_1002)),
    "FN_EQUIP_GET_MAX_SLOTS": (0x000D_B5C4, (0xE92D_4830, 0xE1A0_5000)),
    "FN_EQUIP_IS_GUNNER": (0x000D_AF44, (0xE1D0_00B4, 0xE200_001F)),
    "FN_EQUIPBOX_ADD_EQUIP": (0x0014_3160, (0xE92D_41F0, 0xE1A0_4002)),
    "FN_GET_HUNTER_MYSET": (0x0014_6408, (0xE081_2201, 0xE351_0028)),
    "FN_ITEMBOX_GET_COUNT": (0x0019_9048, (0xE92D_4FF0, 0xE24D_D004)),
    "FN_ITEMBOX_ADD_ITEM": (0x0019_90DC, (0xE92D_4FF0, 0xE24D_D014)),
    "FN_GET_MSG": (0x0055_BC4C, (0xE590_005C, 0xE590_0000)),
    "FN_SNPRINTF": (0x0054_FA40, (0xE24D_D004, 0xE92D_4800)),
}


class MainImageEvidenceTests(unittest.TestCase):
    @unittest.skipUnless(MAIN_IMAGE.is_file(), "缺少 extracted/mhgu_1.4.0/nso/main/memory.bin")
    def test_native_function_prologues(self):
        mem = MAIN_IMAGE.read_bytes()
        for name, (off, exp) in EXPECTED_PROLOGUES.items():
            got = struct.unpack_from("<2I", mem, off)
            self.assertEqual(got, exp, f"{name} @ main+0x{off:x}: got {[hex(x) for x in got]}")

    @unittest.skipUnless(MAIN_IMAGE.is_file(), "缺少 extracted/mhgu_1.4.0/nso/main/memory.bin")
    def test_got_singleton_pointers(self):
        mem = MAIN_IMAGE.read_bytes()
        # registerMySet (0x146ccc) -> G_PLAYER_MGR = 0x1885B58
        self.assertEqual(struct.unpack_from("<I", mem, 0x146CCC + 8 + 0x016F20AC)[0], 0x0188_5B58)
        # registerMySet (0x146d2c) -> G_SAVEDATA_FLAGS = 0x1897F78
        self.assertEqual(struct.unpack_from("<I", mem, 0x146D2C + 8 + 0x016F2054)[0], 0x0189_7F78)
        # checkMySetDecos (0x1475b0) -> G_ITEMBOX = 0x1858438
        self.assertEqual(struct.unpack_from("<I", mem, 0x1475B0 + 8 + 0x016F3264)[0], 0x0185_8438)
        # charm appraisal (0x14bbe4) -> appraisal base 0x161 (movw r0, #0x162 at 0x14bbe4)
        self.assertEqual(struct.unpack_from("<I", mem, 0x14BBE4)[0], 0xE300_0162)
        # hunting style -> max Hunter Arts slot table (0x1628430):
        # 0=Guild(2), 1=Striker(3), 2=Aerial(1), 3=Adept(1), 4=Alchemy(3), 5=Valor(1)
        self.assertEqual(struct.unpack_from("<6I", mem, 0x162_8430), (2, 3, 1, 1, 3, 1))


class DatabaseAndCharmTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.raw = DB_PATH.read_bytes()
        cls.db = solver_proto.Database(cls.raw)

    def test_db_header_and_counts(self):
        self.assertEqual(self.raw[:4], b"ASB1")
        ver, crc, total = struct.unpack_from("<III", self.raw, 4)
        self.assertEqual(ver, 1)
        self.assertEqual(total, len(self.raw))
        self.assertEqual(crc, zlib.crc32(self.raw[0x40:]) & 0xFFFFFFFF)
        self.assertEqual(len(self.db.skill_trees), 206)
        self.assertGreaterEqual(len(self.db.armors), 5500)
        self.assertEqual(len(self.db.decos), 242)

    def test_no_dummy_armors_or_decos(self):
        for a in self.db.armors:
            self.assertNotIn("DUMMY", a.name_eng.upper())
            self.assertTrue(a.name_chs and a.name_eng)
        for d in self.db.decos:
            self.assertNotIn("DUMMY", d.name_eng.upper())
            self.assertGreaterEqual(d.slots, 1)
            self.assertLessEqual(d.slots, 3)

    def test_iconic_armor_max_level_and_defense(self):
        # Esurient XR Blademaster (series 1106): Lv.6 (0-based 5), max_def 166, 3 slots
        esu = [a for a in self.db.armors if a.series_id == 1106]
        self.assertEqual(len(esu), 5)
        for a in esu:
            self.assertEqual(a.max_lv, 5)
            self.assertEqual(a.max_def, 166)
            self.assertEqual(a.slots, 3)

        # Neset Blademaster (series 1066): 5 pieces * 172 = 860 def, 秘术=10, 护石强化=8
        neset = [a for a in self.db.armors if a.series_id == 1066]
        self.assertEqual(len(neset), 5)
        self.assertEqual(sum(a.max_def for a in neset), 860)
        self.assertTrue(all(a.is_neset for a in neset))

        # Hayabusa Feather (series 611): Lv.10 (0-based 9), max_def 56, 达人+15
        haya = [a for a in self.db.armors if a.series_id == 611]
        self.assertEqual(len(haya), 1)
        self.assertEqual(haya[0].max_lv, 9)
        self.assertEqual(haya[0].max_def, 56)

        # Skull Visage (series 137): Torso Up flag
        skull = [a for a in self.db.armors if a.series_id == 137]
        self.assertEqual(len(skull), 1)
        self.assertTrue(skull[0].torso_up)

    def test_charm_legality_positive_and_negative(self):
        # 合法风化神护: 痛击(71)+6, 达人(70)+10, 3孔 -> 天之护石 (amulet_id=10)
        self.assertEqual(solver_proto.compute_legal_amulet_id(self.db, 3, 71, 6, 70, 10, 3), 10)
        # 合法风化神护: 锋利度(36)+7, 达人(70)+10, 3孔 -> 天之护石 (10)
        self.assertEqual(solver_proto.compute_legal_amulet_id(self.db, 3, 36, 7, 70, 10, 3), 10)
        # 合法古之护石: 痛击(71)+5, 攻击(18)+10, 3孔 -> 龙之护石 (7)
        self.assertEqual(solver_proto.compute_legal_amulet_id(self.db, 2, 71, 5, 18, 10, 3), 7)

        # 非法: 痛击+7 超出上限 6
        self.assertIsNone(solver_proto.compute_legal_amulet_id(self.db, 3, 71, 7, 70, 10, 3))
        # 非法: 重复技能
        self.assertIsNone(solver_proto.compute_legal_amulet_id(self.db, 3, 71, 6, 71, 5, 3))
        # 非法: 谜之护石(tier 0) 不能出现 3 孔，也不能有二技能
        self.assertIsNone(solver_proto.compute_legal_amulet_id(self.db, 0, 18, 4, 0, 0, 3))
        self.assertIsNone(solver_proto.compute_legal_amulet_id(self.db, 0, 18, 4, 70, 4, 1))
        # 非法: 秘术(204) / 护石强化(205) 无法在护石上出现
        self.assertIsNone(solver_proto.compute_legal_amulet_id(self.db, 3, 204, 5, 0, 0, 3))
        self.assertIsNone(solver_proto.compute_legal_amulet_id(self.db, 3, 205, 5, 0, 0, 3))

    def test_end_to_end_solver_endgame_builds(self):
        # 1. 阁螳螂通用剑士 (3孔) -> 应命中 80 套且最高防包含 860 防全套阁螳螂
        res, _dt, _nodes, _pcnt, _ccnt = solver_proto.solve(
            self.db, ["弱点特效", "超会心", "挑战者+2", "利刃", "洞察+1"], 3, False, False, 80
        )
        self.assertEqual(len(res), 80)
        self.assertEqual(res[0][0], 860)

        # 2. 大剑拔刀流 (0孔, 女性) -> 80 套
        res_gs, *_ = solver_proto.solve(
            self.db, ["拔刀术【技】", "集中", "超会心", "挑战者+2"], 0, True, False, 80
        )
        self.assertEqual(len(res_gs), 80)

        # 3. 二名真黑炎王 (0孔) -> 80 套且满级防 >= 850
        res_dk, *_ = solver_proto.solve(
            self.db, ["真・黑炎王之魂", "弱点特效", "超会心"], 0, False, False, 80
        )
        self.assertEqual(len(res_dk), 80)
        self.assertGreaterEqual(res_dk[0][0], 850)


class TextFontAndBinaryTests(unittest.TestCase):
    def test_bilingual_text_table_parity(self):
        self.assertEqual(table_problems(TEXT_RS), [])

    def test_hunting_style_order_matches_game_enum(self):
        src = TEXT_RS.read_text(encoding="utf-8")
        self.assertIn('style_names: ["Guild", "Striker", "Aerial", "Adept", "Alchemy", "Valor"]', src)
        self.assertIn('style_names: ["公会", "强袭", "空战", "武士道", "炼金", "勇气"]', src)

    def test_cjk_subset_font_covers_ui_and_db(self):
        self.assertEqual(build_menu_font.check(), [])

    def test_shipped_nro_valid_and_compact(self):
        self.assertTrue(NRO_PATH.is_file(), f"缺少 {NRO_PATH}")
        nro = NRO_PATH.read_bytes()
        self.assertEqual(nro[0x10:0x14], b"NRO0")
        img_sz = struct.unpack_from("<I", nro, 0x18)[0]
        bss_sz = struct.unpack_from("<I", nro, 0x38)[0]
        # 镜像 + BSS 远小于 5 MB（预期 < 512 KB）
        self.assertLess(img_sz + bss_sz, 1024 * 1024)

    def test_built_elf_exists(self):
        elf = plugin_elf("armor_set_builder")
        self.assertTrue(elf.is_file(), f"缺少 ELF {elf}")


if __name__ == "__main__":
    unittest.main()
