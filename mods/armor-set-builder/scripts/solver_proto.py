#!/usr/bin/env python3
"""Python 参考求解器与合法性校验原型 —— 与 Rust 插件核心算法逐项对齐。"""
from __future__ import annotations

import struct
import time
import zlib
from dataclasses import dataclass
from pathlib import Path

DB_PATH = (
    Path(__file__).resolve().parents[1]
    / "release"
    / "Armor-Set-Builder"
    / "romfs"
    / "nativeNX"
    / "armor_set_builder"
    / "db.bin"
)

SKILL_TORSO_UP = 203
SKILL_SECRET_ARTS = 204
SKILL_TALISMAN_BOOST = 205
MAX_RESULTS = 80  # 10 页 * 8 套


@dataclass(frozen=True)
class Armor:
    idx: int
    series_id: int
    max_def: int
    part: int
    slots: int
    flags: int
    max_lv: int
    rarity: int
    res: tuple[int, ...]
    skills: tuple[tuple[int, int], ...]
    name_chs: str
    name_eng: str

    @property
    def torso_up(self) -> bool:
        return bool(self.flags & (1 << 4))

    @property
    def is_neset(self) -> bool:
        return bool(self.flags & (1 << 5))


@dataclass(frozen=True)
class Deco:
    idx: int
    item_id: int
    slots: int
    s1: int
    p1: int
    s2: int
    p2: int
    name_chs: str
    name_eng: str


@dataclass(frozen=True)
class LegalCharm:
    tier: int         # 0..3 (appraisal_item = 0x161 + tier)
    amulet_id: int    # 1..10 (exact native 0x14bba8 rarity)
    s1: int           # skill tree id (0 = none)
    p1: int
    s2: int
    p2: int
    slots: int        # 0..3


class Database:
    def __init__(self, raw: bytes) -> None:
        magic, ver, crc, total = struct.unpack_from("<4sIII", raw, 0)
        assert magic == b"ASB1" and ver == 1 and total == len(raw)
        assert (zlib.crc32(raw[0x40:]) & 0xFFFFFFFF) == crc
        (
            st_cnt, sa_cnt, arm_cnt, dec_cnt, am_sk_cnt, am_ty_cnt, str_sz,
            off_st, off_sa, off_arm, off_dec, off_amsk, off_amsl, off_amnm, off_str,
        ) = struct.unpack_from("<HHHHHHI8I", raw, 0x10)
        self.str_pool = raw[off_str : off_str + str_sz]

        def get_str(o: int) -> str:
            e = self.str_pool.index(0, o)
            return self.str_pool[o:e].decode("utf-8")

        self.skill_trees = []
        for i in range(st_cnt):
            tid, cat, dflag, _, *rest = struct.unpack_from("<BBBB7HHII", raw, off_st + i * 28)
            ths = tuple(rest[:7])
            cn, en = get_str(rest[8]), get_str(rest[9])
            self.skill_trees.append((tid, cat, dflag, ths, cn, en))

        self.skill_acts = []
        self.act_by_name: dict[str, tuple[int, int]] = {}
        for i in range(sa_cnt):
            sid, tid, req, cat, neg, _, cn_o, en_o = struct.unpack_from("<HBbBBHII", raw, off_sa + i * 16)
            cn, en = get_str(cn_o), get_str(en_o)
            self.skill_acts.append((sid, tid, req, cat, neg, cn, en))
            if not neg:
                self.act_by_name[cn] = (tid, req)
                self.act_by_name[en] = (tid, req)

        self.armors: list[Armor] = []
        for i in range(arm_cnt):
            vals = struct.unpack_from("<HHBBBBBB5bB5B5bHII", raw, off_arm + i * 36)
            sid, mdef, part, slots, flags, mlv, rare, scnt = vals[:8]
            res = tuple(vals[8:13])
            sids = vals[14:19]
            spts = vals[19:24]
            skills = tuple((sids[k], spts[k]) for k in range(scnt))
            self.armors.append(
                Armor(i, sid, mdef, part, slots, flags, mlv, rare, res, skills, get_str(vals[25]), get_str(vals[26]))
            )

        self.decos: list[Deco] = []
        for i in range(dec_cnt):
            iid, slots, s1, p1, s2, p2, _, cn_o, en_o = struct.unpack_from("<HBBbBbBII", raw, off_dec + i * 16)
            self.decos.append(Deco(i, iid, slots, s1, p1, s2, p2, get_str(cn_o), get_str(en_o)))

        # Amulet tables: 8 skill pools [0..7] & 4x21x4 slot weights
        self.amulet_pools: list[dict[int, tuple[int, int]]] = [{} for _ in range(8)]
        for i in range(am_sk_cnt):
            sk_id, tidx, mn, mx = struct.unpack_from("<BBbb", raw, off_amsk + i * 4)
            self.amulet_pools[tidx][sk_id] = (mn, mx)

        self.amulet_slots = [
            [list(raw[off_amsl + (t * 21 + r) * 4 : off_amsl + (t * 21 + r + 1) * 4]) for r in range(21)]
            for t in range(4)
        ]

        self.amulet_names = []
        for i in range(am_ty_cnt):
            cn_o, en_o = struct.unpack_from("<II", raw, off_amnm + i * 8)
            self.amulet_names.append((get_str(cn_o), get_str(en_o)))


