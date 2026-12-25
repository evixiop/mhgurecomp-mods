//! MHGU 1.4.0 国际版(main Build ID `FB08F1D20FD1204F`)的游戏侧事实。
//!
//! 插件里只有这个文件写游戏偏移。每一项的证据(指令地址、指令字、调用者)在
//! `docs/EVIDENCE.md`, `tests/test_dmgtext_game.py` 用 `memory.bin` 逐项复核, 并核对本文件
//! 的常量与测试里的一致。偏移只对 1.4.0 成立。

// ---------------------------------------------------------------- 被 hook 的函数(main+)

/// 命中分发 `(ctx, hit, target, &pos, +4 个栈参数)`: 一次攻击判定命中一个怪物。唯一调用者 main+0x16C938。
pub const HIT_DISPATCH: u32 = 0x0017_0968;
/// 会心与弱点特效判定 `(ctx, hit, target, zone_info, attacker, &out_crit_mult)`:
/// 被猎人(`0x176AD0`)与猎猫/随从(`0x173A24`/`0x174C0C`)全部命中路径在 [`PART_DAMAGE`] 前调用。
pub const AFFINITY: u32 = 0x0017_885C;
/// 部位伤害累计 `(target, part, damage, mode) -> i16`: 5 个命中处理函数各调用一次。
pub const PART_DAMAGE: u32 = 0x0009_D6F8;
/// 视口渲染 `(viewport, ctx)`: 内部调用 [`CAMERA_SUBMIT`]。
pub const VIEW_RENDER: u32 = 0x00B8_909C;
/// 相机提交 `(ctx, &view, &proj, &rect)`, 另有一个 `float` 在 `s0`。
pub const CAMERA_SUBMIT: u32 = 0x0088_5844;
/// 猎人近战与 `uShellPl*` 狩技/特殊壳攻击判定构建 `(player, owner, shot_owner, owner_kind, hit, table_kind, hit_idx, flags)`:
/// 内部调用 `main+0x168960` 写入全部 9 个 `KEY_FIELDS`, 随后补写 `hit+0x6E` (`shot_kind=0`) 与 `hit+0x70` (`shot_owner=player`),
/// 并执行 `0x2B76CC` 及武器虚表 `+0x7C4`(含片手 `hit+0x98` 修正与动作值加成)。
/// 10 个调用者覆盖全部普通攻击(`0x2B7240`/`0x2B71AC`)、动作表近战狩技(`0x2B7ED8`)、通用狩技(`0x2B8xxx`)
/// 以及 17 处 `0x2B7520` 狩技壳(`uShellPlw00_100` 拖刀斩、`uShellPlw07_100` 樱花剑气、`uShellPlw02_100/101` 等)。
pub const PLAYER_HIT_APPLY: u32 = 0x002B_72D4;
/// 弹道/炮击/弓箭/瓶爆/狩技壳攻击判定构建 `(shell, slot_idx, hit_idx, sub_idx, +3 栈参数)`:
/// 内部调用 `main+0x168E98` 并在 `shell + 0x13A8 + slot*0xB8` 写完 `shot_kind`/`shot_owner` 与全部 `KEY_FIELDS`
/// (2 个直接调用者 `main+0x43B550` / `0x44C298`, 及各 `uShellPl*` 虚表 `+0x140`)。
pub const SHELL_HIT_SETUP: u32 = 0x004A_2790;
/// 猎猫(`we15`)/随从近战与狩技判定构建 `(owner, hit, hit_idx, flags, s0)`:
/// 内部调用 `main+0x168960`(owner_kind=3), 24 个调用者。
pub const PROWLER_HIT_APPLY: u32 = 0x0113_729C;
/// 按伤害类型累计部位物理/属性/异常值 `(target, part, dmg_type, phys, elem, mode)`:
/// 全部 5 条攻击命中路径在 [`PART_DAMAGE`] 之后、[`HIT_DISPATCH`] 返回之前调用 `target->vtable[+0x40C]`
/// (93 个怪物虚表直接指向此函数, 唯一覆写 `main+0x106FE08` 入口亦无条件 `bl main+0x9D8B4`)。
pub const TYPE_DAMAGE: u32 = 0x0009_D8B4;
/// 怪物中毒计时与单跳毒伤更新 `(actor)`: 唯一调用者 `main+0xC922C`。
/// 入口先清 `param+0x5D66`, 跨过毒跳周期时写入单跳毒伤 `u16`(`[ctx+0x34]+0x0C`)。
pub const POISON_UPDATE: u32 = 0x000A_2664;
/// 怪物爆破积蓄满触发爆炸 `(actor)`: 唯一调用者 `main+0x97F8C`(`main+0x97DDC` 内)。
/// 读取 `[ctx+0x54]+0x0C` 固定爆破伤害并累加进 `param+0x488 + part*2`(`part = *(u8*)(param+0x5DB0)`)。
pub const BLAST_PROC: u32 = 0x000A_AC54;
/// 弹药/瓶子消耗与节弹判定 `(player, item_id, delta) -> u32`: 唯一调用弹药节约(`0x8B`, 20% 免耗)的函数,
/// 10 个调用者覆盖全部弓弩有限弹药与弓瓶(通常弹 Lv1 已由调用方跳过)。
pub const AMMO_CONSUME: u32 = 0x0030_16F0;
/// 斩味增减核心 `(player, delta, ignore_skills) -> u32`: 任务内全部斩味消耗(刚刃免耗 / 利刃半耗 / 钝器加耗)
/// 与磨刀回复的唯一写入口(`player+0x2774`), 14 个调用者。
pub const SHARPNESS_CHANGE: u32 = 0x002A_D288;
/// 挑战者的收刀判定 `(player) -> u32`: 6 个收刀调用点, 同区怪物怒态下 35% 触发并调用 [`SHARPNESS_CHANGE`] (`main+0x2ACA4C`)。
pub const CHALLENGE_SHEATH: u32 = 0x002A_C990;
/// 翻滚磨刀判定 `(player, kind) -> u32`: 17 个回避调用点, 千刃龙武器(+5) / 刃鳞打磨(+5) / 两者叠加(+7)
/// 均在此调用 [`SHARPNESS_CHANGE`] (`main+0x2DFBF4`)。
pub const ROLL_SHARPEN: u32 = 0x002D_F9D0;
/// 狩技「绝对回避【临战】」效果 `(player) -> u32`: 唯一调用者 `main+0x2E3A84`, 近战内部调用 [`SHARPNESS_CHANGE`] (+10, `main+0x2E4ACC`)。
pub const ABS_READINESS: u32 = 0x002E_491C;
/// 砥石类磨刀动作结算 `(player) -> u32`: 唯一调用者 `main+0x2CCE14`, 内部按 `player+0x2520` 区分炼金砥石(`0xFC`, 风格自带)
/// 与普通砥石/磨刀鲹鱼/随身砥石, 调用 [`SHARPNESS_CHANGE`] (`main+0x2D686C`)。
pub const WHETSTONE_ACT: u32 = 0x002D_6634;
/// 勇气双刀冲刺 GP 磨刀 `(player) -> u32`: 唯一调用者 `main+0x11BB844`, 勇气风格自带冲刺防反成功后调用 [`SHARPNESS_CHANGE`] (`main+0x11BEC78`)。
pub const VALOR_DB_SHARPEN: u32 = 0x011B_EAE0;

