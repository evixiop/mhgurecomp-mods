"""Offline tests for the MHGU 1.4.0 quest-reset / no-save text cheats.

The cheats are replayed with upstream Yuzu's real text parser and DMNT VM
(common/dmnt-vm/build/yuzu_vm.exe). No emulator, save file or live
process is touched.
"""

import subprocess
import sys
import unittest
from pathlib import Path

from mhgu.paths import DMNT_VM_EXE, MAIN_IMAGE

MOD = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(MOD / "scripts"))
import build_quest_reset as quest

NATIVE = DMNT_VM_EXE

MAIN_BASE = 0x08004000
QUEST_OBJECT = 0x30000000
DEPART_OBJECT = 0x31000000
FLOW_CELL = 0x32000000
FLOW_OBJECT = 0x33000000
BLOCK_OBJECT = 0x35000000
TIMER_OBJECT = 0x36000000
TIMER_CELL = 0x34000000
RANGES = ((0x0, 0x10000),
          (MAIN_BASE, 0x2147000),
          (QUEST_OBJECT, 0x1000), (DEPART_OBJECT, 0x1000),
          (FLOW_CELL, 0x1000), (FLOW_OBJECT, 0x2000),
          (BLOCK_OBJECT, 0x4000), (TIMER_OBJECT, 0x4000), (TIMER_CELL, 0x2000))


class Image:
    """Sparse image the native harness seeds from stdin."""

    def __init__(self):
        self.bytes = {}

    def word(self, address, value):
        for index in range(4):
            self.bytes[address + index] = value >> (index * 8) & 0xFF

    def half(self, address, value):
        for index in range(2):
            self.bytes[address + index] = value >> (index * 8) & 0xFF

    def byte(self, address, value):
        self.bytes[address] = value & 0xFF

    def quest_state(self, *, d68=0, d65=0, quest_state=1, quest_50=2, quest_51=0,
                    depart_state=1, depart_50=2, depart_51=0, depart_e0=0x12345678):
        self.word(MAIN_BASE + quest.QUEST, QUEST_OBJECT)
        self.word(MAIN_BASE + quest.DEPART, DEPART_OBJECT)
        self.word(MAIN_BASE + quest.FLOW, FLOW_CELL)
        self.word(FLOW_CELL, FLOW_OBJECT)
        self.word(QUEST_OBJECT + 0xD68, d68)
        self.byte(QUEST_OBJECT + 0xD65, d65)
        self.word(QUEST_OBJECT + 0x4C, quest_state)
        self.byte(QUEST_OBJECT + 0x50, quest_50)
        self.byte(QUEST_OBJECT + 0x51, quest_51)
        self.word(DEPART_OBJECT + 0x4C, depart_state)
        self.byte(DEPART_OBJECT + 0x50, depart_50)
        self.byte(DEPART_OBJECT + 0x51, depart_51)
        self.word(DEPART_OBJECT + 0xE0, depart_e0)
        self.word(MAIN_BASE + quest.HOOK_A, quest.HOOK_A_WORD)
        self.word(MAIN_BASE + quest.HOOK_B, quest.HOOK_B_WORD)
        self.word(MAIN_BASE + quest.COMMIT, quest.COMMIT_WORDS[0])
        self.word(MAIN_BASE + quest.COMMIT + 4, quest.COMMIT_WORDS[1])
        self.word(MAIN_BASE + quest.COMMIT + 8, quest.COMMIT_WORDS[2])
        return self

    def stage_state(self, *, d65=1, d68=0x12345678, depart_4c=4, depart_50=0,
                    depart_51=0, depart_a4=0):
        """The state the trigger leaves behind, seen by stage 1 / stage 2."""
        self.word(MAIN_BASE + quest.QUEST, QUEST_OBJECT)
        self.word(MAIN_BASE + quest.DEPART, DEPART_OBJECT)
        self.word(QUEST_OBJECT + 0xD68, d68)
        self.byte(QUEST_OBJECT + 0xD65, d65)
        self.word(QUEST_OBJECT + 0x1E0, 0)
        self.word(DEPART_OBJECT + 0x4C, depart_4c)
        self.byte(DEPART_OBJECT + 0x50, depart_50)
        self.byte(DEPART_OBJECT + 0x51, depart_51)
        self.word(DEPART_OBJECT + 0xA4, depart_a4)
        # stage 1 chain: *TIMER_HOLDER -> +0x3830 -> +0xBC
        self.word(MAIN_BASE + quest.TIMER_HOLDER, TIMER_OBJECT)
        self.word(TIMER_OBJECT + 0x3830, TIMER_CELL)
        self.half(TIMER_CELL + 0xBC, 0)
        # stage 2 chain: *STAGE2_OBJECT -> +0x1E0 / +0x1E4 / +0x384
        self.word(MAIN_BASE + quest.STAGE2_OBJECT, BLOCK_OBJECT)
        self.word(BLOCK_OBJECT + 0x1E0, 1)
        self.word(BLOCK_OBJECT + 0x1E4, 0x20)
        self.byte(BLOCK_OBJECT + 0x384, 1)
        self.word(MAIN_BASE + quest.HOOK_A, quest.ARM_NOP)
        self.word(MAIN_BASE + quest.HOOK_B, quest.ARM_NOP)
        self.word(MAIN_BASE + quest.COMMIT, quest.COMMIT_WORDS[0])
        self.word(MAIN_BASE + quest.COMMIT + 4, quest.COMMIT_WORDS[1])
        self.word(MAIN_BASE + quest.COMMIT + 8, quest.COMMIT_WORDS[2])
        return self

    def mid_quest(self):
        """A quest that is still running: the measured phase values, not the end state."""
        image = Image().quest_state(quest_state=0x200000, quest_50=0x35)
        return image


