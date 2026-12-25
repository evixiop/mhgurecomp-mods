# Favorite Quests — 常接任务页（MHGU 1.4.0 Forge 2.0.0 插件）

> 适用版本：**MHGU 1.4.0 国际版**（Title ID `0100770008DD8000`，main Build ID `FB08F1D20FD1204F`，ARMv7-A / AArch32，Forge 2.0.0）。
>
> 参考 MHGURecomp 的「集会所可以接村任务」（`runtime/hle/villagehub.c`），在集会所（Hub）与 G 级集会酒场（Hunters' Pub）的任务柜台「集会所任务」前一页新增独立的 **「常接任务」** 列表页。
>
> **状态说明**：本插件已完成指令级逆向核验、Forge 2.0.0 符号校验与离线测试，**尚未在实机或 MHGURecomp 实机运行环境中验证（未实机验证）**。

---

## 功能与操作

| 场景 | 按键 | 效果 |
| --- | --- | --- |
| 集会所 / 集会酒场等级菜单或星级菜单 | `L` | 切入前一页 **「常接任务」**（右下角原生按键提示栏同步显示 `(L) 常接任务`） |
| 任意任务列表（集会所 / 村 / 活动 / 二名） | `Y` | 一键 **登记 / 取消登记** 当前光标选中的任务（上限 64 个，即时音效反馈） |
| 「常接任务」页内 | `A` | 正常查看详情并接取任务（费用、猎人/猎喵身份限制、二名特殊许可券校验与扣券均走原生逻辑） |
| 「常接任务」页内 | `B` 或 `-` | 返回集会所等级菜单 |
| 「常接任务」页内（手动排序模式下） | `ZL` / `ZR` | 将当前光标所在任务在常接列表中上移 / 下移一位 |
| 「常接任务」页内 | `左` / `右` / `L` / `R` | 原生 8 条/页分页翻页 |

### 与 MHGURecomp「集会所接村任务」共存

开启 MHGURecomp 内置 `[Village Quests] VillageQuestsInHub` 时，在集会所 / 集会酒场任务柜台自动形成零冲突的对称三页结构：

```text
[常接任务]  <-- 按 L --  [集会所任务（默认打开）]  -- 按 R -->  [村任务 (MHGURecomp)]
```

- 在集会所等级 / 星级菜单按 `L` 时，插件先于 `villagehub:ui_update` 将柜台状态切换至 `5`（任务列表），使 `villagehub` 正常吞掉按键边沿而不误切换村任务；按 `R` 仍原样进入村任务；
- 在村任务模式下，`L` / `R` 均保持原样交由 `villagehub` 返回集会所；
- 右下角按键提示栏只操作本插件静态标签槽，与 `villagehub` 的 `(R) Village Quests` 共存于 `cUIOUnderKeyAssign` 的 4 个扩展槽内互不覆盖。

### 支持的任务范围

- **支持**：集会所下位 / 上位 / G 级任务（`group 1`）、集会所猎喵任务（`group 11`）、二名特殊许可任务（`group 4`，`40101..41816`）、活动 DLC 任务与猎喵活动任务（`101xxxx` / `111xxxx`）、村任务 / 村训练 / 村猎喵任务（`group 0 / 3 / 10 / 13`）。
- **自动排除**：斗技大会（`group 2 / 12`）、挑战 DLC（`102xxxx / 112xxxx`）与内部测试任务（`group 9`）。
- **跨类型兼容机制**：
  - **二名特殊许可**：在常接页确认接取二名任务（`substate == 4`）瞬间临时填入 `category = 0x11` 与对应 `deviant_id`（`0..17`），复用原生特殊许可券余量检查、不足弹窗与扣券/取消退券逻辑，调用后立即还原；
  - **活动 DLC（配信任务）**：
    - `uUIQuestCounter::init`（`main+0x781ab8` -> `0x3e3f0`）打开柜台时会分配并清零 `[dlc_mgr + 0xfa8]`（`0x118000` 字节 = `160 × 0x1c00` 槽），关柜台时由 `uUIQuestCounter::fini`（`main+0x781b64` -> `0x3687c`）释放；因此插件逐槽检查真实条目而非仅判指针非零，并在集会所/酒场柜台打开时对含配信收藏的玩家静默预读 `system`（`FN_DLC_START` + 逐帧 `FN_DLC_TICK` -> `0x36bdc`），且关柜台/离区后自动推进收尾并复位会话状态；
    - 为当前页最多 8 条活动任务独立持有 `rArchive*` 引用计数，刷新时先保有新页引用再释放旧页引用（命中 `sResource` 缓存避免重复解压）；同时按连续槽位紧凑写入 `cd+0x38`（并过滤已确认未安装的缺失配信项），避免 `cUIOQuestList::draw`（`main+0x617228`）遇空指针提前中断渲染导致后续任务消失；
  - **简/繁中文村任务**：显示村任务前按需非阻塞加载 `loc\arc\quest\vq` 以获取原生中译名与委托文本，并在离开集会所 / 酒场（含出发进入狩猎 `area_type = 0xFF`）瞬间立即释放 `vq`，遵循 MHGURecomp `villagehub.c` 安全约定，绝不携带 `vq` 进入狩猎。