/// 十八个入口的前两条指令。安装前逐个核对: 对不上说明游戏版本不对, 或者入口已经被别的插件改写。
pub const ENTRY_WORDS: [(u32, [u32; 2]); 18] = [
    (HIT_DISPATCH, [0xE92D_41F0, 0xE24D_D010]),      // push {r4-r8, lr}; sub sp, sp, #0x10
    (AFFINITY, [0xE92D_41F0, 0xED2D_8B02]),          // push {r4-r8, lr}; vpush {d8}
    (PART_DAMAGE, [0xE92D_4BF0, 0xED2D_8B02]),       // push {r4-r9, fp, lr}; vpush {d8}
    (VIEW_RENDER, [0xE92D_4BF0, 0xE28D_B018]),       // push {r4-r9, fp, lr}; add fp, sp, #0x18
    (CAMERA_SUBMIT, [0xE92D_4FF0, 0xE28D_B01C]),     // push {r4-fp, lr}; add fp, sp, #0x1c
    (PLAYER_HIT_APPLY, [0xE92D_4FF0, 0xE24D_D014]),  // push {r4-fp, lr}; sub sp, sp, #0x14
    (SHELL_HIT_SETUP, [0xE92D_4FF0, 0xE24D_D014]),   // push {r4-fp, lr}; sub sp, sp, #0x14
    (PROWLER_HIT_APPLY, [0xE92D_4BF0, 0xE24D_D020]), // push {r4-r9, fp, lr}; sub sp, sp, #0x20
    (TYPE_DAMAGE, [0xE92D_4FF0, 0xE24D_D004]),       // push {r4-fp, lr}; sub sp, sp, #4
    (POISON_UPDATE, [0xE92D_48F0, 0xED2D_8B02]),     // push {r4-r7, fp, lr}; vpush {d8}
    (BLAST_PROC, [0xE92D_41F0, 0xE24D_D008]),        // push {r4-r8, lr}; sub sp, sp, #8
    (AMMO_CONSUME, [0xE92D_48F0, 0xE24D_D008]),      // push {r4-r7, fp, lr}; sub sp, sp, #8
    (SHARPNESS_CHANGE, [0xE92D_48F0, 0xE1A0_6002]),  // push {r4-r7, fp, lr}; mov r6, r2
    (CHALLENGE_SHEATH, [0xE92D_4010, 0xE1A0_4000]),  // push {r4, lr}; mov r4, r0
    (ROLL_SHARPEN, [0xE92D_41F0, 0xE1A0_8001]),      // push {r4-r8, lr}; mov r8, r1
    (ABS_READINESS, [0xE92D_4BF0, 0xE3A0_1000]),     // push {r4-r9, fp, lr}; mov r1, #0
    (WHETSTONE_ACT, [0xE92D_4830, 0xE24D_D008]),     // push {r4-r5, fp, lr}; sub sp, sp, #8
    (VALOR_DB_SHARPEN, [0xE92D_4830, 0xE24D_D008]),  // push {r4-r5, fp, lr}; sub sp, sp, #8
];

