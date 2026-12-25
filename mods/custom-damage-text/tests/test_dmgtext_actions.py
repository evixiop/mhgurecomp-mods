"""Tests for the move-name tables (FNV fallback + exact context) and their generators.

`data/move_names.tsv` holds the FNV-1a 64 fallback table (HDP + HDS); `data/exact_moves.tsv` holds
the per-record exact-context table eliminating melee hash collisions and covering all ranged/shell
classes. `scripts/dmgtext_moves.py` is the only generator of `plugin/src/moves.rs` and of the
runtime `move_names.tsv`.
"""

import collections
import importlib.util
import re
import struct
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
_spec = importlib.util.spec_from_file_location("dmgtext_actions", ROOT / "scripts/dmgtext_actions.py")
actions = importlib.util.module_from_spec(_spec)
sys.modules["dmgtext_actions"] = actions
_spec.loader.exec_module(actions)
_spec = importlib.util.spec_from_file_location("dmgtext_moves", ROOT / "scripts/dmgtext_moves.py")
moves = importlib.util.module_from_spec(_spec)
sys.modules["dmgtext_moves"] = moves
_spec.loader.exec_module(moves)

RECORDS = 1026
NAMEABLE = 934
SHIPPED_RAW_KEYS = 362
SHIPPED_TRUE_KEYS = 361
SIGNATURE_KEYS = 442
DERIVED_PLAIN_KEYS = 465
EXTRA_MANUAL_PLAIN_KEYS = 2
PLAIN_KEYS = DERIVED_PLAIN_KEYS + EXTRA_MANUAL_PLAIN_KEYS
TOTAL_KEYS = SIGNATURE_KEYS + PLAIN_KEYS
EXACT_COUNT = 1387
# The shipped table's key for long sword record 22 (template label "Spirit Rushing Slash").
SPIRIT_RUSHING_SLASH_KEY = 0x1A4736E40514631E


def hdp_record(weapon: str, index: int) -> bytes:
    """One `pl_<weapon>_hitdata` record (56 bytes)."""
    data = (actions.HDP_DIR / f"pl_{weapon}_hitdata.rHitDataPlayer").read_bytes()
    return data[16 + 56 * index:16 + 56 * (index + 1)]


def long_sword_record(index: int) -> bytes:
    return hdp_record("we07", index)


def shell_record(rel_path: str, index: int) -> bytes:
    data = (actions.SHELL_DIR / rel_path).read_bytes()
    return data[16 + 56 * index:16 + 56 * (index + 1)]