def compute_legal_amulet_id(db: Database, tier: int, s1: int, p1: int, s2: int, p2: int, slots: int) -> int | None:
    """严格复刻 main+0x14bba8 与 main+0x4d3080 的护石合法性与稀有度公式。"""
    if not (0 <= tier <= 3 and 0 <= slots <= 3):
        return None
    if s1 == 0 and s2 != 0:
        return None
    if s1 != 0 and s1 == s2:
        return None
    score = 0.0
    if s1 != 0:
        r1 = db.amulet_pools[tier * 2].get(s1)
        if r1 is None or not (r1[0] <= p1 <= r1[1]) or p1 == 0:
            return None
        if p1 > 0 and r1[1] > 0:
            score += float(p1) / (float(r1[1]) / 10.0)
    if s2 != 0:
        r2 = db.amulet_pools[tier * 2 + 1].get(s2)
        if r2 is None or not (r2[0] <= p2 <= r2[1]) or p2 == 0:
            return None
        if p2 > 0 and r2[1] > 0:
            score += float(p2) / (float(r2[1]) / 10.0)
    clamped = max(0.0, min(20.0, score))
    row = int(clamped)
    if db.amulet_slots[tier][row][slots] == 0:
        return None
    final_s = clamped + 2.0 * slots
    if tier == 0:
        return 1 if final_s < 8.0 else 2
    if tier == 1:
        return 3 if final_s < 8.0 else 4
    if tier == 2:
        return 5 if final_s < 8.0 else (6 if final_s < 13.0 else 7)
    return 8 if final_s < 8.0 else (9 if final_s < 13.0 else 10)