// ---------------------------------------------------------------- 全局(main+)

/// 主场景相机类的虚表。`viewport+0x24` 指向的相机对象首字等于它时, 这个视口是游戏主画面。
pub const MAIN_CAMERA_VTABLE: u32 = 0x0173_0D0C;
/// `*(main+..)` = 怪物管理器(`sEnemy`, GOT `main+0x1838BC0`, 被挑战者技能检查 `main+0x29F4A8` 与 `0x694D0` 引用)。
pub const ENEMY_MANAGER: u32 = 0x0185_1FE0;
pub const ENEMY_SLOTS: u32 = 0x1C;
pub const ENEMY_SLOT_COUNT: u32 = 10;
/// `*(main+..)` = 玩家管理器; `管理器 + 0x1C + 序号*4` 是 4 个玩家对象指针(main+0x276748)。
pub const PLAYER_MANAGER: u32 = 0x0188_5B58;
pub const PLAYER_SLOTS: u32 = 0x1C;
pub const PLAYER_COUNT: u32 = 4;
/// `*(main+..)` 指向的对象在 `+0x30` 存本机玩家的序号(0..=3)。
/// **`+0x30` 没有找到静态证据, 未实机验证**(`docs/EVIDENCE.md` §证据不足); 读出的值不在 0..=3 时
/// `hit::attacker_flags` 退回单人假设。
pub const LOCAL_INFO: u32 = 0x0188_CA48;
pub const LOCAL_INDEX: u32 = 0x30;
/// main 的 GOT 槽, 运行时被解析为 nnSdk 的 `nn::oe::GetDesiredLanguage`。
pub const DESIRED_LANGUAGE_GOT: u32 = 0x0183_822C;
/// main 模块在内存里的跨度(到 .bss 末尾, `metadata.json` 的 `bss_end`)。GOT 槽的值落在里面说明导入还没解析。
pub const MAIN_SPAN: u32 = 0x0214_7000;
/// `*(main+..)` = 主循环全局对象(`sMain`, GOT `main+0x1838D84`)。
pub const SMAIN: u32 = 0x0212_6764;
/// `sMain+0x38` (`f32`): 游戏目标帧率(Switch 为 `30.0f`, `sQuest` 计时与结算时间均按 `vcvt.s32.f32` 取整换算,
/// 见 `main+0x3ABC68` / `main+0x3A533C` / `main+0x551E50`)。
pub const SMAIN_FPS: u32 = 0x38;
/// `*(main+..)` = 任务会话/出发对象(`sQuest` / `departure`, GOT `main+0x1838D28`, 与 `quest-reset` 共用)。
pub const DEPART: u32 = 0x0188_AD90;
/// `departure+0x1C` (`i32`): 任务剩余 tick 数(`main+0x3A5324` `ldr r0, [r0, #0x1c]`; 暂停、换区读盘、回家玉、过场动画时自动停表)。
pub const DEPART_REMAIN_TICKS: u32 = 0x1C;
/// `departure+0x4C` (`u32`): 任务阶段(0 空闲 / 1 进行中 / 2 换场 / 3..4 结算退场; `main+0x39F8C4`)。
pub const DEPART_PHASE: u32 = 0x4C;
/// `departure+0x50` (`u8`): 任务状态(2 进行中 / 3..4 完成 / 5 失败 / 6 放弃 / 7 副任务完成 / 8 换场; `main+0x3AE21C`)。
pub const DEPART_STATUS: u32 = 0x50;
/// `departure+0xA4` (`u32`): 已加载的 `rQuestData*`, 任务地图上非 0, 退入结算/回村时于 `main+0x39E188` 清 0。
pub const DEPART_QUEST_DATA: u32 = 0xA4;
/// `departure+0xCC` (`i32`): 任务时限(分钟, 由 `rQuestData+0x12` 写入于 `main+0x3ABCB8`)。
pub const DEPART_LIMIT_MIN: u32 = 0xCC;
/// `departure+0xE0` (`u32`): 当前任务 ID(`main+0x3A02C0`)。
pub const DEPART_QUEST_ID: u32 = 0xE0;
/// 插件读 `departure` 对象的范围 `[depart, depart + DEPART_SPAN)`(覆盖 `+0x1C`、+0x4C、+0x50、+0xA4、+0xCC、+0xE0)。
pub const DEPART_SPAN: u32 = 0xE4;
/// `departure+0x1777` (`u8`): 无时限任务标记(`main+0x3A5368`, 非 0 时 `getLimitTicks` 返回 0)。
pub const DEPART_UNLIMITED: u32 = 0x1777;

