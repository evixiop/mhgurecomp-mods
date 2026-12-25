"""Offline verification for the favorite-quests Forge 2.0.0 plugin (MHGU 1.4.0).

Checks:
* Every hooked/called main+0x offset, prologue word, and key call-site instruction
  in ``plugin/src/game.rs`` matches ``extracted/mhgu_1.4.0/nso/main/memory.bin``;
* Every ``questData_*`` ID in ``extracted/`` matches the expected ``QuestKind``
  classification (Hub/Deviant/DlcEvent/Village supported; Arena/Test excluded);
* Every chS/chT character in ``plugin/src/ingame_text.rs`` exists in MHGU's native
  Chinese assets (so the game's built-in font renders them without missing glyphs);
* ``AGENTS.md §3`` / ``§4`` hard constraints: ``=2.0.0`` version pin, shared
  ``common/forge/build.rs``, no ``forge_patch_*`` / ``Patch``, no ``#[forge::entry]``,
  no ``unwrap/expect/panic``, no private ``plugin/target/``;
* Menu font subset (``build_menu_font.py --check``) covers all ImGui Chinese text
  and matches ``release/Favorite-Quests/``;
* Compiled ELF passes ``forge_loader_check.py`` (0 missing imports, declares 2.0.0
  + ``Favorite Quests``) and hook detours never touch ``s0-s15`` VFP argument regs;
* README menu keys / INI keys stay aligned with ``plugin/src/{text,config,lib}.rs``.
"""
from __future__ import annotations

import re
import struct
import subprocess
import sys
import unittest
from pathlib import Path

MOD = Path(__file__).resolve().parents[1]
REPO = MOD.parents[1]
SRC = MOD / "plugin" / "src"
for p in (str(REPO / "common"), str(REPO / "scripts" / "re")):
    if p not in sys.path:
        sys.path.insert(0, p)

import forge_loader_check as flc  # noqa: E402
from mhgu.paths import (  # noqa: E402
    FORGE_LOADER,
    MAIN_IMAGE,
    RECOMP_EXE,
    plugin_elf,
)

EXTRACTED_MHGU = MAIN_IMAGE.parents[2]

ELF = plugin_elf("favorite_quests")
NRO = MOD / "release/Favorite-Quests/romfs/nativeNX/plugins/favorite_quests.nro"
FONT_ASSET = MOD / "assets/favorite-quests-cjk.ttf"
FONT_RELEASE = MOD / "release/Favorite-Quests/romfs/nativeNX/favorite_quests/favorite-quests-cjk.ttf"
OFL_RELEASE = MOD / "release/Favorite-Quests/romfs/nativeNX/favorite_quests/OFL.txt"


def rust_consts(text: str) -> dict[str, int | tuple[int, ...]]:
    out: dict[str, int | tuple[int, ...]] = {}
    for name, body in re.findall(r"const\s+(\w+)\s*:\s*[^=]+=\s*([^;]+);", text):
        numbers = re.findall(r"0x[0-9A-Fa-f_]+|\b\d+\b", body)
        if not numbers:
            continue
        values = tuple(int(n.replace("_", ""), 0) for n in numbers)
        out[name] = values if body.strip().startswith("[") else values[0]
    return out


def code_only(text: str) -> str:
    return "\n".join(line.split("//", 1)[0] for line in text.splitlines())


def arm_bl_target(pc: int, word: int) -> int | None:
    """Decode unconditional ARM BL/B target address (main+offset)."""
    if (word & 0x0E00_0000) != 0x0A00_0000:
        return None
    imm = word & 0x00FF_FFFF
    if imm & 0x0080_0000:
        imm -= 0x0100_0000
    return (pc + 8 + (imm << 2)) & 0xFFFF_FFFF


