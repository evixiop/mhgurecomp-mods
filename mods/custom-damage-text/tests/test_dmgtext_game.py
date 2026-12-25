"""游戏侧偏移复核: `plugin/src/game.rs` 的常量 vs MHGU 1.4.0 main 的 `memory.bin`。

仓库 AGENTS.md §3.8: 新地址要在 `docs/EVIDENCE.md` 写明证据, 并在测试里用 `memory.bin` 复核。

- `Constants`: game.rs 与模拟器(`scripts/dmgtext_emu.py`)的同名常量一致; 不需要解包数据。
- `MainImage`: 入口指令字、调用者、证据指令、重定位; 需要
  `extracted/mhgu_1.4.0/nso/main/memory.bin`(`MHGU_EXTRACTED` 可覆盖)。

不依赖反汇编器: 每条证据直接比对指令字, 只自己解 `bl` 和 PIC 取 GOT 的两条指令。
这里通过只说明静态证据成立, 不等于实机验证。
"""
from __future__ import annotations

import json
import os
import re
import struct
import subprocess
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
import dmgtext_emu as fe  # noqa: E402

GAME_RS = ROOT / "plugin" / "src" / "game.rs"
GAME_ROOT = Path(os.environ.get("MHGU_EXTRACTED", ROOT.parents[1] / "extracted" / "mhgu_1.4.0"))
MAIN_NSO = GAME_ROOT / "nso" / "main"
IMAGE, METADATA = MAIN_NSO / "memory.bin", MAIN_NSO / "metadata.json"

R_ARM_JUMP_SLOT, R_ARM_RELATIVE = 22, 23
DT_RELSZ, DT_STRTAB, DT_SYMTAB, DT_REL, DT_JMPREL, DT_PLTRELSZ = 18, 5, 6, 17, 23, 2

# main+0x276748: `add r0, r0, r1, lsl #2; ldr r0, [r0, #0x1c]; bx lr` —— 按序号取玩家对象。
GET_PLAYER = 0x276748
# main+0x1FA18: 相机类构造函数里给对象装虚表的那条 `ldr r0, [pc, r0]`。
CAMERA_CTOR_VTABLE_LOAD = 0x1FA18


def rust_constants(path: Path = GAME_RS) -> dict:
    """解析 game.rs 的 `pub const`(整数 / 浮点)以及 ENTRY_WORDS、KEY_FIELDS 两张表。"""
    text = path.read_text(encoding="utf-8")
    out: dict = {}
    for name, value in re.findall(r"pub const ([A-Z0-9_]+): (?:u8|u32|usize|f32) = ([^;]+);", text):
        value = value.replace("_", "").strip()
        if "<<" in value:
            a, b = value.split("<<", 1)
            out[name] = int(a.strip(), 0) << int(b.strip(), 0)
        else:
            out[name] = float(value) if "." in value else int(value, 0)
    entry = re.search(r"pub const ENTRY_WORDS: \[\(u32, \[u32; 2\]\); 11\] = \[(.*?)\];", text, re.S)
    out["ENTRY_WORDS"] = [
        (out[name], (int(w0.replace("_", ""), 16), int(w1.replace("_", ""), 16)))
        for name, w0, w1 in re.findall(r"\(([A-Z_]+), \[0x([0-9A-Fa-f_]+), 0x([0-9A-Fa-f_]+)\]\)", entry.group(1))
    ]
    keys = re.search(r"pub const KEY_FIELDS: \[\(u32, u32\); 9\] =\s*\[(.*?)\];", text, re.S)
    out["KEY_FIELDS"] = [(int(offset, 16), int(size)) for offset, size in
                         re.findall(r"\(0x([0-9A-Fa-f]+), (\d+)\)", keys.group(1))]
    shells = re.search(r"pub const SHELL_VTABLES: \[\(u32, u8\); (\d+)\] = \[(.*?)\];", text, re.S)
    out["SHELL_VTABLES"] = [(int(vt.replace("_", ""), 16), int(sid)) for vt, sid in
                            re.findall(r"\(0x([0-9A-Fa-f_]+),\s*(\d+)\)", shells.group(2))]
    return out


RS = rust_constants()


class Constants(unittest.TestCase):
    """不需要解包数据。"""

    SHARED = ("HIT_DISPATCH", "AFFINITY", "PART_DAMAGE", "VIEW_RENDER", "CAMERA_SUBMIT",
              "PLAYER_HIT_APPLY", "SHELL_HIT_SETUP", "PROWLER_HIT_APPLY",
              "TYPE_DAMAGE", "POISON_UPDATE", "BLAST_PROC", "MAIN_CAMERA_VTABLE",
              "DESIRED_LANGUAGE_GOT", "VIEWPORT_CAMERA", "MAIN_SPAN",
              "SMAIN", "SMAIN_FPS",
              "DEPART", "DEPART_REMAIN_TICKS", "DEPART_PHASE", "DEPART_STATUS", "DEPART_QUEST_DATA",
              "DEPART_LIMIT_MIN", "DEPART_QUEST_ID", "DEPART_SPAN", "DEPART_UNLIMITED",
              "HIT_STRIDE", "SHELL_HIT_BASE", "SHELL_HIT_SLOTS", "SHELL_SETUP_PARAM", "SHELL_SETUP_SH_IDX",
              "HIT_ACTIVE", "HIT_SEQ", "HIT_MV",
              "HIT_FLAG_SHOT", "HIT_FLAG_MELEE", "HIT_FLAG_SPECIAL_MELEE", "HIT_FLAG_KINSECT", "HIT_SUBFLAGS",
              "ZONE_INFO_PART", "ENEMY_FAST_PARTS", "ENEMY_HZ_TABLE", "ENEMY_HZ_PTRS",
              "ENEMY_POS", "ENEMY_FORM", "ENEMY_FORM_SPAN",
              "ENEMY_PARAM_HP", "ENEMY_PARAM_MAX_HP", "ENEMY_PARAM_MIN_HP_RATIO", "ENEMY_PARAM_PART_DMG",
              "ENEMY_PARAM_RAGE_STATE", "ENEMY_PARAM_STATUS_SPAN",
              "ENEMY_PARAM_POISON_DMG", "ENEMY_PARAM_BLAST_PART",
              "DMG_TYPE_FIRE", "DMG_TYPE_WATER", "DMG_TYPE_THUNDER", "DMG_TYPE_DRAGON", "DMG_TYPE_ICE",
              "DMG_TYPE_ELEM_MIN", "DMG_TYPE_ELEM_MAX", "DMG_TYPE_PHYS_SPECIAL",
              "PLAYER_DAMAGE_WEIGHTS",
              "PLAYER_ACT_ST", "PLAYER_ACT_NO", "WEAK_HITZONE")
    OPTIONAL = ("PLAYER_MANAGER", "PLAYER_SLOTS", "LOCAL_INFO", "LOCAL_INDEX", "HIT_SPAN")

    def test_parsed_everything(self):
        self.assertEqual(len(RS["ENTRY_WORDS"]), 11)
        self.assertEqual(len(RS["KEY_FIELDS"]), 9)
        for name in self.SHARED + ("HIT_AFFINITY", "HIT_OWNER_KIND", "WEAK_HITZONE", "KEY_BYTES"):
            self.assertIn(name, RS)

    def test_emulator_uses_the_same_offsets(self):
        for name in self.SHARED:
            with self.subTest(name=name):
                self.assertEqual(getattr(fe, name), RS[name])
        for name in self.OPTIONAL:
            if hasattr(fe, name):
                with self.subTest(name=name):
                    self.assertEqual(getattr(fe, name), RS[name])
        self.assertEqual(dict(RS["ENTRY_WORDS"]), dict(fe.ENTRY_WORDS))
        self.assertEqual(RS["KEY_FIELDS"], [tuple(field) for field in fe.KEY_FIELDS])

    def test_hit_fields_stay_inside_the_checked_span(self):
        span = RS["HIT_SPAN"]
        self.assertEqual(sum(size for _offset, size in RS["KEY_FIELDS"]), RS["KEY_BYTES"])
        for offset, size in RS["KEY_FIELDS"] + [(RS["HIT_OWNER"], 4), (RS["HIT_OWNER_KIND"], 1),
                                                (RS["HIT_SHOT_KIND"], 1), (RS["HIT_SHOT_OWNER"], 4),
                                                (RS["HIT_ACTIVE"], 1), (RS["HIT_SEQ"], 2), (RS["HIT_MV"], 2),
                                                (RS["HIT_FLAGS"], 4), (RS["HIT_AFFINITY"], 1)]:
            self.assertLessEqual(offset + size, span, hex(offset))

    def test_hooks_are_distinct(self):
        self.assertEqual(len({offset for offset, _word in RS["ENTRY_WORDS"]}), 11)

    def test_shell_vtables_sorted_and_match_shell_specs(self):
        vts = RS["SHELL_VTABLES"]
        self.assertEqual(len(vts), 41)
        addrs = [vt for vt, _sid in vts]
        self.assertEqual(addrs, sorted(addrs))
        self.assertEqual(len(addrs), len(set(addrs)))
        specs = json.loads((ROOT / "data" / "shell_specs.json").read_text(encoding="utf-8"))["shells"]
        expected = sorted((int(s["vtable"], 16), int(s["id"])) for s in specs)
        self.assertEqual(vts, expected)


