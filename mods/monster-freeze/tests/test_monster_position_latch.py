"""Position-latch regressions using DMNT and native ARM, not a live quest."""

import itertools
import struct
import unittest

import test_monster_freeze as base

freeze = base.freeze


def fixture(address_base=base.MAIN_BASES[1], layout=(2, 2, 2, 1, 0, 0, 0, 0, 0, 0)):
    memory = base.fixture(address_base, layout)
    for index, (actor, parameter) in enumerate(zip(base.ACTORS, base.PARAMS)):
        xyz = struct.pack("<3f", 100.0 + 30 * index, 4.0 + index, -200.0 - 20 * index)
        memory.put(actor + freeze.POSITION, xyz)
        memory.put(actor + freeze.ROOT_POSITION, xyz)
        memory.put(parameter, xyz)
        memory.put(parameter + freeze.POSITION, xyz)
        for axis, offset in enumerate(freeze.WORLD_TRANSLATION):
            memory.put(actor + offset, xyz[4 * axis:4 * axis + 4])
    return memory


class PositionVmTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.entries = base.parse(freeze.build_cheat())

    def execute(self, memory, keys=0, entries=None):
        return base.execute(self.entries if entries is None else entries, memory, keys=keys)

    def actors(self, memory):
        return [memory.read(actor + freeze.MOTION_COUNT) for actor in base.ACTORS]

    def records(self, memory):
        return [memory.read(memory.base + freeze.RECORDS + index * freeze.RECORD_SIZE)
                for index in range(2)]

    def test_initialization_is_idempotent_and_never_freezes_without_the_chord(self):
        for address_base in base.MAIN_BASES:
            memory = fixture(address_base)
            writes = self.execute(memory)
            self.assertEqual(self.actors(memory), list(range(1, 11)))
            self.assertEqual(self.records(memory), [0, 0])
            self.assertEqual(memory.read(memory.base + freeze.MARKER), freeze.MAGIC)
            self.assertTrue(all(memory.base <= address < memory.base + 0x2147000
                                for address, _, _ in writes))
            payload, _ = freeze.native_latch()
            self.assertEqual(memory.bytes(memory.base + freeze.CAVE, len(payload) * 4),
                             struct.pack(f"<{len(payload)}I", *payload))
            for site, word in freeze.patched_sites().items():
                self.assertEqual(memory.read(memory.base + site), word)
            for site, word in freeze.EVIDENCE.items():
                if site not in freeze.patched_sites():
                    self.assertEqual(memory.read(memory.base + site), word)
            self.assertFalse(self.execute(memory))

    def test_all_button_combinations_and_only_first_two_large_actors(self):
        layout = (1, 0, 2, 0, 1, 2, 2, 0, 2, 1)
        for address_base, selected in itertools.product(
                base.MAIN_BASES, itertools.product((0, 1), repeat=4)):
            memory = fixture(address_base, layout)
            self.execute(memory)
            before = dict(memory.data)
            keys = sum(bit for enabled, bit in zip(selected, (0x40, 0x80, freeze.UP, freeze.DOWN))
                       if enabled)
            writes = self.execute(memory, keys | 0x100)
            wanted = list(range(1, 11))
            active = keys & freeze.SHOULDERS == freeze.SHOULDERS
            if active and keys & (freeze.UP | freeze.DOWN):
                wanted[2] = wanted[5] = 1 if keys & freeze.DOWN else 0
            self.assertEqual(self.actors(memory), wanted)
            self.assertEqual(self.records(memory),
                             [base.ACTORS[2], base.ACTORS[5]]
                             if active and keys & freeze.UP and not keys & freeze.DOWN else [0, 0])
            allowed = {memory.base + freeze.OWNER + byte for byte in range(4)}
            allowed |= {memory.base + freeze.RECORDS + byte for byte in range(2 * freeze.RECORD_SIZE)}
            allowed |= {actor + freeze.MOTION_COUNT + byte
                        for actor in (base.ACTORS[2], base.ACTORS[5]) for byte in range(4)}
            self.assertEqual({a: v for a, v in memory.data.items() if a not in allowed},
                             {a: v for a, v in before.items() if a not in allowed})
            self.assertTrue(all(address in allowed for address, _, _ in writes))

    def test_every_slot_can_be_selected(self):
        for positions in itertools.combinations(range(10), 2):
            layout = tuple(2 if index in positions else 1 if index % 2 else 0 for index in range(10))
            memory = fixture(layout=layout)
            self.execute(memory, 0x20C0)
            self.assertEqual(self.records(memory), [base.ACTORS[index] for index in positions])
            self.assertEqual(self.actors(memory),
                             [0 if index in positions else index + 1 for index in range(10)])

    def test_held_up_does_not_reset_native_snapshot_and_release_keeps_it(self):
        memory = fixture()
        self.execute(memory, 0x20C0)
        snapshot = struct.pack("<3f", 123.0, 4.0, -567.0)
        for index in range(2):
            record = memory.base + freeze.RECORDS + index * freeze.RECORD_SIZE
            memory.seed(record + 4, base.PARAMS[index])
            memory.put(record + 8, snapshot)
        before = memory.bytes(memory.base + freeze.RECORDS, 2 * freeze.RECORD_SIZE)
        for keys in (0, freeze.UP, 0x2040, 0x2080, freeze.SHOULDERS, 0x20C0):
            self.assertFalse(self.execute(memory, keys))
            self.assertEqual(memory.bytes(memory.base + freeze.RECORDS, 2 * freeze.RECORD_SIZE), before)

    def test_down_restores_remembered_instances_even_after_selection_reorders(self):
        memory = fixture()
        self.execute(memory, 0x20C0)
        order = (base.ACTORS[2], base.ACTORS[1], 0, base.ACTORS[0]) + (0,) * 6
        for index, actor in enumerate(order):
            memory.seed(base.MANAGER + freeze.SLOTS + index * 4, actor)
        memory.seed(base.ACTORS[0] + base.HEALTH, 625)
        self.execute(memory, 0xA0C0)
        self.assertEqual(self.records(memory), [0, 0])
        self.assertEqual(self.actors(memory)[:3], [1, 1, 1])
        self.assertEqual(memory.read(base.ACTORS[0] + base.HEALTH), 625)
        self.assertFalse(self.execute(memory, 0x80C0))

    def test_departed_instances_are_pruned_without_dereferencing_stale_pointers(self):
        memory = fixture()
        self.execute(memory, 0x20C0)
        memory.seed(base.MANAGER + freeze.SLOTS, 0)
        memory.ranges.remove((base.ACTORS[0], 0x10000))
        self.execute(memory)
        self.assertEqual(self.records(memory), [0, base.ACTORS[1]])
        self.execute(memory, 0x20C0)
        self.assertEqual(self.records(memory), [base.ACTORS[2], base.ACTORS[1]])

    def test_null_manager_small_inactive_and_uninitialized_actors(self):
        for layout in ((0,) * 10, (1,) * 10):
            memory = fixture(layout=layout)
            self.execute(memory, 0x20C0)
            self.assertEqual(self.records(memory), [0, 0])
            self.assertEqual(self.actors(memory), list(range(1, 11)))
        memory = fixture()
        for actor in base.ACTORS[:3]:
            memory.seed(actor + 0xC, 4)
        self.execute(memory, 0x20C0)
        self.assertEqual(self.records(memory), [0, 0])
        memory = fixture()
        for actor in base.ACTORS[:3]:
            memory.seed(actor + freeze.PARAM_POINTER, 0)
        self.execute(memory, 0x20C0)
        self.assertEqual(self.records(memory), [0, 0])
        memory = fixture()
        self.execute(memory, 0x20C0)
        memory.seed(memory.base + freeze.MANAGER_ROOT, 0)
        memory.ranges = [(memory.base, 0x2147000)]
        self.execute(memory, 0x80C0)
        self.assertEqual(self.records(memory), [0, 0])

    def test_padding_and_hook_conflicts_fail_closed(self):
        for offset in range(freeze.CAVE, freeze.CAVE_END, 4):
            memory = fixture()
            memory.seed(memory.base + offset, 0xE12FFF1E)
            before = dict(memory.data)
            self.assertFalse(self.execute(memory, 0x20C0))
            self.assertEqual(memory.data, before)
            self.assertEqual(self.actors(memory), list(range(1, 11)))
        for site in freeze.patched_sites():
            memory = fixture()
            conflict = freeze.EVIDENCE[site] ^ 1
            memory.seed(memory.base + site, conflict)
            self.execute(memory, 0x20C0)
            self.assertEqual(memory.read(memory.base + site), conflict)
            self.assertEqual(self.records(memory), [0, 0])
            self.assertEqual(self.actors(memory), list(range(1, 11)))
            for other, word in freeze.EVIDENCE.items():
                if other != site:
                    self.assertEqual(memory.read(memory.base + other), word)

    def test_missing_runtime_entries_cannot_silently_fall_back_to_motion_only(self):
        for subset in ((self.entries[2],), self.entries[1:], (self.entries[0], self.entries[2])):
            memory = fixture()
            self.execute(memory, 0x20C0, list(subset))
            self.assertEqual(self.actors(memory), list(range(1, 11)))
            self.assertEqual(self.records(memory), [0, 0])


