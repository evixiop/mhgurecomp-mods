#!/usr/bin/env python3
"""在 Unicorn 里运行 custom_damage_text.nro 的测试框架。

加载发布目录里的 NRO, 应用重定位, 把全部导入(Forge、ImGui、malloc)换成 Python 实现, 再摆一个假的
游戏 main 模块(五个 hook 入口、玩家表、相机虚表、`MtFile`、语言导入)。之后可以像游戏那样调用
插件的 hook 和回调, 并读出它画了什么、写了什么日志、存了什么文件。不需要游戏和模拟器。

    emu = Plugin()
    emu.boot()                          # forge_onLoad / forge_onInit / forge_onImGuiInit + 第一帧
    emu.submit_camera()                 # 游戏提交主相机
    emu.strike(damage=120, pos=(0, 0, 10))
    print(emu.frame())                  # [{'text': '120', 'x': .., 'y': .., 'px': .., 'color': ..}, ..]

`tests/test_dmgtext_plugin.py` 是它的使用者; 直接运行本文件会跑一个最小场景并打印结果。

hook 的两条硬约束在这里检查(见 `Plugin.call_hook`):
- detour 里执行的每一条指令都不能是 VFP / NEON 指令;
- 调到原函数时, 以及 detour 返回时, `d0–d15` 都必须和进入时一样。
"""
from __future__ import annotations

import os
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
REPO = ROOT.parents[1]
DEPS = REPO / ".test-deps"  # 可选: pip --target 装的离线依赖
if hasattr(os, "add_dll_directory") and (DEPS / "unicorn" / "lib").is_dir():
    os.add_dll_directory(str(DEPS / "unicorn" / "lib"))
if DEPS.is_dir():
    sys.path.insert(0, str(DEPS))

from unicorn import UC_ARCH_ARM, UC_HOOK_CODE, UC_HOOK_INTR, UC_HOOK_MEM_UNMAPPED, UC_MODE_ARM, Uc, UcError
from unicorn import arm_const as arm

NRO = ROOT / "release" / "Custom-Damage-Text" / "romfs" / "nativeNX" / "plugins" / "custom_damage_text.nro"

# ---------------------------------------------------------------- 地址布局
PLUGIN = 0x5000_0000
STUBS = 0x5800_0000          # 导入 / 游戏函数桩, 每个 4 字节 `bx lr`
STUBS_SIZE = 0x1_0000
RETURN = STUBS + STUBS_SIZE - 4
STACK_TOP = 0x6010_0000
STACK_SIZE = 0x10_0000
HEAP = 0x3000_0000           # malloc 和测试对象
HEAP_SIZE = 0x80_0000
MAIN = 0x0800_4000           # 假的 main 模块基址
MAIN_SPAN = 0x214_7000      # main 到 .bss 末尾(metadata.json 的 bss_end), 与 game.rs 相同
SDK = 0x7000_0000            # 假的 nnSdk 代码页

# ---------------------------------------------------------------- 游戏事实(与 plugin/src/game.rs 相同)
HIT_DISPATCH, AFFINITY, PART_DAMAGE, VIEW_RENDER, CAMERA_SUBMIT = 0x170968, 0x17885C, 0x9D6F8, 0xB8909C, 0x885844
PLAYER_HIT_APPLY, SHELL_HIT_SETUP, PROWLER_HIT_APPLY = 0x2B72D4, 0x4A2790, 0x113729C
TYPE_DAMAGE, POISON_UPDATE, BLAST_PROC = 0x9D8B4, 0xA2664, 0xAAC54
AMMO_CONSUME, SHARPNESS_CHANGE = 0x3016F0, 0x2AD288
CHALLENGE_SHEATH, ROLL_SHARPEN, ABS_READINESS = 0x2AC990, 0x2DF9D0, 0x2E491C
WHETSTONE_ACT, VALOR_DB_SHARPEN = 0x2D6634, 0x11BEAE0
ENTRY_WORDS = {
    HIT_DISPATCH: (0xE92D41F0, 0xE24DD010),
    AFFINITY: (0xE92D41F0, 0xED2D8B02),
    PART_DAMAGE: (0xE92D4BF0, 0xED2D8B02),
    VIEW_RENDER: (0xE92D4BF0, 0xE28DB018),
    CAMERA_SUBMIT: (0xE92D4FF0, 0xE28DB01C),
    PLAYER_HIT_APPLY: (0xE92D4FF0, 0xE24DD014),
    SHELL_HIT_SETUP: (0xE92D4FF0, 0xE24DD014),
    PROWLER_HIT_APPLY: (0xE92D4BF0, 0xE24DD020),
    TYPE_DAMAGE: (0xE92D4FF0, 0xE24DD004),
    POISON_UPDATE: (0xE92D48F0, 0xED2D8B02),
    BLAST_PROC: (0xE92D41F0, 0xE24DD008),
    AMMO_CONSUME: (0xE92D48F0, 0xE24DD008),
    SHARPNESS_CHANGE: (0xE92D48F0, 0xE1A06002),
    CHALLENGE_SHEATH: (0xE92D4010, 0xE1A04000),
    ROLL_SHARPEN: (0xE92D41F0, 0xE1A08001),
    ABS_READINESS: (0xE92D4BF0, 0xE3A01000),
    WHETSTONE_ACT: (0xE92D4830, 0xE24DD008),
    VALOR_DB_SHARPEN: (0xE92D4830, 0xE24DD008),
}
MAIN_CAMERA_VTABLE = 0x1730D0C
ENEMY_MANAGER, ENEMY_SLOTS, ENEMY_SLOT_COUNT = 0x1851FE0, 0x1C, 10
PLAYER_MANAGER, PLAYER_SLOTS = 0x1885B58, 0x1C
LOCAL_INFO, LOCAL_INDEX = 0x188CA48, 0x30
DESIRED_LANGUAGE_GOT = 0x183822C
SMAIN = 0x2126764
SMAIN_FPS = 0x38
DEPART = 0x188AD90
DEPART_REMAIN_TICKS = 0x1C
DEPART_PHASE = 0x4C
DEPART_STATUS = 0x50
DEPART_QUEST_DATA = 0xA4
DEPART_LIMIT_MIN = 0xCC
DEPART_QUEST_ID = 0xE0
DEPART_SPAN = 0xE4
DEPART_UNLIMITED = 0x1777
FIND_DTI = 0x7AEF68          # mhgu-forge 1.4.1 的 MtDti::find 调用的游戏函数
VIEWPORT_CAMERA = 0x24
HIT_SPAN = 0xB0
HIT_STRIDE = 0xB8
SHELL_HIT_BASE = 0x13A8
SHELL_HIT_SLOTS = 4
SHELL_SETUP_PARAM = 0x136C
SHELL_SETUP_SH_IDX = 0x08
HIT_ACTIVE = 0x05
HIT_BOUNCE_LEVEL = 0x06
HIT_SEQ = 0x34
HIT_MV = 0x38
HIT_FLAG_SHOT = 1 << 0
HIT_FLAG_MELEE = 1 << 5
HIT_FLAG_DB_HALF_SHARP = 1 << 12
HIT_FLAG_SPECIAL_MELEE = 1 << 15
HIT_FLAG_KINSECT = 1 << 16
HIT_FLAG_NO_SHARP_LOSS = 1 << 27
HIT_SUBFLAGS = 0x40
ZONE_INFO_PART = 0x06
ENEMY_FAST_PARTS = 8
ENEMY_HZ_TABLE = 0x1428
ENEMY_HZ_PTRS = 0x418
ENEMY_POS = 0x40
ACTOR_AREA_ID = 0x1054
ENEMY_IS_LARGE = 0x7652
ENEMY_FORM = 0xB5F0
ENEMY_ACTIVE = 0xB5F9
ENEMY_FORM_SPAN = 0xB5F8
ENEMY_PARAM_ALIVE_FLAG = 0x1A8
ENEMY_PARAM_HP = 0x370
ENEMY_PARAM_MAX_HP = 0x374
ENEMY_PARAM_MIN_HP_RATIO = 0x380
ENEMY_PARAM_PART_DMG = 0x488
ENEMY_PARAM_RAGE_STATE = 0x518
ENEMY_PARAM_STATUS_SPAN = 0x1AC
ENEMY_PARAM_POISON_DMG = 0x5D66
ENEMY_PARAM_BLAST_PART = 0x5DB0
DMG_TYPE_FIRE = 5
DMG_TYPE_WATER = 6
DMG_TYPE_THUNDER = 7
DMG_TYPE_DRAGON = 8
DMG_TYPE_ICE = 9
DMG_TYPE_ELEM_MIN = 5
DMG_TYPE_ELEM_MAX = 9
DMG_TYPE_PHYS_SPECIAL = 10
PLAYER_DAMAGE_WEIGHTS = 0x2B70
PLAYER_ACT_ST = 0x2506
PLAYER_ACT_NO = 0x250A
PLAYER_EQUIP_MGR = 0x13C4
PLAYER_NET_FLAGS = 0x13CC
PLAYER_NET_LOCAL = 1 << 0
PLAYER_NET_PROWLER = 1 << 3
EQUIP_SKILL_OBJ = 0x18C
EQUIP_OTOMO_SKILLS = 0x250
EQUIP_OTOMO_SKILL_SLOTS = 8
EQUIP_WEAPON_TYPE = 0x4D4
SKILL_BITSET = 0x3DC
SKILL_BITSET_WORDS = 11
PLAYER_ITEM_ID = 0x2520
ITEM_ALCHEMY_WHETSTONE = 0x00FC
PLAYER_ACTION_RNG = 0x2522
PLAYER_SHARPNESS = 0x2774
PLAYER_SHARPNESS_MAX = 0x2778
PLAYER_BUFF_FLAGS_0 = 0x2840
PLAYER_BUFF_FLAGS_1 = 0x2844
BUFF0_CHALLENGER = 1 << 26
BUFF1_HEAVY_POLISH = 1 << 9
WEAPON_SNS = 1
WEAPON_IG = 13
SKILL_RAZOR_SHARP = 0x55
SKILL_HEAVY_POLISH = 0x59
SKILL_BLADESCALE_HONE = 0x5F
SKILL_AMMO_SAVER = 0x8B
SKILL_CHALLENGER_2 = 0xB5
SKILL_CHALLENGER_1 = 0xB6
SKILL_STONEFIST_SOUL = 0x10C
SKILL_DEADEYE_SOUL = 0x111
SKILL_NIGHTCLOAK_SOUL = 0x116
SKILL_SOULSEER_SOUL = 0x118
SKILL_STONEFIST_SOUL_X = 0x11E
SKILL_DEADEYE_SOUL_X = 0x123
SKILL_NIGHTCLOAK_SOUL_X = 0x128
SKILL_RUSTRAZOR_SOUL_X = 0x129
SKILL_SOULSEER_SOUL_X = 0x12A
SKILL_MANTIS_SHARP = 0x12F
OTOMO_SKILL_CHALLENGER = 0x3B
WEAPON_VTABLE_SNS = 0x0174A354
WEAPON_VTABLE_LANCE = 0x0174B4F0
WEAPON_VTABLE_LS = 0x0174CF64
WEAPON_VTABLE_DB = 0x0174F2B4
WEAPON_VTABLE_IG = 0x01750450
WEAPON_VTABLE_HBG = 0x0174BDC4
WEAPON_VTABLE_PROWLER = 0x017515EC
ACT_ST_WEAPON = 0x0010
SHELL_VTABLE_PLCOM_001 = 0x0175EA60
SHELL_VTABLE_PLCOM_004 = 0x0175EE8C
SHELL_VTABLE_PLCOM_005 = 0x0175EFF0
SHELL_VTABLE_PLCOM_007 = 0x0175F2B8
SHELL_VTABLE_PLCOM_008 = 0x0175F450
SHELL_VTABLE_PLCOM_009 = 0x0175F614
SHELL_VTABLE_PLCOM_011 = 0x0175F970
SHELL_VTABLE_ST002 = 0x01764AE0
SHELL_VTABLE_ST003 = 0x01764C78
SHELL_VTABLE_W04_000 = 0x01760820
SHELL_VTABLE_W09_000 = 0x01761114
SHELL_VTABLE_W10_000 = 0x01761870
SHELL_VTABLE_W13_000 = 0x017623F8
SHELL_VTABLE_W14_003 = 0x01762F4C
SHELL_VTABLE_OT000 = 0x0175B7FC
SHELL_VTABLE_OT001 = 0x0175B994
WEAK_HITZONE = 45
KEY_FIELDS = [(0x6C, 1), (0x57, 1), (0x9C, 2), (0xA6, 2), (0xA8, 2), (0x40, 2), (0x52, 2), (0x94, 4), (0x98, 4)]

