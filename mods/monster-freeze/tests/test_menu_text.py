"""monster-freeze 中文菜单: 文字表、字体模块接线、字体子集(做法同 monster-min-hp)。"""
from __future__ import annotations

import subprocess
import sys
import unittest
from pathlib import Path

MOD = Path(__file__).resolve().parents[1]
ROOT = MOD.parents[1]
sys.path.insert(0, str(ROOT / "common"))

from mhgu.menu_font import code_only, table_problems, text_table  # noqa: E402

LIB_RS = MOD / "plugin/src/lib.rs"
TEXT_RS = MOD / "plugin/src/text.rs"
FONT = MOD / "assets/monster-freeze-cjk.ttf"
FONT_PATH = "app:/nativeNX/monster_freeze/monster-freeze-cjk.ttf"
NRO = MOD / "release/Monster-Freeze/romfs/nativeNX/plugins/monster_freeze.nro"


class MenuTextTest(unittest.TestCase):
    def test_tables_parallel(self):
        self.assertEqual(table_problems(TEXT_RS), [])
        self.assertGreater(len(text_table(TEXT_RS, "EN_TEXT")), 10)

    def test_menu_wiring(self):
        lib = LIB_RS.read_text(encoding="utf-8")
        self.assertIn("text::ZH && font::push()", lib)  # 字体没就位时画英文表
        self.assertIn("font::pop(pushed)", lib)
        self.assertIn('imgui::tree_node(c"Monster Freeze")', lib)  # 节标题保持 ASCII
        self.assertIn('#[path = "../../../../common/forge/menu_font.rs"]\nmod font;', lib)
        self.assertIn(f'c"{FONT_PATH}"', lib)
        self.assertIn('pub extern "C" fn forge_onImGuiInit', lib)
        self.assertIn('font::init(ctx, FONT_PATH, "monster_freeze")', lib)
        # 菜单标签全部来自文字表, lib.rs 里不再有 `##monster_freeze` 的硬编码标签
        self.assertNotIn("##monster_freeze\"", code_only(LIB_RS))

    def test_config_keys_keep_old_order(self):
        """旧版本只有 enabled; language、diagnostic 依次追加在后面, 旧配置文件照常读取。"""
        lib = LIB_RS.read_text(encoding="utf-8")
        self.assertIn('[("enabled", 1), ("language", LANGUAGE_DEFAULT as i32), ("diagnostic", 0)]', lib)
        self.assertIn('("language", LANGUAGE.load(Relaxed) as i32)', lib)
        self.assertIn('("diagnostic", state::DIAGNOSTIC.load(Relaxed) as i32)', lib)

    def test_diagnostic_toggle_in_both_tables(self):
        text = TEXT_RS.read_text(encoding="utf-8")
        self.assertIn('c"Diagnostic log###monster_freeze_diagnostic"', text)
        self.assertIn('c"诊断日志###monster_freeze_diagnostic"', text)
        self.assertIn("imgui::checkbox(t.diagnostic, &mut diagnostic)", LIB_RS.read_text(encoding="utf-8"))


class FontTest(unittest.TestCase):
    def test_font_asset(self):
        r = subprocess.run([sys.executable, "-B", str(MOD / "scripts/build_menu_font.py"), "--check"],
                           capture_output=True, text=True, encoding="utf-8")
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)  # 覆盖全部菜单字, release/ 已同步
        self.assertTrue((MOD / "assets/OFL.txt").exists(), "OFL license missing")

    def test_font_has_truetype_outlines(self):
        """ImGui 用 stb_truetype, 它画不出 CID-keyed CFF —— 必须是 glyf 轮廓。"""
        sys.path.append(str(ROOT / ".test-deps"))
        try:
            from fontTools.ttLib import TTFont
        except ImportError:
            raise unittest.SkipTest("fontTools not installed")
        font = TTFont(FONT, lazy=True)
        self.assertIn("glyf", font)
        self.assertNotIn("CFF ", font)

    def test_nro_embeds_font_path(self):
        if not NRO.exists():
            raise unittest.SkipTest(f"missing {NRO}")
        data = NRO.read_bytes()
        self.assertIn(FONT_PATH.encode(), data)
        self.assertIn(b"forge_onImGuiInit", data)
        self.assertIn("冻结前两只".encode("utf-8"), data)


if __name__ == "__main__":
    unittest.main()
