#!/usr/bin/env python3
"""猫饭技能锁定插件的离线不变量测试。

四组检查:
 1. 镜像证据 —— 原金手指的 0x1896C20 确实是 GOT 槽指向的全局指针, +0x29 确实落在
    猫饭技能记录 +0xD 上; 查询/拷贝/清空三处指令与文档一致。
 2. 金手指等价 —— 用 DMNT VM 语义解释原始金手指, 得到的写入序列必须与插件常量相同。
 3. 源码一致性 —— 插件源码里的偏移、默认技能、Hook 偏移与镜像结论一致。
 4. 产物 —— NRO 头(NRO0)存在(未构建时跳过)。

用法: python -B -m unittest tests.test_food_skill_lock -v
"""
from __future__ import annotations

import struct
import unittest
from pathlib import Path

from mhgu.paths import DMNT_VM_UPSTREAM, MAIN_IMAGE as IMAGE

MOD = Path(__file__).resolve().parents[1]
LIB_RS = MOD / "plugin/src/lib.rs"
TEXT_RS = MOD / "plugin/src/text.rs"
NRO = MOD / "plugin/food_skill_lock.nro"

GOT_SLOT = 0x1838BC4
SKILL_LIST_GLOBAL = 0x1896C20
RECORD_ACCESSOR = 0x4D31AC
RECORD_CLEAR = 0x4D0070
SKILL_QUERY = 0x4D3A08
MEAL_APPLY = 0x1A5D5C
LIST_CTOR_STORE = 0x4CF554
LIST_CTOR = 0x4CF438

FOOD_RECORD_OFFSET = 0x1C
FOOD_SKILL_OFFSET = 0x29
DEFAULT_SKILLS = (0x3B, 0x35, 0x31)

CHEAT = """
540D0000 01896C20
780D0000 00000029
610D0000 00000000 0000003B
780D0000 00000001
610D0000 00000000 00000035
780D0000 00000001
610D0000 00000000 00000031
"""


def word_at(image: bytes, offset: int) -> int:
    return struct.unpack_from("<I", image, offset)[0]


def branch_target(image: bytes, site: int) -> int:
    word = word_at(image, site)
    assert word & 0x0E000000 == 0x0A000000, f"{site:08X} is not a BL"
    displacement = (word & 0xFFFFFF) << 2
    if displacement & 0x2000000:
        displacement -= 0x4000000
    return site + 8 + displacement


def run_cheat(text: str, pointer: int) -> list[tuple[int, int]]:
    """按 common/dmnt-vm/upstream/dmnt_cheat_vm.cpp 的语义执行原始金手指, 返回 (地址, 字节) 写入序列。"""
    words: list[int] = []
    for line in text.splitlines():
        line = line.split("//")[0].strip()
        if not line or line.startswith("["):
            continue
        words.extend(int(token, 16) for token in line.split())

    registers = [0] * 16
    memory: dict[int, int] = {SKILL_LIST_GLOBAL: pointer}
    writes: list[tuple[int, int]] = []
    index = 0
    while index < len(words):
        opcode = words[index] >> 28
        first = words[index]
        index += 1
        width = (first >> 24) & 0xF
        if opcode == 0x5:  # 5TMRI0AA AAAAAAAA: 寄存器 = *(宽度*)地址
            register = (first >> 16) & 0xF
            address = ((first & 0xFF) << 32) | words[index]
            index += 1
            registers[register] = memory.get(address, 0) & 0xFFFFFFFF
        elif opcode == 0x7:  # 7T0RC000 VVVVVVVV: 寄存器 += 立即数
            register = (first >> 16) & 0xF
            assert (first >> 12) & 0xF == 0, "only Addition is used by this cheat"
            registers[register] = (registers[register] + words[index]) & 0xFFFFFFFF
            index += 1
        elif opcode == 0x6:  # 6T0RIor0 VVVVVVVV VVVVVVVV: *(宽度*)寄存器 = 立即数
            register = (first >> 16) & 0xF
            mask = (1 << (width * 8)) - 1
            value = ((words[index] << 32) | words[index + 1]) & mask
            index += 2
            address = registers[register]
            for byte in range(width):
                writes.append((address + byte, (value >> (byte * 8)) & 0xFF))
        else:
            raise AssertionError(f"unexpected opcode {opcode:X} at word {index - 1}")
    return writes