class BodyParts(unittest.TestCase):
    """94 形态部位名表: 生成物一致、无缺失/占位符、特殊形态已按 DTT/BDD 对齐。"""

    @classmethod
    def setUpClass(cls):
        cls.tsv = ROOT / "data" / "body_parts.tsv"
        lines = cls.tsv.read_text(encoding="utf-8").splitlines()
        cls.rows = [line.split("\t") for line in lines[1:] if line]
        cls.by_form: dict[str, list[list[str]]] = {}
        for row in cls.rows:
            cls.by_form.setdefault(row[1], []).append(row)

    def test_generated_rust_matches_tsv(self):
        result = subprocess.run(
            [sys.executable, "-B", str(ROOT / "scripts" / "dmgtext_body_parts.py"), "--check"],
            capture_output=True, text=True, encoding="utf-8",
        )
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_all_forms_contiguous_and_named(self):
        self.assertEqual(len(self.by_form), 94)
        text = self.tsv.read_text(encoding="utf-8")
        self.assertNotIn("NO DATA", text)
        self.assertNotIn("{{", text)
        for code, rows in self.by_form.items():
            with self.subTest(code=code):
                rows.sort(key=lambda row: int(row[2]))
                self.assertEqual([int(row[2]) for row in rows], list(range(len(rows))))
                for row in rows:
                    self.assertTrue(row[3].isascii() and row[3].strip(), row)
                    self.assertTrue(row[4].strip(), row)

    def test_special_form_alignment(self):
        # em065_00: Kiranico 漏掉默认 part 3, 后肢/尾巴必须落在原生 part 4/5(BDD 实际引用)。
        em065 = {int(row[2]): row for row in self.by_form["em065_00"]}
        self.assertEqual(sorted(em065), [0, 1, 2, 3, 4, 5])
        self.assertEqual(em065[3][3], "Extra Part 3")
        self.assertEqual(em065[4][4], "后肢")
        self.assertEqual(em065[5][4], "尾巴")
        # 复核 BDD/3D 骨架已修正的代表形态(原 Kiranico 错位/左右颠倒项):
        em008 = {int(row[2]): row for row in self.by_form["em008_00"]}
        self.assertEqual((em008[0][3], em008[1][3], em008[6][3]), ("Torso", "Wing (Left)", "Head"))
        em013 = {int(row[2]): row for row in self.by_form["em013_00"]}
        self.assertEqual((em013[2][3], em013[3][3], em013[6][3], em013[7][3]),
                         ("Hind Leg (Left)", "Hind Leg (Right)", "Tail", "Wings"))
        em032 = {int(row[2]): row for row in self.by_form["em032_00"]}
        self.assertEqual((em032[4][3], em032[5][3], em032[6][3], em032[7][3]),
                         ("Foreleg (Left)", "Hind Leg (Left)", "Foreleg (Right)", "Hind Leg (Right)"))
        em050 = {int(row[2]): row for row in self.by_form["em050_00"]}
        self.assertEqual((em050[3][3], em050[4][3], em050[5][3], em050[6][3]),
                         ("Wing (Right)", "Wing (Left)", "Legs (Right)", "Legs (Left)"))
        em071_05 = {int(row[2]): row for row in self.by_form["em071_05"]}
        self.assertEqual((em071_05[3][3], em071_05[7][3]), ("Wing Leg (Left)", "Wing Leg (Right)"))
        em077 = {int(row[2]): row for row in self.by_form["em077_00"]}
        self.assertEqual((em077[1][3], em077[2][3], em077[5][3], em077[6][3]),
                         ("Wing (Left)", "Wing (Right)", "Neck", "Head"))
        em081 = {int(row[2]): row for row in self.by_form["em081_00"]}
        self.assertEqual((em081[1][3], em081[2][3], em081[3][3]), ("Torso", "Wing (Left)", "Wing (Right)"))
        em082 = {int(row[2]): row for row in self.by_form["em082_00"]}
        self.assertEqual((em082[1][3], em082[2][3]), ("Foreleg (Right)", "Foreleg (Left)"))
        em087 = {int(row[2]): row for row in self.by_form["em087_00"]}
        self.assertEqual(len(em087), 16)
        self.assertEqual((em087[2][3], em087[7][3], em087[8][3], em087[15][3]),
                         ("Chest Cocoon", "Leg Joints", "Cocoon (Right)", "Throne"))
        # em088_00: 按 BDD 修正头/背/爪/左右腿, 第 16 槽覆盖特殊拖拽物碰撞体。
        em088 = {int(row[2]): row for row in self.by_form["em088_00"]}
        self.assertEqual(len(em088), 16)
        self.assertEqual((em088[0][3], em088[2][3], em088[3][3], em088[4][3], em088[5][3]),
                         ("Head", "Back", "Claws", "Legs (Right)", "Legs (Left)"))
        self.assertEqual(em088[15][3], "Carried Object")
        self.assertEqual(em088[15][4], "拖拽物")

    def test_left_right_matches_extracted_bdd_and_rmodel_skeleton(self):
        """有解包资产时, 用 rBodyData + rModel 3D 绑骨坐标复核全部 94 形态的左右侧(+X=左, -X=右)。"""
        em_root = GAME_ROOT / "resources" / "assets" / "enemy"
        bdd_dir = em_root / "body_data"
        if not bdd_dir.is_dir():
            self.skipTest(f"缺 {bdd_dir}, 跳过 3D 骨架复核")

        def bone_positions(code: str) -> dict[int, tuple[float, float, float]]:
            species = code.split("_")[0]
            mod_path = em_root / species / code / "mod" / f"{code}.rModel"
            if not mod_path.is_file():
                mod_path = em_root / species / f"{species}_00" / "mod" / f"{species}_00.rModel"
            if not mod_path.is_file():
                return {}
            m = mod_path.read_bytes()
            nbones = struct.unpack_from("<H", m, 6)[0]
            bone_off = struct.unpack_from("<I", m, 0x24)[0]
            lmat_off = bone_off + nbones * 24
            bmap_off = lmat_off + nbones * 128
            parents = [m[bone_off + i * 24 + 1] for i in range(nbones)]
            lmats = [struct.unpack_from("<16f", m, lmat_off + i * 64) for i in range(nbones)]
            world: list[list[float] | None] = [None] * nbones

            def get_world(i: int) -> list[float]:
                if world[i] is not None:
                    return world[i]  # type: ignore[return-value]
                p = parents[i]
                if p == 255 or p >= nbones or p == i:
                    world[i] = list(lmats[i])
                else:
                    a, b = lmats[i], get_world(p)
                    world[i] = [sum(a[r * 4 + k] * b[k * 4 + c] for k in range(4))
                                for r in range(4) for c in range(4)]
                return world[i]  # type: ignore[return-value]

            for i in range(nbones):
                get_world(i)
            bmap = m[bmap_off:bmap_off + 256]
            return {jid: (world[bmap[jid]][12], world[bmap[jid]][13], world[bmap[jid]][14])  # type: ignore[index]
                    for jid in range(256) if bmap[jid] < nbones}

        for code, rows in sorted(self.by_form.items()):
            bdd_path = bdd_dir / f"{code}_bodydata.rBodyData"
            if not bdd_path.is_file():
                continue
            pos = bone_positions(code)
            b = bdd_path.read_bytes()
            cnt = struct.unpack_from("<I", b, 8)[0]
            pts_by_part: dict[int, list[tuple[float, float, float]]] = {}
            for i in range(cnt):
                j0, j1, _shape, _hz, part, _flags = struct.unpack_from("<6H", b, 16 + i * 44)
                _rad, x0, y0, z0 = struct.unpack_from("<4f", b, 16 + i * 44 + 16)
                pts = pts_by_part.setdefault(part, [])
                if j0 in pos:
                    p = pos[j0]
                    pts.append((x0, y0, z0) if p == (0.0, 0.0, 0.0) and (x0, y0, z0) != (0.0, 0.0, 0.0) else p)
                if j1 != 0xFFFF and j1 in pos:
                    pts.append(pos[j1])
            for row in rows:
                part, en = int(row[2]), row[3]
                pts = pts_by_part.get(part)
                if not pts:
                    continue
                xs = [p[0] for p in pts]
                ax = sum(xs) / len(xs)
                sym = "SYM" if (min(xs) < -15 and max(xs) > 15) else ("L" if ax > 15 else ("R" if ax < -15 else "MID"))
                if "(Left)" in en or "Left " in en or "(Back Left)" in en:
                    self.assertEqual(sym, "L", f"{code} p{part} {en!r} ax={ax:+.1f}")
                if "(Right)" in en or "Right " in en or "(Back Right)" in en:
                    self.assertEqual(sym, "R", f"{code} p{part} {en!r} ax={ax:+.1f}")


