# All Rotating Quests — 常驻显示已解锁的随机/轮换任务（MHGU 1.4.0 Forge 2.0.0 插件）

> 适用版本：**MHGU 1.4.0 国际版**（Title ID `0100770008DD8000`，main Build ID `FB08F1D20FD1204F`，ARMv7-A / AArch32，**Forge 2.0.0**）。
>
> **状态说明**：本插件已完成指令级逆向核验、Forge 2.0.0 符号校验、hook 路径无 VFP/NEON 审计与离线测试，**尚未在 Switch 实机、Ryujinx 或 MHGURecomp 运行环境中验证（未实机验证）**。

---

## 功能说明

MHGU 中部分古龙任务（麒麟、钢龙、霞龙、炎王龙、天彗龙）在每次完成任务返回村/集会所后会由游戏随机重摇出没状态：部分任务有概率直接消失，集 7★ / G4★ 的三古龙在 2 张地图间互斥轮换（40% / 40% / 20% 全消失），村 10★ / G4★ 天彗龙在 4 张地图间互斥四选一。

本插件让**当前存档已经解锁的全部 41 个随机/轮换古龙任务 100% 常驻显示**，不再需要反复刷采集任务刷新任务列表：

- **严格遵守原生进度解锁**：未达到对应星级、HR 或前置委托条件的任务仍保持隐藏；村 6★ 第二只麒麟（`618`）仍要求先通关 `619`，村 10★ / G4★ 天彗龙的多地图轮换仍要求先通关对应首战（`1005` / `11401`）；
- **完整保留剧情与一次性任务**：村 3★ 四天王初见乱入与普通版 4 对二选一（`308/309`、`319/320`、`324/325`、`329/330`）、村 7★ 一次性骸龙采集任务（`730`）、村 10★ 初见天彗龙（`1005`）均原样交由游戏管理，不会出现重复同名任务；
- **零存档污染**：不改写存档数据，只在任务柜台查询列表瞬间临时合并 `sSavedata + 0x35d4` 位图并在返回后立即还原；读档即生效，无需先打一把任务；
- **兼容 `Favorite-Quests`**：支持与常接任务插件任意加载顺序共存，常接页内登记的轮换古龙任务也同步常驻可见。

---

## Forge 菜单（ImGui → `All Rotating Quests`）

中 / 英双语切换，默认中文（内置 Noto Sans SC TrueType 子集字体 `romfs/nativeNX/all_rotating_quests/all-rotating-quests-cjk.ttf`，缺失时自动回退英文）。**中文渲染未实机验证。**

| 中文菜单项 | English menu | 说明 |
| --- | --- | --- |
| `启用插件` | `Enabled` | 总开关（默认开启）；关闭或开启后重新进入星级页立即生效 |
| `中文` | `Chinese` | 菜单语言开关（即时生效，`language`） |
| `立即保存` | `Save now` | 立即写入并提交 `savedata:/all_rotating_quests.ini`（平时改动静置约 1.5 秒自动节流保存） |

打开任务柜台进入任意任务列表后，菜单还会实时展示诊断信息：`原版当前刷出：X/N，本插件补显：+Y`（仅统计当前存档已开启轮换的槽位，不读取或修改存档）。

---

## 配置文件（`savedata:/all_rotating_quests.ini`）

首次运行无文件时自动创建；损坏或非 UTF-8 文件保持原样不覆盖、仅回退默认值。

```ini
[general]
enabled = 1
language = 1
```

| 节 | 键 | 默认值 | 含义 |
| --- | --- | --- | --- |
| `[general]` | `enabled` | `1` | 总开关（`0` 关闭，`1` 开启） |
| `[general]` | `language` | `1` | ImGui 菜单语言（`0` English，`1` 中文） |

---

## 构建、验证与安装

使用 conda 环境 `mh`（`D:\Software\miniconda\envs\mh\python.exe`）：

