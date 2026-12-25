//! MHGU 1.4.0 分片增量配装求解器（零线程、零阻塞、全合法护石动态合成）。
//!
//! 特性：
//! * 内置全游戏合法护石规则（精确复刻 `main+0x14bba8` 与 `main+0x4d3080`）：按查询目标动态合成
//!   帕累托最优合法护石，无需玩家事先持有，且产出护石 100% 合法；
//! * 默认解锁全游戏全部防具（按当前猎人性别与当前武器剑/枪过滤）并全部按最高强化等级计算防御与技能；
//! * 完整支持 **身体系统加倍（Torso Up）** 与 **阁螳螂（Neset：秘术 +2 触发护石系统加倍）**；
//! * 显式迭代状态机（每帧 `step(budget)` 推进固定节点数，不卡顿、随时可取消）；
//! * 输出最多 10 页 × 每页 8 套 = **80 套**（按防御/空孔排序并按防具骨架去重）。

use alloc::vec::Vec;

use crate::db::{ArmorPiece, Database, Deco, SKILL_SECRET_ARTS, SKILL_TALISMAN_BOOST, SKILL_TORSO_UP};

pub const MAX_TARGETS: usize = 8;
pub const SETS_PER_PAGE: usize = 8;
pub const MAX_PAGES: usize = 10;
pub const MAX_RESULTS: usize = SETS_PER_PAGE * MAX_PAGES; // 80
const MAX_COLLECT: usize = MAX_RESULTS * 2; // 160，收集后择优截断 80
const MAX_NESET_VARIANTS: usize = 4;
const MAX_DFS_NODES: u32 = 350_000;
const EXTRA_PROBE_MAX_NODES: u32 = 8_000;
const MAX_CACHED_BASE: usize = 16;
const INF_SLOTS: u8 = 99;

/// 搜索条件。
#[derive(Clone, Copy)]
pub struct Query {
    pub count: usize,
    pub tree_ids: [u8; MAX_TARGETS],
    pub req_pts: [i8; MAX_TARGETS],
    pub weapon_slots: u8,
    pub is_female: bool,
    pub is_gunner: bool,
    pub include_neset: bool,
    pub include_deviants: bool,
    pub avoid_negative: bool,
    /// `0` = 满级最高防御, `1` = 最多剩余空孔。
    pub sort_mode: u8,
}

impl Query {
    pub const fn empty() -> Self {
        Self {
            count: 0,
            tree_ids: [0; MAX_TARGETS],
            req_pts: [0; MAX_TARGETS],
            weapon_slots: 0,
            is_female: false,
            is_gunner: false,
            include_neset: true,
            include_deviants: true,
            avoid_negative: false,
            sort_mode: 0,
        }
    }
}

/// 100% 游戏内合法护石描述（对应 `main+0x14bba8` 与 `cEquipData`）。
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct LegalCharm {
    /// 鉴定档位 `0..3`（对应 `cEquipData + 0x16` 写入 `0x161 + tier`）。
    pub tier: u8,
    /// 护石稀有度 ID `1..10`（对应 `cEquipData + 0x06`）。
    pub amulet_id: u8,
    pub s1: u8,
    pub p1: i8,
    pub s2: u8,
    pub p2: i8,
    pub slots: u8,
}

/// 一条已通过独立复验的完整配装结果（防具默认最高级）。
#[derive(Clone)]
pub struct BuildResult {
    /// 5 件防具在 `Database::armors` 中的下标（0=头, 1=胸, 2=腕, 3=腰, 4=脚）。
    pub armor_idx: [u16; 5],
    pub charm: LegalCharm,
    /// 7 件装备（0=武器, 1..=5=头胸腕腰脚, 6=护石）各自镶嵌的装饰珠 `item_id`（0=空）。
    pub decos: [[u16; 3]; 7],
    pub deco_counts: [u8; 7],
    pub total_def: u16,
    pub free_slots: u8,
    /// 本套方案实际在武器上镶嵌装饰珠消耗的孔数（`0..=3`）。
    pub weapon_used_slots: u8,
    pub res_total: [i16; 5],
    /// 发动的所有技能（`(skill_id, is_negative)`，含额外附赠技能）。
    pub activated_skills: Vec<(u16, bool)>,
    pub has_negative: bool,
}

#[derive(Clone, Copy)]
struct CandArmor {
    armor_idx: u16,
    series_id: u16,
    max_def: u16,
    slots: u8,
    torso_up: bool,
    vec: [i8; MAX_TARGETS],
}

#[derive(Clone, Copy)]
struct CandCharm {
    charm: LegalCharm,
    vec: [i8; MAX_TARGETS],
}

#[derive(Clone, Copy)]
struct DfsFrame {
    cand_cursor: usize,
    used_slots: u8,
    torso_up_cnt: u8,
    cur_def: u16,
    cur_pts: [i16; MAX_TARGETS],
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SolverStatus {
    Idle,
    Running,
    Done,
}

pub struct SolverSession {
    pub status: SolverStatus,
    pub query: Query,
    pub nodes_visited: u32,
    pub charms_generated: usize,
    pub results: Vec<BuildResult>,

    // 预处理后的求解上下文
    decos_by_t: [Vec<Deco>; MAX_TARGETS],
    min_slot_cost: [[u8; 26]; MAX_TARGETS],
    charms: Vec<CandCharm>,
    pruned: [Vec<CandArmor>; 5],
    suf_pts: [[i16; MAX_TARGETS]; 6],
    suf_slots: [u8; 6],

    // 显式 DFS 栈（深度 0..5，顺序固定为 [1(胸), 0(头), 2(腕), 3(腰), 4(脚)]）
    stack: [DfsFrame; 5],
    depth: usize,
    chosen: [CandArmor; 5],
    seen_skeletons: Vec<[u16; 5]>,
    max_collect: usize,
    max_nodes: u32,
}

const SEARCH_ORDER: [usize; 5] = [1, 0, 2, 3, 4];

impl SolverSession {
    pub fn new() -> Self {
        let empty_armor = CandArmor {
            armor_idx: 0,
            series_id: 0,
            max_def: 0,
            slots: 0,
            torso_up: false,
            vec: [0; MAX_TARGETS],
        };
        let empty_frame = DfsFrame {
            cand_cursor: 0,
            used_slots: 0,
            torso_up_cnt: 0,
            cur_def: 0,
            cur_pts: [0; MAX_TARGETS],
        };
        Self {
            status: SolverStatus::Idle,
            query: Query::empty(),
            nodes_visited: 0,
            charms_generated: 0,
            results: Vec::new(),
            decos_by_t: [const { Vec::new() }; MAX_TARGETS],
            min_slot_cost: [[INF_SLOTS; 26]; MAX_TARGETS],
            charms: Vec::new(),
            pruned: [const { Vec::new() }; 5],
            suf_pts: [[0; MAX_TARGETS]; 6],
            suf_slots: [0; 6],
            stack: [empty_frame; 5],
            depth: 0,
            chosen: [empty_armor; 5],
            seen_skeletons: Vec::new(),
            max_collect: MAX_COLLECT,
            max_nodes: MAX_DFS_NODES,
        }
    }

    pub fn reset(&mut self) {
        self.status = SolverStatus::Idle;
        self.nodes_visited = 0;
        self.results.clear();
        self.seen_skeletons.clear();
    }

