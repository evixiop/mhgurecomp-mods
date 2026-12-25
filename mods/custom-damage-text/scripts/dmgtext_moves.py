#!/usr/bin/env python3
"""招式名表: data/move_names.tsv + data/exact_moves.tsv -> 插件内置表 + 运行时表 + 速查文档。

    python scripts/dmgtext_moves.py            # 生成
    python scripts/dmgtext_moves.py --check    # 只检查生成物是否与源表一致(不一致时退出码 1)
    python scripts/dmgtext_moves.py key 6c=01 57=00 9c=0018 a6=0000 a8=0000 40=0002 52=002e 94=3f800000 98=3f800000

源表:
    data/move_names.tsv     FNV-1a 64 回退键表(`key / source / en / zh`)
    data/exact_moves.tsv    精确上下文表(`ctx_id / ctx_tag / weapon / source / en / zh`), 覆盖全部 HDP + HDS

生成物(不要手改):
    plugin/src/moves.rs                                             编译进插件的默认表(MOVES + EXACT_MOVES + ACT_OVERRIDES)
    release/Custom-Damage-Text/romfs/nativeNX/dmgtext/move_names.tsv   插件第一帧读取, 默认运行时表
    release/Custom-Damage-Text/MOVE-NAMES.md                        按武器分组的招式名与 key/上下文 速查表
"""
from __future__ import annotations

import argparse
import collections
import csv
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "data" / "move_names.tsv"
EXACT_SOURCE = ROOT / "data" / "exact_moves.tsv"
CATALOG = ROOT / "data" / "action_catalog.tsv"
RUST = ROOT / "plugin" / "src" / "moves.rs"
RUNTIME = ROOT / "release" / "Custom-Damage-Text" / "romfs" / "nativeNX" / "dmgtext" / "move_names.tsv"
GUIDE = ROOT / "release" / "Custom-Damage-Text" / "MOVE-NAMES.md"

WEAPONS = [
    ("we00", "大剑", "Great Sword"),
    ("we01", "片手剑", "Sword & Shield"),
    ("we11", "双剑", "Dual Blades"),
    ("we07", "太刀", "Long Sword"),
    ("we02", "大锤", "Hammer"),
    ("we12", "狩猎笛", "Hunting Horn"),
    ("we03", "长枪", "Lance"),
    ("we09", "铳枪", "Gunlance"),
    ("we08", "斩击斧", "Switch Axe"),
    ("we14", "盾斧", "Charge Blade"),
    ("we13", "操虫棍", "Insect Glaive"),
    ("we04", "轻/重弩", "Bowguns"),
    ("we10", "弓", "Bow"),
    ("we15", "猎猫", "Prowler"),
    ("com", "通用 / 道具 / 攻城", "Common / Items / Siege"),
]

#: 同一 (weapon/shell, table_kind, hit_idx) 被多个动作或道具变体共用时, 按玩家动作编号 `act_no` 或发射物 `sh_idx` 细分(与 game.rs 一致)。
#: 1. 太刀 we07:1:{7,26,27} (0x01071007 / 0x0107101A / 0x0107101B):
#:    act_no 8..=11 = Fade Slash (后袈裟斩), act_no 28 = Left Sidestep Slash (侧袈裟斩), act_no 29 = Right Sidestep Slash (侧袈裟斩)。
#: 2. 搬运道具壳 pl_com_001:0 (0x02010000):
#:    sh_idx 5 = Powderstone (火药岩, item 2110), sh_idx 9 = Cannon Ammo (大炮炮弹, item 2115)。
#: 3. 置放小型爆弹壳 pl_com_004:0 (0x02020000):
#:    sh_idx 0 = Barrel Bomb S (小桶爆弹, item 88), sh_idx 1 = Bounce Bomb (打上桶爆弹, item 91)。
ACT_OVERRIDES: list[tuple[int, int, bool, str, str]] = sorted(
    [
        (ctx_id, act_no, True, en, zh)
        for ctx_id in (0x01071007, 0x0107101A, 0x0107101B)
        for act_no, en, zh in (
            (8, "Fade Slash", "后袈裟斩"),
            (9, "Fade Slash", "后袈裟斩"),
            (10, "Fade Slash", "后袈裟斩"),
            (11, "Fade Slash", "后袈裟斩"),
            (28, "Left Sidestep Slash", "侧袈裟斩"),
            (29, "Right Sidestep Slash", "侧袈裟斩"),
        )
    ]
    + [
        (0x02010000, 5, True, "Powderstone", "火药岩"),
        (0x02010000, 9, True, "Cannon Ammo", "大炮炮弹"),
        (0x02020000, 0, True, "Barrel Bomb S", "小桶爆弹"),
        (0x02020000, 1, True, "Bounce Bomb", "打上桶爆弹"),
    ]
)

