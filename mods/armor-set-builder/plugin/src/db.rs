//! `app:/nativeNX/armor_set_builder/db.bin`（`ASB1` 二进制配装数据库）安全读取与访问。
//!
//! 所有防具、装饰珠、技能、合法护石规则与中英文本都存放在 RomFS 中，
//! 打开配装器时按需加载到堆（约 420 KB），避免增大 `.nro` 体积或常驻占用 Switch 共享堆。

use alloc::ffi::CString;
use alloc::vec;
use alloc::vec::Vec;
use core::ffi::CStr;

use forge::log::prelude::*;
use forge::mt::fs::{MtFile, OpenMode};
use forge::mt::object::Object;

pub const DB_PATH: &CStr = c"app:/nativeNX/armor_set_builder/db.bin";
pub const DB_MAGIC: [u8; 4] = *b"ASB1";
pub const DB_VERSION: u32 = 1;
const MAX_DB_BYTES: usize = 2 * 1024 * 1024; // 2 MB 安全上限

pub const SKILL_TORSO_UP: u8 = 203;
pub const SKILL_SECRET_ARTS: u8 = 204;
pub const SKILL_TALISMAN_BOOST: u8 = 205;
pub const NUM_CATEGORIES: usize = 8;

pub const FLAG_MALE: u8 = 1 << 0;
pub const FLAG_FEMALE: u8 = 1 << 1;
pub const FLAG_BLADE: u8 = 1 << 2;
pub const FLAG_GUNNER: u8 = 1 << 3;
pub const FLAG_TORSO_UP: u8 = 1 << 4;
pub const FLAG_NESET: u8 = 1 << 5;
pub const FLAG_DEVIANT: u8 = 1 << 6;

#[allow(dead_code)]
#[derive(Clone, Copy)]
pub struct SkillTree {
    pub id: u8,
    pub category: u8,
    pub deviant_flag: u8,
    /// `-20, -15, -10, +10, +15, +20, +25` 对应发动技能 ID（0 = 无）。
    pub thresholds: [u16; 7],
    pub name_chs_off: u32,
    pub name_eng_off: u32,
}

#[allow(dead_code)]
#[derive(Clone, Copy)]
pub struct SkillAct {
    pub skill_id: u16,
    pub tree_id: u8,
    pub req_pts: i8,
    pub category: u8,
    pub is_negative: bool,
    pub name_chs_off: u32,
    pub name_eng_off: u32,
}

#[allow(dead_code)]
#[derive(Clone, Copy)]
pub struct ArmorPiece {
    pub series_id: u16,
    pub max_def: u16,
    pub part: u8,
    pub slots: u8,
    pub flags: u8,
    pub max_level_0based: u8,
    pub rarity: u8,
    pub skill_count: u8,
    pub res: [i8; 5],
    pub skill_ids: [u8; 5],
    pub skill_pts: [i8; 5],
    pub name_chs_off: u32,
    pub name_eng_off: u32,
}

impl ArmorPiece {
    #[inline]
    pub fn is_torso_up(&self) -> bool {
        (self.flags & FLAG_TORSO_UP) != 0
    }

    #[inline]
    pub fn is_neset(&self) -> bool {
        (self.flags & FLAG_NESET) != 0
    }

    #[inline]
    pub fn is_deviant(&self) -> bool {
        (self.flags & FLAG_DEVIANT) != 0
    }

    #[inline]
    pub fn matches_hunter(&self, is_female: bool, is_gunner: bool) -> bool {
        let g = if is_female { FLAG_FEMALE } else { FLAG_MALE };
        let c = if is_gunner { FLAG_GUNNER } else { FLAG_BLADE };
        (self.flags & g) != 0 && (self.flags & c) != 0
    }
}

#[derive(Clone, Copy)]
pub struct Deco {
    pub item_id: u16,
    pub slots: u8,
    pub skill1_id: u8,
    pub skill1_pts: i8,
    pub skill2_id: u8,
    pub skill2_pts: i8,
    pub name_chs_off: u32,
    pub name_eng_off: u32,
}

