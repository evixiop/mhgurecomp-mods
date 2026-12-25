# 游戏侧偏移的证据

`plugin/src/game.rs` 是插件里唯一写游戏偏移的文件；本文给出每一项的静态证据。全部偏移只对
MHGU 1.4.0 国际版成立（main Build ID `FB08F1D20FD1204F`，AArch32）。

- 地址写法：`main+X` = main 模块相对偏移 = `extracted/mhgu_1.4.0/nso/main/memory.bin` 的文件偏移。
- 复核：`python tests/test_dmgtext_game.py -v`。没有解包数据时 `MainImage` 整组跳过，
  `Constants`（game.rs 与模拟器常量一致）照常运行。
- 下表的指令字都在测试的 `EVIDENCE` 表里逐条比对；“未实机验证”的结论见文末，测试只能证明
  静态证据成立。

## 被 hook 的函数

| 常量 | 入口 | 入口指令字 | 证据 |
| --- | --- | --- | --- |
| `HIT_DISPATCH` | `main+0x170968` | `E92D41F0` `push {r4-r8, lr}` | 唯一调用者 `main+0x16C938` `EB00100A`(`bl`)。帧 = 6 个寄存器 + `sub sp, #0x10` = 0x28；`+0x170988` `ldr r1, [sp, #0x30]`、`+0x170AB4` `ldr r0, [sp, #0x34]` → 共 4 个栈参数 |
| `AFFINITY` | `main+0x17885C` | `E92D41F0` `push {r4-r8, lr}` | 会心与弱点特效判定 `(ctx, hit, target, zone_info, attacker, &out_crit_mult)`。3 个调用者（猎人 `+0x1770B4`、猎猫/随从 `+0x173F04` / `+0x175088`），均在 `PART_DAMAGE` 之前执行；帧 = 6 个寄存器 + `vpush {d8}` = `0x20`，`+0x178878` `ldr r8, [sp, #0x20]` = 第 5 个参数 `attacker`。旧版误 hook 仅处理远程弹肉质的 `main+0x178660`，导致近战/猎虫/猎猫攻击永远不触发弱点判定 |
| `PART_DAMAGE` | `main+0x9D6F8` | `E92D4BF0` | 5 个调用者（`+0x171B70`、`+0x1733B8`、`+0x174208`、`+0x175300`、`+0x17777C`） |
| `VIEW_RENDER` | `main+0xB8909C` | `E92D4BF0` | 3 个调用者；内部调用 `CAMERA_SUBMIT`，见 §相机 |
| `CAMERA_SUBMIT` | `main+0x885844` | `E92D4FF0` `push {r4-fp, lr}` | 29 个调用者。`+0x885864` `vmov.f32 s16, s0`：第 5 个参数是 `s0` 里的浮点数，所以 detour 不能碰 VFP |
| `PLAYER_HIT_APPLY` | `main+0x2B72D4` | `E92D4FF0` `push {r4-fp, lr}` | 猎人近战、近战狩技及 `uShellPl*` 狩技壳统一判定入口 `(player, owner, shot_owner, owner_kind, hit, table_kind, hit_idx, flags)`，空挥/空放狩技均调用。10 个调用者（`+0x2B7210`、`+0x2B72A4`、`+0x2B7588`（17 处 `0x2B7520` 狩技壳封装）、`+0x2B7FAC`、`+0x2B82D0`、`+0x2B844C`、`+0x2B8544`、`+0x2B85C0`、`+0x2B886C`、`+0x2B8A58`）；帧 = 9 个寄存器 + `sub sp, #0x14` = `0x38`，`+0x2B7348`/`+0x2B72E0`/`+0x2B72E8`/`+0x2B7350` 读 `[sp+0x38..0x44]`（4 个栈参数，无浮点参数）。内部调 `main+0x168960`（`+0x2B737C`），随后补写 `hit+0x6E`（`shot_kind=0`）与 `hit+0x70`（`shot_owner=player`），并执行 `0x2B76CC` → 武器虚表 `+0x7C4`（含片手 `0x116E328` 改写 `hit+0x98`）。旧版 hook 底层 `0x168960` 时，`0x2B7520` 狩技壳返回当下 `hit+0x70` 仍是壳对象且 `owner_kind == 2`，导致全部 `0x2B7520` 狩技空放被过滤、片手 `hit+0x98` 哈希滞后，且 `0x168960+8` 含 PC 相对加载 |
| `SHELL_HIT_SETUP` | `main+0x4A2790` | `E92D4FF0` `push {r4-fp, lr}` | 弹道/炮击/弓箭/瓶爆/狩技壳攻击判定构建 `(shell, slot_idx, hit_idx, sub_idx, +3 栈参数)`，空射/空放也会调用。2 个直接调用者（`main+0x43B550`、`main+0x44C298`）及 83 张 `uShell` 虚表 `+0x140`（无子类覆写）；帧 = 9 个寄存器 + `sub sp, #0x14` = `0x38`，`+0x4A284C` `ldr sb, [sp, #0x40]` → 3 个栈参数，无浮点参数。内部调用 `main+0x168E98` 并在 `shell + 0x13A8 + slot_idx*0xB8` 写完 `shot_kind`（`+0x6E`）、`shot_owner`（`+0x70`）及全部 `KEY_FIELDS` |
| `PROWLER_HIT_APPLY` | `main+0x113729C` | `E92D4BF0` `push {r4-r9, fp, lr}` | 猎猫（`we15`）/随从近战与狩技判定构建 `(owner, hit, hit_idx, flags, s0)`，空挥/空放也会调用。24 个调用者；帧 = 8 个寄存器 + `sub sp, #0x20` = `0x40`，`+0x11372D8` `ldr r1, [sp, #0x40]` → 1 个栈参数，无浮点参数。内部以 `owner_kind = 3` 调 `main+0x168960`（`+0x1137300`），并写 `hit+0x6E = 3`、`hit+0x70 = owner`；插件仅记录处于本机玩家槽位的猎猫，忽略 NPC 随从 |
| `TYPE_DAMAGE` | `main+0x9D8B4` | `E92D4FF0` `push {r4-fp, lr}` | 按伤害类型累计部位物理/属性/异常值 `(target, part, dmg_type, phys, elem, mode)`。全部 5 条命中路径在 `PART_DAMAGE` 后、`HIT_DISPATCH` 返回前调用 `target->vtable[+0x40C]`（93 个怪物虚表直接指向此函数；唯一覆写 `main+0x106FE08` 入口亦在 `+0x106FE30` `EBC0B69F` 无条件 `bl #0x9d8b4`）。`+0x9D8CC` `cmp r4, #7`、`+0x9D8D8` `movw r0, #0x1428`；`dmg_type` 0..4/10 为物理、5..9 依次为 **5 火 (`0x10`) / 6 水 (`0x20`) / 7 雷 (`0x40`) / 8 龙 (`0x80`) / 9 冰 (`0x200`)**（由 `main+0x159FF3C` 属性强化技能表、`main+0x2ACFB8` `+0x2AD0D8..+0x2AD108` 武器属性转 `hit+0x48` 位、`main+0x176C60` 龙气活性保留唯一位 `0x80`、`main+0x176F30..+0x17708C` 肉质表 `+3..+7` 对应火/水/冰/雷/龙，以及 5 条命中路径 `main+0x1778DC..+0x177AD4` 等交叉验证）。插件 detour 不做额外内存查询，仅将 `(phys_raw, elem_raw, elem_kind)` 暂存进 `Pending` |
| `POISON_UPDATE` | `main+0xA2664` | `E92D48F0` `push {r4-r7, fp, lr}` | 怪物中毒计时与单跳毒伤更新 `(actor)`。唯一调用者 `main+0xC922C` `EBFF650C` (`bl`)。入口读取 `actor+0x1428`（`+0xA2674 movw r1, #0x1428`）并清零 `param+0x5D66`（`+0xA2680 movw r0, #0x5d66`）；跨过毒跳周期时将本跳毒伤 `u16` 写入 `param+0x5D66`（`+0xA26F8 movw r2, #0x5d66`、`+0xA26FC strh r1, [r0, r2]`），随后怪物扣血路径于 `+0x98AE4 movw r0, #0x5d66` 读取该值 |
| `BLAST_PROC` | `main+0xAAC54` | `E92D41F0` `push {r4-r8, lr}` | 怪物爆破积蓄满触发爆炸 `(actor)`。唯一调用者 `main+0x97F8C` `EB004B30` (`bl`)。读取 `actor+0x1428`（`+0xAAC78 movw r1, #0x1428`）及触发部位号 `param+0x5DB0`（`+0xAAC88 movw r8, #0x5db0`），将固定爆破伤害累加进 `param+0x488 + part*2`（`+0xAACA4 movw r2, #0x488`、`+0xAACB4 add r1, r5, r1, lsl #1`、`+0xAACC0 strh r0, [r1]`）。插件对比调用前后该槽差值得到本次真实爆破伤害 |

