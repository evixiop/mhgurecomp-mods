#!/usr/bin/env python3
"""从游戏解包资源 `rEmDouMouKaData` 生成 `data/parts.tsv` 与 `plugin/src/parts.rs`。

数据来源(按优先级):
1. `extracted/mhgu_1.4.0/resources/assets/enemy/dou_mou_ka/*.rEmDouMouKaData` (88 个 XFS 文件,
   44 种形态 × 上位/G 位): 直接解析 `BuiFirstRandomFlag` 与 `mPartsAuraData.mpPaElements`
   的原始顺序、DouMouKaID、SpecificPartsGroup、SpecificParts; 部位中文名取自
   `data/anatomy_evidence.json`。
2. 缺解包目录时, 从已提交的 `data/parts.tsv` 回读(供无 ROM 环境做 `--check`)。

原生选择器 `main+0xCA2B4` 在槽为 0(开局 / reset)且 `BuiFirstRandomFlag == 0` 时跳过 RNG,
直接取该组在 `mpPaElements` 中的第 0 项(`r4 = 0`, 见 `main+0xCA3D4..0xCA410`)。因此
`em032_00`(轰龙)、`em037_00`(迅龙)、`em042_00`(冰牙龙)开局狞猛部位固定, 其余候选仅在
战斗轮换出现(`init_ranks = none`)。

用法:
    python mods/hyper-parts/scripts/gen_parts.py           # 重新生成
    python mods/hyper-parts/scripts/gen_parts.py --check   # 只检查生成物是否最新
"""
from __future__ import annotations

import argparse
import csv
import json
import re
import struct
import sys
from dataclasses import dataclass, field
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "common"))
from mhgu.paths import ASSETS, mod_dir  # noqa: E402

MOD = mod_dir("hyper-parts")
DOUMOUKA_DIR = ASSETS / "enemy" / "dou_mou_ka"
ANATOMY_JSON = MOD / "data/anatomy_evidence.json"
CATALOGS = (("H", MOD / "data/catalog_high.txt"), ("G", MOD / "data/catalog_g.txt"))
CATALOG_BOTH = MOD / "data/catalog_both.txt"
TSV = MOD / "data/parts.tsv"
RUST = MOD / "plugin/src/parts.rs"

RANK_H = 1 << 0
RANK_G = 1 << 1

# 中英文怪物名。anatomy_evidence.json 里已有中/英文名的形态由测试交叉核对。
FORM_ZH = {
    "em001_00": "雌火龙", "em001_02": "金火龙", "em002_00": "雄火龙", "em002_02": "银火龙",
    "em003_00": "白电龙", "em004_00": "岩龙", "em005_00": "铠龙", "em007_00": "角龙",
    "em008_00": "怪鸟", "em009_00": "毒怪鸟", "em010_00": "水龙", "em018_00": "黑狼鸟",
    "em019_00": "盾蟹", "em020_00": "镰蟹", "em021_00": "桃毛兽", "em022_00": "雪狮子",
    "em023_00": "金狮子", "em032_00": "轰龙", "em036_00": "溶岩龙", "em037_00": "迅龙",
    "em042_00": "冰牙龙", "em043_00": "恐暴龙", "em044_00": "土沙龙", "em045_00": "爆锤龙",
    "em046_00": "海龙", "em047_00": "水兽", "em049_00": "炎戈龙", "em055_00": "尾槌龙",
    "em056_00": "潜口龙", "em057_00": "雷狼龙", "em063_00": "碎龙", "em065_00": "奇猿狐",
    "em066_00": "鬼蛙", "em067_00": "鬼鲛", "em068_00": "绞蛇龙", "em069_00": "重甲虫",
    "em070_00": "影蜘蛛", "em071_00": "黑蚀龙", "em077_00": "千刃龙", "em079_00": "夜鸟",
    "em080_00": "斩龙", "em081_00": "电龙", "em082_00": "泡狐龙", "em083_00": "巨兽",
}