# ---------------------------------------------------------------- memory.bin


def u32(image: bytes, offset: int) -> int:
    return struct.unpack_from("<I", image, offset)[0]


def bl_callers(image: bytes, end: int, targets) -> dict[int, list[int]]:
    """`[0, end)` 里所有 `bl`(含条件执行, 不含 `blx imm`)中目标在 `targets` 里的调用点。"""
    out: dict[int, list[int]] = {target: [] for target in targets}
    words = struct.unpack_from(f"<{end // 4}I", image, 0)
    for index, word in enumerate(words):
        if word & 0x0F00_0000 == 0x0B00_0000 and word >> 28 != 0xF:
            imm = word & 0xFF_FFFF
            if imm & 0x80_0000:
                imm -= 1 << 24
            target = index * 4 + 8 + imm * 4
            if target in out:
                out[target].append(index * 4)
    return out


def got_slot(image: bytes, at: int) -> int | None:
    """`at` 处是 `ldr rT, [pc, rM]` 时, 往前找给 rM 装字面量的 `ldr rM, [pc, #imm]`, 返回取到的 GOT 槽。

    rT 和 rM 可以不同(例如 `ldr sl, [pc, r0]`): 字面量装在下标寄存器 rM 里。
    """
    word = u32(image, at)
    if word & 0x0FFF_0FF0 != 0x079F_0000:
        return None
    register = word & 0xF
    for back in range(1, 12):
        load = at - 4 * back
        literal_ldr = u32(image, load)
        if literal_ldr & 0x0F7F_0000 == 0x051F_0000 and (literal_ldr >> 12) & 0xF == register:
            imm = literal_ldr & 0xFFF
            literal = load + 8 + (imm if literal_ldr & 0x0080_0000 else -imm)
            return (at + 8 + u32(image, literal)) & 0xFFFF_FFFF
    return None


def dynamic_tags(image: bytes) -> dict[int, int]:
    mod0 = u32(image, 4)
    if image[mod0:mod0 + 4] != b"MOD0":
        raise AssertionError("memory.bin 开头没有 MOD0")
    at = mod0 + struct.unpack_from("<i", image, mod0 + 4)[0]
    tags: dict[int, int] = {}
    while True:
        tag, value = struct.unpack_from("<iI", image, at)
        at += 8
        if tag == 0:
            return tags
        tags.setdefault(tag, value)


def relocations(image: bytes, tags: dict[int, int]) -> list[tuple[int, int, int]]:
    """`(槽, 类型, 符号下标)`, 来自 DT_REL 与 DT_JMPREL。"""
    out = []
    for base_tag, size_tag in ((DT_REL, DT_RELSZ), (DT_JMPREL, DT_PLTRELSZ)):
        base = tags.get(base_tag)
        if base is None:
            continue
        for at in range(base, base + tags.get(size_tag, 0), 8):
            slot, info = struct.unpack_from("<II", image, at)
            out.append((slot, info & 0xFF, info >> 8))
    return out


def symbol_name(image: bytes, tags: dict[int, int], index: int) -> str:
    start = tags[DT_STRTAB] + u32(image, tags[DT_SYMTAB] + 16 * index)
    return image[start:image.index(b"\0", start)].decode("ascii")


