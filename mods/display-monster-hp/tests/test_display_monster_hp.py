#!/usr/bin/env python3
"""display-monster-hp 离线测试: 用 memory.bin 复核血量字段(param+0x370 / +0x374)与 actor -> param 路径,
并核对插件源码的常量、安全约束。

用法: python mods/display-monster-hp/tests/test_display_monster_hp.py -v
缺 extracted/ 时镜像相关用例跳过。
"""
from __future__ import annotations

import re
import struct
import sys
import unittest
from pathlib import Path

MOD = Path(__file__).resolve().parents[1]
ROOT = MOD.parents[1]
sys.path.insert(0, str(ROOT / "common"))
from mhgu.paths import MAIN_IMAGE  # noqa: E402

SRC = MOD / "plugin/src"
LIB_RS = SRC / "lib.rs"
MEM_RS = ROOT / "common/forge/mem.rs"
CONFIG_RS = ROOT / "common/forge/config.rs"

MANAGER_ROOT = 0x1851FE0
GOT_MANAGER = 0x1838BC0
#: 扣血函数入口(r0 = actor)。
DAMAGE_FN = 0x97DDC


def source() -> str:
    return LIB_RS.read_text(encoding="utf-8")


def rust_const(name: str) -> int:
    match = re.search(rf"const {name}: \w+ = (0x[0-9A-Fa-f_]+|[\d_]+);", source())
    return int(match.group(1).replace("_", ""), 0)


def rust_evidence() -> list[tuple[int, int]]:
    body = source().split("EVIDENCE", 1)[1].split("];", 1)[0]
    return [(int(a, 16), int(w, 16)) for a, w in re.findall(r"\((0x[0-9A-Fa-f]+),\s*(0x[0-9A-Fa-f]+)\)", body)]


def rust_defaults() -> dict[str, int]:
    body = source().split("DEFAULTS", 1)[1].split("];", 1)[0]
    return {k: int(v) for k, v in re.findall(r'\("(\w+)", (-?\d+)\)', body)}


def ldr_imm(word: int) -> tuple[str, int, int, int] | None:
    """A32 `ldr/str Rd, [Rn, #+imm12]`(cond AL, 无回写) -> (op, rd, rn, imm)。"""
    if (word & 0xFFF00000) == 0xE5900000:
        return "ldr", (word >> 12) & 0xF, (word >> 16) & 0xF, word & 0xFFF
    if (word & 0xFFF00000) == 0xE5800000:
        return "str", (word >> 12) & 0xF, (word >> 16) & 0xF, word & 0xFFF
    return None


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

    def test_damage_function_param(self):
        """main+0x97DDC: r9 = actor; r10 = actor + 0x1428(`ldr r6, [r10, r0]!`, r0 = 0x1428)。"""
        self.assertEqual(self.u32(DAMAGE_FN), 0xE92D4FF0)          # push {r4-r11, lr}
        self.assertEqual(self.u32(DAMAGE_FN + 0x10), 0xE1A09000)   # mov r9, r0
        self.assertEqual(self.u32(DAMAGE_FN + 0x14), 0xE3010428)   # movw r0, #0x1428
        self.assertEqual(self.u32(DAMAGE_FN + 0x18), 0xE1A0A009)   # mov r10, r9
        self.assertEqual(self.u32(DAMAGE_FN + 0x1C), 0xE7BA6000)   # ldr r6, [r10, r0]!
        self.assertEqual(rust_const("PARAM_POINTER"), 0x1428)

    def test_hp_subtract(self):
        """0x98BA4..0x98BC0: r1 = [r10] = param; hp = [r1+0x370], max = [r1+0x374]; [r1+0x370] = hp - dmg。"""
        self.assertEqual(ldr_imm(self.u32(0x98BA4)), ("ldr", 1, 10, 0))      # ldr r1, [r10]
        self.assertEqual(ldr_imm(self.u32(0x98BB0)), ("ldr", 0, 1, 0x370))   # 秒杀金手指可能改写这一条
        self.assertEqual(ldr_imm(self.u32(0x98BB4)), ("ldr", 2, 1, 0x374))
        self.assertEqual(self.u32(0x98BB8), 0xE0403006)                      # sub r3, r0, r6
        self.assertEqual(ldr_imm(self.u32(0x98BC0)), ("str", 3, 1, 0x370))
        self.assertEqual(rust_const("HP"), 0x370)
        self.assertEqual(rust_const("HP_MAX"), 0x374)

    def test_hp_clamp(self):
        """扣血后重读 [param+0x370], < 0 写 0, > max 写 max: 读到的值落在 0..=max。"""
        self.assertEqual(ldr_imm(self.u32(0x98BC8)), ("ldr", 0, 10, 0))      # ldr r0, [r10]
        self.assertEqual(ldr_imm(self.u32(0x98BCC)), ("ldr", 1, 0, 0x370))
        self.assertEqual(self.u32(0x98BD4), 0xBA000007)                      # blt 0x98BF8
        self.assertEqual(self.u32(0x98BF8), 0xE3A02000)                      # mov r2, #0
        self.assertEqual(ldr_imm(self.u32(0x98BFC)), ("str", 2, 0, 0x370))

    def test_slot_getter(self):
        """main+0x5CEB4: getter(manager, i) = i > 9 ? 0 : manager->slots[i](+0x1C)。"""
        self.assertEqual(self.u32(0x5CEBC), 0xE3510009)  # cmp r1, #9
        self.assertEqual(self.u32(0x5CEC4), 0xE0820101)  # add r0, r2, r1, lsl #2
        self.assertEqual(rust_const("SLOTS"), 0x1C)
        self.assertEqual(rust_const("SLOT_COUNT"), 10)

    def test_manager_root_is_referenced(self):
        self.assertEqual(self.u32(GOT_MANAGER), MANAGER_ROOT)
        self.assertEqual(rust_const("MANAGER_ROOT"), MANAGER_ROOT)