FORM_EN = {
    "em001_00": "Rathian", "em001_02": "Gold Rathian", "em002_00": "Rathalos",
    "em002_02": "Silver Rathalos", "em003_00": "Khezu", "em004_00": "Basarios",
    "em005_00": "Gravios", "em007_00": "Diablos", "em008_00": "Yian Kut-Ku",
    "em009_00": "Gypceros", "em010_00": "Plesioth", "em018_00": "Yian Garuga",
    "em019_00": "Daimyo Hermitaur", "em020_00": "Shogun Ceanataur", "em021_00": "Congalala",
    "em022_00": "Blangonga", "em023_00": "Rajang", "em032_00": "Tigrex",
    "em036_00": "Lavasioth", "em037_00": "Nargacuga", "em042_00": "Barioth",
    "em043_00": "Deviljho", "em044_00": "Barroth", "em045_00": "Uragaan",
    "em046_00": "Lagiacrus", "em047_00": "Royal Ludroth", "em049_00": "Agnaktor",
    "em055_00": "Duramboros", "em056_00": "Nibelsnarf", "em057_00": "Zinogre",
    "em063_00": "Brachydios", "em065_00": "Kecha Wacha", "em066_00": "Tetsucabra",
    "em067_00": "Zamtrios", "em068_00": "Najarala", "em069_00": "Seltas Queen",
    "em070_00": "Nerscylla", "em071_00": "Gore Magala", "em077_00": "Seregios",
    "em079_00": "Malfestio", "em080_00": "Glavenus", "em081_00": "Astalos",
    "em082_00": "Mizutsune", "em083_00": "Gammoth",
}

# 怪物中文名全拼与首字母(ASCII 小写, 供菜单筛选框在无中文输入法的 ImGui 环境按拼音快速定位)。
FORM_PINYIN = {
    "em001_00": "cihuolong chl", "em001_02": "jinhuolong jhl",
    "em002_00": "xionghuolong xhl", "em002_02": "yinhuolong yhl",
    "em003_00": "baidianlong bdl", "em004_00": "yanlong yl",
    "em005_00": "kailong kl", "em007_00": "jiaolong jl",
    "em008_00": "guainiao gn", "em009_00": "duguainiao dgn",
    "em010_00": "shuilong sl", "em018_00": "heilangniao hln",
    "em019_00": "dunxie dx", "em020_00": "lianxie lx",
    "em021_00": "taomaoshou tms", "em022_00": "xueshizi xsz",
    "em023_00": "jinshizi jsz", "em032_00": "honglong hl",
    "em036_00": "rongyanlong ryl", "em037_00": "xunlong xl",
    "em042_00": "bingyalong byl", "em043_00": "kongbaolong kbl",
    "em044_00": "tushalong tsl", "em045_00": "baochuilong bcl",
    "em046_00": "hailong hl", "em047_00": "shuishou ss",
    "em049_00": "yangelong ygl", "em055_00": "weichuilong wcl",
    "em056_00": "qiankoulong qkl", "em057_00": "leilanglong lll",
    "em063_00": "suilong sl", "em065_00": "qiyuanhu qyh",
    "em066_00": "guiwa gw", "em067_00": "guijiao gj",
    "em068_00": "jiaoshelong jsl", "em069_00": "zhongjiachong zjc chongjiachong cjc",
    "em070_00": "yingzhizhu yzz", "em071_00": "heishilong hsl",
    "em077_00": "qianrenlong qrl", "em079_00": "yeniao yn",
    "em080_00": "zhanlong zl", "em081_00": "dianlong dl",
    "em082_00": "paohulong phl", "em083_00": "jushou js",
}

# 部位标签。A/B 只区分原生部位索引, 不表示已核实的左右(见 data/anatomy_evidence.json)。
LABEL_EN = {
    "头": "Head", "头/喉": "Head/Throat", "头/颈": "Head/Neck", "头（含牙）": "Head (fangs)",
    "头（含角）": "Head (horn)", "头（含鼻）": "Head (snout)", "鼻": "Nose",
    "尾": "Tail", "尾尖": "Tail tip", "尾/尾根背部": "Tail/Tail base", "尾（含尾尖）": "Tail (with tip)",
    "尾（含共鸣器官）": "Tail (resonator)", "尾（尾根/尾刃）": "Tail (base/blade)",
    "翼 A": "Wing A", "翼 B": "Wing B", "翼 A（含翼爪）": "Wing A (talon)", "翼 B（含翼爪）": "Wing B (talon)",
    "翼脚/前脚/翼": "Wingarm/Foreleg/Wing", "刃翼 A": "Bladewing A", "刃翼 B": "Bladewing B",
    "前肢 A": "Foreleg A", "前肢 B": "Foreleg B", "前肢（手）A": "Arm A", "前肢（手）B": "Arm B",
    "前脚 A": "Front leg A", "前脚 B": "Front leg B", "前脚 A（拳）": "Front leg A (fist)",
    "前脚 B（拳）": "Front leg B (fist)", "前脚 A / 腹部": "Front leg A / Abdomen",
    "后脚 A": "Hind leg A", "后脚 B": "Hind leg B", "后脚 A / 腹部": "Hind leg A / Abdomen",
    "脚": "Leg", "脚 A": "Leg A", "脚 B": "Leg B", "脚 A（前脚/后脚）": "Leg A (front/hind)",
    "脚 B（前脚/后脚）": "Leg B (front/hind)", "躯干": "Torso", "躯干（背/腹）": "Torso (back/belly)",
    "躯干（颈/背/胸）": "Torso (neck/back/chest)", "背": "Back", "背壳": "Shell",
    "背部毒棘": "Back spines", "腹部": "Abdomen", "钳 B": "Claw B", "镰爪 A": "Scythe A",
    "镰爪 B": "Scythe B",
}

