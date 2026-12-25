"""cat-food-lock 中文菜单: 文字表、字体接线、language 配置、catfood-cjk.ttf 只加不删。

做法同 moon-jump / backroll, 区别:
 * 本模组不用共用的 `common/forge/menu_font.rs`, 而是沿用自己的 `plugin/src/font.rs`
   (原来就用 catfood-cjk.ttf 画中文预设名); 菜单在 `font::push_menu()` / `font::pop()` 之间画中文表。
 * catfood-cjk.ttf 是 ASCII + GB2312 全集, 也是其他模组菜单字体子集的来源, 不另做子集。

用法: python -B mods/cat-food-lock/tests/test_menu_text.py -v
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
TEXT_RS = SRC / "text.rs"
MEALS_RS = SRC / "meals.rs"
SKILLS_RS = SRC / "skills.rs"
FONT_RS = SRC / "font.rs"
CONFIG_RS = SRC / "config.rs"
FONT = MOD / "assets/catfood-cjk.ttf"
FONT_PATH = "app:/nativeNX/catfood/catfood-cjk.ttf"
NRO = MOD / "release/Cat-Food-Lock/romfs/nativeNX/plugins/food_skill_lock.nro"
INI = MOD / "cat_food_lock.ini"
#: 菜单控件 ID(`###cat_food_lock_<名字>`), 英文 / 中文表各出现一次。
IDS = (
    "enabled",
    "language",
    "preset_name",
    "preset_add",
    "skill1",
    "skill2",
    "skill3",
    "meal",
    "diagnostic",
)


def fn_body(source: str, name: str) -> str:
    start = source.index(f"fn {name}(")
    return source[start : source.index("\n}\n", start)]


def gb2312_chars() -> set[str]:
    chars = {chr(code) for code in range(0x20, 0x7F)}
    for lead in range(0xA1, 0xF8):
        for trail in range(0xA1, 0xFF):
            try:
                chars.add(bytes([lead, trail]).decode("gb2312"))
            except UnicodeDecodeError:
                continue
    return chars


def font_cmap(path: Path) -> dict[int, str]:
    try:
        from mhgu.menu_font import cmap
    except ImportError as exc:  # pragma: no cover
        raise unittest.SkipTest(str(exc))
    try:
        return cmap(path)
    except ImportError:
        raise unittest.SkipTest("fontTools not installed")


def parse_language(text: str) -> int:
    """config.rs `load` 里 language 的 Python 复刻: 只认 [general] 的 0 / 1, 缺键或其他值用默认 1。"""
    value, general = 1, True
    for raw in text.splitlines():
        line = re.split(r"[;#]", raw, maxsplit=1)[0].strip()
        if line.startswith("["):
            general = line[1:].split("]", 1)[0].strip() == "general"
            continue
        if general and "=" in line:
            key, raw_value = (part.strip() for part in line.split("=", 1))
            if key == "language":
                value = int(raw_value) if raw_value in ("0", "1") else 1
    return value


def array_strings(path: Path, name: str) -> list[str]:
    body = code_only(path).split(f"static {name}", 1)[1].split("];", 1)[0]
    return re.findall(r'"((?:[^"\\\n]|\\.)*)"', body)


class MenuTextTest(unittest.TestCase):
    def test_tables_parallel(self):
        self.assertEqual(table_problems(TEXT_RS), [])
        self.assertEqual(len(text_table(TEXT_RS, "EN_TEXT")), 49)
        en_meals = array_strings(MEALS_RS, "NAMES_EN")
        zh_meals = array_strings(MEALS_RS, "NAMES_ZH")
        self.assertEqual(len(en_meals), 99)
        self.assertEqual(len(zh_meals), 99)
        self.assertTrue(all(s.isascii() for s in en_meals), [s for s in en_meals if not s.isascii()])
        self.assertTrue(all(any(not ch.isascii() for ch in s) for s in zh_meals))
        for en_name, zh_name in (("LABELS_EN", "LABELS_ZH"), ("DESCS_EN", "DESCS_ZH")):
            en_skills = array_strings(SKILLS_RS, en_name)
            zh_skills = array_strings(SKILLS_RS, zh_name)
            self.assertEqual(len(en_skills), 66, en_name)
            self.assertEqual(len(zh_skills), 66, zh_name)
            self.assertTrue(all(s.isascii() for s in en_skills), en_name)
            self.assertTrue(all(any(not ch.isascii() for ch in s) for s in zh_skills), zh_name)

    def test_control_ids(self):
        text = TEXT_RS.read_text(encoding="utf-8")
        for name in IDS:
            self.assertEqual(text.count(f'###cat_food_lock_{name}"'), 2, name)
        ids = re.findall(r'###(\w+)"', code_only(TEXT_RS))
        self.assertEqual(len(ids), 2 * len(IDS))
        self.assertTrue(all(i.startswith("cat_food_lock_") for i in ids), ids)

    def test_menu_wiring(self):
        lib = LIB_RS.read_text(encoding="utf-8")
        menu = fn_body(lib, "menu")
        self.assertIn('forge::imgui::tree_node(c"Cat Food Skill Lock")', menu)  # 节标题保持 ASCII
        # 选了中文且字体就位才画中文表, 否则画英文表; 菜单字体只在 push_menu / pop 之间
        push = menu.index("LANGUAGE.load(Relaxed) as usize == text::ZH && font::push_menu()")
        body = menu.index("menu_body(if pushed { text::ZH } else { text::EN })")
        pop = menu.index("font::pop(pushed)")
        self.assertLess(push, body)
        self.assertLess(body, pop)
        self.assertLess(pop, menu.index("forge::imgui::tree_pop()"))
        self.assertIn("fn menu_body(lang: usize)", lib)
        self.assertIn("let t = text::TEXTS[lang];", fn_body(lib, "menu_body"))
        # 开关改的是 LANGUAGE 本身, 下一帧 menu() 就按新语言画(立即生效)
        self.assertIn("LANGUAGE.store(if chinese { text::ZH } else { text::EN } as u32, Relaxed);", lib)
        # 本模组自己的 font.rs, 不用共用 menu_font.rs; forge_onImGuiInit 只有一个
        code = code_only(LIB_RS)
        self.assertIn("\nmod font;", code)
        self.assertNotIn("menu_font.rs", code)
        self.assertEqual(lib.count('pub extern "C" fn forge_onImGuiInit'), 1)
        self.assertIn("font::init(ctx);", lib)
        # 旧的 `##foodlock` 标签全部换成文字表; lib.rs 里只剩运行时拼的预设按钮 ID
        self.assertNotIn("##foodlock", code)
        self.assertEqual(
            sorted(re.findall(r"###\w+", code)),
            ["###cat_food_lock_preset", "###cat_food_lock_preset_delete", "###cat_food_lock_preset_update"],
        )
        self.assertIn('b"###cat_food_lock_preset"', code)
        # 字体缺失提示是 ASCII(没有中文字体也能画)
        hint = re.search(r'imgui::text\("(Chinese font [^"]*)"\)', lib)
        self.assertIsNotNone(hint)
        self.assertTrue(hint.group(1).isascii())
        self.assertIn("if chinese && font::missing()", lib)

    def test_preset_names_unchanged(self):
        """预设名的显示与菜单语言无关: 仍按名字临时压入字体, 画不出来时退回 preset / 预设。"""
        body = fn_body(LIB_RS.read_text(encoding="utf-8"), "draw_presets")
        self.assertIn("font::drawable(name) { name } else { t.preset }", body)
        self.assertIn("let pushed = font::push(text);", body)

    def test_font_module(self):
        font = FONT_RS.read_text(encoding="utf-8")
        self.assertIn(f'const FONT_PATH: &CStr = c"{FONT_PATH}";', font)
        # 只装一次, 预设名与菜单共用(只数代码行: 文档注释里也写了 `ImFont::load(path)`)
        self.assertEqual(code_only(FONT_RS).count("ImFont::load(FONT_PATH)"), 1)
        for name in ("pub fn init(ctx: *mut c_void)", "pub fn push(name: &str) -> bool",
                     "pub fn pop(pushed: bool)", "pub fn drawable(name: &str) -> bool",
                     "pub fn push_menu() -> bool", "pub fn missing() -> bool"):
            self.assertIn(name, font)
        self.assertNotIn("load_with", font)
        self.assertNotIn("build_ranges", font)

    def test_no_panic_paths(self):
        for path in sorted(SRC.glob("*.rs")):
            code = code_only(path)
            for word in (".unwrap()", ".expect(", "panic!", "assert!", "assert_eq!",
                         "unreachable!", "todo!", "Reader::read("):
                self.assertNotIn(word, code, f"{path.name}: {word}")


class ConfigLanguageTest(unittest.TestCase):
    def test_key_appended_last(self):
        config = CONFIG_RS.read_text(encoding="utf-8")
        self.assertIn('["enabled", "diagnostic", "active", "skill1", "skill2", "skill3", "meal", "language"]',
                      config)
        self.assertIn("pub const LANGUAGE_DEFAULT: usize = crate::text::ZH;", config)
        self.assertIn('number("language", LANGUAGE_DEFAULT as i32)', config)
        self.assertIn("unknown (0 = English, 1 = Chinese); using default", config)
        # 写盘与首次模板里 language 都在 [general] 最后
        save = fn_body(config, "save").split("for (index, preset)", 1)[0]
        self.assertTrue(save.rstrip().endswith('ini.set("general", "language", format!("{}", settings.language));'))
        template = fn_body(config, "default_ini").split('"preset.0"', 1)[0]
        self.assertIn('ini.set("general", "language", format!("{LANGUAGE_DEFAULT}"));', template)

    def test_autosave_includes_language(self):
        lib = LIB_RS.read_text(encoding="utf-8")
        self.assertIn("LANGUAGE.load(Relaxed) as i32,", fn_body(lib, "settings_print"))
        self.assertIn("language: LANGUAGE.load(Relaxed) as usize,", fn_body(lib, "save_config"))
        self.assertIn("LANGUAGE.store(settings.language as u32, Relaxed);", fn_body(lib, "apply_config"))

    def test_no_other_language_setting(self):
        """原来没有别的语言设置(餐品/技能名不在运行时显示), 所以键名用 `language`。"""
        config = code_only(CONFIG_RS)
        self.assertEqual(config.count('"language"'), 4)  # 数字检查表 / 读取 / 写盘 / 模板
        self.assertNotIn("menu_language", config)

    def test_parse_language(self):
        self.assertEqual(parse_language("[general]\nenabled = 1\n"), 1)  # 旧配置缺键
        self.assertEqual(parse_language("[general]\nlanguage = 0 ; English\n"), 0)
        self.assertEqual(parse_language("[general]\nlanguage = 7\n"), 1)
        self.assertEqual(parse_language("[preset.0]\nlanguage = 0\n"), 1)  # 只认 [general]
        self.assertEqual(parse_language(INI.read_text(encoding="utf-8")), 1)


class FontTest(unittest.TestCase):
    def test_font_check(self):
        """`--check` 只读: GB2312 全集、菜单用字、其他模组子集、glyf、release/ 同步。"""
        r = subprocess.run([sys.executable, "-B", str(MOD / "scripts/build_menu_font.py"), "--check"],
                           capture_output=True, text=True, encoding="utf-8")
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)

    def test_font_covers_menu_text(self):
        covered = font_cmap(FONT)
        chars = {ch for s in text_table(TEXT_RS, "ZH_TEXT") for ch in s if not ch.isascii()}
        chars.update(ch for s in array_strings(MEALS_RS, "NAMES_ZH") for ch in s if not ch.isascii())
        chars.update(ch for s in array_strings(SKILLS_RS, "LABELS_ZH") for ch in s if not ch.isascii())
        chars.update(ch for s in array_strings(SKILLS_RS, "DESCS_ZH") for ch in s if not ch.isascii())
        self.assertTrue(chars)
        self.assertEqual(sorted(ch for ch in chars if ord(ch) not in covered), [])

    def test_font_keeps_gb2312(self):
        covered = font_cmap(FONT)
        self.assertEqual(sorted(ch for ch in gb2312_chars() if ord(ch) not in covered), [])

    def test_font_is_superset_of_other_mods(self):
        """其他模组的菜单字体都从 catfood-cjk.ttf 裁出: 这里只能加字, 不能删字。"""
        covered = font_cmap(FONT)
        subsets = [p for p in sorted(ROOT.glob("mods/*/assets/*-cjk.ttf")) if p.resolve() != FONT.resolve()]
        self.assertTrue(subsets, "no other mods/*/assets/*-cjk.ttf found")
        for path in subsets:
            extra = sorted(chr(c) for c in font_cmap(path) if c not in covered)
            self.assertEqual(extra, [], f"{path.relative_to(ROOT).as_posix()} has chars missing from {FONT.name}")

    def test_nro_embeds_menu(self):
        if not NRO.exists():
            raise unittest.SkipTest(f"missing {NRO}")
        data = NRO.read_bytes()
        self.assertIn(FONT_PATH.encode(), data)
        self.assertIn(b"forge_onImGuiInit", data)
        self.assertIn("中文菜单###cat_food_lock_language".encode("utf-8"), data)
        self.assertIn(b"Chinese menu###cat_food_lock_language", data)


if __name__ == "__main__":
    unittest.main()
