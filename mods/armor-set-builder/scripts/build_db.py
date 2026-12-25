#!/usr/bin/env python3
"""从解包后的 MHGU 1.4.0 原生数据表离线生成配装插件二进制数据库 `db.bin`。

输出路径:
  mods/armor-set-builder/release/Armor-Set-Builder/romfs/nativeNX/armor_set_builder/db.bin

二进制格式 `ASB1` (小端序, 所有结构体固定步长、自然对齐):
  Header (64 B):
    +0x00  magic[4]            = b"ASB1"
    +0x04  version: u32        = 1
    +0x08  crc32: u32          (载荷 [0x40..] 的 IEEE CRC32)
    +0x0C  total_size: u32
    +0x10  skill_tree_cnt: u16, skill_act_cnt: u16
    +0x14  armor_cnt: u16,      deco_cnt: u16
    +0x18  amulet_skill_cnt: u16, amulet_type_cnt: u16
    +0x1C  str_pool_size: u32
    +0x20  off_skill_trees: u32
    +0x24  off_skill_acts: u32
    +0x28  off_armors: u32
    +0x2C  off_decos: u32
    +0x30  off_amulet_skills: u32
    +0x34  off_amulet_slots: u32  (4 * 21 * 4 = 336 B, 固定)
    +0x38  off_amulet_names: u32  (11 * 8 B: chs_off, eng_off)
    +0x3C  off_str_pool: u32

  各记录结构 (全部小端序):
    SkillTree (28 B):
      id: u8, category: u8, deviant_flag: u8, _pad: u8
      thresholds: [u16; 7]   (-20, -15, -10, +10, +15, +20, +25)
      _pad2: u16
      name_chs_off: u32, name_eng_off: u32

    SkillAct (16 B):
      skill_id: u16, tree_id: u8, req_pts: i8
      category: u8, is_negative: u8, _pad: u16
      name_chs_off: u32, name_eng_off: u32

    ArmorPiece (36 B):
      series_id: u16, max_def: u16
      part: u8 (0..4), slots: u8 (0..3), flags: u8, max_level_0based: u8
      rarity: u8, skill_count: u8, res: [i8; 5], _pad: u8
      skill_ids: [u8; 5], skill_pts: [i8; 5], _pad2: u16
      name_chs_off: u32, name_eng_off: u32
      flags 位定义:
        bit0=male_ok, bit1=female_ok, bit2=blade_ok, bit3=gunner_ok,
        bit4=torso_up, bit5=is_neset, bit6=is_deviant, bit7=reserved

    Deco (16 B):
      item_id: u16, slots: u8, skill1_id: u8
      skill1_pts: i8, skill2_id: u8, skill2_pts: i8, _pad: u8
      name_chs_off: u32, name_eng_off: u32

    AmuletSkillEntry (4 B):
      skill_id: u8, table_idx: u8 (0..7), min_pts: i8, max_pts: i8

    AmuletSlots (336 B):
      4 tiers * 21 rows * 4 slot_weights (u8), 与 amuletSlotData00..03 逐字节一致

    AmuletName (8 B) * 11:
      name_chs_off: u32, name_eng_off: u32
"""
from __future__ import annotations

import struct
import sys
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
COMMON = ROOT / "common"
if str(COMMON) not in sys.path:
    sys.path.insert(0, str(COMMON))

from mhgu.paths import ASSETS  # noqa: E402

MOD_DIR = Path(__file__).resolve().parents[1]
OUT_DB = (
    MOD_DIR
    / "release"
    / "Armor-Set-Builder"
    / "romfs"
    / "nativeNX"
    / "armor_set_builder"
    / "db.bin"
)

TBL = ASSETS / "table"
CHS = ASSETS / "chS" / "table"
ENG = ASSETS / "eng" / "table"

DECO_ITEM_ID_BASE = 2638
SKILL_TORSO_UP = 203
SKILL_SECRET_ARTS = 204
SKILL_TALISMAN_BOOST = 205