#: 原版表里未出现在 HDP 判定框目录里的狩技/招式名 → 武器代码(兜底分组用)。
ART_WEAPONS = {
    "Aerial Slam": "we11",
    "Blast Dash": "we09",
    "Blood Wind": "we11",
    "Brimstone Slash": "we00",
    "Bug Blow": "we13",
    "Chaos Oil": "we01",
    "Corkscrew Jab": "we03",
    "Critical Juncture": "we07",
    "Energy Blade": "we14",
    "Energy Charge": "we08",
    "Ground Slash": "we00",
    "Invigoration Recital": "we12",
    "Lion's Maw": "we00",
    "Moonbreaker": "we00",
    "Ripper Shield": "we14",
    "Round Force": "we01",
    "Sakura Slash": "we07",
    "Shield Assault": "we03",
    "Shoryugeki": "we01",
    "Sonic Smash": "we12",
    "Spinning Meteor": "we02",
    "Spiral Slice": "we11",
    "Sword Dance": "we01",
    "Tempest Axe": "we08",
    "Trance Slash": "we08",
    "Typhoon Trigger": "we02",
    "Unhinged Spirit": "we07",
    "Void Piercer": "we04",
}

HEADER = ["key", "source", "en", "zh"]
EXACT_HEADER = ["ctx_id", "ctx_tag", "weapon", "source", "en", "zh"]
SOURCES = ("signature", "plain")
# 招式键的输入字段: (命中对象偏移, 字节数), 与 plugin/src/game.rs 的 KEY_FIELDS 相同。
KEY_FIELDS = [(0x6C, 1), (0x57, 1), (0x9C, 2), (0xA6, 2), (0xA8, 2), (0x40, 2), (0x52, 2), (0x94, 4), (0x98, 4)]
FNV_OFFSET = 0xCBF29CE484222325
FNV_PRIME = 0x100000001B3


def fnv1a64(data: bytes) -> int:
    value = FNV_OFFSET
    for byte in data:
        value = ((value ^ byte) * FNV_PRIME) & 0xFFFFFFFFFFFFFFFF
    return value


def key_bytes(fields: dict[int, int]) -> bytes:
    """`{偏移: 值}` -> 20 个输入字节(小端, 按 KEY_FIELDS 的顺序)。"""
    return b"".join(fields[offset].to_bytes(size, "little") for offset, size in KEY_FIELDS)


def move_key(fields: dict[int, int]) -> int:
    return fnv1a64(key_bytes(fields))


FIELD = re.compile(r"([0-9a-fA-F]{2})[:=]([0-9a-fA-F]+)")


def parse_fields(text: str) -> dict[int, int]:
    """`6c=01 57=00 ...`(命令行) 或诊断日志的一整行(取 `fields=` 之后、` en=` 之前) -> `{偏移: 值}`。"""
    if "fields=" in text:
        text = text.split("fields=", 1)[1].split(" en=", 1)[0]
    return {int(offset, 16): int(value, 16) for offset, value in FIELD.findall(text)}