@unittest.skipUnless(base.uc and (freeze.NSO / "memory.bin").exists(),
                     "Install unicorn and extract MHGU 1.4.0 for native position replay")
class PositionArmTests(unittest.TestCase):
    machine = base.ArmTests.machine
    word = base.ArmTests.word

    def setup(self, address_base=base.MAIN_BASES[1], *, keys=0x20C0):
        memory = fixture(address_base)
        base.execute(base.parse(freeze.build_cheat()), memory, keys=keys)
        machine = self.machine(memory)
        image = freeze.check_source()
        machine.mem_write(memory.base + 0xC27CC, image[0xC27CC:0xC2844])
        return memory, machine

    def damage_and_late_movement(self, machine, memory):
        # Real position-copy instructions are called after the synthetic hit
        # queue. The health/queue offsets remain test data, not game offsets.
        words = [0xE92D4010, 0xE5902104, 0xE5903100, 0xE0433002, 0xE5803100,
                 0xE3520000, 0x1590310C, 0x12833001, 0x1580310C,
                 0xE3A02000, 0xE5802104, 0xE5802108, 0xE5903110,
                 0xE2833001, 0xE5803110, 0xE3530005]
        skip = len(words)
        words.append(0)
        words += [0xE3011428, 0xE7901001, 0xE3002000, 0xE3442FA0,
                  0xE5812040, 0xE5812044, 0xE5812048]
        target = memory.base + 0xC27CC
        words += [0xE3003000 | (target & 0xF000) << 4 | (target & 0xFFF),
                  0xE3403000 | (target >> 16 & 0xF000) << 4 | (target >> 16 & 0xFFF),
                  0xE12FFF33]
        words += [0xE3011370, 0xE0801001, 0xE891000E,
                  0xE5801040, 0xE5802044, 0xE5803048,
                  0xE58010E0, 0xE58020E4, 0xE58030E8]
        self.callback_return = base.CALLBACK + 4 * len(words)
        words.append(0xE8BD8010)
        words[skip] = freeze.branch_word(base.CALLBACK + 4 * skip, self.callback_return, condition=3)
        machine.mem_write(base.CALLBACK, struct.pack(f"<{len(words)}I", *words))

    def call(self, machine, memory, actor, site):
        machine.reg_write(base.ar.UC_ARM_REG_R0, actor)
        machine.reg_write(base.ar.UC_ARM_REG_R1, base.CALLBACK)
        machine.reg_write(base.ar.UC_ARM_REG_LR, base.STOP)
        start = memory.base + site
        machine.emu_start(start, start + 4, count=1000)
        self.assertEqual(machine.reg_read(base.ar.UC_ARM_REG_PC), start + 4)
        if memory.read(start) == freeze.patched_sites()[site]:
            self.assertEqual(machine.reg_read(base.ar.UC_ARM_REG_LR), start + 4)
        self.assertEqual(machine.reg_read(base.ar.UC_ARM_REG_SP), base.STACK)
        for index in range(4, 12):
            register = getattr(base.ar, f"UC_ARM_REG_R{index}")
            self.assertEqual(machine.reg_read(register), self.initial[register])
        for index in range(16):
            self.assertEqual(machine.reg_read(getattr(base.ar, f"UC_ARM_REG_D{index}")),
                             0x123456789ABC0000 + index)

    def assert_position(self, machine, memory, ordinal, xyz):
        actor, parameter = base.ACTORS[ordinal], base.PARAMS[ordinal]
        for address in (actor + freeze.POSITION, actor + freeze.ROOT_POSITION,
                        parameter, parameter + freeze.POSITION):
            self.assertEqual(bytes(machine.mem_read(address, 12)), xyz)
        for axis, offset in enumerate(freeze.WORLD_TRANSLATION):
            self.assertEqual(bytes(machine.mem_read(actor + offset, 4)), xyz[axis * 4:axis * 4 + 4])
        # Homogeneous column 3 (m03/m13/m23) must never be overwritten with XYZ.
        for offset in (0xBC, 0xCC, 0xDC):
            self.assertEqual(self.word(machine, actor + offset), 0)

    def test_twenty_hits_and_delayed_native_coordinate_changes_stay_at_the_latched_position(self):
        for address_base, ordinal in itertools.product(base.MAIN_BASES, range(2)):
            memory, machine = self.setup(address_base)
            self.damage_and_late_movement(machine, memory)
            actor = base.ACTORS[ordinal]
            xyz = memory.bytes(actor + freeze.POSITION, 12)
            return_flags, entry_flags = [], []

            def flags(cpu, address, size, data):
                if address == base.CALLBACK:
                    entry_flags.append(cpu.reg_read(base.ar.UC_ARM_REG_CPSR))
                    self.assertEqual(cpu.reg_read(base.ar.UC_ARM_REG_SP) % 8, 0)
                if address == self.callback_return:
                    return_flags.append(cpu.reg_read(base.ar.UC_ARM_REG_CPSR))

            machine.hook_add(base.uc.UC_HOOK_CODE, flags)
            for shot in range(1, 21):
                machine.mem_write(actor + base.PENDING_DAMAGE, struct.pack("<I", 25))
                machine.mem_write(actor + base.HIT_MARKER, struct.pack("<I", 1))
                self.call(machine, memory, actor, freeze.UPDATE_SITES[(shot - 1) % 6])
                self.assert_position(machine, memory, ordinal, xyz)
                self.assertEqual(self.word(machine, actor + base.HEALTH), 1000 - 25 * shot)
                self.assertEqual(self.word(machine, actor + base.HIT_COUNT), shot)
                self.assertEqual(self.word(machine, actor + base.HIT_MARKER), 0)
                self.assertEqual(self.word(machine, actor + base.PENDING_DAMAGE), 0)
                self.assertEqual(self.word(machine, actor + freeze.MOTION_COUNT), 0)
                self.assertEqual(machine.reg_read(base.ar.UC_ARM_REG_CPSR), return_flags[-1])
            self.assertEqual(len(entry_flags), 20)
            self.assertIn(memory.base + 0xC2814, self.calls)

    def test_original_motion_freeze_reproduces_the_delayed_position_change(self):
        memory = fixture()
        base.execute(base.parse(freeze.build_original_cheat()), memory, keys=0x20C0)
        machine = self.machine(memory)
        image = freeze.check_source()
        machine.mem_write(memory.base + 0xC27CC, image[0xC27CC:0xC2844])
        self.damage_and_late_movement(machine, memory)
        actor = base.ACTORS[0]
        xyz = memory.bytes(actor + freeze.POSITION, 12)
        for tick in range(5):
            machine.mem_write(actor + base.PENDING_DAMAGE, struct.pack("<I", 25))
            self.call(machine, memory, actor, freeze.UPDATE_SITES[tick])
        self.assertNotEqual(bytes(machine.mem_read(actor + freeze.POSITION, 12)), xyz)
        self.assertEqual(self.word(machine, actor + freeze.MOTION_COUNT), 0)

    def test_unselected_actors_and_restored_actors_still_move_and_take_damage(self):
        for restore, ordinal in ((False, 2), (True, 0)):
            memory, machine = self.setup()
            self.damage_and_late_movement(machine, memory)
            if restore:
                writes = base.execute(base.parse(freeze.build_cheat()), memory, keys=0x80C0)
                for address, value, width in writes:
                    machine.mem_write(address, value.to_bytes(width, "little"))
            actor = base.ACTORS[ordinal]
            xyz = memory.bytes(actor + freeze.POSITION, 12)
            for tick in range(6):
                machine.mem_write(actor + base.PENDING_DAMAGE, struct.pack("<I", 10))
                self.call(machine, memory, actor, freeze.UPDATE_SITES[tick])
            self.assertNotEqual(bytes(machine.mem_read(actor + freeze.POSITION, 12)), xyz)
            self.assertEqual(self.word(machine, actor + base.HEALTH), 940)
            self.assertEqual(self.word(machine, actor + base.HIT_COUNT), 6)

    def test_transform_hook_clamps_inputs_and_replays_the_original_prologue(self):
        memory, machine = self.setup()
        actor = base.ACTORS[0]
        xyz = memory.bytes(actor + freeze.POSITION, 12)
        self.call(machine, memory, actor, freeze.UPDATE_SITES[0])
        changed = struct.pack("<3f", 9999.0, 9999.0, 9999.0)
        for address in (actor + freeze.POSITION, actor + freeze.ROOT_POSITION,
                        base.PARAMS[0], base.PARAMS[0] + freeze.POSITION):
            machine.mem_write(address, changed)
        machine.reg_write(base.ar.UC_ARM_REG_R0, actor)
        machine.reg_write(base.ar.UC_ARM_REG_LR, base.STOP)
        cpsr = machine.reg_read(base.ar.UC_ARM_REG_CPSR)
        start = memory.base + freeze.TRANSFORM_SITE
        machine.emu_start(start, start + 4, count=1000)
        self.assertEqual(machine.reg_read(base.ar.UC_ARM_REG_PC), start + 4)
        self.assertEqual(machine.reg_read(base.ar.UC_ARM_REG_SP), base.STACK - 16)
        self.assertEqual(machine.reg_read(base.ar.UC_ARM_REG_LR), base.STOP)
        self.assertEqual(machine.reg_read(base.ar.UC_ARM_REG_CPSR), cpsr)
        self.assert_position(machine, memory, 0, xyz)

    def test_constructor_invalidates_reused_actor_and_parameter_addresses(self):
        for ordinal in range(2):
            memory, machine = self.setup()
            actor = base.ACTORS[ordinal]
            self.call(machine, memory, actor, freeze.UPDATE_SITES[0])
            arguments = {getattr(base.ar, f"UC_ARM_REG_R{index}"):
                         machine.reg_read(getattr(base.ar, f"UC_ARM_REG_R{index}"))
                         for index in (1, 2, 3, 12)}
            machine.reg_write(base.ar.UC_ARM_REG_R0, actor)
            machine.reg_write(base.ar.UC_ARM_REG_LR, base.STOP)
            cpsr = machine.reg_read(base.ar.UC_ARM_REG_CPSR)
            start = memory.base + freeze.CONSTRUCTOR_SITE
            machine.emu_start(start, start + 4, count=1000)
            record = memory.base + freeze.RECORDS + ordinal * freeze.RECORD_SIZE
            self.assertEqual(self.word(machine, record), 0)
            self.assertEqual(machine.reg_read(base.ar.UC_ARM_REG_PC), start + 4)
            self.assertEqual(machine.reg_read(base.ar.UC_ARM_REG_SP), base.STACK - 36)
            self.assertEqual(machine.reg_read(base.ar.UC_ARM_REG_LR), base.STOP)
            self.assertEqual(machine.reg_read(base.ar.UC_ARM_REG_CPSR), cpsr)
            for register, value in arguments.items():
                self.assertEqual(machine.reg_read(register), value)
            machine.reg_write(base.ar.UC_ARM_REG_SP, base.STACK)
            new_xyz = struct.pack("<3f", 321.0, 9.0, -456.0)
            machine.mem_write(actor + freeze.POSITION, new_xyz)
            machine.mem_write(actor + freeze.MOTION_COUNT, struct.pack("<I", 1))
            self.call(machine, memory, actor, freeze.UPDATE_SITES[0])
            self.assertEqual(bytes(machine.mem_read(actor + freeze.POSITION, 12)), new_xyz)
            self.assertEqual(self.word(machine, actor + freeze.MOTION_COUNT), 1)

    def test_removal_during_callback_never_writes_to_the_deleted_actor(self):
        memory, machine = self.setup()
        actor = base.ACTORS[0]

        def remove(cpu, address, size, data):
            if address == base.CALLBACK:
                cpu.mem_write(base.MANAGER + freeze.SLOTS, bytes(4))
            if address == base.CALLBACK + 14 * 4:
                cpu.mem_unmap(actor, 0x1000)
                cpu.mem_unmap(actor + 0x1000, 0x1000)

        machine.hook_add(base.uc.UC_HOOK_CODE, remove)
        self.call(machine, memory, actor, freeze.UPDATE_SITES[0])


if __name__ == "__main__":
    unittest.main(verbosity=2)