# 证据指令: (main 偏移, 指令字, 反汇编, 说明)。docs/EVIDENCE.md 逐条引用。
EVIDENCE = [
    (0x16C938, 0xEB00100A, "bl #0x170968", "命中分发的唯一调用者"),
    (0x170988, 0xE59D1030, "ldr r1, [sp, #0x30]", "命中分发读第 3 个栈参数(帧 0x28)"),
    (0x170AB4, 0xE59D0034, "ldr r0, [sp, #0x34]", "命中分发读第 4 个栈参数"),
    (0x169554, 0xE5D40010, "ldrb r0, [r4, #0x10]", "攻击者类别 hit+0x10"),
    (0x169558, 0xE3500003, "cmp r0, #3", "类别 0..3 四路分支"),
    (0x173F04, 0xEB001254, "bl #0x17885c", "猎猫路径调用 AFFINITY"),
    (0x175088, 0xEB000DF3, "bl #0x17885c", "随从路径调用 AFFINITY"),
    (0x1770B4, 0xEB0005E8, "bl #0x17885c", "猎人路径调用 AFFINITY"),
    (0x178860, 0xED2D8B02, "vpush {d8}", "AFFINITY 帧 = 6 个寄存器 + d8 = 0x20"),
    (0x178874, 0xE5D31006, "ldrb r1, [r3, #6]", "zone_info+0x06 命中部位号"),
    (0x178878, 0xE59D8020, "ldr r8, [sp, #0x20]", "AFFINITY 第 5 个参数 = attacker"),
    (0x178884, 0xEBFD08B5, "bl #0xbab60", "查怪物部位肉质表项"),
    (0x178894, 0xE5C40054, "strb r0, [r4, #0x54]", "写会心结果 hit+0x54"),
    (0x1788D0, 0xE5940030, "ldr r0, [r4, #0x30]", "读 hit+0x30 伤害标志"),
    (0x1788D4, 0xE3100001, "tst r0, #1", "hit+0x30 bit0 = 弹/远程"),
    (0x1788DC, 0xE3100020, "tst r0, #0x20", "hit+0x30 bit5 = 近战"),
    (0x1788E4, 0xE3021B70, "movw r1, #0x2b70", "attacker+0x2B70 斩/打权重偏移"),
    (0x1788E8, 0xE7981001, "ldr r1, [r8, r1]", "读 attacker+0x2B70"),
    (0x1788F0, 0xE5D67001, "ldrb r7, [r6, #1]", "表项 +1 = 打击肉质"),
    (0x1788F4, 0xE5D63000, "ldrb r3, [r6]", "表项 +0 = 斩击肉质"),
    (0x17890C, 0xE357002D, "cmp r7, #45", "近战弱点门槛 肉质 >= 45"),
    (0x178924, 0xE5D61002, "ldrb r1, [r6, #2]", "表项 +2 = 弹肉质"),
    (0x178928, 0xE351002D, "cmp r1, #45", "远程弱点门槛 肉质 >= 45"),
    (0x178AF0, 0xE5C40054, "strb r0, [r4, #0x54]", "写会心结果 hit+0x54(另一条路径)"),
    (0x176DE4, 0xE3100801, "tst r0, #0x10000", "hit+0x30 bit16 = 猎虫"),
    (0x176DEC, 0xE3100902, "tst r0, #0x8000", "hit+0x30 bit15 = 特殊近战"),
    (0x178528, 0xE2140002, "ands r0, r4, #2", "猎虫 hit+0x40 bit1 区分斩/打"),
    (0x0BAB60, 0xE3510008, "cmp r1, #8", "常规部位肉质快路径上限 8"),
    (0x0BAB74, 0xE3012428, "movw r2, #0x1428", "target+0x1428 肉质管理表"),
    (0x0BAB80, 0xE5900418, "ldr r0, [r0, #0x418]", "肉质表 +0x418 部位指针数组"),
    # uEnemy 初始化函数: actor+0xB5F0 存打包怪物 ID(低 16 位=(variant<<8)|species)
    (0x6FB24, 0xE30B05F0, "movw r0, #0xb5f0", "uEnemy 初始化写入 actor+0xB5F0 形态字段"),
    (0x6FB34, 0xE7857000, "str r7, [r5, r0]", "actor+0xB5F0 = u32 打包怪物 ID"),
    (0x6FB3C, 0xE7C57000, "strb r7, [r5, r0]", "actor+0xB5F4 = species"),
    (0x6FB40, 0xE7E30457, "ubfx r0, r7, #8, #4", "抽出 variant"),
    (0x6FB48, 0xE7E00657, "ubfx r0, r7, #0xc, #1", "抽出 class 分类位"),
    (0x276748, 0xE0800101, "add r0, r0, r1, lsl #2", "玩家槽: 管理器 + 序号*4"),
    (0x27674C, 0xE590001C, "ldr r0, [r0, #0x1c]", "玩家槽从 +0x1C 开始"),
    (0x885864, 0xEEB08A40, "vmov.f32 s16, s0", "相机提交的第 5 个参数在 s0"),
    (0xB895B0, 0xE5950024, "ldr r0, [r5, #0x24]", "视口渲染读 viewport+0x24 相机对象"),
    (0xB895B4, 0xE3500000, "cmp r0, #0", "相机对象可以为 0"),
    (0xB8960C, 0xE28D10D0, "add r1, sp, #0xd0", "&view 是栈上局部变量"),
    (0xB89610, 0xE28D2090, "add r2, sp, #0x90", "&proj 是栈上局部变量"),
    (0xB89614, 0xE28D3E11, "add r3, sp, #0x110", "&rect 是栈上局部变量"),
    (0x01FA1C, 0xE2800008, "add r0, r0, #8", "相机构造函数: 虚表 + 8(address point)"),
    (0x01FA20, 0xE5840000, "str r0, [r4]", "相机构造函数: 写对象首字"),
    # 底层 cAttackHit::setup (main+0x168960): 被 PLAYER_HIT_APPLY / PROWLER_HIT_APPLY 调用写入基础字段
    (0x168974, 0xE5C41010, "strb r1, [r4, #0x10]", "cAttackHit::setup 写 hit+0x10 owner_kind"),
    (0x168978, 0xE584200C, "str r2, [r4, #0xc]", "cAttackHit::setup 写 hit+0x0C owner"),
    (0x168984, 0xE5C46005, "strb r6, [r4, #5]", "cAttackHit::setup 置位 hit+0x05 激活标志"),
    (0x168994, 0xE1C403B4, "strh r0, [r4, #0x34]", "cAttackHit::setup 写 hit+0x34 攻击序号"),
    (0x1689BC, 0xE1C403B8, "strh r0, [r4, #0x38]", "cAttackHit::setup 写 hit+0x38 动作值"),
    (0x168A20, 0xE5842094, "str r2, [r4, #0x94]", "cAttackHit::setup 写 KEY_FIELDS hit+0x94"),
    (0x168A28, 0xE5842098, "str r2, [r4, #0x98]", "cAttackHit::setup 写 KEY_FIELDS hit+0x98"),
    (0x168A2C, 0xE1D523B0, "ldrh r2, [r5, #0x30]", "cAttackHit::setup 从 rec+0x30(HunterArtGen) 读 hit+0x9C, 非 rec+0x04"),
    (0x168A30, 0xE1C429BC, "strh r2, [r4, #0x9c]", "cAttackHit::setup 写 KEY_FIELDS hit+0x9C"),
    (0x168A58, 0xE1C43AB6, "strh r3, [r4, #0xa6]", "cAttackHit::setup 写 KEY_FIELDS hit+0xA6"),
    (0x168A60, 0xE1C43AB8, "strh r3, [r4, #0xa8]", "cAttackHit::setup 写 KEY_FIELDS hit+0xA8"),
    (0x168A78, 0xE5C43057, "strb r3, [r4, #0x57]", "cAttackHit::setup 写 KEY_FIELDS hit+0x57"),
    (0x168A8C, 0xE5C4206C, "strb r2, [r4, #0x6c]", "cAttackHit::setup 写 KEY_FIELDS hit+0x6C"),
    (0x168A90, 0xE5D53025, "ldrb r3, [r5, #0x25]", "cAttackHit::setup 复查 rec+0x25"),
    (0x168A94, 0xE3530001, "cmp r3, #1", "cAttackHit::setup 检查 rec+0x25 == 1"),
    (0x168A98, 0x03002000, "movweq r2, #0", "cAttackHit::setup rec+0x25 == 1 时清零 r2"),
    (0x168A9C, 0xE5C4206C, "strb r2, [r4, #0x6c]", "cAttackHit::setup rec+0x25 == 1 时强制 hit+0x6C = 0"),
    # 底层 cAttackHit::setupShell (main+0x168E98): 被 SHELL_HIT_SETUP 唯一调用, 写 HDS 9 字段
    (0x168F08, 0xE3A005FE, "mov r0, #0x3f800000", "cAttackHit::setupShell hit+0x94 固定 1.0f"),
    (0x168F24, 0xE595100C, "ldr r1, [r5, #0xc]", "cAttackHit::setupShell rec+0x0C -> hit+0x40"),
    (0x168F28, 0xE5841040, "str r1, [r4, #0x40]", "cAttackHit::setupShell 写 KEY_FIELDS hit+0x40"),
    (0x168F44, 0xE1D511BA, "ldrh r1, [r5, #0x1a]", "cAttackHit::setupShell rec+0x1A -> hit+0x52"),
    (0x168F48, 0xE1C415B2, "strh r1, [r4, #0x52]", "cAttackHit::setupShell 写 KEY_FIELDS hit+0x52"),
    (0x168F5C, 0xE5840094, "str r0, [r4, #0x94]", "cAttackHit::setupShell 写 KEY_FIELDS hit+0x94 = 1.0f"),
    (0x168FAC, 0xE5950028, "ldr r0, [r5, #0x28]", "cAttackHit::setupShell rec+0x28 -> hit+0x98"),
    (0x168FB0, 0xE5840098, "str r0, [r4, #0x98]", "cAttackHit::setupShell 写 KEY_FIELDS hit+0x98"),
    (0x168FB4, 0xE1D502B6, "ldrh r0, [r5, #0x26]", "cAttackHit::setupShell rec+0x26 -> hit+0x9C"),
    (0x168FB8, 0xE1C409BC, "strh r0, [r4, #0x9c]", "cAttackHit::setupShell 写 KEY_FIELDS hit+0x9C"),
    (0x168FBC, 0xE1D502BE, "ldrh r0, [r5, #0x2e]", "cAttackHit::setupShell rec+0x2E -> hit+0xA6"),
    (0x168FC0, 0xE1C40AB6, "strh r0, [r4, #0xa6]", "cAttackHit::setupShell 写 KEY_FIELDS hit+0xA6"),
    (0x168FC4, 0xE1D503B0, "ldrh r0, [r5, #0x30]", "cAttackHit::setupShell rec+0x30 -> hit+0xA8"),
    (0x168FC8, 0xE1C40AB8, "strh r0, [r4, #0xa8]", "cAttackHit::setupShell 写 KEY_FIELDS hit+0xA8"),
    (0x168FE4, 0xE5D52021, "ldrb r2, [r5, #0x21]", "cAttackHit::setupShell rec+0x21 -> hit+0x57"),
    (0x168FE8, 0xE5C42057, "strb r2, [r4, #0x57]", "cAttackHit::setupShell 写 KEY_FIELDS hit+0x57"),
    (0x169004, 0xE5D53020, "ldrb r3, [r5, #0x20]", "cAttackHit::setupShell 复查 rec+0x20"),
    (0x169008, 0xE3530001, "cmp r3, #1", "cAttackHit::setupShell 检查 rec+0x20 == 1"),
    (0x16900C, 0x03002000, "movweq r2, #0", "cAttackHit::setupShell rec+0x20 == 1 时清零 r2"),
    (0x169010, 0xE5C4206C, "strb r2, [r4, #0x6c]", "cAttackHit::setupShell rec+0x20 == 1 时强制 hit+0x6C = 0"),
    # PLAYER_HIT_APPLY (main+0x2B72D4): 猎人近战、近战狩技及 17 处 0x2B7520 狩技壳统一入口
    (0x2B72D8, 0xE24DD014, "sub sp, sp, #0x14", "PLAYER_HIT_APPLY 帧 = 9 寄存器 + 0x14 = 0x38"),
    (0x2B72E0, 0xE59D003C, "ldr r0, [sp, #0x3c]", "PLAYER_HIT_APPLY 读第 2 个栈参数 table_kind"),
    (0x2B72E8, 0xE59D1040, "ldr r1, [sp, #0x40]", "PLAYER_HIT_APPLY 读第 3 个栈参数 hit_idx"),
    (0x2B7348, 0xE59D9038, "ldr sb, [sp, #0x38]", "PLAYER_HIT_APPLY 读第 1 个栈参数 hit"),
    (0x2B7350, 0xE59D8044, "ldr r8, [sp, #0x44]", "PLAYER_HIT_APPLY 读第 4 个栈参数 flags"),
    (0x2B737C, 0xEBFAC577, "bl #0x168960", "PLAYER_HIT_APPLY 调用 cAttackHit::setup"),
    (0x2B7388, 0xE5C9006E, "strb r0, [sb, #0x6e]", "PLAYER_HIT_APPLY 补写 hit+0x6E shot_kind=0"),
    (0x2B738C, 0xE589A070, "str sl, [sb, #0x70]", "PLAYER_HIT_APPLY 补写 hit+0x70 shot_owner=player"),
    (0x2B74F8, 0xEB000073, "bl #0x2b76cc", "PLAYER_HIT_APPLY 调用武器修正(MV / 片手 hit+0x98)"),
    (0x2B7510, 0xE5C90005, "strb r0, [sb, #5]", "PLAYER_HIT_APPLY 过期帧清零 hit+0x05(大锤 0x11726A4 后重开)"),
    (0x2B7558, 0xE3A03002, "mov r3, #2", "0x2B7520 狩技壳封装设置 owner_kind=2"),
    (0x2B7588, 0xEBFFFF51, "bl #0x2b72d4", "0x2B7520 狩技壳封装调用 PLAYER_HIT_APPLY"),
    (0x2B72A4, 0xEB00000A, "bl #0x2b72d4", "0x2B7240 武器招式封装调用 PLAYER_HIT_APPLY"),
    (0x2B7FAC, 0xEBFFFCC8, "bl #0x2b72d4", "0x2B7ED8 动作帧事件调用 PLAYER_HIT_APPLY"),
    (0x2B7CB4, 0xE59057C4, "ldr r5, [r0, #0x7c4]", "0x2B76CC 调用武器虚表 +0x7C4"),
    (0x116E328, 0xED840A26, "vstr s0, [r4, #0x98]", "片手虚表 +0x7C4 在 0x168960 后改写 KEY_FIELDS hit+0x98"),
    # PROWLER_HIT_APPLY (main+0x113729C): 猎猫(we15)/随从近战与狩技判定构建
    (0x11372A0, 0xE24DD020, "sub sp, sp, #0x20", "PROWLER_HIT_APPLY 帧 = 8 寄存器 + 0x20 = 0x40"),
    (0x11372D8, 0xE59D1040, "ldr r1, [sp, #0x40]", "PROWLER_HIT_APPLY 读第 1 个栈参数(帧 0x40)"),
    (0x11372F4, 0xE3A01003, "mov r1, #3", "PROWLER_HIT_APPLY owner_kind = 3 (猎猫/随从)"),
    (0x1137300, 0xEBC0C596, "bl #0x168960", "PROWLER_HIT_APPLY 调用 cAttackHit::setup"),
    (0x1137310, 0xE5C4506E, "strb r5, [r4, #0x6e]", "PROWLER_HIT_APPLY 写 hit+0x6E shot_kind=3"),
    (0x1137314, 0xE5846070, "str r6, [r4, #0x70]", "PROWLER_HIT_APPLY 写 hit+0x70 shot_owner=owner"),
    # SHELL_HIT_SETUP (main+0x4A2790): 弹道/炮击/弓箭/瓶爆/狩技壳判定构建(空射亦调用)
    (0x4A2794, 0xE24DD014, "sub sp, sp, #0x14", "SHELL_HIT_SETUP 帧 = 9 寄存器 + 0x14 = 0x38"),
    (0x4A2840, 0xE3A010B8, "mov r1, #0xb8", "SHELL_HIT_SETUP 判定槽步长 0xB8"),
    (0x4A2844, 0xE30123A8, "movw r2, #0x13a8", "SHELL_HIT_SETUP 判定槽起点 shell+0x13A8"),
    (0x4A284C, 0xE59D9040, "ldr sb, [sp, #0x40]", "SHELL_HIT_SETUP 读第 3 个栈参数(帧 0x38)"),
    (0x4A286C, 0xE3A01002, "mov r1, #2", "SHELL_HIT_SETUP owner_kind = 2 (发射物)"),
    (0x4A2880, 0xEBF31984, "bl #0x168e98", "SHELL_HIT_SETUP 调用 cAttackParam::setupShell"),
    (0x4A2914, 0xE3011416, "movw r1, #0x1416", "SHELL_HIT_SETUP 写 shot_kind (0x13A8 + 0x6E)"),
    (0x4A2934, 0xE3011418, "movw r1, #0x1418", "SHELL_HIT_SETUP 写 shot_owner (0x13A8 + 0x70)"),
    (0x43B550, 0xEB019C8E, "bl #0x4a2790", "SHELL_HIT_SETUP 调用者 1"),
    (0x44C298, 0xEB01593C, "bl #0x4a2790", "SHELL_HIT_SETUP 调用者 2"),
    (0x4A1B50, 0xE301136C, "movw r1, #0x136c", "uShell+0x136C cSetupParam* 偏移"),
    (0x4A3098, 0xE5D11008, "ldrb r1, [r1, #8]", "cSetupParam+0x08 发射物变体编号 sh_idx"),
    # 玩家动作大类/编号偏移(供调试面板读取)
    (0x2830E4, 0xE3020506, "movw r0, #0x2506", "uPlayer+0x2506 当前动作大类 act_st"),
    (0x2830F0, 0xE302050A, "movw r0, #0x250a", "uPlayer+0x250A 当前动作编号 act_no"),
    # TYPE_DAMAGE (main+0x9D8B4): 物理/属性伤害分量统计, 唯一覆写 0x106FE08 入口亦无条件 bl 0x9D8B4
    (0x09D8CC, 0xE3540007, "cmp r4, #7", "TYPE_DAMAGE 部位号 <= 7 检查"),
    (0x09D8D8, 0xE3010428, "movw r0, #0x1428", "TYPE_DAMAGE 读 target+0x1428 怪物参数表"),
    (0x106FE30, 0xEBC0B69F, "bl #0x9d8b4", "TYPE_DAMAGE 唯一虚表覆写 0x106FE08 无条件转调 0x9D8B4"),
    # POISON_UPDATE (main+0xA2664): 怪物中毒计时与单跳毒伤写入 param+0x5D66
    (0x0C922C, 0xEBFF650C, "bl #0xa2664", "POISON_UPDATE 唯一调用者"),
    (0x0A2674, 0xE3011428, "movw r1, #0x1428", "POISON_UPDATE 读 actor+0x1428 参数表"),
    (0x0A2680, 0xE3050D66, "movw r0, #0x5d66", "POISON_UPDATE 入口清零 param+0x5D66"),
    (0x0A26F8, 0xE3052D66, "movw r2, #0x5d66", "POISON_UPDATE 写入单跳毒伤到 param+0x5D66"),
    (0x0A26FC, 0xE18010B2, "strh r1, [r0, r2]", "POISON_UPDATE strh u16 单跳毒伤"),
    (0x098AE4, 0xE3050D66, "movw r0, #0x5d66", "怪物扣血路径读 param+0x5D66 中毒伤害"),
    # BLAST_PROC (main+0xAAC54): 怪物爆破积蓄满触发, 伤害累加进 param+0x488 + part*2
    (0x097F8C, 0xEB004B30, "bl #0xaac54", "BLAST_PROC 唯一调用者"),
    (0x0AAC78, 0xE3011428, "movw r1, #0x1428", "BLAST_PROC 读 actor+0x1428 参数表"),
    (0x0AAC88, 0xE3058DB0, "movw r8, #0x5db0", "BLAST_PROC 读 param+0x5DB0 爆破部位号"),
    (0x0AACA4, 0xE3002488, "movw r2, #0x488", "BLAST_PROC 部位待结算伤害数组 param+0x488"),
    (0x0AACB4, 0xE0851081, "add r1, r5, r1, lsl #1", "BLAST_PROC 按 u16(part*2) 索引 param+0x488"),
    (0x0AACC0, 0xE1C100B0, "strh r0, [r1]", "BLAST_PROC 回写累加后的部位伤害"),
    # 任务出发/会话对象 DEPART (main+0x188AD90) 与主循环 SMAIN (main+0x2126764): 阶段/状态/任务计时器/FPS
    (0x3A5324, 0xE590001C, "ldr r0, [r0, #0x1c]", "DEPART+0x1C 任务剩余 tick 数"),
    (0x3ABCB8, 0xE58410CC, "str r1, [r4, #0xcc]", "DEPART+0xCC 任务时限(分钟)"),
    (0x3A5368, 0xE3010777, "movw r0, #0x1777", "DEPART+0x1777 无时限任务标记"),
    (0x3A533C, 0xED910A0E, "vldr s0, [r1, #0x38]", "sMain+0x38 目标帧率 (f32)"),
    (0x551E50, 0xED9E0A0E, "vldr s0, [lr, #0x38]", "任务结算时间格式化器读取 sMain+0x38"),
    (0x39F8C4, 0xE594004C, "ldr r0, [r4, #0x4c]", "DEPART+0x4C 任务阶段 phase"),
    (0x3AE21C, 0xE5D00050, "ldrb r0, [r0, #0x50]", "DEPART+0x50 任务状态 status"),
    (0x39E188, 0xE58400A4, "str r0, [r4, #0xa4]", "DEPART+0xA4 任务数据指针 quest_data"),
    (0x3A02C0, 0xE59400E0, "ldr r0, [r4, #0xe0]", "DEPART+0xE0 当前任务 ID"),
    # 怪物 HP / MaxHP / 阶段锁血比例(+0x380) 与怒态(挑战者判定): param+0x370 / +0x374 / +0x380 / +0x518
    (0x098BB0, 0xE5910370, "ldr r0, [r1, #0x370]", "uEnemy::update 读 param+0x370 当前 HP"),
    (0x098BB4, 0xE5912374, "ldr r2, [r1, #0x374]", "uEnemy::update 读 param+0x374 最大 HP"),
    (0x098B3C, 0xED911AE0, "vldr s2, [r1, #0x380]", "uEnemy::update 毒伤路径读 param+0x380 阶段锁血比例"),
    (0x098C0C, 0xED901AE0, "vldr s2, [r0, #0x380]", "uEnemy::update 常规扣血读 param+0x380 阶段锁血比例"),
    (0x09A794, 0xED900AE0, "vldr s0, [r0, #0x380]", "uEnemy::setHp 读 param+0x380 阶段锁血比例"),
    (0x0D787FC, 0xED800AE0, "vstr s0, [r0, #0x380]", "老山龙 1 区写入 50% 锁血比例到 param+0x380"),
    (0x0D78844, 0xE5801380, "str r1, [r0, #0x380]", "老山龙 2 区写入 -1.0f 解锁 param+0x380"),
    (0x10A129C, 0xED800AE0, "vstr s0, [r0, #0x380]", "老山龙击退任务写入 25% 锁血比例到 param+0x380"),
    (0x08172C, 0xE3011428, "movw r1, #0x1428", "uEnemy::isEnraged 读 actor+0x1428 参数表"),
    (0x081730, 0xE7900001, "ldr r0, [r0, r1]", "uEnemy::isEnraged 解引用 enemy_param"),
    (0x081734, 0xE5D00518, "ldrb r0, [r0, #0x518]", "uEnemy::isEnraged 读 param+0x518 怒态字节"),
    (0x081738, 0xE3500001, "cmp r0, #1", "uEnemy::isEnraged 仅 == 1 为怒态(2 为疲劳)"),
    (0x069518, 0xEB001CC1, "bl #0x70824", "挑战者怒态检查先筛选大型怪"),
    (0x069538, 0xEB00607B, "bl #0x8172c", "挑战者怒态检查调用 uEnemy::isEnraged"),
    # 五属性 TYPE_DAMAGE 编号(5 火 / 6 水 / 7 雷 / 8 龙 / 9 冰)及龙气活性/肉质/武器属性映射交叉证据
    (0x176C60, 0xE2930080, "adds r0, r3, #0x80", "龙气活性保留唯一属性位 0x80 = 龙"),
    (0x176FD4, 0xE5D02005, "ldrb r2, [r0, #5]", "属性位 0x200 查肉质表 +5 = 冰"),
    (0x17701C, 0xE5D02006, "ldrb r2, [r0, #6]", "属性位 0x40 查肉质表 +6 = 雷"),
    (0x177060, 0xE5D02007, "ldrb r2, [r0, #7]", "属性位 0x80 查肉质表 +7 = 龙"),
    (0x1778DC, 0xE3300010, "teq r0, #0x10", "TYPE_DAMAGE 火属性位 0x10"),
    (0x177914, 0xE3A02005, "mov r2, #5", "TYPE_DAMAGE dmg_type = 5 (火)"),
    (0x17794C, 0xE2222020, "eor r2, r2, #0x20", "TYPE_DAMAGE 水属性位 0x20"),
    (0x177988, 0xE3A02006, "mov r2, #6", "TYPE_DAMAGE dmg_type = 6 (水)"),
    (0x1779BC, 0xE2222040, "eor r2, r2, #0x40", "TYPE_DAMAGE 雷属性位 0x40"),
    (0x1779F8, 0xE3A02007, "mov r2, #7", "TYPE_DAMAGE dmg_type = 7 (雷)"),
    (0x177A2C, 0xE2222080, "eor r2, r2, #0x80", "TYPE_DAMAGE 龙属性位 0x80"),
    (0x177A68, 0xE3A02008, "mov r2, #8", "TYPE_DAMAGE dmg_type = 8 (龙)"),
    (0x177AA0, 0xE2222C02, "eor r2, r2, #0x200", "TYPE_DAMAGE 冰属性位 0x200"),
    (0x177AD0, 0xE3A02009, "mov r2, #9", "TYPE_DAMAGE dmg_type = 9 (冰)"),
    (0x2AD0D8, 0xE3A00010, "mov r0, #0x10", "武器属性 ID 1 (火) -> 0x10"),
    (0x2AD0E4, 0xE3A00020, "mov r0, #0x20", "武器属性 ID 2 (水) -> 0x20"),
    (0x2AD0F0, 0xE3A00040, "mov r0, #0x40", "武器属性 ID 3 (雷) -> 0x40"),
    (0x2AD0FC, 0xE3A00080, "mov r0, #0x80", "武器属性 ID 4 (龙) -> 0x80"),
    (0x2AD108, 0xE3A00C02, "mov r0, #0x200", "武器属性 ID 5 (冰) -> 0x200"),
]


