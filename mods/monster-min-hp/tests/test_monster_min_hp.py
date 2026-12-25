#!/usr/bin/env python3
"""monster-min-hp 离线测试: 用 memory.bin 复核血量档 selector / getter, 并核对插件源码与原金手指一致。

用法: python mods/monster-min-hp/tests/test_monster_min_hp.py -v
缺 extracted/ 时镜像相关用例跳过。
"""
from __future__ import annotations

import re
import struct
import subprocess
import sys
import unittest
from pathlib import Path

MOD = Path(__file__).resolve().parents[1]
ROOT = MOD.parents[1]
sys.path.insert(0, str(ROOT / "common"))
from mhgu.image import branch_target  # noqa: E402
from mhgu.paths import BUILD_ID, MAIN_IMAGE  # noqa: E402

LIB_RS = MOD / "plugin/src/lib.rs"
CONFIG_RS = ROOT / "common/forge/config.rs"
CHEAT = MOD / f"reverse/monster_min_hp.{BUILD_ID}.txt"

SELECTOR = 0x68310
GETTER = 0x3A8EF4
GOT_QUEST = 0x1838D28
QUEST_ROOT = 0x188AD90
CACHE = 0x14E0
TABLES = 0x1733678
TABLE_COUNT = 5
RECORDS = 5


def source() -> str:
    return LIB_RS.read_text(encoding="utf-8")


def rust_const(name: str) -> int:
    return int(re.search(rf"const {name}: \w+ = (0x[0-9A-Fa-f_]+|\d+);", source()).group(1).replace("_", ""), 0)


def rust_evidence() -> list[tuple[int, int]]:
    body = source().split("EVIDENCE", 1)[1].split("];", 1)[0]
    return [(int(a, 16), int(w, 16)) for a, w in re.findall(r"\((0x[0-9A-Fa-f]+),\s*(0x[0-9A-Fa-f]+)\)", body)]


def cheat_writes(title: str) -> dict[int, int]:
    """原金手指某一条目里 `04000000 addr value` 的写入。"""
    block = CHEAT.read_text(encoding="utf-8").split(f"[{title}]", 1)[1].split("\n[", 1)[0]
    return {int(a, 16): int(v, 16) for a, v in re.findall(r"^04000000 ([0-9A-F]{8}) ([0-9A-F]{8})$", block, re.M)}


