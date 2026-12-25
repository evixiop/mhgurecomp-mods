#!/usr/bin/env python3
"""hyper-parts 离线测试: 用 memory.bin 复核选择器 / 替换点, 并核对插件与原金手指代码洞等价。

用法: python mods/hyper-parts/tests/test_hyper_parts.py -v
缺 extracted/ 时镜像相关用例跳过。
"""
from __future__ import annotations

import json
import re
import struct
import subprocess
import sys
import unittest
from pathlib import Path

MOD = Path(__file__).resolve().parents[1]
ROOT = MOD.parents[1]
sys.path.insert(0, str(ROOT / "common"))
sys.path.insert(0, str(MOD / "scripts"))
sys.path.insert(0, str(ROOT / "scripts/re"))
from mhgu.image import TEXT_END, branch_target  # noqa: E402
from mhgu.paths import FORGE_LOADER, MAIN_IMAGE, NSO, RECOMP_EXE, plugin_elf  # noqa: E402

import forge_loader_check as flc  # noqa: E402
import gen_parts  # noqa: E402

try:
    import unicorn as uc
    from unicorn import arm_const as ar
    from capstone import Cs, CS_ARCH_ARM, CS_MODE_ARM, CS_MODE_LITTLE_ENDIAN
except ImportError:
    uc = ar = Cs = None

LIB_RS = MOD / "plugin/src/lib.rs"
PARTS_RS = MOD / "plugin/src/parts.rs"
CONFIG_RS = ROOT / "common/forge/config.rs"
CHEAT = MOD / "reverse/cheats/hyper_parts.txt"
CONVERSION = MOD / "reverse/validation/mhgu_hyper_parts_optimized_conversion.json"

SELECTOR = 0xCA2B4
SELECTOR_END = 0xCA598
SITE = 0xCA41C
RESUME = 0xCA424
CAVE = 0x13F1F00
TABLE = 0x172E700


TEXT_RS = MOD / "plugin/src/text.rs"
FONT_RS = ROOT / "common/forge/menu_font.rs"  # 共用的中文字体模块(各插件 #[path] 引用)
FONT = MOD / "assets/hyper-parts-cjk.ttf"
LICENSE = MOD / "assets/OFL.txt"
ELF = plugin_elf("hyper_parts")
NRO = MOD / "release/Hyper-Parts/romfs/nativeNX/plugins/hyper_parts.nro"
RX_LITERAL = r'c?"((?:[^"\\\n]|\\.)*)"'


def source() -> str:
    return LIB_RS.read_text(encoding="utf-8")


def code_only(path: Path) -> str:
    """去掉 `//` 注释行(文档注释里有中文说明)。"""
    return "\n".join(l for l in path.read_text(encoding="utf-8").splitlines() if not l.lstrip().startswith("//"))


def text_tables() -> dict[str, tuple[str, str]]:
    """text.rs: {字段: (英文, 中文)}; 数组字段按下标展开成 `字段[i]`。"""
    body = TEXT_RS.read_text(encoding="utf-8")
    en = body.split("static EN_TEXT", 1)[1].split("};", 1)[0]
    zh = body.split("static ZH_TEXT", 1)[1].split("};", 1)[0]

    def fields(block: str) -> dict[str, str]:
        out = {}
        for name, value in re.findall(r"^\s+(\w+): (.+),$", block, re.M):
            for i, literal in enumerate(re.findall(RX_LITERAL, value)):
                out[name if value.lstrip()[0] != "[" else f"{name}[{i}]"] = literal
        return out

    e, z = fields(en), fields(zh)
    assert e.keys() == z.keys(), (e.keys() ^ z.keys())
    return {k: (e[k], z[k]) for k in e}


def parts_pairs() -> list[tuple[str, str]]:
    """parts.rs 里每个名称 / 标题 / 下拉框 / 候选短名 / 候选标签的 (英文, 中文)。"""
    pairs = []
    for line in PARTS_RS.read_text(encoding="utf-8").splitlines():
        c_literals = re.findall(r'c"((?:[^"\\]|\\.)*)"', line)
        s_literals = re.findall(r'(?<!c)"((?:[^"\\]|\\.)*)"', line)
        if not c_literals and not s_literals:
            continue
        if "labels: [" in line and len(c_literals) == 2:
            pairs.append((c_literals[0], c_literals[1]))
            if "short_names: [" in line and len(s_literals) == 2:
                pairs.append((s_literals[0], s_literals[1]))
        elif "titles: [[" in line and len(c_literals) == 6:
            pairs += [(c_literals[i], c_literals[3 + i]) for i in range(3)]
        elif "combos: [[" in line and len(c_literals) == 4:
            pairs += [(c_literals[0], c_literals[2]), (c_literals[1], c_literals[3])]
        elif "names: [" in line and len(s_literals) == 2:
            pairs.append((s_literals[0], s_literals[1]))
    return pairs


def rust_const(name: str) -> int:
    return int(re.search(rf"const {name}: \w+ = (0x[0-9A-Fa-f_]+|\d+);", source()).group(1).replace("_", ""), 0)


def rust_evidence() -> list[tuple[int, int]]:
    body = source().split("EVIDENCE", 1)[1].split("];", 1)[0]
    return [(int(a, 16), int(w, 16)) for a, w in re.findall(r"\((0x[0-9A-Fa-f]+),\s*(0x[0-9A-Fa-f]+)\)", body)]


def cheat_block(title_part: str) -> str:
    text = CHEAT.read_text(encoding="utf-8")
    return text.split(title_part + "]", 1)[1].split("\n[", 1)[0]


def cheat_writes(block: str) -> dict[int, int]:
    """`04000000 addr v` 与 `08000000 addr hi lo` 写入(64 位写: 低字在 addr)。"""
    out: dict[int, int] = {}
    for kind, addr, a, b in re.findall(r"^0([48])000000 ([0-9A-F]{8}) ([0-9A-F]{8})(?: ([0-9A-F]{8}))?$", block, re.M):
        addr = int(addr, 16)
        if kind == "8":
            out[addr], out[addr + 4] = int(b, 16), int(a, 16)
        else:
            out[addr] = int(a, 16)
    return out