// ---------------------------------------------------------------- 视口对象

/// `viewport+0x24`: 相机对象指针, 可为 0(main+0xB895B0)。
pub const VIEWPORT_CAMERA: u32 = 0x24;

// ---------------------------------------------------------------- 命中对象(hit) 与肉质

/// 插件读命中对象的范围 `[hit, hit + HIT_SPAN)`。
pub const HIT_SPAN: u32 = 0xB0;
/// 命中对象数组步长(main+0x4A2840 `mov r1, #0xb8`, `uPlayer` 构造函数 `0x299264`/`0x299274`)。
pub const HIT_STRIDE: u32 = 0xB8;
/// `uShell` 内部攻击判定槽数组起点(main+0x4A2844 `movw r2, #0x13a8`)及槽位上限。
pub const SHELL_HIT_BASE: u32 = 0x13A8;
pub const SHELL_HIT_SLOTS: u32 = 4;
/// `uShell+0x136C`: 发射物配置指针(`cSetupParam*`), `+0x08` (`u8`) 为 `sh_idx` 变体编号
/// (`main+0x4A1B50` / `main+0x4A3088`), 用于区分共用同一 `hit_idx` 的不同道具
/// (如 `pl_com_004` `hit_idx=0` 的 `sh=0` 小桶爆弹 vs `sh=1` 打上桶爆弹, 以及 `pl_com_001` 的火药岩 vs 大炮炮弹)。
pub const SHELL_SETUP_PARAM: u32 = 0x136C;
pub const SHELL_SETUP_SH_IDX: u32 = 0x08;
/// `u8` 判定激活标志(main+0x168984 `strb r6, [r4, #5]`, 1 = 激活)。
pub const HIT_ACTIVE: u32 = 0x05;
/// `u8` 弹刀/肉质等级(main+0x178378 `ldrb r0, [r5, #6]`, 0 = 弹刀耗 2 点斩味)。
pub const HIT_BOUNCE_LEVEL: u32 = 0x06;
/// `u8` 攻击者类别(main+0x169554 的四路分支): 0 = 猎人直接攻击, 1 = 怪物, 2 = 发射物(弹、箭…),
/// 3 = 与猎人同一套参数的对象(推测是随从, 未实机确认)。
pub const HIT_OWNER_KIND: u32 = 0x10;
/// 类别不是 2 时的攻击者对象指针。
pub const HIT_OWNER: u32 = 0x0C;
pub const OWNER_KIND_SHOT: u8 = 2;
/// 发射物的主人类别(`u8`, 0 = 猎人)和主人对象指针。
pub const HIT_SHOT_KIND: u32 = 0x6E;
pub const HIT_SHOT_OWNER: u32 = 0x70;
/// `u32` 伤害类型标志(main+0x1788D0..+0x1788DC, +0x176DE4..+0x176DEC)。
pub const HIT_FLAGS: u32 = 0x30;
/// `u16` 每次激活递增的攻击序号(main+0x168994 `strh r0, [r4, #0x34]`)。
pub const HIT_SEQ: u32 = 0x34;
/// `u16` 招式动作值(main+0x1689BC `strh r0, [r4, #0x38]`, 来自 `rec+0x04`)。
pub const HIT_MV: u32 = 0x38;
pub const HIT_FLAG_SHOT: u32 = 1 << 0;
pub const HIT_FLAG_MELEE: u32 = 1 << 5;
/// `hit+0x30` bit12 (`0x1000`): 双刀自带 50% 免耗斩味标记(`main+0x1783F0` / `0x2B7C64`)。
pub const HIT_FLAG_DB_HALF_SHARP: u32 = 1 << 12;
pub const HIT_FLAG_SPECIAL_MELEE: u32 = 1 << 15;
pub const HIT_FLAG_KINSECT: u32 = 1 << 16;
/// `hit+0x30` bit27 (`0x8000000`): 跳过双刀斩味半耗判定标记(`main+0x178418`)。
pub const HIT_FLAG_NO_SHARP_LOSS: u32 = 1 << 27;
/// `hit+0x40`: 猎虫 bit1 = 斩(1) / 打(0) (main+0x178528 `ands r0, r4, #2`)。
pub const HIT_SUBFLAGS: u32 = 0x40;
/// `u8` 会心结果, 由 `AFFINITY` 写入(main+0x178894 / +0x178AF0 `strb r0, [r4, #0x54]`):
/// 0 = 无, 1 = 负会心, 2 = 会心。
pub const HIT_AFFINITY: u32 = 0x54;
pub const AFFINITY_FEEBLE: u8 = 1;
pub const AFFINITY_CRITICAL: u8 = 2;

