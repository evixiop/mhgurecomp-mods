"""display-monster-hp 中文菜单: 文字表、字体模块接线、字体子集(做法同 monster-size)。

悬浮窗(overlay.rs)不在中文范围内: 它用 Forge 的拉丁字体, 这里也检查它没被菜单字体 / 中文表波及。
"""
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
OVERLAY_RS = MOD / "plugin/src/overlay.rs"
FONT = MOD / "assets/display-monster-hp-cjk.ttf"
FONT_PATH = "app:/nativeNX/display_monster_hp/display-monster-hp-cjk.ttf"
NRO = MOD / "release/Display-Monster-HP/romfs/nativeNX/plugins/display_monster_hp.nro"


class MenuTextTest(unittest.TestCase):
    def test_tables_parallel(self):
        self.assertEqual(table_problems(TEXT_RS), [])
        self.assertGreater(len(text_table(TEXT_RS, "EN_TEXT")), 10)

    def test_menu_wiring(self):
        lib = LIB_RS.read_text(encoding="utf-8")
        self.assertIn("text::ZH && font::push()", lib)  # 字体没就位时画英文表
        self.assertIn("font::pop(pushed)", lib)
        self.assertIn('imgui::tree_node(c"Display Monster HP")', lib)  # 节标题保持 ASCII
        self.assertIn('#[path = "../../../../common/forge/menu_font.rs"]\nmod font;', lib)
        self.assertIn(f'c"{FONT_PATH}"', lib)
        self.assertIn('font::init(ctx, FONT_PATH, "display_monster_hp")', lib)
        # 菜单标签全部来自文字表, lib.rs 里不再有 `##display_monster_hp` 的硬编码标签
        self.assertNotIn('##display_monster_hp"', code_only(LIB_RS))

    def test_single_imgui_init(self):
        """一个插件只能有一个 forge_onImGuiInit; 合并后仍设置加载器上下文(在 font::init 里)。"""
        sources = [p.read_text(encoding="utf-8") for p in (MOD / "plugin/src").glob("*.rs")]
        self.assertEqual(sum(s.count('pub extern "C" fn forge_onImGuiInit') for s in sources), 1)
        font_rs = (ROOT / "common/forge/menu_font.rs").read_text(encoding="utf-8")
        self.assertIn("igSetCurrentContext(ctx.cast())", font_rs.split("pub fn init", 1)[1].split("\n}", 1)[0])

    def test_overlay_untouched(self):
        """悬浮窗不压中文字体、不用菜单文字表, 文本保持 ASCII。"""
        overlay = code_only(OVERLAY_RS)
        self.assertTrue(overlay.isascii())
        for word in ("font::", "TEXTS", "push_font"):
            self.assertNotIn(word, overlay)
        self.assertIn("igGetFont()", overlay)  # 用当前(默认 = Forge 拉丁)字体

    def test_config_language_saved(self):
        lib = LIB_RS.read_text(encoding="utf-8")
        self.assertIn('("language", LANGUAGE_DEFAULT as i32),\n];', lib)  # 追加在最后
        self.assertIn('"language" => LANGUAGE.load(Relaxed) as i32,', lib.split("fn save_config", 1)[1])
        self.assertIn("LANGUAGE.load(Relaxed) as i32", lib.split("fn settings_print", 1)[1].split("\n}", 1)[0])
        self.assertIn("unknown (0 = English, 1 = Chinese); using default", lib)  # 未知值 warn 后用默认

    def test_runtime_text_from_literals(self):
        """菜单怪物行只拼文字表里的前缀 / 分隔符和 ASCII 数字(字体子集只覆盖字面量里的字)。"""
        body = TEXT_RS.read_text(encoding="utf-8").split("pub fn monster_line", 1)[1]
        self.assertIn('write!(line, "{}{}{}", t.monster, ordinal, t.separator)', body)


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
        self.assertIn("当前区域没有大型怪物".encode("utf-8"), data)


if __name__ == "__main__":
    unittest.main()
