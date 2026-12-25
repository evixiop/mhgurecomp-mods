# Monster Size — Forge 插件

MHGU 1.4.0 国际版，Title ID `0100770008DD8000`，main Build ID `FB08F1D20FD1204F`，AArch32。
依赖 `mhgu-forge = "=2.0.0"`（适用于 MHGURecomp 内置 Forge 2.0.0 及 Switch / Ryujinx Forge 2.0.0 加载器）。

基于 MHGU 1.4.0 原生体型表与代码逆向实现的大型怪物体型控制与实时信息插件：

- **场内大型怪物实时体型与金冠查看**：打开 Forge 菜单即自动显示当前场上所有大型怪物的物种名（中/英）、当前比例（%）、与 `main+0x67310` 逐位一致的精确长度（cm）、实时冠种（小金 / 大银 / 大金 / 无冠 / 无冠种）、改写前的原生抽选值，以及该物种的真实小金/大银/大金与合法区间参考（即使关闭插件总开关也可只读查看）。
- **按种自动金冠预设 + 全局一键模式**：内置由游戏 `em_size_scale_data.rEmSizeCalcTblElement` 自动生成的全部 94 只大型怪物（79 冠种 + 4 归入原种变种 + 10 无冠固定巨兽 + 1 阁螳螂机甲）基准与冠线表，支持 8 种模式：
  - `自定义 %`（兼容原 `10–300%`，`0` = 原生）、`原生`、`最小合法（小金）`、`小金冠线`、`标准 100%`、`大银冠线`、`大金冠线`、`最大合法（大金）`（其中最小/最大合法预设采用游戏常规随机表上下限 `std_min..std_max`，避免把巨兽/铠龙/野猪王一键变成极端活动尺寸）。
  - 支持**全局模式**（一键对全任务全部大型怪物生效，含 5 怪大连续与连续狩猎后续波次）与**按序号单独设置（#1–#4）**，菜单顶部提供 `按序号 / 全原生 / 全小金 / 全大金 / 全100%` 快捷按钮。
- **稳定序号分配 & 无冠固定巨兽保护**：
  - 每只大型怪物存活期间保持其分配到的序号，前一只怪物讨伐离场时，场上其余怪物**不会跳号变大或变小**。
  - 默认开启 `跳过无冠固定巨兽`，自动保护老山龙、黑龙、红龙、祖龙、霸龙、崩龙、煌黑龙、岚龙、骸龙、阁螳螂及阁螳螂机甲免受误改写导致脚本/碰撞异常（取消勾选后仍可用自定义 % / 标准 100% 强制修改）。
- **超范围 / 本任务无此体型 / 固定体型任务三级弹出提醒（参考 `quest-start-area`）**：
  - 只读轮询 `sQuest+0xD68`、`sQuest+0xA4`、内存 `QuestData` 与 `sQuest+0x12D4` + `param+0x1B6` Boss 槽映射（不挂钩 `main+0x784E94`，与 `quest-start-area` 零 hook 冲突），并内置全部 52 张 `em_size_yure_data.rEmSizeYureTbl` 权重 `> 0` 精确位掩码；
  - 区分三级自动弹出提醒（同时在 Forge 菜单内高亮并写 Forge 日志）：
    - **红色警告（超全任务合法集合）**：自定义百分比落在对应怪物全任务不可达范围或 9 只扩展冠种的中段断层（如巨兽 `21–87%`、铠龙/角龙/泡狐龙 `31–87%`、夜鸟 `51–87%`、岩龙/跳狗龙王 `126–159%`、碎龙 `126–139%`、野猪王 `126–131%` 及 `×1.5` 跳空值），可能写入异常公会名片；未接任务且未进场时按全冠种常规合法范围 `88–130%` 检查；
    - **橙色提醒（本任务无此体型）**：虽仍在全任务合法范围内，但不在当前任务对应槽位的实际随机表中，例如 G4 惶怒恐暴龙 `Q0011421` / G位配信 `Q1011025` / G3–G4 乱入使用的 39 号表缺失 `91–95%`（零权重中段缺口）、`Q0011105` 野猪王 `×1.5`（仅 `132–187%`）、G位配信偏置表 50（`110–125%`）/ 51（`88–103%`）、低星/二名窄表（如表 2 `90–117%`、表 24 `96–104%`、表 28/32 `98–110%`、`Q0010770` 恐暴龙表 4 `88–125%`），以及常规任务中误设联动/活动专属极值；
    - **黄色提醒（固定体型任务）**：接取 `scale_table == 0`、连续狩猎逐波递增、8 处代码硬编码覆盖或猛爆碎龙 `×1.4` 任务时自动提示（与红色/橙色同时触发时合并提示）；
  - 菜单提供 `超范围/锁体型弹出提醒` 开关与 `提醒框缩放 (%)` 滑条（50–250%，拖动时实时弹出预览），已接任务状态行与场内怪物参考行均实时显示本任务的受限随机表区间与缺口。
