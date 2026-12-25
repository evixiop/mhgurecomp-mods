"""Execute the built ARM plugin, including its real Rust state and Forge hook detours."""

import itertools
import re
import struct
import sys
import unittest

from mhgu.paths import MAIN_IMAGE, SCRIPTS, TEST_DEPS, mod_dir, plugin_elf

MOD = mod_dir("monster-freeze")
sys.path.insert(0, str(SCRIPTS / "re"))
sys.path.insert(0, str(MOD / "scripts"))
sys.path.insert(0, str(TEST_DEPS))
import forge_loader_check as elf
import build_monster_freeze as legacy

try:
    import unicorn as uc
    from unicorn import arm_const as ar
    from capstone import Cs, CS_ARCH_ARM, CS_MODE_ARM
except ImportError:
    uc = ar = None

ELF = plugin_elf("monster_freeze")
NRO = MOD / "release/Monster-Freeze/romfs/nativeNX/plugins/monster_freeze.nro"
PLUGIN, STUBS, STOP, STACK = 0x50000000, 0x51000000, 0x51001000, 0x52010000
TRAMPOLINES = STUBS + 0x3000
HEAP, HEAP_SIZE, MANAGER = 0x30000000, 0x200000, 0x30001000
ACTORS = [HEAP + 0x10000 + index * 0x10000 for index in range(10)]
PARAMS = [HEAP + 0x180000 + index * 0x1000 for index in range(10)]
CALLBACK = 0x53000000
BASES = (0x204000, 0x08004000, 0x18004000)
DETOURS = (
    "mf_dispatch0",
    "mf_dispatch1",
    "mf_dispatch2",
    "mf_transform_hook",
    "mf_constructor_hook",
    "mf_speed_hook",
    "mf_ai_act_hook",
    "mf_apply_pos_hook",
    "mf_lookat_hook",
)
VOID_DETOURS = {"mf_speed_hook", "mf_lookat_hook"}
# Vtable slots holding the three object-update dispatchers (unrelocated image pointers).
DISPATCH_SLOTS = (0x1796870, 0x1796874, 0x1796878)

# New offsets matching plugin/src/state.rs (MHGU 1.4.0 uEnemy + status block).
MOTION_SPEED0 = 0x50C
MOTION_SPEED1 = 0x64C
QUATERNION = 0x50
EULER_ROT = 0xFE8
MOVE_DELTA = 0x1380
ROOT_ROT = 0x1390
MOTION_DELTA_PREV = 0x13B4
MOTION_DELTA = 0x13B8
PARAM_ROT = 0x50
PARAM_VEL_Y = 0x5C
PARAM_HP = 0x370
PARAM_HP_MAX = 0x374
PARAM_SPEED = 0x398
ONE_F32 = 0x3F800000
NATIVE_AI_RET = 0x55


def f32_bits(value):
    return struct.unpack("<I", struct.pack("<f", value))[0]


def hooks_source():
    return (MOD / "plugin/src/hooks.rs").read_text(encoding="utf-8")


def evidence():
    table = hooks_source().split("pub const EVIDENCE:", 1)[1].split("];", 1)[0]
    return [(int(site, 16), int(word, 16)) for site, word in
            re.findall(r"\((0x[0-9A-F]+), (0x[0-9A-F]+)\)", table)]


def constant(name):
    match = re.search(rf"pub const {name}: [^=]+= (\[[^\]]*\]|0x[0-9A-F]+);", hooks_source())
    values = [int(value, 16) for value in re.findall(r"0x[0-9A-F]+", match.group(1))]
    return values if match.group(1).startswith("[") else values[0]


DISPATCHERS = tuple(constant("DISPATCHERS"))
TRANSFORM, CONSTRUCTOR = constant("TRANSFORM_SITE"), constant("CONSTRUCTOR_SITE")
SPEED, AI_ACT = constant("SPEED_SITE"), constant("AI_ACT_SITE")
APPLY_POS, LOOKAT = constant("APPLY_POS_SITE"), constant("LOOKAT_SITE")
ENTRIES = DISPATCHERS + (TRANSFORM, CONSTRUCTOR, SPEED, AI_ACT, APPLY_POS, LOOKAT)
GUARDS = tuple(constant("ORIGINAL_GUARDS"))


def bl_target(image, site):
    word = struct.unpack_from("<I", image, site)[0]
    offset = word & 0xFFFFFF
    offset -= (offset & 0x800000) << 1
    return word >> 24, site + 8 + offset * 4


