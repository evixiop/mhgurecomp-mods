# Toadversary Training（机关蛙训练场）

适用版本：**MHGU 1.4.0**（Title ID `0100770008DD8000` / Build ID `FB08F1D20FD1204F`）与 **Forge 2.0.0**（标准跨平台 Forge 插件，同时支持 Switch 实机、Ryujinx + Forge 2.0.0 与 MHGURecomp）。

## 1. 功能说明与修复背景

原版预编译的 `arena_training.nro`（基于 Forge 1.5.0）存在两个导致“训练场看不到机关蛙”的问题：

1. **Hook 冲突导致插件静默退出**：原版在初始化时强校验并挂钩 `main+0x9D6F8`（`PART_DAMAGE`），且强校验 `main+0xB0870`（`FN_EN_SPEED`）入口字。只要同时安装了 `Custom-Damage-Text`（挂钩 `0x9D6F8`）或 `Monster-Freeze`（挂钩 `0xB0870`），就会在日志报 `unavailable hook or unsupported game at +9d6f8` 并直接跳过全部 Hook，导致资源重定向失效、进入任务只看到普通赤甲兽。
2. **覆盖村 4★ 普通任务**：原版直接替换村 4★ 任务 `0000404`（《滚来滚去的赤甲兽》），不在「训练任务」分类内。

重构后的 **Toadversary Training**（Forge 2.0.0 完整源码版）彻底解决了上述问题：

- **独立训练任务入口（`0030109`）**：通过增量注入 `rQuestGroup` 与伴随预加载迷你包 `arc/forge/toadversary_vq.arc`，在 **村任务 → 训练任务 → 猎人训练** 末尾新增独立任务 **机关蛙训练场 / Toadversary Training（`0030109`）**：
  - 避开原版 `0030101..0030108` 的硬编码教学弹窗，也不像 `0030201..0030298` 那样锁定预设装备，可携带**任意自定义装备、狩猎风格、狩技与道具**自由练习。
  - **零修改任何原版 `.arc`**（不改动 `vq.arc`、不覆盖村 4★ `q0000404.arc`），不破坏原版任务与存档位图（追加下标 `1509 < 2048`）。
  - 在 MHGURecomp 中配合内置 `[vqhub]` 同样可在集会所访问村任务/训练任务列表。
- **零冲突架构**：改用 `cEnemy::updateDamage`（`main+0x97DDC`）统计伤害并设置引擎原生不死位（`param+0x1A8 |= 1` + 最低血量保底），且对 `FN_EN_SPEED`（`0x0B0870`）与 `FN_SET_RAGE_STATE`（`0x0BCE6C`）均放行其他插件入口跳转并改验函数体稳定指令字，与 `Custom-Damage-Text`、`Monster-Freeze`、`Monster-Move-Control`、`Display-Monster-HP`、`All-Rotating-Quests`、`Favorite-Quests`、`Hyper-Parts` 无论加载顺序如何均完全兼容。
- **全面可配置的训练靶功能与双语界面**：提供中英双语 Forge 2.0.0 菜单（自动攻击开关、综合/践踏/水球模式、攻击间隔 `1000..8000 ms`、**不怒 / 怒状态切换**、**默认启用的 5 部位 8 项自定义肉质与 3 套内置预设**、**5 部位独立狞猛部位开关 + 原生黑红狞猛雾气特效**、**5 部位受击框 X/Y/Z/半径位置微调 + 实时 3D 受击框预览 + 默认“低头可打”预设**、右上角伤害与命中部位浮窗开关/缩放、清空统计、恢复默认）及 `savedata:/toadversary_training.ini` 自动持久化。

## 2. 安装与使用

### 安装

将 `release/Toadversary-Training/`（或 `dist/release/Toadversary-Training.7z` 解压出的 `Toadversary-Training/` 目录）放入模组目录：