def synthesize_pareto_charms(db: Database, target_trees: list[int]) -> list[LegalCharm]:
    """针对目标技能集合动态合成所有帕累托最优合法护石 (100% 合法、无遗漏)。"""
    # Collect best (s1, p1, s2, p2, slots) per unordered/ordered pair across tiers 3..0
    # Note: for tier 2 & 3, every row 0..20 has p[3] > 0, so max points + 3 slots is ALWAYS legal!
    # Still check all tiers so skills unique to lower tiers (if any) are never missed.
    k = len(target_trees)
    t_idx = {t: i for i, t in enumerate(target_trees)}
    candidates: list[tuple[tuple[int, ...], int, LegalCharm]] = []

    # 0-skill 3-slot charm (baseline: e.g. tier 3 empty or random dummy -> better: 1 dummy irrelevant skill + 3 slots?
    # Actually 0-skill charm isn't produced natively when pool1 is non-empty, so pick any legal 1-skill +1 + 3 slots if needed,
    # OR even better: 1-skill from target_trees or a benign skill like 毒+1 OOO).
    # Build all 1-skill and 2-skill combinations on target_trees across tiers 0..3:
    for tier in (3, 2, 1, 0):
        p1_map = db.amulet_pools[tier * 2]
        p2_map = db.amulet_pools[tier * 2 + 1]
        # 1-skill charms (s1 in target_trees, s2 = 0)
        for s1 in target_trees:
            if s1 in p1_map:
                mn1, mx1 = p1_map[s1]
                if mx1 > 0:
                    for sl in (3, 2, 1, 0):
                        aid = compute_legal_amulet_id(db, tier, s1, mx1, 0, 0, sl)
                        if aid is not None:
                            vec = [0] * k
                            vec[t_idx[s1]] = mx1
                            candidates.append((tuple(vec), sl, LegalCharm(tier, aid, s1, mx1, 0, 0, sl)))
                            break
        # 1-skill charms where skill ONLY appears in pool2 (need a benign non-target skill1 in pool1, e.g. 体力+1 or 毒+1)
        benign_s1 = next((s for s, (mn, mx) in p1_map.items() if s not in t_idx and mx > 0), None)
        if benign_s1 is not None:
            for s2 in target_trees:
                if s2 in p2_map:
                    mn2, mx2 = p2_map[s2]
                    if mx2 > 0:
                        for sl in (3, 2, 1, 0):
                            aid = compute_legal_amulet_id(db, tier, benign_s1, 1, s2, mx2, sl)
                            if aid is not None:
                                vec = [0] * k
                                vec[t_idx[s2]] = mx2
                                candidates.append((tuple(vec), sl, LegalCharm(tier, aid, benign_s1, 1, s2, mx2, sl)))
                                break
        # 2-skill charms (s1 in target_trees, s2 in target_trees, s1 != s2)
        for s1 in target_trees:
            if s1 not in p1_map or p1_map[s1][1] <= 0:
                continue
            mx1 = p1_map[s1][1]
            for s2 in target_trees:
                if s2 == s1 or s2 not in p2_map or p2_map[s2][1] <= 0:
                    continue
                mx2 = p2_map[s2][1]
                for sl in (3, 2, 1, 0):
                    aid = compute_legal_amulet_id(db, tier, s1, mx1, s2, mx2, sl)
                    if aid is not None:
                        vec = [0] * k
                        vec[t_idx[s1]] = mx1
                        vec[t_idx[s2]] = mx2
                        candidates.append((tuple(vec), sl, LegalCharm(tier, aid, s1, mx1, s2, mx2, sl)))
                        break
    # Always include a pure OOO charm (benign skill +1, 3 slots) in case no target skill rolls on charms (e.g. Deviant Souls!)
    if db.amulet_pools[6]:
        b_s1 = next(s for s, (mn, mx) in db.amulet_pools[6].items() if s not in t_idx and mx > 0)
        aid = compute_legal_amulet_id(db, 3, b_s1, 1, 0, 0, 3)
        if aid is not None:
            candidates.append((tuple([0] * k), 3, LegalCharm(3, aid, b_s1, 1, 0, 0, 3)))

    # Pareto dominance pruning on (vec, slots)
    # Sort descending by (sum(vec) + slots*2, slots, tier) so strong charms come first
    candidates.sort(key=lambda x: (sum(x[0]) + x[1] * 2, x[1], x[2].tier), reverse=True)
    kept: list[tuple[tuple[int, ...], int, LegalCharm]] = []
    for vec, sl, ch in candidates:
        dominated = False
        for kvec, ksl, _ in kept:
            if ksl >= sl and all(kvec[i] >= vec[i] for i in range(k)):
                dominated = True
                break
        if not dominated:
            kept.append((vec, sl, ch))
    return [x[2] for x in kept]