def classify_quest_py(q: int) -> str:
    if q == 0 or q > 1_999_999:
        return "Unsupported"
    mil = q // 1_000_000
    grp = (q // 10_000) % 100
    if mil == 0 and grp in (1, 11):
        return "Hub"
    if mil == 0 and grp == 4:
        dev = (q // 100) % 100
        lv = q % 100
        return "Deviant" if (1 <= dev <= 18 and 1 <= lv <= 16) else "Unsupported"
    if mil == 0 and grp in (0, 3, 10, 13):
        return "Village"
    if mil == 1 and grp in (1, 11):
        return "DlcEvent"
    return "Unsupported"


class ImageEvidenceTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.consts = rust_consts((SRC / "game.rs").read_text(encoding="utf-8"))

    @unittest.skipUnless(MAIN_IMAGE.is_file(), "extracted/mhgu_1.4.0/nso/main/memory.bin missing")
    def test_hook_prologues_in_memory_bin(self):
        mem = MAIN_IMAGE.read_bytes()
        for fn_name in (
            "FN_UI_UPDATE",
            "FN_QLIST_FILL",
            "FN_QLIST_UPDATE",
            "FN_QLIST_DRAW",
            "FN_COUNTER_ACCEPT",
            "FN_QUEST_LOOKUP",
            "FN_QLIST_ENTER",
            "FN_UI_ROWS",
        ):
            off = self.consts[fn_name]
            expected = self.consts[f"{fn_name}_WORDS"]
            with self.subTest(fn=fn_name, off=hex(off)):
                got = struct.unpack_from("<II", mem, off)
                self.assertEqual(got, expected)

    @unittest.skipUnless(MAIN_IMAGE.is_file(), "extracted/mhgu_1.4.0/nso/main/memory.bin missing")
    def test_called_functions_and_call_sites(self):
        mem = MAIN_IMAGE.read_bytes()
        # Verified BL call sites in uUIQuestCounter / cUIOQuestListHelper / cUIOQuestList
        call_sites = (
            (0x781F18, self.consts["FN_QLIST_UPDATE"]),
            (0x782BB0, self.consts["FN_QLIST_DRAW"]),
            (0x54B860, self.consts["FN_QLIST_FILL"]),
            (0x54CA08, self.consts["FN_QLIST_FILL"]),
            (0x54C860, self.consts["FN_COUNTER_ACCEPT"]),
            (0x7824B0, self.consts["FN_UI_ROWS"]),
            (0x617098, self.consts["FN_UI_SETTEXT"]),
            (0x782268, self.consts["FN_QLIST_ENTER"]),
            (0x3BA4EC, self.consts["FN_DLC_LOAD_ARC"]),
            (0x54DD04, self.consts["FN_DLC_START"]),
            (0x54DDAC, self.consts["FN_DLC_TICK"]),
        )
        for site, target in call_sites:
            with self.subTest(site=hex(site), target=hex(target)):
                word = struct.unpack_from("<I", mem, site)[0]
                self.assertEqual(arm_bl_target(site, word), target)

        # Deviant ticket check (0x54c6c4) & deduction (0x784f8c) both check cd+7 == 0x11
        self.assertEqual(
            struct.unpack_from("<II", mem, 0x54C6C4),
            (0xE5D40007, 0xE3500011),  # ldrb r0, [r4, #7]; cmp r0, #0x11
        )
        self.assertEqual(
            struct.unpack_from("<II", mem, 0x784F8C),
            (0xE5D41007, 0xE3510011),  # ldrb r1, [r4, #7]; cmp r1, #0x11
        )
        # Category 0x13 (Prowler) exit-on-B directly returns to state 1 (UI_STATE_RANK)
        self.assertEqual(
            struct.unpack_from("<I", mem, 0x7826F4)[0],
            0xE3A00001,  # mov r0, #1
        )
        # uUIQuestCounter::init allocates & zeroes [dlc_mgr+0xfa8] (0x118000 = 160 * 0x1c00),
        # and uUIQuestCounter::fini frees it; FN_DLC_LOAD_ARC scans 0xa0 slots of stride 7<<10.
        self.assertEqual(arm_bl_target(0x781AB8, struct.unpack_from("<I", mem, 0x781AB8)[0]), 0x03E3F0)
        self.assertEqual(arm_bl_target(0x781B64, struct.unpack_from("<I", mem, 0x781B64)[0]), 0x03687C)
        self.assertEqual(struct.unpack_from("<I", mem, 0x03E578)[0], 0xE3A01946)  # mov r1, #0x118000
        self.assertEqual(struct.unpack_from("<I", mem, 0x03E588)[0], 0xE5840FA8)  # str r0, [r4, #0xfa8]
        self.assertEqual(struct.unpack_from("<I", mem, 0x03A2D0)[0], 0xE5950FA8)  # ldr r0, [r5, #0xfa8]
        self.assertEqual(struct.unpack_from("<I", mem, 0x03A354)[0], 0xE06B618B)  # rsb r6, fp, fp, lsl #3
        self.assertEqual(struct.unpack_from("<I", mem, 0x03A5E8)[0], 0xE35B00A0)  # cmp fp, #0xa0
        self.assertEqual(struct.unpack_from("<I", mem, 0x3DFA64)[0], 0xE5D01069)  # ldrb r1, [r0, #0x69]
        # cUIOQuestList::draw aborts the 8-row loop and hides remaining rows on first NULL cQuestData*
        self.assertEqual(
            struct.unpack_from("<III", mem, 0x617224),
            (0xE7908107, 0xE3580000, 0x0A00009E),  # ldr r8, [r0, r7, lsl #2]; cmp r8, #0; beq #0x6174ac
        )

    @unittest.skipUnless(
        (EXTRACTED_MHGU / "resources/assets").is_dir(),
        "extracted/mhgu_1.4.0/resources/assets missing",
    )
    def test_quest_classification_covers_all_game_quests(self):
        assets = EXTRACTED_MHGU / "resources/assets"
        counts = {"Hub": 0, "Deviant": 0, "DlcEvent": 0, "Village": 0, "Unsupported": 0}
        seen_ids = set()
        for p in assets.rglob("questData_*"):
            m = re.search(r"questData_(\d{7})", p.name)
            if not m:
                continue
            qid = int(m.group(1))
            if qid in seen_ids:
                continue
            seen_ids.add(qid)
            counts[classify_quest_py(qid)] += 1

        self.assertGreater(len(seen_ids), 1500)
        self.assertGreater(counts["Hub"], 500)
        self.assertGreater(counts["Village"], 300)
        self.assertGreater(counts["Deviant"], 100)
        # Sanity check individual representative quests
        self.assertEqual(classify_quest_py(10101), "Hub")
        self.assertEqual(classify_quest_py(1110101), "DlcEvent")
        self.assertEqual(classify_quest_py(1011401), "DlcEvent")
        self.assertEqual(classify_quest_py(41816), "Deviant")
        self.assertEqual(classify_quest_py(101), "Village")
        self.assertEqual(classify_quest_py(100101), "Village")
        self.assertEqual(classify_quest_py(20001), "Unsupported")     # Arena
        self.assertEqual(classify_quest_py(1020001), "Unsupported")   # Challenge DLC
        self.assertEqual(classify_quest_py(90101), "Unsupported")     # Internal test

    @unittest.skipUnless(
        (EXTRACTED_MHGU / "resources/assets/chS").is_dir()
        and (EXTRACTED_MHGU / "resources/assets/chT").is_dir(),
        "extracted Chinese assets missing",
    )
    def test_ingame_chinese_chars_exist_in_game_assets(self):
        src = (SRC / "ingame_text.rs").read_text(encoding="utf-8")
        for tag, subdir in (("CHS", "chS"), ("CHT", "chT")):
            chars = set()
            for m in re.finditer(rf"const\s+\w+_{tag}\s*:[^=]+=\s*[bc]?\"([^\"]+)\"", src):
                raw = m.group(1).replace("\\0", "")
                for ch in raw:
                    if ord(ch) > 127:
                        chars.add(ch)
            self.assertGreater(len(chars), 5, f"expected CJK chars for {tag}")
            blob = b""
            for path in (EXTRACTED_MHGU / "resources/assets" / subdir).rglob("*.rGUIMessage"):
                blob += path.read_bytes()
                if all(ch.encode("utf-8") in blob for ch in chars):
                    break
            missing = sorted(ch for ch in chars if ch.encode("utf-8") not in blob)
            self.assertEqual(missing, [], f"{subdir} missing glyphs: {missing}")


class PluginRulesTests(unittest.TestCase):
    def test_cargo_manifest_and_shared_toolchain(self):
        cargo = (MOD / "plugin/Cargo.toml").read_text(encoding="utf-8")
        self.assertIn('build = "../../../common/forge/build.rs"', cargo)
        self.assertRegex(cargo, r'mhgu-forge\s*=\s*\{[^}]*version\s*=\s*"=2\.0\.0"')
        # No private toolchain copies or private target/
        for forbidden in (
            MOD / "plugin/target",
            MOD / "plugin/.cargo",
            MOD / "plugin/build.rs",
            MOD / "plugin/rust-toolchain.toml",
            MOD / "plugin/armv7a-none-eabi.json",
            MOD / "plugin/switch32.ld",
        ):
            self.assertFalse(forbidden.exists(), f"forbidden path exists: {forbidden}")

    def test_no_forbidden_apis_or_panics(self):
        all_code = {p.name: code_only(p.read_text(encoding="utf-8")) for p in sorted(SRC.glob("*.rs"))}
        for name, code in all_code.items():
            with self.subTest(file=name):
                self.assertNotIn("forge_patch_create", code)
                self.assertNotIn("forge::patch::Patch", code)
                self.assertNotIn("#[forge::entry]", code)
                self.assertNotIn("#[forge::plugin]", code)
                self.assertNotIn(".unwrap()", code)
                self.assertNotIn(".expect(", code)
                self.assertNotIn("panic!(", code)
                self.assertNotIn("assert!(", code)
                self.assertNotIn("assert_eq!(", code)

        lib = all_code["lib.rs"]
        self.assertIn('plugin_init::on_load(params, "Favorite Quests")', lib)
        self.assertIn("let _ = forge::log::init();", lib)
        # savedata mount/unmount paired via RAII Drop in config.rs
        cfg = all_code["config.rs"]
        self.assertEqual(cfg.count("savedata::mount()"), 1)
        self.assertEqual(cfg.count("savedata::unmount()"), 1)
        self.assertIn("impl Drop for Mount", cfg)

    def test_release_artifacts_present(self):
        self.assertTrue(NRO.is_file(), f"missing {NRO}")
        self.assertGreater(NRO.stat().st_size, 1024)
        self.assertTrue(FONT_ASSET.is_file())
        self.assertTrue(FONT_RELEASE.is_file())
        self.assertTrue(OFL_RELEASE.is_file())
        self.assertEqual(FONT_ASSET.read_bytes(), FONT_RELEASE.read_bytes())

    def test_forge_loader_symbols_and_metadata(self):
        self.assertTrue(ELF.is_file(), f"missing built ELF: {ELF}")
        loader = FORGE_LOADER if FORGE_LOADER.is_file() else RECOMP_EXE
        if not loader.is_file():
            self.skipTest("no local Forge loader or mhgurecomp.exe found")
        proc = subprocess.run(
            [sys.executable, str(REPO / "scripts/re/forge_loader_check.py"), "--plugin", str(ELF)],
            capture_output=True,
            text=True,
            encoding="utf-8",
            check=False,
        )
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
        self.assertIn("required_version: 2.0.0", proc.stdout)
        self.assertIn("name='Favorite Quests'", proc.stdout)

    def test_detours_do_not_clobber_vfp_arg_regs(self):
        self.assertTrue(ELF.is_file(), f"missing built ELF: {ELF}")
        try:
            import capstone
        except ImportError:
            self.skipTest("capstone not installed")

        b = ELF.read_bytes()
        (e_shoff,) = struct.unpack_from("<I", b, 32)
        e_shentsize, e_shnum, e_shstrndx = struct.unpack_from("<HHH", b, 46)
        shs = [struct.unpack_from("<IIIIIIIIII", b, e_shoff + i * e_shentsize) for i in range(e_shnum)]
        shstr_off = shs[e_shstrndx][4]

        def shname(i: int) -> str:
            off = shstr_off + shs[i][0]
            return b[off : b.index(0, off)].decode("ascii", "replace")

        by_name = {shname(i): shs[i] for i in range(e_shnum)}
        text = by_name[".text"]
        symtab = by_name.get(".symtab")
        strtab = by_name.get(".strtab")
        if not symtab or not strtab:
            self.skipTest("ELF has no .symtab")

        cs = capstone.Cs(capstone.CS_ARCH_ARM, capstone.CS_MODE_ARM)
        checked = 0
        arg_reg_re = re.compile(r"\b(?:s(?:[0-9]|1[0-5])|d[0-7]|q[0-3])\b")
        for off in range(symtab[4], symtab[4] + symtab[5], 16):
            st_name, st_value, st_size, *_ = struct.unpack_from("<IIIBBH", b, off)
            if not st_name or st_size == 0:
                continue
            s0 = strtab[4] + st_name
            name = b[s0 : b.index(0, s0)].decode("ascii", "replace")
            if "detour_" not in name:
                continue
            checked += 1
            foff = text[4] + (st_value - text[3])
            for p in range(0, st_size, 4):
                ins = list(cs.disasm(b[foff + p : foff + p + 4], st_value + p))
                if ins and ins[0].mnemonic.startswith("v"):
                    self.assertIsNone(
                        arg_reg_re.search(ins[0].op_str),
                        f"{name} touches VFP arg reg: {ins[0].mnemonic} {ins[0].op_str}",
                    )
        self.assertGreaterEqual(checked, 6)


class MenuFontAndTextTests(unittest.TestCase):
    def test_build_menu_font_check(self):
        proc = subprocess.run(
            [sys.executable, "-B", str(MOD / "scripts/build_menu_font.py"), "--check"],
            capture_output=True,
            text=True,
            encoding="utf-8",
            check=False,
        )
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)

    def test_text_tables_parallel_and_ids_match(self):
        src = (SRC / "text.rs").read_text(encoding="utf-8")
        en_block = src.split("const TEXT_EN: Text = Text {", 1)[1].split("};", 1)[0]
        zh_block = src.split("const TEXT_ZH: Text = Text {", 1)[1].split("};", 1)[0]
        en_fields = re.findall(r"^\s*(\w+)\s*:", en_block, re.M)
        zh_fields = re.findall(r"^\s*(\w+)\s*:", zh_block, re.M)
        self.assertEqual(en_fields, zh_fields)
        self.assertGreaterEqual(len(en_fields), 20)
        en_ids = re.findall(r"##fq_\w+", en_block)
        zh_ids = re.findall(r"##fq_\w+", zh_block)
        self.assertEqual(en_ids, zh_ids)

    def test_ingame_guide_labels_all_recognized(self):
        src = (SRC / "ingame_text.rs").read_text(encoding="utf-8")
        guide_consts = re.findall(r"const\s+(GUIDE_\w+)\s*:", src)
        fn_body = src.split("pub fn is_our_guide_label", 1)[1]
        for name in guide_consts:
            with self.subTest(const=name):
                self.assertIn(name, fn_body)

    def test_readme_documents_all_ini_keys(self):
        readme = (MOD / "README.md").read_text(encoding="utf-8")
        cfg = (SRC / "config.rs").read_text(encoding="utf-8")
        for key in ("enabled", "default_open", "sort_mode", "allow_village", "hide_locked", "language", "quests"):
            self.assertIn(f"`{key}`", readme)
            self.assertIn(f'"{key}"', cfg)


class StoreAndIniBehaviorTests(unittest.TestCase):
    """Verify QuestStore / INI invariants match store.rs & config.rs."""

    def test_store_constants_and_limits(self):
        consts = rust_consts((SRC / "store.rs").read_text(encoding="utf-8"))
        self.assertEqual(consts["MAX_FAVORITES"], 64)
        self.assertEqual(consts["MAX_HISTORY"], 128)
        self.assertEqual(consts["TITLE_CAP"], 64)
        self.assertEqual(consts["SORT_MANUAL"], 0)
        self.assertEqual(consts["SORT_BY_COUNT"], 1)

    def test_stable_sort_and_filtering_semantics(self):
        # Mirror collect_visible(sort_mode, allow_village, hide_locked, is_unlocked)
        favs = [10101, 101, 41816, 1011401, 10701]
        counts = {10101: 3, 101: 10, 41816: 3, 1011401: 0, 10701: 7}
        unlocked = {10101, 101, 10701}  # 41816 locked; 1011401 DLC ignores lock

        def collect(sort_by_count: bool, allow_village: bool, hide_locked: bool):
            out = []
            for q in favs:
                k = classify_quest_py(q)
                if k == "Unsupported":
                    continue
                if k == "Village" and not allow_village:
                    continue
                if hide_locked and k != "DlcEvent" and q not in unlocked:
                    continue
                out.append(q)
            if sort_by_count:
                # Stable insertion sort descending by count (ties preserve manual order)
                for a in range(1, len(out)):
                    key_q = out[a]
                    key_c = counts.get(key_q, 0)
                    b = a
                    while b > 0 and counts.get(out[b - 1], 0) < key_c:
                        out[b] = out[b - 1]
                        b -= 1
                    out[b] = key_q
            return out

        self.assertEqual(collect(False, True, True), [10101, 101, 1011401, 10701])
        self.assertEqual(collect(False, False, True), [10101, 1011401, 10701])
        self.assertEqual(collect(False, True, False), [10101, 101, 41816, 1011401, 10701])
        # Ties (10101 and 41816 both have count 3) keep manual order 10101 before 41816
        self.assertEqual(collect(True, True, False), [101, 10701, 10101, 41816, 1011401])

    def test_dlc_constants_and_dense_compaction_semantics(self):
        game_consts = rust_consts((SRC / "game.rs").read_text(encoding="utf-8"))
        self.assertEqual(game_consts["DLC_EVENT_SLOTS"], 0xA0)
        self.assertEqual(game_consts["DLC_EVENT_STRIDE"], 0x1C00)
        self.assertEqual(game_consts["DLC_LOADER_BUSY"], 0x68)
        self.assertEqual(game_consts["DLC_LOADER_ERR"], 0x69)

        # Mirror hooks.rs dense slot packing: unresolved/loading entries must never leave a NULL hole
        # in cd+0x38[0..8], because cUIOQuestList::draw (main+0x617228) hides all rows after first NULL.
        def pack_page(page_qids: list[int], resolved: dict[int, int]) -> tuple[list[int], list[int]]:
            ids = [0] * 8
            ptrs = [0] * 8
            out_slot = 0
            for q in page_qids[:8]:
                rq = resolved.get(q, 0)
                if rq != 0:
                    ids[out_slot] = q
                    ptrs[out_slot] = rq
                    out_slot += 1
            return ids[:out_slot], ptrs[:out_slot]

        ids, ptrs = pack_page([10101, 1011401, 10701, 1110101, 41616], {10101: 0x1000, 10701: 0x2000, 41616: 0x3000})
        self.assertEqual(ids, [10101, 10701, 41616])
        self.assertTrue(all(p != 0 for p in ptrs))

        # Mirror hooks.rs DLC ready filtering: even when hide_locked=False, uninstalled DLC quests
        # are filtered out once dlc_ready=True so pagination and row counts stay hole-free.
        favs = [10101, 1011401, 1011402, 41616]
        installed_dlc = {1011401}

        def filter_visible(dlc_ready: bool) -> list[int]:
            return [
                q
                for q in favs
                if classify_quest_py(q) != "DlcEvent" or (not dlc_ready) or (q in installed_dlc)
            ]

        self.assertEqual(filter_visible(False), [10101, 1011401, 1011402, 41616])
        self.assertEqual(filter_visible(True), [10101, 1011401, 41616])

        # Verify hooks.rs checks slot contents (not raw pointer != 0) and resets DLC_STATE across sessions.
        hooks_code = code_only((SRC / "hooks.rs").read_text(encoding="utf-8"))
        self.assertIn("dlc_list_has_entries()", hooks_code)
        self.assertIn("dlc_buf_contains(", hooks_code)
        self.assertIn("dlc_loader_can_start()", hooks_code)
        self.assertIn("swap_favorites(", hooks_code)
        self.assertIn("UI_STATE_DLC_LOAD", hooks_code)
        self.assertNotIn("dlc_list_ready()", hooks_code)


if __name__ == "__main__":
    unittest.main()