def load_source(path: Path = SOURCE) -> list[dict]:
    """读 FNV 源表并检查不变量; 出错时抛 ValueError, 信息里带行号。"""
    lines = path.read_text(encoding="utf-8").splitlines()
    if not lines or lines[0].split("\t") != HEADER:
        raise ValueError(f"{path.name}: 第 1 行必须是表头 {HEADER}")
    rows, previous = [], -1
    for number, line in enumerate(lines[1:], start=2):
        if not line.strip():
            continue
        cells = line.split("\t")
        if len(cells) != 4:
            raise ValueError(f"{path.name}:{number}: 需要 4 列, 实际 {len(cells)} 列")
        key_text, source, en, zh = (cell.strip() for cell in cells)
        if len(key_text) != 16 or any(ch not in "0123456789ABCDEF" for ch in key_text):
            raise ValueError(f"{path.name}:{number}: 键必须是 16 位大写十六进制: {key_text!r}")
        key = int(key_text, 16)
        if key <= previous:
            raise ValueError(f"{path.name}:{number}: 键必须严格升序且不重复: {key_text}")
        if source not in SOURCES:
            raise ValueError(f"{path.name}:{number}: source 只能是 {SOURCES}: {source!r}")
        if not en:
            raise ValueError(f"{path.name}:{number}: en 不能为空")
        previous = key
        rows.append({"key": key, "plain": source == "plain", "en": en, "zh": zh})
    if not rows:
        raise ValueError(f"{path.name}: 没有数据行")
    return rows


def load_exact_source(path: Path = EXACT_SOURCE) -> list[dict]:
    """读精确上下文源表并检查不变量。"""
    lines = path.read_text(encoding="utf-8").splitlines()
    if not lines or lines[0].split("\t") != EXACT_HEADER:
        raise ValueError(f"{path.name}: 第 1 行必须是表头 {EXACT_HEADER}")
    rows, previous = [], -1
    for number, line in enumerate(lines[1:], start=2):
        if not line.strip():
            continue
        cells = line.split("\t")
        if len(cells) != 6:
            raise ValueError(f"{path.name}:{number}: 需要 6 列, 实际 {len(cells)} 列")
        ctx_text, ctx_tag, weapon, source, en, zh = (cell.strip() for cell in cells)
        if len(ctx_text) != 8 or any(ch not in "0123456789ABCDEF" for ch in ctx_text):
            raise ValueError(f"{path.name}:{number}: ctx_id 必须是 8 位大写十六进制: {ctx_text!r}")
        ctx_id = int(ctx_text, 16)
        if ctx_id <= previous:
            raise ValueError(f"{path.name}:{number}: ctx_id 必须严格升序且不重复: {ctx_text}")
        if source not in SOURCES:
            raise ValueError(f"{path.name}:{number}: source 只能是 {SOURCES}: {source!r}")
        if not en:
            raise ValueError(f"{path.name}:{number}: en 不能为空")
        previous = ctx_id
        rows.append({
            "ctx_id": ctx_id,
            "ctx_tag": ctx_tag,
            "weapon": weapon,
            "plain": source == "plain",
            "en": en,
            "zh": zh,
        })
    if not rows:
        raise ValueError(f"{path.name}: 没有数据行")
    return rows


def rust_string(text: str) -> str:
    return '"' + text.replace("\\", "\\\\").replace('"', '\\"') + '"'