def forms() -> list[gen_parts.Form]:
    return gen_parts.parse()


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

    def test_patched_site(self):
        self.assertEqual(rust_const("SITE"), SITE)
        self.assertEqual(rust_const("RESUME"), RESUME)
        self.assertEqual(self.u32(SITE), 0xE5D01004)       # ldrb r1, [r0, #4]
        self.assertEqual(self.u32(SITE + 4), 0xE5C91000)   # strb r1, [sb]
        self.assertEqual(self.u32(RESUME), 0xE59D4028)     # ldr r4, [sp, #0x28]
        # 进入替换点前: r0 = [ip+0x54][fp[r4]] 即所选候选项
        self.assertEqual(self.u32(0xCA410), 0xE79B0104)
        self.assertEqual(self.u32(0xCA418), 0xE7910100)

    def test_no_branch_into_patch_body(self):
        """8 字节补丁的第二个字是地址; 任何 B/BL 落到 CA420 都会把它当指令执行。"""
        hits = [off for off, (w,) in zip(range(0, TEXT_END - 3, 4), struct.iter_unpack("<I", self.img[:TEXT_END & ~3]))
                if (w & 0x0E000000) == 0x0A000000 and w >> 28 != 0xF and branch_target(off, w) == SITE + 4]
        self.assertEqual(hits, [])
        # 选择器内到达替换点附近的只有 CA410(前一条)与 CA424(之后)
        targets = {branch_target(o, self.u32(o)) for o in range(SELECTOR, SELECTOR_END, 4)} - {None}
        self.assertIn(0xCA410, targets)
        self.assertIn(RESUME, targets)
        self.assertNotIn(SITE + 4, targets)

    def test_slot_and_group_registers(self):
        self.assertEqual(self.u32(0xCA384), 0xE0880108)  # add r0, r8, r8, lsl #2
        self.assertEqual(self.u32(0xCA388), 0xE0879100)  # add sb, r7, r0, lsl #2
        self.assertEqual(self.u32(0xCA394), 0xE7F91000)  # ldrb r1, [sb, r0]!  sb = this + 0xCA88 + 20g
        self.assertEqual(self.u32(0xCA398), 0xE3510000)  # cmp r1, #0          0 = 开局 / reset
        self.assertEqual(self.u32(0xCA584), 0xE2888001)  # add r8, r8, #1
        self.assertEqual(self.u32(0xCA2E8), 0xE59C6048)  # ldr r6, [ip, #0x48]  候选数
        self.assertEqual(rust_const("CANDIDATE_LIST"), 0x54)

    def test_first_random_flag_branch(self):
        """槽为 0 时查 [ip+0x24](BuiFirstRandomFlag): 为 0 直接跳 CA410 取组内第 0 项。"""
        self.assertEqual(self.u32(0xCA3D4), 0xE5DC0024)  # ldrb r0, [ip, #0x24]
        self.assertEqual(self.u32(0xCA3D8), 0xE3A04000)  # mov r4, #0
        self.assertEqual(self.u32(0xCA3DC), 0xE3500000)  # cmp r0, #0
        self.assertEqual(self.u32(0xCA3E0), 0x0A00000A)  # beq #0xca410
        self.assertEqual(branch_target(0xCA3E0, self.u32(0xCA3E0)), 0xCA410)
        self.assertEqual(rust_const("FIRST_RANDOM_FIELD"), 0x24)

    def test_form_field(self):
        # 原生代码也按 u16 读 +0xB5F0 并与形态号比较(例: 0x202A0 cmp #0x58)
        self.assertEqual(self.u32(0x202A0), 0xE30B05F0)
        self.assertEqual(self.u32(0x202A4), 0xE1B400B0)
        self.assertEqual(rust_const("FORM_FIELD"), 0xB5F0)

    def test_cave_and_table_were_padding(self):
        """原金手指写的代码洞与表都在零填充里; 插件不再使用它们。"""
        self.assertEqual(self.img[CAVE:CAVE + 164], bytes(164))
        self.assertEqual(self.img[TABLE:TABLE + 532], bytes(532))