    /// 启动一次新的配装搜索（预处理 + 阁螳螂快速通道 + 初始化分支限界栈）。
    pub fn start(&mut self, db: &Database, query: Query) {
        self.reset();
        self.max_collect = MAX_COLLECT;
        self.max_nodes = MAX_DFS_NODES;
        self.query = query;
        let k = query.count.min(MAX_TARGETS);
        if k == 0 {
            self.status = SolverStatus::Done;
            return;
        }

        // 1. 为每个目标技能筛选装饰珠并做 1D DP 求精确最少孔耗 min_slot_cost[i][deficit]
        let mut best_ratio_x12 = [0u16; MAX_TARGETS];
        for i in 0..MAX_TARGETS {
            self.decos_by_t[i].clear();
            self.min_slot_cost[i] = [INF_SLOTS; 26];
            self.min_slot_cost[i][0] = 0;
        }
        for i in 0..k {
            let tid = query.tree_ids[i];
            for d in &db.decos {
                if d.skill1_id == tid && d.skill1_pts > 0 {
                    self.decos_by_t[i].push(*d);
                    let r = ((d.skill1_pts as u16) * 12) / (d.slots as u16);
                    if r > best_ratio_x12[i] {
                        best_ratio_x12[i] = r;
                    }
                }
            }
            // 按点数降序、孔数升序、无负面优先排序
            self.decos_by_t[i].sort_by(|a, b| {
                b.skill1_pts
                    .cmp(&a.skill1_pts)
                    .then_with(|| a.slots.cmp(&b.slots))
                    .then_with(|| (b.skill2_pts >= 0).cmp(&(a.skill2_pts >= 0)))
            });
            let dp = &mut self.min_slot_cost[i];
            for d in &self.decos_by_t[i] {
                let p = d.skill1_pts as usize;
                for v in 1..26usize {
                    let prev = v.saturating_sub(p);
                    let cand = dp[prev].saturating_add(d.slots);
                    if cand < dp[v] {
                        dp[v] = cand;
                    }
                }
            }
            for v in (0..25usize).rev() {
                if dp[v + 1] < dp[v] {
                    dp[v] = dp[v + 1];
                }
            }
        }

        // 2. 动态合成全部帕累托最优合法护石
        self.charms = synthesize_pareto_charms(db, &query.tree_ids[..k]);
        self.charms_generated = self.charms.len();

        // 3. 过滤并按部位做等价类压缩 + 帕累托支配剪枝
        let mut neset_idx: [Option<u16>; 5] = [None; 5];
        for p in 0..5 {
            self.pruned[p].clear();
        }
        let mut raw_by_part: [Vec<CandArmor>; 5] = [const { Vec::new() }; 5];
        for (idx, a) in db.armors.iter().enumerate() {
            if !a.matches_hunter(query.is_female, query.is_gunner) {
                continue;
            }
            if !query.include_deviants && a.is_deviant() {
                continue;
            }
            let part = a.part as usize;
            if part >= 5 {
                continue;
            }
            if a.is_neset() {
                let replace = match neset_idx[part] {
                    None => true,
                    Some(prev) => a.max_def > db.armors[prev as usize].max_def,
                };
                if replace {
                    neset_idx[part] = Some(idx as u16);
                }
            }
            let mut vec_t = [0i8; MAX_TARGETS];
            for s in 0..(a.skill_count as usize) {
                let sid = a.skill_ids[s];
                let spt = a.skill_pts[s];
                for i in 0..k {
                    if query.tree_ids[i] == sid {
                        vec_t[i] = vec_t[i].saturating_add(spt);
                    }
                }
            }
            raw_by_part[part].push(CandArmor {
                armor_idx: idx as u16,
                series_id: a.series_id,
                max_def: a.max_def,
                slots: a.slots,
                torso_up: a.is_torso_up(),
                vec: vec_t,
            });
        }

        for p in 0..5 {
            let list = &mut raw_by_part[p];
            // 拆分普通件与胴倍加件
            let mut best_tu: Option<CandArmor> = None;
            let mut normal: Vec<CandArmor> = Vec::new();
            for &c in list.iter() {
                if c.torso_up {
                    if best_tu.map_or(true, |b| c.max_def > b.max_def) {
                        best_tu = Some(c);
                    }
                } else {
                    normal.push(c);
                }
            }
            // 按有效孔收益（整数）+ 满级防御降序排列，高价值装备优先命中
            normal.sort_by(|a, b| {
                piece_eff_score(b, k, &best_ratio_x12)
                    .cmp(&piece_eff_score(a, k, &best_ratio_x12))
                    .then_with(|| b.max_def.cmp(&a.max_def))
                    .then_with(|| b.slots.cmp(&a.slots))
            });
            // 帕累托支配剪枝（含等价类只保留最高防御代表）
            let kept = &mut self.pruned[p];
            for c in normal {
                let mut dominated = false;
                for kc in kept.iter() {
                    if kc.slots >= c.slots && kc.max_def >= c.max_def {
                        let mut ge = true;
                        for i in 0..k {
                            if kc.vec[i] < c.vec[i] {
                                ge = false;
                                break;
                            }
                        }
                        if ge {
                            dominated = true;
                            break;
                        }
                    }
                }
                if !dominated {
                    kept.push(c);
                }
            }
            if let Some(tu) = best_tu {
                kept.push(tu);
            }
        }

        // 4. Path A：阁螳螂（Neset）5 件套专属快速通道（上限 MAX_NESET_VARIANTS 套）
        if query.include_neset
            && neset_idx.iter().all(|x| x.is_some())
        {
            let n_idx = [
                neset_idx[0].unwrap_or(0),
                neset_idx[1].unwrap_or(0),
                neset_idx[2].unwrap_or(0),
                neset_idx[3].unwrap_or(0),
                neset_idx[4].unwrap_or(0),
            ];
            let mut neset_found = 0usize;
            for ch in &self.charms {
                if neset_found >= MAX_NESET_VARIANTS {
                    break;
                }
                let mut p_slots = [0u8; 7];
                p_slots[0] = query.weapon_slots;
                for p in 0..5 {
                    p_slots[p + 1] = db.armors[n_idx[p] as usize].slots;
                }
                p_slots[6] = ch.charm.slots;

                let mut deficits = [0i16; MAX_TARGETS];
                for i in 0..k {
                    let need = ((query.req_pts[i] as i16) - 2).max(1);
                    let have = (ch.vec[i] as i16) * 2;
                    deficits[i] = (need - have).max(0);
                }
                if let Some((decos, dcnt)) = solve_decos(
                    k,
                    &query.tree_ids,
                    &deficits,
                    &p_slots,
                    &self.decos_by_t,
                    &self.min_slot_cost,
                    1,
                    2,
                ) {
                    if let Some(res) = build_and_verify(db, &query, n_idx, ch.charm, decos, dcnt) {
                        if !query.avoid_negative || !res.has_negative {
                            self.results.push(res);
                            neset_found += 1;
                        }
                    }
                }
            }
            // 记录螳螂骨架避免 Path B 重复塞入
            let mut n_skel = [0u16; 5];
            for p in 0..5 {
                n_skel[p] = db.armors[n_idx[p] as usize].series_id;
            }
            self.seen_skeletons.push(n_skel);
        }

        // 5. 预计算 Path B 后缀上界（考虑胴倍加复制胸甲）
        let mut chest_max = [0i16; MAX_TARGETS];
        let mut chest_max_slots = 0u8;
        for c in &self.pruned[1] {
            if c.slots > chest_max_slots {
                chest_max_slots = c.slots;
            }
            for i in 0..k {
                if (c.vec[i] as i16) > chest_max[i] {
                    chest_max[i] = c.vec[i] as i16;
                }
            }
        }
        let mut part_max_pts = [[0i16; MAX_TARGETS]; 5];
        let mut part_max_slots = [0u8; 5];
        for (d, &p) in SEARCH_ORDER.iter().enumerate() {
            let mut has_tu = false;
            for c in &self.pruned[p] {
                if c.torso_up {
                    has_tu = true;
                }
                if c.slots > part_max_slots[d] {
                    part_max_slots[d] = c.slots;
                }
                for i in 0..k {
                    if (c.vec[i] as i16) > part_max_pts[d][i] {
                        part_max_pts[d][i] = c.vec[i] as i16;
                    }
                }
            }
            if has_tu {
                if chest_max_slots > part_max_slots[d] {
                    part_max_slots[d] = chest_max_slots;
                }
                for i in 0..k {
                    if chest_max[i] > part_max_pts[d][i] {
                        part_max_pts[d][i] = chest_max[i];
                    }
                }
            }
        }

        self.suf_pts = [[0i16; MAX_TARGETS]; 6];
        self.suf_slots = [0u8; 6];
        for d in (0..5).rev() {
            self.suf_slots[d] = self.suf_slots[d + 1].saturating_add(part_max_slots[d]);
            for i in 0..k {
                self.suf_pts[d][i] = self.suf_pts[d + 1][i].saturating_add(part_max_pts[d][i]);
            }
        }

        // 若某部位无任何合法防具则直接完成
        if self.pruned.iter().any(|v| v.is_empty()) || self.charms.is_empty() {
            self.finish();
            return;
        }

        // 初始化显式栈 depth=0
        self.depth = 0;
        self.stack[0] = DfsFrame {
            cand_cursor: 0,
            used_slots: query.weapon_slots,
            torso_up_cnt: 0,
            cur_def: 0,
            cur_pts: [0; MAX_TARGETS],
        };
        self.status = SolverStatus::Running;
    }

    /// 每帧推进最多 `node_budget` 个分支限界节点（非阻塞，典型耗时 < 2 ms）。
    pub fn step(&mut self, db: &Database, node_budget: u32) {
        if self.status != SolverStatus::Running {
            return;
        }
        let k = self.query.count;
        let mut budget = node_budget;

        while budget > 0 {
            if self.results.len() >= self.max_collect || self.nodes_visited >= self.max_nodes {
                self.finish();
                return;
            }
            let d = self.depth;
            let part = SEARCH_ORDER[d];
            let cursor = self.stack[d].cand_cursor;

            if cursor >= self.pruned[part].len() {
                if d == 0 {
                    self.finish();
                    return;
                }
                self.depth = d - 1;
                continue;
            }

            self.stack[d].cand_cursor = cursor + 1;
            self.nodes_visited = self.nodes_visited.saturating_add(1);
            budget -= 1;

            let cand = self.pruned[part][cursor];
            let frame = self.stack[d];

            let (add_vec, new_tu, add_slots) = if cand.torso_up {
                // Chest 已在 depth=0 选定
                (self.chosen[1].vec, frame.torso_up_cnt + 1, 0u8)
            } else {
                (cand.vec, frame.torso_up_cnt, cand.slots)
            };

            let chest_slots = if d == 0 { cand.slots } else { self.chosen[1].slots };
            let next_used_slots = frame.used_slots.saturating_add(add_slots);
            let next_def = frame.cur_def.saturating_add(cand.max_def);
            let mut next_pts = [0i16; MAX_TARGETS];
            let mut reach = [0i16; MAX_TARGETS];
            for i in 0..k {
                let nv = frame.cur_pts[i] + add_vec[i] as i16;
                next_pts[i] = nv;
                reach[i] = nv + self.suf_pts[d + 1][i];
            }

            // 护石感知整数孔耗剪枝：至少需有一颗帕累托护石满足下界
            let base_eff_slots = next_used_slots
                .saturating_add(self.suf_slots[d + 1])
                .saturating_add(chest_slots.saturating_mul(new_tu));
            if !self.any_charm_feasible(k, &reach, base_eff_slots) {
                continue;
            }

            self.chosen[part] = cand;

            if d < 4 {
                self.depth = d + 1;
                self.stack[d + 1] = DfsFrame {
                    cand_cursor: 0,
                    used_slots: next_used_slots,
                    torso_up_cnt: new_tu,
                    cur_def: next_def,
                    cur_pts: next_pts,
                };
            } else {
                // 叶节点：5 件防具齐备，尝试帕累托护石 + 装饰珠精确装箱
                self.try_leaf(db, k, &next_pts, next_used_slots, new_tu, chest_slots);
            }
        }
    }

