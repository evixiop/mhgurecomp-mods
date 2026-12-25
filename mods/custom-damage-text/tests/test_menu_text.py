"""custom-damage-text 中文 Forge 菜单: 文字表、字体模块接线、字体子集、`menu_language` 配置(做法同
monster-size / backroll / moon-jump)。

本模组已有一个招式名语言设置 `language`(飘字用), 菜单语言另用 `menu_language`; 这里静态检查两者
是两个键、两个字段, 菜单里切换菜单语言的代码路径不写 `language`, 飘字侧的模块不读菜单语言。
菜单的实际行为(切换、写盘、恢复默认、字体缺失回退)在 `test_dmgtext_plugin.MenuLanguage` 里用模拟器测。
"""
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

SRC = MOD / "plugin/src"
LIB_RS = SRC / "lib.rs"
MENU_RS = SRC / "menu.rs"
TEXT_RS = SRC / "text.rs"
CONFIG_RS = SRC / "config.rs"
MENU_FONT_RS = ROOT / "common/forge/menu_font.rs"
FONT = MOD / "assets/custom-damage-text-cjk.ttf"
FONT_PATH = "app:/nativeNX/custom_damage_text/custom-damage-text-cjk.ttf"
NRO = MOD / "release/Custom-Damage-Text/romfs/nativeNX/plugins/custom_damage_text.nro"
#: 菜单控件 ID(`###custom_damage_text_` 之后), 英文 / 中文表各出现一次。
IDS = (
    "sec_basic", "sec_names", "sec_appearance", "sec_colors", "sec_stats", "sec_debug",
    "enabled", "menu_language", "others", "split_element_damage",
    "split_style_compact", "split_style_full",
    "names_off", "names_signature", "names_all",
    "burst_mode_compact", "burst_mode_companion", "burst_mode_accumulate",
    "fold_burst_names",
    "name_lang_game", "name_lang_en", "name_lang_zh",
    "layout_stacked", "layout_inline",
    "outline_none", "outline_shadow", "outline_thin", "outline_thick",
    "load_default_names", "load_custom_names",
    "size", "number_size", "name_size", "split_size", "duration", "rise", "opacity",
    "fade_in", "fade_in_ms", "fade_out", "fade_out_ms",
    "preset_native", "preset_sunbreak",
    "preset_name", "preset_add", "preset_overwrite", "preset_delete",
    "colors",
    "show_name", "color_name",
    "show_crit_weak", "show_weak", "show_feeble_weak",
    "show_crit", "show_normal", "show_feeble",
    "color_crit_weak", "color_weak", "color_feeble_weak",
    "color_crit", "color_normal", "color_feeble",
    "test_popup", "burst_preview", "reset", "reset_confirm", "reset_cancel",
    "stats_hud", "stats_others", "stats_x", "stats_y", "stats_size",
    "stats_log", "stats_clear", "stats_last", "stats_current",
    "diagnostic", "debug_hud", "debug_x", "debug_y", "debug_size", "debug_clear",
)
#: 飘字 / 招式名一侧的模块: 不能读菜单语言或菜单文字表。
POPUP_SIDE = (
    "popup.rs", "debug_hud.rs", "hunt_stats.rs", "style.rs", "lang.rs", "names.rs", "hit.rs",
    "queue.rs", "camera.rs", "diag.rs", "hooks.rs",
)


def parse_menu_language(text: str) -> int:
    """config.rs `parse` 里 `menu_language` 的 Python 复刻: 不分节, 只认 0 / 1, 其他值(含缺键)用默认 1。"""
    value = 1
    for raw in text.splitlines():
        line = re.split(r"[;#]", raw, maxsplit=1)[0]
        if "=" not in line:
            continue
        key, raw_value = (p.strip() for p in line.split("=", 1))
        if key == "menu_language":
            number = int(raw_value) if re.fullmatch(r"[+-]?\d+", raw_value) else None
            value = number if number in (0, 1) else 1
    return value