# Forge 菜单的基准字号(假的 ImGuiStyle.FontSizeBase)。
STYLE_FONT_SIZE = 15.0
# ImGuiIO 的字段偏移(cimgui 1.92, 32 位; 见 mhgu-forge-sys 的 imgui_bindings.rs)。
IO_DISPLAY_SIZE, IO_DELTA_TIME, IO_FONTS = 0x08, 0x18, 0x2C

BX_LR = 0xE12FFF1E
CORE_REGS = [getattr(arm, f"UC_ARM_REG_R{i}") for i in range(13)] + [arm.UC_ARM_REG_SP, arm.UC_ARM_REG_LR]
VFP_REGS = [getattr(arm, f"UC_ARM_REG_D{i}") for i in range(16)]


def f32_bits(value: float) -> int:
    return struct.unpack("<I", struct.pack("<f", value))[0]


def bits_f32(bits: int) -> float:
    return struct.unpack("<f", struct.pack("<I", bits & 0xFFFFFFFF))[0]


def is_fp_instruction(word: int) -> bool:
    """A32 指令字是不是 VFP / NEON 指令(协处理器 10/11, 或者无条件的 NEON 编码)。"""
    top = word >> 24
    if top in (0xF2, 0xF3):                       # NEON 数据处理
        return True
    if word & 0xFF100000 == 0xF4000000:           # NEON 装载 / 存储
        return True
    if (top & 0x0F) in (0x0C, 0x0D, 0x0E):        # 协处理器指令(含无条件的 vsel / vmaxnm)
        return (word >> 8) & 0xF in (10, 11)
    return False


def perspective(fov_scale: float = 1.0, aspect: float = 16 / 9, near: float = 1.0, far: float = 10000.0) -> list[float]:
    """行向量约定的透视矩阵(`clip = p · M`, `w = z`), 16 个数, 元素 (i, j) 在下标 i*4+j。"""
    q = far / (far - near)
    return [fov_scale / aspect, 0, 0, 0,
            0, fov_scale, 0, 0,
            0, 0, q, 1,
            0, 0, -near * q, 0]


def translation(x: float = 0.0, y: float = 0.0, z: float = 0.0) -> list[float]:
    """行向量约定的平移矩阵: 平移在第 4 行(下标 12..14)。"""
    return [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, x, y, z, 1]


def project(view: list[float], proj: list[float], pos, display=(1280.0, 720.0)):
    """测试用的独立实现: 世界坐标 -> 屏幕像素; 在相机后方时返回 None。"""
    def transform(matrix, vector):
        return [sum(vector[i] * matrix[i * 4 + j] for i in range(4)) for j in range(4)]
    clip = transform(proj, transform(view, [*pos, 1.0]))
    if clip[3] <= 1e-4:
        return None
    return ((0.5 + 0.5 * clip[0] / clip[3]) * display[0], (0.5 - 0.5 * clip[1] / clip[3]) * display[1])


class EmulationError(RuntimeError):
    pass


