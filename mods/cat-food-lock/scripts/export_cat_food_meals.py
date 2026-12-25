#!/usr/bin/env python3
"""从 kitchenListMenu.kcm 导出全部猫饭(餐品)与 meal ID, 带料理名称。

数据来源:
  extracted/mhgu_1.4.0/romfs/nativeNX/table/kitchenListMenu.kcm
  analysis/mhgu_1.4.0_text/messages.tsv  (Kitchen_eng / Kitchen_chS 名称)

kcm 布局(逆向结论, 见 mods/cat-food-lock/README.md §2):

    +0x00  float  1.0                         (文件头)
    +0x04  99 x 0x23 字节的餐品项
        项内:
        +0x04  u32  料理 ID   -1 = 空
        +0x08  u32  酱料 ID   -1 = 空
        +0x0C  u8   菜单等级  1/2/3
        +0x0D  u8   料理体力
        +0x0E  u8   料理耐力(记录里是 min(该值 + 0x19, 0x32), 见 main+0x1A5D5C)
        +0x0F  u8   酱料体力
        +0x10  u8   酱料耐力
        +0x11  7B   料理食事效果
        +0x18  7B   酱料食事效果

    效果字节的下标就是效果种类, 数值就是加成:
        0 攻击  1 防御  2 火耐  3 水耐  4 雷耐  5 冰耐  6 龙耐

运行时餐品列表(玩家+0x1E4)与这里的顺序一致; 游戏界面按反序显示,
所以 meal_id = 98 - table_index(插件内部换算)。

料理名称: 全部取自 `Kitchen_*.gmd`, 不靠猜。菜单 99 项的名字在 GMD 里分成两段
(134..210 的前 77 项 + 265..286 的 22 项 G 级餐品), 中间夹着 UI 文本和食材名;
`validate_names()` 用 GMD 自己的标记句(211 "请选择第一种食材"、287 "【清淡】")钉住边界,
再用 4 个游戏内实测锚点校验偏移, 布局一变就直接报错。

用法:
    python -B mods/cat-food-lock/scripts/export_cat_food_meals.py
"""
from __future__ import annotations

import csv
import struct
from pathlib import Path

from mhgu import paths

MOD = Path(__file__).resolve().parents[1]
KCM = paths.ROMFS / "table/kitchenListMenu.kcm"
MESSAGES = paths.MESSAGES
SKILL_REF = MOD / "reverse/NS怪猎GU_v1.4猫饭自定义.txt"
OUT_TSV = MOD / "data/meals.tsv"
OUT_MD = MOD / "docs/MEALS.md"
OUT_RS = MOD / "plugin/src/meals.rs"
OUT_SKILLS_RS = MOD / "plugin/src/skills.rs"

STRIDE = 0x23
BASE = 0x04
COUNT = 99
SKILL_COUNT = 66

# 英文名中仅有的两个带音标拉丁字符(è/é)规范为 ASCII, 保证英文菜单用 Forge 默认拉丁字体绝对不乱码。
ASCII_REPLACEMENTS = str.maketrans({"è": "e", "é": "e"})
# catSkillData_chS 说明里唯一不在 GB2312 的半角中点(0xFF65, 0x0E 猫之采集术)替换为中文顿号。
ZH_DESC_REPLACEMENTS = str.maketrans({"･": "、"})

# 料理耐力进记录时的换算(`main+0x1A5D5C`): 今天还没吃饭时写 +0x0E + 0x19, 封顶 0x32;
# 否则(以及餐品没解锁时)直接写 0x32。酱料那段(+0x10)是原值, 不做换算。
STAMINA_BASE = 0x19
STAMINA_CAP = 0x32

# 用游戏内实测的锚点校准过的 (meal_id -> 名称)。
# 依据: 该餐品的体力/耐力/效果数值能在表里唯一对上。
VERIFIED_MEAL_NAMES = {
    96: "首鸣龙肉包饭",        # 料理0  体力10 耐力0  攻击小
    89: "沙丘炒饭",            # 料理9  体力0  耐力25 防御小
    50: "花生奶油松饼",        # 料理12 体力40 耐力25 攻击中
    16: "伏特加蒸贝鲁纳茄子",  # 料理22 体力50 耐力25 攻击大 + 龙耐小
}