@unittest.skipUnless(actions.HDP_DIR.is_dir(), "extracted hit-data tables not present")
class Catalog(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.rows = actions.build()

    def test_every_record_is_read(self):
        self.assertEqual(len(self.rows), RECORDS)

    def test_dummy_and_unlabelled_records_are_not_nameable(self):
        usable = actions.usable_rows(self.rows)
        self.assertEqual(len(usable), NAMEABLE)
        self.assertNotIn("Dummy", {row["display"] for row in usable})
        self.assertNotIn("", {row["display"] for row in usable})

    def test_keys_reproduce_all_shipped_records_and_fix_rec25_and_rec30(self):
        raw_shipped = actions.shipped_raw_names()
        self.assertEqual(len(raw_shipped), SHIPPED_RAW_KEYS)
        # All 362 original keys in moves_table.tsv match HDP records via (rec+0x30, raw rec+0x25).
        reproduced_raw = {row["legacy_key"] for row in self.rows} & set(raw_shipped)
        self.assertEqual(len(reproduced_raw), SHIPPED_RAW_KEYS)

        # Remapped to true runtime keys (rec+0x25 == 1 -> 0): 361 distinct keys, 0 collisions.
        shipped = actions.shipped_names()
        self.assertEqual(len(shipped), SHIPPED_TRUE_KEYS)
        self.assertEqual(actions.key_of(long_sword_record(22)), SPIRIT_RUSHING_SLASH_KEY)
        self.assertEqual(shipped[SPIRIT_RUSHING_SLASH_KEY][1], "Spirit Rushing Slash")
        reproduced_true = {row["key"] for row in actions.usable_rows(self.rows)} & set(shipped)
        self.assertEqual(len(reproduced_true), SHIPPED_TRUE_KEYS)

    def test_rec25_clamp_and_rec30_hunter_art_gen_match_cattackhit_setup(self):
        # 1. rec+0x25 == 1 must clamp hit+0x6C to 0 (main+0x168A90..0x168A9C).
        sns_lateral = hdp_record("we01", 2)  # Lateral Slash: rec+0x25 == 1
        self.assertEqual(sns_lateral[0x25], 1)
        slots = dict(actions.object_slots(sns_lateral))
        self.assertEqual(slots[0x6C], b"\x00")
        self.assertNotEqual(actions.key_of(sns_lateral), actions.legacy_orig_key_of(sns_lateral))

        # 2. hit+0x9C must read rec+0x30 (HunterArtGen), NOT rec+0x04 (MotionValue).
        # Find a Hunter Art record where rec+0x04 != rec+0x30 (e.g. we07 Sakura Slash).
        ha_recs = [row for row in self.rows if row["hunter_art"]]
        self.assertTrue(ha_recs)
        diff_checked = 0
        for row in ha_recs[:20]:
            rec = hdp_record(row["weapon"], row["index"])
            mv = struct.unpack_from("<H", rec, 0x04)[0]
            ha_gen = struct.unpack_from("<H", rec, 0x30)[0]
            if mv != ha_gen:
                slots = dict(actions.object_slots(rec))
                self.assertEqual(struct.unpack_from("<H", slots[0x9C], 0)[0], ha_gen)
                diff_checked += 1
        self.assertGreater(diff_checked, 0)

    def test_hash_slots_land_where_the_object_carries_them(self):
        record = long_sword_record(1)   # Step Slash (踏步纵斩)
        obj = bytearray(0xB8)
        for offset, blob in actions.object_slots(record):
            obj[offset:offset + len(blob)] = blob
        self.assertEqual(struct.unpack_from("<h", obj, 0x9C)[0], 26)
        self.assertEqual(obj[0x40], 2)                                   # damage type: sever
        self.assertEqual(struct.unpack_from("<H", obj, 0x52)[0], 0x2E)    # long sword byte
        self.assertEqual(struct.unpack_from("<H", obj, 0xA6)[0], 42)
        self.assertEqual(obj[0x6C], 3)
        self.assertEqual(struct.unpack_from("<f", obj, 0x94)[0], 1.0)
        self.assertEqual(sorted(offset for offset, _blob in actions.object_slots(record)),
                         sorted({0x40, 0x52, 0x57, 0x6C, 0x94, 0x98, 0x9C, 0xA6, 0xA8}))

    def test_shell_hash_slots_match_setupshell(self):
        # Verify cAttackHit::setupShell (main+0x168E98) on real Bowgun & Gunlance shell records.
        normal1 = shell_record("pl/pl_w04_000/pl_w04_000_hitdata.rHitDataShell", 0)
        slots = dict(actions.shell_object_slots(normal1))
        self.assertEqual(struct.unpack_from("<f", slots[0x94], 0)[0], 1.0)
        self.assertEqual(struct.unpack_from("<H", slots[0x52], 0)[0], struct.unpack_from("<H", normal1, 0x1A)[0])
        self.assertEqual(struct.unpack_from("<H", slots[0x9C], 0)[0], struct.unpack_from("<H", normal1, 0x26)[0])
        self.assertEqual(slots[0x98], normal1[0x28:0x2C])
        self.assertEqual(slots[0xA6], normal1[0x2E:0x30])
        self.assertEqual(slots[0xA8], normal1[0x30:0x32])
        # Verify shell key is present in move_names.tsv
        by_key = {e["key"]: e for e in actions.load_move_table()}
        k_norm1 = actions.shell_key_of(normal1)
        self.assertIn(k_norm1, by_key)
        self.assertEqual(by_key[k_norm1]["zh"], "LV1通常弹")

    def test_plain_accuracy_matches_the_documented_numbers(self):
        chosen = actions.choose_names(self.rows)
        shipped = actions.shipped_names()
        plain = [row for row in actions.usable_rows(self.rows) if row["key"] not in shipped]
        exact = base = 0
        for row in plain:
            name = chosen[row["key"]]
            exact += name == row["display"]
            base += name == row["display"] or name == row["base"]
        total = len(plain)
        self.assertEqual(total, 451)
        self.assertGreaterEqual(exact / total, 0.80)
        self.assertGreaterEqual(base / total, 0.83)

    def test_label_override_renames_the_shared_hitbox(self):
        by_index = {(row["weapon"], row["index"]): row for row in self.rows}
        self.assertEqual(by_index[("we07", 1)]["display"], "Step Slash")
        self.assertEqual(by_index[("we07", 3)]["display"], "Overhead Slash")
        for index in (7, 26, 27):
            self.assertEqual(by_index[("we07", index)]["display"], "Sidestep Slash")
        for index in (24, 28):
            self.assertEqual(by_index[("we07", index)]["display"], "Fade Slash")
        # Common & airou_com damage-dealing records are labeled cleanly
        self.assertEqual(by_index[("com", 1)]["display"], "Kick")
        self.assertEqual(by_index[("airou_com", 3)]["display"], "Prowler Kick")

    def test_chinese_names_stay_inside_one_weapon(self):
        groups = collections.defaultdict(list)
        for row in actions.usable_rows(self.rows):
            groups[(row["key"], row["mv"])].append(row)

        def chinese(weapon, index):
            row = next(row for row in actions.usable_rows(self.rows)
                       if row["weapon"] == weapon and row["index"] == index)
            return actions.chinese_name(self.rows, row["display"],
                                        groups[(row["key"], row["mv"])], weapon=weapon)

        self.assertEqual(chinese("we07", 1), "踏步纵斩")
        self.assertEqual(chinese("we07", 3), "纵斩")
        self.assertEqual(chinese("we01", 5), "突进斩")  # 片手剑不串到其他武器
        self.assertEqual(chinese("we07", 7), "侧袈裟斩")
        self.assertEqual(chinese("we07", 24), "后袈裟斩")

    def test_original_table_wins_for_overlapping_keys(self):
        table = {entry["key"]: entry for entry in actions.build_move_table()}
        shipped = actions.shipped_names()
        bases = actions.hunter_art_bases()
        groups = collections.defaultdict(list)
        for row in actions.usable_rows(self.rows):
            groups[row["key"]].append(row)
        for key, (zh, en) in shipped.items():
            self.assertIn(key, table)
            self.assertFalse(table[key]["plain"])
            expected_zh = actions._standardized_shipped_zh(groups[key], en, zh, bases)
            self.assertEqual((table[key]["zh"], table[key]["en"]), (expected_zh, en))
        self.assertFalse(any(entry["plain"] and entry["key"] in shipped
                             for entry in table.values()))
        self.assertEqual(sum(1 for entry in table.values() if not entry["plain"]), SIGNATURE_KEYS)
        self.assertEqual(sum(1 for entry in table.values() if entry["plain"]), DERIVED_PLAIN_KEYS)

    def test_table_is_sorted_and_unique(self):
        keys = [entry["key"] for entry in actions.build_move_table()]
        self.assertEqual(keys, sorted(keys))
        self.assertEqual(len(keys), len(set(keys)))

    def test_catalog_is_grouped_by_weapon_then_normal_style_art(self):
        rows = actions.catalog_rows()
        self.assertEqual(len(rows), RECORDS)
        order = [(actions.weapon_rank(row["weapon"]),
                  {"normal": 0, "style": 1, "art": 2}[row["category"]],
                  actions.STYLE_ORDER.get(row["style"], len(actions.STYLE_ORDER)),
                  row["index"]) for row in rows]
        self.assertEqual(order, sorted(order))
        trance = [row for row in rows if row["display"].startswith("Trance Slash")]
        self.assertTrue(trance)
        self.assertTrue(all(row["category"] == "art" for row in trance))

    def test_table_rebuild_keeps_every_committed_name(self):
        merged = {entry["key"]: entry for entry in actions.merged_move_table()}
        for entry in actions.load_move_table():
            with self.subTest(key=f"{entry['key']:016X}"):
                self.assertIn(entry["key"], merged)
                self.assertEqual(merged[entry["key"]]["en"], entry["en"])
                if entry["zh"]:
                    self.assertEqual(merged[entry["key"]]["zh"], entry["zh"])

    def test_catalog_and_exact_match_the_writers(self):
        self.assertEqual(actions.render_catalog(actions.catalog_rows()),
                         actions.CATALOG.read_text(encoding="utf-8"))
        self.assertEqual(actions.render_exact_table(actions.build_exact_table()),
                         actions.EXACT_TABLE.read_text(encoding="utf-8"))


@unittest.skipUnless(all(path.is_file() for path in
                         [actions.HUNTER_ART_TABLE, *actions.HUNTER_ART_GMD.values()]),
                     "extracted hunter-arts tables not present")
class HunterArts(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.rows = actions.art_rows()

    def test_every_art_has_names_and_a_weapon(self):
        self.assertEqual(len(self.rows), 178)
        for row in self.rows:
            with self.subTest(art=row["en"]):
                self.assertTrue(row["en"])
                self.assertTrue(row["zh"])
                self.assertIn(row["weapon"], actions.WEAPON_RANK)
                self.assertTrue(row["family"])

    def test_sorted_by_weapon_and_group(self):
        order = [(actions.weapon_rank(row["weapon"]), row["family"], row["tier"])
                 for row in self.rows]
        self.assertEqual(order, sorted(order))
        self.assertEqual(len({row["art_id"] for row in self.rows}), len(self.rows))

    def test_known_arts_map_to_their_weapons(self):
        by_name = {row["en"]: row for row in self.rows}
        self.assertEqual(by_name["Moonbreaker I"]["weapon"], "we00")
        self.assertEqual(by_name["Void Piercer III"]["weapon"], "we04")
        self.assertEqual(by_name["Sakura Slash II"]["weapon"], "we07")
        self.assertEqual(by_name["Ripper Shield I"]["weapon"], "we14")
        self.assertEqual(by_name["Absolute Evasion"]["weapon"], "common")

    def test_move_table_art_rows_use_the_official_base_name(self):
        bases = actions.hunter_art_bases()
        short_overrides = {"Wolf's Maw": "饿狼"}
        self.assertEqual(len(bases), len({row["family"] for row in self.rows}))
        for entry in actions.load_move_table():
            if entry["en"] in bases:
                expected = short_overrides.get(entry["en"], bases[entry["en"]])
                self.assertEqual(entry["zh"], expected, entry)


class MoveTable(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.entries = actions.load_move_table()
        cls.exact = actions.load_exact_table()

    def test_chinese_name_does_not_leak_across_weapons(self):
        rows = [
            {"weapon": "we07", "display": "Valor Counter", "official": {"sc": "刚气刃斩1"}},
            {"weapon": "we11", "display": "Valor Counter", "official": {"sc": "磨刀斩"}},
        ]
        self.assertEqual(actions.chinese_name(rows, "Valor Counter", rows, weapon="we07"),
                         "刚气刃斩1")
        self.assertEqual(actions.chinese_name(rows, "Valor Counter", rows, weapon="we11"),
                         "磨刀斩")

    def test_counts_and_zero_missing_chinese(self):
        self.assertEqual(len(self.entries), TOTAL_KEYS)
        self.assertEqual(sum(1 for entry in self.entries if entry["plain"]), PLAIN_KEYS)
        self.assertEqual(sum(1 for entry in self.entries if not entry["plain"]), SIGNATURE_KEYS)
        self.assertEqual([e for e in self.entries if not e["zh"]], [])
        self.assertEqual(len(self.exact), EXACT_COUNT)
        self.assertEqual([e for e in self.exact if not e["zh"]], [])

    def test_sorted_and_unique(self):
        keys = [entry["key"] for entry in self.entries]
        self.assertEqual(keys, sorted(keys))
        self.assertEqual(len(keys), len(set(keys)))
        cids = [entry["ctx_id"] for entry in self.exact]
        self.assertEqual(cids, sorted(cids))
        self.assertEqual(len(cids), len(set(cids)))

    def test_shipped_names_are_not_duplicated_as_plain(self):
        shipped = actions.shipped_names()
        self.assertFalse(any(entry["plain"] and entry["key"] in shipped
                             for entry in self.entries))

    def test_known_cross_weapon_names_come_from_the_original_table(self):
        by_key = {entry["key"]: entry for entry in self.entries}
        self.assertEqual(by_key[0xB9C1A6167D84F3DD]["zh"], "刚气刃斩1")
        self.assertEqual(by_key[0x9DC9551252F75439]["zh"], "一文字（武）")
        self.assertEqual(by_key[SPIRIT_RUSHING_SLASH_KEY]["en"], "Spirit Rushing Slash")

    def test_wolfs_maw_and_valor_recital_updates(self):
        by_key = {entry["key"]: entry for entry in self.entries}
        for key in (0x1868B722EAA9E437, 0x6954F78DABA829EC, 0x784CE44F6544FB28, 0x8D25C591147856EE):
            self.assertEqual((by_key[key]["en"], by_key[key]["zh"]), ("Wolf's Maw", "饿狼"))
        self.assertEqual((by_key[0xD3194B726BEC6A4A]["en"], by_key[0xD3194B726BEC6A4A]["zh"]),
                         ("Linking Slash", "衔接斩"))
        self.assertEqual(by_key[0xA581549882CE105D]["zh"], "袈裟斩")
        self.assertEqual(by_key[0x50409097C4094C84]["zh"], "强化袈裟斩")
        self.assertEqual(by_key[0xFB6FF0F40D3ECF86]["zh"], "连续上捞斩")
        self.assertEqual(by_key[0x353A9908B042DC84]["zh"], "强化连续上捞斩")
        self.assertEqual(by_key[0x203B684A506C823A]["zh"], "横扫斩")
        self.assertEqual(by_key[0x2434F9651BC3118B]["zh"], "强化横扫斩")
        for key in (0xBFD6E602EB1DE120, 0x644A7145987728F4):
            self.assertEqual((by_key[key]["plain"], by_key[key]["en"], by_key[key]["zh"]),
                             (False, "Valor Recital", "强演奏攻击"))
        by_tag = {entry["ctx_tag"]: entry for entry in self.exact}
        for tag in ("we12:1:38", "we12:1:39"):
            self.assertEqual((by_tag[tag]["plain"], by_tag[tag]["en"], by_tag[tag]["zh"]),
                             (False, "Valor Recital", "强演奏攻击"))
        for tag in ("we15:1:14", "we15:1:15", "we15:1:16", "we15:1:17"):
            self.assertEqual((by_tag[tag]["en"], by_tag[tag]["zh"]), ("Claw Dance", "猫爪乱舞"))
        self.assertEqual((by_tag["we13:1:33"]["en"], by_tag["we13:1:33"]["zh"]), ("Linking Slash", "衔接斩"))
        self.assertEqual(by_tag["we13:1:1"]["zh"], "袈裟斩")
        self.assertEqual(by_tag["we13:1:28"]["zh"], "强化连续上捞斩")
        self.assertEqual(by_tag["we13:1:13"]["zh"], "横扫斩")

    def test_generated_files_match_the_table(self):
        for path, text in moves.outputs().items():
            with self.subTest(path=path.name):
                self.assertEqual(path.read_bytes().decode("utf-8"), text)

    def test_both_scripts_read_the_table_the_same_way(self):
        ours = [(row["key"], row["plain"], row["en"], row["zh"]) for row in moves.load_source()]
        theirs = [(row["key"], row["plain"], row["en"], row["zh"]) for row in self.entries]
        self.assertEqual(ours, theirs)

    def test_move_names_is_the_only_name_table(self):
        for name in ("hunter_arts.tsv", "action_names_zh.tsv", "action_names_zh.json"):
            self.assertFalse((ROOT / "data" / name).exists(), name)
            self.assertFalse((moves.RUNTIME.parent / name).exists(), name)
        source = (ROOT / "scripts/dmgtext_moves.py").read_text(encoding="utf-8")
        self.assertNotIn("action_names_zh", source)
        self.assertEqual(moves.outputs()[moves.RUST],
                         moves.render_rust(moves.load_source(), moves.load_exact_source()))

    def test_rust_alias_delegates_to_the_single_generator(self):
        source = (ROOT / "scripts/dmgtext_actions.py").read_text(encoding="utf-8")
        self.assertNotIn("def render_rust_table", source)
        self.assertIn("dmgtext_moves.cmd_generate", source)

    def test_tsv_matches_the_builder(self):
        self.assertEqual(actions.render_move_table(self.entries),
                         actions.MOVE_TABLE.read_text(encoding="utf-8"))

    def test_action_catalog_file_is_sorted_by_weapon_and_category(self):
        lines = actions.CATALOG.read_text(encoding="utf-8").splitlines()
        rows = [line.split("\t") for line in lines[1:] if line]
        self.assertEqual(len(rows), 1026)
        category_rank = {"normal": 0, "style": 1, "art": 2}
        order = [(actions.weapon_rank(row[0]), category_rank[row[3]],
                  actions.STYLE_ORDER.get(row[4], len(actions.STYLE_ORDER)), int(row[6]))
                 for row in rows]
        self.assertEqual(order, sorted(order))


class GeneratedRust(unittest.TestCase):
    MOVE = re.compile(
        r'Move \{ key: 0x([0-9A-F]{16}), plain: (true|false), en: "((?:[^"\\]|\\.)*)", zh: "((?:[^"\\]|\\.)*)" \}')
    EXACT = re.compile(
        r'ExactMove \{ ctx_id: 0x([0-9A-F]{8}), name_idx: (\d+), plain: (true|false) \}')

    @classmethod
    def setUpClass(cls):
        cls.text = moves.RUST.read_text(encoding="utf-8")
        cls.entries = [(int(key, 16), plain == "true", en, zh) for key, plain, en, zh in cls.MOVE.findall(cls.text)]
        cls.exact = [(int(cid, 16), int(nidx), plain == "true") for cid, nidx, plain in cls.EXACT.findall(cls.text)]

    def test_entry_count(self):
        self.assertEqual(len(self.entries), TOTAL_KEYS)
        self.assertIn(f"pub static MOVES: [Move; {TOTAL_KEYS}]", self.text)
        self.assertEqual(len(self.exact), EXACT_COUNT)
        self.assertIn(f"pub static EXACT_MOVES: [ExactMove; {EXACT_COUNT}]", self.text)

    def test_entries_are_sorted_and_unique(self):
        keys = [key for key, _plain, _en, _zh in self.entries]
        self.assertEqual(keys, sorted(keys))
        self.assertEqual(len(keys), len(set(keys)))
        cids = [cid for cid, _nidx, _plain in self.exact]
        self.assertEqual(cids, sorted(cids))
        self.assertEqual(len(cids), len(set(cids)))

    def test_plain_flags(self):
        self.assertEqual(sum(1 for _key, plain, _en, _zh in self.entries if plain), PLAIN_KEYS)
        self.assertEqual(sum(1 for _key, plain, _en, _zh in self.entries if not plain), SIGNATURE_KEYS)

    def test_lookup_is_a_single_binary_search(self):
        source = (ROOT / "plugin/src/names.rs").read_text(encoding="utf-8")
        self.assertIn("MOVES\n        .binary_search_by_key(&key, |entry| entry.key)", source)
        self.assertIn("EXACT_MOVES.binary_search_by_key(&ctx_id, |entry| entry.ctx_id)", source)


if __name__ == "__main__":
    unittest.main()