class CheatEquivalenceTest(unittest.TestCase):
    """插件跳板 + choose() 与原代码洞逐项对应。"""

    @classmethod
    def setUpClass(cls):
        cls.cave = cheat_writes(cheat_block("block 1/2"))
        cls.config = cheat_writes(cheat_block("block 2/2"))

    def test_cave_logic(self):
        c = self.cave
        self.assertEqual(c[CAVE], 0xE5D01004)                       # 原 ldrb r1, [r0, #4]
        self.assertEqual(c[CAVE + 0x10], 0xE5D90000)                # ldrb r0, [sb]   槽
        self.assertEqual(c[CAVE + 0x18], 0x1A00001C)                # bne 退出(槽非 0)
        self.assertEqual(c[CAVE + 0x1C], 0xE30B05F0)                # movw r0, #0xb5f0
        self.assertEqual(c[CAVE + 0x20], 0xE19700B0)                # ldrh r0, [r7, r0]
        self.assertEqual(c[CAVE + 0x54], 0xE7922108)                # ldr r2, [r2, r8, lsl #2]  按组取签名
        self.assertEqual(c[CAVE + 0x60], 0xE59C0054)                # ldr r0, [ip, #0x54]
        self.assertEqual(c[CAVE + 0x68], 0xE1530006)                # cmp r3, r6
        self.assertEqual(c[CAVE + 0x74], 0xE5944004)                # ldr r4, [r4, #4]
        self.assertEqual(c[CAVE + 0x78], 0xE3C444FF)                # bic r4, r4, #0xff000000
        self.assertEqual(c[CAVE + 0x80], 0x020210FF)                # andeq r1, r2, #0xff
        self.assertEqual(branch_target(CAVE + 0x9C, c[CAVE + 0x9C]), SITE + 4)
        hook = re.search(r"^04000000 000CA41C ([0-9A-F]{8})$", cheat_block("block 2/2"), re.M).group(1)
        self.assertEqual(branch_target(SITE, int(hook, 16)), CAVE)

    def test_plugin_mirrors_cave(self):
        text = source()
        for needle in ('"    ldrb r1, [r0, #4]"', '"    strb r1, [r9]"', "0xE51F_F004",
                       'link_name = "forge_hook_create"', "const HOOK_RECORD_BYTES: usize = 128;",
                       "word & 0x00FF_FFFF == signature", "(part as u32) << 16 | (group as u32) << 8 | id as u32",
                       "read_volatile(slot as *const u8) } != 0", "msr APSR_nzcvq"):
            self.assertIn(needle, text)
        for forbidden in ("forge::patch", "Patch::new", "forge_patch_"):
            self.assertNotIn(forbidden, code_only(LIB_RS), forbidden)

    def test_defaults_match_example(self):
        """默认配置 = 原 `000-三怪示例` 的表 (type_id, 组0签名, 组1签名) × 3。"""
        t = self.config
        self.assertEqual(t[TABLE], 3)
        rows = [tuple(t[TABLE + 4 + 12 * k + 4 * i] for i in range(3)) for k in range(3)]
        by_type = {f.type_id: f for f in forms()}
        expected = {}
        for type_id, *sigs in rows:
            form = by_type[type_id]
            for g, sig in enumerate(sigs):
                self.assertEqual(sig >> 8 & 0xFF, g)
                cand = form.candidates[(g, sig & 0xFF)]
                self.assertEqual(cand.signature, sig)
                expected[f"{form.code}_g{g}"] = cand.id
        body = source().split("const DEFAULTS", 1)[1].split("];", 1)[0]
        self.assertEqual(dict((k, int(v)) for k, v in re.findall(r'\("(\w+)", (\d+)\)', body)), expected)

    def test_all_converted_configs_are_menu_candidates(self):
        """原 347 条金手指里出现过的每个 (形态, 签名) 都能在菜单里选到。"""
        data = json.loads(CONVERSION.read_text(encoding="utf-8"))
        self.assertEqual((data["entry"], data["hook"], data["original"]), ("000CA2B4", "000CA41C", "E5D01004"))
        sigs = {(f.type_id, c.signature) for f in forms() for c in f.candidates.values()}
        seen = 0
        for entry in data["entries"]:
            for type_id, *groups in entry.get("configs", []):
                for g, sig in enumerate(groups):
                    if sig:
                        self.assertEqual(sig >> 8 & 0xFF, g, entry["title"])
                        self.assertIn((type_id, sig), sigs, entry["title"])
                        seen += 1
        self.assertGreater(seen, 200)