class Plugin:
    """一个加载好的插件实例。"""

    def __init__(self, nro: Path | str = NRO, *, files: dict[str, bytes] | None = None):
        self.image = Path(nro).read_bytes()
        self.uc = Uc(UC_ARCH_ARM, UC_MODE_ARM)
        self.uc.ctl_set_cpu_model(arm.UC_CPU_ARM_MAX)
        # 记录
        self.logs: list[tuple[int, str]] = []
        self.draws: list[dict] = []
        self.quads: list[dict] = []
        self.rects: list[dict] = []
        self.measures: list[tuple[str, float, str]] = []   # CalcTextSizeA: (字体, 字号, 文本)
        self.widgets: list[tuple] = []
        self.fonts_requested: list[str] = []
        self.font_stack: list[str] = []            # 菜单里压入的字体(PushFont / PopFont)
        self.font_pushes: list[tuple[str, float]] = []   # 每次 PushFont: (字体, 字号)
        self.id_stack: list[int] = []              # 菜单里压入的 ID(PushID / PopID)
        self.style_color_stack: list[tuple[int, int]] = []  # PushStyleColor / PopStyleColor
        self.indent_depth = 0                      # Indent / Unindent 嵌套深度
        self.next_item_width: float | None = None
        self.item_widths: dict[str, float | None] = {}
        self.tree_flags: dict[str, int] = {}
        self.button_styles: dict[str, dict[int, int]] = {}
        self.frame_count = 0                       # igGetFrameCount: 每帧回调 +1
        self.hooks: dict[int, int] = {}            # main 偏移 -> detour 地址
        self.hook_records: list[int] = []          # forge_hook_create 写 Hook 的地址(按 1.4.1 的 64 字节写)
        self.originals: dict[int, object] = {}     # main 偏移 -> fn(emu, args) -> int
        self.original_calls: list[tuple[int, list[int]]] = []
        self.fp_instructions: list[str] = []       # detour 里执行到的 VFP/NEON 指令
        self.fp_clobbers: list[str] = []           # d0–d15 被改动的记录
        self.queries: list[int] = []               # svcQueryMemory 查过的地址
        # 可调的环境
        self.files: dict[str, bytes] = dict(files or {})   # "app:/..." 与 "savedata:/..."
        self.unreadable: list[tuple[int, int]] = []        # svcQueryMemory 报告为未映射的区间
        self.savedata_mounts = True
        self.savedata_writes = True
        self.short_writes = False
        self.mounts = 0
        self.unmounts = 0
        self.language: bytes | None = b"en-US"     # None = GOT 槽没解析
        self.ui: dict[str, object] = {}            # 控件标签 -> 这一帧要做的操作
        self.tree_open = True
        self.log_level = 0
        # 内部
        self._names: dict[int, str] = {}
        self._handlers: dict[int, object] = {}
        self._exports: dict[str, int] = {}
        self._next_stub = STUBS
        self._heap = HEAP + 0x1000
        self._sizes: dict[int, int] = {}
        self._open: dict[int, dict] = {}           # MtFile 对象 -> 状态
        self.live_files: set[int] = set()          # 已创建未销毁的 MtFile 对象
        self._depth = 0
        self._tracing = 0
        self._fault = None
        self._fp_expect: list[list[int]] = []

        self._map_memory()
        self._load_nro()
        self._build_game()
        self.uc.hook_add(UC_HOOK_CODE, self._on_stub, begin=STUBS, end=STUBS + STUBS_SIZE - 1)
        self.uc.hook_add(UC_HOOK_CODE, self._on_stub, begin=SDK, end=SDK + 0xFFF)
        self.uc.hook_add(UC_HOOK_CODE, self._on_stub, begin=MAIN + FIND_DTI, end=MAIN + FIND_DTI + 3)
        self.uc.hook_add(UC_HOOK_CODE, self._on_plugin_code, begin=PLUGIN, end=PLUGIN + self._plugin_size - 1)
        self.uc.hook_add(UC_HOOK_INTR, self._on_interrupt)
        self.uc.hook_add(UC_HOOK_MEM_UNMAPPED, self._on_unmapped)

    # ------------------------------------------------------------ 内存
    def _map_memory(self) -> None:
        uc = self.uc
        uc.mem_map(STUBS, STUBS_SIZE)
        uc.mem_write(STUBS, struct.pack("<I", BX_LR) * (STUBS_SIZE // 4))
        uc.mem_map(STACK_TOP - STACK_SIZE, STACK_SIZE)
        uc.mem_map(HEAP, HEAP_SIZE)
        uc.mem_map(MAIN & ~0xFFF, (MAIN_SPAN + 0x2000) & ~0xFFF)
        uc.mem_map(SDK, 0x1000)
        uc.mem_write(SDK, struct.pack("<I", BX_LR) * 0x400)
        # 打开 VFP: 绘制线程的代码会用到。
        uc.reg_write(arm.UC_ARM_REG_C1_C0_2, uc.reg_read(arm.UC_ARM_REG_C1_C0_2) | (0xF << 20))
        uc.reg_write(arm.UC_ARM_REG_FPEXC, 0x40000000)

    def read(self, address: int, size: int) -> bytes:
        return bytes(self.uc.mem_read(address, size))

    def write(self, address: int, data: bytes) -> None:
        self.uc.mem_write(address, data)

    def u32(self, address: int) -> int:
        return struct.unpack("<I", self.read(address, 4))[0]

    def put32(self, address: int, value: int) -> None:
        self.write(address, struct.pack("<I", value & 0xFFFFFFFF))

    def cstr(self, address: int, limit: int = 4096) -> str:
        data = b""
        while b"\0" not in data and len(data) < limit:
            data += self.read(address + len(data), 64)
        return data.split(b"\0", 1)[0].decode("utf-8", "replace")

    def span(self, begin: int, end: int) -> str:
        return self.read(begin, end - begin).decode("utf-8", "replace") if begin and end > begin else ""

    def alloc(self, size: int, data: bytes = b"") -> int:
        address = self._heap
        self._heap = (self._heap + max(size, 1) + 15) & ~15
        if self._heap > HEAP + HEAP_SIZE:
            raise EmulationError("测试堆用完了")
        self._sizes[address] = size
        self.write(address, data.ljust(size, b"\0")) if size else None
        return address

    def string(self, text: str) -> int:
        return self.alloc(len(text.encode()) + 1, text.encode())

    # ------------------------------------------------------------ 加载 NRO
    def _load_nro(self) -> None:
        image = self.image
        if image[0x10:0x14] != b"NRO0":
            raise EmulationError("不是 NRO 文件")
        mod0 = struct.unpack_from("<I", image, 4)[0]
        if image[mod0:mod0 + 4] != b"MOD0":
            raise EmulationError("NRO 里没有 MOD0")
        dynamic_rel, _bss_start, bss_end = struct.unpack_from("<3i", image, mod0 + 4)
        self._plugin_size = (mod0 + bss_end + 0xFFF) & ~0xFFF
        self.uc.mem_map(PLUGIN, self._plugin_size)
        self.write(PLUGIN, image)

        tags: dict[int, int] = {}
        cursor = mod0 + dynamic_rel
        while True:
            tag, value = struct.unpack_from("<II", image, cursor)
            cursor += 8
            if tag == 0:
                break
            tags.setdefault(tag, value)
        symtab, strtab = tags[6], tags[5]

        def symbol(index: int) -> tuple[str, int, int]:
            name, value, _size, _info, _other, shndx = struct.unpack_from("<IIIBBH", image, symtab + 16 * index)
            end = image.index(b"\0", strtab + name)
            return image[strtab + name:end].decode(), value, shndx

        count = struct.unpack_from("<I", image, tags[4] + 4)[0]  # DT_HASH 的 nchain = 符号数
        resolved: list[int] = []
        for index in range(count):
            name, value, shndx = symbol(index)
            if shndx:
                resolved.append(PLUGIN + value)
                self._exports[name] = PLUGIN + value
            else:
                resolved.append(self._import(name) if name else 0)
        for table, size in ((0x11, 0x12), (0x17, 0x02)):  # DT_REL/DT_RELSZ, DT_JMPREL/DT_PLTRELSZ
            if table not in tags:
                continue
            for cursor in range(tags[table], tags[table] + tags[size], 8):
                offset, info = struct.unpack_from("<II", image, cursor)
                kind, index = info & 0xFF, info >> 8
                if kind == 23:                       # R_ARM_RELATIVE
                    value = PLUGIN + self.u32(PLUGIN + offset)
                elif kind in (21, 22):               # R_ARM_GLOB_DAT / R_ARM_JUMP_SLOT
                    value = resolved[index]
                elif kind == 2:                      # R_ARM_ABS32
                    value = resolved[index] + self.u32(PLUGIN + offset)
                else:
                    raise EmulationError(f"不支持的重定位类型 {kind}")
                self.put32(PLUGIN + offset, value)

    def _stub(self, name: str, handler) -> int:
        address = self._next_stub
        self._next_stub += 4
        if self._next_stub >= RETURN:
            raise EmulationError("桩区用完了")
        self._names[address] = name
        self._handlers[address] = handler
        return address

    def _import(self, name: str) -> int:
        handler = getattr(self, f"_imp_{name}", None)
        if handler is None:
            def handler(name=name):
                raise EmulationError(f"插件调用了没有实现的导入 {name}")
        return self._stub(name, handler)

    # ------------------------------------------------------------ 假的游戏
    def _build_game(self) -> None:
        for offset, (w0, w1) in ENTRY_WORDS.items():
            self.put32(MAIN + offset, w0)
            self.put32(MAIN + offset + 4, w1)
        # 玩家管理器: 4 个玩家对象(含 +0x2B70 斩/打权重, 默认纯斩 cut_w=100, imp_w=0), 本机是 0 号位。
        self.players = [self.alloc(0x2C00) for _ in range(4)]
        for player in self.players:
            self.put32(player + PLAYER_DAMAGE_WEIGHTS, 100)
        self.manager = self.alloc(0x40)
        for index, player in enumerate(self.players):
            self.put32(self.manager + PLAYER_SLOTS + 4 * index, player)
        self.local_info = self.alloc(0x40)
        self.put32(MAIN + PLAYER_MANAGER, self.manager)
        self.put32(MAIN + LOCAL_INFO, self.local_info)
        self.set_local_player(0)
        self.smain = self.alloc(0x80)
        self.write(self.smain + SMAIN_FPS, struct.pack("<f", 30.0))
        self.put32(MAIN + SMAIN, self.smain)
        self.depart = 0
        self.enemy_manager = 0
        self.default_target = self.enemy()
        # 语言导入: 默认已解析到假 SDK 里的函数。
        self._names[SDK] = "nn::oe::GetDesiredLanguage"
        self._handlers[SDK] = self._sdk_desired_language
        self.put32(MAIN + DESIRED_LANGUAGE_GOT, SDK)
        # MtDti::find -> MtFile 的 DTI -> 新建 MtFile。
        self._names[MAIN + FIND_DTI] = "MtDti::find"
        self._handlers[MAIN + FIND_DTI] = self._game_find_dti
        self.put32(MAIN + FIND_DTI, BX_LR)
        dti_vtable = self.alloc(0x20)
        self.put32(dti_vtable + 8, self._stub("MtDti::newInstance", self._game_new_file))
        self.file_dti = self.alloc(0x20)
        self.put32(self.file_dti, dti_vtable)
        self.file_vtable = self.alloc(21 * 4)
        methods = {1: self._file_destroy, 6: self._file_open, 7: self._file_close, 8: self._file_read,
                   12: self._file_write, 15: self._file_size}
        for index in range(21):
            handler = methods.get(index) or (lambda index=index: self._fail(f"MtFile 虚函数 {index} 不该被调用"))
            self.put32(self.file_vtable + 4 * index, self._stub(f"MtFile::v{index}", handler))
        # ImGui
        self.io = self.alloc(0x400)
        self.atlas = self.alloc(0x40)
        self.draw_list = self.alloc(0x40)
        self.forge_font = self.alloc(0x40)
        self.font_names = {self.forge_font: "forge"}
        self.style = self.alloc(0x400, struct.pack("<f", STYLE_FONT_SIZE))   # ImGuiStyle.FontSizeBase 在 +0
        self.put32(self.io + IO_FONTS, self.atlas)
        self.set_display(1280.0, 720.0)
        self.mount_point = self.string("savedata")
        # 主相机: 视口对象 -> 相机对象 -> 虚表。
        self.main_camera = self.alloc(0x80)
        self.put32(self.main_camera, MAIN + MAIN_CAMERA_VTABLE)
        self.other_camera = self.alloc(0x80)
        self.put32(self.other_camera, MAIN + 0x1700000)
        self.main_viewport = self.viewport(self.main_camera)
        self.other_viewport = self.viewport(self.other_camera)

    def _fail(self, message: str):
        raise EmulationError(message)

    def viewport(self, camera: int) -> int:
        viewport = self.alloc(0x100)
        self.put32(viewport + VIEWPORT_CAMERA, camera)
        return viewport

    def set_local_player(self, index: int) -> None:
        self.put32(self.local_info + LOCAL_INDEX, index)

    def set_quest_state(self, *, on_map: bool, phase: int = 1, status: int = 2,
                        quest_id: int = 101, quest_data: int | None = None,
                        remain_ticks: int | None = None, limit_min: int | None = None,
                        unlimited: bool | None = None) -> None:
        """写入假的任务出发对象 `DEPART`, 模拟进任务、换区、结算与回村。"""
        if self.depart == 0:
            self.depart = self.alloc(0x1800)
            self.put32(MAIN + DEPART, self.depart)
        qdata = (0x4000_1000 if quest_data is None else quest_data) if on_map else 0
        self.put32(self.depart + DEPART_PHASE, phase)
        self.write(self.depart + DEPART_STATUS, bytes([status & 0xFF]))
        self.put32(self.depart + DEPART_QUEST_DATA, qdata)
        self.put32(self.depart + DEPART_QUEST_ID, quest_id)
        if remain_ticks is not None:
            self.write(self.depart + DEPART_REMAIN_TICKS, struct.pack("<i", remain_ticks))
        if limit_min is not None:
            self.write(self.depart + DEPART_LIMIT_MIN, struct.pack("<i", limit_min))
        if unlimited is not None:
            self.write(self.depart + DEPART_UNLIMITED, bytes([1 if unlimited else 0]))

    def set_quest_clock(self, *, remain_ticks: int, limit_min: int = 50,
                        fps: float = 30.0, unlimited: bool = False) -> None:
        """写入权威任务计时器(`sMain+0x38` 与 `DEPART+0x1C/+0xCC/+0x1777`)。"""
        self.write(self.smain + SMAIN_FPS, struct.pack("<f", fps))
        if self.depart == 0:
            self.depart = self.alloc(0x1800)
            self.put32(MAIN + DEPART, self.depart)
        self.write(self.depart + DEPART_REMAIN_TICKS, struct.pack("<i", remain_ticks))
        self.write(self.depart + DEPART_LIMIT_MIN, struct.pack("<i", limit_min))
        self.write(self.depart + DEPART_UNLIMITED, bytes([1 if unlimited else 0]))

    def set_damage_weights(self, player: int, cut_w: int, imp_w: int) -> None:
        self.put32(player + PLAYER_DAMAGE_WEIGHTS, (cut_w & 0xFF) | ((imp_w & 0xFF) << 8))

    def set_player_weapon(self, player: int, rel_vtable: int) -> None:
        self.put32(player, MAIN + rel_vtable)

    def set_player_action(self, player: int, act_st: int, act_no: int) -> None:
        self.write(player + PLAYER_ACT_ST, struct.pack("<HH", act_st & 0xFFFF, 0))
        self.write(player + PLAYER_ACT_NO, struct.pack("<H", act_no & 0xFFFF))

    def ensure_player_equip(self, player: int | None = None, *, weapon_type: int | None = None,
                            local: bool | None = None, prowler: bool | None = None) -> tuple[int, int]:
        """初始化玩家 `equip_mgr` / `skill_obj` 与 `net_flags`, 返回 `(equip_mgr, skill_obj)`。"""
        player = self.players[0] if player is None else player
        equip_mgr = self.u32(player + PLAYER_EQUIP_MGR)
        if not equip_mgr:
            equip_mgr = self.alloc(0x500)
            self.put32(player + PLAYER_EQUIP_MGR, equip_mgr)
            if local is None:
                local = True
            if prowler is None:
                prowler = False
        if local is not None or prowler is not None:
            cur_flags = self.u32(player + PLAYER_NET_FLAGS)
            if local is not None:
                cur_flags = (cur_flags | PLAYER_NET_LOCAL) if local else (cur_flags & ~PLAYER_NET_LOCAL)
            if prowler is not None:
                cur_flags = (cur_flags | PLAYER_NET_PROWLER) if prowler else (cur_flags & ~PLAYER_NET_PROWLER)
            self.put32(player + PLAYER_NET_FLAGS, cur_flags)
        skill_obj = self.u32(equip_mgr + EQUIP_SKILL_OBJ)
        if not skill_obj:
            skill_obj = self.alloc(SKILL_BITSET + SKILL_BITSET_WORDS * 4 + 0x20)
            self.put32(equip_mgr + EQUIP_SKILL_OBJ, skill_obj)
        if weapon_type is not None:
            self.write(equip_mgr + EQUIP_WEAPON_TYPE, bytes([weapon_type & 0xFF]))
        return equip_mgr, skill_obj

    def set_player_skill(self, skill_id: int, enabled: bool = True, *, player: int | None = None) -> None:
        _equip_mgr, skill_obj = self.ensure_player_equip(player)
        addr = skill_obj + SKILL_BITSET + (skill_id >> 5) * 4
        word = self.u32(addr)
        bit = 1 << (skill_id & 31)
        self.put32(addr, (word | bit) if enabled else (word & ~bit))

    def set_prowler_skill(self, slot: int, skill_id: int, *, player: int | None = None) -> None:
        equip_mgr, _skill_obj = self.ensure_player_equip(player, prowler=True)
        self.write(equip_mgr + EQUIP_OTOMO_SKILLS + slot, bytes([skill_id & 0xFF]))

    def set_player_buff0(self, value: int, *, player: int | None = None) -> None:
        player = self.players[0] if player is None else player
        self.put32(player + PLAYER_BUFF_FLAGS_0, value)

    def set_player_buff1(self, value: int, *, player: int | None = None) -> None:
        player = self.players[0] if player is None else player
        self.put32(player + PLAYER_BUFF_FLAGS_1, value)

    def set_player_area(self, area_id: int, *, player: int | None = None) -> None:
        player = self.players[0] if player is None else player
        self.write(player + ACTOR_AREA_ID, bytes([area_id & 0xFF]))

    def set_player_item(self, item_id: int, *, player: int | None = None) -> None:
        player = self.players[0] if player is None else player
        self.write(player + PLAYER_ITEM_ID, struct.pack("<H", item_id & 0xFFFF))

    def set_player_sharpness(self, current: int, max_val: int = 200, *, player: int | None = None) -> None:
        player = self.players[0] if player is None else player
        self.write(player + PLAYER_SHARPNESS, struct.pack("<i", current))
        self.write(player + PLAYER_SHARPNESS_MAX, struct.pack("<i", max_val))

    def get_player_sharpness(self, player: int | None = None) -> int:
        player = self.players[0] if player is None else player
        return struct.unpack("<i", self.read(player + PLAYER_SHARPNESS, 4))[0]

    def set_enemy_area_state(self, target: int, *, area: int = 0, active: bool = True,
                             is_large: bool = True, alive: bool = True, rage: int | None = None) -> None:
        self.write(target + ACTOR_AREA_ID, bytes([area & 0xFF]))
        self.write(target + ENEMY_ACTIVE, bytes([1 if active else 0]))
        self.write(target + ENEMY_IS_LARGE, bytes([1 if is_large else 0]))
        table = self.u32(target + ENEMY_HZ_TABLE)
        if table:
            self.write(table + ENEMY_PARAM_ALIVE_FLAG, bytes([1 if alive else 0]))
            if rage is not None:
                self.write(table + ENEMY_PARAM_RAGE_STATE, bytes([rage & 0xFF]))

    def register_enemies(self, *enemies: int) -> None:
        """把怪物注册进全局怪物管理器 `sEnemy (MAIN + ENEMY_MANAGER)` 供同区怒态检测扫描。"""
        if self.enemy_manager == 0:
            self.enemy_manager = self.alloc(ENEMY_SLOTS + ENEMY_SLOT_COUNT * 4 + 0x20)
            self.put32(MAIN + ENEMY_MANAGER, self.enemy_manager)
        for i in range(ENEMY_SLOT_COUNT):
            ptr = enemies[i] if i < len(enemies) else 0
            self.put32(self.enemy_manager + ENEMY_SLOTS + i * 4, ptr)

    def _has_hunter_skill(self, player: int, skill_id: int) -> bool:
        equip_mgr = self.u32(player + PLAYER_EQUIP_MGR)
        if not equip_mgr:
            return False
        skill_obj = self.u32(equip_mgr + EQUIP_SKILL_OBJ)
        if not skill_obj:
            return False
        word = self.u32(skill_obj + SKILL_BITSET + (skill_id >> 5) * 4)
        return bool(word & (1 << (skill_id & 31)))

    def ammo_consume(self, item_id: int = 0x65, delta: int = -1, *, rng: int = 0,
                     player: int | None = None) -> int:
        """模拟 `AMMO_CONSUME (0x3016F0)`: 写入动作随机数 `player+0x2522` 并调用节弹 hook。"""
        player = self.players[0] if player is None else player
        self.write(player + PLAYER_ACTION_RNG, struct.pack("<H", rng & 0xFFFF))

        def orig(emu, _args):
            if delta < 0 and emu._has_hunter_skill(player, SKILL_AMMO_SAVER) and (rng % 100) < 20:
                return 1
            return 1

        self.originals[AMMO_CONSUME] = orig
        return self.call_hook(AMMO_CONSUME, player, item_id, delta & 0xFFFFFFFF)

    def _sharpness_orig(self, player: int, delta: int, ignore_skills: int, *, rs_rng_saves: bool) -> int:
        flags = self.u32(player + PLAYER_NET_FLAGS)
        if (flags & PLAYER_NET_LOCAL) == 0 or (flags & PLAYER_NET_PROWLER) != 0:
            return 0
        equip_mgr = self.u32(player + PLAYER_EQUIP_MGR)
        if not equip_mgr:
            return 0
        w = self.read(equip_mgr + EQUIP_WEAPON_TYPE, 1)[0]
        d = (w - 4) & 0xFF
        if d < 7 and ((0x47 >> d) & 1) != 0:
            return 0
        applied = delta
        if delta < 0:
            if self._has_hunter_skill(player, SKILL_HEAVY_POLISH) and (self.u32(player + PLAYER_BUFF_FLAGS_1) & BUFF1_HEAVY_POLISH):
                applied = 0
            elif ignore_skills == 0 and any(self._has_hunter_skill(player, sid) for sid in (
                SKILL_RAZOR_SHARP, SKILL_STONEFIST_SOUL, SKILL_STONEFIST_SOUL_X,
                SKILL_MANTIS_SHARP, SKILL_NIGHTCLOAK_SOUL, SKILL_NIGHTCLOAK_SOUL_X,
            )):
                if delta == -1:
                    if rs_rng_saves:
                        return 0
                    applied = -1
                else:
                    applied = -((-delta) // 2)
        cur = self.get_player_sharpness(player)
        max_s = struct.unpack("<i", self.read(player + PLAYER_SHARPNESS_MAX, 4))[0]
        nxt = cur + applied
        if nxt <= 0:
            nxt = 0
        elif applied > 0 and max_s > 0 and nxt >= max_s:
            nxt = max_s
        self.write(player + PLAYER_SHARPNESS, struct.pack("<i", nxt))
        return 0

    def sharpness_change(self, delta: int, *, ignore_skills: int = 0, rs_rng_saves: bool = False,
                         player: int | None = None) -> int:
        """模拟 `SHARPNESS_CHANGE (0x2AD288)` 及其真实的刚刃/利刃/钳制逻辑。"""
        player = self.players[0] if player is None else player
        self.originals[SHARPNESS_CHANGE] = lambda emu, _args: emu._sharpness_orig(
            player, delta, ignore_skills, rs_rng_saves=rs_rng_saves,
        )
        return self.call_hook(SHARPNESS_CHANGE, player, delta & 0xFFFFFFFF, ignore_skills)

    def db_hit_sharpness(self, damage: int = 40, *, db_saves: bool = False, rs_rng_saves: bool = False,
                         bounce: bool = False, ignore_skills: int = 0, no_sharp_loss: bool = False,
                         hitzone: int = 60, part: int = 0, target: int | None = None,
                         player: int | None = None) -> int:
        """模拟双刀近战命中(`HIT_DISPATCH` 内 `0x1783EC..0x17842C` 调用 `SHARPNESS_CHANGE`)。"""
        player = self.players[0] if player is None else player
        target = self.default_target if target is None else target
        hit_flags = HIT_FLAG_MELEE | HIT_FLAG_DB_HALF_SHARP | (HIT_FLAG_NO_SHARP_LOSS if no_sharp_loss else 0)
        hit = self.hit_object(owner=player, owner_kind=0, hit_flags=hit_flags)
        self.write(hit + HIT_BOUNCE_LEVEL, bytes([0 if bounce else 1]))
        self.set_enemy_hitzone(target, part, (hitzone, hitzone, hitzone))
        zone_info = self.alloc(16)
        self.write(zone_info + ZONE_INFO_PART, bytes([part & 0xFF]))
        crit_mult_out = self.alloc(8)
        pos_at = self.alloc(12, struct.pack("<3f", 0.0, 0.0, 10.0))
        raw_loss = -2 if (bounce and ignore_skills == 0) else -1
        delta = 0 if (db_saves and not no_sharp_loss) else (0 if no_sharp_loss else raw_loss)

        def dispatch(emu, _args):
            emu.call_hook(AFFINITY, 0, hit, target, zone_info, player, crit_mult_out)
            emu.sharpness_change(delta, ignore_skills=ignore_skills, rs_rng_saves=rs_rng_saves, player=player)
            emu.call_hook(PART_DAMAGE, target, part, damage & 0xFFFFFFFF, 0)
            return 0

        self.originals[HIT_DISPATCH] = dispatch
        self.originals[AFFINITY] = lambda _emu, _args: 0
        self.originals[PART_DAMAGE] = lambda _emu, _args: damage & 0xFFFFFFFF
        self.call_hook(HIT_DISPATCH, 0x111, hit, target, pos_at, 0x51, 0x52, 0x53, 0x54)
        return hit

    def challenge_sheath(self, delta: int = 5, *, player: int | None = None) -> int:
        player = self.players[0] if player is None else player
        self.originals[CHALLENGE_SHEATH] = lambda emu, _args: emu.sharpness_change(delta, player=player)
        return self.call_hook(CHALLENGE_SHEATH, player)

    def roll_sharpen(self, delta: int = 5, *, kind: int = 0, player: int | None = None) -> int:
        player = self.players[0] if player is None else player
        self.originals[ROLL_SHARPEN] = lambda emu, _args: emu.sharpness_change(delta, player=player)
        return self.call_hook(ROLL_SHARPEN, player, kind)

    def abs_readiness(self, delta: int = 10, *, player: int | None = None) -> int:
        player = self.players[0] if player is None else player
        self.originals[ABS_READINESS] = lambda emu, _args: emu.sharpness_change(delta, player=player)
        return self.call_hook(ABS_READINESS, player)

    def whetstone_act(self, item_id: int = 0x38, delta: int = 150, *, player: int | None = None) -> int:
        player = self.players[0] if player is None else player
        self.set_player_item(item_id, player=player)
        self.originals[WHETSTONE_ACT] = lambda emu, _args: emu.sharpness_change(delta, player=player)
        return self.call_hook(WHETSTONE_ACT, player)

    def valor_db_sharpen(self, delta: int = 20, *, player: int | None = None) -> int:
        player = self.players[0] if player is None else player
        self.originals[VALOR_DB_SHARPEN] = lambda emu, _args: emu.sharpness_change(delta, player=player)
        return self.call_hook(VALOR_DB_SHARPEN, player)

    def swing(self, *, owner: int | None = None, owner_kind: int = 0, shot_kind: int = 0,
              shell: int | None = None, mv: int = 26, seq: int = 1, active: bool = True,
              apply: bool = True, key: dict[int, int] | None = None,
              before_key: dict[int, int] | None = None, before_seq: int = 0,
              before_active: bool = False, table_kind: int = 1, hit_idx: int = 0) -> int:
        """模拟猎人近战/近战狩技/`0x2B7520` 狩技壳空挥(`PLAYER_HIT_APPLY`, main+0x2B72D4), 不触发命中分发。"""
        player = self.players[0] if owner is None else owner
        owner_obj = (self.alloc(0x40) if shell is None else shell) if owner_kind == 2 else player
        hit = self.alloc(0xC0)
        self.write(hit + HIT_ACTIVE, bytes([1 if before_active else 0]))
        self.write(hit + HIT_SEQ, struct.pack("<H", before_seq & 0xFFFF))
        if before_key:
            for offset, size in KEY_FIELDS:
                self.write(hit + offset, before_key.get(offset, 0).to_bytes(size, "little"))

        def setup(emu, _args):
            if not apply:
                return 0
            emu.write(hit + HIT_ACTIVE, bytes([1 if active else 0]))
            emu.write(hit + 0x10, bytes([owner_kind & 0xFF]))
            emu.put32(hit + 0x0C, owner_obj)
            emu.write(hit + 0x6E, bytes([shot_kind & 0xFF]))
            emu.put32(hit + 0x70, player)
            emu.write(hit + HIT_SEQ, struct.pack("<H", seq & 0xFFFF))
            emu.write(hit + HIT_MV, struct.pack("<H", mv & 0xFFFF))
            for offset, size in KEY_FIELDS:
                emu.write(hit + offset, (key or {}).get(offset, 0).to_bytes(size, "little"))
            return 0

        self.originals[PLAYER_HIT_APPLY] = setup
        self.call_hook(PLAYER_HIT_APPLY, player, owner_obj, player, owner_kind, hit, table_kind, hit_idx, 0xC001)
        return hit

    def prowler_swing(self, *, owner: int | None = None, mv: int = 18, seq: int = 1,
                      active: bool = True, apply: bool = True, key: dict[int, int] | None = None,
                      before_seq: int = 0, before_active: bool = False, hit_idx: int = 0) -> int:
        """模拟猎猫(`we15`)/随从近战与狩技空挥(`PROWLER_HIT_APPLY`, main+0x113729C), 不触发命中分发。"""
        owner = self.players[0] if owner is None else owner
        hit = self.alloc(0xC0)
        self.write(hit + HIT_ACTIVE, bytes([1 if before_active else 0]))
        self.write(hit + HIT_SEQ, struct.pack("<H", before_seq & 0xFFFF))

        def setup(emu, _args):
            if not apply:
                return 0
            emu.write(hit + HIT_ACTIVE, bytes([1 if active else 0]))
            emu.write(hit + 0x10, bytes([3]))
            emu.put32(hit + 0x0C, owner)
            emu.write(hit + 0x6E, bytes([3]))
            emu.put32(hit + 0x70, owner)
            emu.write(hit + HIT_SEQ, struct.pack("<H", seq & 0xFFFF))
            emu.write(hit + HIT_MV, struct.pack("<H", mv & 0xFFFF))
            for offset, size in KEY_FIELDS:
                emu.write(hit + offset, (key or {}).get(offset, 0).to_bytes(size, "little"))
            return 0

        self.originals[PROWLER_HIT_APPLY] = setup
        self.call_hook(PROWLER_HIT_APPLY, owner, hit, hit_idx, 0x11, 0x22)
        return hit

    def shoot(self, *, owner: int | None = None, shot_kind: int = 0, slot_idx: int = 0, mv: int = 12, seq: int = 1,
              active: bool = True, apply: bool = True, key: dict[int, int] | None = None,
              before_seq: int = 0, before_active: bool = False,
              shell_vtable: int = 0, hit_idx: int = 0, sub_idx: int = 0,
              seq_override: int | None = None, sh_idx: int | None = None) -> int:
        """模拟弹道/炮击/弓箭/瓶爆/狩技壳空射(`SHELL_HIT_SETUP`, main+0x4A2790), 不触发命中分发。"""
        owner = self.players[0] if owner is None else owner
        shell = self.alloc(SHELL_HIT_BASE + SHELL_HIT_SLOTS * HIT_STRIDE + 0x40)
        if shell_vtable:
            self.put32(shell, MAIN + shell_vtable)
        if sh_idx is not None:
            setup_param = self.alloc(0x20)
            self.write(setup_param + SHELL_SETUP_SH_IDX, bytes([sh_idx & 0xFF]))
            self.put32(shell + SHELL_SETUP_PARAM, setup_param)
        hit = shell + SHELL_HIT_BASE + slot_idx * HIT_STRIDE
        self.write(hit + HIT_ACTIVE, bytes([1 if before_active else 0]))
        self.write(hit + HIT_SEQ, struct.pack("<H", before_seq & 0xFFFF))

        def setup(emu, _args):
            if not apply:
                return 0
            emu.write(hit + HIT_ACTIVE, bytes([1 if active else 0]))
            emu.write(hit + 0x10, bytes([2]))
            emu.write(hit + 0x6E, bytes([shot_kind & 0xFF]))
            emu.put32(hit + 0x70, owner)
            final_seq = seq if (seq_override is None or seq_override == 0xFFFF) else seq_override
            emu.write(hit + HIT_SEQ, struct.pack("<H", final_seq & 0xFFFF))
            emu.write(hit + HIT_MV, struct.pack("<H", mv & 0xFFFF))
            for offset, size in KEY_FIELDS:
                emu.write(hit + offset, (key or {}).get(offset, 0).to_bytes(size, "little"))
            return 0

        self.originals[SHELL_HIT_SETUP] = setup
        s2 = 0xA3 if seq_override is None else seq_override
        self.call_hook(SHELL_HIT_SETUP, shell, slot_idx, hit_idx, sub_idx, 0xA1, 0xA2, s2)
        return hit

    def enemy(self, hitzones: tuple[int, int, int] = (30, 30, 30), pos=(0.0, 0.0, 10.0),
              em_type: int = 0x0001) -> int:
        """造一个带常规 8 部位肉质表及状态参数区的假怪物对象(`target+0x1428 -> param`, `target+0x40 = pos`)。"""
        target = self.alloc(max(ENEMY_HZ_TABLE + 0x10, ENEMY_FORM_SPAN + 0x10))
        self.set_enemy_pos(target, pos)
        self.set_enemy_form(target, em_type)
        table = self.alloc(ENEMY_PARAM_BLAST_PART + 0x10)
        self.put32(target + ENEMY_HZ_TABLE, table)
        entry = self.alloc(16, bytes([hitzones[0] & 0xFF, hitzones[1] & 0xFF, hitzones[2] & 0xFF, 0]))
        for part in range(ENEMY_FAST_PARTS):
            self.put32(table + ENEMY_HZ_PTRS + part * 4, entry)
        return target

    def set_enemy_form(self, target: int, em_type: int) -> None:
        """写 `actor+0xB5F0` 的打包怪物形态 ID(低 16 位 = `(variant << 8) | species`)。"""
        self.put32(target + ENEMY_FORM, em_type & 0xFFFFFFFF)

    def set_enemy_pos(self, target: int, pos: tuple[float, float, float]) -> None:
        self.write(target + ENEMY_POS, struct.pack("<3f", *pos))

    def set_enemy_hitzone(self, target: int, part: int, hitzones: tuple[int, int, int]) -> None:
        if part >= ENEMY_FAST_PARTS:
            return
        table = self.u32(target + ENEMY_HZ_TABLE)
        if not table:
            table = self.alloc(ENEMY_PARAM_BLAST_PART + 0x10)
            self.put32(target + ENEMY_HZ_TABLE, table)
        entry = self.alloc(16, bytes([hitzones[0] & 0xFF, hitzones[1] & 0xFF, hitzones[2] & 0xFF, 0]))
        self.put32(table + ENEMY_HZ_PTRS + part * 4, entry)

    def set_enemy_hp(self, target: int, hp: int, max_hp: int | None = None) -> None:
        """写 `enemy_param+0x370` (HP) 与 `+0x374` (MaxHP)。"""
        table = self.u32(target + ENEMY_HZ_TABLE)
        if not table:
            return
        self.write(table + ENEMY_PARAM_HP, struct.pack("<i", hp))
        if max_hp is not None:
            self.write(table + ENEMY_PARAM_MAX_HP, struct.pack("<i", max_hp))
        else:
            cur_max = struct.unpack("<i", self.read(table + ENEMY_PARAM_MAX_HP, 4))[0]
            if cur_max <= 0:
                self.write(table + ENEMY_PARAM_MAX_HP, struct.pack("<i", max(hp, 1)))

    def set_enemy_min_hp_ratio(self, target: int, ratio: float) -> None:
        """写 `enemy_param+0x380` 阶段锁血最低血量比例(`-1.0` 未锁, 如老山龙 1 区 `0.5` / 击退 `0.25`)。"""
        table = self.u32(target + ENEMY_HZ_TABLE)
        if table:
            self.write(table + ENEMY_PARAM_MIN_HP_RATIO, struct.pack("<f", ratio))

    def set_enemy_rage(self, target: int, state: int) -> None:
        """写 `enemy_param+0x518` 怒气/疲劳状态(`0` 通常 / `1` 怒态 / `2` 疲劳)。"""
        table = self.u32(target + ENEMY_HZ_TABLE)
        if table:
            self.write(table + ENEMY_PARAM_RAGE_STATE, bytes([state & 0xFF]))

    def flush_enemy_frame(self, target: int, *, locked_1hp: bool = False) -> int:
        """模拟 `uEnemy::update` (main+0x98AE4..0x98D74) 帧尾结算扣血、阶段锁血钳制并清空待结算伤害槽。"""
        table = self.u32(target + ENEMY_HZ_TABLE)
        if not table:
            return 0
        hp = struct.unpack("<i", self.read(table + ENEMY_PARAM_HP, 4))[0]
        max_hp = struct.unpack("<i", self.read(table + ENEMY_PARAM_MAX_HP, 4))[0]
        ratio = struct.unpack("<f", self.read(table + ENEMY_PARAM_MIN_HP_RATIO, 4))[0]
        poison = struct.unpack("<h", self.read(table + ENEMY_PARAM_POISON_DMG, 2))[0]
        total = max(poison, 0)
        for p in range(ENEMY_FAST_PARTS):
            val = struct.unpack("<h", self.read(table + ENEMY_PARAM_PART_DMG + p * 2, 2))[0]
            if val > 0:
                total += val
        ratio_floor = 0
        if max_hp > 0 and ratio > 0.0:
            # 模拟 ARMv7 f32 乘积截断: vcvt.s32.f32((f32)max_hp * ratio)
            f32_max = struct.unpack("<f", struct.pack("<f", float(max_hp)))[0]
            f32_prod = struct.unpack("<f", struct.pack("<f", f32_max * ratio))[0]
            ratio_floor = max(0, min(max_hp, int(f32_prod)))
        floor = max(1 if locked_1hp else 0, ratio_floor)
        new_hp = max(floor, hp - total)
        self.write(table + ENEMY_PARAM_HP, struct.pack("<i", new_hp))
        self.write(table + ENEMY_PARAM_PART_DMG, b"\0" * (ENEMY_FAST_PARTS * 2))
        self.write(table + ENEMY_PARAM_POISON_DMG, b"\0\0")
        return new_hp

    def set_display(self, width: float, height: float) -> None:
        self.display = (width, height)
        self.write(self.io + IO_DISPLAY_SIZE, struct.pack("<ff", width, height))

    def hit_object(self, *, owner: int | None = None, owner_kind: int = 0, shot_kind: int = 0, affinity: int = 0,
                   uses_hitzone: bool = True, hit_flags: int | None = None, kinsect_cut: bool = True,
                   key: dict[int, int] | None = None) -> int:
        """造一个命中对象。`key` 是 `{偏移: 值}`, 没给的字段为 0。"""
        hit = self.alloc(0xC0)
        owner = self.players[0] if owner is None else owner
        self.put32(hit + (0x70 if owner_kind == 2 else 0x0C), owner)
        self.write(hit + 0x10, bytes([owner_kind]))
        self.write(hit + 0x6E, bytes([shot_kind]))
        if hit_flags is None:
            hit_flags = (HIT_FLAG_SHOT if owner_kind == 2 else HIT_FLAG_MELEE) if uses_hitzone else 0
        self.put32(hit + 0x30, hit_flags)
        for offset, size in KEY_FIELDS:
            self.write(hit + offset, (key or {}).get(offset, 0).to_bytes(size, "little"))
        if hit_flags & HIT_FLAG_KINSECT:
            sub = self.read(hit + HIT_SUBFLAGS, 1)[0]
            sub = (sub | 2) if kinsect_cut else (sub & ~2)
            self.write(hit + HIT_SUBFLAGS, bytes([sub]))
        self.write(hit + 0x54, bytes([affinity]))  # 写在键字段之后: 0x52 的 u16 不覆盖 0x54
        return hit

    # ------------------------------------------------------------ 执行
    def call(self, address: int, *args: int, limit: int = 20_000_000) -> int:
        """按 AAPCS 调用一个 ARM 函数(整数参数), 返回 r0。可以在导入桩里嵌套调用。"""
        uc = self.uc
        saved = [uc.reg_read(reg) for reg in CORE_REGS]
        nested = self._depth > 0
        sp = ((saved[13] - 0x100) if nested else (STACK_TOP - 0x100)) & ~7
        stack = list(args[4:])
        sp = (sp - 4 * len(stack)) & ~7
        for index, value in enumerate(stack):
            self.put32(sp + 4 * index, value)
        for index, value in enumerate(args[:4]):
            uc.reg_write(CORE_REGS[index], value & 0xFFFFFFFF)
        uc.reg_write(arm.UC_ARM_REG_SP, sp)
        uc.reg_write(arm.UC_ARM_REG_LR, RETURN)
        self._depth += 1
        self._fault = None
        try:
            uc.emu_start(address, RETURN, count=limit)
        except UcError as error:
            raise EmulationError(self._fault or f"{error} at {self.where()}") from None
        finally:
            self._depth -= 1
        if uc.reg_read(arm.UC_ARM_REG_PC) != RETURN:
            raise EmulationError(f"调用 {address:#x} 没有返回, 停在 {self.where()}")
        result = uc.reg_read(arm.UC_ARM_REG_R0)
        if nested:
            for reg, value in zip(CORE_REGS, saved):
                uc.reg_write(reg, value)
        return result

    def where(self) -> str:
        pc = self.uc.reg_read(arm.UC_ARM_REG_PC)
        return f"plugin+{pc - PLUGIN:#x}" if PLUGIN <= pc < PLUGIN + self._plugin_size else f"{pc:#x}"

    def args(self, count: int) -> list[int]:
        values = [self.uc.reg_read(CORE_REGS[index]) for index in range(min(count, 4))]
        sp = self.uc.reg_read(arm.UC_ARM_REG_SP)
        return values + [self.u32(sp + 4 * index) for index in range(count - 4)]

    def _on_stub(self, uc, address, _size, _data) -> None:
        if address == RETURN or address not in self._handlers:
            return
        result = self._handlers[address]()
        if result is not None:
            uc.reg_write(arm.UC_ARM_REG_R0, int(result) & 0xFFFFFFFF)

    def _on_plugin_code(self, _uc, address, _size, _data) -> None:
        if self._tracing and is_fp_instruction(self.u32(address)):
            self.fp_instructions.append(f"plugin+{address - PLUGIN:#x}: {self.u32(address):08X}")

    def _on_unmapped(self, _uc, access, address, size, _value, _data) -> bool:
        self._fault = f"访问未映射的内存 {address:#x}(类型 {access}, {size} 字节), 来自 {self.where()}"
        return False

    def _on_interrupt(self, uc, number, _data) -> None:
        pc = uc.reg_read(arm.UC_ARM_REG_PC)
        if number != 2 or self.u32(pc - 4) != 0xEF000006:
            raise EmulationError(f"意外的中断 {number}, 位于 {pc - 4:#x}")
        info, address = uc.reg_read(arm.UC_ARM_REG_R0), uc.reg_read(arm.UC_ARM_REG_R2)
        self.queries.append(address)
        start, size, kind, perm = self._memory_block(address)
        self.write(info, struct.pack("<QQIIIIII", start, size, kind, 0, perm, 0, 0, 0))
        uc.reg_write(arm.UC_ARM_REG_R0, 0)
        uc.reg_write(arm.UC_ARM_REG_R1, 0)

    def _memory_block(self, address: int) -> tuple[int, int, int, int]:
        """svcQueryMemory 的回答: (起点, 大小, 类型, 权限)。"""
        for low, high in self.unreadable:
            if low <= address < high:
                return low, high - low, 0, 0
        previous = 0
        for low, high, _perm in sorted(self.uc.mem_regions()):
            high += 1
            if low <= address < high:
                # 把人为标成不可读的区间从这一块里切掉。
                for hole_low, hole_high in self.unreadable:
                    if low <= hole_low and address < hole_low:
                        high = min(high, hole_low)
                    if hole_high <= high and address >= hole_high:
                        low = max(low, hole_high)
                executable = low in (STUBS, SDK) or PLUGIN <= low < PLUGIN + self._plugin_size
                return low, high - low, 5, 5 if executable else 3
            if address < low:
                return previous, low - previous, 0, 0
            previous = high
        return previous, 0x1_0000_0000 - previous, 0, 0

    # ------------------------------------------------------------ 插件入口
    def export(self, name: str) -> int:
        return self._exports[name]

    def load(self) -> tuple[int, int, int]:
        """forge_onLoad + forge_onInit; 返回插件要求的 Forge 版本。"""
        params = self.alloc(72)
        self.call(self.export("forge_onLoad"), params)
        raw = self.read(params, 72)
        version = struct.unpack("<HHH", raw[:6])
        self.plugin_name = raw[6:70].split(b"\0", 1)[0].decode("utf-8", errors="replace")
        self.call(self.export("forge_onInit"), params)
        return version

    def imgui_init(self) -> None:
        self.call(self.export("forge_onImGuiInit"), self.alloc(0x40), STUBS, STUBS)

    def boot(self) -> None:
        """加载、初始化 ImGui, 并跑完第一帧(读配置、名称表、语言)和字体预热。"""
        self.load()
        self.imgui_init()
        for _ in range(3):
            self.frame()

    def frame(self, delta: float = 1 / 60) -> list[dict]:
        """一帧; 返回这一帧的 AddText 调用。"""
        self.write(self.io + IO_DELTA_TIME, struct.pack("<f", delta))
        start = len(self.draws)
        self.frame_count += 1
        self.call(self.export("forge_onImGuiFreeRender"))
        return self.draws[start:]

    def advance(self, seconds: float) -> list[dict]:
        """按 60 fps 推进一段时间, 返回最后一帧画的东西。"""
        draws: list[dict] = []
        for _ in range(max(1, round(seconds * 60))):
            draws = self.frame()
        return draws

    def menu(self, **ui) -> list[tuple]:
        """画一次菜单; `ui` 是 `{标签: 操作}`, 标签写不带 `##` 后缀的部分也可以。"""
        self.ui.update(ui)
        start = len(self.widgets)
        self.call(self.export("forge_onImGuiRender"))
        if self.font_stack:
            self._fail(f"菜单回调结束时还有没弹出的字体: {self.font_stack}")
        if self.id_stack:
            self._fail(f"菜单回调结束时还有没弹出的 ID: {self.id_stack}")
        if self.style_color_stack:
            self._fail(f"菜单回调结束时还有没弹出的颜色样式: {self.style_color_stack}")
        if self.indent_depth:
            self._fail(f"菜单回调结束时缩进未归零: {self.indent_depth}")
        return self.widgets[start:]

    def call_hook(self, offset: int, *args: int) -> int:
        """像游戏那样调用一个被 hook 的函数的 detour, 并检查它没有碰浮点寄存器。"""
        detour = self.hooks.get(offset)
        if detour is None:
            raise EmulationError(f"main+{offset:#x} 没有装 hook")
        uc = self.uc
        outer = [uc.reg_read(reg) for reg in VFP_REGS]
        # 每层 detour 用不同的哨兵值: 嵌套的原函数桩能认出是哪一层的。
        sentinel = [0x7FF0_0000_0000_0000 | (len(self._fp_expect) + 1) << 40 | index << 8 | 0xA5 for index in range(16)]
        for reg, value in zip(VFP_REGS, sentinel):
            uc.reg_write(reg, value)
        self._fp_expect.append(sentinel)
        self._tracing += 1
        try:
            result = self.call(detour, *args)
        finally:
            self._tracing -= 1
            self._fp_expect.pop()
        after = [uc.reg_read(reg) for reg in VFP_REGS]
        if after != sentinel:
            self.fp_clobbers.append(f"main+{offset:#x}: detour 返回时 d0–d15 被改动")
        for reg, value in zip(VFP_REGS, outer):
            uc.reg_write(reg, value)
        return result

    # ------------------------------------------------------------ 游戏动作
    def strike(self, damage: int = 100, *, pos=(0.0, 0.0, 10.0), hit: int | None = None, target: int | None = None,
               part: int = 2, mode: int = 0, returned: int | None = None,
               hitzone: int | float | tuple[int, int, int] | None = 30, attacker: int | None = None,
               other_target: bool = False, phys_raw: int | None = None, elem_raw: int = 0,
               elem_type: int = DMG_TYPE_ELEM_MIN, phys_type: int = 1, apply_part_dmg: bool = False,
               **hit_fields) -> int:
        """模拟一次命中: 命中分发 -> (会心与弱点判定 AFFINITY) -> 部位伤害。返回命中对象地址。

        `returned` 是部位伤害函数的返回值(默认等于 `damage`); `hitzone` 可传整数(如 `65`)、
        比例浮点(如 `0.65`)、`(斩, 打, 弹)` 三元组, 或 `None`(跳过 `AFFINITY`);
        `pos=None` 传一个不可读的位置指针; `other_target` 让部位伤害打在另一个对象上。
        """
        owner_arg = hit_fields.get("owner")
        hit = self.hit_object(**hit_fields) if hit is None else hit
        position = 0x10 if pos is None else self.alloc(12, struct.pack("<3f", *pos))
        if target is None:
            target = self.default_target
        if hitzone is not None:
            if isinstance(hitzone, tuple):
                hz_triple = hitzone
            elif isinstance(hitzone, float) and hitzone <= 1.0:
                val = round(hitzone * 100)
                hz_triple = (val, val, val)
            else:
                val = int(hitzone)
                hz_triple = (val, val, val)
            self.set_enemy_hitzone(target, part, hz_triple)
        zone_info = self.alloc(16)
        self.write(zone_info + ZONE_INFO_PART, bytes([part & 0xFF]))
        crit_mult_out = self.alloc(8)
        atk_ptr = (self.players[0] if owner_arg is None else owner_arg) if attacker is None else attacker
        part_target = target + 0x100 if other_target else target

        def dispatch(emu, _args):
            if hitzone is not None:
                emu.call_hook(AFFINITY, 0, hit, target, zone_info, atk_ptr, crit_mult_out)
            emu.call_hook(PART_DAMAGE, part_target, part, damage & 0xFFFFFFFF, mode)
            if phys_raw is not None:
                emu.call_hook(TYPE_DAMAGE, part_target, part, phys_type, phys_raw & 0xFFFFFFFF, 0, mode)
            if elem_raw:
                emu.call_hook(TYPE_DAMAGE, part_target, part, elem_type,
                              (0 if phys_raw is None else phys_raw) & 0xFFFFFFFF, elem_raw & 0xFFFFFFFF, mode)
            return 0

        def part_damage(emu, _args):
            ret = damage if returned is None else returned
            if apply_part_dmg and part < ENEMY_FAST_PARTS and ret > 0:
                table = emu.u32(part_target + ENEMY_HZ_TABLE)
                if table:
                    slot = table + ENEMY_PARAM_PART_DMG + part * 2
                    cur = struct.unpack("<H", emu.read(slot, 2))[0]
                    emu.write(slot, struct.pack("<H", (cur + ret) & 0xFFFF))
            return ret & 0xFFFFFFFF

        self.originals[HIT_DISPATCH] = dispatch
        self.originals[AFFINITY] = lambda _emu, _args: 0
        self.originals[PART_DAMAGE] = part_damage
        self.originals[TYPE_DAMAGE] = lambda _emu, _args: 0
        self.call_hook(HIT_DISPATCH, 0x111, hit, target, position, 0x51, 0x52, 0x53, 0x54)
        return hit

    def poison_tick(self, damage: int, *, target: int | None = None,
                    pos: tuple[float, float, float] | None = (0.0, 0.0, 10.0)) -> int:
        """模拟怪物中毒单跳(`POISON_UPDATE`, main+0xA2664): 原函数把本跳伤害写入 `param+0x5D66`。"""
        target = self.default_target if target is None else target
        if pos is not None:
            self.set_enemy_pos(target, pos)
        param = self.u32(target + ENEMY_HZ_TABLE)

        def update(emu, _args):
            if param:
                emu.write(param + ENEMY_PARAM_POISON_DMG, struct.pack("<H", damage & 0xFFFF))
            return 0

        self.originals[POISON_UPDATE] = update
        return self.call_hook(POISON_UPDATE, target)

    def blast_proc(self, damage: int, *, part: int = 0, target: int | None = None,
                   pos: tuple[float, float, float] | None = (0.0, 0.0, 10.0), before_part_dmg: int = 0) -> int:
        """模拟怪物爆破触发(`BLAST_PROC`, main+0xAAC54): 原函数把固定爆破伤累加进 `param+0x488 + part*2`。"""
        target = self.default_target if target is None else target
        if pos is not None:
            self.set_enemy_pos(target, pos)
        param = self.u32(target + ENEMY_HZ_TABLE)
        if param:
            self.write(param + ENEMY_PARAM_BLAST_PART, bytes([part & 0xFF]))
            if part < ENEMY_FAST_PARTS:
                self.write(param + ENEMY_PARAM_PART_DMG + part * 2, struct.pack("<H", before_part_dmg & 0xFFFF))

        def proc(emu, _args):
            if param and part < ENEMY_FAST_PARTS:
                slot = param + ENEMY_PARAM_PART_DMG + part * 2
                cur = struct.unpack("<H", emu.read(slot, 2))[0]
                emu.write(slot, struct.pack("<H", (cur + damage) & 0xFFFF))
            return 0

        self.originals[BLAST_PROC] = proc
        return self.call_hook(BLAST_PROC, target)

    def submit_camera(self, view: list[float] | None = None, proj: list[float] | None = None,
                      rect=(0, 0, 1280, 720), *, viewport: int | None = None, outside: bool = False) -> None:
        """模拟游戏渲染一个视口并提交相机。`outside=True` 表示不经过视口渲染直接提交。"""
        view = translation() if view is None else view
        proj = perspective() if proj is None else proj
        self.view, self.proj = view, proj
        view_at = self.alloc(64, struct.pack("<16f", *view))
        proj_at = self.alloc(64, struct.pack("<16f", *proj))
        rect_at = self.alloc(16, struct.pack("<4I", *rect))
        self.originals[CAMERA_SUBMIT] = lambda _emu, _args: 0
        if outside:
            self.call_hook(CAMERA_SUBMIT, 0x222, view_at, proj_at, rect_at)
            return
        self.originals[VIEW_RENDER] = lambda emu, _args: emu.call_hook(CAMERA_SUBMIT, 0x222, view_at, proj_at, rect_at)
        self.call_hook(VIEW_RENDER, self.main_viewport if viewport is None else viewport, 0x222, 0, 0)

    def expected(self, pos) -> tuple[float, float] | None:
        """最近一次 `submit_camera` 的矩阵下, `pos` 应该落在屏幕的哪里。"""
        return project(self.view, self.proj, pos, self.display)

    # ------------------------------------------------------------ 导入: Forge
    def _imp_forge_mem_getMainTextAddr(self):
        return MAIN

    def _imp_forge_hook_create(self):
        out, target, detour, slot = self.args(4)
        offset = target - MAIN
        self.hooks[offset] = detour
        self.hook_records.append(out)
        trampoline = self._stub(f"original main+{offset:#x}", lambda offset=offset: self._original(offset))
        self.put32(slot, trampoline)
        self.write(out, struct.pack("<III", target, detour, trampoline).ljust(64, b"\0"))
        return out

    def _original(self, offset: int):
        args = self.args(8)
        self.original_calls.append((offset, args))
        if self._fp_expect and [self.uc.reg_read(reg) for reg in VFP_REGS] != self._fp_expect[-1]:
            self.fp_clobbers.append(f"main+{offset:#x}: 调用原函数时 d0–d15 已被改动")
        handler = self.originals.get(offset)
        # 原函数是游戏代码: 它里面的事不算在 detour 头上。
        tracing, self._tracing = self._tracing, 0
        try:
            return handler(self, args) if handler else 0
        finally:
            self._tracing = tracing

    def _imp_forge_log_getLevel(self):
        return self.log_level

    def _imp_forge_log(self):
        level, fmt, text = self.args(3)
        self.logs.append((level, self.cstr(text) if self.cstr(fmt) == "%s" else self.cstr(fmt)))

    def _imp_forge_fs_fileExists(self):
        return int(self.cstr(self.args(1)[0]) in self.files)

    def _imp_forge_fs_mountSaveData(self):
        if self.savedata_mounts:
            self.mounts += 1
        return int(self.savedata_mounts)

    def _imp_forge_fs_unmountSaveData(self):
        self.unmounts += 1

    def _imp_forge_fs_getSaveDataMountPoint(self):
        return self.mount_point

    def _imp_malloc(self):
        return self.alloc(self.args(1)[0])

    def _imp_realloc(self):
        old, size = self.args(2)
        new = self.alloc(size)
        if old:
            self.write(new, self.read(old, min(size, self._sizes.get(old, 0))))
        return new

    def _imp_free(self):
        return None

    def _imp___aeabi_unwind_cpp_pr0(self):
        return 0

    # ------------------------------------------------------------ 游戏: MtFile 与语言
    def _game_find_dti(self):
        return self.file_dti

    def _game_new_file(self):
        obj = self.alloc(0x40)
        self.put32(obj, self.file_vtable)
        self.live_files.add(obj)
        return obj

    def _file_open(self):
        obj, path, mode, _interrupt = self.args(4)
        path = self.cstr(path)
        if mode == 0x11:
            if path not in self.files:
                return 0
            self._open[obj] = {"path": path, "data": self.files[path], "at": 0, "write": False}
            return 1
        if mode == 0x13:
            if not self.savedata_writes or not path.startswith("savedata:"):
                return 0
            self._open[obj] = {"path": path, "data": b"", "at": 0, "write": True}
            return 1
        return self._fail(f"MtFile 打开方式 {mode:#x} 不该出现")

    def _file_size(self):
        return len(self._open[self.args(1)[0]]["data"])

    def _file_read(self):
        obj, buffer, size = self.args(3)
        state = self._open[obj]
        chunk = state["data"][state["at"]:state["at"] + size]
        state["at"] += len(chunk)
        self.write(buffer, chunk) if chunk else None
        return len(chunk)

    def _file_write(self):
        obj, buffer, size = self.args(3)
        state = self._open[obj]
        taken = size // 2 if self.short_writes else size
        state["data"] += self.read(buffer, taken)
        return taken

    def _file_close(self):
        state = self._open.pop(self.args(1)[0], None)
        if state and state["write"]:
            self.files[state["path"]] = state["data"]

    def _file_destroy(self):
        obj = self.args(1)[0]
        if obj in self._open:
            self._fail("MtFile 没关就销毁了")
        self.live_files.discard(obj)

    def _sdk_desired_language(self):
        self.write(self.args(1)[0], (self.language or b"").ljust(8, b"\0")[:8])

    def set_language(self, code: bytes | None) -> None:
        """游戏语言; `None` 表示导入还没解析(GOT 槽指回 main 自己)。"""
        self.language = code
        self.put32(MAIN + DESIRED_LANGUAGE_GOT, SDK if code is not None else MAIN + 0x13EFD44)

    # ------------------------------------------------------------ 导入: ImGui
    def _imp_igSetCurrentContext(self):
        return None

    def _imp_igSetAllocatorFunctions(self):
        return None

    def _imp_igGetIO_Nil(self):
        return self.io

    def _imp_igGetFont(self):
        return self.forge_font

    def _imp_igGetStyle(self):
        return self.style

    def _imp_igGetFontSize(self):
        return f32_bits(STYLE_FONT_SIZE)

    def _imp_igSetNextItemWidth(self):
        self.next_item_width = bits_f32(self.args(1)[0])

    def _imp_igGetFrameCount(self):
        return self.frame_count

    def _imp_igPushFont(self):
        font, size = self.args(2)
        if font not in self.font_names:
            self._fail("压入了没加载的字体")
        self.font_stack.append(self.font_names[font])
        self.font_pushes.append((self.font_names[font], bits_f32(size)))
        self.widgets.append(("push_font", self.font_names[font]))

    def _imp_igPopFont(self):
        if not self.font_stack:
            self._fail("PopFont 多于 PushFont")
        self.font_stack.pop()
        self.widgets.append(("pop_font",))

    def _imp_igGetBackgroundDrawList_Nil(self):
        return self.draw_list

    def _imp_ImFontAtlas_AddFontFromFileTTF(self):
        atlas, path, size, config, ranges = self.args(5)
        path = self.cstr(path)
        self.fonts_requested.append(path)
        if atlas != self.atlas or size or config or ranges:
            self._fail("字体必须用默认参数加载到 io.Fonts")
        if path not in self.files:
            return 0
        font = self.alloc(0x40)
        self.font_names[font] = path.rsplit("/", 1)[-1]
        return font

    def _imp_ImFont_CalcTextSizeA(self):
        out, font, size, _max_width, _wrap, begin, end, _remaining = self.args(8)
        text = self.span(begin, end)
        if font not in self.font_names:
            self._fail("用没加载的字体量文字")
        self.measures.append((self.font_names[font], bits_f32(size), text))
        self.write(out, struct.pack("<ff", text_width(text, bits_f32(size)), bits_f32(size)))
        return out

    def _imp_ImDrawList_AddText_FontPtr(self):
        draw_list, font, size, x, y, color, begin, end, _wrap, _clip = self.args(10)
        if draw_list != self.draw_list or font not in self.font_names:
            self._fail("AddText 的绘制列表或字体不对")
        self.draws.append({"text": self.span(begin, end), "font": self.font_names[font], "px": bits_f32(size),
                           "x": bits_f32(x), "y": bits_f32(y), "color": color})

    def _imp_ImDrawList_AddQuadFilled(self):
        draw_list, x1, y1, x2, y2, x3, y3, x4, y4, color = self.args(10)
        if draw_list != self.draw_list:
            self._fail("AddQuadFilled 的绘制列表不对")
        self.quads.append({
            "pts": [(bits_f32(x1), bits_f32(y1)), (bits_f32(x2), bits_f32(y2)),
                    (bits_f32(x3), bits_f32(y3)), (bits_f32(x4), bits_f32(y4))],
            "color": color,
        })

    def _imp_ImDrawList_AddRectFilled(self):
        draw_list, x0, y0, x1, y1, color, rounding, _flags = self.args(8)
        if draw_list != self.draw_list:
            self._fail("AddRectFilled 的绘制列表不对")
        self.rects.append({
            "kind": "filled",
            "p0": (bits_f32(x0), bits_f32(y0)),
            "p1": (bits_f32(x1), bits_f32(y1)),
            "color": color,
            "rounding": bits_f32(rounding),
        })

    def _imp_ImDrawList_AddRect(self):
        draw_list, x0, y0, x1, y1, color, rounding, thickness, _flags = self.args(9)
        if draw_list != self.draw_list:
            self._fail("AddRect 的绘制列表不对")
        self.rects.append({
            "kind": "border",
            "p0": (bits_f32(x0), bits_f32(y0)),
            "p1": (bits_f32(x1), bits_f32(y1)),
            "color": color,
            "rounding": bits_f32(rounding),
            "thickness": bits_f32(thickness),
        })

    def _imp_igSeparator(self):
        self.widgets.append(("separator",))

    def _imp_igSeparatorText(self):
        label = self.cstr(self.args(1)[0])
        self.widgets.append(("separator_text", label))

    def _imp_igSpacing(self):
        return None

    def _imp_igAlignTextToFramePadding(self):
        return None

    def _imp_igIndent(self):
        self.indent_depth += 1

    def _imp_igUnindent(self):
        if self.indent_depth <= 0:
            self._fail("Unindent 多于 Indent")
        self.indent_depth -= 1

    def _imp_igPushStyleColor_U32(self):
        idx, col = self.args(2)
        self.style_color_stack.append((idx, col))

    def _imp_igPopStyleColor(self):
        count = self.args(1)[0]
        if count > len(self.style_color_stack):
            self._fail(f"PopStyleColor({count}) 多于 PushStyleColor({len(self.style_color_stack)})")
        if count:
            del self.style_color_stack[-count:]

    def _imp_igColorEdit3(self):
        label, col_ptr, _flags = self.args(3)
        label = self.cstr(label)
        self.item_widths[label] = self.next_item_width
        self.next_item_width = None
        r, g, b = struct.unpack("<fff", self.read(col_ptr, 12))
        packed = (round(r * 255) << 16) | (round(g * 255) << 8) | round(b * 255)
        self.widgets.append(("color", label, packed))
        action = self._ui(label)
        if action is None:
            return 0
        if isinstance(action, int):
            rgb = (((action >> 16) & 0xFF) / 255.0, ((action >> 8) & 0xFF) / 255.0, (action & 0xFF) / 255.0)
        else:
            rgb = tuple(float(v) for v in action)
        self.write(col_ptr, struct.pack("<fff", *rgb))
        return 1

    def _imp_igPushID_Int(self):
        value = struct.unpack("<i", struct.pack("<I", self.args(1)[0] & 0xFFFFFFFF))[0]
        self.id_stack.append(value)
        self.widgets.append(("push_id", value))

    def _imp_igPopID(self):
        if not self.id_stack:
            self._fail("PopID 多于 PushID")
        self.id_stack.pop()
        self.widgets.append(("pop_id",))

    def _imp_igInputTextWithHint(self):
        label, hint, buf, buf_size, _flags, _callback, _user_data = self.args(7)
        label = self.cstr(label)
        hint = self.cstr(hint)
        self.item_widths[label] = self.next_item_width
        self.next_item_width = None
        current = self.cstr(buf, buf_size) if buf_size else ""
        self.widgets.append(("input", label, hint, current))
        action = self._ui(label)
        if action is None or buf_size == 0:
            return 0
        encoded = str(action).encode("utf-8")[: max(0, buf_size - 1)]
        self.write(buf, encoded + b"\0")
        return 1

    def _ui(self, label: str):
        """取这个控件的脚本操作(用完即删)。键可以是完整标签、`###` 之后的 ID 或 `##` 之前的文字(可加 `#id` 作用域后缀)。"""
        base_keys = (label, label.partition("###")[2], label.split("##", 1)[0])
        if self.id_stack:
            scope = "/".join(map(str, self.id_stack))
            for key in base_keys:
                scoped = f"{key}#{scope}"
                if scoped in self.ui:
                    return self.ui.pop(scoped)
        for key in base_keys:
            if key in self.ui:
                return self.ui.pop(key)
        return None

    def _imp_igTreeNode_Str(self):
        label = self.cstr(self.args(1)[0])
        self.tree_flags[label] = 0
        self.widgets.append(("tree", label))
        return int(self.tree_open)

    def _imp_igTreeNodeEx_Str(self):
        label, flags = self.args(2)
        label = self.cstr(label)
        self.tree_flags[label] = flags
        self.widgets.append(("tree", label))
        return int(self.tree_open)

    def _imp_igTreePop(self):
        self.widgets.append(("tree_pop",))

    def _imp_igTextUnformatted(self):
        begin, end = self.args(2)
        self.widgets.append(("text", self.span(begin, end)))

    def _imp_igSameLine(self):
        return None

    def _imp_igCheckbox(self):
        label, value = self.args(2)
        label = self.cstr(label)
        self.widgets.append(("checkbox", label, self.read(value, 1)[0]))
        action = self._ui(label)
        if action is None:
            return 0
        self.write(value, bytes([int(bool(action))]))
        return 1

    def _imp_igRadioButton_IntPtr(self):
        label, value, button = self.args(3)
        label = self.cstr(label)
        self.widgets.append(("radio", label, struct.unpack("<i", self.read(value, 4))[0], button))
        if not self._ui(label):
            return 0
        self.put32(value, button)
        return 1

    def _imp_igSliderInt(self):
        label, value, low, high, fmt, flags = self.args(6)
        label = self.cstr(label)
        self.item_widths[label] = self.next_item_width
        self.next_item_width = None
        self.widgets.append(("slider", label, struct.unpack("<i", self.read(value, 4))[0], low, high))
        if fmt or flags:
            self._fail("滑块应使用默认格式和标志")
        action = self._ui(label)
        if action is None:
            return 0
        self.put32(value, int(action))
        return 1

    def _imp_igIsItemActive(self):
        # 滑动条(common/forge/slider.rs)只在控件激活时才改按键步进; 模拟器里没有激活的控件。
        return 0

    def _imp_igButton(self):
        label = self.cstr(self.args(1)[0])
        self.button_styles[label] = dict(self.style_color_stack)
        self.widgets.append(("button", label))
        return int(bool(self._ui(label)))


def text_width(text: str, size: float) -> float:
    """假的字宽: ASCII 半个字号, 其余一个字号。"""
    return sum(0.5 if ord(ch) < 0x80 else 1.0 for ch in text) * size


def main() -> None:
    emu = Plugin(files={
        "app:/nativeNX/dmgtext/dmgtext-num.ttf": b"font",
        "app:/nativeNX/dmgtext/dmgtext-name.ttf": b"font",
    })
    emu.boot()
    emu.submit_camera()
    emu.strike(damage=120, pos=(0.0, 0.0, 10.0), affinity=2, hitzone=65)
    for draw in emu.frame():
        print(draw)
    for level, text in emu.logs:
        print(level, text)
    print("hooks:", {hex(offset): hex(detour - PLUGIN) for offset, detour in emu.hooks.items()})
    print("fp instructions in detours:", emu.fp_instructions, "clobbers:", emu.fp_clobbers)


if __name__ == "__main__":
    main()