HOOK_WRITES = {quest.HOOK_A, quest.HOOK_B}
COMMIT_WRITES = {quest.COMMIT, quest.COMMIT + 4, quest.COMMIT + 8}
SAVE_TARGETS = COMMIT_WRITES


def only(writes, targets):
    """Keep only the writes that land on `targets`."""
    return {address: value for address, value in writes.items() if address in targets}


def run_native(keys, image):
    lines = [f"{MAIN_BASE} {keys} {len(image.bytes)} {len(RANGES)}"]
    lines += [f"{address} {length}" for address, length in RANGES]
    lines += [f"{address} {value}" for address, value in sorted(image.bytes.items())]
    payload = "\n".join(lines) + "\n" + quest.render() + "\0"
    result = subprocess.run([str(NATIVE)], input=payload, capture_output=True, text=True,
                            encoding="utf-8", timeout=60)
    if result.returncode != 0:
        raise AssertionError(f"native VM failed: {result.stderr.strip()}")
    writes = {}
    program = None
    for line in result.stdout.splitlines():
        if line.startswith("P "):
            program = tuple(int(part) for part in line.split()[1:])
        elif line.startswith("W "):
            _, address, size, value = line.split()
            writes[int(address) - MAIN_BASE if int(address) >= MAIN_BASE and
                   int(address) < MAIN_BASE + 0x2147000 else int(address)] = (int(size), int(value))
        else:
            raise AssertionError(f"unexpected native output: {line}")
    return program, writes


class StructureTests(unittest.TestCase):
    def test_generated_file_is_current(self):
        self.assertEqual(quest.OUTPUT.read_text(encoding="utf-8"), quest.render())

    def test_entries_fit_limits(self):
        quest.validate()
        total = 0
        for title, builder in quest.ENTRIES:
            words = builder()
            self.assertLessEqual(len(words), 0x100, title)
            total += len(words)
        self.assertLessEqual(total, 0x400)

    def test_every_entry_is_self_contained(self):
        """No conditional may span an entry boundary once entries are concatenated."""
        depth = 0
        for title, builder in quest.ENTRIES:
            depth = 0
            for group in quest.split_instructions(builder()):
                first = group[0]
                if first >> 24 == 0xC0 or first >> 28 in (1, 8):
                    depth += 1
                elif first == 0x20000000:
                    depth -= 1
                self.assertGreaterEqual(depth, 0, title)
            self.assertEqual(depth, 0, title)

    def test_diag_entry_is_balanced_and_fits(self):
        words = quest.diag_entry()
        quest.split_instructions(words)
        self.assertLessEqual(len(words), 0x100)

    def test_diag_installs_once(self):
        """Every tracer is guarded by its thunk, so the log is never re-zeroed."""
        groups = quest.split_instructions(quest.diag_entry())
        guards = [g for g in groups if g[0] >> 28 == 1]
        self.assertEqual(len(guards), len(quest.DIAG_HOOKS))
        for (_, thunk), guard in zip(quest.DIAG_HOOKS, guards):
            self.assertEqual(guard[1], thunk)

    def test_hook_and_thunk_words_match_the_dumped_image(self):
        self.assertEqual(quest.HOOK_A_WORD, 0xEB051152)
        self.assertEqual(quest.HOOK_B_WORD, 0xEB05114F)
        self.assertEqual(quest.COMMIT_WORDS, (0xE28FC604, 0xE28CCA47, 0xE5BCF7C4))
        self.assertEqual(quest.COMMIT_PATCH, (0xE3A00000, 0xE12FFF1E, 0xE1A00000))


