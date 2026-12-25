# 招式名识别：精确上下文 + FNV 兜底双层架构

> 承接 [ARCHITECTURE.md](ARCHITECTURE.md) §6 的招式表。本文说明游戏如何从判定框记录构造
> `cAttackHit` 攻击对象、如何用精确上下文识别消除 FNV 键冲突并全覆盖远程/炮击/瓶爆/猎虫/猎猫，
> 以及 `data/move_names.tsv` / `data/exact_moves.tsv` / `plugin/src/moves.rs` 如何离线生成与维护。
> 生成器：`scripts/dmgtext_actions.py`、`scripts/dmgtext_moves.py`；
> 可编辑来源：`data/move_names.tsv`、`data/shell_specs.json`、`data/action_names_official.json`、`data/action_labels_override.json`。

## 0. 演进与解决的 4 个核心问题

原版插件（362 条 FNV 键）仅覆盖部分近战特色招式，普通攻击、远程子弹、铳枪炮击、弓箭、盾斧瓶爆、
猎虫和猎猫发射物均无名称。此前引入单表离线算键后，经反汇编 `main/memory.bin` 与全量数据审计，
又发现并彻底修复了 4 个底层问题：

1. **离线算键实机 Bug（`rec+0x25 == 1` 清零与 `rec+0x30 → hit+0x9C`）**：
   - `cAttackHit::setup`（`main+0x168A90..0x168A9C`）在 HDP 记录的 `rec+0x25 == 1` 时强制将
     `hit+0x6C` 清零为 `0`（影响 218 条近战记录，旧算法错算了其中 217 条真实运行时键）。
   - `cAttackHit::setup`（`main+0x168A2C..0x168A30`）写入 `hit+0x9C` 的是 `rec+0x30`
     （`HunterArtGen`），而非 `rec+0x04`（`MotionValue`，后者写进 `hit+0x38`）。
   - 修复后将原版 362 条特色键无损重映射为 361 个唯一真实运行时键，并补全 840+ 条 HDP 与 HDS 兜底键。
2. **中文化 100% 补齐与术语统一**：
   - 补齐 `data/move_names.tsv` 与 `data/exact_moves.tsv` 全部缺失中文名（`zh` 空白数 `172 → 0`），
     补齐 `com`（9 条通用伤害动作）与 `airou_com`（12 条猎猫通用伤害动作），修正官方词典映射错误。
3. **远程武器 / 炮击 / 瓶爆 / 猎虫 / 猎猫 / 道具 / 攻城设施全覆盖（`rHitDataShell`）**：
   - 反汇编 `cAttackHit::setupShell`（`main+0x168E98`）完整还原 HDS 的 9 字段映射偏移，并在
     `data/shell_specs.json` 中系统整理全部 **40 张活跃壳虚表（498 条记录）**，涵盖轻重弩全部子弹、
     铳枪炮击/龙击炮、弓箭/曲射/刚射、盾斧榴弹瓶与强属性瓶爆、操虫棍猎虫、狩猎笛/长枪壳、
     猎猫回旋镖/爆弹/支援行动、玩家道具以及弩炮/大炮/巨龙炮/击龙枪。
4. **从「9 字段 FNV 猜招」升级为「精确上下文识别 + FNV 兜底」**：
   - 利用已挂钩的 `PLAYER_HIT_APPLY (main+0x2B72D4)`、`SHELL_HIT_SETUP (main+0x4A2790)`、
     `PROWLER_HIT_APPLY (main+0x113729C)`，在判定框构建瞬间把 `(hit_ptr, seq)` 缓存为精确上下文
     `MoveCtx = (ctx_id, act_st, act_no)`，彻底消除近战同键冲突、抗片手剑破部位油（`hit+0x98`
     动态改写）、按动作号 `act_no` 区分太刀共享记录（`we07:1:{7,26,27}` 后袈裟斩/侧袈裟斩），
     并 100% 精准识别所有远程/炮击/瓶爆/猎虫/猎猫壳记录。

## 1. 离线 FNV-1a 64 键的真实游戏映射

插件兜底查表用命中对象 `cAttackHit` 的 9 个字段（共 20 字节，按表顺序拼接）计算 **FNV-1a 64**
（初值 `0xCBF29CE484222325`，质数 `0x100000001B3`）。经 `memory.bin` 反汇编证实，近战 HDP
（`cAttackHit::setup`，`main+0x168960`）与远程/壳 HDS（`cAttackHit::setupShell`，`main+0x168E98`）
写入这 9 个字段的源偏移与规则如下（指令字均在 `tests/test_dmgtext_game.py` 逐条复核）：