---

## Forge 菜单（ImGui → `Favorite Quests`）

中 / 英双语切换，默认中文（内置 225 字 Noto Sans SC TrueType 子集字体 `romfs/nativeNX/favorite_quests/favorite-quests-cjk.ttf`，缺失时自动回退英文不画豆腐块）。采用三段式紧凑分层（顶部开关栏 → 带框全宽可折叠面板 → 底部分隔保存栏，清空操作配内联红色二次确认）。**中文渲染未实机验证。**

| 中文菜单项 | English menu | 说明 |
| --- | --- | --- |
| `启用插件` | `Enabled` | 总开关；关闭后不再响应柜台快捷键与常接页替换 |
| `中文` | `Chinese` | 菜单语言开关（即时生效，`language`） |
| `选项与按键说明` | `Options & Controls` | 默认展开的设置面板，含下方 4 项配置与操作提示 |
| `打开柜台默认直接进入常接任务页` | `Open Favorites by default` | 默认**关闭**；开启后若常接列表非空，打开集会所/酒场柜台直接落到常接任务页 |
| `按接取次数降序排列常接任务` | `Sort by accept count` | 默认**关闭**（按手动顺序）；开启后常接页按历史接取次数降序稳定排序 |
| `常接任务页允许显示村任务` | `Allow Village quests in Favorites` | 默认**开启**；关闭后在常接页隐藏村任务条目（保留登记记录） |
| `自动隐藏当前存档未解锁任务` | `Hide locked quests` | 默认**开启**；按当前存档进度过滤未解锁任务（活动 DLC 不受此项过滤，缺失配信自动跳过不留空洞） |
| `已登记的常接任务 (N/64)` | `Registered Favorites (N/64)` | 默认折叠；展开管理已登记条目，支持 `顶` / `上` / `下` / `删` 与二次确认 `清空常接列表` |
| `高频接取记录（后台静默统计） (N)` | `Most Accepted Quests (auto-tracked) (N)` | 默认折叠；后台静默统计最多 128 个任务的接取次数，展示前 30 项并支持一键 `登记` 与二次确认 `清空统计记录` |
| `立即保存` | `Save now` | 底部维护栏；立即写入并提交 `savedata:/favorite_quests.ini`（平时改动静置约 1.5 秒也会自动节流保存） |

---

## 配置文件（`savedata:/favorite_quests.ini`）

首次运行无文件时自动创建；损坏或非 UTF-8 文件保持原样不覆盖、仅回退默认配置。示例：

```ini
[general]
enabled = 1
default_open = 0
sort_mode = 0
allow_village = 1
hide_locked = 1
language = 1

[favorites]
quests = 10701,41816,1011401

[counts]
10701 = 12
41816 = 5
```

| 节 | 键 | 默认值 | 含义 |
| --- | --- | --- | --- |
| `[general]` | `enabled` | `1` | 总开关（`0/1`） |
| `[general]` | `default_open` | `0` | 打开柜台默认直接进入常接任务页（`0/1`） |
| `[general]` | `sort_mode` | `0` | `0` = 手动登记顺序，`1` = 按接取次数降序 |
| `[general]` | `allow_village` | `1` | 常接页允许显示村任务（`0/1`） |
| `[general]` | `hide_locked` | `1` | 自动隐藏当前存档未解锁任务（`0/1`） |
| `[general]` | `language` | `1` | ImGui 菜单语言：`0` = English，`1` = 中文 |
| `[favorites]` | `quests` | 空 | 逗号分隔的已登记任务号列表（最多 64 项，按手动顺序保存） |
| `[counts]` | `<任务号>` | — | 该任务的后台累计接取次数（最多保留 128 项，满额时优先淘汰最低次数的非收藏项） |

---

## 构建、打包与安装

使用 conda 环境 `mh`（`D:\Software\miniconda\envs\mh\python.exe`）：

```powershell
$py = "D:\Software\miniconda\envs\mh\python.exe"

# 修改 plugin/src/{text.rs,lib.rs,game.rs} 中的中文菜单文案后重新裁剪字体子集
& $py -B mods/favorite-quests/scripts/build_menu_font.py

# 编译 NRO（共用仓库根 target/）、同步至 release/ 并自动打包 dist/dev 与 dist/release
& $py scripts/mod.py build favorite-quests

# 运行离线测试与 Forge 2.0.0 符号校验
& $py -m unittest mods/favorite-quests/tests/test_favorite_quests.py -v
& $py scripts/re/forge_loader_check.py --plugin target/armv7a-none-eabi/release/libfavorite_quests.so

# 安装到 ../Windows-MHGURecomp/mods/Favorite-Quests/（请先关闭游戏）
& $py scripts/mod.py install favorite-quests
```