# Kitchen GMD 里的名称表(整段布局见 validate_names):
#   134..210  菜单前 77 项(表内序 0..76)
#   211..250  UI 文本(211 = "请选择第一种食材")
#   251..264  14 个食材名
#   265..286  菜单后 22 项(G 级, 表内序 77..98)
#   287..300  14 个调理法/口味名
NAME_BASE_MAIN = 134
NAME_BASE_G = 265
NAME_MAIN_COUNT = 77
NAME_G_COUNT = COUNT - NAME_MAIN_COUNT


def name_index(table: int) -> int:
    """表内序 → Kitchen GMD 消息序号。"""
    if table < NAME_MAIN_COUNT:
        return NAME_BASE_MAIN + table
    return NAME_BASE_G + table - NAME_MAIN_COUNT


def validate_names(chinese: dict[int, str], english: dict[int, str]) -> None:
    """钉死名字块的两个边界, 布局一变就报错, 不再静默产出错名。

    证据都来自 GMD 自己: 211 起是"请选择第一种食材"这类 UI 文本, 287 起是
    "【清淡】/(Plain)" 这类调理法名; 两段名字各 77 / 22 条, 正好 99 条且互不重复。
    """
    for lang, table, menu_marker, style_marker in (
        ("chS", chinese, "请选择", "【"),
        ("eng", english, "Choose the first", "("),
    ):
        tail_main = NAME_BASE_MAIN + NAME_MAIN_COUNT
        tail_g = NAME_BASE_G + NAME_G_COUNT
        if not table.get(tail_main, "").startswith(menu_marker):
            raise SystemExit(f"{lang}: 第 {tail_main} 条不是菜单 UI 文本, 名字块边界变了")
        if not table.get(tail_g, "").startswith(style_marker):
            raise SystemExit(f"{lang}: 第 {tail_g} 条不是调理法名, G 级名字块边界变了")
        values = [table.get(name_index(index), "") for index in range(COUNT)]
        if any(not value for value in values):
            raise SystemExit(f"{lang}: 名字块里有空项")
        if len(set(values)) != len(values):
            raise SystemExit(f"{lang}: 名字块里有重复项")

    # 4 个游戏内实测锚点必须和 GMD 同一条对上, 否则说明整块偏移错了。
    for meal_id, expected in VERIFIED_MEAL_NAMES.items():
        index = name_index(COUNT - 1 - meal_id)
        if chinese.get(index) != expected:
            raise SystemExit(
                f"anchor meal {meal_id}: GMD[{index}] = {chinese.get(index)!r}, 期望 {expected!r}"
            )


EFFECTS = ("攻击", "防御", "火耐", "水耐", "雷耐", "冰耐", "龙耐")


def load_names(source: str) -> dict[int, str]:
    names: dict[int, str] = {}
    with MESSAGES.open(encoding="utf-8", errors="replace", newline="") as handle:
        for row in csv.DictReader(handle, delimiter="\t"):
            if row["source_path"] != f"nativeNX/{source}/table/Kitchen_{source}.gmd":
                continue
            names[int(row["message_index"])] = row["text_escaped"].replace("\\r\\n", " ").strip()
    return names


def load_skill_entries(source: str) -> dict[int, tuple[str, str]]:
    """catSkillData: 每个技能 3 条消息, +0 = 名称, +2 = 效果说明; 返回 {id: (name, desc)}。"""
    raw: dict[int, str] = {}
    with MESSAGES.open(encoding="utf-8", errors="replace", newline="") as handle:
        for row in csv.DictReader(handle, delimiter="\t"):
            if row["source_path"] != f"nativeNX/{source}/table/catSkillData_{source}.gmd":
                continue
            raw[int(row["message_index"])] = row["text_escaped"]
    entries: dict[int, tuple[str, str]] = {}
    for skill_id in range(SKILL_COUNT):
        name = raw.get(skill_id * 3, "").replace("\\r\\n", " ").strip()
        desc = raw.get(skill_id * 3 + 2, "")
        if source == "eng":
            desc = desc.replace("-\\r\\n", "").replace("\\r\\n", " ").strip()
        else:
            desc = desc.replace("\\r\\n", "").translate(ZH_DESC_REPLACEMENTS).strip()
        if name:
            entries[skill_id] = (name, desc)
    return entries


def load_skill_names(source: str) -> dict[int, str]:
    """catSkillData: 每个技能 3 条消息, 技能 ID = 消息序号 / 3。"""
    return {skill_id: name for skill_id, (name, _) in load_skill_entries(source).items()}