/// `zone_info+0x06`: 命中部位编号(main+0x178874 `ldrb r1, [r3, #6]`)。
pub const ZONE_INFO_PART: u32 = 0x06;
/// 怪物常规部位快路径上限(main+0x0BAB60 `cmp r1, #8`)与肉质指针表偏移(`+0x1428` -> `+0x418 + part*4`)。
/// 表项前 3 字节为 `[斩, 打, 弹]`(main+0x1788F0 / +0x1788F4 / +0x178924)。
pub const ENEMY_FAST_PARTS: u32 = 8;
pub const ENEMY_HZ_TABLE: u32 = 0x1428;
pub const ENEMY_HZ_PTRS: u32 = 0x418;
/// 怪物世界坐标 XYZ (`[f32; 3]`, 12 字节, 位于 `actor+0x40`)。
pub const ENEMY_POS: u32 = 0x40;
/// `uEnemy` / `uPlayer` 所在区域编号(`u8`, `main+0x694E0`)。
pub const ACTOR_AREA_ID: u32 = 0x1054;
/// `uEnemy+0x7652`: 是否大型怪(`u8 == 1`, `main+0x70824`)。
pub const ENEMY_IS_LARGE: u32 = 0x7652;
/// `uEnemy` 初始化(`main+0x6FB18`)写入 `actor+0xB5F0` 的打包怪物形态 ID(`u32`, 低 16 位 =
/// `(variant << 8) | species`, 如 `em065_00` = `0x0041`)。`+0xB5F4` 为 species、`+0xB5F5` 为
/// variant、`+0xB5F7` 为分类位; 插件只读低 16 位。
pub const ENEMY_FORM: u32 = 0xB5F0;
/// `uEnemy+0xB5F9`: 怪物对象是否激活(`u8 != 0`, `main+0x694E8`)。
pub const ENEMY_ACTIVE: u32 = 0xB5F9;
/// 插件读 `uEnemy` 形态字段的范围 `[actor, actor + ENEMY_FORM_SPAN)`(含 `+0xB5F0..+0xB5F7`)。
pub const ENEMY_FORM_SPAN: u32 = 0xB5F8;
/// `enemy_param+0x1A8`: 怪物存活/可战斗标志(`u8`, bit0 == 1, `main+0x69528`)。
pub const ENEMY_PARAM_ALIVE_FLAG: u32 = 0x1A8;
/// `enemy_param+0x370`: 怪物当前血量(`i32`, `main+0x98BB0` `ldr r0, [r1, #0x370]`)。
pub const ENEMY_PARAM_HP: u32 = 0x370;
/// `enemy_param+0x374`: 怪物最大血量(`i32`, `main+0x98BB4` `ldr r2, [r1, #0x374]`)。
pub const ENEMY_PARAM_MAX_HP: u32 = 0x374;
/// `enemy_param+0x380`: 阶段锁血最低血量比例(`f32`, 未锁时为 `-1.0f`/`0.0f`; `main+0x98C0C` 统一钳制
/// `hp >= trunc((f32)max_hp * ratio)`, 老山龙 1 区锁 `0.50f` / 击退锁 `0.25f`、阁螳螂/墟城阶段锁 `0.75f`/`0.65f`/`0.05f` 均写此字段)。
pub const ENEMY_PARAM_MIN_HP_RATIO: u32 = 0x380;
/// `enemy_param+0x488`: 8 个部位本帧待结算部位伤害(`u16[8]`, `BLAST_PROC` 累加于 `main+0xAACA4..0xAACC0`)。
pub const ENEMY_PARAM_PART_DMG: u32 = 0x488;
/// `enemy_param+0x518`: 怪物怒气/疲劳状态(`u8`, 0 = 通常 / 1 = 怒态 / 2 = 疲劳;
/// `main+0x8172C` `uEnemy::isEnraged` 判定 `== 1`, 被挑战者技能检查 `main+0x69538` 直接调用)。
pub const ENEMY_PARAM_RAGE_STATE: u32 = 0x518;
/// 从 `enemy_param+0x370` 起单次覆盖 HP(+0x370)、MaxHP(+0x374)、阶段锁血比例(+0x380)、肉质指针表(+0x418..+0x438)、
/// 待结算部位伤害(+0x488..+0x498) 与怒态(+0x518) 的连续字节跨度(`0x51C - 0x370`)。
pub const ENEMY_PARAM_STATUS_SPAN: u32 = 0x1AC;
/// `enemy_param+0x5D66`: 本帧中毒单跳伤害(`u16`, `POISON_UPDATE` 写入于 `main+0xA26F4..0xA26FC`, `main+0x98AE4` 扣血)。
pub const ENEMY_PARAM_POISON_DMG: u32 = 0x5D66;
/// `enemy_param+0x5DB0`: 触发爆破的部位编号(`u8`, `BLAST_PROC` 读取于 `main+0xAAC88..0xAACB0`)。
pub const ENEMY_PARAM_BLAST_PART: u32 = 0x5DB0;
/// `TYPE_DAMAGE` 的伤害类型码: 0..=4 与 10 为物理, 5..=9 依次为 火 / 水 / 雷 / 龙 / 冰
/// (`main+0x159FF3C` 属性强化技能表、`main+0x2ACFB8` 武器属性转 `hit+0x48` 位、`main+0x176C60` 龙气活性保留 `0x80`、
/// `main+0x1778DC..0x177AD4` 五路 `TYPE_DAMAGE` 分支: 5=0x10 火 / 6=0x20 水 / 7=0x40 雷 / 8=0x80 龙 / 9=0x200 冰)。
pub const DMG_TYPE_FIRE: u32 = 5;
pub const DMG_TYPE_WATER: u32 = 6;
pub const DMG_TYPE_THUNDER: u32 = 7;
pub const DMG_TYPE_DRAGON: u32 = 8;
pub const DMG_TYPE_ICE: u32 = 9;
pub const DMG_TYPE_ELEM_MIN: u32 = 5;
pub const DMG_TYPE_ELEM_MAX: u32 = 9;
pub const DMG_TYPE_PHYS_SPECIAL: u32 = 10;
/// `attacker+0x2B70`: 斩/打肉质权重(`byte0 = cut_w, byte1 = imp_w`, main+0x1788E4)。
pub const PLAYER_DAMAGE_WEIGHTS: u32 = 0x2B70;
/// `uPlayer+0x2506` / `+0x250A`: 当前动作大类 `act_st` 与动作编号 `act_no` (`u16`, main+0x2830E4 / +0x2830F0)。
pub const PLAYER_ACT_ST: u32 = 0x2506;
pub const PLAYER_ACT_NO: u32 = 0x250A;
/// `uPlayer+0x13C4`: 装备/技能管理对象指针(`equip_mgr`, `main+0x2864C4`)。
pub const PLAYER_EQUIP_MGR: u32 = 0x13C4;
/// `uPlayer+0x13CC`: 玩家网络/身份位(`u32`: bit0 = 本机玩家 `0x27BCD0`, bit3 = 猎猫 `0x27B918`)。
pub const PLAYER_NET_FLAGS: u32 = 0x13CC;
pub const PLAYER_NET_LOCAL: u32 = 1 << 0;
pub const PLAYER_NET_PROWLER: u32 = 1 << 3;
/// `equip_mgr+0x18C`: 猎人技能位图对象指针(`0x2864CC add #4` + `0x0E0DA0 ldr [r0, #0x188]`)。
pub const EQUIP_SKILL_OBJ: u32 = 0x18C;
/// `equip_mgr+0x250`: 猎猫 8 槽被动技能数组(`0x2864E8 add #4` + `0x0E1E14..0x0E1E60` `+0x24C..+0x253`)。
pub const EQUIP_OTOMO_SKILLS: u32 = 0x250;
pub const EQUIP_OTOMO_SKILL_SLOTS: u32 = 8;
/// `equip_mgr+0x4D4`: 当前武器种类 ID(`u8`, `main+0x27C84C`; 远程判断 `0x27C7EC(1)` = `w in {4,5,6,10}`)。
pub const EQUIP_WEAPON_TYPE: u32 = 0x4D4;
/// `skill_obj+0x3DC`: 猎人激活技能位图(`[u32; 11]`, `main+0x0E0DC8`, 覆盖 skill_id 0..351)。
pub const SKILL_BITSET: u32 = 0x3DC;
pub const SKILL_BITSET_WORDS: u32 = 11;
/// `uPlayer+0x2520`: 当前使用道具 ID(`u16`, `main+0x2D67A8`); `0xFC` = 炼金砥石(`main+0x2D67D8`)。
pub const PLAYER_ITEM_ID: u32 = 0x2520;
pub const ITEM_ALCHEMY_WHETSTONE: u32 = 0x00FC;
/// `uPlayer+0x2522`: 当前动作/射击随机数(`u16`, `main+0x301738`, 节弹判定 `rng % 100 < 20`)。
pub const PLAYER_ACTION_RNG: u32 = 0x2522;
/// `uPlayer+0x2774`: 当前斩味(`i32`, `main+0x2AD3C4`; 最大斩味在 `+0x2778`)。
pub const PLAYER_SHARPNESS: u32 = 0x2774;
/// `uPlayer+0x2840` / `+0x2844`: 猎人运行时 Buff 位标志(`main+0x29F80C` / `+0x29F818`)。
pub const PLAYER_BUFF_FLAGS_0: u32 = 0x2840;
pub const PLAYER_BUFF_FLAGS_1: u32 = 0x2844;
/// `buff0` bit26 (`0x0400_0000`): 挑战者(含猎猫挑战者)生效位(`main+0x29F4F0` / `0x29F424`)。
pub const BUFF0_CHALLENGER: u32 = 1 << 26;
/// `buff1` bit9 (`0x0200`): 刚刃打磨免耗生效位(`main+0x2AD2F4`)。
pub const BUFF1_HEAVY_POLISH: u32 = 1 << 9;