安装后目录结构（与 `release/Favorite-Quests/` 同构）：

- `romfs/nativeNX/plugins/favorite_quests.nro`
- `romfs/nativeNX/favorite_quests/favorite-quests-cjk.ttf`
- `romfs/nativeNX/favorite_quests/OFL.txt`

---

## 逆向依据（MHGU 1.4.0 `main` Build ID `FB08F1D20FD1204F`）

所有地址均为 `main+0x偏移`（与 `extracted/mhgu_1.4.0/nso/main/memory.bin` 文件偏移一致；MHGURecomp 运行时基址 `0x00200000`），并已在 `tests/test_favorite_quests.py` 中对镜像逐字复核。全部代码挂钩均通过 `forge_hook_create` 安装，**不使用 `forge_patch_create` 修改代码段**，且 6 个挂钩函数均为纯整数参数，不触碰 `s0–s15` 浮点参数寄存器。

### 1. 挂钩函数（6 处）

| 常量 | 偏移 | 首两字指令（LE） | 说明与依据 |
| --- | --- | --- | --- |
| `FN_UI_UPDATE` | `main+0x781e34` | `0xe92d4010`, `0xe1a04000` | `uUIQuestCounter::update(ui)`（vtable slot 9）；调用状态分发 `main+0x781e60` 与绘制 `main+0x782af8`。与 `MHGURecomp/runtime/hle/villagehub.c` 挂钩同入口，Forge 将插件 detour 链在 `villagehub:ui_update` 外层 |
| `FN_QLIST_FILL` | `main+0x54b994` | `0xe92d4ff0`, `0xe24dd04c` | `cUIOQuestListHelper::fill_page(qlist, cd, page_idx, mode, use_cache) -> total`；由 `FN_QLIST_ENTER`（`main+0x54b860`）与翻页路径（`main+0x54ca08`）调用，填充 `cd+0x0a/0x0c/0x38/0x114c/0x1154` |
| `FN_QLIST_UPDATE` | `main+0x54c130` | `0xe92d4ff0`, `0xe24dd00c` | `cUIOQuestListHelper::update(qlist, cd, mode) -> result`；由 `uUIQuestCounter` state 5/11（`main+0x781f18`）调用。`substate == 4` 确认瞬间在 `main+0x54c6c4` 检查 `cd+0x07 == 0x11` 与二名许可券并在 `main+0x54c860` 调用 `FN_COUNTER_ACCEPT` |
| `FN_QLIST_DRAW` | `main+0x54d030` | `0xe92d4ff0`, `0xe24dd06c` | `cUIOQuestListHelper::draw(qlist, cd)`；由 `main+0x782bb0` 调用，经 `main+0x616ba0` / `main+0x617098` 设置标题栏控件 `widget=0x0f, slot=4` |
| `FN_COUNTER_ACCEPT` | `main+0x784e94` | `0xe92d41f0`, `0xe1a04000` | `uUIQuestCounter::accept_quest(cd, quest_id, mode)`；由 `main+0x54c860` 调用，写入 `sQuestSelector+0xd68`、扣费用、在 `main+0x784f8c` 扣除二名许可券 |
| `FN_QUEST_LOOKUP` | `main+0x3ba50c` | `0xe92d48f0`, `0xe1a04001` | `sQuestSelector::lookup_quest_data(sel, quest_id) -> rQuestData*`；依次查 DLC 缓存（`main+0x3ba3c8` -> `sel+0xd970`）与 `sel+0x24` 数组（上限 `0x360`），用于接取跨区/村任务兜底 |

### 2. 调用的原生函数与全局单例