def load_skill_ref() -> dict[int, str]:
    """参考表 `NS怪猎GU_v1.4猫饭自定义.txt`: `1B------ 猫的换算术` -> {0x1B: 名称}。"""
    names: dict[int, str] = {}
    if not SKILL_REF.exists():
        return names
    for line in SKILL_REF.read_text(encoding="utf-8", errors="replace").splitlines():
        head, sep, tail = line.partition("---")
        if not sep:
            continue
        code = head.strip()
        name = tail.lstrip("-").strip()
        if len(code) == 2 and name:
            try:
                names[int(code, 16)] = name
            except ValueError:
                continue
    return names


# kcs: float 1.0 + u32 count + count × {u32 group, u32 level, skill0, skill1, skill2}
# 66/67 是占位(不是技能), catSkillData 只有 1..65。
KCS = paths.ROMFS / "table/kitchenListSkillSet.kcs"
KCS_STRIDE = 20
SKILL_MAX = 65


def load_skill_sets() -> list[tuple[int, ...]]:
    """kcs 每行 {group, level, skill0, skill1, skill2}, 最多 3 个技能。"""
    data = KCS.read_bytes()
    count = struct.unpack_from("<I", data, 4)[0]
    return [
        struct.unpack_from("<5I", data, 8 + index * KCS_STRIDE) for index in range(count)
    ]


def read_meals() -> list[dict]:
    data = KCM.read_bytes()
    meals = []
    for index in range(COUNT):
        base = BASE + index * STRIDE
        meals.append(
            {
                "table": index,
                "meal_id": COUNT - 1 - index,
                "level": data[base + 0x0C],
                "dish": struct.unpack_from("<I", data, base + 0x04)[0],
                "sauce": struct.unpack_from("<I", data, base + 0x08)[0],
                "vitality": data[base + 0x0D],
                "stamina": data[base + 0x0E],
                "dish_effects": list(data[base + 0x11 : base + 0x18]),
                "sauce_effects": list(data[base + 0x18 : base + 0x1F]),
            }
        )
    for meal in meals:
        meal["effects"] = list(meal["dish_effects"])
        # dish == -1 && sauce == -1 的 7 项是游戏的「推车摊套餐」(如 #0 推车摊的究极套餐):
        # 在 Kitchen_*.gmd 里有真实名字, 也会写入体力/耐力, 只是没有攻防/耐性加成。
        meal["bistro_special"] = meal["dish"] == 0xFFFFFFFF and meal["sauce"] == 0xFFFFFFFF
        meal["empty"] = (
            meal["vitality"] == 0
            and meal["stamina"] == 0
            and all(v == 0 for v in meal["effects"])
        )
        meal["stamina_applied"] = min(meal["stamina"] + STAMINA_BASE, STAMINA_CAP)
    return meals


# 料理效果字节就是面板上的加成值; 档位阈值取自游戏代码 main+0x1A74A4..0x1A77B0:
#   攻击(0x1A775C): <=4 小 / <=6 中 / >=7 大   (实值 3/5/7)
#   防御(0x1A7784): <=9 小 / <=14 中 / >=15 大 (实值 7/10/15)
#   耐性(0x1A74E0..0x1A773C): <=4 小 / <=9 中 / >=10 大 (实值 3=小, 5/7=中, 10=大; GMD 无“特大”)
TIER_NAMES = {
    0: {3: "小", 5: "中", 7: "大"},                 # 攻击
    1: {7: "小", 10: "中", 15: "大"},               # 防御
}
RESIST_TIERS = {3: "小", 5: "中", 7: "中", 10: "大"}
# 调料(调理法)那一段用另一套数值刻度, 档位含义相同。
SAUCE_TIERS = {
    0: {7: "小", 14: "中", 20: "大"},               # 攻击
    1: {7: "小", 14: "中", 20: "大"},               # 防御
}
SAUCE_RESIST_TIERS = {10: "小", 20: "中", 30: "大"}


def tier_name(kind: int, value: int) -> str:
    if kind in TIER_NAMES:
        return TIER_NAMES[kind].get(value, "")
    return RESIST_TIERS.get(value, "")


def sauce_tier_name(kind: int, value: int) -> str:
    if kind in SAUCE_TIERS:
        return SAUCE_TIERS[kind].get(value, "")
    return SAUCE_RESIST_TIERS.get(value, "")