#[derive(Clone, Copy)]
pub struct AmuletSkillEntry {
    pub skill_id: u8,
    /// `0..7`: `tier * 2 + (0=skill1, 1=skill2)`，对应 `amuletSkillData00..07`。
    pub table_idx: u8,
    pub min_pts: i8,
    pub max_pts: i8,
}

#[derive(Clone, Copy)]
pub struct AmuletName {
    pub name_chs_off: u32,
    pub name_eng_off: u32,
}

pub struct Database {
    pub skill_trees: Vec<SkillTree>,
    pub skill_acts: Vec<SkillAct>,
    pub armors: Vec<ArmorPiece>,
    pub decos: Vec<Deco>,
    pub amulet_skills: Vec<AmuletSkillEntry>,
    /// `4 tiers * 21 rows * 4 slot_weights`（与 `amuletSlotData00..03` 一致）。
    pub amulet_slots: [[[u8; 4]; 21]; 4],
    pub amulet_names: Vec<AmuletName>,
    pub str_pool: Vec<u8>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LoadState {
    NotLoaded,
    Loaded,
    Failed,
}

impl Database {
    pub fn load_from_romfs() -> Option<Self> {
        let Ok(cpath) = CString::new(DB_PATH.to_bytes()) else {
            return None;
        };
        let Ok(file) = MtFile::open(&cpath, OpenMode::Read) else {
            warn!("[armor_set_builder] missing db file: app:/nativeNX/armor_set_builder/db.bin");
            return None;
        };
        let size = file.size();
        if size < 0x40 || size > MAX_DB_BYTES {
            file.close();
            file.destroy();
            warn!("[armor_set_builder] invalid db size: {}", size);
            return None;
        }
        let mut raw = vec![0u8; size];
        let got = file.read(&mut raw);
        file.close();
        file.destroy();
        if got != size {
            warn!("[armor_set_builder] short db read: {}/{}", got, size);
            return None;
        }
        let db = Self::parse(&raw);
        if let Some(ref d) = db {
            info!(
                "[armor_set_builder] db loaded: {} armors, {} decos, {} skills, {} amulet rules",
                d.armors.len(),
                d.decos.len(),
                d.skill_acts.len(),
                d.amulet_skills.len()
            );
        } else {
            warn!("[armor_set_builder] db.bin parse/crc check failed");
        }
        db
    }