    fn any_charm_feasible(&self, k: usize, reach: &[i16; MAX_TARGETS], base_eff_slots: u8) -> bool {
        for ch in &self.charms {
            let avail = base_eff_slots.saturating_add(ch.charm.slots);
            let mut need: u8 = 0;
            let mut ok = true;
            for i in 0..k {
                let short = (self.query.req_pts[i] as i16) - (reach[i] + ch.vec[i] as i16);
                if short > 0 {
                    let c = self.min_slot_cost[i][(short as usize).min(25)];
                    need = need.saturating_add(c);
                    if need > avail {
                        ok = false;
                        break;
                    }
                }
            }
            if ok {
                return true;
            }
        }
        false
    }

    fn try_leaf(
        &mut self,
        db: &Database,
        k: usize,
        cur_pts: &[i16; MAX_TARGETS],
        used_slots: u8,
        torso_up_cnt: u8,
        chest_slots: u8,
    ) {
        let skel = [
            self.chosen[0].series_id,
            self.chosen[1].series_id,
            self.chosen[2].series_id,
            self.chosen[3].series_id,
            self.chosen[4].series_id,
        ];
        if self.seen_skeletons.iter().any(|&s| s == skel) {
            return;
        }
        let a_idx = [
            self.chosen[0].armor_idx,
            self.chosen[1].armor_idx,
            self.chosen[2].armor_idx,
            self.chosen[3].armor_idx,
            self.chosen[4].armor_idx,
        ];
        let mut p_slots = [0u8; 7];
        p_slots[0] = self.query.weapon_slots;
        for p in 0..5 {
            p_slots[p + 1] = self.chosen[p].slots;
        }
        let t_mult = 1 + torso_up_cnt;

        for ch in &self.charms {
            let avail = used_slots
                .saturating_add(ch.charm.slots)
                .saturating_add(chest_slots.saturating_mul(torso_up_cnt));
            let mut deficits = [0i16; MAX_TARGETS];
            let mut need: u8 = 0;
            let mut possible = true;
            for i in 0..k {
                let d = (self.query.req_pts[i] as i16) - cur_pts[i] - (ch.vec[i] as i16);
                if d > 0 {
                    deficits[i] = d;
                    need = need.saturating_add(self.min_slot_cost[i][(d as usize).min(25)]);
                    if need > avail {
                        possible = false;
                        break;
                    }
                }
            }
            if !possible {
                continue;
            }
            p_slots[6] = ch.charm.slots;
            if let Some((decos, dcnt)) = solve_decos(
                k,
                &self.query.tree_ids,
                &deficits,
                &p_slots,
                &self.decos_by_t,
                &self.min_slot_cost,
                t_mult,
                1,
            ) {
                if let Some(res) = build_and_verify(db, &self.query, a_idx, ch.charm, decos, dcnt) {
                    if !self.query.avoid_negative || !res.has_negative {
                        self.seen_skeletons.push(skel);
                        self.results.push(res);
                        // 每套防具骨架保留最优护石方案，保证 10 页展示多样性
                        return;
                    }
                }
            }
        }
    }

    fn finish(&mut self) {
        let sort_mode = self.query.sort_mode;
        self.results.sort_by(|a, b| {
            if sort_mode == 1 {
                b.free_slots
                    .cmp(&a.free_slots)
                    .then_with(|| b.total_def.cmp(&a.total_def))
            } else {
                b.total_def
                    .cmp(&a.total_def)
                    .then_with(|| b.free_slots.cmp(&a.free_slots))
            }
        });
        if self.results.len() > MAX_RESULTS {
            self.results.truncate(MAX_RESULTS);
        }
        self.status = SolverStatus::Done;
    }

    pub fn total_pages(&self) -> usize {
        if self.results.is_empty() {
            0
        } else {
            ((self.results.len() + SETS_PER_PAGE - 1) / SETS_PER_PAGE).min(MAX_PAGES)
        }
    }

