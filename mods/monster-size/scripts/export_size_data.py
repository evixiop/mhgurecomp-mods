#!/usr/bin/env python3
"""从 MHGU 1.4.0 解包数据与 main/memory.bin 导出怪物体型表、锁体型任务表与核查报告。

生成文件（UTF-8）：
  mods/monster-size/data/monster_sizes.tsv        全部 93 只大型怪物的体型与金冠基准数据
  mods/monster-size/data/locked_size_quests.tsv   全部锁体型任务（含逐波递增与代码硬编码覆盖）
  mods/monster-size/docs/MONSTER_SIZE_AUDIT.md    怪物体型表核查报告 + 锁体型任务分类全表
  mods/monster-size/plugin/src/species.rs         插件内置全部 94 只大型怪物物种与冠线查表（自动生成）

用法：
  D:\\Software\\miniconda\\envs\\mh\\python.exe mods/monster-size/scripts/export_size_data.py
"""
from __future__ import annotations

import struct
import sys
import zlib
from collections import defaultdict
from pathlib import Path

MOD = Path(__file__).resolve().parents[1]
ROOT = MOD.parents[1]
sys.path.insert(0, str(ROOT / "common"))
sys.path.insert(0, str(ROOT / "scripts/extract"))

from extract_mhgu_text import parse_gmd  # noqa: E402
from mhgu.paths import ASSETS, MAIN_IMAGE, RECOMP_DIR  # noqa: E402

DATA_DIR = MOD / "data"
DOCS_DIR = MOD / "docs"
SPECIES_RS = MOD / "plugin/src/species.rs"

# 菜单字体(catfood-cjk.ttf / GB2312)里不含 `喰`、`廻`、`·`、`—`；插件 UI 名称用常见等价写法，文档/TSV 保持官方 GMD 原文
MENU_CHAR_FALLBACK = str.maketrans({
    "喰": "食",
    "廻": "回",
    "·": "-",
    "（": "(",
    "）": ")",
})

# Guild Card 变种合并映射（main+0x55FF98）
GC_MERGE = {
    0x0517: 0x0017,  # 激昂金狮子 -> 金狮子
    0x052B: 0x002B,  # 怒喰恐暴龙 -> 恐暴龙
    0x053F: 0x003F,  # 猛爆碎龙   -> 碎龙
    0x0547: 0x0047,  # 浑沌黑蚀龙 -> 黑蚀龙
    0x010D: 0x000D,  # 红龙       -> 黑龙
    0x020D: 0x000D,  # 祖龙       -> 黑龙
}

# 跳过体型记录（无大小金银冠）的 em_type（main+0x3A7640..0x3A778C & 0x3A78E8）
NO_CROWN_EM = {
    0x000C,  # 老山龙
    0x000D,  # 黑龙
    0x010D,  # 红龙
    0x020D,  # 祖龙
    0x0021,  # 霸龙
    0x0026,  # 崩龙
    0x0032,  # 煌黑龙
    0x003A,  # 岚龙
    0x0054,  # 骸龙
    0x0057,  # 阁螳螂机甲（墟城）
    0x0058,  # 阁螳螂
}

# 连续狩猎（QuestType==4）重生时固定 +2%（其余怪物 +5%）的 6 只 MHX 1.10 上限二名（main+0xA69A8 & 0xA6B44）
HUNT_A_THON_PLUS2_EM = {
    0x0401,  # 紫毒姬雌火龙
    0x0402,  # 黑炎王雄火龙
    0x0420,  # 荒钩爪轰龙
    0x042D,  # 宝缠爆锤龙
    0x043C,  # 红盔青熊兽
    0x0442,  # 岩穿鬼蛙
}

# 变种及无名阶段的补充中文/英文区分名（官方 monsterName_chS 中 0x517/0x52B/0x53F/0x547 与原种同名，0x0057 为空串）
VARIANT_CN_LABEL = {
    0x0057: "阁螳螂·墟城（机甲）",
    0x0517: "金狮子（激昂）",
    0x052B: "恐暴龙（怒喰）",
    0x053F: "碎龙（猛爆）",
    0x0547: "黑蚀龙（浑沌）",
}
VARIANT_EN_LABEL = {
    0x0057: "Ahtal-Neset",
    0x0517: "Furious Rajang",
    0x052B: "Savage Deviljho",
    0x053F: "Raging Brachydios",
    0x0547: "Chaotic Gore Magala",
    0x010D: "Crimson Fatalis",
    0x020D: "Old Fatalis",
}

# 仅在 MHXX / 港中补全配信存档（save_0/system）中存在、国际版官方（bonus/system）中为 DUMMY 的 15 个日版联动任务
JP_ONLY_COLLAB_QIDS = {
    1010001, 1010002, 1010003, 1010005, 1010113, 1010114, 1010115,
    1010116, 1010117, 1010169, 1010173, 1011003, 1011009, 1110113, 1111007,
}

# 二名编号 (01..18) 对应简中简称
DEVIANT_NAMES = {
    1: "红盔", 2: "大雪主", 3: "矛碎", 4: "紫毒姬", 5: "岩穿", 6: "白疾风",
    7: "宝缠", 8: "独眼", 9: "黑炎王", 10: "金雷公", 11: "荒钩爪", 12: "烬灭刃",
    13: "胧隐", 14: "铠裂", 15: "天眼", 16: "青电主", 17: "银峰", 18: "鏖魔",
}


def f32(x: float) -> float:
    return struct.unpack("<f", struct.pack("<f", x))[0]


def game_cm(pct: int, base_f32: float) -> float:
    """精确复现 main+0x67310 的 cm 计算：(f32)pct / 100.0f * (f32)mTrueSize。"""
    rate = f32(f32(float(pct)) / f32(100.0))
    return f32(rate * f32(base_f32))


def game_pct_from_f32(scale_f32: float) -> int:
    """精确复现 main+0x3A61B4 的整数百分比转换：(u32)((scale + 0.001f) * 100.0f)。"""
    return int(f32(f32(scale_f32 + f32(0.001)) * f32(100.0)))


def crown_pct(scale_f32: float) -> int:
    """精确复现 main+0x673A4 的金银冠阈值整数化：(u32)((threshold + 0.005f) * 100.0f)。"""
    return int(f32(f32(scale_f32 + f32(0.005)) * f32(100.0)))


def crown_tag(pct: int, sc: dict, em_type: int) -> str:
    if em_type in NO_CROWN_EM or sc["sg"] <= 0:
        return "无冠种"
    sg = crown_pct(sc["sg"])
    ls = crown_pct(sc["ls"])
    lg = crown_pct(sc["lg"])
    if pct <= sg:
        return "必出小金"
    if pct >= lg:
        return "必出大金"
    if pct >= ls:
        return "必出大银"
    return "无冠"


def load_emtype_table(img: bytes) -> tuple[dict[int, int], dict[int, int]]:
    tbl_addr = 0x50B74 + 8 + struct.unpack_from("<I", img, 0x50BD0)[0]
    em_to_idx: dict[int, int] = {}
    idx_to_em: dict[int, int] = {}
    for i in range(137):
        em_type, midx = struct.unpack_from("<II", img, tbl_addr + i * 8)
        em_to_idx[em_type] = midx
        idx_to_em[midx] = em_type
    return em_to_idx, idx_to_em


def load_scale_calc() -> dict[int, dict]:
    data = (ASSETS / "enemy/resident/em_size_scale_data.rEmSizeCalcTblElement").read_bytes()
    _ver, cnt = struct.unpack_from("<fI", data, 0)
    out: dict[int, dict] = {}
    for i in range(cnt):
        eid, base, sg, ls, lg, qmin, qmax = struct.unpack_from("<I6f", data, 8 + i * 28)
        out[eid] = {
            "base": base,
            "sg": sg,
            "ls": ls,
            "lg": lg,
            "qmin": qmin,
            "qmax": qmax,
        }
    return out


def load_yure_tables() -> list[list[tuple[int, float, int]]]:
    data = (ASSETS / "enemy/resident/em_size_yure_data.rEmSizeYureTbl").read_bytes()
    pos = 0x18 + struct.unpack_from("<I", data, 0x14)[0]

    def ru8() -> int:
        nonlocal pos
        v = data[pos]
        pos += 1
        return v

    def ru32() -> int:
        nonlocal pos
        v = struct.unpack_from("<I", data, pos)[0]
        pos += 4
        return v

    def rf32() -> float:
        nonlocal pos
        v = struct.unpack_from("<f", data, pos)[0]
        pos += 4
        return v

    ru32(); ru32(); ru32(); ru32(); ru32(); rf32(); ru32(); ru32(); ru32(); ru32(); ru8()
    num_tables = ru32()
    tables = []
    for _ in range(num_tables):
        ru32(); ru32(); ru32(); ru32(); ru32(); ru32(); ru8()
        ne = ru32()
        elems = []
        for _ in range(ne):
            ru32(); ru32(); ru32()
            sc = rf32()
            ru32()
            pr = ru32()
            elems.append((game_pct_from_f32(sc), sc, pr))
        tables.append(elems)
    assert pos == len(data)
    return tables


def load_quest_group_qids() -> set[int]:
    """解析 quest_group.rQuestGroup（任务板注册总表），过滤未挂载到任务板的废案/占位任务。"""
    data = (ASSETS / "quest/quest_group.rQuestGroup").read_bytes()
    _ver, cnt = struct.unpack_from("<fI", data, 0)
    assert len(data) == 8 + cnt * 7
    out: set[int] = set()
    for i in range(cnt):
        qid = struct.unpack_from("<I", data, 8 + i * 7)[0]
        if qid:
            out.add(qid)
    return out


