"""Offline DMNT/ARM regression tests; no emulator, saves or live process access."""

import itertools
import re
import struct
import sys
import unittest

from mhgu.paths import TEST_DEPS, mod_dir

MOD = mod_dir("monster-freeze")
sys.path.insert(0, str(MOD / "scripts"))
sys.path.insert(0, str(TEST_DEPS))
import build_monster_freeze as freeze

try:
    import unicorn as uc
    from unicorn import arm_const as ar
except ImportError:
    uc = ar = None

MAIN_BASES = (0x204000, 0x08004000, 0x18004000)
MANAGER = 0x30001000
ACTORS = tuple(0x31000000 + index * 0x10000 for index in range(10))
PARAMS = tuple(0x32000000 + index * 0x10000 for index in range(10))
STACK, CALLBACK, STOP = 0x35008000, 0x36000000, 0x36001000
# Synthetic hit-queue fields, not reverse-engineered MHGU actor offsets.
HEALTH, PENDING_DAMAGE, HIT_MARKER, HIT_COUNT, UPDATE_COUNT = 0x100, 0x104, 0x108, 0x10C, 0x110


def parse(text):
    """Strict line/entry/scoping checks for the DMNT instructions used here."""
    entries, scopes, loops = [], [], []
    for line in text.splitlines():
        if not line:
            continue
        if line.startswith(("[", "{")):
            if scopes or loops:
                raise ValueError("Unclosed entry")
            if line[-1] != ("]" if line[0] == "[" else "}"):
                raise ValueError("Malformed title")
            if not 0 < len(line[1:-1].encode("ascii")) <= 63:
                raise ValueError("Invalid title length")
            entries.append([])
            continue
        tokens = line.split()
        if not entries or not all(re.fullmatch("[0-9A-F]{8}", token) for token in tokens):
            raise ValueError("Malformed cheat line")
        words = tuple(int(token, 16) for token in tokens)
        op, family, width = words[0], words[0] >> 28, words[0] >> 24 & 15
        if op >> 24 == 0xC0:
            width, operand = op >> 20 & 15, op >> 8 & 15
            count = {0: 2, 1: 1, 2: 2, 3: 1,
                     4: 3 if width == 8 else 2, 5: 1}.get(operand)
            if op >> 16 & 15 not in range(1, 7) or width not in (1, 4, 8):
                raise ValueError("Invalid register comparison")
            scopes.append(False)
        elif family in (0, 1):
            count = 4 if width == 8 else 3
            if width not in (4, 8):
                raise ValueError("Invalid static width")
            if family == 1:
                if op >> 16 & 15 != 5:
                    raise ValueError("Unexpected memory comparison")
                scopes.append(False)
        elif family == 2:
            count = 1
            if not scopes or op not in (0x20000000, 0x21000000):
                raise ValueError("Unmatched conditional terminator")
            if op == 0x21000000:
                if scopes[-1]:
                    raise ValueError("Repeated else")
                scopes[-1] = True
            else:
                scopes.pop()
        elif family == 3:
            # R0 works in both the documented and legacy Yuzu loop decoders.
            if op not in (0x30000000, 0x31000000):
                raise ValueError("Nonportable loop register")
            count = 2 if op == 0x30000000 else 1
            if count == 2:
                if loops or words[1] == 0:
                    raise ValueError("Nested/empty R0 loop")
                loops.append(True)
            elif not loops:
                raise ValueError("Unmatched loop end")
            else:
                loops.pop()
        elif family == 4:
            count = 3
            if op & 0xFFF0FFFF != 0x40000000:
                raise ValueError("Invalid register load")
        elif family == 5:
            count = 2
            if width not in (1, 4, 8) or op >> 12 & 15 not in (0, 1):
                raise ValueError("Unsupported legacy Yuzu load")
        elif family == 7:
            count = 2
            if width != 4 or op >> 12 & 15 not in (0, 1):
                raise ValueError("Unexpected legacy arithmetic")
        elif family == 8:
            count = 1
            scopes.append(False)
        elif family == 9:
            count = 2 if op >> 8 & 15 else 1
            if width != 4 or op >> 20 & 15 not in (0, 5, 8, 9):
                raise ValueError("Unexpected arithmetic")
        elif family == 10:
            count = 2 if op >> 8 & 15 in (2, 4, 5) else 1
            if width not in (4, 8) or op >> 8 & 15 not in (0, 1, 2, 3, 4, 5):
                raise ValueError("Unexpected register store")
        else:
            raise ValueError(f"Unsupported instruction: {op:08X}")
        if len(words) != count:
            raise ValueError("Wrong operand count")
        entries[-1].append(words)
    if not entries or scopes or loops:
        raise ValueError("Incomplete cheat")
    counts = [sum(len(command) for command in entry) for entry in entries]
    if any(count > 256 for count in counts) or sum(counts) > 1024:
        raise ValueError("DMNT capacity exceeded")
    return entries