    /// 供「追加检索」复用的轻量单解探测启动：复现完整规则（含阁螳螂/胴倍加/合法护石），
    /// 命中首个可行方案即立即停止，并复用外层已预过滤的防具池、基础珠表与帕累托护石。
    #[allow(clippy::too_many_arguments)]
    fn start_probe(
        &mut self,
        db: &Database,
        query: Query,
        filtered_armors: &[Vec<u16>; 5],
        neset_idx: &[Option<u16>; 5],
        base_decos_by_t: &[Vec<Deco>; MAX_TARGETS],
        base_min_slot_cost: &[[u8; 26]; MAX_TARGETS],
        base_best_ratio_x12: &[u16; MAX_TARGETS],
        base_k: usize,
        extra_slot: usize,
        extra_decos: &[Deco],
        extra_min_cost: &[u8; 26],
        extra_ratio_x12: u16,
        base_charms: &[CandCharm],
        is_upgrade: bool,
    ) {
        self.reset();
        self.max_collect = 1;
        self.max_nodes = EXTRA_PROBE_MAX_NODES;
        self.query = query;
        let k = query.count.min(MAX_TARGETS);
        if k == 0 {
            self.status = SolverStatus::Done;
            return;
        }

        let mut best_ratio_x12 = [0u16; MAX_TARGETS];
        for i in 0..k {
            if i < base_k && i != extra_slot {
                self.decos_by_t[i].clear();
                self.decos_by_t[i].extend_from_slice(&base_decos_by_t[i]);
                self.min_slot_cost[i] = base_min_slot_cost[i];
                best_ratio_x12[i] = base_best_ratio_x12[i];
            } else {
                self.decos_by_t[i].clear();
                self.decos_by_t[i].extend_from_slice(extra_decos);
                self.min_slot_cost[i] = *extra_min_cost;
                best_ratio_x12[i] = extra_ratio_x12;
            }
        }
        for i in k..MAX_TARGETS {
            self.decos_by_t[i].clear();
            self.min_slot_cost[i] = [INF_SLOTS; 26];
            self.min_slot_cost[i][0] = 0;
        }

        // 升级已有技能时护石池不变，直接复用；新增技能时仅增量合成含新技能的帕累托护石
        self.charms = if is_upgrade {
            base_charms.to_vec()
        } else {
            synthesize_pareto_charms_incremental(db, base_charms, &query.tree_ids[..k], extra_slot)
        };
        self.charms_generated = self.charms.len();
        if self.charms.is_empty() {
            self.status = SolverStatus::Done;
            return;
        }

        // Path A（阁螳螂 5 件套快速通道）：若命中直接返回，连防具帕累托剪枝和 Path B 都省去
        if query.include_neset && neset_idx.iter().all(|x| x.is_some()) {
            let n_idx = [
                neset_idx[0].unwrap_or(0),
                neset_idx[1].unwrap_or(0),
                neset_idx[2].unwrap_or(0),
                neset_idx[3].unwrap_or(0),
                neset_idx[4].unwrap_or(0),
            ];
            for ch in &self.charms {
                let mut p_slots = [0u8; 7];
                p_slots[0] = query.weapon_slots;
                for p in 0..5 {
                    p_slots[p + 1] = db.armors[n_idx[p] as usize].slots;
                }
                p_slots[6] = ch.charm.slots;

                let mut deficits = [0i16; MAX_TARGETS];
                for i in 0..k {
                    let need = ((query.req_pts[i] as i16) - 2).max(1);
                    let have = (ch.vec[i] as i16) * 2;
                    deficits[i] = (need - have).max(0);
                }
                if let Some((decos, dcnt)) = solve_decos(
                    k,
                    &query.tree_ids,
                    &deficits,
                    &p_slots,
                    &self.decos_by_t,
                    &self.min_slot_cost,
                    1,
                    2,
                ) {
                    if let Some(res) = build_and_verify(db, &query, n_idx, ch.charm, decos, dcnt) {
                        if !query.avoid_negative || !res.has_negative {
                            self.results.push(res);
                            self.status = SolverStatus::Done;
                            return;
                        }
                    }
                }
            }
            let mut n_skel = [0u16; 5];
            for p in 0..5 {
                n_skel[p] = db.armors[n_idx[p] as usize].series_id;
            }
            self.seen_skeletons.push(n_skel);
        }

        // 复用预过滤的防具下标，做帕累托支配剪枝
        for p in 0..5 {
            self.pruned[p].clear();
            let mut best_tu: Option<CandArmor> = None;
            let mut normal: Vec<CandArmor> = Vec::with_capacity(filtered_armors[p].len());
            for &idx in &filtered_armors[p] {
                let a = &db.armors[idx as usize];
                let mut vec_t = [0i8; MAX_TARGETS];
                for s in 0..(a.skill_count as usize) {
                    let sid = a.skill_ids[s];
                    let spt = a.skill_pts[s];
                    for i in 0..k {
                        if query.tree_ids[i] == sid {
                            vec_t[i] = vec_t[i].saturating_add(spt);
                        }
                    }
                }
                let c = CandArmor {
                    armor_idx: idx,
                    series_id: a.series_id,
                    max_def: a.max_def,
                    slots: a.slots,
                    torso_up: a.is_torso_up(),
                    vec: vec_t,
                };
                if c.torso_up {
                    if best_tu.map_or(true, |b| c.max_def > b.max_def) {
                        best_tu = Some(c);
                    }
                } else {
                    normal.push(c);
                }
            }
            normal.sort_by(|a, b| {
                piece_eff_score(b, k, &best_ratio_x12)
                    .cmp(&piece_eff_score(a, k, &best_ratio_x12))
                    .then_with(|| b.max_def.cmp(&a.max_def))
                    .then_with(|| b.slots.cmp(&a.slots))
            });
            let kept = &mut self.pruned[p];
            for c in normal {
                let mut dominated = false;
                for kc in kept.iter() {
                    if kc.slots >= c.slots && kc.max_def >= c.max_def {
                        let mut ge = true;
                        for i in 0..k {
                            if kc.vec[i] < c.vec[i] {
                                ge = false;
                                break;
                            }
                        }
                        if ge {
                            dominated = true;
                            break;
                        }
                    }
                }
                if !dominated {
                    kept.push(c);
                }
            }
            if let Some(tu) = best_tu {
                kept.push(tu);
            }
        }

        // 后缀上界
        let mut chest_max = [0i16; MAX_TARGETS];
        let mut chest_max_slots = 0u8;
        for c in &self.pruned[1] {
            if c.slots > chest_max_slots {
                chest_max_slots = c.slots;
            }
            for i in 0..k {
                if (c.vec[i] as i16) > chest_max[i] {
                    chest_max[i] = c.vec[i] as i16;
                }
            }
        }
        let mut part_max_pts = [[0i16; MAX_TARGETS]; 5];
        let mut part_max_slots = [0u8; 5];
        for (d, &p) in SEARCH_ORDER.iter().enumerate() {
            let mut has_tu = false;
            for c in &self.pruned[p] {
                if c.torso_up {
                    has_tu = true;
                }
                if c.slots > part_max_slots[d] {
                    part_max_slots[d] = c.slots;
                }
                for i in 0..k {
                    if (c.vec[i] as i16) > part_max_pts[d][i] {
                        part_max_pts[d][i] = c.vec[i] as i16;
                    }
                }
            }
            if has_tu {
                if chest_max_slots > part_max_slots[d] {
                    part_max_slots[d] = chest_max_slots;
                }
                for i in 0..k {
                    if chest_max[i] > part_max_pts[d][i] {
                        part_max_pts[d][i] = chest_max[i];
                    }
                }
            }
        }
        self.suf_pts = [[0i16; MAX_TARGETS]; 6];
        self.suf_slots = [0u8; 6];
        for d in (0..5).rev() {
            self.suf_slots[d] = self.suf_slots[d + 1].saturating_add(part_max_slots[d]);
            for i in 0..k {
                self.suf_pts[d][i] = self.suf_pts[d + 1][i].saturating_add(part_max_pts[d][i]);
            }
        }

        if self.pruned.iter().any(|v| v.is_empty()) {
            self.status = SolverStatus::Done;
            return;
        }

        self.depth = 0;
        self.stack[0] = DfsFrame {
            cand_cursor: 0,
            used_slots: query.weapon_slots,
            torso_up_cnt: 0,
            cur_def: 0,
            cur_pts: [0; MAX_TARGETS],
        };
        self.status = SolverStatus::Running;
    }
}

fn piece_eff_score(c: &CandArmor, k: usize, best_ratio_x12: &[u16; MAX_TARGETS]) -> i32 {
    let mut sc: i32 = (c.slots as i32) * 12;
    for i in 0..k {
        let v = c.vec[i] as i32;
        if v > 0 {
            let w = if best_ratio_x12[i] == 0 {
                24
            } else {
                (144 / (best_ratio_x12[i] as i32)).max(4)
            };
            sc += v * w;
        }
    }
    sc
}

/// 严格复刻 `main+0x14bba8` 与 `main+0x4d3080` 的护石合法性与稀有度判定。
/// 返回 `Some(amulet_id)`（`1..=10`）表示 100% 合法，`None` 表示不合法。
pub fn compute_legal_amulet_id(
    db: &Database,
    tier: u8,
    s1: u8,
    p1: i8,
    s2: u8,
    p2: i8,
    slots: u8,
) -> Option<u8> {
    if tier > 3 || slots > 3 {
        return None;
    }
    if s1 == 0 && s2 != 0 {
        return None;
    }
    if s1 != 0 && s1 == s2 {
        return None;
    }
    let mut score: f32 = 0.0;
    if s1 != 0 {
        let (mn1, mx1) = db.amulet_skill_range(tier * 2, s1)?;
        if p1 == 0 || p1 < mn1 || p1 > mx1 {
            return None;
        }
        if p1 > 0 && mx1 > 0 {
            score += (p1 as f32) / ((mx1 as f32) / 10.0);
        }
    }
    if s2 != 0 {
        let (mn2, mx2) = db.amulet_skill_range(tier * 2 + 1, s2)?;
        if p2 == 0 || p2 < mn2 || p2 > mx2 {
            return None;
        }
        if p2 > 0 && mx2 > 0 {
            score += (p2 as f32) / ((mx2 as f32) / 10.0);
        }
    }
    let clamped = if score < 0.0 {
        0.0
    } else if score > 20.0 {
        20.0
    } else {
        score
    };
    let row = (clamped as usize).min(20);
    if db.amulet_slots[tier as usize][row][slots as usize] == 0 {
        return None;
    }
    let final_s = clamped + (slots as f32) * 2.0;
    let aid = match tier {
        0 => if final_s < 8.0 { 1 } else { 2 },
        1 => if final_s < 8.0 { 3 } else { 4 },
        2 => {
            if final_s < 8.0 {
                5
            } else if final_s < 13.0 {
                6
            } else {
                7
            }
        }
        _ => {
            if final_s < 8.0 {
                8
            } else if final_s < 13.0 {
                9
            } else {
                10
            }
        }
    };
    Some(aid)
}

/// 针对选定目标技能集合动态合成所有帕累托最优合法护石。
fn synthesize_pareto_charms(db: &Database, targets: &[u8]) -> Vec<CandCharm> {
    let k = targets.len();
    let mut raw: Vec<CandCharm> = Vec::new();

    for tier in [3u8, 2, 1, 0] {
        let t1 = tier * 2;
        let t2 = tier * 2 + 1;

        // 找一个不在 targets 里的良性 pool1 技能（用于只出现在 pool2 的技能或纯 3 孔护石）
        let benign_s1 = db
            .amulet_skills
            .iter()
            .find(|e| e.table_idx == t1 && e.max_pts > 0 && !targets.contains(&e.skill_id))
            .map(|e| e.skill_id);

        // 1. 单技能护石（pool1）
        for i in 0..k {
            let s1 = targets[i];
            if let Some((_, mx1)) = db.amulet_skill_range(t1, s1) {
                if mx1 > 0 {
                    for sl in [3u8, 2, 1, 0] {
                        if let Some(aid) = compute_legal_amulet_id(db, tier, s1, mx1, 0, 0, sl) {
                            let mut v = [0i8; MAX_TARGETS];
                            v[i] = mx1;
                            raw.push(CandCharm {
                                charm: LegalCharm {
                                    tier,
                                    amulet_id: aid,
                                    s1,
                                    p1: mx1,
                                    s2: 0,
                                    p2: 0,
                                    slots: sl,
                                },
                                vec: v,
                            });
                            break;
                        }
                    }
                }
            }
        }

        // 2. 单技能护石（仅在 pool2，搭配良性 skill1 +1）
        if let Some(bs1) = benign_s1 {
            for j in 0..k {
                let s2 = targets[j];
                if let Some((_, mx2)) = db.amulet_skill_range(t2, s2) {
                    if mx2 > 0 {
                        for sl in [3u8, 2, 1, 0] {
                            if let Some(aid) = compute_legal_amulet_id(db, tier, bs1, 1, s2, mx2, sl) {
                                let mut v = [0i8; MAX_TARGETS];
                                v[j] = mx2;
                                raw.push(CandCharm {
                                    charm: LegalCharm {
                                        tier,
                                        amulet_id: aid,
                                        s1: bs1,
                                        p1: 1,
                                        s2,
                                        p2: mx2,
                                        slots: sl,
                                    },
                                    vec: v,
                                });
                                break;
                            }
                        }
                    }
                }
            }
        }

        // 3. 双技能护石（pool1 × pool2）
        for i in 0..k {
            let s1 = targets[i];
            let Some((_, mx1)) = db.amulet_skill_range(t1, s1) else {
                continue;
            };
            if mx1 <= 0 {
                continue;
            }
            for j in 0..k {
                if i == j {
                    continue;
                }
                let s2 = targets[j];
                let Some((_, mx2)) = db.amulet_skill_range(t2, s2) else {
                    continue;
                };
                if mx2 <= 0 {
                    continue;
                }
                for sl in [3u8, 2, 1, 0] {
                    if let Some(aid) = compute_legal_amulet_id(db, tier, s1, mx1, s2, mx2, sl) {
                        let mut v = [0i8; MAX_TARGETS];
                        v[i] = mx1;
                        v[j] = mx2;
                        raw.push(CandCharm {
                            charm: LegalCharm {
                                tier,
                                amulet_id: aid,
                                s1,
                                p1: mx1,
                                s2,
                                p2: mx2,
                                slots: sl,
                            },
                            vec: v,
                        });
                        break;
                    }
                }
            }
        }
    }

    // 兜底：纯 3 孔合法风化护石（目标全为二名魂等无法出现在护石上的技能时必备）
    if let Some(bs1) = db
        .amulet_skills
        .iter()
        .find(|e| e.table_idx == 6 && e.max_pts > 0 && !targets.contains(&e.skill_id))
        .map(|e| e.skill_id)
    {
        if let Some(aid) = compute_legal_amulet_id(db, 3, bs1, 1, 0, 0, 3) {
            raw.push(CandCharm {
                charm: LegalCharm {
                    tier: 3,
                    amulet_id: aid,
                    s1: bs1,
                    p1: 1,
                    s2: 0,
                    p2: 0,
                    slots: 3,
                },
                vec: [0; MAX_TARGETS],
            });
        }
    }

    // 按总收益降序排列并帕累托去支配
    raw.sort_by(|a, b| {
        let sa: i32 = a.vec[..k].iter().map(|&x| x as i32).sum::<i32>() + (a.charm.slots as i32) * 2;
        let sb: i32 = b.vec[..k].iter().map(|&x| x as i32).sum::<i32>() + (b.charm.slots as i32) * 2;
        sb.cmp(&sa)
            .then_with(|| b.charm.slots.cmp(&a.charm.slots))
            .then_with(|| b.charm.tier.cmp(&a.charm.tier))
    });

    let mut kept: Vec<CandCharm> = Vec::new();
    for c in raw {
        let mut dominated = false;
        for kc in &kept {
            if kc.charm.slots >= c.charm.slots {
                let mut ge = true;
                for i in 0..k {
                    if kc.vec[i] < c.vec[i] {
                        ge = false;
                        break;
                    }
                }
                if ge {
                    dominated = true;
                    break;
                }
            }
        }
        if !dominated {
            kept.push(c);
        }
    }
    kept
}

/// 精确装饰珠装箱求解（支持胸甲胴倍加 `torso_mult` 与护石倍化 `charm_mult`）。
fn solve_decos(
    k: usize,
    tree_ids: &[u8; MAX_TARGETS],
    deficits: &[i16; MAX_TARGETS],
    piece_slots: &[u8; 7],
    decos_by_t: &[Vec<Deco>; MAX_TARGETS],
    min_slot_cost: &[[u8; 26]; MAX_TARGETS],
    torso_mult: u8,
    charm_mult: u8,
) -> Option<([[u16; 3]; 7], [u8; 7])> {
    let mut rem = *deficits;
    if rem[..k].iter().all(|&d| d <= 0) {
        return Some(([[0; 3]; 7], [0; 7]));
    }

    let mut mults = [1u8; 7];
    if torso_mult > 1 {
        mults[2] = torso_mult; // piece 2 = 胸甲
    }
    if charm_mult > 1 {
        mults[6] = charm_mult; // piece 6 = 护石
    }

    // 优先使用带倍率的部位和大孔部位
    let mut piece_order = [0usize, 1, 2, 3, 4, 5, 6];
    piece_order.sort_by(|&a, &b| {
        mults[b]
            .cmp(&mults[a])
            .then_with(|| piece_slots[b].cmp(&piece_slots[a]))
    });

    let mut free = *piece_slots;
    let mut placed = [[0u16; 3]; 7];
    let mut counts = [0u8; 7];
    let mut steps_left: u32 = 2000;

    fn dfs(
        k: usize,
        tree_ids: &[u8; MAX_TARGETS],
        rem: &mut [i16; MAX_TARGETS],
        free: &mut [u8; 7],
        mults: &[u8; 7],
        piece_order: &[usize; 7],
        decos_by_t: &[Vec<Deco>; MAX_TARGETS],
        min_slot_cost: &[[u8; 26]; MAX_TARGETS],
        placed: &mut [[u16; 3]; 7],
        counts: &mut [u8; 7],
        depth: u8,
        steps_left: &mut u32,
    ) -> bool {
        if *steps_left == 0 {
            return false;
        }
        *steps_left -= 1;

        // 整数下界快速剪枝 + 挑出最紧急缺口技能
        let mut eff_slots: u16 = 0;
        for pi in 0..7 {
            eff_slots += (free[pi] as u16) * (mults[pi] as u16);
        }
        let mut need_slots: u16 = 0;
        let mut best_ti: Option<usize> = None;
        let mut best_score: i32 = i32::MIN;
        for i in 0..k {
            if rem[i] > 0 {
                let c = min_slot_cost[i][(rem[i] as usize).min(25)] as u16;
                if c >= INF_SLOTS as u16 {
                    return false;
                }
                need_slots += c;
                let sc = (rem[i] as i32) * 16 - (decos_by_t[i].len() as i32);
                if sc > best_score {
                    best_score = sc;
                    best_ti = Some(i);
                }
            }
        }
        let Some(ti) = best_ti else {
            return true;
        };
        // 注意：当有倍率槽时，单颗珠子消耗 slots 格却提供 mult 倍收益，已折算进 eff_slots
        if need_slots > eff_slots || depth >= 18 {
            return false;
        }

        for d in &decos_by_t[ti] {
            let mut s2_ti: Option<usize> = None;
            if d.skill2_id != 0 && d.skill2_pts != 0 {
                for j in 0..k {
                    if tree_ids[j] == d.skill2_id {
                        s2_ti = Some(j);
                        break;
                    }
                }
            }
            // 同 (free_slots, mult) 签名的部位等价，只试第一个避免对称爆炸
            let mut tried_sig: u32 = 0;
            for &pi in piece_order {
                if free[pi] < d.slots || counts[pi] >= 3 {
                    continue;
                }
                let sig_bit = ((free[pi] as u32) & 3) | (((mults[pi] as u32).min(5)) << 2);
                let mask = 1u32 << (sig_bit & 31);
                if (tried_sig & mask) != 0 {
                    continue;
                }
                tried_sig |= mask;

                let m = mults[pi] as i16;
                let slot_pos = counts[pi] as usize;
                free[pi] -= d.slots;
                placed[pi][slot_pos] = d.item_id;
                counts[pi] += 1;
                rem[ti] -= (d.skill1_pts as i16) * m;
                if let Some(j) = s2_ti {
                    rem[j] -= (d.skill2_pts as i16) * m;
                }

                if dfs(
                    k,
                    tree_ids,
                    rem,
                    free,
                    mults,
                    piece_order,
                    decos_by_t,
                    min_slot_cost,
                    placed,
                    counts,
                    depth + 1,
                    steps_left,
                ) {
                    return true;
                }

                if let Some(j) = s2_ti {
                    rem[j] += (d.skill2_pts as i16) * m;
                }
                rem[ti] += (d.skill1_pts as i16) * m;
                counts[pi] -= 1;
                placed[pi][slot_pos] = 0;
                free[pi] += d.slots;
            }
        }
        false
    }

    if dfs(
        k,
        tree_ids,
        &mut rem,
        &mut free,
        &mults,
        &piece_order,
        decos_by_t,
        min_slot_cost,
        &mut placed,
        &mut counts,
        0,
        &mut steps_left,
    ) {
        Some((placed, counts))
    } else {
        None
    }
}

/// 独立全量复验一条配装（按 MHGU 真实规则重算 206 个技能树、胴倍加、阁螳螂秘术/护石倍化、护石合法性、孔位上限），
/// 复验通过后打包成完整的 [`BuildResult`]。
fn build_and_verify(
    db: &Database,
    query: &Query,
    armor_idx: [u16; 5],
    charm: LegalCharm,
    decos: [[u16; 3]; 7],
    deco_counts: [u8; 7],
) -> Option<BuildResult> {
    // 1. 校验护石 100% 合法
    let aid = compute_legal_amulet_id(
        db,
        charm.tier,
        charm.s1,
        charm.p1,
        charm.s2,
        charm.p2,
        charm.slots,
    )?;
    if aid != charm.amulet_id {
        return None;
    }

    let mut armors: [&ArmorPiece; 5] = [&db.armors[0]; 5];
    let mut total_def: u16 = 0;
    let mut res_total = [0i16; 5];
    let mut torso_mult: i32 = 1;
    let mut cap_slots = [0u8; 7];
    cap_slots[0] = query.weapon_slots;
    cap_slots[6] = charm.slots;

    for p in 0..5 {
        let a = db.armors.get(armor_idx[p] as usize)?;
        if a.part as usize != p || !a.matches_hunter(query.is_female, query.is_gunner) {
            return None;
        }
        armors[p] = a;
        total_def = total_def.saturating_add(a.max_def);
        cap_slots[p + 1] = a.slots;
        if a.is_torso_up() {
            torso_mult += 1;
        }
        for r in 0..5 {
            res_total[r] += a.res[r] as i16;
        }
    }

    // 2. 校验每件装备插珠总孔数不越界，并累加全 206 技能树点数
    let mut pts = [0i32; 206];
    let mut used_slots_total: u16 = 0;
    let mut total_slots_cap: u16 = 0;
    let mut weapon_used_slots: u8 = 0;

    for p in 0..5 {
        let m = if p == 1 { torso_mult } else { 1 };
        let a = armors[p];
        for s in 0..(a.skill_count as usize) {
            let tid = a.skill_ids[s] as usize;
            if tid > 0 && tid < pts.len() {
                pts[tid] += (a.skill_pts[s] as i32) * m;
            }
        }
    }

    for pi in 0..7 {
        total_slots_cap += cap_slots[pi] as u16;
        let mut used_here: u8 = 0;
        let cnt = deco_counts[pi].min(3) as usize;
        for di in 0..cnt {
            let iid = decos[pi][di];
            if iid == 0 {
                continue;
            }
            let d = db.deco_by_item_id(iid)?;
            used_here = used_here.saturating_add(d.slots);
            if pi < 6 {
                let m = if pi == 2 { torso_mult } else { 1 };
                if (d.skill1_id as usize) < pts.len() && d.skill1_id != 0 {
                    pts[d.skill1_id as usize] += (d.skill1_pts as i32) * m;
                }
                if (d.skill2_id as usize) < pts.len() && d.skill2_id != 0 {
                    pts[d.skill2_id as usize] += (d.skill2_pts as i32) * m;
                }
            }
        }
        if used_here > cap_slots[pi] {
            return None;
        }
        if pi == 0 {
            weapon_used_slots = used_here;
        }
        used_slots_total += used_here as u16;
    }

    // 3. 阁螳螂规则：先判定 秘术 >= 10，若成立则 护石强化 8 -> 10 激活 护石系统加倍！
    let has_secret_arts = pts[SKILL_SECRET_ARTS as usize] >= 10;
    let mut tb_pts = pts[SKILL_TALISMAN_BOOST as usize];
    if has_secret_arts && tb_pts != 0 {
        tb_pts += 2;
    }
    let charm_mult: i32 = if tb_pts >= 10 { 2 } else { 1 };

    if (charm.s1 as usize) < pts.len() && charm.s1 != 0 {
        pts[charm.s1 as usize] += (charm.p1 as i32) * charm_mult;
    }
    if (charm.s2 as usize) < pts.len() && charm.s2 != 0 {
        pts[charm.s2 as usize] += (charm.p2 as i32) * charm_mult;
    }
    let c_cnt = deco_counts[6].min(3) as usize;
    for di in 0..c_cnt {
        let iid = decos[6][di];
        if iid == 0 {
            continue;
        }
        let d = db.deco_by_item_id(iid)?;
        if (d.skill1_id as usize) < pts.len() && d.skill1_id != 0 {
            pts[d.skill1_id as usize] += (d.skill1_pts as i32) * charm_mult;
        }
        if (d.skill2_id as usize) < pts.len() && d.skill2_id != 0 {
            pts[d.skill2_id as usize] += (d.skill2_pts as i32) * charm_mult;
        }
    }

    if has_secret_arts {
        for tid in 1..pts.len() {
            if pts[tid] != 0 {
                pts[tid] += 2;
            }
        }
    }

    // 4. 校验全部目标技能均达标
    for i in 0..query.count {
        let tid = query.tree_ids[i] as usize;
        if tid >= pts.len() || pts[tid] < query.req_pts[i] as i32 {
            return None;
        }
    }

    // 5. 汇总所有发动技能（含额外附赠和负面）
    let mut activated_skills = Vec::new();
    let mut has_negative = false;
    for tid in 1..db.skill_trees.len().min(pts.len()) {
        if pts[tid] == 0 {
            continue;
        }
        let (sid, is_neg) = db.activated_skill_for_points(tid as u8, pts[tid]);
        if sid != 0 {
            if is_neg {
                has_negative = true;
            }
            activated_skills.push((sid, is_neg));
        }
    }

    Some(BuildResult {
        armor_idx,
        charm,
        decos,
        deco_counts,
        total_def,
        free_slots: total_slots_cap.saturating_sub(used_slots_total) as u8,
        weapon_used_slots,
        res_total,
        activated_skills,
        has_negative,
    })
}

// =========================================================================
// 追加检索（Extra Skill Search）：检查在当前已选技能基础上还能额外发动哪些技能
// =========================================================================

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExtraSearchStatus {
    Idle,
    Running,
    Done,
}

#[derive(Clone, Copy)]
pub struct ExtraSkillHit {
    pub tree_id: u8,
    pub req_pts: i8,
    pub skill_id: u16,
    pub category: u8,
    pub is_upgrade: bool,
}

#[derive(Clone, Copy)]
struct ExtraCandidate {
    tree_id: u8,
    req_pts: i8,
    skill_id: u16,
    category: u8,
    /// `Some(i)` 表示升级当前已选的第 `i` 个技能树；`None` 表示追加新技能树。
    existing_slot: Option<u8>,
}

struct CachedBaseBuild {
    armor_idx: [u16; 5],
    charm: LegalCharm,
    decos: [[u16; 3]; 7],
    deco_counts: [u8; 7],
    rem_slots: [u8; 7],
    torso_mult: u8,
    charm_mult: u8,
    has_secret_arts: bool,
    eff_free_slots: u8,
    pts_after_all: [i16; 206],
}

pub struct ExtraSkillSession {
    pub status: ExtraSearchStatus,
    pub total_candidates: usize,
    pub tested_candidates: usize,
    pub hits: Vec<ExtraSkillHit>,

