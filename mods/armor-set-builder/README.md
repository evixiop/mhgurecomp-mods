# Armor Set Builder — 游戏内全能配装器（MHGU 1.4.0 Forge 2.0.0 插件）

> 适用版本：**MHGU 1.4.0 国际版**（Title ID `0100770008DD8000`，main Build ID `FB08F1D20FD1204F`，ARMv7-A / AArch32，**Forge 2.0.0**）。
>
> 兼容 Switch 实机、Ryujinx + Forge 2.0.0 与 MHGURecomp。
>
> **状态说明**：本插件已完成 13 处原生函数指令指纹核验、Forge 2.0.0 符号校验（51/51 全部存在，0 MHGURecomp 专属强导入）、离线数据库/护石合法性/求解器/字体单元测试，以及 **MHGURecomp 启动烟测**（`armor_set_builder.nro` 正常加载、50 处宿主导入绑定、`fns_verified=true`、`savedata:/armor_set_builder.ini` 自动创建、中文子集字体加载成功，`log.txt` 无 `[forge] [WARN]` 与内存超限警告）；**游戏内交互式配装登记、Switch 实机及 Ryujinx + Forge 2.0.0 尚未实测（未实机验证）**。

---

## 功能特性

- **内置全游戏合法护石规则（无需提前拥有护石）**：严格复刻游戏原生护石鉴定（`main+0x14BBA8`）与合法性校验（`main+0x4D3080`）算法，内置 `amuletSkillData00..07` 与 `amuletSlotData00..03` 规则表，按目标技能动态合成帕累托最优合法护石并自动计算正确的护石稀有度（1~10：士兵至天之护石）与鉴定源道具 ID（`0x161..0x164`）。
- **默认解锁全部合法装备（默认升级到最高）**：离线从 MHGU 1.4.0 原生表提取全部 **5,677** 件合法防具（已剔除日版未实装 `DUMMY` 占位件）与 **242** 种合法装饰珠，自动按 `armorBuildData` 与 `armorSeriesData` 计算每件防具最高强化等级与满级防御力。
- **武器与狩猎风格自动沿用当前玩家 + 武器孔数自定义**：自动读取当前猎人的手持武器（剑士/枪手判定与武器孔数 `0~3`）、角色性别、当前狩猎风格（`0=公会 / 1=强袭 / 2=空战 / 3=武士道 / 4=炼金 / 5=勇气`）与狩技（含 SP 标记）；支持在窗口内或侧栏选项中切换武器孔数设置（`自动(当前武器)` 或手动 `0 / 1 / 2 / 3 孔`），一键登记时按方案武器槽实际用孔数校验。
- **按 8 大属性分类选技能 + 追加检索**：攻击会心 / 剑士斩味 / 远程弹瓶 / 属性异常 / 防御生存 / 抗性保护 / 辅助采集 / 二名特殊，支持最多同时选 8 个目标技能；检索配装后可点击 **「追加检索」** 非阻塞检测还能升级哪些已选技能或追加哪些新技能，点击任意命中的追加技能即可一键加入并重新配装。
- **非阻塞分片求解 + 10 页 × 每页 8 套展示**：完整支持 **身体系统加倍（Torso Up）** 与 **阁螳螂（Neset：秘术 +2 触发护石系统加倍）**，最多展示 10 页 × 每页 8 套 = **80 套**高防/多空孔方案。
- **一键自动生成全新装备/护石/珠子并登记至组合槽**：
  - 未读取存档进入游戏前禁止打开配装器；退回标题画面自动收起窗口；
  - 仅在村庄/集会所安全区且 `sSavedata` 空闲时执行写入（含二次确认防误触）；
  - **自动选择空位组合槽**：直接扫描 `sEquipBox::getHunterMySetInfo` 返回的真实条目（同时兼容原版 40 槽与 `Equipment-Sets-30` 的 240 扩展槽），自动填入首个未登记空槽；所有组合槽均已满时给出明显提示并支持挑选指定槽位确认覆盖保存（同时预览原组合名）；
  - **支持自定义组合名称**：支持手动输入组合名、一键「按技能命名」或留空回退游戏默认编号名；
  - **始终生成全新装备（不复用已有装备）**：每次登记均通过原生 `sEquipBox::addEquip` 新建 5 件满级防具 + 1 颗合法护石（事前校验装备箱至少有 6 个空槽），并在道具箱 `sItemBox` 为未镶嵌珠子补齐差额（不拆现有套装的珠子），同时沿用玩家当前武器、风格与狩技。