class Memory:
    def __init__(self, base):
        self.base, self.data, self.reads, self.writes = base, {}, [], []
        self.ranges = [(base, 0x2147000), (MANAGER, 0x1000)]
        self.ranges += [(actor, 0x10000) for actor in ACTORS]
        self.ranges += [(parameter, 0x10000) for parameter in PARAMS]

    def seed(self, address, value, width=4):
        for index in range(width):
            self.data[address + index] = value >> (index * 8) & 255

    def put(self, address, data):
        for index, value in enumerate(data):
            self.data[address + index] = value

    def read(self, address, width=4):
        if not any(start <= address and address + width <= start + size for start, size in self.ranges):
            raise ValueError(f"Unsafe read: {address:016X}/{width}")
        self.reads.append((address, width))
        return sum(self.data.get(address + index, 0) << (index * 8) for index in range(width))

    def bytes(self, address, size):
        return bytes(self.data.get(address + index, 0) for index in range(size))

    def write(self, address, value, width):
        self.read(address, width)
        self.seed(address, value, width)
        self.writes.append((address, value, width))


def execute(entries, memory, *, keys=0, poison=True):
    """The actual legacy Yuzu behavior: Type5 retains unrequested high bytes."""
    registers = [0xAABBCCDD99880000 + index if poison else 0 for index in range(16)]
    first_write, steps = len(memory.writes), 0
    comparisons = {1: lambda a, b: a > b, 2: lambda a, b: a >= b,
                   3: lambda a, b: a < b, 4: lambda a, b: a <= b,
                   5: lambda a, b: a == b, 6: lambda a, b: a != b}
    for entry in entries:
        scopes, loop_start, pc = [], None, 0
        while pc < len(entry):
            steps += 1
            if steps > 30000:
                raise ValueError("Nonterminating VM")
            command = entry[pc]
            op, family, width = command[0], command[0] >> 28, command[0] >> 24 & 15
            active = all(scopes)
            register = op >> 16 & 15
            if family == 2:
                if op == 0x21000000:
                    scopes[-1] = not scopes[-1] if all(scopes[:-1]) else False
                else:
                    scopes.pop()
            elif family in (1, 8) or op >> 24 == 0xC0:
                matched = False
                if active:
                    if family == 8:
                        matched = keys & (op & 0x0FFFFFFF) == op & 0x0FFFFFFF
                    elif family == 1:
                        value = memory.read(memory.base + command[1], width)
                        matched = value == command[2]
                    else:
                        width, comparison = op >> 20 & 15, op >> 16 & 15
                        mask = (1 << (width * 8)) - 1
                        left = registers[op >> 12 & 15] & mask
                        operand, argument = op >> 8 & 15, op >> 4 & 15
                        if operand == 0:
                            right = memory.read(memory.base + command[1], width)
                        elif operand == 1:
                            right = memory.read(memory.base + registers[op & 15], width)
                        elif operand == 2:
                            right = memory.read(registers[argument] + command[1], width)
                        elif operand == 3:
                            right = memory.read(registers[argument] + registers[op & 15], width)
                        elif operand == 4:
                            right = command[1] if width != 8 else command[1] << 32 | command[2]
                        elif operand == 5:
                            right = registers[argument] & mask
                        matched = comparisons[comparison](left, right)
                scopes.append(matched)
            elif active:
                if family == 0:
                    value = command[2] if width == 4 else command[2] << 32 | command[3]
                    memory.write(memory.base + registers[register] + command[1], value, width)
                elif family == 3:
                    if op == 0x30000000:
                        registers[0], loop_start = command[1], pc
                    else:
                        registers[0] -= 1
                        if registers[0]:
                            pc = loop_start
                        else:
                            loop_start = None
                elif family == 4:
                    registers[register] = command[1] << 32 | command[2]
                elif family == 5:
                    address = registers[register] if op >> 12 & 15 else memory.base
                    value = memory.read(address + command[1], width)
                    mask = (1 << (width * 8)) - 1
                    registers[register] = registers[register] & ~mask | value
                elif family == 7:
                    sign = -1 if op >> 12 & 15 else 1
                    registers[register] = (registers[register] + sign * command[1]) & 0xFFFFFFFF
                elif family == 9:
                    operation, left = op >> 20 & 15, registers[op >> 12 & 15] & 0xFFFFFFFF
                    right = command[1] if op >> 8 & 15 else registers[op >> 4 & 15] & 0xFFFFFFFF
                    registers[register] = {0: lambda: left + right, 5: lambda: left & right,
                                           8: lambda: left ^ right, 9: lambda: left}[operation]() & 0xFFFFFFFF
                elif family == 10:
                    mode = op >> 8 & 15
                    address = registers[register]
                    if mode == 1:
                        address += registers[op >> 4 & 15]
                    elif mode == 2:
                        address += command[1]
                    elif mode in (3, 4, 5):
                        address = memory.base + (registers[register] if mode in (3, 5) else 0)
                    if mode in (4, 5):
                        address += command[1]
                    memory.write(address, registers[op >> 20 & 15] & ((1 << (width * 8)) - 1), width)
                    if op >> 12 & 15:
                        registers[register] += width
                else:
                    raise ValueError("Unexpected active instruction")
            pc += 1
        if scopes or loop_start is not None:
            raise ValueError("Incomplete VM execution")
    return memory.writes[first_write:]