    base_query: Query,
    candidates: Vec<ExtraCandidate>,
    cursor: usize,
    already_max_pts: [i8; 206],
    failed_trees: [bool; 206],
    cached_bases: Vec<CachedBaseBuild>,

    // 预计算的可复用上下文（在 start() 一次构建，避免 200+ 次重复扫描）
    filtered_armors: [Vec<u16>; 5],
    neset_idx: [Option<u16>; 5],
    base_decos_by_t: [Vec<Deco>; MAX_TARGETS],
    base_min_slot_cost: [[u8; 26]; MAX_TARGETS],
    base_best_ratio_x12: [u16; MAX_TARGETS],
    base_charms: Vec<CandCharm>,

    // 当前正在推进的深度探测（单解快速终止）
    probe_active: Option<ExtraCandidate>,
    probe_solver: SolverSession,
}

impl ExtraSkillSession {
    pub fn new() -> Self {
        Self {
            status: ExtraSearchStatus::Idle,
            total_candidates: 0,
            tested_candidates: 0,
            hits: Vec::new(),
            base_query: Query::empty(),
            candidates: Vec::new(),
            cursor: 0,
            already_max_pts: [0; 206],
            failed_trees: [false; 206],
            cached_bases: Vec::new(),
            filtered_armors: [const { Vec::new() }; 5],
            neset_idx: [None; 5],
            base_decos_by_t: [const { Vec::new() }; MAX_TARGETS],
            base_min_slot_cost: [[INF_SLOTS; 26]; MAX_TARGETS],
            base_best_ratio_x12: [0; MAX_TARGETS],
            base_charms: Vec::new(),
            probe_active: None,
            probe_solver: SolverSession::new(),
        }
    }

