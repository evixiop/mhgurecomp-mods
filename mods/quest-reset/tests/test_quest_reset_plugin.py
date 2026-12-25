"""Offline checks for the quest-reset Forge 2.0.0 plugin (plugin/src).

The plugin replaces the text cheats; these tests keep the two in lock step and
guard the rules in AGENTS.md §3:

* every address / instruction word in ``game.rs`` equals the one in
  ``scripts/build_quest_reset.py`` and the 1.4.0 ``memory.bin``;
* main's code is only changed through ``forge_hook_create`` - no raw store into
  ``.text`` and no ``forge_patch_*`` (ignored by MHGURecomp on non-entry/PLT code);
* no ``forge::entry`` (it ``expect``s ``log::init``), no ``unwrap/expect/panic``;
* the dependency stays pinned to ``=2.0.0`` and exports ``PluginInitParams.name``;
* compiled ELF has no VFP/NEON in hook paths, declares 2.0.0 + "Quest Reset",
  has all imports in Forge 2.0.0 (``mhgurecomp.exe`` + ``sdk``), and passes
  Unicorn end-to-end replay for both hooks;
* the shipped NRO is the freshly built one and ``release/`` carries no cheats.
"""

import re
import struct
import sys
import unittest
from pathlib import Path

MOD = Path(__file__).resolve().parents[1]
REPO = MOD.parents[1]
SRC = MOD / "plugin" / "src"
for p in (str(MOD / "scripts"), str(REPO / "common"), str(REPO / "scripts" / "re")):
    if p not in sys.path:
        sys.path.insert(0, p)

import build_quest_reset as quest  # noqa: E402
import forge_loader_check as flc  # noqa: E402
from mhgu.image import section as main_section  # noqa: E402
from mhgu.paths import FORGE_LOADER, MAIN_IMAGE, RECOMP_EXE, plugin_elf  # noqa: E402

ELF = plugin_elf("quest_reset")


def rust_consts(text):
    """``pub const NAME: u32 = 0x0188_AE38;`` -> {NAME: value}; arrays -> tuples."""
    out = {}
    for name, body in re.findall(r"const\s+(\w+)\s*:\s*[^=]+=\s*([^;]+);", text):
        numbers = re.findall(r"0x[0-9A-Fa-f_]+|\b\d+\b", body)
        if not numbers:
            continue
        values = tuple(int(n.replace("_", ""), 0) for n in numbers)
        out[name] = values if body.strip().startswith("[") else values[0]
    return out


def sources():
    return {path.name: path.read_text(encoding="utf-8") for path in sorted(SRC.glob("*.rs"))}


def code_only(text):
    """Drop line comments so that documentation does not trip the checks."""
    return "\n".join(line.split("//", 1)[0] for line in text.splitlines())


class ConstantTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.consts = rust_consts((SRC / "game.rs").read_text(encoding="utf-8"))

    def test_addresses_match_the_cheat_builder(self):
        for name in ("QUEST", "DEPART", "FLOW", "TIMER_HOLDER", "STAGE2_OBJECT",
                     "HOOK_A", "HOOK_A_WORD", "HOOK_B", "HOOK_B_WORD", "ARM_NOP", "COMMIT"):
            with self.subTest(name):
                self.assertEqual(self.consts[name], getattr(quest, name))

    def test_commit_words_match_the_cheat_builder(self):
        self.assertEqual(self.consts["COMMIT_WORDS"], quest.COMMIT_WORDS)
        text = (SRC / "game.rs").read_text(encoding="utf-8")
        self.assertRegex(text, r"COMMIT_PATCH: \[u32; 3\] = \[0xE3A0_0000, 0xE12F_FF1E, ARM_NOP\]")
        self.assertEqual(quest.COMMIT_PATCH, (0xE3A00000, 0xE12FFF1E, quest.ARM_NOP))

    @unittest.skipUnless(MAIN_IMAGE.is_file(), "extracted/mhgu_1.4.0/nso/main/memory.bin missing")
    def test_hook_evidence_in_memory_bin(self):
        mem = MAIN_IMAGE.read_bytes()
        for off, word in (
            (self.consts["HOOK_A"], self.consts["HOOK_A_WORD"]),
            (self.consts["HOOK_MID_LDR"], self.consts["HOOK_MID_LDR_WORD"]),
            (self.consts["HOOK_MID_SLOT2"], self.consts["HOOK_MID_SLOT2_WORD"]),
            (self.consts["HOOK_B"], self.consts["HOOK_B_WORD"]),
            (self.consts["COMMIT"], self.consts["COMMIT_WORDS"][0]),
            (self.consts["COMMIT"] + 4, self.consts["COMMIT_WORDS"][1]),
            (self.consts["COMMIT"] + 8, self.consts["COMMIT_WORDS"][2]),
        ):
            self.assertEqual(struct.unpack_from("<I", mem, off)[0], word, hex(off))
        # Verify no branch inside enclosing function 0x38B904..0x38BCB8 jumps into 0x38BB20..0x38BB30
        for off in range(0x38B904, 0x38BCB8, 4):
            w = struct.unpack_from("<I", mem, off)[0]
            if ((w >> 25) & 7) == 5:
                imm = w & 0x00FF_FFFF
                if imm & 0x80_0000:
                    imm -= 0x100_0000
                tgt = off + 8 + (imm << 2)
                self.assertFalse(0x38BB20 <= tgt <= 0x38BB30, f"branch at {off:#x} -> {tgt:#x}")
        # Verify PLT GOT address math: 0x13F0DBC + 0x400000 + 0x47000 + 0x7C4 == COMMIT_GOT
        self.assertEqual(0x13F0DBC + 0x400000 + 0x47000 + 0x7C4, self.consts["COMMIT_GOT"])

    @unittest.skipUnless(MAIN_IMAGE.is_file(), "extracted/mhgu_1.4.0/nso/main/memory.bin missing")
    def test_dlc_evidence_in_memory_bin(self):
        mem = MAIN_IMAGE.read_bytes()

        def u32(off: int) -> int:
            return struct.unpack_from("<I", mem, off)[0]

        def i32(off: int) -> int:
            return struct.unpack_from("<i", mem, off)[0]

        def resolve_got(ldr_pc: int, ldr_got: int, disp: int) -> int:
            got = ldr_got + 8 + i32(ldr_pc + 8 + disp)
            return u32(got)

        # Verify DLC helper function prologues verified at forge_onInit
        for fn_key, words_key in (
            ("FN_DLC_CREATE_ARC", "FN_DLC_CREATE_ARC_WORDS"),
            ("FN_RES_RELEASE", "FN_RES_RELEASE_WORDS"),
        ):
            off = self.consts[fn_key]
            w0, w1 = self.consts[words_key]
            self.assertEqual((u32(off), u32(off + 4)), (w0, w1), fn_key)

        # Verify FN_DLC_CLEAR (0x3AE60) zeroes DLC_FIX_BUF[0..8] and DLC_CHL_BUF[0..8]
        clear_words = (
            0xE59F0020, 0xE3A01000, 0xE79F0000, 0xE5801000, 0xE5801004,
            0xE59F0010, 0xE79F0000, 0xE5801000, 0xE5801004, 0xE12FFF1E,
        )
        self.assertEqual(struct.unpack_from("<10I", mem, 0x3AE60), clear_words)
        self.assertEqual(resolve_got(0x3AE60, 0x3AE68, 0x20), self.consts["DLC_FIX_BUF"])
        self.assertEqual(resolve_got(0x3AE74, 0x3AE78, 0x10), self.consts["DLC_CHL_BUF"])

        # Verify FN_DLC_CREATE_ARC (0x3AE90) reads DLC_FIX_BUF
        self.assertEqual(resolve_got(0x3AE98, 0x3AEA0, 0x158), self.consts["DLC_FIX_BUF"])
        self.assertEqual(resolve_got(0x3AF34, 0x3AF40, 0xD0), self.consts["DLC_FIX_BUF"])

        # Verify sQuestSelector::clear_dlc (0x3B6290) touches Q_DLC_ARC (0xD96C) & calls FN_DLC_CLEAR
        self.assertEqual(
            struct.unpack_from("<4I", mem, 0x3B6290),
            (0xE92D4830, 0xE1A04000, 0xE30D096C, 0xE1A05004),
        )
        self.assertEqual(resolve_got(0x3B62B8, 0x3B62BC, 0x14), self.consts["G_DLC_MGR"])
        # BL 0x3AE60 at 0x3B62C4 and BL 0x887660 at 0x3B62AC
        for call_site, target in ((0x3B62AC, self.consts["FN_RES_RELEASE"]), (0x3B62C4, 0x3AE60)):
            w = u32(call_site)
            self.assertEqual(w >> 24, 0xEB, hex(call_site))
            imm = w & 0x00FF_FFFF
            if imm & 0x80_0000:
                imm -= 0x100_0000
            self.assertEqual(call_site + 8 + (imm << 2), target, hex(call_site))

        # Verify QuestLoader State 3 DLC (0x72D8) & Arena/Challenge State 3 (0x8CFC) & accept (0x3BA0EC) call FN_DLC_CREATE_ARC
        self.assertEqual(resolve_got(0x72D8, 0x72DC, 0xD8C), self.consts["G_DLC_MGR"])
        self.assertEqual(resolve_got(0x3BA0E0, 0x3BA0E4, 0x14), self.consts["G_DLC_MGR"])
        for call_site in (0x72E4, 0x8D08, 0x3BA0EC):
            w = u32(call_site)
            self.assertEqual(w >> 24, 0xEB, hex(call_site))
            imm = w & 0x00FF_FFFF
            if imm & 0x80_0000:
                imm -= 0x100_0000
            self.assertEqual(call_site + 8 + (imm << 2), self.consts["FN_DLC_CREATE_ARC"], hex(call_site))

        # Verify static buffer / global locations live in data/bss
        for name in ("G_DLC_MGR", "DLC_FIX_BUF", "DLC_CHL_BUF"):
            self.assertIn(main_section(self.consts[name]), ("data", "bss"), name)
        self.assertEqual(self.consts["Q_DLC_ARC"], 0xD96C)
        self.assertEqual(self.consts["ARC_MAGIC"], 0x00435241)
        self.assertEqual(self.consts["DLC_FIX_MAX_SIZE"], 0x1BF8)

    def test_state_values_match_the_cheat(self):
        consts = rust_consts((SRC / "reset.rs").read_text(encoding="utf-8"))
        self.assertEqual(consts["WAIT"], 0x258)
        expected = {"Q_ID": 0xD68, "Q_STEP": 0xD65, "Q_STATE": 0x1E0, "D_PHASE": 0x4C,
                    "D_50": 0x50, "D_51": 0x51, "D_A4": 0xA4, "D_COUNTDOWN": 0xD0, "D_QUEST_ID": 0xE0,
                    "S_END_STEP": 0x06, "S_SUBSTEP": 0x07, "S_TIMER": 0xBC, "S_MODE": 0xC4}
        for name, value in expected.items():
            with self.subTest(name):
                self.assertEqual(consts[name], value)
        self.assertEqual(self.consts["SCENE_LEN"], 0xC8)

    @unittest.skipUnless(MAIN_IMAGE.is_file(), "extracted/mhgu_1.4.0/nso/main/memory.bin missing")
    def test_post_clear_evidence_in_memory_bin(self):
        mem = MAIN_IMAGE.read_bytes()

        def u32(off: int) -> int:
            return struct.unpack_from("<I", mem, off)[0]

        # cQuestScene::update (S_MODE at +0xC4)
        self.assertEqual(u32(0x69FAD0), 0xE59400C4)
        # cQuestScene::end_flow (S_END_STEP at +0x06 = bits 16..23 of +0x04)
        self.assertEqual((u32(0x6A11D4), u32(0x6A11D8)), (0xE5940004, 0xE7E71850))
        # cQuestScene::end_flow (S_TIMER signed i32 at +0xBC decremented while >= 0)
        self.assertEqual(u32(0x6A1268), 0xE59400BC)
        self.assertEqual(struct.unpack_from("<3I", mem, 0x6A1274), (0xE3500000, 0xA2400001, 0xA58400BC))
        # cQuestScene::end_substep (S_SUBSTEP at +0x07 = bits 24..31 of +0x04)
        self.assertEqual((u32(0x6A16CC), u32(0x6A16D0)), (0xE5940004, 0xE1A01C20))
        # sQuest::end_kind (0x3AE21C) and lookup table (0x162A800) for D_50 in 3..=9
        self.assertEqual(
            struct.unpack_from("<6I", mem, 0x3AE21C),
            (0xE5D00050, 0xE2400003, 0xE6EF1070, 0xE3510006, 0x83A00000, 0x812FFF1E),
        )
        self.assertEqual(struct.unpack_from("<7i", mem, 0x162A800), (1, 1, -1, -1, 1, 2, 2))
        # D_A4 cleared to 0 immediately before entering sQuestResult
        self.assertEqual(u32(0x39E188), 0xE58400A4)
        # sQuestResult state 1 (0x384FB0): D_50 == 6 -> restore items & skip rewards
        self.assertEqual(struct.unpack_from("<3I", mem, 0x384FB0), (0xE5D00050, 0xE3500006, 0x0A000010))
        # sQuestResult state 7 (0x385A68): D_50 == 6 -> jump to state 16
        self.assertEqual(
            struct.unpack_from("<5I", mem, 0x385A68),
            (0xE5D00050, 0xE3500006, 0x1A000004, 0xE3A00010, 0xE584003C),
        )
        # sQuestResult state 16 (0x38B914): D_50 == 6 -> skip clear commits, branch to 0x38BB10
        self.assertEqual(
            struct.unpack_from("<5I", mem, 0x38B914),
            (0xE5D01050, 0xE3510006, 0x1A000001, 0xEB06FDEB, 0xEA000079),
        )
        # Normal abandon writes 2 to **flow + 0x1B88 (0x3A945C)
        self.assertEqual((u32(0x3A945C), u32(0x3A9460)), (0xE3011B88, 0xE3A02002))


