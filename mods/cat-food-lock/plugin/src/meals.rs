//! 99 份猫饭(餐品)的中英文名称表, 按内存菜谱表下标(`table_index = 0..98`)索引。
//!
//! 本文件由 `mods/cat-food-lock/scripts/export_cat_food_meals.py` 从 `kitchenListMenu.kcm` +
//! `Kitchen_chS.gmd` / `Kitchen_eng.gmd` 自动生成, 请勿手改。

pub const MEAL_COUNT: usize = 99;

static NAMES_EN: [&str; MEAL_COUNT] = [
    "Dauntless Pasta", // table  0 / meal 98
    "Vigorous Stir-fry", // table  1 / meal 97
    "Larinoth Salami Roll", // table  2 / meal 96
    "Cheeko Corn Butter Rice", // table  3 / meal 95
    "Moga Garlic Rice", // table  4 / meal 94
    "Moga Deep-fried Crab", // table  5 / meal 93
    "Larinoth Garlic Pizza", // table  6 / meal 92
    "Moga Carpaccio", // table  7 / meal 91
    "Larinoth Quiche", // table  8 / meal 90
    "Desert Fried Rice", // table  9 / meal 89
    "Bamboo Rice", // table 10 / meal 88
    "Bherna Seabream Soup", // table 11 / meal 87
    "Stir-fry Meat 'n Sprouts", // table 12 / meal 86
    "Moga Rolls", // table 13 / meal 85
    "Ardent Crockpot", // table 14 / meal 84
    "Anmo Meatballs", // table 15 / meal 83
    "Cheeko Coleslaw", // table 16 / meal 82
    "Bherna Meaty Tofu", // table 17 / meal 81
    "Cheeko BBQ Corn", // table 18 / meal 80
    "Moga Pepperoncino", // table 19 / meal 79
    "Crab 'n Rheno Dumplings", // table 20 / meal 78
    "Prosciutto Meatballs", // table 21 / meal 77
    "Nutty Stir-fry", // table 22 / meal 76
    "Deep-fried Eggplant", // table 23 / meal 75
    "Deep-fried Mussel", // table 24 / meal 74
    "Grilled Shootplant", // table 25 / meal 73
    "Seabream Antipasto", // table 26 / meal 72
    "Spirited Chowder", // table 27 / meal 71
    "Diced BBQ", // table 28 / meal 70
    "Loc Lac Rice Tea", // table 29 / meal 69
    "Cathar Tomato Steak", // table 30 / meal 68
    "Chopped Fish 'n Nuts", // table 31 / meal 67
    "Chicken Shoot Rice", // table 32 / meal 66
    "Pureed Seabream", // table 33 / meal 65
    "Roasted Rheno", // table 34 / meal 64
    "Loc Lac Spring Rice", // table 35 / meal 63
    "Prosciutto Salad", // table 36 / meal 62
    "Grounded Peanut Dip", // table 37 / meal 61
    "Eggplant 'n Tomato Pasta", // table 38 / meal 60
    "Mussel 'n Meat Ajillo", // table 39 / meal 59
    "Affectionate Soup", // table 40 / meal 58
    "Rheno Heartful Sandwich", // table 41 / meal 57
    "Hot Heart Bowl", // table 42 / meal 56
    "Jumbo Hotpot", // table 43 / meal 55
    "Fried Flying Fish", // table 44 / meal 54
    "Abyssal Fish Bowl", // table 45 / meal 53
    "BBQ Hot Mussels", // table 46 / meal 52
    "Bherna Carbonade", // table 47 / meal 51
    "Creamy Waffles", // table 48 / meal 50
    "Fluffy Spring Omelet", // table 49 / meal 49
    "Ginger Malfest Roast", // table 50 / meal 48
    "Marinated Eggplants", // table 51 / meal 47
    "Cathar Apple Tart", // table 52 / meal 46
    "Nibelapple Ham Rolls", // table 53 / meal 45
    "Master Veggie Stew", // table 54 / meal 44
    "Exquisite Rice", // table 55 / meal 43
    "Magma Meat Bowl", // table 56 / meal 42
    "Loc Lac Rice", // table 57 / meal 41
    "Chopped Rheno Ham", // table 58 / meal 40
    "Fried Squid Rings", // table 59 / meal 39
    "Chilled Fried Eggplant", // table 60 / meal 38
    "Moga Spicy Curry", // table 61 / meal 37
    "Eggplant Stew", // table 62 / meal 36
    "Hot Malfest Beef", // table 63 / meal 35
    "Manygrain Riceball", // table 64 / meal 34
    "Steam-boiled Fowl", // table 65 / meal 33
    "Ancient Squid Rice", // table 66 / meal 32
    "Snowy Salad", // table 67 / meal 31
    "Jumbo Fried Pork", // table 68 / meal 30
    "Drizzled Cathar Tomato", // table 69 / meal 29
    "Dragon Salad", // table 70 / meal 28
    "Stir-fry Dragon Peanuts", // table 71 / meal 27
    "Dragon Eggplants", // table 72 / meal 26
    "Shaved Dragon Mussels", // table 73 / meal 25
    "Spring Dragon Sushi", // table 74 / meal 24
    "Cathar Dragon Risotto", // table 75 / meal 23
    "Jumbo Fried Dragon", // table 76 / meal 22
    "Wyvernburger", // table 77 / meal 21
    "Crispy Malfest Marinade", // table 78 / meal 20
    "Ancient Squid Stew", // table 79 / meal 19
    "Steamed Abalone and Eggplant", // table 80 / meal 18
    "Dundor Bean and Squid Noodles", // table 81 / meal 17
    "Steamed Bherna Eggplant", // table 82 / meal 16
    "Lari-Malfest Mixed Grill", // table 83 / meal 15
    "Malfest Ramen", // table 84 / meal 14
    "Grilled Bherna Eggplant", // table 85 / meal 13
    "Master's Fried Squid Burger", // table 86 / meal 12
    "Pickled Bherna Eggplant", // table 87 / meal 11
    "Hearty Larinoth Rice Bowl", // table 88 / meal 10
    "King of All Meat Pies", // table 89 / meal  9
    "Larinoth and Blowfish Soup", // table 90 / meal  8
    "King of All Risottos", // table 91 / meal  7
    "Special Blowfish Porridge", // table 92 / meal  6
    "King of All Blowfish Ceviches", // table 93 / meal  5
    "Larinoth Stroganoff", // table 94 / meal  4
    "Strong Wine Gruel", // table 95 / meal  3
    "King of All Jams", // table 96 / meal  2
    "Blowfish Meuniere", // table 97 / meal  1
    "Ultimate Rice", // table 98 / meal  0
];