RX_FORM_CODE = re.compile(r"^em(\d{3})_(\d{2})$")
RX_FORM = re.compile(r"^(em\d{3}_\d{2}) / 0x([0-9A-F]{4}) / (\S+)$")
RX_GROUP = re.compile(r"^  组([01]): (.+)$")
RX_ITEM = re.compile(r"^(\d+)=(.+?)（原生索引 (\d+)）$")

# 位阶标注 (英文, 中文); TSV 用英文。
RANK_TEXT = {
    frozenset("HG"): ("HR/G", "上位/G位"),
    frozenset("H"): ("HR only", "仅上位"),
    frozenset("G"): ("G only", "仅G位"),
    frozenset(): ("none", "无"),
}
RANK_FROM_TEXT = {v[0]: set(k) for k, v in RANK_TEXT.items()}


@dataclass
class Candidate:
    group: int
    id: int
    part: int
    label: str
    ranks: set[str] = field(default_factory=set)
    init_ranks: set[str] = field(default_factory=set)
    order: int = 0

    @property
    def signature(self) -> int:
        """与资源候选表项 `[4..7] & 0xFFFFFF` 比较的值: id | group << 8 | part << 16。"""
        return self.part << 16 | self.group << 8 | self.id

    @property
    def ranks_mask(self) -> int:
        return (RANK_H if "H" in self.ranks else 0) | (RANK_G if "G" in self.ranks else 0)

    @property
    def init_ranks_mask(self) -> int:
        return (RANK_H if "H" in self.init_ranks else 0) | (RANK_G if "G" in self.init_ranks else 0)


@dataclass
class Form:
    code: str
    type_id: int
    name_zh: str
    first_random: bool = True
    fixed_init: list[int] = field(default_factory=lambda: [0, 0])
    candidates: dict[tuple[int, int], Candidate] = field(default_factory=dict)

    def group(self, g: int) -> list[Candidate]:
        return sorted(
            (c for (gg, _), c in self.candidates.items() if gg == g),
            key=lambda c: (c.order, c.id),
        )


def form_type_id(code: str) -> int:
    m = RX_FORM_CODE.match(code)
    if not m:
        raise ValueError(f"非法形态号: {code!r}")
    species, sub = int(m.group(1)), int(m.group(2))
    return (sub << 8) | species


