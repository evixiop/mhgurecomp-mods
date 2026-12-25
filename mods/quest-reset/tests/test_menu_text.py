"""quest-reset 中文菜单: 文字表、字体模块接线、字体子集(做法同 monster-size)。"""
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
RESET_RS = MOD / "plugin/src/reset.rs"
FONT = MOD / "assets/quest-reset-cjk.ttf"
FONT_PATH = "app:/nativeNX/quest_reset/quest-reset-cjk.ttf"
NRO = MOD / "release/Quest-Reset/romfs/nativeNX/plugins/quest_reset.nro"


def status_table(name: str) -> list[str]:
    body = code_only(TEXT_RS).split(f"static {name}", 1)[1].split("status: [", 1)[1].split("],", 1)[0]
    return re.findall(r'"((?:[^"\\\n]|\\.)*)"', body)


class MenuTextTest(unittest.TestCase):
    def test_tables_parallel(self):
        self.assertEqual(table_problems(TEXT_RS), [])
        self.assertGreater(len(text_table(TEXT_RS, "EN_TEXT")), 20)

    def test_status_lines_match_the_log_text(self):
        """菜单状态行按 `reset::status()` 下标取; 英文表与日志用的 `reset::status_text` 逐条相同。"""
        reset = code_only(RESET_RS)
        codes = {name: int(v) for name, v in re.findall(r"pub const (\w+): u8 = (\d+);", reset)}
        body = reset.split("pub fn status_text", 1)[1].split("\n}", 1)[0]
        log = {k: v for k, v in re.findall(r'(\w+) => "([^"]*)"', body) if k != "_"}
        idle = re.search(r'_ => "([^"]*)"', body).group(1)
        en, zh = status_table("EN_TEXT"), status_table("ZH_TEXT")
        self.assertEqual(len(en), max(codes.values()) + 1)
        self.assertEqual(len(zh), len(en))
        self.assertEqual(en[codes["IDLE"]], idle)
        for name, line in log.items():
            with self.subTest(name):
                self.assertEqual(en[codes[name]], line)

    def test_menu_wiring(self):
        lib = LIB_RS.read_text(encoding="utf-8")
        self.assertIn("text::ZH && font::push()", lib)  # 字体没就位时画英文表
        self.assertIn("font::pop(pushed)", lib)
        self.assertIn('imgui::tree_node(c"Quest Reset")', lib)  # 节标题保持 ASCII
        self.assertIn('#[path = "../../../../common/forge/menu_font.rs"]\nmod font;', lib)
        self.assertIn(f'c"{FONT_PATH}"', lib)
        self.assertEqual(lib.count('pub extern "C" fn forge_onImGuiInit'), 1)
        self.assertIn('font::init(ctx, FONT_PATH, "quest_reset")', lib)
        # 菜单标签全部来自文字表, lib.rs 里不再有 `##quest_reset` 的硬编码标签
        self.assertNotIn("##quest_reset", code_only(LIB_RS))
        # 状态码越界时不越界取下标(插件里不能 panic)
        self.assertIn("if status < text::STATUSES { status } else { reset::IDLE as usize }", lib)

    def test_config_language_saved(self):
        lib = LIB_RS.read_text(encoding="utf-8")
        defaults = lib.split("const DEFAULTS", 1)[1].split("];", 1)[0]
        # 旧键顺序不变, 新增自定义按键槽追加在最后, 默认中文
        self.assertEqual(
            re.findall(r'\("(\w+)",', defaults),
            [
                "enabled", "chords", "no_save", "diagnostic", "language",
                "restart_key1", "restart_key2", "restart_key3",
                "hub_key1", "hub_key2", "hub_key3",
                "allow_after_clear",
            ],
        )
        self.assertIn('("language", LANGUAGE_DEFAULT as i32)', defaults)
        self.assertIn("const LANGUAGE_DEFAULT: usize = text::ZH;", lib)
        self.assertIn('("allow_after_clear", 0)', defaults)
        save_body = lib.split("fn save_config", 1)[1].split("\n}", 1)[0]
        print_body = lib.split("fn settings_print", 1)[1].split("\n}", 1)[0]
        apply_body = lib.split("fn apply_config", 1)[1].split("\n}", 1)[0]
        self.assertIn('("language", LANGUAGE.load(Relaxed) as i32)', save_body)
        self.assertIn("LANGUAGE.load(Relaxed) as i32", print_body)
        self.assertIn("using default", apply_body)
        self.assertIn('("allow_after_clear", ALLOW_AFTER_CLEAR.load(Relaxed) as i32)', save_body)
        self.assertIn("ALLOW_AFTER_CLEAR.load(Relaxed) as i32", print_body)
        self.assertIn('"allow_after_clear" => ALLOW_AFTER_CLEAR.store(value != 0, Relaxed)', apply_body)
        self.assertIn("imgui::checkbox(t.allow_after_clear, &mut allow_after_clear)", lib)
        for prefix, arr in (("restart_key", "RESTART_KEYS"), ("hub_key", "HUB_KEYS")):
            for idx in range(3):
                key = f"{prefix}{idx + 1}"
                self.assertIn(f'("{key}", stored_button({arr}[{idx}].load(Relaxed)))', save_body)
                self.assertIn(f"stored_button({arr}[{idx}].load(Relaxed))", print_body)
                self.assertIn(f'"{key}" => {arr}[{idx}].store(config_button(key, value), Relaxed)', apply_body)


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
        self.assertIn("重开任务（回到出发前）".encode("utf-8"), data)


if __name__ == "__main__":
    unittest.main()