```powershell
$py = "D:\Software\miniconda\envs\mh\python.exe"

# 修改 plugin/src/{text.rs,lib.rs} 中文文案后重新裁剪字体子集
& $py -B mods/all-rotating-quests/scripts/build_menu_font.py

# 编译 NRO（共用仓库根 target/）、同步至 release/ 并自动打包 dist/dev 与 dist/release
& $py scripts/mod.py build all-rotating-quests

# 运行离线测试、公共工具链合规测试与 Forge 2.0.0 符号校验
& $py mods/all-rotating-quests/tests/test_all_rotating_quests.py -v
& $py common/tests/test_forge_build.py -v
& $py scripts/re/forge_loader_check.py --plugin target/armv7a-none-eabi/release/liball_rotating_quests.so

# 安装到 ../Windows-MHGURecomp/mods/All-Rotating-Quests/（请先关闭游戏）
& $py scripts/mod.py install all-rotating-quests
```

安装后目录结构（与 `release/All-Rotating-Quests/` 同构）：

- `romfs/nativeNX/plugins/all_rotating_quests.nro`
- `romfs/nativeNX/all_rotating_quests/all-rotating-quests-cjk.ttf`
- `romfs/nativeNX/all_rotating_quests/OFL.txt`

---

## 逆向依据（MHGU 1.4.0 `main` Build ID `FB08F1D20FD1204F`）

所有地址均为 `main+0x偏移`（与 `extracted/mhgu_1.4.0/nso/main/memory.bin` 文件偏移一致；MHGURecomp 基址 `0x00200000`、Ryujinx 基址 `0x00704000`，插件内一律通过 `forge::mem::text_addr()` 动态计算），均已在 `tests/test_all_rotating_quests.py` 中逐字核验。

### 1. 原生随机/互斥表与位图

- **静态配置表**：`main+0x162cde4`，共 `0x33`（51）项，每项 8 字节：`{ u32 quest_id, u8 prob, u8 mode, u16 param }`。
- **存档位图**：`*(main+0x1897f78) + 0x35d4`（`sSavedata + 0x35d4`），8 字节（64-bit，使用低 51 位），随存档读写（`main+0x51d94c` 写、`main+0x51e464` 读）。
- **重摇时机**：完成任务返回时由回合推进函数 `main+0x38b904`（由 `main+0x3866a4` 调用）在 `main+0x38ba84` 调用 `main+0x54b1c4`（首两字 `0xe92d4ff0`, `0xe24dd054`），在 `main+0x54b2f4` 调用 RNG `main+0x3f8344` 按 `mode 0..7` 重写 `sSavedata + 0x35d4`（`area == 6` 时仅调用 `main+0x54b0d4` 同步 `mode 1/2` 剧情互斥位）。

### 2. 挂钩与调用函数（全部纯整数参数，无代码 `Patch`，无 VFP/NEON）

| 常量 | 偏移 | 首两字指令（LE） | 说明与依据 |
| --- | --- | --- | --- |
| `FN_QUEST_VISIBLE` | `main+0x54af8c` | `0xe92d4830`, `0xe1a05002` | 单任务可见性判定（等级/星级菜单及 `Favorite-Quests` 调用）；内部查 `main+0x162cde4` 并在 `main+0x54b094` (`movw r1, #0x35d4`) 读位图 |
| `FN_QLIST_FILL` | `main+0x54b994` | `0xe92d4ff0`, `0xe24dd04c` | `cUIOQuestListHelper::fill_page(qlist, cd, page_idx, mode, use_cache)`；内联查 `main+0x162cde4` 并在 `main+0x54be08` (`movw r2, #0x35d4`) 读位图 |
| `FN_COUNT_VISIBLE` | `main+0x54d9ec` | `0xe92d4ff0`, `0xe24dd00c` | 统计分类可见任务数（由 `main+0x54d7ec` 调用）；内联查 `main+0x162cde4` 并在 `main+0x54dae8` (`movw r2, #0x35d4`) 读位图 |
| `FN_IS_CLEARED` | `main+0x523da4` | `0xe92d41f0`, `0xe1a08000` | `is_quest_cleared(savedata + 0x42c, quest_id)`（仅调用不挂钩），用于核对 `619` / `1005` / `11401` 首战是否通关 |
| `G_SAVEDATA` | `main+0x1897f78` | — | `sSavedata*` 全局指针槽（`+0x42c` 通关位图、`+0x35d4` 随机任务位图） |
| `G_QUEST_OPEN` | `main+0x188ad90` | — | `sQuestOpen*` 全局指针槽（`FN_IS_CLEARED` 内部读取 `+0xb4`） |