## 命中对象与肉质

| 常量 | 证据 |
| --- | --- |
| `HIT_OWNER_KIND = 0x10` | `main+0x169554` `ldrb r0, [r4, #0x10]`；`+0x169558` `cmp r0, #3; bhi` → 0..3 四路分支；`+0x168974` `strb r1, [r4, #0x10]` |
| `HIT_ACTIVE = 0x05`、`HIT_SEQ = 0x34`、`HIT_MV = 0x38` | 底层 `cAttackHit::setup`（`main+0x168960`，被 `PLAYER_HIT_APPLY` / `PROWLER_HIT_APPLY` 调用）：`+0x168984` `strb r6, [r4, #5]`、`+0x168994` `strh r0, [r4, #0x34]`（来自 `0x16B920` 递增序号）、`+0x1689BC` `strh r0, [r4, #0x38]`（来自 `rec+0x04` 动作值） |
| `cAttackHit::setup` 的 9 键字段与 `rec+0x25 == 1` 归零 | `main+0x168A20` `str r2, [r4, #0x94]`、`+0x168A28` `str r2, [r4, #0x98]`、`+0x168A2C` `ldrh r2, [r5, #0x30]` → `+0x168A30` `strh r2, [r4, #0x9c]`（`hit+0x9C` 来自 `rec+0x30` `HunterArtGen`，不是 `rec+0x04` `MotionValue`）、`+0x168A58` (`hit+0xA6`)、`+0x168A60` (`hit+0xA8`)、`+0x168A78` (`hit+0x57`)、`+0x168A8C` (`hit+0x6C`)；紧接着 `+0x168A90` `ldrb r3, [r5, #0x25]`、`+0x168A94` `cmp r3, #1`、`+0x168A98` `movweq r2, #0`、`+0x168A9C` `strb r2, [r4, #0x6c]`（HDP 记录 `rec+0x25 == 1` 时强制清零 `hit+0x6C`） |
| `cAttackHit::setupShell` 的 9 键字段（`main+0x168E98`） | `SHELL_HIT_SETUP` 在 `+0x4A2880 bl #0x168e98` 调用：`+0x168F24/28` (`rec+0x0C → hit+0x40`)、`+0x168F44/48` (`rec+0x1A → hit+0x52`)、`+0x168F08/5C` (`hit+0x94 = 0x3F800000` 即 `1.0f`)、`+0x168FAC/B0` (`rec+0x28 → hit+0x98`)、`+0x168FB4/B8` (`rec+0x26 → hit+0x9C`)、`+0x168FBC/C0` (`rec+0x2E → hit+0xA6`)、`+0x168FC4/C8` (`rec+0x30 → hit+0xA8`)、`+0x168FE4/E8` (`rec+0x21 → hit+0x57`)；`+0x169004..+0x169010` 复查 `rec+0x20 == 1` 时强制 `hit+0x6C = 0` |
| `SHELL_HIT_BASE = 0x13A8`、`HIT_STRIDE = 0xB8`、`SHELL_SETUP_PARAM = 0x136C`、`SHELL_SETUP_SH_IDX = 0x08`、`SHELL_VTABLES` | `SHELL_HIT_SETUP` `+0x4A2840` `mov r1, #0xb8`、`+0x4A2844` `movw r2, #0x13a8`、`+0x4A2914` `movw r1, #0x1416`（`0x13A8+0x6E`）、`+0x4A2934` `movw r1, #0x1418`（`0x13A8+0x70`）；`uShell` 变体号 `sh_idx` 读取自 `*(*(shell + 0x136C) + 0x08)`（`+0x4A1B50 movw r1, #0x136c`、`+0x4A3098 ldrb r1, [r1, #8]`），用于细分共用同一 `hit_idx` 的不同道具（如 `pl_com_004` `hit_idx=0` 的 `sh=0` 小桶爆弹 vs `sh=1` 打上桶爆弹，`pl_com_001` `hit_idx=0` 的 `sh=5` 火药岩 vs `sh=9` 大炮炮弹）；41 张玩家/猎猫/攻城壳虚表 address point（含 `uShellPlcom_009`，见 `data/shell_specs.json`）在 `vt+0x140` 全部指向 `SHELL_HIT_SETUP`（`0x4A2790`）或 `uShellOtomo` 封装（`0x44C26C` → `0x44C298 bl #0x4a2790`），且 `vt-8 == vt-4 == 0` |
| `PLAYER_ACT_ST = 0x2506`、`PLAYER_ACT_NO = 0x250A`、`PLAYER_WEAPON_VTABLES` | `uPlayer` 动作写入 `main+0x2830E4` `movw r0, #0x2506` / `+0x2830F0` `movw r0, #0x250a`；15 种 `uPlayerQuest00..15` 虚表 address point 与 `mods/mhwi-hud/docs/EVIDENCE.md` §3 一致 |
| `HIT_FLAGS = 0x30` | `main+0x1788D0` `ldr r0, [r4, #0x30]`：`HIT_FLAG_SHOT = 1<<0`（`+0x1788D4 tst r0, #1`）、`HIT_FLAG_MELEE = 1<<5`（`+0x1788DC tst r0, #0x20`）、`HIT_FLAG_SPECIAL_MELEE = 1<<15`（`+0x176DEC tst r0, #0x8000`）、`HIT_FLAG_KINSECT = 1<<16`（`+0x176DE4 tst r0, #0x10000`） |
| `HIT_SUBFLAGS = 0x40` | 猎虫肉质函数 `main+0x1784D8` 里 `+0x178528` `ands r0, r4, #2`（`r4 = [hit + 0x40]`）：bit1 区分斩/打 |
| `HIT_AFFINITY = 0x54` | `AFFINITY` 里 `+0x178894` 与 `+0x178AF0` 各一条 `strb r0, [r4, #0x54]`（0 无 / 1 负会心 / 2 会心） |
| `ZONE_INFO_PART = 0x06` | `AFFINITY` `+0x178874` `ldrb r1, [r3, #6]` 读命中部位号，随后 `+0x178884` `bl #0xbab60` |
| `ENEMY_FAST_PARTS = 8`、`ENEMY_HZ_TABLE = 0x1428`、`ENEMY_HZ_PTRS = 0x418` | 肉质查询 `main+0x0BAB60`：`+0x0BAB60` `cmp r1, #8`；`< 8` 快路径读取 `*(*(target + 0x1428) + 0x418 + part*4)`（`+0x0BAB74 movw r2, #0x1428`、`+0x0BAB80 ldr r0, [r0, #0x418]`）；表项前 3 字节为 `[斩, 打, 弹]`（`+0x1788F4`、`+0x1788F0`、`+0x178924`）。插件在 detour 内只走 `< 8` 快路径、不调虚函数，确保绝不触碰 VFP |
| `ENEMY_FORM = 0xB5F0`、`ENEMY_FORM_SPAN = 0xB5F8` | `uEnemy` 初始化函数 `main+0x6FB18(actor, em_id, ...)`：`+0x6FB24 movw r0, #0xb5f0`、`+0x6FB34 str r7, [r5, r0]` 把 `u32` 打包怪物 ID 写入 `actor+0xB5F0`；`+0x6FB3C strb r7, [r5, r0]` 写 `actor+0xB5F4`(species)，`+0x6FB40 ubfx r0, r7, #8, #4` 抽 variant 写入 `+0xB5F5`，`+0x6FB48 ubfx r0, r7, #0xc, #1` 抽分类位写入 `+0xB5F7`。低 16 位 = `(variant << 8) | species`（如 `em065_00 = 0x0041`），与 `mods/monster-move-control/docs/REVERSE.md` §2 一致；`ENEMY_FORM_SPAN` 覆盖 `+0xB5F0..+0xB5F7` |
| `ENEMY_POS = 0x40`、`ENEMY_PARAM_PART_DMG = 0x488`、`ENEMY_PARAM_POISON_DMG = 0x5D66`、`ENEMY_PARAM_BLAST_PART = 0x5DB0` | 怪物世界坐标 `actor+0x40`（`[f32; 3]`，供毒/爆破飘字定位）；`param+0x488`（`u16[8]` 部位待结算伤害，`+0xAACA4`）、`param+0x5D66`（`u16` 中毒单跳伤害，`+0xA2680`/`+0xA26F8`/`+0x98AE4`）、`param+0x5DB0`（`u8` 爆破部位号，`+0xAAC88`） |
| `ENEMY_PARAM_HP = 0x370`、`ENEMY_PARAM_MAX_HP = 0x374`、`ENEMY_PARAM_MIN_HP_RATIO = 0x380`、`ENEMY_PARAM_RAGE_STATE = 0x518`、`ENEMY_PARAM_STATUS_SPAN = 0x1AC` | `uEnemy::update` 扣血路径读取 `param+0x370` 当前 HP（`main+0x98BB0` `ldr r0, [r1, #0x370]`）与 `param+0x374` 最大 HP（`main+0x98BB4` `ldr r2, [r1, #0x374]`），每条扣血路径（毒 `+0x98B3C`、常规/部位 `+0x98C0C`、二次扣血 `+0x997E0`、`setHp` `+0x9A794`）均按 `param+0x380`（`f32`，未锁时为 `-1.0f`）统一执行 `floor = (i32)((f32)MaxHP * ratio)` 锁血下限钳制（老山龙 1 区 `+0xD787D0..+0xD787FC` 写 `0.50f`、进 2 区 `+0xD78834..+0xD78844` 解锁 `-1.0f`、击退任务 `+0x10A129C` 写 `0.25f`，阁螳螂/墟城阶段锁 `+0x10A7C64`/`+0x10AAEC8`/`+0x10B647C` 与骸龙击退 `+0x1068C20` 亦写同一字段），不可死锁血态（`+0x98C34..+0x98D64`）再将 HP 钳回 `1`；`uEnemy::isEnraged`（`main+0x8172C` `movw r1, #0x1428; ldr r0, [r0, r1]; ldrb r0, [r0, #0x518]; cmp r0, #1`）读取怒态字节（`0` 通常 / `1` 怒态 / `2` 疲劳，仅 `== 1` 为怒态），并由挑战者技能检查（`main+0x69518 bl #0x70824` 筛大型怪、`+0x69538 bl #0x8172c`）直接调用。插件在 `note_affinity_zone` 单次检查 `[param+0x370, param+0x51C)`（跨度 `0x1AC`）同时覆盖 HP、MaxHP、阶段锁血比例 `+0x380`、肉质指针表 `+0x418`、待结算部位伤 `+0x488` 与怒态 `+0x518`，并在 hook 内用纯整数 IEEE-754 计算下限，零 VFP 指令、零额外内存查询 |
| `PLAYER_DAMAGE_WEIGHTS = 0x2B70` | `AFFINITY` `+0x1788E4` `movw r1, #0x2b70`、`+0x1788E8` `ldr r1, [r8, r1]`：`byte0 = cut_w`，`byte1 = imp_w`，按 `cut_hz * cut_w > imp_hz * imp_w` 取生效近战肉质 |
| `WEAK_HITZONE = 45` | 近战 `main+0x17890C` `cmp r7, #45`、远程 `main+0x178928` `cmp r1, #45`（精确整数比较） |