| `cAttackHit` 目标偏移 | 宽度 | 近战 HDP（56 B，`setup`） | 远程/壳 HDS（56 B，`setupShell`） | 说明 |
| --- | ---: | --- | --- | --- |
| `hit+0x6C` | `u8` | `rec+0x25`（若 `== 1` 强制写 `0`） | `rec+0x20`（若 `== 1` 强制写 `0`） | `+0x168A90..9C` / `+0x169004..10` |
| `hit+0x57` | `u8` | `rec+0x26` | `rec+0x21` | `WeaponGaugeGen` |
| `hit+0x9C` | `u16` | `rec+0x30` | `rec+0x26` | `HunterArtGen`（**不是** `rec+0x04` `MotionValue`） |
| `hit+0xA6` | `u16` | `rec+0x34` | `rec+0x2E` | `AlchemyGauge` |
| `hit+0xA8` | `u16` | `rec+0x36` | `rec+0x30` | `ValorGauge` |
| `hit+0x40` | `u16` | `rec+0x0C`（低 2 字节） | `rec+0x0C`（低 2 字节） | `DamageType` / subflags |
| `hit+0x52` | `u16` | `rec+0x10` | `rec+0x1A` | 武器/壳特征值 |
| `hit+0x94` | `u32` | `rec+0x28`（`f32`） | 固定 `1.0f`（`0x3F800000`） | `AilmentMod`（`setupShell` `+0x168F08` 固定写 `1.0f`） |
| `hit+0x98` | `u32` | `rec+0x2C`（`f32`） | `rec+0x28`（`f32`） | `StaggerMod`（片手刃药会在 `+0x116E328` 改写） |

## 2. 精确上下文识别（`CTX_CACHE` + `EXACT_MOVES` + `ACT_OVERRIDES`）

### 上下文编码（`ctx_id: u32`）

| 位段 | 近战 / 通用 / 猎猫（`kind = 1`） | 远程 / 炮击 / 瓶爆 / 猎虫 / 猎猫壳（`kind = 2`） |
| --- | --- | --- |
| `[31:24]` | `0x01`（`CTX_KIND_MELEE`） | `0x02`（`CTX_KIND_SHELL`） |
| `[23:16]` | 武器 ID（`we00..we15` 对应 `0..15`；`com = 0xFE`，`airou_com = 0xFF`） | 壳表 ID（`0..39`，对应 `data/shell_specs.json` 与 `game::SHELL_VTABLES`） |
| `[15:12]` | `table_kind`（`0` = 通用表，`1` = 武器表） | `sub_idx`（低 4 位） |
| `[11:0]` | `hit_idx`（HDP 记录下标） | `hit_idx`（HDS 记录下标） |

### 运行时捕获与查表流程

1. **判定框构建时记录（游戏线程，零锁零浮点）**：
   - `PLAYER_HIT_APPLY`：读玩家虚表 → 武器 ID、`table_kind`、`hit_idx`、动作状态 `(act_st, act_no)`，
     并在 `original` 返回后读最终 `hit+0x34 (seq)`，写入 128 槽 2 路组相联无锁原子表 `CTX_CACHE`（2 KB `.bss`，仅 `AtomicU32`）。
   - `PROWLER_HIT_APPLY`：将本机猎猫记为 `we15`（`weapon_id = 15, table_kind = 1, hit_idx`）。
   - `SHELL_HIT_SETUP`：仅需 1 次虚表读即可把未知怪物壳直接跳过；对 40 张已知玩家/猎猫/攻城壳虚表，在
     `original` 返回后读取最终 `hit+0x34 (seq)`（自动兼容 `s2` 覆写 `seq` 的重弩狩技等），写入 `CTX_CACHE`。
2. **命中时查名优先级（绘制线程，`plugin/src/names.rs`）**：
   1. `user_names.tsv` 的精确上下文 `ctx:XXXXXXXX` 覆写（最高优先）
   2. `user_names.tsv` 的 16 位 `key` 精确覆写
   3. `move_names.tsv` 中被用户手动修改或新增的行（与内置 `MOVES` 完全一致的随包默认行**不会**遮盖内置精确识别）
   4. 内置精确表：`ACT_OVERRIDES`（太刀 `we07:1:{7,26,27}` 按 `act_st == 6` 与 `act_no` 细分后袈裟斩 / 侧袈裟斩）→ `EXACT_MOVES`（1,381 条按 `ctx_id` 二分查找）
   5. 内置 FNV 兜底表：`MOVES`（904 条按 `key` 二分查找，无上下文命中时兜底）
   6. 若上述结果被 `user_names.tsv` 的 `@原名 = 新名字` 命中，再应用批量改名。

## 3. 表规模与数据覆盖