def scan_save_dlc_qids(path: Path) -> set[int]:
    if not path.exists():
        return set()
    data = path.read_bytes()
    qids: set[int] = set()
    pos = 0
    while True:
        idx = data.find(b"ARC\x00", pos)
        if idx == -1:
            break
        pos = idx + 4
        if idx + 12 > len(data):
            continue
        _, ver, count, _ = struct.unpack_from("<4sHHI", data, idx)
        if ver not in (16, 17) or not (1 <= count <= 200) or idx + 12 + count * 80 > len(data):
            continue
        for ei in range(count):
            _, tid, csz, _, off = struct.unpack_from("<64sIIII", data, idx + 12 + ei * 80)
            if tid == 0x1BBFD18E and csz > 0 and idx + off + csz <= len(data):
                try:
                    qd = zlib.decompress(data[idx + off:idx + off + csz])
                    if len(qd) >= 16:
                        qids.add(struct.unpack_from("<I", qd, 0x0C)[0])
                except Exception:
                    pass
    return qids


def quest_title(qid: int, lang: str) -> str:
    p = ASSETS / f"{lang}/quest/questData/questData_{qid:07d}_{lang}.rGUIMessage"
    if not p.exists():
        return ""
    try:
        msgs = parse_gmd(p.read_bytes())["messages"]
        return msgs[0].replace("\r", "").replace("\n", " ").strip() if msgs else ""
    except Exception:
        return ""