    pub fn reset(&mut self) {
        self.status = ExtraSearchStatus::Idle;
        self.total_candidates = 0;
        self.tested_candidates = 0;
        self.hits.clear();
        self.candidates.clear();
        self.cursor = 0;
        self.already_max_pts = [0; 206];
        self.failed_trees = [false; 206];
        self.cached_bases.clear();
        self.probe_active = None;
        self.probe_solver.reset();
    }

    /// 在一次成功配装之后启动增量追加检索：扫描所有可升级的已选技能与可追加的新技能。
    pub fn start(&mut self, db: &Database, base_query: Query, base_results: &[BuildResult]) {
        self.reset();
        self.base_query = base_query;
        let k = base_query.count.min(MAX_TARGETS);
        if k == 0 || base_results.is_empty() {
            self.status = ExtraSearchStatus::Done;
            return;
        }

        // 1. 收集当前全部配装中已免费附带发动的最高技能档位（Instant Hit #1）
        for res in base_results {
            for &(sid, is_neg) in &res.activated_skills {
                if is_neg {
                    continue;
                }
                if let Some(sa) = db.skill_acts.iter().find(|x| x.skill_id == sid) {
                    let tid = sa.tree_id as usize;
                    if tid < self.already_max_pts.len() && sa.req_pts > self.already_max_pts[tid] {
                        self.already_max_pts[tid] = sa.req_pts;
                    }
                }
            }
        }

        // 2. 缓存剩余空孔最多的至多 16 套基础配装，用于微秒级插珠快速命中（Instant Hit #2）
        let mut order: Vec<usize> = (0..base_results.len()).collect();
        order.sort_by(|&a, &b| {
            base_results[b]
                .free_slots
                .cmp(&base_results[a].free_slots)
                .then_with(|| base_results[b].total_def.cmp(&base_results[a].total_def))
        });
        for &ri in order.iter().take(MAX_CACHED_BASE) {
            if let Some(cb) = build_cached_base(db, &base_query, &base_results[ri]) {
                if cb.eff_free_slots > 0 {
                    self.cached_bases.push(cb);
                }
            }
        }

        // 3. 预计算基础目标装饰珠表、预过滤防具池与基础帕累托护石（整个追加检索只算一次）
        for i in 0..MAX_TARGETS {
            self.base_decos_by_t[i].clear();
            self.base_min_slot_cost[i] = [INF_SLOTS; 26];
            self.base_min_slot_cost[i][0] = 0;
            self.base_best_ratio_x12[i] = 0;
        }
        for i in 0..k {
            let (decos, dp, ratio) = build_deco_dp_for_tree(db, base_query.tree_ids[i]);
            self.base_decos_by_t[i] = decos;
            self.base_min_slot_cost[i] = dp;
            self.base_best_ratio_x12[i] = ratio;
        }
        self.base_charms = synthesize_pareto_charms(db, &base_query.tree_ids[..k]);

        for p in 0..5 {
            self.filtered_armors[p].clear();
            self.neset_idx[p] = None;
        }
        for (idx, a) in db.armors.iter().enumerate() {
            if !a.matches_hunter(base_query.is_female, base_query.is_gunner) {
                continue;
            }
            if !base_query.include_deviants && a.is_deviant() {
                continue;
            }
            let part = a.part as usize;
            if part >= 5 {
                continue;
            }
            if a.is_neset() {
                let replace = match self.neset_idx[part] {
                    None => true,
                    Some(prev) => a.max_def > db.armors[prev as usize].max_def,
                };
                if replace {
                    self.neset_idx[part] = Some(idx as u16);
                }
            }
            self.filtered_armors[part].push(idx as u16);
        }

        // 4. 构造全部候选追加技能（按「可升级优先 → 类别 → 技能树 → 档位升序」排列，保证单调性跳过）
        for sa in &db.skill_acts {
            if sa.is_negative || sa.tree_id == 0 || sa.tree_id == SKILL_TORSO_UP {
                continue;
            }
            let mut existing_slot: Option<u8> = None;
            for i in 0..k {
                if base_query.tree_ids[i] == sa.tree_id {
                    existing_slot = Some(i as u8);
                    break;
                }
            }
            if let Some(slot) = existing_slot {
                if sa.req_pts <= base_query.req_pts[slot as usize] {
                    continue;
                }
                self.candidates.push(ExtraCandidate {
                    tree_id: sa.tree_id,
                    req_pts: sa.req_pts,
                    skill_id: sa.skill_id,
                    category: sa.category,
                    existing_slot: Some(slot),
                });
            } else if k < MAX_TARGETS {
                self.candidates.push(ExtraCandidate {
                    tree_id: sa.tree_id,
                    req_pts: sa.req_pts,
                    skill_id: sa.skill_id,
                    category: sa.category,
                    existing_slot: None,
                });
            }
        }
        // 同技能树按 req_pts 升序：低档位不可行时直接跳过更高档位
        self.candidates.sort_by(|a, b| {
            b.existing_slot
                .is_some()
                .cmp(&a.existing_slot.is_some())
                .then_with(|| a.category.cmp(&b.category))
                .then_with(|| a.tree_id.cmp(&b.tree_id))
                .then_with(|| a.req_pts.cmp(&b.req_pts))
        });
        self.total_candidates = self.candidates.len();
        self.status = if self.total_candidates == 0 {
            ExtraSearchStatus::Done
        } else {
            ExtraSearchStatus::Running
        };
    }