| 数据文件 | 条目数 | 缺失中文数 | 说明 |
| --- | ---: | ---: | --- |
| `data/exact_moves.tsv` | **1,381** | **0** | 883 条 HDP 近战/狩技/通用/猎猫 + 498 条 HDS 远程/炮击/瓶爆/猎虫/猎猫/道具/攻城壳（40 张壳虚表），逐记录 100% 精确消歧 |
| `data/move_names.tsv` | **904** | **0** | 440 条 `signature` + 464 条 `plain` 唯一 FNV-1a 64 兜底键（含 HDP 与 HDS） |
| `data/action_catalog.tsv` | **1,026** | **0**（可命名 931 条） | 全部 HDP 记录（593 普通 / 187 风格 / 246 狩技），按武器 → 普通 → 风格 → 狩技排序 |
| `plugin/src/moves.rs` | 生成物 | **0** | `MOVES[904]` + 去重字符串池 `EXACT_NAMES` + `EXACT_MOVES[1381]` + `ACT_OVERRIDES[18]`，编译期 `const _` 校验严格升序与索引边界 |

仅看 FNV 兜底单表（无精确上下文时）：1,026 条 HDP 记录中 931 条可命名（483 特色 + 448 普通，覆盖 315 个普通攻击键），普通攻击 81%（361/448）精确一致、83%（374/448）匹配基础招式，整体 91%（844/931）精确一致、92%（857/931）匹配基础招式。启用精确上下文后，全部 1,381 条 HDP + HDS 均按 `(来源, 武器/壳 ID, 表/子槽, 记录下标)` 100% 精确识别，且对片手剑刃药修改 `hit+0x98` 免疫。

### 狩技名与官方术语

- 狩技名直接取自游戏 `resources/assets/table/hunterArtsData.rHunterArtsData`（178 条有效记录：10 通用 + 14 武器 × 12）与中英文 `hunterArtsData_*.gmd`，通过 `python scripts/dmgtext_actions.py apply-arts` 同步官方基名。
- 武器招式术语与猎猫支援行动名优先取自游戏 `HN_WeaponControlsMsg_chS`、`spt_act_base_chS` 与 `data/action_names_official.json`，无官方中文的动作统一补齐简中译名并确保全量被 `dmgtext-name.ttf` 覆盖。

## 4. 维护命令

```powershell
$py = "D:\Software\miniconda\envs\mh\python.exe"
& $py scripts/dmgtext_actions.py table            # 增量补新键/空单元格（加 --rebuild 全量重算）
& $py scripts/dmgtext_actions.py table --check
& $py scripts/dmgtext_actions.py exact            # 重建 data/exact_moves.tsv（883 HDP + 498 HDS）
& $py scripts/dmgtext_actions.py exact --check
& $py scripts/dmgtext_actions.py catalog --weapons
& $py scripts/dmgtext_actions.py catalog --check
& $py scripts/dmgtext_actions.py apply-arts --check
& $py scripts/dmgtext_actions.py quality
& $py scripts/dmgtext_moves.py                    # 生成 plugin/src/moves.rs + release move_names.tsv + MOVE-NAMES.md
& $py scripts/dmgtext_moves.py --check
& $py scripts/dmgtext_audit.py                    # 更新 data/action_collisions.tsv
& $py scripts/dmgtext_font.py --check             # 校验 dmgtext-name.ttf 覆盖 move_names.tsv + exact_moves.tsv 全部字符
```

- **日常改文本**：修改 `data/move_names.tsv` / `data/exact_moves.tsv`（或 `data/shell_specs.json` + 重跑 `exact`），再运行 `scripts/dmgtext_moves.py`；无需手改 `plugin/src/moves.rs`。
- **诊断日志与调试面板**：开启 `Diagnostic log` 或 `On-screen debug (whiff / hit)` 后，每次空挥/空射/命中都会同时输出 `ctx=XXXXXXXX` 与 `key=XXXXXXXXXXXXXXXX`，可直接复制到 `user_names.tsv` 使用 `ctx:XXXXXXXX = 新名`、`KEY = 新名` 或 `@原名 = 新名` 覆写。

## 5. 复现与验证

```powershell
$py = "D:\Software\miniconda\envs\mh\python.exe"
& $py scripts/dmgtext_moves.py --check
& $py tests/test_dmgtext_actions.py -v
& $py -m unittest tests.test_dmgtext_plugin.ExactContext -v
```

`test_dmgtext_actions.py` 校验 `rec+0x25 == 1`、`rec+0x30 → hit+0x9C`、`setupShell` 映射、双表零空中文及生成物一致性；
`test_dmgtext_plugin.ExactContext` 在 Unicorn ARM32 模拟器中端到端验证近战碰撞消歧、随包 `move_names.tsv` 共存不遮盖、`ctx:` 覆写、片手刃药字段改写、太刀 `act_no` 区分、通用表 `com`/`airou_com`、8 类远程/炮击/瓶爆/猎虫/猎猫壳（含 `s2` 覆写 `seq` 与零 MV 强属性瓶）、`@原名` 批量改名与零浮点指令约束。实际游戏运行与实机渲染**尚未在实机/模拟器中验证**。