---

## 使用方法

1. 在村庄或集会所打开 Forge 菜单（`ZL + ZR + Plus` / MHGURecomp `F1`），展开 `Armor Set Builder`。
2. 点击 **「打开配装器」**（支持中/英双语切换，内置 TrueType 子集字体覆盖全部 5,677 件防具、技能、装饰珠与护石中文名）。
3. 在左侧按 8 大属性标签勾选期望技能（可按需切换顶栏 **武器孔数设置**），点击 **「开始配装」**；命中配装后可点击 **「追加检索」** 查看还能继续出哪些技能并一键追加重搜。
4. 在右侧 10 页（每页 8 套）结果表中点击任意方案预览满级防具、合法护石、每件插珠明细与发动技能。
5. 点击 **「一键登记到空位组合槽 #XX」** 并确认，前往道具箱「装备组合」穿戴并正常手动存档即可。

---

## 构建、打包与安装

使用 conda 环境 `mh`（`D:\Software\miniconda\envs\mh\python.exe`）：

```powershell
$py = "D:\Software\miniconda\envs\mh\python.exe"

# 1. 从解包数据重建 db.bin 与中文字体子集
& $py mods/armor-set-builder/scripts/build_db.py
& $py -B mods/armor-set-builder/scripts/build_menu_font.py

# 2. 编译 NRO、同步至 release/ 并自动打包 dist/dev 与 dist/release
& $py scripts/mod.py build armor-set-builder

# 3. 运行离线测试、共享工具链合规检查与 Forge 2.0.0 符号核对
& $py mods/armor-set-builder/tests/test_armor_set_builder.py -v
& $py common/tests/test_forge_build.py -v
& $py scripts/re/forge_loader_check.py --plugin target/armv7a-none-eabi/release/libarmor_set_builder.so

# 4. 安装到 ../Windows-MHGURecomp/mods/Armor-Set-Builder/（请先关闭游戏）
& $py scripts/mod.py install armor-set-builder
```

---

## 配置文件（`savedata:/armor_set_builder.ini`）

```ini
[general]
language = 1
include_neset = 1
include_deviants = 1
avoid_negative = 0
sort_mode = 0
weapon_slots_mode = 0
```

---

## 逆向依据（MHGU 1.4.0 `main` Build ID `FB08F1D20FD1204F`）

本插件**不安装任何代码 Hook 或指令 Patch**，全部地址均在 `tests/test_armor_set_builder.py` 中对 `extracted/mhgu_1.4.0/nso/main/memory.bin` 逐字复核，并在 `forge_onInit` 时校验全部 13 个目标函数的前两条指令字（不匹配时禁用写入）。

### 1. 全局单例与结构偏移