- **精确恢复原值**：首次改写前记下 `param+0x1B0` 原始位模式；关闭插件、切回原生或改回 `0` 时精确写回本场原值（物种基础倍率 `param+0x1AC` 始终不动）。
- **低开销与零越界**：每 10 帧扫描一次，菜单改动后下一帧立即生效；关闭且无待恢复对象且菜单未打开时不访问任何游戏内存；所有指针与区间读写前均经 `svcQueryMemory` 验证映射。
- **未实机验证**：菜单显示、模型/碰撞变化、连续狩猎重生与多人联机均未在实机 / Ryujinx / MHGURecomp 上运行实测；多人联机中主机参数同步仍可能覆盖客户端修改。

## 怪物体型核查报告与锁体型任务清单

本目录同时维护由 `scripts/export_size_data.py` 从 MHGU 1.4.0 原生资产与 `main/memory.bin` 自动导出的核查报告与数据表（均勿手改）：

- [docs/MONSTER_SIZE_AUDIT.md](docs/MONSTER_SIZE_AUDIT.md)：79 冠种怪物体型表核查报告（含国际版官方 vs 日版/港中 15 联动配信差异）、4 变种与 10 无冠种清单、底层逆向机制，以及全游戏全部锁体型任务分类速查（含必出金银冠任务速查与连续狩猎逐波递增表）。
- [data/monster_sizes.tsv](data/monster_sizes.tsv)：全部 93 只含体型大型怪物的机器可读基准表。
- [data/locked_size_quests.tsv](data/locked_size_quests.tsv)：全部 335 个正式可接取任务、387 条锁体型怪物槽位明细。

由原“monster size”金手指改写而来，原金手指归档在 `reverse/monster_size.FB08F1D20FD1204F.txt`。

## 配置

Forge 菜单 `Monster Size`（节标题保持 ASCII）支持中文 / 英文（默认中文）；改动静置约 45 帧（30 fps 约 1.5 s）后自动写盘（未实机验证）。

| 中文菜单 | 英文菜单 | 作用 |
| --- | --- | --- |
| `启用` | `Enabled` | 总开关（关闭时自动恢复已改写的怪物原值） |
| `中文菜单` | `Chinese menu` | 切换菜单语言，立即生效 |
| `跳过无冠固定巨兽` | `Skip no-crown bosses` | 自动跳过无大小冠的固定体型巨兽（默认开启） |
| `超范围/锁体型弹出提醒` | `Popup alerts` | 超出合法范围或接取固定体型任务时在屏幕顶部居中弹出提醒横幅（默认开启） |
| `提醒框缩放 (%)` | `Popup scale (%)` | 提醒横幅字体与外框缩放 `50–250%`（相对 720p 自动适配分辨率，调整时弹出预览） |
| `快捷：按序号 / 全原生 / 全小金 / 全大金 / 全100%` | `Quick: Per-slot / All Native / All Small Gold / All Large Gold / All 100%` | 一键切换全局模式 |
| `全局模式` | `Global mode` | `0` = 按序号单独设置，其余 = 全场大型怪物统一预设 |
| `怪物 1..4 模式` | `Monster 1..4 mode` | 仅在全局模式为“按序号”时显示，支持自定义 % 或 7 种预设 |
| `大型怪物 1..4 (%)` | `Large monster 1..4 (%)` | 仅当对应槽位模式为 `自定义 %` 时显示，`0` = 原生，`10–300%` |
| `当前场内大型怪物（已改写：N）` | `Live large monsters (resized: N)` | 实时显示场内大型怪物物种、%、精确 cm、冠种、原生值与冠线 |

中文用插件自带的字体子集 `romfs/nativeNX/monster_size/monster-size-cjk.ttf`（从 `cat-food-lock` 的
Noto Sans SC 子集裁出，TrueType `glyf` 轮廓，SIL OFL 1.1，覆盖 ASCII、全部菜单文案与 94 只怪物中文名）；
字体缺失或图集还没重建时自动显示英文，不会画出乱码。改了 `plugin/src/text.rs` 或重新生成 `plugin/src/species.rs` 后运行：

```powershell
D:\Software\miniconda\envs\mh\python.exe -B mods/monster-size/scripts/build_menu_font.py
```

配置文件 `savedata:/monster_size.ini`（首次运行自动生成，坏文件不会被覆盖）。新键全部追加在 `language` 之后，**完全兼容旧版配置**（旧文件缺少新键时按默认 `global_mode = 0`、`mode1..4 = 0`、`skip_nocrown = 1` 读取，沿用原有 `monster1..4` 数值）：

```ini
[general]
enabled = 1
monster1 = 50
monster2 = 200
monster3 = 0
monster4 = 0
language = 1
global_mode = 0
mode1 = 0
mode2 = 0
mode3 = 0
mode4 = 0
skip_nocrown = 1
toast = 1
toast_scale = 100
```