/// 武器种类常量(供磨刀来源回退识别片手刃药 / 操虫棍红虫)。
pub const WEAPON_SNS: u8 = 1;
pub const WEAPON_IG: u8 = 13;

/// MHGU 1.4.0 技能 ID(全部由 `memory.bin` 对应技能检查分支复核)。
pub const SKILL_RAZOR_SHARP: u32 = 0x55;
pub const SKILL_HEAVY_POLISH: u32 = 0x59;
pub const SKILL_BLADESCALE_HONE: u32 = 0x5F;
pub const SKILL_AMMO_SAVER: u32 = 0x8B;
pub const SKILL_CHALLENGER_2: u32 = 0xB5;
pub const SKILL_CHALLENGER_1: u32 = 0xB6;
pub const SKILL_STONEFIST_SOUL: u32 = 0x10C;
pub const SKILL_DEADEYE_SOUL: u32 = 0x111;
pub const SKILL_NIGHTCLOAK_SOUL: u32 = 0x116;
pub const SKILL_SOULSEER_SOUL: u32 = 0x118;
pub const SKILL_STONEFIST_SOUL_X: u32 = 0x11E;
pub const SKILL_DEADEYE_SOUL_X: u32 = 0x123;
pub const SKILL_NIGHTCLOAK_SOUL_X: u32 = 0x128;
pub const SKILL_RUSTRAZOR_SOUL_X: u32 = 0x129;
pub const SKILL_SOULSEER_SOUL_X: u32 = 0x12A;
pub const SKILL_MANTIS_SHARP: u32 = 0x12F;
pub const OTOMO_SKILL_CHALLENGER: u8 = 0x3B;
/// 武器专属动作大类(`act_st == 0x0010`), 用于细分同一判定框对应的不同派生动作(如太刀纵斩/左右移动斩)。
pub const ACT_ST_WEAPON: u16 = 0x0010;