class SourceTest(unittest.TestCase):
    def test_generated_tables_current(self):
        r = subprocess.run([sys.executable, str(MOD / "scripts/gen_parts.py"), "--check"], capture_output=True, text=True)
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)

    def test_catalog_shape(self):
        fs = forms()
        self.assertEqual(len(fs), 44)
        self.assertEqual(sum(len(f.candidates) for f in fs), 151)
        self.assertIn("pub const FORM_COUNT: usize = 44;", PARTS_RS.read_text(encoding="utf-8"))
        self.assertEqual(len({f.type_id for f in fs}), 44)
        for f in fs:
            for (g, i), c in f.candidates.items():
                self.assertEqual((c.group, c.id), (g, i))
                self.assertTrue(1 <= c.id <= 255 and 0 <= c.part <= 255)

    def test_union_of_both_ranks_contains_shared_catalog(self):
        """catalog_both(两位阶共有) ⊆ 插件候选, 且共有项标为 HR/G。"""
        _, both = gen_parts.parse_catalog(gen_parts.CATALOG_BOTH)
        by_code = {f.code: f for f in forms()}
        for (code, g, i), (part, _) in both.items():
            c = by_code[code].candidates[(g, i)]
            self.assertEqual(c.part, part)
            self.assertEqual(c.ranks, {"H", "G"})

    def test_english_names_match_evidence(self):
        data = json.loads((MOD / "data/anatomy_evidence.json").read_text(encoding="utf-8"))
        for m in data["monsters"]:
            if m.get("name_en"):
                self.assertEqual(gen_parts.FORM_EN[m["monster"]], m["name_en"])

    def test_menu_text_is_ascii(self):
        """lib.rs 的字面量与英文表都用 Forge 自带的拉丁字体画, 必须是 ASCII。"""
        for literal in re.findall(r'"((?:[^"\\\n]|\\.)*)"', code_only(LIB_RS)):
            self.assertTrue(literal.isascii(), literal)
        for field, (en, _) in text_tables().items():
            self.assertTrue(en.isascii(), field)
        for en, _ in parts_pairs():
            self.assertTrue(en.isascii(), en)

    def test_languages_share_imgui_ids(self):
        """`###` 之后的 ImGui ID 两种语言相同: 切换语言不丢展开 / 下拉状态。"""
        tables = text_tables()
        self.assertGreater(len(tables), 8)
        pairs = list(tables.values()) + parts_pairs()
        self.assertGreater(len(pairs), 151 + 4 * 44)
        for en, zh in pairs:
            self.assertEqual("###" in en, "###" in zh, (en, zh))
            if "###" in en:
                self.assertEqual(en.split("###", 1)[1], zh.split("###", 1)[1], (en, zh))
        ids = [en.split("###", 1)[1] for en, _ in tables.values() if "###" in en]
        self.assertEqual(len(ids), len(set(ids)))

    def test_language_config(self):
        text = source()
        self.assertIn('entries[1] = ("language", LANGUAGE_DEFAULT as i32);', text)
        self.assertIn('entries[1] = ("language", LANGUAGE.load(Relaxed) as i32);', text)
        self.assertIn("const LANGUAGE_DEFAULT: usize = text::ZH;", text)
        # 选了中文但字体没就位时画英文表
        self.assertIn("text::ZH && font::push()", text)
        self.assertIn("menu_body(if pushed { text::ZH } else { text::EN })", text)

    def test_no_panic_paths(self):
        for path in (LIB_RS, CONFIG_RS):
            text = path.read_text(encoding="utf-8")
            for word in (".unwrap()", ".expect(", "panic!", "assert!", "Reader::read("):
                self.assertNotIn(word, text, f"{path.name}: {word}")

    def test_forge_version_pinned(self):
        self.assertIn('version = "=2.0.0"', (MOD / "plugin/Cargo.toml").read_text(encoding="utf-8"))

    def test_fixed_init_and_rank_conflict_metadata(self):
        """固定开局形态(轰龙 / 迅龙 / 冰牙龙)与跨位阶冲突形态(金狮子 / 夜鸟)的元数据准确。"""
        by_code = {f.code: f for f in forms()}
        fixed_forms = {f.code: tuple(f.fixed_init) for f in forms() if not f.first_random}
        self.assertEqual(fixed_forms, {
            "em032_00": (1, 2),  # 轰龙: 头 + 尾
            "em037_00": (1, 2),  # 迅龙: 刃翼 B + 刃翼 A
            "em042_00": (1, 4),  # 冰牙龙: 头 + 尾(mpPaElements 顺序 4 在 3 前)
        })
        non_init = sorted(
            (f.code, c.group, c.id) for f in forms() for c in f.candidates.values() if not c.init_ranks
        )
        self.assertEqual(non_init, [
            ("em032_00", 0, 3), ("em032_00", 1, 4),
            ("em037_00", 0, 5), ("em037_00", 1, 3),
            ("em042_00", 0, 2), ("em042_00", 1, 3),
        ])
        # 冰牙龙组 1 按原生顺序排: 4(尾) 在 3(翼 B) 之前
        self.assertEqual([c.id for c in by_code["em042_00"].group(1)], [4, 3])
        # 金狮子 / 夜鸟: (g0=1, g1=1) 分属上位与 G 位, init_ranks 交集为空
        for code in ("em023_00", "em079_00"):
            c0 = by_code[code].candidates[(0, 1)]
            c1 = by_code[code].candidates[(1, 1)]
            self.assertEqual(c0.init_ranks, {"H"})
            self.assertEqual(c1.init_ranks, {"G"})
            self.assertEqual(c0.init_ranks & c1.init_ranks, set())

    def test_defaults_are_vanilla_initial(self):
        """默认配置全都是原生可开局组合, 开箱不触发提醒。"""
        by_code = {f.code: f for f in forms()}
        body = source().split("const DEFAULTS", 1)[1].split("];", 1)[0]
        by_form: dict[str, dict[int, int]] = {}
        for key, val in re.findall(r'\("(\w+)", (\d+)\)', body):
            code, g = key.rsplit("_g", 1)
            by_form.setdefault(code, {})[int(g)] = int(val)
        for code, sel in by_form.items():
            f = by_code[code]
            c0 = f.candidates[(0, sel[0])]
            c1 = f.candidates[(1, sel[1])]
            self.assertTrue(c0.init_ranks & c1.init_ranks, f"{code} defaults not jointly valid at start")

    def test_warning_wiring(self):
        """静态校验 + 运行时校验 + 提醒展示路径完整接线。"""
        text = source()
        for needle in (
            "if c.init_ranks == 0",
            "(init_masks[0] & init_masks[1]) == 0",
            "read_volatile(resource.wrapping_add(FIRST_RANDOM_FIELD) as *const u8)",
            "if first_random == 0 && (id as u32) != native",
            "push_alert(ALERT_FIXED_OVERRIDE",
            "push_alert(ALERT_RANK_MISMATCH",
            "draw_toast(toast, io)",
            "reset_invalid_selections()",
        ):
            self.assertIn(needle, text, needle)

    def test_search_metadata_complete(self):
        """44 种形态均含 code 与小写 ASCII 筛选索引(em 编号 + 英文名 + 拼音全拼/首字母)。"""
        fs = forms()
        self.assertEqual(set(gen_parts.FORM_PINYIN), {f.code for f in fs})
        parts_src = PARTS_RS.read_text(encoding="utf-8")
        searches = dict(re.findall(r'code: "(em\d{3}_\d{2})",\s+names: \[[^\]]+\],\s+search: "([^"]+)"', parts_src))
        self.assertEqual(len(searches), 44)
        for code, py in gen_parts.FORM_PINYIN.items():
            self.assertTrue(py.isascii() and py == py.lower() and py.strip(), (code, py))
            self.assertIn(code, searches)
            self.assertTrue(searches[code].isascii() and searches[code] == searches[code].lower(), code)
            self.assertIn(py, searches[code])
        for query, expected_code in (
            ("xhl", "em002_00"),
            ("lll", "em057_00"),
            ("dl", "em081_00"),
            ("astalos", "em081_00"),
            ("081", "em081_00"),
            ("zjc", "em069_00"),
            ("cjc", "em069_00"),
        ):
            hits = [code for code, s in searches.items() if query in s]
            self.assertIn(expected_code, hits, (query, hits))

    def test_compact_menu_layout_wiring(self):
        """菜单改为筛选+右侧怪物下拉框(无 <>)、按最长文本算宽度的部位下拉框与已配置形态折叠区。"""
        text = source()
        self.assertNotIn("imgui::tree_node(form.titles", text)
        self.assertNotIn("hp_prev", text)
        self.assertNotIn("hp_next", text)
        for needle in (
            "input_text_with_hint",
            "ImGuiComboFlags::HeightLarge",
            "preview_cstr",
            "monster_combo_width(lang)",
            "form_parts_combo_width(form, lang)",
            "imgui::calc_text_size(",
            "imgui::get_frame_height()",
            "imgui::set_item_default_focus()",
            "imgui::tree_node_ex(header, ImGuiTreeNodeFlags::DefaultOpen)",
            "CONFIGURED_SCROLL_THRESHOLD",
            "imgui::begin_child(",
            "imgui::end_child();",
            "LAST_SEEN_FORM.store(index as u8, Relaxed);",
        ):
            self.assertIn(needle, text, needle)
        # 确认怪物下拉框紧跟在筛选框右侧(same_line 位于 input_text_with_hint 与 begin_combo(t.monster 之间)
        editor = text.split("fn draw_monster_editor", 1)[1].split("fn draw_configured_forms", 1)[0]
        pos_filter = editor.index("input_text_with_hint")
        pos_same_line = editor.index("imgui::same_line(", pos_filter)
        pos_monster = editor.index("begin_combo(t.monster", pos_same_line)
        self.assertTrue(pos_filter < pos_same_line < pos_monster)