    /// 每帧增量推进追加检索（每帧预算约 2500 节点，保证 60 FPS 不卡顿）。
    pub fn step(&mut self, db: &Database, node_budget: u32) {
        if self.status != ExtraSearchStatus::Running {
            return;
        }
        let mut budget = node_budget;

        while budget > 0 {
            // 若当前有深度探测正在运行，先推进它
            if let Some(cand) = self.probe_active {
                let before = self.probe_solver.nodes_visited;
                self.probe_solver.step(db, budget);
                let spent = self.probe_solver.nodes_visited.saturating_sub(before).max(1);
                budget = budget.saturating_sub(spent);

                if self.probe_solver.status == SolverStatus::Done {
                    if !self.probe_solver.results.is_empty() {
                        self.push_hit(cand);
                    } else if (cand.tree_id as usize) < self.failed_trees.len() {
                        self.failed_trees[cand.tree_id as usize] = true;
                    }
                    self.probe_active = None;
                    self.tested_candidates += 1;
                }
                continue;
            }

            if self.cursor >= self.candidates.len() {
                self.status = ExtraSearchStatus::Done;
                return;
            }

            let cand = self.candidates[self.cursor];
            self.cursor += 1;
            let tid = cand.tree_id as usize;

            // 单调性剪枝：同技能树低档位已判定无解，高档位必然无解
            if tid < self.failed_trees.len() && self.failed_trees[tid] {
                self.tested_candidates += 1;
                continue;
            }

            // Instant Hit #1：现有 80 套中已有套装免费附带发动了该技能（或更高档）
            if tid < self.already_max_pts.len() && self.already_max_pts[tid] >= cand.req_pts {
                self.push_hit(cand);
                self.tested_candidates += 1;
                budget = budget.saturating_sub(8);
                continue;
            }

            // 未勾选二名防具时，二名专属技能不可能通过新装备凑出
            if !self.base_query.include_deviants {
                if let Some(st) = db.skill_trees.get(tid) {
                    if st.deviant_flag != 0 {
                        if tid < self.failed_trees.len() {
                            self.failed_trees[tid] = true;
                        }
                        self.tested_candidates += 1;
                        budget = budget.saturating_sub(8);
                        continue;
                    }
                }
            }

            let (probe_q, extra_slot, is_upgrade) = build_probe_query(&self.base_query, cand);
            let (extra_decos, extra_min_cost, extra_ratio_x12) =
                build_deco_dp_for_tree(db, cand.tree_id);

            // Instant Hit #2：直接尝试在现有高空孔基础套装里插珠凑出该技能（微秒级 + 独立复验）
            if !extra_decos.is_empty()
                && try_instant_socket_on_bases(
                    db,
                    &probe_q,
                    &self.cached_bases,
                    cand.tree_id,
                    cand.req_pts,
                    &extra_decos,
                    &extra_min_cost,
                )
            {
                self.push_hit(cand);
                self.tested_candidates += 1;
                budget = budget.saturating_sub(80);
                continue;
            }

            // 全量换装 + 合法护石单解快速探测（优先阁螳螂快速通道，未命中再入 Path B 分支限界）
            let base_k = self.base_query.count.min(MAX_TARGETS);
            self.probe_solver.start_probe(
                db,
                probe_q,
                &self.filtered_armors,
                &self.neset_idx,
                &self.base_decos_by_t,
                &self.base_min_slot_cost,
                &self.base_best_ratio_x12,
                base_k,
                extra_slot,
                &extra_decos,
                &extra_min_cost,
                extra_ratio_x12,
                &self.base_charms,
                is_upgrade,
            );
            budget = budget.saturating_sub(400);

            if self.probe_solver.status == SolverStatus::Done {
                if !self.probe_solver.results.is_empty() {
                    self.push_hit(cand);
                } else if tid < self.failed_trees.len() {
                    self.failed_trees[tid] = true;
                }
                self.tested_candidates += 1;
            } else {
                self.probe_active = Some(cand);
            }
        }
    }