- **MHGURecomp**：`../Windows-MHGURecomp/mods/Toadversary-Training/`（或运行 `& $py scripts/mod.py install toadversary-training`）
- **Ryujinx + Forge 2.0.0**：游戏模组目录 `mods/contents/0100770008DD8000/Toadversary-Training/`
- **Switch 实机（Atmosphère + Forge 2.0.0）**：将 `romfs/` 内容合并到 `/atmosphere/contents/0100770008DD8000/romfs/`

> [!NOTE]
> 请确保删除旧版 `arena_training.nro` 或旧 `toadversary-training` 目录，避免重复加载冲突。

### 进图入口

1. 前往村任务柜台（或开启 `[vqhub]` 的集会所柜台）。
2. 选择 **训练任务 → 猎人训练 → 机关蛙训练场（`Toadversary Training`）**。
3. 进入斗技场即可看到固定站位的机关蛙，攻击它时右上角实时显示 `上次伤害 / 总计 / 命中`。练习结束后在菜单选择 **放弃任务** 返回。

## 3. Forge 菜单与配置文件

打开 Forge 2.0.0 菜单 → `Toadversary Training`：

- **顶部快捷栏**：`伤害浮窗`（`Damage HUD`）、`中文菜单`（`Chinese menu`）
- **训练行为**（默认展开）：
  - `头部姿态`（`Head pose`）：`低头固定（不动）`（`Low (fixed)`，**默认启用**）/ `默认抬头（可动）`（`Upright (active)`）。低头固定模式下，机关蛙始终零混合定格在 `Motion 0x2F` 头部最低点（第 `49.0` 帧，`speed = 0`，固定站位与朝向，不触发起身/转向/自动攻击，200% 实机头部骨骼中心落于 `Y≈182, Z≈573`，下沿 `Y≈57`），3D 头部模型与原生受击框 1:1 完全一致，任意近战武器皆可直接打头。
  - `自动攻击`（`Auto attacks`，仅在「默认抬头（可动）」模式下显示）：关闭时机关蛙抬头静止，开启时按所选模式与间隔主动出招。
  - `攻击模式`（`Attack pattern`）：`综合`（近身践踏 + 远距水球）/ `践踏` / `水球`。
  - `攻击间隔`（`Attack interval`）：`1000 ms` ~ `8000 ms`（默认 `3600 ms`，对应原版 108 帧 @ 30fps）。
  - `怒气状态`（`Rage state`）：`不怒`（`Normal`，默认）/ `怒`（`Enraged`）。切换后立即经引擎原生 `uEnemy::setRageState`（`main+0x0BCE6C`）更新怒气状态并锁定计时器，低头固定打桩与自动攻击模式均可稳定测试「挑战者」技能与怒气倍率。
- **部位肉质**（`Part Hitzones`，默认折叠）：
  - `自定义部位肉质`（`Custom part hitzones`，**默认启用**）：实时改写机关蛙的 `param + 0x418 + part*4` 肉质指针（不修改原版 `rEnemyDtTune` 资产内存，关闭即恢复原版指针），下一击立即生效，且同时被游戏物理/属性伤害、弱点特效（`>= 45`）、斩味弹刀以及 `Custom-Damage-Text` 弱点变色原生读取。
  - **一键预设**（当前完全匹配的预设以蓝底高亮）：`原版默认`、`崛起木桩`（头 100/100/80、腹 60/60/50、壳 20/20/15，全属性友好）、`弱特临界`（全物理 45 / 全属性 25）。
  - **部位选择与微调**：支持机关蛙全部 5 个实战受击部位（`头部`、`腹部`、`背壳`、`前肢`、`后肢`），每个部位独立可调 8 项肉质（`斩击`、`打击`、`弹击`、`火属性`、`水属性`、`雷属性`、`冰属性`、`龙属性`，`0..100`，支持手柄十字键 `±1` 精确微调），并提供 `同步到全部部位` 与 `重置本部位` 快捷按钮（气绝/减气字节自动保留原版设定）。