# 8 个技能属性分类 (0..7):
# 0 攻击/会心, 1 剑士/斩味, 2 远程/弹瓶, 3 属性/异常,
# 4 防御/生存, 5 抗性/保护, 6 辅助/采集, 7 二名/特殊
CATEGORY_NAMES = (
    ("攻击会心", "Offense & Crit"),
    ("剑士斩味", "Blademaster"),
    ("远程弹瓶", "Gunner"),
    ("属性异常", "Elem & Status"),
    ("防御生存", "Def & Stamina"),
    ("抗性保护", "Resistances"),
    ("辅助采集", "Utility"),
    ("二名特殊", "Deviant & Spec"),
)


def classify_skill_tree(tid: int) -> int:
    if tid in (18, 70, 71, 72, 75, 76, 107, 184, 190, 194, 196) or (93 <= tid <= 101):
        return 0
    if (34 <= tid <= 44) or tid == 77 or (85 <= tid <= 92) or tid in (180, 181, 187, 192, 195):
        return 1
    if (45 <= tid <= 69) or tid == 188:
        return 2
    if (27 <= tid <= 33) or tid in (73, 74, 197):
        return 3
    if (19 <= tid <= 26) or (78 <= tid <= 84) or tid in (102, 115, 116, 117, 118, 185, 191, 193):
        return 4
    if (1 <= tid <= 17) or tid in (189, 200, 201, 202):
        return 5
    if (144 <= tid <= 179) or tid in (203, 204, 205):
        return 7
    return 6


def read_gmd(path: Path) -> list[str]:
    b = path.read_bytes()
    _label_cnt, sec_cnt, _label_sz, sec_sz = struct.unpack_from("<4I", b, 20)
    sec_off = len(b) - sec_sz
    parts = b[sec_off:].split(b"\x00")
    return [s.decode("utf-8", errors="replace") for s in parts[:sec_cnt]]


class StringPool:
    def __init__(self) -> None:
        self._buf = bytearray(b"\x00")
        self._map: dict[str, int] = {"": 0}

    def add(self, text: str) -> int:
        # 规范化 MHGU 原生文本中的半角中点 U+FF65 -> 全角中点 U+30FB (兼容 Noto Sans SC 子集字库)
        text = text.replace("\uff65", "\u30fb")
        if text in self._map:
            return self._map[text]
        off = len(self._buf)
        self._buf.extend(text.encode("utf-8"))
        self._buf.append(0)
        self._map[text] = off
        return off

    def bytes(self) -> bytes:
        return bytes(self._buf)


def is_dummy_name(cn: str, en: str) -> bool:
    en_u = en.strip().upper()
    cn_s = cn.strip()
    if not cn_s or not en_u:
        return True
    if cn_s in ("无装备", "无", "无技能", "---", "ダミー") or en_u in ("(NONE)", "NONE", "---", "DUMMY"):
        return True
    if "DUMMY" in en_u or "ダミー" in cn_s or "虚设" in cn_s:
        return True
    return False