def render_rust(rows: list[dict], exact_rows: list[dict] | None = None) -> str:
    if exact_rows is None:
        exact_rows = load_exact_source()

    # Deduplicate (en, zh) strings for EXACT_MOVES to keep .nro compact.
    name_pool: list[tuple[str, str]] = []
    name_index: dict[tuple[str, str], int] = {}
    for erow in exact_rows:
        pair = (erow["en"], erow["zh"])
        if pair not in name_index:
            name_index[pair] = len(name_pool)
            name_pool.append(pair)

    lines = [
        "//! 招式名表 —— `scripts/dmgtext_moves.py` 从 `data/move_names.tsv` 与 `data/exact_moves.tsv` 生成, 不要手改。",
        "//!",
        "//! 改名字: 编辑 `data/move_names.tsv` 后重新运行脚本; 只想改自己机器上的显示, 直接编辑模组目录里的",
        "//! `romfs/nativeNX/dmgtext/user_names.tsv`(或 `move_names.tsv`, 插件运行时读取, 不用编译)。",
        "//!",
        "//! - [`EXACT_MOVES`] / [`ACT_OVERRIDES`]: 命中构建上下文精确查表(优先, 零键冲突, 覆盖近战 + 远程/炮击/瓶爆/猎虫/猎猫)。",
        "//! - [`MOVES`]: 20 字节 FNV-1a 64 回退查表(兼容外部路径与未缓存命中)。查表逻辑在 `names.rs`。",
        "",
        "pub struct Move {",
        "    pub key: u64,",
        "    /// `true` = 普通攻击(离线标注); `false` = 特色招式(狩技、风格专属动作、支援行动)。",
        "    pub plain: bool,",
        "    pub en: &'static str,",
        "    pub zh: &'static str,",
        "}",
        "",
        "pub struct ExactName {",
        "    pub en: &'static str,",
        "    pub zh: &'static str,",
        "}",
        "",
        "pub struct ExactMove {",
        "    /// `(kind << 24) | (source_id << 16) | (table_kind << 12) | hit_idx`。",
        "    pub ctx_id: u32,",
        "    pub name_idx: u16,",
        "    pub plain: bool,",
        "}",
        "",
        "pub struct ActOverride {",
        "    pub ctx_id: u32,",
        "    pub act_no: u16,",
        "    pub plain: bool,",
        "    pub en: &'static str,",
        "    pub zh: &'static str,",
        "}",
        "",
        f"pub static MOVES: [Move; {len(rows)}] = [",
    ]
    for row in rows:
        lines.append(
            f"    Move {{ key: 0x{row['key']:016X}, plain: {'true' if row['plain'] else 'false'}, "
            f"en: {rust_string(row['en'])}, zh: {rust_string(row['zh'])} }},"
        )
    lines += [
        "];",
        "",
        f"pub static EXACT_NAMES: [ExactName; {len(name_pool)}] = [",
    ]
    for en, zh in name_pool:
        lines.append(f"    ExactName {{ en: {rust_string(en)}, zh: {rust_string(zh)} }},")
    lines += [
        "];",
        "",
        f"pub static EXACT_MOVES: [ExactMove; {len(exact_rows)}] = [",
    ]
    for erow in exact_rows:
        idx = name_index[(erow["en"], erow["zh"])]
        lines.append(
            f"    ExactMove {{ ctx_id: 0x{erow['ctx_id']:08X}, name_idx: {idx}, "
            f"plain: {'true' if erow['plain'] else 'false'} }},"
        )
    lines += [
        "];",
        "",
        f"pub static ACT_OVERRIDES: [ActOverride; {len(ACT_OVERRIDES)}] = [",
    ]
    for ctx_id, act_no, plain, en, zh in ACT_OVERRIDES:
        lines.append(
            f"    ActOverride {{ ctx_id: 0x{ctx_id:08X}, act_no: {act_no}, "
            f"plain: {'true' if plain else 'false'}, en: {rust_string(en)}, zh: {rust_string(zh)} }},"
        )
    lines += [
        "];",
        "",
        "/// 二分查找的前提: 按键严格升序且下标不越界。编译期检查, 不产生运行时代码。",
        "const _: () = {",
        "    let mut index = 1;",
        "    while index < MOVES.len() {",
        '        assert!(MOVES[index - 1].key < MOVES[index].key, "MOVES 必须按键升序且不重复");',
        "        index += 1;",
        "    }",
        "    let mut exact = 0;",
        "    while exact < EXACT_MOVES.len() {",
        '        assert!((EXACT_MOVES[exact].name_idx as usize) < EXACT_NAMES.len(), "EXACT_MOVES 名称下标越界");',
        "        if exact > 0 {",
        '            assert!(EXACT_MOVES[exact - 1].ctx_id < EXACT_MOVES[exact].ctx_id, "EXACT_MOVES 必须按 ctx_id 升序且不重复");',
        "        }",
        "        exact += 1;",
        "    }",
        "    let mut ov = 1;",
        "    while ov < ACT_OVERRIDES.len() {",
        "        let prev = (ACT_OVERRIDES[ov - 1].ctx_id, ACT_OVERRIDES[ov - 1].act_no);",
        "        let cur = (ACT_OVERRIDES[ov].ctx_id, ACT_OVERRIDES[ov].act_no);",
        '        assert!(prev.0 < cur.0 || (prev.0 == cur.0 && prev.1 < cur.1), "ACT_OVERRIDES 必须严格升序");',
        "        ov += 1;",
        "    }",
        "};",
        "",
    ]
    return "\n".join(lines)