- **狞猛部位**（`Hyper Parts`，默认折叠）：
  - 支持对 `头部 / 腹部 / 背壳 / 前肢 / 后肢` 5 个实战部位各自独立勾选狞猛状态，并提供 `全部开启` / `全部关闭` 快捷按钮。
  - **视觉特效**：通过约 12.5 KB 的伴随资源包 `arc/forge/toadversary_fx.arc`（`effect\cm\cm202_100` + `toadversary_hyper` PEL）在勾选部位上原生生成 MHGU 狞猛**黑红雾气特效**（前肢/后肢左右对称双发），取消勾选即时消散，且随「部位位置」偏移自动跟随移动。
  - **蓄槽倍率**：命中勾选的狞猛部位时原生触发 MHGU 狞猛蓄槽规则：狩技槽（近战 `1.5×` / 远程 `1.05×`）与猎猫支援槽（`1.5×`）倍率加成，并自动初始化 `sHit+0x2850` 触发原生蓄槽闪光特效。
- **部位位置**（`Part Positions`，默认折叠）：
  - 默认关闭 `自定义受击框偏移`，令全部 5 个部位受击框与 3D 模型 1:1 对齐（配合默认「低头最低点」姿态可直接命中 3D 头部）；如需单独微调某部位受击框，勾选 `自定义受击框偏移` 后可按部位调整 `左右 X / 上下 Y / 前后 Z`（`-350..350`）与 `判定半径`（`-60..150`，十字键 `±1` 微调），并内置 `原版归零` / `抬头低框` 两套一键预设。
  - **实时 3D 受击框预览**：展开「部位位置」面板时自动在画面背景层投影绘制 `sHit` 引擎实际使用的 3D 球/胶囊受击框，也可勾选 **`常驻显示 3D 受击框`** 全程观察命中范围；同时伤害浮窗与统计栏会实时标注每击的 **`[命中部位]`**。
- **伤害统计与浮窗**（默认折叠）：实时显示 `上次伤害 [命中部位] / 累计伤害 / 命中次数`、`清空统计`按钮、以及 `浮窗缩放`（`50%` ~ `200%`）。
- **底部维护栏**：`恢复默认`（带红色内联二次确认，重置全部行为、怒气、肉质、狞猛部位、部位位置与浮窗设定）与存档路径提示。

设置自动保存至 `savedata:/toadversary_training.ini`（`[general]` 节）：

| 键 | 默认值 | 说明 |
| --- | --- | --- |
| `auto_attacks` | `1` | `1` 开启自动攻击，`0` 静止打桩 |
| `attack_mode` | `0` | `0` = 综合，`1` = 践踏，`2` = 水球 |
| `cooldown_ms` | `3600` | 攻击间隔（毫秒，`1000..8000`） |
| `show_hud` | `1` | `1` 显示右上角伤害浮窗，`0` 隐藏 |
| `hud_scale` | `100` | 浮窗缩放百分比（`50..200`） |
| `language` | `1` | `1` = 中文菜单，`0` = English |
| `rage_state` | `0` | `0` = 不怒，`1` = 怒 |
| `head_down` | `1` | `1` = 低头固定不动（定格 `Motion 0x2F` 第 `49.0` 帧，暂停自动攻击），`0` = 默认抬头可动 |
| `hyper_mask` | `0` | 狞猛部位 5-bit 掩码（`bit 0..4` 依次对应头/腹/壳/前肢/后肢，`0..31`） |
| `custom_part_pos` | `0` | `1` 启用自定义受击框偏移，`0` 保持受击框与 3D 骨骼 1:1 对齐 |
| `show_hurtboxes` | `0` | `1` 常驻显示 3D 部位受击框叠加层，`0` 仅在展开「部位位置」面板时自动预览 |
| `custom_hitzones` | `1` | `1` 启用自定义部位肉质（默认开启），`0` 使用原版肉质 |
| `p0_cut` .. `p4_dragon` | 见下表 | 5 个部位（`p0` 头部、`p1` 腹部、`p2` 背壳、`p3` 前肢、`p4` 后肢）× 8 项肉质（`cut/imp/shot/fire/water/thunder/ice/dragon`，`0..100`） |
| `p0_dx` .. `p4_dr` | 全 `0` | 5 个部位 × 4 项受击框偏移（`dx/dy/dz` `-350..350`，`dr` `-60..150`，仅 `custom_part_pos=1` 生效） |

