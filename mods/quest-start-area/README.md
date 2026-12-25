# 任务出发地覆盖 (Quest Start Area)

Forge 2.0.0 插件：
1. **接任务即时检查（`main+0x784E94`）**：柜台接任务（`main+0x54C860`）或多人任务板参战（`main+0x77F44C`）时，立刻只读解析该任务的地图与出发类型，按全 28 张地图的真实区域表检查当前选定的区域是否可达，并通过**屏幕顶部浮层 Toast + Forge 日志**立即提示；
2. **菜单实时状态**：在村 / 集会所打开 Forge 菜单 `Quest Start Area` 时，实时显示当前已接任务的地图、有效区域范围，拖动区域滑条即可即时看到可达 / 注意 / 不可达状态；
3. **出发地覆盖（`main+0x3AD988`）**：使用与接任务检查完全一致的判定规则覆盖任务出发区域，超出该地图有效范围或 `quest+0x11 == 2` 未启用强制覆盖时保留游戏原值。

MHGU 1.4.0 国际版，main Build ID `FB08F1D20FD1204F`。

> **区域表与风险（未实机验证）**：
> 本版采用基于 `romfs` 全量交叉核对的**完整地图区域表**（全图最大 `12`，即 `m02` 山林/森丘 12 区），超出当前任务地图有效范围的区域会自动跳过并保留游戏默认值。
> 单向秘境（`m03` 9、`m07` 10、`m08` 11、`m22` 11）、无徒步回营出口战斗区（`m09`/`m10`/`m15`/`m17`~`m21`/`m25`/`m27` 1 区）、要塞后半区（`m26` 2 区）与 `quest+0x11 == 2` 强制覆盖都会在提示中标出；这些特殊区域与原随机表为 `NULL` 的单区图/要塞尚未经实机验证，建议先备份存档并在简单任务里测试。

| 路径 | 内容 |
| --- | --- |
| `plugin/src/lib.rs` | `accept_quest` / `calc_start_area` 两个 hook、菜单与实时状态、接任务日志 |
| `plugin/src/areas.rs` | 全 28 张地图真实有效区域表、特殊区域标记与统一可达性判定 `evaluate` |
| `plugin/src/quest.rs` | `svcQueryMemory` 守卫的只读 `sQuest` / `sMhResource` / `QuestData` 解析 |
| `plugin/src/toast.rs` | 接任务即时屏幕顶部浮层 Toast（ImGui 背景绘制列表，支持中英文与自动淡出） |
| `plugin/src/config.rs` | 配置文件 `savedata:/quest_start_area.ini`（首次运行自动生成；静置约 1.5 s 自动写回，未实机验证） |
| `plugin/src/text.rs` | 菜单 / 浮层文字与 28 张地图名（英文 / 中文两张表） |
| `scripts/build_menu_font.py` | 生成中文菜单与浮层字体子集 `assets/quest-start-area-cjk.ttf` |
| `tests/test_quest_start_area.py` | 用 `memory.bin`、`romfs` 和编译产物 ELF 复核地址、指令字、全地图表与零 VFP |
| `tests/test_menu_text.py` | 文字表、地图名表、字体覆盖、`language`/`toast` 配置的离线检查 |
| `release/Quest-Start-Area/` | 可安装的模组目录 |

## 配置与菜单

Forge 菜单 `Quest Start Area`（节标题保持 ASCII）支持中文 / 英文（默认中文）：

| 中文菜单 | 英文菜单 | 作用 |
| --- | --- | --- |
| `启用` | `Enabled` | 总开关（关闭时不覆盖出发地，也不弹出接任务浮层） |
| `中文菜单` | `Chinese menu` | 切换菜单与浮层语言，立即生效 |
| `提示：超出地图范围会自动跳过，特殊区域仍有风险！` | `Out-of-range areas are auto-skipped; caution zones carry risk.` | 风险说明 |
| `超过该地图上限的区域会被忽略（最大 12）` | `Area above the map's limit is ignored (max 12)` | 上限说明 |
| `区域 ID` | `Area ID` | 目标出发区域 `0 ~ 12` |
| `强制覆盖类型 2 任务（高风险）` | `Force type 2 quests (risky)` | 对 `quest+0x11 == 2` 的任务也覆盖（不写进配置） |
| `接任务时屏幕浮层提示` | `Accept-time toast` | 接任务后在屏幕顶部居中弹出可达性横幅（绿 = 可达、黄 = 注意/跳过、红 = 不可达），按分辨率相对 720p 自动放大 |
| `浮层字体缩放 (%)` | `Toast scale (%)` | 浮层文字与横幅缩放比例 `50 ~ 250`（默认 `100`；720p 基准 `26 px`、1080p 约 `39 px`、1440p 约 `52 px`），调整时自动弹出预览 |
| `诊断日志` | `Diagnostic log` | 每次出发覆盖/跳过及禁用状态下接任务也写 Forge 日志（日志固定英文） |
| `已接任务：…` / `出发区域 N：…` | `Quest: …` / `Start Area N: …` | 菜单展开时实时读取当前已接任务并按滑条即时显示可达性 |
| `改动会自动保存。` | `Changes are saved automatically.` | 自动写盘提示 |

