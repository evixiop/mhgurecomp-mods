# Armor Set Builder（MHGU 1.4.0 / Forge 2.0.0）

MHGU 1.4.0 国际版跨平台 Forge 2.0.0 游戏内配装器插件（兼容 Switch 实机、Ryujinx + Forge 2.0.0 与 MHGURecomp）。

## 安装方法

将本目录 `Armor-Set-Builder/` 解压放入 `mods/` 目录（MHGURecomp 位于 `../Windows-MHGURecomp/mods/Armor-Set-Builder/`，并在 `load_order.txt` 中启用）。

包含文件：
- `romfs/nativeNX/plugins/armor_set_builder.nro` — Forge 2.0.0 插件主体
- `romfs/nativeNX/armor_set_builder/db.bin` — MHGU 1.4.0 全防具/装饰珠/技能/合法护石规则数据库
- `romfs/nativeNX/armor_set_builder/armor-set-builder-cjk.ttf` — 中文 TrueType 子集字体（含 `OFL.txt`）

## 使用简介

1. 读取存档进入村庄或集会所后打开 Forge 菜单，展开 **Armor Set Builder**，点击 **「打开配装器」**（未读取存档前禁止打开）。
2. 插件自动读取当前猎人的**手持武器（剑士/枪手与武器孔数）**、**性别**与**狩猎风格/狩技**，并支持手动覆盖**武器孔数设置（自动 / 0~3 孔）**；内置**全游戏所有合法护石**与**全部满级防具**。
3. 在左侧按 8 大属性分类勾选目标技能，点击 **「开始配装」**；检索出结果后可点击 **「追加检索」** 检查还能升级或额外发动哪些技能，点击命中技能即可一键加入并重搜。
4. 在右侧按 **10 页 × 每页 8 套** 浏览方案，可自定义组合名称（或点击「按技能命名」），随后一键自动生成全新的 5 件满级防具、1 颗合法护石与独立珠子库存，并自动写入首个空位组合槽（全部组合槽已满时支持选择指定槽位确认覆盖保存）。
5. 登记后请前往道具箱确认穿戴效果，并按正常流程手动存档（与 `Equipment-Sets-30` 扩展槽无缝兼容）。