## 全局

| 常量 | 证据 |
| --- | --- |
| `PLAYER_MANAGER = 0x1885B58`、`PLAYER_SLOTS = 0x1C` | GOT 槽 `main+0x1838D80`（`R_ARM_RELATIVE`）。`main+0x276748` `add r0, r0, r1, lsl #2; ldr r0, [r0, #0x1c]; bx lr` 是“按序号取玩家”；它的 95 个调用者里 93 个紧挨着从这个 GOT 槽加载管理器，另 2 个（`+0xC61FC`、`+0x16B200`）在循环里、指针在循环外已取好 |
| `DESIRED_LANGUAGE_GOT = 0x183822C` | `R_ARM_JUMP_SLOT`，符号 `_ZN2nn2oe18GetDesiredLanguageEv`。解析前槽里是 main 自己的 PLT 桩 `0x13EFD44`，`lang.rs` 据此判断“导入还没解析” |
| `SMAIN = 0x2126764`、`SMAIN_FPS = 0x38`、`DEPART = 0x188AD90`、`DEPART_REMAIN_TICKS = 0x1C`、`DEPART_PHASE = 0x4C`、`DEPART_STATUS = 0x50`、`DEPART_QUEST_DATA = 0xA4`、`DEPART_LIMIT_MIN = 0xCC`、`DEPART_QUEST_ID = 0xE0`、`DEPART_SPAN = 0xE4`、`DEPART_UNLIMITED = 0x1777` | 主循环对象 `sMain`（GOT 槽 `main+0x1838D84`，`+0x38` `f32` 为目标帧率，Switch 上 `30.0f`）与任务会话对象 `sQuest`（GOT 槽 `main+0x1838D28`，与 `mods/quest-reset` 共用）。`+0x3A5324` `E590001C ldr r0, [r0, #0x1c]`（任务剩余 tick，初始化于 `+0x3ABC80`；暂停菜单 `+0x3A00DC..0x3A0150`、换区加载与回家玉 `cQuestScene::update` `+0x69FA08..0x69FAC8` 跳过 `sQuest::update`、以及过场动画 `+0x39F904` 时均自动停表）、`+0x3ABCB8` `E58410CC str r1, [r4, #0xcc]`（任务时限分钟数，来自 `rQuestData+0x12`）、`+0x3A5368` `E3010777 movw r0, #0x1777`（无时限任务标记）；任务结算界面 `sQuestResult`（`+0x385B28..+0x385B44`）与时间格式化器（`+0x551E38..+0x551E94`）均以 `elapsed_ticks = limit_min * 60 * fps - remain_ticks`、`total_secs = elapsed_ticks / fps`（`fps = (i32)*(f32*)(sMain+0x38)`，`+0x3A533C` / `+0x551E50`）计算最终结算时间。其余字段：`+0x39F8C4` `E594004C ldr r0, [r4, #0x4c]`（`phase`）、`+0x3AE21C` `E5D00050 ldrb r0, [r0, #0x50]`（`status`）、`+0x39E188` `E58400A4 str r0, [r4, #0xa4]`（`rQuestData*`）、`+0x3A02C0` `E59400E0 ldr r0, [r4, #0xe0]`（当前任务 ID）。插件仅在绘制线程只读轮询，不新增 hook |
| `MAIN_SPAN = 0x2147000` | `metadata.json` 的 `bss_end`。（旧值 `0x214DC50` 多出 0x6C50 字节，已更正） |