class SourceTest(unittest.TestCase):
    def test_same_selection_as_monster_size(self):
        """大型怪物的判定(manager、槽位、分类字节、param 指针)与 monster-size 一致。"""
        other = (ROOT / "mods/monster-size/plugin/src/lib.rs").read_text(encoding="utf-8")
        for name in ("MANAGER_ROOT", "SLOTS", "CLASS_FLAG", "PARAM_POINTER"):
            mine = rust_const(name)
            theirs = int(re.search(rf"const {name}: \w+ = (0x[0-9A-Fa-f]+|\d+);", other).group(1), 0)
            self.assertEqual(mine, theirs, name)

    def test_read_only(self):
        """插件只读游戏内存: 不调用 mem::wr / write_volatile, 不装 hook / patch。"""
        for path in SRC.glob("*.rs"):
            text = path.read_text(encoding="utf-8")
            for word in ("mem::wr(", "write_volatile", "install_hook", "forge::hook", "patch::"):
                self.assertNotIn(word, text, f"{path.name}: {word}")

    def test_no_panic_paths(self):
        # SRC 里含 text.rs(菜单文字表 + Line); 共用的中文菜单字体模块也要查。
        for path in (*SRC.glob("*.rs"), MEM_RS, CONFIG_RS, ROOT / "common/forge/menu_font.rs"):
            text = path.read_text(encoding="utf-8")
            for word in (".unwrap()", ".expect(", "panic!", "assert!", "Reader::read("):
                self.assertNotIn(word, text, f"{path.name}: {word}")

    def test_no_spin_atomics(self):
        for path in SRC.glob("*.rs"):
            text = path.read_text(encoding="utf-8")
            for word in (".swap(", ".fetch_", "compare_exchange"):
                self.assertNotIn(word, text, f"{path.name}: {word}")

    def test_defaults(self):
        self.assertEqual(
            rust_defaults(),
            {"enabled": 1, "x": 78, "y": 3, "scale": 100, "bar": 1, "percent": 1, "background": 1},
        )
        # language 追加在最后(旧配置文件的键顺序不变), 默认中文 = text::ZH = 1
        body = source().split("const DEFAULTS", 1)[1].split("];", 1)[0]
        keys = re.findall(r'\("(\w+)",', body)
        self.assertEqual(keys, ["enabled", "x", "y", "scale", "bar", "percent", "background", "language"])
        self.assertIn('("language", LANGUAGE_DEFAULT as i32)', body)
        self.assertIn("const LANGUAGE_DEFAULT: usize = text::ZH;", source())
        self.assertIn("pub const ZH: usize = 1;", (SRC / "text.rs").read_text(encoding="utf-8"))

    def test_readme_keys(self):
        readme = (MOD / "README.md").read_text(encoding="utf-8")
        for key, value in {**rust_defaults(), "language": 1}.items():
            self.assertIn(f"{key} = {value}", readme, key)

    def test_menu_labels_from_text_table(self):
        """菜单标签在 text.rs 两张表里各一条, `###` ID 相同。"""
        text = (SRC / "text.rs").read_text(encoding="utf-8")
        for name in ("enabled", "language", "bar", "percent", "background", "x", "y", "scale"):
            self.assertEqual(text.count(f'###display_monster_hp_{name}"'), 2, name)

    def test_forge_version_pinned(self):
        self.assertIn('version = "=2.0.0"', (MOD / "plugin/Cargo.toml").read_text(encoding="utf-8"))

    def test_overlay_column_gap(self):
        """悬浮窗按左右文本实测宽度自动撑开并保证 Monster N 与血量之间至少有 COL_GAP 间隔。"""
        overlay = (SRC / "overlay.rs").read_text(encoding="utf-8")
        col_gap = re.search(r"const COL_GAP: f32 = ([\d.]+);", overlay)
        self.assertIsNotNone(col_gap, "missing COL_GAP")
        self.assertGreaterEqual(float(col_gap.group(1)), 16.0)
        self.assertIn("ceil_px(left_w) + col_gap + ceil_px(right_w)", overlay)
        self.assertIn("Monster { hp: monster.max, max: monster.max }", overlay)
        self.assertIn(".max(inner_left + ceil_px(left_w) + col_gap)", overlay)


if __name__ == "__main__":
    unittest.main()