/// 精确招式上下文来源类型(打包进 `MoveCtx`, 与 `data/exact_moves.tsv` / `moves.rs` 一致)。
pub const CTX_KIND_PLAYER_HDP: u8 = 1;
pub const CTX_KIND_SHELL_HDS: u8 = 2;
pub const CTX_KIND_PROWLER_HDP: u8 = 3;
/// 猎猫(`we15`)、猎人通用(`pl_com_hitdata`)、猎猫通用(`pl_airou_com_hitdata`) 的来源编号。
pub const WEAPON_PROWLER: u8 = 15;
pub const WEAPON_COM: u8 = 0xFE;
pub const WEAPON_AIROU_COM: u8 = 0xFF;

/// 15 种任务内玩家子类(`uPlayerQuest00..15`, 无 w05)虚表 address point (`main+X`), 用于精确上下文与调试面板识别武器。
pub const PLAYER_WEAPON_VTABLES: [(u32, u8); 15] = [
    (0x0174_9A88, 0),  // we00 Great Sword
    (0x0174_A354, 1),  // we01 Sword & Shield
    (0x0174_AC20, 2),  // we02 Hammer
    (0x0174_B4F0, 3),  // we03 Lance
    (0x0174_BDC4, 4),  // we04 Heavy Bowgun
    (0x0174_C694, 6),  // we06 Light Bowgun
    (0x0174_CF64, 7),  // we07 Long Sword
    (0x0174_D838, 8),  // we08 Switch Axe
    (0x0174_E110, 9),  // we09 Gunlance
    (0x0174_E9E0, 10), // we10 Bow
    (0x0174_F2B4, 11), // we11 Dual Blades
    (0x0174_FB80, 12), // we12 Hunting Horn
    (0x0175_0450, 13), // we13 Insect Glaive
    (0x0175_0D20, 14), // we14 Charge Blade
    (0x0175_15EC, 15), // we15 Prowler
];

pub fn weapon_from_vtable(rel_vtable: u32) -> Option<u8> {
    PLAYER_WEAPON_VTABLES.iter().find(|&&(vt, _)| vt == rel_vtable).map(|&(_, id)| id)
}