    pub fn parse(raw: &[u8]) -> Option<Self> {
        if raw.len() < 0x40 || raw[0..4] != DB_MAGIC {
            return None;
        }
        let ver = rd_u32(raw, 0x04)?;
        let expected_crc = rd_u32(raw, 0x08)?;
        let total_size = rd_u32(raw, 0x0C)? as usize;
        if ver != DB_VERSION || total_size != raw.len() {
            return None;
        }
        if ieee_crc32(&raw[0x40..]) != expected_crc {
            return None;
        }

        let st_cnt = rd_u16(raw, 0x10)? as usize;
        let sa_cnt = rd_u16(raw, 0x12)? as usize;
        let arm_cnt = rd_u16(raw, 0x14)? as usize;
        let dec_cnt = rd_u16(raw, 0x16)? as usize;
        let am_sk_cnt = rd_u16(raw, 0x18)? as usize;
        let am_ty_cnt = rd_u16(raw, 0x1A)? as usize;
        let str_sz = rd_u32(raw, 0x1C)? as usize;

        let off_st = rd_u32(raw, 0x20)? as usize;
        let off_sa = rd_u32(raw, 0x24)? as usize;
        let off_arm = rd_u32(raw, 0x28)? as usize;
        let off_dec = rd_u32(raw, 0x2C)? as usize;
        let off_amsk = rd_u32(raw, 0x30)? as usize;
        let off_amsl = rd_u32(raw, 0x34)? as usize;
        let off_amnm = rd_u32(raw, 0x38)? as usize;
        let off_str = rd_u32(raw, 0x3C)? as usize;

        let mut skill_trees = Vec::with_capacity(st_cnt);
        for i in 0..st_cnt {
            let o = off_st.checked_add(i.checked_mul(28)?)?;
            if o + 28 > raw.len() {
                return None;
            }
            let mut ths = [0u16; 7];
            for k in 0..7 {
                ths[k] = rd_u16(raw, o + 4 + k * 2)?;
            }
            skill_trees.push(SkillTree {
                id: raw[o],
                category: raw[o + 1],
                deviant_flag: raw[o + 2],
                thresholds: ths,
                name_chs_off: rd_u32(raw, o + 20)?,
                name_eng_off: rd_u32(raw, o + 24)?,
            });
        }

        let mut skill_acts = Vec::with_capacity(sa_cnt);
        for i in 0..sa_cnt {
            let o = off_sa.checked_add(i.checked_mul(16)?)?;
            if o + 16 > raw.len() {
                return None;
            }
            skill_acts.push(SkillAct {
                skill_id: rd_u16(raw, o)?,
                tree_id: raw[o + 2],
                req_pts: raw[o + 3] as i8,
                category: raw[o + 4],
                is_negative: raw[o + 5] != 0,
                name_chs_off: rd_u32(raw, o + 8)?,
                name_eng_off: rd_u32(raw, o + 12)?,
            });
        }

        let mut armors = Vec::with_capacity(arm_cnt);
        for i in 0..arm_cnt {
            let o = off_arm.checked_add(i.checked_mul(36)?)?;
            if o + 36 > raw.len() {
                return None;
            }
            let mut res = [0i8; 5];
            let mut skill_ids = [0u8; 5];
            let mut skill_pts = [0i8; 5];
            for k in 0..5 {
                res[k] = raw[o + 10 + k] as i8;
                skill_ids[k] = raw[o + 16 + k];
                skill_pts[k] = raw[o + 21 + k] as i8;
            }
            let scnt = raw[o + 9].min(5);
            armors.push(ArmorPiece {
                series_id: rd_u16(raw, o)?,
                max_def: rd_u16(raw, o + 2)?,
                part: raw[o + 4],
                slots: raw[o + 5].min(3),
                flags: raw[o + 6],
                max_level_0based: raw[o + 7],
                rarity: raw[o + 8],
                skill_count: scnt,
                res,
                skill_ids,
                skill_pts,
                name_chs_off: rd_u32(raw, o + 28)?,
                name_eng_off: rd_u32(raw, o + 32)?,
            });
        }

        let mut decos = Vec::with_capacity(dec_cnt);
        for i in 0..dec_cnt {
            let o = off_dec.checked_add(i.checked_mul(16)?)?;
            if o + 16 > raw.len() {
                return None;
            }
            decos.push(Deco {
                item_id: rd_u16(raw, o)?,
                slots: raw[o + 2].clamp(1, 3),
                skill1_id: raw[o + 3],
                skill1_pts: raw[o + 4] as i8,
                skill2_id: raw[o + 5],
                skill2_pts: raw[o + 6] as i8,
                name_chs_off: rd_u32(raw, o + 8)?,
                name_eng_off: rd_u32(raw, o + 12)?,
            });
        }

        let mut amulet_skills = Vec::with_capacity(am_sk_cnt);
        for i in 0..am_sk_cnt {
            let o = off_amsk.checked_add(i.checked_mul(4)?)?;
            if o + 4 > raw.len() {
                return None;
            }
            amulet_skills.push(AmuletSkillEntry {
                skill_id: raw[o],
                table_idx: raw[o + 1],
                min_pts: raw[o + 2] as i8,
                max_pts: raw[o + 3] as i8,
            });
        }

        if off_amsl.checked_add(336)? > raw.len() {
            return None;
        }
        let mut amulet_slots = [[[0u8; 4]; 21]; 4];
        for t in 0..4 {
            for r in 0..21 {
                let o = off_amsl + (t * 21 + r) * 4;
                amulet_slots[t][r] = [raw[o], raw[o + 1], raw[o + 2], raw[o + 3]];
            }
        }

        let mut amulet_names = Vec::with_capacity(am_ty_cnt);
        for i in 0..am_ty_cnt {
            let o = off_amnm.checked_add(i.checked_mul(8)?)?;
            if o + 8 > raw.len() {
                return None;
            }
            amulet_names.push(AmuletName {
                name_chs_off: rd_u32(raw, o)?,
                name_eng_off: rd_u32(raw, o + 4)?,
            });
        }

        if off_str.checked_add(str_sz)? > raw.len() || str_sz == 0 {
            return None;
        }
        let mut str_pool = Vec::with_capacity(str_sz);
        str_pool.extend_from_slice(&raw[off_str..off_str + str_sz]);
        // 确保末尾 NUL
        if *str_pool.last().unwrap_or(&1) != 0 {
            str_pool.push(0);
        }

        Some(Self {
            skill_trees,
            skill_acts,
            armors,
            decos,
            amulet_skills,
            amulet_slots,
            amulet_names,
            str_pool,
        })
    }

