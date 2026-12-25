#!/usr/bin/env python3
"""monster-size 离线测试: 用 memory.bin 与解包资产复核怪物 manager / 体型倍率 / 物种冠线表 / 锁体型导出数据。

用法: D:/Software/miniconda/envs/mh/python.exe mods/monster-size/tests/test_monster_size.py -v
缺 extracted/ 时镜像与资产相关用例跳过。
"""
from __future__ import annotations

import csv
import re
import struct
import sys
import unittest
from pathlib import Path

MOD = Path(__file__).resolve().parents[1]
ROOT = MOD.parents[1]
sys.path.insert(0, str(ROOT / "common"))
from mhgu.paths import ASSETS, BUILD_ID, MAIN_IMAGE  # noqa: E402

LIB_RS = MOD / "plugin/src/lib.rs"
SPECIES_RS = MOD / "plugin/src/species.rs"
QUEST_RS = MOD / "plugin/src/quest.rs"
TOAST_RS = MOD / "plugin/src/toast.rs"
TEXT_RS = MOD / "plugin/src/text.rs"
MEM_RS = ROOT / "common/forge/mem.rs"
CONFIG_RS = ROOT / "common/forge/config.rs"
CHEAT = MOD / f"reverse/monster_size.{BUILD_ID}.txt"
MONSTER_TSV = MOD / "data/monster_sizes.tsv"
LOCKED_TSV = MOD / "data/locked_size_quests.tsv"
AUDIT_MD = MOD / "docs/MONSTER_SIZE_AUDIT.md"

MANAGER_ROOT = 0x1851FE0
GOT_MANAGER = 0x1838BC0
SCALE_CALC_ASSET = ASSETS / "enemy/resident/em_size_scale_data.rEmSizeCalcTblElement"
YURE_TBL_ASSET = ASSETS / "enemy/resident/em_size_yure_data.rEmSizeYureTbl"


def source() -> str:
    return LIB_RS.read_text(encoding="utf-8")


def rust_const(name: str, text: str | None = None) -> int:
    src = source() if text is None else text
    return int(re.search(rf"const {name}: \w+ = (0x[0-9A-Fa-f_]+|\d+);", src).group(1).replace("_", ""), 0)


def rust_evidence(name: str = "EVIDENCE") -> list[tuple[int, int]]:
    body = source().split(f"pub const {name}:", 1)[1].split("];", 1)[0]
    return [(int(a, 16), int(w, 16)) for a, w in re.findall(r"\((0x[0-9A-Fa-f]+),\s*(0x[0-9A-Fa-f]+)\)", body)]


def rust_defaults() -> dict[str, int]:
    body = source().split("const DEFAULTS", 1)[1].split("];", 1)[0]
    out: dict[str, int] = {}
    for k, v in re.findall(r'\("(\w+)",\s*([^)]+)\)', body):
        v = v.strip()
        if re.fullmatch(r"-?\d+", v):
            out[k] = int(v)
    return out


def parse_species_rs() -> list[dict]:
    txt = SPECIES_RS.read_text(encoding="utf-8")
    rx = re.compile(
        r'SpeciesInfo\s*\{\s*em_type:\s*0x([0-9A-Fa-f]+),\s*base_cm_bits:\s*0x([0-9A-Fa-f]+),\s*'
        r'small_gold:\s*(\d+),\s*large_silver:\s*(\d+),\s*large_gold:\s*(\d+),\s*'
        r'std_min:\s*(\d+),\s*std_max:\s*(\d+),\s*'
        r'legal_min:\s*(\d+),\s*legal_max:\s*(\d+),\s*extra_pct:\s*(\d+),\s*flags:\s*(\d+),\s*'
        r'name_en:\s*"([^"]+)",\s*name_zh:\s*"([^"]+)"\s*\}'
    )
    rows = []
    for m in rx.finditer(txt):
        rows.append({
            "em_type": int(m.group(1), 16),
            "base_cm_bits": int(m.group(2), 16),
            "small_gold": int(m.group(3)),
            "large_silver": int(m.group(4)),
            "large_gold": int(m.group(5)),
            "std_min": int(m.group(6)),
            "std_max": int(m.group(7)),
            "legal_min": int(m.group(8)),
            "legal_max": int(m.group(9)),
            "extra_pct": int(m.group(10)),
            "flags": int(m.group(11)),
            "name_en": m.group(12),
            "name_zh": m.group(13),
        })
    return rows