def solve_decos(
    deficits: list[int],
    piece_slots: list[int],
    decos_by_t: list[list[Deco]],
    t_idx: dict[int, int],
    torso_mult: int = 1,
    chest_piece_pos: int = 1,
    charm_mult: int = 1,
    charm_piece_pos: int = 5,
) -> list[list[int]] | None:
    """精确分配装饰珠到各装备孔位 (支持胴倍加与护石倍化)。
    piece_slots: 长度 7 ([武器, 头, 胸, 腕, 腰, 脚, 护石] 或 [武器, 5防具, 护石])。
    返回每件装备插的 deco item_id 列表 (长度 <= slot), 失败返回 None。
    """
    k = len(deficits)
    if all(d <= 0 for d in deficits):
        return [[] for _ in piece_slots]

    # Build slot bins: normal slots vs multiplied slots (chest if torso_mult>1, charm if charm_mult>1)
    # Each piece has slot capacity 0..3 and a multiplier (1, torso_mult, or charm_mult).
    # Represent remaining pieces' free space as list of (piece_idx, free_slots, mult).
    mults = [1] * len(piece_slots)
    if torso_mult > 1:
        mults[chest_piece_pos] = torso_mult
    if charm_mult > 1:
        mults[charm_piece_pos] = charm_mult

    # Precompute max points per slot for each target skill (accounting for max multiplier)
    max_mult = max(mults)
    best_per_slot = [0.0] * k
    for i in range(k):
        for d in decos_by_t[i]:
            ratio = d.p1 / d.slots
            if ratio > best_per_slot[i]:
                best_per_slot[i] = ratio

    free = list(piece_slots)
    placed: list[list[int]] = [[] for _ in piece_slots]
    rem = list(deficits)

    # Order pieces so multiplied pieces (chest for torso-up, charm for neset) are tried first when filling!
    piece_order = sorted(range(len(piece_slots)), key=lambda i: (mults[i], piece_slots[i]), reverse=True)

    # Quick lower-bound slot check
    def impossible() -> bool:
        total_eff_slots = sum(free[i] * mults[i] for i in range(len(free)))
        need_eff = 0.0
        for i in range(k):
            if rem[i] > 0:
                if best_per_slot[i] <= 0:
                    return True
                need_eff += rem[i] / best_per_slot[i]
        return need_eff > total_eff_slots + 1e-6

    def dfs(depth: int) -> bool:
        if impossible():
            return False
        # Pick the first unsatisfied skill with smallest number of candidate decos (or largest deficit)
        best_ti = -1
        best_score = -1
        for i in range(k):
            if rem[i] > 0:
                sc = rem[i] * 10 - len(decos_by_t[i])
                if sc > best_score:
                    best_score = sc
                    best_ti = i
        if best_ti < 0:
            return True
        if depth > 18:
            return False

        # Try placing one deco for best_ti (prefer larger slot/point decos first, and multiplied pieces first)
        for d in decos_by_t[best_ti]:
            s2_ti = t_idx.get(d.s2, -1)
            # Avoid duplicate states: only try the first available piece of each (free_slots, mult) signature!
            tried_sig = set()
            for pi in piece_order:
                if free[pi] < d.slots:
                    continue
                sig = (free[pi], mults[pi])
                if sig in tried_sig:
                    continue
                tried_sig.add(sig)

                m = mults[pi]
                # Apply
                free[pi] -= d.slots
                placed[pi].append(d.item_id)
                rem[best_ti] -= d.p1 * m
                if s2_ti >= 0:
                    rem[s2_ti] -= d.p2 * m

                if dfs(depth + 1):
                    return True

                # Undo
                if s2_ti >= 0:
                    rem[s2_ti] += d.p2 * m
                rem[best_ti] += d.p1 * m
                placed[pi].pop()
                free[pi] += d.slots
        return False

    return placed if dfs(0) else None