| 常量 | 偏移 | 作用 |
| --- | --- | --- |
| `G_GAMECONTROL` | `main+0x188ca48` | `sGameControl*`：`+0x4c` 区域类型（`0` 集会所、`1..6` 村、`7` 酒场），`+0xa5` 语言（`7` 繁中、`8` 简中） |
| `G_SPAD` | `main+0x188c670` | `sFestaPad*`：`+0x6bfc` 本帧按键边沿掩码（`0x0001` `-`、`0x0100` `L`、`0x0400` `ZL`、`0x0800` `ZR`、`0x8000` `Y`） |
| `G_SELECTOR` | `main+0x188ae38` | `sQuestSelector*`：`+0x24` `rQuestData**[0x360]`、`+0x28` 数量、`+0xd68` 当前接取任务号、`+0xd970` 单槽 DLC 归档缓存 |
| `G_SAVEDATA` | `main+0x1897f78` | `sSavedata*`：`+0x42c` 任务通关标记子结构 |
| `G_RESOURCES` | `main+0x2126a64` | `sResource*`（vtable `+0x30` = `getResource(mgr, dti, path, mode)`）；`DTI_QUESTDATA = main+0x188ab98`，`DTI_ARCHIVE = main+0x2124df0` |
| `G_DLC_MGR` / `G_DLC_LOADER` | `main+0x184e318` / `main+0x188c76c` | DLC 管理器（`+0xfa8` 为 `160 × 0x1c00 = 0x118000` 字节配信槽，由 `0x781ab8 -> 0x3e3f0` 分配清零、`0x781b64 -> 0x3687c` 释放、`0x36bdc` 填充）与异步读取器（`+0x68` 忙标志，`+0x69` 额外数据不可用标志） |
| `FN_QLIST_ENTER` / `FN_UI_ROWS` | `main+0x54b834` / `main+0x783074` | 初始化任务列表分页器 / 重建等级菜单行 |
| `FN_UI_SETTEXT` / `FN_PLAY_SE` | `main+0x56ea08` / `main+0x54f260` | 设置原生 GUI 控件文字 / 播放 UI 音效 |
| `FN_GUIDE_GET` / `FN_GUIDE_ADD` / `FN_GUIDE_SHOW` | `main+0x65e758` / `main+0x65e8cc` / `main+0x6439ec` | 操作右下角原生按键提示栏 `cUIOUnderKeyAssign`（`+0x228` 4 个扩展槽） |
| `FN_QUEST_UNLOCKED` / `FN_IS_CLEARED` / `FN_CAN_ACCEPT_MODE` | `main+0x54af8c` / `main+0x523da4` / `main+0x54c06c` | 存档解锁判定 / 通关标记查询 / 猎人或猎喵身份可接判定 |
| `FN_GET_QUEST_DATA` / `FN_GET_QUEST_TITLE` / `FN_RES_RELEASE` | `main+0x39b848` / `main+0x3b57d0` / `main+0x887660` | 取 `cQuestData*` / 取当前语言任务名 / 释放 `rResource*` 引用计数 |
| `FN_DLC_LOAD_ARC` / `FN_DLC_START` / `FN_DLC_TICK` | `main+0x03a2c0` / `main+0x3dfa2c` / `main+0x3e6434` | 按任务号加载 DLC `rArchive*` / 启动与非阻塞推进 `eventQuestList.bin` 加载 |

### 3. 关键结构体偏移

- `uUIQuestCounter`：`+0x3c` `counter_data`，`+0x13dc` `cUIOQuestListHelper`，`+0x2438` 帮助/目标覆盖层打开标记。
- `counter_data`（`ui+0x3c`）：`+0x00` `state`（`1` 等级、`2` 星级、`5` 任务列表、`11` 二名列表），`+0x01` `substate`（`1` 浏览、`4` 确认框），`+0x07` `category`（`0x11` 二名、`0x13` 猎喵——按 B 直返 state 1），`+0x08` 光标下标，`+0x0a` 本页条目数，`+0x0c` `u32[8]` 任务号，`+0x2c` 待确认任务号，`+0x34` `cPlayer*`，`+0x38` `rQuestData*[8]`，`+0x59` 选定等级，`+0x69` 斗技大会标记，`+0x114c` `u8[8]` 可接标记，`+0x1154` `u8[8]` 通关标记，`+0x1171` `u8[5]` 等级行类型（集会所首行 `0`、村首行 `4`），`+0x1179` 二名选中项，`+0x117a` 二名表（每项 6 B，`+4` 为 `deviant_id`）。
- `cUIOQuestListHelper`（`ui+0x13dc`）：`+0x11` 页内光标，`+0x12` 每页项数，`+0x14` 当前页号，`+0x16` 总页数，`+0x18` 总条目数，`+0x54` `cUIOQuestList` 渲染面板指针。

---

## 目录

| 路径 | 内容 |
| --- | --- |
| `plugin/` | Forge 2.0.0 Rust 插件源码（`src/{lib,game,store,config,hooks,text,ingame_text}.rs`） |
| `scripts/build_menu_font.py` | ImGui 中文菜单子集字体裁剪与校验脚本 |
| `assets/` | 生成的 `favorite-quests-cjk.ttf` 与 `OFL.txt` |
| `tests/test_favorite_quests.py` | 离线测试（镜像指令指纹、配置规范、字体与原生字库覆盖、分类/排序/INI 逻辑） |
| `release/Favorite-Quests/` | 可直接安装进 `../Windows-MHGURecomp/mods/` 的成品目录 |
