//! MHGU 1.4.0 大型怪物原生部位名表(94 形态, 中英双语)。
//!
//! 由 `scripts/dmgtext_body_parts.py` 从 `data/body_parts.tsv` 生成, 请勿手改。
//! 运行时以 `actor+0xB5F0` 的 `u16` 形态号(`(variant << 8) | species`) + `hit.part` 查找。

#[derive(Clone, Copy)]
pub struct FormParts {
    pub em_type: u16,
    pub names_en: &'static [&'static str],
    pub names_zh: &'static [&'static str],
}

pub static FORMS: [FormParts; 94] = [
    FormParts {
        em_type: 0x0001,
        names_en: &["Torso", "Wing (Left)", "Wing (Right)", "Foot (Left)", "Foot (Right)", "Neck", "Head", "Tail"],
        names_zh: &["躯干", "左翼", "右翼", "左脚", "右脚", "颈", "头", "尾巴"],
    },
    FormParts {
        em_type: 0x0002,
        names_en: &["Torso", "Wing (Left)", "Wing (Right)", "Foot (Left)", "Foot (Right)", "Neck", "Head", "Tail"],
        names_zh: &["躯干", "左翼", "右翼", "左脚", "右脚", "颈", "头", "尾巴"],
    },
    FormParts {
        em_type: 0x0003,
        names_en: &["Torso", "Wing (Left)", "Wing (Right)", "Foot (Left)", "Foot (Right)", "Neck", "Head", "Tail"],
        names_zh: &["躯干", "左翼", "右翼", "左脚", "右脚", "颈", "头", "尾巴"],
    },
    FormParts {
        em_type: 0x0004,
        names_en: &["Torso", "Wing (Left)", "Wing (Right)", "Foot (Left)", "Foot (Right)", "Head", "Stomach", "Tail"],
        names_zh: &["躯干", "左翼", "右翼", "左脚", "右脚", "头", "腹部", "尾巴"],
    },
    FormParts {
        em_type: 0x0005,
        names_en: &["Torso (Back)", "Wing (Left)", "Wing (Right)", "Foot (Left)", "Foot (Right)", "Head", "Torso", "Tail"],
        names_zh: &["躯干（背）", "左翼", "右翼", "左脚", "右脚", "头", "躯干", "尾巴"],
    },
    FormParts {
        em_type: 0x0007,
        names_en: &["Torso", "Wing (Left)", "Wing (Right)", "Foot (Left)", "Foot (Right)", "Head", "Head (Horn)", "Tail"],
        names_zh: &["躯干", "左翼", "右翼", "左脚", "右脚", "头", "头（角）", "尾巴"],
    },
    FormParts {
        em_type: 0x0008,
        names_en: &["Torso", "Wing (Left)", "Wing (Right)", "Foot (Left)", "Foot (Right)", "Neck", "Head", "Tail"],
        names_zh: &["躯干", "左翼", "右翼", "左脚", "右脚", "颈", "头", "尾巴"],
    },
    FormParts {
        em_type: 0x0009,
        names_en: &["Torso", "Wing (Left)", "Wing (Right)", "Foot (Left)", "Foot (Right)", "Neck", "Head", "Tail"],
        names_zh: &["躯干", "左翼", "右翼", "左脚", "右脚", "颈", "头", "尾巴"],
    },
    FormParts {
        em_type: 0x000A,
        names_en: &["Head", "Neck", "Torso", "Wing (Left)", "Wing (Right)", "Foot (Left)", "Foot (Right)", "Tail"],
        names_zh: &["头", "颈", "躯干", "左翼", "右翼", "左脚", "右脚", "尾巴"],
    },
    FormParts {
        em_type: 0x000B,
        names_en: &["Head", "Torso", "Lower Body"],
        names_zh: &["头", "躯干", "后半身"],
    },
    FormParts {
        em_type: 0x000C,
        names_en: &["Head", "Torso (Back)", "Forelegs", "Hind Legs", "Tail", "Shoulder (Left)", "Shoulder (Right)", "Stomach"],
        names_zh: &["头", "躯干（背）", "前肢", "后肢", "尾巴", "左肩", "右肩", "腹部"],
    },
    FormParts {
        em_type: 0x000D,
        names_en: &["Torso", "Arms", "Hind Leg (Left)", "Hind Leg (Right)", "Neck", "Head", "Tail", "Wings"],
        names_zh: &["躯干", "手臂", "左后肢", "右后肢", "颈", "头", "尾巴", "翼"],
    },
    FormParts {
        em_type: 0x000E,
        names_en: &["Head", "Torso"],
        names_zh: &["头", "躯干"],
    },
    FormParts {
        em_type: 0x000F,
        names_en: &["Head", "Torso"],
        names_zh: &["头", "躯干"],
    },
    FormParts {
        em_type: 0x0010,
        names_en: &["Head", "Torso"],
        names_zh: &["头", "躯干"],
    },
    FormParts {
        em_type: 0x0011,
        names_en: &["Torso", "Wing (Left)", "Wing (Right)", "Foot (Left)", "Foot (Right)", "Neck", "Head", "Tail"],
        names_zh: &["躯干", "左翼", "右翼", "左脚", "右脚", "颈", "头", "尾巴"],
    },
    FormParts {
        em_type: 0x0012,
        names_en: &["Torso", "Wing (Left)", "Wing (Right)", "Foot (Left)", "Foot (Right)", "Neck", "Head", "Tail"],
        names_zh: &["躯干", "左翼", "右翼", "左脚", "右脚", "颈", "头", "尾巴"],
    },
    FormParts {
        em_type: 0x0013,
        names_en: &["Head", "Torso", "Shell", "Foot (Left)", "Foot (Right)", "Scissor (Left)", "Scissor (Right)", "Arms"],
        names_zh: &["头", "躯干", "背壳", "左脚", "右脚", "左钳", "右钳", "手臂"],
    },
    FormParts {
        em_type: 0x0014,
        names_en: &["Head", "Torso", "Shell", "Foot (Left)", "Foot (Right)", "Claw (Left)", "Claw (Right)", "Arms"],
        names_zh: &["头", "躯干", "背壳", "左脚", "右脚", "左钳", "右钳", "手臂"],
    },
    FormParts {
        em_type: 0x0015,
        names_en: &["Head", "Torso", "Foreleg (Left)", "Foreleg (Right)", "Tail", "Hind Leg (Left)", "Hind Leg (Right)"],
        names_zh: &["头", "躯干", "左前肢", "右前肢", "尾巴", "左后肢", "右后肢"],
    },
    FormParts {
        em_type: 0x0016,
        names_en: &["Head", "Foreleg (Right)", "Foreleg (Left)", "Torso", "Tail", "Hind Leg (Right)", "Hind Leg (Left)"],
        names_zh: &["头", "右前肢", "左前肢", "躯干", "尾巴", "右后肢", "左后肢"],
    },
    FormParts {
        em_type: 0x0017,
        names_en: &["Head", "Foreleg (Right)", "Foreleg (Left)", "Torso", "Tail", "Hind Leg (Right)", "Hind Leg (Left)"],
        names_zh: &["头", "右前肢", "左前肢", "躯干", "尾巴", "右后肢", "左后肢"],
    },
    FormParts {
        em_type: 0x0018,
        names_en: &["Head", "Torso", "Tail", "Legs (Left)", "Legs (Right)", "Wings"],
        names_zh: &["头", "躯干", "尾巴", "左腿", "右腿", "翼"],
    },
    FormParts {
        em_type: 0x0019,
        names_en: &["Head", "Stomach", "Foreleg (Left)", "Foreleg (Right)", "Hind Leg (Left)", "Hind Leg (Right)", "Tail", "Back / Wings"],
        names_zh: &["头", "腹部", "左前肢", "右前肢", "左后肢", "右后肢", "尾巴", "背/翼"],
    },
    FormParts {
        em_type: 0x001B,
        names_en: &["Head", "Torso", "Tail", "Foot (Left)", "Foot (Right)", "Wings"],
        names_zh: &["头", "躯干", "尾巴", "左脚", "右脚", "翼"],
    },
    FormParts {
        em_type: 0x001E,
        names_en: &["Torso"],
        names_zh: &["躯干"],
    },
    FormParts {
        em_type: 0x0020,
        names_en: &["Head", "Stomach", "Torso (Back)", "Tail", "Foreleg (Left)", "Hind Leg (Left)", "Foreleg (Right)", "Hind Leg (Right)"],
        names_zh: &["头", "腹部", "躯干（背）", "尾巴", "左前肢", "左后肢", "右前肢", "右后肢"],
    },
    FormParts {
        em_type: 0x0021,
        names_en: &["Head", "Stomach", "Neck / Torso (Back)", "Tail", "Foreleg (Left)", "Hind Leg (Left)", "Foreleg (Right)", "Hind Leg (Right)"],
        names_zh: &["头", "腹部", "颈/躯干（背）", "尾巴", "左前肢", "左后肢", "右前肢", "右后肢"],
    },
    FormParts {
        em_type: 0x0022,
        names_en: &["Head", "Torso"],
        names_zh: &["头", "躯干"],
    },
    FormParts {
        em_type: 0x0024,
        names_en: &["Torso", "Wing (Left)", "Wing (Right)", "Foot (Left)", "Foot (Right)", "Neck / Stomach", "Head", "Tail"],
        names_zh: &["躯干", "左翼", "右翼", "左脚", "右脚", "颈/腹部", "头", "尾巴"],
    },
    FormParts {
        em_type: 0x0025,
        names_en: &["Head", "Torso", "Wing Blade (Left)", "Tail", "Forelegs", "Hind Leg (Left)", "Wing Blade (Right)", "Hind Leg (Right)"],
        names_zh: &["头", "躯干", "左翼刃", "尾巴", "前肢", "左后肢", "右翼刃", "右后肢"],
    },
    FormParts {
        em_type: 0x0026,
        names_en: &["Head", "Neck / Back", "Chest", "Tail", "Foreleg (Left)", "Hind Leg (Left)", "Foreleg (Right)", "Hind Leg (Right)"],
        names_zh: &["头", "颈/背部", "胸部", "尾巴", "左前肢", "左后肢", "右前肢", "右后肢"],
    },
    FormParts {
        em_type: 0x002A,
        names_en: &["Head", "Neck / Torso", "Wing (Left)", "Wing (Right)", "Forelegs", "Hind Leg (Left)", "Hind Leg (Right)", "Tail"],
        names_zh: &["头", "颈/躯干", "左翼", "右翼", "前肢", "左后肢", "右后肢", "尾巴"],
    },
    FormParts {
        em_type: 0x002B,
        names_en: &["Head", "Stomach", "Torso", "Forelegs", "Hind Leg (Right)", "Hind Leg (Left)", "Tail"],
        names_zh: &["头", "腹部", "躯干", "前肢", "右后肢", "左后肢", "尾巴"],
    },
    FormParts {
        em_type: 0x002C,
        names_en: &["Head", "Torso", "Arms", "Foot (Right)", "Foot (Left)", "Tail"],
        names_zh: &["头", "躯干", "手臂", "右脚", "左脚", "尾巴"],
    },
    FormParts {
        em_type: 0x002D,
        names_en: &["Head", "Neck", "Torso", "Forelegs", "Hind Leg (Left)", "Hind Leg (Right)", "Tail"],
        names_zh: &["头", "颈", "躯干", "前肢", "左后肢", "右后肢", "尾巴"],
    },
    FormParts {
        em_type: 0x002E,
        names_en: &["Head", "Chest", "Torso", "Back", "Forelegs", "Hind Legs", "Tail"],
        names_zh: &["头", "胸部", "躯干", "背部", "前肢", "后肢", "尾巴"],
    },
    FormParts {
        em_type: 0x002F,
        names_en: &["Head", "Sponge", "Stomach", "Legs (Left)", "Legs (Right)", "Tail"],
        names_zh: &["头", "海绵", "腹部", "左腿", "右腿", "尾巴"],
    },
    FormParts {
        em_type: 0x0031,
        names_en: &["Head", "Chest", "Foreleg (Right)", "Foreleg (Left)", "Hind Leg (Right)", "Hind Leg (Left)", "Torso", "Tail"],
        names_zh: &["头", "胸部", "右前肢", "左前肢", "右后肢", "左后肢", "躯干", "尾巴"],
    },
    FormParts {
        em_type: 0x0032,
        names_en: &["Head", "Neck", "Torso", "Wing (Right)", "Wing (Left)", "Legs (Right)", "Legs (Left)", "Tail"],
        names_zh: &["头", "颈", "躯干", "右翼", "左翼", "右腿", "左腿", "尾巴"],
    },
    FormParts {
        em_type: 0x0037,
        names_en: &["Head", "Torso", "Hump", "Forelegs", "Hind Leg (Left)", "Hind Leg (Right)", "Tail", "Tail (Tip)"],
        names_zh: &["头", "躯干", "驼峰", "前肢", "左后肢", "右后肢", "尾巴", "尾尖"],
    },
    FormParts {
        em_type: 0x0038,
        names_en: &["Head", "Torso / Tail", "Foreleg (Left)", "Foreleg (Right)", "Hind Leg (Left)", "Hind Leg (Right)", "Gills", "Uvula"],
        names_zh: &["头", "躯干/尾巴", "左前肢", "右前肢", "左后肢", "右后肢", "鳃", "口腔"],
    },
    FormParts {
        em_type: 0x0039,
        names_en: &["Head", "Torso", "Torso (Back)", "Foreleg (Left)", "Foreleg (Right)", "Hind Leg (Left)", "Hind Leg (Right)", "Tail"],
        names_zh: &["头", "躯干", "躯干（背）", "左前肢", "右前肢", "左后肢", "右后肢", "尾巴"],
    },
    FormParts {
        em_type: 0x003A,
        names_en: &["Head", "Wing (Left)", "Wing (Right)", "Foot (Left)", "Foot (Right)", "Stomach", "Tail", "Neck / Back"],
        names_zh: &["头", "左翼", "右翼", "左脚", "右脚", "腹部", "尾巴", "颈/背部"],
    },
    FormParts {
        em_type: 0x003C,
        names_en: &["Head", "Torso", "Forelegs", "Rear", "Hind Legs"],
        names_zh: &["头", "躯干", "前肢", "臀部", "后肢"],
    },
    FormParts {
        em_type: 0x003D,
        names_en: &["Head", "Torso", "Forelegs", "Rear", "Hind Legs"],
        names_zh: &["头", "躯干", "前肢", "臀部", "后肢"],
    },
    FormParts {
        em_type: 0x003E,
        names_en: &["Back", "Head / Body", "Forelegs", "Rear", "Hind Legs", "Rolling"],
        names_zh: &["背部", "头/躯干", "前肢", "臀部", "后肢", "滚动部"],
    },
    FormParts {
        em_type: 0x003F,
        names_en: &["Head", "Torso", "Foreleg (Right)", "Foreleg (Left)", "Hind Leg (Right)", "Hind Leg (Left)", "Tail"],
        names_zh: &["头", "躯干", "右前肢", "左前肢", "右后肢", "左后肢", "尾巴"],
    },
    FormParts {
        em_type: 0x0041,
        names_en: &["Head", "Torso", "Forelegs", "Extra Part 3", "Hind Legs", "Tail"],
        names_zh: &["头", "躯干", "前肢", "额外部位 3", "后肢", "尾巴"],
    },
    FormParts {
        em_type: 0x0042,
        names_en: &["Head", "Torso", "Foreleg (Left)", "Foreleg (Right)", "Hind Leg (Left)", "Hind Leg (Right)", "Tail", "Rock"],
        names_zh: &["头", "躯干", "左前肢", "右前肢", "左后肢", "右后肢", "尾巴", "岩石"],
    },
    FormParts {
        em_type: 0x0043,
        names_en: &["Head", "Fin (Dorsal)", "Foreleg (Left)", "Foreleg (Right)", "Hind Leg (Left)", "Hind Leg (Right)", "Tail", "Torso"],
        names_zh: &["头", "背鳍", "左前肢", "右前肢", "左后肢", "右后肢", "尾巴", "躯干"],
    },
    FormParts {
        em_type: 0x0044,
        names_en: &["Head", "Torso", "Resonating Organs (Back)", "Resonating Organs (Tail)", "Foreleg (Right)", "Foreleg (Left)", "Hind Leg (Right)", "Hind Leg (Left)"],
        names_zh: &["头", "躯干", "共鸣器官（背）", "共鸣器官（尾）", "右前肢", "左前肢", "右后肢", "左后肢"],
    },
    FormParts {
        em_type: 0x0045,
        names_en: &["Torso", "Claws", "Foreleg (Left)", "Hind Leg (Left)", "Foreleg (Right)", "Hind Leg (Right)", "Head", "Tail"],
        names_zh: &["躯干", "爪", "左前肢", "左后肢", "右前肢", "右后肢", "头", "尾巴"],
    },
    FormParts {
        em_type: 0x0046,
        names_en: &["Head", "Back Spines", "Torso", "Stomach", "Claws", "Legs (Left)", "Legs (Right)"],
        names_zh: &["头", "背部毒棘", "躯干", "腹部", "爪", "左腿", "右腿"],
    },
    FormParts {
        em_type: 0x0047,
        names_en: &["Head", "Torso", "Wings", "Wing Legs", "Forelegs", "Hind Legs", "Tail", "Feeler"],
        names_zh: &["头", "躯干", "翼", "翼脚", "前肢", "后肢", "尾巴", "触角"],
    },
    FormParts {
        em_type: 0x0048,
        names_en: &["Head", "Torso", "Wings", "Wing Legs", "Forelegs", "Hind Legs", "Tail"],
        names_zh: &["头", "躯干", "翼", "翼脚", "前肢", "后肢", "尾巴"],
    },
    FormParts {
        em_type: 0x004C,
        names_en: &["Head", "Feet", "Stomach"],
        names_zh: &["头", "脚", "腹部"],
    },
    FormParts {
        em_type: 0x004D,
        names_en: &["Torso", "Wing (Left)", "Wing (Right)", "Foot (Left)", "Foot (Right)", "Neck", "Head", "Tail"],
        names_zh: &["躯干", "左翼", "右翼", "左脚", "右脚", "颈", "头", "尾巴"],
    },
    FormParts {
        em_type: 0x004F,
        names_en: &["Head", "Torso", "Wing (Right)", "Wing (Left)", "Feet", "Tail"],
        names_zh: &["头", "躯干", "右翼", "左翼", "脚", "尾巴"],
    },
    FormParts {
        em_type: 0x0050,
        names_en: &["Head", "Torso (Back)", "Torso", "Forelegs", "Hind Leg (Right)", "Hind Leg (Left)", "Tail"],
        names_zh: &["头", "躯干（背）", "躯干", "前肢", "右后肢", "左后肢", "尾巴"],
    },
    FormParts {
        em_type: 0x0051,
        names_en: &["Head", "Torso", "Wing (Left)", "Wing (Right)", "Foot (Left)", "Foot (Right)", "Tail (Base)", "Tail"],
        names_zh: &["头", "躯干", "左翼", "右翼", "左脚", "右脚", "尾根", "尾巴"],
    },
    FormParts {
        em_type: 0x0052,
        names_en: &["Head", "Foreleg (Right)", "Foreleg (Left)", "Hind Leg (Left)", "Neck / Torso", "Tail", "Fin (Dorsal)", "Hind Leg (Right)"],
        names_zh: &["头", "右前肢", "左前肢", "左后肢", "颈/躯干", "尾巴", "背鳍", "右后肢"],
    },
    FormParts {
        em_type: 0x0053,
        names_en: &["Head", "Trunk", "Foreleg (Left)", "Foreleg (Right)", "Hind Leg (Left)", "Hind Leg (Right)", "Tail", "Torso"],
        names_zh: &["头", "鼻", "左前肢", "右前肢", "左后肢", "右后肢", "尾巴", "躯干"],
    },
    FormParts {
        em_type: 0x0054,
        names_en: &["Shell (Front)", "Tentacle", "Right Blowhole", "Left Blowhole", "Back (Weakpoint)", "Shell", "Head", "Fin / Body"],
        names_zh: &["背壳（前）", "触手", "右喷气孔", "左喷气孔", "背部（弱点）", "背壳", "头", "鳍/身体"],
    },
    FormParts {
        em_type: 0x0055,
        names_en: &["Head", "Torso", "Tail"],
        names_zh: &["头", "躯干", "尾巴"],
    },
    FormParts {
        em_type: 0x0056,
        names_en: &["Head", "Torso", "Wing (Left)", "Wing (Right)", "Foreleg (Left)", "Foreleg (Right)", "Tail", "Hind Legs"],
        names_zh: &["头", "躯干", "左翼", "右翼", "左前肢", "右前肢", "尾巴", "后肢"],
    },
    FormParts {
        em_type: 0x0057,
        names_en: &["Torso", "Mech Part 1", "Chest Cocoon", "Foreleg (Left)", "Foreleg (Right)", "Head", "Tail", "Leg Joints", "Cocoon (Right)", "Cocoon (Left)", "Cocoon (Back Right)", "Cocoon (Back Left)", "Cocoon (Center)", "Core (Back)", "Core (Front)", "Throne"],
        names_zh: &["躯干", "机甲部件 1", "胸茧", "左前肢", "右前肢", "头", "尾巴", "腿部关节", "右茧", "左茧", "右后茧", "左后茧", "中茧", "核心（后）", "核心（前）", "王座"],
    },
    FormParts {
        em_type: 0x0058,
        names_en: &["Head", "Tail", "Back", "Claws", "Legs (Right)", "Legs (Left)", "Torso", "Extra Part 7", "Extra Part 8", "Extra Part 9", "Extra Part 10", "Extra Part 11", "Extra Part 12", "Extra Part 13", "Extra Part 14", "Carried Object"],
        names_zh: &["头", "尾巴", "背部", "爪", "右腿", "左腿", "躯干", "额外部位 7", "额外部位 8", "额外部位 9", "额外部位 10", "额外部位 11", "额外部位 12", "额外部位 13", "额外部位 14", "拖拽物"],
    },
    FormParts {
        em_type: 0x010D,
        names_en: &["Torso", "Arms", "Hind Leg (Left)", "Hind Leg (Right)", "Neck", "Head", "Tail", "Wings"],
        names_zh: &["躯干", "手臂", "左后肢", "右后肢", "颈", "头", "尾巴", "翼"],
    },
    FormParts {
        em_type: 0x0201,
        names_en: &["Torso", "Wing (Left)", "Wing (Right)", "Foot (Left)", "Foot (Right)", "Neck", "Head", "Tail"],
        names_zh: &["躯干", "左翼", "右翼", "左脚", "右脚", "颈", "头", "尾巴"],
    },
    FormParts {
        em_type: 0x0202,
        names_en: &["Torso", "Wing (Left)", "Wing (Right)", "Foot (Left)", "Foot (Right)", "Neck", "Head", "Tail"],
        names_zh: &["躯干", "左翼", "右翼", "左脚", "右脚", "颈", "头", "尾巴"],
    },
    FormParts {
        em_type: 0x020D,
        names_en: &["Torso", "Arms", "Hind Leg (Left)", "Hind Leg (Right)", "Neck", "Head", "Tail", "Wings"],
        names_zh: &["躯干", "手臂", "左后肢", "右后肢", "颈", "头", "尾巴", "翼"],
    },
    FormParts {
        em_type: 0x0401,
        names_en: &["Torso", "Wing (Left)", "Wing (Right)", "Foot (Left)", "Foot (Right)", "Neck", "Head", "Tail"],
        names_zh: &["躯干", "左翼", "右翼", "左脚", "右脚", "颈", "头", "尾巴"],
    },
    FormParts {
        em_type: 0x0402,
        names_en: &["Torso", "Wing (Left)", "Wing (Right)", "Foot (Left)", "Foot (Right)", "Neck", "Head", "Tail"],
        names_zh: &["躯干", "左翼", "右翼", "左脚", "右脚", "颈", "头", "尾巴"],
    },
    FormParts {
        em_type: 0x0407,
        names_en: &["Torso", "Wing (Left)", "Wing (Right)", "Foot (Left)", "Foot (Right)", "Head", "Head (Horn)", "Tail"],
        names_zh: &["躯干", "左翼", "右翼", "左脚", "右脚", "头", "头（角）", "尾巴"],
    },
    FormParts {
        em_type: 0x0412,
        names_en: &["Torso", "Wing (Left)", "Wing (Right)", "Foot (Left)", "Foot (Right)", "Neck", "Head", "Tail"],
        names_zh: &["躯干", "左翼", "右翼", "左脚", "右脚", "颈", "头", "尾巴"],
    },
    FormParts {
        em_type: 0x0413,
        names_en: &["Head", "Torso", "Shell", "Foot (Left)", "Foot (Right)", "Scissor (Left)", "Scissor (Right)", "Arms"],
        names_zh: &["头", "躯干", "背壳", "左脚", "右脚", "左钳", "右钳", "手臂"],
    },
    FormParts {
        em_type: 0x0414,
        names_en: &["Head", "Torso", "Shell", "Foot (Left)", "Foot (Right)", "Claw (Left)", "Claw (Right)", "Arms"],
        names_zh: &["头", "躯干", "背壳", "左脚", "右脚", "左钳", "右钳", "手臂"],
    },
    FormParts {
        em_type: 0x0420,
        names_en: &["Head", "Stomach", "Torso (Back)", "Tail", "Foreleg (Left)", "Hind Leg (Left)", "Foreleg (Right)", "Hind Leg (Right)"],
        names_zh: &["头", "腹部", "躯干（背）", "尾巴", "左前肢", "左后肢", "右前肢", "右后肢"],
    },
    FormParts {
        em_type: 0x0425,
        names_en: &["Head", "Torso", "Wing Blade (Left)", "Tail", "Forelegs", "Hind Leg (Left)", "Wing Blade (Right)", "Hind Leg (Right)"],
        names_zh: &["头", "躯干", "左翼刃", "尾巴", "前肢", "左后肢", "右翼刃", "右后肢"],
    },
    FormParts {
        em_type: 0x042D,
        names_en: &["Head", "Neck", "Torso", "Forelegs", "Hind Leg (Left)", "Hind Leg (Right)", "Tail"],
        names_zh: &["头", "颈", "躯干", "前肢", "左后肢", "右后肢", "尾巴"],
    },
    FormParts {
        em_type: 0x0439,
        names_en: &["Head", "Torso", "Torso (Back)", "Foreleg (Left)", "Foreleg (Right)", "Hind Leg (Left)", "Hind Leg (Right)", "Tail"],
        names_zh: &["头", "躯干", "躯干（背）", "左前肢", "右前肢", "左后肢", "右后肢", "尾巴"],
    },
    FormParts {
        em_type: 0x043C,
        names_en: &["Head", "Torso", "Forelegs", "Rear", "Hind Legs"],
        names_zh: &["头", "躯干", "前肢", "臀部", "后肢"],
    },
    FormParts {
        em_type: 0x043D,
        names_en: &["Head", "Torso", "Forelegs", "Rear", "Hind Legs"],
        names_zh: &["头", "躯干", "前肢", "臀部", "后肢"],
    },
    FormParts {
        em_type: 0x0442,
        names_en: &["Head", "Torso", "Foreleg (Left)", "Foreleg (Right)", "Hind Leg (Left)", "Hind Leg (Right)", "Tail", "Rock"],
        names_zh: &["头", "躯干", "左前肢", "右前肢", "左后肢", "右后肢", "尾巴", "岩石"],
    },
    FormParts {
        em_type: 0x044F,
        names_en: &["Head", "Torso", "Wing (Right)", "Wing (Left)", "Feet", "Tail"],
        names_zh: &["头", "躯干", "右翼", "左翼", "脚", "尾巴"],
    },
    FormParts {
        em_type: 0x0450,
        names_en: &["Head", "Torso (Back)", "Torso", "Forelegs", "Hind Leg (Right)", "Hind Leg (Left)", "Tail"],
        names_zh: &["头", "躯干（背）", "躯干", "前肢", "右后肢", "左后肢", "尾巴"],
    },
    FormParts {
        em_type: 0x0451,
        names_en: &["Head", "Torso", "Wing (Left)", "Wing (Right)", "Foot (Left)", "Foot (Right)", "Tail (Base)", "Tail"],
        names_zh: &["头", "躯干", "左翼", "右翼", "左脚", "右脚", "尾根", "尾巴"],
    },
    FormParts {
        em_type: 0x0452,
        names_en: &["Head", "Foreleg (Right)", "Foreleg (Left)", "Hind Leg (Left)", "Neck / Torso", "Tail", "Fin (Dorsal)", "Hind Leg (Right)"],
        names_zh: &["头", "右前肢", "左前肢", "左后肢", "颈/躯干", "尾巴", "背鳍", "右后肢"],
    },
    FormParts {
        em_type: 0x0453,
        names_en: &["Head", "Trunk", "Foreleg (Left)", "Foreleg (Right)", "Hind Leg (Left)", "Hind Leg (Right)", "Tail", "Torso"],
        names_zh: &["头", "鼻", "左前肢", "右前肢", "左后肢", "右后肢", "尾巴", "躯干"],
    },
    FormParts {
        em_type: 0x0517,
        names_en: &["Head", "Foreleg (Right)", "Foreleg (Left)", "Torso", "Tail", "Hind Leg (Right)", "Hind Leg (Left)"],
        names_zh: &["头", "右前肢", "左前肢", "躯干", "尾巴", "右后肢", "左后肢"],
    },
    FormParts {
        em_type: 0x052B,
        names_en: &["Head", "Stomach", "Torso", "Forelegs", "Hind Leg (Right)", "Hind Leg (Left)", "Tail"],
        names_zh: &["头", "腹部", "躯干", "前肢", "右后肢", "左后肢", "尾巴"],
    },
    FormParts {
        em_type: 0x053F,
        names_en: &["Head", "Torso", "Foreleg (Right)", "Foreleg (Left)", "Hind Leg (Right)", "Hind Leg (Left)", "Tail"],
        names_zh: &["头", "躯干", "右前肢", "左前肢", "右后肢", "左后肢", "尾巴"],
    },
    FormParts {
        em_type: 0x0547,
        names_en: &["Head", "Torso", "Wings", "Wing Leg (Left)", "Forelegs", "Hind Legs", "Tail", "Wing Leg (Right)"],
        names_zh: &["头", "躯干", "翼", "左翼脚", "前肢", "后肢", "尾巴", "右翼脚"],
    },
];

/// 按 `actor+0xB5F0` 的形态号二分查找; 未知形态返回 `None`。
#[inline]
pub fn find(em_type: u16) -> Option<&'static FormParts> {
    let index = FORMS.binary_search_by_key(&em_type, |form| form.em_type).ok()?;
    FORMS.get(index)
}

impl FormParts {
    /// 按原生部位号取名称; 中英文表长度一致, 越界返回 `None`。
    #[inline]
    pub fn name(&self, part: u8, chinese: bool) -> Option<&'static str> {
        let names = if chinese { self.names_zh } else { self.names_en };
        names.get(part as usize).copied()
    }
}

/// 形态 + 部位号 -> 显示名; 小型怪(`class == 1`)统一返回 `小型怪` / `Small Monster`,
/// 未知大型形态或越界部位返回 `None`。
#[inline]
pub fn part_name(em_type: u16, part: u8, chinese: bool) -> Option<&'static str> {
    if let Some(form) = find(em_type) {
        return form.name(part, chinese);
    }
    if em_type & 0xF000 == 0x1000 && (em_type & 0xFF) != 0 {
        return Some(if chinese { "小型怪" } else { "Small Monster" });
    }
    None
}