def fixture(base=MAIN_BASES[1], layout=(2, 2, 2, 1, 0, 0, 0, 0, 0, 0)):
    memory = Memory(base)
    for address, word in freeze.EVIDENCE.items():
        memory.seed(base + address, word)
    memory.seed(base + freeze.MANAGER_ROOT, MANAGER)
    for index, kind in enumerate(layout):
        actor = ACTORS[index]
        memory.seed(MANAGER + freeze.SLOTS + 4 * index, actor if kind else 0)
        memory.seed(actor + freeze.CLASS_FLAG, int(kind == 1), 1)
        memory.seed(actor + freeze.MOTION_COUNT, index + 1)
        memory.seed(actor + 0xC, 2)
        memory.seed(actor + freeze.PARAM_POINTER, PARAMS[index])
        memory.seed(actor + 0xF0, 1)
        memory.seed(actor + 0x1C, 0x40000000)
        memory.seed(actor + 0xCAB8, 0x3F800000)
        memory.seed(actor + HEALTH, 1000)
        memory.put(actor + 0x40, bytes((index * 29 + byte) & 255 for byte in range(32)))
        memory.put(PARAMS[index], memory.bytes(actor + freeze.POSITION, 12))
        memory.put(PARAMS[index] + 0x40, memory.bytes(actor + freeze.POSITION, 12))
    return memory


class VmTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.text = freeze.build_original_cheat()
        cls.delivery = freeze.build_cheat()
        cls.entries = parse(cls.text)
        cls.original = (MOD / "tests/fixtures/monster_freeze_original.txt").read_text(encoding="ascii")

    def test_delivery_is_generated_and_original_fixture_is_preserved(self):
        self.assertEqual(freeze.CHEAT.read_bytes(), self.delivery.encode("ascii"))
        self.assertEqual(self.text, self.original)
        self.assertEqual(len(self.entries), 1)
        self.assertEqual([sum(map(len, entry)) for entry in self.entries], [76])
        entries = parse(self.delivery)
        self.assertEqual([sum(map(len, entry)) for entry in entries], [243, 82, 246])
        self.assertNotIn("{", self.delivery)

    def test_installation_check_accepts_all_entries_crlf_and_renamed_title(self):
        freeze.check_installation(self.delivery.replace("\n", "\r\n").encode("ascii"), self.delivery)
        renamed = self.delivery.replace(f"[{freeze.TITLE}]", "[Motion and position freeze]", 1)
        freeze.check_installation(renamed.encode("ascii"), self.delivery)

    def test_installation_check_rejects_old_runtime_and_missing_entry(self):
        old_runtime = "[Full freeze runtime (required)]\n04000000 013F1F38 46525A32\n\n"
        for text in (old_runtime + self.delivery, self.text, ""):
            with self.assertRaisesRegex(ValueError, "all three"):
                freeze.check_installation(text.encode("ascii"), self.delivery)

    def test_installation_check_rejects_changed_code_and_bom(self):
        with self.assertRaisesRegex(ValueError, "differs"):
            freeze.check_installation(self.delivery.replace("A4BD0000", "A4BD0300").encode("ascii"), self.delivery)
        with self.assertRaisesRegex(ValueError, "without a BOM"):
            freeze.check_installation(b"\xEF\xBB\xBF" + self.delivery.encode("ascii"), self.delivery)

    def test_buttons_and_large_selection(self):
        layout = (1, 0, 2, 0, 1, 2, 2, 0, 2, 1)
        for base, selected in itertools.product(MAIN_BASES, itertools.product((0, 1), repeat=4)):
            with self.subTest(base=base, selected=selected):
                keys = sum(bit for present, bit in zip(selected, (0x40, 0x80, freeze.UP, freeze.DOWN)) if present)
                memory = fixture(base, layout)
                before = dict(memory.data)
                writes = execute(self.entries, memory, keys=keys | 0x100)
                wanted = list(range(1, 11))
                if keys & freeze.SHOULDERS == freeze.SHOULDERS:
                    value = 1 if keys & freeze.DOWN else 0 if keys & freeze.UP else None
                    if value is not None:
                        wanted[2] = wanted[5] = value
                self.assertEqual([memory.read(actor + freeze.MOTION_COUNT) for actor in ACTORS], wanted)
                allowed = {actor + freeze.MOTION_COUNT + byte for actor in (ACTORS[2], ACTORS[5]) for byte in range(4)}
                self.assertEqual({address: value for address, value in memory.data.items() if address not in allowed},
                                 {address: value for address, value in before.items() if address not in allowed})
                self.assertTrue(all(address in allowed and width == 4 for address, _, width in writes))

    def test_every_raw_slot_and_two_monster_limit(self):
        for base, positions in itertools.product(MAIN_BASES, itertools.combinations(range(10), 2)):
            layout = tuple(2 if index in positions else 1 if index % 2 else 0 for index in range(10))
            memory = fixture(base, layout)
            execute(self.entries, memory, keys=0x20C0)
            wanted = [0 if index in positions else index + 1 for index in range(10)]
            self.assertEqual([memory.read(actor + freeze.MOTION_COUNT) for actor in ACTORS], wanted)

    def test_already_frozen_actor_still_counts_toward_selection_limit(self):
        memory = fixture()
        memory.seed(ACTORS[0] + freeze.MOTION_COUNT, 0)
        writes = execute(self.entries, memory, keys=0x20C0)
        self.assertEqual(writes, [(ACTORS[1] + freeze.MOTION_COUNT, 0, 4)])
        self.assertEqual(memory.read(ACTORS[2] + freeze.MOTION_COUNT), 3)
        self.assertFalse(execute(self.entries, memory, keys=0x20C0))

    def test_freeze_persists_without_buttons_and_down_wins(self):
        memory = fixture()
        execute(self.entries, memory, keys=0x20C0)
        for keys in (0, freeze.UP, 0x2040, 0x2080, freeze.SHOULDERS, 0x20C0):
            self.assertFalse(execute(self.entries, memory, keys=keys))
            self.assertEqual([memory.read(actor + freeze.MOTION_COUNT) for actor in ACTORS[:2]], [0, 0])
        execute(self.entries, memory, keys=0xA0C0)
        self.assertEqual([memory.read(actor + freeze.MOTION_COUNT) for actor in ACTORS[:2]], [1, 1])
        self.assertFalse(execute(self.entries, memory))
        self.assertFalse(execute(self.entries, memory, keys=0x80C0))

    def test_restore_uses_original_literal_one_without_rolling_back_damage(self):
        for count in (0, 1, 2, 4, 16, 0x100):
            memory = fixture()
            memory.seed(ACTORS[0] + freeze.MOTION_COUNT, count)
            execute(self.entries, memory, keys=0x20C0)
            memory.seed(ACTORS[0] + HEALTH, 700)
            memory.seed(ACTORS[0] + HIT_COUNT, 12)
            writes = execute(self.entries, memory, keys=0x80C0)
            self.assertEqual(memory.read(ACTORS[0] + freeze.MOTION_COUNT), 1)
            self.assertEqual(memory.read(ACTORS[0] + HEALTH), 700)
            self.assertEqual(memory.read(ACTORS[0] + HIT_COUNT), 12)
            self.assertEqual({address for address, _, _ in writes},
                             {actor + freeze.MOTION_COUNT for actor in ACTORS[:2]})

    def test_null_manager_empty_slots_and_small_monsters(self):
        for layout in ((0,) * 10, (1,) * 10):
            memory = fixture(layout=layout)
            self.assertFalse(execute(self.entries, memory, keys=0x20C0))
        memory = fixture()
        memory.seed(memory.base + freeze.MANAGER_ROOT, 0)
        self.assertFalse(execute(self.entries, memory, keys=0x20C0))
        self.assertFalse(any(address >= MANAGER for address, _ in memory.reads))

    def test_original_instruction_guards_reject_conflicts_without_writes(self):
        for address in freeze.ORIGINAL:
            memory = fixture()
            memory.seed(memory.base + address, memory.read(memory.base + address) ^ 1)
            self.assertFalse(execute(self.entries, memory, keys=0x20C0))

    def test_only_motion_counts_are_written_never_executable_hooks(self):
        memory = fixture()
        for keys in (0x20C0, 0, 0x20C0, 0x80C0):
            execute(self.entries, memory, keys=keys)
        self.assertEqual({address for address, _, _ in memory.writes},
                         {actor + freeze.MOTION_COUNT for actor in ACTORS[:2]})
        for address, word in freeze.EVIDENCE.items():
            self.assertEqual(memory.read(memory.base + address), word)

    def test_pointer_loads_work_with_legacy_high_register_bytes(self):
        for base, poison in itertools.product(MAIN_BASES, (False, True)):
            memory = fixture(base)
            execute(self.entries, memory, keys=0x20C0, poison=poison)
            self.assertEqual([memory.read(actor + freeze.MOTION_COUNT) for actor in ACTORS[:2]], [0, 0])

    def test_bad_source_is_rejected(self):
        for text in (self.text.replace("30000000", "30010000", 1),
                     self.text.replace("20000000", "", 1), "\ufeff" + self.text):
            with self.assertRaises(ValueError):
                parse(text)