def parse_yure_masks_rs() -> list[int]:
    txt = SPECIES_RS.read_text(encoding="utf-8")
    body = txt.split("pub static YURE_MASKS:", 1)[1].split("];", 1)[0]
    return [int(m, 16) for m in re.findall(r"0x([0-9A-Fa-f]+)", body)]


def cheat_block(title: str) -> list[str]:
    block = CHEAT.read_text(encoding="utf-8").split(f"[{title}]", 1)[1].split("\n[", 1)[0]
    return [line.strip() for line in block.strip().splitlines()]


@unittest.skipUnless(MAIN_IMAGE.exists(), "需要 extracted/ 里的 memory.bin")
class ImageTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.img = MAIN_IMAGE.read_bytes()

    def u32(self, off: int) -> int:
        return struct.unpack_from("<I", self.img, off)[0]

    def test_evidence_words(self):
        for addr, word in rust_evidence("EVIDENCE"):
            self.assertEqual(self.u32(addr), word, hex(addr))
        for addr, word in rust_evidence("EM_TYPE_EVIDENCE"):
            self.assertEqual(self.u32(addr), word, hex(addr))

    def test_slot_getter(self):
        """main+0x5CEB4: getter(manager, i) = i > 9 ? 0 : manager->slots[i](+0x1C)。"""
        self.assertEqual(self.u32(0x5CEBC), 0xE3510009)  # cmp r1, #9
        self.assertEqual(self.u32(0x5CEC0), 0xC12FFF1E)  # bxgt lr
        self.assertEqual(self.u32(0x5CEC4), 0xE0820101)  # add r0, r2, r1, lsl #2
        self.assertEqual(rust_const("SLOTS"), 0x1C)
        self.assertEqual(rust_const("SLOT_COUNT"), 10)

    def test_scale_reader(self):
        """main+0xBE5D4: param = actor+0x1428; 返回 param+0x1AC * param+0x1B0。"""
        self.assertEqual(self.u32(0xBE5D8), 0xE7900001)  # ldr r0, [r0, r1]
        self.assertEqual(self.u32(0xBE5DC), 0xED900A6B)  # vldr s0, [r0, #0x1AC]
        self.assertEqual(rust_const("PARAM_POINTER"), 0x1428)
        self.assertEqual(rust_const("SCALE"), 0x1B0)

    def test_em_type_and_kill_record(self):
        """main+0x6FB24 写 actor+0xB5F0=em_type / +0xB5F7=class_flag；main+0x3A61B8 结算读 param+0x1B0。"""
        self.assertEqual(rust_const("EM_TYPE"), 0xB5F0)
        self.assertEqual(rust_const("CLASS_FLAG"), 0xB5F7)
        self.assertEqual(self.u32(0x6FB24), 0xE30B05F0)
        self.assertEqual(self.u32(0x6FB34), 0xE7857000)
        self.assertEqual(self.u32(0x6FB4C), 0xE30B15F7)
        self.assertEqual(self.u32(0x3A6198), 0xE30B05F0)  # movw r0, #0xB5F0
        self.assertEqual(self.u32(0x3A61B8), 0xED961A6C)  # vldr s2, [r6, #0x1B0]

    def test_manager_root_is_referenced(self):
        self.assertEqual(self.u32(GOT_MANAGER), MANAGER_ROOT)
        self.assertEqual(rust_const("MANAGER_ROOT"), MANAGER_ROOT)

    def test_quest_data_offsets_match_binary(self):
        """复核 quest.rs 使用的 *sQuest / *sMhResource 与内存 QuestData 14 字节 Boss 槽布局。"""
        qsrc = QUEST_RS.read_text(encoding="utf-8")
        self.assertEqual(self.u32(0x1838D74), rust_const("S_QUEST_PTR", qsrc))       # GOT -> *sQuest
        self.assertEqual(self.u32(0x1838D78), rust_const("S_MH_RESOURCE_PTR", qsrc)) # GOT -> *sMhResource
        self.assertEqual(self.u32(0x784EC8), 0xE5806D68)  # str r6, [r0, #0xD68]
        self.assertEqual(rust_const("S_QUEST_ID", qsrc), 0xD68)
        # 5 个槽的 scale (+0x6E, +0x7C, +0x8A, +0x98, +0xA6) 与 scale_table (+0x70, +0x7E, +0x8C, +0x9A, +0xA8)
        self.assertEqual(self.u32(0x3AA1C0), 0xE1D126BE)  # slot 0 scale +0x6E
        self.assertEqual(self.u32(0x3AA1CC), 0xE5D12070)  # slot 0 scale_table +0x70
        self.assertEqual(self.u32(0x3AA208), 0xE1D127BC)  # slot 1 scale +0x7C (+0x0E)
        self.assertEqual(self.u32(0x3AA214), 0xE5D1207E)  # slot 1 scale_table +0x7E (+0x0E)
        self.assertEqual(self.u32(0x3AA250), 0xE1D128BA)  # slot 2 scale +0x8A
        self.assertEqual(self.u32(0x3AA298), 0xE1D129B8)  # slot 3 scale +0x98
        self.assertEqual(self.u32(0x3AA2E0), 0xE1D12AB6)  # slot 4 scale +0xA6
        self.assertEqual(self.u32(0x3AAE48), 0xE1D296D8)  # slot 0 restore_count +0x68
        self.assertEqual(self.u32(0x3ABD38), 0xE1D700DC)  # quest_type +0x0C
        # param+0x1B6 spawn_id 与 sQuest+0xA4 / +0x12D4 Boss 槽映射
        self.assertEqual(self.u32(0x684C4), 0xE30011B6)   # movw r1, #0x1B6
        self.assertEqual(self.u32(0x3A8F1C), 0xE30122D4)  # movw r2, #0x12D4
        self.assertEqual(self.u32(0x3A8F30), 0xE30122E4)  # movw r2, #0x12E4 (stride 0x10)
        self.assertEqual(self.u32(0x3AA178), 0xE59010A4)  # ldr r1, [r0, #0xA4]
        self.assertEqual(rust_const("PARAM_SPAWN_ID", qsrc), 0x1B6)
        self.assertEqual(rust_const("S_QUEST_ACTIVE_DATA", qsrc), 0xA4)
        self.assertEqual(rust_const("S_QUEST_SPAWN_IDS", qsrc), 0x12D4)
        self.assertEqual(rust_const("S_QUEST_SPAWN_STRIDE", qsrc), 0x10)
        self.assertEqual(rust_const("QDATA_BOSS_BASE", qsrc), 0x64)
        self.assertEqual(rust_const("QDATA_BOSS_STRIDE", qsrc), 0x0E)
        self.assertEqual(rust_const("QDATA_QUEST_TYPE", qsrc), 0x0C)

    @unittest.skipUnless(YURE_TBL_ASSET.exists(), "需要 extracted/ 里的 em_size_yure_data")
    def test_yure_masks_match_game_data(self):
        """species.rs 里的 52 张 YURE_MASKS 必须与 em_size_yure_data.rEmSizeYureTbl 权重 > 0 条目逐位一致。"""
        sys.path.insert(0, str(MOD / "scripts"))
        import export_size_data as esd  # noqa: E402

        tables = esd.load_yure_tables()
        masks = parse_yure_masks_rs()
        self.assertEqual(len(tables), 52)
        self.assertEqual(len(masks), 52)
        for tid, (tbl, mask) in enumerate(zip(tables, masks)):
            expected = 0
            for pct, _sc, pr in tbl:
                if pr > 0:
                    expected |= 1 << (pct - 88)
            self.assertEqual(mask, expected, f"yure table {tid}")
        # 重点复核 39 号表（G4 惶怒恐暴龙）：88..90 与 96..130 置位，91..95 清零
        m39 = masks[39]
        for p in range(88, 131):
            bit = (m39 >> (p - 88)) & 1
            self.assertEqual(bit, 0 if 91 <= p <= 95 else 1, f"tbl 39 pct={p}")
        # 复核偏置表 50 (110..125) 与表 51 (88..103) 及窄表 2 (90..117)
        for p in range(88, 131):
            self.assertEqual((masks[50] >> (p - 88)) & 1, 1 if 110 <= p <= 125 else 0, f"tbl 50 pct={p}")
            self.assertEqual((masks[51] >> (p - 88)) & 1, 1 if 88 <= p <= 103 else 0, f"tbl 51 pct={p}")
            self.assertEqual((masks[2] >> (p - 88)) & 1, 1 if 90 <= p <= 117 else 0, f"tbl 2 pct={p}")

    @unittest.skipUnless(SCALE_CALC_ASSET.exists(), "需要 extracted/ 里的 em_size_scale_data")
    def test_species_table_matches_game_data(self):
        """species.rs 必须与 main+0x1597EA4 与 em_size_scale_data.rEmSizeCalcTblElement 逐条一致。"""
        tbl_addr = 0x50B74 + 8 + struct.unpack_from("<I", self.img, 0x50BD0)[0]
        em_to_idx = {}
        for i in range(137):
            em, midx = struct.unpack_from("<II", self.img, tbl_addr + i * 8)
            em_to_idx[em] = midx

        sc_bytes = SCALE_CALC_ASSET.read_bytes()
        _ver, cnt = struct.unpack_from("<fI", sc_bytes, 0)
        sc = {}
        for i in range(cnt):
            eid, base, sg, ls, lg, qmin, qmax = struct.unpack_from("<I6f", sc_bytes, 8 + i * 28)
            base_bits = struct.unpack_from("<I", sc_bytes, 8 + i * 28 + 4)[0]
            sc[eid] = (base_bits, base, sg, ls, lg, qmin, qmax)

        rows = parse_species_rs()
        self.assertEqual(len(rows), 94)
        # 必须按 em_type 严格升序（二分查找前提）
        em_types = [r["em_type"] for r in rows]
        self.assertEqual(em_types, sorted(set(em_types)))

        gc_merge = {0x0517: 0x0017, 0x052B: 0x002B, 0x053F: 0x003F, 0x0547: 0x0047}
        no_crown = {0x000C, 0x000D, 0x010D, 0x020D, 0x0021, 0x0026, 0x0032, 0x003A, 0x0054, 0x0057, 0x0058}

        def f32(x: float) -> float:
            return struct.unpack("<f", struct.pack("<f", x))[0]

        def cpct(v: float) -> int:
            return int(f32(f32(v + f32(0.005)) * f32(100.0)))

        with MONSTER_TSV.open(encoding="utf-8", newline="") as f:
            tsv_by_em = {int(r["em_type"], 16): r for r in csv.DictReader(f, delimiter="\t")}

        for r in rows:
            em = r["em_type"]
            self.assertIn(em, em_to_idx)
            is_nc = em in no_crown
            is_mg = em in gc_merge
            expected_flags = (1 if is_nc else 0) | (2 if is_mg else 0) | (4 if em == 0x001E else 0)
            self.assertEqual(r["flags"], expected_flags, hex(em))
            gc_em = gc_merge.get(em, em)
            target_idx = em_to_idx[em] if is_nc else em_to_idx[gc_em]
            base_bits, _base, sg, ls, lg, qmin, qmax = sc[target_idx]
            self.assertEqual(r["base_cm_bits"], base_bits, hex(em))
            if is_nc:
                self.assertEqual((r["small_gold"], r["large_silver"], r["large_gold"]), (0, 0, 0), hex(em))
                self.assertEqual((r["std_min"], r["std_max"]), (100, 100), hex(em))
                self.assertEqual((r["legal_min"], r["legal_max"]), (100, 100), hex(em))
            else:
                self.assertEqual(r["small_gold"], cpct(sg), hex(em))
                self.assertEqual(r["large_silver"], cpct(ls), hex(em))
                self.assertEqual(r["large_gold"], cpct(lg), hex(em))
                self.assertEqual(r["std_min"], int(round(qmin * 100)), hex(em))
                self.assertEqual(r["std_max"], int(round(qmax * 100)), hex(em))
                tsv_row = tsv_by_em[gc_em]
                self.assertEqual(r["legal_min"], int(tsv_row["full_min_pct"]), hex(em))
                self.assertEqual(r["legal_max"], int(tsv_row["full_max_pct"]), hex(em))
                self.assertLessEqual(r["legal_min"], r["std_min"], hex(em))
                self.assertGreaterEqual(r["legal_max"], r["std_max"], hex(em))