中文用插件自带字体子集 `romfs/nativeNX/quest_start_area/quest-start-area-cjk.ttf`（TrueType `glyf` 轮廓，SIL OFL 1.1，覆盖 ASCII + 菜单、浮层及全部地图名用字）；字体缺失或图集尚未重建时自动回退英文，不画乱码。改了 `plugin/src/text.rs` / `toast.rs` / `lib.rs` 的中文后运行 `python -B mods/quest-start-area/scripts/build_menu_font.py`。**中文显示与浮层未实机验证。**

配置文件 `savedata:/quest_start_area.ini`（旧配置文件缺的键按默认值，向后兼容）：

```ini
[general]
enabled = 0
diagnostic = 0
area = 0        ; 0 ~ 12, 运行时按当前任务地图有效范围过滤
language = 1       ; 0 = 英文, 1 = 中文
toast = 1          ; 0 = 关闭接任务浮层, 1 = 开启接任务浮层
toast_scale = 100  ; 50 ~ 250, 浮层字体缩放百分比(按屏幕高度相对 720p 自动缩放)
```

## 逆向依据（MHGU 1.4.0）

### 1. 出发区域计算（`main+0x3AD988`）

| 地址 | 指令字 | 含义 |
| --- | --- | --- |
| `main+0x3AD988` | `E92D4BF0` | `push {r4-r8, sb, fp, lr}`，由 `main+0x3BD34C` 尾调用 |
| `main+0x3AD9A0` | `E1D601D0` | `ldrsb r0, [r6, #0x10]` 读 `QuestData+0x10`（`raw_map`，`>= 100` 为夜晚） |
| `main+0x3AD9DC` | `E6EF7074` | `uxtb r7, r4`，`r4 = (q[0x10] % 100) % 28` = 地图下标 |
| `main+0x3AD9E0` | `E357001B` | `cmp r7, #0x1B` —— 限制地图下标 `0..=27` |
| `main+0x3AD9E8` | `E1D601D1` | `ldrsb r0, [r6, #0x11]` 读 `QuestData+0x11`（`area_type`：`0` 营地、`1` 随机、`2` 特殊固定） |

### 2. 接任务入口与 `QuestData` 只读解析

| 地址 | 指令字 / 偏移 | 含义 |
| --- | --- | --- |
| `main+0x784E94` | `E92D41F0` | 接任务 / 参战统一入口 `accept_quest(ui, quest_id, flags)` |
| `main+0x54C860` | `EB08E18B` | 柜台接任务调用 `0x784E94`（村 / 集会所 / 斗技场 / 特殊许可，`flags = 1`） |
| `main+0x77F44C` | `EB001690` | 多人任务板参战调用 `0x784E94`（`flags = 2`） |
| `main+0x784EC8` | `E5806D68` | `str r6, [r0, #0xD68]` 写入当前已接任务 ID `sQuest+0xD68` |
| `main+0x784EE0` | `EBF0D464` | 调用 `main+0x3BA078` 加载活动 / 配信任务档至 `sQuest+0xD96C` |
| `main+0x188AE38` | BSS 指针槽 | `*sQuest`（GOT `main+0x1838D74`，`0x784E9C` / `0x3BA428`） |
| `main+0x18571E8` | BSS 指针槽 | `*sMhResource`（GOT `main+0x1838D78`，`0x3BA47C`） |
| `main+0x3BA50C` | `E92D48F0` | `sQuest::find_quest_res`：依次查 `sQuest+0xD7E4..0xD7F0`（活动 4 槽）、`sQuest+0xD96C` / `sMhResource+0x4C`（`main+0x152C68`：`cat=2, sub=1, qid`）、`sQuest+0x24` 数组 |
| `main+0x39B848` | `E1A02000` | `rQuestData::get(0)`：`[+0x64] > 0` 时返回 `[+0x6C]` 即 `QuestData*`（`+0x08=qid, +0x10=raw_map, +0x11=area_type`） |