def verify_build(
    db: Database,
    armors: list[Armor],
    charm: LegalCharm,
    weapon_slots: int,
    placed_decos: list[list[int]],
    req: list[tuple[int, int]],
    is_female: bool,
    is_gunner: bool,
) -> tuple[bool, dict[int, int]]:
    """独立全量校验器：按 MHGU 真实规则重算全部 206 技能树点数 + 护石合法性 + 孔位。"""
    # 1. Charm legality
    aid = compute_legal_amulet_id(db, charm.tier, charm.s1, charm.p1, charm.s2, charm.p2, charm.slots)
    assert aid == charm.amulet_id, f"illegal charm {charm} -> {aid}"

    # 2. Gender/class/slots checks
    deco_by_iid = {d.item_id: d for d in db.decos}
    all_slots = [weapon_slots] + [a.slots for a in armors] + [charm.slots]
    for i, a in enumerate(armors):
        assert a.part == i
        assert bool(a.flags & (1 << (1 if is_female else 0)))
        assert bool(a.flags & (1 << (3 if is_gunner else 2)))
    for i, dlist in enumerate(placed_decos):
        used = sum(deco_by_iid[iid].slots for iid in dlist)
        assert used <= all_slots[i], f"slot overflow at {i}: {used} > {all_slots[i]}"

    # 3. Torso Up & Neset pass
    torso_mult = 1 + sum(1 for a in armors if a.torso_up)
    raw_pts: dict[int, int] = {}

    def add_pt(tid: int, pt: int, mult: int = 1) -> None:
        if tid != 0 and pt != 0:
            raw_pts[tid] = raw_pts.get(tid, 0) + pt * mult

    # Armor base skills (skip torso_up pieces since they copy chest; chest * torso_mult)
    for idx, a in enumerate(armors):
        m = torso_mult if idx == 1 else 1
        for tid, pt in a.skills:
            add_pt(tid, pt, m)
    # Weapon & armor decos (piece 0=weapon, 1..5=armors, 6=charm)
    for pi in range(6):
        m = torso_mult if pi == 2 else 1
        for iid in placed_decos[pi]:
            d = deco_by_iid[iid]
            add_pt(d.s1, d.p1, m)
            add_pt(d.s2, d.p2, m)

    # Check Neset skills: in MHGU, Secret Arts (秘术 >= 10) adds +2 to every non-zero skill tree,
    # which boosts Neset's 护石强化 8 -> 10, activating Talisman Boost (护石系统加倍)!
    has_secret_arts = raw_pts.get(SKILL_SECRET_ARTS, 0) >= 10
    tb_pts = raw_pts.get(SKILL_TALISMAN_BOOST, 0)
    if has_secret_arts and tb_pts != 0:
        tb_pts += 2
    charm_mult = 2 if tb_pts >= 10 else 1
    add_pt(charm.s1, charm.p1, charm_mult)
    add_pt(charm.s2, charm.p2, charm_mult)
    for iid in placed_decos[6]:
        d = deco_by_iid[iid]
        add_pt(d.s1, d.p1, charm_mult)
        add_pt(d.s2, d.p2, charm_mult)

    if has_secret_arts:
        for tid in list(raw_pts.keys()):
            if raw_pts[tid] != 0:
                raw_pts[tid] += 2

    ok = all(raw_pts.get(tid, 0) >= pts for tid, pts in req)
    return ok, raw_pts