| 符号 | `main+0x偏移` | 结构与依据 |
| --- | --- | --- |
| `G_EQUIPBOX` | `0x0185_6FE8` | `sEquipBox*`：`+0x1C` 为 `hunter_box[2000]`（步长 `0x2C` = 44 B 的 `cEquipData`），`+0x3E04C` 为 `mHunterMySetInfo[40]`（步长 `0x88`） |
| `G_ITEMBOX` | `0x0185_8438` | `sItemBox*`（由 `checkMySetDecos` `0x1475AC` GOT `0x183A81C` 解析） |
| `G_PLAYER_MGR` | `0x0188_5B58` | `sPlayerManager*`（由 `registerMySet` `0x146CC4` GOT `0x1838D80` 解析） |
| `G_QUEST` | `0x0188_CA48` | `sQuest*`（村庄/任务场景判定） |
| `G_SAVEDATA_FLAGS` | `0x0189_7F78` | `sFlag*`：`+0x958` bits 21/22、`+0x3614` bits 0/1/2 计算装备箱容量 `1000..2000` |
| `G_MSG_MGR` | `0x0189_9220` | `sMessageManager*`（`CommonMsg[0x85]` 默认组合名模板） |
| `G_SAVEDATA_SVC` | `0x0212_0320` | `sSavedata*`：`+0x20` busy 与 `+0xE94` pending 均归零时存储空闲 |
| `uPlayer` / `cPlEquip` | `[uPlayer + 0x13C4]` | `+0x08` 7 槽装备箱索引、`+0x240` 3 狩技、`+0x246` SP 标志、`+0x4D4` 武器类型(`0x0F`=猎猫)、`+0x4D8` 性别(`0`=男/`1`=女)、`+0x4D9` 狩猎风格（`0=公会, 1=强袭, 2=空战, 3=武士道, 4=炼金, 5=勇气`，对应 `main+0x1628430` 狩技槽数表 `[2,3,1,1,3,1]`） |
| `cEquipData` | 大小 `0x2C` (44 B) | `+0x04` (`type:5 \| level_0based:5 \| transmog_lv:5`)、`+0x06` `equip_id`、`+0x0A..+0x0E` `deco[3]`(`item_id = 2638 + deco_idx`)；护石 `+0x10..+0x14` 为 `(s1, s2, p1, p2, slots)`、`+0x16` 为鉴定道具 ID (`0x161..0x164`) |

### 2. 原生函数清单（11 处，全部校验前两字指令）

| 符号 | 偏移 | 首两字指令（LE） | 说明 |
| --- | --- | --- | --- |
| `FN_GET_PLAYER` | `0x0027_6278` | `0xE92D4010`, `0xE1A04000` | 获取本地 `uPlayer*` |
| `FN_IS_IN_QUEST` | `0x003F_8634` | `0xE590001C`, `0xE2400005` | `sQuest::isInQuest` |
| `FN_IS_IN_VILLAGE` | `0x003F_8678` | `0xE590001C`, `0xE2401002` | `sQuest::isInVillage` |
| `FN_EQUIP_GET_MAX_SLOTS` | `0x000D_B5C4` | `0xE92D4830`, `0xE1A05000` | `cEquipData::getMaxSlots`（武器/防具/护石通用） |
| `FN_EQUIP_IS_GUNNER` | `0x000D_AF44` | `0xE1D000B4`, `0xE200001F` | `cEquipData::isGunner`（轻弩/重弩/弓判定） |
| `FN_EQUIPBOX_ADD_EQUIP` | `0x0014_3160` | `0xE92D41F0`, `0xE1A04002` | `sEquipBox::addEquip`（找空槽 + 清零 + 拷贝 + 更新技能缓存） |
| `FN_GET_HUNTER_MYSET` | `0x0014_6408` | `0xE0812201`, `0xE3510028` | `sEquipBox::getHunterMySetInfo`（直接检查空位/读写条目，兼容 `equipment-sets-30` 扩展槽） |
| `FN_ITEMBOX_GET_COUNT` | `0x0019_9048` | `0xE92D4FF0`, `0xE24DD004` | `sItemBox::getItemCount` |
| `FN_ITEMBOX_ADD_ITEM` | `0x0019_90DC` | `0xE92D4FF0`, `0xE24DD014` | `sItemBox::addItem`（补足独立未镶嵌装饰珠） |
| `FN_GET_MSG` | `0x0055_BC4C` | `0xE590005C`, `0xE5900000` | `sMessageManager::getMsg`（`0x85` 默认名、`0x94` 未登记名 `---`） |
| `FN_SNPRINTF` | `0x0054_FA40` | `0xE24DD004`, `0xE92D4800` | 默认组合名格式化 |
| 参考：护石鉴定 | `0x0014_BBA8` | — | `amuletSkillData00..07` + `amuletSlotData00..03` 评分与稀有度公式依据 |
| 参考：护石合法校验 | `0x004D_3080` | — | 游戏内置护石合法性核查依据 |