## 4. 逆向证据（MHGU 1.4.0，`main+0x偏移`）

所有地址均为相对 `forge::mem::text_addr()` 的 `main` 模块偏移，并在 `forge_onInit` 安装前逐字校验前两条指令（对应离线测试见 [test_toadversary_training.py](tests/test_toadversary_training.py)）：

### 9 个零冲突 Hook 点

| 符号 / 用途 | `main+0x` 偏移 | 前两条指令字 | 说明 |
| --- | --- | --- | --- |
| `sResource::get` | `0xBCAD18` | `0xE92D4FF0`, `0xE24DD054` | 0030109 重定向 `arc\enemy\em062_00` → `arc\forge\arena_toadversary` 并捕获实机 `sResource*`；随 `*quest\vq` 同步预加载 `arc\forge\toadversary_vq` |
| 发现/咆哮威慑检查 | `0x07F0CC` | `0xE92D4FF0`, `0xE24DD00C` | 训练场内对机关蛙返回 `0` |
| 发现/追击警觉触发 | `0x0BCB9C` | `0xE92D4070`, `0xE1A05000` | 训练场内对机关蛙直接返回 `*(enemy+0x1428)` |
| 每帧战斗状态机更新 | `0x16B15C` | `0xE92D4FF0`, `0xE24DD00C` | 坐标/朝向锁定、自动攻击 AI、水球发射、怒气/受击框/肉质同步与回血 |
| `cEnemy::updateDamage` | `0x097DDC` | `0xE92D4FF0`, `0xE24DD004` | 采样 `[+0x488]` 部位伤害与 `[+0x5D66]` 直伤，置位不死标记并在扣血后瞬回满血（避开 `custom-damage-text` 的 `0x9D6F8`） |
| `rQuestGroup::load` | `0x39BB30` | `0xE92D41F0`, `0xE24DD018` | 定位含 `0030107` 的主任务表并安全追加 `0030109`（复制 `0030107` 的 3 字节标志） |
| `check_quest_unlocked` 包装层 | `0x3B2174` | `0xE92D4800`, `0xE24DD008` | 对 `quest_id == 30109` 返回 `1`（避开 `all-rotating-quests` 的 `0x54AF8C`） |
| 狞猛部位狩技槽倍率 | `0x0CA76C` | `0xE92D4830`, `0xE3A05000` | PIC ARM 跳板：命中机关蛙已勾选狞猛部位时置 `*out=1` 并以 hard-float `s0` 返回 `1.5f`/`1.05f`，否则零 VFP 直通原函数（避开 `hyper-parts` 的 `0xCA41C`） |
| 狞猛部位支援槽倍率 | `0x0CA810` | `0xE92D4830`, `0xE3A03000` | PIC ARM 跳板：命中机关蛙已勾选狞猛部位时置 `*out=1` 并以 hard-float `s0` 返回 `1.5f`，否则零 VFP 直通原函数 |

### 直接调用辅助函数与全局单例