class Machine:
    def __init__(self, base=BASES[1], layout=(2, 2, 2, 1, 0, 0, 0, 0, 0, 0), install=True):
        self.base, self.queries, self.writes = base, [], []
        self.bad_query = False
        self.heap_perm = 3
        self.heap_end = HEAP + HEAP_SIZE
        # svcQueryMemory block boundaries inside the heap, and blocks reported read-only.
        self.splits, self.readonly = [], set()
        self.hook_calls, self.native_calls, self.trampolines = [], [], {}
        self.hook_failure = None
        self.mount_calls = 0
        self.logs = []
        self.u = uc.Uc(uc.UC_ARCH_ARM, uc.UC_MODE_ARM)
        self.u.ctl_set_cpu_model(ar.UC_CPU_ARM_MAX)
        self.u.reg_write(ar.UC_ARM_REG_C1_C0_2, 0xF00000)
        self.u.reg_write(ar.UC_ARM_REG_FPEXC, 0x40000000)
        self.u.mem_map(base, 0x1900000)
        self.u.mem_map(HEAP, HEAP_SIZE)
        self.u.mem_map(STUBS, 0x10000)
        self.u.mem_map(STACK - 0x10000, 0x11000)
        self.u.mem_map(CALLBACK, 0x1000)
        for site, word in evidence():
            self.wr(base + site, word)
        self.wr(base + legacy.MANAGER_ROOT, MANAGER)
        for index, (actor, parameter, kind) in enumerate(zip(ACTORS, PARAMS, layout)):
            self.wr(MANAGER + legacy.SLOTS + 4 * index, actor if kind else 0)
            self.wr(actor + 0xC, 2)
            # Layout kinds follow the DMNT regressions: 2 = large (class byte 0), 1 = other.
            self.u.mem_write(actor + legacy.CLASS_FLAG, bytes([kind == 1]))
            self.wr(actor + legacy.PARAM_POINTER, parameter)
            self.wr(actor + legacy.MOTION_COUNT, 2)
            # Distinct non-zero speeds per slot so tests verify exact speed capture and restoration.
            speed = f32_bits(1.0 + index * 0.125)
            self.wr(parameter + PARAM_SPEED, speed)
            self.wr(actor + MOTION_SPEED0, speed)
            self.wr(actor + MOTION_SPEED1, speed)
            self.wr(actor + MOTION_DELTA_PREV, ONE_F32)
            self.wr(actor + MOTION_DELTA, ONE_F32)
            self.u.mem_write(actor + legacy.POSITION, struct.pack("<3f", 100 + index, 4, -200 - index))
            self.u.mem_write(parameter + PARAM_ROT, struct.pack("<3I", 0x100 + index, 0x4000 + index * 16, 0x200 + index))
            self.u.mem_write(actor + QUATERNION, struct.pack("<4f", 0.0, 0.5 + index * 0.01, 0.0, 0.866))
            self.wr(parameter + PARAM_VEL_Y, f32_bits(-9.8))
            self.u.mem_write(actor + MOVE_DELTA, struct.pack("<3f", 1.5, -0.5, 2.5))
            # Seed valid affine local/world 4x4 matrices (column 3 = [0, 0, 0, 1]) so tests catch corruption.
            for base_off in (0x70, 0xB0):
                self.wr(actor + base_off + 0x0C, 0)
                self.wr(actor + base_off + 0x1C, 0)
                self.wr(actor + base_off + 0x2C, 0)
                self.wr(actor + base_off + 0x3C, 0x3F800000)
        self.load_elf()
        self.u.hook_add(uc.UC_HOOK_INTR, self.svc)
        self.u.hook_add(uc.UC_HOOK_CODE, self.stub)
        self.u.hook_add(uc.UC_HOOK_MEM_WRITE,
                        lambda u, access, address, size, value, data: self.writes.append((address, size, value)))
        self.install_writes = []
        if install:
            self.call("forge_onInit")
            if self.rd(self.symbols["MF_READY"], 1) != 1:
                raise AssertionError("Plugin installation failed")
            self.install_writes = list(self.writes)
        self.queries.clear()
        self.writes.clear()

    def load_elf(self):
        data = ELF.read_bytes()
        self.sections = elf.sections(data)
        symbols = elf.elf_symbols(data, self.sections, 2)
        self.symbols = {s["name"]: PLUGIN + s["value"] for s in symbols if s["shndx"]}
        phoff = struct.unpack_from("<I", data, 0x1C)[0]
        phsize, phnum = struct.unpack_from("<HH", data, 0x2A)
        segments = [struct.unpack_from("<8I", data, phoff + i * phsize) for i in range(phnum)]
        loads = [s for s in segments if s[0] == 1]
        self.plugin_size = (max(s[2] + s[5] for s in loads) + 0xFFF) & ~0xFFF
        self.u.mem_map(PLUGIN, self.plugin_size)
        for _, offset, address, _, size, _, _, _ in loads:
            self.u.mem_write(PLUGIN + address, data[offset:offset + size])
        # Dynamic symbol indexes include the unnamed zero entry.
        dynsec = next(s for s in self.sections if s["type"] == 11)
        strings = self.sections[dynsec["link"]]
        dyn = []
        self.stubs = {}
        for index in range(dynsec["size"] // 16):
            name, value, _, _, _, shndx = struct.unpack_from("<3I2BH", data, dynsec["off"] + index * 16)
            name = elf.name_at(data, strings["off"], name) if name else ""
            if shndx:
                dyn.append(PLUGIN + value)
            elif name:
                address = STUBS + len(self.stubs) * 4
                self.stubs[address] = name
                self.wr(address, 0xE12FFF1E)
                dyn.append(address)
            else:
                dyn.append(0)
        for section in self.sections:
            if section["type"] != 9:
                continue
            for offset in range(section["off"], section["off"] + section["size"], 8):
                target, info = struct.unpack_from("<II", data, offset)
                kind, index = info & 255, info >> 8
                if kind == 23:  # R_ARM_RELATIVE
                    value = PLUGIN + self.rd(PLUGIN + target)
                elif kind in (21, 22):  # GLOB_DAT / JUMP_SLOT
                    value = dyn[index]
                elif kind == 2:  # ABS32
                    value = dyn[index] + self.rd(PLUGIN + target)
                else:
                    raise AssertionError(f"Unsupported ARM relocation {kind}")
                self.wr(PLUGIN + target, value)

    def rd(self, address, size=4):
        return int.from_bytes(self.u.mem_read(address, size), "little")

    def wr(self, address, value, size=4):
        self.u.mem_write(address, value.to_bytes(size, "little"))

    def cstr(self, address, limit=1024):
        data = bytes(self.u.mem_read(address, limit)) if address else b""
        return data.split(b"\0", 1)[0].decode("utf-8", "replace")

    def diagnostic(self, on=True):
        """Menu `Diagnostic log` (INI `diagnostic`), off by default."""
        flag = next(address for name, address in self.symbols.items() if "10DIAGNOSTIC" in name)
        self.wr(flag, int(on), 1)

    def events(self):
        """Runs one render frame and returns the freeze/restore lines it logged."""
        self.logs.clear()
        self.call("forge_onImGuiFreeRender")
        return [line for line in self.logs if line.startswith("[monster_freeze] ")]

    def svc(self, u, number, data):
        pc = u.reg_read(ar.UC_ARM_REG_PC)
        if self.rd(pc - 4) != 0xEF000006:
            raise AssertionError(f"Unexpected SVC at {pc - 4:08X}")
        address = u.reg_read(ar.UC_ARM_REG_R2)
        output = u.reg_read(ar.UC_ARM_REG_R0)
        self.queries.append(address)
        if self.base <= address < self.base + 0x1900000:
            start, end, perm = self.base, self.base + 0x1900000, 7
        elif HEAP <= address < self.heap_end and not self.bad_query:
            edges = [HEAP, *self.splits, self.heap_end]
            start = max(edge for edge in edges if edge <= address)
            end = min(edge for edge in edges if edge > address)
            perm = 1 if start in self.readonly else self.heap_perm
        else:
            u.reg_write(ar.UC_ARM_REG_R0, 1)
            return
        u.mem_write(output, struct.pack("<QQ6I", start, end - start, 5, 0, perm, 0, 0, 0))
        u.reg_write(ar.UC_ARM_REG_R0, 0)
        u.reg_write(ar.UC_ARM_REG_R1, 0)

    def stub(self, u, address, size, data):
        site = self.trampolines.get(address)
        if site is not None:
            # Forge's trampoline: the native function runs from here.
            self.native_calls.append((site, u.reg_read(ar.UC_ARM_REG_R0)))
            return
        name = self.stubs.get(address)
        if not name:
            return
        regs = [u.reg_read(getattr(ar, f"UC_ARM_REG_R{i}")) for i in range(4)]
        result = 0
        if name == "forge_mem_getMainTextAddr":
            result = self.base
        elif name == "forge_log_getLevel":
            # 0 = log everything (custom-damage-text's emulator uses the same); 255 filters every line out.
            result = 0
        elif name == "forge_log":
            # forge_log(level, fmt, text): the log crate always passes "%s" and the formatted line.
            self.logs.append(self.cstr(regs[2]) if self.cstr(regs[1]) == "%s" else self.cstr(regs[1]))
        elif name == "forge_input_isDown":
            result = 0
        elif name == "forge_fs_mountSaveData":
            # No savedata here: the config loader falls back to its defaults.
            self.mount_calls += 1
            result = 0
        elif name == "forge_hook_create":
            output, target, detour, original = regs
            index = len(self.hook_calls)
            self.hook_calls.append((target, detour, output))
            # The 1.4.x loader writes a 64-byte record through the sret pointer.
            u.mem_write(output, b"\xEE" * 64)
            if self.hook_failure != index:
                trampoline = TRAMPOLINES + index * 0x20
                site = target - self.base
                # Dispatchers call the update callback in r1 with the object in r0;
                # AI_ACT returns NATIVE_AI_RET so tests distinguish native vs skipped returns;
                # the remaining stand-ins just return.
                if site in DISPATCHERS:
                    words = (0xE92D4010, 0xE12FFF31, 0xE8BD8010)
                elif site == AI_ACT:
                    words = (0xE3A00000 | NATIVE_AI_RET, 0xE12FFF1E)
                else:
                    words = (0xE12FFF1E,)
                u.mem_write(trampoline, struct.pack(f"<{len(words)}I", *words))
                self.trampolines[trampoline] = site
                self.wr(original, trampoline)
        else:
            raise AssertionError(f"Unexpected runtime import {name}")
        u.reg_write(ar.UC_ARM_REG_R0, result)
        u.reg_write(ar.UC_ARM_REG_PC, u.reg_read(ar.UC_ARM_REG_LR))

    def call(self, name, *args, until=STOP):
        for index, value in enumerate(args):
            self.u.reg_write(getattr(ar, f"UC_ARM_REG_R{index}"), value)
        self.u.reg_write(ar.UC_ARM_REG_SP, STACK)
        self.u.reg_write(ar.UC_ARM_REG_LR, STOP)
        start = self.symbols[name] if isinstance(name, str) else name
        self.u.emu_start(start, until, count=100000)
        if self.u.reg_read(ar.UC_ARM_REG_PC) != until:
            raise AssertionError(f"Plugin did not finish {name}")
        return self.u.reg_read(ar.UC_ARM_REG_R0)

    def counts(self):
        return [self.rd(actor + legacy.MOTION_COUNT) for actor in ACTORS]

    def speeds(self):
        return [(self.rd(param + PARAM_SPEED), self.rd(actor + MOTION_SPEED0), self.rd(actor + MOTION_SPEED1))
                for actor, param in zip(ACTORS, PARAMS)]

    def default_speeds(self):
        return [(f32_bits(1.0 + index * 0.125),) * 3 for index in range(10)]

    def frozen_flags(self):
        return [s == (0, 0, 0) for s in self.speeds()]

    def xyz(self, actor):
        return bytes(self.u.mem_read(actor + legacy.POSITION, 12))

    def rot(self, param):
        return bytes(self.u.mem_read(param + PARAM_ROT, 12))

    def quat(self, actor):
        return bytes(self.u.mem_read(actor + QUATERNION, 16))


class SourceTests(unittest.TestCase):
    @unittest.skipUnless(MAIN_IMAGE.exists(), "Extract MHGU 1.4.0 for instruction evidence")
    def test_native_evidence_and_hooked_entries(self):
        image = legacy.check_source()
        for site, word in evidence():
            self.assertEqual(struct.unpack_from("<I", image, site)[0], word, hex(site))
        for site, register, vtable_offset in [(0xC0777C, 5, 4), (0xC07980, 4, 0x24),
                                             (0xC07990, 4, 0x2C), (0xC079B0, 4, 0x28),
                                             (0xC07AA0, 4, 0x24), (0xC07AC0, 4, 0x2C)]:
            self.assertEqual(struct.unpack_from("<3I", image, site - 12),
                             (0xE5900000 | register << 16, 0xE5901000 | vtable_offset,
                              0xE1A00000 | register))
        # The three dispatchers are vtable entries and contain the six update callbacks (1/3/2).
        for dispatcher, slot in zip(DISPATCHERS, DISPATCH_SLOTS):
            self.assertEqual(struct.unpack_from("<I", image, slot)[0], dispatcher)
        ends = DISPATCHERS[1:] + (0xC07AD4,)
        self.assertEqual([sum(start < site < end for site in legacy.UPDATE_SITES)
                          for start, end in zip(DISPATCHERS, ends)], [1, 3, 2])
        # Transform is also a vtable entry; the constructor's only caller is the frame that
        # crashed on quest load with the old entry patch ("no function at main+CAVE+16").
        self.assertEqual(struct.unpack_from("<I", image, 0x17341F0)[0], TRANSFORM)
        self.assertEqual(bl_target(image, 0xAE418), (0xEB, TRANSFORM))
        self.assertEqual(bl_target(image, 0xACC94), (0xEB, CONSTRUCTOR))
        self.assertEqual(struct.unpack_from("<I", image, 0xACC8C)[0], 0xE92D4070)
        # Speed setter (FN_EN_SPEED), AI/action update, pos/matrix apply and head look-at callers.
        self.assertEqual(bl_target(image, 0xB0904), (0xEB, 0x53A0F8))
        self.assertEqual(bl_target(image, 0xB0974), (0xEA, 0x53A154))
        self.assertEqual(bl_target(image, 0xADE98), (0xEB, AI_ACT))
        self.assertEqual(bl_target(image, 0xAE228), (0xEB, APPLY_POS))
        self.assertEqual(bl_target(image, 0xA81C4), (0xEB, LOOKAT))

    def test_original_cheat_selects_a_zero_class_byte(self):
        lines = (MOD / "tests/fixtures/monster_freeze_original.txt").read_text(encoding="ascii").splitlines()
        op, value = (int(word, 16) for word in
                     lines[lines.index(f"510D1000 {legacy.CLASS_FLAG:08X}") + 1].split())
        # C0TcSX##: 1-byte register compare, condition 5 (EQ), static operand 0.
        self.assertEqual((op >> 24, op >> 20 & 15, op >> 16 & 15, op >> 8 & 15, value), (0xC0, 1, 5, 4, 0))

    def test_release_contains_only_the_plugin_and_menu_font(self):
        # 中文菜单字体与其许可证(scripts/build_menu_font.py 生成)随插件一起发布。
        self.assertEqual(sorted(p.relative_to(MOD / "release").as_posix() for p in (MOD / "release").rglob("*")
                                if p.is_file()),
                         ["Monster-Freeze/romfs/nativeNX/monster_freeze/OFL.txt",
                          "Monster-Freeze/romfs/nativeNX/monster_freeze/monster-freeze-cjk.ttf",
                          "Monster-Freeze/romfs/nativeNX/plugins/monster_freeze.nro"])
        self.assertEqual(NRO.read_bytes(), (MOD / "plugin/monster_freeze.nro").read_bytes())
        self.assertEqual(NRO.read_bytes()[0x10:0x14], b"NRO0")


@unittest.skipUnless(uc, "Install unicorn and capstone for compiled ARM plugin tests")
class PluginTests(unittest.TestCase):
    def test_installation_hooks_whole_functions_and_never_writes_main(self):
        for base in BASES:
            m = Machine(base)
            self.assertEqual([target for target, _, _ in m.hook_calls], [base + site for site in ENTRIES])
            self.assertEqual([detour for _, detour, _ in m.hook_calls], [m.symbols[name] for name in DETOURS])
            records = [output for _, _, output in m.hook_calls]
            self.assertEqual(len(set(records)), len(ENTRIES))
            for output in records:
                self.assertTrue(PLUGIN <= output and output + 128 <= PLUGIN + m.plugin_size, hex(output))
            for first, second in zip(sorted(records), sorted(records)[1:]):
                self.assertGreaterEqual(second - first, 128)
            self.assertFalse([w for w in m.install_writes if base <= w[0] < base + 0x1900000])
            for site, word in evidence():
                self.assertEqual(m.rd(base + site), word, hex(site))
            self.assertEqual(m.counts(), [2] * 10)
            self.assertEqual(m.speeds(), m.default_speeds())
            m.call("forge_onLoad", MANAGER)
            raw_params = bytes(m.u.mem_read(MANAGER, 72))
            self.assertEqual(raw_params[:6], struct.pack("<3H", 2, 0, 0))
            self.assertEqual(raw_params[6:70].split(b"\0", 1)[0], b"Monster Freeze")

    def test_conflicts_abort_before_any_hook_is_created(self):
        entry_second_words = tuple(site + 4 for site in ENTRIES)
        for site in GUARDS + ENTRIES + entry_second_words:
            m = Machine(install=False)
            m.wr(m.base + site, 0xFFFFFFFF)
            m.call("forge_onInit")
            self.assertEqual(m.hook_calls, [], hex(site))
            self.assertEqual(m.rd(m.symbols["MF_READY"], 1), 0)
            self.assertEqual(m.rd(m.base + site), 0xFFFFFFFF)

    def test_update_sites_and_padding_are_not_install_conditions(self):
        # The port leaves interior words alone; another mod may use the old padding.
        for site in list(legacy.UPDATE_SITES) + [legacy.CAVE, legacy.MOTION_SITE]:
            m = Machine(install=False)
            m.wr(m.base + site, 0xE51FF004)
            m.call("forge_onInit")
            self.assertEqual(m.rd(m.symbols["MF_READY"], 1), 1, hex(site))
            self.assertEqual(m.rd(m.base + site), 0xE51FF004)
            calls = len(m.hook_calls)
            m.call("forge_onInit")
            self.assertEqual(len(m.hook_calls), calls)

    def test_hook_failure_leaves_the_plugin_disabled(self):
        for index in range(len(ENTRIES)):
            m = Machine(install=False)
            m.hook_failure = index
            m.call("forge_onInit")
            self.assertEqual(len(m.hook_calls), index + 1)
            self.assertEqual(m.rd(m.symbols["MF_READY"], 1), 0)
            m.call("mf_tick", 0x20C0)
            self.assertEqual(m.speeds(), m.default_speeds())
            # The failed hook's detour has no native entry and returns without calling one.
            result = m.call(DETOURS[index], ACTORS[0], CALLBACK)
            if DETOURS[index] not in VOID_DETOURS:
                self.assertEqual(result, 0, DETOURS[index])
            self.assertEqual(m.native_calls, [])
            for site, word in evidence():
                self.assertEqual(m.rd(m.base + site), word)

    def test_buttons_and_down_priority(self):
        layout = (1, 0, 2, 0, 1, 2, 2, 0, 2, 1)
        for bits in itertools.product((0, 1), repeat=4):
            m = Machine(layout=layout)
            keys = sum(bit * present for bit, present in zip((0x40, 0x80, legacy.UP, legacy.DOWN), bits))
            m.call("mf_tick", keys | 0x100)
            expected = m.default_speeds()
            if keys & 0xC0 == 0xC0 and keys & legacy.UP and not keys & legacy.DOWN:
                expected[2] = expected[5] = (0, 0, 0)
            self.assertEqual(m.speeds(), expected, hex(keys))
            # Native animation layer count stays untouched across freeze/restore.
            self.assertEqual(m.counts(), [2] * 10, hex(keys))
            self.assertEqual(m.queries, [MANAGER])
        # Restoring an unrecorded actor whose speed is already 0 falls back to 1.0f,
        # without clobbering unfrozen actors whose speed is non-zero (e.g. rage speed).
        m = Machine(layout=layout)
        m.wr(PARAMS[2] + PARAM_SPEED, 0)
        m.wr(ACTORS[2] + MOTION_SPEED0, 0)
        m.wr(ACTORS[2] + MOTION_SPEED1, 0)
        m.call("mf_tick", 0x80C0)
        self.assertEqual(m.speeds()[2], (ONE_F32, ONE_F32, ONE_F32))
        self.assertEqual(m.speeds()[5], m.default_speeds()[5])

    def test_every_slot_and_first_two_limit(self):
        for positions in itertools.combinations(range(10), 2):
            m = Machine(layout=tuple(2 if i in positions else 1 for i in range(10)))
            m.call("mf_tick", 0x20C0)
            self.assertEqual(m.frozen_flags(), [i in positions for i in range(10)])

    def test_selection_matches_the_original_cheat_for_every_class_byte(self):
        import test_monster_freeze as vm
        entries = vm.parse(legacy.build_original_cheat())
        for flags in [(0, 1, 0, 0x80, 1, 0, 0xFF, 0, 1, 0), (1, 1, 1, 0, 1, 1, 1, 1, 1, 0),
                      (0,) * 10, (1,) * 10]:
            memory, m = vm.fixture(layout=(2,) * 10), Machine(layout=(2,) * 10)
            for index, flag in enumerate(flags):
                memory.seed(vm.ACTORS[index] + legacy.CLASS_FLAG, flag, 1)
                m.u.mem_write(ACTORS[index] + legacy.CLASS_FLAG, bytes([flag]))
            vm.execute(entries, memory, keys=0x20C0)
            m.call("mf_tick", 0x20C0)
            self.assertEqual(m.frozen_flags(), [memory.read(actor + legacy.MOTION_COUNT) == 0 for actor in vm.ACTORS], flags)

    def test_objects_in_other_memory_blocks_are_frozen_and_bad_blocks_fail_closed(self):
        # Manager, actor and parameter in separate blocks; actor 0 and param 0 each straddle two.
        splits = [ACTORS[0] - 0x1000, ACTORS[0] + 0x4000, ACTORS[1], PARAMS[0], PARAMS[0] + 0x300, PARAMS[1]]
        m = Machine()
        m.splits = splits
        m.call("mf_tick", 0x20C0)
        self.assertEqual(m.frozen_flags()[:3], [True, True, False])
        xyz, rot, quat = m.xyz(ACTORS[0]), m.rot(PARAMS[0]), m.quat(ACTORS[0])
        m.call("mf_pin", ACTORS[0])
        m.u.mem_write(ACTORS[0] + legacy.POSITION, bytes(12))
        m.u.mem_write(PARAMS[0] + PARAM_ROT, bytes(12))
        m.u.mem_write(ACTORS[0] + QUATERNION, bytes(16))
        m.call("mf_pin", ACTORS[0])
        self.assertEqual(m.xyz(ACTORS[0]), xyz)
        self.assertEqual(bytes(m.u.mem_read(PARAMS[0], 12)), xyz)
        self.assertEqual(m.rot(PARAMS[0]), rot)
        self.assertEqual(m.quat(ACTORS[0]), quat)
        # Any read-only block (actor tail, param head, param+0x300..0x39C tail, or rest of params) fails closed.
        for bad, expected in [
            (ACTORS[0] + 0x4000, [False, True, True]),
            (PARAMS[0], [False, True, True]),
            (PARAMS[0] + 0x300, [False, True, True]),
            (PARAMS[1], [True, False, False]),
        ]:
            m = Machine()
            m.splits, m.readonly = splits, {bad}
            m.call("mf_tick", 0x20C0)
            self.assertEqual(m.frozen_flags()[:3], expected, hex(bad))

    def test_menu_diagnostics_report_manager_and_last_scan(self):
        m = Machine()
        found = next(address for name, address in m.symbols.items() if "13MANAGER_FOUND" in name)
        scan = next(address for name, address in m.symbols.items() if "4SCAN" in name)
        self.assertEqual(m.rd(scan), 0xFFFFFFFF)
        m.call("mf_tick", 0)
        self.assertEqual((m.rd(found, 1), m.rd(scan)), (1, 0xFFFFFFFF))
        m.call("mf_tick", 0x20C0)
        self.assertEqual(m.rd(scan), 4 << 8 | 3)
        m.wr(m.base + legacy.MANAGER_ROOT, 0)
        m.call("mf_tick", 0)
        self.assertEqual(m.rd(found, 1), 0)

    def test_repeat_up_does_not_recapture_and_down_restores_reordered_records(self):
        m = Machine()
        expected = m.default_speeds()
        m.call("mf_tick", 0x20C0)
        xyz, rot = m.xyz(ACTORS[0]), m.rot(PARAMS[0])
        m.call("mf_pin", ACTORS[0])
        m.u.mem_write(ACTORS[0] + legacy.POSITION, bytes(12))
        m.u.mem_write(PARAMS[0] + PARAM_ROT, bytes(12))
        m.call("mf_tick", 0x20C0)
        m.call("mf_pin", ACTORS[0])
        self.assertEqual(m.xyz(ACTORS[0]), xyz)
        self.assertEqual(m.rot(PARAMS[0]), rot)
        for index, actor in enumerate([ACTORS[2], ACTORS[1], 0, ACTORS[0]] + [0] * 6):
            m.wr(MANAGER + legacy.SLOTS + index * 4, actor)
        m.call("mf_tick", 0xA0C0)
        # ACTORS[0] and ACTORS[1] restore their exact pre-freeze speeds; ACTORS[2] stays untouched.
        self.assertEqual(m.speeds()[:3], expected[:3])
        self.assertEqual(m.xyz(ACTORS[0]), xyz)

    def test_manager_change_removal_and_constructor_address_reuse(self):
        m = Machine()
        m.call("mf_tick", 0x20C0)
        m.call("mf_pin", ACTORS[0])
        m.wr(MANAGER + legacy.SLOTS, 0)
        m.u.mem_unmap(ACTORS[0], 0x10000)
        m.call("mf_pin", ACTORS[0])
        m.call("mf_tick", 0)
        m.call("mf_constructor_hook", ACTORS[1])
        self.assertEqual(m.native_calls, [(CONSTRUCTOR, ACTORS[1])])
        m.wr(ACTORS[1] + MOTION_SPEED0, ONE_F32)
        m.call("mf_pin", ACTORS[1])
        self.assertEqual(m.rd(ACTORS[1] + MOTION_SPEED0), ONE_F32)
        m.wr(m.base + legacy.MANAGER_ROOT, MANAGER + 0x100)
        m.call("mf_tick", 0)
        m.native_calls.clear()
        m.call("mf_constructor_hook", 0)
        self.assertEqual(m.native_calls, [(CONSTRUCTOR, 0)])

    def test_changed_parameter_releases_live_actor_without_following_old_pointer(self):
        m = Machine()
        orig = m.default_speeds()[0]
        m.call("mf_tick", 0x20C0)
        m.call("mf_pin", ACTORS[0])
        m.wr(ACTORS[0] + legacy.PARAM_POINTER, 0xDEAD0000)
        m.call("mf_pin", ACTORS[0])
        self.assertEqual(m.rd(ACTORS[0] + MOTION_SPEED0), orig[1])
        self.assertEqual(m.rd(ACTORS[0] + MOTION_SPEED1), orig[2])

    def test_bad_memory_readonly_heap_and_range_overflow_fail_closed(self):
        for variant in range(4):
            m = Machine()
            orig = m.default_speeds()[0]
            if variant == 0:
                m.bad_query = True
            elif variant == 1:
                m.heap_perm = 1
            elif variant == 2:
                m.wr(MANAGER + legacy.SLOTS, 0xFFFFF000)
            else:
                m.heap_end = ACTORS[0] + legacy.CLASS_FLAG
            m.call("mf_tick", 0x20C0)
            self.assertEqual(m.speeds()[0], orig)

    def test_disable_restores_once_and_then_leaves_speeds_native(self):
        m = Machine()
        orig = m.default_speeds()[:2]
        m.call("mf_tick", 0x20C0)
        enabled = next(address for name, address in m.symbols.items() if "7ENABLED" in name)
        m.wr(enabled, 0, 1)
        m.call("mf_tick", 0)
        self.assertEqual(m.speeds()[:2], orig)
        custom = f32_bits(1.5)
        m.wr(ACTORS[0] + MOTION_SPEED0, custom)
        m.call("mf_tick", 0x20C0)
        self.assertEqual(m.rd(ACTORS[0] + MOTION_SPEED0), custom)

    def test_menu_commands_and_down_overrides_queued_freeze(self):
        m = Machine()
        orig = m.default_speeds()[:2]
        command = next(address for name, address in m.symbols.items() if "7COMMAND" in name)
        m.wr(command, 1)
        m.call("mf_tick", 0)
        self.assertEqual(m.frozen_flags()[:2], [True, True])
        m.wr(command, 1)
        m.call("mf_tick", 0x80C0)
        self.assertEqual(m.speeds()[:2], orig)
        m.wr(command, 1)
        m.call("mf_tick", 0)
        m.wr(command, 2)
        m.call("mf_tick", 0)
        self.assertEqual(m.speeds()[:2], orig)

    def test_hooks_without_latched_monsters_make_no_system_call(self):
        m = Machine()
        m.wr(CALLBACK, 0xE12FFF1E)
        for name in DETOURS[:3]:
            m.call(name, ACTORS[0], CALLBACK)
        m.call("mf_speed_hook", ACTORS[0])
        self.assertEqual(m.call("mf_ai_act_hook", ACTORS[0], 0), NATIVE_AI_RET)
        m.call("mf_apply_pos_hook", ACTORS[0])
        m.call("mf_lookat_hook", ACTORS[0])
        self.assertEqual(m.queries, [])
        self.assertEqual([site for site, _ in m.native_calls],
                         list(DISPATCHERS) + [SPEED, AI_ACT, APPLY_POS, LOOKAT])
        self.assertEqual(m.speeds(), m.default_speeds())

    def test_native_callback_removal_does_not_dereference_deleted_actor(self):
        m = Machine()
        actor = ACTORS[0]
        m.call("mf_tick", 0x20C0)

        def remove(u, address, size, data):
            if address == CALLBACK:
                m.wr(MANAGER + legacy.SLOTS, 0)
                u.mem_unmap(actor, 0x10000)
                u.reg_write(ar.UC_ARM_REG_PC, u.reg_read(ar.UC_ARM_REG_LR))

        m.u.hook_add(uc.UC_HOOK_CODE, remove)
        m.call("mf_dispatch0", actor, CALLBACK)
        self.assertEqual(m.rd(m.symbols["MF_READY"], 1), 1)

    @unittest.skipUnless(MAIN_IMAGE.exists(), "Extract MHGU 1.4.0 for native coordinate copy replay")
    def test_delayed_native_position_copy_and_twenty_hits_with_the_compiled_plugin(self):
        m = Machine()
        image = legacy.check_source()
        m.u.mem_write(m.base + 0xC27CC, image[0xC27CC:0xC2844])
        # After 5 hits, corrupts param+0x40..48 (pos) and param+0x54 (yaw), runs real 0xC27CC,
        # and copies root pos back to display pos.
        words = [0xE92D4010, 0xE5902100, 0xE2422019, 0xE5802100,
                 0xE3A02000, 0xE5802108, 0xE5903110, 0xE2833001,
                 0xE5803110, 0xE3530005, 0]
        words += [0xE3011428, 0xE7901001, 0xE3002000, 0xE3442FA0,
                  0xE5812040, 0xE5812044, 0xE5812048,
                  0xE3022345, 0xE5812054]
        target = m.base + 0xC27CC
        words += [0xE3003000 | (target & 0xF000) << 4 | (target & 0xFFF),
                  0xE3403000 | (target >> 16 & 0xF000) << 4 | (target >> 16 & 0xFFF),
                  0xE12FFF33, 0xE3011370, 0xE0801001, 0xE891000E,
                  0xE5801040, 0xE5802044, 0xE5803048]
        words[10] = legacy.branch_word(CALLBACK + 40, CALLBACK + len(words) * 4, condition=3)
        words.append(0xE8BD8010)
        m.u.mem_write(CALLBACK, struct.pack(f"<{len(words)}I", *words))
        actor, xyz, rot = ACTORS[0], m.xyz(ACTORS[0]), m.rot(PARAMS[0])
        m.wr(actor + 0x100, 1000)
        m.call("mf_tick", 0x20C0)
        for shot in range(20):
            m.wr(actor + 0x108, 1)
            m.call(DETOURS[shot % 3], actor, CALLBACK)
            self.assertEqual(m.xyz(actor), xyz)
            self.assertEqual(m.rot(PARAMS[0]), rot)
            self.assertEqual(bytes(m.u.mem_read(actor + EULER_ROT, 12)), rot)
            self.assertEqual(bytes(m.u.mem_read(actor + ROOT_ROT, 12)), rot)
            self.assertEqual(m.rd(actor + 0x100), 1000 - (shot + 1) * 25)
            self.assertEqual(m.rd(actor + 0x108), 0)
        self.assertEqual(m.rd(actor + 0x110), 20)
        m.call("mf_tick", 0x80C0)
        m.call(DETOURS[0], actor, CALLBACK)
        self.assertNotEqual(m.xyz(actor), xyz)
        self.assertNotEqual(m.rot(PARAMS[0]), rot)

    def test_speed_hook_blocks_latched_and_preserves_vfp_for_unlatched(self):
        m = Machine()
        m.call("mf_tick", 0x20C0)
        # Latched actor: blocked, speeds stay zero, native FN_EN_SPEED not called.
        m.wr(PARAMS[0] + PARAM_SPEED, ONE_F32)
        m.wr(ACTORS[0] + MOTION_SPEED0, ONE_F32)
        m.wr(ACTORS[0] + MOTION_SPEED1, ONE_F32)
        for index in range(4, 12):
            m.u.reg_write(getattr(ar, f"UC_ARM_REG_R{index}"), 0xCAFE0000 + index)
        for index in range(32):
            m.u.reg_write(getattr(ar, f"UC_ARM_REG_D{index}"), 0x1122334455660000 + index)
        m.native_calls.clear()
        m.call("mf_speed_hook", ACTORS[0])
        self.assertEqual(m.native_calls, [])
        self.assertEqual(m.speeds()[0], (0, 0, 0))
        self.assertEqual(m.rd(ACTORS[0] + MOTION_DELTA), 0)
        self.assertEqual(m.u.reg_read(ar.UC_ARM_REG_SP), STACK)
        for index in range(4, 12):
            self.assertEqual(m.u.reg_read(getattr(ar, f"UC_ARM_REG_R{index}")), 0xCAFE0000 + index)
        for index in range(32):
            self.assertEqual(m.u.reg_read(getattr(ar, f"UC_ARM_REG_D{index}")), 0x1122334455660000 + index)
        # Unlatched actor: fast path makes zero syscalls and forwards to native with s0/D0..D31 intact.
        m.queries.clear()
        m.native_calls.clear()
        m.call("mf_speed_hook", ACTORS[2])
        self.assertEqual(m.queries, [])
        self.assertEqual(m.native_calls, [(SPEED, ACTORS[2])])
        for index in range(32):
            self.assertEqual(m.u.reg_read(getattr(ar, f"UC_ARM_REG_D{index}")), 0x1122334455660000 + index)

    def test_ai_act_hook_skips_live_latched_and_auto_releases_on_death(self):
        m = Machine()
        m.diagnostic()
        orig0 = m.default_speeds()[0]
        # Seed live HP for all three large monsters.
        for index in range(3):
            m.wr(PARAMS[index] + PARAM_HP, 500)
            m.wr(PARAMS[index] + PARAM_HP_MAX, 1000)
        m.call("mf_tick", 0x20C0)
        m.native_calls.clear()
        # Live latched actor: AI/action skipped and returns 1 (transform/collider pipeline continues).
        self.assertEqual(m.call("mf_ai_act_hook", ACTORS[0], 0), 1)
        self.assertEqual(m.native_calls, [])
        # Unlatched actor: forwarded to native (zero syscalls), returns NATIVE_AI_RET.
        m.queries.clear()
        self.assertEqual(m.call("mf_ai_act_hook", ACTORS[2], 1), NATIVE_AI_RET)
        self.assertEqual(m.queries, [])
        self.assertEqual(m.native_calls, [(AI_ACT, ACTORS[2])])
        m.events()  # drain freeze log
        # Lethal hit drops HP to 0: mf_ai_act_hook auto-releases, restores speed, and calls native AI/death.
        m.wr(PARAMS[0] + PARAM_HP, 0)
        m.native_calls.clear()
        self.assertEqual(m.call("mf_ai_act_hook", ACTORS[0], 1), NATIVE_AI_RET)
        self.assertEqual(m.native_calls, [(AI_ACT, ACTORS[0])])
        self.assertEqual(m.speeds()[0], orig0)
        self.assertEqual(m.events(), [f"[monster_freeze] release actor={ACTORS[0]:08x} xyz=100.00,4.00,-200.00"])
        # Re-pressing freeze will not latch an already-dead monster (HP <= 0 with hp_max > 0).
        m.call("mf_tick", 0x20C0)
        self.assertEqual(m.speeds()[0], orig0)

    def test_apply_pos_and_lookat_hooks_clamp_rotation_velocity_and_skip_lookat(self):
        m = Machine()
        m.call("mf_tick", 0x20C0)
        actor, param = ACTORS[0], PARAMS[0]
        xyz, rot, quat = m.xyz(actor), m.rot(param), m.quat(actor)
        m.call("mf_pin", actor)
        # Corrupt position, rotation mirrors, quaternion, vertical velocity, move delta and speeds.
        m.u.mem_write(actor + legacy.POSITION, bytes(12))
        m.u.mem_write(param + PARAM_ROT, struct.pack("<3I", 0x1111, 0x2222, 0x3333))
        m.u.mem_write(actor + ROOT_ROT, struct.pack("<3I", 0x4444, 0x5555, 0x6666))
        m.u.mem_write(actor + EULER_ROT, struct.pack("<3I", 0x7777, 0x8888, 0x9999))
        m.u.mem_write(actor + QUATERNION, bytes(16))
        m.wr(param + PARAM_VEL_Y, f32_bits(-25.0))
        m.u.mem_write(actor + MOVE_DELTA, struct.pack("<3f", 12.0, -4.0, 9.0))
        m.wr(param + PARAM_SPEED, ONE_F32)
        m.wr(actor + MOTION_SPEED0, ONE_F32)
        m.wr(actor + MOTION_SPEED1, ONE_F32)
        m.native_calls.clear()
        m.call("mf_apply_pos_hook", actor)
        self.assertEqual(m.native_calls, [(APPLY_POS, actor)])
        self.assertEqual(m.xyz(actor), xyz)
        self.assertEqual(m.rot(param), rot)
        self.assertEqual(bytes(m.u.mem_read(actor + ROOT_ROT, 12)), rot)
        self.assertEqual(bytes(m.u.mem_read(actor + EULER_ROT, 12)), rot)
        self.assertEqual(m.quat(actor), quat)
        self.assertEqual(m.rd(param + PARAM_VEL_Y), 0)
        self.assertEqual(bytes(m.u.mem_read(actor + MOVE_DELTA, 12)), bytes(12))
        self.assertEqual(m.speeds()[0], (0, 0, 0))
        # Look-at is skipped for latched actor and forwarded with zero syscalls for unlatched actor.
        m.native_calls.clear()
        m.call("mf_lookat_hook", actor)
        self.assertEqual(m.native_calls, [])
        m.queries.clear()
        m.call("mf_lookat_hook", ACTORS[2])
        self.assertEqual(m.queries, [])
        self.assertEqual(m.native_calls, [(LOOKAT, ACTORS[2])])

    def test_dispatch_detours_preserve_aapcs_and_process_twenty_hits(self):
        for base in BASES:
            m = Machine(base)
            m.call("mf_tick", 0x20C0)
            actor, xyz = ACTORS[0], m.xyz(ACTORS[0])
            hits = []

            def callback(u, address, size, data):
                if address != CALLBACK:
                    return
                hits.append(address)
                self.assertEqual(u.reg_read(ar.UC_ARM_REG_SP) % 8, 0)
                self.assertEqual(u.reg_read(ar.UC_ARM_REG_R0), actor)
                self.assertEqual(u.reg_read(ar.UC_ARM_REG_R1), CALLBACK)
                for index in range(32):
                    self.assertEqual(u.reg_read(getattr(ar, f"UC_ARM_REG_D{index}")),
                                     0x123456789ABC0000 + index)
                self.assertEqual(m.xyz(actor), xyz)
                m.wr(actor + 0x100, m.rd(actor + 0x100) - 25)
                m.wr(actor + 0x108, 0)
                m.u.mem_write(actor + legacy.POSITION, bytes(12))
                m.wr(PARAMS[0], 0xFFFFFFFF)
                u.reg_write(ar.UC_ARM_REG_R0, 0x12345678)
                u.reg_write(ar.UC_ARM_REG_PC, u.reg_read(ar.UC_ARM_REG_LR))

            m.u.hook_add(uc.UC_HOOK_CODE, callback)
            m.wr(actor + 0x100, 1000)
            for shot in range(20):
                for index in range(2, 13):
                    m.u.reg_write(getattr(ar, f"UC_ARM_REG_R{index}"), 0xAABB0000 + index)
                for index in range(32):
                    m.u.reg_write(getattr(ar, f"UC_ARM_REG_D{index}"), 0x123456789ABC0000 + index)
                m.wr(actor + 0x108, 1)
                m.native_calls.clear()
                result = m.call(DETOURS[shot % 3], actor, CALLBACK)
                self.assertEqual(m.native_calls, [(DISPATCHERS[shot % 3], actor)])
                self.assertEqual(result, 0x12345678)
                self.assertEqual(m.u.reg_read(ar.UC_ARM_REG_SP), STACK)
                for index in range(4, 12):
                    self.assertEqual(m.u.reg_read(getattr(ar, f"UC_ARM_REG_R{index}")), 0xAABB0000 + index)
                for index in range(32):
                    self.assertEqual(m.u.reg_read(getattr(ar, f"UC_ARM_REG_D{index}")), 0x123456789ABC0000 + index)
                self.assertEqual(m.xyz(actor), xyz)
                self.assertEqual(m.rd(actor + 0x100), 1000 - (shot + 1) * 25)
                self.assertEqual(m.rd(actor + 0x108), 0)
                for offset in [legacy.ROOT_POSITION, legacy.POSITION, 0xA0, 0xE0]:
                    self.assertEqual(bytes(m.u.mem_read(actor + offset, 12)), xyz, hex(offset))
                self.assertEqual(bytes(m.u.mem_read(PARAMS[0], 12)), xyz)
                self.assertEqual(bytes(m.u.mem_read(PARAMS[0] + legacy.POSITION, 12)), xyz)
                # Affine matrix column 3 (m03/m13/m23 = 0, m33 = 1.0f) must stay untouched.
                for base_off in (0x70, 0xB0):
                    for col3 in (0x0C, 0x1C, 0x2C):
                        self.assertEqual(m.rd(actor + base_off + col3), 0, hex(base_off + col3))
                    self.assertEqual(m.rd(actor + base_off + 0x3C), 0x3F800000, hex(base_off + 0x3C))
            self.assertEqual(len(hits), 20)

    def test_transform_and_constructor_detours_call_the_native_entry_once(self):
        m = Machine()
        m.call("mf_tick", 0x20C0)
        actor, xyz = ACTORS[0], m.xyz(ACTORS[0])
        m.call("mf_pin", actor)
        for name, site in [("mf_transform_hook", TRANSFORM), ("mf_constructor_hook", CONSTRUCTOR)]:
            m.native_calls.clear()
            m.u.mem_write(actor + legacy.POSITION, bytes(12))
            for index in range(4, 12):
                m.u.reg_write(getattr(ar, f"UC_ARM_REG_R{index}"), 0xABCD0000 + index)
            for index in range(32):
                m.u.reg_write(getattr(ar, f"UC_ARM_REG_D{index}"), 0x0FEDCBA987650000 + index)
            m.call(name, actor)
            self.assertEqual(m.native_calls, [(site, actor)], name)
            self.assertEqual(m.u.reg_read(ar.UC_ARM_REG_SP), STACK)
            for index in range(4, 12):
                self.assertEqual(m.u.reg_read(getattr(ar, f"UC_ARM_REG_R{index}")), 0xABCD0000 + index)
            for index in range(32):
                self.assertEqual(m.u.reg_read(getattr(ar, f"UC_ARM_REG_D{index}")), 0x0FEDCBA987650000 + index)
            # Transform clamps before its native run; the constructor only drops the record.
            self.assertEqual(m.xyz(actor), xyz if site == TRANSFORM else bytes(12), name)
        m.wr(actor + MOTION_SPEED0, ONE_F32)
        m.call("mf_pin", actor)
        self.assertEqual(m.rd(actor + MOTION_SPEED0), ONE_F32)
        self.assertEqual(m.xyz(actor), bytes(12))

    def test_nothing_is_logged_while_the_diagnostic_log_is_off(self):
        m = Machine()
        actor = ACTORS[0]
        m.call("mf_tick", 0x20C0)
        m.call("mf_pin", actor)
        m.call("mf_tick", 0x80C0)
        self.assertEqual(m.events(), [])
        # Turning it on later does not replay events from while it was off.
        m.diagnostic()
        self.assertEqual(m.events(), [])
        # Events queued just before switching off are dropped, not printed.
        m.call("mf_tick", 0x20C0)
        m.call("mf_pin", actor)
        m.diagnostic(False)
        self.assertEqual(m.events(), [])

    def test_freeze_and_restore_log_one_line_each(self):
        m = Machine()
        m.diagnostic()
        first, second = ACTORS[0], ACTORS[1]
        m.call("mf_tick", 0x20C0)
        # Selected, but the position is only locked by the next native pin.
        self.assertEqual(m.events(), [])
        m.call("mf_pin", first)
        self.assertEqual(m.events(), [
            f"[monster_freeze] freeze actor={first:08x} xyz=100.00,4.00,-200.00"])
        m.call("mf_pin", first)
        self.assertEqual(m.events(), [])  # one line per freeze, not per pin
        m.call("mf_tick", 0x80C0)
        self.assertEqual(m.events(), [
            f"[monster_freeze] restore actor={first:08x} xyz=100.00,4.00,-200.00",
            f"[monster_freeze] restore actor={second:08x} xyz=-"])
        self.assertEqual(m.events(), [])

    def test_a_rebuilt_actor_is_logged_as_lost_without_reading_it(self):
        m = Machine()
        m.diagnostic()
        actor = ACTORS[0]
        m.call("mf_tick", 0x20C0)
        m.call("mf_pin", actor)
        m.events()
        m.queries.clear()
        m.call("mf_constructor", actor)
        self.assertEqual(m.queries, [])
        self.assertEqual(m.events(), [f"[monster_freeze] lost actor={actor:08x} xyz=100.00,4.00,-200.00"])

    def test_garbage_position_bits_print_as_hex(self):
        m = Machine()
        m.diagnostic()
        actor = ACTORS[0]
        m.u.mem_write(actor + legacy.POSITION, struct.pack("<3I", 0x7FC00000, 0x4E6E6B28, 0))
        m.call("mf_tick", 0x20C0)
        m.call("mf_pin", actor)
        self.assertEqual(m.events(), [
            f"[monster_freeze] freeze actor={actor:08x} xyz=#7FC00000,#4E6E6B28,0.00"])

    def test_hook_helpers_are_integer_only_and_have_no_runtime_imports_or_panics(self):
        data = ELF.read_bytes()
        sections = elf.sections(data)
        symbols = elf.elf_symbols(data, sections, 2)
        functions = {s["value"]: s for s in symbols if s["info"] & 15 == 2 and s["size"]}
        mappings = sorted((s["value"], s["name"]) for s in symbols if s["name"].startswith(("$a", "$d")))
        decoder = Cs(CS_ARCH_ARM, CS_MODE_ARM)
        roots = [s["value"] for s in symbols if s["name"] in
                 ("mf_tick", "mf_pin", "mf_pin_all", "mf_constructor") + DETOURS]
        self.assertEqual(len(roots), 4 + len(DETOURS))
        pending, seen = roots[:], set()
        while pending:
            address = pending.pop()
            if address in seen:
                continue
            seen.add(address)
            function = functions[address]
            end = address + function["size"]
            section = next(s for s in sections if s["addr"] <= address < s["addr"] + s["size"])
            for pc in range(address, end, 4):
                mode = next(name for start, name in reversed(mappings) if start <= pc)
                if mode.startswith("$d"):
                    continue
                offset = section["off"] + pc - section["addr"]
                instructions = list(decoder.disasm(data[offset:offset + 4], pc))
                self.assertEqual(len(instructions), 1, hex(pc))
                instruction = instructions[0]
                self.assertFalse(instruction.mnemonic.startswith("v"), (function["name"], instruction.mnemonic))
                self.assertNotIn(instruction.mnemonic, ("ldrex", "strex", "ldrexb", "strexb"))
                direct = re.fullmatch(r"b(l)?(eq|ne|cs|cc|mi|pl|vs|vc|hi|ls|ge|lt|gt|le|al)?", instruction.mnemonic)
                if direct and instruction.op_str.startswith("#"):
                    target = int(instruction.op_str.lstrip("#"), 16)
                    if direct.group(1) or not address <= target < end:
                        self.assertIn(target, functions, (function["name"], instruction.op_str))
                        self.assertNotIn("panic", functions[target]["name"])
                        pending.append(target)


if __name__ == "__main__":
    unittest.main()
