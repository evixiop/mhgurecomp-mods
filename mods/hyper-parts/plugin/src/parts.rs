//! 由 `scripts/gen_parts.py` 从游戏解包 `rEmDouMouKaData` 生成, 不要手改。
//! 改源表或解包数据后运行 `python mods/hyper-parts/scripts/gen_parts.py`。

use core::ffi::CStr;

/// 一个狞猛部位候选。资源候选表项 `[4..7] & 0xFFFFFF == part << 16 | group << 8 | id` 时命中。
pub struct Candidate {
    /// DouMouKaID(写进分组槽的值)。
    pub id: u8,
    /// 原生部位索引。
    pub part: u8,
    /// 原生开局(`slot == 0`)可合法选出该候选的位阶掩码(bit0=上位, bit1=G位); 0 表示仅战斗轮换出现。
    pub init_ranks: u8,
    /// 部位短名(英文 / 中文), 用于警告与运行时提醒。
    pub short_names: [&'static str; 2],
    /// 菜单文本, 下标 = 语言(`text::EN` / `text::ZH`); 中文只能在压入中文字体后画。
    pub labels: [&'static CStr; 2],
}

/// 一个怪物形态(`this + 0xB5F0` 的 u16)。
pub struct Form {
    pub type_id: u16,
    /// 形态代号(如 `em002_00`)。
    pub code: &'static str,
    /// 怪物名(英文 / 中文), 用于警告与运行时提醒。
    pub names: [&'static str; 2],
    /// 小写 ASCII 筛选索引(`emXXX_YY` + 英文名 + 中文全拼 / 首字母), 供菜单筛选框使用。
    pub search: &'static str,
    /// 原生 `BuiFirstRandomFlag`(来自 `rEmDouMouKaData`); false 表示开局部位固定。
    pub first_random: bool,
    /// `first_random == false` 时组 0 / 组 1 原生开局固定的 DouMouKaID(`mpPaElements` 首项); 否则为 0。
    pub fixed_init: [u8; 2],
    /// 菜单标题 `[语言][状态]`: 0 = 未配置, 1 = 已配置(`* `), 2 = 非原生开局警告(`[!] `)。
    /// `###` 后的 ImGui ID 相同, 展开状态不随标题或语言变化。
    pub titles: [[&'static CStr; 3]; 2],
    /// INI 键, 下标 = 分组。
    pub keys: [&'static str; 2],
    /// 分组下拉框 `[语言][分组]`, ImGui ID 同样不随语言变化。
    pub combos: [[&'static CStr; 2]; 2],
    pub groups: [&'static [Candidate]; 2],
}

pub const FORM_COUNT: usize = 44;

pub static FORMS: [Form; FORM_COUNT] = [
    Form {
        type_id: 0x0001,
        code: "em001_00",
        names: ["Rathian", "雌火龙"],
        search: "em001_00 rathian cihuolong chl",
        first_random: true,
        fixed_init: [0, 0],
        titles: [[c"Rathian (em001_00)###em001_00", c"* Rathian (em001_00)###em001_00", c"[!] Rathian (em001_00)###em001_00"], [c"雌火龙 (em001_00)###em001_00", c"* 雌火龙 (em001_00)###em001_00", c"[!] 雌火龙 (em001_00)###em001_00"]],
        keys: ["em001_00_g0", "em001_00_g1"],
        combos: [[c"Group 0###em001_00_g0", c"Group 1###em001_00_g1"], [c"组 0###em001_00_g0", c"组 1###em001_00_g1"]],
        groups: [
            &[
                Candidate { id: 1, part: 7, init_ranks: 3, short_names: ["Tail", "尾"], labels: [c"1: Tail [part 7, HR/G]", c"1: 尾 [部位 7, 上位/G位]"] },
            ],
            &[
                Candidate { id: 2, part: 0, init_ranks: 3, short_names: ["Torso (back/belly)", "躯干（背/腹）"], labels: [c"2: Torso (back/belly) [part 0, HR/G]", c"2: 躯干（背/腹） [部位 0, 上位/G位]"] },
                Candidate { id: 3, part: 1, init_ranks: 3, short_names: ["Wing A", "翼 A"], labels: [c"3: Wing A [part 1, HR/G]", c"3: 翼 A [部位 1, 上位/G位]"] },
                Candidate { id: 4, part: 6, init_ranks: 3, short_names: ["Head", "头"], labels: [c"4: Head [part 6, HR/G]", c"4: 头 [部位 6, 上位/G位]"] },
            ],
        ],
    },
    Form {
        type_id: 0x0201,
        code: "em001_02",
        names: ["Gold Rathian", "金火龙"],
        search: "em001_02 gold rathian jinhuolong jhl",
        first_random: true,
        fixed_init: [0, 0],
        titles: [[c"Gold Rathian (em001_02)###em001_02", c"* Gold Rathian (em001_02)###em001_02", c"[!] Gold Rathian (em001_02)###em001_02"], [c"金火龙 (em001_02)###em001_02", c"* 金火龙 (em001_02)###em001_02", c"[!] 金火龙 (em001_02)###em001_02"]],
        keys: ["em001_02_g0", "em001_02_g1"],
        combos: [[c"Group 0###em001_02_g0", c"Group 1###em001_02_g1"], [c"组 0###em001_02_g0", c"组 1###em001_02_g1"]],
        groups: [
            &[
                Candidate { id: 1, part: 7, init_ranks: 3, short_names: ["Tail (with tip)", "尾（含尾尖）"], labels: [c"1: Tail (with tip) [part 7, HR/G]", c"1: 尾（含尾尖） [部位 7, 上位/G位]"] },
            ],
            &[
                Candidate { id: 2, part: 0, init_ranks: 3, short_names: ["Torso (back/belly)", "躯干（背/腹）"], labels: [c"2: Torso (back/belly) [part 0, HR/G]", c"2: 躯干（背/腹） [部位 0, 上位/G位]"] },
                Candidate { id: 3, part: 1, init_ranks: 3, short_names: ["Wing A", "翼 A"], labels: [c"3: Wing A [part 1, HR/G]", c"3: 翼 A [部位 1, 上位/G位]"] },
                Candidate { id: 4, part: 6, init_ranks: 3, short_names: ["Head", "头"], labels: [c"4: Head [part 6, HR/G]", c"4: 头 [部位 6, 上位/G位]"] },
            ],
        ],
    },
    Form {
        type_id: 0x0002,
        code: "em002_00",
        names: ["Rathalos", "雄火龙"],
        search: "em002_00 rathalos xionghuolong xhl",
        first_random: true,
        fixed_init: [0, 0],
        titles: [[c"Rathalos (em002_00)###em002_00", c"* Rathalos (em002_00)###em002_00", c"[!] Rathalos (em002_00)###em002_00"], [c"雄火龙 (em002_00)###em002_00", c"* 雄火龙 (em002_00)###em002_00", c"[!] 雄火龙 (em002_00)###em002_00"]],
        keys: ["em002_00_g0", "em002_00_g1"],
        combos: [[c"Group 0###em002_00_g0", c"Group 1###em002_00_g1"], [c"组 0###em002_00_g0", c"组 1###em002_00_g1"]],
        groups: [
            &[
                Candidate { id: 1, part: 6, init_ranks: 3, short_names: ["Head", "头"], labels: [c"1: Head [part 6, HR/G]", c"1: 头 [部位 6, 上位/G位]"] },
            ],
            &[
                Candidate { id: 2, part: 0, init_ranks: 3, short_names: ["Torso (back/belly)", "躯干（背/腹）"], labels: [c"2: Torso (back/belly) [part 0, HR/G]", c"2: 躯干（背/腹） [部位 0, 上位/G位]"] },
                Candidate { id: 3, part: 4, init_ranks: 3, short_names: ["Leg B", "脚 B"], labels: [c"3: Leg B [part 4, HR/G]", c"3: 脚 B [部位 4, 上位/G位]"] },
                Candidate { id: 4, part: 7, init_ranks: 3, short_names: ["Tail", "尾"], labels: [c"4: Tail [part 7, HR/G]", c"4: 尾 [部位 7, 上位/G位]"] },
            ],
        ],
    },
    Form {
        type_id: 0x0202,
        code: "em002_02",
        names: ["Silver Rathalos", "银火龙"],
        search: "em002_02 silver rathalos yinhuolong yhl",
        first_random: true,
        fixed_init: [0, 0],
        titles: [[c"Silver Rathalos (em002_02)###em002_02", c"* Silver Rathalos (em002_02)###em002_02", c"[!] Silver Rathalos (em002_02)###em002_02"], [c"银火龙 (em002_02)###em002_02", c"* 银火龙 (em002_02)###em002_02", c"[!] 银火龙 (em002_02)###em002_02"]],
        keys: ["em002_02_g0", "em002_02_g1"],
        combos: [[c"Group 0###em002_02_g0", c"Group 1###em002_02_g1"], [c"组 0###em002_02_g0", c"组 1###em002_02_g1"]],
        groups: [
            &[
                Candidate { id: 1, part: 6, init_ranks: 3, short_names: ["Head", "头"], labels: [c"1: Head [part 6, HR/G]", c"1: 头 [部位 6, 上位/G位]"] },
            ],
            &[
                Candidate { id: 2, part: 0, init_ranks: 3, short_names: ["Torso (back/belly)", "躯干（背/腹）"], labels: [c"2: Torso (back/belly) [part 0, HR/G]", c"2: 躯干（背/腹） [部位 0, 上位/G位]"] },
                Candidate { id: 3, part: 4, init_ranks: 3, short_names: ["Leg B", "脚 B"], labels: [c"3: Leg B [part 4, HR/G]", c"3: 脚 B [部位 4, 上位/G位]"] },
                Candidate { id: 4, part: 7, init_ranks: 3, short_names: ["Tail (with tip)", "尾（含尾尖）"], labels: [c"4: Tail (with tip) [part 7, HR/G]", c"4: 尾（含尾尖） [部位 7, 上位/G位]"] },
            ],
        ],
    },
    Form {
        type_id: 0x0003,
        code: "em003_00",
        names: ["Khezu", "白电龙"],
        search: "em003_00 khezu baidianlong bdl",
        first_random: true,
        fixed_init: [0, 0],
        titles: [[c"Khezu (em003_00)###em003_00", c"* Khezu (em003_00)###em003_00", c"[!] Khezu (em003_00)###em003_00"], [c"白电龙 (em003_00)###em003_00", c"* 白电龙 (em003_00)###em003_00", c"[!] 白电龙 (em003_00)###em003_00"]],
        keys: ["em003_00_g0", "em003_00_g1"],
        combos: [[c"Group 0###em003_00_g0", c"Group 1###em003_00_g1"], [c"组 0###em003_00_g0", c"组 1###em003_00_g1"]],
        groups: [
            &[
                Candidate { id: 1, part: 6, init_ranks: 3, short_names: ["Head", "头"], labels: [c"1: Head [part 6, HR/G]", c"1: 头 [部位 6, 上位/G位]"] },
            ],
            &[
                Candidate { id: 2, part: 4, init_ranks: 3, short_names: ["Leg B", "脚 B"], labels: [c"2: Leg B [part 4, HR/G]", c"2: 脚 B [部位 4, 上位/G位]"] },
                Candidate { id: 3, part: 3, init_ranks: 3, short_names: ["Leg A", "脚 A"], labels: [c"3: Leg A [part 3, HR/G]", c"3: 脚 A [部位 3, 上位/G位]"] },
            ],
        ],
    },
    Form {
        type_id: 0x0004,
        code: "em004_00",
        names: ["Basarios", "岩龙"],
        search: "em004_00 basarios yanlong yl",
        first_random: true,
        fixed_init: [0, 0],
        titles: [[c"Basarios (em004_00)###em004_00", c"* Basarios (em004_00)###em004_00", c"[!] Basarios (em004_00)###em004_00"], [c"岩龙 (em004_00)###em004_00", c"* 岩龙 (em004_00)###em004_00", c"[!] 岩龙 (em004_00)###em004_00"]],
        keys: ["em004_00_g0", "em004_00_g1"],
        combos: [[c"Group 0###em004_00_g0", c"Group 1###em004_00_g1"], [c"组 0###em004_00_g0", c"组 1###em004_00_g1"]],
        groups: [
            &[
                Candidate { id: 1, part: 5, init_ranks: 3, short_names: ["Head", "头"], labels: [c"1: Head [part 5, HR/G]", c"1: 头 [部位 5, 上位/G位]"] },
            ],
            &[
                Candidate { id: 2, part: 4, init_ranks: 3, short_names: ["Leg B", "脚 B"], labels: [c"2: Leg B [part 4, HR/G]", c"2: 脚 B [部位 4, 上位/G位]"] },
                Candidate { id: 3, part: 3, init_ranks: 3, short_names: ["Leg A", "脚 A"], labels: [c"3: Leg A [part 3, HR/G]", c"3: 脚 A [部位 3, 上位/G位]"] },
                Candidate { id: 4, part: 7, init_ranks: 3, short_names: ["Tail (with tip)", "尾（含尾尖）"], labels: [c"4: Tail (with tip) [part 7, HR/G]", c"4: 尾（含尾尖） [部位 7, 上位/G位]"] },
            ],
        ],
    },
    Form {
        type_id: 0x0005,
        code: "em005_00",
        names: ["Gravios", "铠龙"],
        search: "em005_00 gravios kailong kl",
        first_random: true,
        fixed_init: [0, 0],
        titles: [[c"Gravios (em005_00)###em005_00", c"* Gravios (em005_00)###em005_00", c"[!] Gravios (em005_00)###em005_00"], [c"铠龙 (em005_00)###em005_00", c"* 铠龙 (em005_00)###em005_00", c"[!] 铠龙 (em005_00)###em005_00"]],
        keys: ["em005_00_g0", "em005_00_g1"],
        combos: [[c"Group 0###em005_00_g0", c"Group 1###em005_00_g1"], [c"组 0###em005_00_g0", c"组 1###em005_00_g1"]],
        groups: [
            &[
                Candidate { id: 1, part: 5, init_ranks: 3, short_names: ["Head", "头"], labels: [c"1: Head [part 5, HR/G]", c"1: 头 [部位 5, 上位/G位]"] },
            ],
            &[
                Candidate { id: 2, part: 4, init_ranks: 3, short_names: ["Leg B", "脚 B"], labels: [c"2: Leg B [part 4, HR/G]", c"2: 脚 B [部位 4, 上位/G位]"] },
                Candidate { id: 3, part: 3, init_ranks: 3, short_names: ["Leg A", "脚 A"], labels: [c"3: Leg A [part 3, HR/G]", c"3: 脚 A [部位 3, 上位/G位]"] },
                Candidate { id: 4, part: 7, init_ranks: 3, short_names: ["Tail", "尾"], labels: [c"4: Tail [part 7, HR/G]", c"4: 尾 [部位 7, 上位/G位]"] },
            ],
        ],
    },
    Form {
        type_id: 0x0007,
        code: "em007_00",
        names: ["Diablos", "角龙"],
        search: "em007_00 diablos jiaolong jl",
        first_random: true,
        fixed_init: [0, 0],
        titles: [[c"Diablos (em007_00)###em007_00", c"* Diablos (em007_00)###em007_00", c"[!] Diablos (em007_00)###em007_00"], [c"角龙 (em007_00)###em007_00", c"* 角龙 (em007_00)###em007_00", c"[!] 角龙 (em007_00)###em007_00"]],
        keys: ["em007_00_g0", "em007_00_g1"],
        combos: [[c"Group 0###em007_00_g0", c"Group 1###em007_00_g1"], [c"组 0###em007_00_g0", c"组 1###em007_00_g1"]],
        groups: [
            &[
                Candidate { id: 1, part: 6, init_ranks: 3, short_names: ["Head", "头"], labels: [c"1: Head [part 6, HR/G]", c"1: 头 [部位 6, 上位/G位]"] },
            ],
            &[
                Candidate { id: 2, part: 3, init_ranks: 3, short_names: ["Leg A", "脚 A"], labels: [c"2: Leg A [part 3, HR/G]", c"2: 脚 A [部位 3, 上位/G位]"] },
                Candidate { id: 3, part: 4, init_ranks: 3, short_names: ["Leg B", "脚 B"], labels: [c"3: Leg B [part 4, HR/G]", c"3: 脚 B [部位 4, 上位/G位]"] },
                Candidate { id: 4, part: 7, init_ranks: 3, short_names: ["Tail (with tip)", "尾（含尾尖）"], labels: [c"4: Tail (with tip) [part 7, HR/G]", c"4: 尾（含尾尖） [部位 7, 上位/G位]"] },
            ],
        ],
    },
    Form {
        type_id: 0x0008,
        code: "em008_00",
        names: ["Yian Kut-Ku", "怪鸟"],
        search: "em008_00 yian kut-ku guainiao gn",
        first_random: true,
        fixed_init: [0, 0],
        titles: [[c"Yian Kut-Ku (em008_00)###em008_00", c"* Yian Kut-Ku (em008_00)###em008_00", c"[!] Yian Kut-Ku (em008_00)###em008_00"], [c"怪鸟 (em008_00)###em008_00", c"* 怪鸟 (em008_00)###em008_00", c"[!] 怪鸟 (em008_00)###em008_00"]],
        keys: ["em008_00_g0", "em008_00_g1"],
        combos: [[c"Group 0###em008_00_g0", c"Group 1###em008_00_g1"], [c"组 0###em008_00_g0", c"组 1###em008_00_g1"]],
        groups: [
            &[
                Candidate { id: 1, part: 6, init_ranks: 3, short_names: ["Head", "头"], labels: [c"1: Head [part 6, HR/G]", c"1: 头 [部位 6, 上位/G位]"] },
            ],
            &[
                Candidate { id: 2, part: 4, init_ranks: 3, short_names: ["Leg B", "脚 B"], labels: [c"2: Leg B [part 4, HR/G]", c"2: 脚 B [部位 4, 上位/G位]"] },
                Candidate { id: 3, part: 3, init_ranks: 3, short_names: ["Leg A", "脚 A"], labels: [c"3: Leg A [part 3, HR/G]", c"3: 脚 A [部位 3, 上位/G位]"] },
            ],
        ],
    },
    Form {
        type_id: 0x0009,
        code: "em009_00",
        names: ["Gypceros", "毒怪鸟"],
        search: "em009_00 gypceros duguainiao dgn",
        first_random: true,
        fixed_init: [0, 0],
        titles: [[c"Gypceros (em009_00)###em009_00", c"* Gypceros (em009_00)###em009_00", c"[!] Gypceros (em009_00)###em009_00"], [c"毒怪鸟 (em009_00)###em009_00", c"* 毒怪鸟 (em009_00)###em009_00", c"[!] 毒怪鸟 (em009_00)###em009_00"]],
        keys: ["em009_00_g0", "em009_00_g1"],
        combos: [[c"Group 0###em009_00_g0", c"Group 1###em009_00_g1"], [c"组 0###em009_00_g0", c"组 1###em009_00_g1"]],
        groups: [
            &[
                Candidate { id: 1, part: 6, init_ranks: 3, short_names: ["Head", "头"], labels: [c"1: Head [part 6, HR/G]", c"1: 头 [部位 6, 上位/G位]"] },
            ],
            &[
                Candidate { id: 2, part: 4, init_ranks: 3, short_names: ["Leg B", "脚 B"], labels: [c"2: Leg B [part 4, HR/G]", c"2: 脚 B [部位 4, 上位/G位]"] },
                Candidate { id: 3, part: 3, init_ranks: 3, short_names: ["Leg A", "脚 A"], labels: [c"3: Leg A [part 3, HR/G]", c"3: 脚 A [部位 3, 上位/G位]"] },
            ],
        ],
    },
    Form {
        type_id: 0x000A,
        code: "em010_00",
        names: ["Plesioth", "水龙"],
        search: "em010_00 plesioth shuilong sl",
        first_random: true,
        fixed_init: [0, 0],
        titles: [[c"Plesioth (em010_00)###em010_00", c"* Plesioth (em010_00)###em010_00", c"[!] Plesioth (em010_00)###em010_00"], [c"水龙 (em010_00)###em010_00", c"* 水龙 (em010_00)###em010_00", c"[!] 水龙 (em010_00)###em010_00"]],
        keys: ["em010_00_g0", "em010_00_g1"],
        combos: [[c"Group 0###em010_00_g0", c"Group 1###em010_00_g1"], [c"组 0###em010_00_g0", c"组 1###em010_00_g1"]],
        groups: [
            &[
                Candidate { id: 1, part: 0, init_ranks: 3, short_names: ["Head", "头"], labels: [c"1: Head [part 0, HR/G]", c"1: 头 [部位 0, 上位/G位]"] },
                Candidate { id: 2, part: 6, init_ranks: 3, short_names: ["Leg B", "脚 B"], labels: [c"2: Leg B [part 6, HR/G]", c"2: 脚 B [部位 6, 上位/G位]"] },
            ],
            &[
                Candidate { id: 3, part: 7, init_ranks: 3, short_names: ["Tail", "尾"], labels: [c"3: Tail [part 7, HR/G]", c"3: 尾 [部位 7, 上位/G位]"] },
            ],
        ],
    },
    Form {
        type_id: 0x0012,
        code: "em018_00",
        names: ["Yian Garuga", "黑狼鸟"],
        search: "em018_00 yian garuga heilangniao hln",
        first_random: true,
        fixed_init: [0, 0],
        titles: [[c"Yian Garuga (em018_00)###em018_00", c"* Yian Garuga (em018_00)###em018_00", c"[!] Yian Garuga (em018_00)###em018_00"], [c"黑狼鸟 (em018_00)###em018_00", c"* 黑狼鸟 (em018_00)###em018_00", c"[!] 黑狼鸟 (em018_00)###em018_00"]],
        keys: ["em018_00_g0", "em018_00_g1"],
        combos: [[c"Group 0###em018_00_g0", c"Group 1###em018_00_g1"], [c"组 0###em018_00_g0", c"组 1###em018_00_g1"]],
        groups: [
            &[
                Candidate { id: 1, part: 6, init_ranks: 3, short_names: ["Head", "头"], labels: [c"1: Head [part 6, HR/G]", c"1: 头 [部位 6, 上位/G位]"] },
                Candidate { id: 4, part: 7, init_ranks: 3, short_names: ["Tail", "尾"], labels: [c"4: Tail [part 7, HR/G]", c"4: 尾 [部位 7, 上位/G位]"] },
            ],
            &[
                Candidate { id: 2, part: 4, init_ranks: 3, short_names: ["Leg B", "脚 B"], labels: [c"2: Leg B [part 4, HR/G]", c"2: 脚 B [部位 4, 上位/G位]"] },
                Candidate { id: 3, part: 3, init_ranks: 3, short_names: ["Leg A", "脚 A"], labels: [c"3: Leg A [part 3, HR/G]", c"3: 脚 A [部位 3, 上位/G位]"] },
            ],
        ],
    },
    Form {
        type_id: 0x0013,
        code: "em019_00",
        names: ["Daimyo Hermitaur", "盾蟹"],
        search: "em019_00 daimyo hermitaur dunxie dx",
        first_random: true,
        fixed_init: [0, 0],
        titles: [[c"Daimyo Hermitaur (em019_00)###em019_00", c"* Daimyo Hermitaur (em019_00)###em019_00", c"[!] Daimyo Hermitaur (em019_00)###em019_00"], [c"盾蟹 (em019_00)###em019_00", c"* 盾蟹 (em019_00)###em019_00", c"[!] 盾蟹 (em019_00)###em019_00"]],
        keys: ["em019_00_g0", "em019_00_g1"],
        combos: [[c"Group 0###em019_00_g0", c"Group 1###em019_00_g1"], [c"组 0###em019_00_g0", c"组 1###em019_00_g1"]],
        groups: [
            &[
                Candidate { id: 1, part: 6, init_ranks: 3, short_names: ["Claw B", "钳 B"], labels: [c"1: Claw B [part 6, HR/G]", c"1: 钳 B [部位 6, 上位/G位]"] },
            ],
            &[
                Candidate { id: 2, part: 2, init_ranks: 3, short_names: ["Shell", "背壳"], labels: [c"2: Shell [part 2, HR/G]", c"2: 背壳 [部位 2, 上位/G位]"] },
                Candidate { id: 3, part: 3, init_ranks: 3, short_names: ["Leg A", "脚 A"], labels: [c"3: Leg A [part 3, HR/G]", c"3: 脚 A [部位 3, 上位/G位]"] },
            ],
        ],
    },
    Form {
        type_id: 0x0014,
        code: "em020_00",
        names: ["Shogun Ceanataur", "镰蟹"],
        search: "em020_00 shogun ceanataur lianxie lx",
        first_random: true,
        fixed_init: [0, 0],
        titles: [[c"Shogun Ceanataur (em020_00)###em020_00", c"* Shogun Ceanataur (em020_00)###em020_00", c"[!] Shogun Ceanataur (em020_00)###em020_00"], [c"镰蟹 (em020_00)###em020_00", c"* 镰蟹 (em020_00)###em020_00", c"[!] 镰蟹 (em020_00)###em020_00"]],
        keys: ["em020_00_g0", "em020_00_g1"],
        combos: [[c"Group 0###em020_00_g0", c"Group 1###em020_00_g1"], [c"组 0###em020_00_g0", c"组 1###em020_00_g1"]],
        groups: [
            &[
                Candidate { id: 1, part: 6, init_ranks: 3, short_names: ["Scythe B", "镰爪 B"], labels: [c"1: Scythe B [part 6, HR/G]", c"1: 镰爪 B [部位 6, 上位/G位]"] },
                Candidate { id: 2, part: 5, init_ranks: 3, short_names: ["Scythe A", "镰爪 A"], labels: [c"2: Scythe A [part 5, HR/G]", c"2: 镰爪 A [部位 5, 上位/G位]"] },
            ],
            &[
                Candidate { id: 3, part: 4, init_ranks: 3, short_names: ["Leg B", "脚 B"], labels: [c"3: Leg B [part 4, HR/G]", c"3: 脚 B [部位 4, 上位/G位]"] },
            ],
        ],
    },
    Form {
        type_id: 0x0015,
        code: "em021_00",
        names: ["Congalala", "桃毛兽"],
        search: "em021_00 congalala taomaoshou tms",
        first_random: true,
        fixed_init: [0, 0],
        titles: [[c"Congalala (em021_00)###em021_00", c"* Congalala (em021_00)###em021_00", c"[!] Congalala (em021_00)###em021_00"], [c"桃毛兽 (em021_00)###em021_00", c"* 桃毛兽 (em021_00)###em021_00", c"[!] 桃毛兽 (em021_00)###em021_00"]],
        keys: ["em021_00_g0", "em021_00_g1"],
        combos: [[c"Group 0###em021_00_g0", c"Group 1###em021_00_g1"], [c"组 0###em021_00_g0", c"组 1###em021_00_g1"]],
        groups: [
            &[
                Candidate { id: 1, part: 0, init_ranks: 2, short_names: ["Head", "头"], labels: [c"1: Head [part 0, G only]", c"1: 头 [部位 0, 仅G位]"] },
                Candidate { id: 2, part: 1, init_ranks: 2, short_names: ["Torso", "躯干"], labels: [c"2: Torso [part 1, G only]", c"2: 躯干 [部位 1, 仅G位]"] },
            ],
            &[
                Candidate { id: 3, part: 4, init_ranks: 2, short_names: ["Tail", "尾"], labels: [c"3: Tail [part 4, G only]", c"3: 尾 [部位 4, 仅G位]"] },
            ],
        ],
    },
    Form {
        type_id: 0x0016,
        code: "em022_00",
        names: ["Blangonga", "雪狮子"],
        search: "em022_00 blangonga xueshizi xsz",
        first_random: true,
        fixed_init: [0, 0],
        titles: [[c"Blangonga (em022_00)###em022_00", c"* Blangonga (em022_00)###em022_00", c"[!] Blangonga (em022_00)###em022_00"], [c"雪狮子 (em022_00)###em022_00", c"* 雪狮子 (em022_00)###em022_00", c"[!] 雪狮子 (em022_00)###em022_00"]],
        keys: ["em022_00_g0", "em022_00_g1"],
        combos: [[c"Group 0###em022_00_g0", c"Group 1###em022_00_g1"], [c"组 0###em022_00_g0", c"组 1###em022_00_g1"]],
        groups: [
            &[
                Candidate { id: 1, part: 1, init_ranks: 3, short_names: ["Arm A", "前肢（手）A"], labels: [c"1: Arm A [part 1, HR/G]", c"1: 前肢（手）A [部位 1, 上位/G位]"] },
            ],
            &[
                Candidate { id: 2, part: 2, init_ranks: 3, short_names: ["Arm B", "前肢（手）B"], labels: [c"2: Arm B [part 2, HR/G]", c"2: 前肢（手）B [部位 2, 上位/G位]"] },
            ],
        ],
    },
    Form {
        type_id: 0x0017,
        code: "em023_00",
        names: ["Rajang", "金狮子"],
        search: "em023_00 rajang jinshizi jsz",
        first_random: true,
        fixed_init: [0, 0],
        titles: [[c"Rajang (em023_00)###em023_00", c"* Rajang (em023_00)###em023_00", c"[!] Rajang (em023_00)###em023_00"], [c"金狮子 (em023_00)###em023_00", c"* 金狮子 (em023_00)###em023_00", c"[!] 金狮子 (em023_00)###em023_00"]],
        keys: ["em023_00_g0", "em023_00_g1"],
        combos: [[c"Group 0###em023_00_g0", c"Group 1###em023_00_g1"], [c"组 0###em023_00_g0", c"组 1###em023_00_g1"]],
        groups: [
            &[
                Candidate { id: 3, part: 0, init_ranks: 2, short_names: ["Head", "头"], labels: [c"3: Head [part 0, G only]", c"3: 头 [部位 0, 仅G位]"] },
                Candidate { id: 1, part: 1, init_ranks: 1, short_names: ["Arm A", "前肢（手）A"], labels: [c"1: Arm A [part 1, HR only]", c"1: 前肢（手）A [部位 1, 仅上位]"] },
            ],
            &[
                Candidate { id: 1, part: 1, init_ranks: 2, short_names: ["Arm A", "前肢（手）A"], labels: [c"1: Arm A [part 1, G only]", c"1: 前肢（手）A [部位 1, 仅G位]"] },
                Candidate { id: 2, part: 2, init_ranks: 3, short_names: ["Arm B", "前肢（手）B"], labels: [c"2: Arm B [part 2, HR/G]", c"2: 前肢（手）B [部位 2, 上位/G位]"] },
            ],
        ],
    },
    Form {
        type_id: 0x0020,
        code: "em032_00",
        names: ["Tigrex", "轰龙"],
        search: "em032_00 tigrex honglong hl",
        first_random: false,
        fixed_init: [1, 2],
        titles: [[c"Tigrex (em032_00)###em032_00", c"* Tigrex (em032_00)###em032_00", c"[!] Tigrex (em032_00)###em032_00"], [c"轰龙 (em032_00)###em032_00", c"* 轰龙 (em032_00)###em032_00", c"[!] 轰龙 (em032_00)###em032_00"]],
        keys: ["em032_00_g0", "em032_00_g1"],
        combos: [[c"Group 0###em032_00_g0", c"Group 1###em032_00_g1"], [c"组 0###em032_00_g0", c"组 1###em032_00_g1"]],
        groups: [
            &[
                Candidate { id: 1, part: 0, init_ranks: 3, short_names: ["Head", "头"], labels: [c"1: Head [part 0, HR/G, vanilla init]", c"1: 头 [部位 0, 上位/G位, 原生开局]"] },
                Candidate { id: 3, part: 4, init_ranks: 0, short_names: ["Foreleg A", "前肢 A"], labels: [c"3: Foreleg A [part 4, HR/G, non-initial]", c"3: 前肢 A [部位 4, 上位/G位, 非原生开局]"] },
            ],
            &[
                Candidate { id: 2, part: 3, init_ranks: 3, short_names: ["Tail", "尾"], labels: [c"2: Tail [part 3, HR/G, vanilla init]", c"2: 尾 [部位 3, 上位/G位, 原生开局]"] },
                Candidate { id: 4, part: 6, init_ranks: 0, short_names: ["Foreleg B", "前肢 B"], labels: [c"4: Foreleg B [part 6, HR/G, non-initial]", c"4: 前肢 B [部位 6, 上位/G位, 非原生开局]"] },
            ],
        ],
    },
    Form {
        type_id: 0x0024,
        code: "em036_00",
        names: ["Lavasioth", "溶岩龙"],
        search: "em036_00 lavasioth rongyanlong ryl",
        first_random: true,
        fixed_init: [0, 0],
        titles: [[c"Lavasioth (em036_00)###em036_00", c"* Lavasioth (em036_00)###em036_00", c"[!] Lavasioth (em036_00)###em036_00"], [c"溶岩龙 (em036_00)###em036_00", c"* 溶岩龙 (em036_00)###em036_00", c"[!] 溶岩龙 (em036_00)###em036_00"]],
        keys: ["em036_00_g0", "em036_00_g1"],
        combos: [[c"Group 0###em036_00_g0", c"Group 1###em036_00_g1"], [c"组 0###em036_00_g0", c"组 1###em036_00_g1"]],
        groups: [
            &[
                Candidate { id: 1, part: 6, init_ranks: 3, short_names: ["Head/Neck", "头/颈"], labels: [c"1: Head/Neck [part 6, HR/G]", c"1: 头/颈 [部位 6, 上位/G位]"] },
            ],
            &[
                Candidate { id: 2, part: 4, init_ranks: 3, short_names: ["Leg B", "脚 B"], labels: [c"2: Leg B [part 4, HR/G]", c"2: 脚 B [部位 4, 上位/G位]"] },
                Candidate { id: 4, part: 7, init_ranks: 3, short_names: ["Tail/Tail base", "尾/尾根背部"], labels: [c"4: Tail/Tail base [part 7, HR/G]", c"4: 尾/尾根背部 [部位 7, 上位/G位]"] },
            ],
        ],
    },
    Form {
        type_id: 0x0025,
        code: "em037_00",
        names: ["Nargacuga", "迅龙"],
        search: "em037_00 nargacuga xunlong xl",
        first_random: false,
        fixed_init: [1, 2],
        titles: [[c"Nargacuga (em037_00)###em037_00", c"* Nargacuga (em037_00)###em037_00", c"[!] Nargacuga (em037_00)###em037_00"], [c"迅龙 (em037_00)###em037_00", c"* 迅龙 (em037_00)###em037_00", c"[!] 迅龙 (em037_00)###em037_00"]],
        keys: ["em037_00_g0", "em037_00_g1"],
        combos: [[c"Group 0###em037_00_g0", c"Group 1###em037_00_g1"], [c"组 0###em037_00_g0", c"组 1###em037_00_g1"]],
        groups: [
            &[
                Candidate { id: 1, part: 6, init_ranks: 3, short_names: ["Bladewing B", "刃翼 B"], labels: [c"1: Bladewing B [part 6, HR/G, vanilla init]", c"1: 刃翼 B [部位 6, 上位/G位, 原生开局]"] },
                Candidate { id: 5, part: 3, init_ranks: 0, short_names: ["Tail (with tip)", "尾（含尾尖）"], labels: [c"5: Tail (with tip) [part 3, HR/G, non-initial]", c"5: 尾（含尾尖） [部位 3, 上位/G位, 非原生开局]"] },
            ],
            &[
                Candidate { id: 2, part: 2, init_ranks: 3, short_names: ["Bladewing A", "刃翼 A"], labels: [c"2: Bladewing A [part 2, HR/G, vanilla init]", c"2: 刃翼 A [部位 2, 上位/G位, 原生开局]"] },
                Candidate { id: 3, part: 7, init_ranks: 0, short_names: ["Hind leg B", "后脚 B"], labels: [c"3: Hind leg B [part 7, HR/G, non-initial]", c"3: 后脚 B [部位 7, 上位/G位, 非原生开局]"] },
            ],
        ],
    },
    Form {
        type_id: 0x002A,
        code: "em042_00",
        names: ["Barioth", "冰牙龙"],
        search: "em042_00 barioth bingyalong byl",
        first_random: false,
        fixed_init: [1, 4],
        titles: [[c"Barioth (em042_00)###em042_00", c"* Barioth (em042_00)###em042_00", c"[!] Barioth (em042_00)###em042_00"], [c"冰牙龙 (em042_00)###em042_00", c"* 冰牙龙 (em042_00)###em042_00", c"[!] 冰牙龙 (em042_00)###em042_00"]],
        keys: ["em042_00_g0", "em042_00_g1"],
        combos: [[c"Group 0###em042_00_g0", c"Group 1###em042_00_g1"], [c"组 0###em042_00_g0", c"组 1###em042_00_g1"]],
        groups: [
            &[
                Candidate { id: 1, part: 0, init_ranks: 3, short_names: ["Head", "头"], labels: [c"1: Head [part 0, HR/G, vanilla init]", c"1: 头 [部位 0, 上位/G位, 原生开局]"] },
                Candidate { id: 2, part: 2, init_ranks: 0, short_names: ["Wing A", "翼 A"], labels: [c"2: Wing A [part 2, HR/G, non-initial]", c"2: 翼 A [部位 2, 上位/G位, 非原生开局]"] },
            ],
            &[
                Candidate { id: 4, part: 7, init_ranks: 3, short_names: ["Tail", "尾"], labels: [c"4: Tail [part 7, HR/G, vanilla init]", c"4: 尾 [部位 7, 上位/G位, 原生开局]"] },
                Candidate { id: 3, part: 3, init_ranks: 0, short_names: ["Wing B", "翼 B"], labels: [c"3: Wing B [part 3, HR/G, non-initial]", c"3: 翼 B [部位 3, 上位/G位, 非原生开局]"] },
            ],
        ],
    },
    Form {
        type_id: 0x002B,
        code: "em043_00",
        names: ["Deviljho", "恐暴龙"],
        search: "em043_00 deviljho kongbaolong kbl",
        first_random: true,
        fixed_init: [0, 0],
        titles: [[c"Deviljho (em043_00)###em043_00", c"* Deviljho (em043_00)###em043_00", c"[!] Deviljho (em043_00)###em043_00"], [c"恐暴龙 (em043_00)###em043_00", c"* 恐暴龙 (em043_00)###em043_00", c"[!] 恐暴龙 (em043_00)###em043_00"]],
        keys: ["em043_00_g0", "em043_00_g1"],
        combos: [[c"Group 0###em043_00_g0", c"Group 1###em043_00_g1"], [c"组 0###em043_00_g0", c"组 1###em043_00_g1"]],
        groups: [
            &[
                Candidate { id: 1, part: 0, init_ranks: 3, short_names: ["Head", "头"], labels: [c"1: Head [part 0, HR/G]", c"1: 头 [部位 0, 上位/G位]"] },
            ],
            &[
                Candidate { id: 2, part: 4, init_ranks: 3, short_names: ["Hind leg A", "后脚 A"], labels: [c"2: Hind leg A [part 4, HR/G]", c"2: 后脚 A [部位 4, 上位/G位]"] },
                Candidate { id: 3, part: 5, init_ranks: 3, short_names: ["Hind leg B", "后脚 B"], labels: [c"3: Hind leg B [part 5, HR/G]", c"3: 后脚 B [部位 5, 上位/G位]"] },
            ],
        ],
    },
    Form {
        type_id: 0x002C,
        code: "em044_00",
        names: ["Barroth", "土沙龙"],
        search: "em044_00 barroth tushalong tsl",
        first_random: true,
        fixed_init: [0, 0],
        titles: [[c"Barroth (em044_00)###em044_00", c"* Barroth (em044_00)###em044_00", c"[!] Barroth (em044_00)###em044_00"], [c"土沙龙 (em044_00)###em044_00", c"* 土沙龙 (em044_00)###em044_00", c"[!] 土沙龙 (em044_00)###em044_00"]],
        keys: ["em044_00_g0", "em044_00_g1"],
        combos: [[c"Group 0###em044_00_g0", c"Group 1###em044_00_g1"], [c"组 0###em044_00_g0", c"组 1###em044_00_g1"]],
        groups: [
            &[
                Candidate { id: 1, part: 0, init_ranks: 3, short_names: ["Head", "头"], labels: [c"1: Head [part 0, HR/G]", c"1: 头 [部位 0, 上位/G位]"] },
            ],
            &[
                Candidate { id: 2, part: 4, init_ranks: 3, short_names: ["Leg B", "脚 B"], labels: [c"2: Leg B [part 4, HR/G]", c"2: 脚 B [部位 4, 上位/G位]"] },
                Candidate { id: 4, part: 5, init_ranks: 3, short_names: ["Tail", "尾"], labels: [c"4: Tail [part 5, HR/G]", c"4: 尾 [部位 5, 上位/G位]"] },
            ],
        ],
    },
    Form {
        type_id: 0x002D,
        code: "em045_00",
        names: ["Uragaan", "爆锤龙"],
        search: "em045_00 uragaan baochuilong bcl",
        first_random: true,
        fixed_init: [0, 0],
        titles: [[c"Uragaan (em045_00)###em045_00", c"* Uragaan (em045_00)###em045_00", c"[!] Uragaan (em045_00)###em045_00"], [c"爆锤龙 (em045_00)###em045_00", c"* 爆锤龙 (em045_00)###em045_00", c"[!] 爆锤龙 (em045_00)###em045_00"]],
        keys: ["em045_00_g0", "em045_00_g1"],
        combos: [[c"Group 0###em045_00_g0", c"Group 1###em045_00_g1"], [c"组 0###em045_00_g0", c"组 1###em045_00_g1"]],
        groups: [
            &[
                Candidate { id: 1, part: 0, init_ranks: 3, short_names: ["Head", "头"], labels: [c"1: Head [part 0, HR/G]", c"1: 头 [部位 0, 上位/G位]"] },
                Candidate { id: 2, part: 2, init_ranks: 3, short_names: ["Torso (back/belly)", "躯干（背/腹）"], labels: [c"2: Torso (back/belly) [part 2, HR/G]", c"2: 躯干（背/腹） [部位 2, 上位/G位]"] },
            ],
            &[
                Candidate { id: 3, part: 6, init_ranks: 3, short_names: ["Tail (with tip)", "尾（含尾尖）"], labels: [c"3: Tail (with tip) [part 6, HR/G]", c"3: 尾（含尾尖） [部位 6, 上位/G位]"] },
            ],
        ],
    },
    Form {
        type_id: 0x002E,
        code: "em046_00",
        names: ["Lagiacrus", "海龙"],
        search: "em046_00 lagiacrus hailong hl",
        first_random: true,
        fixed_init: [0, 0],
        titles: [[c"Lagiacrus (em046_00)###em046_00", c"* Lagiacrus (em046_00)###em046_00", c"[!] Lagiacrus (em046_00)###em046_00"], [c"海龙 (em046_00)###em046_00", c"* 海龙 (em046_00)###em046_00", c"[!] 海龙 (em046_00)###em046_00"]],
        keys: ["em046_00_g0", "em046_00_g1"],
        combos: [[c"Group 0###em046_00_g0", c"Group 1###em046_00_g1"], [c"组 0###em046_00_g0", c"组 1###em046_00_g1"]],
        groups: [
            &[
                Candidate { id: 1, part: 0, init_ranks: 3, short_names: ["Head", "头"], labels: [c"1: Head [part 0, HR/G]", c"1: 头 [部位 0, 上位/G位]"] },
            ],
            &[
                Candidate { id: 4, part: 6, init_ranks: 3, short_names: ["Tail", "尾"], labels: [c"4: Tail [part 6, HR/G]", c"4: 尾 [部位 6, 上位/G位]"] },
                Candidate { id: 5, part: 3, init_ranks: 3, short_names: ["Back", "背"], labels: [c"5: Back [part 3, HR/G]", c"5: 背 [部位 3, 上位/G位]"] },
            ],
        ],
    },
    Form {
        type_id: 0x002F,
        code: "em047_00",
        names: ["Royal Ludroth", "水兽"],
        search: "em047_00 royal ludroth shuishou ss",
        first_random: true,
        fixed_init: [0, 0],
        titles: [[c"Royal Ludroth (em047_00)###em047_00", c"* Royal Ludroth (em047_00)###em047_00", c"[!] Royal Ludroth (em047_00)###em047_00"], [c"水兽 (em047_00)###em047_00", c"* 水兽 (em047_00)###em047_00", c"[!] 水兽 (em047_00)###em047_00"]],
        keys: ["em047_00_g0", "em047_00_g1"],
        combos: [[c"Group 0###em047_00_g0", c"Group 1###em047_00_g1"], [c"组 0###em047_00_g0", c"组 1###em047_00_g1"]],
        groups: [
            &[
                Candidate { id: 1, part: 0, init_ranks: 3, short_names: ["Head", "头"], labels: [c"1: Head [part 0, HR/G]", c"1: 头 [部位 0, 上位/G位]"] },
                Candidate { id: 3, part: 4, init_ranks: 3, short_names: ["Leg B (front/hind)", "脚 B（前脚/后脚）"], labels: [c"3: Leg B (front/hind) [part 4, HR/G]", c"3: 脚 B（前脚/后脚） [部位 4, 上位/G位]"] },
            ],
            &[
                Candidate { id: 2, part: 3, init_ranks: 3, short_names: ["Leg A (front/hind)", "脚 A（前脚/后脚）"], labels: [c"2: Leg A (front/hind) [part 3, HR/G]", c"2: 脚 A（前脚/后脚） [部位 3, 上位/G位]"] },
                Candidate { id: 4, part: 5, init_ranks: 3, short_names: ["Tail", "尾"], labels: [c"4: Tail [part 5, HR/G]", c"4: 尾 [部位 5, 上位/G位]"] },
            ],
        ],
    },
    Form {
        type_id: 0x0031,
        code: "em049_00",
        names: ["Agnaktor", "炎戈龙"],
        search: "em049_00 agnaktor yangelong ygl",
        first_random: true,
        fixed_init: [0, 0],
        titles: [[c"Agnaktor (em049_00)###em049_00", c"* Agnaktor (em049_00)###em049_00", c"[!] Agnaktor (em049_00)###em049_00"], [c"炎戈龙 (em049_00)###em049_00", c"* 炎戈龙 (em049_00)###em049_00", c"[!] 炎戈龙 (em049_00)###em049_00"]],
        keys: ["em049_00_g0", "em049_00_g1"],
        combos: [[c"Group 0###em049_00_g0", c"Group 1###em049_00_g1"], [c"组 0###em049_00_g0", c"组 1###em049_00_g1"]],
        groups: [
            &[
                Candidate { id: 1, part: 0, init_ranks: 3, short_names: ["Head", "头"], labels: [c"1: Head [part 0, HR/G]", c"1: 头 [部位 0, 上位/G位]"] },
                Candidate { id: 3, part: 3, init_ranks: 3, short_names: ["Foreleg B", "前肢 B"], labels: [c"3: Foreleg B [part 3, HR/G]", c"3: 前肢 B [部位 3, 上位/G位]"] },
            ],
            &[
                Candidate { id: 2, part: 6, init_ranks: 3, short_names: ["Torso (neck/back/chest)", "躯干（颈/背/胸）"], labels: [c"2: Torso (neck/back/chest) [part 6, HR/G]", c"2: 躯干（颈/背/胸） [部位 6, 上位/G位]"] },
                Candidate { id: 4, part: 2, init_ranks: 3, short_names: ["Foreleg A", "前肢 A"], labels: [c"4: Foreleg A [part 2, HR/G]", c"4: 前肢 A [部位 2, 上位/G位]"] },
            ],
        ],
    },
    Form {
        type_id: 0x0037,
        code: "em055_00",
        names: ["Duramboros", "尾槌龙"],
        search: "em055_00 duramboros weichuilong wcl",
        first_random: true,
        fixed_init: [0, 0],
        titles: [[c"Duramboros (em055_00)###em055_00", c"* Duramboros (em055_00)###em055_00", c"[!] Duramboros (em055_00)###em055_00"], [c"尾槌龙 (em055_00)###em055_00", c"* 尾槌龙 (em055_00)###em055_00", c"[!] 尾槌龙 (em055_00)###em055_00"]],
        keys: ["em055_00_g0", "em055_00_g1"],
        combos: [[c"Group 0###em055_00_g0", c"Group 1###em055_00_g1"], [c"组 0###em055_00_g0", c"组 1###em055_00_g1"]],
        groups: [
            &[
                Candidate { id: 1, part: 0, init_ranks: 3, short_names: ["Head (horn)", "头（含角）"], labels: [c"1: Head (horn) [part 0, HR/G]", c"1: 头（含角） [部位 0, 上位/G位]"] },
                Candidate { id: 3, part: 4, init_ranks: 3, short_names: ["Hind leg A", "后脚 A"], labels: [c"3: Hind leg A [part 4, HR/G]", c"3: 后脚 A [部位 4, 上位/G位]"] },
            ],
            &[
                Candidate { id: 2, part: 5, init_ranks: 3, short_names: ["Hind leg B", "后脚 B"], labels: [c"2: Hind leg B [part 5, HR/G]", c"2: 后脚 B [部位 5, 上位/G位]"] },
                Candidate { id: 4, part: 7, init_ranks: 3, short_names: ["Tail tip", "尾尖"], labels: [c"4: Tail tip [part 7, HR/G]", c"4: 尾尖 [部位 7, 上位/G位]"] },
            ],
        ],
    },
    Form {
        type_id: 0x0038,
        code: "em056_00",
        names: ["Nibelsnarf", "潜口龙"],
        search: "em056_00 nibelsnarf qiankoulong qkl",
        first_random: true,
        fixed_init: [0, 0],
        titles: [[c"Nibelsnarf (em056_00)###em056_00", c"* Nibelsnarf (em056_00)###em056_00", c"[!] Nibelsnarf (em056_00)###em056_00"], [c"潜口龙 (em056_00)###em056_00", c"* 潜口龙 (em056_00)###em056_00", c"[!] 潜口龙 (em056_00)###em056_00"]],
        keys: ["em056_00_g0", "em056_00_g1"],
        combos: [[c"Group 0###em056_00_g0", c"Group 1###em056_00_g1"], [c"组 0###em056_00_g0", c"组 1###em056_00_g1"]],
        groups: [
            &[
                Candidate { id: 1, part: 0, init_ranks: 3, short_names: ["Head (snout)", "头（含鼻）"], labels: [c"1: Head (snout) [part 0, HR/G]", c"1: 头（含鼻） [部位 0, 上位/G位]"] },
            ],
            &[
                Candidate { id: 2, part: 3, init_ranks: 3, short_names: ["Front leg B", "前脚 B"], labels: [c"2: Front leg B [part 3, HR/G]", c"2: 前脚 B [部位 3, 上位/G位]"] },
                Candidate { id: 3, part: 2, init_ranks: 3, short_names: ["Front leg A", "前脚 A"], labels: [c"3: Front leg A [part 2, HR/G]", c"3: 前脚 A [部位 2, 上位/G位]"] },
            ],
        ],
    },
    Form {
        type_id: 0x0039,
        code: "em057_00",
        names: ["Zinogre", "雷狼龙"],
        search: "em057_00 zinogre leilanglong lll",
        first_random: true,
        fixed_init: [0, 0],
        titles: [[c"Zinogre (em057_00)###em057_00", c"* Zinogre (em057_00)###em057_00", c"[!] Zinogre (em057_00)###em057_00"], [c"雷狼龙 (em057_00)###em057_00", c"* 雷狼龙 (em057_00)###em057_00", c"[!] 雷狼龙 (em057_00)###em057_00"]],
        keys: ["em057_00_g0", "em057_00_g1"],
        combos: [[c"Group 0###em057_00_g0", c"Group 1###em057_00_g1"], [c"组 0###em057_00_g0", c"组 1###em057_00_g1"]],
        groups: [
            &[
                Candidate { id: 1, part: 0, init_ranks: 3, short_names: ["Head", "头"], labels: [c"1: Head [part 0, HR/G]", c"1: 头 [部位 0, 上位/G位]"] },
                Candidate { id: 2, part: 4, init_ranks: 3, short_names: ["Arm B", "前肢（手）B"], labels: [c"2: Arm B [part 4, HR/G]", c"2: 前肢（手）B [部位 4, 上位/G位]"] },
                Candidate { id: 3, part: 3, init_ranks: 3, short_names: ["Arm A", "前肢（手）A"], labels: [c"3: Arm A [part 3, HR/G]", c"3: 前肢（手）A [部位 3, 上位/G位]"] },
            ],
            &[
                Candidate { id: 4, part: 7, init_ranks: 3, short_names: ["Tail", "尾"], labels: [c"4: Tail [part 7, HR/G]", c"4: 尾 [部位 7, 上位/G位]"] },
            ],
        ],
    },
    Form {
        type_id: 0x003F,
        code: "em063_00",
        names: ["Brachydios", "碎龙"],
        search: "em063_00 brachydios suilong sl",
        first_random: true,
        fixed_init: [0, 0],
        titles: [[c"Brachydios (em063_00)###em063_00", c"* Brachydios (em063_00)###em063_00", c"[!] Brachydios (em063_00)###em063_00"], [c"碎龙 (em063_00)###em063_00", c"* 碎龙 (em063_00)###em063_00", c"[!] 碎龙 (em063_00)###em063_00"]],
        keys: ["em063_00_g0", "em063_00_g1"],
        combos: [[c"Group 0###em063_00_g0", c"Group 1###em063_00_g1"], [c"组 0###em063_00_g0", c"组 1###em063_00_g1"]],
        groups: [
            &[
                Candidate { id: 1, part: 0, init_ranks: 3, short_names: ["Head (horn)", "头（含角）"], labels: [c"1: Head (horn) [part 0, HR/G]", c"1: 头（含角） [部位 0, 上位/G位]"] },
                Candidate { id: 2, part: 2, init_ranks: 3, short_names: ["Front leg A (fist)", "前脚 A（拳）"], labels: [c"2: Front leg A (fist) [part 2, HR/G]", c"2: 前脚 A（拳） [部位 2, 上位/G位]"] },
            ],
            &[
                Candidate { id: 3, part: 3, init_ranks: 3, short_names: ["Front leg B (fist)", "前脚 B（拳）"], labels: [c"3: Front leg B (fist) [part 3, HR/G]", c"3: 前脚 B（拳） [部位 3, 上位/G位]"] },
                Candidate { id: 4, part: 6, init_ranks: 3, short_names: ["Tail (with tip)", "尾（含尾尖）"], labels: [c"4: Tail (with tip) [part 6, HR/G]", c"4: 尾（含尾尖） [部位 6, 上位/G位]"] },
            ],
        ],
    },
    Form {
        type_id: 0x0041,
        code: "em065_00",
        names: ["Kecha Wacha", "奇猿狐"],
        search: "em065_00 kecha wacha qiyuanhu qyh",
        first_random: true,
        fixed_init: [0, 0],
        titles: [[c"Kecha Wacha (em065_00)###em065_00", c"* Kecha Wacha (em065_00)###em065_00", c"[!] Kecha Wacha (em065_00)###em065_00"], [c"奇猿狐 (em065_00)###em065_00", c"* 奇猿狐 (em065_00)###em065_00", c"[!] 奇猿狐 (em065_00)###em065_00"]],
        keys: ["em065_00_g0", "em065_00_g1"],
        combos: [[c"Group 0###em065_00_g0", c"Group 1###em065_00_g1"], [c"组 0###em065_00_g0", c"组 1###em065_00_g1"]],
        groups: [
            &[
                Candidate { id: 1, part: 0, init_ranks: 3, short_names: ["Head", "头"], labels: [c"1: Head [part 0, HR/G]", c"1: 头 [部位 0, 上位/G位]"] },
            ],
            &[
                Candidate { id: 2, part: 5, init_ranks: 3, short_names: ["Tail", "尾"], labels: [c"2: Tail [part 5, HR/G]", c"2: 尾 [部位 5, 上位/G位]"] },
            ],
        ],
    },
    Form {
        type_id: 0x0042,
        code: "em066_00",
        names: ["Tetsucabra", "鬼蛙"],
        search: "em066_00 tetsucabra guiwa gw",
        first_random: true,
        fixed_init: [0, 0],
        titles: [[c"Tetsucabra (em066_00)###em066_00", c"* Tetsucabra (em066_00)###em066_00", c"[!] Tetsucabra (em066_00)###em066_00"], [c"鬼蛙 (em066_00)###em066_00", c"* 鬼蛙 (em066_00)###em066_00", c"[!] 鬼蛙 (em066_00)###em066_00"]],
        keys: ["em066_00_g0", "em066_00_g1"],
        combos: [[c"Group 0###em066_00_g0", c"Group 1###em066_00_g1"], [c"组 0###em066_00_g0", c"组 1###em066_00_g1"]],
        groups: [
            &[
                Candidate { id: 1, part: 0, init_ranks: 3, short_names: ["Head (fangs)", "头（含牙）"], labels: [c"1: Head (fangs) [part 0, HR/G]", c"1: 头（含牙） [部位 0, 上位/G位]"] },
            ],
            &[
                Candidate { id: 2, part: 4, init_ranks: 3, short_names: ["Hind leg A", "后脚 A"], labels: [c"2: Hind leg A [part 4, HR/G]", c"2: 后脚 A [部位 4, 上位/G位]"] },
                Candidate { id: 3, part: 5, init_ranks: 3, short_names: ["Hind leg B", "后脚 B"], labels: [c"3: Hind leg B [part 5, HR/G]", c"3: 后脚 B [部位 5, 上位/G位]"] },
            ],
        ],
    },
    Form {
        type_id: 0x0043,
        code: "em067_00",
        names: ["Zamtrios", "鬼鲛"],
        search: "em067_00 zamtrios guijiao gj",
        first_random: true,
        fixed_init: [0, 0],
        titles: [[c"Zamtrios (em067_00)###em067_00", c"* Zamtrios (em067_00)###em067_00", c"[!] Zamtrios (em067_00)###em067_00"], [c"鬼鲛 (em067_00)###em067_00", c"* 鬼鲛 (em067_00)###em067_00", c"[!] 鬼鲛 (em067_00)###em067_00"]],
        keys: ["em067_00_g0", "em067_00_g1"],
        combos: [[c"Group 0###em067_00_g0", c"Group 1###em067_00_g1"], [c"组 0###em067_00_g0", c"组 1###em067_00_g1"]],
        groups: [
            &[
                Candidate { id: 3, part: 0, init_ranks: 3, short_names: ["Head", "头"], labels: [c"3: Head [part 0, HR/G]", c"3: 头 [部位 0, 上位/G位]"] },
            ],
            &[
                Candidate { id: 1, part: 3, init_ranks: 3, short_names: ["Front leg B", "前脚 B"], labels: [c"1: Front leg B [part 3, HR/G]", c"1: 前脚 B [部位 3, 上位/G位]"] },
                Candidate { id: 2, part: 2, init_ranks: 3, short_names: ["Front leg A", "前脚 A"], labels: [c"2: Front leg A [part 2, HR/G]", c"2: 前脚 A [部位 2, 上位/G位]"] },
            ],
        ],
    },
    Form {
        type_id: 0x0044,
        code: "em068_00",
        names: ["Najarala", "绞蛇龙"],
        search: "em068_00 najarala jiaoshelong jsl",
        first_random: true,
        fixed_init: [0, 0],
        titles: [[c"Najarala (em068_00)###em068_00", c"* Najarala (em068_00)###em068_00", c"[!] Najarala (em068_00)###em068_00"], [c"绞蛇龙 (em068_00)###em068_00", c"* 绞蛇龙 (em068_00)###em068_00", c"[!] 绞蛇龙 (em068_00)###em068_00"]],
        keys: ["em068_00_g0", "em068_00_g1"],
        combos: [[c"Group 0###em068_00_g0", c"Group 1###em068_00_g1"], [c"组 0###em068_00_g0", c"组 1###em068_00_g1"]],
        groups: [
            &[
                Candidate { id: 1, part: 3, init_ranks: 3, short_names: ["Tail (resonator)", "尾（含共鸣器官）"], labels: [c"1: Tail (resonator) [part 3, HR/G]", c"1: 尾（含共鸣器官） [部位 3, 上位/G位]"] },
                Candidate { id: 3, part: 7, init_ranks: 3, short_names: ["Hind leg B", "后脚 B"], labels: [c"3: Hind leg B [part 7, HR/G]", c"3: 后脚 B [部位 7, 上位/G位]"] },
            ],
            &[
                Candidate { id: 2, part: 4, init_ranks: 3, short_names: ["Front leg A", "前脚 A"], labels: [c"2: Front leg A [part 4, HR/G]", c"2: 前脚 A [部位 4, 上位/G位]"] },
            ],
        ],
    },
    Form {
        type_id: 0x0045,
        code: "em069_00",
        names: ["Seltas Queen", "重甲虫"],
        search: "em069_00 seltas queen zhongjiachong zjc chongjiachong cjc",
        first_random: true,
        fixed_init: [0, 0],
        titles: [[c"Seltas Queen (em069_00)###em069_00", c"* Seltas Queen (em069_00)###em069_00", c"[!] Seltas Queen (em069_00)###em069_00"], [c"重甲虫 (em069_00)###em069_00", c"* 重甲虫 (em069_00)###em069_00", c"[!] 重甲虫 (em069_00)###em069_00"]],
        keys: ["em069_00_g0", "em069_00_g1"],
        combos: [[c"Group 0###em069_00_g0", c"Group 1###em069_00_g1"], [c"组 0###em069_00_g0", c"组 1###em069_00_g1"]],
        groups: [
            &[
                Candidate { id: 1, part: 2, init_ranks: 3, short_names: ["Front leg A / Abdomen", "前脚 A / 腹部"], labels: [c"1: Front leg A / Abdomen [part 2, HR/G]", c"1: 前脚 A / 腹部 [部位 2, 上位/G位]"] },
                Candidate { id: 2, part: 4, init_ranks: 3, short_names: ["Hind leg A / Abdomen", "后脚 A / 腹部"], labels: [c"2: Hind leg A / Abdomen [part 4, HR/G]", c"2: 后脚 A / 腹部 [部位 4, 上位/G位]"] },
            ],
            &[
                Candidate { id: 3, part: 6, init_ranks: 3, short_names: ["Head", "头"], labels: [c"3: Head [part 6, HR/G]", c"3: 头 [部位 6, 上位/G位]"] },
                Candidate { id: 4, part: 7, init_ranks: 3, short_names: ["Tail (with tip)", "尾（含尾尖）"], labels: [c"4: Tail (with tip) [part 7, HR/G]", c"4: 尾（含尾尖） [部位 7, 上位/G位]"] },
            ],
        ],
    },
    Form {
        type_id: 0x0046,
        code: "em070_00",
        names: ["Nerscylla", "影蜘蛛"],
        search: "em070_00 nerscylla yingzhizhu yzz",
        first_random: true,
        fixed_init: [0, 0],
        titles: [[c"Nerscylla (em070_00)###em070_00", c"* Nerscylla (em070_00)###em070_00", c"[!] Nerscylla (em070_00)###em070_00"], [c"影蜘蛛 (em070_00)###em070_00", c"* 影蜘蛛 (em070_00)###em070_00", c"[!] 影蜘蛛 (em070_00)###em070_00"]],
        keys: ["em070_00_g0", "em070_00_g1"],
        combos: [[c"Group 0###em070_00_g0", c"Group 1###em070_00_g1"], [c"组 0###em070_00_g0", c"组 1###em070_00_g1"]],
        groups: [
            &[
                Candidate { id: 4, part: 1, init_ranks: 2, short_names: ["Back spines", "背部毒棘"], labels: [c"4: Back spines [part 1, G only]", c"4: 背部毒棘 [部位 1, 仅G位]"] },
            ],
            &[
                Candidate { id: 1, part: 0, init_ranks: 2, short_names: ["Head", "头"], labels: [c"1: Head [part 0, G only]", c"1: 头 [部位 0, 仅G位]"] },
                Candidate { id: 2, part: 3, init_ranks: 2, short_names: ["Abdomen", "腹部"], labels: [c"2: Abdomen [part 3, G only]", c"2: 腹部 [部位 3, 仅G位]"] },
            ],
        ],
    },
    Form {
        type_id: 0x0047,
        code: "em071_00",
        names: ["Gore Magala", "黑蚀龙"],
        search: "em071_00 gore magala heishilong hsl",
        first_random: true,
        fixed_init: [0, 0],
        titles: [[c"Gore Magala (em071_00)###em071_00", c"* Gore Magala (em071_00)###em071_00", c"[!] Gore Magala (em071_00)###em071_00"], [c"黑蚀龙 (em071_00)###em071_00", c"* 黑蚀龙 (em071_00)###em071_00", c"[!] 黑蚀龙 (em071_00)###em071_00"]],
        keys: ["em071_00_g0", "em071_00_g1"],
        combos: [[c"Group 0###em071_00_g0", c"Group 1###em071_00_g1"], [c"组 0###em071_00_g0", c"组 1###em071_00_g1"]],
        groups: [
            &[
                Candidate { id: 1, part: 0, init_ranks: 3, short_names: ["Head/Neck", "头/颈"], labels: [c"1: Head/Neck [part 0, HR/G]", c"1: 头/颈 [部位 0, 上位/G位]"] },
                Candidate { id: 4, part: 3, init_ranks: 3, short_names: ["Wingarm/Foreleg/Wing", "翼脚/前脚/翼"], labels: [c"4: Wingarm/Foreleg/Wing [part 3, HR/G]", c"4: 翼脚/前脚/翼 [部位 3, 上位/G位]"] },
            ],
            &[
                Candidate { id: 2, part: 6, init_ranks: 3, short_names: ["Tail", "尾"], labels: [c"2: Tail [part 6, HR/G]", c"2: 尾 [部位 6, 上位/G位]"] },
                Candidate { id: 5, part: 3, init_ranks: 3, short_names: ["Wingarm/Foreleg/Wing", "翼脚/前脚/翼"], labels: [c"5: Wingarm/Foreleg/Wing [part 3, HR/G]", c"5: 翼脚/前脚/翼 [部位 3, 上位/G位]"] },
            ],
        ],
    },
    Form {
        type_id: 0x004D,
        code: "em077_00",
        names: ["Seregios", "千刃龙"],
        search: "em077_00 seregios qianrenlong qrl",
        first_random: true,
        fixed_init: [0, 0],
        titles: [[c"Seregios (em077_00)###em077_00", c"* Seregios (em077_00)###em077_00", c"[!] Seregios (em077_00)###em077_00"], [c"千刃龙 (em077_00)###em077_00", c"* 千刃龙 (em077_00)###em077_00", c"[!] 千刃龙 (em077_00)###em077_00"]],
        keys: ["em077_00_g0", "em077_00_g1"],
        combos: [[c"Group 0###em077_00_g0", c"Group 1###em077_00_g1"], [c"组 0###em077_00_g0", c"组 1###em077_00_g1"]],
        groups: [
            &[
                Candidate { id: 1, part: 6, init_ranks: 3, short_names: ["Head", "头"], labels: [c"1: Head [part 6, HR/G]", c"1: 头 [部位 6, 上位/G位]"] },
            ],
            &[
                Candidate { id: 2, part: 4, init_ranks: 3, short_names: ["Hind leg B", "后脚 B"], labels: [c"2: Hind leg B [part 4, HR/G]", c"2: 后脚 B [部位 4, 上位/G位]"] },
                Candidate { id: 3, part: 3, init_ranks: 3, short_names: ["Hind leg A", "后脚 A"], labels: [c"3: Hind leg A [part 3, HR/G]", c"3: 后脚 A [部位 3, 上位/G位]"] },
            ],
        ],
    },
    Form {
        type_id: 0x004F,
        code: "em079_00",
        names: ["Malfestio", "夜鸟"],
        search: "em079_00 malfestio yeniao yn",
        first_random: true,
        fixed_init: [0, 0],
        titles: [[c"Malfestio (em079_00)###em079_00", c"* Malfestio (em079_00)###em079_00", c"[!] Malfestio (em079_00)###em079_00"], [c"夜鸟 (em079_00)###em079_00", c"* 夜鸟 (em079_00)###em079_00", c"[!] 夜鸟 (em079_00)###em079_00"]],
        keys: ["em079_00_g0", "em079_00_g1"],
        combos: [[c"Group 0###em079_00_g0", c"Group 1###em079_00_g1"], [c"组 0###em079_00_g0", c"组 1###em079_00_g1"]],
        groups: [
            &[
                Candidate { id: 2, part: 3, init_ranks: 3, short_names: ["Wing B (talon)", "翼 B（含翼爪）"], labels: [c"2: Wing B (talon) [part 3, HR/G]", c"2: 翼 B（含翼爪） [部位 3, 上位/G位]"] },
                Candidate { id: 1, part: 2, init_ranks: 1, short_names: ["Wing A (talon)", "翼 A（含翼爪）"], labels: [c"1: Wing A (talon) [part 2, HR only]", c"1: 翼 A（含翼爪） [部位 2, 仅上位]"] },
            ],
            &[
                Candidate { id: 1, part: 2, init_ranks: 2, short_names: ["Wing A (talon)", "翼 A（含翼爪）"], labels: [c"1: Wing A (talon) [part 2, G only]", c"1: 翼 A（含翼爪） [部位 2, 仅G位]"] },
                Candidate { id: 3, part: 4, init_ranks: 3, short_names: ["Leg", "脚"], labels: [c"3: Leg [part 4, HR/G]", c"3: 脚 [部位 4, 上位/G位]"] },
            ],
        ],
    },
    Form {
        type_id: 0x0050,
        code: "em080_00",
        names: ["Glavenus", "斩龙"],
        search: "em080_00 glavenus zhanlong zl",
        first_random: true,
        fixed_init: [0, 0],
        titles: [[c"Glavenus (em080_00)###em080_00", c"* Glavenus (em080_00)###em080_00", c"[!] Glavenus (em080_00)###em080_00"], [c"斩龙 (em080_00)###em080_00", c"* 斩龙 (em080_00)###em080_00", c"[!] 斩龙 (em080_00)###em080_00"]],
        keys: ["em080_00_g0", "em080_00_g1"],
        combos: [[c"Group 0###em080_00_g0", c"Group 1###em080_00_g1"], [c"组 0###em080_00_g0", c"组 1###em080_00_g1"]],
        groups: [
            &[
                Candidate { id: 1, part: 0, init_ranks: 3, short_names: ["Head/Throat", "头/喉"], labels: [c"1: Head/Throat [part 0, HR/G]", c"1: 头/喉 [部位 0, 上位/G位]"] },
                Candidate { id: 3, part: 5, init_ranks: 3, short_names: ["Hind leg B", "后脚 B"], labels: [c"3: Hind leg B [part 5, HR/G]", c"3: 后脚 B [部位 5, 上位/G位]"] },
            ],
            &[
                Candidate { id: 2, part: 6, init_ranks: 3, short_names: ["Tail (base/blade)", "尾（尾根/尾刃）"], labels: [c"2: Tail (base/blade) [part 6, HR/G]", c"2: 尾（尾根/尾刃） [部位 6, 上位/G位]"] },
            ],
        ],
    },
    Form {
        type_id: 0x0051,
        code: "em081_00",
        names: ["Astalos", "电龙"],
        search: "em081_00 astalos dianlong dl",
        first_random: true,
        fixed_init: [0, 0],
        titles: [[c"Astalos (em081_00)###em081_00", c"* Astalos (em081_00)###em081_00", c"[!] Astalos (em081_00)###em081_00"], [c"电龙 (em081_00)###em081_00", c"* 电龙 (em081_00)###em081_00", c"[!] 电龙 (em081_00)###em081_00"]],
        keys: ["em081_00_g0", "em081_00_g1"],
        combos: [[c"Group 0###em081_00_g0", c"Group 1###em081_00_g1"], [c"组 0###em081_00_g0", c"组 1###em081_00_g1"]],
        groups: [
            &[
                Candidate { id: 1, part: 0, init_ranks: 3, short_names: ["Head", "头"], labels: [c"1: Head [part 0, HR/G]", c"1: 头 [部位 0, 上位/G位]"] },
            ],
            &[
                Candidate { id: 3, part: 3, init_ranks: 3, short_names: ["Wing B", "翼 B"], labels: [c"3: Wing B [part 3, HR/G]", c"3: 翼 B [部位 3, 上位/G位]"] },
                Candidate { id: 4, part: 2, init_ranks: 3, short_names: ["Wing A", "翼 A"], labels: [c"4: Wing A [part 2, HR/G]", c"4: 翼 A [部位 2, 上位/G位]"] },
            ],
        ],
    },
    Form {
        type_id: 0x0052,
        code: "em082_00",
        names: ["Mizutsune", "泡狐龙"],
        search: "em082_00 mizutsune paohulong phl",
        first_random: true,
        fixed_init: [0, 0],
        titles: [[c"Mizutsune (em082_00)###em082_00", c"* Mizutsune (em082_00)###em082_00", c"[!] Mizutsune (em082_00)###em082_00"], [c"泡狐龙 (em082_00)###em082_00", c"* 泡狐龙 (em082_00)###em082_00", c"[!] 泡狐龙 (em082_00)###em082_00"]],
        keys: ["em082_00_g0", "em082_00_g1"],
        combos: [[c"Group 0###em082_00_g0", c"Group 1###em082_00_g1"], [c"组 0###em082_00_g0", c"组 1###em082_00_g1"]],
        groups: [
            &[
                Candidate { id: 1, part: 5, init_ranks: 3, short_names: ["Tail", "尾"], labels: [c"1: Tail [part 5, HR/G]", c"1: 尾 [部位 5, 上位/G位]"] },
            ],
            &[
                Candidate { id: 3, part: 0, init_ranks: 3, short_names: ["Head", "头"], labels: [c"3: Head [part 0, HR/G]", c"3: 头 [部位 0, 上位/G位]"] },
                Candidate { id: 4, part: 3, init_ranks: 3, short_names: ["Hind leg A", "后脚 A"], labels: [c"4: Hind leg A [part 3, HR/G]", c"4: 后脚 A [部位 3, 上位/G位]"] },
            ],
        ],
    },
    Form {
        type_id: 0x0053,
        code: "em083_00",
        names: ["Gammoth", "巨兽"],
        search: "em083_00 gammoth jushou js",
        first_random: true,
        fixed_init: [0, 0],
        titles: [[c"Gammoth (em083_00)###em083_00", c"* Gammoth (em083_00)###em083_00", c"[!] Gammoth (em083_00)###em083_00"], [c"巨兽 (em083_00)###em083_00", c"* 巨兽 (em083_00)###em083_00", c"[!] 巨兽 (em083_00)###em083_00"]],
        keys: ["em083_00_g0", "em083_00_g1"],
        combos: [[c"Group 0###em083_00_g0", c"Group 1###em083_00_g1"], [c"组 0###em083_00_g0", c"组 1###em083_00_g1"]],
        groups: [
            &[
                Candidate { id: 1, part: 1, init_ranks: 3, short_names: ["Nose", "鼻"], labels: [c"1: Nose [part 1, HR/G]", c"1: 鼻 [部位 1, 上位/G位]"] },
                Candidate { id: 2, part: 0, init_ranks: 3, short_names: ["Head", "头"], labels: [c"2: Head [part 0, HR/G]", c"2: 头 [部位 0, 上位/G位]"] },
            ],
            &[
                Candidate { id: 3, part: 2, init_ranks: 3, short_names: ["Front leg A", "前脚 A"], labels: [c"3: Front leg A [part 2, HR/G]", c"3: 前脚 A [部位 2, 上位/G位]"] },
                Candidate { id: 4, part: 3, init_ranks: 3, short_names: ["Front leg B", "前脚 B"], labels: [c"4: Front leg B [part 3, HR/G]", c"4: 前脚 B [部位 3, 上位/G位]"] },
            ],
        ],
    },
];