def parse_doumouka_xfs(path: Path) -> tuple[bool, list[tuple[int, int, int]]]:
    """解析单个 `.rEmDouMouKaData` (MT Framework XFS) 文件。

    返回 `(BuiFirstRandomFlag, [(DouMouKaID, SpecificPartsGroup, SpecificParts), ...])`,
    列表保持 `mPartsAuraData.mpPaElements.mpArray` 中的原始顺序。
    """
    data = path.read_bytes()
    if data[:4] != b"XFS\0":
        raise ValueError(f"{path.name}: 不是 XFS 文件")
    n_classes = struct.unpack_from("<I", data, 0x10)[0]
    data_start = 0x18 + struct.unpack_from("<I", data, 0x14)[0]
    offsets = struct.unpack_from(f"<{n_classes}I", data, 0x18)

    classes: list[tuple[int, list[tuple[str, int, int, int]]]] = []
    for offset in offsets:
        o = 0x18 + offset
        cls_hash, prop_count = struct.unpack_from("<II", data, o)
        props = []
        for j in range(prop_count):
            po = o + 8 + j * 40
            name_off, ptype, pflag, psize = struct.unpack_from("<IBBH", data, po)
            np = 0x18 + name_off
            ne = data.index(b"\0", np)
            props.append((data[np:ne].decode("ascii"), ptype, pflag, psize))
        classes.append((cls_hash, props))

    pos = data_start

    def read_obj() -> dict:
        nonlocal pos
        cls_word, _idx, size = struct.unpack_from("<HHI", data, pos)
        cls_id = cls_word >> 1
        end = pos + 4 + size
        pos += 8
        _cls_hash, props = classes[cls_id]
        obj: dict = {}
        for name, ptype, _pflag, _psize in props:
            cnt = struct.unpack_from("<I", data, pos)[0]
            pos += 4
            vals = []
            for _ in range(cnt):
                if ptype in (1, 2):
                    vals.append(read_obj())
                elif ptype == 3:
                    vals.append(bool(data[pos]))
                    pos += 1
                elif ptype == 4:
                    vals.append(data[pos])
                    pos += 1
                elif ptype == 6:
                    vals.append(struct.unpack_from("<I", data, pos)[0])
                    pos += 4
                elif ptype == 9:
                    vals.append(struct.unpack_from("<H", data, pos)[0])
                    pos += 2
                elif ptype == 12:
                    vals.append(struct.unpack_from("<f", data, pos)[0])
                    pos += 4
                else:
                    raise ValueError(f"{path.name}: 未知 XFS 属性类型 {ptype} ({name})")
            obj[name] = vals[0] if cnt == 1 and ptype != 2 else vals
        if pos != end:
            raise ValueError(f"{path.name}: class {cls_id} 结束于 {pos:#x}, 头部记录 {end:#x}")
        return obj

    root = read_obj()
    mp_data = root["mpData"]
    first_random = bool(mp_data["BuiFirstRandomFlag"])
    pa_array = mp_data["mPartsAuraData"]["mpPaElements"]["mpArray"]
    entries: list[tuple[int, int, int]] = []
    for elem in pa_array:
        dmk_id = int(elem["DouMouKaID"])
        group = int(elem["SpecificPartsGroup"])
        part = int(elem["SpecificParts"])
        if group not in (0, 1):
            raise ValueError(f"{path.name}: 非法分组 {group}")
        if not (1 <= dmk_id <= 0xFF and 0 <= part <= 0xFF):
            raise ValueError(f"{path.name}: ID/部位越界 {(dmk_id, group, part)}")
        entries.append((dmk_id, group, part))
    return first_random, entries


def load_anatomy_labels() -> dict[str, dict[int, str]]:
    """从 `data/anatomy_evidence.json` 加载 `{形态: {原生部位索引: 中文部位标签}}`。"""
    data = json.loads(ANATOMY_JSON.read_text(encoding="utf-8"))
    out: dict[str, dict[int, str]] = {}
    for m in data["monsters"]:
        out[m["monster"]] = {int(k): v["label"] for k, v in m["parts"].items()}
    return out