    pub fn str_at(&self, off: u32) -> &str {
        let start = off as usize;
        if start >= self.str_pool.len() {
            return "";
        }
        let rest = &self.str_pool[start..];
        let end = rest.iter().position(|&b| b == 0).unwrap_or(rest.len());
        core::str::from_utf8(&rest[..end]).unwrap_or("")
    }

    pub fn tree_name(&self, tid: u8, zh: bool) -> &str {
        match self.skill_trees.get(tid as usize) {
            Some(st) => self.str_at(if zh { st.name_chs_off } else { st.name_eng_off }),
            None => "",
        }
    }

    pub fn act_name_by_id(&self, skill_id: u16, zh: bool) -> &str {
        for sa in &self.skill_acts {
            if sa.skill_id == skill_id {
                return self.str_at(if zh { sa.name_chs_off } else { sa.name_eng_off });
            }
        }
        ""
    }

    pub fn armor_name(&self, idx: u16, zh: bool) -> &str {
        match self.armors.get(idx as usize) {
            Some(a) => self.str_at(if zh { a.name_chs_off } else { a.name_eng_off }),
            None => "",
        }
    }

    pub fn deco_by_item_id(&self, item_id: u16) -> Option<&Deco> {
        self.decos.iter().find(|d| d.item_id == item_id)
    }

    pub fn deco_name(&self, item_id: u16, zh: bool) -> &str {
        match self.deco_by_item_id(item_id) {
            Some(d) => self.str_at(if zh { d.name_chs_off } else { d.name_eng_off }),
            None => "",
        }
    }

    pub fn amulet_name(&self, amulet_id: u8, zh: bool) -> &str {
        match self.amulet_names.get(amulet_id as usize) {
            Some(a) => self.str_at(if zh { a.name_chs_off } else { a.name_eng_off }),
            None => "",
        }
    }

    /// 查找指定鉴定档位技能池 (`table_idx: 0..7`) 中某技能树的合法 `(min, max)` 范围。
    pub fn amulet_skill_range(&self, table_idx: u8, skill_id: u8) -> Option<(i8, i8)> {
        for e in &self.amulet_skills {
            if e.table_idx == table_idx && e.skill_id == skill_id {
                return Some((e.min_pts, e.max_pts));
            }
        }
        None
    }

    /// 根据总技能点反查某技能树当前发动的技能 ID（无发动返回 0）以及是否为负面技能。
    pub fn activated_skill_for_points(&self, tid: u8, pts: i32) -> (u16, bool) {
        let Some(st) = self.skill_trees.get(tid as usize) else {
            return (0, false);
        };
        if pts >= 25 && st.thresholds[6] != 0 {
            return (st.thresholds[6], false);
        }
        if pts >= 20 && st.thresholds[5] != 0 {
            return (st.thresholds[5], false);
        }
        if pts >= 15 && st.thresholds[4] != 0 {
            return (st.thresholds[4], false);
        }
        if pts >= 10 && st.thresholds[3] != 0 {
            return (st.thresholds[3], false);
        }
        if pts <= -20 && st.thresholds[0] != 0 {
            return (st.thresholds[0], true);
        }
        if pts <= -15 && st.thresholds[1] != 0 {
            return (st.thresholds[1], true);
        }
        if pts <= -10 && st.thresholds[2] != 0 {
            return (st.thresholds[2], true);
        }
        (0, false)
    }
}

fn rd_u16(b: &[u8], o: usize) -> Option<u16> {
    let s = b.get(o..o + 2)?;
    Some(u16::from_le_bytes([s[0], s[1]]))
}

fn rd_u32(b: &[u8], o: usize) -> Option<u32> {
    let s = b.get(o..o + 4)?;
    Some(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

pub fn ieee_crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in bytes {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}