@unittest.skipUnless(MAIN_IMAGE.exists(), "需要 extracted/ 里的 memory.bin")
class ImageTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.img = MAIN_IMAGE.read_bytes()

    def u32(self, off: int) -> int:
        return struct.unpack_from("<I", self.img, off)[0]

    def test_evidence_words(self):
        for addr, word in rust_evidence():
            self.assertEqual(self.u32(addr), word, hex(addr))

    def test_selector_calls_getter_on_quest_root(self):
        self.assertEqual(branch_target(0x6832C, self.u32(0x6832C)), GETTER)
        # 68314 ldr r0, [pc, #0x170]; 68324 ldr r0, [pc, r0] -> GOT; GOT 里是任务对象指针的地址。
        self.assertEqual(self.u32(0x68314), 0xE59F0170)
        self.assertEqual(self.u32(0x68324), 0xE79F0000)
        self.assertEqual((0x68324 + 8 + self.u32(0x68314 + 8 + 0x170)) & 0xFFFFFFFF, GOT_QUEST)
        self.assertEqual(self.u32(GOT_QUEST), QUEST_ROOT)
        self.assertEqual(rust_const("QUEST_ROOT"), QUEST_ROOT)
        self.assertEqual(rust_const("CACHE_GETTER"), GETTER)

    def test_selector_arguments(self):
        self.assertEqual(self.u32(0x68318), 0xE1A05001)  # mov r5, r1   mode
        self.assertEqual(self.u32(0x6831C), 0xE1A01002)  # mov r1, r2   id -> getter
        self.assertEqual(self.u32(0x68320), 0xE1A04003)  # mov r4, r3   roll
        self.assertEqual(self.u32(0x68338), 0xE3550001)  # cmp r5, #1
        self.assertEqual(self.u32(0x68340), 0xE3550002)  # cmp r5, #2
        # mode 0: 基础档 cache+3, 权重表下标 cache[7]
        self.assertEqual(self.u32(0x6837C), 0xE5D06007)
        self.assertEqual(self.u32(0x68380), 0xE2801003)
        # roll % sum: sdiv r3, r4, r1; mls r1, r3, r1, r4
        self.assertEqual(self.u32(0x68428), 0xE0614193)

    def test_getter_layout(self):
        # 5 个 id 槽 quest+0x12D4 起步长 0x10; 命中第 k 个返回 quest + 0x14E0 + 8k
        for k in range(RECORDS):
            movw = self.u32(0x3A8F1C + 0x14 * k)
            self.assertEqual(movw & 0xFFF0F000, 0xE3000000 | (2 << 12), hex(movw))
            self.assertEqual(((movw >> 4) & 0xF000) | (movw & 0xFFF), 0x12D4 + 0x10 * k)
        self.assertEqual(self.u32(0x3A8F84), 0xE0800183)  # add r0, r0, r3, lsl #3
        self.assertEqual(self.u32(0x3A8F88), 0xE30114E0)  # movw r1, #0x14E0
        self.assertEqual(rust_const("CACHE"), CACHE)
        self.assertEqual(rust_const("CACHE_STRIDE"), 8)
        self.assertEqual(rust_const("RECORDS"), RECORDS)

    def test_roll_zero_picks_lowest_tier(self):
        """roll = 0 时 selector 选第一项; 每张非空权重表的第一项都是 delta 最小的一档。"""
        for index in range(TABLE_COUNT):
            ptr = self.u32(TABLES + 4 * index)
            entries = []
            while ptr:
                weight, delta = struct.unpack_from("<Hh", self.img, ptr)
                if weight == 0xFFFF:
                    break
                entries.append((weight, delta))
                ptr += 4
            if not entries:
                continue
            self.assertGreater(entries[0][0], 0, f"table {index}")
            self.assertEqual(entries[0][1], min(d for _, d in entries), f"table {index}: {entries}")


class SourceTest(unittest.TestCase):
    def test_hook_offset(self):
        self.assertIn(f"#[forge::hook(offset = {SELECTOR:#x})]", source())
        self.assertEqual(rust_evidence()[0], (SELECTOR, 0xE92D48F0))

    def test_matches_original_cheat(self):
        """原金手指跳板: mode(r5) == 0 且 getter 结果 == [QUEST_ROOT] + 0x14E0 + 8k 时 r4(roll) = 0。"""
        for k, (cave, title) in enumerate(
            ((0x13F1E90, "MHGU 1.4.0 - Quest monster 1 minimum HP tier"),
             (0x13F1EC0, "MHGU 1.4.0 - Quest monster 2 minimum HP tier"))
        ):
            writes = cheat_writes(title)
            self.assertEqual(writes[cave], 0xE3550000)  # cmp r5, #0
            self.assertEqual((cave + 0x10 + writes[cave + 0x28]) & 0xFFFFFFFF, QUEST_ROOT)
            self.assertEqual(writes[cave + 0x10], 0x028CCB05)  # addeq r12, r12, #0x1400
            self.assertEqual(0x1400 + (writes[cave + 0x14] & 0xFF), CACHE + 8 * k)
            self.assertEqual(writes[cave + 0x1C], 0x03A04000)  # moveq r4, #0

    def test_default_records_match_cheat(self):
        self.assertIn('("monster1", 1), ("monster2", 1)', source())

    def test_no_panic_paths(self):
        for path in (LIB_RS, CONFIG_RS):
            text = path.read_text(encoding="utf-8")
            for word in (".unwrap()", ".expect(", "panic!", "assert!", "Reader::read("):
                self.assertNotIn(word, text, f"{path.name}: {word}")

    def test_forge_version_pinned(self):
        self.assertIn('version = "=2.0.0"', (MOD / "plugin/Cargo.toml").read_text(encoding="utf-8"))

    def test_config_keys_keep_old_order(self):
        """旧版本只有 enabled、monster1..5; language 追加在最后, 旧配置文件照常读取。"""
        keys = re.findall(r'\("(\w+)", ', source().split("const DEFAULTS", 1)[1].split("];", 1)[0])
        self.assertEqual(keys, ["enabled", "monster1", "monster2", "monster3", "monster4", "monster5", "language"])
        self.assertIn("const LANGUAGE_KEY: usize = RECORDS + 1;", source())