def parse_from_extracted(dmk_dir: Path = DOUMOUKA_DIR) -> list[Form]:
    """直接从解包目录的 88 个 `.rEmDouMouKaData` 解析全部形态与候选。"""
    anatomy = load_anatomy_labels()
    files = sorted(dmk_dir.glob("*.rEmDouMouKaData"))
    if not files:
        raise SystemExit(f"解包目录缺少 .rEmDouMouKaData: {dmk_dir}")

    raw: dict[str, dict[str, tuple[bool, list[tuple[int, int, int]]]]] = {}
    for path in files:
        stem = path.stem
        if stem.endswith("_doumouka_G"):
            code, rank = stem[:-len("_doumouka_G")], "G"
        elif stem.endswith("_doumouka"):
            code, rank = stem[:-len("_doumouka")], "H"
        else:
            raise SystemExit(f"无法识别文件名: {path.name}")
        raw.setdefault(code, {})[rank] = parse_doumouka_xfs(path)

    forms: list[Form] = []
    for code in sorted(raw):
        ranks_data = raw[code]
        if set(ranks_data) != {"H", "G"}:
            raise SystemExit(f"{code}: 缺少上位或 G 位资源 ({sorted(ranks_data)})")
        if code not in FORM_ZH or code not in FORM_EN:
            raise SystemExit(f"缺少 {code} 的中英文名")
        part_labels = anatomy.get(code)
        if part_labels is None:
            raise SystemExit(f"anatomy_evidence.json 缺少 {code}")

        # 只看有候选的位阶的 BuiFirstRandomFlag(桃毛兽 / 影蜘蛛上位为空)。
        active_flags = {flag for flag, elems in ranks_data.values() if elems}
        if len(active_flags) != 1:
            raise SystemExit(f"{code}: 上位与 G 位 BuiFirstRandomFlag 不一致: {active_flags}")
        first_random = next(iter(active_flags))

        form = Form(code, form_type_id(code), FORM_ZH[code], first_random=first_random)
        fixed_per_group: list[set[int]] = [set(), set()]
        # 按 G 位优先、再上位记录每组原始顺序(对冰牙龙组 1 保证 4=尾 在 3=翼 B 前)。
        seen_order: list[dict[int, int]] = [{}, {}]
        for rank in ("G", "H"):
            flag, elems = ranks_data[rank]
            for g in (0, 1):
                group_elems = [(i, p) for i, gg, p in elems if gg == g]
                if not group_elems:
                    continue
                if not flag:
                    fixed_per_group[g].add(group_elems[0][0])
                for idx, (dmk_id, part) in enumerate(group_elems):
                    if dmk_id not in seen_order[g]:
                        seen_order[g][dmk_id] = len(seen_order[g])
                    label = part_labels.get(part)
                    if label is None:
                        raise SystemExit(f"{code}: anatomy_evidence.json 缺少部位 {part}")
                    if label not in LABEL_EN:
                        raise SystemExit(f"缺少部位标签 {label!r} 的英文名")
                    c = form.candidates.setdefault(
                        (g, dmk_id),
                        Candidate(g, dmk_id, part, label, order=seen_order[g][dmk_id]),
                    )
                    if (c.part, c.label) != (part, label):
                        raise SystemExit(f"{code} 组{g} ID{dmk_id}: 上位与 G 位部位冲突")
                    c.ranks.add(rank)
                    if flag or idx == 0:
                        c.init_ranks.add(rank)

        if not first_random:
            for g in (0, 1):
                if len(fixed_per_group[g]) != 1:
                    raise SystemExit(f"{code} 组{g}: 固定开局在上位/G位不一致 {fixed_per_group[g]}")
                form.fixed_init[g] = next(iter(fixed_per_group[g]))
        forms.append(form)
    return forms


def parse_from_tsv(path: Path = TSV) -> list[Form]:
    """无解包目录时的回读入口: 从已提交的 `data/parts.tsv` 恢复形态表。"""
    forms: dict[str, Form] = {}
    with path.open(encoding="utf-8", newline="") as fh:
        for row in csv.DictReader(fh, delimiter="\t"):
            code = row["form"]
            first_random = row["first_random"] == "1"
            form = forms.setdefault(code, Form(code, int(row["type_id"], 16), row["name_zh"], first_random=first_random))
            g = int(row["group"])
            dmk_id = int(row["id"])
            part = int(row["part"])
            order = int(row["order"])
            ranks = set(RANK_FROM_TEXT[row["ranks"]])
            init_ranks = set(RANK_FROM_TEXT[row["init_ranks"]])
            c = Candidate(g, dmk_id, part, row["label_zh"], ranks=ranks, init_ranks=init_ranks, order=order)
            form.candidates[(g, dmk_id)] = c
            if not first_random and init_ranks:
                form.fixed_init[g] = dmk_id
    return sorted(forms.values(), key=lambda f: f.code)


def parse_catalog(path: Path) -> tuple[dict[str, tuple[int, str]], dict[tuple[str, int, int], tuple[int, str]]]:
    """解析归档的旧目录文本 `catalog_*.txt`(供测试交叉复核)。"""
    forms: dict[str, tuple[int, str]] = {}
    items: dict[tuple[str, int, int], tuple[int, str]] = {}
    form = None
    for n, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if m := RX_FORM.match(line):
            form = m.group(1)
            forms[form] = (int(m.group(2), 16), m.group(3))
            continue
        m = RX_GROUP.match(line)
        if not m or m.group(2) == "无共用候选":
            continue
        if form is None:
            raise SystemExit(f"{path.name}:{n}: 分组出现在形态之前")
        g = int(m.group(1))
        for item in m.group(2).split("，"):
            im = RX_ITEM.match(item.strip())
            if not im:
                raise SystemExit(f"{path.name}:{n}: 无法解析 {item!r}")
            key = (form, g, int(im.group(1)))
            if key in items:
                raise SystemExit(f"{path.name}:{n}: 重复候选 {key}")
            items[key] = (int(im.group(3)), im.group(2))
    return forms, items