## 构建与安装

```powershell
$py = "D:\Software\miniconda\envs\mh\python.exe"
& $py mods/monster-size/scripts/export_size_data.py       # 刷新 species.rs、数据表与核查报告
& $py -B mods/monster-size/scripts/build_menu_font.py     # 刷新中文字体子集并同步到 release/
& $py scripts/mod.py build monster-size                   # 编译、同步 release/ 并打包 dist/dev 与 dist/release
& $py scripts/mod.py install monster-size                 # 先关游戏
& $py mods/monster-size/tests/test_monster_size.py -v
& $py mods/monster-size/tests/test_menu_text.py -v
& $py common/tests/test_forge_build.py -v
```

产物：`release/Monster-Size/romfs/nativeNX/plugins/monster_size.nro`，以及中文字体
`release/Monster-Size/romfs/nativeNX/monster_size/monster-size-cjk.ttf` + `OFL.txt`。
装过旧金手指的，删除模组目录里的 `Monster_1_size`、`Monster_2_size`、`Both_monster_sizes`、
`Standard_monster_size_100`，否则两边会同时写倍率。

## 实现与依据

安装前通过 `forge::mem::text_addr()` 动态加偏移核对下表全部 14 个指令字与 `MANAGER_ROOT` 映射，任一项不匹配则拒绝安装并记录日志。

| 地址（`main+`） | 指令字 | 含义 |
| --- | --- | --- |
| `5CEC8` | `E590001C` | 槽位 getter `main+0x5CEB4`：`i > 9 ? 0 : [manager + 0x1C + 4i]` |
| `BE5D4` | `E3011428` | `movw r1, #0x1428`：actor → param 指针 |
| `BE5E0` | `ED901A6C` | `vldr s2, [r0, #0x1B0]`：随机体型倍率 |
| `BE5E4` | `EE200A01` | `vmul.f32 s0, s0, s2`：返回 `param+0x1AC * param+0x1B0`（`main+0xA5E74` 每帧据此更新 `[actor+0x60..0x68]` 模型缩放） |
| `6FB24` | `E30B05F0` | `movw r0, #0xB5F0`：actor → `em_type` 偏移 |
| `6FB34` | `E7857000` | `str r7, [r5, r0]`：写入完整 `em_type` (`(variant << 8) | species`) 到 `actor+0xB5F0` |
| `6FB4C` | `E30B15F7` | `movw r1, #0xB5F7`：actor → 分类字节偏移（0 = 大型怪物） |
| `684C4` | `E30011B6` | `movw r1, #0x1B6`：param → `spawn_id (u16)` 偏移（`sEnemy::calcSizeScale` 用其匹配 Boss 槽） |
| `3A61B8` | `ED961A6C` | `vldr s2, [r6, #0x1B0]`：讨伐/捕获结算直接读取实时 `param+0x1B0` 换算 `(u32)((scale + 0.001f) * 100.0f)` 记入公会名片 |
| `3A8F1C` | `E30122D4` | `movw r2, #0x12D4`：`sQuest+0x12D4` 起 5 个 Boss 槽 `spawn_id` 表（步长 `0x10`，`main+0x3A8EF4`） |
| `3AA178` | `E59010A4` | `ldr r1, [r0, #0xA4]`：`sQuest+0xA4` 进行中任务内存 `QuestData*` 指针 |
| `3AA1C0`/`3AA1CC` | `E1D126BE`/`E5D12070` | 内存 `QuestData` 槽 0 的 `scale`（`+0x6E`）与 `scale_table`（`+0x70`），5 个 Boss 槽步长 `0x0E`（14 字节，`+0x64..+0xAA`） |
| `3ABD38` | `E1D700DC` | `ldrsb r0, [r7, #0xC]`：内存 `QuestData+0x0C` 的 `quest_type`（`4` = 连续狩猎） |
| `188AE38`/`18571E8` | — | `*sQuest`（`+0xD68` = 当前已接任务 ID）与 `*sMhResource` 全局指针槽（与 `quest-start-area` 一致） |
| `5CEBC`/`5CEC4` | `E3510009`/`E0820101` | 十个槽位、步长 4 |
| `1838BC0` | — | GOT 项，值为 manager 指针地址 `main+0x1851FE0` |

读取规则：检查 `[main+0x1851FE0]` 已映射且 4 字节对齐、槽位表 `[manager+0x1C, +0x44)` 已映射、每个 actor 整段 `[actor, actor+0xB5F8)` 已映射（单次 `svcQueryMemory` 同时覆盖 `0x1428`、`0xB5F0`、`0xB5F7`）、`[param+0x1B0, +0x1B8)` 可读写（单次检查同时覆盖 `0x1B0` 与 `0x1B6`）。换任务（manager 变化）或 actor 离开时记录作废不写回；游戏主动重写 `param+0x1B0`（如连续狩猎重生复用槽位）时同步刷新原生值后再按当前配置生效。