def build_database() -> tuple[bytes, dict[str, int]]:
    st_chs = read_gmd(CHS / "skillTypeData_chS.rGUIMessage")
    st_eng = read_gmd(ENG / "skillTypeData_eng.rGUIMessage")
    sd_chs = read_gmd(CHS / "skillData_chS.rGUIMessage")
    sd_eng = read_gmd(ENG / "skillData_eng.rGUIMessage")
    arm_chs = read_gmd(CHS / "armorSeriesData_chS.rGUIMessage")
    arm_eng = read_gmd(ENG / "armorSeriesData_eng.rGUIMessage")
    item_chs = read_gmd(CHS / "itemData_chS.rGUIMessage")
    item_eng = read_gmd(ENG / "itemData_eng.rGUIMessage")
    amu_chs = read_gmd(CHS / "amuletData_chS.rGUIMessage")
    amu_eng = read_gmd(ENG / "amuletData_eng.rGUIMessage")

    pool = StringPool()

    # 1. Skill trees (206) & Activated skills (derived cleanly from skillTypeData thresholds)
    st_raw = (TBL / "skillTypeData.rSkillTypeData").read_bytes()
    st_cnt = struct.unpack_from("<I", st_raw, 4)[0]
    assert st_cnt == 206, f"unexpected skillTypeData count {st_cnt}"

    thresh_pts = (-20, -15, -10, 10, 15, 20, 25)
    skill_trees_buf = bytearray()
    skill_acts: list[tuple[int, int, int, int, int, str, str]] = []
    seen_act_ids: set[int] = set()

    for tid in range(st_cnt):
        rec = st_raw[8 + tid * 19 : 8 + (tid + 1) * 19]
        rec_id = struct.unpack_from("<I", rec, 0)[0]
        assert rec_id == tid
        dflag = rec[4]
        ths = struct.unpack_from("<7H", rec, 5)
        cat = classify_skill_tree(tid)
        cn = st_chs[tid * 2] if tid * 2 < len(st_chs) else ""
        en = st_eng[tid * 2] if tid * 2 < len(st_eng) else ""
        skill_trees_buf.extend(
            struct.pack(
                "<BBBB7HHII",
                tid,
                cat,
                dflag,
                0,
                *ths,
                0,
                pool.add(cn),
                pool.add(en),
            )
        )
        if tid == 0 or tid == SKILL_TORSO_UP:
            continue
        # Positive thresholds in ascending order: +10, +15, +20, +25
        for k in (3, 4, 5, 6):
            sid = ths[k]
            if sid != 0 and sid not in seen_act_ids:
                seen_act_ids.add(sid)
                scn = sd_chs[sid * 2]
                sen = sd_eng[sid * 2]
                skill_acts.append((sid, tid, thresh_pts[k], cat, 0, scn, sen))
        # Negative thresholds in descending magnitude order: -10, -15, -20
        for k in (2, 1, 0):
            sid = ths[k]
            if sid != 0 and sid not in seen_act_ids:
                seen_act_ids.add(sid)
                scn = sd_chs[sid * 2]
                sen = sd_eng[sid * 2]
                skill_acts.append((sid, tid, thresh_pts[k], cat, 1, scn, sen))

    # Keep positive acts grouped nicely by (is_negative, category, tree_id, req_pts)
    skill_acts.sort(key=lambda x: (x[4], x[3], x[1], abs(x[2])))
    skill_acts_buf = bytearray()
    for sid, tid, req, cat, is_neg, scn, sen in skill_acts:
        skill_acts_buf.extend(
            struct.pack(
                "<HBbBBHII",
                sid,
                tid,
                req,
                cat,
                is_neg,
                0,
                pool.add(scn),
                pool.add(sen),
            )
        )

    # 2. Armor pieces (all valid MHGU 1.4.0 pieces, precomputed max_level & max_def)
    ab_raw = (TBL / "armorBuildData.rArmorBuildData").read_bytes()
    ab_cnt = struct.unpack_from("<I", ab_raw, 4)[0]
    builds = [list(ab_raw[8 + i * 20 : 8 + (i + 1) * 20]) for i in range(ab_cnt)]

    as_raw = (TBL / "armorSeriesData.rArmorSeriesData").read_bytes()
    as_cnt = struct.unpack_from("<I", as_raw, 4)[0]
    assert as_cnt == 1287, f"unexpected armorSeriesData count {as_cnt}"

    armors_buf = bytearray()
    armor_cnt = 0
    for sid in range(1, as_cnt):
        rec = as_raw[8 + sid * 127 : 8 + (sid + 1) * 127]
        has_parts = rec[6:11]
        male_ok = 1 if rec[0x0D] else 0
        female_ok = 1 if rec[0x0E] else 0
        blade_ok = 1 if rec[0x0F] else 0
        gunner_ok = 1 if rec[0x10] else 0
        if (male_ok == 0 and female_ok == 0) or (blade_ok == 0 and gunner_ok == 0):
            continue
        res = struct.unpack_from("<5b", rec, 0x17)
        rarity = rec[0x67]
        lv_pre = rec[0x68]
        lv_lb = rec[0x69]
        base_def = rec[0x6A]
        build_id = rec[0x6B]
        assert build_id < ab_cnt, f"series {sid} bad build_id {build_id}"
        max_lv_1based = lv_pre + lv_lb
        build_nz = sum(1 for x in builds[build_id] if x > 0)
        assert max_lv_1based == build_nz + 1, f"series {sid} level mismatch"
        max_lv_0based = max_lv_1based - 1
        max_def = base_def + sum(builds[build_id])
        slots_arr = rec[0x6C:0x71]
        is_deviant = 1 if rarity == 10 else 0

        for part in range(5):
            if not has_parts[part]:
                continue
            cn = arm_chs[sid * 10 + part]
            en = arm_eng[sid * 10 + part]
            if is_dummy_name(cn, en):
                continue
            slots = slots_arr[part]
            assert 0 <= slots <= 3
            sids = [0, 0, 0, 0, 0]
            spts = [0, 0, 0, 0, 0]
            scnt = 0
            torso_up = 0
            is_neset = 0
            for s in range(5):
                sk_id, sk_pt = struct.unpack_from("<Hb", rec, 0x1C + part * 15 + s * 3)
                if sk_id == SKILL_TORSO_UP:
                    torso_up = 1
                elif sk_id != 0 and sk_pt != 0:
                    assert sk_id < st_cnt
                    if sk_id in (SKILL_SECRET_ARTS, SKILL_TALISMAN_BOOST):
                        is_neset = 1
                    sids[scnt] = sk_id
                    spts[scnt] = sk_pt
                    scnt += 1
            flags = (
                (male_ok << 0)
                | (female_ok << 1)
                | (blade_ok << 2)
                | (gunner_ok << 3)
                | (torso_up << 4)
                | (is_neset << 5)
                | (is_deviant << 6)
            )
            armors_buf.extend(
                struct.pack(
                    "<HHBBBBBB5bB5B5bHII",
                    sid,
                    max_def,
                    part,
                    slots,
                    flags,
                    max_lv_0based,
                    rarity,
                    scnt,
                    *res,
                    0,
                    *sids,
                    *spts,
                    0,
                    pool.add(cn),
                    pool.add(en),
                )
            )
            armor_cnt += 1

    # 3. Decorations (242 craftable/valid decos)
    deco_raw = (TBL / "decoData.rDecoData").read_bytes()
    deco_total = struct.unpack_from("<I", deco_raw, 4)[0]
    dc_raw = (TBL / "decoCreate.rDecoCreateData").read_bytes()
    dc_cnt = struct.unpack_from("<I", dc_raw, 4)[0]
    dc_stride = (len(dc_raw) - 8) // dc_cnt
    craftable_decos = {struct.unpack_from("<H", dc_raw, 8 + i * dc_stride)[0] for i in range(dc_cnt)}

    decos_buf = bytearray()
    deco_cnt = 0
    for i in range(deco_total):
        item_id = DECO_ITEM_ID_BASE + i
        slots, s1, p1, s2, p2 = struct.unpack_from("<BBbBb", deco_raw, 8 + i * 5)
        if item_id not in craftable_decos or slots == 0 or s1 == 0 or p1 == 0:
            continue
        cn = item_chs[item_id * 2]
        en = item_eng[item_id * 2]
        if is_dummy_name(cn, en):
            continue
        decos_buf.extend(
            struct.pack(
                "<HBBbBbBII",
                item_id,
                slots,
                s1,
                p1,
                s2,
                p2,
                0,
                pool.add(cn),
                pool.add(en),
            )
        )
        deco_cnt += 1

    # 4. Amulet legal rules (amuletSkillData00..07 + amuletSlotData00..03 + amulet names)
    amulet_skills_buf = bytearray()
    amulet_skill_cnt = 0
    for t_idx in range(8):
        raw = (TBL / f"amuletSkillData0{t_idx}.rAmuletSkillData").read_bytes()
        cnt = struct.unpack_from("<I", raw, 4)[0]
        for j in range(cnt):
            sk_id, mn, mx = struct.unpack_from("<Hbb", raw, 8 + j * 4)
            assert sk_id < st_cnt
            amulet_skills_buf.extend(struct.pack("<BBbb", sk_id, t_idx, mn, mx))
            amulet_skill_cnt += 1

    amulet_slots_buf = bytearray()
    for tier in range(4):
        raw = (TBL / f"amuletSlotData0{tier}.rAmuletSlotData").read_bytes()
        cnt = struct.unpack_from("<I", raw, 4)[0]
        assert cnt == 21
        amulet_slots_buf.extend(raw[8 : 8 + 21 * 4])
    assert len(amulet_slots_buf) == 336

    amulet_names_buf = bytearray()
    amulet_type_cnt = 11
    for i in range(amulet_type_cnt):
        amulet_names_buf.extend(struct.pack("<II", pool.add(amu_chs[i * 2]), pool.add(amu_eng[i * 2])))

    # Assemble binary with 4-byte aligned sections
    def pad4(b: bytearray) -> None:
        while len(b) % 4 != 0:
            b.append(0)

    payload = bytearray()
    base = 0x40
    off_skill_trees = base + len(payload)
    payload.extend(skill_trees_buf)
    pad4(payload)

    off_skill_acts = base + len(payload)
    payload.extend(skill_acts_buf)
    pad4(payload)

    off_armors = base + len(payload)
    payload.extend(armors_buf)
    pad4(payload)

    off_decos = base + len(payload)
    payload.extend(decos_buf)
    pad4(payload)

    off_amulet_skills = base + len(payload)
    payload.extend(amulet_skills_buf)
    pad4(payload)

    off_amulet_slots = base + len(payload)
    payload.extend(amulet_slots_buf)
    pad4(payload)

    off_amulet_names = base + len(payload)
    payload.extend(amulet_names_buf)
    pad4(payload)

    str_bytes = pool.bytes()
    off_str_pool = base + len(payload)
    payload.extend(str_bytes)

    total_size = base + len(payload)
    crc = zlib.crc32(payload) & 0xFFFFFFFF

    header = struct.pack(
        "<4sIIIHHHHHHI8I",
        b"ASB1",
        1,
        crc,
        total_size,
        st_cnt,
        len(skill_acts),
        armor_cnt,
        deco_cnt,
        amulet_skill_cnt,
        amulet_type_cnt,
        len(str_bytes),
        off_skill_trees,
        off_skill_acts,
        off_armors,
        off_decos,
        off_amulet_skills,
        off_amulet_slots,
        off_amulet_names,
        off_str_pool,
    )
    assert len(header) == 0x40
    blob = header + bytes(payload)
    stats = {
        "total_size": total_size,
        "skill_trees": st_cnt,
        "skill_acts": len(skill_acts),
        "armors": armor_cnt,
        "decos": deco_cnt,
        "amulet_skills": amulet_skill_cnt,
        "str_pool": len(str_bytes),
        "crc32": crc,
    }
    return blob, stats


def main() -> None:
    blob, stats = build_database()
    OUT_DB.parent.mkdir(parents=True, exist_ok=True)
    OUT_DB.write_bytes(blob)
    print(f"wrote {OUT_DB.relative_to(ROOT)} ({stats['total_size']:,} bytes, crc32=0x{stats['crc32']:08x})")
    for k, v in stats.items():
        if k not in ("total_size", "crc32"):
            print(f"  {k:16s}: {v}")


if __name__ == "__main__":
    main()