class MenuTextTest(unittest.TestCase):
    def test_tables_parallel(self):
        self.assertEqual(table_problems(TEXT_RS), [])
        self.assertEqual(len(text_table(TEXT_RS, "EN_TEXT")), len(text_table(TEXT_RS, "ZH_TEXT")))
        self.assertEqual(len(text_table(TEXT_RS, "EN_TEXT")), 207)

    def test_control_ids(self):
        text = TEXT_RS.read_text(encoding="utf-8")
        for name in IDS:
            self.assertEqual(text.count(f'###custom_damage_text_{name}"'), 2, name)
        ids = re.findall(r"###(\w+)\"", code_only(TEXT_RS))
        self.assertEqual(len(ids), 2 * len(IDS))
        self.assertTrue(all(i.startswith("custom_damage_text_") for i in ids), ids)

    def test_menu_wiring(self):
        menu = MENU_RS.read_text(encoding="utf-8")
        self.assertIn("menu_language == text::ZH && font::push()", menu)  # 字体没就位时画英文表
        self.assertIn("font::pop(pushed)", menu)
        self.assertIn("menu_body(if pushed { text::ZH } else { text::EN }", menu)
        self.assertIn("fn menu_body(lang: usize", menu)
        self.assertIn('imgui::tree_node(c"Custom Damage Text")', menu)  # 节标题保持 ASCII
        # push 在 tree_node 之后、pop 在 tree_pop 之前: 菜单字体只在本节里用
        body = menu.split("pub fn menu(", 1)[1].split("\n}", 1)[0]
        order = [body.index(s) for s in ("imgui::tree_node", "font::push()", "menu_body(", "font::pop(pushed)",
                                          "imgui::tree_pop()")]
        self.assertEqual(order, sorted(order))
        # 菜单标签全部来自文字表, menu.rs 里不再有 `##dmgtext` / `###custom_damage_text` 的硬编码标签
        code = code_only(MENU_RS)
        self.assertNotIn("##dmgtext", code)
        self.assertNotIn("###custom_damage_text", code)
        self.assertTrue(code.isascii())
        # 字体缺失提示是 ASCII(没有中文字体也能画)
        hint = re.search(r'"(Chinese font [^"]*)"', menu)
        self.assertIsNotNone(hint)
        self.assertTrue(hint.group(1).isascii())
        self.assertIn("custom-damage-text-cjk.ttf", hint.group(1))

    def test_font_wiring(self):
        lib = LIB_RS.read_text(encoding="utf-8")
        self.assertIn('#[path = "../../../../common/forge/menu_font.rs"]\nmod font;', lib)
        self.assertIn(f'c"{FONT_PATH}"', lib)
        self.assertEqual(lib.count('pub extern "C" fn forge_onImGuiInit'), 1)
        init = lib.split('pub extern "C" fn forge_onImGuiInit', 1)[1].split("\n}", 1)[0]
        # 飘字的两只字体照旧先加载, 菜单字体随后
        self.assertLess(init.index("popup::init(ctx, alloc, free)"), init.index('font::init(ctx, FONT_PATH, "dmgtext")'))
        # 飘字字体路径不变(AI-GUIDE §3.10)
        popup = (SRC / "popup.rs").read_text(encoding="utf-8")
        self.assertIn("app:/nativeNX/dmgtext/dmgtext-num.ttf", popup)
        self.assertIn("app:/nativeNX/dmgtext/dmgtext-name.ttf", popup)
        self.assertNotIn("font::", code_only(SRC / "popup.rs"))

    def test_no_panic_paths(self):
        paths = [p for p in sorted(SRC.glob("*.rs")) if p.name != "moves.rs"] + [MENU_FONT_RS]
        self.assertIn(TEXT_RS, paths)
        for path in paths:
            code = code_only(path)
            for word in (".unwrap()", ".expect(", "panic!", "assert!", "unreachable!", "Reader::read("):
                self.assertNotIn(word, code, f"{path.name}: {word}")
        # moves.rs 的全部 assert! 都必须在编译期 `const _` 块内(检查升序与下标不越界), 不产生运行时代码
        moves = code_only(SRC / "moves.rs")
        self.assertIn("const _: () = {", moves)
        before_const, const_block = moves.split("const _: () = {", 1)
        self.assertEqual(before_const.count("assert!"), 0)
        self.assertGreaterEqual(const_block.count("assert!"), 1)


