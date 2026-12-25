"""插件行为测试: 在 Unicorn 里运行 custom_damage_text.nro。

测试框架是 `scripts/dmgtext_emu.py`: 它把 Forge / ImGui / malloc 换成 Python 实现, 摆一个假的游戏
main 模块, 再像游戏那样调用五个 hook 和 Forge 回调。这里只看插件对外可见的东西: 画了什么
(AddText)、写了什么日志、菜单长什么样、存了什么文件, 以及 hook 有没有碰浮点寄存器。

默认测发布目录里的 NRO; 测新构建时设 `DMGTEXT_REBUILT` 指向 `plugin/custom_damage_text.nro`。

0.5.0 重写之后菜单、配置文件和绘制方式都和原版不同, 不再与 `original/` 里的原版 NRO 做逐调用差分;
原版测试守住的约束(VFP 寄存器、整数字号、队列回绕、帧率无关的时钟、字体回退、语言、配置持久化)
在这里逐条测。没有实机验证: 这些都是模拟器里的结论。
"""
from __future__ import annotations

import collections
import importlib.util
import math
import os
import re
import struct
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
import dmgtext_emu as fe  # noqa: E402
import dmgtext_moves as moves  # noqa: E402

_spec = importlib.util.spec_from_file_location("dmgtext_actions", ROOT / "scripts/dmgtext_actions.py")
actions = importlib.util.module_from_spec(_spec)
sys.modules.setdefault("dmgtext_actions", actions)
_spec.loader.exec_module(actions)

NRO = Path(os.environ.get("DMGTEXT_REBUILT", fe.NRO))

APP = "app:/nativeNX/dmgtext/"
NUMBER_FONT, NAME_FONT, TABLE = APP + "dmgtext-num.ttf", APP + "dmgtext-name.ttf", APP + "move_names.tsv"
USER_TABLE = APP + "user_names.tsv"
INI = "savedata:/custom_damage_text.ini"
FONTS = {NUMBER_FONT: b"font", NAME_FONT: b"font"}
# 中文菜单字体(只给 Forge 菜单用, 与飘字的两只字体无关)。默认不放进假的 romfs: 菜单画英文表。
MENU_FONT = "app:/nativeNX/custom_damage_text/custom-damage-text-cjk.ttf"

# 颜色 0xBBGGRR(不含透明度): 原生风格(Palette::NATIVE) 与 曙光风格(Palette::SUNBREAK, 默认)。
NAME_NATIVE, NAME_SUNBREAK = 0xFAF6F4, 0xE8E4E2
CRIT_WEAK, WEAK, FEEBLE_WEAK = 0x303BFF, 0xB67EFF, 0xFF5CB4
CRITICAL, NORMAL, FEEBLE = 0xA6F0FF, 0xFFFFFF, 0xD6824E
# 曙光预设(默认)各档 0xBBGGRR: 弱点 绯橙/亮金黄/紫靛, 非弱点 玫红/纯白/沉青蓝。
SUNBREAK_CRIT_WEAK, SUNBREAK_WEAK, SUNBREAK_FEEBLE_WEAK = 0x1A6DFF, 0x00D0FF, 0xFF5B9A
SUNBREAK_CRIT, SUNBREAK_NORMAL, SUNBREAK_FEEBLE = 0x7F3BFF, 0xFCF9F7, 0xE88838
FPS60 = 1 / 60

# 菜单控件: 文字在 plugin/src/text.rs 的英文 / 中文表里, `###` 之后的 ID 两张表相同。
# 下面写完整的英文标签(菜单字体缺失时画的就是英文表); 模拟器也认 `###` 之后的 ID。
def _id(name: str) -> str:
    return f"###custom_damage_text_{name}"


ENABLED = "Enabled" + _id("enabled")
MENU_CHINESE = "Chinese menu" + _id("menu_language")
OTHERS = "Show hits from other hunters and companions" + _id("others")
SPLIT_ELEM = "Show physical/element breakdown (experimental)" + _id("split_element_damage")
SPLIT_STYLE_COMPACT = "Compact (12+3)" + _id("split_style_compact")
SPLIT_STYLE_FULL = "Full (P/E)" + _id("split_style_full")
BURST_MODE_COMPACT = "Compact" + _id("burst_mode_compact")
BURST_MODE_COMPANION = "Attach sub-hits" + _id("burst_mode_companion")
BURST_MODE_ACCUMULATE = "Accumulate part" + _id("burst_mode_accumulate")
STATS_HUD = "In-game stats overlay" + _id("stats_hud")
STATS_OTHERS = "Include other hunters & companions" + _id("stats_others")
STATS_X, STATS_Y, STATS_SIZE = (
    "Stats X (%)" + _id("stats_x"),
    "Stats Y (%)" + _id("stats_y"),
    "Stats size (%)" + _id("stats_size"),
)
STATS_LOG = "Write review to log" + _id("stats_log")
STATS_CLEAR = "Clear current stats" + _id("stats_clear")
DIAGNOSTIC = "Diagnostic log" + _id("diagnostic")
DEBUG_HUD = "On-screen debug (whiff / hit)" + _id("debug_hud")
DEBUG_X, DEBUG_Y, DEBUG_SIZE = (
    "Debug X (%)" + _id("debug_x"),
    "Debug Y (%)" + _id("debug_y"),
    "Debug size (%)" + _id("debug_size"),
)
DEBUG_CLEAR = "Clear debug" + _id("debug_clear")
SIZE, NUMBER_SIZE, NAME_SIZE, SPLIT_SIZE = (
    "Size (%)" + _id("size"),
    "Number size (%)" + _id("number_size"),
    "Name size (%)" + _id("name_size"),
    "Split damage size (%)" + _id("split_size"),
)
DURATION, RISE, OPACITY = (
    "Duration (ms)" + _id("duration"),
    "Rise (px)" + _id("rise"),
    "Opacity (%)" + _id("opacity"),
)
FADE_IN, FADE_IN_MS, FADE_OUT, FADE_OUT_MS = (
    _id("fade_in"),
    "Fade-in (ms)" + _id("fade_in_ms"),
    _id("fade_out"),
    "Fade-out (ms)" + _id("fade_out_ms"),
)
TEST, BURST, LOAD_DEFAULT_NAMES, LOAD_CUSTOM_NAMES, RESET, RESET_CONFIRM, RESET_CANCEL = (
    "Test popup" + _id("test_popup"),
    "Burst preview" + _id("burst_preview"),
    "Load default names" + _id("load_default_names"),
    "Load custom names" + _id("load_custom_names"),
    "Reset to defaults" + _id("reset"),
    "Confirm reset" + _id("reset_confirm"),
    "Cancel" + _id("reset_cancel"),
)
PRESET_NATIVE = "Native" + _id("preset_native")
PRESET_SUNBREAK = "Sunbreak" + _id("preset_sunbreak")
PRESET_NAME = _id("preset_name")
PRESET_ADD = "Add preset" + _id("preset_add")
PRESET_OVERWRITE = "Overwrite" + _id("preset_overwrite")
PRESET_DELETE = "Delete" + _id("preset_delete")
SHOW_NAME = _id("show_name")
SHOW_CRIT_WEAK = _id("show_crit_weak")
SHOW_WEAK = _id("show_weak")
SHOW_FEEBLE_WEAK = _id("show_feeble_weak")
SHOW_CRIT = _id("show_crit")
SHOW_NORMAL = _id("show_normal")
SHOW_FEEBLE = _id("show_feeble")
COLOR_NAME = "Move name" + _id("color_name")
COLOR_CRIT_WEAK = "Weakpoint (Crit)" + _id("color_crit_weak")
COLOR_WEAK = "Weakpoint (Normal)" + _id("color_weak")
COLOR_FEEBLE_WEAK = "Weakpoint (Feeble)" + _id("color_feeble_weak")
COLOR_CRIT = "Non-weak (Crit)" + _id("color_crit")
COLOR_NORMAL = "Non-weak (Normal)" + _id("color_normal")
COLOR_FEEBLE = "Non-weak (Feeble)" + _id("color_feeble")
NAMES_OFF, NAMES_SIGNATURE, NAMES_ALL = ("Off" + _id("names_off"), "Signature moves" + _id("names_signature"),
                                         "All moves" + _id("names_all"))
FOLD_BURST_NAMES = "Fold repeated burst names" + _id("fold_burst_names")
LANG_GAME, LANG_EN, LANG_ZH = ("Game" + _id("name_lang_game"), "English" + _id("name_lang_en"),
                               "Chinese" + _id("name_lang_zh"))
LAYOUT_STACKED, LAYOUT_INLINE = ("Stacked" + _id("layout_stacked"), "Inline" + _id("layout_inline"))
OUTLINE = {
    0: "None" + _id("outline_none"),
    1: "Shadow" + _id("outline_shadow"),
    2: "Thin" + _id("outline_thin"),
    3: "Thick" + _id("outline_thick"),
}
# 单选组(`###` 之后去掉最后一段): 招式名范围 / 招式名位置 / 高频模式 / 物属格式 / 招式名语言 / 排版 / 描边。
NAMES_GROUP, LANG_GROUP, OUTLINE_GROUP = ("custom_damage_text_names", "custom_damage_text_name_lang",
                                          "custom_damage_text_outline")
LAYOUT_GROUP = "custom_damage_text_layout"
SPLIT_STYLE_GROUP = "custom_damage_text_split_style"
BURST_MODE_GROUP = "custom_damage_text_burst_mode"

# 两个不在内置表里的招式键, 名字由运行时表给出(不需要游戏解包数据)。
SLASH = {0x6C: 3, 0x57: 1, 0x9C: 26, 0xA6: 42, 0xA8: 0, 0x40: 2, 0x52: 0x2E, 0x94: 0x3F80_0000, 0x98: 0x3F80_0000}
THRUST = {**SLASH, 0x9C: 31}
THIRD = {**SLASH, 0x9C: 37}
SLASH_KEY, THRUST_KEY, THIRD_KEY = moves.move_key(SLASH), moves.move_key(THRUST), moves.move_key(THIRD)


def table(*rows: str) -> bytes:
    return ("key\tsource\ten\tzh\n" + "".join(row + "\n" for row in rows)).encode("utf-8")


NAMED = {TABLE: table(f"{SLASH_KEY:016X}\tsignature\tTest Slash\t测试斩",
                      f"{THRUST_KEY:016X}\tplain\tTest Thrust\t测试突")}


def plugin(files: dict | None = None, *, fonts: bool = True, language: bytes | None = b"en-US",
           display=(1920.0, 1080.0), boot: bool = True) -> fe.Plugin:
    emu = fe.Plugin(NRO, files={**(FONTS if fonts else {}), **(files or {})})
    emu.set_display(*display)
    emu.set_language(language)
    if boot:
        emu.boot()
    return emu