## 相机

| 常量 | 证据 |
| --- | --- |
| `VIEWPORT_CAMERA = 0x24` | 视口渲染 `+0xB895B0` `ldr r0, [r5, #0x24]`，紧跟 `cmp r0, #0; beq` → 可以为 0 |
| `&view / &proj / &rect` 是栈局部 | `+0xB8960C..+0xB89614` `add r1, sp, #0xd0` / `add r2, sp, #0x90` / `add r3, sp, #0x110` |
| `MAIN_CAMERA_VTABLE = 0x1730D0C` | GOT 槽 `main+0x1839308` 存 `0x1730D04`（虚表起点）；构造函数 `+0x1FA18` `ldr r0, [pc, r0]; add r0, r0, #8; str r0, [r4]` 把 address point `0x1730D0C` 写进对象首字 |

## 证据不足 / 未实机验证

1. **`LOCAL_INFO + 0x30` = 本机玩家序号：没有找到静态证据。** `LOCAL_INFO`(`0x188CA48`) 的 GOT 槽是
   `main+0x1838BB4`，被加载 2337 次，但没有一处从这个对象读 `+0x30`；读到的字段是
   `+0x48/+0x49/+0x4C/+0x7A/+0xA1`。其中 `+0x7A` 有 `ldrsb; cmp #3; bhi`（`main+0x5E6D10`），像 0..3 的序号，
   **只是线索**。`hit::attacker_flags` 读出的值不在 0..3 时退回单人假设；值恰好落在 0..3 但含义不对时，
   联机时“本机/队友”的区分会错。需要实机日志（`from=local/hunter`）确认。