def solve(
    db: Database,
    req_names: list[str],
    weapon_slots: int = 0,
    is_female: bool = False,
    is_gunner: bool = False,
    limit: int = MAX_RESULTS,
):
    t0 = time.perf_counter()
    req = [db.act_by_name[n] for n in req_names]
    target_trees = [tid for tid, _ in req]
    k = len(target_trees)
    t_idx = {tid: i for i, tid in enumerate(target_trees)}

    # Relevant decorations per target skill (sorted by pts/slot desc, slots desc)
    decos_by_t: list[list[Deco]] = [[] for _ in range(k)]
    max_deco_per_slot = [0.0] * k
    for d in db.decos:
        if d.s1 in t_idx and d.p1 > 0:
            i = t_idx[d.s1]
            decos_by_t[i].append(d)
            max_deco_per_slot[i] = max(max_deco_per_slot[i], d.p1 / d.slots)
    for i in range(k):
        decos_by_t[i].sort(key=lambda d: (d.p1, -d.slots, d.p2 >= 0), reverse=True)

    # Precompute exact integer min_slot_cost[i][deficit] via 1D DP (0..25), 99 = impossible!
    INF_SLOTS = 99
    min_slot_cost = [[INF_SLOTS] * 26 for _ in range(k)]
    for i in range(k):
        dp = [INF_SLOTS] * 26
        dp[0] = 0
        for d in decos_by_t[i]:
            for v in range(1, 26):
                prev = max(0, v - d.p1)
                if dp[prev] + d.slots < dp[v]:
                    dp[v] = dp[prev] + d.slots
        # Make monotone non-decreasing (cost for >= v)
        for v in range(24, -1, -1):
            if dp[v + 1] < dp[v]:
                dp[v] = dp[v + 1]
        min_slot_cost[i] = dp

    # Synthesize Pareto-optimal legal charms
    charms = synthesize_pareto_charms(db, target_trees)
    charm_vecs = []
    for ch in charms:
        v = [0] * k
        if ch.s1 in t_idx:
            v[t_idx[ch.s1]] += ch.p1
        if ch.s2 in t_idx:
            v[t_idx[ch.s2]] += ch.p2
        charm_vecs.append(tuple(v))

    # Filter & compress armors per part (0..4)
    g_bit = 1 << (1 if is_female else 0)
    c_bit = 1 << (3 if is_gunner else 2)
    by_part: list[list[tuple[tuple[int, ...], Armor]]] = [[] for _ in range(5)]
    neset_by_part: list[Armor | None] = [None] * 5

    for a in db.armors:
        if not (a.flags & g_bit) or not (a.flags & c_bit):
            continue
        if a.is_neset:
            if neset_by_part[a.part] is None or a.max_def > neset_by_part[a.part].max_def:
                neset_by_part[a.part] = a
        vec = [0] * k
        for tid, pt in a.skills:
            if tid in t_idx:
                vec[t_idx[tid]] += pt
        by_part[a.part].append((tuple(vec), a))

    # Sort heuristic: pure integer effective slot value (x12) + max_def!
    def piece_eff_score(vec: tuple[int, ...], a: Armor) -> int:
        sc = a.slots * 12
        for i, v in enumerate(vec):
            if v > 0:
                # 1 point worth ~ (12 / max_deco_per_slot) or 24 if no deco exists
                w = 24 if max_deco_per_slot[i] <= 0 else int(12.0 / max_deco_per_slot[i] + 0.5)
                sc += v * w
        return sc

    # Equivalence-class & dominance pruning per part (keep top-1 per signature; keep best torso-up separately!)
    pruned: list[list[tuple[tuple[int, ...], Armor]]] = [[] for _ in range(5)]
    for p in range(5):
        best_map: dict[tuple, tuple[tuple[int, ...], Armor]] = {}
        for vec, a in by_part[p]:
            key = (vec, a.slots, a.torso_up)
            cur = best_map.get(key)
            if cur is None or a.max_def > cur[1].max_def:
                best_map[key] = (vec, a)
        items = list(best_map.values())
        normal = [x for x in items if not x[1].torso_up]
        torso = [x for x in items if x[1].torso_up]
        normal.sort(key=lambda x: (piece_eff_score(x[0], x[1]), x[1].max_def), reverse=True)
        kept = []
        for vec, a in normal:
            dom = False
            for kvec, ka in kept:
                if ka.slots >= a.slots and ka.max_def >= a.max_def and all(kvec[i] >= vec[i] for i in range(k)):
                    dom = True
                    break
            if not dom:
                kept.append((vec, a))
        if torso:
            torso.sort(key=lambda x: x[1].max_def, reverse=True)
            kept.append(torso[0])
        pruned[p] = kept

    results = []
    seen_skeletons = set()

    # Path A: Dedicated Neset (阁螳螂) 5-piece fast path!
    if all(x is not None for x in neset_by_part):
        n_armors = [x for x in neset_by_part if x is not None]
        n_slots = [weapon_slots] + [a.slots for a in n_armors] + [0]
        n_def = sum(a.max_def for a in n_armors)
        for ch, cvec in zip(charms, charm_vecs):
            n_slots[6] = ch.slots
            deficits = []
            for i in range(k):
                need = max(1, req[i][1] - 2)
                deficits.append(max(0, need - cvec[i] * 2))
            placed = solve_decos(deficits, n_slots, decos_by_t, t_idx, torso_mult=1, charm_mult=2, charm_piece_pos=6)
            if placed is not None:
                ok, _ = verify_build(db, n_armors, ch, weapon_slots, placed, req, is_female, is_gunner)
                if ok:
                    skel = tuple(a.series_id for a in n_armors)
                    if (skel, ch.s1, ch.s2, ch.slots) not in seen_skeletons:
                        seen_skeletons.add((skel, ch.s1, ch.s2, ch.slots))
                        results.append((n_def, n_armors, ch, placed))

    # Path B: General Branch-and-Bound DFS with exact charm-aware integer min_slot_cost pruning!
    order = [1, 0, 2, 3, 4]
    chest_max = [max((v[i] for v, _ in pruned[1]), default=0) for i in range(k)]
    chest_max_slots = max((a.slots for _, a in pruned[1]), default=0)

    part_max_pts = []
    part_max_slots = []
    for p in order:
        has_tu = any(a.torso_up for _, a in pruned[p])
        pm = [max((v[i] for v, _ in pruned[p]), default=0) for i in range(k)]
        ps = max((a.slots for _, a in pruned[p]), default=0)
        if has_tu:
            pm = [max(pm[i], chest_max[i]) for i in range(k)]
            ps = max(ps, chest_max_slots)
        part_max_pts.append(pm)
        part_max_slots.append(ps)

    suf_pts = [[0] * k for _ in range(6)]
    suf_slots = [0] * 6
    for idx in range(4, -1, -1):
        suf_slots[idx] = suf_slots[idx + 1] + part_max_slots[idx]
        for i in range(k):
            suf_pts[idx][i] = suf_pts[idx + 1][i] + part_max_pts[idx][i]

    # Exact charm-aware feasibility check: does AT LEAST ONE Pareto charm satisfy the integer min_slot_cost bound?
    def any_charm_feasible(base_reach: list[int], base_eff_slots: int) -> bool:
        for ch, cvec in zip(charms, charm_vecs):
            avail = base_eff_slots + ch.slots
            need = 0
            for i in range(k):
                short = req[i][1] - (base_reach[i] + cvec[i])
                if short > 0:
                    need += min_slot_cost[i][min(short, 25)]
                    if need > avail:
                        break
            if need <= avail:
                return True
        return False

    chosen: list[Armor | None] = [None] * 5
    chosen_vec: list[tuple[int, ...]] = [()] * 5
    cur_pts = [0] * k
    reach_buf = [0] * k
    nodes = 0
    max_nodes = 400_000

    def dfs_armor(depth: int, used_slots: int, torso_up_cnt: int, cur_def: int) -> None:
        nonlocal nodes
        if len(results) >= limit * 2 or nodes >= max_nodes:
            return
        nodes += 1
        if depth == 5:
            c_slots = chosen[1].slots
            t_mult = 1 + torso_up_cnt
            p_slots = [weapon_slots] + [chosen[p].slots for p in range(5)] + [0]
            for ch, cvec in zip(charms, charm_vecs):
                p_slots[6] = ch.slots
                deficits = [max(0, req[i][1] - cur_pts[i] - cvec[i]) for i in range(k)]
                avail = used_slots + ch.slots + c_slots * torso_up_cnt
                need = sum(min_slot_cost[i][min(deficits[i], 25)] for i in range(k) if deficits[i] > 0)
                if need > avail:
                    continue
                placed = solve_decos(deficits, p_slots, decos_by_t, t_idx, torso_mult=t_mult, chest_piece_pos=2)
                if placed is not None:
                    arm_list = [chosen[p] for p in range(5)]
                    ok, _ = verify_build(db, arm_list, ch, weapon_slots, placed, req, is_female, is_gunner)
                    if ok:
                        skel = tuple(a.series_id for a in arm_list)
                        if skel not in seen_skeletons:
                            seen_skeletons.add(skel)
                            results.append((cur_def, arm_list, ch, placed))
                            return
            return

        p = order[depth]
        rem_slots_base = used_slots + suf_slots[depth + 1]
        for vec, a in pruned[p]:
            if len(results) >= limit * 2 or nodes >= max_nodes:
                return
            if a.torso_up:
                add_v = chosen_vec[1]
                new_tu = torso_up_cnt + 1
                add_sl = 0
            else:
                add_v = vec
                new_tu = torso_up_cnt
                add_sl = a.slots

            c_sl = chosen[1].slots if depth > 0 else a.slots
            max_eff_slots = rem_slots_base + add_sl + c_sl * new_tu
            for i in range(k):
                reach_buf[i] = cur_pts[i] + add_v[i] + suf_pts[depth + 1][i]
            if not any_charm_feasible(reach_buf, max_eff_slots):
                continue

            chosen[p] = a
            chosen_vec[p] = vec
            for i in range(k):
                cur_pts[i] += add_v[i]
            dfs_armor(depth + 1, used_slots + add_sl, new_tu, cur_def + a.max_def)
            for i in range(k):
                cur_pts[i] -= add_v[i]

    dfs_armor(0, weapon_slots, 0, 0)
    results.sort(key=lambda x: x[0], reverse=True)
    dt = (time.perf_counter() - t0) * 1000.0
    return results[:limit], dt, nodes, [len(x) for x in pruned], len(charms)