def expected_ink(bgr: int) -> int:
    r, g, b = bgr & 0xFF, (bgr >> 8) & 0xFF, (bgr >> 16) & 0xFF
    luma = (77 * r + 150 * g + 29 * b) >> 8
    if luma < 64:
        return (242 << 16) | (236 << 8) | 232
    return ((b // 7) << 16) | ((g // 7) << 8) | (r // 7)


def bodies(draws: list[dict]) -> list[dict]:
    """每段文字的本色那一笔(描边在前: 无描边 1 笔、微阴影 2 笔、细描边 5 笔、粗描边 9 笔)。"""
    out = []
    index = 0
    total = len(draws)
    while index < total:
        matched = False
        for count in (9, 5, 2):
            if index + count <= total:
                group = draws[index:index + count]
                main = group[-1]
                key = (main["text"], main["font"], main["px"])
                ink = expected_ink(rgb(main))
                if all((d["text"], d["font"], d["px"]) == key and rgb(d) == ink for d in group[:-1]):
                    out.append(main)
                    index += count
                    matched = True
                    break
        if not matched:
            out.append(draws[index])
            index += 1
    return out


def rgb(draw: dict) -> int:
    return draw["color"] & 0xFFFFFF


def alpha(draw: dict) -> int:
    return draw["color"] >> 24


def texts(draws: list[dict]) -> list[str]:
    return [draw["text"] for draw in bodies(draws)]


def names_in(draws: list[dict]) -> list[str]:
    return [text for text in texts(draws) if not text[0].isdigit()]


def body(draws: list[dict], text: str) -> dict:
    found = [draw for draw in bodies(draws) if draw["text"] == text]
    if len(found) != 1:
        raise AssertionError(f"{text!r} 画了 {len(found)} 次: {texts(draws)}")
    return found[0]


def step(emu: fe.Plugin, delta: float = FPS60, camera: bool = True) -> list[dict]:
    if camera:
        emu.submit_camera()
    return emu.frame(delta)


def life(emu: fe.Plugin, frames: int, delta: float = FPS60, camera: bool = True) -> list[list[dict]]:
    return [step(emu, delta, camera) for _ in range(frames)]


def settle(emu: fe.Plugin, seconds: float) -> None:
    """只推进时间(不提交相机), 用来等配置写盘。"""
    for _ in range(round(seconds * 60)):
        emu.frame(FPS60)


def click(emu: fe.Plugin, label: str, value=True) -> None:
    emu.menu(**{label: value})


def menu_texts(emu: fe.Plugin) -> list[str]:
    return [widget[1] for widget in emu.menu() if widget[0] == "text"]


def settings(emu: fe.Plugin) -> dict:
    """菜单里的当前值: 勾选框 / 滑块 / 颜色按标签, 单选组按 `###` 之后的组名给出选中那一项的文字。"""
    out = {}
    for widget in emu.menu():
        if widget[0] in ("checkbox", "slider", "color"):
            out[widget[1]] = widget[2]
        elif widget[0] == "radio" and widget[2] == widget[3]:
            label, _, ident = widget[1].partition("###")
            out[ident.rsplit("_", 1)[0]] = label
    return out


def logs(emu: fe.Plugin, prefix: str) -> list[str]:
    return [text for _level, text in emu.logs if text.startswith(prefix)]


# ---------------------------------------------------------------- 加载


class Loading(unittest.TestCase):
    def test_requires_forge_2_0_0(self):
        # 加载器只接受 major.minor 不高于自己的插件; 依赖锁 =2.0.0(AGENTS.md §3.1)。
        emu = fe.Plugin(NRO)
        self.assertEqual(emu.load(), (2, 0, 0))
        self.assertEqual(emu.plugin_name, "Custom Damage Text")

    def test_hooks_the_five_entries(self):
        emu = plugin()
        self.assertEqual(set(emu.hooks), set(fe.ENTRY_WORDS))
        self.assertTrue(logs(emu, "[dmgtext] custom_damage_text "))

    def test_hook_records_have_room_for_either_loader(self):
        # forge_hook_create 往 r0 指向的内存写它的 Hook 结构体: 1.4.1 加载器 64 字节, 1.5 是 24 字节,
        # 而 Cargo 解析出的 mhgu-forge-sys 是 1.5.0。记录必须在插件自己的静态存储里, 每条至少 64 字节;
        # 按 crate 的类型只留 24 字节时, 64 字节的写入冲掉了保存的 lr, 插件一加载就崩溃。
        emu = plugin()
        records = sorted(emu.hook_records)
        self.assertEqual(len(records), 18)
        for out in records:
            self.assertTrue(fe.PLUGIN <= out < fe.PLUGIN + emu._plugin_size, hex(out))
        self.assertTrue(all(b - a >= 64 for a, b in zip(records, records[1:])), [hex(r) for r in records])

    def test_a_changed_entry_disables_the_plugin(self):
        # 入口前两条指令字任一条对不上 = 游戏版本不对, 或者别的插件已经改了它: 一个 hook 都不装, 菜单说明原因。
        for offset in fe.ENTRY_WORDS:
            for delta in (0, 4):
                with self.subTest(entry=f"main+{offset + delta:#x}"):
                    emu = plugin(boot=False)
                    emu.put32(fe.MAIN + offset + delta, 0xE1A0_0000)  # mov r0, r0
                    emu.boot()
                    self.assertEqual(emu.hooks, {})
                    self.assertTrue(any("disabled" in text for _level, text in emu.logs))
                    self.assertTrue(any(text.startswith("Not active") for text in menu_texts(emu)))
                    self.assertEqual(emu.frame(), [])

    def test_fonts_are_loaded_with_default_parameters(self):
        # 测试框架在传了大小、ImFontConfig 或字形范围时直接失败(AGENTS.md §3.7)。
        emu = plugin()
        # 飘字的两只字体照旧先加载, 中文菜单字体随后(同一个 forge_onImGuiInit)。
        self.assertEqual(emu.fonts_requested, [NUMBER_FONT, NAME_FONT, MENU_FONT])
        self.assertTrue(logs(emu, "[dmgtext] imgui ready, number font loaded, name font loaded"))

    def test_nro_has_no_vqadd64_or_vqsub64_neon_instructions(self):
        """MHGURecomp ARM 解释器不支持 64 位 NEON 饱和加减(`vqadd 64` / `vqsub 64`), 不得由 `u64::saturating_add` 生成。"""
        nro = NRO.read_bytes()
        # Forge 2.0.0 的 NRO 前面有 0x10 字节 NroStart, 其后才是 NRO0 头与三个段表。
        self.assertEqual(nro[0x10:0x14], b"NRO0")
        text_off, text_size = struct.unpack_from("<II", nro, 0x20)
        base = 0x10 + text_off
        bad = []
        for off in range(base, base + text_size, 4):
            word = struct.unpack_from("<I", nro, off)[0]
            # Advanced SIMD 数据处理: 1111 001x ...; bit23=0 选择 three_same。
            if (word & 0xFE00_0000) != 0xF200_0000 or ((word >> 23) & 1) != 0:
                continue
            op_a = (word >> 8) & 0xF
            op_b = (word >> 4) & 1
            size_enc = (word >> 20) & 3
            if op_a in (0, 2) and op_b == 1 and size_enc == 3:
                bad.append((hex(off), f"{word:08x}"))
        self.assertEqual(bad, [])


# ---------------------------------------------------------------- 飘字


class Popups(unittest.TestCase):
    def test_number_is_drawn_where_the_hit_projects(self):
        emu = plugin()
        pos = (1.0, -0.5, 8.0)
        emu.submit_camera()
        emu.strike(345, pos=pos)
        number = body(step(emu), "345")
        self.assertEqual(number["font"], "dmgtext-num.ttf")
        x, y = emu.expected(pos)
        px = number["px"]
        self.assertAlmostEqual(number["x"] + fe.text_width("345", px) / 2, x, delta=1.0)
        self.assertAlmostEqual(number["y"] + px / 2, y, delta=2.5)  # 刚出现, 还没往上走

    def test_tones(self):
        emu = plugin()
        cases = [  # (伤害, strike 参数, 显示, 颜色)
            (100, {}, "100", SUNBREAK_NORMAL),
            (200, {"hitzone": 65}, "200", SUNBREAK_WEAK),
            (210, {"hitzone": 45}, "210", SUNBREAK_WEAK),  # 游戏自己的门槛: 肉质 >= 45
            (220, {"hitzone": 44}, "220", SUNBREAK_NORMAL),
            (300, {"affinity": 2}, "300!", SUNBREAK_CRIT),
            (310, {"affinity": 2, "hitzone": 65}, "310!", SUNBREAK_CRIT_WEAK),
            (400, {"affinity": 1}, "400", SUNBREAK_FEEBLE),
            (410, {"affinity": 1, "hitzone": 65}, "410", SUNBREAK_FEEBLE_WEAK),  # 弱点（负会心）紫靛 vs 非弱点（负会心）沉青蓝
            (500, {"hitzone": 65, "uses_hitzone": False}, "500", SUNBREAK_NORMAL),  # 固定伤害(炮击/榴弹瓶/爆弹)
            (600, {"hitzone": None}, "600", SUNBREAK_NORMAL),  # 未经过 AFFINITY 函数
        ]
        for damage, kwargs, _text, _color in cases:
            emu.strike(damage, **kwargs)
        # 默认启用全部 6 档: 核对每档默认(曙光风格)颜色
        draws = step(emu)
        self.assertEqual(set(texts(draws)), {text for _d, _kw, text, _c in cases})
        for damage, _kwargs, text, color in cases:
            with self.subTest(damage=damage):
                self.assertEqual(rgb(body(draws, text)), color)

        # 6 档均可独立自定义: 单独修改非弱点(会心)与弱点(负会心), 不影响非弱点(不会心)与非弱点(负会心)
        click(emu, COLOR_CRIT, 0xFF85B3)
        click(emu, COLOR_FEEBLE_WEAK, 0x18181C)
        draws = step(emu)
        self.assertEqual(rgb(body(draws, "300!")), 0xB385FF)
        self.assertEqual(rgb(body(draws, "100")), SUNBREAK_NORMAL)
        self.assertEqual(rgb(body(draws, "410")), 0x1C1818)
        self.assertEqual(rgb(body(draws, "400")), SUNBREAK_FEEBLE)

    def test_weapon_hitzone_modes(self):
        # 复核近战(斩/打加权)、远程弹、猎虫(斩/打)、特殊近战、固定伤害与 part>=8。
        emu = plugin()
        # 1. 近战纯斩(cut_w=100, imp_w=0): cut=55, imp=20, shot=10 -> 弱点
        emu.set_damage_weights(emu.players[0], 100, 0)
        emu.strike(101, hitzone=(55, 20, 10), hit_flags=fe.HIT_FLAG_MELEE)
        # 2. 近战纯打(cut_w=0, imp_w=100): cut=20, imp=50, shot=10 -> 弱点
        emu.set_damage_weights(emu.players[0], 0, 100)
        emu.strike(102, hitzone=(20, 50, 10), hit_flags=fe.HIT_FLAG_MELEE)
        # 3. 近战混合权重(cut_w=50, imp_w=100): cut=50(2500) < imp=30(3000) -> 选打 30 -> 普通
        emu.set_damage_weights(emu.players[0], 50, 100)
        emu.strike(103, hitzone=(50, 30, 10), hit_flags=fe.HIT_FLAG_MELEE)
        emu.set_damage_weights(emu.players[0], 100, 0)
        # 4. 远程弹: cut=20, imp=20, shot=55 -> 弱点
        emu.strike(104, hitzone=(20, 20, 55), hit_flags=fe.HIT_FLAG_SHOT, owner_kind=2)
        # 5. 猎虫斩 vs 打: cut=50, imp=20
        emu.strike(105, hitzone=(50, 20, 10), hit_flags=fe.HIT_FLAG_KINSECT, kinsect_cut=True)
        emu.strike(106, hitzone=(50, 20, 10), hit_flags=fe.HIT_FLAG_KINSECT, kinsect_cut=False)
        # 6. 特殊近战: max(cut, imp) = max(20, 50) = 50 -> 弱点
        emu.strike(107, hitzone=(20, 50, 10), hit_flags=fe.HIT_FLAG_SPECIAL_MELEE)
        # 7. 超 8 部位大型怪(part=8): 安全降级为普通, 不崩溃
        emu.strike(108, part=8, hitzone=(80, 80, 80), hit_flags=fe.HIT_FLAG_MELEE)
        draws = step(emu)
        expected = {
            "101": SUNBREAK_WEAK, "102": SUNBREAK_WEAK, "103": SUNBREAK_NORMAL, "104": SUNBREAK_WEAK,
            "105": SUNBREAK_WEAK, "106": SUNBREAK_NORMAL, "107": SUNBREAK_WEAK, "108": SUNBREAK_NORMAL,
        }
        for text, color in expected.items():
            with self.subTest(text=text):
                self.assertEqual(rgb(body(draws, text)), color)

    def test_critical_is_larger_and_other_hunters_smaller(self):
        emu = plugin()
        emu.strike(100)                                    # Normal: 40
        emu.strike(150, hitzone=65)                        # Weak: 42
        emu.strike(200, affinity=2)                        # Critical: 45
        emu.strike(250, affinity=2, hitzone=65)            # Crit+Weak: 48
        emu.strike(75, affinity=1, hitzone=65)             # FeebleWeak: 38
        emu.strike(50, affinity=1)                         # Feeble: 37
        emu.strike(300, owner=emu.players[1])              # Other hunter Normal: 31
        draws = step(emu)
        self.assertEqual(body(draws, "100")["px"], 40.0)
        self.assertEqual(body(draws, "150")["px"], 42.0)
        self.assertEqual(body(draws, "200!")["px"], 45.0)
        self.assertEqual(body(draws, "250!")["px"], 48.0)
        self.assertEqual(body(draws, "75")["px"], 38.0)
        self.assertEqual(body(draws, "50")["px"], 37.0)
        self.assertEqual(body(draws, "300")["px"], 31.0)

        # 会心不再绘制几何菱形点缀
        self.assertEqual(emu.quads, [])

    def test_screen_edge_clamping_keeps_popup_inside_viewport(self):
        emu = plugin(NAMED)
        # 投射到屏幕极左侧但仍在 ndc < 1.5 内
        emu.submit_camera()
        emu.strike(123, pos=(-10.0, 0.0, 10.0), key=SLASH)
        draws = step(emu)
        for draw in bodies(draws):
            self.assertGreaterEqual(draw["x"], 4.0)
            self.assertLessEqual(draw["x"], 1920.0)

    def test_burst_preview_spawns_all_six_tones_stacked(self):
        # 默认启用全部 6 档: 六连预览按自定义颜色顺序叠出全部 6 档且互不重叠
        emu = plugin()
        click(emu, BURST)
        draws = emu.frame()
        shown = {draw["text"]: draw for draw in bodies(draws) if draw["text"][0].isdigit()}
        expected = [
            ("1024!", SUNBREAK_CRIT_WEAK),
            ("128", SUNBREAK_WEAK),
            ("42", SUNBREAK_FEEBLE_WEAK),
            ("486!", SUNBREAK_CRIT),
            ("57", SUNBREAK_NORMAL),
            ("19", SUNBREAK_FEEBLE),
        ]
        self.assertEqual(set(shown), {text for text, _color in expected})
        for text, color in expected:
            self.assertEqual(rgb(shown[text]), color, text)
        ys = [shown[text]["y"] for text, _color in expected]
        self.assertEqual(ys, sorted(ys))  # 按自定义颜色顺序从上到下整齐排开, 互不重叠
        for a, b in zip(ys, ys[1:]):
            self.assertGreaterEqual(b - a, 40.0)

    def test_burst_preview_lasts_four_seconds_and_clears_previous(self):
        # 六连预览固定持续 4 秒(不受全局 duration_ms 限制), 再次点击会先清空之前的预览飘字但不影响实战飘字。
        emu = plugin()
        click(emu, DURATION, 500)
        click(emu, BURST)
        emu.frame()
        # 超过 500 ms 仍在显示, 到 3.8 s 仍可见, 4.1 s 后消失
        self.assertEqual(len([d for d in bodies(emu.advance(3.8)) if d["text"][0].isdigit()]), 6)
        self.assertEqual(emu.advance(0.35), [])

        # 先点测试飘字与一次实战命中, 1 秒后再点六连预览: 旧预览被清空, 实战命中保留, 新预览重新计时 4 秒
        emu = plugin()
        emu.submit_camera()
        emu.strike(777, pos=(-2.0, 0.0, 10.0))
        click(emu, TEST)
        click(emu, BURST)
        step(emu)
        life(emu, 45)  # 过 0.75 秒(实战命中 777 仍在默认 1.1 秒内)
        click(emu, BURST)
        draws = step(emu)
        nums = [d["text"] for d in bodies(draws) if d["text"][0].isdigit()]
        self.assertEqual(sorted(nums), ["1024!", "128", "19", "42", "486!", "57", "777"])  # 无旧预览残留, 实战命中保留
        # 再过 3.5 秒(距第一次点击已 4.5 秒, 距第二次点击 3.5 秒): 新预览仍在
        self.assertEqual(len([d for d in bodies(emu.advance(3.5)) if d["text"][0].isdigit()]), 6)
        # 再过 0.65 秒(距第二次点击 > 4 秒): 过期清空
        self.assertEqual(emu.advance(0.65), [])

    def test_style_changes_auto_preview_for_one_second(self):
        # 1. 调字号(总字号 / 伤害数字字号 / 招式名字号)自动弹出 1 秒预览, 不需要相机; 连续拖动原地续期不刷屏不闪烁
        emu = plugin(NAMED)
        click(emu, SIZE, 150)
        draws = emu.frame()
        self.assertEqual(len([d for d in bodies(draws) if d["font"] == "dmgtext-num.ttf"]), 1)
        self.assertEqual(body(draws, "1024!")["px"], 72.0)  # 40 * 1.5 * 1.2
        self.assertTrue(len(emu.advance(0.6)) > 0)          # 0.6s 内仍在显示
        # 连续拖动滑块: 始终只有 1 条预览且保持峰值不透明(原地续期跳过 50ms 淡入, 默认 95% = 242), 停手 1 秒后淡出
        for size in (120, 125, 130):
            click(emu, NUMBER_SIZE, size)
            draws = emu.frame()
            nums = [d for d in bodies(draws) if d["font"] == "dmgtext-num.ttf"]
            self.assertEqual(len(nums), 1)
            self.assertEqual(nums[0]["color"] >> 24, 242)
        self.assertTrue(len(emu.advance(0.8)) > 0)
        self.assertEqual(emu.advance(0.3), [])              # 停手超 1.0s 后消失

        # 2. 单独调整某档伤害颜色: 精准预览该档(如弱点不会心 -> 128, 非弱点负会心 -> 19)且停留 1 秒
        click(emu, COLOR_WEAK, 0x22EE99)
        draws = emu.frame()
        self.assertEqual([d["text"] for d in bodies(draws) if d["font"] == "dmgtext-num.ttf"], ["128"])
        self.assertEqual(rgb(body(draws, "128")), 0x99EE22)
        click(emu, COLOR_FEEBLE, 0x3366CC)
        draws = emu.frame()
        self.assertEqual([d["text"] for d in bodies(draws) if d["font"] == "dmgtext-num.ttf"], ["19"])
        self.assertEqual(rgb(body(draws, "19")), 0xCC6633)
        self.assertEqual(emu.advance(1.1), [])

        # 3. 调整招式名颜色: 自动预览当前可见档位并呈现新招式名色
        click(emu, COLOR_NAME, 0x55DDFF)
        draws = emu.frame()
        name_draw = next(d for d in bodies(draws) if d["font"] == "dmgtext-name.ttf")
        self.assertEqual(rgb(name_draw), 0xFFDD55)
        self.assertEqual(emu.advance(1.1), [])

        # 4. 点击默认配色预设(含连续点击同一预设): 每次均同屏预览全部已勾选档位 1 秒(尊重单档隐藏开关)
        click(emu, SHOW_NORMAL, False)
        for _ in range(2):  # 连续点击两次原生风格(即使当前已是原生风格)都要触发 1 秒预览
            click(emu, PRESET_NATIVE)
            draws = emu.frame()
            self.assertEqual([d["text"] for d in bodies(draws) if d["font"] == "dmgtext-num.ttf"],
                             ["1024!", "128", "42", "486!", "19"])
            self.assertEqual(rgb(body(draws, "1024!")), CRIT_WEAK)
            self.assertEqual(emu.advance(1.1), [])
        for _ in range(2):  # 连续点击两次曙光风格同样每次都触发预览
            click(emu, PRESET_SUNBREAK)
            draws = emu.frame()
            self.assertEqual([d["text"] for d in bodies(draws) if d["font"] == "dmgtext-num.ttf"],
                             ["1024!", "128", "42", "486!", "19"])
            self.assertEqual(rgb(body(draws, "1024!")), SUNBREAK_CRIT_WEAK)
            self.assertTrue(len(emu.advance(0.8)) > 0)
            self.assertEqual(emu.advance(0.3), [])

        # 5. 点击自定义配色预设(即使与当前配色完全一致)同样触发 1 秒预览
        click(emu, COLOR_CRIT_WEAK, 0x11EE88)
        self.assertEqual(emu.advance(1.1), [])
        emu.menu(**{PRESET_NAME: "MyPreset", PRESET_ADD: True})
        for _ in range(2):
            click(emu, "MyPreset#0")
            draws = emu.frame()
            self.assertEqual([d["text"] for d in bodies(draws) if d["font"] == "dmgtext-num.ttf"],
                             ["1024!", "128", "42", "486!", "19"])
            self.assertEqual(rgb(body(draws, "1024!")), 0x88EE11)
            self.assertEqual(emu.advance(1.1), [])

        # 6. 调整停留时长与上升距离: 按新时长与上升距离自动从头播放完整上浮预览
        click(emu, DURATION, 1800)
        self.assertTrue(len(emu.frame()) > 0)
        self.assertTrue(len(emu.advance(1.4)) > 0)          # 超过 1 秒仍在, 按新 1.8s 时长播放
        self.assertEqual(emu.advance(0.5), [])              # 超过 1.8s 消失
        click(emu, RISE, 120)
        y_start = body(emu.frame(), "1024!")["y"]
        y_later = body(emu.advance(0.5), "1024!")["y"]
        self.assertLess(y_later, y_start - 50.0)            # 预览确实明显上浮
        self.assertEqual(emu.advance(1.5), [])

        # 7. 插件关闭时调整字号/动效/颜色/预设均不弹出预览
        click(emu, ENABLED, False)
        click(emu, SIZE, 110)
        click(emu, DURATION, 900)
        click(emu, RISE, 30)
        click(emu, COLOR_CRIT_WEAK, 0x112233)
        click(emu, PRESET_NATIVE)
        self.assertEqual(emu.frame(), [])

    def test_high_frequency_burst_fans_out_without_overlapping(self):
        # 双剑乱舞 / 贯通弹等高频武器: 0.5 秒内同点连续 16 击自动折叠重复招式名、围绕打点紧收成紧凑环绕簇,
        # 且所有清晰飘字在出现时、上升途中、临近顶点均无包围盒重叠或后发追尾。
        emu = plugin(NAMED, language=b"zh-Hans")
        for i in range(16):
            emu.strike(100 + i, pos=(0.0, 0.0, 10.0), key=SLASH, hitzone=65)
            life(emu, 2)  # 每 33 ms 一击(30 击/秒高频连击)

        def split_popups(draws: list[dict]) -> list[tuple[dict | None, dict]]:
            paired: list[tuple[dict | None, dict]] = []
            pending_name = None
            for draw in bodies(draws):
                if draw["text"][0].isdigit():
                    paired.append((pending_name, draw))
                    pending_name = None
                else:
                    pending_name = draw
            return paired

        def check_cluster(draws: list[dict], label: str, min_count: int) -> list[tuple[dict | None, dict]]:
            paired = split_popups(draws)
            self.assertGreaterEqual(len(paired), min_count, label)
            solid = [(name, num) for name, num in paired if (num["color"] >> 24) >= 115]
            for i in range(len(solid)):
                for j in range(i + 1, len(solid)):
                    def rects(pair: tuple[dict | None, dict]):
                        name, num = pair
                        num_w = fe.text_width(num["text"], num["px"])
                        cx = num["x"] + num_w / 2
                        cy = num["y"] + num["px"] / 2
                        out = [(num["text"], cx - num_w / 2, cx + num_w / 2,
                                cy - num["px"] * 0.38, cy + num["px"] * 0.40)]
                        if name is not None:
                            name_w = fe.text_width(name["text"], name["px"])
                            ncx = name["x"] + name_w / 2
                            out.append((f"{name['text']}@{num['text']}", ncx - name_w / 2, ncx + name_w / 2,
                                        name["y"] + name["px"] * 0.04, name["y"] + name["px"] * 0.96))
                        return out
                    for r1 in rects(solid[i]):
                        for r2 in rects(solid[j]):
                            overlap_x = r1[1] < r2[2] and r2[1] < r1[2]
                            overlap_y = r1[3] < r2[4] and r2[3] < r1[4]
                            self.assertFalse(overlap_x and overlap_y, f"{label}: {r1[0]} 与 {r2[0]} 重叠: {r1} vs {r2}")
            return paired

        first = check_cluster(step(emu), "spawn", 8)
        anchor_x, anchor_y = emu.expected((0.0, 0.0, 10.0))
        nums = [num for _name, num in first]
        shown_names = [name for name, _num in first if name is not None]
        # 连击折名生效: 16 击只留少量招式名载体(首击 + 刷新), 绝不因局部退让级联反复刷出重复汉字
        self.assertLessEqual(len(shown_names), 2)
        # 展开成至少 3 列且紧密聚在打点上方/两侧(不再飞散到半屏之外, 也不向下糊住猎人)
        cxs = [num["x"] + fe.text_width(num["text"], num["px"]) / 2 for num in nums]
        cys = [num["y"] + num["px"] / 2 for num in nums]
        self.assertGreaterEqual(len({round(cx / 40.0) for cx in cxs}), 3)
        self.assertLessEqual(max(abs(cx - anchor_x) for cx in cxs), 190.0)
        self.assertLessEqual(max(abs(cy - anchor_y) for cy in cys), 190.0)
        avg_dist = sum(math.hypot(cx - anchor_x, cy - anchor_y) for cx, cy in zip(cxs, cys)) / len(nums)
        self.assertLess(avg_dist, 130.0)
        check_cluster(life(emu, 12)[-1], "mid-rise", 4)
        check_cluster(life(emu, 12)[-1], "near-apex", 2)

    def test_fold_burst_names_rules(self):
        # 两个不同 key 共享同一中文名(模拟双剑乱舞/连斩多段不同判定共用招式名), 另加不同招式 THRUST。
        shared = {TABLE: table(
            f"{SLASH_KEY:016X}\tsignature\tDemon Dance\t鬼人乱舞",
            f"{THIRD_KEY:016X}\tsignature\tDemon Dance\t鬼人乱舞",
            f"{THRUST_KEY:016X}\tplain\tSpin Slash\t车轮斩",
        )}
        emu = plugin(shared, language=b"zh-Hans")
        # 1. 同猎人、同招式名(即使 key 不同)在同一点高频连击 -> 折叠为 1 个招式名 + 全部伤害数字
        for dmg, key in ((31, SLASH), (32, THIRD), (33, SLASH), (34, THIRD)):
            emu.strike(dmg, pos=(0.0, 0.0, 10.0), key=key, hitzone=65)
            life(emu, 2)
        draws = step(emu)
        self.assertEqual(names_in(draws), ["鬼人乱舞"])
        self.assertEqual(sorted(t for t in texts(draws) if t[0].isdigit()), ["31", "32", "33", "34"])

        # 2. 切换招式后立刻显示新招式名; 另一名猎人打同招式也各自独立显示招式名
        emu.strike(55, pos=(0.0, 0.0, 10.0), key=THRUST, hitzone=65)
        emu.strike(66, pos=(0.0, 0.0, 10.0), key=SLASH, hitzone=65, owner=emu.players[1])
        draws = step(emu)
        self.assertEqual(sorted(names_in(draws)), ["车轮斩", "鬼人乱舞", "鬼人乱舞"])

        # 3. 超过折叠时间窗口(600 ms)后同招式新命中自动刷新招式名
        life(emu, 40)  # +667 ms
        emu.strike(77, pos=(0.0, 0.0, 10.0), key=SLASH, hitzone=65)
        draws = step(emu)
        self.assertIn("鬼人乱舞", names_in(draws))
        self.assertIn("77", texts(draws))

        # 4. 关闭「连击折叠重复招式名」后每击均完整显示招式名
        emu_off = plugin(shared, language=b"zh-Hans")
        click(emu_off, FOLD_BURST_NAMES, False)
        for dmg, key in ((41, SLASH), (42, THIRD), (43, SLASH)):
            emu_off.strike(dmg, pos=(0.0, 0.0, 10.0), key=key, hitzone=65)
            life(emu_off, 2)
        self.assertEqual(names_in(step(emu_off)), ["鬼人乱舞", "鬼人乱舞", "鬼人乱舞"])

    def test_t_shape_packing_tucks_numbers_under_wide_move_name(self):
        # 首击带很宽的中文招式名时, 后续折叠数字应利用 T 形空隙紧贴首击数字左右两侧,
        # 其水平偏移远小于招式名半宽(不再被整块招式名矩形推飞到两侧)。
        wide = {TABLE: table(f"{SLASH_KEY:016X}\tsignature\tVery Long Move Name\t超长招式名称测试")}
        emu = plugin(wide, language=b"zh-Hans")
        for dmg in (31, 32, 33, 34, 35):
            emu.strike(dmg, pos=(0.0, 0.0, 10.0), key=SLASH, hitzone=65)
        draws = step(emu)
        anchor_x, _anchor_y = emu.expected((0.0, 0.0, 10.0))
        name = body(draws, "超长招式名称测试")
        name_half_w = fe.text_width(name["text"], name["px"]) / 2
        other_nums = [body(draws, text) for text in ("32", "33", "34", "35")]
        side_nums = [
            d for d in other_nums
            if 0.0 < abs((d["x"] + fe.text_width(d["text"], d["px"]) / 2) - anchor_x) < name_half_w
        ]
        # 至少有左右 2 条数字紧贴在宽招式名翼展之内(|dx| < name_half_w)且不与招式名重叠
        self.assertGreaterEqual(len(side_nums), 2, (other_nums, name_half_w))
        name_top = name["y"] + name["px"] * 0.04
        name_bot = name["y"] + name["px"] * 0.96
        for d in side_nums:
            num_top = d["y"] + d["px"] * 0.12
            num_bot = d["y"] + d["px"] * 0.88
            self.assertFalse(num_top < name_bot - 1.0 and num_bot > name_top + 1.0, (d, name))

    def test_sustained_high_frequency_barrage_reclaims_hit_point(self):
        # 持续高频倾泻(1.1 秒内 35 击): 局部拥挤平滑加速最旧飘字淡出,
        # 让新伤害始终回到打点中心附近且整体半径严格受控, 不飞散出打点视野。
        emu = plugin(NAMED, language=b"zh-Hans")
        for i in range(35):
            emu.strike(10 + i, pos=(0.0, 0.0, 10.0), key=SLASH, hitzone=65)
            life(emu, 2)
        draws = step(emu)
        anchor_x, anchor_y = emu.expected((0.0, 0.0, 10.0))
        nums = [d for d in bodies(draws) if d["text"][0].isdigit()]
        # 批量拥挤快速退让把同屏活飘字控制在清爽范围(不再淤积十几二十条)
        self.assertGreaterEqual(len(nums), 5)
        self.assertLessEqual(len(nums), 14)
        cxs = [d["x"] + fe.text_width(d["text"], d["px"]) / 2 for d in nums]
        cys = [d["y"] + d["px"] / 2 for d in nums]
        self.assertLessEqual(max(abs(cx - anchor_x) for cx in cxs), 190.0)
        self.assertLessEqual(max(abs(cy - anchor_y) for cy in cys), 190.0)
        # 后半程新伤害(编号 >= 35)中应有飘字重新落回打点紧邻核心(<= 75 px)
        recent = [d for d in nums if int(d["text"]) >= 35]
        self.assertTrue(recent)
        min_recent_dist = min(
            math.hypot((d["x"] + fe.text_width(d["text"], d["px"]) / 2) - anchor_x,
                       (d["y"] + d["px"] / 2) - anchor_y)
            for d in recent
        )
        self.assertLessEqual(min_recent_dist, 75.0)

    def test_each_tone_can_be_hidden_independently(self):
        # 6 档各自独立开关: 取消勾选某档即隐藏该命中类型, 不影响其他档位与诊断日志。
        cases = [
            (SHOW_CRIT_WEAK, "101!", {"affinity": 2, "hitzone": 65}),
            (SHOW_WEAK, "102", {"hitzone": 65}),
            (SHOW_FEEBLE_WEAK, "103", {"affinity": 1, "hitzone": 65}),
            (SHOW_CRIT, "104!", {"affinity": 2, "hitzone": 30}),
            (SHOW_NORMAL, "105", {"hitzone": 30}),
            (SHOW_FEEBLE, "106", {"affinity": 1, "hitzone": 30}),
        ]
        all_texts = {text for _toggle, text, _kw in cases}

        for hidden_toggle, hidden_text, _kw in cases:
            with self.subTest(hidden=hidden_toggle):
                emu = plugin()
                click(emu, DIAGNOSTIC, True)
                click(emu, hidden_toggle, False)
                for _toggle, text, kw in cases:
                    emu.strike(int(text.rstrip("!")), **kw)
                draws = step(emu)
                self.assertEqual(set(texts(draws)), all_texts - {hidden_text})
                # 诊断日志照常记录全部 6 次命中
                self.assertEqual(len(logs(emu, "[dmgtext] hit ")), 6)
                # 重新勾选后立即恢复显示
                click(emu, hidden_toggle, True)
                self.assertEqual(set(texts(step(emu))), all_texts)

        # 仅保留弱点会心与弱点不会心: 六连预览只画这 2 档且紧密排布, 测试飘字自动跳过隐藏档位
        emu = plugin()
        for toggle in (SHOW_FEEBLE_WEAK, SHOW_CRIT, SHOW_NORMAL, SHOW_FEEBLE):
            click(emu, toggle, False)
        click(emu, BURST)
        draws = emu.frame()
        shown = {draw["text"]: draw for draw in bodies(draws) if draw["text"][0].isdigit()}
        self.assertEqual(set(shown), {"1024!", "128"})
        self.assertLess(shown["128"]["y"] - shown["1024!"]["y"], 80.0)  # 紧邻排布, 无空行间隙

        settle(emu, 4.1)  # 等 4 秒六连预览自然过期
        for expected_text in ("1024!", "128", "1024!"):
            settle(emu, 1.7)
            click(emu, TEST)
            draws = emu.frame()
            nums = [draw["text"] for draw in bodies(draws) if draw["text"][0].isdigit()]
            self.assertEqual(nums, [expected_text])

        # 全部 6 档取消勾选时: 命中、测试飘字与六连预览均不绘制任何文字
        for toggle in (SHOW_CRIT_WEAK, SHOW_WEAK):
            click(emu, toggle, False)
        settle(emu, 1.7)
        click(emu, TEST)
        click(emu, BURST)
        emu.strike(250, affinity=2, hitzone=65)
        self.assertEqual(step(emu), [])

    def test_other_sources_can_be_hidden(self):
        emu = plugin()
        click(emu, OTHERS, False)
        emu.strike(100)
        emu.strike(200, owner=emu.players[2])  # 队友
        emu.strike(300, owner=emu.alloc(0x40))  # 不在玩家表里(随从、怪物互殴…)
        self.assertEqual(texts(step(emu)), ["100"])
        click(emu, OTHERS, True)
        self.assertEqual(sorted(texts(step(emu))), ["100", "200", "300"])

    def test_number_is_the_part_damage_result(self):
        emu = plugin()
        emu.strike(100, returned=80)  # 乘过怪物全体防御率之后的值
        emu.strike(150, returned=0)  # 部位号 >= 8 时返回 0: 退回参数
        emu.strike(170, returned=10000, mode=2)  # 直接破坏: 返回 10000, 不是伤害
        emu.strike(0, returned=0)
        emu.strike(-5, returned=-5)
        self.assertEqual(sorted(texts(step(emu))), ["150", "170", "80"])

    def test_hits_that_cannot_be_placed_are_dropped(self):
        emu = plugin()
        emu.strike(101, pos=None)  # 位置指针不可读
        emu.strike(102, other_target=True)  # 部位伤害打在别的对象上
        emu.strike(103, pos=(0.0, 0.0, -5.0))  # 相机后方
        emu.strike(104, pos=(500.0, 0.0, 1.0))  # 离画面太远
        hit = emu.hit_object()
        emu.unreadable.append((hit, hit + 0xB0))
        emu.strike(105, hit=hit)  # 命中对象不可读
        emu.strike(106)
        self.assertEqual(texts(step(emu)), ["106"])

    def test_one_popup_per_dispatch(self):
        emu = plugin()
        hit = emu.hit_object()
        pos = emu.alloc(12, struct.pack("<3f", 0.0, 0.0, 10.0))
        target = emu.default_target

        def dispatch(e, _args):
            e.call_hook(fe.PART_DAMAGE, target, 1, 50, 0)
            e.call_hook(fe.PART_DAMAGE, target, 2, 60, 0)
            return 0

        emu.originals[fe.HIT_DISPATCH] = dispatch
        emu.originals[fe.PART_DAMAGE] = lambda _e, args: args[2]
        emu.call_hook(fe.HIT_DISPATCH, 0, hit, target, pos, 0, 0, 0, 0)
        emu.call_hook(fe.PART_DAMAGE, target, 3, 70, 0)  # 不在命中分发里: 不是攻击命中
        self.assertEqual(texts(step(emu)), ["50"])

    def test_hits_on_the_same_spot_stack_into_rows(self):
        # 贯通弹 / 多段攻击: 同一帧在同一点打出几下, 首击锚定打点, 后续优先向上/两侧扇形避中心展开且互不重叠。
        emu = plugin()
        for damage in (111, 222, 333):
            emu.strike(damage, pos=(0.0, 0.0, 10.0))
        draws = step(emu)
        numbers = [body(draws, text) for text in ("111", "222", "333")]
        x, y = emu.expected((0.0, 0.0, 10.0))
        # 首击精准锚定打点正中
        self.assertAlmostEqual(numbers[0]["x"] + fe.text_width("111", numbers[0]["px"]) / 2, x, delta=1.0)
        self.assertAlmostEqual(numbers[0]["y"] + numbers[0]["px"] / 2, y, delta=3.0)
        # 后续连击向上/两侧避开下方猎人, 全部与首击无重叠
        for idx in (1, 2):
            self.assertLess(numbers[idx]["y"], numbers[0]["y"])
        for i in range(3):
            for j in range(i + 1, 3):
                a, b = numbers[i], numbers[j]
                wa, wb = fe.text_width(a["text"], a["px"]), fe.text_width(b["text"], b["px"])
                ox = a["x"] < b["x"] + wb and b["x"] < a["x"] + wa
                oy = a["y"] < b["y"] + b["px"] * 0.8 and b["y"] < a["y"] + a["px"] * 0.8
                self.assertFalse(ox and oy, (a, b))
        # 槽位一旦定下就不变: 几帧之后相对间距相同, 只是整体往上飘。
        later = life(emu, 20)[-1]
        later_nums = [body(later, text) for text in ("111", "222", "333")]
        self.assertLess(later_nums[0]["y"], numbers[0]["y"])
        for i in (1, 2):
            self.assertAlmostEqual(later_nums[i]["y"] - later_nums[0]["y"], numbers[i]["y"] - numbers[0]["y"], delta=1.5)
            self.assertAlmostEqual(later_nums[i]["x"] - later_nums[0]["x"], numbers[i]["x"] - numbers[0]["x"], delta=1.5)

    def test_a_later_hit_takes_the_free_row(self):
        emu = plugin()
        emu.strike(111, pos=(0.0, 0.0, 10.0))
        emu.strike(222, pos=(0.0, 0.0, 10.0))
        step(emu)
        life(emu, 5)
        emu.strike(333, pos=(0.0, 0.0, 10.0))
        draws = step(emu)
        nums = [body(draws, text) for text in ("111", "222", "333")]
        for i in range(3):
            for j in range(i + 1, 3):
                a, b = nums[i], nums[j]
                wa, wb = fe.text_width(a["text"], a["px"]), fe.text_width(b["text"], b["px"])
                ox = a["x"] < b["x"] + wb and b["x"] < a["x"] + wa
                oy = a["y"] < b["y"] + b["px"] * 0.8 and b["y"] < a["y"] + a["px"] * 0.8
                self.assertFalse(ox and oy, (a, b))

    def test_hits_far_apart_are_not_stacked(self):
        emu = plugin()
        left, right = (-3.0, 0.0, 10.0), (3.0, 0.0, 10.0)
        emu.submit_camera()
        emu.strike(111, pos=left)
        emu.strike(222, pos=right)
        draws = emu.frame()
        for text, pos in (("111", left), ("222", right)):
            with self.subTest(text=text):
                number = body(draws, text)
                _x, y = emu.expected(pos)
                self.assertAlmostEqual(number["y"] + number["px"] / 2, y, delta=2.5)

    def test_popup_rises_fades_and_expires(self):
        emu = plugin()
        emu.strike(123)
        frames = [bodies(draws) for draws in life(emu, 120)]
        alive = [found[0] for found in frames if found]
        self.assertAlmostEqual(len(alive) / 60, 1.1, delta=2 / 60)  # 默认 1100 ms
        self.assertTrue(all(found for found in frames[:len(alive)]))
        ys = [draw["y"] for draw in alive]
        self.assertEqual(ys, sorted(ys, reverse=True))  # 只往上走
        self.assertGreater(ys[0] - ys[-1], 30)  # 默认上升 36 px(1080p)
        alphas = [alpha(draw) for draw in alive]
        peak_val = max(alphas)
        self.assertEqual(peak_val, 242)  # 默认全局不透明度 95% = round(0.95 * 255) = 242
        peak = alphas.index(peak_val)
        self.assertEqual(alphas[:peak + 1], sorted(alphas[:peak + 1]))  # 淡入
        self.assertEqual(alphas[peak:], sorted(alphas[peak:], reverse=True))  # 新锐旧透 + 平滑淡出单调递减
        self.assertLess(alphas[0], 200)  # 50 ms 利落二次缓出淡入
        self.assertLess(alphas[35], 180)  # 约 600 ms 时已平滑衰减至 0.62 余韵层, 透出刀光特效
        self.assertLess(alphas[-1], 32)

    def test_duration_and_rise_settings(self):
        emu = plugin()
        click(emu, DURATION, 500)
        click(emu, RISE, 0)
        emu.strike(123)
        alive = [body(draws, "123") for draws in life(emu, 60) if any(d["text"] == "123" for d in bodies(draws))]
        self.assertAlmostEqual(len(alive) / 60, 0.5, delta=2 / 60)
        self.assertEqual({draw["y"] for draw in alive}, {alive[0]["y"]})

    def test_fade_in_and_fade_out_settings(self):
        # 1. 关闭淡入/淡出: 全生命周期(含中段与高频拥挤退让)均保持恒定峰值不透明度, 不出现任何淡入/变淡/淡出
        emu = plugin()
        click(emu, FADE_IN, False)
        click(emu, FADE_OUT, False)
        emu.advance(1.3)  # 等自动动效预览消失
        emu.strike(123)
        alive = [body(draws, "123") for draws in life(emu, 90) if any(d["text"] == "123" for d in bodies(draws))]
        alphas = [alpha(draw) for draw in alive]
        self.assertGreater(len(alphas), 50)
        self.assertEqual(set(alphas), {242})  # 全程恒定 95% = 242, 无淡入、无 0.62 余韵衰减、无末尾淡出

        # 高频连击触发局部拥挤退让时同样不出现 180 ms 加速淡出, 所有绘制帧均维持峰值不透明度
        click(emu, OPACITY, 100)
        emu.advance(1.3)
        burst_alphas = set()
        for i in range(16):
            emu.strike(200 + i, pos=(0.0, 0.0, 10.0), hitzone=65)
            for draws in life(emu, 2):
                for draw in bodies(draws):
                    if draw["text"][0].isdigit():
                        burst_alphas.add(alpha(draw))
        for draws in life(emu, 80):
            for draw in bodies(draws):
                if draw["text"][0].isdigit():
                    burst_alphas.add(alpha(draw))
        self.assertEqual(burst_alphas, {255})  # 关闭淡入/淡出 + 100% 不透明度下无任何半透明淡出帧

        # 将淡入/淡出时长滑块直接拉到 0 ms 也等价于关闭淡入/淡出(全程恒定不透明度)
        emu_zero = plugin()
        click(emu_zero, FADE_IN_MS, 0)
        click(emu_zero, FADE_OUT_MS, 0)
        emu_zero.advance(1.3)
        emu_zero.strike(321)
        alive_zero = [body(draws, "321") for draws in life(emu_zero, 90) if any(d["text"] == "321" for d in bodies(draws))]
        self.assertEqual({alpha(draw) for draw in alive_zero}, {242})

        # 2. 自定义较长淡入时长(240 ms)与较长淡出时长(660 ms): 淡入明显拉长、中后段更早平滑淡出
        emu = plugin()
        click(emu, FADE_IN_MS, 240)
        click(emu, FADE_OUT_MS, 660)
        emu.advance(1.3)
        emu.strike(456)
        alive = [body(draws, "456") for draws in life(emu, 90) if any(d["text"] == "456" for d in bodies(draws))]
        alphas = [alpha(draw) for draw in alive]
        self.assertLess(alphas[0], 60)       # 16 ms / 240 ms 二次缓出淡入远低于默认 50 ms
        self.assertLess(alphas[3], 150)      # 约 67 ms 仍在淡入爬坡阶段
        self.assertGreater(alphas[12], 210)  # 约 217 ms 接近峰值
        self.assertLess(alphas[45], 60)      # 约 767 ms (距过期 333 ms, 660 ms 淡出已过半) 远低于默认 300 ms
        self.assertLess(alphas[-1], 16)

        # 3. 超长淡入(400 ms)下连续调整字号: 样式预览原地续期跳过淡入仍保持峰值不闪烁, 且改淡入/淡出触发动效预览
        emu = plugin(NAMED)
        click(emu, FADE_IN_MS, 400)
        self.assertTrue(len(emu.frame()) > 0)  # 调淡入时长触发完整动效预览
        emu.advance(1.3)
        click(emu, SIZE, 120)
        click(emu, NUMBER_SIZE, 130)
        draws = emu.frame()
        nums = [d for d in bodies(draws) if d["font"] == "dmgtext-num.ttf"]
        self.assertEqual(len(nums), 1)
        self.assertEqual(alpha(nums[0]), 242)

    def test_enabled_only_controls_drawing(self):
        emu = plugin()
        click(emu, ENABLED, False)
        click(emu, DIAGNOSTIC, True)
        emu.strike(123)
        self.assertEqual(step(emu), [])
        self.assertEqual(len(logs(emu, "[dmgtext] hit dmg=123 ")), 1)  # 照常出队、照常写日志
        life(emu, 100)
        click(emu, ENABLED, True)
        self.assertEqual(step(emu), [])  # 那一击已经过期, 没有积压
        emu.strike(124)
        self.assertEqual(texts(step(emu)), ["124"])

    def test_test_popup_needs_no_camera(self):
        emu = plugin()
        sample = next(row for row in moves.load_source()
                      if not row["plain"] and row["zh"])
        # 默认启用全部 6 档: 循环全部 6 档
        for text, color in (("1024!", SUNBREAK_CRIT_WEAK), ("128", SUNBREAK_WEAK), ("42", SUNBREAK_FEEBLE_WEAK),
                            ("486!", SUNBREAK_CRIT), ("57", SUNBREAK_NORMAL), ("19", SUNBREAK_FEEBLE)):
            with self.subTest(text=text):
                settle(emu, 1.7)  # 上一条样例过期, 这一条落在第 0 行(屏幕中间)
                click(emu, TEST)
                draws = emu.frame()  # 没有提交相机
                number = body(draws, text)
                self.assertEqual(rgb(number), color)
                self.assertAlmostEqual(number["y"] + number["px"] / 2, 1080 * 0.38, delta=4)
                self.assertIn(sample["zh"], names_in(draws))


# ---------------------------------------------------------------- 招式名


class Names(unittest.TestCase):
    def test_runtime_table_names_a_new_key(self):
        emu = plugin(NAMED)
        emu.strike(123, key=SLASH)
        draws = step(emu)
        name, number = body(draws, "测试斩"), body(draws, "123")
        self.assertEqual(name["font"], "dmgtext-name.ttf")
        self.assertEqual(name["px"], 24.0)  # 默认 name_size = 100%(24 px)
        # 默认上下堆叠: 招式名在伤害数字正上方, 两者水平中心对齐。
        self.assertLess(name["y"], number["y"])
        self.assertAlmostEqual(name["x"] + fe.text_width("测试斩", name["px"]) / 2,
                               number["x"] + fe.text_width("123", number["px"]) / 2, delta=1.5)
        self.assertIn(f"Names: {len(moves.load_source())} built in, move_names.tsv sets 2", menu_texts(emu))
        self.assertTrue(logs(emu, "[dmgtext] move_names.tsv sets 2 names"))

    def test_inline_layout_and_name_color_and_toggle(self):
        emu = plugin(NAMED)
        click(emu, LAYOUT_INLINE)
        emu.strike(123, key=SLASH, affinity=2, hitzone=65)
        draws = step(emu)
        name, number = body(draws, "测试斩"), body(draws, "123!")
        gap = round(number["px"] * 0.24)
        self.assertAlmostEqual(number["x"], name["x"] + fe.text_width("测试斩", name["px"]) + gap, delta=1.0)
        self.assertGreater(name["y"], number["y"])  # 基线对齐: 小字号的顶在下方
        # 默认曙光风格: 招式名使用 Palette::SUNBREAK.name (#E2E4E8), 伤害为绯橙 (#FF6D1A)
        self.assertEqual(rgb(number), SUNBREAK_CRIT_WEAK)
        self.assertEqual(rgb(name), NAME_SUNBREAK)
        # 切换为原生风格: 招式名颜色随预设联动切换为浅象牙白 (#F4F6FA)
        click(emu, PRESET_NATIVE)
        self.assertEqual(rgb(body(step(emu), "测试斩")), NAME_NATIVE)
        click(emu, PRESET_SUNBREAK)
        self.assertEqual(rgb(body(step(emu), "测试斩")), NAME_SUNBREAK)
        # 直接调招式名颜色条立刻生效(含极暗色自动改配浅色描边)
        click(emu, COLOR_NAME, 0x22DDAA)
        self.assertEqual(rgb(body(step(emu), "测试斩")), 0xAADD22)
        click(emu, COLOR_NAME, 0x101418)
        self.assertEqual(rgb(body(step(emu), "测试斩")), 0x181410)
        # 招式名行左侧勾选框与招式名范围双向同步, 且恢复时记住上次非关闭模式(如仅特色招式)
        click(emu, NAMES_SIGNATURE)
        self.assertEqual(settings(emu)[SHOW_NAME], 1)
        click(emu, SHOW_NAME, False)
        self.assertEqual(settings(emu)[NAMES_GROUP], "Off")
        self.assertEqual(names_in(step(emu)), [])
        click(emu, SHOW_NAME, True)
        self.assertEqual(settings(emu)[NAMES_GROUP], "Signature moves")
        self.assertIn("测试斩", names_in(step(emu)))

    def test_chinese_game_shows_chinese_names(self):
        emu = plugin(NAMED, language=b"zh-Hans")
        emu.strike(123, key=SLASH)
        self.assertEqual(names_in(step(emu)), ["测试斩"])

    def test_live_popup_follows_a_language_switch(self):
        emu = plugin(NAMED, language=b"zh-Hans")
        emu.strike(123, key=SLASH)
        self.assertEqual(names_in(step(emu)), ["测试斩"])
        click(emu, LANG_EN)
        self.assertEqual(names_in(step(emu)), ["Test Slash"])
        click(emu, LANG_GAME)
        self.assertEqual(names_in(step(emu)), ["测试斩"])

    def test_forced_chinese_on_an_english_game(self):
        emu = plugin(NAMED)
        emu.strike(123, key=SLASH)
        self.assertEqual(names_in(step(emu)), ["测试斩"])  # 英文游戏默认也显示中文招式名
        click(emu, LANG_GAME)
        self.assertEqual(names_in(step(emu)), ["Test Slash"])
        click(emu, LANG_ZH)
        self.assertEqual(names_in(step(emu)), ["测试斩"])

    def test_name_filter(self):
        emu = plugin(NAMED)
        emu.strike(100, key=SLASH)  # signature
        emu.strike(200, key=THRUST)  # plain
        self.assertEqual(sorted(names_in(step(emu))), ["测试斩", "测试突"])  # 默认: 全部
        for label, expected in ((NAMES_SIGNATURE, ["测试斩"]), (NAMES_OFF, []),
                                (NAMES_ALL, ["测试斩", "测试突"])):
            with self.subTest(label=label):
                click(emu, label)
                draws = step(emu)
                self.assertEqual(sorted(names_in(draws)), expected)
                self.assertEqual(sorted(text for text in texts(draws) if text[0].isdigit()), ["100", "200"])

    def test_only_hunter_attacks_get_a_name(self):
        emu = plugin(NAMED)
        emu.strike(100, key=SLASH, owner=emu.alloc(0x40))  # 不在玩家表里
        emu.strike(200, key=SLASH, owner=emu.players[3])  # 队友: 有名字, 字小一号
        emu.strike(300, key=SLASH, owner_kind=2, owner=emu.players[0])  # 自己射出的弹/箭
        draws = step(emu)
        self.assertEqual(sorted(texts(draws)), ["100", "200", "300", "测试斩", "测试斩"])
        self.assertEqual(sorted(draw["px"] for draw in bodies(draws) if draw["text"] == "测试斩"), [19.0, 24.0])

    def test_unknown_roster_falls_back_to_the_attacker_kind(self):
        emu = plugin(NAMED)
        emu.put32(fe.MAIN + fe.PLAYER_MANAGER, 0)  # 不在任务里, 或者偏移失效
        click(emu, OTHERS, False)  # 分不清是谁打的: 一律当成自己的, 宁可多显示
        emu.strike(100, key=SLASH, owner_kind=0, owner=0x1234)
        emu.strike(200, key=SLASH, owner_kind=1)  # 怪物
        emu.strike(300, key=SLASH, owner_kind=2, shot_kind=0)  # 猎人的发射物
        emu.strike(400, key=SLASH, owner_kind=2, shot_kind=1)
        self.assertEqual(sorted(texts(step(emu))), ["100", "200", "300", "400", "测试斩", "测试斩"])

    def test_runtime_table_rules(self):
        rows = table(
            "# 注释",
            "nothex\tplain\tBad\t坏",
            f"{SLASH_KEY:016X}\tplain\tFirst\t第一",
            f"{SLASH_KEY:016x}\tsignature\tSecond\t",  # 同一个键: 后面的行生效; 小写十六进制也认
            f"{THRUST_KEY:016X}\t\t\t只有中文",  # 只写了中文: 两种语言都显示它
            "",
        )
        emu = plugin({TABLE: b"\xef\xbb\xbf" + rows})
        emu.strike(100, key=SLASH)
        emu.strike(200, key=THRUST)
        self.assertEqual(sorted(names_in(step(emu))), ["Second", "只有中文"])
        self.assertTrue(any("move_names.tsv sets 2" in text for text in menu_texts(emu)))

    def test_bad_runtime_tables_are_ignored(self):
        big = table(f"{SLASH_KEY:016X}\tplain\tBig\t大") + b"#" * (512 * 1024)
        for data, why in ((b"\xff\xfe\x00bad", "not UTF-8"), (table(), "no rows"), (big, "over 512 KB")):
            with self.subTest(why=why):
                emu = plugin({TABLE: data})
                emu.strike(100, key=SLASH)
                self.assertEqual(texts(step(emu)), ["100"])
                self.assertTrue(any("move_names.tsv ignored" in text for text in menu_texts(emu)))
                self.assertTrue(logs(emu, "[dmgtext] move_names.tsv ignored"))

    def test_no_runtime_table(self):
        emu = plugin()
        self.assertIn(f"Names: {len(moves.load_source())} built in", menu_texts(emu))
        self.assertTrue(logs(emu, "[dmgtext] no move_names.tsv"))

    def test_user_names_batch_alias_rules(self):
        # 两个不同 key 共享同一招式名 "Test Slash / 测试斩", 外加一个仅有英文名的招式 "Only En"
        base = table(
            f"{SLASH_KEY:016X}\tsignature\tTest Slash\t测试斩",
            f"{THIRD_KEY:016X}\tsignature\tTest Slash\t测试斩",
            f"{THRUST_KEY:016X}\tplain\tOnly En\t",
        )
        # 1. `@原中文名 = 新中文名` 一行同时改掉 SLASH 和 THIRD 两个 key, `@英文(不区分大小写) = 中文` 可给无中文招式补中文
        user = (
            "# 个人改名\n"
            "@测试斩 = 初版斩\n"
            "@测试斩 = 终极斩\n"          # 同目标后写覆盖先写
            "@only en = 补全中文\n"       # 英文大小写不敏感匹配, 右侧非 ASCII -> 改中文
            "@Test Slash = T-Slash\n"     # 两侧全 ASCII -> 改英文, 不影响中文
        ).encode("utf-8")
        emu = plugin({TABLE: base, USER_TABLE: user}, language=b"zh-Hans")
        # SLASH 与 THIRD 映射为同一招式名且落在相距足够远的两处打点: 验证批量改名同时不跨目标误折名
        emu.strike(101, pos=(-3.0, 0.0, 10.0), key=SLASH)
        emu.strike(102, pos=(3.0, 0.0, 10.0), key=THIRD)
        emu.strike(103, pos=(0.0, 0.0, 10.0), key=THRUST)
        self.assertEqual(sorted(names_in(step(emu))), ["终极斩", "终极斩", "补全中文"])
        click(emu, LANG_EN)
        self.assertEqual(sorted(names_in(step(emu))), ["Only En", "T-Slash", "T-Slash"])
        self.assertIn(f"Names: {len(moves.load_source())} built in, move_names.tsv sets 3, user_names.tsv sets 4",
                      menu_texts(emu))
        self.assertTrue(logs(emu, "[dmgtext] user_names.tsv applies 4 rules"))

        # 2. `@原中文名 = ASCII缩写` 改中文显示; `@原名 = EN | ZH` 与 `@原名<TAB>EN<TAB>ZH` 同时改双语
        user2 = (
            "@测试斩 = SAED\n"
            "@Only En\tOE\t简写突\n"
        ).encode("utf-8")
        emu2 = plugin({TABLE: base, USER_TABLE: user2}, language=b"zh-Hans")
        emu2.strike(101, key=SLASH)
        emu2.strike(102, key=THRUST)
        self.assertEqual(sorted(names_in(step(emu2))), ["SAED", "简写突"])
        click(emu2, LANG_EN)
        self.assertEqual(sorted(names_in(step(emu2))), ["OE", "Test Slash"])

    def test_user_names_exact_key_priority_and_new_key(self):
        # 精确 16 位 key 优先级高于 `@原名`, 即使 `@原名` 写在后面; 新增未知 key 默认归为特色招式(仅特色模式可见)
        base = table(
            f"{SLASH_KEY:016X}\tsignature\tTest Slash\t测试斩",
            f"{THRUST_KEY:016X}\tsignature\tTest Slash\t测试斩",
        )
        user = (
            f"{SLASH_KEY:016X} = Exact EN | 专属斩\n"
            "@测试斩 = 批量斩\n"
            f"{THIRD_KEY:016X} = 新增秘技\n"
        ).encode("utf-8")
        emu = plugin({TABLE: base, USER_TABLE: user}, language=b"zh-Hans")
        click(emu, NAMES_SIGNATURE)
        emu.strike(101, key=SLASH)
        emu.strike(102, key=THRUST)
        emu.strike(103, key=THIRD)
        self.assertEqual(sorted(names_in(step(emu))), ["专属斩", "批量斩", "新增秘技"])
        click(emu, LANG_EN)
        self.assertEqual(sorted(names_in(step(emu))), ["Exact EN", "Test Slash", "新增秘技"])

    def test_user_names_comment_only_and_invalid_files(self):
        # 1. 纯注释/空文件(如刚复制 user_names.example.tsv 还没取消注释): 正常识别为 0 条, 不报文件无效
        emu = plugin({**NAMED, USER_TABLE: b"# only comments\n; another\n\n"}, language=b"zh-Hans")
        emu.strike(100, key=SLASH)
        self.assertEqual(names_in(step(emu)), ["测试斩"])
        self.assertIn(f"Names: {len(moves.load_source())} built in, move_names.tsv sets 2, user_names.tsv sets 0",
                      menu_texts(emu))

        # 2. 非法 UTF-8 / 超 512 KB / 写了非注释内容但零有效规则(例如忘了 @ 或非 16 位十六进制): 忽略且不影响默认表
        big = b"@Test Slash = Big\n" + b"#" * (512 * 1024)
        for data, why in ((b"\xff\xfe\x00bad", "not UTF-8"), (b"Fade = missing at\n", "no valid rule"),
                          (big, "over 512 KB")):
            with self.subTest(why=why):
                emu = plugin({**NAMED, USER_TABLE: data}, language=b"zh-Hans")
                emu.strike(100, key=SLASH)
                self.assertEqual(names_in(step(emu)), ["测试斩"])
                self.assertTrue(any("user_names.tsv ignored (bad file)" in text for text in menu_texts(emu)))
                self.assertTrue(logs(emu, "[dmgtext] user_names.tsv ignored"))

    def test_load_default_and_custom_names_updates_live_popups_and_persists(self):
        emu = plugin({**NAMED, MENU_FONT: b"font", USER_TABLE: b"@\xe6\xb5\x8b\xe8\xaf\x95\xe6\x96\xa9 = \xe6\x97\xa7\xe5\x90\x8d\n"},
                     language=b"zh-Hans")
        emu.strike(123, key=SLASH)
        emu.measures.clear()
        self.assertEqual(names_in(step(emu)), ["旧名"])
        self.assertEqual(len(emu.measures), 2)
        emu.measures.clear()
        self.assertEqual(names_in(step(emu)), ["旧名"])
        self.assertEqual(emu.measures, [])  # 宽度缓存生效
        self.assertTrue(any("user_names.tsv 生效 1 条" in text for text in menu_texts(emu)))

        # 1. 点击「加载默认名称表」: 活飘字立刻切回默认名并重测一次宽度, 显示即时反馈提示 + 状态仅默认名称表, 并持久化到存档
        click(emu, "custom_damage_text_load_default_names")
        emu.measures.clear()
        self.assertEqual(names_in(step(emu)), ["测试斩"])
        self.assertEqual(len(emu.measures), 2)
        emu.measures.clear()
        self.assertEqual(names_in(step(emu)), ["测试斩"])
        self.assertEqual(emu.measures, [])
        texts_now = menu_texts(emu)
        self.assertTrue(any("已加载默认名称表（内置 " in text and "move_names.tsv 覆盖 2 条）" in text for text in texts_now), texts_now)
        self.assertTrue(any("仅默认名称表" in text for text in texts_now))
        self.assertFalse(any("user_names.tsv" in text for text in texts_now))
        settle(emu, 2)
        self.assertIn("name_source = default", emu.files[INI].decode("utf-8"))

        # 2. 带保存配置重启: 即使盘上有 user_names.tsv 也保持默认名称表; 恢复默认(二次确认)后切回自定义模式
        reloaded = plugin({**NAMED, USER_TABLE: emu.files[USER_TABLE], INI: emu.files[INI]}, language=b"zh-Hans")
        reloaded.strike(123, key=SLASH)
        self.assertEqual(names_in(step(reloaded)), ["测试斩"])
        self.assertTrue(any("default names only" in text for text in menu_texts(reloaded)))
        click(reloaded, RESET)
        click(reloaded, RESET_CONFIRM)
        self.assertEqual(names_in(step(reloaded)), ["旧名"])
        self.assertTrue(any("user_names.tsv sets 1" in text for text in menu_texts(reloaded)))

        # 3. 运行中修改 user_names.tsv 并点击「加载自定义名称表」: 活飘字立即热更新、显示即时反馈并持久化 custom
        emu.strike(234, key=SLASH)
        step(emu)
        emu.files[USER_TABLE] = "@测试斩 = 超级大解斩\n@测试突 = 新突刺\n".encode("utf-8")
        click(emu, "custom_damage_text_load_custom_names")
        emu.measures.clear()
        self.assertEqual(names_in(step(emu)), ["超级大解斩"])
        self.assertEqual(len(emu.measures), 2)  # generation 递增触发一次重测
        emu.measures.clear()
        self.assertEqual(names_in(step(emu)), ["超级大解斩"])
        self.assertEqual(emu.measures, [])      # 下一帧继续命中缓存
        texts_now = menu_texts(emu)
        self.assertIn("已加载自定义名称表（user_names.tsv 生效 2 条）", texts_now)
        self.assertTrue(any("user_names.tsv 生效 2 条" in text for text in texts_now))
        settle(emu, 2)
        self.assertIn("name_source = custom", emu.files[INI].decode("utf-8"))

        # 4. 删除 user_names.tsv 后再点击「加载自定义名称表」: 立刻退回 move_names.tsv 原名并给出未找到提示, 4 秒后自动消退
        emu.strike(345, key=SLASH)
        step(emu)
        del emu.files[USER_TABLE]
        click(emu, "custom_damage_text_load_custom_names")
        self.assertEqual(names_in(step(emu)), ["测试斩"])
        self.assertIn("未找到 user_names.tsv，已使用默认名称表。", menu_texts(emu))
        emu.advance(4.1)
        self.assertNotIn("未找到 user_names.tsv，已使用默认名称表。", menu_texts(emu))
        self.assertFalse(any("user_names.tsv" in text for text in menu_texts(emu)))

        # 5. 写入非法 UTF-8 后点击「加载自定义名称表」: 给出文件无效提示
        emu.files[USER_TABLE] = b"\xff\xfe\x00bad"
        click(emu, "custom_damage_text_load_custom_names")
        self.assertIn("user_names.tsv 无效（请检查 UTF-8 编码），已回退默认表。", menu_texts(emu))

    def test_release_ships_user_names_and_guide(self):
        dmgtext_dir = ROOT / "release/Custom-Damage-Text/romfs/nativeNX/dmgtext"
        user_file = dmgtext_dir / "user_names.tsv"
        guide = ROOT / "release/Custom-Damage-Text/MOVE-NAMES.md"
        self.assertTrue(user_file.is_file())
        self.assertFalse((dmgtext_dir / "user_names.example.tsv").exists())
        self.assertTrue(guide.is_file())
        # 发布包自带的 user_names.tsv 全为注释行, 直接加载不报错(识别为 0 条有效规则)
        emu = plugin({**NAMED, USER_TABLE: user_file.read_bytes()}, language=b"zh-Hans")
        self.assertIn(f"Names: {len(moves.load_source())} built in, move_names.tsv sets 2, user_names.tsv sets 0",
                      menu_texts(emu))


@unittest.skipUnless(actions.HDP_DIR.is_dir(), "缺 extracted/ 里的判定框表(pl_weXX_hitdata), 设置 MHGU_EXTRACTED")
class BuiltInNames(unittest.TestCase):
    """内置表的名字: 用游戏判定框记录造出真实的命中对象(太刀 Step Slash / 踏步纵斩, 普通攻击)。"""

    @classmethod
    def setUpClass(cls):
        data = (actions.HDP_DIR / "pl_we07_hitdata.rHitDataPlayer").read_bytes()
        cls.record = data[16 + 56:16 + 56 * 2]
        cls.fields = {offset: int.from_bytes(blob, "little") for offset, blob in actions.object_slots(cls.record)}
        cls.key = moves.move_key(cls.fields)

    def test_the_plugin_and_the_generator_compute_the_same_key(self):
        self.assertEqual(self.key, actions.key_of(self.record))

    def test_draw_slash(self):
        emu_default = plugin(language=b"en-US")
        emu_default.strike(321, key=self.fields)
        self.assertEqual(names_in(step(emu_default)), ["踏步纵斩"])  # 英文系统默认也显示中文
        for language, name in ((b"en-US", "Step Slash"), (b"zh-Hans", "踏步纵斩")):
            with self.subTest(language=language):
                emu = plugin(language=language)
                click(emu, LANG_GAME)
                hit = emu.hit_object(key=self.fields)
                for offset in (0x14, 0x1A, 0x1C, 0x1D, 0x1E, 0x1F, 0x4C, 0x55, 0x56, 0x9E):
                    emu.write(hit + offset, b"\xc3")  # 游戏运行时会填的字节不影响名字
                emu.strike(321, hit=hit)
                self.assertEqual(names_in(step(emu)), [name])

    def test_runtime_row_overrides_only_the_fields_it_sets(self):
        emu = plugin({TABLE: table(f"{self.key:016X}\t\t\t自定义踏步斩")}, language=b"zh-Hans")
        emu.strike(321, key=self.fields)
        self.assertEqual(names_in(step(emu)), ["自定义踏步斩"])
        click(emu, LANG_EN)
        self.assertEqual(names_in(step(emu)), ["Step Slash"])  # en 为空: 沿用内置值


# ---------------------------------------------------------------- 字体与字号


class Fonts(unittest.TestCase):
    def test_missing_name_font_uses_the_forge_font_in_english(self):
        emu = plugin({**NAMED, NUMBER_FONT: b"font"}, fonts=False, language=b"zh-Hans")
        emu.strike(123, key=SLASH)
        draws = step(emu)
        self.assertEqual(body(draws, "Test Slash")["font"], "forge")  # Forge 字体只有拉丁字形
        self.assertEqual(body(draws, "123")["font"], "dmgtext-num.ttf")
        self.assertIn("Font dmgtext-name.ttf missing: using the Forge font, names in English only", menu_texts(emu))
        self.assertEqual(emu.fonts_requested, [NUMBER_FONT, MENU_FONT])

    def test_missing_number_font_uses_the_name_font(self):
        emu = plugin({**NAMED, NAME_FONT: b"font"}, fonts=False, language=b"zh-Hans")
        emu.strike(123, key=SLASH)
        draws = step(emu)
        self.assertEqual(body(draws, "测试斩")["font"], "dmgtext-name.ttf")
        self.assertEqual(body(draws, "123")["font"], "dmgtext-name.ttf")
        self.assertIn("Font dmgtext-num.ttf missing: numbers use the name font", menu_texts(emu))

    def test_no_fonts_at_all(self):
        emu = plugin(NAMED, fonts=False, language=b"zh-Hans")
        emu.strike(123, key=SLASH)
        draws = step(emu)
        self.assertEqual({draw["font"] for draw in draws}, {"forge"})
        self.assertEqual(names_in(draws), ["Test Slash"])
        self.assertTrue(logs(emu, "[dmgtext] imgui ready, number font missing, name font missing"))


class FontSizes(unittest.TestCase):
    """ImGui 1.92 按整数字号分别光栅化字形: 字号连续变化会每帧烘焙新字形(docs/PERFORMANCE.md)。"""

    def test_sizes_are_whole_and_never_change_during_a_popup(self):
        emu = plugin(NAMED)
        emu.strike(100, key=SLASH)
        emu.strike(200, key=SLASH, affinity=2)
        emu.strike(250, key=SLASH, affinity=2, hitzone=65)
        emu.strike(300, key=SLASH, owner=emu.players[1])
        per_frame = {frozenset(draw["px"] for draw in draws) for draws in life(emu, 100) if draws}
        # 数字 40 / 45(会心) / 48(会心+弱点) / 31(队友);
        # 汉字招式名固定为本机 24 / 队友 19(默认 name_size = 100%, 不随会心/弱点翻倍烘焙图集)。
        self.assertEqual(per_frame, {frozenset({40.0, 45.0, 48.0, 31.0, 24.0, 19.0})})

    def test_text_width_measurement_is_cached_across_frames(self):
        emu = plugin(NAMED)
        emu.strike(123, key=SLASH)
        emu.measures.clear()
        step(emu)
        self.assertEqual(len(emu.measures), 2)  # 首帧测一次数字和一次名字
        emu.measures.clear()
        life(emu, 20)
        self.assertEqual(emu.measures, [])  # 后续 20 帧 0 次 CalcTextSizeA
        # 切换招式名语言后缓存自动失效并重测一次
        click(emu, LANG_EN)
        step(emu)
        self.assertEqual(len(emu.measures), 2)
        emu.measures.clear()
        step(emu)
        self.assertEqual(emu.measures, [])

    def test_size_settings(self):
        emu = plugin(NAMED)
        click(emu, SIZE, 200)
        click(emu, NAME_SIZE, 100)
        emu.strike(100, key=SLASH)
        draws = step(emu)
        self.assertEqual(body(draws, "100")["px"], 80.0)          # 40 * 2.0 * 1.0
        self.assertEqual(body(draws, "测试斩")["px"], 48.0)        # 24 * 2.0 * 1.0
        click(emu, NAME_SIZE, 200)
        draws = step(emu)
        self.assertEqual(body(draws, "测试斩")["px"], 96.0)        # 24 * 2.0 * 2.0

    def test_sizes_follow_the_display_height(self):
        for display, px in (((1280.0, 720.0), 27.0), ((1920.0, 1080.0), 40.0), ((3840.0, 2160.0), 80.0)):
            with self.subTest(display=display):
                emu = plugin(display=display)
                emu.strike(100)
                self.assertEqual(body(step(emu), "100")["px"], px)

    def test_every_stroke_lands_on_a_whole_pixel(self):
        # 分层描边: 0 无(1/1), 1 微阴影(2/2), 2 细(数字5 / 招式名轻一档2), 3 粗(数字9 / 招式名轻一档5)。
        for outline, num_calls, aux_calls in ((0, 1, 1), (1, 2, 2), (2, 5, 2), (3, 9, 5)):
            with self.subTest(outline=outline):
                emu = plugin(NAMED)
                click(emu, OUTLINE[outline])
                click(emu, COLOR_FEEBLE_WEAK, 0x18181C)  # 自定义黑色文字验证浅色描边也落整像素
                emu.strike(100, key=SLASH)
                emu.strike(250, key=SLASH, affinity=2)
                emu.strike(42, key=SLASH, affinity=1, hitzone=65)
                for draws in life(emu, 60)[::7]:
                    for draw in draws:
                        self.assertEqual((draw["x"], draw["y"]), (round(draw["x"]), round(draw["y"])), draw)
                    idx = 0
                    while idx < len(draws):
                        is_num = draws[idx]["text"][0].isdigit()
                        calls = num_calls if is_num else aux_calls
                        stroke = draws[idx:idx + calls]
                        self.assertEqual(len(stroke), calls)
                        main = stroke[-1]
                        self.assertEqual({(draw["text"], draw["px"]) for draw in stroke}, {(main["text"], main["px"])})
                        ink = expected_ink(rgb(main))
                        self.assertTrue(all(rgb(draw) == ink for draw in stroke[:-1]))
                        offsets = {(draw["x"] - main["x"], draw["y"] - main["y"]) for draw in stroke[:-1]}
                        if calls == 2:
                            (dx, dy), = offsets
                            self.assertGreater(dx, 0)
                            self.assertEqual(dx, dy)
                        elif calls > 2:
                            self.assertEqual(offsets, {(-dx, -dy) for dx, dy in offsets})  # 对称
                        idx += calls


# ---------------------------------------------------------------- 队列


class Queue(unittest.TestCase):
    def test_newest_hits_survive_a_wrap(self):
        emu = plugin()
        click(emu, DIAGNOSTIC, True)
        for damage in range(1, 101):  # 一帧之内 100 下, 队列只有 64 槽
            emu.strike(damage)
        shown = texts(step(emu))
        self.assertEqual(sorted(map(int, shown)), list(range(38, 101)))  # 留下最新的 63 条
        self.assertEqual(shown[-1], "100")  # 最新的最后画, 在最上层
        life(emu, 5 * 60 + 5)
        self.assertIn(" lost=37 ", logs(emu, "[dmgtext] stats ")[-1])

    def test_at_most_64_popups(self):
        emu = plugin()
        for damage in range(1, 41):
            emu.strike(damage)
        step(emu)
        for damage in range(41, 81):
            emu.strike(damage)
        self.assertEqual(sorted(map(int, texts(step(emu)))), list(range(17, 81)))  # 最旧的被顶掉


# ---------------------------------------------------------------- 诊断日志


class Diagnostics(unittest.TestCase):
    def test_hit_line_round_trips_the_key(self):
        emu = plugin(NAMED, language=b"zh-Hans")
        click(emu, DIAGNOSTIC, True)
        emu.strike(123, key=SLASH, affinity=2, hitzone=0.65)
        step(emu)
        (line,) = logs(emu, "[dmgtext] hit ")
        self.assertIn(f" key={SLASH_KEY:016X} ", line)
        self.assertEqual(moves.move_key(moves.parse_fields(line)), SLASH_KEY)  # 抄日志就能算回键
        for part in ("dmg=123 ", " from=local ", " affinity=2 ", " zone=65 ", ' en="Test Slash"', ' zh="测试斩"'):
            self.assertIn(part, line)

    def test_hit_line_has_hit_point_and_target(self):
        emu = plugin()
        click(emu, DIAGNOSTIC, True)
        target = emu.enemy()
        emu.strike(123, target=target, pos=(4.0, 5.0, 6.0))
        step(emu)
        (line,) = logs(emu, "[dmgtext] hit ")
        self.assertIn(f" pos=1 at=4.00,5.00,6.00 target={target:08x} key=", line)

    def test_missing_hit_point_shows_a_dash(self):
        emu = plugin()
        click(emu, DIAGNOSTIC, True)
        emu.strike(100, pos=None)
        step(emu)
        (line,) = logs(emu, "[dmgtext] hit ")
        self.assertIn(" pos=0 at=- target=", line)

    def test_garbage_floats_print_as_hex(self):
        emu = plugin()
        click(emu, DIAGNOSTIC, True)
        emu.strike(100, pos=(float("nan"), 1.0e9, 0.0))
        step(emu)
        (line,) = logs(emu, "[dmgtext] hit ")
        self.assertIn(" at=#7FC00000,#4E6E6B28,0.00 ", line)

    def test_frame_and_time_follow_the_damage(self):
        # frame= / t= 紧跟 dmg=: 行尾被 Forge 的 512 字节缓冲区截掉时也还在。
        emu = plugin()
        click(emu, DIAGNOSTIC, True)
        emu.strike(100)
        step(emu)
        emu.strike(200)
        step(emu)
        first, second = logs(emu, "[dmgtext] hit ")
        frames = []
        for line in (first, second):
            match = re.search(r"\] hit dmg=\d+ frame=(\d+) t=(\d+) raw=", line)
            self.assertIsNotNone(match, line)
            frames.append(int(match.group(1)))
        self.assertGreater(frames[1], frames[0])

    def test_diagnostics_add_no_memory_queries(self):
        emu = plugin()
        step(emu)
        emu.queries.clear()
        emu.strike(100)
        baseline = len(emu.queries)
        click(emu, DIAGNOSTIC, True)
        step(emu)
        emu.queries.clear()
        emu.strike(100)
        self.assertEqual(len(emu.queries), baseline)

    def test_at_most_eight_lines_per_frame(self):
        emu = plugin()
        click(emu, DIAGNOSTIC, True)
        for damage in range(1, 11):
            emu.strike(damage)
        step(emu)
        self.assertEqual(len(logs(emu, "[dmgtext] hit ")), 8)
        life(emu, 5 * 60 + 5)
        self.assertTrue(logs(emu, "[dmgtext] stats ")[-1].endswith(" unlogged=2"))

    def test_stats_every_five_seconds(self):
        emu = plugin()
        click(emu, DIAGNOSTIC, True)
        emu.strike(100, pos=None)
        life(emu, 11 * 60)
        stats = logs(emu, "[dmgtext] stats ")
        self.assertEqual(len(stats), 2)
        self.assertIn("camera=main rect=0,0,1280,720 ", stats[0])
        self.assertIn(" unplaced=1 ", stats[0])

    def test_quiet_when_off(self):
        emu = plugin()
        emu.strike(100)
        emu.swing(key=SLASH, mv=26, seq=1)
        life(emu, 6 * 60)
        self.assertEqual(logs(emu, "[dmgtext] hit "), [])
        self.assertEqual(logs(emu, "[dmgtext] swing "), [])
        self.assertEqual(logs(emu, "[dmgtext] user_names.tsv: "), [])
        self.assertEqual(logs(emu, "[dmgtext] move_names.tsv: "), [])
        self.assertEqual(logs(emu, "[dmgtext] stats "), [])


# ---------------------------------------------------------------- 相机


ORTHO = [0.01, 0, 0, 0, 0, 0.01, 0, 0, 0, 0, 0.001, 0, 0, 0, 0, 1]


class Camera(unittest.TestCase):
    def test_main_camera_beats_the_fallback(self):
        emu = plugin()
        emu.strike(100)
        main = fe.translation()
        for _ in range(2):
            emu.submit_camera(main)
            emu.submit_camera(fe.translation(x=3.0), viewport=emu.other_viewport)
            draws = emu.frame()
        number = body(draws, "100")
        x, _y = fe.project(main, fe.perspective(), (0.0, 0.0, 10.0), emu.display)
        self.assertAlmostEqual(number["x"] + fe.text_width("100", number["px"]) / 2,
                               x, delta=1.0)

    def test_fallback_camera_when_the_main_one_is_missing(self):
        emu = plugin()
        click(emu, DIAGNOSTIC, True)
        view = fe.translation(x=1.0)
        emu.strike(100)
        for _ in range(2):
            emu.submit_camera(view, viewport=emu.other_viewport, rect=(0, 0, 1920, 1080))
            draws = emu.frame()
        number = body(draws, "100")
        x, _y = emu.expected((0.0, 0.0, 10.0))
        self.assertAlmostEqual(number["x"] + fe.text_width("100", number["px"]) / 2,
                               x, delta=1.0)
        for _ in range(5 * 60 + 5):
            emu.submit_camera(view, viewport=emu.other_viewport, rect=(0, 0, 1920, 1080))
            emu.frame()
        self.assertIn("camera=fallback ", logs(emu, "[dmgtext] stats ")[-1])

    def test_shadow_maps_ui_and_offset_viewports_are_not_a_fallback(self):
        cases = {
            "square shadow map": {"rect": (0, 0, 1024, 1024)},
            "offset": {"rect": (100, 0, 1380, 720)},
            "too small": {"rect": (0, 0, 320, 180)},
            "orthographic": {"rect": (0, 0, 1920, 1080), "proj": ORTHO},
        }
        for why, kwargs in cases.items():
            with self.subTest(why=why):
                emu = plugin()
                emu.strike(100)
                for _ in range(2):
                    emu.submit_camera(viewport=emu.other_viewport, **kwargs)
                    draws = emu.frame()
                self.assertEqual(draws, [])

    def test_submits_outside_the_view_render_are_ignored(self):
        emu = plugin()
        emu.strike(100)
        for _ in range(3):
            emu.submit_camera(outside=True)
            draws = emu.frame()
        self.assertEqual(draws, [])

    def test_ultrawide_and_16_10_fallbacks_are_accepted(self):
        for rect in ((0, 0, 2560, 1080), (0, 0, 1280, 800)):
            with self.subTest(rect=rect):
                emu = plugin()
                emu.strike(100)
                for _ in range(2):
                    emu.submit_camera(viewport=emu.other_viewport, rect=rect)
                    draws = emu.frame()
                self.assertEqual(texts(draws), ["100"])

    def test_a_stale_camera_stops_drawing(self):
        emu = plugin()
        emu.submit_camera()
        emu.strike(100)
        self.assertEqual([len(bodies(emu.frame())) for _ in range(6)], [1, 1, 1, 0, 0, 0])


# ---------------------------------------------------------------- hook 的 ABI


class Hooks(unittest.TestCase):
    def test_the_harness_recognises_vfp_instructions(self):
        # 防止下面的断言因为识别不出浮点指令而空过。
        for word in (0xED2D8B02, 0xEEB00A40, 0xEE070A10, 0xF2000D00, 0xF4200A0F):  # vpush/vmov/vmov/vadd/vld1
            self.assertTrue(fe.is_fp_instruction(word), hex(word))
        for word in (0xE92D41F0, 0xE59F0010, 0xE12FFF1E, 0xEF000006):  # push/ldr/bx lr/svc 6
            self.assertFalse(fe.is_fp_instruction(word), hex(word))

    def test_detours_never_touch_vfp_registers(self):
        # 游戏 hard-float、插件 soft-float: 相机提交的第 5 个参数在 s0, detour 只能用整数指令,
        # 调原函数前、返回时 d0–d15 都要原样(AGENTS.md §3.4)。
        emu = plugin(NAMED, language=b"zh-Hans")
        click(emu, DIAGNOSTIC, True)
        click(emu, DEBUG_HUD, True)
        emu.set_player_weapon(emu.players[0], fe.WEAPON_VTABLE_LS)
        emu.set_player_action(emu.players[0], 2, 0x1A)
        emu.swing(key=SLASH, mv=26, seq=1)
        emu.shoot(key=THRUST, mv=12, seq=2)
        emu.submit_camera()
        emu.submit_camera(viewport=emu.other_viewport)
        emu.submit_camera(outside=True)
        emu.strike(100, key=SLASH)
        emu.strike(200, affinity=2, hitzone=65)
        emu.strike(300, owner_kind=2, shot_kind=0, hit_flags=fe.HIT_FLAG_SHOT)
        emu.strike(320, hit_flags=fe.HIT_FLAG_KINSECT, kinsect_cut=True, hitzone=(50, 20, 10))
        emu.strike(340, hit_flags=fe.HIT_FLAG_SPECIAL_MELEE, hitzone=(20, 50, 10))
        emu.strike(360, uses_hitzone=False)
        emu.strike(380, part=8)
        emu.strike(400, pos=None, hitzone=None)
        emu.strike(500, other_target=True)
        emu.strike(600, returned=10000, mode=2)
        emu.strike(97, key=SLASH, phys_raw=85, elem_raw=12, elem_type=fe.DMG_TYPE_ELEM_MIN)
        emu.poison_tick(24)
        emu.blast_proc(120, part=2, before_part_dmg=30)
        # 覆盖 7 个新增技能/斩味/磨刀 hook, 逐条校验零 VFP/NEON 指令与零 d0-d15 污染
        emu.ensure_player_equip(weapon_type=11)  # Dual Blades
        emu.set_player_sharpness(120, 200)
        emu.set_player_skill(fe.SKILL_AMMO_SAVER, True)
        emu.set_player_skill(fe.SKILL_RAZOR_SHARP, True)
        emu.set_player_skill(fe.SKILL_BLADESCALE_HONE, True)
        emu.ammo_consume(0x65, -1, rng=5)
        emu.ammo_consume(0x65, -1, rng=50)
        emu.db_hit_sharpness(40, db_saves=True)
        emu.db_hit_sharpness(40, db_saves=False, rs_rng_saves=True)
        emu.sharpness_change(-4)
        emu.challenge_sheath(5)
        emu.roll_sharpen(5)
        emu.abs_readiness(10)
        emu.whetstone_act(fe.ITEM_ALCHEMY_WHETSTONE, 100)
        emu.valor_db_sharpen(20)
        emu.put32(fe.MAIN + fe.PLAYER_MANAGER, 0)
        emu.strike(700)
        life(emu, 10)
        self.assertGreater(len(emu.original_calls), 35)
        self.assertEqual(emu.fp_instructions, [])
        self.assertEqual(emu.fp_clobbers, [])

    def test_originals_get_the_arguments_unchanged(self):
        emu = plugin()
        emu.original_calls.clear()
        hit = emu.strike(100)
        calls = collections.defaultdict(list)
        for offset, args in emu.original_calls:
            calls[offset].append(args)
        self.assertEqual({offset: len(args) for offset, args in calls.items()},
                         {fe.HIT_DISPATCH: 1, fe.AFFINITY: 1, fe.PART_DAMAGE: 1})
        dispatch = calls[fe.HIT_DISPATCH][0]
        self.assertEqual(dispatch[:3], [0x111, hit, emu.default_target])
        self.assertEqual(dispatch[4:8], [0x51, 0x52, 0x53, 0x54])  # 4 个栈参数
        aff = calls[fe.AFFINITY][0]
        self.assertEqual(aff[:3], [0, hit, emu.default_target])
        self.assertEqual(aff[4], emu.players[0])  # 第 5 个参数 = attacker
        self.assertEqual(calls[fe.PART_DAMAGE][0][:4], [emu.default_target, 2, 100, 0])

        emu.original_calls.clear()
        view = fe.translation(x=0.25)
        emu.submit_camera(view, rect=(0, 0, 1920, 1080))
        calls = dict(emu.original_calls)
        self.assertEqual(calls[fe.VIEW_RENDER][:4], [emu.main_viewport, 0x222, 0, 0])
        ctx, view_at, proj_at, rect_at = calls[fe.CAMERA_SUBMIT][:4]
        self.assertEqual(ctx, 0x222)
        self.assertEqual(emu.read(view_at, 64), struct.pack("<16f", *view))
        self.assertEqual(emu.read(proj_at, 64), struct.pack("<16f", *fe.perspective()))
        self.assertEqual(emu.read(rect_at, 16), struct.pack("<4I", 0, 0, 1920, 1080))

        emu.original_calls.clear()
        swing_hit = emu.swing(key=SLASH)
        emu.shoot(key=THRUST, slot_idx=1)
        prowler_hit = emu.prowler_swing(key=SLASH)
        calls = dict(emu.original_calls)
        self.assertEqual(calls[fe.PLAYER_HIT_APPLY][:4], [emu.players[0], emu.players[0], emu.players[0], 0])
        self.assertEqual(calls[fe.PLAYER_HIT_APPLY][4:8], [swing_hit, 1, 0, 0xC001])  # 4 个栈参数
        self.assertEqual(calls[fe.SHELL_HIT_SETUP][1:4], [1, 0, 0])
        self.assertEqual(calls[fe.SHELL_HIT_SETUP][4:7], [0xA1, 0xA2, 0xA3])  # 3 个栈参数
        self.assertEqual(calls[fe.PROWLER_HIT_APPLY][:5], [emu.players[0], prowler_hit, 0, 0x11, 0x22])  # 1 个栈参数

    def test_return_values_pass_through(self):
        emu = plugin()
        for offset, args, value in ((fe.HIT_DISPATCH, (0, emu.hit_object(), emu.default_target, 0x10, 0, 0, 0, 0), 0x1234),
                                    (fe.AFFINITY, (0, 0, 0, 0, 0, 0), 7),
                                    (fe.PART_DAMAGE, (1, 2, 3, 0), 0xFFFF_FF9C),
                                    (fe.VIEW_RENDER, (0, 0, 0, 0), 9),
                                    (fe.CAMERA_SUBMIT, (0, 0, 0, 0), 5),
                                    (fe.PLAYER_HIT_APPLY, (0, 0, 0, 0, 0, 0, 0, 0), 11),
                                    (fe.SHELL_HIT_SETUP, (0, 0, 0, 0, 0, 0, 0), 13),
                                    (fe.PROWLER_HIT_APPLY, (0, 0, 0, 0, 0), 17),
                                    (fe.TYPE_DAMAGE, (0, 0, 0, 0, 0, 0), 19),
                                    (fe.POISON_UPDATE, (0,), 23),
                                    (fe.BLAST_PROC, (0,), 29),
                                    (fe.AMMO_CONSUME, (0, 0, 0), 31),
                                    (fe.SHARPNESS_CHANGE, (0, 0, 0), 37),
                                    (fe.CHALLENGE_SHEATH, (0,), 41),
                                    (fe.ROLL_SHARPEN, (0, 0), 43),
                                    (fe.ABS_READINESS, (0,), 47),
                                    (fe.WHETSTONE_ACT, (0,), 53),
                                    (fe.VALOR_DB_SHARPEN, (0,), 59)):
            with self.subTest(hook=f"main+{offset:#x}"):
                emu.originals[offset] = lambda _e, _args, value=value: value
                self.assertEqual(emu.call_hook(offset, *args), value)

    def test_a_hit_costs_bounded_memory_queries(self):
        # 近战完整肉质路径(合并肉质表与 HP/怒态状态段查询): <= 10 次;
        # 固定伤害不查肉质表, 仅需 6 个独立指针(hit / target / enemy_param / roster / local / pos) <= 6 次。
        emu = plugin()
        emu.queries.clear()
        emu.strike(100)
        self.assertLessEqual(len(emu.queries), 10)
        emu.queries.clear()
        emu.strike(100, uses_hitzone=False)
        self.assertLessEqual(len(emu.queries), 6)


# ---------------------------------------------------------------- 时钟


class Clock(unittest.TestCase):
    @staticmethod
    def visible_seconds(fps: int) -> float:
        emu = plugin()
        emu.strike(100)
        return sum(1 for _ in range(int(2.2 * fps)) if bodies(step(emu, 1 / fps))) / fps

    def test_duration_is_frame_rate_independent(self):
        for fps in (30, 60, 144, 240):
            with self.subTest(fps=fps):
                self.assertAlmostEqual(self.visible_seconds(fps), 1.1, delta=1.5 / fps + 0.002)

    def test_pause_and_invalid_frames_hold_the_animation(self):
        emu = plugin()
        emu.strike(100)
        life(emu, 10)
        held = [body(step(emu, delta), "100") for delta in (0.0, 0.0, float("nan"), -1.0, float("-inf"))]
        self.assertEqual({(draw["y"], draw["color"]) for draw in held}, {(held[0]["y"], held[0]["color"])})
        self.assertLess(body(life(emu, 4)[-1], "100")["y"], held[0]["y"])

    def test_a_long_frame_counts_at_most_250_ms(self):
        emu = plugin()
        emu.strike(100)
        self.assertEqual([bool(bodies(step(emu, 5.0))) for _ in range(5)], [True] * 4 + [False])


# ---------------------------------------------------------------- 语言


class Language(unittest.TestCase):
    def test_game_language_detection(self):
        cases = [
            (b"zh-Hans", "Names shown in Chinese (game language: zh-Hans)"),
            (b"zh-Hant", "Names shown in Chinese (game language: zh-Hant)"),
            (b"en-US", "Names shown in English (game language: en-US)"),
            (b"ja", "Names shown in English (game language: ja)"),
            (None, "Names shown in English (game language unknown)"),  # GOT 槽还没解析
            (b"\x0f", "Names shown in English (game language unknown)"),  # 返回值不像语言码
            (b"Zh-Hans", "Names shown in English (game language unknown)"),
        ]
        for code, line in cases:
            with self.subTest(code=code):
                emu = plugin(language=code)
                self.assertIn("Names shown in Chinese (forced)", menu_texts(emu))
                click(emu, LANG_GAME)
                self.assertIn(line, menu_texts(emu))
                self.assertEqual(bool(logs(emu, "[dmgtext] game language unavailable")), "unknown" in line)

    def test_forced_language_is_marked(self):
        emu = plugin(language=b"zh-Hans")
        click(emu, LANG_EN)
        self.assertIn("Names shown in English (forced)", menu_texts(emu))


# ---------------------------------------------------------------- 配置持久化


DEFAULTS = {
    SIZE: 100, NUMBER_SIZE: 100, NAME_SIZE: 100, DURATION: 1100, RISE: 36, OPACITY: 95,
    FADE_IN: 1, FADE_IN_MS: 50, FADE_OUT: 1, FADE_OUT_MS: 300,
    ENABLED: 1, FOLD_BURST_NAMES: 1, OTHERS: 1, SPLIT_ELEM: 0, DIAGNOSTIC: 0, DEBUG_HUD: 0,
    STATS_HUD: 0, STATS_OTHERS: 0,
    NAMES_GROUP: "All moves", BURST_MODE_GROUP: "Compact",
    LANG_GROUP: "Chinese", LAYOUT_GROUP: "Stacked",
    OUTLINE_GROUP: "Shadow", MENU_CHINESE: 1,
    SHOW_NAME: 1, COLOR_NAME: 0xE2E4E8,
    COLOR_CRIT_WEAK: 0xFF6D1A, COLOR_WEAK: 0xFFD000, COLOR_FEEBLE_WEAK: 0x9A5BFF,
    COLOR_CRIT: 0xFF3B7F, COLOR_NORMAL: 0xF7F9FC, COLOR_FEEBLE: 0x3888E8,
    SHOW_CRIT_WEAK: 1, SHOW_WEAK: 1, SHOW_FEEBLE_WEAK: 1,
    SHOW_CRIT: 1, SHOW_NORMAL: 1, SHOW_FEEBLE: 1,
}


class Config(unittest.TestCase):
    def assertSettings(self, emu, expected):
        actual = settings(emu)
        self.assertEqual({key: actual.get(key) for key in expected}, expected)

    def assertClean(self, emu):
        self.assertEqual(emu.mounts, emu.unmounts)  # 挂载、卸载成对
        self.assertEqual(emu.live_files, set())  # MtFile 没有泄漏

    def test_missing_file_uses_defaults_and_writes_nothing(self):
        emu = plugin()
        settle(emu, 3)
        self.assertNotIn(INI, emu.files)
        self.assertSettings(emu, DEFAULTS)
        # 所有普通滑动条、预设名输入框与 7 项选色条统一采用 12em 紧凑宽度;
        # 同行带复选框的淡入/淡出滑块扣除复选框与间距, 使右边缘与普通 12em 滑块严格齐平
        for label in (SIZE, NUMBER_SIZE, NAME_SIZE, DURATION, RISE, OPACITY, PRESET_NAME,
                      COLOR_NAME, COLOR_CRIT_WEAK, COLOR_WEAK, COLOR_FEEBLE_WEAK,
                      COLOR_CRIT, COLOR_NORMAL, COLOR_FEEBLE):
            self.assertEqual(emu.item_widths.get(label), 12.0 * fe.STYLE_FONT_SIZE, label)
        for label in (FADE_IN_MS, FADE_OUT_MS):
            self.assertAlmostEqual(emu.item_widths.get(label), 10.1 * fe.STYLE_FONT_SIZE, places=3, msg=label)
        widgets = emu.menu()
        # 顶部快捷栏置顶(启用 / 中文菜单 / 测试飘字 / 六连预览在首个分类面板之前), 底部维护栏(恢复默认)在末尾面板之后
        panel_ids = ("sec_basic", "sec_names", "sec_appearance", "sec_colors", "sec_stats", "sec_debug")
        panel_nodes = [w[1] for w in widgets if w[0] == "tree" and any(_id(pid) in w[1] for pid in panel_ids)]
        self.assertEqual(panel_nodes, [
            "Basic & burst" + _id("sec_basic"),
            "Move names & tables" + _id("sec_names"),
            "Style, size & motion" + _id("sec_appearance"),
            "Colors & presets" + _id("sec_colors"),
            "Hunt statistics" + _id("sec_stats"),
            "Debug & diagnostics" + _id("sec_debug"),
        ])
        # 首个面板 Framed|SpanAvailWidth|DefaultOpen (2082), 其余 5 个面板 Framed|SpanAvailWidth (2050)
        self.assertEqual(emu.tree_flags[panel_nodes[0]], 2 | 2048 | 32)
        for node in panel_nodes[1:]:
            self.assertEqual(emu.tree_flags[node], 2 | 2048, node)
        first_panel_idx = next(i for i, w in enumerate(widgets) if w[0] == "tree" and w[1] == panel_nodes[0])
        last_panel_idx = next(i for i, w in enumerate(widgets) if w[0] == "tree" and w[1] == panel_nodes[-1])
        self.assertLess(next(i for i, w in enumerate(widgets) if w[0] == "button" and w[1] == TEST), first_panel_idx)
        self.assertLess(next(i for i, w in enumerate(widgets) if w[0] == "button" and w[1] == BURST), first_panel_idx)
        self.assertGreater(next(i for i, w in enumerate(widgets) if w[0] == "button" and w[1] == RESET), last_panel_idx)
        # 内部轻量小分隔符
        sections = [w[1] for w in widgets if w[0] == "separator_text"]
        self.assertEqual(sections, ["Name tables & status", "Size", "Motion & opacity"])
        # 内置默认预设(Sunbreak)自动高亮, Native 不高亮; 动态高频模式提示可见
        self.assertTrue(bool(emu.button_styles.get(PRESET_SUNBREAK)))
        self.assertFalse(bool(emu.button_styles.get(PRESET_NATIVE)))
        self.assertIn("Compact per-hit layout; retires older hits first under heavy bursts.", menu_texts(emu))
        # 条件子项默认隐藏(未开启物理/属性拆分时不显示物属格式与拆分字号)
        cur = settings(emu)
        self.assertNotIn(SPLIT_STYLE_GROUP, cur)
        self.assertNotIn(SPLIT_SIZE, cur)
        self.assertIn("Settings: defaults (nothing saved yet)", menu_texts(emu))
        # 开启物理/属性拆分后展开物属格式(默认完整)与 12em 拆分字号滑块; 切到 Native 后高亮切换
        click(emu, SPLIT_ELEM, True)
        click(emu, PRESET_NATIVE)
        cur_split = settings(emu)
        self.assertEqual(cur_split.get(SPLIT_STYLE_GROUP), "Full (P/E)")
        self.assertEqual(cur_split.get(SPLIT_SIZE), 100)
        self.assertEqual(emu.item_widths.get(SPLIT_SIZE), 12.0 * fe.STYLE_FONT_SIZE)
        self.assertTrue(bool(emu.button_styles.get(PRESET_NATIVE)))
        self.assertFalse(bool(emu.button_styles.get(PRESET_SUNBREAK)))
        # 关闭招式名后隐藏折叠开关; 关闭淡入/淡出开关后分别隐藏对应滑块并原地显示关闭状态文字
        click(emu, NAMES_OFF)
        click(emu, FADE_IN, False)
        click(emu, FADE_OUT, False)
        cur_off = settings(emu)
        self.assertNotIn(FOLD_BURST_NAMES, cur_off)
        self.assertNotIn(FADE_IN_MS, cur_off)
        self.assertNotIn(FADE_OUT_MS, cur_off)
        self.assertIn("Fade in (off)", menu_texts(emu))
        self.assertIn("Fade out (off)", menu_texts(emu))
        self.assertClean(emu)

    def test_loads_and_clamps(self):
        text = ("\ufeffenabled = 0\n[display]\nnames = 7\nname_placement = ticker\nticker_x = 999\n"
                "burst_mode = accumulate\nfold_burst_names = 0\nothers=0\n"
                "split_element_damage = 1\nsplit_style = compact\nsplit_size = 999\n"
                "language = en ; 注释\nsize = 999\nsize = abc\nnumber_size = 999\nname_size = 1\nduration_ms = 10\n"
                "rise = -5\nopacity = 10\nfade_in = 1\nfade_in_ms = 999\nfade_out = 1\nfade_out_ms = 9999\noutline = 9\nunknown = 3\n"
                "# 注释\n[stats]\nstats_hud = 1\nstats_others = 1\nstats_x = 999\nstats_y = -5\nstats_size = 999\n"
                "[debug]\ndiagnostic = 1\ndebug_hud = 1\ndebug_x = 999\ndebug_y = -10\ndebug_size = 1\n")
        emu = plugin({INI: text.encode("utf-8")})
        self.assertSettings(emu, {SIZE: 200, NUMBER_SIZE: 200, NAME_SIZE: 50, SPLIT_SIZE: 200,
                                  DURATION: 500, RISE: 0, OPACITY: 40,
                                  FADE_IN: 1, FADE_IN_MS: 500, FADE_OUT: 1, FADE_OUT_MS: 2000,
                                  ENABLED: 0, FOLD_BURST_NAMES: 0, OTHERS: 0, SPLIT_ELEM: 1,
                                  BURST_MODE_GROUP: "Accumulate part", SPLIT_STYLE_GROUP: "Compact (12+3)",
                                  STATS_HUD: 1, STATS_OTHERS: 1, STATS_X: 100, STATS_Y: 0, STATS_SIZE: 200,
                                  DIAGNOSTIC: 1, DEBUG_HUD: 1, DEBUG_X: 100, DEBUG_Y: 0, DEBUG_SIZE: 50,
                                  NAMES_GROUP: "All moves", LANG_GROUP: "English",
                                  OUTLINE_GROUP: "Thick", MENU_CHINESE: 1})
        self.assertIn("Settings: saved", menu_texts(emu))
        emu.strike(100)
        # enabled = 0 不画飘字(但 debug_hud = 1 仍画调试面板, 不含伤害数字 "100")
        self.assertNotIn("100", texts(step(emu)))
        settle(emu, 3)
        self.assertEqual(emu.files[INI], text.encode("utf-8"))  # 只读不写, 夹过的值不回写
        self.assertClean(emu)

    def test_number_size_scales_damage_independently_of_name_size(self):
        emu = plugin(NAMED)
        emu.strike(100, key=SLASH)
        base_draws = step(emu)
        base_num_px = body(base_draws, "100")["px"]
        base_name_px = body(base_draws, "测试斩")["px"]
        self.assertEqual(base_num_px, 40.0)
        self.assertEqual(base_name_px, 24.0)

        # 独立调大伤害数字字号到 150%: 数字立刻变 60px, 招式名仍保持默认 24px(同时触发 1 秒自动预览)
        click(emu, NUMBER_SIZE, 150)
        emu.measures.clear()
        scaled_draws = step(emu)
        self.assertEqual(body(scaled_draws, "100")["px"], 60.0)
        self.assertEqual(body(scaled_draws, "测试斩")["px"], 24.0)
        self.assertEqual(len(emu.measures), 4)  # 活飘字重测(2) + 自动预览首次测量(2)
        emu.measures.clear()
        step(emu)
        self.assertEqual(emu.measures, [])      # 下一帧两者均命中缓存

        # 独立调小伤害数字字号到 50%: 数字变 20px, 招式名仍为 24px
        click(emu, NUMBER_SIZE, 50)
        small_draws = step(emu)
        self.assertEqual(body(small_draws, "100")["px"], 20.0)
        self.assertEqual(body(small_draws, "测试斩")["px"], 24.0)

    def test_changes_are_debounced_saved_and_reloaded(self):
        emu = plugin()
        click(emu, FOLD_BURST_NAMES, False)
        click(emu, SIZE, 150)
        click(emu, NUMBER_SIZE, 125)
        click(emu, LANG_EN)
        click(emu, LAYOUT_INLINE)
        click(emu, COLOR_NAME, 0x44BBFF)
        click(emu, LOAD_DEFAULT_NAMES)
        click(emu, OUTLINE[3])
        click(emu, OPACITY, 80)
        click(emu, FADE_IN_MS, 180)
        click(emu, FADE_OUT_MS, 450)
        click(emu, SPLIT_ELEM, True)
        click(emu, SPLIT_STYLE_COMPACT)
        click(emu, BURST_MODE_COMPANION)
        click(emu, COLOR_CRIT_WEAK, 0x33CC88)
        click(emu, COLOR_FEEBLE_WEAK, 0x223344)
        click(emu, SHOW_NORMAL, False)
        click(emu, SHOW_FEEBLE_WEAK, False)
        click(emu, DEBUG_HUD, True)
        click(emu, DEBUG_X, 65)
        click(emu, DEBUG_Y, 40)
        click(emu, DEBUG_SIZE, 130)
        self.assertIn("Settings: saving...", menu_texts(emu))
        settle(emu, 1.3)
        self.assertNotIn(INI, emu.files)
        settle(emu, 0.4)
        saved = emu.files[INI].decode("utf-8")
        for line in ("[display]", "burst_mode = companion", "fold_burst_names = 0", "split_style = compact",
                     "size = 150", "number_size = 125", "name_source = default", "language = en", "layout = inline",
                     "opacity = 80", "fade_in = 1", "fade_in_ms = 180", "fade_out = 1", "fade_out_ms = 450",
                     "outline = 3", "[colors]", "color_name = 44BBFF", "color_crit_weak = 33CC88",
                     "color_feeble_weak = 223344", "show_normal = 0", "show_feeble_weak = 0",
                     "[debug]", "diagnostic = 0", "debug_hud = 1", "debug_x = 65", "debug_y = 40", "debug_size = 130"):
            self.assertIn(line, saved)
        self.assertNotIn("crit_accent", saved)
        self.assertNotIn("name_tint", saved)
        self.assertIn("Settings: saved", menu_texts(emu))
        self.assertClean(emu)
        again = plugin({INI: emu.files[INI]})
        self.assertSettings(again, {**DEFAULTS, FOLD_BURST_NAMES: 0, SIZE: 150, NUMBER_SIZE: 125, OPACITY: 80,
                                    FADE_IN_MS: 180, FADE_OUT_MS: 450,
                                    SPLIT_ELEM: 1, SPLIT_SIZE: 100,
                                    BURST_MODE_GROUP: "Attach sub-hits", SPLIT_STYLE_GROUP: "Compact (12+3)",
                                    LANG_GROUP: "English", LAYOUT_GROUP: "Inline",
                                    OUTLINE_GROUP: "Thick",
                                    COLOR_CRIT_WEAK: 0x33CC88, COLOR_FEEBLE_WEAK: 0x223344,
                                    COLOR_NAME: 0x44BBFF, SHOW_NORMAL: 0, SHOW_FEEBLE_WEAK: 0,
                                    DEBUG_HUD: 1, DEBUG_X: 65, DEBUG_Y: 40, DEBUG_SIZE: 130})

    def test_custom_colors_order_and_labels(self):
        # 英文与中文菜单的自定义颜色与显示首行为招式名(勾选框 + 选色条, 与下方弱点会心样式完全一致) + 分隔线,
        # 不再出现柔色浅白 / 与伤害同色 / 自定义单选; 随后按 弱点 3 档 + 分隔线 + 非弱点 3 档排列。
        for files, expected in (
            ({}, [
                ("text", "Uncheck a row to hide move names or that damage tier."),
                ("checkbox", SHOW_NAME, 1), ("color", COLOR_NAME, 0xE2E4E8),
                ("separator",),
                ("checkbox", SHOW_CRIT_WEAK, 1), ("color", COLOR_CRIT_WEAK, 0xFF6D1A),
                ("checkbox", SHOW_WEAK, 1), ("color", COLOR_WEAK, 0xFFD000),
                ("checkbox", SHOW_FEEBLE_WEAK, 1), ("color", COLOR_FEEBLE_WEAK, 0x9A5BFF),
                ("separator",),
                ("checkbox", SHOW_CRIT, 1), ("color", COLOR_CRIT, 0xFF3B7F),
                ("checkbox", SHOW_NORMAL, 1), ("color", COLOR_NORMAL, 0xF7F9FC),
                ("checkbox", SHOW_FEEBLE, 1), ("color", COLOR_FEEBLE, 0x3888E8),
            ]),
            ({MENU_FONT: b"font"}, [
                ("text", "取消勾选可隐藏招式名或对应命中类型的伤害飘字。"),
                ("checkbox", SHOW_NAME, 1), ("color", "招式名" + _id("color_name"), 0xE2E4E8),
                ("separator",),
                ("checkbox", SHOW_CRIT_WEAK, 1), ("color", "弱点（会心）" + _id("color_crit_weak"), 0xFF6D1A),
                ("checkbox", SHOW_WEAK, 1), ("color", "弱点（不会心）" + _id("color_weak"), 0xFFD000),
                ("checkbox", SHOW_FEEBLE_WEAK, 1), ("color", "弱点（负会心）" + _id("color_feeble_weak"), 0x9A5BFF),
                ("separator",),
                ("checkbox", SHOW_CRIT, 1), ("color", "非弱点（会心）" + _id("color_crit"), 0xFF3B7F),
                ("checkbox", SHOW_NORMAL, 1), ("color", "非弱点（不会心）" + _id("color_normal"), 0xF7F9FC),
                ("checkbox", SHOW_FEEBLE, 1), ("color", "非弱点（负会心）" + _id("color_feeble"), 0x3888E8),
            ]),
        ):
            with self.subTest(chinese=bool(files)):
                emu = plugin(files)
                widgets = emu.menu()
                colors_idx = next(i for i, w in enumerate(widgets) if w[0] == "tree" and _id("colors") in w[1])
                colors_label = widgets[colors_idx][1]
                # 招式名配色已移入自定义颜色节点内, 上方区域不再出现
                self.assertFalse(any(len(w) > 1 and isinstance(w[1], str) and _id("color_name") in w[1]
                                     for w in widgets[:colors_idx]))
                # 顶层节不设 DefaultOpen; 下面的自定义颜色节点默认展开(ImGuiTreeNodeFlags_DefaultOpen = 32)
                self.assertEqual(emu.tree_flags.get("Custom Damage Text"), 0)
                self.assertEqual(emu.tree_flags.get(colors_label), 32)
                start = colors_idx + 1
                end = next(i for i in range(start, len(widgets)) if widgets[i][0] == "tree_pop")
                self.assertEqual(widgets[start:end], expected)

    def test_color_presets_apply_immediately_and_persist(self):
        # 仅保留 2 套默认预设(原生风格 / 曙光风格), 不可删除(无删除按钮), 切换不重置档位显示开关。
        for files, expected_buttons in (
            ({}, [PRESET_NATIVE, PRESET_SUNBREAK]),
            ({MENU_FONT: b"font"}, [
                "原生风格" + _id("preset_native"),
                "曙光风格" + _id("preset_sunbreak"),
            ]),
        ):
            with self.subTest(chinese=bool(files)):
                emu = plugin(files)
                buttons = [w[1] for w in emu.menu() if w[0] == "button"]
                preset_buttons = [b for b in buttons if "preset_native" in b or "preset_sunbreak" in b
                                  or "preset_iceborne" in b or "preset_wilds" in b]
                self.assertEqual(preset_buttons, expected_buttons)
                self.assertFalse(any(_id("preset_overwrite") in b for b in buttons))
                self.assertFalse(any(_id("preset_delete") in b for b in buttons))

        emu = plugin(NAMED)
        click(emu, SHOW_NORMAL, False)
        emu.strike(250, key=SLASH, affinity=2, hitzone=65)
        emu.strike(200, affinity=2, hitzone=30)
        emu.strike(80, affinity=1, hitzone=65)
        emu.strike(60, affinity=1, hitzone=30)
        for preset_btn, name_bgr, crit_weak_bgr, crit_bgr, fw_bgr, f_bgr in (
            (PRESET_SUNBREAK, NAME_SUNBREAK, SUNBREAK_CRIT_WEAK, SUNBREAK_CRIT, SUNBREAK_FEEBLE_WEAK, SUNBREAK_FEEBLE),
            (PRESET_NATIVE, NAME_NATIVE, CRIT_WEAK, CRITICAL, FEEBLE_WEAK, FEEBLE),
        ):
            with self.subTest(preset=preset_btn):
                click(emu, preset_btn)
                self.assertEqual(settings(emu)[SHOW_NORMAL], 0)
                draws = step(emu)
                self.assertEqual(rgb(body(draws, "测试斩")), name_bgr)
                self.assertEqual(rgb(body(draws, "250!")), crit_weak_bgr)
                self.assertEqual(rgb(body(draws, "200!")), crit_bgr)
                self.assertEqual(rgb(body(draws, "80")), fw_bgr)
                self.assertEqual(rgb(body(draws, "60")), f_bgr)
                self.assertNotEqual(fw_bgr, f_bgr)
        click(emu, PRESET_SUNBREAK)
        settle(emu, 2)
        saved = emu.files[INI].decode("utf-8")
        self.assertIn("color_name = E2E4E8", saved)
        self.assertIn("color_crit_weak = FF6D1A", saved)
        self.assertIn("color_crit = FF3B7F", saved)
        self.assertIn("color_feeble_weak = 9A5BFF", saved)
        self.assertIn("color_feeble = 3888E8", saved)
        self.assertIn("show_normal = 0", saved)

    def test_custom_presets_add_apply_delete_and_persist(self):
        emu = plugin()
        # 1. 留空名称新增 -> 自动编号("Custom 1" / 中文 "自定义 1"), 含招式名颜色一并保存
        click(emu, COLOR_NAME, 0xAABBCC)
        click(emu, COLOR_CRIT_WEAK, 0x11AA22)
        click(emu, COLOR_NORMAL, 0x334455)
        click(emu, PRESET_ADD)
        # 2. 自定义名称(带非法字符自动清洗)新增 -> 保存并清空输入框
        click(emu, COLOR_NAME, 0xDDEEFF)
        click(emu, COLOR_CRIT_WEAK, 0xCC2288)
        click(emu, COLOR_WEAK, 0x44BBCC)
        emu.menu(**{PRESET_NAME: "Boss#Set|1", PRESET_ADD: True})
        widgets = emu.menu()
        buttons = [w[1] for w in widgets if w[0] == "button"]
        self.assertIn("Custom 1", buttons)
        self.assertIn("BossSet1", buttons)
        self.assertEqual(buttons.count(PRESET_OVERWRITE), 2)
        self.assertEqual(buttons.count(PRESET_DELETE), 2)
        self.assertIn("Added preset: BossSet1", menu_texts(emu))
        inputs = [w for w in widgets if w[0] == "input"]
        self.assertEqual(inputs[0][3], "")  # 新增后清空输入框

        # 3. 微调颜色后直接点该预设旁的「覆盖保存」: 原地更新 7 色且保留名称/位置, 不新增重复条目
        click(emu, "BossSet1#1")
        click(emu, COLOR_NAME, 0x123456)
        click(emu, COLOR_CRIT_WEAK, 0x778899)
        click(emu, "custom_damage_text_preset_overwrite#1")
        self.assertIn("Overwrote preset: BossSet1", menu_texts(emu))
        self.assertEqual([w[1] for w in emu.menu() if w[0] == "button"].count(PRESET_DELETE), 2)
        # 4 秒后提示自动消失
        settle(emu, 4.1)
        self.assertNotIn("Overwrote preset: BossSet1", menu_texts(emu))

        # 4. 匿名预设(Custom 1)也支持一键覆盖保存并保留自动编号
        click(emu, "Custom 1#0")
        click(emu, COLOR_NORMAL, 0x556677)
        click(emu, "custom_damage_text_preset_overwrite#0")
        self.assertIn("Overwrote preset: Custom 1", menu_texts(emu))

        # 5. 输入框填写与已有自定义预设同名的名称(含清洗后同名)点「新增预设」-> 自动原地覆盖而非创建重复预设
        click(emu, COLOR_NAME, 0xDDEEFF)
        click(emu, COLOR_CRIT_WEAK, 0xCC2288)
        click(emu, COLOR_WEAK, 0x44BBCC)
        emu.menu(**{PRESET_NAME: "Boss#Set|1", PRESET_ADD: True})
        self.assertIn("Overwrote preset: BossSet1", menu_texts(emu))
        self.assertEqual([w[1] for w in emu.menu() if w[0] == "button"].count(PRESET_DELETE), 2)
        self.assertEqual([w for w in emu.menu() if w[0] == "input"][0][3], "")

        # 切换到曙光预设后, 点击自定义预设立刻还原对应 7 项颜色(含覆盖保存后的颜色)
        click(emu, PRESET_SUNBREAK)
        self.assertEqual(settings(emu)[COLOR_NAME], 0xE2E4E8)
        self.assertEqual(settings(emu)[COLOR_CRIT_WEAK], 0xFF6D1A)
        click(emu, "Custom 1#0")
        self.assertEqual(settings(emu)[COLOR_NAME], 0xAABBCC)
        self.assertEqual(settings(emu)[COLOR_CRIT_WEAK], 0x11AA22)
        self.assertEqual(settings(emu)[COLOR_NORMAL], 0x556677)
        click(emu, "BossSet1#1")
        self.assertEqual(settings(emu)[COLOR_NAME], 0xDDEEFF)
        self.assertEqual(settings(emu)[COLOR_CRIT_WEAK], 0xCC2288)
        self.assertEqual(settings(emu)[COLOR_WEAK], 0x44BBCC)

        # 防抖写盘后重载: [presets] 完整保留(7 色, 含覆盖保存后的改动), 中文菜单自动编号显示为 "自定义 1"
        settle(emu, 2)
        saved = emu.files[INI].decode("utf-8")
        self.assertIn("[presets]", saved)
        self.assertIn("preset = |11AA22,FFD000,9A5BFF,FF3B7F,556677,3888E8,AABBCC", saved)
        self.assertIn("preset = BossSet1|CC2288,44BBCC,9A5BFF,FF3B7F,556677,3888E8,DDEEFF", saved)
        self.assertLess(saved.index("[presets]"), saved.index("[menu]"))

        # 旧版 6 色预设行仍可向下兼容读取(招式名颜色自动回落原生默认 F4F6FA)
        legacy_ini = b"[presets]\npreset = OldSix|112233,445566,778899,AABBCC,DDEEFF,123456\n"
        legacy = plugin({INI: legacy_ini})
        click(legacy, "OldSix#0")
        self.assertEqual(settings(legacy)[COLOR_CRIT_WEAK], 0x112233)
        self.assertEqual(settings(legacy)[COLOR_NAME], 0xF4F6FA)

        reloaded = plugin({INI: emu.files[INI], MENU_FONT: b"font"})
        zh_buttons = [w[1] for w in reloaded.menu() if w[0] == "button"]
        self.assertIn("自定义 1", zh_buttons)
        self.assertIn("BossSet1", zh_buttons)
        self.assertEqual(zh_buttons.count("覆盖保存" + _id("preset_overwrite")), 2)
        self.assertEqual(zh_buttons.count("删除" + _id("preset_delete")), 2)

        # 中文菜单下覆盖保存反馈正确显示
        zh_color_crit = "非弱点（会心）" + _id("color_crit")
        click(reloaded, "BossSet1#1")
        click(reloaded, zh_color_crit, 0x224466)
        click(reloaded, "custom_damage_text_preset_overwrite#1")
        self.assertIn("已覆盖保存预设：BossSet1", menu_texts(reloaded))
        click(reloaded, "原生风格" + _id("preset_native"))
        click(reloaded, "BossSet1#1")
        self.assertEqual(settings(reloaded)[zh_color_crit], 0x224466)

        # 恢复默认(二次确认)不删除已保存的自定义预设
        click(reloaded, RESET_ID)
        click(reloaded, RESET_CONFIRM_ID)
        zh_buttons = [w[1] for w in reloaded.menu() if w[0] == "button"]
        self.assertIn("自定义 1", zh_buttons)
        self.assertIn("BossSet1", zh_buttons)

        # 删除自定义预设: 内置 2 套不受影响且持久化到存档
        click(reloaded, "custom_damage_text_preset_delete#0")
        zh_buttons = [w[1] for w in reloaded.menu() if w[0] == "button"]
        self.assertNotIn("自定义 1", zh_buttons)
        self.assertIn("BossSet1", zh_buttons)
        self.assertEqual(zh_buttons.count("覆盖保存" + _id("preset_overwrite")), 1)
        self.assertEqual(zh_buttons.count("删除" + _id("preset_delete")), 1)
        click(reloaded, "custom_damage_text_preset_delete#0")
        settle(reloaded, 2)
        saved_after = reloaded.files[INI].decode("utf-8")
        self.assertNotIn("[presets]", saved_after)
        self.assertEqual(sum(1 for w in reloaded.menu() if w[0] == "button" and _id("preset_delete") in w[1]), 0)

        # 上限 16 套: 满 16 套后不能继续新增, 但仍可直接覆盖保存任意已有自定义预设; 删 1 套后恢复可新增
        cap = plugin()
        for _ in range(16):
            click(cap, PRESET_ADD)
        self.assertIn("Custom presets full (16 max); delete one to add more.", menu_texts(cap))
        self.assertNotIn(PRESET_ADD, [w[1] for w in cap.menu() if w[0] == "button"])
        click(cap, COLOR_CRIT_WEAK, 0x010203)
        click(cap, "custom_damage_text_preset_overwrite#0")
        self.assertIn("Overwrote preset: Custom 1", menu_texts(cap))
        click(cap, PRESET_SUNBREAK)
        click(cap, "Custom 1#0")
        self.assertEqual(settings(cap)[COLOR_CRIT_WEAK], 0x010203)
        click(cap, "custom_damage_text_preset_delete#0")
        self.assertIn(PRESET_ADD, [w[1] for w in cap.menu() if w[0] == "button"])

    def test_dragging_a_slider_postpones_the_write(self):
        emu = plugin()
        for index in range(120):  # 2 s 里每帧都在拖
            click(emu, SIZE, 101 + index % 50)
            emu.frame()
        self.assertNotIn(INI, emu.files)
        settle(emu, 1.3)
        self.assertNotIn(INI, emu.files)
        settle(emu, 0.4)
        self.assertIn(f"size = {101 + 119 % 50}", emu.files[INI].decode("utf-8"))
        self.assertEqual(emu.mounts, 2)  # 第一帧读一次, 写一次

    def test_write_failure_keeps_settings_and_retries_three_times(self):
        emu = plugin()
        emu.savedata_writes = False
        click(emu, SIZE, 150)
        settle(emu, 2)
        self.assertIn("Settings: could not write savedata, changes last until the game closes", menu_texts(emu))
        emu.strike(100)
        self.assertEqual(body(step(emu), "100")["px"], 60.0)  # 设置照样生效
        attempts = lambda: emu.mounts - 1  # noqa: E731  第一帧读配置也挂载一次
        self.assertEqual(attempts(), 1)
        settle(emu, 10.2)
        self.assertEqual(attempts(), 2)
        settle(emu, 10.2)
        self.assertEqual(attempts(), 3)
        settle(emu, 30)
        self.assertEqual(attempts(), 3)  # 连续失败 3 次后不再重试
        emu.savedata_writes = True
        click(emu, SIZE, 160)  # 下一次改动重新开始
        settle(emu, 2)
        self.assertIn("size = 160", emu.files[INI].decode("utf-8"))
        self.assertClean(emu)

    def test_unmountable_savedata_retries_later(self):
        emu = plugin(boot=False)
        emu.savedata_mounts = False
        emu.boot()
        self.assertIn("Settings: defaults (nothing saved yet)", menu_texts(emu))
        click(emu, SIZE, 150)
        settle(emu, 2)
        self.assertTrue(any(text.startswith("Settings: could not write savedata") for text in menu_texts(emu)))
        emu.savedata_mounts = True
        settle(emu, 10.2)
        self.assertIn("size = 150", emu.files[INI].decode("utf-8"))
        self.assertIn("Settings: saved", menu_texts(emu))
        self.assertClean(emu)

    def test_short_write_is_a_failure(self):
        emu = plugin()
        emu.short_writes = True
        click(emu, SIZE, 150)
        settle(emu, 2)
        self.assertTrue(any(text.startswith("Settings: could not write savedata") for text in menu_texts(emu)))
        self.assertClean(emu)

    def test_reset_to_defaults_requires_confirmation_and_saves(self):
        emu = plugin({INI: b"[display]\nfold_burst_names = 0\nsize = 150\nnumber_size = 140\n"})
        self.assertEqual(settings(emu)[SIZE], 150)
        self.assertEqual(settings(emu)[NUMBER_SIZE], 140)
        self.assertEqual(settings(emu)[FOLD_BURST_NAMES], 0)
        # 1. 首次点击「恢复默认」只展开确认提示, 绝不立即重置
        click(emu, RESET)
        self.assertEqual(settings(emu)[SIZE], 150)
        self.assertEqual(settings(emu)[NUMBER_SIZE], 140)
        self.assertIn("Reset popup & color settings to defaults? (Keeps menu language & custom presets.)", menu_texts(emu))
        # 2. 点击「取消」关闭确认区, 设置保持原样
        click(emu, RESET_CANCEL)
        self.assertEqual(settings(emu)[SIZE], 150)
        self.assertNotIn("Reset popup & color settings to defaults? (Keeps menu language & custom presets.)", menu_texts(emu))
        # 3. 再次点击后折叠顶层树节点 -> 自动清除待确认状态
        click(emu, RESET)
        emu.tree_open = False
        emu.menu()
        emu.tree_open = True
        self.assertNotIn("Reset popup & color settings to defaults? (Keeps menu language & custom presets.)", menu_texts(emu))
        # 4. 再次点击「恢复默认」并点击「确认恢复」: 立刻重置并显示完成提示, 随后防抖落盘
        click(emu, RESET)
        click(emu, RESET_CONFIRM)
        self.assertIn("Settings reset to defaults.", menu_texts(emu))
        settle(emu, 2)
        self.assertSettings(emu, DEFAULTS)
        saved = emu.files[INI].decode("utf-8")
        self.assertIn("fold_burst_names = 1", saved)
        self.assertIn("size = 100", saved)
        self.assertIn("number_size = 100", saved)
        # 4 秒后完成提示自动消退
        emu.advance(2.5)
        self.assertNotIn("Settings reset to defaults.", menu_texts(emu))

    def test_unreadable_files_use_defaults_and_are_left_alone(self):
        for data, why in ((b"\xff\xfe\x00\x01", "not UTF-8"), (b"size = 150\n" * 1000, "over 8 KB"), (b"", "empty")):
            with self.subTest(why=why):
                emu = plugin({INI: data})
                settle(emu, 3)
                self.assertSettings(emu, DEFAULTS)
                self.assertEqual(emu.files[INI], data)
                self.assertClean(emu)


# ---------------------------------------------------------------- 菜单语言(menu_language)

# 按 `###` 之后的 ID 点控件: 菜单画中文表时英文标签对不上, ID 两张表相同。
MENU_LANGUAGE_ID = "custom_damage_text_menu_language"
NAME_LANG_EN_ID, RESET_ID, RESET_CONFIRM_ID = (
    "custom_damage_text_name_lang_en",
    "custom_damage_text_reset",
    "custom_damage_text_reset_confirm",
)
MENU_FONT_HINT = "Chinese font custom-damage-text-cjk.ttf missing; menu shown in English."


class MenuLanguage(unittest.TestCase):
    """菜单语言与招式名语言互相独立; 中文菜单字体只在菜单节里压入, 缺失时退回英文并给一行 ASCII 提示。"""

    def test_default_is_chinese_when_the_menu_font_is_present(self):
        emu = plugin({MENU_FONT: b"font"})
        widgets = emu.menu()
        labels = [w[1] for w in widgets if w[0] in ("checkbox", "radio", "slider", "button")]
        self.assertIn("启用###custom_damage_text_enabled", labels)
        self.assertIn("中文菜单###custom_damage_text_menu_language", labels)
        self.assertIn(("push_font", "custom-damage-text-cjk.ttf"), widgets)
        # 压入在 tree_node 之后、弹出在 tree_pop 之前: 只在本节里用, 不漏到别的插件
        self.assertEqual(widgets[0][0], "tree")
        self.assertEqual(widgets[1], ("push_font", "custom-damage-text-cjk.ttf"))
        self.assertEqual(widgets[-2:], [("pop_font",), ("tree_pop",)])
        self.assertEqual({size for _font, size in emu.font_pushes}, {fe.STYLE_FONT_SIZE})  # 固定基准字号
        self.assertNotIn(MENU_FONT_HINT, menu_texts(emu))
        self.assertTrue(logs(emu, "[dmgtext] cjk font loaded"))

    def test_missing_menu_font_falls_back_to_english_with_an_ascii_hint(self):
        emu = plugin()
        widgets = emu.menu()
        self.assertNotIn(("push_font", "custom-damage-text-cjk.ttf"), widgets)
        self.assertIn(ENABLED, [w[1] for w in widgets if w[0] == "checkbox"])
        self.assertIn(MENU_FONT_HINT, menu_texts(emu))
        self.assertTrue(MENU_FONT_HINT.isascii())
        self.assertEqual(settings(emu)[MENU_CHINESE], 1)   # 设置本身仍是中文, 只是画英文
        # 选英文菜单时没有提示
        click(emu, MENU_LANGUAGE_ID, False)
        self.assertNotIn(MENU_FONT_HINT, menu_texts(emu))

    def test_english_menu_never_pushes_the_font(self):
        emu = plugin({MENU_FONT: b"font", INI: b"[menu]\nmenu_language = 0\n"})
        widgets = emu.menu()
        self.assertEqual(emu.font_pushes, [])
        self.assertIn(ENABLED, [w[1] for w in widgets if w[0] == "checkbox"])

    def test_toggling_the_menu_language_keeps_the_name_language(self):
        emu = plugin({MENU_FONT: b"font", INI: b"[display]\nlanguage = zh\n"})
        click(emu, MENU_LANGUAGE_ID, False)
        settle(emu, 2)
        saved = emu.files[INI].decode("utf-8")
        self.assertIn("menu_language = 0", saved)
        self.assertIn("language = zh", saved)
        again = plugin({INI: emu.files[INI]})
        self.assertSettings(again, {MENU_CHINESE: 0, LANG_GROUP: "Chinese"})

    def test_changing_the_name_language_keeps_the_menu_language(self):
        emu = plugin({INI: b"[menu]\nmenu_language = 0\n"})
        click(emu, NAME_LANG_EN_ID)
        settle(emu, 2)
        saved = emu.files[INI].decode("utf-8")
        self.assertIn("language = en", saved)
        self.assertIn("menu_language = 0", saved)
        self.assertSettings(emu, {MENU_CHINESE: 0, LANG_GROUP: "English"})

    def test_reset_keeps_the_menu_language(self):
        emu = plugin({INI: b"[display]\nsize = 150\nlanguage = en\n[menu]\nmenu_language = 0\n"})
        click(emu, RESET_ID)
        click(emu, RESET_CONFIRM_ID)
        settle(emu, 2)
        self.assertSettings(emu, {**DEFAULTS, MENU_CHINESE: 0})   # 其余回到默认(招式名语言也回到 Chinese)
        self.assertIn("menu_language = 0", emu.files[INI].decode("utf-8"))

    def test_bad_or_missing_value_uses_the_default(self):
        for data in (b"[display]\nsize = 120\n", b"[menu]\nmenu_language = 7\n", b"menu_language = zh\n"):
            with self.subTest(data=data):
                emu = plugin({INI: data})
                self.assertEqual(settings(emu)[MENU_CHINESE], 1)
        emu = plugin({INI: b"[menu]\nmenu_language = 7\n"})
        self.assertTrue(logs(emu, "[dmgtext] menu_language = 7 unknown (0 = English, 1 = Chinese); using default"))

    def test_menu_language_does_not_change_popups(self):
        for menu_language, game, name in ((1, b"en-US", "Test Slash"), (0, b"zh-Hans", "测试斩")):
            with self.subTest(menu_language=menu_language):
                ini = f"[display]\nlanguage = auto\n[menu]\nmenu_language = {menu_language}\n".encode()
                emu = plugin({**NAMED, MENU_FONT: b"font", INI: ini}, language=game)
                emu.menu()
                emu.strike(123, key=SLASH)
                draws = step(emu)
                self.assertEqual(body(draws, name)["font"], "dmgtext-name.ttf")
                self.assertEqual(body(draws, "123")["font"], "dmgtext-num.ttf")
                self.assertNotIn("custom-damage-text-cjk.ttf", {draw["font"] for draw in draws})

    def assertSettings(self, emu, expected):
        actual = settings(emu)
        self.assertEqual({key: actual.get(key) for key in expected}, expected)


# ---------------------------------------------------------------- 屏幕调试显示(空挥/命中)


class DebugHud(unittest.TestCase):
    """屏幕调试面板: 关闭时零开销; 开启后支持空挥近战、空射弹道与命中展示, 可调位置与大小。"""

    def test_disabled_by_default_and_zero_overhead_on_whiff(self):
        emu = plugin(NAMED)
        emu.queries.clear()
        emu.rects.clear()
        emu.swing(key=SLASH, mv=26, seq=1)
        emu.swing(owner_kind=2, key=SLASH, mv=40, seq=2)  # 0x2B7520 狩技壳
        emu.shoot(key=THRUST, mv=12, seq=3)
        emu.prowler_swing(key=THRUST, mv=18, seq=4)
        # 关闭调试与诊断时三个判定构建 hook 仅记录精确上下文缓存(有界极少量内存查询), 不入空挥队列、不绘图、不碰浮点。
        self.assertLessEqual(len(emu.queries), 12)
        self.assertEqual(emu.frame(), [])
        self.assertEqual(emu.rects, [])
        self.assertEqual(emu.fp_instructions, [])
        self.assertEqual(emu.fp_clobbers, [])

    def test_whiff_melee_and_shot_show_key_name_fields_and_weapon(self):
        emu = plugin(NAMED, language=b"zh-Hans")
        emu.set_player_weapon(emu.players[0], fe.WEAPON_VTABLE_LS)
        emu.set_player_action(emu.players[0], 0x0002, 0x001A)
        click(emu, DEBUG_HUD, True)
        # 1. 开启后即画空态面板(不需要 3D 相机), 3 个调试滑块均采用紧凑宽度
        emu.menu()
        for label in (DEBUG_X, DEBUG_Y, DEBUG_SIZE):
            self.assertEqual(emu.item_widths.get(label), 12.0 * fe.STYLE_FONT_SIZE, label)
        emu.rects.clear()
        draws = emu.frame()
        lines = [d["text"] for d in draws]
        self.assertEqual(len(emu.rects), 2)  # 背景填充 + 边框
        self.assertTrue(any("太刀(we07)" in s and "0002/001A" in s for s in lines), lines)
        self.assertTrue(any("空挥武器" in s for s in lines), lines)

        # 2. 近战空挥(已收录特色招式): 显示 [空挥]、16 位 KEY、中英文名、MV 与 9 字段
        emu.swing(key=SLASH, mv=26, seq=10)
        lines = [d["text"] for d in emu.frame()]
        self.assertTrue(any(f"[空挥] KEY: {SLASH_KEY:016X}" in s and "[特色]" in s and "MV:26" in s for s in lines), lines)
        self.assertTrue(any("测试斩" in s and "Test Slash" in s for s in lines), lines)
        self.assertTrue(any("fields: 6c:03 57:01 9c:001a" in s and "act:0002/001A" in s for s in lines), lines)

        # 3. 远程空射(未收录键 THIRD)与非本机过滤(队友空挥/怪物弹道均忽略)
        emu.swing(owner=emu.players[1], key=THRUST, mv=99, seq=11)
        emu.shoot(owner=emu.default_target, shot_kind=1, key=THRUST, mv=88, seq=12)
        emu.shoot(key=THIRD, mv=15, seq=13)
        lines = [d["text"] for d in emu.frame()]
        self.assertTrue(any(f"[空射] KEY: {THIRD_KEY:016X}" in s and "[未收录]" in s and "MV:15" in s for s in lines), lines)
        self.assertTrue(any("user_names.tsv" in s for s in lines), lines)
        # 上一条空挥退居历史 #2, 队友与怪物的 99/88 没有混进来
        self.assertTrue(any(f"#2 [空挥] {SLASH_KEY:016X}" in s and "测试斩" in s for s in lines), lines)
        self.assertFalse(any("MV:99" in s or "MV:88" in s for s in lines), lines)

        # 4. 配合诊断日志时同时输出 [dmgtext] swing 及可直接复制的 user_names.tsv / move_names.tsv 行
        click(emu, DIAGNOSTIC, True)
        emu.swing(key=THRUST, mv=18, seq=14)
        emu.frame()
        swing_logs = logs(emu, "[dmgtext] swing ")
        self.assertEqual(len(swing_logs), 1)
        self.assertIn("weapon=we07 ", swing_logs[0])
        self.assertIn(f"key={THRUST_KEY:016X} src=plain ", swing_logs[0])
        self.assertEqual(moves.move_key(moves.parse_fields(swing_logs[0])), THRUST_KEY)
        self.assertEqual(logs(emu, "[dmgtext] user_names.tsv: "),
                         [f"[dmgtext] user_names.tsv: {THRUST_KEY:016X} = Test Thrust | 测试突"])
        self.assertEqual(logs(emu, "[dmgtext] move_names.tsv: "),
                         [f"[dmgtext] move_names.tsv: {THRUST_KEY:016X}\tplain\tTest Thrust\t测试突"])

    def test_diagnostic_only_captures_whiffs_with_copyable_templates(self):
        # 仅开启「诊断日志」(关闭屏幕调试显示): 同样捕获本机空挥/空射并输出可直接复制修改的招式名格式, 且不画调试面板。
        emu = plugin(NAMED, language=b"zh-Hans")
        emu.set_player_weapon(emu.players[0], fe.WEAPON_VTABLE_LS)
        emu.set_player_action(emu.players[0], 0x0002, 0x001A)
        click(emu, DIAGNOSTIC, True)
        emu.rects.clear()

        emu.swing(key=SLASH, mv=26, seq=31)
        emu.swing(key=SLASH, mv=26, seq=31)  # 同 seq 去重, 不重复刷日志
        emu.shoot(key=THIRD, mv=15, seq=32)  # 未收录招式
        self.assertEqual(emu.frame(), [])
        self.assertEqual(emu.rects, [])

        swing_logs = logs(emu, "[dmgtext] swing ")
        user_logs = logs(emu, "[dmgtext] user_names.tsv: ")
        tsv_logs = logs(emu, "[dmgtext] move_names.tsv: ")
        self.assertEqual(len(swing_logs), 2)
        self.assertIn(f"weapon=we07 kind=0/0 seq=31 mv=26 act=0002/001A key={SLASH_KEY:016X} src=signature ", swing_logs[0])
        self.assertIn(f"weapon=we07 kind=2/0 seq=32 mv=15 act=0002/001A key={THIRD_KEY:016X} src=unlisted ", swing_logs[1])
        self.assertEqual(moves.move_key(moves.parse_fields(swing_logs[0])), SLASH_KEY)
        self.assertEqual(moves.move_key(moves.parse_fields(swing_logs[1])), THIRD_KEY)

        self.assertEqual(user_logs, [
            f"[dmgtext] user_names.tsv: {SLASH_KEY:016X} = Test Slash | 测试斩",
            f"[dmgtext] user_names.tsv: {THIRD_KEY:016X} = <EN> | <ZH>",
        ])
        self.assertEqual(tsv_logs, [
            f"[dmgtext] move_names.tsv: {SLASH_KEY:016X}\tsignature\tTest Slash\t测试斩",
            f"[dmgtext] move_names.tsv: {THIRD_KEY:016X}\tsignature\t<EN>\t<ZH>",
        ])

        # 直接截取日志里的 user_names.tsv 行并改名, 热加载后立刻生效(含原本未收录的 THIRD_KEY)
        prefix_user = "[dmgtext] user_names.tsv: "
        pasted_user = "\n".join([
            user_logs[0].removeprefix(prefix_user).replace("测试斩", "复制改名"),
            user_logs[1].removeprefix(prefix_user).replace("<EN>", "Pierce Lv1").replace("<ZH>", "贯通弹Lv1"),
        ]) + "\n"
        emu.files[USER_TABLE] = pasted_user.encode("utf-8")
        click(emu, LOAD_CUSTOM_NAMES)
        emu.strike(101, key=SLASH)
        emu.strike(102, key=THIRD)
        self.assertEqual(sorted(names_in(step(emu))), ["复制改名", "贯通弹Lv1"])
        click(emu, LANG_EN)
        self.assertEqual(sorted(names_in(step(emu))), ["Pierce Lv1", "Test Slash"])

        # 直接截取日志里的 move_names.tsv 行写入默认表并加载默认名称表, 同样无误解析
        prefix_tsv = "[dmgtext] move_names.tsv: "
        pasted_tsv = (
            "key\tsource\ten\tzh\n"
            + tsv_logs[0].removeprefix(prefix_tsv).replace("Test Slash", "Tsv Slash").replace("测试斩", "表改斩") + "\n"
            + tsv_logs[1].removeprefix(prefix_tsv).replace("<EN>", "Tsv Shot").replace("<ZH>", "表改弹") + "\n"
        )
        emu.files[TABLE] = pasted_tsv.encode("utf-8")
        click(emu, LANG_ZH)
        click(emu, LOAD_DEFAULT_NAMES)
        self.assertEqual(sorted(names_in(step(emu))), ["表改弹", "表改斩"])
        click(emu, LANG_EN)
        self.assertEqual(sorted(names_in(step(emu))), ["Tsv Shot", "Tsv Slash"])

    def test_whiff_diagnostic_caps_at_eight_per_frame(self):
        emu = plugin(NAMED)
        click(emu, DIAGNOSTIC, True)
        for idx in range(10):
            emu.swing(key={**SLASH, 0x9C: 10 + idx}, mv=10 + idx, seq=100 + idx)
        emu.frame()
        self.assertEqual(len(logs(emu, "[dmgtext] swing ")), 8)
        self.assertEqual(len(logs(emu, "[dmgtext] user_names.tsv: ")), 8)
        self.assertEqual(len(logs(emu, "[dmgtext] move_names.tsv: ")), 8)

    def test_hit_upgrades_matching_whiff_and_clear_resets_history(self):
        emu = plugin(NAMED, language=b"zh-Hans")
        click(emu, DEBUG_HUD, True)
        emu.swing(key=SLASH, mv=26, seq=20)
        emu.frame()
        # 紧接着命中同一招式: 顶条从 [空挥] 升级为 [命中 188] 且不重复占用两条历史
        emu.strike(188, key=SLASH, hitzone=65)
        lines = [d["text"] for d in step(emu)]
        self.assertTrue(any(f"[命中 188] KEY: {SLASH_KEY:016X}" in s and "肉质:65" in s for s in lines), lines)
        self.assertFalse(any(s.startswith("#2 ") for s in lines), lines)

        # 热加载 user_names.tsv 后调试面板里的招式名立刻同步更新
        emu.files[USER_TABLE] = "@测试斩 = 调试新名\n".encode("utf-8")
        click(emu, LOAD_CUSTOM_NAMES)
        lines = [d["text"] for d in emu.frame()]
        self.assertTrue(any("调试新名" in s for s in lines), lines)

        # 点击清空调试记录后回到空态
        click(emu, DEBUG_CLEAR)
        lines = [d["text"] for d in emu.frame()]
        self.assertTrue(any("空挥武器" in s for s in lines), lines)
        self.assertFalse(any(f"{SLASH_KEY:016X}" in s for s in lines), lines)

    def test_position_and_size_adjust_and_clamp_inside_viewport(self):
        emu = plugin(NAMED, display=(1920.0, 1080.0))
        click(emu, DEBUG_HUD, True)
        emu.swing(key=SLASH, mv=26, seq=1)

        emu.rects.clear()
        base_draws = emu.frame()
        base_rect = emu.rects[0]
        base_px = base_draws[0]["px"]
        self.assertEqual(base_px, 18.0)  # 1080p, 100% -> 18 px
        self.assertEqual({d["px"] for d in base_draws}, {18.0})  # 面板内唯一整数字号

        # 调整位置到右下(100%, 100%)并放大到 150%: 面板移动、字号放大且不超出屏幕边界
        click(emu, DEBUG_X, 100)
        click(emu, DEBUG_Y, 100)
        click(emu, DEBUG_SIZE, 150)
        emu.rects.clear()
        moved_draws = emu.frame()
        moved_rect = emu.rects[0]
        self.assertGreater(moved_rect["p0"][0], base_rect["p0"][0])
        self.assertGreater(moved_rect["p0"][1], base_rect["p0"][1])
        self.assertLessEqual(moved_rect["p1"][0], 1920.0 - 8.0 + 0.5)
        self.assertLessEqual(moved_rect["p1"][1], 1080.0 - 8.0 + 0.5)
        self.assertEqual(moved_draws[0]["px"], 27.0)  # 18 * 1.5 = 27 px
        for d in moved_draws:
            self.assertEqual((d["x"], d["y"]), (round(d["x"]), round(d["y"])), d)

    def test_hunter_art_shells_post_modify_and_early_return_suppression(self):
        # 1. `0x2B7520 -> 0x2B72D4` 狩技壳(owner_kind=2, hit+0x0C=壳对象不在玩家表, hit+0x70=本机玩家):
        #    旧版 hook 在 0x168960 处因 hit+0x70 还是壳对象且 owner_kind!=0 而全部丢失, 新版需正常捕获并输出诊断模板;
        #    同时队友的 0x2B7520 狩技壳仍被过滤。
        emu = plugin(NAMED, language=b"zh-Hans")
        emu.set_player_weapon(emu.players[0], fe.WEAPON_VTABLE_LS)
        emu.set_player_action(emu.players[0], 0x000A, 0x0041)
        click(emu, DEBUG_HUD, True)
        click(emu, DIAGNOSTIC, True)

        emu.swing(owner=emu.players[1], owner_kind=2, key=THRUST, mv=99, seq=50)  # 队友狩技壳 -> 忽略
        emu.swing(owner_kind=2, key=THIRD, mv=65, seq=51)  # 本机狩技壳(如樱花剑气/地裂斩等) -> 捕获
        lines = [d["text"] for d in emu.frame()]
        self.assertTrue(any(f"[空射] KEY: {THIRD_KEY:016X}" in s and "MV:65" in s for s in lines), lines)
        self.assertFalse(any("MV:99" in s for s in lines), lines)
        swing_logs = logs(emu, "[dmgtext] swing ")
        self.assertEqual(len(swing_logs), 1)
        self.assertIn(f"weapon=we07 kind=2/0 seq=51 mv=65 act=000A/0041 key={THIRD_KEY:016X}", swing_logs[0])
        self.assertEqual(
            logs(emu, "[dmgtext] user_names.tsv: "),
            [f"[dmgtext] user_names.tsv: {THIRD_KEY:016X} = <EN> | <ZH>"],
        )

        # 2. `0x2B72D4` 内部 `vtable+0x7C4` 修改 KEY_FIELDS(如片手 0x116E328 改写 hit+0x98): 需按最终字段算 key。
        sns_after = {**SLASH, 0x98: 0x3FC0_0000}
        sns_after_key = moves.move_key(sns_after)
        emu.swing(before_key=SLASH, key=sns_after, mv=42, seq=52)
        lines = [d["text"] for d in emu.frame()]
        self.assertTrue(any(f"[空挥] KEY: {sns_after_key:016X}" in s and "MV:42" in s for s in lines), lines)

        # 3. `0x2B7510` 临时清零 active 但递增了 seq(如大锤 0x1172684->0x11726A4): 仍应捕获;
        #    而 `rec == 0` 提前返回(active 与 seq 均未变化)必须抑制, 不产生误报。
        emu.swing(key=SLASH, mv=30, seq=53, active=False, before_seq=52, before_active=False)
        emu.swing(key=THRUST, mv=77, seq=54, apply=False, before_key=THRUST, before_seq=53, before_active=True)
        emu.shoot(key=THRUST, mv=78, seq=55, apply=False, before_seq=55, before_active=True)
        lines = [d["text"] for d in emu.frame()]
        self.assertTrue(any(f"[空挥] KEY: {SLASH_KEY:016X}" in s and "MV:30" in s for s in lines), lines)
        self.assertFalse(any("MV:77" in s or "MV:78" in s for s in lines), lines)
        self.assertEqual(emu.fp_instructions, [])
        self.assertEqual(emu.fp_clobbers, [])

    def test_prowler_whiff_captured_and_palico_ignored(self):
        emu = plugin(NAMED, language=b"zh-Hans")
        emu.set_player_weapon(emu.players[0], fe.WEAPON_VTABLE_PROWLER)
        emu.set_player_action(emu.players[0], 0x0003, 0x0012)
        click(emu, DEBUG_HUD, True)
        click(emu, DIAGNOSTIC, True)

        npc_palico = emu.alloc(0x40)
        emu.prowler_swing(owner=npc_palico, key=THRUST, mv=95, seq=60)  # NPC 随从 -> 忽略
        emu.prowler_swing(owner=emu.players[1], key=THRUST, mv=96, seq=61)  # 队友猎猫 -> 忽略
        emu.prowler_swing(key=SLASH, mv=22, seq=62, apply=False, before_seq=62, before_active=True)  # rec==0 -> 忽略
        emu.prowler_swing(key=SLASH, mv=24, seq=63)  # 本机猎猫近战/狩技 -> 捕获
        lines = [d["text"] for d in emu.frame()]
        self.assertTrue(any("猎猫(we15)" in s and "0003/0012" in s for s in lines), lines)
        self.assertTrue(any(f"[空挥] KEY: {SLASH_KEY:016X}" in s and "MV:24" in s for s in lines), lines)
        self.assertFalse(any("MV:95" in s or "MV:96" in s or "MV:22" in s for s in lines), lines)
        swing_logs = logs(emu, "[dmgtext] swing ")
        self.assertEqual(len(swing_logs), 1)
        self.assertIn(f"weapon=we15 kind=3/3 seq=63 mv=24 act=0003/0012 key={SLASH_KEY:016X}", swing_logs[0])
        self.assertEqual(emu.fp_instructions, [])
        self.assertEqual(emu.fp_clobbers, [])


class ExactContext(unittest.TestCase):
    """精确上下文识别: 消除近战 FNV 键冲突、抗片手刃药字段改写、按动作号细分并全覆盖远程/炮击/瓶爆/猎虫/猎猫壳。"""

    def test_disambiguates_melee_fnv_collision_even_with_shipped_move_names(self):
        # 随包发布版 move_names.tsv 同时加载在盘上时, 未修改的默认行不得覆盖精确上下文查表结果。
        shipped_tsv = moves.RUNTIME.read_bytes()
        emu = plugin({TABLE: shipped_tsv}, language=b"zh-Hans")
        click(emu, NAMES_ALL)
        emu.set_player_weapon(emu.players[0], fe.WEAPON_VTABLE_LANCE)

        # 长枪 we03#1(中段突刺1，2) 与 we03#6(防御突刺) 在 FNV-1a 下键完全相同(0x3FBBBDF03D9007DF)。
        # 模拟两者写入完全相同的 9 字段(故意用碰撞键), 仅靠 PLAYER_HIT_APPLY 的 hit_idx 必须精准区分。
        if actions.HDP_DIR.is_dir():
            data = (actions.HDP_DIR / "pl_we03_hitdata.rHitDataPlayer").read_bytes()
            rec1 = data[16 + 56 * 1:16 + 56 * 2]
            shared_fields = {off: int.from_bytes(blob, "little") for off, blob in actions.object_slots(rec1)}
        else:
            shared_fields = dict(THIRD)

        hit1 = emu.swing(key=shared_fields, mv=20, seq=101, table_kind=1, hit_idx=1)
        emu.strike(60, hit=hit1, hitzone=50)
        self.assertEqual(names_in(step(emu)), ["中段突刺1，2"])
        settle(emu, 2.0)

        hit6 = emu.swing(key=shared_fields, mv=20, seq=102, table_kind=1, hit_idx=6)
        emu.strike(61, hit=hit6, hitzone=50)
        self.assertEqual(names_in(step(emu)), ["防御突刺"])
        settle(emu, 2.0)

        # 用户通过 ctx:XXXXXXXX 只改写 we03#6, 不影响共享同一 FNV 键的 we03#1!
        emu.files[USER_TABLE] = b"ctx:01031006 = Shield Poke | \xe7\x9b\xbe\xe6\x88\xb3\n"
        click(emu, LOAD_CUSTOM_NAMES)
        hit1b = emu.swing(key=shared_fields, mv=20, seq=103, table_kind=1, hit_idx=1)
        emu.strike(62, hit=hit1b, hitzone=50)
        hit6b = emu.swing(key=shared_fields, mv=20, seq=104, table_kind=1, hit_idx=6)
        emu.strike(63, hit=hit6b, hitzone=50)
        self.assertEqual(sorted(names_in(step(emu))), ["中段突刺1，2", "盾戳"])
        self.assertEqual(emu.fp_instructions, [])
        self.assertEqual(emu.fp_clobbers, [])

    def test_sns_destroyer_oil_mutation_and_ls_act_no_and_common_table(self):
        emu = plugin(language=b"zh-Hans")
        click(emu, NAMES_ALL)

        # 1. 片手剑重击刃药修改 hit+0x98 导致 FNV 键彻底失配(未收录), 精确上下文仍命中 we01:1:2 "横斩"
        emu.set_player_weapon(emu.players[0], fe.WEAPON_VTABLE_SNS)
        mutated = {**THIRD, 0x98: 0x3FA6_6666}
        hit_sns = emu.swing(key=mutated, mv=13, seq=201, table_kind=1, hit_idx=2)
        emu.strike(44, hit=hit_sns, hitzone=55)
        self.assertEqual(names_in(step(emu)), ["横斩"])
        settle(emu, 2.0)

        # 2. 太刀 we07:1:7 按玩家动作编号 act_no 精确区分 后袈裟斩(8) / 侧袈裟斩(28, 29, 默认99), 英文区分左右侧移
        emu.set_player_weapon(emu.players[0], fe.WEAPON_VTABLE_LS)
        cases = [
            (8, "后袈裟斩", "Fade Slash"),
            (28, "侧袈裟斩", "Left Sidestep Slash"),
            (29, "侧袈裟斩", "Right Sidestep Slash"),
            (99, "侧袈裟斩", "Sidestep Slash"),
        ]
        for seq_no, (act_no, expected_zh, _expected_en) in enumerate(cases, start=210):
            emu.set_player_action(emu.players[0], fe.ACT_ST_WEAPON, act_no)
            hit_ls = emu.swing(key=THIRD, mv=24, seq=seq_no, table_kind=1, hit_idx=7)
            emu.strike(70 + seq_no, hit=hit_ls, hitzone=55)
            self.assertEqual(names_in(step(emu)), [expected_zh], f"zh act_no={act_no}")
            settle(emu, 2.0)

        click(emu, LANG_EN)
        for seq_no, (act_no, _expected_zh, expected_en) in enumerate(cases, start=214):
            emu.set_player_action(emu.players[0], fe.ACT_ST_WEAPON, act_no)
            hit_ls = emu.swing(key=THIRD, mv=24, seq=seq_no, table_kind=1, hit_idx=7)
            emu.strike(70 + seq_no, hit=hit_ls, hitzone=55)
            self.assertEqual(names_in(step(emu)), [expected_en], f"en act_no={act_no}")
            settle(emu, 2.0)
        click(emu, LANG_GAME)

        # 3. 通用动作表 table_kind=0: 猎人踢腿(com:0:1) 与 猎猫踢击(airou_com:0:3)
        hit_kick = emu.swing(key=THIRD, mv=2, seq=220, table_kind=0, hit_idx=1)
        emu.strike(5, hit=hit_kick, hitzone=50)
        self.assertEqual(names_in(step(emu)), ["踢腿"])
        settle(emu, 2.0)

        emu.set_player_weapon(emu.players[0], fe.WEAPON_VTABLE_PROWLER)
        hit_cat = emu.swing(key=THIRD, mv=2, seq=221, table_kind=0, hit_idx=3)
        emu.strike(6, hit=hit_cat, hitzone=50)
        self.assertEqual(names_in(step(emu)), ["猎猫踢击"])
        self.assertEqual(emu.fp_instructions, [])
        self.assertEqual(emu.fp_clobbers, [])

    def test_ranged_shelling_bow_phial_kinsect_prowler_shells_and_seq_override(self):
        emu = plugin(language=b"zh-Hans")
        click(emu, NAMES_ALL)

        # 覆盖 7 类核心壳(含 s2 覆写 seq 与零 MV 强属性瓶爆)
        shell_cases = [
            (fe.SHELL_VTABLE_W04_000, 3, 0xFFFF, "LV1贯穿弹"),        # 轻/重弩 贯穿弹
            (fe.SHELL_VTABLE_W04_000, 95, 777, "超新星"),             # 重弩狩技 + s2 覆盖 hit+0x34 seq!
            (fe.SHELL_VTABLE_W09_000, 15, 0xFFFF, "龙击炮"),          # 铳枪 龙击炮
            (fe.SHELL_VTABLE_W10_000, 22, 0xFFFF, "渡鸦三飞"),        # 弓狩技
            (fe.SHELL_VTABLE_W14_003, 4, 0xFFFF, "超高出力强属性瓶爆"),  # 盾斧 强属性瓶(mv=0)
            (fe.SHELL_VTABLE_W13_000, 0, 0xFFFF, "操虫"),              # 操虫棍 猎虫
            (fe.SHELL_VTABLE_OT000, 36, 0xFFFF, "远程抢夺"),          # 猎猫 远程抢夺
            (fe.SHELL_VTABLE_OT001, 14, 0xFFFF, "特大桶爆弹"),        # 猎猫 特大桶爆弹
        ]
        for idx, (vt, hit_idx, seq_ov, expected_zh) in enumerate(shell_cases, start=300):
            hit_sh = emu.shoot(key=THIRD, mv=12, seq=idx, shell_vtable=vt, hit_idx=hit_idx, seq_override=seq_ov)
            emu.strike(80 + idx, hit=hit_sh, hitzone=50)
            self.assertEqual(names_in(step(emu)), [expected_zh], f"vt={vt:#x} idx={hit_idx}")
            settle(emu, 2.0)

        # 切到"仅特色招式"模式: 狩技/支援行动(超新星/渡鸦三飞/远程抢夺/特大桶爆弹)保留显示, 普通弹药/炮击/瓶爆隐藏
        click(emu, NAMES_SIGNATURE)
        hit_p1 = emu.shoot(key=THIRD, mv=9, seq=401, shell_vtable=fe.SHELL_VTABLE_W04_000, hit_idx=3)
        emu.strike(30, hit=hit_p1, hitzone=50)
        self.assertEqual(names_in(step(emu)), [])
        settle(emu, 2.0)

        hit_nova = emu.shoot(key=THIRD, mv=40, seq=402, shell_vtable=fe.SHELL_VTABLE_W04_000, hit_idx=95)
        emu.strike(200, hit=hit_nova, hitzone=50)
        self.assertEqual(names_in(step(emu)), ["超新星"])
        settle(emu, 2.0)

        # `@原名` 批量改名对远程/壳招式同样生效
        click(emu, NAMES_ALL)
        emu.files[USER_TABLE] = "@LV1贯穿弹 = 贯1\n@超新星 = 核爆\n".encode("utf-8")
        click(emu, LOAD_CUSTOM_NAMES)
        hit_p1b = emu.shoot(key=THIRD, mv=9, seq=403, shell_vtable=fe.SHELL_VTABLE_W04_000, hit_idx=3)
        emu.strike(31, hit=hit_p1b, hitzone=50)
        hit_novab = emu.shoot(key=THIRD, mv=40, seq=404, shell_vtable=fe.SHELL_VTABLE_W04_000, hit_idx=95)
        emu.strike(201, hit=hit_novab, hitzone=50)
        self.assertEqual(sorted(names_in(step(emu))), ["核爆", "贯1"])

        # 未知怪物壳虚表在关闭调试时仅做 1 次虚表读即跳过, 不报错、不碰浮点
        emu.queries.clear()
        emu.shoot(owner=emu.default_target, shot_kind=1, key=THIRD, mv=50, seq=405, shell_vtable=0x0179_0000, hit_idx=0)
        self.assertEqual(len(emu.queries), 1)
        self.assertEqual(emu.fp_instructions, [])
        self.assertEqual(emu.fp_clobbers, [])

    def test_item_and_siege_shell_sh_idx_disambiguation_and_names(self):
        """回归测试: pl_com_004(小桶爆弹 sh=0 vs 打上桶爆弹 sh=1 / 对巨龙爆弹 hit=4)、
        pl_com_001(火药岩 sh=5 vs 大炮炮弹 sh=9) 及弩炮/大炮/拘束弹/爆破异常/火山落石名称准确无冲突。"""
        emu = plugin(language=b"zh-Hans")
        click(emu, NAMES_ALL)

        cases = [
            # (vtable, hit_idx, sh_idx, expected_zh, expected_en)
            (fe.SHELL_VTABLE_PLCOM_004, 0, 0, "小桶爆弹", "Barrel Bomb S"),
            (fe.SHELL_VTABLE_PLCOM_004, 0, 1, "打上桶爆弹", "Bounce Bomb"),
            (fe.SHELL_VTABLE_PLCOM_004, 0, None, "小桶爆弹", "Barrel Bomb S"),
            (fe.SHELL_VTABLE_PLCOM_004, 2, 2, "打上桶爆弹G", "Bounce Bomb+"),
            (fe.SHELL_VTABLE_PLCOM_004, 4, 3, "对巨龙爆弹", "Anti-dragon Bomb"),
            (fe.SHELL_VTABLE_PLCOM_005, 0, 0, "大桶爆弹", "Barrel Bomb L"),
            (fe.SHELL_VTABLE_PLCOM_005, 2, 1, "大桶爆弹G", "Barrel Bomb L+"),
            (fe.SHELL_VTABLE_PLCOM_001, 0, 5, "火药岩", "Powderstone"),
            (fe.SHELL_VTABLE_PLCOM_001, 0, 9, "大炮炮弹", "Cannon Ammo"),
            (fe.SHELL_VTABLE_PLCOM_007, 0, 0, "爆破异常爆炸", "Blastblight"),
            (fe.SHELL_VTABLE_PLCOM_008, 0, 0, "弩炮弹", "Ballista Ammo"),
            (fe.SHELL_VTABLE_PLCOM_008, 1, 1, "陈旧的弩炮弹", "Timeworn Ballista Shot"),
            (fe.SHELL_VTABLE_PLCOM_009, 0, 0, "单发型拘束弹", "One-shot Binder"),
            (fe.SHELL_VTABLE_PLCOM_009, 1, 1, "拘束用弩炮弹", "Ballista Binder"),
            (fe.SHELL_VTABLE_PLCOM_011, 0, 0, "巨龙炮", "Demolisher"),
            (fe.SHELL_VTABLE_PLCOM_011, 1, 1, "大炮炮弹", "Cannon Ammo"),
            (fe.SHELL_VTABLE_PLCOM_011, 2, 2, "击龙枪", "Dragonator"),
            (fe.SHELL_VTABLE_ST002, 0, 0, "环境伤害", "Stage Hazard"),
            (fe.SHELL_VTABLE_ST003, 0, 0, "火山落石", "Volcanic Rock"),
        ]
        for seq_no, (vt, hit_idx, sh_idx, expected_zh, expected_en) in enumerate(cases, start=500):
            with self.subTest(vt=hex(vt), hit_idx=hit_idx, sh_idx=sh_idx):
                hit_sh = emu.shoot(key=THIRD, mv=20, seq=seq_no, shell_vtable=vt, hit_idx=hit_idx, sh_idx=sh_idx)
                emu.strike(20, hit=hit_sh, uses_hitzone=False)
                click(emu, LANG_ZH)
                self.assertEqual(names_in(step(emu)), [expected_zh])
                click(emu, LANG_EN)
                self.assertEqual(names_in(step(emu)), [expected_en])
                settle(emu, 2.0)

        self.assertEqual(emu.fp_instructions, [])
        self.assertEqual(emu.fp_clobbers, [])


class StatusAndElementSplit(unittest.TestCase):
    """毒 / 爆破异常伤害飘字，以及实验性物理+属性拆分显示开关。"""

    def test_poison_and_blast_popups_in_en_and_zh(self):
        emu = plugin(language=b"zh-Hans")
        click(emu, NAMES_OFF)  # 即使关闭了普通招式名，毒/爆破伤害也始终显示名称
        click(emu, FOLD_BURST_NAMES, True)
        emu.poison_tick(24, pos=(0.0, 0.0, 10.0))
        emu.blast_proc(120, part=2, pos=(2.0, 0.0, 10.0), before_part_dmg=45)
        draws = step(emu)
        self.assertIn("毒", texts(draws))
        self.assertIn("24", texts(draws))
        self.assertIn("爆破", texts(draws))
        self.assertIn("120", texts(draws))
        # 切换为英文，活飘字实时跟着变英文
        click(emu, LANG_EN)
        draws_en = step(emu)
        self.assertIn("Poison", texts(draws_en))
        self.assertIn("Blast", texts(draws_en))

    def test_poison_and_blast_ignore_zero_damage_and_log_diagnostics(self):
        emu = plugin(language=b"en-US")
        click(emu, DIAGNOSTIC, True)
        emu.poison_tick(0)
        emu.blast_proc(0, part=1, before_part_dmg=50)
        self.assertEqual(texts(step(emu)), [])
        emu.poison_tick(15)
        emu.blast_proc(100, part=3, before_part_dmg=20)
        draws = step(emu)
        self.assertEqual(set(texts(draws)), {"毒", "15", "爆破", "100"})
        diag = [line for line in logs(emu, "[dmgtext] hit ") if "from=poison" in line or "from=blast" in line]
        self.assertEqual(len(diag), 2)
        self.assertTrue(any("from=poison" in line and "dmg=15" in line for line in diag))
        self.assertTrue(any("from=blast" in line and "dmg=100" in line and "part=3" in line for line in diag))
        self.assertEqual(emu.fp_instructions, [])
        self.assertEqual(emu.fp_clobbers, [])

    def test_split_element_damage_toggle_formatting_and_persistence(self):
        emu = plugin(NAMED, language=b"zh-Hans")
        # 默认关闭：带属性伤害仍只显示总伤害
        emu.strike(51, key=SLASH, phys_raw=41, elem_raw=10, elem_type=fe.DMG_TYPE_FIRE, affinity=0, hitzone=60)
        self.assertIn("51", texts(step(emu)))
        self.assertNotIn("(41+10)", texts(step(emu)))
        self.assertNotIn("(物:41/属:10)", texts(step(emu)))

        # 开启实验性拆分开关：默认完整格式 `(物:44/属:11)`(默认 100% = 24px 走招式名字体), 五属性均完整记录
        click(emu, SPLIT_ELEM, True)
        click(emu, LAYOUT_INLINE)
        click(emu, DIAGNOSTIC, True)
        for idx, (etype, label) in enumerate((
            (fe.DMG_TYPE_FIRE, "fire"),
            (fe.DMG_TYPE_WATER, "water"),
            (fe.DMG_TYPE_THUNDER, "thunder"),
            (fe.DMG_TYPE_ICE, "ice"),
            (fe.DMG_TYPE_DRAGON, "dragon"),
        )):
            emu.strike(55 + idx, key=SLASH, phys_raw=44, elem_raw=11 + idx, elem_type=etype,
                       affinity=0, hitzone=60, pos=(idx * 0.8 - 1.6, 0.0, 10.0))
        emu.strike(112, key=SLASH, phys_raw=96, elem_raw=16, elem_type=fe.DMG_TYPE_ICE,
                   affinity=2, hitzone=60, pos=(-1.0, 1.0, 10.0))
        emu.strike(60, key=SLASH, phys_raw=60, elem_raw=0, affinity=0, hitzone=60, pos=(0.0, 1.0, 10.0))
        # 防御率缩放场景(total != phys_raw + elem_raw)：按比例拆分且严格保证 phys + elem == total
        emu.strike(73, key=SLASH, phys_raw=85, elem_raw=15, elem_type=fe.DMG_TYPE_THUNDER,
                   affinity=0, hitzone=60, pos=(0.0, -1.0, 10.0))
        full_draws = step(emu)
        draws = texts(full_draws)
        self.assertIn("55", draws)
        self.assertIn("(物:44/属:11)", draws)
        self.assertIn("(物:44/属:15)", draws)  # 龙属性第 5 击
        self.assertIn("112!", draws)
        self.assertIn("(物:96/属:16)", draws)
        self.assertIn("60", draws)
        self.assertNotIn("(物:60/属:0)", draws)
        # 73 * 15 / 100 = 10.95 -> elem=11, phys=62, 62 + 11 == 73
        self.assertIn("73", draws)
        self.assertIn("(物:62/属:11)", draws)
        self.assertEqual(body(full_draws, "(物:44/属:11)")["font"], "dmgtext-name.ttf")
        self.assertEqual(body(full_draws, "(物:44/属:11)")["px"], 24.0)
        self.assertEqual(body(full_draws, "55")["px"], 42.0)
        # 诊断日志记录全部五种属性种类
        diag = logs(emu, "[dmgtext] hit ")
        for label in ("fire", "water", "thunder", "ice", "dragon"):
            self.assertTrue(any(f"etype={label}" in line for line in diag), label)

        # 独立调节物理/属性拆分字号到 150%: 完整模式变 36px, 不影响主数字(弱点 42px)
        click(emu, SPLIT_SIZE, 150)
        resized = step(emu)
        self.assertEqual(body(resized, "(物:44/属:11)")["px"], 36.0)
        self.assertEqual(body(resized, "55")["px"], 42.0)
        # 下一帧命中布局缓存，不再重复测量
        emu.measures.clear()
        step(emu)
        self.assertEqual(emu.measures, [])

        # 切换招式名语言为英文时，完整模式同步变为 (P:44/E:11)
        click(emu, LANG_EN)
        self.assertIn("(P:44/E:11)", texts(step(emu)))
        click(emu, LANG_GAME)

        # 切换为紧凑格式：纯 ASCII `(44+11)` 复用数字字体(150% = 30px), 五属性各自独立着色
        click(emu, SPLIT_STYLE_COMPACT)
        compact_draws = step(emu)
        self.assertIn("(44+11)", texts(compact_draws))
        self.assertIn("(62+11)", texts(compact_draws))
        fire_split = body(compact_draws, "(44+11)")
        water_split = body(compact_draws, "(44+12)")
        dragon_split = body(compact_draws, "(44+15)")
        self.assertEqual(fire_split["font"], "dmgtext-num.ttf")
        self.assertEqual(fire_split["px"], 30.0)
        self.assertEqual(len({rgb(fire_split), rgb(water_split), rgb(dragon_split)}), 3)

        # 持久化到 INI 并重新加载后保持紧凑模式与 150% 字号
        settle(emu, 3)
        ini_text = emu.files[INI].decode("utf-8")
        self.assertIn("split_element_damage = 1", ini_text)
        self.assertIn("split_style = compact", ini_text)
        self.assertIn("split_size = 150", ini_text)
        reloaded = plugin({**NAMED, INI: emu.files[INI]}, language=b"zh-Hans")
        self.assertEqual(settings(reloaded)[SPLIT_ELEM], 1)
        self.assertEqual(settings(reloaded)[SPLIT_STYLE_GROUP], "Compact (12+3)")
        self.assertEqual(settings(reloaded)[SPLIT_SIZE], 150)
        reloaded.strike(55, key=SLASH, phys_raw=40, elem_raw=15, elem_type=fe.DMG_TYPE_WATER)
        reloaded_draws = step(reloaded)
        self.assertIn("55", texts(reloaded_draws))
        self.assertIn("(40+15)", texts(reloaded_draws))
        self.assertEqual(body(reloaded_draws, "(40+15)")["px"], 30.0)

    def test_type_damage_adds_zero_memory_queries(self):
        emu = plugin()
        emu.queries.clear()
        emu.strike(97, phys_raw=85, elem_raw=12)
        self.assertLessEqual(len(emu.queries), 10)
        self.assertEqual(emu.fp_instructions, [])
        self.assertEqual(emu.fp_clobbers, [])


class HuntStats(unittest.TestCase):
    def test_live_hud_disabled_by_default_and_shows_hitspots_phys_elem_in_en_and_zh(self):
        emu = plugin(FONTS)
        # 默认关闭游戏内统计悬浮窗, 但后台仍持续记录命中
        emu.strike(100, hitzone=65, part=0, affinity=2, phys_raw=80, elem_raw=20, elem_type=fe.DMG_TYPE_FIRE)
        draws_off = step(emu)
        self.assertFalse(any("Hunt Stats" in d["text"] or "任务统计" in d["text"] for d in draws_off))

        # 开启游戏内实时统计窗口, 再补几击(非弱点水属性 + 毒 + 爆破); 默认招式名语言为中文, 悬浮窗默认中文
        click(emu, STATS_HUD, 1)
        emu.strike(50, hitzone=30, part=2, affinity=0, phys_raw=30, elem_raw=20, elem_type=fe.DMG_TYPE_WATER)
        emu.poison_tick(25)
        emu.blast_proc(125, part=3)
        draws_zh = step(emu)
        hud_lines = [d for d in draws_zh if any(
            k in d["text"] for k in ("任务统计", "物理 ", "打点 ", "肉质", "毒伤  ", "爆破  ")
        )]
        zh_texts = [d["text"] for d in hud_lines]
        self.assertTrue(any("任务统计 | 4击  总伤 300  会心 50.0%" in t for t in zh_texts), zh_texts)
        self.assertTrue(any("物理 110(36.7%)  属性 40(13.3%)  异常 150(50.0%)" in t for t in zh_texts), zh_texts)
        self.assertTrue(any("躯干 肉质65[弱]" in t for t in zh_texts), zh_texts)
        self.assertTrue(any("右翼 肉质30" in t for t in zh_texts), zh_texts)
        self.assertTrue(any("毒伤  1次" in t for t in zh_texts), zh_texts)
        self.assertTrue(any("左脚 爆破" in t for t in zh_texts), zh_texts)
        # 悬浮窗全部文本固定单一整数字号, 不刷图集
        hud_pxs = {d["px"] for d in hud_lines}
        self.assertEqual(len(hud_pxs), 1)
        only_px = next(iter(hud_pxs))
        self.assertEqual(only_px, float(int(only_px)))

        # 切换招式名语言为英文时, 悬浮窗同步显示英文
        click(emu, LANG_EN)
        draws_en = step(emu)
        en_lines = [d for d in draws_en if any(
            k in d["text"] for k in ("Hunt Stats", "Phys ", "Spots Weak", "HZ ", "Poison  ", "Blast  ")
        )]
        hud_texts = [d["text"] for d in en_lines]
        # 总伤 300 = 物理 110 (36.7%) + 属性 40 (13.3%) + 异常 150 (50.0%); 4 击, 2 次攻击中 1 次会心 (50.0%)
        self.assertTrue(any("Hunt Stats | 4 hits  Dmg 300  Crit 50.0%" in t for t in hud_texts), hud_texts)
        self.assertTrue(any("Phys 110(36.7%)  Elem 40(13.3%)  Status 150(50.0%)" in t for t in hud_texts), hud_texts)
        self.assertTrue(any("Spots Weak 1 (25.0%/33.3% dmg)  Non-weak 1 (25.0%)  Fixed/St 2" in t for t in hud_texts), hud_texts)
        self.assertTrue(any("Torso HZ 65[W]" in t and "100 (33.3%)" in t for t in hud_texts), hud_texts)
        self.assertTrue(any("Wing (Right) HZ 30" in t and "50 (16.7%)" in t for t in hud_texts), hud_texts)
        self.assertTrue(any("Poison  " in t and "25 (8.3%)" in t for t in hud_texts), hud_texts)
        self.assertTrue(any("Foot (Left) Blast" in t and "125 (41.7%)" in t for t in hud_texts), hud_texts)

    def test_stats_others_filters_non_local_hits(self):
        emu = plugin(FONTS)
        click(emu, STATS_HUD, 1)
        emu.strike(100, hitzone=60, part=0, owner=emu.players[0])
        emu.strike(200, hitzone=60, part=0, owner=emu.players[1])
        draws = step(emu)
        self.assertTrue(any("任务统计 | 1击  总伤 100" in d["text"] for d in draws), texts(draws))

        click(emu, STATS_OTHERS, 1)
        emu.strike(200, hitzone=60, part=0, owner=emu.players[1])
        draws = step(emu)
        self.assertTrue(any("任务统计 | 2击  总伤 300" in d["text"] for d in draws), texts(draws))

    def test_quest_lifecycle_archives_last_hunt_logs_review_and_protects_zero_hit_reset(self):
        emu = plugin({**FONTS, MENU_FONT: b"menu-cjk"})
        emu.put32(emu.players[0], fe.MAIN + fe.WEAPON_VTABLE_LS)
        # 先停在集会所: 未进任务不画实时统计窗口
        emu.set_quest_state(on_map=False, phase=0, status=0, quest_id=0)
        click(emu, "custom_damage_text_stats_hud", 1)
        settle(emu, 3.5)  # 超过 3 秒预览期
        self.assertFalse(any("任务统计" in d["text"] or "Hunt Stats" in d["text"] for d in step(emu)))

        # 进入 101 号任务(太刀 we07), 造成多段命中(含换区不清空)
        emu.set_quest_state(on_map=True, phase=1, status=2, quest_id=101, quest_data=0x4000_1000)
        step(emu)
        emu.strike(120, hitzone=65, part=0, affinity=2, phys_raw=90, elem_raw=30, elem_type=fe.DMG_TYPE_FIRE)
        emu.strike(80, hitzone=65, part=0, affinity=0, phys_raw=60, elem_raw=20, elem_type=fe.DMG_TYPE_FIRE)
        step(emu)
        # 换区(phase=2, status=8): 统计继续累计
        emu.set_quest_state(on_map=True, phase=2, status=8, quest_id=101, quest_data=0x4000_1000)
        step(emu)
        emu.set_quest_state(on_map=True, phase=1, status=2, quest_id=101, quest_data=0x4000_1000)
        emu.strike(50, hitzone=25, part=4, affinity=1, phys_raw=50, elem_raw=0)
        emu.poison_tick(25)
        draws_live = step(emu)
        self.assertTrue(any("任务统计 | 4击  总伤 275" in d["text"] for d in draws_live), texts(draws_live))

        # 任务完成(phase=3, status=3): 停止累计伤害, 但只要还在任务地图上, 实时数据与窗口继续正常显示
        emu.logs.clear()
        emu.set_quest_state(on_map=True, phase=3, status=3, quest_id=101, quest_data=0x4000_1000)
        draws_ended = step(emu)
        self.assertTrue(any("任务统计 | 4击  总伤 275" in d["text"] for d in draws_ended), texts(draws_ended))
        self.assertEqual(logs(emu, "[dmgtext] hunt_stats summary"), [])

        # 怪物死亡后的攻击不再累计, 也不提前归档上一局
        emu.strike(999, hitzone=80, part=1, affinity=2)
        draws_frozen = step(emu)
        self.assertTrue(any("任务统计 | 4击  总伤 275" in d["text"] for d in draws_frozen), texts(draws_frozen))
        self.assertEqual(logs(emu, "[dmgtext] hunt_stats summary"), [])

        # 进入结算画面(仍在任务流程中, 尚未回集会所): 悬浮窗隐藏, 但仍不归档
        emu.set_quest_state(on_map=False, phase=3, status=3, quest_id=101)
        draws_results = step(emu)
        self.assertFalse(any("任务统计" in d["text"] or "Hunt Stats" in d["text"] for d in draws_results), texts(draws_results))
        self.assertEqual(logs(emu, "[dmgtext] hunt_stats summary"), [])

        # 回到集会所(任务对象空闲): 这时才归档为上一局并写入结构化 Forge 日志
        emu.set_quest_state(on_map=False, phase=0, status=0, quest_id=0)
        step(emu)
        summary_logs = logs(emu, "[dmgtext] hunt_stats summary")
        self.assertEqual(len(summary_logs), 1)
        self.assertIn("outcome=clear quest=101 weapon=we07", summary_logs[0])
        self.assertIn("hits=4 atk=3 dmg=275 phys=200(72.7%) elem=50(18.2%) status=25(9.1%)", summary_logs[0])
        self.assertIn("crit=1/3(33.3%) feeble=1(33.3%)", summary_logs[0])
        hz_logs = logs(emu, "[dmgtext] hunt_stats hitzone")
        self.assertEqual(len(hz_logs), 1)
        self.assertIn("weak=2(50.0%,dmg=200,72.7%)", hz_logs[0])
        self.assertIn("elem_detail=fire:50", hz_logs[0])
        spot_logs = logs(emu, "[dmgtext] hunt_stats spot ")
        self.assertEqual(len(spot_logs), 3)
        self.assertIn("spot #1 part=Torso hz=65(weak) hits=2(50.0%) dmg=200(72.7%)", spot_logs[0])

        # 已回到集会所后误打小怪: 不改写已归档统计, 也不重复打日志
        emu.strike(999, hitzone=80, part=1, affinity=2)
        step(emu)
        self.assertEqual(len(logs(emu, "[dmgtext] hunt_stats summary")), 1)

        # 集会所内: 悬浮窗自动隐藏, 但 Forge 菜单(中文与英文)完整保留上一局复盘
        self.assertFalse(any("任务统计" in d["text"] or "Hunt Stats" in d["text"] for d in step(emu)))
        zh_menu = menu_texts(emu)
        self.assertTrue(any("任务完成 | 任务 #101 | we07" in t for t in zh_menu), zh_menu)
        self.assertTrue(any("物理 200 (72.7%) | 属性 50 (18.2%) | 异常 25 (9.1%)" in t for t in zh_menu), zh_menu)
        self.assertTrue(any("火 50 | 毒 25 (1次)" in t for t in zh_menu), zh_menu)
        self.assertTrue(any("躯干 (肉质 65 [弱]) | 2次 (50.0%) | 200伤 (72.7%)" in t for t in zh_menu), zh_menu)

        # 切到英文菜单也能完整复盘上一局
        click(emu, "custom_damage_text_menu_language", 0)
        en_menu = menu_texts(emu)
        self.assertTrue(any("Cleared | Quest #101 | we07" in t for t in en_menu), en_menu)
        self.assertTrue(any("Physical 200 (72.7%) | Element 50 (18.2%) | Status 25 (9.1%)" in t for t in en_menu), en_menu)
        self.assertTrue(any("Torso (HZ 65 [Weak]) | 2 hits (50.0%) | 200 dmg (72.7%)" in t for t in en_menu), en_menu)

        # 集会所微调悬浮窗坐标触发 3 秒定位预览, 过期后恢复隐藏
        click(emu, STATS_X, 20)
        preview_draws = step(emu)
        self.assertTrue(any("任务统计(预览)" in d["text"] for d in preview_draws), texts(preview_draws))
        self.assertFalse(any("4击" in d["text"] or "总伤 275" in d["text"] for d in preview_draws), texts(preview_draws))
        settle(emu, 3.2)
        self.assertFalse(any("任务统计" in d["text"] or "Hunt Stats" in d["text"] for d in step(emu)))

        # 新进 202 号任务 0 命中直接放弃: 不覆盖 101 号任务的真实上一局复盘
        emu.set_quest_state(on_map=True, phase=1, status=2, quest_id=202, quest_data=0x4000_2000)
        step(emu)
        emu.set_quest_state(on_map=True, phase=3, status=6, quest_id=202, quest_data=0x4000_2000)
        step(emu)
        emu.set_quest_state(on_map=False, phase=0, status=0, quest_id=0)
        step(emu)
        self.assertTrue(any("Cleared | Quest #101 | we07" in t for t in menu_texts(emu)))
        self.assertEqual(len(logs(emu, "[dmgtext] hunt_stats summary")), 1)

        # 203 号任务打中后放弃: 更新上一局为 203 号任务并记录日志
        emu.set_quest_state(on_map=True, phase=1, status=2, quest_id=203, quest_data=0x4000_3000)
        step(emu)
        emu.strike(60, hitzone=45, part=1, affinity=0, phys_raw=60, elem_raw=0)
        draws_203 = step(emu)
        self.assertTrue(any("任务统计 | 1击  总伤 60" in d["text"] for d in draws_203), texts(draws_203))
        emu.set_quest_state(on_map=True, phase=3, status=6, quest_id=203, quest_data=0x4000_3000)
        draws_203_end = step(emu)
        self.assertTrue(any("任务统计 | 1击  总伤 60" in d["text"] for d in draws_203_end), texts(draws_203_end))
        emu.set_quest_state(on_map=False, phase=0, status=0, quest_id=0)
        step(emu)
        summary_logs = logs(emu, "[dmgtext] hunt_stats summary")
        self.assertEqual(len(summary_logs), 2)
        self.assertIn("outcome=abandon quest=203", summary_logs[1])
        self.assertTrue(any("Abandoned | Quest #203" in t for t in menu_texts(emu)))

    def test_ending_freezes_accumulation_keeps_live_hud_and_menu_swaps_order(self):
        emu = plugin({**FONTS, MENU_FONT: b"menu-cjk"})
        emu.put32(emu.players[0], fe.MAIN + fe.WEAPON_VTABLE_LS)
        click(emu, "custom_damage_text_stats_hud", 1)
        settle(emu, 3.5)
        emu.set_quest_state(on_map=True, phase=1, status=2, quest_id=401, quest_data=0x4000_4100)
        step(emu)
        emu.strike(100, hitzone=60, part=0, affinity=2, phys_raw=80, elem_raw=20, elem_type=fe.DMG_TYPE_FIRE)
        step(emu)

        # 最后一击先入队、随后同帧进入任务完成: 冻结前的命中应保留, 之后不再累计
        emu.strike(50, hitzone=60, part=0, phys_raw=50, elem_raw=0)
        emu.set_quest_state(on_map=True, phase=3, status=3, quest_id=401, quest_data=0x4000_4100)
        emu.logs.clear()
        draws_dead = step(emu)
        self.assertTrue(any("任务统计 | 2击  总伤 150" in d["text"] for d in draws_dead), texts(draws_dead))
        self.assertEqual(logs(emu, "[dmgtext] hunt_stats summary"), [])

        emu.strike(999, hitzone=75, part=1, affinity=2)
        draws_after = step(emu)
        self.assertTrue(any("任务统计 | 2击  总伤 150" in d["text"] for d in draws_after), texts(draws_after))
        self.assertEqual(logs(emu, "[dmgtext] hunt_stats summary"), [])

        # Forge 菜单: 本局实时统计排在上一局复盘之前并默认展开
        widgets = emu.menu()
        cur_idx = next(i for i, w in enumerate(widgets)
                       if w[0] == "tree" and "custom_damage_text_stats_current" in w[1])
        last_idx = next(i for i, w in enumerate(widgets)
                        if w[0] == "tree" and "custom_damage_text_stats_last" in w[1])
        self.assertLess(cur_idx, last_idx)
        self.assertEqual(emu.tree_flags[widgets[cur_idx][1]], 32)
        self.assertEqual(emu.tree_flags[widgets[last_idx][1]], 0)
        zh_menu = menu_texts(emu)
        self.assertTrue(any("任务完成 | 任务 #401 | we07" in t for t in zh_menu), zh_menu)
        self.assertTrue(any("暂无上一局狩猎记录" in t for t in zh_menu), zh_menu)

        # 进入结算画面还不算上一盘; 回到集会所空闲后才归档并写入日志
        emu.set_quest_state(on_map=False, phase=3, status=3, quest_id=401)
        draws_results = step(emu)
        self.assertFalse(any("任务统计" in d["text"] for d in draws_results), texts(draws_results))
        self.assertEqual(logs(emu, "[dmgtext] hunt_stats summary"), [])
        self.assertTrue(any("暂无上一局狩猎记录" in t for t in menu_texts(emu)))

        emu.set_quest_state(on_map=False, phase=0, status=0, quest_id=0)
        step(emu)
        summary_logs = logs(emu, "[dmgtext] hunt_stats summary")
        self.assertEqual(len(summary_logs), 1)
        self.assertIn("outcome=clear quest=401 weapon=we07", summary_logs[0])
        self.assertIn("hits=2 atk=2 dmg=150", summary_logs[0])
        zh_menu_hub = menu_texts(emu)
        self.assertTrue(any("任务完成 | 任务 #401 | we07" in t for t in zh_menu_hub), zh_menu_hub)
        self.assertFalse(any("暂无上一局狩猎记录" in t for t in zh_menu_hub))

    def test_menu_log_review_and_clear_current_buttons(self):
        emu = plugin(FONTS)
        emu.logs.clear()
        # 无数据时点输出复盘: 不打统计日志, 弹出空提示
        click(emu, STATS_LOG, True)
        self.assertIn("No hunt data to log yet.", menu_texts(emu))
        self.assertEqual(logs(emu, "[dmgtext] hunt_stats summary"), [])

        # 本局命中后点输出复盘 -> 写入日志并显示成功提示
        emu.strike(90, hitzone=50, part=0, phys_raw=70, elem_raw=20, elem_type=fe.DMG_TYPE_THUNDER)
        step(emu)
        click(emu, STATS_LOG, True)
        self.assertIn("Hunt review written to Forge log.", menu_texts(emu))
        summary_logs = logs(emu, "[dmgtext] hunt_stats summary")
        self.assertEqual(len(summary_logs), 1)
        self.assertIn("dmg=90 phys=70(77.8%) elem=20(22.2%)", summary_logs[0])

        # 清空本局统计后, 当前计数归零
        click(emu, STATS_CLEAR, True)
        self.assertIn("No hits recorded in current hunt yet.", menu_texts(emu))

    def test_stats_settings_persist_and_reset_keeps_last_review(self):
        emu = plugin(FONTS)
        emu.set_quest_state(on_map=True, phase=1, status=2, quest_id=301, quest_data=0x4000_4000)
        step(emu)
        emu.strike(100, hitzone=55, part=0)
        step(emu)
        emu.set_quest_state(on_map=True, phase=3, status=3, quest_id=301, quest_data=0x4000_4000)
        step(emu)
        emu.set_quest_state(on_map=False, phase=0, status=0, quest_id=0)
        step(emu)

        emu.menu(**{STATS_HUD: 1, STATS_OTHERS: 1})
        emu.menu(**{STATS_X: 65, STATS_Y: 18, STATS_SIZE: 120})
        settle(emu, 3)
        ini_text = emu.files[INI].decode("utf-8")
        self.assertIn("[stats]\nstats_hud = 1\nstats_others = 1\nstats_x = 65\nstats_y = 18\nstats_size = 120\n", ini_text)
        self.assertLess(ini_text.index("[stats]"), ini_text.index("[debug]"))
        self.assertLess(ini_text.index("[debug]"), ini_text.index("[menu]"))
        self.assertTrue(ini_text.rstrip().endswith("menu_language = 1"))

        reloaded = plugin({**FONTS, INI: emu.files[INI]})
        self.assertEqual(settings(reloaded)[STATS_HUD], 1)
        self.assertEqual(settings(reloaded)[STATS_OTHERS], 1)
        self.assertEqual(settings(reloaded)[STATS_X], 65)
        self.assertEqual(settings(reloaded)[STATS_Y], 18)
        self.assertEqual(settings(reloaded)[STATS_SIZE], 120)

        # 恢复默认: 统计设置回到默认, 但已归档的上一局复盘保持不变
        emu.menu(**{RESET: True})
        emu.menu(**{RESET_CONFIRM: True})
        self.assertEqual(settings(emu)[STATS_HUD], 0)
        self.assertEqual(settings(emu)[STATS_OTHERS], 0)
        self.assertTrue(any("Cleared | Quest #301" in t for t in menu_texts(emu)))
        self.assertEqual(emu.fp_instructions, [])
        self.assertEqual(emu.fp_clobbers, [])

    def test_loading_screen_phase0_does_not_block_hunt_tracking_or_quest_reset(self):
        """回归测试: 真实游戏读盘(NowLoading)会先置 quest_data != 0、phase = 0、status = 2,
        进图后才切到 phase = 1。此前读盘帧提前污染 on_map/last_quest_data 导致整局 current_archived 卡死为 true,
        实时统计和上一局复盘全部为空。"""
        emu = plugin({**FONTS, MENU_FONT: b"menu-cjk"})
        emu.put32(emu.players[0], fe.MAIN + fe.WEAPON_VTABLE_LS)
        # 1. 集会所待机(归档空闲)
        emu.set_quest_state(on_map=False, phase=0, status=0, quest_id=0)
        click(emu, "custom_damage_text_stats_hud", 1)
        settle(emu, 3.5)
        self.assertFalse(any("任务统计" in d["text"] for d in step(emu)))

        # 2. 柜台接任务后尚未出发(quest_data!=0, phase=0, status=0): HUD 保持隐藏
        emu.set_quest_state(on_map=True, phase=0, status=0, quest_id=1011028, quest_data=0x4000_9000)
        self.assertFalse(any("任务统计" in d["text"] for d in step(emu)))

        # 3. 真实读盘帧(NowLoading: quest_data!=0, phase=0, status=2 持续多帧): HUD 保持隐藏且不毒化状态
        emu.set_quest_state(on_map=True, phase=0, status=2, quest_id=1011028, quest_data=0x4000_9000)
        for _ in range(5):
            self.assertFalse(any("任务统计" in d["text"] for d in step(emu)))

        # 4. 进图首帧(sQuest::update 0x39FD88 把 phase 从 0 切到 1): 必须解除归档并正常记录全部命中
        emu.set_quest_state(on_map=True, phase=1, status=2, quest_id=1011028, quest_data=0x4000_9000)
        step(emu)
        emu.set_enemy_form(emu.default_target, 0x0001)  # Rathian
        emu.strike(120, hitzone=90, part=6, affinity=2, phys_raw=100, elem_raw=20, elem_type=fe.DMG_TYPE_DRAGON)
        emu.strike(60, hitzone=44, part=3, affinity=0, phys_raw=60, elem_raw=0)
        emu.strike(50, hitzone=44, part=4, affinity=0, phys_raw=50, elem_raw=0)
        draws_live = step(emu)
        live_texts = texts(draws_live)
        self.assertTrue(any("任务统计 | 3击  总伤 230" in t for t in live_texts), live_texts)
        self.assertTrue(any("头 肉质90[弱]" in t for t in live_texts), live_texts)
        self.assertTrue(any("左脚 肉质44" in t for t in live_texts), live_texts)
        self.assertTrue(any("右脚 肉质44" in t for t in live_texts), live_texts)
        zh_menu_live = menu_texts(emu)
        self.assertTrue(any("进行中 | 任务 #1011028 | we07" in t for t in zh_menu_live), zh_menu_live)
        self.assertTrue(any("头 (肉质 90 [弱]) | 1次" in t for t in zh_menu_live), zh_menu_live)

        # 5. quest-reset 快速重开同一任务(即使 quest_data 地址复用、quest_id 相同、且经过 phase=0 读盘):
        #    先回集会所归档上一局, 再进第二局必须从 0 正常记录
        emu.logs.clear()
        emu.set_quest_state(on_map=True, phase=3, status=6, quest_id=1011028, quest_data=0x4000_9000)
        step(emu)
        # 模拟 quest-reset 立即放弃回集会所(即使 phase/status 残留为 1/2 只要 quest_data==0 也应归档)
        emu.set_quest_state(on_map=False, phase=1, status=2, quest_id=0)
        step(emu)
        first_logs = logs(emu, "[dmgtext] hunt_stats summary")
        self.assertEqual(len(first_logs), 1)
        self.assertIn("outcome=abandon quest=1011028 weapon=we07", first_logs[0])
        self.assertIn("hits=3 atk=3 dmg=230", first_logs[0])
        zh_menu_hub = menu_texts(emu)
        self.assertTrue(any("放弃任务 | 任务 #1011028 | we07" in t for t in zh_menu_hub), zh_menu_hub)

        # 第二局同任务同 quest_data 地址 + 经过 phase=0 读盘
        emu.set_quest_state(on_map=True, phase=0, status=2, quest_id=1011028, quest_data=0x4000_9000)
        step(emu)
        emu.set_quest_state(on_map=True, phase=1, status=2, quest_id=1011028, quest_data=0x4000_9000)
        step(emu)
        emu.strike(88, hitzone=65, part=7, affinity=2, phys_raw=88, elem_raw=0)  # Tail -> 尾巴
        draws_run2 = texts(step(emu))
        self.assertTrue(any("任务统计 | 1击  总伤 88" in t for t in draws_run2), draws_run2)
        self.assertTrue(any("尾巴 肉质65[弱]" in t for t in draws_run2), draws_run2)

        # 6. 兜底验证: 若某特殊任务在 quest_data!=0、phase=0、status=2 下就产生真实命中, 自动解除归档不丢数据
        emu.set_quest_state(on_map=False, phase=0, status=0, quest_id=0)
        step(emu)
        emu.set_quest_state(on_map=True, phase=0, status=2, quest_id=9999, quest_data=0x4000_A000)
        step(emu)
        emu.strike(77, hitzone=55, part=6, affinity=0, phys_raw=77, elem_raw=0)
        draws_fallback = texts(step(emu))
        self.assertTrue(any("任务统计 | 1击  总伤 77" in t for t in draws_fallback), draws_fallback)

    def test_body_part_names_split_per_part_and_cover_corrected_and_small_monsters(self):
        emu = plugin({**FONTS, MENU_FONT: b"menu-cjk"})
        click(emu, "custom_damage_text_stats_hud", 1)
        settle(emu, 0.1)

        def hud_now():
            return [draw["text"] for draw in step(emu)]

        # Rathian(em001_00 = 0x0001): 同肉质的不同部位分别独立统计, 部位名称置于最前。
        emu.set_enemy_form(emu.default_target, 0x0001)
        emu.strike(100, hitzone=65, part=6)  # Head -> 头
        emu.strike(50, hitzone=65, part=3)   # Foot (Left) -> 左脚
        emu.strike(40, hitzone=65, part=4)   # Foot (Right) -> 右脚
        zh_hud = hud_now()
        self.assertTrue(any("头 肉质65[弱]" in t and "100伤" in t for t in zh_hud), zh_hud)
        self.assertTrue(any("左脚 肉质65[弱]" in t and "50伤" in t for t in zh_hud), zh_hud)
        self.assertTrue(any("右脚 肉质65[弱]" in t and "40伤" in t for t in zh_hud), zh_hud)
        zh_menu = menu_texts(emu)
        self.assertTrue(any("头 (肉质 65 [弱]) | 1次" in t for t in zh_menu), zh_menu)
        self.assertTrue(any("左脚 (肉质 65 [弱]) | 1次" in t for t in zh_menu), zh_menu)
        self.assertTrue(any("右脚 (肉质 65 [弱]) | 1次" in t for t in zh_menu), zh_menu)

        click(emu, "custom_damage_text_name_lang_en")
        en_hud = hud_now()
        self.assertTrue(any("Head HZ 65[W]" in t and "100 (" in t for t in en_hud), en_hud)
        self.assertTrue(any("Foot (Left) HZ 65[W]" in t and "50 (" in t for t in en_hud), en_hud)
        click(emu, "custom_damage_text_menu_language", 0)
        en_menu = menu_texts(emu)
        self.assertTrue(any("Head (HZ 65 [Weak]) | 1 hits" in t for t in en_menu), en_menu)
        self.assertTrue(any("Foot (Left) (HZ 65 [Weak]) | 1 hits" in t for t in en_menu), en_menu)

        # BDD 修正后的怪物形态验证: em032_00(轰龙) p5=左后肢 / p6=右前肢; em081_00(电龙) p1=躯干 / p2=左翼
        click(emu, "custom_damage_text_stats_clear", True)
        emu.set_enemy_form(emu.default_target, 0x0020)  # em032_00 Tigrex
        emu.strike(80, hitzone=50, part=5)
        emu.strike(70, hitzone=50, part=6)
        en_032 = hud_now()
        self.assertTrue(any("Hind Leg (Left) HZ 50[W]" in t for t in en_032), en_032)
        self.assertTrue(any("Foreleg (Right) HZ 50[W]" in t for t in en_032), en_032)

        # 小型怪(class == 1, 如 0x1001): 显示 Small Monster / 小型怪, 而非 Part 0 / 部位 0
        click(emu, "custom_damage_text_stats_clear", True)
        emu.set_enemy_form(emu.default_target, 0x1001)
        emu.strike(30, hitzone=60, part=0)
        en_small = hud_now()
        self.assertTrue(any("Small Monster HZ 60[W]" in t for t in en_small), en_small)

        # 未知大型形态保留可读兜底, 不 panic、不显示旧式 `P2`。
        click(emu, "custom_damage_text_stats_clear", True)
        emu.set_enemy_form(emu.default_target, 0x7777)
        emu.strike(40, hitzone=50, part=2)
        en_unknown = hud_now()
        self.assertTrue(any("Part 2 HZ 50[W]" in t for t in en_unknown), en_unknown)

        # 超 8 部位形态(阁螳螂·墟城 / 阁螳螂特殊碰撞体): 无肉质桶也显示具体部位名。
        click(emu, "custom_damage_text_stats_clear", True)
        emu.set_enemy_form(emu.default_target, 0x0057)  # em087_00
        emu.strike(60, hitzone=30, part=8)
        en_mech = hud_now()
        self.assertTrue(any("Cocoon (Right) Fixed/NoHZ" in t for t in en_mech), en_mech)

        click(emu, "custom_damage_text_stats_clear", True)
        emu.set_enemy_form(emu.default_target, 0x0058)  # em088_00
        emu.strike(70, hitzone=30, part=15)
        en_ahtal = hud_now()
        self.assertTrue(any("Carried Object Fixed/NoHZ" in t for t in en_ahtal), en_ahtal)

    def test_poison_has_no_fake_part_and_blast_keeps_real_part(self):
        emu = plugin(FONTS)
        click(emu, STATS_HUD, 1)
        emu.set_enemy_form(emu.default_target, 0x0001)

        # 毒伤没有真实部位(part=0 只是占位): HUD 不写部位名, 日志 part 为 `-`。
        emu.poison_tick(25)
        zh_hud = [draw["text"] for draw in step(emu)]
        self.assertTrue(any("毒伤  1次" in t for t in zh_hud), zh_hud)
        self.assertFalse(any("躯干 毒伤" in t for t in zh_hud), zh_hud)
        click(emu, STATS_LOG, True)
        poison_spots = [line for line in logs(emu, "[dmgtext] hunt_stats spot ") if "kind=poison" in line]
        self.assertEqual(len(poison_spots), 1)
        self.assertIn("part=- kind=poison", poison_spots[0])

        # 爆破保留游戏写入的真实部位号, HUD 与日志显示具体名称。
        emu.blast_proc(125, part=3)  # Foot (Left)
        zh_hud = [draw["text"] for draw in step(emu)]
        self.assertTrue(any("左脚 爆破  1次" in t for t in zh_hud), zh_hud)
        emu.logs.clear()
        click(emu, STATS_LOG, True)
        blast_spots = [line for line in logs(emu, "[dmgtext] hunt_stats spot ") if "kind=blast" in line]
        self.assertEqual(len(blast_spots), 1)
        self.assertIn("part=Foot (Left) kind=blast", blast_spots[0])

    def test_element_type_codes_match_game_dragon_8_ice_9(self):
        """回归测试: MHGU 1.4.0 TYPE_DAMAGE 的 dmg_type 8=龙(0x80)、9=冰(0x200), 绝不能把龙属性误显为冰。"""
        emu = plugin({**NAMED, MENU_FONT: b"menu-cjk"}, language=b"zh-Hans")
        click(emu, "custom_damage_text_split_element_damage", True)
        click(emu, "custom_damage_text_split_style_compact")
        click(emu, "custom_damage_text_diagnostic", True)
        # 故意直接传游戏原始 dmg_type 数值 5..9, 核对五属性一一对应
        for raw_code, elem_dmg, pos_x in ((5, 11, -1.6), (6, 12, -0.8), (7, 13, 0.0), (8, 14, 0.8), (9, 15, 1.6)):
            emu.strike(44 + elem_dmg, key=SLASH, phys_raw=44, elem_raw=elem_dmg, elem_type=raw_code,
                       hitzone=60, pos=(pos_x, 0.0, 10.0))
        draws = step(emu)
        # 紧凑格式颜色(ImGui ABGR 低 24 位 0xBBGGRR): 8(龙)=紫 (206, 128, 255), 9(冰)=冰青 (136, 236, 255)
        self.assertEqual(rgb(body(draws, "(44+14)")), 0xFF80CE)
        self.assertEqual(rgb(body(draws, "(44+15)")), 0xFFEC88)

        diag_lines = logs(emu, "[dmgtext] hit ")
        self.assertTrue(any("elem=11 etype=fire" in line for line in diag_lines), diag_lines)
        self.assertTrue(any("elem=12 etype=water" in line for line in diag_lines), diag_lines)
        self.assertTrue(any("elem=13 etype=thunder" in line for line in diag_lines), diag_lines)
        self.assertTrue(any("elem=14 etype=dragon" in line for line in diag_lines), diag_lines)
        self.assertTrue(any("elem=15 etype=ice" in line for line in diag_lines), diag_lines)

        emu.logs.clear()
        click(emu, "custom_damage_text_stats_log", True)
        hz_logs = logs(emu, "[dmgtext] hunt_stats hitzone")
        self.assertEqual(len(hz_logs), 1)
        self.assertIn("elem_detail=fire:11,water:12,thunder:13,ice:15,dragon:14", hz_logs[0])

        zh_menu = menu_texts(emu)
        self.assertTrue(any("火 11 | 水 12 | 雷 13 | 冰 15 | 龙 14" in t for t in zh_menu), zh_menu)
        click(emu, "custom_damage_text_menu_language", 0)
        en_menu = menu_texts(emu)
        self.assertTrue(any("Fire 11 | Water 12 | Thunder 13 | Ice 15 | Dragon 14" in t for t in en_menu), en_menu)

    def test_hp_clamping_prevents_overkill_post_death_and_1hp_lock_overshoot(self):
        """回归测试: 斩杀溢出、同帧多段追击、死后残留命中与 1 HP 锁血期命中绝不使复盘总伤超过怪物总血量;
        飘字画面本身仍保留真实未封顶数值。"""
        emu = plugin({**FONTS, MENU_FONT: b"menu-cjk"})
        target_a = emu.enemy(hitzones=(65, 65, 65), em_type=0x0001)
        emu.set_enemy_hp(target_a, 500, 500)

        # 场景 A: 500 HP 怪物, 正常两击(200+200) + 同帧三连斩杀溢出(80+120+50) + 死后 hp=0 残留一击(150)
        emu.strike(200, target=target_a, hitzone=65, part=0, phys_raw=160, elem_raw=40,
                   elem_type=fe.DMG_TYPE_FIRE, apply_part_dmg=True)
        emu.flush_enemy_frame(target_a)
        emu.strike(200, target=target_a, hitzone=65, part=0, phys_raw=160, elem_raw=40,
                   elem_type=fe.DMG_TYPE_FIRE, apply_part_dmg=True)
        emu.flush_enemy_frame(target_a)
        # 剩余 100 HP: 同帧 80 -> 剩 20; 120 -> 封顶计 20(飘字仍画 120); 50 -> 剩 0 计 0(飘字仍画 50)
        emu.strike(80, target=target_a, hitzone=65, part=0, phys_raw=60, elem_raw=20,
                   elem_type=fe.DMG_TYPE_FIRE, pos=(-0.8, 0.0, 10.0), apply_part_dmg=True)
        emu.strike(120, target=target_a, hitzone=65, part=0, phys_raw=90, elem_raw=30,
                   elem_type=fe.DMG_TYPE_FIRE, pos=(0.0, 0.0, 10.0), apply_part_dmg=True)
        emu.strike(50, target=target_a, hitzone=65, part=0, phys_raw=40, elem_raw=10,
                   elem_type=fe.DMG_TYPE_FIRE, pos=(0.8, 0.0, 10.0), apply_part_dmg=True)
        kill_draws = texts(step(emu))
        self.assertIn("120", kill_draws)
        self.assertIn("50", kill_draws)
        self.assertEqual(emu.flush_enemy_frame(target_a), 0)
        # 死后 hp == 0 残留命中(在 DEPART 切结算前)
        emu.strike(150, target=target_a, hitzone=65, part=0, phys_raw=150, elem_raw=0, apply_part_dmg=True)
        step(emu)
        emu.logs.clear()
        click(emu, "custom_damage_text_stats_log", True)
        s_log = logs(emu, "[dmgtext] hunt_stats summary")[0]
        hz_log = logs(emu, "[dmgtext] hunt_stats hitzone")[0]
        sp_log = logs(emu, "[dmgtext] hunt_stats spot ")[0]
        self.assertIn("hits=4 atk=4 dmg=500 phys=395(79.0%) elem=105(21.0%)", s_log)
        self.assertIn("weak=4(100.0%,dmg=500,100.0%)", hz_log)
        self.assertIn("dmg=500(100.0%) phys=395 elem=105", sp_log)

        # 场景 B: 1 HP 锁血(骑乘/超特特殊不可死动作帧)连续多帧命中不虚增总伤
        click(emu, "custom_damage_text_stats_clear", True)
        target_b = emu.enemy(hitzones=(50, 50, 50), em_type=0x0001)
        emu.set_enemy_hp(target_b, 300, 300)
        emu.strike(250, target=target_b, hitzone=50, part=0, phys_raw=250, elem_raw=0, apply_part_dmg=True)
        self.assertEqual(emu.flush_enemy_frame(target_b, locked_1hp=True), 50)
        emu.strike(120, target=target_b, hitzone=50, part=0, phys_raw=120, elem_raw=0, apply_part_dmg=True)
        self.assertEqual(emu.flush_enemy_frame(target_b, locked_1hp=True), 1)
        step(emu)
        # 锁血 1 HP 持续 2 帧, 每帧打 100; 第 3 帧解封击杀再打 100
        for locked in (True, True, False):
            emu.strike(100, target=target_b, hitzone=50, part=0, phys_raw=100, elem_raw=0, apply_part_dmg=True)
            emu.flush_enemy_frame(target_b, locked_1hp=locked)
            step(emu)
        emu.logs.clear()
        click(emu, "custom_damage_text_stats_log", True)
        self.assertIn("hits=2 atk=2 dmg=300", logs(emu, "[dmgtext] hunt_stats summary")[0])

        # 场景 C: 怪物睡觉回血(hp > 1)自动解除 depleted, 爆破斩杀同样封顶, 且不影响另一只怪物独立计数
        emu.set_enemy_hp(target_b, 150, 300)
        emu.strike(130, target=target_b, hitzone=50, part=0, phys_raw=130, elem_raw=0, apply_part_dmg=True)
        self.assertEqual(emu.flush_enemy_frame(target_b), 20)
        emu.blast_proc(120, part=0, target=target_b)
        self.assertEqual(emu.flush_enemy_frame(target_b), 0)
        target_c = emu.enemy(hitzones=(60, 60, 60), em_type=0x0001)
        emu.set_enemy_hp(target_c, 200, 200)
        emu.strike(250, target=target_c, hitzone=60, part=0, phys_raw=250, elem_raw=0, apply_part_dmg=True)
        step(emu)
        emu.logs.clear()
        click(emu, "custom_damage_text_stats_log", True)
        # 原 300 + 回血 130 + 爆破封顶 20 + 另一怪 200 = 650
        self.assertIn("dmg=650 phys=630(96.9%) elem=0(0.0%) status=20(3.1%)", logs(emu, "[dmgtext] hunt_stats summary")[0])

    def test_enraged_output_coverage_hud_menu_log_and_excludes_exhausted_and_small(self):
        """方案 A: 怒态输出占比(对应挑战者技能 `enemy_param+0x518 == 1`), 排除疲劳(== 2)与小型怪, 零浮点污染且查询有界。"""
        emu = plugin({**FONTS, MENU_FONT: b"menu-cjk"})
        click(emu, "custom_damage_text_stats_hud", 1)
        boss = emu.enemy(hitzones=(60, 60, 60), em_type=0x0001)
        emu.set_enemy_hp(boss, 2000, 2000)

        # 通常态 (0): 100
        emu.set_enemy_rage(boss, 0)
        emu.queries.clear()
        emu.strike(100, target=boss, hitzone=60, part=0, phys_raw=100, elem_raw=0)
        self.assertLessEqual(len(emu.queries), 10)
        # 怒态 (1): 普攻 200 + 爆破 100 + 毒 50 = 3 击 350 伤
        emu.set_enemy_rage(boss, 1)
        emu.strike(200, target=boss, hitzone=60, part=0, phys_raw=200, elem_raw=0)
        emu.blast_proc(100, part=0, target=boss)
        emu.poison_tick(50, target=boss)
        # 疲劳态 (2): 150 -> 不算怒态!
        emu.set_enemy_rage(boss, 2)
        emu.strike(150, target=boss, hitzone=60, part=0, phys_raw=150, elem_raw=0)
        # 小型怪 (0x1001) 即使 rage=1 也不算怒态!
        small = emu.enemy(hitzones=(60, 60, 60), em_type=0x1001)
        emu.set_enemy_hp(small, 500, 500)
        emu.set_enemy_rage(small, 1)
        emu.strike(100, target=small, hitzone=60, part=0, phys_raw=100, elem_raw=0)

        # 中文悬浮窗: 怒态占比紧凑附在标题行尾部, 不增加额外行
        zh_hud = [d["text"] for d in step(emu)]
        self.assertTrue(any("任务统计 | 6击  总伤 700  会心 0.0%  怒 50.0%" in t for t in zh_hud), zh_hud)

        # 英文悬浮窗
        click(emu, "custom_damage_text_name_lang_en")
        en_hud = [d["text"] for d in step(emu)]
        self.assertTrue(any("Hunt Stats | 6 hits  Dmg 700  Crit 0.0%  Enr 50.0%" in t for t in en_hud), en_hud)

        # 中文 Forge 菜单复盘
        zh_menu = menu_texts(emu)
        self.assertTrue(any("怒态 3次 (50.0%, 350伤 50.0%) | 非怒 3次 (50.0%, 350伤 50.0%)" in t for t in zh_menu), zh_menu)

        # 英文 Forge 菜单复盘
        click(emu, "custom_damage_text_menu_language", 0)
        en_menu = menu_texts(emu)
        self.assertTrue(any("Enraged 3 hits (50.0%, 350 dmg 50.0%) | Calm 3 hits (50.0%, 350 dmg 50.0%)" in t for t in en_menu), en_menu)

        # Forge 日志输出
        emu.logs.clear()
        click(emu, STATS_LOG, True)
        hz_logs = logs(emu, "[dmgtext] hunt_stats hitzone")
        self.assertEqual(len(hz_logs), 1)
        self.assertIn("enraged=3(50.0%,dmg=350,50.0%)", hz_logs[0])
        self.assertLess(len(hz_logs[0].encode("utf-8")), 450)
        self.assertEqual(emu.fp_instructions, [])
        self.assertEqual(emu.fp_clobbers, [])

    def test_quest_clock_matches_settlement_and_pauses_during_pause_area_load_and_farcaster(self):
        """回归测试: 统计计时读取权威 `sQuest+0x1C/+0xCC` 与 `sMain+0x38`, 与最终任务结算时间逐秒一致,
        暂停菜单、换区读盘、回家玉读盘期间 `NOW_MS` 即使持续推进也不会走表。"""
        emu = plugin({**FONTS, MENU_FONT: b"menu-cjk"})
        emu.put32(emu.players[0], fe.MAIN + fe.WEAPON_VTABLE_LS)
        limit_ticks = 50 * 60 * 30  # 50 分钟 @ 30 fps

        # 进任务: 剩余 50:00 (已用 0s)
        emu.set_quest_state(on_map=True, phase=1, status=2, quest_id=701, quest_data=0x4000_7100,
                            remain_ticks=limit_ticks, limit_min=50, unlimited=False)
        step(emu)
        emu.strike(100, hitzone=60, part=0)
        step(emu)

        # 正常战斗推进 60 秒 (remain_ticks 减少 60 * 30 = 1800)
        emu.set_quest_clock(remain_ticks=limit_ticks - 60 * 30, limit_min=50, fps=30.0)
        step(emu)
        self.assertTrue(any("用时 01:00" in t for t in menu_texts(emu)), menu_texts(emu))

        # 模拟游戏内暂停菜单 + 换区加载 + 回家玉读盘: ImGui DeltaTime 狂跑 30 秒, 但 sQuest+0x1C 停表不动!
        settle(emu, 30.0)
        self.assertTrue(any("用时 01:00" in t for t in menu_texts(emu)), menu_texts(emu))

        # 恢复战斗推进到 2 分 23 秒 29 tick (= 143.967s, 结算截断取整为 02:23 = 143s), 随后任务完成 + 60 秒剥取倒计时
        emu.set_quest_clock(remain_ticks=limit_ticks - (143 * 30 + 29), limit_min=50, fps=30.0)
        emu.strike(150, hitzone=60, part=0)
        step(emu)
        emu.set_quest_state(on_map=True, phase=3, status=3, quest_id=701, quest_data=0x4000_7100,
                            remain_ticks=limit_ticks - (143 * 30 + 29), limit_min=50, unlimited=False)
        step(emu)
        settle(emu, 10.0)  # 剥取期间墙钟继续走, 冻结后的统计耗时纹丝不动
        emu.logs.clear()
        emu.set_quest_state(on_map=False, phase=0, status=0, quest_id=0)
        step(emu)
        s_log = logs(emu, "[dmgtext] hunt_stats summary")[0]
        self.assertIn("outcome=clear quest=701 weapon=we07 dur=143s ", s_log)
        self.assertTrue(any("用时 02:23" in t for t in menu_texts(emu)), menu_texts(emu))

        # 60 fps (sMain+0x38 = 60.0f) 与局中手动清空统计基准偏移验证
        emu.set_quest_state(on_map=True, phase=1, status=2, quest_id=702, quest_data=0x4000_7200)
        emu.set_quest_clock(remain_ticks=35 * 60 * 60 - 125 * 60, limit_min=35, fps=60.0)
        step(emu)
        emu.strike(80, hitzone=60, part=0)
        step(emu)
        self.assertTrue(any("用时 02:05" in t for t in menu_texts(emu)), menu_texts(emu))
        click(emu, "custom_damage_text_stats_clear", True)
        emu.set_quest_clock(remain_ticks=35 * 60 * 60 - 135 * 60, limit_min=35, fps=60.0)
        emu.strike(90, hitzone=60, part=0)
        step(emu)
        self.assertTrue(any("用时 00:10" in t for t in menu_texts(emu)), menu_texts(emu))

        # 无时限任务 (DEPART_UNLIMITED=1): 安全回退到 NOW_MS
        emu.set_quest_state(on_map=False, phase=0, status=0, quest_id=0)
        step(emu)
        emu.set_quest_state(on_map=True, phase=1, status=2, quest_id=703, quest_data=0x4000_7300)
        emu.set_quest_clock(remain_ticks=0, limit_min=50, fps=30.0, unlimited=True)
        step(emu)
        emu.strike(70, hitzone=60, part=0)
        settle(emu, 3.2)
        self.assertTrue(any("用时 00:03" in t for t in menu_texts(emu)), menu_texts(emu))

    def test_boss_phase_hp_lock_excludes_locked_damage_and_resumes_on_unlock(self):
        """回归测试: 老山龙(1 区 50% / 击退 25%)与阁螳螂/墟城(65% 含 f32 偶数舍入)阶段锁血期间,
        统计层按 `enemy_param+0x380` 钳制下限并跳过已锁血攻击, 飘字照常显示, 解锁后自动恢复统计。"""
        emu = plugin({**FONTS, MENU_FONT: b"menu-cjk"})
        lao = emu.enemy(hitzones=(60, 60, 60), em_type=0x000C)  # em012_00 老山龙
        emu.set_enemy_hp(lao, 40880, 40880)
        emu.set_enemy_min_hp_ratio(lao, 0.50)  # 1 区锁血 50% -> floor = 20440

        # 1. 高于锁血线正常扣血 (hp = 20500, 距离 50% 下限只剩 60)
        emu.set_enemy_hp(lao, 20500, 40880)
        emu.queries.clear()
        emu.strike(120, target=lao, hitzone=60, part=0, phys_raw=100, elem_raw=20,
                   elem_type=fe.DMG_TYPE_FIRE, apply_part_dmg=True)
        self.assertLessEqual(len(emu.queries), 10)  # +0x380 在既有 STATUS_SPAN 内, 零额外查询
        self.assertEqual(emu.flush_enemy_frame(lao), 20440)
        # 飘字仍显示原始 120
        self.assertIn("120", texts(step(emu)))

        # 2. 已锁在 50% (hp == 20440 == floor): 继续打普攻/爆破/毒伤, 飘字照常弹出, 但统计总伤与击数完全不增加!
        emu.strike(250, target=lao, hitzone=60, part=0, phys_raw=250, elem_raw=0, apply_part_dmg=True)
        emu.blast_proc(150, part=0, target=lao)
        emu.poison_tick(40, target=lao)
        self.assertEqual(emu.flush_enemy_frame(lao), 20440)
        locked_draws = texts(step(emu))
        self.assertIn("250", locked_draws)
        self.assertIn("150", locked_draws)
        self.assertIn("40", locked_draws)

        emu.logs.clear()
        click(emu, "custom_damage_text_stats_log", True)
        self.assertIn("hits=1 atk=1 dmg=60 ", logs(emu, "[dmgtext] hunt_stats summary")[0])

        # 3. 进入 2 区解锁 (param+0x380 = -1.0f, floor = 0, hp = 20440): 立刻自动恢复正常累计!
        emu.set_enemy_min_hp_ratio(lao, -1.0)
        emu.strike(300, target=lao, hitzone=60, part=0, phys_raw=300, elem_raw=0, apply_part_dmg=True)
        self.assertEqual(emu.flush_enemy_frame(lao), 20140)
        step(emu)
        emu.logs.clear()
        click(emu, "custom_damage_text_stats_log", True)
        self.assertIn("hits=2 atk=2 dmg=360 ", logs(emu, "[dmgtext] hunt_stats summary")[0])

        # 4. 阁螳螂·墟城 Phase 2: MaxHP=20000, ratio=0.65f -> ARMv7 f32 乘积向偶数舍入为 13000.0f(绝非 12999!)
        click(emu, "custom_damage_text_stats_clear", True)
        neset = emu.enemy(hitzones=(50, 50, 50), em_type=0x0057)
        emu.set_enemy_hp(neset, 13050, 20000)
        emu.set_enemy_min_hp_ratio(neset, 0.65)
        emu.strike(200, target=neset, hitzone=50, part=0, phys_raw=200, elem_raw=0, apply_part_dmg=True)
        self.assertEqual(emu.flush_enemy_frame(neset), 13000)
        emu.strike(180, target=neset, hitzone=50, part=0, phys_raw=180, elem_raw=0, apply_part_dmg=True)
        self.assertEqual(emu.flush_enemy_frame(neset), 13000)
        step(emu)
        emu.logs.clear()
        click(emu, "custom_damage_text_stats_log", True)
        self.assertIn("hits=1 atk=1 dmg=50 ", logs(emu, "[dmgtext] hunt_stats summary")[0])

        self.assertEqual(emu.fp_instructions, [])
        self.assertEqual(emu.fp_clobbers, [])

    def test_ammo_saver_stats_hud_menu_log_and_non_skill_or_remote_excluded(self):
        """节弹(弹药节约 0x8B): 统计触发/总检定/省弹数; 无技能、正增量、非本机猎人及结算后冻结期均不误计。"""
        emu = plugin({**FONTS, MENU_FONT: b"menu-cjk"})
        emu.set_player_weapon(emu.players[0], fe.WEAPON_VTABLE_HBG)
        emu.ensure_player_equip(emu.players[0], weapon_type=4, local=True)
        emu.ensure_player_equip(emu.players[1], weapon_type=4, local=False)
        emu.set_player_skill(fe.SKILL_AMMO_SAVER, True, player=emu.players[1])
        click(emu, "custom_damage_text_stats_hud", 1)
        emu.set_quest_state(on_map=True, phase=1, status=2, quest_id=801, quest_data=0x4000_8100)
        step(emu)

        # 未配节弹时不计入, 非本机玩家不计入, 正增量(拾取/调和)不计入
        emu.ammo_consume(0x65, -1, rng=5, player=emu.players[0])
        emu.ammo_consume(0x65, -1, rng=5, player=emu.players[1])
        emu.set_player_skill(fe.SKILL_AMMO_SAVER, True, player=emu.players[0])
        emu.ammo_consume(0x65, 5, rng=5, player=emu.players[0])
        step(emu)
        self.assertFalse(any("节弹" in d["text"] or "AmmoSaver" in d["text"] for d in step(emu)))

        # 实装节弹: 5 次检定里 2 次免耗(rng 0, 19 -> < 20; rng 20, 50, 99 -> >= 20), 其中 1 次 delta=-2 省 2 发 -> 共省 3 发
        emu.strike(80, hitzone=60, part=0)
        emu.ammo_consume(0x65, -1, rng=0)
        emu.ammo_consume(0x65, -2, rng=19)
        emu.ammo_consume(0x65, -1, rng=20)
        emu.ammo_consume(0x65, -1, rng=50)
        emu.ammo_consume(0x65, -1, rng=99)

        zh_hud = [d["text"] for d in step(emu)]
        self.assertTrue(any("节弹 2/5(40.0%,省3)" in t for t in zh_hud), zh_hud)
        zh_menu = menu_texts(emu)
        self.assertTrue(any("节弹 2/5 (40.0%) | 省弹 3发" in t for t in zh_menu), zh_menu)

        click(emu, "custom_damage_text_name_lang_en")
        en_hud = [d["text"] for d in step(emu)]
        self.assertTrue(any("AmmoSaver 2/5(40.0%,saved 3)" in t for t in en_hud), en_hud)
        click(emu, "custom_damage_text_menu_language", 0)
        en_menu = menu_texts(emu)
        self.assertTrue(any("Ammo Saver 2/5 (40.0%) | Saved 3" in t for t in en_menu), en_menu)

        # 任务结算后冻结: 结算后射击不再累加; 回集会所后归档进上一局复盘并写日志
        emu.set_quest_state(on_map=True, phase=3, status=3, quest_id=801, quest_data=0x4000_8100)
        step(emu)
        emu.ammo_consume(0x65, -1, rng=0)
        step(emu)
        emu.logs.clear()
        emu.set_quest_state(on_map=False, phase=0, status=0, quest_id=0)
        step(emu)
        skill_logs = logs(emu, "[dmgtext] hunt_stats skills")
        self.assertEqual(len(skill_logs), 1)
        self.assertIn("ammo=2/5(40.0%,saved=3)", skill_logs[0])
        self.assertLess(len(skill_logs[0].encode("utf-8")), 450)
        self.assertEqual(emu.fp_instructions, [])
        self.assertEqual(emu.fp_clobbers, [])

    def test_razor_sharp_splits_skill_db_builtin_and_heavy_polish_accurately(self):
        """利刃省斩严格拆分: 技能利刃(-1 概率 + 多点半耗 + 二名魂) / 双刀自带 50%(0x1000) / 刚刃免耗, 不混算不重复。"""
        emu = plugin({**FONTS, MENU_FONT: b"menu-cjk"})
        emu.set_player_weapon(emu.players[0], fe.WEAPON_VTABLE_DB)
        emu.ensure_player_equip(emu.players[0], weapon_type=11, local=True)
        emu.set_player_sharpness(150, 200)
        # 用真·矛碎之魂(0x11E)触发技能利刃, 验证二名魂同样识别
        emu.set_player_skill(fe.SKILL_STONEFIST_SOUL_X, True)
        emu.set_player_skill(fe.SKILL_HEAVY_POLISH, True)
        click(emu, "custom_damage_text_stats_hud", 1)

        # 1. 双刀自带 50% 免耗命中:
        #    - 第 1 击(普通): 双刀自带免耗成功(delta=0 -> 省 1, 不进技能利刃检定)
        #    - 第 2 击(弹刀): 双刀自带免耗成功(delta=0 -> 省 2, 不进技能利刃检定)
        #    - 第 3 击(普通): 双刀自带未触发(delta=-1), 随后技能利刃检定成功(省 1)
        #    - 第 4 击(普通): 双刀自带未触发(delta=-1), 随后技能利刃检定失败(耗 1)
        emu.db_hit_sharpness(30, db_saves=True, bounce=False)
        emu.db_hit_sharpness(20, db_saves=True, bounce=True)
        emu.db_hit_sharpness(30, db_saves=False, rs_rng_saves=True)
        emu.db_hit_sharpness(30, db_saves=False, rs_rng_saves=False)

        # 2. 多点耗斩(如防御/炮击/弹刀 -2, -10): 技能利刃确定半耗(省 1 + 省 5 = 6, half=2)
        emu.sharpness_change(-2)
        emu.sharpness_change(-10)
        # ignore_skills=1(猫饭防弹刀免技能影响): 跳过技能利刃
        emu.sharpness_change(-1, ignore_skills=1)

        # 3. 刚刃打磨生效期间(buff1 & 0x200): 独立计入刚刃免耗(2 次共省 3), 不污染技能利刃概率
        emu.set_player_buff1(fe.BUFF1_HEAVY_POLISH)
        emu.sharpness_change(-1)
        emu.sharpness_change(-2)
        emu.set_player_buff1(0)

        # 4. 斩味归 0 时不再误计技能利刃 100% 触发
        emu.set_player_sharpness(0, 200)
        emu.sharpness_change(-1, rs_rng_saves=False)

        # 核对汇总:
        #   技能利刃: -1 检定 1/2 (50.0%) + 半耗 2 次 -> 共省 1 + 1 + 5 = 7
        #   双刀自带: 2/4 (50.0%), 共省 1 + 2 = 3
        #   刚刃免耗: 2 次, 共省 1 + 2 = 3
        zh_hud = [d["text"] for d in step(emu)]
        self.assertTrue(
            any("利刃[技能] 1/2(50.0%)+半耗2(省7)  双刀自带 2/4(50.0%,省3)  刚刃免耗 2次(省3)" in t for t in zh_hud),
            zh_hud,
        )
        zh_menu = menu_texts(emu)
        self.assertTrue(
            any("利刃省斩 | 技能利刃 1/2 (50.0%, 半耗2, 省7) | 双刀自带 2/4 (50.0%, 省3) | 刚刃免耗 2 (省3)" in t for t in zh_menu),
            zh_menu,
        )

        click(emu, "custom_damage_text_name_lang_en")
        en_hud = [d["text"] for d in step(emu)]
        self.assertTrue(
            any("RazorSharp[Skill] 1/2(50.0%)+half 2(saved 7)  DB Built-in 2/4(50.0%,saved 3)  HeavyPolish 2(saved 3)" in t for t in en_hud),
            en_hud,
        )
        click(emu, "custom_damage_text_menu_language", 0)
        en_menu = menu_texts(emu)
        self.assertTrue(
            any("Razor Sharp | Skill 1/2 (50.0%, half 2, saved 7) | DB Built-in 2/4 (50.0%, saved 3) | Heavy Polish 2 (saved 3)" in t for t in en_menu),
            en_menu,
        )

        emu.logs.clear()
        click(emu, STATS_LOG, True)
        skill_logs = logs(emu, "[dmgtext] hunt_stats skills")
        self.assertEqual(len(skill_logs), 1)
        self.assertIn("rs_skill=1/2(50.0%,half=2,saved=7)", skill_logs[0])
        self.assertIn("rs_db=2/4(50.0%,saved=3)", skill_logs[0])
        self.assertIn("heavy_polish=2(saved=3)", skill_logs[0])
        self.assertEqual(emu.fp_instructions, [])
        self.assertEqual(emu.fp_clobbers, [])

    def test_sharpening_categorizes_skill_style_weapon_art_and_item_sources(self):
        """磨刀/回斩按来源严格区分: 技能(刃鳞/挑战收刀/刃鳞+千刃) vs 风格自带(勇双GP/炼金砥石) vs 武器·狩技·道具。"""
        emu = plugin({**FONTS, MENU_FONT: b"menu-cjk"})
        emu.ensure_player_equip(emu.players[0], weapon_type=11, local=True)  # Dual Blades
        emu.set_player_sharpness(30, 200)
        click(emu, "custom_damage_text_stats_hud", 1)
        emu.strike(100, hitzone=60, part=0)

        # 技能磨刀: 刃鳞打磨(+5 -> 35), 挑战者的收刀(+5 -> 40), 刃鳞+千刃叠加(+7 -> 47)
        emu.set_player_skill(fe.SKILL_BLADESCALE_HONE, True)
        emu.roll_sharpen(5)
        emu.challenge_sheath(5)
        emu.roll_sharpen(7)
        # 武器自带: 千刃武器(无刃鳞技能时 roll_sharpen +5 -> 52)
        emu.set_player_skill(fe.SKILL_BLADESCALE_HONE, False)
        emu.roll_sharpen(5)
        # 风格自带: 勇气双刀 GP(+20 -> 72), 炼金砥石(0xFC, +100 -> 172)
        emu.valor_db_sharpen(20)
        emu.whetstone_act(fe.ITEM_ALCHEMY_WHETSTONE, 100)
        # 狩技/道具: 绝对回避【临战】(+10 -> 182), 普通砥石(0x38, +150 但 200 满斩味封顶 -> 实回 +18)
        emu.abs_readiness(10)
        emu.whetstone_act(0x38, 150)
        # 片手刃药 & 操虫棍红虫(无上下文, 由武器类型区分)
        emu.set_player_sharpness(100, 200)
        emu.ensure_player_equip(emu.players[0], weapon_type=fe.WEAPON_SNS, local=True)
        emu.sharpness_change(30)
        emu.ensure_player_equip(emu.players[0], weapon_type=fe.WEAPON_IG, local=True)
        emu.sharpness_change(15)

        zh_hud = [d["text"] for d in step(emu)]
        self.assertTrue(
            any(
                "磨刀  技能:刃鳞1(+5)/挑战收刀1(+5)/刃鳞+千刃1(+7)" in t
                and "风格:勇双GP1(+20)/炼金砥石1(+100)" in t
                and "武/技/具:千刃武器1(+5)/临战1(+10)/片手刃药1(+30)/红虫1(+15)/砥石1(+18)" in t
                for t in zh_hud
            ),
            zh_hud,
        )
        zh_menu = menu_texts(emu)
        self.assertTrue(
            any(
                "磨刀回斩 | 技能: 刃鳞打磨 1(+5), 挑战者的收刀 1(+5), 刃鳞+千刃 1(+7)" in t
                and "风格自带: 勇气双刀GP 1(+20), 炼金砥石 1(+100)" in t
                and "武器/狩技/道具: 千刃武器 1(+5), 绝对回避【临战】 1(+10), 片手刃药 1(+30), 红虫回斩 1(+15), 砥石 1(+18)" in t
                for t in zh_menu
            ),
            zh_menu,
        )

        click(emu, "custom_damage_text_name_lang_en")
        en_hud = [d["text"] for d in step(emu)]
        self.assertTrue(
            any(
                "Sharpen  Skill:Bladescale 1(+5)/ChalSheath 1(+5)/Bladescale+Seregios 1(+7)" in t
                and "Style:ValorDB 1(+20)/AlchemyWhet 1(+100)" in t
                and "Other:Seregios 1(+5)/Readiness 1(+10)/SnSOil 1(+30)/Kinsect 1(+15)/Whetstone 1(+18)" in t
                for t in en_hud
            ),
            en_hud,
        )
        click(emu, "custom_damage_text_menu_language", 0)
        en_menu = menu_texts(emu)
        self.assertTrue(
            any(
                "Sharpening | Skill: Bladescale 1(+5), Challenge Sheath 1(+5), Bladescale+Seregios 1(+7)" in t
                and "Style: Valor DB GP 1(+20), Alchemy Whetstone 1(+100)" in t
                for t in en_menu
            ),
            en_menu,
        )

        emu.logs.clear()
        click(emu, STATS_LOG, True)
        sh_logs = logs(emu, "[dmgtext] hunt_stats sharpen")
        self.assertEqual(len(sh_logs), 1)
        self.assertIn("total=10(+215)", sh_logs[0])
        self.assertIn("skill=bladescale:1(+5),chal_sheath:1(+5),bladescale_seregios:1(+7)", sh_logs[0])
        self.assertIn("style=valor_db:1(+20),alchemy_whet:1(+100)", sh_logs[0])
        self.assertIn("other=seregios:1(+5),readiness:1(+10),sns_oil:1(+30),kinsect:1(+15),whetstone:1(+18)", sh_logs[0])
        self.assertLess(len(sh_logs[0].encode("utf-8")), 450)
        self.assertEqual(emu.fp_instructions, [])
        self.assertEqual(emu.fp_clobbers, [])

    def test_challenger_uptime_and_damage_coverage_equipped_and_unequipped_with_pause(self):
        """挑战者覆盖率: 实装(+2/猎猫)读 buff0 bit26, 未实装读 sEnemy 同区发怒大型怪; 暂停/换区自动停表, 命中路径零额外查询。"""
        emu = plugin({**FONTS, MENU_FONT: b"menu-cjk"})
        emu.set_player_weapon(emu.players[0], fe.WEAPON_VTABLE_LS)
        emu.ensure_player_equip(emu.players[0], weapon_type=7, local=True)
        emu.set_player_skill(fe.SKILL_CHALLENGER_2, True)
        click(emu, "custom_damage_text_stats_hud", 1)

        limit_ticks = 50 * 60 * 30
        emu.set_quest_state(on_map=True, phase=1, status=2, quest_id=901, quest_data=0x4000_9100,
                            remain_ticks=limit_ticks, limit_min=50, unlimited=False)
        emu.set_player_buff0(0)
        step(emu)

        # 前 30 秒非触发期: 打 1 击 100 伤
        emu.set_quest_clock(remain_ticks=limit_ticks - 30 * 30, limit_min=50, fps=30.0)
        step(emu)
        emu.queries.clear()
        emu.strike(100, hitzone=60, part=0)
        self.assertLessEqual(len(emu.queries), 10)  # 命中路径零额外内存查询
        step(emu)

        # 后 60 秒挑战者+2 激活(buff0 bit26): 打 3 击 300 伤(占比 75.0% 命中 / 75.0% 伤害; 时长 60/90s = 66.7%)
        emu.set_player_buff0(fe.BUFF0_CHALLENGER)
        emu.set_quest_clock(remain_ticks=limit_ticks - 90 * 30, limit_min=50, fps=30.0)
        step(emu)
        emu.strike(100, hitzone=60, part=0)
        emu.strike(100, hitzone=60, part=0)
        emu.strike(100, hitzone=60, part=0)
        step(emu)

        # 暂停菜单 / 换区读盘期间 DeltaTime 狂跑 25 秒, 但 remain_ticks 不动 -> 覆盖时长绝不漂移!
        settle(emu, 25.0)
        zh_hud = [d["text"] for d in step(emu)]
        self.assertTrue(any("挑战者+2  时长 66.7%(60/90s)  命中 75.0%  伤害 75.0%" in t for t in zh_hud), zh_hud)
        zh_menu = menu_texts(emu)
        self.assertTrue(any("挑战者+2 | 时长 66.7% (60/90s) | 3次 (75.0%) | 300伤 (75.0%)" in t for t in zh_menu), zh_menu)

        click(emu, "custom_damage_text_name_lang_en")
        en_hud = [d["text"] for d in step(emu)]
        self.assertTrue(any("Challenger +2  Time 66.7%(60/90s)  Hits 75.0%  Dmg 75.0%" in t for t in en_hud), en_hud)
        click(emu, "custom_damage_text_menu_language", 0)
        en_menu = menu_texts(emu)
        self.assertTrue(any("Challenger +2 | Time 66.7% (60/90s) | 3 hits (75.0%) | 300 dmg (75.0%)" in t for t in en_menu), en_menu)

        emu.logs.clear()
        click(emu, STATS_LOG, True)
        skill_logs = logs(emu, "[dmgtext] hunt_stats skills")
        self.assertEqual(len(skill_logs), 1)
        self.assertIn("chal=lv2(time=60s/90s,66.7%,hits=3,75.0%,dmg=300,75.0%)", skill_logs[0])

        # 场景 B: 未实装挑战者, 双怪同区场景 — 怪 A 发怒(同区 area=3), 怪 B 未怒(同区 area=3), 切区(area=4) 后失效
        emu.set_player_skill(fe.SKILL_CHALLENGER_2, False)
        emu.set_player_buff0(0)
        emu.set_quest_state(on_map=False, phase=0, status=0, quest_id=0)
        step(emu)
        boss_a = emu.enemy(hitzones=(60, 60, 60), em_type=0x0001)
        boss_b = emu.enemy(hitzones=(60, 60, 60), em_type=0x0002)
        emu.set_enemy_area_state(boss_a, area=3, active=True, is_large=True, alive=True, rage=1)
        emu.set_enemy_area_state(boss_b, area=3, active=True, is_large=True, alive=True, rage=0)
        emu.register_enemies(boss_a, boss_b)
        emu.set_player_area(3)
        emu.set_quest_state(on_map=True, phase=1, status=2, quest_id=902, quest_data=0x4000_9200,
                            remain_ticks=limit_ticks, limit_min=50, unlimited=False)
        step(emu)
        # 20 秒内同区 boss_a 发怒: 打在未怒 boss_b 上依然属于挑战者覆盖伤害(因为挑战者按同区任意大型怪发怒生效!)
        emu.set_quest_clock(remain_ticks=limit_ticks - 20 * 30, limit_min=50, fps=30.0)
        step(emu)
        emu.strike(200, target=boss_b, hitzone=60, part=0)
        step(emu)
        # 玩家换到 4 区(无发怒怪): 20 秒无覆盖, 打 1 击 200 伤 -> 时长 20/40s (50.0%), 伤害 200/400 (50.0%)
        emu.set_player_area(4)
        emu.set_quest_clock(remain_ticks=limit_ticks - 40 * 30, limit_min=50, fps=30.0)
        step(emu)
        emu.strike(200, target=boss_b, hitzone=60, part=0)
        step(emu)
        click(emu, "custom_damage_text_menu_language", 1)
        zh_est = menu_texts(emu)
        self.assertTrue(any("挑战者(未配) | 时长 50.0% (20/40s) | 1次 (50.0%) | 200伤 (50.0%)" in t for t in zh_est), zh_est)
        # 结束 902 回集会所: 自动归档并写入未实装挑战者覆盖日志
        emu.logs.clear()
        emu.set_quest_state(on_map=True, phase=3, status=3, quest_id=902, quest_data=0x4000_9200)
        step(emu)
        emu.set_quest_state(on_map=False, phase=0, status=0, quest_id=0)
        step(emu)
        self.assertIn("chal=est(time=20s/40s,50.0%,hits=1,50.0%,dmg=200,50.0%)", logs(emu, "[dmgtext] hunt_stats skills")[0])

        # 场景 C: 猎猫挑战者(被动技能 0x3B, player+0x13CC bit3 = 1, 读 buff0 bit26)
        emu.set_player_weapon(emu.players[0], fe.WEAPON_VTABLE_PROWLER)
        emu.set_prowler_skill(2, fe.OTOMO_SKILL_CHALLENGER)
        emu.set_player_buff0(fe.BUFF0_CHALLENGER)
        emu.set_quest_state(on_map=True, phase=1, status=2, quest_id=903, quest_data=0x4000_9300,
                            remain_ticks=limit_ticks, limit_min=50, unlimited=False)
        step(emu)
        emu.set_quest_clock(remain_ticks=limit_ticks - 10 * 30, limit_min=50, fps=30.0)
        step(emu)
        emu.strike(100, target=boss_a, hitzone=60, part=0)
        step(emu)
        zh_cat = menu_texts(emu)
        self.assertTrue(any("挑战者(猫) | 时长 100.0% (10/10s) | 1次 (100.0%) | 100伤 (100.0%)" in t for t in zh_cat), zh_cat)
        self.assertEqual(emu.fp_instructions, [])
        self.assertEqual(emu.fp_clobbers, [])


class HighFrequencyClarity(unittest.TestCase):
    """P0/P1/P2 高频武器清晰度与防遮挡优化: 独立折名缓存、锁锚防撞、避中心扇形、边缘招式条、伴生整合、同部位累加、不透明度与降权。"""

    def test_fold_cache_prevents_retire_cascade_and_handles_wide_dash(self):
        # 模拟双剑鬼人突进连斩: 同目标大跨度突进 + 高频局部退让, 独立 MoveFoldCache 绝不因旧飘字被淘汰而反复重刷招式名。
        dash = {TABLE: table(f"{SLASH_KEY:016X}\tsignature\tDemon Flurry Rush\t鬼人突进连斩")}
        emu = plugin(dash, language=b"zh-Hans")
        for i in range(18):
            # 横向总跨度约 486 px(远超单步 320 px, 测试链式轨迹跟随折名), 每 33 ms 一击触发拥挤退让
            pos = (-4.5 + i * 0.53, 0.0, 10.0)
            emu.strike(12 + i, pos=pos, key=SLASH, hitzone=65, affinity=2)
            life(emu, 2)
        draws = step(emu)
        self.assertLessEqual(names_in(draws).count("鬼人突进连斩"), 2, names_in(draws))

    def test_screen_locked_anchor_prevents_camera_parallax_collision(self):
        # 生成后锁定屏幕锚点: 后续镜头大幅平移/旋转时, 飘字保持原排布间距不发生视差互撞; 相机过期仍立即停画。
        emu = plugin()
        emu.submit_camera(fe.translation(x=0.0))
        emu.strike(111, pos=(0.0, 0.0, 10.0))
        emu.strike(222, pos=(0.0, 0.0, 10.0))
        first = emu.frame()
        a0, b0 = body(first, "111"), body(first, "222")
        dx0 = b0["x"] - a0["x"]
        dy0 = b0["y"] - a0["y"]
        # 相机大幅平移
        emu.submit_camera(fe.translation(x=5.0, y=-2.0))
        second = emu.frame()
        a1, b1 = body(second, "111"), body(second, "222")
        self.assertAlmostEqual(a1["x"], a0["x"], delta=1.5)
        self.assertAlmostEqual(b1["x"] - a1["x"], dx0, delta=1.5)
        self.assertAlmostEqual(b1["y"] - a1["y"], dy0, delta=1.5)

    def test_center_avoiding_fan_and_bounded_spread_even_with_full_split(self):
        # 即便开启完整物属拆分且关闭折名, 横向扩散仍严格受控, 且中心高频连击优先向上/两侧扇形避开下方猎人身体。
        emu = plugin(NAMED, language=b"zh-Hans")
        click(emu, SPLIT_ELEM, True)
        click(emu, SPLIT_STYLE_FULL)
        for i in range(8):
            emu.strike(20 + i, pos=(0.0, 0.0, 10.0), key=SLASH, phys_raw=16 + i, elem_raw=4,
                       elem_type=fe.DMG_TYPE_FIRE, hitzone=65, affinity=2)
            life(emu, 2)
        draws = step(emu)
        anchor_x, anchor_y = emu.expected((0.0, 0.0, 10.0))
        nums = [d for d in bodies(draws) if d["text"][0].isdigit()]
        self.assertGreaterEqual(len(nums), 5)
        cxs = [d["x"] + fe.text_width(d["text"], d["px"]) / 2 for d in nums]
        cys = [d["y"] + d["px"] / 2 for d in nums]
        # 修复前无封顶会飞散 > 500 px; 现在严格锁定在打点附近(<= 240 px)
        self.assertLessEqual(max(abs(cx - anchor_x) for cx in cxs), 240.0)
        # 重心整体位于打点上方(避开屏幕正中下方猎人区域)
        self.assertLess(sum(cys) / len(cys), anchor_y)

    def test_opacity_slider_and_others_attenuation(self):
        emu = plugin()
        click(emu, OPACITY, 60)
        emu.strike(100, pos=(-1.0, 0.0, 10.0))
        emu.strike(200, pos=(1.0, 0.0, 10.0), owner=emu.players[1])
        life(emu, 4)  # 过 50 ms 淡入到达峰值
        draws = step(emu)
        local_a = alpha(body(draws, "100"))
        other_a = alpha(body(draws, "200"))
        self.assertAlmostEqual(local_a, round(0.60 * 255), delta=3)
        self.assertLess(other_a, local_a)  # 队友/随从透明度 ×0.72 柔和退居次级
        self.assertAlmostEqual(other_a, round(0.60 * 0.72 * 255), delta=3)

    def test_burst_mode_companion_attaches_sub_hits(self):
        # 模拟双剑鬼人突进连斩(主伤 24!) + 2 帧后饿狼追击(3!): 饿狼自动附着于主数字 `[+3]` 不另占独立槽位。
        wolfs = {TABLE: table(
            f"{SLASH_KEY:016X}\tsignature\tDemon Flurry Rush\t鬼人突进连斩",
            f"{THRUST_KEY:016X}\tplain\tWolf's Maw\t饿狼",
        )}
        emu = plugin(wolfs, language=b"zh-Hans")
        click(emu, BURST_MODE_COMPANION)
        emu.strike(24, pos=(0.0, 0.0, 10.0), key=SLASH, part=1, hitzone=65, affinity=2)
        life(emu, 2)
        emu.strike(3, pos=(0.0, 0.0, 10.0), key=THRUST, part=1, hitzone=65, affinity=2)
        draws = step(emu)
        shown = texts(draws)
        self.assertIn("24!", shown)
        self.assertIn("[+3]", shown)
        self.assertNotIn("3!", shown)
        self.assertNotIn("饿狼", shown)
        self.assertEqual(body(draws, "[+3]")["font"], "dmgtext-num.ttf")

    def test_burst_mode_accumulate_rolls_same_part_and_splits_parts_or_weakness(self):
        # 同部位累加: 220 ms 内同怪物同部位同弱点判定原地累加并标 `xN`; 换部位或强弱点切换各自独立跳字。
        emu = plugin(NAMED, language=b"zh-Hans")
        click(emu, BURST_MODE_ACCUMULATE)
        click(emu, SPLIT_ELEM, True)
        # 连续 3 击打中同一部位(part=1, 弱点): 13 + 15 + 20 = 48!, 物理 11+12+17=40, 属性 2+3+3=8
        emu.strike(13, pos=(0.0, 0.0, 10.0), key=SLASH, part=1, phys_raw=11, elem_raw=2,
                   elem_type=fe.DMG_TYPE_FIRE, hitzone=65, affinity=0)
        life(emu, 2)
        emu.strike(15, pos=(0.1, 0.0, 10.0), key=SLASH, part=1, phys_raw=12, elem_raw=3,
                   elem_type=fe.DMG_TYPE_FIRE, hitzone=65, affinity=2)
        life(emu, 2)
        emu.strike(20, pos=(0.2, 0.0, 10.0), key=SLASH, part=1, phys_raw=17, elem_raw=3,
                   elem_type=fe.DMG_TYPE_FIRE, hitzone=65, affinity=0)
        # 同一部位但非弱点(hitzone=25): 不混入弱点累加, 单独跳字
        emu.strike(9, pos=(-1.2, 0.0, 10.0), key=SLASH, part=1, hitzone=25, affinity=0)
        # 不同部位(part=3, 弱点): 单独跳字
        emu.strike(30, pos=(1.2, 0.0, 10.0), key=SLASH, part=3, hitzone=65, affinity=0)
        draws = step(emu)
        shown = texts(draws)
        self.assertIn("48!", shown)
        self.assertIn("x3", shown)
        self.assertIn("(物:40/属:8)", shown)
        self.assertIn("9", shown)
        self.assertIn("30", shown)
        self.assertNotIn("13", shown)
        self.assertNotIn("15!", shown)
        self.assertNotIn("20", shown)


if __name__ == "__main__":
    unittest.main()