class ImageEvidence(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        if not IMAGE.exists():
            raise unittest.SkipTest(f"missing {IMAGE}")
        cls.image = IMAGE.read_bytes()

    def test_got_slot_points_at_skill_list(self):
        self.assertEqual(word_at(self.image, GOT_SLOT), SKILL_LIST_GLOBAL)

    def test_constructor_stores_this_into_global(self):
        # 0x4CF438: push {r4,r5,r6,lr} —— 技能表对象构造函数
        self.assertEqual(word_at(self.image, LIST_CTOR), 0xE92D4070)
        # 0x4CF554: str r4, [r6] —— *(&global) = this
        self.assertEqual(word_at(self.image, LIST_CTOR_STORE), 0xE5864000)

    def test_record_accessor_is_plus_0x1c(self):
        # add r0, r0, #0x1c
        self.assertEqual(word_at(self.image, RECORD_ACCESSOR), 0xE280001C)

    def test_skill_query_reads_three_ids(self):
        self.assertEqual(word_at(self.image, SKILL_QUERY), 0xE5D0200D)  # ldrb r2, [r0, #0xd]
        self.assertEqual(word_at(self.image, SKILL_QUERY + 4), 0xE1520001)  # cmp r2, r1
        self.assertEqual(word_at(self.image, 0x4D3A24), 0xE5D0200F)  # ldrb r2, [r0, #0xf]
        # 查询在猫饭记录 +0xD..+0xF 上比较 skillId
        self.assertEqual((word_at(self.image, SKILL_QUERY) & 0xFFF), 0xD)
        src = LIB_RS.read_text(encoding="utf-8")
        self.assertIn("const SKILL_QUERY_PROLOGUE: [u32; 2] = [0xE5D0200D, 0xE1520001];", src)

    def test_record_clear_zeroes_ids(self):
        # mov r1, #0; strb r1, [r0, #0x29] (记录 +0xd)
        self.assertEqual(word_at(self.image, RECORD_CLEAR), 0xE3A01000)
        self.assertEqual(word_at(self.image, RECORD_CLEAR + 4), 0xE5E01004)

    def test_meal_apply_copies_ids_into_record(self):
        # push {r4,r5,r6,r7,r8,sb,sl,lr}; sub sp, sp, #0x10
        self.assertEqual(word_at(self.image, MEAL_APPLY), 0xE92D47F0)
        self.assertEqual(word_at(self.image, MEAL_APPLY + 4), 0xE24DD010)
        src = LIB_RS.read_text(encoding="utf-8")
        self.assertIn("const MEAL_APPLY_PROLOGUE: [u32; 2] = [0xE92D47F0, 0xE24DD010];", src)
        self.assertEqual(branch_target(self.image, 0x1A5D98), RECORD_ACCESSOR)
        self.assertEqual(branch_target(self.image, 0x1A5DA0), RECORD_CLEAR)
        # strbne r?, [r?, #0xd] 三次
        self.assertEqual(word_at(self.image, 0x1A5E9C), 0x15C7000D)
        self.assertEqual(word_at(self.image, 0x1A5EB8), 0x15C2100D)
        self.assertEqual(word_at(self.image, 0x1A5EC8), 0x15C0100D)

    def test_registry_lists_record_pointer(self):
        # main+0x25FF80: bl 记录访问器; 0x25FF90: b 0x26FDB8(注册记录)
        self.assertEqual(branch_target(self.image, 0x25FF80), RECORD_ACCESSOR)
        self.assertEqual(branch_target(self.image, 0x25FF94), 0x26FDB8)

    def test_effect_tier_thresholds(self):
        # main+0x1A74A4..0x1A77B0: 攻击(<=4/<=6/>=7)、防御(<=9/<=14/>=15)、
        # 五属性耐性(<=4/<=9/>=10, 即 3=小、5/7=中、10=大, 无“特大”)。
        self.assertEqual(word_at(self.image, 0x1A7764), 0xE3530006)  # cmp r3, #6 (attack M/L)
        self.assertEqual(word_at(self.image, 0x1A776C), 0x93530004)  # cmpls r3, #4 (attack S/M)
        self.assertEqual(word_at(self.image, 0x1A778C), 0xE353000E)  # cmp r3, #14 (defense M/L)
        self.assertEqual(word_at(self.image, 0x1A7794), 0x93530009)  # cmpls r3, #9 (defense S/M)
        self.assertEqual(word_at(self.image, 0x1A764C), 0xE35A000A)  # cmp sl, #10 (res M/L)
        self.assertEqual(word_at(self.image, 0x1A769C), 0xE35A0005)  # cmp sl, #5 (res S/M)
        self.assertEqual(word_at(self.image, 0x1A752C), 0xE35A0009)  # cmp sl, #9 (res M/L alt)
        self.assertEqual(word_at(self.image, 0x1A758C), 0xE35A0004)  # cmp sl, #4 (res S/M alt)


class CheatEquivalence(unittest.TestCase):
    """原始金手指与我们锁定的位置必须是同一处。"""

    def test_cheat_writes_the_three_ids(self):
        fake = 0x1234_5000
        writes = run_cheat(CHEAT, fake)
        self.assertEqual(
            writes,
            [
                (fake + FOOD_SKILL_OFFSET + 0, DEFAULT_SKILLS[0]),
                (fake + FOOD_SKILL_OFFSET + 1, DEFAULT_SKILLS[1]),
                (fake + FOOD_SKILL_OFFSET + 2, DEFAULT_SKILLS[2]),
            ],
        )

    def test_record_offset_differs_by_0xd(self):
        # 技能表对象 +0x29 == 记录(+0x1C) +0xD
        self.assertEqual(FOOD_SKILL_OFFSET - FOOD_RECORD_OFFSET, 0xD)


class SourceConsistency(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        if not LIB_RS.exists():
            raise unittest.SkipTest(f"missing {LIB_RS}")
        cls.source = LIB_RS.read_text(encoding="utf-8")

    def assert_source(self, needle: str):
        self.assertIn(needle, self.source)

    def function_body(self, name: str) -> str:
        start = self.source.index(f"fn {name}(")
        return self.source[start : self.source.index("\n}\n", start)]

    def test_global_and_offsets(self):
        self.assert_source("const SKILL_LIST_GLOBAL: u32 = 0x1896_C20;")
        self.assert_source("const DISH_RECORD: u32 = 0x1C;")
        self.assert_source("const SAUCE_RECORD: u32 = 0x2C;")
        self.assert_source("const SKILL_OFF: u32 = 0xD;")
        self.assert_source("const PARAM_LEN: u32 = 9;")

    def test_entry_offsets(self):
        # 菜谱项结构: +0x0D/+0x0E/+0x11.. 归料理记录, +0x0F/+0x10/+0x18.. 归酱料记录
        self.assert_source("const ENTRY_DISH_PARAM: u32 = 0x0D;")
        self.assert_source("const ENTRY_DISH_LEVEL: u32 = 0x0E;")
        self.assert_source("const ENTRY_DISH_EFFECTS: u32 = 0x11;")
        self.assert_source("const ENTRY_SAUCE_PARAM: u32 = 0x0F;")
        self.assert_source("const ENTRY_SAUCE_LEVEL: u32 = 0x10;")
        self.assert_source("const ENTRY_SAUCE_EFFECTS: u32 = 0x18;")

    def test_default_skills(self):
        self.assert_source("const DEFAULT_SKILLS: [u8; 3] = [0x3B, 0x35, 0x31];")

    def test_hook_offsets(self):
        self.assert_source("#[forge::hook(offset = 0x1A5D5C)]")
        self.assert_source("#[forge::hook(offset = 0x4D3A08)]")

    def test_lock_tick_and_validation(self):
        # 不开线程(加载器没导出 nnos* 符号), 用每帧的 FreeRender 回调做 tick
        self.assert_source("#[forge::imgui_free_render]")
        self.assertNotIn("thread::Builder", self.source)
        self.assert_source("forge::install_hook!(base, meal_apply);")
        self.assert_source("forge::install_hook!(base, skill_query);")

    def test_meal_id_semantics(self):
        # 餐品ID = 游戏内列表序号, 与表内顺序相反
        self.assert_source("fn table_index(id: u32, count: u32) -> u32")
        self.assert_source("count.saturating_sub(1).saturating_sub(")
        self.assert_source("fn apply_meal(id: u32)")
        self.assert_source("fn apply_preset(index: usize)")

    def test_auto_meal_picks_highest_attack(self):
        self.assert_source("const EFFECT_ATTACK: u32 = 0;")
        self.assert_source("(effects + EFFECT_ATTACK) as *const u8")
        self.assert_source("fn best_attack_meal() -> Option<u32>")
        self.assert_source("let dish = attack(entry + ENTRY_DISH_EFFECTS);")
        self.assert_source("let sauce = attack(entry + ENTRY_SAUCE_EFFECTS);")
        # 料理加成优先, 并列看酱料; 不能只看单块里的较大值
        self.assert_source("if (dish, sauce) > best.0 {")

    def test_auto_meal_validates_table_once(self):
        """整张表只查一次页表: 逐项检查时 99 项要 297 次 svc。"""
        body = self.function_body("find_best_attack_meal")
        self.assertEqual(body.count("mem::readable"), 1)
        self.assertIn("count.checked_mul(ENTRY_STRIDE)?", body)
        self.assertNotIn("read_params", body)

    def test_pin_validates_both_records_once(self):
        """pin 每帧都跑: 一次检查要覆盖之后访问的全部字节, 循环里不能再做 svc。"""
        self.assert_source("const PIN_SPAN: u32 = SAUCE_RECORD + SKILL_OFF + 3 - DISH_RECORD - 4;")
        body = self.function_body("pin")
        self.assertEqual(body.count("mem::readable"), 1)
        self.assertIn("mem::readable(list + DISH_RECORD + 4, PIN_SPAN)", body)

        dish, sauce, skill_off, param_len = 0x1C, 0x2C, 0xD, 9
        start = dish + 4
        end = start + (sauce + skill_off + 3 - dish - 4)
        for first, length in (
            (dish + 4, param_len),
            (dish + skill_off, 3),
            (sauce + 4, param_len),
            (sauce + skill_off, 3),
        ):
            self.assertGreaterEqual(first, start)
            self.assertLessEqual(first + length, end)

    def test_meal_selection_has_one_entry_point(self):
        """配置/预设/滑条都走 apply_pick; 旧的待办不能盖掉新的选择。"""
        self.assert_source("apply_pick(settings.meal);")
        self.assert_source("apply_pick(preset.meal);")
        self.assert_source("apply_pick(pick);")
        body = self.function_body("apply_pick")
        self.assertIn("PENDING.store(u32::MAX, Relaxed);", body)
        self.assertIn("MEAL.store(u32::MAX, Relaxed);", body)

    def test_save_keeps_user_pick(self):
        """存用户的选择: -2 要能存下来, 还没进存档时也不能把 meal 改写成 -1。"""
        body = self.function_body("save_config")
        self.assertIn("meal: PICK.load(Relaxed),", body)
        self.assertNotIn("MEAL.load", body)

    def test_both_records_written(self):
        # 两条记录都写(料理 +0x1C、酱料 +0x2C), 料理耐力 +0x19 封顶 0x32
        self.assert_source("for record in [DISH_RECORD, SAUCE_RECORD]")
        self.assert_source("static DISH_PARAMS: Params = Params::new();")
        self.assert_source("static SAUCE_PARAMS: Params = Params::new();")
        self.assert_source("record != list + DISH_RECORD && record != list + SAUCE_RECORD")
        self.assert_source("raw.saturating_add(0x19).min(0x32)")

    def test_sauce_stamina_keeps_raw_value(self):
        """酱料记录 +5 抄原值: 游戏 0x1A5E54 那里不加 0x19。"""
        self.assert_source("fn dish_stamina(player: u32, entry: u32) -> u8")
        self.assert_source(
            "write_volatile((sauce + 5) as *mut u8, "
            "read_volatile((entry + ENTRY_SAUCE_LEVEL) as *const u8));"
        )
        self.assertEqual(self.function_body("apply_meal").count("dish_stamina("), 1)

    def test_pending_meal_retried(self):
        """玩家还没进存档时点预设也要在之后补上。"""
        self.assert_source("static PENDING: AtomicU32 = AtomicU32::new(u32::MAX);")
        self.assert_source("fn request_meal(id: u32)")
        self.assert_source("apply_meal(pending);")
        # 成功套用后清掉待办
        self.assert_source("PENDING.store(u32::MAX, Relaxed);")

    def test_meal_slider_in_menu(self):
        """菜单里能用滑条改餐品ID: -2 自动 / -1 不改 / 0..98 指定。"""
        self.assert_source("static PICK: AtomicI32 = AtomicI32::new(config::MEAL_DEFAULT);")
        # 菜单标签来自文字表(`text.rs`), 中英两张表共用 `###cat_food_lock_meal` 这个 ID
        text = TEXT_RS.read_text(encoding="utf-8")
        self.assertIn('c"Meal id (-2 auto, -1 keep)###cat_food_lock_meal"', text)
        self.assertEqual(text.count('###cat_food_lock_meal"'), 2)
        self.assert_source("t.meal,")
        self.assert_source("config::MEAL_AUTO,\n        config::MEAL_MAX,")
        # 松手才写内存, 拖动过程中不刷屏
        self.assert_source("if forge::imgui::is_item_deactivated_after_edit() {")
        self.assert_source("fn apply_pick(pick: i32)")
        self.assert_source("fn draw_meal_info(pick: i32, lang: usize, t: &'static text::Text)")
        self.assert_source("const EFFECT_COLORS: [forge::sys::imgui::ImVec4; 7]")
        self.assert_source("forge::imgui::text_colored(EFFECT_COLORS[kind], cstr);")
        self.assert_source("fn draw_meal_diag(id: u32, index: u32, raw_sta: u8, is_auto: bool)")
        # 平时不显示内部调试字段; 仅在勾选诊断日志时显示
        diag_body = self.function_body("draw_meal_diag")
        self.assertIn("if !DIAG.load(Relaxed) {", diag_body)
        # 档位阈值复刻 main+0x1A74A4..0x1A77B0, 不再虚构 XL
        tier_body = self.function_body("effect_tier_index")
        self.assertIn("value <= 4", tier_body)
        self.assertIn("value <= 9", tier_body)
        self.assertIn("value <= 14", tier_body)
        self.assertNotIn('"XL"', self.source)

    def test_meal_above_skill_combos(self):
        """餐品ID 放在技能槽上面; 技能槽改为下拉框并附官方效果说明。"""
        body = self.function_body("menu_body")
        self.assertLess(body.index("t.meal,"), body.index("draw_skill_slot("))
        self.assertLess(body.index("draw_meal_info("), body.index("draw_skill_slot("))
        combo_body = self.function_body("draw_skill_slot")
        for needle in (
            "forge::imgui::begin_combo(",
            "forge::imgui::selectable(",
            "igSetItemDefaultFocus()",
            "forge::imgui::end_combo()",
            "skills::label(lang,",
            "skills::desc(lang,",
            "forge::imgui::text_wrapped(",
        ):
            self.assertIn(needle, combo_body)
        skills_rs = (MOD / "plugin/src/skills.rs").read_text(encoding="utf-8")
        self.assertIn("pub const SKILL_COUNT: usize = 66;", skills_rs)
        for sample in (
            'c"0x3B 猫之骑乘高手"',
            'c"0x3B Felyne Rider"',
            'c"更容易骑乘怪物。"',
            'c"0x35 猫之短期催眠术"',
            'c"0x31 猫之打磨术"',
        ):
            self.assertIn(sample, skills_rs)

    def test_menu_is_trimmed(self):
        text = TEXT_RS.read_text(encoding="utf-8")
        # 旧 `##foodlock` 标签全部换成文字表 ID
        self.assertNotIn("##foodlock", self.source)
        self.assertNotIn("##foodlock", text)
        self.assertNotIn("Save config", self.source + text)
        self.assertIn('c"Diagnostic log###cat_food_lock_diagnostic"', text)
        self.assertEqual(text.count('###cat_food_lock_diagnostic"'), 2)
        for removed in (
            "Dump meal state##foodlock",
            "Dump skill table##foodlock",
            "Reverse dish order##foodlock",
            "Apply dish (no canteen)##foodlock",
            "Reset to defaults##foodlock",
            "Reload config##foodlock",
            "Dish index##foodlock",
        ):
            self.assertNotIn(removed, self.source)
        # 采样用的探针/钩子已删
        for probe in ("fn log_preview", "fn dump_skill_table", "0x1A695C"):
            self.assertNotIn(probe, self.source)

    def test_preset_label_shows_name_only(self):
        self.assert_source("fn preset_label(buf: &mut [u8], index: usize, name: &str) -> usize")
        self.assert_source("b\" - \"")
        # `###` 之后只含下标: 切换菜单语言(preset / 预设)不改变按钮 ID
        self.assert_source("b\"###cat_food_lock_preset\"")
        self.assertNotIn("b\"##preset\"", self.source)

    def test_no_panic_paths(self):
        """插件是 panic = "abort": 所有源文件(含 text.rs / font.rs)都不能有 panic 路径。"""
        for path in sorted((MOD / "plugin/src").glob("*.rs")):
            code = "\n".join(
                l for l in path.read_text(encoding="utf-8").splitlines() if not l.lstrip().startswith("//")
            )
            for word in (".unwrap()", ".expect(", "panic!", "assert!", "unreachable!", "todo!"):
                self.assertNotIn(word, code, f"{path.name}: {word}")
        self.assertTrue(TEXT_RS.exists())


class ConfigModule(unittest.TestCase):
    """配置文件: 存储路径、预设、餐品ID与容错解析。"""

    CONFIG_RS = MOD / "plugin/src/config.rs"

    @classmethod
    def setUpClass(cls):
        if not cls.CONFIG_RS.exists():
            raise unittest.SkipTest(f"missing {cls.CONFIG_RS}")
        cls.source = cls.CONFIG_RS.read_text(encoding="utf-8")

    def test_storage_path(self):
        self.assertIn('const FILE_NAME: &str = "cat_food_lock.ini";', self.source)
        self.assertIn('const LEGACY_FILE_NAME: &str = "food_skill_lock.ini";', self.source)
        self.assertIn("savedata::mount()", self.source)
        self.assertIn('format!("{}:/{}", savedata::mount_point(), FILE_NAME)', self.source)

    def test_preset_crud_and_autosave_rev(self):
        """支持在 Forge 菜单里新增 / 覆盖 / 删除预设, 并纳入自动保存指纹。"""
        for needle in (
            "pub fn preset_rev() -> u32",
            "pub fn add_preset(name: &str, skills: [u8; 3], meal: i32) -> Option<usize>",
            "pub fn update_preset(index: usize, name: Option<&str>, skills: [u8; 3], meal: i32) -> bool",
            "pub fn remove_preset(index: usize) -> bool",
        ):
            self.assertIn(needle, self.source)
        lib = LIB_RS.read_text(encoding="utf-8")
        self.assertIn("config::preset_rev() as i32,", lib)
        for needle in (
            "fn draw_presets(lang: usize, t: &'static text::Text)",
            "fn default_preset_name<'a>(",
            "forge::imgui::input_text_with_hint(",
            "config::add_preset(",
            "config::update_preset(",
            "config::remove_preset(",
        ):
            self.assertIn(needle, lib)

    def test_presets_parsing(self):
        self.assertIn("pub const MAX_PRESETS: usize = 16;", self.source)
        self.assertIn("pub const MEAL_MAX: i32 = 98;", self.source)
        self.assertIn('format!("preset.{index}")', self.source)
        for key in ("name", "skill1", "skill2", "skill3", "meal"):
            self.assertIn(f'"{key}"', self.source)

    def test_general_keys(self):
        for key in ("enabled", "diagnostic", "active", "meal"):
            self.assertIn(f'"{key}"', self.source)
        # 旧 dish 键名与反转顺序的设计已移除
        self.assertNotIn('"dish"', self.source)
        self.assertNotIn("reverse_dish", self.source)

    def test_inline_comment_tolerant(self):
        # `meal = -2   ; 自动` 与 `skill1 = 0x3B` 都能解析
        self.assertIn("fn parse_int(text: &str) -> Option<i32>", self.source)
        self.assertIn("text.find([';', '#'])", self.source)
        self.assertIn('strip_prefix("0x")', self.source)
        self.assertNotIn("value.parse::<i32>()", self.source)

    def test_template_written_when_missing(self):
        self.assertIn("fn default_ini() -> Ini", self.source)
        self.assertIn("Writer::write(&path, &template)", self.source)

    def test_reader_cannot_panic(self):
        """forge Reader::read 遇到 BOM/首节前的键会 unwrap panic; 必须用自己的读取与解析。"""
        code = "\n".join(l for l in self.source.splitlines() if not l.lstrip().startswith("//"))
        self.assertNotIn("Reader::read(", code)
        self.assertNotIn("Reader,", code)
        self.assertIn("fn read_file(path: &str) -> FileState", self.source)
        self.assertIn("fn parse_ini(text: &str) -> Ini", self.source)
        self.assertIn('strip_prefix(b"\\xEF\\xBB\\xBF")', self.source)
        # 文件存在但不能用时不覆盖用户的文件
        unusable = self.source.split("FileState::Unusable(reason) =>", 1)[1].split("}", 1)[0]
        self.assertNotIn("Writer::write", unusable)

    def test_sample_file_matches_keys(self):
        sample = MOD / "cat_food_lock.ini"
        if not sample.exists():
            self.skipTest("sample config missing")
        text = sample.read_text(encoding="utf-8")
        self.assertIn("[general]", text)
        self.assertIn("[preset.0]", text)
        for key in ("meal", "skill1", "skill2", "skill3"):
            self.assertIn(key, text)
        self.assertIn("meal = 16", text)

    def test_default_meal_matches_export(self):
        self.assertIn("pub const MEAL_DEFAULT: i32 = 16;", self.source)
        meals = MOD / "data/meals.tsv"
        if not meals.exists():
            self.skipTest("meals.tsv missing")
        rows = meals.read_text(encoding="utf-8").splitlines()
        header = rows[0].split("\t")
        attack = header.index("attack")
        dragon = header.index("dragon_res")
        best = [r.split("\t") for r in rows[1:] if r.split("\t")[attack] == "7"]
        self.assertTrue(best, "no attack-L meal in meals.tsv")
        default = next(r for r in best if r[0] == "16")
        self.assertEqual(default[dragon], "3", "meal 16 should be attack L + dragon S")
        self.assertEqual(default[header.index("vitality")], "50")
        self.assertEqual(default[header.index("stamina")], "25")
        self.assertEqual(default[header.index("stamina_applied")], "50")

    def test_stamina_applied_column(self):
        """耐力进记录要 +0x19 封顶 0x32: 0→25, 25→50, 50→50 (main+0x1A5D5C)。"""
        meals = MOD / "data/meals.tsv"
        if not meals.exists():
            self.skipTest("meals.tsv missing")
        rows = meals.read_text(encoding="utf-8").splitlines()
        header = rows[0].split("\t")
        raw = header.index("stamina")
        applied = header.index("stamina_applied")
        for row in (r.split("\t") for r in rows[1:]):
            value = int(row[raw])
            self.assertEqual(int(row[applied]), min(value + 0x19, 0x32), row[0])
            self.assertGreaterEqual(int(row[applied]), 0x19)

    def test_export_anchors(self):
        """4 个游戏内实测锚点: 名称 + 体力/耐力 + 效果档位。"""
        meals = MOD / "data/meals.tsv"
        if not meals.exists():
            self.skipTest("meals.tsv missing")
        rows = meals.read_text(encoding="utf-8").splitlines()
        header = rows[0].split("\t")
        by_id = {r.split("\t")[0]: r.split("\t") for r in rows[1:]}
        anchors = {
            "96": ("首鸣龙肉包饭", "10", "0"),
            "89": ("沙丘炒饭", "0", "25"),
            "50": ("花生奶油松饼", "40", "25"),
            "16": ("伏特加蒸贝鲁纳茄子", "50", "25"),
        }
        for meal_id, (name, vitality, stamina) in anchors.items():
            row = by_id[meal_id]
            self.assertEqual(row[header.index("dish_name")], name)
            self.assertEqual(row[header.index("name_source")], "verified")
            self.assertEqual(row[header.index("vitality")], vitality)
            self.assertEqual(row[header.index("stamina")], stamina)

        # G 级那一段按 265 + 表内序 - 77 取名: 防御最高的 11 号也是茄子料理
        g_rank = by_id["11"]
        self.assertEqual(g_rank[header.index("name_source")], "gmd")
        self.assertIn("贝鲁纳茄子", g_rank[header.index("dish_name")])

    def test_names_come_from_game_text(self):
        """99 项名字全部取自 Kitchen GMD(含 7 份推车摊基础套餐): 来源只有 gmd / verified, 且互不重复。"""
        meals = MOD / "data/meals.tsv"
        if not meals.exists():
            self.skipTest("meals.tsv missing")
        rows = meals.read_text(encoding="utf-8").splitlines()
        header = rows[0].split("\t")
        name = header.index("dish_name")
        source = header.index("name_source")
        english = header.index("dish_name_en")
        summary = header.index("summary")
        named = [r.split("\t") for r in rows[1:] if r.split("\t")[name]]
        self.assertEqual(len(named), 99, "全部 99 项(含 7 份推车摊基础套餐)都应该有名字")
        self.assertEqual(len({r[name] for r in named}), len(named), "名字有重复, 偏移错了")
        self.assertEqual({r[source] for r in named}, {"gmd", "verified"})
        for row in named:
            self.assertTrue(row[english].strip(), f"meal {row[0]} 缺英文名")
            self.assertNotIn("特大", row[summary], f"meal {row[0]} 不应标为特大(游戏阈值 10=大)")

        # plugin/src/meals.rs 与 meals.tsv 同步
        meals_rs = (MOD / "plugin/src/meals.rs").read_text(encoding="utf-8")
        self.assertIn("pub const MEAL_COUNT: usize = 99;", meals_rs)
        for sample in ("伏特加蒸贝鲁纳茄子", "Steamed Bherna Eggplant", "推车摊的究极套餐", "Ultimate Rice"):
            self.assertIn(f'"{sample}"', meals_rs)

        # 技能行内容(id(名称))与技能 ID 对照表
        self.assertIn("dish_skills", header)
        self.assertIn("sauce_skills", header)
        doc = (MOD / "docs/MEALS.md").read_text(encoding="utf-8")
        for probe in ("0x3B", "0x35", "0x31", "骑乘上手", "短期催眠术", "研磨术"):
            self.assertIn(probe, doc, f"skill id table missing {probe}")


class FontModule(unittest.TestCase):
    """Forge 默认字体没有中日韩, 插件自带一只子集字体。"""

    FONT_RS = MOD / "plugin/src/font.rs"
    FONT = MOD / "assets/catfood-cjk.ttf"
    LICENSE = MOD / "assets/OFL.txt"
    PACKAGED = MOD / "release/Cat-Food-Lock/romfs/nativeNX/catfood/catfood-cjk.ttf"
    INI = MOD / "cat_food_lock.ini"

    def test_module_wiring(self):
        if not self.FONT_RS.exists():
            raise unittest.SkipTest("font.rs missing")
        source = self.FONT_RS.read_text(encoding="utf-8")
        self.assertIn('c"app:/nativeNX/catfood/catfood-cjk.ttf"', source)
        # 必须走 ImFont::load(默认配置 + 按需烘焙), 不能自己传 ImFontConfig/GlyphRanges:
        # 绑定结构与加载器不一致时范围表会被误读, 每个字退化成 notdef 方框。
        self.assertIn("ImFont::load(FONT_PATH)", source)
        self.assertNotIn("load_with", source)
        self.assertNotIn("build_ranges", source)
        self.assertIn("imgui::push_font", source)
        self.assertIn("imgui::pop_font", source)
        # `forge_onImGuiInit` 是加载器唯一的补字体时机
        lib = LIB_RS.read_text(encoding="utf-8")
        self.assertIn("pub extern \"C\" fn forge_onImGuiInit", lib)
        self.assertIn("font::init(ctx)", lib)

    def test_font_asset(self):
        self.assertTrue(self.FONT.exists(), "catfood-cjk.ttf missing")
        self.assertTrue(self.LICENSE.exists(), "OFL license missing")
        self.assertEqual(
            self.FONT.read_bytes(), self.PACKAGED.read_bytes(), "packaged font out of sync"
        )

    def test_font_has_truetype_outlines(self):
        """ImGui 用 stb_truetype, 它画不出 CID-keyed CFF —— 必须是 glyf 轮廓。"""
        if not self.FONT.exists():
            raise unittest.SkipTest("font asset missing")
        try:
            from fontTools.ttLib import TTFont
        except ImportError:
            raise unittest.SkipTest("fontTools not installed")
        font = TTFont(self.FONT, lazy=True)
        self.assertIn("glyf", font, "font must use TrueType outlines")
        self.assertNotIn("CFF ", font, "CFF/CID outlines break stb_truetype")

    def test_font_covers_sample_names(self):
        """字体要覆盖配置文件里所有中文预设名(名字改了就得重新做子集)。"""
        if not self.FONT.exists():
            raise unittest.SkipTest("font asset missing")
        try:
            from fontTools.ttLib import TTFont
        except ImportError:
            raise unittest.SkipTest("fontTools not installed")
        cmap = TTFont(self.FONT, lazy=True).getBestCmap()
        names = [
            line.split("=", 1)[1].strip()
            for line in self.INI.read_text(encoding="utf-8").splitlines()
            if line.strip().startswith("name =")
        ]
        self.assertTrue(names, "sample ini has no preset name")
        for name in names:
            for ch in name:
                if ch.isascii():
                    continue
                self.assertIn(ord(ch), cmap, f"font lacks {ch!r} from preset name {name!r}")

    def test_nro_embeds_font_path(self):
        if not NRO.exists():
            raise unittest.SkipTest(f"missing {NRO}")
        data = NRO.read_bytes()
        self.assertIn(b"app:/nativeNX/catfood/catfood-cjk.ttf", data)
        self.assertIn(b"forge_onImGuiInit", data)


class Artifact(unittest.TestCase):
    def test_nro_header(self):
        if not NRO.exists():
            raise unittest.SkipTest(f"missing {NRO} (run scripts/mod.py build cat-food-lock)")
        data = NRO.read_bytes()
        self.assertEqual(data[0x10:0x14], b"NRO0")


if __name__ == "__main__":
    unittest.main()