def parse() -> list[Form]:
    if DOUMOUKA_DIR.is_dir() and any(DOUMOUKA_DIR.glob("*.rEmDouMouKaData")):
        return parse_from_extracted(DOUMOUKA_DIR)
    return parse_from_tsv(TSV)


def ranks_text(ranks: set[str], lang: int = 0) -> str:
    return RANK_TEXT[frozenset(ranks)][lang]


# 菜单文本; lang 0 = 英文(必须是 ASCII), 1 = 中文。`###` 之后是 ImGui ID, 两种语言相同。
def candidate_label(f: Form, c: Candidate, lang: int) -> str:
    suffix = ""
    if not f.first_random:
        if c.init_ranks:
            suffix = ", 原生开局" if lang else ", vanilla init"
        else:
            suffix = ", 非原生开局" if lang else ", non-initial"
    if lang:
        return f"{c.id}: {c.label} [部位 {c.part}, {ranks_text(c.ranks, 1)}{suffix}]"
    return f"{c.id}: {LABEL_EN[c.label]} [part {c.part}, {ranks_text(c.ranks)}{suffix}]"


def form_title(f: Form, lang: int) -> str:
    name = f.name_zh if lang else FORM_EN[f.code]
    return f"{name} ({f.code})###{f.code}"


def combo_label(f: Form, g: int, lang: int) -> str:
    return f"{'组' if lang else 'Group'} {g}###{f.code}_g{g}"


def cstr(text: str) -> str:
    """原样放进 Rust `c\"…\"` 字面量的文本。"""
    if any(ch in text for ch in '"\\\0'):
        raise SystemExit(f"菜单文本不能含引号 / 反斜杠 / NUL: {text!r}")
    return text


def render_tsv(forms: list[Form]) -> str:
    rows = [
        "form\ttype_id\tname_zh\tname_en\tgroup\tid\tpart\tsignature\t"
        "ranks\tinit_ranks\tfirst_random\torder\tlabel_zh\tlabel_en"
    ]
    for f in forms:
        for g in (0, 1):
            for c in f.group(g):
                rows.append("\t".join((
                    f.code, f"0x{f.type_id:04X}", f.name_zh, FORM_EN[f.code], str(g), str(c.id), str(c.part),
                    f"0x{c.signature:06X}", ranks_text(c.ranks), ranks_text(c.init_ranks),
                    "1" if f.first_random else "0", str(c.order), c.label, LABEL_EN[c.label],
                )))
    return "\n".join(rows) + "\n"