def render_runtime(rows: list[dict]) -> str:
    lines = ["\t".join(HEADER)]
    for row in rows:
        lines.append("\t".join([f"{row['key']:016X}", "plain" if row["plain"] else "signature", row["en"], row["zh"]]))
    return "\n".join(lines) + "\n"


def _md_escape(text: str) -> str:
    return text.replace("|", "\\|")


def _catalog_index(path: Path = CATALOG) -> dict[int, tuple[str, int, int]]:
    """从 data/action_catalog.tsv 建立 `key -> (weapon_code, category_rank, min_index)`。"""
    if not path.is_file():
        return {}
    cat_rank = {"art": 0, "style": 1, "normal": 2}
    info: dict[int, tuple[str, int, int]] = {}
    with path.open(encoding="utf-8", newline="") as handle:
        for row in csv.DictReader(handle, delimiter="\t"):
            key_hex = row.get("key", "").strip()
            if len(key_hex) != 16:
                continue
            key = int(key_hex, 16)
            weapon = row["weapon"]
            if weapon.startswith("we15") or weapon == "airou_com":
                weapon = "we15"
            rank = cat_rank.get(row.get("category", ""), 2)
            idx = int(row.get("index", "9999"))
            prev = info.get(key)
            if prev is None or (rank, idx) < (prev[1], prev[2]):
                info[key] = (weapon, rank, idx)
    return info