### 3. 全表 51 项与掩码划分

| 表下标 | 任务号 | 模式 / 概率 | 内容 | 插件处理 |
| --- | --- | --- | --- | --- |
| `0..=7` | `308/309, 319/320, 324/325, 329/330` | `mode 1/2` (100%) | 村 3★ 四天王初见乱入 / 普通版 4 对互斥 | **不修改**（保留剧情互斥） |
| `8` | `618` | `mode 3` (50%, `param=9`) | 村 6★ 麒麟 #2（需先清 `619`） | 通关 `619` 后常驻（`COND_618_LO`） |
| `9..=12` | `619, 633, 634, 635` | `mode 4` (50%/80%) | 村 6★ 麒麟 #1、高难度钢/霞/炎 | 常驻（`UNCOND_LO`） |
| `13..=17` | `10329..10333` | `mode 0` (50%/80%) | 集 3★ 麒麟×2、钢/霞/炎 | 常驻（`UNCOND_LO`） |
| `18..=20` | `10641..10643` | `mode 0` (50%) | 集 6★ 麒麟×3 | 常驻（`UNCOND_LO`） |
| `21..=26` | `10756..10761` | `mode 5` (40%+40%) | 集 7★ 钢/霞/炎双地图互斥轮换×6 | 常驻（`UNCOND_LO`） |
| `27..=31` | `915, 937, 1009, 1045, 1011` | `mode 0` (50%/80%) | 村 9★ 麒麟×2、村 10★ 高难度钢/霞/炎 | 常驻（`UNCOND_LO`） |
| `32..=34` | `11316, 11318, 11317` | `mode 0` (50%) | G3★ 麒麟×3 | 常驻（`UNCOND_HI`） |
| `35` | `1005` | `mode 7` (0%, `param=4`) | 村 10★ 初见天彗龙（一次性剧情版） | **不修改**（通关后不重复出现） |
| `36..=39` | `1053, 1022, 1021, 1020` | `mode 7` (25%×4) | 村 10★ 天彗龙 4 张可重复地图 | 通关 `1005` 后全常驻（`COND_V10_VALSTRAX_HI`） |
| `40..=45` | `11413, 11412, 11414, 11415, 11417, 11416` | `mode 5` (40%+40%) | G4★ 钢/霞/炎双地图互斥轮换×6 | 常驻（`UNCOND_HI`） |
| `46` | `11401` | `mode 7` (25%, `param=3`) | G4★ 天彗龙首战 | 常驻（`UNCOND_HI`） |
| `47..=49` | `11459, 11458, 11460` | `mode 7` (25%×3) | G4★ 天彗龙其余 3 张地图 | 通关 `11401` 后全常驻（`COND_G4_VALSTRAX_HI`） |
| `50` | `730` | `mode 6` (0%) | 村 7★ 骸龙初见采集（一次性任务） | **不修改**（通关后永久隐藏） |

---

## 目录

| 路径 | 内容 |
| --- | --- |
| `plugin/` | Forge 2.0.0 Rust 插件源码（`src/{lib,hooks,text}.rs`） |
| `scripts/build_menu_font.py` | ImGui 中文菜单子集字体裁剪与校验脚本 |
| `assets/` | 生成的 `all-rotating-quests-cjk.ttf` 与 `OFL.txt` |
| `tests/test_all_rotating_quests.py` | 离线测试（指令指纹、51 项表逐条核验、字体覆盖、hook 路径无 VFP/NEON 审计） |
| `release/All-Rotating-Quests/` | 可直接安装进 `../Windows-MHGURecomp/mods/` 或 Switch/Ryujinx 的成品目录 |