/// 41 种玩家/猎猫/攻城发射物子类(`uShellPl*` / `uShellOt*` / `uShellSt*`)虚表 address point (`main+X`, 按地址升序)。
/// 与 `data/shell_specs.json` 一一对应, 在 `tests/test_dmgtext_game.py` 中对 `memory.bin` 逐项复核。
pub const SHELL_VTABLES: [(u32, u8); 41] = [
    (0x0175_B534, 32), // uShellOt005 (ot005)
    (0x0175_B698, 33), // uShellOt006 (ot006)
    (0x0175_B7FC, 29), // uShellOt000 (ot000)
    (0x0175_B994, 30), // uShellOt001 (ot001)
    (0x0175_BAF8, 31), // uShellOt002 (ot002)
    (0x0175_BDC0, 34), // uShellOt007 (ot007)
    (0x0175_BF24, 35), // uShellOt008 (ot008)
    (0x0175_C220, 36), // uShellOt010 (ot010)
    (0x0175_C384, 37), // uShellOt011 (ot011)
    (0x0175_EA60, 1),  // uShellPlcom_001 (pl_com_001)
    (0x0175_EE8C, 2),  // uShellPlcom_004 (pl_com_004)
    (0x0175_EFF0, 3),  // uShellPlcom_005 (pl_com_005)
    (0x0175_F2B8, 4),  // uShellPlcom_007 (pl_com_007)
    (0x0175_F450, 5),  // uShellPlcom_008 (pl_com_008)
    (0x0175_F614, 40), // uShellPlcom_009 (pl_com_009)
    (0x0175_F7D8, 6),  // uShellPlcom_010 (pl_com_010)
    (0x0175_F970, 7),  // uShellPlcom_011 (pl_com_011)
    (0x0175_FB08, 8),  // uShellPlcom_013 (pl_com_013)
    (0x0176_0558, 9),  // uShellPlw03_100 (pl_w03_100)
    (0x0176_06BC, 10), // uShellPlw03_101 (pl_w03_101)
    (0x0176_0820, 11), // uShellPlw04_000 (pl_w04_000)
    (0x0176_09B8, 12), // uShellPlw04_100 (pl_w04_100)
    (0x0176_1114, 13), // uShellPlw09_000 (pl_w09_000)
    (0x0176_1410, 14), // uShellPlw09_001 (pl_w09_001)
    (0x0176_15A8, 15), // uShellPlw09_100 (pl_w09_100)
    (0x0176_170C, 16), // uShellPlw09_101 (pl_w09_101)
    (0x0176_1870, 17), // uShellPlw10_000 (pl_w10_000)
    (0x0176_1A08, 18), // uShellPlw10_001 (pl_w10_001)
    (0x0176_1D04, 0),  // uShellPlcom_000 (pl_com_000)
    (0x0176_2130, 19), // uShellPlw12_001 (pl_w12_001)
    (0x0176_2294, 20), // uShellPlw12_002 (pl_w12_002)
    (0x0176_23F8, 21), // uShellPlw13_000 (pl_w13_000)
    (0x0176_255C, 22), // uShellPlw13_001 (pl_w13_001)
    (0x0176_26C0, 23), // uShellPlw13_003 (pl_w13_003)
    (0x0176_2824, 24), // uShellPlw13_100 (pl_w13_100)
    (0x0176_2C50, 25), // uShellPlw14_001 (pl_w14_001)
    (0x0176_2DB4, 26), // uShellPlw14_002 (pl_w14_002)
    (0x0176_2F4C, 27), // uShellPlw14_003 (pl_w14_003)
    (0x0176_30E4, 28), // uShellPlw14_100 (pl_w14_100)
    (0x0176_4AE0, 38), // uShellSt002 (st002)
    (0x0176_4C78, 39), // uShellSt003 (st003)
];

pub fn shell_from_vtable(rel_vtable: u32) -> Option<u8> {
    SHELL_VTABLES.binary_search_by_key(&rel_vtable, |&(vt, _)| vt).ok().map(|idx| SHELL_VTABLES[idx].1)
}

/// 招式键的输入: 命中对象里的 9 个字段 `(偏移, 字节数)`, 共 [`KEY_BYTES`] 字节, 按此顺序做 FNV-1a 64。
/// 这些字段是判定框记录(`pl_weXX_hitdata`)的原样拷贝, 所以同一个招式每次打出来键都相同。
pub const KEY_FIELDS: [(u32, u32); 9] =
    [(0x6C, 1), (0x57, 1), (0x9C, 2), (0xA6, 2), (0xA8, 2), (0x40, 2), (0x52, 2), (0x94, 4), (0x98, 4)];
pub const KEY_BYTES: usize = 20;

// ---------------------------------------------------------------- 部位伤害

/// `mode == 2` 时游戏给部位累计 10000(直接破坏), 返回值不再是伤害。
pub const PART_MODE_BREAK: u32 = 2;

/// 游戏自己的"弱点"门槛: 肉质 >= 45(近战 main+0x17890C `cmp r7, #45`, 远程 main+0x178928 `cmp r1, #45`)。
pub const WEAK_HITZONE: u8 = 45;