def render_guide(rows: list[dict], exact_rows: list[dict] | None = None,
                 catalog_path: Path = CATALOG) -> str:
    """按武器分组生成招式名与 key/精确上下文 速查表 `release/Custom-Damage-Text/MOVE-NAMES.md`。"""
    if exact_rows is None:
        exact_rows = load_exact_source()
    cat = _catalog_index(catalog_path)
    exact_weapon_by_en: dict[str, str] = {}
    exact_tags_by_move: dict[tuple[str, str, str], list[str]] = collections.defaultdict(list)
    for erow in exact_rows:
        w = "we15" if erow["weapon"] in ("we15_slash", "we15_strike", "airou_com") else erow["weapon"]
        exact_weapon_by_en.setdefault(erow["en"], w)
        exact_tags_by_move[(w, erow["en"], erow["zh"])].append(erow["ctx_tag"])

    weapon_order = [code for code, _zh, _en in WEAPONS] + ["other"]
    weapon_labels = {code: (zh, en) for code, zh, en in WEAPONS}
    weapon_labels["other"] = ("其他 / 未分类", "Other")

    en_weapons: dict[str, set[str]] = collections.defaultdict(set)
    zh_weapons: dict[str, set[str]] = collections.defaultdict(set)
    grouped: dict[str, dict[tuple[str, str], list[tuple[int, bool]]]] = collections.defaultdict(
        lambda: collections.defaultdict(list)
    )
    sort_hint: dict[tuple[str, str, str], tuple[int, int]] = {}

    for row in rows:
        key = row["key"]
        if key in cat:
            weapon, cat_rank, idx = cat[key]
        elif row["en"] in exact_weapon_by_en:
            weapon = exact_weapon_by_en[row["en"]]
            cat_rank, idx = (0 if not row["plain"] else 2), 9000
        else:
            weapon = ART_WEAPONS.get(row["en"], "other")
            cat_rank, idx = (0 if not row["plain"] else 2), 9999
        en_weapons[row["en"].lower()].add(weapon)
        if row["zh"]:
            zh_weapons[row["zh"]].add(weapon)
        group_key = (row["en"], row["zh"])
        grouped[weapon][group_key].append((key, row["plain"]))
        hint_key = (weapon, *group_key)
        prev = sort_hint.get(hint_key)
        if prev is None or (cat_rank, idx) < prev:
            sort_hint[hint_key] = (cat_rank, idx)

    # Include exact-context-only moves (e.g. disambiguated shell/melee moves whose FNV key collided).
    exact_weapon_by_ctx: dict[int, str] = {}
    exact_tag_by_ctx: dict[int, str] = {}
    for erow in exact_rows:
        weapon = "we15" if erow["weapon"] in ("we15_slash", "we15_strike", "airou_com") else erow["weapon"]
        exact_weapon_by_ctx[erow["ctx_id"]] = weapon
        exact_tag_by_ctx[erow["ctx_id"]] = erow["ctx_tag"]
        group_key = (erow["en"], erow["zh"])
        if group_key not in grouped[weapon]:
            grouped[weapon][group_key] = []
            en_weapons[erow["en"].lower()].add(weapon)
            if erow["zh"]:
                zh_weapons[erow["zh"]].add(weapon)
            sort_hint[(weapon, *group_key)] = (0 if not erow["plain"] else 2, 9500)

    for ov_ctx, ov_act, ov_plain, ov_en, ov_zh in ACT_OVERRIDES:
        weapon = exact_weapon_by_ctx.get(ov_ctx)
        if not weapon:
            continue
        base_tag = exact_tag_by_ctx.get(ov_ctx, f"{ov_ctx:08X}")
        exact_tags_by_move[(weapon, ov_en, ov_zh)].append(f"{base_tag}#{ov_act}")
        group_key = (ov_en, ov_zh)
        if group_key not in grouped[weapon]:
            grouped[weapon][group_key] = []
            en_weapons[ov_en.lower()].add(weapon)
            if ov_zh:
                zh_weapons[ov_zh].add(weapon)
            sort_hint[(weapon, *group_key)] = (0 if not ov_plain else 2, 9500)

    active_weapons = [code for code in weapon_order if grouped.get(code)]
    toc = " · ".join(f"[{weapon_labels[code][0]}](#{code})" for code in active_weapons)

    lines = [
        "# 招式名与 Key 速查表 / Move Names & Key Reference",
        "",
        "本表由 `scripts/dmgtext_moves.py` 根据 `data/move_names.tsv` 与 `data/exact_moves.tsv` 自动生成，"
        f"共收录 **{len(exact_rows)}** 条精确上下文映射与 **{len(rows)}** 个 FNV 回退键（覆盖全部 14 种武器、猎猫、远程弹药、炮击、弓箭、瓶爆、猎虫、道具与攻城兵器），"
        "方便编写个人自定义改名文件 `romfs/nativeNX/dmgtext/user_names.tsv`。",
        "",
        "## 使用方法",
        "",
        "1. 直接编辑 `romfs/nativeNX/dmgtext/user_names.tsv`（默认全为注释行、生效 0 条；更新模组时请注意先备份个人改动）。",
        "2. **大多数招式（推荐）**：直接复制下表的「当前中文」或「当前英文」，在 `user_names.tsv` 中写一行 `@原名 = 新名字`（自动替换该招式的全部精确上下文与回退键）。",
        "   - 例如：`@斧：超解 = 超解`、`@樱花气刃斩 = 樱花斩`、`@LV1贯穿弹 = 贯1`、`@Super Amped Element Discharge = SAED | 超解`。",
        "3. **标有 `⚠ 跨武器重名` 的招式**：用 `@原名` 会同时改掉所有武器上的同名招式；如果只想改**某一把武器或某一条具体判定**，可以使用最后一列的 16 位 `key`（`KEY = 新名字`）或 8 位精确上下文 ID（`ctx:CTX_ID = 新名字`）。",
        "4. 保存后在游戏内打开 Forge 菜单 → **Custom Damage Text** → 点击 **加载自定义名称表（Load custom names）** 即可实时生效，无需重启游戏；点击 **加载默认名称表（Load default names）** 可随时切回默认名称表。",
        "5. **查未知/定制招式**：勾选 Forge 菜单里的「诊断日志（Diagnostic log）」或「调试显示（Debug HUD）」，打出该招式后查看 `key=...` 与 `ctx=...`，即可在 `user_names.tsv` 中精准覆写。",
        "",
        "## 武器目录",
        "",
        toc,
        "",
    ]

    for code in active_weapons:
        zh_title, en_title = weapon_labels[code]
        entries = list(grouped[code].items())
        entries.sort(key=lambda item: (
            0 if any(not plain for _k, plain in item[1]) else 1,
            sort_hint[(code, *item[0])],
            item[0][0].lower(),
        ))
        key_total = sum(len(items) for _gk, items in entries)
        lines += [
            f'<a id="{code}"></a>',
            f"## {zh_title}（{en_title}）",
            "",
            f"共 {len(entries)} 项招式 / {key_total} 个 FNV 键。",
            "",
            "| 类型 | 当前中文 | 当前英文 | 键数 | 说明 / 精确覆写用 Key |",
            "| --- | --- | --- | ---: | --- |",
        ]
        for (en, zh), items in entries:
            tags = exact_tags_by_move.get((code, en, zh), [])
            has_sig = any(not plain for _k, plain in items)
            has_plain = any(plain for _k, plain in items)
            if not items:
                kind = "精确"
            elif has_sig and has_plain:
                kind = "特色+普通"
            elif has_sig:
                kind = "特色"
            else:
                kind = "普通"
            keys = [k for k, _plain in items]
            zh_cell = _md_escape(zh) if zh else "—（显示英文）"
            en_cell = _md_escape(en)
            shared = len(en_weapons[en.lower()]) > 1 or (bool(zh) and len(zh_weapons[zh]) > 1)
            prefix = "⚠ 跨武器重名；" if shared else ""
            if not keys:
                sample_tags = " ".join(f"`{t}`" for t in tags[:2])
                extra = f" 等 {len(tags)} 项" if len(tags) > 2 else ""
                key_list = f"精确上下文 {sample_tags}{extra}（用 `@` 改名）"
            elif (shared and len(keys) <= 10) or len(keys) <= 3:
                key_list = " ".join(f"`{k:016X}`" for k in keys)
            else:
                sample = " ".join(f"`{k:016X}`" for k in keys[:2])
                key_list = f"{sample} 等 {len(keys)} 个（推荐 `@` 批量改）"
            lines.append(f"| {kind} | {zh_cell} | {en_cell} | {len(keys)} | {prefix}{key_list} |")
        lines.append("")

    return "\n".join(lines)