TEXT_RS = MOD / "plugin/src/text.rs"
FONT_RS = ROOT / "common/forge/menu_font.rs"  # 共用的中文字体模块(各插件 #[path] 引用)
FONT = MOD / "assets/monster-min-hp-cjk.ttf"
FONT_PATH = "app:/nativeNX/monster_min_hp/monster-min-hp-cjk.ttf"
NRO = MOD / "release/Monster-Min-HP/romfs/nativeNX/plugins/monster_min_hp.nro"
RX_LITERAL = r'c?"((?:[^"\\\n]|\\.)*)"'


def code_only(path: Path) -> str:
    """去掉 `//` 注释行(文档注释里有中文说明)。"""
    return "\n".join(l for l in path.read_text(encoding="utf-8").splitlines() if not l.lstrip().startswith("//"))


def text_table(name: str) -> list[str]:
    """text.rs 里 `static <name>` 的全部字符串字面量, 按出现顺序。"""
    body = code_only(TEXT_RS).split(f"static {name}", 1)[1].split("};", 1)[0]
    return re.findall(RX_LITERAL, body)


class MenuTextTest(unittest.TestCase):
    def test_tables_parallel(self):
        en, zh = text_table("EN_TEXT"), text_table("ZH_TEXT")
        self.assertEqual(len(en), len(zh))
        self.assertGreater(len(en), 5)
        for e, z in zip(en, zh):
            self.assertTrue(e.isascii(), e)  # 英文表用 Forge 的拉丁字体画
            # 切换语言不改 ImGui ID: `###` 之后相同
            self.assertEqual(e.partition("###")[2], z.partition("###")[2], (e, z))
        self.assertTrue(any(not z.isascii() for z in zh))

    def test_menu_wiring(self):
        text = source()
        self.assertIn("text::ZH && font::push()", text)  # 字体没就位时画英文表
        self.assertIn("font::pop(pushed)", text)
        self.assertIn('imgui::tree_node(c"Monster Min HP")', text)  # 节标题保持 ASCII
        self.assertIn('pub extern "C" fn forge_onImGuiInit', text)
        self.assertIn('font::init(ctx, FONT_PATH, "monster_min_hp")', text)


class FontTest(unittest.TestCase):
    """Forge 默认字体没有中日韩, 中文菜单用插件自带的子集字体(共用 common/forge/menu_font.rs)。"""

    def test_module_wiring(self):
        lib = source()
        self.assertIn(f'c"{FONT_PATH}"', lib)
        self.assertIn('#[path = "../../../../common/forge/menu_font.rs"]\nmod font;', lib)
        text = FONT_RS.read_text(encoding="utf-8")
        # 只能用 ImFont::load(默认配置 + 按需烘焙), 自己传配置 / 字形范围会退化成 notdef 方框
        self.assertIn("ImFont::load(path)", text)
        for word in ("load_with", "build_ranges", "ImFontConfig", "GlyphRanges", "unwrap", "expect("):
            self.assertNotIn(word, code_only(FONT_RS), word)
        self.assertIn("imgui::push_font(&font, Some(unsafe { SIZE }))", text)  # 固定字号
        self.assertIn("imgui::pop_font", text)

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
        cmap = font.getBestCmap()
        for zh in text_table("ZH_TEXT"):
            for ch in zh:
                if not ch.isascii():
                    self.assertIn(ord(ch), cmap, f"font lacks {ch!r} ({zh!r})")

    def test_nro_embeds_font_path(self):
        if not NRO.exists():
            raise unittest.SkipTest(f"missing {NRO}")
        data = NRO.read_bytes()
        self.assertIn(FONT_PATH.encode(), data)
        self.assertIn(b"forge_onImGuiInit", data)
        self.assertIn("任务怪物".encode("utf-8"), data)


if __name__ == "__main__":
    unittest.main()