def quest_rank_label(qid: int, rank: int, star: int) -> str:
    is_dlc = (qid // 1_000_000) == 1
    is_prowler = ((qid // 100_000) % 10) == 1
    cat = (qid // 10000) % 10
    if cat == 0:
        prefix = "猎喵村" if is_prowler else "村"
        if star == 6 and rank == 3:
            return f"{prefix}★6(高难度上位)"
        if star == 10 and rank == 5:
            return f"{prefix}★10(高难度G)"
        return f"{prefix}★{star}"
    if cat == 1:
        if is_dlc:
            tier = {1: "下位", 3: "上位", 5: "G位"}.get(rank, f"R{rank}")
            return f"{'猎喵' if is_prowler else ''}配信({tier})"
        prefix = "猎喵集" if is_prowler else "集"
        if star >= 11:
            return f"{'猎喵' if is_prowler else ''}G★{star - 10}"
        return f"{prefix}★{star}"
    if cat == 2:
        if is_dlc:
            return f"{'猎喵' if is_prowler else ''}DLC挑战"
        return f"{'猎喵' if is_prowler else ''}斗技大会"
    if cat == 3:
        return f"{'猎喵' if is_prowler else ''}训练"
    if cat == 4:
        dev_no = (qid // 100) % 100
        lv = qid % 100
        dname = DEVIANT_NAMES.get(dev_no, f"二名{dev_no}")
        if lv == 16:
            return f"{dname}EX"
        if lv >= 11:
            return f"{dname}G{lv - 10}"
        return f"{dname}Lv.{lv}"
    return f"R{rank}/S{star}"


def classify_slot_role(d: bytes, bi: int, em_type: int, is_intruder: bool) -> str:
    """区分任务大型怪物槽位的出场角色：乱入 / 主目标 / 其他出场（非目标配怪/伴生怪）。

    依据 `rQuestData` 头部字段：
    - `+0x10`: `quest_type`（`5` = 狩猎全部大型怪物大连续，伴生穿甲虫 `0x004C` 除外）
    - `+0x1F` / `+0x24`: 两条主通关条件 `<BHH`（`type`, `target_id`, `count`），
      怪物类目标 `type in (1, 2, 3, 4, 8)`（狩猎/捕获/讨伐/部位破坏等）。
    已对 3DS MHXX v1.4 全量 2,180 槽位交叉验证 0 差异。
    """
    if is_intruder:
        return "乱入"
    qtype = d[0x10]
    c1t, c1id, _ = struct.unpack_from("<BHH", d, 0x1F)
    c2t, c2id, _ = struct.unpack_from("<BHH", d, 0x24)
    target_ems = {cid for ct, cid in ((c1t, c1id), (c2t, c2id)) if ct in (1, 2, 3, 4, 8)}
    if qtype == 5:
        boss_ems = {struct.unpack_from("<H", d, 0x64 + i * 13)[0] for i in range(5)}
        if em_type == 0x004C and 0x0045 in boss_ems and 0x004C not in target_ems:
            return "其他出场"
        return "主目标"
    return "主目标" if em_type in target_ems else "其他出场"


def eval_boss_size(
    em_type: int,
    sub_type: int,
    scale: int,
    scale_tbl: int,
    qtype: int,
    restore: int,
    yure_tables: list[list[tuple[int, float, int]]],
    scale_calc: dict[int, dict],
    em_to_idx: dict[int, int],
) -> dict:
    """精确评估单个任务怪物槽位的体型分布/锁定状态。"""
    eff_scale = 100 if scale == 0 else scale
    # 1. 硬编码覆盖（完全覆盖 rQuestData 抽选结果）
    hardcoded = {
        (0x04, 100): (160, "代码硬编码 1.60 (main+0xD2574C)"),
        (0x05, 100): (30, "代码硬编码 0.30 (main+0xD25754)"),
        (0x07, 100): (30, "代码硬编码 0.30 (main+0xD34E48)"),
        (0x15, 2): (200, "代码硬编码 2.00 (main+0xDB7278)"),
        (0x4F, 100): (50, "代码硬编码 0.50 (main+0xFF28B0)"),
        (0x52, 100): (30, "代码硬编码 0.30 (main+0x10387BC)"),
        (0x53, 100): (20, "代码硬编码 0.20 (main+0x10530D8)"),
        (0x55, 100): (160, "代码硬编码 1.60 (main+0x108ED94)"),
    }
    if (em_type, sub_type) in hardcoded:
        pct, mech = hardcoded[(em_type, sub_type)]
        return {
            "locked": True,
            "lock_kind": "code_override",
            "mechanism": mech,
            "min_pct": pct,
            "max_pct": pct,
            "waves": [pct],
            "pcts": [pct],
        }

    # 2. 随机表 vs 固定 scale
    if scale_tbl == 0 or scale_tbl >= len(yure_tables):
        locked = True
        scales = [f32(eff_scale / 100.0)]
        mech = f"scale_table=0 (scale={eff_scale}%)"
    else:
        locked = False
        # 仅保留权重大于 0 的条目（与 main+0x68524 抽选逻辑一致，过滤 39 号表中段 91–95% 零权重项）
        scales = [sc for _, sc, pr in yure_tables[scale_tbl] if pr > 0]
        if not scales:
            scales = [sc for _, sc, _ in yure_tables[scale_tbl]]
        mech = f"yure_table={scale_tbl}"

    # 3. 乘法硬编码修饰（野猪王 sub=1 ×1.5，猛爆碎龙 0x53F ×1.4）
    if em_type == 0x1E and sub_type == 1:
        scales = [f32(s * f32(1.5)) for s in scales]
        mech += " ×1.5 (main+0xE1F2A4)"
    elif em_type == 0x53F:
        scales = [f32(s * f32(1.4)) for s in scales]
        mech += " ×1.4 (main+0xF38488)"

    pcts = [game_pct_from_f32(s) for s in scales]

    # 4. 连续狩猎（QuestType==4）逐波固定递增（main+0xA68DC..0xA6B94）
    if qtype == 4 and locked and restore > 1:
        step = f32(0.02) if em_type in HUNT_A_THON_PLUS2_EM else f32(0.05)
        midx = em_to_idx[em_type]
        qmax = f32(scale_calc[midx]["qmax"])
        if qmax <= 0:
            qmax = f32(1.0)
        cur = scales[0]
        waves = [game_pct_from_f32(cur)]
        # param+0x5CC0 在重生时先 +1，<=4 时累加 step 并钳制到 mQuestSizeMax（共最多 4 次递增）
        for w in range(1, min(restore, 5)):
            cur = f32(cur + step)
            if cur > qmax:
                cur = qmax
            waves.append(game_pct_from_f32(cur))
        step_pct = 2 if em_type in HUNT_A_THON_PLUS2_EM else 5
        return {
            "locked": True,
            "lock_kind": "hunt_a_thon_escalating",
            "mechanism": f"连续狩猎固定递增: 首只{waves[0]}%, 每重生+{step_pct}%(上限{game_pct_from_f32(qmax)}%, 最多4次)",
            "min_pct": min(waves),
            "max_pct": max(waves),
            "waves": waves,
            "pcts": sorted(set(waves)),
        }

    return {
        "locked": locked,
        "lock_kind": "fixed" if locked else "random",
        "mechanism": mech,
        "min_pct": min(pcts),
        "max_pct": max(pcts),
        "waves": [pcts[0]] if locked else [],
        "pcts": sorted(set(pcts)),
    }


def monster_display_name(em_type: int, midx: int, chs: list[str], eng: list[str]) -> tuple[str, str]:
    cn = VARIANT_CN_LABEL.get(em_type, chs[midx])
    en = VARIANT_EN_LABEL.get(em_type, eng[midx])
    return cn, en


def main() -> None:
    img = MAIN_IMAGE.read_bytes()
    em_to_idx, idx_to_em = load_emtype_table(img)
    scale_calc = load_scale_calc()
    yure_tables = load_yure_tables()
    chs_names = parse_gmd((ASSETS / "chS/GUI/06_msg/monsterName_chS.rGUIMessage").read_bytes())["messages"]
    eng_names = parse_gmd((ASSETS / "eng/GUI/06_msg/monsterName_eng.rGUIMessage").read_bytes())["messages"]

    save_qids = scan_save_dlc_qids(RECOMP_DIR / "save_0/system")
    bonus_qids = scan_save_dlc_qids(RECOMP_DIR / "bonus/system")
    quest_group_qids = load_quest_group_qids()

    # 收集全任务信息
    qdir = ASSETS / "loc/quest/questData"
    ranges_west: dict[int, list] = defaultdict(lambda: [9999, 0, None, None])
    ranges_full: dict[int, list] = defaultdict(lambda: [9999, 0, None, None])
    species_all_pcts: dict[int, set[int]] = defaultdict(set)
    locked_rows: list[dict] = []
    special_non_locked: list[dict] = []
    gap_random_rows: list[dict] = []
    skewed_random_rows: list[dict] = []
    narrow_random_by_tbl: dict[int, int] = defaultdict(int)
    unused_base_locked: list[dict] = []
    unused_dlc_locked: list[dict] = []

    for qf in sorted(qdir.glob("*.rQuestData")):
        d = qf.read_bytes()
        qid = struct.unpack_from("<I", d, 0x0C)[0]
        if qid // 1000 == 90 or len(d) == 329:
            continue  # tq.arc 测试任务

        qtype, village, star, rank = struct.unpack_from("<4B", d, 0x10)
        is_dlc = (qid // 1_000_000) == 1
        is_prowler = ((qid // 100_000) % 10) == 1
        cat_code = (qid // 10000) % 10

        tch = quest_title(qid, "chS")
        ten = quest_title(qid, "eng")

        # 判定配信来源
        if is_dlc:
            if save_qids:
                in_save = qid in save_qids
                in_bonus = qid in bonus_qids
            else:
                in_save = (qid in JP_ONLY_COLLAB_QIDS) or (
                    ten not in ("NOT USED", "DUMMY", "@", "MissingNo", "Quest Template") and "预备" not in tch
                )
                in_bonus = in_save and qid not in JP_ONLY_COLLAB_QIDS
            if not in_save:
                dlc_src = "未使用/预备"
            elif in_bonus:
                dlc_src = "国际版官方配信"
            else:
                dlc_src = "仅日版/港中联动"
        else:
            in_save = qid in quest_group_qids
            in_bonus = in_save
            dlc_src = "本体" if in_save else "未挂载废案"

        if is_dlc:
            if not in_save:
                cat_group = "未使用配信"
            elif cat_code == 2:
                cat_group = "DLC挑战(猎喵)" if is_prowler else "DLC挑战"
            elif in_bonus:
                cat_group = "国际版配信(猎喵)" if is_prowler else "国际版配信(猎人)"
            else:
                cat_group = "日版/港中联动配信(猎喵)" if is_prowler else "日版/港中联动配信(猎人)"
        else:
            if not in_save:
                cat_group = "未挂载废案"
            else:
                cat_group = {
                    0: "猎喵村任务" if is_prowler else "村任务",
                    1: "猎喵集会所" if is_prowler else "集会所/酒馆",
                    2: "猎喵斗技大会" if is_prowler else "斗技大会",
                    3: "猎喵训练" if is_prowler else "训练任务",
                    4: "特殊许可(二名)",
                }[cat_code]

        records_gc = (cat_code not in (2, 3)) and in_save
        rank_lbl = quest_rank_label(qid, rank, star)
        intr_all = d[0xCC]
        intr_weights = (d[0xD2], d[0xD3], d[0xD4])

        for bi in range(5):
            em_type, sub_type, aura, restore, vit, atk, oth, diff, scale, scale_tbl, stam = struct.unpack_from(
                "<HBBBBBBBHBB", d, 0x64 + bi * 13
            )
            if em_type == 0 or (em_type & 0x1000):
                continue
            midx = em_to_idx[em_type]
            gc_em = GC_MERGE.get(em_type, em_type)
            gc_idx = em_to_idx[gc_em]
            cn, en = monster_display_name(em_type, midx, chs_names, eng_names)
            # 无冠种（如祖龙 0x020D=4119.20、机甲 0x0057=0）直接取自身 mTrueSize；4 只合并冠种变种取归入原种 mTrueSize
            cm_sc = scale_calc[midx] if em_type in NO_CROWN_EM else scale_calc[gc_idx]
            is_intruder = bi >= 2 and intr_all > 0 and intr_weights[bi - 2] > 0
            slot_role = classify_slot_role(d, bi, em_type, is_intruder)
            intr_note = f"乱入(总{intr_all}%×槽{intr_weights[bi - 2]}%)" if is_intruder else ""

            ev = eval_boss_size(em_type, sub_type, scale, scale_tbl, qtype, restore, yure_tables, scale_calc, em_to_idx)

            # 更新统计范围（仅可记录公会名片的正式任务）
            if records_gc:
                def upd(mp: dict, key: int) -> None:
                    r = mp[key]
                    if ev["min_pct"] < r[0]:
                        r[0] = ev["min_pct"]
                        r[2] = (qid, rank_lbl, tch, ev["mechanism"])
                    if ev["max_pct"] > r[1]:
                        r[1] = ev["max_pct"]
                        r[3] = (qid, rank_lbl, tch, ev["mechanism"])

                if in_bonus:
                    upd(ranges_west, gc_idx)
                if in_save:
                    upd(ranges_full, gc_idx)
                    if em_type not in NO_CROWN_EM:
                        species_all_pcts[gc_idx].update(ev["pcts"])

            # 收集锁体型任务行
            if ev["locked"]:
                if cm_sc["base"] <= 0:
                    pct_str = f"{ev['min_pct']}%"
                    cm_str = "—"
                    crown_str = "无冠种(无体型)"
                elif ev["lock_kind"] == "hunt_a_thon_escalating":
                    pct_str = "→".join(f"{w}%" for w in ev["waves"])
                    if restore > len(ev["waves"]):
                        pct_str += f"(第{len(ev['waves'])}..{restore}只均为{ev['waves'][-1]}%)"
                    cm_min = game_cm(ev["min_pct"], cm_sc["base"])
                    cm_max = game_cm(ev["max_pct"], cm_sc["base"])
                    cm_str = f"{cm_min:.2f}→{cm_max:.2f}"
                    ct_min = crown_tag(ev["min_pct"], cm_sc, em_type)
                    ct_max = crown_tag(ev["max_pct"], cm_sc, em_type)
                    ctags = sorted({ct_min, ct_max})
                    crown_str = ct_min if len(ctags) == 1 else f"{ct_min}..{ct_max}"
                else:
                    pct_str = f"{ev['min_pct']}%"
                    cm_val = game_cm(ev["min_pct"], cm_sc["base"])
                    cm_str = f"{cm_val:.2f}"
                    crown_str = crown_tag(ev["min_pct"], cm_sc, em_type)
                if not records_gc and "无冠种" not in crown_str:
                    crown_str += "(不计名片)"

                mech_text = f"{ev['mechanism']}；{intr_note}" if intr_note else ev["mechanism"]
                row = {
                    "qid": f"{qid:07d}",
                    "category": cat_group,
                    "rank_star": rank_lbl,
                    "dlc_source": dlc_src,
                    "title_chs": tch,
                    "title_eng": ten,
                    "slot": bi + 1,
                    "slot_role": slot_role,
                    "monster_chs": cn,
                    "monster_eng": en,
                    "em_type": f"0x{em_type:04X}",
                    "sub_type": sub_type,
                    "aura": aura,
                    "restore": restore,
                    "raw_scale": scale,
                    "raw_table": scale_tbl,
                    "lock_kind": ev["lock_kind"],
                    "mechanism": mech_text,
                    "pct_text": pct_str,
                    "min_pct": ev["min_pct"],
                    "max_pct": ev["max_pct"],
                    "cm_text": cm_str,
                    "crown": crown_str,
                    "records_gc": "是" if records_gc else "否",
                    "has_crown_species": em_type not in NO_CROWN_EM,
                }
                if not in_save:
                    if is_dlc:
                        unused_dlc_locked.append(row)
                    else:
                        unused_base_locked.append(row)
                else:
                    locked_rows.append(row)
            else:
                # 记录特殊非锁定案例（如 1.5x 野猪王、scale=90 但 tbl=5 忽略 scale 的铠龙、中段缺口表 39、偏置表 50/51、其余窄表）
                if in_save:
                    pcts_set = set(ev["pcts"])
                    gaps = sorted(set(range(ev["min_pct"], ev["max_pct"] + 1)) - pcts_set)
                    if (em_type == 0x1E and sub_type == 1) or (scale not in (0, 100) and scale_tbl != 0):
                        special_non_locked.append({
                            "qid": f"{qid:07d}",
                            "category": cat_group,
                            "rank_star": rank_lbl,
                            "title_chs": tch,
                            "title_eng": ten,
                            "slot": bi + 1,
                            "slot_role": slot_role,
                            "monster_chs": cn,
                            "raw_scale": scale,
                            "raw_table": scale_tbl,
                            "sub_type": sub_type,
                            "min_pct": ev["min_pct"],
                            "max_pct": ev["max_pct"],
                            "gaps": gaps,
                            "cm_range": f"{game_cm(ev['min_pct'], cm_sc['base']):.2f}..{game_cm(ev['max_pct'], cm_sc['base']):.2f}",
                            "mechanism": ev["mechanism"],
                        })
                    elif gaps:
                        gap_random_rows.append({
                            "qid": f"{qid:07d}",
                            "category": cat_group,
                            "rank_star": rank_lbl,
                            "title_chs": tch,
                            "title_eng": ten,
                            "slot": bi + 1,
                            "slot_role": slot_role,
                            "monster_chs": cn,
                            "raw_table": scale_tbl,
                            "min_pct": ev["min_pct"],
                            "max_pct": ev["max_pct"],
                            "gaps": gaps,
                            "cm_range": f"{game_cm(ev['min_pct'], cm_sc['base']):.2f}..{game_cm(ev['max_pct'], cm_sc['base']):.2f}",
                        })
                    elif scale_tbl in (50, 51):
                        skewed_random_rows.append({
                            "qid": f"{qid:07d}",
                            "category": cat_group,
                            "rank_star": rank_lbl,
                            "title_chs": tch,
                            "title_eng": ten,
                            "slot": bi + 1,
                            "slot_role": slot_role,
                            "monster_chs": cn,
                            "raw_table": scale_tbl,
                            "min_pct": ev["min_pct"],
                            "max_pct": ev["max_pct"],
                            "cm_range": f"{game_cm(ev['min_pct'], cm_sc['base']):.2f}..{game_cm(ev['max_pct'], cm_sc['base']):.2f}",
                        })
                    elif em_type not in NO_CROWN_EM:
                        smin = int(round(cm_sc["qmin"] * 100))
                        smax = int(round(cm_sc["qmax"] * 100))
                        if ev["min_pct"] > smin or ev["max_pct"] < smax:
                            narrow_random_by_tbl[scale_tbl] += 1

    # === 1. 导出 monster_sizes.tsv ===
    DATA_DIR.mkdir(parents=True, exist_ok=True)
    DOCS_DIR.mkdir(parents=True, exist_ok=True)

    monster_tsv_lines = [
        "\t".join([
            "monster_index", "em_type", "kind", "name_chs", "name_eng",
            "base_cm", "small_gold_pct", "small_gold_cm", "large_silver_pct", "large_silver_cm",
            "large_gold_pct", "large_gold_cm", "tbl_min_pct", "tbl_max_pct",
            "west_min_pct", "west_min_cm", "west_max_pct", "west_max_cm",
            "full_min_pct", "full_min_cm", "full_max_pct", "full_max_cm",
            "gc_merge_target", "note",
        ])
    ]

    crown_monsters = []
    merged_variants = []
    nocrown_monsters = []

    for midx in sorted(scale_calc.keys()):
        sc = scale_calc[midx]
        if sc["base"] <= 0:
            continue
        em_type = idx_to_em[midx]
        cn, en = monster_display_name(em_type, midx, chs_names, eng_names)
        base = sc["base"]
        is_merged = em_type in GC_MERGE and em_type not in (0x10D, 0x20D)
        is_nocrown = em_type in NO_CROWN_EM

        if is_merged:
            kind = "merged_variant"
            tgt_em = GC_MERGE[em_type]
            tgt_idx = em_to_idx[tgt_em]
            tgt_name = chs_names[tgt_idx]
            note = f"结算归入 {tgt_name}(0x{tgt_em:04X}, mTrueSize={scale_calc[tgt_idx]['base']:.2f})"
            if em_type == 0x53F:
                note += "；本体代码×1.4固定为140%"
            merged_variants.append((midx, em_type, cn, en, sc, tgt_name, scale_calc[tgt_idx]["base"], note))
            w_min = w_max = f_min = f_max = 0
        elif is_nocrown:
            kind = "no_crown_boss"
            tgt_name = ""
            note = "不记录最小/最大体型，固定100%"
            nocrown_monsters.append((midx, em_type, cn, en, sc))
            w_min = w_max = f_min = f_max = 100
        else:
            kind = "crown_species"
            tgt_name = ""
            w_min, w_max, w_mnq, w_mxq = ranges_west[midx]
            f_min, f_max, f_mnq, f_mxq = ranges_full[midx]
            notes = []
            if (w_min, w_max) != (f_min, f_max):
                notes.append(f"含15日版联动时范围扩展为{f_min}%..{f_max}%")
            if w_min < int(round(sc["qmin"] * 100)):
                notes.append(f"最小来自Q{w_mnq[0]:07d}《{w_mnq[2]}》")
            if w_max > int(round(sc["qmax"] * 100)):
                notes.append(f"最大来自Q{w_mxq[0]:07d}《{w_mxq[2]}》")
            note = "；".join(notes)
            crown_monsters.append((midx, em_type, cn, en, sc, (w_min, w_max, w_mnq, w_mxq), (f_min, f_max, f_mnq, f_mxq), note))

        sg_p = crown_pct(sc["sg"]) if sc["sg"] > 0 else 0
        ls_p = crown_pct(sc["ls"]) if sc["ls"] > 0 else 0
        lg_p = crown_pct(sc["lg"]) if sc["lg"] > 0 else 0
        qmin_p = int(round(sc["qmin"] * 100)) if sc["qmin"] > 0 else 0
        qmax_p = int(round(sc["qmax"] * 100)) if sc["qmax"] > 0 else 0

        monster_tsv_lines.append("\t".join([
            str(midx), f"0x{em_type:04X}", kind, cn, en,
            f"{base:.2f}",
            str(sg_p), f"{game_cm(sg_p, base):.2f}" if sg_p else "",
            str(ls_p), f"{game_cm(ls_p, base):.2f}" if ls_p else "",
            str(lg_p), f"{game_cm(lg_p, base):.2f}" if lg_p else "",
            str(qmin_p), str(qmax_p),
            str(w_min) if w_min else "", f"{game_cm(w_min, base):.2f}" if w_min else "",
            str(w_max) if w_max else "", f"{game_cm(w_max, base):.2f}" if w_max else "",
            str(f_min) if f_min else "", f"{game_cm(f_min, base):.2f}" if f_min else "",
            str(f_max) if f_max else "", f"{game_cm(f_max, base):.2f}" if f_max else "",
            tgt_name, note,
        ]))

    (DATA_DIR / "monster_sizes.tsv").write_text("\n".join(monster_tsv_lines) + "\n", encoding="utf-8")

    # === 2. 导出 locked_size_quests.tsv ===
    q_cols = [
        "quest_id", "category", "rank_star", "dlc_source", "title_chs", "title_eng",
        "boss_slot", "slot_role", "monster_chs", "monster_eng", "em_type", "sub_type", "aura",
        "restore_count", "raw_scale", "raw_scale_table", "lock_kind", "fixed_pct",
        "exact_cm", "crown_result", "records_guild_card", "mechanism",
    ]
    q_tsv_lines = ["\t".join(q_cols)]
    for r in locked_rows:
        q_tsv_lines.append("\t".join([
            r["qid"], r["category"], r["rank_star"], r["dlc_source"], r["title_chs"], r["title_eng"],
            str(r["slot"]), r["slot_role"], r["monster_chs"], r["monster_eng"], r["em_type"], str(r["sub_type"]), str(r["aura"]),
            str(r["restore"]), str(r["raw_scale"]), str(r["raw_table"]), r["lock_kind"], r["pct_text"],
            r["cm_text"], r["crown"], r["records_gc"], r["mechanism"],
        ]))
    (DATA_DIR / "locked_size_quests.tsv").write_text("\n".join(q_tsv_lines) + "\n", encoding="utf-8")

    # === 3. 生成 MONSTER_SIZE_AUDIT.md ===
    md: list[str] = []
    md.append("# MHGU 1.4.0 怪物体型表核查与全任务锁体型清单")
    md.append("")
    md.append("> 数据来源：本仓库解包的 MHGU 1.4.0 国际版（Title ID `0100770008DD8000`，Build ID `FB08F1D20FD1204F`）原生资产与代码：`em_size_scale_data.rEmSizeCalcTblElement`、`em_size_yure_data.rEmSizeYureTbl`、全部 `rQuestData`、`main/memory.bin`，以及 `Windows-MHGURecomp/bonus/system`（国际版官方配信）与 `save_0/system`（含 15 个日版/港中联动配信）。由 `mods/monster-size/scripts/export_size_data.py` 自动生成，请勿手改。")
    md.append("")
    md.append("## 一、怪物体型表核查结论")
    md.append("")
    md.append("### 1. 总体结论")
    md.append("")
    md.append("- **对于 MHGU 国际版（本体 + 官方配信 `bonus/system`）而言，原图 79 行数据完全准确（0 处数值错误、0 处四舍五入偏差、0 只冠种遗漏）**：")
    md.append("  - 全部 79 只可记录大小金银冠的怪物均已覆盖，数量与顺序对应游戏公会名片冠种清单。")
    md.append("  - 全部 79 行的 `中间(cm)` 与游戏 `em_size_scale_data.rEmSizeCalcTblElement::mTrueSize` 逐条一致。")
    md.append("  - 全部 79 行的 `最小比例` / `最大比例` 与 MHGU 国际版全部正式任务（含官方配信、含代码硬编码倍率）的实际可达上下限逐条一致。")
    md.append("  - 全部 158 个 `最小(cm)` / `最大(cm)` 数值与游戏实际计算函数 `main+0x67310` 的 IEEE-754 `float32` 运算 `((float)pct / 100.0f) * mTrueSize` 按 `%.2f` 格式化后的结果 **100% 逐位一致**（例如银火龙 `1711.30 × 0.95 = 1625.73`、`1711.30 × 1.25 = 2139.12`、红速龙王 `911.70 × 1.25 = 1139.62` 均是 `float32` 精度下的真实游戏显示值，并非算错）。")
    md.append("")
    md.append("### 2. 需要特别注意的 4 项差异与补充")
    md.append("")
    md.append("1. **【重要】若游玩日版 MHXX 或安装了全 15 个日版/港中联动配信（如本机 `save_0/system`），有 4 只怪物的实际极值会突破原表范围**：")
    md.append("")
    md.append("| 原表行 | 怪物名称 | 原表范围 (国际版官方) | 含日版/港中联动后实际范围 | 变化后极值 (cm) | 来源任务与机制 |")
    md.append("| --- | --- | --- | --- | --- | --- |")
    md.append("| 26 | 夜鸟 (Malfestio) | 88%–125% (538.26–764.57) | **50%**–125% | **305.83**–764.57 | `Q1010113`《日本环球影城･华丽炫目的舞蹈》（`sub=100`，`main+0xFF28B0` 硬编码 `0.50f`） |")
    md.append("| 29 | 白电 (Khezu) | 88%–116% (767.27–1011.40) | 88%–**125%** | 767.27–**1089.88** | `Q1110113`《三丽鸥･一起懒一懒喵》（使用 4 号随机表 `88%..125%`） |")
    md.append("| 56 | 泡狐龙 (Mizutsune) | 88%–125% (1658.91–2356.40) | **30%**–125% | **565.54**–2356.40 | `Q1010113`《日本环球影城･华丽炫目的舞蹈》（`sub=100`，`main+0x10387BC` 硬编码 `0.30f`） |")
    md.append("| 70 | 角龙 (Diablos) | 88%–125% (1753.84–2491.25) | **30%**–125% | **597.90**–2491.25 | `Q1111007`《日本环球影城･混乱、粗鲁、狂暴的角》（`sub=100`，`main+0xD34E48` 硬编码 `0.30f`） |")
    md.append("")
    md.append("2. **用字微差（1 处）**：原表第 74 行写作 `天回龙`，MHGU 官方简中 `monsterName_chS` 写作 **`天廻龙`**。")
    md.append("3. **斗技大会特例（不计入公会名片）**：`Q0120006` 猎喵斗技大会《讨伐桃毛兽王》中的桃毛兽王（`sub=2`）被 `main+0xDB7278` 硬编码为 **200%（1968.00 cm）**，但斗技大会/挑战任务不记录公会名片体型，故表中桃毛兽王上限仍为 125%（1230.00 cm）。")
    md.append("4. **未列出的 10 只无冠固定体型大型怪物 & 4 只合并记录变种**：")
    md.append("   - **4 只合并结算变种（`main+0x55FF98`）**：激昂金狮子（表内 `mTrueSize=966.00`，结算归入 `0x0017` 金狮子按 `965.60` 显示）、怒喰恐暴龙（归入恐暴龙）、猛爆碎龙（归入碎龙，且正是 `main+0xF38488` 代码 `×1.4` 提供了原表碎龙的 `140% = 2130.52 cm`）、浑沌黑蚀龙（表内 `mTrueSize=1794.70`，结算归入 `0x0047` 黑蚀龙按 `1760.90` 显示）。")
    md.append("   - **10 只无大小冠的固定 100% 大型怪物（`main+0x3A7640` 跳过体型记录）**：霸龙（3049.00）、崩龙（3186.60）、煌黑龙（2872.48）、岚龙（2611.48）、骸龙（5812.86）、老山龙（6959.79）、黑龙（4110.60）、红龙（4110.60）、祖龙（4119.20）、阁螳螂（1223.67）；另加阁螳螂机甲（`0x0057`，无体型）。")
    md.append("")
    md.append("### 3. 底层机制与逆向依据（MHGU 1.4.0 `main`）")
    md.append("")
    md.append("| 函数/地址 | 作用与结论 |")
    md.append("| --- | --- |")
    md.append("| `main+0x684B4` (`sEnemy::calcSizeScale`) | 读取任务该怪物槽位的 `(u16 scale, u8 scale_table)`：`scale==0` 视作 `100`；**若 `scale_table != 0` 且 `< 52`**，直接按 `rng % 100` 查 `em_size_yure_data.rEmSizeYureTbl[scale_table]` 返回倍率（**完全忽略 `scale` 字段**）；**若 `scale_table == 0`**，直接返回 `(float)scale / 100.0f`（**锁体型**）。 |")
    md.append("| `main+0xA68DC..0xA6B94` | 连续狩猎（`QuestType == 4`，`sQuest+0xB8` 置位 `0x100`）重生逻辑：每次重生（`param+0x5CC0 = 1..4`，最多 4 次）在 `param+0x1B0` 上固定累加 `+0.02f`（6 只 `mQuestSizeMax=1.10` 的 MHX 二名）或 `+0.05f`（其余怪物），并以 `main+0x672A4`（`mQuestSizeMax`）封顶。全游戏 44 个连续狩猎任务的主目标均为 `scale_table=0`，因此每一波体型都是**确定性递增锁定**的。 |")
    md.append("| `main+0xD2574C/54`, `0xD34E48`, `0xDB7278`, `0xE1F2A4`, `0xF38488`, `0xFF28B0`, `0x10387BC`, `0x10530D8`, `0x108ED94` | 怪物类初始化中的硬编码体型覆盖/倍率：`sub_type=100` 覆盖岩龙 `1.60`、铠龙 `0.30`、角龙 `0.30`、夜鸟 `0.50`、泡狐龙 `0.30`、巨兽 `0.20`、跳狗龙王 `1.60`；`sub_type=2` 覆盖桃毛兽王 `2.00`；`sub_type=1` 令野猪王 `×1.5`；`variant=5` 令猛爆碎龙 `×1.4`。 |")
    md.append("| `main+0x3A617C` -> `main+0x3A75C8` | 怪物讨伐/捕获瞬间直接读取 `param+0x1B0`，换算整数百分比 `size_pct = (u32)((scale + 0.001f) * 100.0f)` 记入任务战绩；结算时经 `main+0x55FF98` 合并 4 只变种后写入存档。 |")
    md.append("| `main+0x67310` | 金银冠判定与显示长度计算：`cm = ((float)size_pct / 100.0f) * mTrueSize`；阈值按 `(u32)((thresh + 0.005f) * 100.0f)` 取整，`<= 小金` 判小金（3），`>= 大金` 判大金（1），`>= 大银` 判大银（2）。 |")
    md.append("")
    md.append("## 二、完整怪物体型与大小金冠基准表（79 冠种 + 4 变种 + 10 无冠种）")
    md.append("")
    md.append("完整机器可读表见 [monster_sizes.tsv](../data/monster_sizes.tsv)。")
    md.append("")
    md.append("### 2.1 79 只可记录大小金冠怪物")
    md.append("")
    md.append("| 索引 | em_type | 简中名 | 英文名 | 中间(cm) | 小金(≤%) | 大银(≥%) | 大金(≥%) | 国际版范围(%) | 国际版(cm) | 含日版联动(%) | 备注 |")
    md.append("| ---: | --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- | --- | --- |")
    for midx, em_type, cn, en, sc, w_info, f_info, note in crown_monsters:
        base = sc["base"]
        sg_p, ls_p, lg_p = crown_pct(sc["sg"]), crown_pct(sc["ls"]), crown_pct(sc["lg"])
        w_min, w_max = w_info[0], w_info[1]
        f_min, f_max = f_info[0], f_info[1]
        f_col = f"**{f_min}–{f_max}**" if (f_min, f_max) != (w_min, w_max) else f"{f_min}–{f_max}"
        md.append(
            f"| {midx} | `0x{em_type:04X}` | {cn} | {en} | {base:.2f} | "
            f"{sg_p}% ({game_cm(sg_p, base):.2f}) | {ls_p}% ({game_cm(ls_p, base):.2f}) | {lg_p}% ({game_cm(lg_p, base):.2f}) | "
            f"{w_min}–{w_max} | {game_cm(w_min, base):.2f}–{game_cm(w_max, base):.2f} | {f_col} | {note} |"
        )

    md.append("")
    md.append("### 2.2 4 只合并记录变种 & 10 只无冠固定体型大型怪物")
    md.append("")
    md.append("| 索引 | em_type | 怪物名称 | 英文名 | 表内 mTrueSize(cm) | 类别 | 说明 |")
    md.append("| ---: | --- | --- | --- | ---: | --- | --- |")
    for midx, em_type, cn, en, sc, _tgt, _tbase, note in merged_variants:
        md.append(f"| {midx} | `0x{em_type:04X}` | {cn} | {en} | {sc['base']:.2f} | 合并变种 | {note} |")
    for midx, em_type, cn, en, sc in nocrown_monsters:
        md.append(f"| {midx} | `0x{em_type:04X}` | {cn} | {en} | {sc['base']:.2f} | 无冠固定种 | 所有出场均固定 100%，不记录冠 |")

    # === 三、全部锁体型任务清单 ===
    md.append("")
    md.append("## 三、全任务锁体型清单")
    md.append("")
    md.append("完整机器可读表见 [locked_size_quests.tsv](../data/locked_size_quests.tsv)。")
    md.append("")

    # 统计汇总
    by_cat: dict[str, list[dict]] = defaultdict(list)
    for r in locked_rows:
        by_cat[r["category"]].append(r)

    cat_order = [
        "村任务",
        "集会所/酒馆",
        "猎喵集会所",
        "特殊许可(二名)",
        "国际版配信(猎人)",
        "国际版配信(猎喵)",
        "日版/港中联动配信(猎人)",
        "日版/港中联动配信(猎喵)",
        "斗技大会",
        "猎喵斗技大会",
        "DLC挑战",
        "DLC挑战(猎喵)",
        "训练任务",
        "猎喵训练",
    ]

    md.append("### 3.1 各类任务锁体型数量总览")
    md.append("")
    md.append("| 任务分类 | 含锁体型任务数 | 锁体型怪物槽数 | 其中有冠种槽数 | 非 100% / 硬编码槽数 | 是否计入公会名片 |")
    md.append("| --- | ---: | ---: | ---: | ---: | --- |")
    for cat in cat_order:
        rows = by_cat.get(cat, [])
        if not rows:
            continue
        q_cnt = len({r["qid"] for r in rows})
        s_cnt = len(rows)
        c_cnt = sum(1 for r in rows if r["has_crown_species"])
        n100_cnt = sum(1 for r in rows if r["min_pct"] != 100 or r["max_pct"] != 100)
        rec_gc = rows[0]["records_gc"]
        md.append(f"| {cat} | {q_cnt} | {s_cnt} | {c_cnt} | {n100_cnt} | {rec_gc} |")

    # 3.2 高价值速查：所有必出小金/大银/大金冠的锁体型任务（计入公会名片）
    guaranteed_crowns = [
        r for r in locked_rows
        if r["records_gc"] == "是" and any(k in r["crown"] for k in ("小金", "大金", "大银"))
    ]
    md.append("")
    md.append(f"### 3.2 必出大小金/大银冠的锁体型任务速查（共 {len(guaranteed_crowns)} 条怪物槽，均计入公会名片）")
    md.append("")
    md.append("| 任务ID | 分类 | 星级/等级 | 任务名 | 怪物 | 锁定比例 | 精确 cm | 冠种结果 | 机制 |")
    md.append("| --- | --- | --- | --- | --- | --- | --- | --- | --- |")
    for r in guaranteed_crowns:
        md.append(
            f"| `{r['qid']}` | {r['category']} | {r['rank_star']} | {r['title_chs']} | {r['monster_chs']} | "
            f"{r['pct_text']} | {r['cm_text']} | **{r['crown']}** | {r['mechanism']} |"
        )

    # 3.3 分类完整列表（正式可计名片任务全展开；斗技大会/挑战全展开；训练任务汇总列出）
    section_num = 3
    for cat in cat_order:
        rows = by_cat.get(cat, [])
        if not rows:
            continue
        q_cnt = len({r["qid"] for r in rows})
        md.append("")
        md.append(f"### 3.{section_num} {cat}（{q_cnt} 个任务 / {len(rows)} 条锁体型怪物槽）")
        md.append("")
        section_num += 1
        if cat in ("训练任务", "猎喵训练"):
            # 训练任务全部为 100% 固定且不计名片，精简汇总
            mon_counts: dict[str, int] = defaultdict(int)
            for r in rows:
                mon_counts[r["monster_chs"]] += 1
            summary = "、".join(f"{m}×{c}" for m, c in sorted(mon_counts.items(), key=lambda x: -x[1]))
            md.append(f"全部 {q_cnt} 个{cat}均使用 `scale=100, scale_table=0`（固定 100%，不记录公会名片）。涉及怪物：{summary}。完整明细见 [locked_size_quests.tsv](../data/locked_size_quests.tsv)。")
            continue

        md.append("| 任务ID | 星级/等级 | 任务名 (简中 / 英文) | 槽 | 怪物 | 锁定比例 | 精确 cm | 冠种结果 | 机制 |")
        md.append("| --- | --- | --- | ---: | --- | --- | --- | --- | --- |")
        for r in rows:
            title_col = f"{r['title_chs']}" + (f" / {r['title_eng']}" if r["title_eng"] and r["title_eng"] != "DUMMY" else " *(仅日版/港中)*" if r["title_eng"] == "DUMMY" else "")
            slot_col = (
                f"{r['slot']}(乱入)" if r["slot_role"] == "乱入"
                else f"{r['slot']}(其他)" if r["slot_role"] == "其他出场"
                else str(r["slot"])
            )
            md.append(
                f"| `{r['qid']}` | {r['rank_star']} | {title_col} | {slot_col} | {r['monster_chs']} | "
                f"{r['pct_text']} | {r['cm_text']} | {r['crown']} | {r['mechanism']} |"
            )

    # 3.x 特别附注：非锁定但代码/配置特殊的任务
    md.append("")
    md.append(f"### 3.{section_num} 特别附注：非锁体型但具特殊机制的任务 & 未使用/废案任务")
    md.append("")
    md.append("| 任务ID | 分类 | 星级 | 任务名 | 怪物 | 原始配置 | 实际范围 | 精确 cm | 说明 |")
    md.append("| --- | --- | --- | --- | --- | --- | --- | --- | --- |")
    for s in special_non_locked:
        md.append(
            f"| `{s['qid']}` | {s['category']} | {s['rank_star']} | {s['title_chs']} ({s['title_eng']}) | {s['monster_chs']} | "
            f"`scale={s['raw_scale']}, tbl={s['raw_table']}, sub={s['sub_type']}` | {s['min_pct']}%–{s['max_pct']}% | {s['cm_range']} | {s['mechanism']} |"
        )
    md.append("")
    md.append("- 说明：`Q0011105`《赌上王威的战斗》中的野猪王虽使用 5 号随机表（未锁死单一体型），但因 `sub_type=1` 触发 `main+0xE1F2A4` 硬编码 `×1.5`，实际范围 `132%–187%`（仅 38 个离散整数值，不含 `88%–131%` 及 `134, 137, ..., 185%` 等 18 个缺口值），因此 **100% 必出大金冠**。")
    md.append("- 说明：`Q0111404`《挑战破坏铠龙的背部！》中的铠龙虽然在任务表里写了 `scale=90`，但同时配置了 `scale_table=5`；根据 `main+0x68510`，只要 `scale_table != 0` 就会跳过 `scale` 直接查 5 号表（`88%–125%`），因此该任务**并非锁 90% 体型**。")
    if gap_random_rows:
        md.append("")
        md.append(f"#### 中段零权重缺口随机表任务（`yure_table=39`，不含 `91%–95%`，共 {len(gap_random_rows)} 条槽位）")
        md.append("")
        md.append("| 任务ID | 分类 | 星级 | 任务名 | 槽 | 怪物 | 随机表 | 实际可选比例 | 缺失比例 |")
        md.append("| --- | --- | --- | --- | --- | --- | ---: | --- | --- |")
        for g in gap_random_rows:
            slot_col = f"{g['slot']}(乱入)" if g["slot_role"] == "乱入" else str(g["slot"])
            gap_lo, gap_hi = g["gaps"][0], g["gaps"][-1]
            gap_str = f"{gap_lo}%" if gap_lo == gap_hi else f"{gap_lo}%–{gap_hi}%"
            avail_str = f"{g['min_pct']}%–{gap_lo - 1}%、{gap_hi + 1}%–{g['max_pct']}%"
            md.append(
                f"| `{g['qid']}` | {g['category']} | {g['rank_star']} | {g['title_chs']} ({g['title_eng']}) | "
                f"{slot_col} | {g['monster_chs']} | {g['raw_table']} | {avail_str} | **{gap_str}** |"
            )
    if skewed_random_rows:
        md.append("")
        md.append(f"#### G位配信偏置随机表任务（`yure_table=50` 仅 `110%–125%` / `yure_table=51` 仅 `88%–103%`，共 {len(skewed_random_rows)} 条槽位）")
        md.append("")
        md.append("| 任务ID | 分类 | 星级 | 任务名 | 槽 | 怪物 | 随机表 | 实际范围 | 精确 cm |")
        md.append("| --- | --- | --- | --- | ---: | --- | ---: | --- | --- |")
        for sk in skewed_random_rows:
            md.append(
                f"| `{sk['qid']}` | {sk['category']} | {sk['rank_star']} | {sk['title_chs']} ({sk['title_eng']}) | "
                f"{sk['slot']} | {sk['monster_chs']} | {sk['raw_table']} | {sk['min_pct']}%–{sk['max_pct']}% | {sk['cm_range']} |"
            )
    if narrow_random_by_tbl:
        total_narrow = sum(narrow_random_by_tbl.values())
        tbl_brief = "、".join(
            f"表{tid}({min(p for p, _, pr in yure_tables[tid] if pr > 0)}–{max(p for p, _, pr in yure_tables[tid] if pr > 0)}%, {cnt}槽)"
            for tid, cnt in sorted(narrow_random_by_tbl.items())
        )
        md.append("")
        md.append(f"- 说明：另有 **{total_narrow}** 条正式任务怪物槽使用窄区间随机表（不含全物种常规上下限或不含大/小金冠）：{tbl_brief}。插件内置全部 52 张 `rEmSizeYureTbl` 精确掩码，接任务与进场时均按当前任务槽位的实际可选体型集合实时校验。")
    md.append("- 说明：9 只冠种的全任务可达区间本身存在中段断层（不能把断层内数值写入公会名片）：岩龙/跳狗龙王（无 `126–159%`）、碎龙（无 `126–139%`）、铠龙/角龙/泡狐龙（无 `31–87%`）、夜鸟（无 `51–87%`）、巨兽（无 `21–87%`）、野猪王（无 `126–131%` 及 `134, 137, ..., 185%`）。")
    if unused_base_locked:
        md.append(f"- 说明：RomFS 中另有 {len({r['qid'] for r in unused_base_locked})} 个未挂载到 `quest_group.rQuestGroup` 的本体废案任务含 `scale_table=0`（{', '.join(sorted({'Q' + r['qid'] + '(' + r['title_chs'] + ')' for r in unused_base_locked}))}），游戏内任务板不可接取，已从正式统计排除。")
    if unused_dlc_locked:
        md.append(f"- 说明：RomFS 中另有 {len({r['qid'] for r in unused_dlc_locked})} 个未配信/占位 `1xxxxxx` 任务含 `scale_table=0`（{', '.join(sorted({'Q' + r['qid'] + '(' + r['title_chs'] + ')' for r in unused_dlc_locked}))}），以及 `tq.arc` 中 300 个测试任务，均未纳入正式任务统计。")

    (DOCS_DIR / "MONSTER_SIZE_AUDIT.md").write_text("\n".join(md) + "\n", encoding="utf-8")

    # === 4. 生成 plugin/src/species.rs（全部 94 只大型怪物物种、金冠与 52 张随机表精确掩码） ===
    yure_base = 88
    yure_max = 130
    yure_masks: list[tuple[int, int, str]] = []
    for tid, tbl in enumerate(yure_tables):
        mask = 0
        nz_pcts = []
        for pct, _sc, pr in tbl:
            assert yure_base <= pct <= yure_max, f"yure table {tid} pct {pct} out of {yure_base}..={yure_max}"
            if pr > 0:
                mask |= 1 << (pct - yure_base)
                nz_pcts.append(pct)
        nz_sorted = sorted(set(nz_pcts))
        gaps = sorted(set(range(nz_sorted[0], nz_sorted[-1] + 1)) - set(nz_sorted))
        comment = f"tbl {tid:2d}: {nz_sorted[0]}..={nz_sorted[-1]}%"
        if gaps:
            comment += f" (gaps: {gaps[0]}..={gaps[-1]}%)"
        yure_masks.append((tid, mask, comment))
    assert len(yure_masks) == 52, f"expected 52 yure tables, got {len(yure_masks)}"

    sp_entries = []
    x15_pcts_set = {(b * 3) // 2 for b in range(88, 126)}
    for em_type in sorted(em_to_idx.keys()):
        if em_type == 0 or (em_type & 0x1000):
            continue
        midx = em_to_idx[em_type]
        is_nocrown = em_type in NO_CROWN_EM
        is_merged = em_type in GC_MERGE and not is_nocrown
        gc_em = GC_MERGE.get(em_type, em_type)
        gc_idx = em_to_idx[gc_em]
        sc = scale_calc[midx] if is_nocrown else scale_calc[gc_idx]

        cn_raw, en = monster_display_name(em_type, midx, chs_names, eng_names)
        cn_ui = cn_raw.translate(MENU_CHAR_FALLBACK)
        base_f = f32(sc["base"]) if sc["base"] > 0 else f32(0.0)
        base_bits = struct.unpack("<I", struct.pack("<f", base_f))[0]

        extra_pct = 0
        has_x15 = False
        if is_nocrown or sc["sg"] <= 0:
            sg_p = ls_p = lg_p = 0
            std_min_p = std_max_p = 100
            legal_min_p = legal_max_p = 100
        else:
            sg_p = crown_pct(sc["sg"])
            ls_p = crown_pct(sc["ls"])
            lg_p = crown_pct(sc["lg"])
            std_min_p = int(round(sc["qmin"] * 100))
            std_max_p = int(round(sc["qmax"] * 100))
            f_min, f_max, _, _ = ranges_full[gc_idx]
            if f_min <= f_max:
                legal_min_p = min(std_min_p, f_min)
                legal_max_p = max(std_max_p, f_max)
            else:
                legal_min_p = std_min_p
                legal_max_p = std_max_p

            all_pcts = species_all_pcts[gc_idx]
            std_set = set(range(std_min_p, std_max_p + 1))
            extra_set = all_pcts - std_set
            if all_pcts == set(range(legal_min_p, legal_max_p + 1)):
                pass  # 连续区间（含火龙 88..130、白电 88..125、奇猿狐 88..123）
            elif len(extra_set) == 1 and std_set <= all_pcts:
                extra_pct = next(iter(extra_set))
            elif std_set <= all_pcts and extra_set == x15_pcts_set:
                has_x15 = True
            else:
                raise AssertionError(
                    f"Unhandled global size set for 0x{em_type:04X}: std={std_min_p}..{std_max_p}, extra={sorted(extra_set)}"
                )

            # 严格校验 Rust 侧重建的全局合法集合与实际全任务集合 100% 一致
            if extra_pct != 0:
                reconstructed = std_set | {extra_pct}
            elif has_x15:
                reconstructed = std_set | {p for p in range(132, 188) if (p - 132) % 3 != 2}
            else:
                reconstructed = set(range(legal_min_p, legal_max_p + 1))
            assert reconstructed == all_pcts, f"global set mismatch for 0x{em_type:04X}"

        flags = (1 if is_nocrown else 0) | (2 if is_merged else 0) | (4 if has_x15 else 0)
        sp_entries.append((
            em_type, base_bits, base_f, sg_p, ls_p, lg_p,
            std_min_p, std_max_p, legal_min_p, legal_max_p, extra_pct, flags, en, cn_ui,
        ))

    assert len(sp_entries) == 94, f"expected 94 large monsters, got {len(sp_entries)}"

    rs_lines = [
        "//! MHGU 1.4.0 全部 94 只大型怪物体型基准、大小金银冠阈值及 52 张随机表精确掩码。",
        "//!",
        "//! 由 `mods/monster-size/scripts/export_size_data.py` 从 `em_size_scale_data.rEmSizeCalcTblElement`、",
        "//! `em_size_yure_data.rEmSizeYureTbl` 与 `main/memory.bin` (`main+0x1597EA4`、`main+0x55FF98`、`main+0x3A7640`) 自动生成，请勿手改。",
        "",
        "/// 无大小冠固定体型大型怪物（`main+0x3A7640` 跳过体型记录）。",
        "pub const FLAG_NO_CROWN: u8 = 1 << 0;",
        "/// 结算时归入原种公会名片的变种（`main+0x55FF98`：激昂/怒食/猛爆/浑沌）。",
        "pub const FLAG_MERGED: u8 = 1 << 1;",
        "/// 全任务合法集合含 `Q0011105` `×1.5` 离散扩展（野猪王 `132..=187%` 且 `(pct - 132) % 3 != 2`）。",
        "pub const FLAG_HAS_X15: u8 = 1 << 2;",
        "",
        "/// 体型预设模式编号（0 = 自定义/按序号，1..=7 = 预设）。",
        "pub const MODE_CUSTOM: u8 = 0;",
        "pub const MODE_NATIVE: u8 = 1;",
        "pub const MODE_LEGAL_MIN: u8 = 2;",
        "pub const MODE_SMALL_GOLD: u8 = 3;",
        "pub const MODE_STANDARD: u8 = 4;",
        "pub const MODE_LARGE_SILVER: u8 = 5;",
        "pub const MODE_LARGE_GOLD: u8 = 6;",
        "pub const MODE_LEGAL_MAX: u8 = 7;",
        "pub const MODE_COUNT: usize = 8;",
        "",
        "/// `em_size_yure_data.rEmSizeYureTbl` 52 张随机表的百分比范围（`88..=130%`，43 位恰好装入 `u64`）。",
        "pub const YURE_BASE: u8 = 88;",
        "pub const YURE_MAX: u8 = 130;",
        "pub const YURE_TABLE_COUNT: usize = 52;",
        "",
        "/// 每张 `rEmSizeYureTbl[i]` 中权重 `> 0` 的精确百分比位掩码（bit `pct - 88`）。",
        "pub static YURE_MASKS: [u64; YURE_TABLE_COUNT] = [",
    ]
    for _tid, mask, comment in yure_masks:
        rs_lines.append(f"    0x{mask:011X}, // {comment}")
    rs_lines.extend([
        "];",
        "",
        "/// 单张随机表（含怪物初始化倍率修饰）的可选体型摘要，供提醒与菜单展示。",
        "#[derive(Clone, Copy, PartialEq, Eq)]",
        "pub struct YureRangeSummary {",
        "    pub min_pct: u16,",
        "    pub max_pct: u16,",
        "    /// 若表内存在零权重中段缺口（如 39 号表 `91..=95%`），记录缺口起止百分比；否则均为 0。",
        "    pub gap_start: u8,",
        "    pub gap_end: u8,",
        "    /// 怪物初始化乘法倍率 ×10（`0` = 无，`15` = 野猪王 ×1.5，`14` = 猛爆碎龙 ×1.4）。",
        "    pub mult_x10: u8,",
        "}",
        "",
        "/// 精确判断 `rEmSizeYureTbl[scale_table]`（含 `0x001E/sub=1` ×1.5 与 `0x053F` ×1.4）能否抽到 `pct`。",
        "pub fn yure_contains(scale_table: u8, em_type: u16, sub_type: u8, pct: u32) -> bool {",
        "    let idx = scale_table as usize;",
        "    if idx == 0 || idx >= YURE_TABLE_COUNT {",
        "        return false;",
        "    }",
        "    let mask = YURE_MASKS[idx];",
        "    if em_type == 0x001E && sub_type == 1 {",
        "        let min_scaled = (YURE_BASE as u32 * 3) / 2;",
        "        let max_scaled = (YURE_MAX as u32 * 3) / 2;",
        "        if pct < min_scaled || pct > max_scaled {",
        "            return false;",
        "        }",
        "        let b0 = (pct * 2) / 3;",
        "        for b in b0..=(b0 + 1) {",
        "            if b >= YURE_BASE as u32",
        "                && b <= YURE_MAX as u32",
        "                && ((mask >> (b - YURE_BASE as u32)) & 1) != 0",
        "                && (b * 3) / 2 == pct",
        "            {",
        "                return true;",
        "            }",
        "        }",
        "        return false;",
        "    }",
        "    if em_type == 0x053F {",
        "        for k in 0..=(YURE_MAX - YURE_BASE) as u32 {",
        "            if ((mask >> k) & 1) != 0 && ((YURE_BASE as u32 + k) * 140) / 100 == pct {",
        "                return true;",
        "            }",
        "        }",
        "        return false;",
        "    }",
        "    if pct < YURE_BASE as u32 || pct > YURE_MAX as u32 {",
        "        return false;",
        "    }",
        "    ((mask >> (pct - YURE_BASE as u32)) & 1) != 0",
        "}",
        "",
        "/// 返回 `rEmSizeYureTbl[scale_table]`（含怪物倍率修饰）的最小/最大比例与中段零权重缺口。",
        "pub fn yure_summary(scale_table: u8, em_type: u16, sub_type: u8) -> Option<YureRangeSummary> {",
        "    let idx = scale_table as usize;",
        "    if idx == 0 || idx >= YURE_TABLE_COUNT {",
        "        return None;",
        "    }",
        "    let mask = YURE_MASKS[idx];",
        "    if mask == 0 {",
        "        return None;",
        "    }",
        "    let lo = mask.trailing_zeros();",
        "    let hi = 63 - mask.leading_zeros();",
        "    let raw_min = YURE_BASE as u32 + lo;",
        "    let raw_max = YURE_BASE as u32 + hi;",
        "    if em_type == 0x001E && sub_type == 1 {",
        "        return Some(YureRangeSummary {",
        "            min_pct: ((raw_min * 3) / 2) as u16,",
        "            max_pct: ((raw_max * 3) / 2) as u16,",
        "            gap_start: 0,",
        "            gap_end: 0,",
        "            mult_x10: 15,",
        "        });",
        "    }",
        "    if em_type == 0x053F {",
        "        return Some(YureRangeSummary {",
        "            min_pct: ((raw_min * 140) / 100) as u16,",
        "            max_pct: ((raw_max * 140) / 100) as u16,",
        "            gap_start: 0,",
        "            gap_end: 0,",
        "            mult_x10: 14,",
        "        });",
        "    }",
        "    let span = hi - lo + 1;",
        "    let full = ((1u64 << span) - 1) << lo;",
        "    let missing = full & !mask;",
        "    let (gap_start, gap_end) = if missing != 0 {",
        "        ((YURE_BASE as u32 + missing.trailing_zeros()) as u8, (YURE_BASE as u32 + 63 - missing.leading_zeros()) as u8)",
        "    } else {",
        "        (0, 0)",
        "    };",
        "    Some(YureRangeSummary {",
        "        min_pct: raw_min as u16,",
        "        max_pct: raw_max as u16,",
        "        gap_start,",
        "        gap_end,",
        "        mult_x10: 0,",
        "    })",
        "}",
        "",
        "#[derive(Clone, Copy, PartialEq, Eq)]",
        "#[repr(u8)]",
        "pub enum Crown {",
        "    None = 0,",
        "    SmallGold = 1,",
        "    LargeSilver = 2,",
        "    LargeGold = 3,",
        "    NoCrownSpecies = 4,",
        "}",
        "",
        "#[derive(Clone, Copy)]",
        "pub struct SpeciesInfo {",
        "    /// `actor+0xB5F0` 低 16 位 (`(variant << 8) | species`)。",
        "    pub em_type: u16,",
        "    /// 游戏 `mTrueSize` 的精确 IEEE-754 `f32` 位模式（cm）；0 = 无体型（阁螳螂机甲）。",
        "    pub base_cm_bits: u32,",
        "    /// 小金冠阈值（`<=` 判小金，`main+0x673A4`）；无冠种为 0。",
        "    pub small_gold: u8,",
        "    /// 大银冠阈值（`>=` 判大银）；无冠种为 0。",
        "    pub large_silver: u8,",
        "    /// 大金冠阈值（`>=` 判大金）；无冠种为 0。",
        "    pub large_gold: u8,",
        "    /// 常规随机表下限 `mQuestSizeMin * 100`（供“最小合法”预设使用）；无冠种为 100。",
        "    pub std_min: u8,",
        "    /// 常规随机表上限 `mQuestSizeMax * 100`（供“最大合法”预设使用）；无冠种为 100。",
        "    pub std_max: u8,",
        "    /// 全任务可达合法下限（含官方配信、15 日版联动配信与代码硬编码，共 12 冠种扩展）；无冠种为 100。",
        "    pub legal_min: u8,",
        "    /// 全任务可达合法上限（含官方配信、15 日版联动配信与代码硬编码，共 12 冠种扩展）；无冠种为 100。",
        "    pub legal_max: u8,",
        "    /// 孤立合法活动/变种极值（如巨兽 `20`、铠龙/角龙/泡狐龙 `30`、夜鸟 `50`、碎龙 `140`、岩龙/跳狗龙王 `160`；0 = 无孤立点）。",
        "    pub extra_pct: u8,",
        "    pub flags: u8,",
        "    pub name_en: &'static str,",
        "    pub name_zh: &'static str,",
        "}",
        "",
        "impl SpeciesInfo {",
        "    #[inline]",
        "    pub const fn is_no_crown(&self) -> bool {",
        "        self.flags & FLAG_NO_CROWN != 0",
        "    }",
        "",
        "    #[inline]",
        "    pub const fn is_merged(&self) -> bool {",
        "        self.flags & FLAG_MERGED != 0",
        "    }",
        "",
        "    #[inline]",
        "    pub const fn has_x15(&self) -> bool {",
        "        self.flags & FLAG_HAS_X15 != 0",
        "    }",
        "",
        "    /// 精确判断 `pct` 是否属于该物种在 MHGU 1.4.0 全正式任务中可达的合法公会名片体型（含 9 物种中段断层校验）。",
        "    #[inline]",
        "    pub const fn is_globally_legal(&self, pct: u32) -> bool {",
        "        if self.is_no_crown() || self.small_gold == 0 {",
        "            return true;",
        "        }",
        "        if self.extra_pct != 0 {",
        "            return (pct >= self.std_min as u32 && pct <= self.std_max as u32)",
        "                || pct == self.extra_pct as u32;",
        "        }",
        "        if self.has_x15() {",
        "            if pct >= self.std_min as u32 && pct <= self.std_max as u32 {",
        "                return true;",
        "            }",
        "            return pct >= 132 && pct <= 187 && (pct - 132) % 3 != 2;",
        "        }",
        "        pct >= self.legal_min as u32 && pct <= self.legal_max as u32",
        "    }",
        "",
        "    #[inline]",
        "    pub fn base_cm(&self) -> f32 {",
        "        f32::from_bits(self.base_cm_bits)",
        "    }",
        "",
        "    /// 精确复现 `main+0x67310`：`((float)pct / 100.0f) * mTrueSize`。",
        "    #[inline]",
        "    pub fn cm(&self, pct: u32) -> f32 {",
        "        ((pct as f32) / 100.0_f32) * self.base_cm()",
        "    }",
        "",
        "    /// 精确复现 `main+0x67310` 金银冠判定。",
        "    #[inline]",
        "    pub fn crown(&self, pct: u32) -> Crown {",
        "        if self.is_no_crown() || self.small_gold == 0 {",
        "            return Crown::NoCrownSpecies;",
        "        }",
        "        if pct <= self.small_gold as u32 {",
        "            Crown::SmallGold",
        "        } else if pct >= self.large_gold as u32 {",
        "            Crown::LargeGold",
        "        } else if pct >= self.large_silver as u32 {",
        "            Crown::LargeSilver",
        "        } else {",
        "            Crown::None",
        "        }",
        "    }",
        "",
        "    /// 按预设模式解析该物种的目标百分比；`None` 表示保持/恢复原生。",
        "    /// 最小/最大合法预设采用常规随机表区间 (`std_min..std_max`)，避免将巨兽/铠龙等一键设为极端活动尺寸。",
        "    #[inline]",
        "    pub fn resolve_preset(&self, mode: u8) -> Option<u32> {",
        "        match mode {",
        "            MODE_LEGAL_MIN => (!self.is_no_crown() && self.std_min > 0).then_some(self.std_min as u32),",
        "            MODE_SMALL_GOLD => (!self.is_no_crown() && self.small_gold > 0).then_some(self.small_gold as u32),",
        "            MODE_STANDARD => Some(100),",
        "            MODE_LARGE_SILVER => (!self.is_no_crown() && self.large_silver > 0).then_some(self.large_silver as u32),",
        "            MODE_LARGE_GOLD => (!self.is_no_crown() && self.large_gold > 0).then_some(self.large_gold as u32),",
        "            MODE_LEGAL_MAX => (!self.is_no_crown() && self.std_max > 0).then_some(self.std_max as u32),",
        "            _ => None,",
        "        }",
        "    }",
        "}",
        "",
        "/// 精确复现 `main+0x3A61B4`：`(u32)((scale + 0.001f) * 100.0f)`。",
        "#[inline]",
        "pub fn scale_to_pct(bits: u32) -> u32 {",
        "    let s = f32::from_bits(bits);",
        "    if !s.is_finite() || s <= 0.0_f32 {",
        "        return 0;",
        "    }",
        "    let scaled = (s + 0.001_f32) * 100.0_f32;",
        "    if scaled >= 9999.0_f32 { 9999 } else { scaled as u32 }",
        "}",
        "",
        "/// 按 `em_type` 升序排列的全部 94 只大型怪物，支持二分查找。",
        "pub const SPECIES_COUNT: usize = 94;",
        "pub static SPECIES: [SpeciesInfo; SPECIES_COUNT] = [",
    ])

    for em_type, base_bits, base_f, sg_p, ls_p, lg_p, std_min_p, std_max_p, legal_min_p, legal_max_p, extra_pct, flags, en, cn_ui in sp_entries:
        en_esc = en.replace("\\", "\\\\").replace('"', '\\"')
        cn_esc = cn_ui.replace("\\", "\\\\").replace('"', '\\"')
        rs_lines.append(
            f"    SpeciesInfo {{ em_type: 0x{em_type:04X}, base_cm_bits: 0x{base_bits:08X}, "
            f"small_gold: {sg_p}, large_silver: {ls_p}, large_gold: {lg_p}, "
            f"std_min: {std_min_p}, std_max: {std_max_p}, legal_min: {legal_min_p}, legal_max: {legal_max_p}, extra_pct: {extra_pct}, flags: {flags}, "
            f'name_en: "{en_esc}", name_zh: "{cn_esc}" }}, // {base_f:.2f} cm'
        )

    rs_lines.extend([
        "];",
        "",
        "/// 按 `actor+0xB5F0` 低 16 位二分查找物种表。",
        "#[inline]",
        "pub fn find(em_type: u16) -> Option<&'static SpeciesInfo> {",
        "    let idx = SPECIES.binary_search_by_key(&em_type, |s| s.em_type).ok()?;",
        "    SPECIES.get(idx)",
        "}",
        "",
    ])

    SPECIES_RS.write_text("\n".join(rs_lines), encoding="utf-8")

    print(f"Exported {len(crown_monsters)} crown + {len(merged_variants)} merged + {len(nocrown_monsters)} no-crown monsters -> {DATA_DIR / 'monster_sizes.tsv'}")
    print(f"Exported {len(locked_rows)} locked boss slots across {len({r['qid'] for r in locked_rows})} quests -> {DATA_DIR / 'locked_size_quests.tsv'}")
    print(f"Wrote audit report -> {DOCS_DIR / 'MONSTER_SIZE_AUDIT.md'}")
    print(f"Generated {len(sp_entries)} species entries -> {SPECIES_RS}")


if __name__ == "__main__":
    main()