@unittest.skipUnless(
    gen_parts.DOUMOUKA_DIR.is_dir() and any(gen_parts.DOUMOUKA_DIR.glob("*.rEmDouMouKaData")),
    "需要 extracted/ 里的 rEmDouMouKaData 解包资源",
)
class ExtractedDouMouKaTest(unittest.TestCase):
    """直接核对 88 个解包 XFS 资源与生成物 / 旧目录完全一致。"""

    def test_88_xfs_files_roundtrip_with_tsv(self):
        files = sorted(gen_parts.DOUMOUKA_DIR.glob("*.rEmDouMouKaData"))
        self.assertEqual(len(files), 88)
        from_xfs = gen_parts.parse_from_extracted()
        from_tsv = gen_parts.parse_from_tsv()
        self.assertEqual(gen_parts.render_tsv(from_xfs), gen_parts.render_tsv(from_tsv))
        self.assertEqual(gen_parts.render_rust(from_xfs), gen_parts.render_rust(from_tsv))

    def test_xfs_matches_archived_catalogs(self):
        """解包 XFS 导出的候选集与归档的上位 / G 位目录完全一致(无漏项、无部位漂移)。"""
        by_code = {f.code: f for f in gen_parts.parse_from_extracted()}
        for rank, path in gen_parts.CATALOGS:
            heads, items = gen_parts.parse_catalog(path)
            self.assertEqual(set(heads), set(by_code), path.name)
            xfs_items = {
                (f.code, c.group, c.id): (c.part, c.label)
                for f in by_code.values()
                for c in f.candidates.values()
                if rank in c.ranks
            }
            self.assertEqual(xfs_items, items, path.name)


class FontTest(unittest.TestCase):
    """Forge 默认字体没有中日韩, 中文菜单用插件自带的子集字体(做法同 cat-food-lock)。"""

    def test_module_wiring(self):
        self.assertIn('c"app:/nativeNX/hyper_parts/hyper-parts-cjk.ttf"', source())
        self.assertIn('#[path = "../../../../common/forge/menu_font.rs"]\nmod font;', source())
        text = FONT_RS.read_text(encoding="utf-8")
        # 只能用 ImFont::load(默认配置 + 按需烘焙), 自己传配置 / 字形范围会退化成 notdef 方框
        self.assertIn("ImFont::load(path)", text)
        for word in ("load_with", "build_ranges", "ImFontConfig", "GlyphRanges"):
            self.assertNotIn(word, code_only(FONT_RS), word)
        self.assertIn("imgui::push_font(&font, Some(unsafe { SIZE }))", text)  # 固定字号
        self.assertIn("imgui::pop_font", text)
        lib = source()
        self.assertIn('pub extern "C" fn forge_onImGuiInit', lib)
        self.assertIn('font::init(ctx, FONT_PATH, "hyper_parts")', lib)

    def test_font_asset(self):
        r = subprocess.run([sys.executable, "-B", str(MOD / "scripts/build_menu_font.py"), "--check"],
                           capture_output=True, text=True, encoding="utf-8")
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)  # 覆盖全部菜单字, release/ 已同步
        self.assertTrue(LICENSE.exists(), "OFL license missing")

    def test_font_has_truetype_outlines(self):
        """ImGui 用 stb_truetype, 它画不出 CID-keyed CFF —— 必须是 glyf 轮廓。"""
        try:
            from fontTools.ttLib import TTFont
        except ImportError:
            raise unittest.SkipTest("fontTools not installed")
        font = TTFont(FONT, lazy=True)
        self.assertIn("glyf", font)
        self.assertNotIn("CFF ", font)
        cmap = font.getBestCmap()
        for _, zh in list(text_tables().values()) + parts_pairs():
            for ch in zh:
                if not ch.isascii():
                    self.assertIn(ord(ch), cmap, f"font lacks {ch!r} ({zh!r})")

    def test_nro_embeds_font_path(self):
        if not NRO.exists():
            raise unittest.SkipTest(f"missing {NRO}")
        data = NRO.read_bytes()
        self.assertIn(b"app:/nativeNX/hyper_parts/hyper-parts-cjk.ttf", data)
        self.assertIn(b"forge_onImGuiInit", data)
        self.assertIn("雷狼龙".encode("utf-8"), data)