`QuestData`（`0x110` 字节）不含按任务单独配置的“可用区域白名单”；出发加载流程 `main+0x69FE40 → 0x50373C` 直接按 `(map_index, area)` 异步加载 `stage\mXXd\aYY`（夜晚为 `mXXn\aYY`），文件不存在会导致 `main+0x6A004C → 0x153030` 加载等待挂起。

### 3. 全 28 张地图真实有效区域表（`romfs` 四路交叉核对）

交叉核对 `arc/stage/mXXd/aYY.arc`（及 `mXXn`）、`loc/arc/stage/map_com/mXX.arc` 内的 `SIS`（`mXXaYYd-info`，含默认出生坐标与区域切换触发器）与地面碰撞 `a-g00`、以及 `chS/arc/stage/mapUI/mXXd/aYY_ui_chS.arc`，结果如下（全部由 `tests/test_quest_start_area.py` 自动复核）：

| 下标 | 地图 | 有效区域 | 特殊标注（`SIS` 连通性） |
| --- | --- | --- | --- |
| 0 | `m00`（测试图，无任务使用） | 禁用 | 0 区无 `SIS` |
| 1 | 古代森林（Jurassic Frontier） | `0..=11` | — |
| 2 | 山林 / 森丘（Verdant Hills） | `0..=12` | 完整包含 12 区 |
| 3 | 雪山（Arctic Ridge） | `0..=9` | 9 区为单向秘境 |
| 4 | 溪流（Misty Peaks） | `0..=9` | 完整包含 9 区 |
| 5 | 旧沙漠（Dunes） | `0..=11` | — |
| 6 | 孤岛（Deserted Island） | `0..=10` | 完整包含 9~10 区 |
| 7 | 沼泽（Marshlands） | `0..=10` | 10 区为单向秘境 |
| 8 | 火山（Volcano） | `0..=11` | 11 区为单向秘境 |
| 9, 10, 15 | 斗技场 / 立体斗技场 / 水上斗技场 | `0..=1` | 1 区无徒步回营出口 |
| 11, 12, 13 | 原生林 / 地底火山 / 遗迹平原 | `0..=10` | — |
| 14 | 冰海（Frozen Seaway） | `0..=9` | — |
| 16 | 禁入区域（Sanctuary） | `0..=1` | 1 区可徒步回营地 |
| 17~21 | 塔之秘境 / 灵峰 / 熔岩岛 / 极圈 / 龙之坟场 | `0..=1` | 1 区无徒步回营出口 |
| 22 | 沙漠（Desert） | `0..=11` | 11 区为单向秘境 |
| 23 | 密林（Jungle） | `0..=10` | — |
| 24 | 无人山岭（Ruined Pinnacle） | `0..=9` | — |
| 25 | 修雷德城（Castle Schrade） | `0..=1` | 1 区无徒步回营出口 |
| 26 | 要塞（Fortress） | `0..=2` | 2 区为后半段；3 区无 `SIS`/碰撞/`mapUI`，已拦截 |
| 27 | 要塞废墟（Forlorn Citadel） | `0..=1` | 1 区无徒步回营出口 |

## 构建、安装与验证

```powershell
$py = "D:\Software\miniconda\envs\mh\python.exe"
& $py scripts/mod.py build quest-start-area
& $py scripts/mod.py install quest-start-area       # 先关游戏
& $py mods/quest-start-area/tests/test_quest_start_area.py -v
& $py mods/quest-start-area/tests/test_menu_text.py -v
& $py scripts/re/forge_loader_check.py --plugin target/armv7a-none-eabi/release/libquest_start_area.so --loader ../Windows-MHGURecomp/mhgurecomp.exe --loader-version 2.0.0
```

产物：`release/Quest-Start-Area/romfs/nativeNX/plugins/quest_start_area.nro`，以及中文字体
`release/Quest-Start-Area/romfs/nativeNX/quest_start_area/quest-start-area-cjk.ttf` + `OFL.txt`。
**上述接任务即时检查、浮层提示与完整地图表改动均未实机验证。**