2. **`MAIN_CAMERA_VTABLE` 是“主场景相机”**：只证明了这是某个相机类的虚表，“主画面”来自它在视口渲染里出现，未实机验证。
3. **`HIT_OWNER = 0x0C`、`HIT_SHOT_KIND = 0x6E`、`HIT_SHOT_OWNER = 0x70`、类别 3 = 随从**：本文未逐条反汇编。
4. **矩阵约定**（`clip = [x y z 1] · view · proj`）：本文未复核相机提交函数的读法，依据 `camera.rs` 注释与模拟器。
5. **`PART_MODE_BREAK = 2`、部位号 >= 8 返回 0**：`PART_DAMAGE` 入口 `+0x09D710 cmp r4, #8` 走虚表 `+0x310` 后返回 0；`mode == 2` 未逐条反汇编。
6. **`KEY_FIELDS`**：近战 HDP（`cAttackHit::setup`）与远程/弹道 HDS（`cAttackHit::setupShell`）的 9 个字段写入及 `rec+0x25 == 1` / `rec+0x20 == 1` 清零指令均已用 `memory.bin` 复核（见上表及 `tests/test_dmgtext_game.py`）；详细离线推算见 `docs/ACTIONS.md`。
7. **超 8 部位大型怪（`part_idx >= 8`）**：为保证 detour 纯整数且绝不调游戏虚函数，仅走 `< 8` 肉质快路径；第 8 号及以上部位不触发弱点变色（仍正常显示伤害与会心）。
8. **精确上下文招式识别与空挥/空放狩技调试捕获（`PLAYER_HIT_APPLY` / `SHELL_HIT_SETUP` / `PROWLER_HIT_APPLY`）**：偏移、调用者、参数个数与 40 张 `SHELL_VTABLES` 已用 `memory.bin` 静态复核（覆盖全部 `0x2A8A50`/`0x2A8A88`/`0x168960`/`0x168E98` 攻击判定构建路径），并在 Unicorn 模拟器中验证零 VFP 指令、精确去重（含片手破部位油改写 `hit+0x98`、太刀 `act_no` 区分、弹道 `seq_override`）与完整显示；**未实机验证**（含特殊武器空挥、狩技壳、远程子弹/炮击/瓶爆/猎虫/猎猫发射物、多段弹道、面板遮挡与分辨率适配）。不含攻击判定的纯增益/回避/未触发反击类狩技，或无瓶条件下的盾斧能量刃，游戏本身不创建判定框。
9. **毒 / 爆破异常伤害显示与实验性物理+属性拆分（`TYPE_DAMAGE` / `POISON_UPDATE` / `BLAST_PROC`）**：三处入口、调用者与怪物参数偏移已用 `memory.bin` 静态复核并在 Unicorn 模拟器中验证零 VFP 指令、差值计算与按比例拆分求和守恒；**未实机验证**（实机怪物坐标 `actor+0x40` 高度观感、多怪同时中毒/爆破及带任务防御率时的拆分精度待实机确认）。
10. **任务内狩猎统计（`hunt_stats.rs` / `DEPART` / 怒态占比 / 血量封顶）**：`DEPART` 及 `+0x4C/+0x50/+0xA4/+0xE0` 与 `sQuest::update`（`main+0x39F8B8`）全部 6 个 `phase` 分支、怪物 `param+0x370/+0x374`（HP/MaxHP）、`param+0x518`（怒态 `== 1`，对应挑战者判定 `main+0x8172C` / `0x69538`）及 `TYPE_DAMAGE` 五属性码（`5=火, 6=水, 7=雷, 8=龙, 9=冰`）均已用 `memory.bin` 复核（且 `DEPART` 经 `quest-reset` 实机验证）；已修复真实读盘期 `quest_data != 0, phase == 0, status == 2` 提前污染状态、`DMG_TYPE_DRAGON=8` / `DMG_TYPE_ICE=9` 写反，以及斩杀溢出/死后残留命中/1 HP 锁血导致复盘总伤超过怪物总血量的问题（统计层按命中前剩余 HP 封顶且追踪 1 HP 锁血状态，飘字画面仍显示原始未封顶伤害）。实时窗口、怒态输出占比（排除疲劳 `== 2` 与小型怪）、读盘期隐藏、怪物死亡/结算后冻结伤害但保持任务内悬浮窗显示、回集会所（含 `quest-reset` 快速重开/立即放弃）才归档上一局与输出结构化日志、0 命中不覆盖与菜单顺序均在 Unicorn 模拟器中通过测试；**未实机验证**（连续换区、猫车失败/放弃、超特 1 HP 锁血实跑、剥取倒计时冻结及各分辨率下实时悬浮窗观感待实机/MHGURecomp 实跑确认）。
11. **部位名表（`body_parts.rs` / `data/body_parts.tsv`）**：94 个大型怪物形态已用解包游戏资产 `resources/assets/enemy/body_data/*_bodydata.rBodyData` + `dt_tune/*_dttune.rEnemyDtTune` + `em*/mod/*.rModel` 3D 绑骨世界坐标（面向 `+Z`、上 `+Y`、`+X` = 怪物左侧、`-X` = 怪物右侧）逐项核对，修正了原 Kiranico 错位/左右颠倒的 38+ 形态（含大怪鸟/毒怪鸟/砂龙王/黑狼鸟/千刃龙、黑龙三兄弟、轰龙/霸龙/崩龙、煌黑龙、岚龙、重甲虫、混沌黑蚀龙、电龙/青电主、泡狐龙/天眼、斩龙/烬灭刃、金狮子/激昂、恐暴龙/怒喰、碎龙/猛爆、炎戈龙、土砂龙、绞蛇龙、夜鸟/胧隐、骸龙、阁螳螂/墟城等），小型怪（`class == 1`）统一标识为 `小型怪` / `Small Monster`；打点桶按 `(em_type, part, has_zone, zone)` 独立分桶并部位名置前展示。生成物与全部 94 形态 3D 左右侧由 `scripts/dmgtext_body_parts.py --check` 及 `tests/test_dmgtext_game.py` 自动校验。**未实机验证**（实机/MHGURecomp 实战观感与多怪同场分桶待实跑确认）。