static NAMES_ZH: [&str; MEAL_COUNT] = [
    "推车摊的毅力套餐", // table  0 / meal 98
    "推车摊的精力套餐", // table  1 / meal 97
    "首鸣龙肉包饭", // table  2 / meal 96
    "基可玉米黄油饭", // table  3 / meal 95
    "摩加大蒜饭", // table  4 / meal 94
    "贝鲁纳杂菜炸摩加蟹", // table  5 / meal 93
    "首鸣龙大蒜披萨", // table  6 / meal 92
    "古风薄切摩加上等腹肉", // table  7 / meal 91
    "首鸣龙肉乳蛋饼", // table  8 / meal 90
    "沙丘炒饭", // table  9 / meal 89
    "高原野锤笋饭", // table 10 / meal 88
    "贝鲁纳杂菜煮古代真鲷高汤", // table 11 / meal 87
    "野锤笋酱油炒肉", // table 12 / meal 86
    "摩加上等腹肉卷", // table 13 / meal 85
    "推车摊的热情套餐", // table 14 / meal 84
    "储备肉狮子头", // table 15 / meal 83
    "基可玉米沙拉", // table 16 / meal 82
    "肉多多麻婆贝鲁纳茄子", // table 17 / meal 81
    "烤基可玉米", // table 18 / meal 80
    "贝鲁纳茄子摩加空心面", // table 19 / meal 79
    "摩加蟹肉硬甲龙烧卖", // table 20 / meal 78
    "方腿肉丸", // table 21 / meal 77
    "石架名菜炒坚果", // table 22 / meal 76
    "炸贝鲁纳茄子塞肉", // table 23 / meal 75
    "裹核桃碎炸摩加贝", // table 24 / meal 74
    "慢烤野锤笋配茄子", // table 25 / meal 73
    "凉拌古代真鲷", // table 26 / meal 72
    "推车摊的斗魂套餐", // table 27 / meal 71
    "串烤夜鸟方肉", // table 28 / meal 70
    "古代石架核桃茶泡饭", // table 29 / meal 69
    "方肉排配西纳托番茄", // table 30 / meal 68
    "核桃拌浆波鱼", // table 31 / meal 67
    "野锤笋鸡肉炒饭", // table 32 / meal 66
    "古代真鲷泥配夜鸟肉", // table 33 / meal 65
    "硬甲龙火腿夜鸟里脊肉排", // table 34 / meal 64
    "紫萁米石架豆饭", // table 35 / meal 63
    "硬甲龙火腿天空沙拉", // table 36 / meal 62
    "味噌花生拌浆波鱼", // table 37 / meal 61
    "贝鲁纳茄子西纳托番茄意面", // table 38 / meal 60
    "摩加贝炖夜鸟肉", // table 39 / meal 59
    "推车摊的爱情套餐", // table 40 / meal 58
    "硬甲龙心三明治", // table 41 / meal 57
    "里脊心肉盖饭", // table 42 / meal 56
    "滚烫心脏炖浆波鱼", // table 43 / meal 55
    "炸西纳托飞鱼裹花生碎", // table 44 / meal 54
    "天空海鲜盖饭", // table 45 / meal 53
    "滚烫心脏烤摩加贝", // table 46 / meal 52
    "贝鲁纳茄子酒煮肉", // table 47 / meal 51
    "花生奶油松饼", // table 48 / meal 50
    "松软紫萁米蛋包饭", // table 49 / meal 49
    "沙漠青椒夜鸟里脊肉", // table 50 / meal 48
    "苹果醋渍贝鲁纳茄子", // table 51 / meal 47
    "西纳托风味苹果番茄挞", // table 52 / meal 46
    "潜口龙苹果包生火腿", // table 53 / meal 45
    "名家亲传蔬菜汤", // table 54 / meal 44
    "推车摊的极品套餐", // table 55 / meal 43
    "熔岩肉盖饭", // table 56 / meal 42
    "五谷丰收石架饭", // table 57 / meal 41
    "雪山菇凉拌硬甲龙火腿", // table 58 / meal 40
    "炸古代大王乌贼圈", // table 59 / meal 39
    "雪山厚朴叶烤贝鲁纳茄子", // table 60 / meal 38
    "熔岩肉摩加贝火山咖喱", // table 61 / meal 37
    "贝鲁纳茄子祝福炖菜", // table 62 / meal 36
    "熔岩炖夜鸟里脊肉", // table 63 / meal 35
    "五谷丰收紫萁米饭团", // table 64 / meal 34
    "土瓮蒸夜鸟", // table 65 / meal 33
    "古代大王乌贼饭", // table 66 / meal 32
    "天空雪山沙拉", // table 67 / meal 31
    "熔岩烤浆波鱼", // table 68 / meal 30
    "酒炖全熟西纳托番茄", // table 69 / meal 29
    "酒冻生火腿龙沙拉", // table 70 / meal 28
    "花生炒龙肉", // table 71 / meal 27
    "龙酒蒸贝鲁纳茄子", // table 72 / meal 26
    "摩加贝炖龙肉", // table 73 / meal 25
    "紫萁米龙肉寿司", // table 74 / meal 24
    "西纳托番茄炖龙肉饭", // table 75 / meal 23
    "浆波鱼烤龙胸肉", // table 76 / meal 22
    "混合龙肉饼", // table 77 / meal 21
    "帝王风夜鸟里脊腌肉", // table 78 / meal 20
    "皇家风炖古代大王乌贼", // table 79 / meal 19
    "大份鲍鱼盖茄子蒸菜", // table 80 / meal 18
    "冬德鲁玛纳豆拌乌贼面", // table 81 / meal 17
    "伏特加蒸贝鲁纳茄子", // table 82 / meal 16
    "首鸣龙肉混夜鸟肉烤肉饼", // table 83 / meal 15
    "甲胄汤底夜鸟叉烧面", // table 84 / meal 14
    "火烤炮弹莴苣蒸贝鲁纳茄子", // table 85 / meal 13
    "炸大师乌贼汉堡", // table 86 / meal 12
    "吟酿酒糟腌贝鲁纳茄子", // table 87 / meal 11
    "脆炸首鸣龙背肉盖饭", // table 88 / meal 10
    "苹果王厚片肉馅饼", // table 89 / meal  9
    "首鸣龙背肉炖基可河豚酱汤", // table 90 / meal  8
    "顶级苹果王调味饭", // table 91 / meal  7
    "特制基可河豚杂菜粥", // table 92 / meal  6
    "基可河豚拌苹果王", // table 93 / meal  5
    "斯氏首鸣龙肉", // table 94 / meal  4
    "酣醉红酒茶泡饭", // table 95 / meal  3
    "苹果王酒渍果脯", // table 96 / meal  2
    "喷香干煎基可河豚", // table 97 / meal  1
    "推车摊的究极套餐", // table 98 / meal  0
];

/// 按菜单语言(`text::EN` / `text::ZH`)与菜谱表下标取餐品名。
pub fn name(lang: usize, table_index: usize) -> Option<&'static str> {
    let table = if lang == crate::text::ZH { &NAMES_ZH } else { &NAMES_EN };
    table.get(table_index).copied()
}