@unittest.skipUnless(IMAGE.is_file() and METADATA.is_file(),
                     "缺 extracted/mhgu_1.4.0/nso/main/memory.bin, 设置 MHGU_EXTRACTED")
class MainImage(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.image = IMAGE.read_bytes()
        cls.meta = json.loads(METADATA.read_text(encoding="utf-8"))
        text = next(segment for segment in cls.meta["segments"] if segment["name"] == "text")
        cls.text_end = text["memory_end"]
        hooked = [offset for offset, _word in RS["ENTRY_WORDS"]]
        cls.callers = bl_callers(cls.image, cls.text_end, hooked + [GET_PLAYER])
        cls.tags = dynamic_tags(cls.image)
        cls.relocs = relocations(cls.image, cls.tags)
        cls.relative: dict[int, list[int]] = {}
        for slot, kind, _sym in cls.relocs:
            if kind == R_ARM_RELATIVE:
                cls.relative.setdefault(u32(cls.image, slot), []).append(slot)

    def word(self, offset: int) -> int:
        return u32(self.image, offset)

    def test_this_is_1_4_0(self):
        self.assertEqual(self.meta["cheat_build_id"], "FB08F1D20FD1204F")
        self.assertEqual(self.meta["architecture"], "AArch32")

    def test_main_span_is_bss_end(self):
        self.assertEqual(RS["MAIN_SPAN"], self.meta["bss_end"])

    def test_entry_words(self):
        for offset, (w0, w1) in RS["ENTRY_WORDS"]:
            with self.subTest(offset=hex(offset)):
                self.assertEqual(self.word(offset), w0)
                self.assertEqual(self.word(offset + 4), w1)

    def test_callers(self):
        counts = {
            "HIT_DISPATCH": 1, "AFFINITY": 3, "PART_DAMAGE": 5,
            "VIEW_RENDER": 3, "CAMERA_SUBMIT": 29,
            "PLAYER_HIT_APPLY": 10, "SHELL_HIT_SETUP": 2, "PROWLER_HIT_APPLY": 24,
            "TYPE_DAMAGE": 1, "POISON_UPDATE": 1, "BLAST_PROC": 1,
        }
        for name, count in counts.items():
            with self.subTest(name=name):
                self.assertEqual(len(self.callers[RS[name]]), count)
        self.assertEqual(self.callers[RS["HIT_DISPATCH"]], [0x16C938])
        self.assertEqual(self.callers[RS["AFFINITY"]], [0x173F04, 0x175088, 0x1770B4])
        self.assertEqual(
            self.callers[RS["PLAYER_HIT_APPLY"]],
            [0x2B7210, 0x2B72A4, 0x2B7588, 0x2B7FAC, 0x2B82D0, 0x2B844C, 0x2B8544, 0x2B85C0, 0x2B886C, 0x2B8A58],
        )
        self.assertEqual(self.callers[RS["SHELL_HIT_SETUP"]], [0x43B550, 0x44C298])
        self.assertEqual(self.callers[RS["TYPE_DAMAGE"]], [0x106FE30])
        self.assertEqual(self.callers[RS["POISON_UPDATE"]], [0xC922C])
        self.assertEqual(self.callers[RS["BLAST_PROC"]], [0x97F8C])

    def test_evidence_words(self):
        for offset, word, asm, what in EVIDENCE:
            with self.subTest(at=f"main+{offset:#x}", asm=asm, what=what):
                self.assertEqual(self.word(offset), word)

    def test_constants_match_instruction_immediates(self):
        imm12 = lambda offset: self.word(offset) & 0xFFF  # noqa: E731
        movw16 = lambda offset: ((self.word(offset) >> 4) & 0xF000) | (self.word(offset) & 0xFFF)  # noqa: E731
        self.assertEqual(imm12(0x178894), RS["HIT_AFFINITY"])
        self.assertEqual(imm12(0x178AF0), RS["HIT_AFFINITY"])
        self.assertEqual(imm12(0x169554), RS["HIT_OWNER_KIND"])
        self.assertEqual(imm12(0x27674C), RS["PLAYER_SLOTS"])
        self.assertEqual(imm12(0xB895B0), RS["VIEWPORT_CAMERA"])
        self.assertEqual(imm12(0x178874), RS["ZONE_INFO_PART"])
        self.assertEqual(self.word(0x1788D4) & 0xFF, RS["HIT_FLAG_SHOT"])
        self.assertEqual(self.word(0x1788DC) & 0xFF, RS["HIT_FLAG_MELEE"])
        self.assertEqual(self.word(0x0BAB60) & 0xFF, RS["ENEMY_FAST_PARTS"])
        self.assertEqual(movw16(0x0BAB74), RS["ENEMY_HZ_TABLE"])
        self.assertEqual(imm12(0x0BAB80), RS["ENEMY_HZ_PTRS"])
        self.assertEqual(movw16(0x1788E4), RS["PLAYER_DAMAGE_WEIGHTS"])
        self.assertEqual(self.word(0x17890C) & 0xFF, RS["WEAK_HITZONE"])
        self.assertEqual(self.word(0x178928) & 0xFF, RS["WEAK_HITZONE"])
        # 命中分发: push 6 个寄存器 + sub sp, #0x10 = 0x28; 读 0x28..0x34 = 4 个栈参数。
        self.assertEqual(self.word(RS["HIT_DISPATCH"] + 4), 0xE24DD010)
        self.assertEqual((imm12(0x170AB4) - 0x28) // 4 + 1, 4)
        # AFFINITY: push 6 个寄存器 + vpush {d8} = 0x20; sp+0x20 是第 1 个栈参数 = 第 5 个参数 attacker。
        self.assertEqual((imm12(0x178878) - 0x20) // 4 + 5, 5)
        # PLAYER_HIT_APPLY: push 9 个寄存器 + sub sp, #0x14 = 0x38; 读 [sp+0x38..0x44] = 4 个栈参数。
        self.assertEqual((imm12(0x2B7350) - 0x38) // 4 + 1, 4)
        self.assertEqual(imm12(0x2B7388), RS["HIT_SHOT_KIND"])
        self.assertEqual(imm12(0x2B738C), RS["HIT_SHOT_OWNER"])
        # PROWLER_HIT_APPLY: push 8 个寄存器 + sub sp, #0x20 = 0x40; sp+0x40 是第 1 个栈参数。
        self.assertEqual((imm12(0x11372D8) - 0x40) // 4 + 1, 1)
        self.assertEqual(imm12(0x1137310), RS["HIT_SHOT_KIND"])
        self.assertEqual(imm12(0x1137314), RS["HIT_SHOT_OWNER"])
        # cAttackHit::setup 基础字段偏移
        self.assertEqual(imm12(0x168984), RS["HIT_ACTIVE"])
        imm8_h = lambda offset: (((self.word(offset) >> 4) & 0xF0) | (self.word(offset) & 0xF))  # noqa: E731
        self.assertEqual(imm8_h(0x168994), RS["HIT_SEQ"])
        self.assertEqual(imm8_h(0x1689BC), RS["HIT_MV"])
        # SHELL_HIT_SETUP: push 9 个寄存器 + sub sp, #0x14 = 0x38; sp+0x40 是第 3 个栈参数。
        self.assertEqual((imm12(0x4A284C) - 0x38) // 4 + 1, 3)
        self.assertEqual(self.word(0x4A2840) & 0xFF, RS["HIT_STRIDE"])
        self.assertEqual(movw16(0x4A2844), RS["SHELL_HIT_BASE"])
        self.assertEqual(movw16(0x4A2914), RS["SHELL_HIT_BASE"] + RS["HIT_SHOT_KIND"])
        self.assertEqual(movw16(0x4A2934), RS["SHELL_HIT_BASE"] + RS["HIT_SHOT_OWNER"])
        self.assertEqual(movw16(0x4A1B50), RS["SHELL_SETUP_PARAM"])
        self.assertEqual(imm12(0x4A3098), RS["SHELL_SETUP_SH_IDX"])
        self.assertEqual(movw16(0x2830E4), RS["PLAYER_ACT_ST"])
        self.assertEqual(movw16(0x2830F0), RS["PLAYER_ACT_NO"])
        self.assertEqual(movw16(0x09D8D8), RS["ENEMY_HZ_TABLE"])
        self.assertEqual(movw16(0x0A2674), RS["ENEMY_HZ_TABLE"])
        self.assertEqual(movw16(0x0A2680), RS["ENEMY_PARAM_POISON_DMG"])
        self.assertEqual(movw16(0x0A26F8), RS["ENEMY_PARAM_POISON_DMG"])
        self.assertEqual(movw16(0x0AAC88), RS["ENEMY_PARAM_BLAST_PART"])
        self.assertEqual(movw16(0x0AACA4), RS["ENEMY_PARAM_PART_DMG"])
        self.assertEqual(imm12(0x3A5324), RS["DEPART_REMAIN_TICKS"])
        self.assertEqual(imm12(0x3ABCB8), RS["DEPART_LIMIT_MIN"])
        self.assertEqual(movw16(0x3A5368), RS["DEPART_UNLIMITED"])
        self.assertEqual((self.word(0x3A533C) & 0xFF) * 4, RS["SMAIN_FPS"])
        self.assertEqual((self.word(0x551E50) & 0xFF) * 4, RS["SMAIN_FPS"])
        self.assertEqual(imm12(0x39F8C4), RS["DEPART_PHASE"])
        self.assertEqual(imm12(0x3AE21C), RS["DEPART_STATUS"])
        self.assertEqual(imm12(0x39E188), RS["DEPART_QUEST_DATA"])
        self.assertEqual(imm12(0x3A02C0), RS["DEPART_QUEST_ID"])
        self.assertGreaterEqual(RS["DEPART_SPAN"], RS["DEPART_QUEST_ID"] + 4)
        self.assertLessEqual(RS["DEPART_REMAIN_TICKS"] + 4, RS["DEPART_SPAN"])
        self.assertLessEqual(RS["DEPART_LIMIT_MIN"] + 4, RS["DEPART_SPAN"])
        self.assertEqual(movw16(0x6FB24), RS["ENEMY_FORM"])
        self.assertGreaterEqual(RS["ENEMY_FORM_SPAN"], RS["ENEMY_FORM"] + 4)
        self.assertEqual(imm12(0x098BB0), RS["ENEMY_PARAM_HP"])
        self.assertEqual(imm12(0x098BB4), RS["ENEMY_PARAM_MAX_HP"])
        self.assertEqual((self.word(0x098C0C) & 0xFF) * 4, RS["ENEMY_PARAM_MIN_HP_RATIO"])
        self.assertGreaterEqual(RS["ENEMY_PARAM_MIN_HP_RATIO"], RS["ENEMY_PARAM_HP"])
        self.assertLessEqual(RS["ENEMY_PARAM_MIN_HP_RATIO"] + 4, RS["ENEMY_PARAM_HP"] + RS["ENEMY_PARAM_STATUS_SPAN"])
        self.assertEqual(imm12(0x081734), RS["ENEMY_PARAM_RAGE_STATE"])
        self.assertGreaterEqual(RS["ENEMY_PARAM_STATUS_SPAN"], RS["ENEMY_PARAM_RAGE_STATE"] + 1 - RS["ENEMY_PARAM_HP"])
        self.assertGreaterEqual(RS["ENEMY_HZ_PTRS"], RS["ENEMY_PARAM_HP"])
        self.assertLessEqual(
            RS["ENEMY_PARAM_PART_DMG"] + RS["ENEMY_FAST_PARTS"] * 2,
            RS["ENEMY_PARAM_HP"] + RS["ENEMY_PARAM_STATUS_SPAN"],
        )
        self.assertEqual(self.word(0x177914) & 0xFF, RS["DMG_TYPE_FIRE"])
        self.assertEqual(self.word(0x177988) & 0xFF, RS["DMG_TYPE_WATER"])
        self.assertEqual(self.word(0x1779F8) & 0xFF, RS["DMG_TYPE_THUNDER"])
        self.assertEqual(self.word(0x177A68) & 0xFF, RS["DMG_TYPE_DRAGON"])
        self.assertEqual(self.word(0x177AD0) & 0xFF, RS["DMG_TYPE_ICE"])

    def test_desired_language_got_slot(self):
        slots = [(kind, sym) for slot, kind, sym in self.relocs if slot == RS["DESIRED_LANGUAGE_GOT"]]
        self.assertEqual(len(slots), 1)
        kind, sym = slots[0]
        self.assertEqual(kind, R_ARM_JUMP_SLOT)
        self.assertEqual(symbol_name(self.image, self.tags, sym), "_ZN2nn2oe18GetDesiredLanguageEv")
        # 解析前槽里是 main 自己的 PLT 桩: lang.rs 用 "落在 main 范围里" 判断导入还没解析。
        self.assertLess(self.word(RS["DESIRED_LANGUAGE_GOT"]), RS["MAIN_SPAN"])

    def test_globals_have_got_slots(self):
        for name in ("PLAYER_MANAGER", "LOCAL_INFO", "DEPART", "SMAIN"):
            with self.subTest(name=name):
                self.assertEqual(len(self.relative.get(RS[name], [])), 1)

    def test_camera_constructor_installs_main_vtable(self):
        slot = got_slot(self.image, CAMERA_CTOR_VTABLE_LOAD)
        self.assertIsNotNone(slot)
        self.assertEqual(self.relative.get(RS["MAIN_CAMERA_VTABLE"] - 8), [slot])
        self.assertEqual(self.word(CAMERA_CTOR_VTABLE_LOAD + 4) & 0xFFF, 8)  # add r0, r0, #8

    def test_get_player_is_called_on_the_player_manager(self):
        (manager_slot,) = self.relative[RS["PLAYER_MANAGER"]]
        callers = self.callers[GET_PLAYER]
        loaded = [call for call in callers
                  if any(got_slot(self.image, call - 4 * back) == manager_slot for back in range(1, 12))]
        # 95 个调用者; 其中 2 个(main+0xC61FC、+0x16B200)在循环里, 管理器指针在循环外早就取好,
        # 往回 12 条指令看不到取 GOT 的那条。其余都紧挨着从 PLAYER_MANAGER 的 GOT 槽取管理器。
        self.assertEqual(len(callers), 95)
        self.assertGreaterEqual(len(loaded), len(callers) - 2)

    def test_shell_vtables_dispatch_to_shell_hit_setup(self):
        # 全部 40 个玩家/猎猫/攻城壳虚表在 +0x140 槽必须直接指向 SHELL_HIT_SETUP(0x4A2790)
        # 或指向 uShellOtomo 包装函数 0x44C26C(其内部 0x44C298 直接 bl #0x4A2790)。
        ot_wrapper = 0x44C26C
        for vt, sid in RS["SHELL_VTABLES"]:
            with self.subTest(shell_id=sid, vtable=f"main+{vt:#x}"):
                slot = self.word(vt + 0x140)
                self.assertIn(slot, (RS["SHELL_HIT_SETUP"], ot_wrapper))
                # 虚表首项(vt-8)为 Itanium ABI offset-to-top = 0, vt-4 为 RTTI = 0
                self.assertEqual(self.word(vt - 8), 0)
                self.assertEqual(self.word(vt - 4), 0)


if __name__ == "__main__":
    unittest.main()