class SourceTest(unittest.TestCase):
    def test_matches_original_cheat(self):
        """原金手指: [main+1851FE0]+0x1C 十槽, byte[actor+0xB5F7] == 0 计数, 第 N 只写 [actor+0x1428]+0x1B0。"""
        lines = cheat_block("MHGU 1.4.0 - 1 monster size 50%")
        self.assertIn(f"540F0000 {MANAGER_ROOT:08X}", lines)
        self.assertIn("740F0000 0000001C", lines)
        self.assertIn("300A0000 0000000A", lines)
        self.assertIn(f"510D1000 {rust_const('CLASS_FLAG'):08X}", lines)
        self.assertIn("C015D400 00000000", lines)
        self.assertIn(f"540B1000 {rust_const('PARAM_POINTER'):08X}", lines)
        self.assertIn(f"740B0000 {rust_const('SCALE'):08X}", lines)
        cheat_guards = {(int(a, 16), int(w, 16)) for a, w in
                        (line.split()[1:] for line in lines if line.startswith("14050000"))}
        self.assertEqual(cheat_guards, set(rust_evidence("EVIDENCE")))

    def test_default_percentages_match_cheat(self):
        defaults = rust_defaults()
        for ordinal, title in ((1, "MHGU 1.4.0 - 1 monster size 50%"), (2, "MHGU 1.4.0 - 2 monster size 200%")):
            lines = cheat_block(title)
            self.assertIn(f"C045C400 {ordinal:08X}", lines)
            bits = int(next(line for line in lines if line.startswith("640B0000")).split()[2], 16)
            expected = struct.unpack("<I", struct.pack("<f", defaults[f"monster{ordinal}"] / 100))[0]
            self.assertEqual(bits, expected, title)

    def test_targets_and_backwards_compatible_config(self):
        targets = rust_const("TARGETS")
        body = source().split("const DEFAULTS", 1)[1].split("];", 1)[0]
        keys = re.findall(r'\("(\w+)",', body)
        # 旧配置前缀 enabled + monster1..N + language 顺序不变，新键全部追加在后
        self.assertEqual(
            keys,
            [
                "enabled",
                *(f"monster{i}" for i in range(1, targets + 1)),
                "language",
                "global_mode",
                *(f"mode{i}" for i in range(1, targets + 1)),
                "skip_nocrown",
                "toast",
                "toast_scale",
            ],
        )
        self.assertIn('("language", LANGUAGE_DEFAULT as i32)', body)
        text = TEXT_RS.read_text(encoding="utf-8")
        for i in range(1, targets + 1):
            self.assertEqual(text.count(f"(%)###monster_size_{i}\""), 2)  # 英文 / 中文各一条

    def test_no_panic_paths(self):
        for path in (LIB_RS, SPECIES_RS, QUEST_RS, TOAST_RS, TEXT_RS, MEM_RS, CONFIG_RS, ROOT / "common/forge/menu_font.rs"):
            text = path.read_text(encoding="utf-8")
            for word in (".unwrap()", ".expect(", "panic!", "assert!", "Reader::read("):
                self.assertNotIn(word, text, f"{path.name}: {word}")

    def test_no_spin_atomics(self):
        """每帧路径不用 ldrex/strex 循环(swap / fetch_* / compare_exchange)。"""
        for path in (LIB_RS, SPECIES_RS, QUEST_RS, TOAST_RS):
            text = path.read_text(encoding="utf-8")
            for word in (".swap(", ".fetch_", "compare_exchange"):
                self.assertNotIn(word, text, f"{path.name}: {word}")

    def test_no_accept_quest_hook_conflict(self):
        """不挂钩 main+0x784E94，确保与 quest-start-area 同时加载时零冲突。"""
        for path in (LIB_RS, QUEST_RS):
            code = "\n".join(line.split("//", 1)[0] for line in path.read_text(encoding="utf-8").splitlines())
            self.assertNotIn("0x784E94", code, f"{path.name} 不应挂钩 accept_quest")
            self.assertNotIn("forge::hook", code, f"{path.name} 不应使用代码 hook")

    def test_forge_version_pinned(self):
        self.assertIn('version = "=2.0.0"', (MOD / "plugin/Cargo.toml").read_text(encoding="utf-8"))

    def test_species_table_invariants(self):
        rows = parse_species_rs()
        self.assertEqual(len(rows), 94)
        self.assertEqual(sum(1 for r in rows if (r["flags"] & 3) == 0), 79)
        self.assertEqual(sum(1 for r in rows if r["flags"] & 2), 4)
        self.assertEqual(sum(1 for r in rows if r["flags"] & 1), 11)
        self.assertEqual([r["em_type"] for r in rows if r["flags"] & 4], [0x001E])
        # 8 只孤立活动/变种极值物种（含猛爆碎龙变种）：中段断层绝不可被视为合法公会名片值
        extra_expected = {
            0x0004: 160,  # 岩龙
            0x0005: 30,   # 铠龙
            0x0007: 30,   # 角龙
            0x003F: 140,  # 碎龙
            0x053F: 140,  # 猛爆碎龙
            0x004F: 50,   # 夜鸟
            0x0052: 30,   # 泡狐龙
            0x0053: 20,   # 巨兽
            0x0055: 160,  # 跳狗龙王
        }
        actual_extra = {r["em_type"]: r["extra_pct"] for r in rows if r["extra_pct"] != 0}
        self.assertEqual(actual_extra, extra_expected)
        # 抽查关键物种冠线：银火龙(0x0202)、白电(0x0003)、恐暴龙(0x002B)、红盔(0x043C)、猛爆碎龙(0x053F)
        by_em = {r["em_type"]: r for r in rows}
        self.assertEqual((by_em[0x0202]["small_gold"], by_em[0x0202]["large_gold"]), (97, 123))
        self.assertEqual((by_em[0x0003]["small_gold"], by_em[0x0003]["large_gold"]), (90, 114))
        self.assertEqual((by_em[0x002B]["small_gold"], by_em[0x002B]["large_gold"], by_em[0x002B]["std_max"], by_em[0x002B]["legal_max"]), (90, 128, 130, 130))
        self.assertEqual((by_em[0x043C]["small_gold"], by_em[0x043C]["large_gold"], by_em[0x043C]["std_max"], by_em[0x043C]["legal_max"]), (96, 109, 110, 110))
        self.assertEqual(by_em[0x053F]["base_cm_bits"], by_em[0x003F]["base_cm_bits"])

        # 全部 12 只突破常规随机表区间的冠种（含官方配信与 15 日版联动）+ 猛爆碎龙变种
        extended_expected = {
            0x0002: (88, 125, 88, 130),  # 火龙 (Q0011409 38号表)
            0x0003: (88, 116, 88, 125),  # 白电 (Q1110113 三丽鸥日版联动)
            0x0004: (88, 125, 88, 160),  # 岩龙 (Q1010171 塞尔达)
            0x0005: (88, 125, 30, 125),  # 铠龙 (Q1111005 猎喵魂)
            0x0007: (88, 125, 30, 125),  # 角龙 (Q1111007 USJ日版联动)
            0x001E: (88, 125, 88, 187),  # 野猪王 (Q0011105 sub=1 ×1.5)
            0x003F: (88, 125, 88, 140),  # 碎龙 (猛爆碎龙 ×1.4 归入)
            0x053F: (88, 125, 88, 140),  # 猛爆碎龙 (自身 ×1.4 归入碎龙)
            0x0041: (88, 115, 88, 123),  # 奇猿狐 (Q0000829 3号表)
            0x004F: (88, 125, 50, 125),  # 夜鸟 (Q1010113 USJ日版联动)
            0x0052: (88, 125, 30, 125),  # 泡狐龙 (Q1010113 USJ日版联动)
            0x0053: (88, 115, 20, 115),  # 巨兽 (Q1010159 再小也是巨兽)
            0x0055: (88, 125, 88, 160),  # 跳狗龙王 (Q1010158 超大狩猎委托)
        }
        actual_extended = {
            r["em_type"]: (r["std_min"], r["std_max"], r["legal_min"], r["legal_max"])
            for r in rows
            if (r["std_min"], r["std_max"]) != (r["legal_min"], r["legal_max"])
        }
        self.assertEqual(actual_extended, extended_expected)
        # 预设最小/最大使用常规随机表 std_min/std_max，全局超范围使用 is_globally_legal，任务槽位使用 yure_contains
        sp_src = SPECIES_RS.read_text(encoding="utf-8")
        self.assertIn("MODE_LEGAL_MIN => (!self.is_no_crown() && self.std_min > 0).then_some(self.std_min as u32)", sp_src)
        self.assertIn("MODE_LEGAL_MAX => (!self.is_no_crown() && self.std_max > 0).then_some(self.std_max as u32)", sp_src)
        self.assertEqual(len(parse_yure_masks_rs()), 52)
        self.assertEqual(parse_yure_masks_rs()[39], 0x7FFFFFFFF07)
        q_src = QUEST_RS.read_text(encoding="utf-8")
        self.assertIn("if !info.is_globally_legal(target_pct)", q_src)
        self.assertIn("species::yure_contains(self.scale_table, self.em_type, self.sub_type, pct)", q_src)

    def test_exported_audit_tables_consistent(self):
        """校验导出的 monster_sizes.tsv / locked_size_quests.tsv / MONSTER_SIZE_AUDIT.md 完整且关键条目正确。"""
        self.assertTrue(MONSTER_TSV.is_file())
        self.assertTrue(LOCKED_TSV.is_file())
        self.assertTrue(AUDIT_MD.is_file())

        with MONSTER_TSV.open(encoding="utf-8", newline="") as f:
            m_rows = list(csv.DictReader(f, delimiter="\t"))
        self.assertEqual(sum(1 for r in m_rows if r["kind"] == "crown_species"), 79)
        self.assertEqual(sum(1 for r in m_rows if r["kind"] == "merged_variant"), 4)
        self.assertEqual(sum(1 for r in m_rows if r["kind"] == "no_crown_boss"), 10)

        with LOCKED_TSV.open(encoding="utf-8", newline="") as f:
            q_rows = list(csv.DictReader(f, delimiter="\t"))
        q_index = {(r["quest_id"], r["em_type"]): r for r in q_rows}
        # 硬编码特殊体型任务必在表中且比例正确
        self.assertEqual(q_index[("1010159", "0x0053")]["fixed_pct"], "20%")   # 再小也是巨兽
        self.assertEqual(q_index[("1010171", "0x0004")]["fixed_pct"], "160%")  # 塞尔达岩龙
        self.assertEqual(q_index[("1010158", "0x0055")]["fixed_pct"], "160%")  # 超大跳狗龙王
        self.assertEqual(q_index[("1111005", "0x0005")]["fixed_pct"], "30%")   # 猎喵小铠龙
        self.assertEqual(q_index[("0011422", "0x053F")]["fixed_pct"], "140%")  # 猛爆碎龙
        self.assertEqual(q_index[("0041816", "0x0407")]["fixed_pct"], "115%")  # 鏖魔EX
        # Q0111404 (scale=90, tbl=5) 走随机表，绝不可误列为锁体型
        self.assertNotIn("0111404", {r["quest_id"] for r in q_rows})
        # 未挂载到 rQuestGroup 的本体废案任务绝不可混入正式清单
        self.assertNotIn("0010766", {r["quest_id"] for r in q_rows})
        self.assertNotIn("0011320", {r["quest_id"] for r in q_rows})
        # slot_role 准确区分 主目标 / 乱入 / 其他出场
        self.assertEqual(q_index[("0011432", "0x0057")]["slot_role"], "其他出场")
        self.assertEqual(q_index[("1010123", "0x004C")]["slot_role"], "其他出场")
        self.assertEqual(q_index[("1011030", "0x0057")]["slot_role"], "其他出场")
        self.assertEqual(q_index[("0011432", "0x0058")]["slot_role"], "主目标")
        self.assertTrue(any(r["slot_role"] == "乱入" for r in q_rows))
        # MONSTER_SIZE_AUDIT.md 必须记录全部 6 个 39 号表缺口任务与偏置表 50/51 任务
        audit_txt = AUDIT_MD.read_text(encoding="utf-8")
        for qid in ("0011421", "1011025", "0011307", "0011356", "0011406", "0011409"):
            self.assertIn(f"| `{qid}` |", audit_txt)
        for qid in ("1011013", "1011016", "1011017", "1011018", "1011024"):
            self.assertIn(f"| `{qid}` |", audit_txt)


if __name__ == "__main__":
    unittest.main()