| 项 | `main+0x` 偏移 | 校验指令字 / 备注 |
| --- | --- | --- |
| `QuestGroup` 分配 / 释放 / 构造 / 析构 | `0x37A5EC` / `0x37A628` / `0x37A654` / `0x37A684` | `0x39BB30` 原生使用的数组管理函数，头部 `[12, count]` |
| `FN_EN_SPEED(em, s0)` | `0x0B0870`（校验体部 `0x0B0890`） | `0xED800AE6`, `0xEEB00A48`；入口兼容 `monster-freeze` 挂钩（`0xE92D4070` 或 `0xE51FF004`），经 hard-float `asm!` 传入 `s0` |
| `FN_EN_MOTION(em, id, 0, s0..s2)` | `0x0AFDA4` | `0xE92D48F0`, `0xED2D8B06`；经 hard-float `asm!` 传入 `s0..s2 = 0.0` |
| `FN_EN_HITBOX` / `FN_EN_CANCEL_ACTION` | `0x07DC2C` / `0x07E084` | 践踏判定行 `0x23`（动作 `0x2D`）/ `0x24`（动作 `0x2E`）与动作取消 |
| `FN_SET_RAGE_STATE` / `EV_IS_ENRAGED` / `EV_CHALLENGER_RAGE` | `0x0BCE6C`（校验体部 `0x0BCE78`）/ `0x08172C` / `0x069538` | `0xE1A05004`, `0xE7B50000`；入口兼容 `monster-move-control` 挂钩（`0xE92D4830` 或 `0xE51FF004`），更新 `param+0x518/514/510` 同步触发挑战者 |
| `FN_GET_BODY_DATA` / `EV_HURTBOX_BUILD` | `0x0710B0` / `0x16AE14` | 读取活动 `rBodyData` 44 字节受击框数组（`+0x08` 组号、`+0x10` 半径、`+0x14` `p1`、`+0x20` `p2`），次帧即被 `0x16AE14` 写入 `sHit`（`param+0x500`，步长 `0x20`） |
| `FN_HYPER_GAUGE_VFX_INIT` | `0x17BE30` | 校验 `sHit+0x2834/0x2838` 非空后一次性初始化 `sHit+0x2850`，使 `0x17BDFC` 触发原生狞猛蓄槽闪光 |
| 狞猛黑红雾 PEL / `cEffect` 生命周期 | `0x06FF74` / `0x32A400` / `0x3268D8` / `0x326C78` / `0x887660` | 注册 `toadversary_hyper` PEL（Group 2 `eid 1300..1306`），经 `0x06FF74` 附着骨骼生成 `effect\cm\cm202_100`（`+0x1C1=0` 持久驻留），位置变更同步更新 `entry+0x20` 并节流重建 |
| `sCamera` 零 Hook 主视口矩阵 | `GLOBAL_CAMERA=0x2126504` / `MAIN_CAMERA_VTABLE=0x1730D0C` / `0xB8A550` / `0xB893C8` / `0xB8A7AC` | 扫描 `sCamera` 8 个视口槽（步长 `0x1B0`）定位主场景相机，直接读取 `vp+0xB0`（`view`）与 `vp+0xF0`（`proj`），与 `Custom-Damage-Text` 的相机 Hook 零重叠 |
| `FN_SHELL_{ALLOC,PREPARE,SPAWN,KILL}` | `0x3F94A8` / `0x48C388` / `0x48C4F0` / `0x4A247C` | 水球 `0x18D` 资源准备、口部骨骼发射、抛物线弹道 `vy` 校准与销毁 |
| 全局单例 | `sEffect=0x18509E8`, `sEnemy=0x1851FE0`, `sPlayer=0x1885B58`, `rEffectList DTI=0x1889FDC`, `sQuest=0x188AD90`, `sQuestMgr=0x188AE38`, `sShell=0x1892550`, `sCamera=0x2126504`, `sTime=0x2126764`, `sResource=0x2126A64`, `rArchive DTI=0x2124DF0` | 读写均经 `common/forge/mem.rs::mapped_integer` 校验 |
| `get_hitzone_ptr` 与五属性偏移 | `0x0BAB60`（`[param+0x418+part*4]`）；`0x176F44/8C/D4`, `0x17701C/60` | 全游戏 17 处肉质读取均走 `0x0BAB60`；10 字节布局经反汇编核实为 `[0]=斩, [1]=打, [2]=弹, [3]=火, [4]=水, [5]=冰, [6]=雷, [7]=龙, [8]=气绝, [9]=减气` |

### 机关蛙 5 个实战受击部位（核自 `em062_00_bodydata`、`em062_00.mod` 骨骼坐标与 `em062_00_dttune`）