def describe(meal: dict, _tiers: object = None) -> str:
    parts = []
    for kind, name in enumerate(EFFECTS):
        value = meal["effects"][kind]
        if value:
            parts.append(f"{name}{tier_name(kind, value)}{value}")
    return " + ".join(parts) if parts else "-"


def describe_sauce(meal: dict) -> str:
    parts = []
    for kind, name in enumerate(EFFECTS):
        value = meal["sauce_effects"][kind]
        if value:
            parts.append(f"{name}{sauce_tier_name(kind, value)}({value})")
    return ", ".join(parts) if parts else "-"


def rust_escape(text: str) -> str:
    return text.replace("\\", "\\\\").replace('"', '\\"')


def write_meals_rs(meals: list[dict], dish_name) -> None:
    """生成 `plugin/src/meals.rs`: 按表内序(0..98)索引的中英文餐品名静态表。"""
    by_table = sorted(meals, key=lambda m: m["table"])
    zh_lines = []
    en_lines = []
    for meal in by_table:
        zh, en, _ = dish_name(meal)
        en_ascii = en.translate(ASCII_REPLACEMENTS)
        if not en_ascii.isascii():
            raise SystemExit(f"meal {meal['meal_id']} English name not ASCII after normalization: {en_ascii!r}")
        zh_lines.append(f'    "{rust_escape(zh)}", // table {meal["table"]:2d} / meal {meal["meal_id"]:2d}')
        en_lines.append(f'    "{rust_escape(en_ascii)}", // table {meal["table"]:2d} / meal {meal["meal_id"]:2d}')

    rs = "\n".join(
        [
            "//! 99 份猫饭(餐品)的中英文名称表, 按内存菜谱表下标(`table_index = 0..98`)索引。",
            "//!",
            "//! 本文件由 `mods/cat-food-lock/scripts/export_cat_food_meals.py` 从 `kitchenListMenu.kcm` +",
            "//! `Kitchen_chS.gmd` / `Kitchen_eng.gmd` 自动生成, 请勿手改。",
            "",
            f"pub const MEAL_COUNT: usize = {len(by_table)};",
            "",
            "static NAMES_EN: [&str; MEAL_COUNT] = [",
            *en_lines,
            "];",
            "",
            "static NAMES_ZH: [&str; MEAL_COUNT] = [",
            *zh_lines,
            "];",
            "",
            "/// 按菜单语言(`text::EN` / `text::ZH`)与菜谱表下标取餐品名。",
            "pub fn name(lang: usize, table_index: usize) -> Option<&'static str> {",
            "    let table = if lang == crate::text::ZH { &NAMES_ZH } else { &NAMES_EN };",
            "    table.get(table_index).copied()",
            "}",
            "",
        ]
    )
    OUT_RS.write_text(rs, encoding="utf-8")