def render_rust(forms: list[Form]) -> str:
    out = [
        "//! 由 `scripts/gen_parts.py` 从游戏解包 `rEmDouMouKaData` 生成, 不要手改。",
        "//! 改源表或解包数据后运行 `python mods/hyper-parts/scripts/gen_parts.py`。",
        "",
        "use core::ffi::CStr;",
        "",
        "/// 一个狞猛部位候选。资源候选表项 `[4..7] & 0xFFFFFF == part << 16 | group << 8 | id` 时命中。",
        "pub struct Candidate {",
        "    /// DouMouKaID(写进分组槽的值)。",
        "    pub id: u8,",
        "    /// 原生部位索引。",
        "    pub part: u8,",
        "    /// 原生开局(`slot == 0`)可合法选出该候选的位阶掩码(bit0=上位, bit1=G位); 0 表示仅战斗轮换出现。",
        "    pub init_ranks: u8,",
        "    /// 部位短名(英文 / 中文), 用于警告与运行时提醒。",
        "    pub short_names: [&'static str; 2],",
        "    /// 菜单文本, 下标 = 语言(`text::EN` / `text::ZH`); 中文只能在压入中文字体后画。",
        "    pub labels: [&'static CStr; 2],",
        "}",
        "",
        "/// 一个怪物形态(`this + 0xB5F0` 的 u16)。",
        "pub struct Form {",
        "    pub type_id: u16,",
        "    /// 形态代号(如 `em002_00`)。",
        "    pub code: &'static str,",
        "    /// 怪物名(英文 / 中文), 用于警告与运行时提醒。",
        "    pub names: [&'static str; 2],",
        "    /// 小写 ASCII 筛选索引(`emXXX_YY` + 英文名 + 中文全拼 / 首字母), 供菜单筛选框使用。",
        "    pub search: &'static str,",
        "    /// 原生 `BuiFirstRandomFlag`(来自 `rEmDouMouKaData`); false 表示开局部位固定。",
        "    pub first_random: bool,",
        "    /// `first_random == false` 时组 0 / 组 1 原生开局固定的 DouMouKaID(`mpPaElements` 首项); 否则为 0。",
        "    pub fixed_init: [u8; 2],",
        "    /// 菜单标题 `[语言][状态]`: 0 = 未配置, 1 = 已配置(`* `), 2 = 非原生开局警告(`[!] `)。",
        "    /// `###` 后的 ImGui ID 相同, 展开状态不随标题或语言变化。",
        "    pub titles: [[&'static CStr; 3]; 2],",
        "    /// INI 键, 下标 = 分组。",
        "    pub keys: [&'static str; 2],",
        "    /// 分组下拉框 `[语言][分组]`, ImGui ID 同样不随语言变化。",
        "    pub combos: [[&'static CStr; 2]; 2],",
        "    pub groups: [&'static [Candidate]; 2],",
        "}",
        "",
        f"pub const FORM_COUNT: usize = {len(forms)};",
        "",
        "pub static FORMS: [Form; FORM_COUNT] = [",
    ]
    for f in forms:
        titles = ", ".join(
            f'[c"{cstr(form_title(f, lang))}", c"* {cstr(form_title(f, lang))}", c"[!] {cstr(form_title(f, lang))}"]'
            for lang in (0, 1)
        )
        combos = ", ".join(
            "[" + ", ".join(f'c"{cstr(combo_label(f, g, lang))}"' for g in (0, 1)) + "]" for lang in (0, 1)
        )
        out.append("    Form {")
        out.append(f"        type_id: 0x{f.type_id:04X},")
        out.append(f'        code: "{cstr(f.code)}",')
        out.append(f'        names: ["{cstr(FORM_EN[f.code])}", "{cstr(f.name_zh)}"],')
        search = f"{f.code} {FORM_EN[f.code].lower()} {FORM_PINYIN[f.code]}"
        out.append(f'        search: "{cstr(search)}",')
        out.append(f"        first_random: {'true' if f.first_random else 'false'},")
        out.append(f"        fixed_init: [{f.fixed_init[0]}, {f.fixed_init[1]}],")
        out.append(f"        titles: [{titles}],")
        out.append(f'        keys: ["{f.code}_g0", "{f.code}_g1"],')
        out.append(f"        combos: [{combos}],")
        out.append("        groups: [")
        for g in (0, 1):
            cands = f.group(g)
            if not cands:
                out.append("            &[],")
                continue
            out.append("            &[")
            for c in cands:
                labels = ", ".join(f'c"{cstr(candidate_label(f, c, lang))}"' for lang in (0, 1))
                short_names = f'["{cstr(LABEL_EN[c.label])}", "{cstr(c.label)}"]'
                out.append(
                    f"                Candidate {{ id: {c.id}, part: {c.part}, "
                    f"init_ranks: {c.init_ranks_mask}, "
                    f"short_names: {short_names}, labels: [{labels}] }},"
                )
            out.append("            ],")
        out.append("        ],")
        out.append("    },")
    out.append("];")
    return "\n".join(out) + "\n"


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--check", action="store_true", help="只检查, 生成物过期时返回 1")
    args = ap.parse_args()
    forms = parse()
    outputs = ((TSV, render_tsv(forms)), (RUST, render_rust(forms)))
    stale = [p for p, text in outputs if not p.is_file() or p.read_text(encoding="utf-8") != text]
    if args.check:
        for p in stale:
            print(f"stale: {p.relative_to(MOD)}")
        raise SystemExit(1 if stale else 0)
    for p, text in outputs:
        p.write_text(text, encoding="utf-8", newline="\n")
    count = sum(len(f.candidates) for f in forms)
    fixed = sum(1 for f in forms if not f.first_random)
    src = "rEmDouMouKaData" if DOUMOUKA_DIR.is_dir() else TSV.name
    print(f"{len(forms)} forms ({fixed} fixed-init), {count} candidates ({src}) -> {TSV.relative_to(MOD)}, {RUST.relative_to(MOD)}")


if __name__ == "__main__":
    main()