def _load_elf_in_unicorn(elf_bytes: bytes, main_base: int = 0x00200000, plugin_base: int = 0x50000000):
    """把编译好的 libhyper_parts.so 装进 Unicorn 并完成 ARM 动态重定位。"""
    stubs_base = 0x51000000
    tramp_base = 0x51003000
    stack_top = 0x52010000
    heap_base = 0x30000000
    heap_size = 0x200000

    u = uc.Uc(uc.UC_ARCH_ARM, uc.UC_MODE_ARM)
    u.ctl_set_cpu_model(ar.UC_CPU_ARM_MAX)
    u.reg_write(ar.UC_ARM_REG_C1_C0_2, 0xF00000)
    u.reg_write(ar.UC_ARM_REG_FPEXC, 0x40000000)
    u.mem_map(main_base, 0x00200000)
    u.mem_map(heap_base, heap_size)
    u.mem_map(stubs_base, 0x10000)
    u.mem_map(stack_top - 0x10000, 0x11000)

    for addr, word in rust_evidence():
        u.mem_write(main_base + addr, struct.pack("<I", word))
    u.mem_write(main_base + RESUME, struct.pack("<I", 0xE59D4028))

    secs = flc.sections(elf_bytes)
    syms = flc.elf_symbols(elf_bytes, secs, 2)
    sym_map = {s["name"]: plugin_base + s["value"] for s in syms if s["shndx"]}

    phoff = struct.unpack_from("<I", elf_bytes, 0x1C)[0]
    phsize, phnum = struct.unpack_from("<HH", elf_bytes, 0x2A)
    loads = [struct.unpack_from("<8I", elf_bytes, phoff + i * phsize) for i in range(phnum)]
    loads = [s for s in loads if s[0] == 1]
    plugin_size = (max(s[2] + s[5] for s in loads) + 0xFFF) & ~0xFFF
    u.mem_map(plugin_base, plugin_size)
    for _, offset, vaddr, _, filesz, _, _, _ in loads:
        u.mem_write(plugin_base + vaddr, elf_bytes[offset:offset + filesz])

    dynsec = next(s for s in secs if s["type"] == 11)
    strings = secs[dynsec["link"]]
    dyn = []
    stubs: dict[int, str] = {}
    for idx in range(dynsec["size"] // 16):
        name_off, value, _, _, _, shndx = struct.unpack_from("<3I2BH", elf_bytes, dynsec["off"] + idx * 16)
        name = flc.name_at(elf_bytes, strings["off"], name_off) if name_off else ""
        if shndx:
            dyn.append(plugin_base + value)
        elif name:
            addr = stubs_base + len(stubs) * 4
            stubs[addr] = name
            u.mem_write(addr, struct.pack("<I", 0xE12FFF1E))  # bx lr
            dyn.append(addr)
        else:
            dyn.append(0)

    for sec in secs:
        if sec["type"] != 9:  # SHT_REL
            continue
        for off in range(sec["off"], sec["off"] + sec["size"], 8):
            r_off, r_info = struct.unpack_from("<II", elf_bytes, off)
            kind, sym_i = r_info & 0xFF, r_info >> 8
            target = plugin_base + r_off
            cur = struct.unpack("<I", u.mem_read(target, 4))[0]
            if kind == 23:  # R_ARM_RELATIVE
                val = plugin_base + cur
            elif kind in (21, 22):  # R_ARM_GLOB_DAT / R_ARM_JUMP_SLOT
                val = dyn[sym_i]
            elif kind == 2:  # R_ARM_ABS32
                val = dyn[sym_i] + cur
            else:
                raise AssertionError(f"unsupported relocation {kind}")
            u.mem_write(target, struct.pack("<I", val & 0xFFFFFFFF))

    mapped_regions = [
        (main_base, 0x00200000, 5),
        (heap_base, heap_size, 3),
        (stubs_base, 0x10000, 5),
        (stack_top - 0x10000, 0x11000, 3),
        (plugin_base, plugin_size, 7),
    ]

    def on_svc(emu, intno, _data):
        if intno != 2:  # ARM SWI/SVC
            return
        info_ptr = emu.reg_read(ar.UC_ARM_REG_R0)
        query_addr = emu.reg_read(ar.UC_ARM_REG_R2)
        for base, sz, perm in mapped_regions:
            if base <= query_addr < base + sz:
                emu.mem_write(info_ptr, struct.pack("<QQIIIIII", base, sz, 3, 0, perm, 0, 0, 0))
                emu.reg_write(ar.UC_ARM_REG_R0, 0)
                emu.reg_write(ar.UC_ARM_REG_R1, 0)
                return
        emu.mem_write(info_ptr, struct.pack("<QQIIIIII", query_addr & ~0xFFF, 0x1000, 0, 0, 0, 0, 0, 0))
        emu.reg_write(ar.UC_ARM_REG_R0, 0)
        emu.reg_write(ar.UC_ARM_REG_R1, 0)

    u.hook_add(uc.UC_HOOK_INTR, on_svc)

    return u, sym_map, stubs, main_base, plugin_base, tramp_base, stack_top, heap_base


@unittest.skipUnless(ELF.is_file(), "需要先构建 hyper-parts ELF")
class ElfAndRuntimeTest(unittest.TestCase):
    """核对构建产物 ELF 的版本声明、导入符号、无 VFP 约束与 Unicorn 实机跳板执行。"""

    def test_elf_version_and_imports(self):
        data = ELF.read_bytes()
        secs = flc.sections(data)
        funcs = flc.elf_symbols(data, secs, 2)
        required, pname = flc.declared_info(data, secs, funcs)
        self.assertEqual(required, (2, 0, 0))
        self.assertEqual(pname, "Hyper Parts")
        self.assertTrue(flc.satisfies((2, 0, 0), required))
        self.assertFalse(flc.satisfies((1, 5, 1), required))
        self.assertFalse(flc.satisfies((1, 4, 1), required))

        imports = sorted({s["name"] for s in flc.elf_symbols(data, secs, 11) if s["shndx"] == 0})
        self.assertIn("forge_hook_create", imports)
        self.assertEqual([s for s in imports if s.startswith("forge_patch_")], [])

        loader = FORGE_LOADER if FORGE_LOADER.is_file() else (RECOMP_EXE if RECOMP_EXE.is_file() else None)
        if loader is not None:
            image = flc.loader_image(loader)
            sdk_image = flc.extra_sdk_image(loader, None)
            missing = [s for s in imports if s.encode() not in image and (not sdk_image or s.encode() not in sdk_image)]
            self.assertEqual(missing, [], f"missing imports in {loader}: {missing}")

    @unittest.skipUnless(Cs is not None, "需要 capstone")
    def test_trampoline_and_pick_have_no_vfp(self):
        data = ELF.read_bytes()
        secs = flc.sections(data)
        syms = flc.elf_symbols(data, secs, 2)
        by_addr = {s["value"]: s for s in syms if s["shndx"] and s["size"]}
        text_sec = next(s for s in secs if s["sname"] == ".text")
        md = Cs(CS_ARCH_ARM, CS_MODE_ARM | CS_MODE_LITTLE_ENDIAN)
        md.detail = True
        starts = [s["value"] for s in syms if s["shndx"] and s["size"] and (
            s["name"] == "hyper_parts_trampoline" or s["name"].endswith("4pick")
        )]
        self.assertEqual(len(starts), 2)
        queue = list(starts)
        visited: set[int] = set()
        while queue:
            addr = queue.pop()
            if addr in visited or addr not in by_addr:
                continue
            visited.add(addr)
            fn = by_addr[addr]
            self.assertNotIn("panic", fn["name"])
            off = text_sec["off"] + (fn["value"] - text_sec["addr"])
            for insn in md.disasm(data[off:off + fn["size"]], fn["value"]):
                self.assertFalse(insn.mnemonic.startswith("v"), f"{fn['name']}@{insn.address:#x}: {insn.mnemonic}")
                if insn.mnemonic in ("bl", "b") and insn.operands and insn.operands[0].type == 2:
                    target = insn.operands[0].imm & 0xFFFFFFFF
                    if target in by_addr and target != fn["value"]:
                        queue.append(target)

    @unittest.skipUnless(uc is not None, "需要 unicorn")
    def test_unicorn_hook_install_and_trampoline(self):
        elf_bytes = ELF.read_bytes()

        def run_session(*, fail_hook: bool = False):
            u, syms, stubs, main_base, plugin_base, tramp_base, stack_top, heap_base = _load_elf_in_unicorn(elf_bytes)
            hook_calls: list[tuple[int, int, int, int]] = []
            alloc_next = [heap_base + 0x100000]
            stop_addr = 0x5100F000

            def on_stub(emu, address, _size, _data):
                name = stubs.get(address)
                if not name:
                    return
                if name == "forge_mem_getMainTextAddr":
                    emu.reg_write(ar.UC_ARM_REG_R0, main_base)
                elif name == "forge_log_getLevel":
                    emu.reg_write(ar.UC_ARM_REG_R0, 0)
                elif name == "forge_fs_mountSaveData":
                    emu.reg_write(ar.UC_ARM_REG_R0, 0)  # false = 挂载失败, 走默认配置
                elif name == "forge_hook_create":
                    out = emu.reg_read(ar.UC_ARM_REG_R0)
                    target = emu.reg_read(ar.UC_ARM_REG_R1)
                    detour = emu.reg_read(ar.UC_ARM_REG_R2)
                    orig_ptr = emu.reg_read(ar.UC_ARM_REG_R3)
                    hook_calls.append((out, target, detour, orig_ptr))
                    # 按 Forge 1.4.1 最大布局写满 64 字节, 验证不会写爆栈或越界
                    emu.mem_write(out, b"\x5A" * 64)
                    if fail_hook:
                        if orig_ptr:
                            emu.mem_write(orig_ptr, struct.pack("<I", 0))
                    else:
                        emu.mem_write(target, struct.pack("<II", 0xE51FF004, detour))
                        if orig_ptr:
                            emu.mem_write(orig_ptr, struct.pack("<I", tramp_base))
                elif name in ("malloc", "realloc"):
                    sz = emu.reg_read(ar.UC_ARM_REG_R0 if name == "malloc" else ar.UC_ARM_REG_R1)
                    ptr = alloc_next[0]
                    alloc_next[0] = (ptr + max(sz, 16) + 15) & ~15
                    emu.reg_write(ar.UC_ARM_REG_R0, ptr)

            u.hook_add(uc.UC_HOOK_CODE, on_stub, begin=0x51000000, end=0x51002000)

            # 1) forge_onLoad
            params_addr = heap_base + 0x100
            u.reg_write(ar.UC_ARM_REG_SP, stack_top)
            u.reg_write(ar.UC_ARM_REG_R0, params_addr)
            u.reg_write(ar.UC_ARM_REG_LR, stop_addr)
            u.emu_start(syms["forge_onLoad"], stop_addr)
            raw_params = bytes(u.mem_read(params_addr, 72))
            ver = struct.unpack("<HHH", raw_params[:6])
            self.assertEqual(ver, (2, 0, 0))
            self.assertEqual(raw_params[6:70].split(b"\0", 1)[0], b"Hyper Parts")

            # 2) forge_onInit
            u.reg_write(ar.UC_ARM_REG_SP, stack_top)
            u.reg_write(ar.UC_ARM_REG_R0, params_addr)
            u.reg_write(ar.UC_ARM_REG_LR, stop_addr)
            u.emu_start(syms["forge_onInit"], stop_addr)
            return u, syms, hook_calls, main_base, stack_top, heap_base

        # 失败路径: hook 未安装时 INSTALLED 必须为 0
        u_fail, syms_fail, calls_fail, main_base, _, _ = run_session(fail_hook=True)
        self.assertEqual(len(calls_fail), 1)
        installed_sym = next(v for k, v in syms_fail.items() if "INSTALLED" in k)
        self.assertEqual(u_fail.mem_read(installed_sym, 1)[0], 0)

        # 成功路径: 校验 hook_create 参数、写入的跳转与跳板实机回放
        u, syms, calls, main_base, stack_top, heap_base = run_session(fail_hook=False)
        self.assertEqual(len(calls), 1)
        out, target, detour, orig_ptr = calls[0]
        self.assertEqual(target, main_base + SITE)
        self.assertEqual(detour, syms["hyper_parts_trampoline"])
        self.assertNotEqual(orig_ptr, 0)
        installed_sym = next(v for k, v in syms.items() if "INSTALLED" in k)
        applied_sym = next(v for k, v in syms.items() if "APPLIED" in k)
        alert_seq_sym = next(v for k, v in syms.items() if "ALERT_SEQ" in k)
        last_alert_sym = next(v for k, v in syms.items() if "LAST_ALERT" in k)
        selected_sym = next(v for k, v in syms.items() if "SELECTED_FORM" in k)
        last_seen_sym = next(v for k, v in syms.items() if "LAST_SEEN_FORM" in k)
        self.assertEqual(u.mem_read(installed_sym, 1)[0], 1)
        # 默认配置下首个已配置形态为雄火龙(index=2), 未见怪前 LAST_SEEN_FORM 为 0xFF
        self.assertEqual(u.mem_read(selected_sym, 1)[0], 2)
        self.assertEqual(u.mem_read(last_seen_sym, 1)[0], 0xFF)

        def run_site(type_id: int, slot_val: int, native_id: int, group: int, cands: list[tuple[int, int, int]],
                     first_random: int = 1):
            this_ptr = heap_base + 0x10000
            res_ptr = heap_base + 0x20000
            list_ptr = heap_base + 0x21000
            entry_base = heap_base + 0x22000
            native_entry = heap_base + 0x23000
            slot_ptr = this_ptr + 0xCA88 + 20 * group

            u.mem_write(this_ptr + 0xB5F0, struct.pack("<H", type_id))
            u.mem_write(slot_ptr, bytes([slot_val]))
            u.mem_write(res_ptr + 0x24, bytes([first_random]))
            u.mem_write(res_ptr + 0x54, struct.pack("<I", list_ptr))
            u.mem_write(native_entry + 4, bytes([native_id, group, 0, 0]))
            for idx, (cid, grp, part) in enumerate(cands):
                e_addr = entry_base + idx * 16
                u.mem_write(list_ptr + idx * 4, struct.pack("<I", e_addr))
                u.mem_write(e_addr + 4, bytes([cid, grp, part, 0]))

            sentinel_cpsr = (0xA << 28) | 0x10  # N=1, Z=0, C=1, V=0
            u.reg_write(ar.UC_ARM_REG_CPSR, sentinel_cpsr)
            u.reg_write(ar.UC_ARM_REG_SP, stack_top)
            u.reg_write(ar.UC_ARM_REG_R0, native_entry)
            u.reg_write(ar.UC_ARM_REG_R2, 0x22222222)
            u.reg_write(ar.UC_ARM_REG_R3, 0x33333333)
            u.reg_write(ar.UC_ARM_REG_R4, 0x44444444)
            u.reg_write(ar.UC_ARM_REG_R5, 0x55555555)
            u.reg_write(ar.UC_ARM_REG_R6, len(cands))
            u.reg_write(ar.UC_ARM_REG_R7, this_ptr)
            u.reg_write(ar.UC_ARM_REG_R8, group)
            u.reg_write(ar.UC_ARM_REG_R9, slot_ptr)
            u.reg_write(ar.UC_ARM_REG_R10, 0xAAAAAAAA)
            u.reg_write(ar.UC_ARM_REG_R11, 0xBBBBBBBB)
            u.reg_write(ar.UC_ARM_REG_R12, res_ptr)
            u.reg_write(ar.UC_ARM_REG_LR, 0xCAFEBABE)

            # 从被挂钩的 main+0xCA41C 起跑, 经 ldr pc 进跳板再返回 main+0xCA424
            u.emu_start(main_base + SITE, main_base + RESUME)

            self.assertEqual(u.reg_read(ar.UC_ARM_REG_PC), main_base + RESUME)
            self.assertEqual(u.reg_read(ar.UC_ARM_REG_SP), stack_top)
            self.assertEqual(u.reg_read(ar.UC_ARM_REG_R0), native_entry)
            self.assertEqual(u.reg_read(ar.UC_ARM_REG_R2), 0x22222222)
            self.assertEqual(u.reg_read(ar.UC_ARM_REG_R3), 0x33333333)
            self.assertEqual(u.reg_read(ar.UC_ARM_REG_R4), 0x44444444)
            self.assertEqual(u.reg_read(ar.UC_ARM_REG_R5), 0x55555555)
            self.assertEqual(u.reg_read(ar.UC_ARM_REG_R6), len(cands))
            self.assertEqual(u.reg_read(ar.UC_ARM_REG_R7), this_ptr)
            self.assertEqual(u.reg_read(ar.UC_ARM_REG_R8), group)
            self.assertEqual(u.reg_read(ar.UC_ARM_REG_R9), slot_ptr)
            self.assertEqual(u.reg_read(ar.UC_ARM_REG_R10), 0xAAAAAAAA)
            self.assertEqual(u.reg_read(ar.UC_ARM_REG_R11), 0xBBBBBBBB)
            self.assertEqual(u.reg_read(ar.UC_ARM_REG_R12), res_ptr)
            self.assertEqual(u.reg_read(ar.UC_ARM_REG_LR), 0xCAFEBABE)
            self.assertEqual(u.reg_read(ar.UC_ARM_REG_CPSR) & 0xF8000000, sentinel_cpsr & 0xF8000000)
            return u.reg_read(ar.UC_ARM_REG_R1), u.mem_read(slot_ptr, 1)[0]

        rathalos = next(f for f in forms() if f.code == "em002_00")
        rath_cands = [(c.id, c.group, c.part) for c in rathalos.candidates.values()]

        # Case 1: 槽=0(开局), 默认配置把雄火龙组0改成 ID=1(头), 同时记录 LAST_SEEN_FORM=2
        r1, slot = run_site(rathalos.type_id, 0, 2, 0, rath_cands, first_random=1)
        self.assertEqual((r1, slot), (1, 1))
        self.assertEqual(struct.unpack("<I", u.mem_read(applied_sym, 4))[0], 1)
        self.assertEqual(u.mem_read(last_seen_sym, 1)[0], 2)

        # Case 2: 槽!=0(战斗轮换), 必须保留原生 ID=2 且不递增 APPLIED
        r1, slot = run_site(rathalos.type_id, 1, 2, 0, rath_cands, first_random=1)
        self.assertEqual((r1, slot), (2, 2))
        self.assertEqual(struct.unpack("<I", u.mem_read(applied_sym, 4))[0], 1)

        # Case 3: BuiFirstRandomFlag=0 且所选 != 原生 -> 替换并触发 ALERT_FIXED_OVERRIDE(reason=1)
        r1, slot = run_site(rathalos.type_id, 0, 2, 0, rath_cands, first_random=0)
        self.assertEqual((r1, slot), (1, 1))
        self.assertEqual(struct.unpack("<I", u.mem_read(alert_seq_sym, 4))[0], 1)
        packed = struct.unpack("<I", u.mem_read(last_alert_sym, 4))[0]
        self.assertEqual(packed >> 30, 1)  # ALERT_FIXED_OVERRIDE

        # Case 4: 候选表缺少所选签名 -> 回退原生 ID=2 并触发 ALERT_RANK_MISMATCH(reason=2)
        cands_without_head = [c for c in rath_cands if not (c[1] == 0 and c[0] == 1)]
        r1, slot = run_site(rathalos.type_id, 0, 2, 0, cands_without_head, first_random=1)
        self.assertEqual((r1, slot), (2, 2))
        self.assertEqual(struct.unpack("<I", u.mem_read(alert_seq_sym, 4))[0], 2)
        packed = struct.unpack("<I", u.mem_read(last_alert_sym, 4))[0]
        self.assertEqual(packed >> 30, 2)  # ALERT_RANK_MISMATCH


if __name__ == "__main__":
    unittest.main()