def write_skills_rs(zh_entries: dict[int, tuple[str, str]], en_entries: dict[int, tuple[str, str]]) -> None:
    """生成 `plugin/src/skills.rs`: 0x00..=0x41 的中英文下拉框标签(`0xXX 技能名`)与官方效果说明。"""
    if len(zh_entries) != SKILL_COUNT or len(en_entries) != SKILL_COUNT:
        raise SystemExit(
            f"catSkillData 条数异常: chS={len(zh_entries)}, eng={len(en_entries)}, 期望 {SKILL_COUNT}"
        )

    labels_en, labels_zh, descs_en, descs_zh = [], [], [], []
    for sid in range(SKILL_COUNT):
        en_name, en_desc = en_entries[sid]
        zh_name, zh_desc = zh_entries[sid]
        if not (en_name.isascii() and en_desc.isascii()):
            raise SystemExit(f"skill 0x{sid:02X} English text not ASCII: {en_name!r} / {en_desc!r}")
        if "#" in en_name or "#" in zh_name:
            raise SystemExit(f"skill 0x{sid:02X} name contains '#': {en_name!r} / {zh_name!r}")
        labels_en.append(f'    c"0x{sid:02X} {rust_escape(en_name)}",')
        labels_zh.append(f'    c"0x{sid:02X} {rust_escape(zh_name)}",')
        descs_en.append(f'    c"{rust_escape(en_desc)}",')
        descs_zh.append(f'    c"{rust_escape(zh_desc)}",')

    rs = "\n".join(
        [
            "//! 66 个猫饭技能(`0x00..=0x41`)的中英文下拉标签与官方效果说明。",
            "//!",
            "//! 本文件由 `mods/cat-food-lock/scripts/export_cat_food_meals.py` 从",
            "//! `catSkillData_chS.gmd` / `catSkillData_eng.gmd` 自动生成, 请勿手改。",
            "",
            "use core::ffi::CStr;",
            "",
            f"pub const SKILL_COUNT: usize = {SKILL_COUNT};",
            "",
            "static LABELS_EN: [&CStr; SKILL_COUNT] = [",
            *labels_en,
            "];",
            "",
            "static LABELS_ZH: [&CStr; SKILL_COUNT] = [",
            *labels_zh,
            "];",
            "",
            "static DESCS_EN: [&CStr; SKILL_COUNT] = [",
            *descs_en,
            "];",
            "",
            "static DESCS_ZH: [&CStr; SKILL_COUNT] = [",
            *descs_zh,
            "];",
            "",
            "/// 按菜单语言(`text::EN` / `text::ZH`)与技能 ID(`0x00..=0x41`)取下拉框标签。",
            "pub fn label(lang: usize, id: u8) -> Option<&'static CStr> {",
            "    let table = if lang == crate::text::ZH { &LABELS_ZH } else { &LABELS_EN };",
            "    table.get(id as usize).copied()",
            "}",
            "",
            "/// 按菜单语言与技能 ID 取官方效果说明。",
            "pub fn desc(lang: usize, id: u8) -> Option<&'static CStr> {",
            "    let table = if lang == crate::text::ZH { &DESCS_ZH } else { &DESCS_EN };",
            "    table.get(id as usize).copied()",
            "}",
            "",
        ]
    )
    OUT_SKILLS_RS.write_text(rs, encoding="utf-8")