    fn push_hit(&mut self, cand: ExtraCandidate) {
        self.hits.push(ExtraSkillHit {
            tree_id: cand.tree_id,
            req_pts: cand.req_pts,
            skill_id: cand.skill_id,
            category: cand.category,
            is_upgrade: cand.existing_slot.is_some(),
        });
    }
}

fn build_probe_query(base: &Query, cand: ExtraCandidate) -> (Query, usize, bool) {
    let mut q = *base;
    if let Some(slot) = cand.existing_slot {
        let idx = (slot as usize).min(MAX_TARGETS - 1);
        q.req_pts[idx] = cand.req_pts;
        (q, idx, true)
    } else {
        let idx = q.count.min(MAX_TARGETS - 1);
        q.tree_ids[idx] = cand.tree_id;
        q.req_pts[idx] = cand.req_pts;
        q.count = (idx + 1).min(MAX_TARGETS);
        (q, idx, false)
    }
}

fn build_deco_dp_for_tree(db: &Database, tid: u8) -> (Vec<Deco>, [u8; 26], u16) {
    let mut decos = Vec::new();
    let mut best_ratio: u16 = 0;
    for d in &db.decos {
        if d.skill1_id == tid && d.skill1_pts > 0 {
            decos.push(*d);
            let r = ((d.skill1_pts as u16) * 12) / (d.slots as u16);
            if r > best_ratio {
                best_ratio = r;
            }
        }
    }
    decos.sort_by(|a, b| {
        b.skill1_pts
            .cmp(&a.skill1_pts)
            .then_with(|| a.slots.cmp(&b.slots))
            .then_with(|| (b.skill2_pts >= 0).cmp(&(a.skill2_pts >= 0)))
    });
    let mut dp = [INF_SLOTS; 26];
    dp[0] = 0;
    for d in &decos {
        let p = d.skill1_pts as usize;
        for v in 1..26usize {
            let prev = v.saturating_sub(p);
            let cand = dp[prev].saturating_add(d.slots);
            if cand < dp[v] {
                dp[v] = cand;
            }
        }
    }
    for v in (0..25usize).rev() {
        if dp[v + 1] < dp[v] {
            dp[v] = dp[v + 1];
        }
    }
    (decos, dp, best_ratio)
}

/// 仅针对新增目标技能 `targets[extra_slot]` 增量补充帕累托合法护石（`O(k)` 复杂度）。
fn synthesize_pareto_charms_incremental(
    db: &Database,
    base_charms: &[CandCharm],
    targets: &[u8],
    extra_slot: usize,
) -> Vec<CandCharm> {
    let k = targets.len();
    let extra_tid = targets[extra_slot];
    let mut raw: Vec<CandCharm> = Vec::with_capacity(base_charms.len() + 32);

    // 复用基础护石，并补填其在 extra_slot 上的潜在点数
    for &c in base_charms {
        let mut nc = c;
        let mut ep: i8 = 0;
        if nc.charm.s1 == extra_tid {
            ep = ep.saturating_add(nc.charm.p1);
        }
        if nc.charm.s2 == extra_tid {
            ep = ep.saturating_add(nc.charm.p2);
        }
        nc.vec[extra_slot] = ep;
        raw.push(nc);
    }

    for tier in [3u8, 2, 1, 0] {
        let t1 = tier * 2;
        let t2 = tier * 2 + 1;

        let benign_s1 = db
            .amulet_skills
            .iter()
            .find(|e| e.table_idx == t1 && e.max_pts > 0 && !targets.contains(&e.skill_id))
            .map(|e| e.skill_id);

        // 1. 单技能 extra_tid 在 pool1
        if let Some((_, mx1)) = db.amulet_skill_range(t1, extra_tid) {
            if mx1 > 0 {
                for sl in [3u8, 2, 1, 0] {
                    if let Some(aid) = compute_legal_amulet_id(db, tier, extra_tid, mx1, 0, 0, sl) {
                        let mut v = [0i8; MAX_TARGETS];
                        v[extra_slot] = mx1;
                        raw.push(CandCharm {
                            charm: LegalCharm {
                                tier,
                                amulet_id: aid,
                                s1: extra_tid,
                                p1: mx1,
                                s2: 0,
                                p2: 0,
                                slots: sl,
                            },
                            vec: v,
                        });
                        break;
                    }
                }
                // 3a. 双技能 (extra_tid, targets[j])
                for j in 0..k {
                    if j == extra_slot {
                        continue;
                    }
                    let s2 = targets[j];
                    let Some((_, mx2)) = db.amulet_skill_range(t2, s2) else {
                        continue;
                    };
                    if mx2 <= 0 {
                        continue;
                    }
                    for sl in [3u8, 2, 1, 0] {
                        if let Some(aid) =
                            compute_legal_amulet_id(db, tier, extra_tid, mx1, s2, mx2, sl)
                        {
                            let mut v = [0i8; MAX_TARGETS];
                            v[extra_slot] = mx1;
                            v[j] = mx2;
                            raw.push(CandCharm {
                                charm: LegalCharm {
                                    tier,
                                    amulet_id: aid,
                                    s1: extra_tid,
                                    p1: mx1,
                                    s2,
                                    p2: mx2,
                                    slots: sl,
                                },
                                vec: v,
                            });
                            break;
                        }
                    }
                }
            }
        }

        // 2 & 3b. extra_tid 在 pool2（单技能配良性 pool1 + 双技能 (targets[i], extra_tid)）
        if let Some((_, mx2)) = db.amulet_skill_range(t2, extra_tid) {
            if mx2 > 0 {
                if let Some(bs1) = benign_s1 {
                    for sl in [3u8, 2, 1, 0] {
                        if let Some(aid) =
                            compute_legal_amulet_id(db, tier, bs1, 1, extra_tid, mx2, sl)
                        {
                            let mut v = [0i8; MAX_TARGETS];
                            v[extra_slot] = mx2;
                            raw.push(CandCharm {
                                charm: LegalCharm {
                                    tier,
                                    amulet_id: aid,
                                    s1: bs1,
                                    p1: 1,
                                    s2: extra_tid,
                                    p2: mx2,
                                    slots: sl,
                                },
                                vec: v,
                            });
                            break;
                        }
                    }
                }
                for i in 0..k {
                    if i == extra_slot {
                        continue;
                    }
                    let s1 = targets[i];
                    let Some((_, mx1)) = db.amulet_skill_range(t1, s1) else {
                        continue;
                    };
                    if mx1 <= 0 {
                        continue;
                    }
                    for sl in [3u8, 2, 1, 0] {
                        if let Some(aid) =
                            compute_legal_amulet_id(db, tier, s1, mx1, extra_tid, mx2, sl)
                        {
                            let mut v = [0i8; MAX_TARGETS];
                            v[i] = mx1;
                            v[extra_slot] = mx2;
                            raw.push(CandCharm {
                                charm: LegalCharm {
                                    tier,
                                    amulet_id: aid,
                                    s1,
                                    p1: mx1,
                                    s2: extra_tid,
                                    p2: mx2,
                                    slots: sl,
                                },
                                vec: v,
                            });
                            break;
                        }
                    }
                }
            }
        }
    }

    raw.sort_by(|a, b| {
        let sa: i32 = a.vec[..k].iter().map(|&x| x as i32).sum::<i32>() + (a.charm.slots as i32) * 2;
        let sb: i32 = b.vec[..k].iter().map(|&x| x as i32).sum::<i32>() + (b.charm.slots as i32) * 2;
        sb.cmp(&sa)
            .then_with(|| b.charm.slots.cmp(&a.charm.slots))
            .then_with(|| b.charm.tier.cmp(&a.charm.tier))
    });

    let mut kept: Vec<CandCharm> = Vec::new();
    for c in raw {
        let mut dominated = false;
        for kc in &kept {
            if kc.charm.slots >= c.charm.slots {
                let mut ge = true;
                for i in 0..k {
                    if kc.vec[i] < c.vec[i] {
                        ge = false;
                        break;
                    }
                }
                if ge {
                    dominated = true;
                    break;
                }
            }
        }
        if !dominated {
            kept.push(c);
        }
    }
    kept
}

fn build_cached_base(db: &Database, query: &Query, res: &BuildResult) -> Option<CachedBaseBuild> {
    let mut cap_slots = [0u8; 7];
    cap_slots[0] = query.weapon_slots;
    cap_slots[6] = res.charm.slots;
    let mut torso_mult: u8 = 1;
    let mut pts = [0i32; 206];

    for p in 0..5 {
        let a = db.armors.get(res.armor_idx[p] as usize)?;
        cap_slots[p + 1] = a.slots;
        if a.is_torso_up() {
            torso_mult = torso_mult.saturating_add(1);
        }
    }
    for p in 0..5 {
        let a = db.armors.get(res.armor_idx[p] as usize)?;
        let m = if p == 1 { torso_mult as i32 } else { 1 };
        for s in 0..(a.skill_count as usize) {
            let tid = a.skill_ids[s] as usize;
            if tid > 0 && tid < pts.len() {
                pts[tid] += (a.skill_pts[s] as i32) * m;
            }
        }
    }

    let mut rem_slots = [0u8; 7];
    for pi in 0..7 {
        let mut used_here: u8 = 0;
        let cnt = res.deco_counts[pi].min(3) as usize;
        for di in 0..cnt {
            let iid = res.decos[pi][di];
            if iid == 0 {
                continue;
            }
            let d = db.deco_by_item_id(iid)?;
            used_here = used_here.saturating_add(d.slots);
            if pi < 6 {
                let m = if pi == 2 { torso_mult as i32 } else { 1 };
                if d.skill1_id != 0 && (d.skill1_id as usize) < pts.len() {
                    pts[d.skill1_id as usize] += (d.skill1_pts as i32) * m;
                }
                if d.skill2_id != 0 && (d.skill2_id as usize) < pts.len() {
                    pts[d.skill2_id as usize] += (d.skill2_pts as i32) * m;
                }
            }
        }
        rem_slots[pi] = cap_slots[pi].saturating_sub(used_here);
    }

    let has_secret_arts = pts[SKILL_SECRET_ARTS as usize] >= 10;
    let mut tb_pts = pts[SKILL_TALISMAN_BOOST as usize];
    if has_secret_arts && tb_pts != 0 {
        tb_pts += 2;
    }
    let charm_mult: u8 = if tb_pts >= 10 { 2 } else { 1 };

    if res.charm.s1 != 0 && (res.charm.s1 as usize) < pts.len() {
        pts[res.charm.s1 as usize] += (res.charm.p1 as i32) * (charm_mult as i32);
    }
    if res.charm.s2 != 0 && (res.charm.s2 as usize) < pts.len() {
        pts[res.charm.s2 as usize] += (res.charm.p2 as i32) * (charm_mult as i32);
    }
    let c_cnt = res.deco_counts[6].min(3) as usize;
    for di in 0..c_cnt {
        let iid = res.decos[6][di];
        if iid == 0 {
            continue;
        }
        let d = db.deco_by_item_id(iid)?;
        if d.skill1_id != 0 && (d.skill1_id as usize) < pts.len() {
            pts[d.skill1_id as usize] += (d.skill1_pts as i32) * (charm_mult as i32);
        }
        if d.skill2_id != 0 && (d.skill2_id as usize) < pts.len() {
            pts[d.skill2_id as usize] += (d.skill2_pts as i32) * (charm_mult as i32);
        }
    }
    if has_secret_arts {
        for tid in 1..pts.len() {
            if pts[tid] != 0 {
                pts[tid] += 2;
            }
        }
    }

    let mut eff_free: u16 = 0;
    for pi in 0..7 {
        let m = if pi == 2 {
            torso_mult as u16
        } else if pi == 6 {
            charm_mult as u16
        } else {
            1
        };
        eff_free += (rem_slots[pi] as u16) * m;
    }
    let mut pts_i16 = [0i16; 206];
    for i in 0..206 {
        pts_i16[i] = pts[i].clamp(i16::MIN as i32, i16::MAX as i32) as i16;
    }

    Some(CachedBaseBuild {
        armor_idx: res.armor_idx,
        charm: res.charm,
        decos: res.decos,
        deco_counts: res.deco_counts,
        rem_slots,
        torso_mult,
        charm_mult,
        has_secret_arts,
        eff_free_slots: eff_free.min(255) as u8,
        pts_after_all: pts_i16,
    })
}

fn try_instant_socket_on_bases(
    db: &Database,
    probe_q: &Query,
    bases: &[CachedBaseBuild],
    extra_tid: u8,
    extra_req: i8,
    extra_decos: &[Deco],
    extra_min_cost: &[u8; 26],
) -> bool {
    let tid = extra_tid as usize;
    if tid >= 206 {
        return false;
    }
    let mut t_arr = [0u8; MAX_TARGETS];
    t_arr[0] = extra_tid;
    let mut decos_arr: [Vec<Deco>; MAX_TARGETS] = [const { Vec::new() }; MAX_TARGETS];
    decos_arr[0].extend_from_slice(extra_decos);
    let mut dp_arr = [[INF_SLOTS; 26]; MAX_TARGETS];
    dp_arr[0] = *extra_min_cost;

    for b in bases {
        let cur = b.pts_after_all[tid];
        let deficit = if cur >= extra_req as i16 {
            0
        } else if cur == 0 && b.has_secret_arts {
            ((extra_req as i16) - 2).max(1)
        } else {
            (extra_req as i16) - cur
        };
        if deficit <= 0 {
            if let Some(v) = build_and_verify(db, probe_q, b.armor_idx, b.charm, b.decos, b.deco_counts) {
                if !probe_q.avoid_negative || !v.has_negative {
                    return true;
                }
            }
            continue;
        }
        let min_c = extra_min_cost[(deficit as usize).min(25)];
        if min_c >= INF_SLOTS || min_c > b.eff_free_slots {
            continue;
        }
        let mut def_arr = [0i16; MAX_TARGETS];
        def_arr[0] = deficit;
        if let Some((add_decos, add_cnts)) = solve_decos(
            1,
            &t_arr,
            &def_arr,
            &b.rem_slots,
            &decos_arr,
            &dp_arr,
            b.torso_mult,
            b.charm_mult,
        ) {
            let mut merged_decos = b.decos;
            let mut merged_cnts = b.deco_counts;
            let mut ok = true;
            for pi in 0..7 {
                let ac = add_cnts[pi] as usize;
                for di in 0..ac {
                    let pos = merged_cnts[pi] as usize;
                    if pos >= 3 {
                        ok = false;
                        break;
                    }
                    merged_decos[pi][pos] = add_decos[pi][di];
                    merged_cnts[pi] += 1;
                }
                if !ok {
                    break;
                }
            }
            if ok {
                if let Some(v) = build_and_verify(db, probe_q, b.armor_idx, b.charm, merged_decos, merged_cnts) {
                    if !probe_q.avoid_negative || !v.has_negative {
                        return true;
                    }
                }
            }
        }
    }
    false
}