class MenuLanguageConfigTest(unittest.TestCase):
    """`menu_language`(菜单) 与 `language`(招式名) 是两个独立设置。"""

    def test_two_distinct_keys_and_fields(self):
        config = CONFIG_RS.read_text(encoding="utf-8")
        self.assertIn('pub const MENU_LANGUAGE_KEY: &str = "menu_language";', config)
        self.assertIn("pub const MENU_LANGUAGE_DEFAULT: usize = text::ZH;", config)
        self.assertIn("pub language: Choice,", config)
        self.assertIn("pub menu_language: usize,", config)
        parse = config.split("fn parse(", 1)[1].split("\nfn ", 1)[0]
        self.assertIn('if key == "language" {', parse)
        self.assertIn("if key == MENU_LANGUAGE_KEY {", parse)
        # 两个分支各写各的字段
        lang_branch = parse.split('if key == "language" {', 1)[1].split("continue;", 1)[0]
        menu_branch = parse.split("if key == MENU_LANGUAGE_KEY {", 1)[1].split("continue;", 1)[0]
        self.assertIn("settings.language", lang_branch)
        self.assertNotIn("menu_language", lang_branch)
        self.assertIn("settings.menu_language", menu_branch)
        self.assertNotIn("settings.language", menu_branch)
        self.assertIn("unknown (0 = English, 1 = Chinese); using default", menu_branch)

    def test_render_appends_menu_language_last(self):
        config = CONFIG_RS.read_text(encoding="utf-8")
        render = config.split("fn render(", 1)[1].split("\n}", 1)[0]
        keys = re.findall(r"^\s*(\w+) = \{[^}]*\}", render.replace("\\n\\", "\n"), re.M)
        # menu_language 追加在最后([menu] 节)
        self.assertEqual(keys, [
            "enabled", "names", "burst_mode",
            "fold_burst_names", "name_source", "others", "split_element_damage", "split_style", "language", "layout",
            "size", "number_size", "name_size", "split_size", "duration_ms", "rise", "opacity",
            "fade_in", "fade_in_ms", "fade_out", "fade_out_ms", "outline",
            "color_name", "color_crit_weak", "color_weak", "color_feeble_weak",
            "color_crit", "color_normal", "color_feeble",
            "show_crit_weak", "show_weak", "show_feeble_weak",
            "show_crit", "show_normal", "show_feeble",
            "stats_hud", "stats_others", "stats_x", "stats_y", "stats_size",
            "diagnostic", "debug_hud", "debug_x", "debug_y", "debug_size", "menu_language",
        ])
        self.assertIn("[colors]", render)
        self.assertIn("[presets]", render)
        self.assertIn("preset = {}|{:06X}", render)
        self.assertIn("[stats]", render)
        self.assertIn("[menu]", render)
        self.assertIn("settings.menu_language,\n    );", render)  # 最后一个格式参数

    def test_menu_toggle_does_not_write_name_language(self):
        menu = MENU_RS.read_text(encoding="utf-8")
        toggle = menu.split("imgui::checkbox(t.chinese", 1)[1].split("\n    }", 1)[0]
        self.assertIn("settings.menu_language =", toggle)
        self.assertNotIn("settings.language", toggle)
        self.assertNotIn("config::", toggle.replace("config::current", ""))
        # 招式名语言单选只写 settings.language, 不碰菜单语言
        names = menu.split("radio_row(t.name_language,", 1)[1].split("slider(t.size", 1)[0]
        self.assertIn("settings.language = Choice::from_index(language);", names)
        self.assertNotIn("menu_language", names)
        # 点击恢复默认只开启二次确认; 确认恢复按钮才执行重置且保留菜单语言(界面偏好)
        first_reset = menu.split("if button(t.reset)", 1)[1].split("\n    }", 1)[0]
        self.assertIn("CONFIRM_RESET", first_reset)
        self.assertNotIn("Settings::DEFAULT", first_reset)
        reset = menu.split("if danger_button(t.reset_confirm)", 1)[1].split("\n        }", 1)[0]
        self.assertIn("Settings { menu_language: settings.menu_language, ..Settings::DEFAULT }", reset)
        # 改动统一经 config::update 立即生效并去抖写盘
        self.assertIn("config::update(settings, now_ms);", menu)

    def test_popup_side_never_reads_menu_language(self):
        for name in POPUP_SIDE:
            code = code_only(SRC / name)
            self.assertNotIn("menu_language", code, name)
            self.assertNotIn("text::", code, name)
            self.assertNotIn("crate::text", code, name)

    def test_parse_menu_language_model(self):
        self.assertEqual(parse_menu_language(""), 1)                                # 旧配置没有这个键
        self.assertEqual(parse_menu_language("[display]\nlanguage = en\n"), 1)      # 招式名语言不影响它
        self.assertEqual(parse_menu_language("[menu]\nmenu_language = 0\n"), 0)
        self.assertEqual(parse_menu_language("menu_language = 1 ; zh"), 1)
        self.assertEqual(parse_menu_language("menu_language = 2"), 1)               # 警告后用默认值
        self.assertEqual(parse_menu_language("menu_language = en"), 1)
        self.assertEqual(parse_menu_language("[display]\nmenu_language = 0"), 0)    # 不区分节


class FontTest(unittest.TestCase):
    def test_font_asset(self):
        r = subprocess.run([sys.executable, "-B", str(MOD / "scripts/build_menu_font.py"), "--check"],
                           capture_output=True, text=True, encoding="utf-8")
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)  # 覆盖全部菜单字, release/ 已同步
        self.assertTrue((MOD / "assets/OFL.txt").exists(), "OFL license missing")
        package = MOD / "release/Custom-Damage-Text/romfs/nativeNX/custom_damage_text"
        self.assertTrue((package / "OFL.txt").exists())
        self.assertEqual((package / FONT.name).read_bytes(), FONT.read_bytes())

    def test_font_has_truetype_outlines(self):
        """ImGui 用 stb_truetype, 它画不出 CID-keyed CFF —— 必须是 glyf 轮廓。"""
        sys.path.append(str(ROOT / ".test-deps"))
        try:
            from fontTools.ttLib import TTFont
        except ImportError:
            raise unittest.SkipTest("fontTools not installed")
        with TTFont(FONT, lazy=True) as font:
            self.assertIn("glyf", font)
            self.assertNotIn("CFF ", font)

    def test_nro_embeds_font_path(self):
        if not NRO.exists():
            raise unittest.SkipTest(f"missing {NRO}")
        data = NRO.read_bytes()
        self.assertIn(FONT_PATH.encode(), data)
        self.assertIn(b"forge_onImGuiInit", data)
        self.assertIn("中文菜单###custom_damage_text_menu_language".encode("utf-8"), data)
        self.assertIn(b"app:/nativeNX/dmgtext/dmgtext-name.ttf", data)


if __name__ == "__main__":
    unittest.main()
