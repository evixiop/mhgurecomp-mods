"""quest-start-area 中文菜单与浮层文字：文字表、地图名表、字体模块接线、字体子集、language/toast 配置。"""
from __future__ import annotations

import re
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
CONFIG_RS = MOD / "plugin/src/config.rs"
AREAS_RS = MOD / "plugin/src/areas.rs"
TOAST_RS = MOD / "plugin/src/toast.rs"
FONT = MOD / "assets/quest-start-area-cjk.ttf"
FONT_PATH = "app:/nativeNX/quest_start_area/quest-start-area-cjk.ttf"
NRO = MOD / "release/Quest-Start-Area/romfs/nativeNX/plugins/quest_start_area.nro"


def parse_map_names(name: str) -> list[str]:
    body = code_only(TEXT_RS).split(f"pub static {name}", 1)[1].split("];", 1)[0]
    return re.findall(r'"((?:[^"\\\n]|\\.)*)"', body)


class MenuTextTest(unittest.TestCase):
    def test_tables_parallel(self):
        self.assertEqual(table_problems(TEXT_RS), [])
        self.assertEqual(len(text_table(TEXT_RS, "EN_TEXT")), 32)

    def test_map_names_parallel(self):
        en = parse_map_names("MAP_NAMES_EN")
        zh = parse_map_names("MAP_NAMES_ZH")
        self.assertEqual(len(en), 28)
        self.assertEqual(len(zh), 28)
        for i, name in enumerate(en):
            self.assertTrue(name.isascii(), f"MAP_NAMES_EN[{i}] not ASCII: {name!r}")
        for i, name in enumerate(zh):
            self.assertFalse(name.isascii(), f"MAP_NAMES_ZH[{i}] has no Chinese: {name!r}")

    def test_area_max_in_hint(self):
        """两张表里提示的上限与 areas::AREA_MAX 一致。"""
        area_max = re.search(r"pub const AREA_MAX: u32 = (\d+);", AREAS_RS.read_text(encoding="utf-8")).group(1)
        self.assertIn(f"(max {area_max})", text_table(TEXT_RS, "EN_TEXT")[3])
        self.assertIn(f"最大 {area_max}", text_table(TEXT_RS, "ZH_TEXT")[3])

    def test_menu_and_toast_wiring(self):
        lib = LIB_RS.read_text(encoding="utf-8")
        self.assertIn("text::ZH && font::push()", lib)  # 字体没就位时画英文表
        self.assertIn("font::pop(pushed)", lib)
        self.assertIn('forge::imgui::tree_node(c"Quest Start Area")', lib)  # 节标题保持 ASCII
        self.assertIn('#[path = "../../../../common/forge/menu_font.rs"]\nmod font;', lib)
        self.assertIn(f'c"{FONT_PATH}"', lib)
        self.assertEqual(lib.count('pub extern "C" fn forge_onImGuiInit'), 1)
        self.assertIn('font::init(ctx, FONT_PATH, "quest_area")', lib)
        # 菜单标签全部来自文字表，lib.rs 里不再有 `##quest_area` / `###quest_start_area` 的硬编码标签
        self.assertNotIn("##quest_", code_only(LIB_RS))
        # 浮层也走 font::push() + font::pop(pushed)，字体未就位自动退回英文
        toast = TOAST_RS.read_text(encoding="utf-8")
        self.assertIn("want_zh && font::push()", toast)
        self.assertIn("font::pop(pushed)", toast)

    def test_config_language_and_toast(self):
        lib = LIB_RS.read_text(encoding="utf-8")
        fp = lib.split("fn settings_print", 1)[1].split("\n}", 1)[0]
        self.assertIn("LANGUAGE.load(Relaxed) as i32", fp)
        self.assertIn("TOAST_ENABLED.load(Relaxed) as i32", fp)
        self.assertIn("TOAST_SCALE.load(Relaxed) as i32", fp)
        save_fn = lib.split("fn save_config", 1)[1]
        self.assertIn("language: LANGUAGE.load(Relaxed) as usize", save_fn)
        self.assertIn("toast: TOAST_ENABLED.load(Relaxed)", save_fn)
        self.assertIn("toast_scale: TOAST_SCALE.load(Relaxed)", save_fn)
        self.assertIn("LANGUAGE.store(settings.language as u8, Relaxed);", lib)
        self.assertIn("TOAST_ENABLED.store(settings.toast, Relaxed);", lib)
        self.assertIn("TOAST_SCALE.store(settings.toast_scale, Relaxed);", lib)

        config = CONFIG_RS.read_text(encoding="utf-8")
        self.assertIn("pub const LANGUAGE_DEFAULT: usize = text::ZH;", config)
        self.assertIn("pub const TOAST_DEFAULT: bool = true;", config)
        self.assertIn("pub const TOAST_SCALE_DEFAULT: u32 = 100;", config)
        self.assertIn('number("language", LANGUAGE_DEFAULT as i32)', config)
        self.assertIn('number("toast", i32::from(TOAST_DEFAULT))', config)
        self.assertIn('number("toast_scale", TOAST_SCALE_DEFAULT as i32)', config)
        self.assertIn("unknown (0 = English, 1 = Chinese); using default", config)
        for fn in ("fn save", "fn default_ini"):
            body = config.split(fn, 1)[1].split("\n}", 1)[0]
            keys = re.findall(r'ini\.set\("general", "(\w+)"', body)
            # 新键追加在末尾，旧键顺序不变
            self.assertEqual(keys, ["enabled", "diagnostic", "area", "language", "toast", "toast_scale"], fn)


class FontTest(unittest.TestCase):
    def test_font_asset(self):
        r = subprocess.run([sys.executable, "-B", str(MOD / "scripts/build_menu_font.py"), "--check"],
                           capture_output=True, text=True, encoding="utf-8")
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)  # 覆盖全部菜单与浮层字，release/ 已同步
        self.assertTrue((MOD / "assets/OFL.txt").exists(), "OFL license missing")

    def test_font_has_truetype_outlines(self):
        """ImGui 用 stb_truetype，它画不出 CID-keyed CFF —— 必须是 glyf 轮廓。"""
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
        self.assertIn("中文菜单###quest_start_area_language".encode("utf-8"), data)
        self.assertIn("接任务时屏幕浮层提示###quest_start_area_toast".encode("utf-8"), data)
        self.assertIn("浮层字体缩放 (%)###quest_start_area_toast_scale".encode("utf-8"), data)


if __name__ == "__main__":
    unittest.main()