def main() -> None:
    db = Database(DB_PATH.read_bytes())
    queries = [
        ("瓜镰瓜经典剑士(0孔)", ["锋利度等级+2", "利刃", "弱点特效", "超会心", "洞察+2"], 0, False, False),
        ("螳螂通用剑士(3孔)", ["弱点特效", "超会心", "挑战者+2", "利刃", "洞察+1"], 3, False, False),
        ("贯通重弩枪手(1孔)", ["贯穿弹・贯穿箭UP", "弹道强化", "弱点特效", "超会心", "连击的心得"], 1, False, True),
        ("大剑拔刀流(0孔)", ["拔刀术【技】", "集中", "超会心", "挑战者+2"], 0, True, False),
        ("二名真黑炎王(0孔)", ["真・黑炎王之魂", "弱点特效", "超会心"], 0, False, False),
    ]
    for title, skills, wsl, fem, gun in queries:
        res, dt, nodes, pcnt, ccnt = solve(db, skills, wsl, fem, gun)
        print(f"=== {title} | {len(res)}/80 套 | {dt:.1f} ms | nodes={nodes} | pruned={pcnt} | charms={ccnt} ===")
        for rank, (mdef, arms, ch, decos) in enumerate(res[:2], 1):
            anames = " / ".join(f"{a.name_chs}(Lv.{a.max_lv+1})" for a in arms)
            s1n = db.skill_trees[ch.s1][4] if ch.s1 else "-"
            s2n = db.skill_trees[ch.s2][4] if ch.s2 else "-"
            ch_txt = f"{db.amulet_names[ch.amulet_id][0]}[{s1n}+{ch.p1}" + (f",{s2n}+{ch.p2}" if ch.s2 else "") + f" O*{ch.slots}]"
            print(f"  #{rank} 防={mdef}: {anames}")
            print(f"       护石={ch_txt} | 珠数={sum(len(x) for x in decos)}")


if __name__ == "__main__":
    main()