@unittest.skipUnless(uc, "Install mods/monster-freeze/tests/requirements.txt for ARM instruction replay")
class ArmTests(unittest.TestCase):
    def machine(self, memory):
        machine = uc.Uc(uc.UC_ARCH_ARM, uc.UC_MODE_ARM)
        pages = {address & ~0xFFF for address in (*memory.data, CALLBACK, STOP, STACK - 0x1000, STACK)}
        for page in sorted(pages):
            machine.mem_map(page, 0x1000)
            machine.mem_write(page, memory.bytes(page, 0x1000))
        # Model damage consumption and hit-marker cleanup inside an update.
        # Blocking this entire callback prevents subsequent synthetic hits.
        callback = (0xE5902104, 0xE5903100, 0xE0433002, 0xE5803100,
                    0xE3520000, 0x1590310C, 0x12833001, 0x1580310C,
                    0xE3A02000, 0xE5802104, 0xE5802108, 0xE5903110,
                    0xE2833001, 0xE5803110, 0xE12FFF1E)
        machine.mem_write(CALLBACK, struct.pack(f"<{len(callback)}I", *callback))
        machine.reg_write(ar.UC_ARM_REG_CPSR, 0xA80F0010)
        self.initial = {getattr(ar, f"UC_ARM_REG_R{index}"): 0x11110000 + index for index in range(13)}
        for register, value in self.initial.items():
            machine.reg_write(register, value)
        for index in range(16):
            machine.reg_write(getattr(ar, f"UC_ARM_REG_D{index}"), 0x123456789ABC0000 + index)
        machine.reg_write(ar.UC_ARM_REG_SP, STACK)
        machine.reg_write(ar.UC_ARM_REG_LR, STOP)
        self.calls = []
        machine.hook_add(uc.UC_HOOK_CODE, lambda cpu, address, size, data: self.calls.append(address))
        return machine

    def call(self, machine, memory, actor, site):
        machine.reg_write(ar.UC_ARM_REG_R0, actor)
        machine.reg_write(ar.UC_ARM_REG_R1, CALLBACK)
        start = memory.base + site
        machine.emu_start(start, start + 4, count=100)
        self.assertEqual(machine.reg_read(ar.UC_ARM_REG_PC), start + 4)
        self.assertEqual(machine.reg_read(ar.UC_ARM_REG_SP), STACK)
        for index in range(4, 13):
            register = getattr(ar, f"UC_ARM_REG_R{index}")
            self.assertEqual(machine.reg_read(register), self.initial[register])
        for index in range(16):
            self.assertEqual(machine.reg_read(getattr(ar, f"UC_ARM_REG_D{index}")), 0x123456789ABC0000 + index)

    def word(self, machine, address):
        return struct.unpack("<I", machine.mem_read(address, 4))[0]

    def test_all_dispatches_continue_running_for_frozen_monsters(self):
        entries = parse(freeze.build_original_cheat())
        for base, ordinal, site in itertools.product(MAIN_BASES, range(2), freeze.UPDATE_SITES):
            with self.subTest(base=base, ordinal=ordinal, site=site):
                memory = fixture(base)
                actor = ACTORS[ordinal]
                pose = memory.bytes(actor + 0x40, 32)
                execute(entries, memory, keys=0x20C0)
                memory.seed(actor + PENDING_DAMAGE, 7)
                memory.seed(actor + HIT_MARKER, 1)
                machine = self.machine(memory)
                self.call(machine, memory, actor, site)
                self.assertIn(CALLBACK, self.calls)
                self.assertEqual(self.word(machine, actor + HEALTH), 993)
                self.assertEqual(self.word(machine, actor + HIT_MARKER), 0)
                self.assertEqual(self.word(machine, actor + HIT_COUNT), 1)
                self.assertEqual(self.word(machine, actor + freeze.MOTION_COUNT), 0)
                self.assertEqual(bytes(machine.mem_read(actor + 0x40, 32)), pose)

    def test_repeated_synthetic_hits_are_processed_and_rearmed_while_frozen(self):
        memory = fixture()
        execute(parse(freeze.build_original_cheat()), memory, keys=0x20C0)
        machine = self.machine(memory)
        actor = ACTORS[0]
        for shot in range(1, 21):
            self.assertEqual(self.word(machine, actor + HIT_MARKER), 0)
            machine.mem_write(actor + PENDING_DAMAGE, struct.pack("<I", 25))
            machine.mem_write(actor + HIT_MARKER, struct.pack("<I", 1))
            self.call(machine, memory, actor, freeze.UPDATE_SITES[(shot - 1) % len(freeze.UPDATE_SITES)])
            self.assertEqual(self.word(machine, actor + HEALTH), 1000 - 25 * shot)
            self.assertEqual(self.word(machine, actor + HIT_COUNT), shot)
            self.assertEqual(self.word(machine, actor + UPDATE_COUNT), shot)
            self.assertEqual(self.word(machine, actor + PENDING_DAMAGE), 0)
            self.assertEqual(self.word(machine, actor + HIT_MARKER), 0)
            self.assertEqual(self.word(machine, actor + freeze.MOTION_COUNT), 0)

    def test_unselected_and_restored_monsters_keep_native_dispatch(self):
        entries = parse(freeze.build_original_cheat())
        for site, restore in itertools.product(freeze.UPDATE_SITES, (False, True)):
            memory = fixture()
            execute(entries, memory, keys=0x20C0)
            if restore:
                execute(entries, memory, keys=0x80C0)
            actor = ACTORS[0] if restore else ACTORS[2]
            machine = self.machine(memory)
            self.call(machine, memory, actor, site)
            self.assertIn(CALLBACK, self.calls)
            self.assertEqual(self.word(machine, actor + UPDATE_COUNT), 1)

    @unittest.skipUnless((freeze.NSO / "memory.bin").exists(), "Extract MHGU 1.4.0 for native game replay")
    def test_real_motion_layer_prefix_returns_for_zero_count_only(self):
        image = freeze.check_source()
        for base, locked in itertools.product(MAIN_BASES, (False, True)):
            memory = fixture(base)
            execute(parse(freeze.build_original_cheat()), memory, keys=0x20C0 if locked else 0)
            memory.put(base + 0x951168, image[0x951168:0x9511B8])
            machine = self.machine(memory)
            machine.reg_write(ar.UC_ARM_REG_R0, ACTORS[0])
            start, end = base + 0x951168, STOP if locked else base + 0x951184
            machine.emu_start(start, end, count=100)
            self.assertEqual(machine.reg_read(ar.UC_ARM_REG_PC), end)
            self.assertEqual(machine.reg_read(ar.UC_ARM_REG_SP), STACK if locked else STACK - 16)

    @unittest.skipUnless((freeze.NSO / "memory.bin").exists(), "Extract MHGU 1.4.0 for native game replay")
    def test_real_enemy_update_counter_continues_while_frozen(self):
        image = freeze.check_source()
        for base, locked in itertools.product(MAIN_BASES, (False, True)):
            memory = fixture(base)
            execute(parse(freeze.build_original_cheat()), memory, keys=0x20C0 if locked else 0)
            memory.put(base + 0xC9EB8, image[0xC9EB8:0xC9F38])
            machine = self.machine(memory)
            machine.reg_write(ar.UC_ARM_REG_C1_C0_2, 0xF << 20)
            machine.reg_write(ar.UC_ARM_REG_FPEXC, 1 << 30)
            for tick in range(1, 11):
                machine.reg_write(ar.UC_ARM_REG_R0, ACTORS[0])
                machine.reg_write(ar.UC_ARM_REG_R1, base + 0xC9EB8)
                start, end = base + freeze.UPDATE_SITES[0], base + 0xC9F34
                machine.emu_start(start, end, count=100)
                self.assertEqual(machine.reg_read(ar.UC_ARM_REG_PC), end)
                timer = struct.unpack("<f", machine.mem_read(ACTORS[0] + 0xCAB8, 4))[0]
                self.assertEqual(timer, 1.0 + 2.0 * tick)
            self.assertEqual(self.word(machine, ACTORS[0] + freeze.MOTION_COUNT), 0 if locked else 1)


if __name__ == "__main__":
    unittest.main(verbosity=2)