def outputs() -> dict[Path, str]:
    rows = load_source()
    exact_rows = load_exact_source()
    return {
        RUST: render_rust(rows, exact_rows),
        RUNTIME: render_runtime(rows),
        GUIDE: render_guide(rows, exact_rows),
    }


def cmd_generate(check: bool) -> int:
    stale = []
    for path, text in outputs().items():
        current = path.read_bytes().decode("utf-8") if path.is_file() else None
        if current == text:
            continue
        stale.append(path)
        if not check:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(text.encode("utf-8"))
            print(f"wrote {path.relative_to(ROOT)}")
    if check and stale:
        for path in stale:
            print(f"过期: {path.relative_to(ROOT)}; 运行 python scripts/dmgtext_moves.py", file=sys.stderr)
        return 1
    if not stale:
        print("move tables are up to date")
    return 0


def cmd_key(pairs: list[str]) -> int:
    fields = parse_fields(" ".join(pairs))
    missing = [f"{offset:02x}" for offset, _ in KEY_FIELDS if offset not in fields]
    if missing:
        print(f"缺少字段: {' '.join(missing)}", file=sys.stderr)
        return 1
    key = move_key(fields)
    print(f"key={key:016X}")
    for row in load_source():
        if row["key"] == key:
            print(f"match: {'plain' if row['plain'] else 'signature'}  en={row['en']}  zh={row['zh'] or '-'}")
            return 0
    print("match: (not in data/move_names.tsv)")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description="生成/核对招式名表，或计算招式键")
    parser.add_argument("--check", action="store_true", help="只检查生成物是否与源表一致")
    sub = parser.add_subparsers(dest="cmd")
    key_cmd = sub.add_parser("key", help="用 9 个字段算招式键并在源表里查找")
    key_cmd.add_argument("fields", nargs="+", help="偏移=值(或直接贴日志里的 fields=... 整行)")
    args = parser.parse_args()
    if args.cmd == "key":
        return cmd_key(args.fields)
    try:
        return cmd_generate(args.check)
    except ValueError as err:
        print(f"error: {err}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