class SafetyTests(unittest.TestCase):
    def test_code_is_only_changed_through_forge_hooks(self):
        game = code_only((SRC / "game.rs").read_text(encoding="utf-8"))
        self.assertNotIn("fn code(", game)
        for name, text in sources().items():
            body = code_only(text)
            with self.subTest(name):
                for forbidden in ("forge_patch_", "forge::patch", "Patch::"):
                    self.assertNotIn(forbidden, body)
                for symbol in ("HOOK_A", "HOOK_B", "game::COMMIT"):
                    for line in body.splitlines():
                        if symbol in line and re.search(r"\bw(8|16|32)\s*\(", line):
                            self.fail(f"{name}: raw store to {symbol}: {line.strip()}")
        code = code_only((SRC / "code.rs").read_text(encoding="utf-8"))
        self.assertIn("forge_hook_create", code)
        self.assertNotRegex(code, r"write_volatile|\bw(8|16|32)\s*\(")

    def test_no_panicking_paths(self):
        checked = dict(sources())
        for shared_name in ("menu_font.rs", "plugin_init.rs", "slider.rs"):
            p = REPO / "common" / "forge" / shared_name
            checked[shared_name] = p.read_text(encoding="utf-8")
        self.assertIn("text.rs", checked)
        for name, text in checked.items():
            body = code_only(text)
            with self.subTest(name):
                self.assertNotRegex(body, r"\.unwrap\(\)|\.expect\(|panic!|assert!|unreachable!")
        self.assertNotIn("forge::entry", code_only((SRC / "lib.rs").read_text(encoding="utf-8")))

    def test_commands_refuse_while_locked(self):
        reset = code_only((SRC / "reset.rs").read_text(encoding="utf-8"))
        for name in ("try_restart", "try_hub"):
            with self.subTest(name):
                body = re.search(r"fn %s\([^)]*\) -> u8 \{(.*?)\n\}" % name, reset, re.S)
                self.assertIsNotNone(body)
                self.assertIn("if held() {", body.group(1))
        hub = re.search(r"fn try_hub\([^)]*\) -> u8 \{(.*?)\n\}", reset, re.S).group(1)
        self.assertIn("hold();", hub)

    def test_allow_after_clear_disabled_by_default(self):
        lib = code_only((SRC / "lib.rs").read_text(encoding="utf-8"))
        reset = code_only((SRC / "reset.rs").read_text(encoding="utf-8"))
        text = (SRC / "text.rs").read_text(encoding="utf-8")
        self.assertIn('("allow_after_clear", 0)', lib)
        self.assertIn("static ALLOW_AFTER_CLEAR: AtomicBool = AtomicBool::new(false);", lib)
        self.assertEqual(text.count("###quest_reset_after_clear\""), 2)
        self.assertIn("reset::restart(ALLOW_AFTER_CLEAR.load(Relaxed));", lib)
        self.assertIn("reset::hub(ALLOW_AFTER_CLEAR.load(Relaxed));", lib)
        finish = re.search(r"fn finish\(status: u8\) \{(.*?)\n\}", reset, re.S).group(1)
        self.assertIn("POST_CLEAR.store(false, Relaxed);", finish)

    def test_master_switch_gates_commands_and_no_save(self):
        lib = code_only((SRC / "lib.rs").read_text(encoding="utf-8"))
        self.assertIn('("enabled", 1)', lib)
        self.assertIn('"enabled" => ENABLED.store(value != 0, Relaxed)', lib)
        self.assertIn('("enabled", ENABLED.load(Relaxed) as i32)', lib)
        text = (SRC / "text.rs").read_text(encoding="utf-8")
        self.assertEqual(text.count("###quest_reset_enabled\""), 2)
        self.assertIn("imgui::checkbox(t.enabled, &mut enabled)", lib)
        tick = re.search(r"fn tick\(\) \{(.*?)\n\}", lib, re.S).group(1)
        self.assertIn("code::commit(enabled && NO_SAVE.load(Relaxed));", tick)
        self.assertRegex(tick, r"if !enabled \{\s*command = NONE;\s*\}")
        self.assertIn("if enabled && CHORDS.load(Relaxed) {", tick)
        self.assertNotRegex(tick.split("reset::tick", 1)[0], r"if !enabled \{\s*return")

    def test_custom_hotkey_slots_and_defaults(self):
        lib = code_only((SRC / "lib.rs").read_text(encoding="utf-8"))
        consts = rust_consts(lib)
        # 默认组合键仍与原版一致: L+R+Right (6,7,14) 与 ZL+ZR+Right (8,9,14)
        self.assertEqual(consts["BUTTON_MAX"], 15)
        self.assertEqual(consts["DEFAULT_RESTART_KEYS"], (6, 7, 14))
        self.assertEqual(consts["DEFAULT_HUB_KEYS"], (8, 9, 14))
        # 全设为 -1(mask == 0) 绝不触发; 改键当帧只同步不触发; 面板使用共享 slider 与恢复默认按钮
        self.assertIn("chord != 0 && keys & chord == chord && last & chord != chord", lib)
        self.assertIn("LAST_CHORDS.swap(sig, Relaxed) != sig", lib)
        self.assertIn('#[path = "../../../../common/forge/slider.rs"]', lib)
        self.assertIn("slider::int(label, &mut current, -1, BUTTON_MAX)", lib)
        self.assertIn("imgui::tree_node(t.custom_chords)", lib)
        self.assertIn("reset_default_chords()", lib)
        # 16 个按钮枚举完整覆盖 0..=15
        btn_body = lib.split("fn button(", 1)[1].split("\n}", 1)[0]
        self.assertEqual([int(n) for n in re.findall(r"(\d+)\s*=>\s*Button::", btn_body)], list(range(16)))

    def test_exports_own_load_and_init(self):
        lib = (SRC / "lib.rs").read_text(encoding="utf-8")
        self.assertIn("fn forge_onLoad", lib)
        self.assertIn("plugin_init::on_load", lib)
        self.assertIn("fn forge_onInit", lib)
        self.assertIn("let _ = forge::log::init();", lib)
        self.assertIn("game::init_dlc_helpers()", lib)

    def test_dlc_preserve_and_restore_wiring(self):
        game = code_only((SRC / "game.rs").read_text(encoding="utf-8"))
        reset = code_only((SRC / "reset.rs").read_text(encoding="utf-8"))
        self.assertIn("(quest_id / 1_000_000) % 10 == 1", game)
        restart = re.search(r"fn try_restart\([^)]*\) -> u8 \{(.*?)\n\}", reset, re.S).group(1)
        self.assertIn("capture_dlc(carried)", restart)
        self.assertLess(restart.index("capture_dlc(carried)"), restart.index("code::meal(true)"))
        stage2 = re.search(r"fn stage2\(quest: u32\) \{(.*?)\n\}", reset, re.S).group(1)
        self.assertIn("ensure_dlc_restored(quest, false)", stage2)
        self.assertIn("ensure_dlc_restored(quest, true)", stage2)
        self.assertLess(stage2.index("ensure_dlc_restored(quest, false)"), stage2.index("game::departure()"))
        self.assertLess(stage2.index("ensure_dlc_restored(quest, true)"), stage2.index("w8(quest + Q_STEP, 0x0D)"))
        self.assertIn("finish(TIMED_OUT);", stage2)
        finish = re.search(r"fn finish\(status: u8\) \{(.*?)\n\}", reset, re.S).group(1)
        self.assertIn("clear_saved_dlc();", finish)

    def test_dependency_is_pinned(self):
        toml = (MOD / "plugin" / "Cargo.toml").read_text(encoding="utf-8")
        self.assertRegex(toml, r'mhgu-forge\s*=\s*\{\s*version\s*=\s*"=2\.0\.0"')
        for stray in (".cargo", "link", "build.rs", "rust-toolchain.toml"):
            self.assertFalse((MOD / "plugin" / stray).exists(), stray)