| 部位编号 | 部位名 | 骨骼区域 | 默认肉质（斩/打/弹 \| 火/水/雷/冰/龙 \| 气绝） |
| --- | --- | --- | --- |
| `part 0` | 头部（Head） | 骨骼 208~210（`y=216, z=+72..+180`） | `55 / 50 / 45` \| `0 / 30 / 15 / 20 / 0` \| KO `100` |
| `part 1` | 腹部（Belly） | 骨骼 205/207/214（胸腹大球） | `45 / 45 / 35` \| `0 / 20 / 10 / 15 / 0` \| KO `0` |
| `part 2` | 背壳（Shell） | 骨骼 205 后背 3 根竖胶囊（`z=-88..-135`） | `38 / 30 / 30` \| `0 / 10 / 5 / 5 / 0` \| KO `0` |
| `part 3` | 前肢（Forelegs） | 骨骼 217/218 左右上臂（`x=±45..±142, y=173`） | `30 / 30 / 25` \| `0 / 15 / 10 / 10 / 0` \| KO `0` |
| `part 4` | 后肢（Hind Legs） | 骨骼 221/222/225/226 左右下肢脚掌（`y=24..64`） | `36 / 36 / 20` \| `0 / 10 / 5 / 10 / 0` \| KO `0` |

## 5. 构建与离线验证

```powershell
$py = "D:\Software\miniconda\envs\mh\python.exe"
& $py -B mods/toadversary-training/scripts/build_quest_assets.py   # 重新生成 q0030109.arc / toadversary_vq.arc 与松散文件
& $py -B mods/toadversary-training/scripts/build_menu_font.py      # 裁出 TrueType (glyf) 中文菜单字体子集
& $py scripts/mod.py build toadversary-training                    # 编译 NRO、同步 release/ 并打包 dist/dev + dist/release
& $py mods/toadversary-training/tests/test_toadversary_training.py -v
& $py common/tests/test_forge_build.py -v
& $py scripts/mod.py install toadversary-training                  # 安装到 ../Windows-MHGURecomp/mods/Toadversary-Training/
```

### 验证范围说明

- **已通过离线验证**：MHGU 1.4.0 `memory.bin` 全量 43 组指令字证据（9 个 Hook + 34 个辅助函数/布局证据，含 `FN_EN_SPEED`、`FN_SET_RAGE_STATE` 入口兼容校验与 `sResource=0x2126A64` / `rEffectList DTI=0x1889FDC`）、`DEFAULT_ROWS` 与 `em062_00_dttune` 逐字节核对、`em062_00_bodydata` 15 条有效受击框与 `em062_00_0` LMT `0x2F` 最低点帧 `49.0` 轨迹核对、`q0030109.arc`/`toadversary_vq.arc`/`toadversary_fx.arc`（`cm202_100` 全部传递依赖按拓扑顺序 + `toadversary_hyper` PEL v15 7 条目）/7 语 GMD 完整性与可复现校验、TrueType `glyf` 中文字体覆盖、Forge 2.0.0 加载器符号核对（0 缺失、0 Recomp 专属强导入）、NRO 镜像体积（~140 KB，远低于 5 MB 阈值）、8 个纯整数 Hook/判定函数零 VFP/NEON 指令与 2 个 hard-float 跳板指令核查、与仓库内其他插件（含 `monster-move-control`、`custom-damage-text`、`hyper-parts`）0 Hook 重叠。
- **实机 / 模拟器验证范围**：
  - `Monster-Move-Control` 同装任意加载顺序、基础训练任务 `0030109` 注册与 `rBodyData` 快照已在 MHGURecomp 实测通过且本插件 `log.txt` 零 `[forge] [WARN]`。
  - 本次修正的 **`sResource` 真单例（`0x2126A64`）+ `toadversary_fx.arc` 延后载入/退场释放触发原生狞猛黑红雾特效** 与 **「低头固定（不动）」姿态（定格 `Motion 0x2F` 第 `49.0` 帧、锁死 `prev/cur` 帧与朝向且不触发起身攻击）** 尚未进游戏实测（未实机验证），进图后可验证机关蛙是否静止停在低头最低点、模型与受击框是否 1:1 一致、近战能否直接打到 `[头部]`、开启狞猛部位后是否出现黑红雾气及 `log.txt` 日志。