def main() -> None:
    meals = read_meals()
    english = load_names("eng")
    chinese = load_names("chS")
    validate_names(chinese, english)
    skill_names = load_skill_names("chS")

    # 技能行: kcs 每行最多 3 个技能。餐品最终拿哪一行/哪几行还没实测校准,
    # 所以只放出行内容供对表(`*_skills` 列), 不当作"该餐品的技能"。
    # 名称优先用参考表(NS怪猎GU_v1.4猫饭自定义.txt), 缺的用游戏 GMD。
    skill_names = load_skill_names("chS")
    skill_names.update(load_skill_ref())
    skill_sets = load_skill_sets()

    def row_skills(index: int) -> str:
        if not (0 <= index < len(skill_sets)):
            return "-"
        skills = [s for s in skill_sets[index][2:] if 1 <= s <= SKILL_MAX]
        if not skills:
            return "-"
        return " + ".join(f"{s}({skill_names.get(s, '?')})" for s in skills)

    for meal in meals:
        if meal["bistro_special"]:
            meal["dish_skills"] = "-"
            meal["sauce_skills"] = "-"
            continue
        meal["dish_skills"] = row_skills(meal["dish"])
        meal["sauce_skills"] = row_skills(meal["sauce"])

    def dish_name(meal: dict) -> tuple[str, str, str]:
        """返回 (中文名, 英文名, 来源)。全部 99 项均来自 Kitchen_*.gmd; 实测锚点标为 verified。"""
        index = name_index(meal["table"])
        english_name = english.get(index, "")
        if meal["meal_id"] in VERIFIED_MEAL_NAMES:
            return VERIFIED_MEAL_NAMES[meal["meal_id"]], english_name, "verified"
        return chinese.get(index, ""), english_name, "gmd"

    write_meals_rs(meals, dish_name)
    write_skills_rs(load_skill_entries("chS"), load_skill_entries("eng"))

    header = [
        "meal_id", "table_index", "menu_level", "dish_id", "dish_name", "name_source",
        "dish_name_en", "sauce_id", "vitality", "stamina", "stamina_applied",
        "attack", "defense", "fire_res", "water_res", "thunder_res", "ice_res", "dragon_res",
        "sauce_effects", "dish_skills", "sauce_skills", "summary",
    ]
    rows = ["\t".join(header)]
    for meal in meals:
        zh, en, source = dish_name(meal)
        sauce_effects = describe_sauce(meal)
        rows.append(
            "\t".join(
                str(value)
                for value in [
                    meal["meal_id"], meal["table"], meal["level"], meal["dish"], zh, source, en,
                    meal["sauce"], meal["vitality"], meal["stamina"], meal["stamina_applied"],
                    *meal["effects"],
                    sauce_effects, meal["dish_skills"], meal["sauce_skills"], describe(meal),
                ]
            )
        )
    OUT_TSV.write_text("\n".join(rows) + "\n", encoding="utf-8")

    attack_max = max(m["effects"][0] for m in meals)
    defense_max = max(m["effects"][1] for m in meals)
    attack_best = sorted(
        (m for m in meals if m["effects"][0] == attack_max), key=lambda m: m["meal_id"]
    )
    defense_best = sorted(
        (m for m in meals if m["effects"][1] == defense_max), key=lambda m: m["meal_id"]
    )

    def pick(group: list[dict], secondary: int) -> dict:
        with_secondary = [m for m in group if m["effects"][secondary]]
        return (with_secondary or group)[0]

    best_attack = pick(attack_best, 6)

    table = [
        "| meal_id | 餐品 | 等级 | 体力 | 耐力 | 效果 |",
        "| --- | --- | --- | --- | --- | --- |",
    ]
    for meal in meals:
        if meal["empty"]:
            continue
        zh = dish_name(meal)[0]
        table.append(
            f"| **{meal['meal_id']}** | {zh or '?'} | {meal['level']} | "
            f"{meal['vitality']} | {meal['stamina']} | {describe(meal)} |"
        )

    def line(meal: dict) -> str:
        zh = dish_name(meal)[0]
        return f"{meal['meal_id']}({zh or '?'} / {describe(meal)})"

    skill_table = "\n".join(
        f"| 0x{skill_id:02X} | {skill_id} | {skill_names[skill_id]} |"
        for skill_id in sorted(skill_names)
        if 1 <= skill_id <= 65
    )

    doc = f"""# 全部猫饭(餐品)与 meal ID

由 `mods/cat-food-lock/scripts/export_cat_food_meals.py` 从 `kitchenListMenu.kcm` + `Kitchen_*.gmd` 导出,
共 {len(meals)} 项(其中 {sum(1 for m in meals if m["bistro_special"])} 项为推车摊基础套餐: `dish_id/sauce_id = -1`, 仅提供体力/耐力、无攻防或耐性加成)。

- **meal_id** = 食堂列表里的位置(游戏内显示顺序), 配置里就写这个。
- **表内序** = 内存里 `玩家+0x1E4` 菜谱表的下标, 插件内部用 `98 - meal_id` 换算。
- 效果列 = 料理那一段的效果字节, 就是人物面板上显示的加成值。档位阈值取自游戏代码 `main+0x1A74A4..0x1A77B0`:
  攻击 `3/5/7` = 小/中/大(`<=4 / <=6 / >=7`), 防御 `7/10/15` = 小/中/大(`<=9 / <=14 / >=15`),
  五属性耐性 `3/5/7/10` = 小/中/中/大(`<=4 / <=9 / >=10`, 游戏 GMD 无“特大”, 5 和 7 均显示【中】)。
- 调理法(`+0x18..+0x1E`)是同一档位在另一套刻度上的取值(攻击 7/14/20, 耐性 10/20/30),
  单独列在 `sauce_effects`, 不与上面的值相加。
- 效果种类: 攻击 / 防御 / 火耐 / 水耐 / 雷耐 / 冰耐 / 龙耐。
- 体力 = 料理体力(`+0x0D`), 游戏原样写进记录, 菜单和面板上都是这个值。
- 耐力 = 料理耐力(`+0x0E`) 是**菜单里的原值**。游戏写记录时算
  `min(+0x0E + 0x19, 0x32)`(`main+0x1A5D5C`), **面板显示的是后者**; 所以 `stamina`
  列是原值, `stamina_applied` 列(`0 → 25`, `25 → 50`, `50 → 50`)才是面板值。
  不满足"今天还没吃饭 / 餐品已解锁"时游戏直接写 `0x32`, 也是 50。

## 技能

`kitchenListMenu.kcm` **不含技能字段**（游戏的反射字段表只有 料理编号/调理法编号/等级/
体力/耐力/耐性/随从猫数值/菜单类型）。技能在 `kitchenListSkillSet.kcs`：

```text
kcs = float 1.0 + u32 count(68) + 68 x {{u32 group, u32 level, u32 skill0, u32 skill1, u32 skill2}}
占位不是技能: 0 / 66 / 67; catSkillData 的有效 ID 是 1..65
```

`meals.tsv` 里的 `dish_skills` / `sauce_skills` 两列就是**按料理编号 / 调理法编号
直接索引到的 kcs 行内容**（`id(名称)` 形式），方便对表。

> 注意：这两列**不是**"这份餐品最终会拿到的技能"。游戏是把技能先算进
> `玩家+0x24`（3 组 × 3 字节），再由 `main+0x1A5D5C` 从 `玩家+0xF0..0xF2` 抄进记录，
> 具体取哪几行还要一份游戏内实测样本才能定死（采样方法见 README）。

### 技能 ID 对照表

来自 `NS怪猎GU_v1.4猫饭自定义.txt`（0x01–0x41，共 65 个；配置里的 `skill1..3` 就填这些十进制值）：

| ID | 十进制 | 技能 |
| --- | --- | --- |
{skill_table}

## 关键条目

| 用途 | meal_id | 餐品 | 体力 | 耐力(面板) | 效果 |
| --- | --- | --- | --- | --- | --- |
| 攻击最高(默认) | **{best_attack["meal_id"]}** | {dish_name(best_attack)[0]} | {best_attack["vitality"]} | {best_attack["stamina_applied"]} | {describe(best_attack)} |

- 攻击并列最高({attack_max}): {", ".join(line(m) for m in attack_best)}
- 防御并列最高({defense_max}): {", ".join(line(m) for m in defense_best)}

## 名称的来源

全部来自 `Kitchen_chS.gmd` / `Kitchen_eng.gmd`, **不是猜的**。菜单 99 项的名字在 GMD 里
分成两段, 中间夹着 UI 文本和食材名:

```text
134..210  菜单前 77 项  (表内序 0..76)      → 餐品名 = GMD[134 + 表内序]
211..250  UI 文本        (211 = "请选择第一种食材")
251..264  14 个食材名
265..286  菜单后 22 项   (表内序 77..98, G 级) → 餐品名 = GMD[265 + 表内序 - 77]
287..300  14 个调理法/口味名 (287 = "【清淡】")
```

`mods/cat-food-lock/scripts/export_cat_food_meals.py` 的 `validate_names()` 每次导出都会核对这段布局:
用 211 / 287 这两个标记句钉住两段名字的边界, 要求 99 条名字齐全且不重复,
再用下面 4 个游戏内实测锚点验证偏移; 任何一条不成立就报错退出, 不会再产出错名。
所以 `name_source` 只有 `gmd`(游戏文本)和 `verified`(另外还在游戏里核对过):

| meal_id | 料理ID | 名称 | 体力 | 耐力(原值) | 效果 |
| --- | --- | --- | --- | --- | --- |
| 96 | 0 | 首鸣龙肉包饭 | 10 | 0 | 攻击【小】 |
| 89 | 9 | 沙丘炒饭 | 0 | 25 | 防御【小】 |
| 50 | 12 | 花生奶油松饼 | 40 | 25 | 攻击【中】 |
| 16 | 22 | 伏特加蒸贝鲁纳茄子 | 50 | 25 | 攻击【大】+ 龙耐【小】 |

> 表里这四条用的是菜谱项原值(`+0x0D`/`+0x0E`), 也就是菜单里显示的值; 进记录以后
> 面板上的耐力还要按 `min(+0x0E + 0x19, 0x32)` 换算 —— 16 号的 25 会变成
> **50**(所以 `stamina_applied` 列写 50)。菜单里看 25、吃完饭面板看 50 是同一个东西。

调理法名称暂未解析, 只保留 `sauce_id`。若发现某行名字与游戏内不符,
把 `meal_id` 和正确名字告诉我即可补进 `VERIFIED_MEAL_NAMES`。

## 完整列表

{chr(10).join(table)}

## 重新生成

```powershell
python -B mods/cat-food-lock/scripts/export_cat_food_meals.py
```
"""
    OUT_MD.write_text(doc, encoding="utf-8")
    print(f"wrote {OUT_TSV} ({len(rows) - 1} rows)")
    print(f"wrote {OUT_MD}")
    print(f"wrote {OUT_RS}")
    print(f"wrote {OUT_SKILLS_RS}")
    print(f"best attack: meal {best_attack['meal_id']}")


if __name__ == "__main__":
    main()