class ElfAndRuntimeTests(unittest.TestCase):
    @unittest.skipUnless(ELF.is_file(), "libquest_reset.so not built locally")
    def test_elf_version_name_imports_and_no_vfp(self):
        from capstone import Cs, CS_ARCH_ARM, CS_MODE_ARM

        data = ELF.read_bytes()
        secs = flc.sections(data)
        funcs = flc.elf_symbols(data, secs, 2)
        ver, name = flc.declared_info(data, secs, funcs)
        self.assertEqual(ver, (2, 0, 0))
        self.assertEqual(name, "Quest Reset")
        self.assertTrue(flc.satisfies((2, 0, 0), ver))
        self.assertFalse(flc.satisfies((1, 5, 1), ver))

        imports = sorted({s["name"] for s in flc.elf_symbols(data, secs, 11) if s["shndx"] == 0})
        self.assertEqual([s for s in imports if s.startswith("forge_patch_")], [])
        self.assertIn("forge_hook_create", imports)

        loader = FORGE_LOADER if FORGE_LOADER.is_file() else (RECOMP_EXE if RECOMP_EXE.is_file() else None)
        if loader is not None:
            image = flc.loader_image(loader)
            sdk_image = flc.extra_sdk_image(loader, None)
            missing = [
                s for s in imports
                if s.encode() not in image and (not sdk_image or s.encode() not in sdk_image)
            ]
            self.assertEqual(missing, [], f"missing imports in {loader}: {missing}")

        # Verify zero VFP/NEON in hook entrypoints
        md = Cs(CS_ARCH_ARM, CS_MODE_ARM)
        for sym_name in ("quest_reset_meal_trampoline", "quest_reset_meal_dispatch", "quest_reset_commit_detour"):
            fn = next(s for s in funcs if s["name"] == sym_name)
            sec = next(s for s in secs if s["addr"] <= fn["value"] < s["addr"] + s["size"])
            off = sec["off"] + (fn["value"] - sec["addr"])
            size = fn["size"] or 12
            for ins in md.disasm(data[off:off + size], fn["value"]):
                self.assertFalse(
                    ins.mnemonic.startswith(("v", "f")),
                    f"VFP/NEON in {sym_name}: {ins.address:#x}: {ins.mnemonic} {ins.op_str}",
                )

    @unittest.skipUnless(ELF.is_file(), "libquest_reset.so not built locally")
    def test_unicorn_replay_hooks(self):
        from unicorn import UC_ARCH_ARM, UC_HOOK_CODE, UC_MODE_ARM, Uc
        from unicorn.arm_const import (
            UC_ARM_REG_C1_C0_2, UC_ARM_REG_FPEXC, UC_ARM_REG_LR, UC_ARM_REG_PC,
            UC_ARM_REG_R0, UC_ARM_REG_R1, UC_ARM_REG_R2, UC_ARM_REG_R3,
            UC_ARM_REG_R4, UC_ARM_REG_SP, UC_CPU_ARM_MAX,
        )

        data = ELF.read_bytes()
        secs = flc.sections(data)
        funcs = {s["name"]: s["value"] for s in flc.elf_symbols(data, secs, 2)}
        dynsym_sec = next(s for s in secs if s["type"] == 11)
        dynstr_sec = secs[dynsym_sec["link"]]

        def dynsym_at(idx: int) -> tuple[str, int, int]:
            n_off, value, _size, _info, _other, shndx = struct.unpack_from(
                "<3I2BH", data, dynsym_sec["off"] + idx * 16
            )
            name = flc.name_at(data, dynstr_sec["off"], n_off) if n_off else ""
            return name, value, shndx

        # Parse PT_LOAD
        e_phoff = struct.unpack_from("<I", data, 28)[0]
        e_phnum = struct.unpack_from("<H", data, 44)[0]
        loads = []
        for k in range(e_phnum):
            p_type, p_off, p_vaddr, _, p_filesz, p_memsz = struct.unpack_from("<6I", data, e_phoff + k * 32)
            if p_type == 1:
                loads.append((p_off, p_vaddr, p_filesz, p_memsz))

        plugin_base = 0x1000_0000
        main_base = 0x2000_0000
        stub_base = 0x3000_0000
        stack_base = 0x4000_0000
        scratch = 0x4100_0000
        stop_addr = 0x4200_0000

        u = Uc(UC_ARCH_ARM, UC_MODE_ARM)
        u.ctl_set_cpu_model(UC_CPU_ARM_MAX)
        u.reg_write(UC_ARM_REG_C1_C0_2, 0xF00000)
        u.reg_write(UC_ARM_REG_FPEXC, 0x4000_0000)
        end_v = (max(v + max(fs, ms) for _, v, fs, ms in loads) + 0xFFFF) & ~0xFFFF
        u.mem_map(plugin_base, end_v)
        for p_off, p_vaddr, p_filesz, _ in loads:
            if p_filesz:
                u.mem_write(plugin_base + p_vaddr, data[p_off:p_off + p_filesz])

        # Apply R_ARM_RELATIVE / R_ARM_GLOB_DAT / R_ARM_JUMP_SLOT
        stubs = {}
        next_stub = stub_base
        for sec in secs:
            if sec["type"] != 9:  # SHT_REL
                continue
            for i in range(0, sec["size"], 8):
                r_off, r_info = struct.unpack_from("<II", data, sec["off"] + i)
                rtype, sym_idx = r_info & 0xFF, r_info >> 8
                where = plugin_base + r_off
                if rtype == 23:  # R_ARM_RELATIVE
                    val = struct.unpack_from("<I", u.mem_read(where, 4), 0)[0]
                    u.mem_write(where, struct.pack("<I", plugin_base + val))
                elif rtype in (2, 21, 22):  # ABS32 / GLOB_DAT / JUMP_SLOT
                    sym_name, sym_val, sym_shndx = dynsym_at(sym_idx)
                    if sym_shndx != 0:
                        addr = plugin_base + sym_val
                    else:
                        if sym_name not in stubs:
                            stubs[sym_name] = next_stub
                            next_stub += 16
                        addr = stubs[sym_name]
                    if rtype == 2:
                        addr += struct.unpack_from("<I", u.mem_read(where, 4), 0)[0]
                    u.mem_write(where, struct.pack("<I", addr))

        u.mem_map(main_base, 0x0200_0000)
        u.mem_map(stub_base, 0x10000)
        for stub_addr in stubs.values():
            u.mem_write(stub_addr, struct.pack("<I", 0xE12FFF1E))
        u.mem_map(stack_base, 0x10000)
        u.mem_map(scratch, 0x10000)
        u.mem_map(stop_addr, 0x1000)

        # Populate fake main evidence words + GOT[COMMIT_GOT] + clear/slot2 stubs
        consts = rust_consts((SRC / "game.rs").read_text(encoding="utf-8"))
        for off, word in (
            (consts["HOOK_A"], consts["HOOK_A_WORD"]),
            (consts["HOOK_MID_LDR"], consts["HOOK_MID_LDR_WORD"]),
            (consts["HOOK_MID_SLOT2"], consts["HOOK_MID_SLOT2_WORD"]),
            (consts["HOOK_B"], consts["HOOK_B_WORD"]),
            (consts["COMMIT"], consts["COMMIT_WORDS"][0]),
            (consts["COMMIT"] + 4, consts["COMMIT_WORDS"][1]),
            (consts["COMMIT"] + 8, consts["COMMIT_WORDS"][2]),
            (consts["FN_DLC_CREATE_ARC"], consts["FN_DLC_CREATE_ARC_WORDS"][0]),
            (consts["FN_DLC_CREATE_ARC"] + 4, consts["FN_DLC_CREATE_ARC_WORDS"][1]),
            (consts["FN_RES_RELEASE"], consts["FN_RES_RELEASE_WORDS"][0]),
            (consts["FN_RES_RELEASE"] + 4, consts["FN_RES_RELEASE_WORDS"][1]),
        ):
            u.mem_write(main_base + off, struct.pack("<I", word))

        fake_commit_impl = stub_base + 0x8000
        u.mem_write(main_base + consts["COMMIT_GOT"], struct.pack("<I", fake_commit_impl))
        # Put bx lr at clear_meal_fn (0x4D0070) and add r0, r0, #0x2c; bx lr at slot2 (0x4D31BC)
        u.mem_write(main_base + consts["CLEAR_MEAL_FN"], struct.pack("<I", 0xE12FFF1E))
        u.mem_write(main_base + consts["MEAL_SLOT2_FN"], struct.pack("<II", 0xE280002C, 0xE12FFF1E))
        u.mem_write(fake_commit_impl, struct.pack("<I", 0xE12FFF1E))

        stub_by_addr = {a: n for n, a in stubs.items()}
        cleared_slots = []
        commit_calls = []
        hooked_sites = []

        def on_code(uc, address, size, _):
            if address == main_base + consts["CLEAR_MEAL_FN"]:
                cleared_slots.append(uc.reg_read(UC_ARM_REG_R0))
                return
            if address == fake_commit_impl:
                commit_calls.append(uc.reg_read(UC_ARM_REG_R0))
                uc.reg_write(UC_ARM_REG_R0, 0x1234)
                return
            name = stub_by_addr.get(address)
            if not name:
                return
            if name == "forge_mem_getMainTextAddr":
                uc.reg_write(UC_ARM_REG_R0, main_base)
            elif name == "forge_hook_create":
                out, target, detour, orig_ptr = (
                    uc.reg_read(UC_ARM_REG_R0),
                    uc.reg_read(UC_ARM_REG_R1),
                    uc.reg_read(UC_ARM_REG_R2),
                    uc.reg_read(UC_ARM_REG_R3),
                )
                hooked_sites.append((target - main_base, detour))
                uc.mem_write(out, struct.pack("<6I", target, detour, 0x3000_F000, 0, 0, 0))
                uc.mem_write(target, struct.pack("<II", 0xE51FF004, detour))
                if orig_ptr:
                    uc.mem_write(orig_ptr, struct.pack("<I", 0x3000_F000))
            elif name == "forge_fs_mountSaveData":
                uc.reg_write(UC_ARM_REG_R0, 0)
            else:
                uc.reg_write(UC_ARM_REG_R0, 0)

        u.hook_add(UC_HOOK_CODE, on_code)

        # 1) forge_onLoad
        u.reg_write(UC_ARM_REG_R0, scratch)
        u.reg_write(UC_ARM_REG_SP, stack_base + 0xF000)
        u.reg_write(UC_ARM_REG_LR, stop_addr)
        u.emu_start(plugin_base + funcs["forge_onLoad"], stop_addr)
        raw_params = bytes(u.mem_read(scratch, 72))
        self.assertEqual(struct.unpack_from("<3H", raw_params, 0), (2, 0, 0))
        self.assertEqual(raw_params[6:70].split(b"\0", 1)[0], b"Quest Reset")

        # 2) forge_onInit installs both hooks (meal @ 0x38BB20, commit @ 0x13F0DB4)
        u.reg_write(UC_ARM_REG_SP, stack_base + 0xF000)
        u.reg_write(UC_ARM_REG_LR, stop_addr)
        u.emu_start(plugin_base + funcs["forge_onInit"], stop_addr)
        self.assertEqual([s for s, _ in hooked_sites], [consts["HOOK_A"], consts["COMMIT"]])

        # 3) Meal trampoline with MEAL_ON=false (default): clears both slots and lands at MEAL_RESUME
        holder = scratch + 0x100
        meal_obj = scratch + 0x200
        u.mem_write(holder, struct.pack("<I", meal_obj))
        u.reg_write(UC_ARM_REG_R0, meal_obj + 0x1C)
        u.reg_write(UC_ARM_REG_R4, holder)
        u.reg_write(UC_ARM_REG_SP, stack_base + 0xF000)
        u.emu_start(plugin_base + funcs["quest_reset_meal_trampoline"], main_base + consts["MEAL_RESUME"])
        self.assertEqual(cleared_slots, [meal_obj + 0x1C, meal_obj + 0x2C])

        # 4) Commit detour with COMMIT_ON=false (default): forwards to GOT[COMMIT_GOT]
        u.reg_write(UC_ARM_REG_R0, scratch + 0x300)
        u.reg_write(UC_ARM_REG_SP, stack_base + 0xF000)
        u.reg_write(UC_ARM_REG_LR, stop_addr)
        u.emu_start(plugin_base + funcs["quest_reset_commit_detour"], stop_addr)
        self.assertEqual(commit_calls, [scratch + 0x300])
        self.assertEqual(u.reg_read(UC_ARM_REG_R0), 0x1234)

        # 5) Toggle MEAL_ON=true and COMMIT_ON=true -> verify meal clears & CommitSaveData are skipped
        meal_on_sym = next(v for k, v in funcs.items() if "MEAL_ON" in k)
        commit_on_sym = next(v for k, v in funcs.items() if "COMMIT_ON" in k)
        u.mem_write(plugin_base + meal_on_sym, b"\x01")
        u.mem_write(plugin_base + commit_on_sym, b"\x01")

        cleared_slots.clear()
        u.reg_write(UC_ARM_REG_R0, meal_obj + 0x1C)
        u.reg_write(UC_ARM_REG_R4, holder)
        u.reg_write(UC_ARM_REG_SP, stack_base + 0xF000)
        u.emu_start(plugin_base + funcs["quest_reset_meal_trampoline"], main_base + consts["MEAL_RESUME"])
        self.assertEqual(cleared_slots, [])

        commit_calls.clear()
        u.reg_write(UC_ARM_REG_R0, scratch + 0x300)
        u.reg_write(UC_ARM_REG_SP, stack_base + 0xF000)
        u.reg_write(UC_ARM_REG_LR, stop_addr)
        u.emu_start(plugin_base + funcs["quest_reset_commit_detour"], stop_addr)
        self.assertEqual(commit_calls, [])
        self.assertEqual(u.reg_read(UC_ARM_REG_R0), 0)

    @unittest.skipUnless(ELF.is_file(), "libquest_reset.so not built locally")
    def test_unicorn_dlc_restart_lifecycle(self):
        """End-to-end Unicorn replay of Stage 0b -> 1 -> 2 -> 0a for DLC quests (Event & Challenge) and abort paths."""
        from unicorn import UC_ARCH_ARM, UC_HOOK_CODE, UC_HOOK_INTR, UC_MODE_ARM, Uc
        from unicorn.arm_const import (
            UC_ARM_REG_C1_C0_2, UC_ARM_REG_FPEXC, UC_ARM_REG_LR, UC_ARM_REG_PC,
            UC_ARM_REG_R0, UC_ARM_REG_R1, UC_ARM_REG_R2, UC_ARM_REG_R3,
            UC_ARM_REG_SP, UC_CPU_ARM_MAX,
        )

        data = ELF.read_bytes()
        secs = flc.sections(data)
        funcs = {s["name"]: s["value"] for s in flc.elf_symbols(data, secs, 2)}
        dynsym_sec = next(s for s in secs if s["type"] == 11)
        dynstr_sec = secs[dynsym_sec["link"]]

        def dynsym_at(idx: int) -> tuple[str, int, int]:
            n_off, value, _size, _info, _other, shndx = struct.unpack_from(
                "<3I2BH", data, dynsym_sec["off"] + idx * 16
            )
            name = flc.name_at(data, dynstr_sec["off"], n_off) if n_off else ""
            return name, value, shndx

        e_phoff = struct.unpack_from("<I", data, 28)[0]
        e_phnum = struct.unpack_from("<H", data, 44)[0]
        loads = []
        for k in range(e_phnum):
            p_type, p_off, p_vaddr, _, p_filesz, p_memsz = struct.unpack_from("<6I", data, e_phoff + k * 32)
            if p_type == 1:
                loads.append((p_off, p_vaddr, p_filesz, p_memsz))

        plugin_base = 0x1000_0000
        main_base = 0x2000_0000
        stub_base = 0x3000_0000
        stack_base = 0x4000_0000
        heap_base = 0x5000_0000
        stop_addr = 0x4200_0000

        u = Uc(UC_ARCH_ARM, UC_MODE_ARM)
        u.ctl_set_cpu_model(UC_CPU_ARM_MAX)
        u.reg_write(UC_ARM_REG_C1_C0_2, 0xF00000)
        u.reg_write(UC_ARM_REG_FPEXC, 0x4000_0000)
        end_v = (max(v + max(fs, ms) for _, v, fs, ms in loads) + 0xFFFF) & ~0xFFFF
        u.mem_map(plugin_base, end_v)
        for p_off, p_vaddr, p_filesz, _ in loads:
            if p_filesz:
                u.mem_write(plugin_base + p_vaddr, data[p_off:p_off + p_filesz])

        stubs = {}
        next_stub = stub_base
        for sec in secs:
            if sec["type"] != 9:
                continue
            for i in range(0, sec["size"], 8):
                r_off, r_info = struct.unpack_from("<II", data, sec["off"] + i)
                rtype, sym_idx = r_info & 0xFF, r_info >> 8
                where = plugin_base + r_off
                if rtype == 23:
                    val = struct.unpack_from("<I", u.mem_read(where, 4), 0)[0]
                    u.mem_write(where, struct.pack("<I", plugin_base + val))
                elif rtype in (2, 21, 22):
                    sym_name, sym_val, sym_shndx = dynsym_at(sym_idx)
                    if sym_shndx != 0:
                        addr = plugin_base + sym_val
                    else:
                        if sym_name not in stubs:
                            stubs[sym_name] = next_stub
                            next_stub += 16
                        addr = stubs[sym_name]
                    if rtype == 2:
                        addr += struct.unpack_from("<I", u.mem_read(where, 4), 0)[0]
                    u.mem_write(where, struct.pack("<I", addr))

        mapped_regions = [
            (plugin_base, end_v, 3),
            (main_base, 0x0220_0000, 3),
            (stub_base, 0x10000, 5),
            (stack_base, 0x10000, 3),
            (heap_base, 0x10_0000, 3),
            (stop_addr, 0x1000, 5),
        ]
        for base, sz, _ in mapped_regions[1:]:
            u.mem_map(base, sz)
        for stub_addr in stubs.values():
            u.mem_write(stub_addr, struct.pack("<I", 0xE12FFF1E))

        consts = rust_consts((SRC / "game.rs").read_text(encoding="utf-8"))
        for off, word in (
            (consts["HOOK_A"], consts["HOOK_A_WORD"]),
            (consts["HOOK_MID_LDR"], consts["HOOK_MID_LDR_WORD"]),
            (consts["HOOK_MID_SLOT2"], consts["HOOK_MID_SLOT2_WORD"]),
            (consts["HOOK_B"], consts["HOOK_B_WORD"]),
            (consts["COMMIT"], consts["COMMIT_WORDS"][0]),
            (consts["COMMIT"] + 4, consts["COMMIT_WORDS"][1]),
            (consts["COMMIT"] + 8, consts["COMMIT_WORDS"][2]),
            (consts["FN_DLC_CREATE_ARC"], consts["FN_DLC_CREATE_ARC_WORDS"][0]),
            (consts["FN_DLC_CREATE_ARC"] + 4, consts["FN_DLC_CREATE_ARC_WORDS"][1]),
            (consts["FN_RES_RELEASE"], consts["FN_RES_RELEASE_WORDS"][0]),
            (consts["FN_RES_RELEASE"] + 4, consts["FN_RES_RELEASE_WORDS"][1]),
        ):
            u.mem_write(main_base + off, struct.pack("<I", word))
        u.mem_write(main_base + consts["COMMIT_GOT"], struct.pack("<I", stub_base + 0x8000))
        u.mem_write(stub_base + 0x8000, struct.pack("<I", 0xE12FFF1E))

        # Heap layout for game objects
        quest_obj = heap_base + 0x00000       # needs +0xD970
        depart_obj = heap_base + 0x10000
        flow_holder = heap_base + 0x12000
        flow_obj = heap_base + 0x14000
        timer_holder = heap_base + 0x18000
        timer_obj = heap_base + 0x20000
        stage2_obj = heap_base + 0x24000
        dlc_mgr_obj = heap_base + 0x28000

        def w32(addr: int, val: int):
            u.mem_write(addr, struct.pack("<I", val))

        def r32(addr: int) -> int:
            return struct.unpack_from("<I", u.mem_read(addr, 4), 0)[0]

        def w16(addr: int, val: int):
            u.mem_write(addr, struct.pack("<H", val))

        def r16(addr: int) -> int:
            return struct.unpack_from("<H", u.mem_read(addr, 2), 0)[0]

        def w8(addr: int, val: int):
            u.mem_write(addr, bytes([val]))

        def r8(addr: int) -> int:
            return u.mem_read(addr, 1)[0]

        w32(main_base + consts["QUEST"], quest_obj)
        w32(main_base + consts["DEPART"], depart_obj)
        w32(main_base + consts["FLOW"], flow_holder)
        w32(flow_holder, flow_obj)
        w32(main_base + consts["TIMER_HOLDER"], timer_holder)
        w32(timer_holder + 0x3830, timer_obj)
        w32(main_base + consts["STAGE2_OBJECT"], stage2_obj)
        w32(main_base + consts["G_DLC_MGR"], dlc_mgr_obj)

        stub_by_addr = {a: n for n, a in stubs.items()}
        create_arc_calls = []
        release_calls = []
        next_arc_return = [0x5004_0000]

        def on_intr(uc, intno, _):
            if intno != 2:  # ARM SVC
                return
            info_ptr = uc.reg_read(UC_ARM_REG_R0)
            query_addr = uc.reg_read(UC_ARM_REG_R2)
            for base, sz, perm in mapped_regions:
                if base <= query_addr < base + sz:
                    # MemoryInfo: u64 addr, u64 size, u32 kind=3(Normal), u32 attr=0, u32 perm, ...
                    uc.mem_write(info_ptr, struct.pack("<QQ6I", base, sz, 3, 0, perm, 0, 0, 0))
                    uc.reg_write(UC_ARM_REG_R0, 0)
                    uc.reg_write(UC_ARM_REG_R1, 0)
                    return
            uc.mem_write(info_ptr, struct.pack("<QQ6I", 0, 0, 0, 0, 0, 0, 0, 0))
            uc.reg_write(UC_ARM_REG_R0, 0)
            uc.reg_write(UC_ARM_REG_R1, 0)

        def on_code(uc, address, size, _):
            if address == main_base + consts["FN_DLC_CREATE_ARC"]:
                mgr = uc.reg_read(UC_ARM_REG_R0)
                fix_id = r32(main_base + consts["DLC_FIX_BUF"])
                fix_sz = r32(main_base + consts["DLC_FIX_BUF"] + 4)
                fix_magic = r32(main_base + consts["DLC_FIX_BUF"] + 8)
                chl_id = r32(main_base + consts["DLC_CHL_BUF"])
                chl_w1 = r32(main_base + consts["DLC_CHL_BUF"] + 4)
                create_arc_calls.append((mgr, fix_id, fix_sz, fix_magic, chl_id, chl_w1))
                uc.reg_write(UC_ARM_REG_R0, next_arc_return[0] if fix_id != 0 else 0)
                uc.reg_write(UC_ARM_REG_PC, uc.reg_read(UC_ARM_REG_LR))
                return
            if address == main_base + consts["FN_RES_RELEASE"]:
                release_calls.append(uc.reg_read(UC_ARM_REG_R0))
                uc.reg_write(UC_ARM_REG_PC, uc.reg_read(UC_ARM_REG_LR))
                return
            name = stub_by_addr.get(address)
            if not name:
                return
            if name == "forge_mem_getMainTextAddr":
                uc.reg_write(UC_ARM_REG_R0, main_base)
            elif name == "forge_hook_create":
                out, target, detour, orig_ptr = (
                    uc.reg_read(UC_ARM_REG_R0),
                    uc.reg_read(UC_ARM_REG_R1),
                    uc.reg_read(UC_ARM_REG_R2),
                    uc.reg_read(UC_ARM_REG_R3),
                )
                uc.mem_write(out, struct.pack("<6I", target, detour, 0x3000_F000, 0, 0, 0))
                uc.mem_write(target, struct.pack("<II", 0xE51FF004, detour))
                if orig_ptr:
                    uc.mem_write(orig_ptr, struct.pack("<I", 0x3000_F000))
            else:
                uc.reg_write(UC_ARM_REG_R0, 0)

        u.hook_add(UC_HOOK_INTR, on_intr)
        u.hook_add(UC_HOOK_CODE, on_code)

        def call_fn(sym: str, r0: int = 0):
            u.reg_write(UC_ARM_REG_R0, r0)
            u.reg_write(UC_ARM_REG_SP, stack_base + 0xF000)
            u.reg_write(UC_ARM_REG_LR, stop_addr)
            u.emu_start(plugin_base + funcs[sym], stop_addr)

        def find_sym(pattern: str) -> int:
            return plugin_base + next(v for k, v in funcs.items() if re.search(pattern, k))

        command_sym = find_sym(r"7COMMAND(\b|\.)")
        meal_on_sym = find_sym(r"7MEAL_ON(\b|\.)")
        status_sym = find_sym(r"5reset6STATUS(\b|\.)")
        held_sym = find_sym(r"5reset4HELD(\b|\.)")
        saved_id_sym = find_sym(r"12SAVED_DLC_ID(\b|\.)")
        free_render_sym = "forge_onImGuiFreeRender"

        call_fn("forge_onInit")

        def setup_running_quest(qid: int, fix_id: int, fix_sz: int, fix_magic: int, chl_id: int = 0, chl_w1: int = 0):
            w32(quest_obj + 0xD68, 0)
            w8(quest_obj + 0xD65, 0)
            w32(quest_obj + 0x1E0, 0)
            w32(quest_obj + consts["Q_DLC_ARC"], 0)
            w32(depart_obj + 0x4C, 1)
            w8(depart_obj + 0x50, 2)
            w8(depart_obj + 0x51, 0)
            w32(depart_obj + 0xA4, 0)
            w32(depart_obj + 0xE0, qid)
            w32(main_base + consts["DLC_FIX_BUF"], fix_id)
            w32(main_base + consts["DLC_FIX_BUF"] + 4, fix_sz)
            w32(main_base + consts["DLC_FIX_BUF"] + 8, fix_magic)
            w32(main_base + consts["DLC_CHL_BUF"], chl_id)
            w32(main_base + consts["DLC_CHL_BUF"] + 4, chl_w1)

        def setup_hub_ready():
            w32(depart_obj + 0xA4, 0)
            w32(depart_obj + 0x4C, 0)
            w8(depart_obj + 0x50, 0)
            w8(depart_obj + 0x51, 0)
            w32(quest_obj + 0x1E0, 0)
            w32(stage2_obj + 0x1E0, 1)
            w32(stage2_obj + 0x1E4, 0x20)
            w8(stage2_obj + 0x384, 1)

        # Scenario A: Event DLC 1011028 ("Bequest Quest") full lifecycle with EARLY restore before hub ready
        setup_running_quest(1011028, 1011028, 0x10C6, consts["ARC_MAGIC"])
        w32(quest_obj + consts["Q_DLC_ARC"], 0x5004_0010)  # original accepted DLC archive still present
        w8(command_sym, 1)  # RESTART
        call_fn(free_render_sym)
        self.assertEqual(r32(quest_obj + 0xD68), 1011028)
        self.assertEqual(r8(quest_obj + 0xD65), 1)
        self.assertEqual(r8(meal_on_sym), 1)
        self.assertEqual(r32(saved_id_sym), 1011028)

        # Stage 1
        w32(depart_obj + 0x4C, 4)
        w16(timer_obj + 0xBC, 300)
        call_fn(free_render_sym)
        self.assertEqual(r16(timer_obj + 0xBC), 0)
        self.assertEqual(r8(quest_obj + 0xD65), 2)

        # Still leaving quest (0xFD90 has NOT run yet): early check must NOT call create_fix_arc
        create_arc_calls.clear()
        release_calls.clear()
        call_fn(free_render_sym)
        self.assertEqual(create_arc_calls, [])
        self.assertEqual(r8(quest_obj + 0xD65), 2)

        # Simulate main+0xFD90 -> 0x3B6290 -> 0x3AE60 + 0xFDC4 -> 0x3B7FD8 while Hub is STILL loading (not ready!)
        w32(main_base + consts["DLC_FIX_BUF"], 0)
        w32(main_base + consts["DLC_FIX_BUF"] + 4, 0)
        w32(quest_obj + consts["Q_DLC_ARC"], 0)
        w32(stage2_obj + 0x1E0, 0)  # Hub not ready yet!
        next_arc_return[0] = 0x5004_1234
        call_fn(free_render_sym)

        # Early restore MUST have already restored DLC_FIX_BUF and Q_DLC_ARC BEFORE Hub / [vqhub] runs!
        self.assertEqual(create_arc_calls, [(dlc_mgr_obj, 1011028, 0x10C6, consts["ARC_MAGIC"], 0, 0)])
        self.assertEqual(release_calls, [])
        self.assertEqual(r32(quest_obj + consts["Q_DLC_ARC"]), 0x5004_1234)
        self.assertEqual(r8(quest_obj + 0xD65), 2)  # still waiting for Hub ready
        self.assertEqual(r32(quest_obj + 0x1E0), 0)

        # Now Hub finishes loading -> Stage 2 departs WITHOUT duplicating create_fix_arc
        setup_hub_ready()
        create_arc_calls.clear()
        call_fn(free_render_sym)
        self.assertEqual(create_arc_calls, [])
        self.assertEqual(r32(quest_obj + consts["Q_DLC_ARC"]), 0x5004_1234)
        self.assertEqual(r8(quest_obj + 0xD65), 0x0D)
        self.assertEqual(r32(stage2_obj + 0x1E4), 8)
        self.assertEqual(r32(stage2_obj + 0x1E0), 2)
        self.assertEqual(r32(quest_obj + 0x1E0), 4)

        # Stage 0a: QuestLoader clears quest+0xD68 -> DONE, meal restored, unlocked
        w32(quest_obj + 0xD68, 0)
        w8(quest_obj + 0xD65, 0)
        call_fn(free_render_sym)
        self.assertEqual(r8(status_sym), 3)  # DONE
        self.assertEqual(r8(meal_on_sym), 0)
        self.assertEqual(r32(saved_id_sym), 0)
        self.assertEqual(r8(held_sym), 0)

        # Scenario B: Challenge DLC 1020001 restores DLC_CHL_BUF and releases existing Q_DLC_ARC
        setup_running_quest(1020001, 1020001, 0x0900, consts["ARC_MAGIC"], 1020001, 0x0456)
        w8(command_sym, 1)
        call_fn(free_render_sym)
        w32(depart_obj + 0x4C, 4)
        w16(timer_obj + 0xBC, 100)
        call_fn(free_render_sym)
        w32(main_base + consts["DLC_FIX_BUF"], 0)
        w32(main_base + consts["DLC_FIX_BUF"] + 4, 0)
        w32(main_base + consts["DLC_CHL_BUF"], 0)
        w32(main_base + consts["DLC_CHL_BUF"] + 4, 0)
        w32(quest_obj + consts["Q_DLC_ARC"], 0x5004_9990)  # pre-existing ref to release
        setup_hub_ready()
        next_arc_return[0] = 0x5004_5678
        create_arc_calls.clear()
        release_calls.clear()
        call_fn(free_render_sym)
        self.assertEqual(release_calls, [0x5004_9990])
        self.assertEqual(create_arc_calls, [(dlc_mgr_obj, 1020001, 0x0900, consts["ARC_MAGIC"], 1020001, 0x0456)])
        self.assertEqual(r32(quest_obj + consts["Q_DLC_ARC"]), 0x5004_5678)
        w32(quest_obj + 0xD68, 0)
        call_fn(free_render_sym)
        self.assertEqual(r8(status_sym), 3)

        # Scenario C: Missing/corrupt DLC_FIX_BUF refused cleanly at Stage 0b (no abandon!)
        setup_running_quest(1011028, 0, 0, 0)
        w8(command_sym, 1)
        call_fn(free_render_sym)
        self.assertEqual(r8(status_sym), 6)  # NOT_RUNNING
        self.assertEqual(r32(quest_obj + 0xD68), 0)
        self.assertEqual(r8(meal_on_sym), 0)

        # Scenario D: Safe Hub abort at Stage 2 when FN_DLC_CREATE_ARC returns 0
        setup_running_quest(1011028, 1011028, 0x10C6, consts["ARC_MAGIC"])
        w8(command_sym, 1)
        call_fn(free_render_sym)
        w32(depart_obj + 0x4C, 4)
        w16(timer_obj + 0xBC, 50)
        call_fn(free_render_sym)
        w32(main_base + consts["DLC_FIX_BUF"], 0)
        w32(main_base + consts["DLC_FIX_BUF"] + 4, 0)
        setup_hub_ready()
        next_arc_return[0] = 0
        call_fn(free_render_sym)
        self.assertEqual(r32(main_base + consts["DLC_FIX_BUF"]), 0)
        self.assertEqual(r32(main_base + consts["DLC_FIX_BUF"] + 4), 0)
        self.assertEqual(r32(quest_obj + 0xD68), 0)
        self.assertEqual(r8(quest_obj + 0xD65), 0)
        self.assertEqual(r32(quest_obj + 0x1E0), 0)   # did NOT depart!
        self.assertEqual(r32(stage2_obj + 0x1E0), 1)  # stayed safely in hub!
        self.assertEqual(r8(status_sym), 8)           # TIMED_OUT
        self.assertEqual(r8(meal_on_sym), 0)
        self.assertEqual(r32(saved_id_sym), 0)

    @unittest.skipUnless(ELF.is_file(), "libquest_reset.so not built locally")
    def test_unicorn_post_clear_reset_lifecycle(self):
        """End-to-end Unicorn replay for opt-in post-clear Restart / Return to hub and all guard boundaries."""
        from unicorn import UC_ARCH_ARM, UC_HOOK_CODE, UC_HOOK_INTR, UC_MODE_ARM, Uc
        from unicorn.arm_const import (
            UC_ARM_REG_C1_C0_2, UC_ARM_REG_FPEXC, UC_ARM_REG_LR, UC_ARM_REG_PC,
            UC_ARM_REG_R0, UC_ARM_REG_R1, UC_ARM_REG_R2, UC_ARM_REG_R3,
            UC_ARM_REG_SP, UC_CPU_ARM_MAX,
        )

        data = ELF.read_bytes()
        secs = flc.sections(data)
        funcs = {s["name"]: s["value"] for s in flc.elf_symbols(data, secs, 2)}
        dynsym_sec = next(s for s in secs if s["type"] == 11)
        dynstr_sec = secs[dynsym_sec["link"]]

        def dynsym_at(idx: int) -> tuple[str, int, int]:
            n_off, value, _size, _info, _other, shndx = struct.unpack_from(
                "<3I2BH", data, dynsym_sec["off"] + idx * 16
            )
            name = flc.name_at(data, dynstr_sec["off"], n_off) if n_off else ""
            return name, value, shndx

        e_phoff = struct.unpack_from("<I", data, 28)[0]
        e_phnum = struct.unpack_from("<H", data, 44)[0]
        loads = []
        for k in range(e_phnum):
            p_type, p_off, p_vaddr, _, p_filesz, p_memsz = struct.unpack_from("<6I", data, e_phoff + k * 32)
            if p_type == 1:
                loads.append((p_off, p_vaddr, p_filesz, p_memsz))

        plugin_base = 0x1000_0000
        main_base = 0x2000_0000
        stub_base = 0x3000_0000
        stack_base = 0x4000_0000
        heap_base = 0x5000_0000
        stop_addr = 0x4200_0000

        u = Uc(UC_ARCH_ARM, UC_MODE_ARM)
        u.ctl_set_cpu_model(UC_CPU_ARM_MAX)
        u.reg_write(UC_ARM_REG_C1_C0_2, 0xF00000)
        u.reg_write(UC_ARM_REG_FPEXC, 0x4000_0000)
        end_v = (max(v + max(fs, ms) for _, v, fs, ms in loads) + 0xFFFF) & ~0xFFFF
        u.mem_map(plugin_base, end_v)
        for p_off, p_vaddr, p_filesz, _ in loads:
            if p_filesz:
                u.mem_write(plugin_base + p_vaddr, data[p_off:p_off + p_filesz])

        stubs = {}
        next_stub = stub_base
        for sec in secs:
            if sec["type"] != 9:
                continue
            for i in range(0, sec["size"], 8):
                r_off, r_info = struct.unpack_from("<II", data, sec["off"] + i)
                rtype, sym_idx = r_info & 0xFF, r_info >> 8
                where = plugin_base + r_off
                if rtype == 23:
                    val = struct.unpack_from("<I", u.mem_read(where, 4), 0)[0]
                    u.mem_write(where, struct.pack("<I", plugin_base + val))
                elif rtype in (2, 21, 22):
                    sym_name, sym_val, sym_shndx = dynsym_at(sym_idx)
                    if sym_shndx != 0:
                        addr = plugin_base + sym_val
                    else:
                        if sym_name not in stubs:
                            stubs[sym_name] = next_stub
                            next_stub += 16
                        addr = stubs[sym_name]
                    if rtype == 2:
                        addr += struct.unpack_from("<I", u.mem_read(where, 4), 0)[0]
                    u.mem_write(where, struct.pack("<I", addr))

        mapped_regions = [
            (plugin_base, end_v, 3),
            (main_base, 0x0220_0000, 3),
            (stub_base, 0x10000, 5),
            (stack_base, 0x10000, 3),
            (heap_base, 0x10_0000, 3),
            (stop_addr, 0x1000, 5),
        ]
        for base, sz, _ in mapped_regions[1:]:
            u.mem_map(base, sz)
        for stub_addr in stubs.values():
            u.mem_write(stub_addr, struct.pack("<I", 0xE12FFF1E))

        consts = rust_consts((SRC / "game.rs").read_text(encoding="utf-8"))
        for off, word in (
            (consts["HOOK_A"], consts["HOOK_A_WORD"]),
            (consts["HOOK_MID_LDR"], consts["HOOK_MID_LDR_WORD"]),
            (consts["HOOK_MID_SLOT2"], consts["HOOK_MID_SLOT2_WORD"]),
            (consts["HOOK_B"], consts["HOOK_B_WORD"]),
            (consts["COMMIT"], consts["COMMIT_WORDS"][0]),
            (consts["COMMIT"] + 4, consts["COMMIT_WORDS"][1]),
            (consts["COMMIT"] + 8, consts["COMMIT_WORDS"][2]),
            (consts["FN_DLC_CREATE_ARC"], consts["FN_DLC_CREATE_ARC_WORDS"][0]),
            (consts["FN_DLC_CREATE_ARC"] + 4, consts["FN_DLC_CREATE_ARC_WORDS"][1]),
            (consts["FN_RES_RELEASE"], consts["FN_RES_RELEASE_WORDS"][0]),
            (consts["FN_RES_RELEASE"] + 4, consts["FN_RES_RELEASE_WORDS"][1]),
        ):
            u.mem_write(main_base + off, struct.pack("<I", word))
        u.mem_write(main_base + consts["COMMIT_GOT"], struct.pack("<I", stub_base + 0x8000))
        u.mem_write(stub_base + 0x8000, struct.pack("<I", 0xE12FFF1E))

        quest_obj = heap_base + 0x00000
        depart_obj = heap_base + 0x10000
        flow_holder = heap_base + 0x12000
        flow_obj = heap_base + 0x14000
        timer_holder = heap_base + 0x18000
        scene_obj = heap_base + 0x20000
        stage2_obj = heap_base + 0x24000
        dlc_mgr_obj = heap_base + 0x28000
        rquest_ptr = heap_base + 0x30000

        def w32(addr: int, val: int):
            u.mem_write(addr, struct.pack("<I", val & 0xFFFF_FFFF))

        def r32(addr: int) -> int:
            return struct.unpack_from("<I", u.mem_read(addr, 4), 0)[0]

        def w8(addr: int, val: int):
            u.mem_write(addr, bytes([val & 0xFF]))

        def r8(addr: int) -> int:
            return u.mem_read(addr, 1)[0]

        w32(main_base + consts["QUEST"], quest_obj)
        w32(main_base + consts["DEPART"], depart_obj)
        w32(main_base + consts["FLOW"], flow_holder)
        w32(flow_holder, flow_obj)
        w32(main_base + consts["TIMER_HOLDER"], timer_holder)
        w32(timer_holder + 0x3830, scene_obj)
        w32(main_base + consts["STAGE2_OBJECT"], stage2_obj)
        w32(main_base + consts["G_DLC_MGR"], dlc_mgr_obj)

        stub_by_addr = {a: n for n, a in stubs.items()}
        create_arc_calls = []

        def on_intr(uc, intno, _):
            if intno != 2:
                return
            info_ptr = uc.reg_read(UC_ARM_REG_R0)
            query_addr = uc.reg_read(UC_ARM_REG_R2)
            for base, sz, perm in mapped_regions:
                if base <= query_addr < base + sz:
                    uc.mem_write(info_ptr, struct.pack("<QQ6I", base, sz, 3, 0, perm, 0, 0, 0))
                    uc.reg_write(UC_ARM_REG_R0, 0)
                    uc.reg_write(UC_ARM_REG_R1, 0)
                    return
            uc.mem_write(info_ptr, struct.pack("<QQ6I", 0, 0, 0, 0, 0, 0, 0, 0))
            uc.reg_write(UC_ARM_REG_R0, 0)
            uc.reg_write(UC_ARM_REG_R1, 0)

        def on_code(uc, address, size, _):
            if address == main_base + consts["FN_DLC_CREATE_ARC"]:
                mgr = uc.reg_read(UC_ARM_REG_R0)
                fix_id = r32(main_base + consts["DLC_FIX_BUF"])
                fix_sz = r32(main_base + consts["DLC_FIX_BUF"] + 4)
                fix_magic = r32(main_base + consts["DLC_FIX_BUF"] + 8)
                create_arc_calls.append((mgr, fix_id, fix_sz, fix_magic))
                uc.reg_write(UC_ARM_REG_R0, 0x5004_7777 if fix_id != 0 else 0)
                uc.reg_write(UC_ARM_REG_PC, uc.reg_read(UC_ARM_REG_LR))
                return
            if address == main_base + consts["FN_RES_RELEASE"]:
                uc.reg_write(UC_ARM_REG_PC, uc.reg_read(UC_ARM_REG_LR))
                return
            name = stub_by_addr.get(address)
            if not name:
                return
            if name == "forge_mem_getMainTextAddr":
                uc.reg_write(UC_ARM_REG_R0, main_base)
            elif name == "forge_hook_create":
                out, target, detour, orig_ptr = (
                    uc.reg_read(UC_ARM_REG_R0),
                    uc.reg_read(UC_ARM_REG_R1),
                    uc.reg_read(UC_ARM_REG_R2),
                    uc.reg_read(UC_ARM_REG_R3),
                )
                uc.mem_write(out, struct.pack("<6I", target, detour, 0x3000_F000, 0, 0, 0))
                uc.mem_write(target, struct.pack("<II", 0xE51FF004, detour))
                if orig_ptr:
                    uc.mem_write(orig_ptr, struct.pack("<I", 0x3000_F000))
            else:
                uc.reg_write(UC_ARM_REG_R0, 0)

        u.hook_add(UC_HOOK_INTR, on_intr)
        u.hook_add(UC_HOOK_CODE, on_code)

        def call_fn(sym: str):
            u.reg_write(UC_ARM_REG_R0, 0)
            u.reg_write(UC_ARM_REG_SP, stack_base + 0xF000)
            u.reg_write(UC_ARM_REG_LR, stop_addr)
            u.emu_start(plugin_base + funcs[sym], stop_addr)

        def find_sym(pattern: str) -> int:
            return plugin_base + next(v for k, v in funcs.items() if re.search(pattern, k))

        command_sym = find_sym(r"7COMMAND(\b|\.)")
        allow_sym = find_sym(r"17ALLOW_AFTER_CLEAR(\b|\.)")
        post_clear_sym = find_sym(r"10POST_CLEAR(\b|\.)")
        meal_on_sym = find_sym(r"7MEAL_ON(\b|\.)")
        status_sym = find_sym(r"5reset6STATUS(\b|\.)")
        held_sym = find_sym(r"5reset4HELD(\b|\.)")
        free_render_sym = "forge_onImGuiFreeRender"

        call_fn("forge_onInit")
        self.assertEqual(r8(allow_sym), 0)  # disabled by default

        def setup_scene(
            qid: int, phase: int, b50: int, b51: int, a4: int,
            mode: int, end_step: int, substep: int, timer: int,
        ):
            w32(quest_obj + 0xD68, 0)
            w8(quest_obj + 0xD65, 0)
            w32(quest_obj + 0x1E0, 0)
            w32(quest_obj + consts["Q_DLC_ARC"], 0)
            w32(depart_obj + 0x4C, phase)
            w8(depart_obj + 0x50, b50)
            w8(depart_obj + 0x51, b51)
            w32(depart_obj + 0xA4, a4)
            w32(depart_obj + 0xD0, 1234)
            w32(depart_obj + 0xE0, qid)
            w8(flow_obj + 0x1B88, 4)
            w8(scene_obj + 0x06, end_step)
            w8(scene_obj + 0x07, substep)
            w32(scene_obj + 0xBC, timer)
            w32(scene_obj + 0xC4, mode)
            w32(stage2_obj + 0x1E0, 0)
            w32(stage2_obj + 0x1E4, 0)
            w8(stage2_obj + 0x384, 0)

        def finish_through_hub():
            w32(depart_obj + 0xA4, 0)
            w32(depart_obj + 0x4C, 0)
            w8(depart_obj + 0x50, 0)
            w8(depart_obj + 0x51, 0)
            w32(quest_obj + 0x1E0, 0)
            w32(stage2_obj + 0x1E0, 1)
            w32(stage2_obj + 0x1E4, 0x20)
            w8(stage2_obj + 0x384, 1)
            call_fn(free_render_sym)
            self.assertEqual(r8(quest_obj + 0xD65), 0x0D)
            self.assertEqual(r32(quest_obj + 0x1E0), 4)
            w32(quest_obj + 0xD68, 0)
            w8(quest_obj + 0xD65, 0)
            call_fn(free_render_sym)
            self.assertEqual(r8(status_sym), 3)  # DONE
            self.assertEqual(r8(meal_on_sym), 0)
            self.assertEqual(r8(post_clear_sym), 0)
            self.assertEqual(r8(held_sym), 0)

        # 1) Default OFF refuses all post-clear states for both RESTART (1) and HUB (2)
        for b50, b51 in ((3, 4), (4, 4), (7, 7)):
            for cmd in (1, 2):
                setup_scene(100101, 4, b50, b51, rquest_ptr, 2, 1, 0, 3600)
                w8(command_sym, cmd)
                call_fn(free_render_sym)
                self.assertEqual(r8(status_sym), 6)  # NOT_RUNNING
                self.assertEqual(r8(depart_obj + 0x50), b50)
                self.assertEqual(r32(scene_obj + 0xBC), 3600)
                self.assertEqual(r32(quest_obj + 0xD68), 0)
                self.assertEqual(r8(meal_on_sym), 0)

        # Enable allow_after_clear
        w8(allow_sym, 1)

        # 2) Carving countdown (D_50=3, 60fps timer=3600) + special clear reload (substep=2, timer=660) + mid-flight option off
        setup_scene(100101, 4, 3, 4, rquest_ptr, 2, 1, 0, 3600)
        w8(command_sym, 1)
        call_fn(free_render_sym)
        self.assertEqual(r8(status_sym), 1)  # RESTARTING
        self.assertEqual(r32(quest_obj + 0xD68), 100101)
        self.assertEqual(r8(quest_obj + 0xD65), 1)
        self.assertEqual(r32(depart_obj + 0xD0), 0)
        self.assertEqual(r8(flow_obj + 0x1B88), 2)
        self.assertEqual(r8(depart_obj + 0x51), 6)
        self.assertEqual(r8(depart_obj + 0x50), 6)
        self.assertEqual(r32(depart_obj + 0x4C), 4)
        self.assertEqual(r32(scene_obj + 0xBC), 0)
        self.assertEqual(r8(meal_on_sym), 1)
        self.assertEqual(r8(post_clear_sym), 1)

        # Turning allow_after_clear off mid-flight must NOT break the in-flight post-clear restart
        w8(allow_sym, 0)
        # Special clear (depart+0x55 in 0xC..=0xF) reloads timer at substep=2
        w8(scene_obj + 0x07, 2)
        w32(scene_obj + 0xBC, 660)
        call_fn(free_render_sym)
        self.assertEqual(r32(scene_obj + 0xBC), 0)
        self.assertEqual(r8(quest_obj + 0xD65), 1)
        # Fade-out reached (substep=3, timer=-1 = 0xFFFF_FFFF): must NOT clobber -1, advances to step 2
        w8(scene_obj + 0x07, 3)
        w32(scene_obj + 0xBC, 0xFFFF_FFFF)
        call_fn(free_render_sym)
        self.assertEqual(r32(scene_obj + 0xBC), 0xFFFF_FFFF)
        self.assertEqual(r8(quest_obj + 0xD65), 2)
        finish_through_hub()
        w8(allow_sym, 1)

        # 3) Victory pose (D_50=4, D_51=4, substep=1, timer=900)
        setup_scene(100102, 4, 4, 4, rquest_ptr, 2, 1, 1, 900)
        w8(command_sym, 1)
        call_fn(free_render_sym)
        self.assertEqual(r8(status_sym), 1)
        self.assertEqual(r32(scene_obj + 0xBC), 0)
        w8(scene_obj + 0x07, 3)
        w32(scene_obj + 0xBC, 0xFFFF_FFFF)
        call_fn(free_render_sym)
        self.assertEqual(r8(quest_obj + 0xD65), 2)
        finish_through_hub()

        # 4) Already in BGM fade-out (mode=2, end_step=2, substep=4, timer=-1)
        setup_scene(100103, 4, 4, 4, rquest_ptr, 2, 2, 4, 0xFFFF_FFFF)
        w8(command_sym, 1)
        call_fn(free_render_sym)
        self.assertEqual(r8(status_sym), 1)
        self.assertEqual(r32(scene_obj + 0xBC), 0xFFFF_FFFF)
        call_fn(free_render_sym)
        self.assertEqual(r8(quest_obj + 0xD65), 2)
        finish_through_hub()

        # 5) Race where L_8a132c clears D_A4=0 before next tick
        setup_scene(100104, 4, 4, 4, rquest_ptr, 2, 2, 4, 0xFFFF_FFFF)
        w8(command_sym, 1)
        call_fn(free_render_sym)
        self.assertEqual(r8(quest_obj + 0xD65), 1)
        w32(depart_obj + 0xA4, 0)
        w32(scene_obj + 0xC4, 0)
        call_fn(free_render_sym)
        self.assertEqual(r8(quest_obj + 0xD65), 2)
        finish_through_hub()

        # 6) Subquest clear right on clear frame (D_PHASE=3, D_50=7, D_51=7, mode=0, timer=600)
        setup_scene(100105, 3, 7, 7, rquest_ptr, 0, 0, 0, 600)
        w8(command_sym, 1)
        call_fn(free_render_sym)
        self.assertEqual(r8(status_sym), 1)
        self.assertEqual(r32(depart_obj + 0x4C), 3)
        self.assertEqual(r32(scene_obj + 0xBC), 0)
        w32(depart_obj + 0x4C, 4)
        w32(scene_obj + 0xC4, 2)
        w8(scene_obj + 0x06, 1)
        w8(scene_obj + 0x07, 3)
        call_fn(free_render_sym)
        self.assertEqual(r8(quest_obj + 0xD65), 2)
        finish_through_hub()

        # 7) DLC quest post-clear (1011028) captures and restores DLC_FIX_BUF & Q_DLC_ARC
        setup_scene(1011028, 4, 3, 4, rquest_ptr, 2, 1, 0, 3600)
        w32(main_base + consts["DLC_FIX_BUF"], 1011028)
        w32(main_base + consts["DLC_FIX_BUF"] + 4, 0x10C6)
        w32(main_base + consts["DLC_FIX_BUF"] + 8, consts["ARC_MAGIC"])
        w8(command_sym, 1)
        call_fn(free_render_sym)
        self.assertEqual(r8(status_sym), 1)
        w8(scene_obj + 0x07, 3)
        call_fn(free_render_sym)
        self.assertEqual(r8(quest_obj + 0xD65), 2)
        w32(main_base + consts["DLC_FIX_BUF"], 0)
        w32(main_base + consts["DLC_FIX_BUF"] + 4, 0)
        w32(quest_obj + consts["Q_DLC_ARC"], 0)
        create_arc_calls.clear()
        call_fn(free_render_sym)
        self.assertEqual(create_arc_calls, [(dlc_mgr_obj, 1011028, 0x10C6, consts["ARC_MAGIC"])])
        self.assertEqual(r32(quest_obj + consts["Q_DLC_ARC"]), 0x5004_7777)
        finish_through_hub()

        # 8) Post-clear HUB returns HUB, skips timer, locks, and unlocks when next quest runs
        setup_scene(100106, 4, 3, 4, rquest_ptr, 2, 1, 0, 3600)
        w8(command_sym, 2)  # HUB
        call_fn(free_render_sym)
        self.assertEqual(r8(status_sym), 4)  # HUB
        self.assertEqual(r32(depart_obj + 0xD0), 0)
        self.assertEqual(r8(flow_obj + 0x1B88), 2)
        self.assertEqual(r8(depart_obj + 0x51), 6)
        self.assertEqual(r8(depart_obj + 0x50), 6)
        self.assertEqual(r32(scene_obj + 0xBC), 0)
        self.assertEqual(r8(meal_on_sym), 0)
        self.assertEqual(r8(held_sym), 1)
        # Leaving quest & idle in hub stays locked
        w32(depart_obj + 0x4C, 0)
        w8(depart_obj + 0x50, 0)
        call_fn(free_render_sym)
        self.assertEqual(r8(held_sym), 1)
        # Re-entering same quest unlocks (REARMED)
        w32(depart_obj + 0x4C, 1)
        w8(depart_obj + 0x50, 2)
        call_fn(free_render_sym)
        self.assertEqual(r8(held_sym), 0)
        self.assertEqual(r8(status_sym), 10)  # REARMED

        # 9) Refusals even when allow_after_clear=1:
        #    sQuestResult (D_A4=0), Quest Failed (D_50=5), Already Abandoned (D_50=6),
        #    Mid-quest stage transition (D_PHASE=2, D_50=8, D_51=9, mode=1), and invalid scene mode=1
        refused_cases = [
            ("results_screen", 4, 4, 4, 0, 2, 2, 4, 0xFFFF_FFFF),
            ("quest_failed", 4, 5, 0, rquest_ptr, 2, 1, 0, 600),
            ("already_abandoned", 4, 6, 6, rquest_ptr, 2, 1, 0, 600),
            ("stage_transition", 2, 8, 9, rquest_ptr, 1, 0, 0, 0),
            ("invalid_scene_mode", 4, 3, 4, rquest_ptr, 1, 0, 0, 600),
        ]
        for label, phase, b50, b51, a4, mode, end_step, substep, timer in refused_cases:
            for cmd in (1, 2):
                with self.subTest(label=label, cmd=cmd):
                    setup_scene(100107, phase, b50, b51, a4, mode, end_step, substep, timer)
                    w8(command_sym, cmd)
                    call_fn(free_render_sym)
                    self.assertEqual(r8(status_sym), 6)  # NOT_RUNNING
                    self.assertEqual(r8(depart_obj + 0x50), b50)
                    self.assertEqual(r32(quest_obj + 0xD68), 0)
                    self.assertEqual(r8(meal_on_sym), 0)


class ReleaseTests(unittest.TestCase):
    RELEASE = MOD / "release" / quest.MOD_NAME

    def test_release_ships_the_plugin_only(self):
        self.assertTrue((self.RELEASE / "romfs/nativeNX/plugins/quest_reset.nro").is_file())
        self.assertFalse((self.RELEASE / "cheats").exists(),
                         "the text cheats would fire L+R+Right a second time")

    @unittest.skipUnless((MOD / "plugin" / "quest_reset.nro").is_file(), "plugin not built locally")
    def test_shipped_nro_is_the_built_one(self):
        built = (MOD / "plugin" / "quest_reset.nro").read_bytes()
        shipped = (self.RELEASE / "romfs/nativeNX/plugins/quest_reset.nro").read_bytes()
        self.assertEqual(built, shipped, "run: python scripts/mod.py build quest-reset")


if __name__ == "__main__":
    unittest.main()