def arm_imm(word):
    """A32 data-processing modified immediate: imm8 rotated right by 2*rot."""
    imm8, rot = word & 0xFF, (word >> 8) & 0xF
    return ((imm8 >> (2 * rot)) | (imm8 << (32 - 2 * rot))) & 0xFFFFFFFF if rot else imm8


@unittest.skipUnless(MAIN_IMAGE.is_file(), "extracted main memory.bin is missing")
class ImageTests(unittest.TestCase):
    """Re-check every patched code word against the 1.4.0 main image (AGENTS.md 3.8)."""

    @classmethod
    def setUpClass(cls):
        from mhgu.image import branch_target, section, u32
        cls.image = MAIN_IMAGE.read_bytes()
        cls.u32 = staticmethod(lambda offset: u32(cls.image, offset))
        cls.branch_target = staticmethod(branch_target)
        cls.section = staticmethod(section)

    def test_meal_hooks_are_the_two_clear_calls(self):
        for hook, word, accessor in ((quest.HOOK_A, quest.HOOK_A_WORD, quest.MEAL_ACCESSOR_A),
                                     (quest.HOOK_B, quest.HOOK_B_WORD, quest.MEAL_ACCESSOR_B)):
            with self.subTest(hex(hook)):
                self.assertEqual(self.u32(hook), word)
                self.assertEqual(self.branch_target(hook, word), quest.MEAL_CLEAR)
                previous = self.u32(hook - 4)
                self.assertEqual(previous >> 24, 0xEB)
                self.assertEqual(self.branch_target(hook - 4, previous), accessor)

    def test_commit_thunk_words_and_got_slot(self):
        words = tuple(self.u32(quest.COMMIT + 4 * index) for index in range(3))
        self.assertEqual(words, quest.COMMIT_WORDS)
        self.assertEqual(self.section(quest.COMMIT), "text")
        self.assertEqual((quest.COMMIT - quest.PLT_FIRST) % 12, 0)
        self.assertEqual((quest.COMMIT - quest.PLT_FIRST) // 12, 349)
        # add ip, pc, #A ; add ip, ip, #B ; ldr pc, [ip, #C]!
        self.assertEqual(words[0] & 0xFFFFF000, 0xE28FC000)
        self.assertEqual(words[1] & 0xFFFFF000, 0xE28CC000)
        self.assertEqual(words[2] & 0xFFFFF000, 0xE5BCF000)
        got = quest.COMMIT + 8 + arm_imm(words[0]) + arm_imm(words[1]) + (words[2] & 0xFFF)
        self.assertEqual(got, quest.COMMIT_GOT)
        self.assertEqual(self.section(got), "data")

    def test_globals_live_in_data_or_bss(self):
        for name in ("QUEST", "DEPART", "FLOW", "TIMER_HOLDER", "STAGE2_OBJECT"):
            with self.subTest(name):
                self.assertIn(self.section(getattr(quest, name)), ("data", "bss"))

    def test_diag_gap_is_unused(self):
        """The (disabled) tracers must land in the zero padding after .text."""
        end = quest.DIAG_CODE + len(quest.DIAG_HOOKS) * quest.DIAG_STRIDE
        self.assertEqual(self.section(quest.DIAG_CODE), "?")
        self.assertLessEqual(end, 0x13F2000)
        self.assertEqual(self.image[quest.DIAG_CODE:end], bytes(end - quest.DIAG_CODE))


@unittest.skipUnless(NATIVE.exists(), "native Yuzu VM harness is not built")
class VmTests(unittest.TestCase):
    """Each stage of the three-tick state machine, replayed on the real VM."""

    def test_stage0_trigger(self):
        _, writes = run_native(quest.KEY_RESET, Image().quest_state())
        self.assertEqual({a: v for a, v in writes.items() if a not in HOOK_WRITES}, {
            QUEST_OBJECT + 0xD68: (4, 0x12345678),
            QUEST_OBJECT + 0xD65: (1, 1),
            DEPART_OBJECT + 0xD0: (4, 0x258),
            FLOW_OBJECT + 0x1B88: (1, 2),
            DEPART_OBJECT + 0x51: (1, 6),
            DEPART_OBJECT + 0x50: (1, 6),
            DEPART_OBJECT + 0x4C: (4, 3),
        })
        self.assertEqual(only(writes, HOOK_WRITES), {
            quest.HOOK_A: (4, quest.ARM_NOP),
            quest.HOOK_B: (4, quest.ARM_NOP),
        })

    def test_stage0_idle_tick_writes_nothing(self):
        """Hooks already original: the conditional restore must not touch code."""
        _, writes = run_native(0, Image().quest_state())
        self.assertEqual(writes, {})

    def test_stage0_restores_patched_hooks(self):
        image = Image().quest_state()
        image.word(MAIN_BASE + quest.HOOK_A, quest.ARM_NOP)
        image.word(MAIN_BASE + quest.HOOK_B, quest.ARM_NOP)
        _, writes = run_native(0, image)
        self.assertEqual(writes, {
            quest.HOOK_A: (4, quest.HOOK_A_WORD),
            quest.HOOK_B: (4, quest.HOOK_B_WORD),
        })

    def test_stage0_restores_only_the_patched_hook(self):
        image = Image().quest_state()
        image.word(MAIN_BASE + quest.HOOK_B, quest.ARM_NOP)
        _, writes = run_native(0, image)
        self.assertEqual(writes, {quest.HOOK_B: (4, quest.HOOK_B_WORD)})

    def test_stage0_guard_blocks_the_trigger(self):
        for name, override in (("departure 4C", {"depart_state": 4}),
                               ("departure 50", {"depart_50": 0}),
                               ("departure 51", {"depart_51": 6}),
                               ("departure ptr", {"depart_e0": 0}),
                               ("quest flags", {"d65": 1})):
            with self.subTest(name):
                _, writes = run_native(quest.KEY_RESET, Image().quest_state(**override))
                self.assertEqual(writes, {})

    def test_stage0_is_skipped_while_a_reset_is_in_flight(self):
        """`quest+0xD68 != 0` means a reset is already pending: no hook restore."""
        _, writes = run_native(0, Image().quest_state(d68=0x10))
        self.assertEqual(writes, {})

    def test_stage1_clears_the_wait_timer(self):
        image = Image().stage_state()
        image.half(TIMER_CELL + 0xBC, 300)
        _, writes = run_native(0, image)
        self.assertEqual(writes, {
            TIMER_CELL + 0xBC: (2, 0),
            QUEST_OBJECT + 0xD65: (1, 2),
        })

    def test_stage1_needs_departure_phase_4(self):
        image = Image().stage_state(depart_4c=3)
        image.half(TIMER_CELL + 0xBC, 300)
        _, writes = run_native(0, image)
        self.assertEqual(writes, {})

    def test_stage1_ignores_a_timer_outside_the_window(self):
        for value in (0, 601):
            with self.subTest(value):
                image = Image().stage_state()
                image.half(TIMER_CELL + 0xBC, value)
                _, writes = run_native(0, image)
                self.assertEqual(writes, {})

    def test_stage2_marks_the_quest_finished(self):
        image = Image().stage_state(d65=2, depart_4c=0, depart_50=0, depart_51=0, depart_a4=0)
        _, writes = run_native(0, image)
        self.assertEqual(writes, {
            QUEST_OBJECT + 0xD65: (1, 0x0D),
            BLOCK_OBJECT + 0x1E4: (4, 8),
            BLOCK_OBJECT + 0x1E0: (4, 2),
            QUEST_OBJECT + 0x1E0: (4, 4),
        })

    def test_stage2_waits_for_the_departure_object_to_go_idle(self):
        _, writes = run_native(0, Image().stage_state(d65=2))
        self.assertEqual(writes, {})

    def test_no_save_toggle(self):
        _, writes = run_native(quest.KEY_SAVE_ON, Image().quest_state())
        self.assertEqual(only(writes, SAVE_TARGETS), {
            quest.COMMIT: (4, quest.COMMIT_PATCH[0]),
            quest.COMMIT + 4: (4, quest.COMMIT_PATCH[1]),
            quest.COMMIT + 8: (4, quest.COMMIT_PATCH[2]),
        })

    def test_no_save_restore_chord(self):
        image = Image().quest_state()
        for offset, word in enumerate(quest.COMMIT_PATCH):
            image.word(MAIN_BASE + quest.COMMIT + offset * 4, word)
        _, writes = run_native(quest.KEY_SAVE_OFF, image)
        self.assertEqual(only(writes, SAVE_TARGETS), {
            quest.COMMIT: (4, quest.COMMIT_WORDS[0]),
            quest.COMMIT + 4: (4, quest.COMMIT_WORDS[1]),
            quest.COMMIT + 8: (4, quest.COMMIT_WORDS[2]),
        })

    def test_no_save_is_idempotent(self):
        image = Image().quest_state()
        for offset, word in enumerate(quest.COMMIT_PATCH):
            image.word(MAIN_BASE + quest.COMMIT + offset * 4, word)
        _, writes = run_native(quest.KEY_SAVE_ON, image)
        self.assertEqual(only(writes, SAVE_TARGETS), {})


if __name__ == "__main__":
    unittest.main()
