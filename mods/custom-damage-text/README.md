# Custom Damage Text — MHGU 自定义伤害飘字

Monster Hunter Generations Ultimate（MHGU 1.4.0 国际版）的 Forge 伤害飘字插件：
打中怪物时在命中点飘出 `招式名 伤害`，支持 6 档独立自定义配色与显示开关（原生风格默认：弱点红/粉红/鲜紫，非弱点淡金/纯白/钢蓝，默认全部启用）；名字和数字使用
Noto Sans SC 字体子集。

本目录（switch 仓库的 `mods/custom-damage-text/`）把逆向研究、Rust 源码、Python 工具、
离线测试、字体构建数据和可安装成品整理成一个可复现的二次开发包。仓库级约定
（目录结构、公共构建环境、`scripts/mod.py`）见 [`../README.md`](../README.md)。

> **状态**：`0.6.0`（高频武器防遮挡与打点清晰度全面升级：链式折名缓存/伴生整合/同部位累加/物属完整与紧凑双格式/微阴影与新锐旧透、任务内实时统计与上一局复盘/日志含**挑战者覆盖率（时长+命中/伤害，自动随暂停/换区停表）、节弹、利刃省斩（拆分技能利刃/双刀自带/刚刃免耗）与磨刀回斩分类（技能/风格自带/武器·狩技·道具）**、怒态输出占比与血量封顶校准、全 94 形态 BDD/3D 骨架校准部位名、毒/爆破异常伤害与物理/属性拆分、精确上下文招式识别、全武器/远程/炮击/瓶爆/猎虫/猎猫全覆盖与 100% 中文补齐、视觉审美、渲染性能、全武器肉质、TrueType 全 GB2312 字库与个人自定义招式名热重载），234 个离线测试全部通过
> （在 Unicorn 里运行插件 NRO、用 `memory.bin` 复核游戏偏移、字体、动作表与 40 张壳虚表）。
> **尚未在模拟器或真机上实机测试**；首次使用请自行确认位置、颜色和名字。

![字体预览（历史）：游戏位图、原生轮廓转换、旧版 Noto 子集对比](fonts/preview.png)

## 关键信息

| 项目 | 值 |
| --- | --- |
| 目标游戏 | MHGU **1.4.0 国际版**，title `0100770008DD8000` |
| main build ID | `FB08F1D20FD1204FE7070672777F869B`（日版 MHXX 不支持） |
| 加载器 | Forge **2.0.0**（声明 2.0.0，显示名 `Custom Damage Text`，面向 MHGURecomp 内置 Forge 2.0.0 及 Forge 2.0.0+ 加载器） |
| 插件 ABI | ARMv7-A / ARM 模式 / soft-float / PIC / `no_std` / `panic = "abort"` |
| 当前版本 | `0.6.0` |
| 测试 | 234 个离线测试通过；**未实机验证**（含挑战者覆盖/节弹/利刃/磨刀来源统计、高频清晰度升级、任务内统计与复盘、怒态输出占比与血量封顶、全 94 形态部位名映射、精确上下文识别、远程/壳招式、中文菜单、TrueType 飘字与近战弱点显示） |
| 许可 | 代码 MIT；字体 Noto Sans SC（SIL OFL 1.1）；游戏资源不属于 MIT，见 [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md) |

## 功能

- 全部十四种武器近战/狩技、通用动作（`com` / `airou_com`）及全部 40 类活跃远程/弹道/炮击/瓶爆/猎虫/猎猫/道具/攻城壳（轻重弩子弹、铳枪炮击/龙击炮、弓箭/曲射/刚射、盾斧榴弹瓶与强属性瓶爆、操虫棍猎虫、猎猫回旋镖与支援行动、攻城设施等）共 **1,381 条精确上下文招式 + 904 条 FNV 兜底键**，**100% 中文化（0 条缺失中文）**；在判定框构建瞬间捕获精确上下文 `(来源, 武器/壳 ID, 表/子槽, 下标, 动作号)`，彻底消除近战键冲突、免疫片手剑刃药修改 `hit+0x98`，并按动作号细分太刀后袈裟斩/侧袈裟斩；仅猎人及本机猎猫攻击显示招式名。
- 名字优先使用游戏自带术语（英文/简中），没有官方名时使用社区标注。
- 按全武器真实物理肉质（近战斩/打加权、远程、猎虫、特殊近战，跳过固定伤害）与会心结果分 6 档独立着色（弱点 / 非弱点 × 会心 / 不会心 / 负会心）：
  默认（**曙光风格**）为弱点（会心，肉质 ≥ 45）→ 绯橙 + `!`（字号 ×1.20）；弱点（不会心）→ 亮金黄（×1.05）；
  弱点（负会心）→ 紫靛（×0.95）；非弱点（会心）→ 玫红 + `!`（×1.12）；非弱点（不会心）→ 纯白（×1.00）；
  非弱点（负会心）→ 沉青蓝（×0.92）；6 档默认全部开启，均可在菜单独立开关与自定义 RGB，亦可一键切回原生风格。
- 招式名与排版：默认**上下堆叠**（招式名固定跟随打点，默认 `100%` = 24 px 柔化不透明度轻盈居于伤害数字正上方，数字锚定 3D 命中点）、**微阴影（Shadow）**（仅 1 次右下轻影，亮刀光下清晰且不糊屏；亦可选无 / 细 / 粗，其中细/粗对招式名与物属后缀自动轻一档），默认上升 **36 px**、全局不透明度 **95%** 且命中 220 ms 后平滑衰减至 **0.62** 余韵半透层透出刀光特效，首次投影锁锚杜绝突进/转视角半空互撞；
  支持三种**高频模式**：**逐跳紧凑（默认，含独立折名缓存杜绝退让级联复读、避中心安全区扇形排布、局部超 6 条按视觉优先级批量 180 ms 退让与高频自适应压缩） / 伴生整合（双剑饿狼等低伤追击附着主数字 `[+N]`，减少 50% 同屏跳字） / 同部位累加（220 ms 内同部位同弱点判定原地累加总伤并标 `xN`）**；物理/属性拆分默认展示 **完整 `(物:12/属:3)`**，并可在菜单切换 **紧凑 `(12+3)`（纯 ASCII 走数字字体 + 五属性着色）**。
- 队友、随从等其它来源的伤害字号 ×0.78、透明度 ×0.72 且不抢占退让本机飘字，可在菜单里关掉。
- **任务内统计数据与上一局复盘**：后台始终自动记录一局狩猎内所有攻击的**打点分布**（弱点/非弱点/固定异常命中与伤害占比、按具体部位与肉质分别统计的明细，覆盖全部 94 种大型怪经游戏 BDD/DTT/3D 骨架校准的具体部位名称如头/左前肢/右前肢/左脚/右脚/尾巴等及小型怪标识、会心/负会心率）、**怒态输出占比**（按游戏挑战者技能同源判定 `enemy_param+0x518 == 1` 记录大型怪怒态下的命中与伤害占比，排除疲劳态与小型怪）、**挑战者覆盖率**（实装挑战者+1/+2/含挑战者二名魂/猎猫挑战者直接读取运行时 Buff 位 `player+0x2840 bit26`，未配时按 `sEnemy` 同区存活发怒大型怪统计潜在覆盖率；同时统计时长覆盖与命中/伤害覆盖，且自动随暂停菜单/换区读盘/回家玉停表）、**节弹（弹药节约 `0x8B`）**（触发率与省弹/瓶数）、**利刃省斩**（严格拆分**技能利刃**含二名魂与多点半耗、**双刀自带 50% 免耗** `hit+0x30 & 0x1000`、**刚刃打磨免耗**三项独立统计，不混算）、**磨刀回斩分类**（按**技能**［刃鳞打磨 / 挑战者的收刀 / 刃鳞+千刃叠加］、**风格自带**［勇气双刀冲刺 GP / 炼金砥石］与**武器·狩技·道具**［千刃龙武器 / 绝对回避【临战】 / 片手刃药 / 操虫棍红虫 / 普通砥石等］区分次数与实际回斩点数）与**物理 / 属性（含火水雷冰龙五属性精准明细）/ 异常（毒、爆破）伤害占比**，并按怪物命中前实时剩余血量在统计层自动封顶（排除斩杀溢出、死后残留命中与骑乘/超特 1 HP 锁血造成的总伤虚高，画面飘字仍保留原始伤害数字）。开启 **游戏内实时统计窗口（In-game stats overlay）** 后在任务内实时悬浮显示（单一整数字号、支持自由调节 X/Y 位置与缩放、技能/磨刀/挑战者行仅在相关或触发时出现无死行、集会所与读盘期间自动隐藏并在调位时提供 3 秒定位预览）；怪物死亡或任务进入结算后不再继续累计伤害，但只要还在任务内（无论怪物是否死亡），本局实时数据与窗口都继续正常显示。只有猎人回到集会所（任务对象空闲）时才把本局归档到 Forge 菜单 **上一局复盘（Last hunt review）** 并输出结构化 Forge 日志（`[dmgtext] hunt_stats ...`），同时清空本局数据供下一局从 0 开始；0 命中直接放弃/重置不会覆盖上一局真实复盘。
- Forge 菜单采用「**顶部快捷栏**（启用 / 中文菜单 / 测试飘字 / 六连预览 + 字体缺失置顶提醒）+ **6 个全宽带框可折叠分类面板**（基础与高频显示默认展开；招式名与词库 / 外观、字号与动效 / 配色与预设 / 任务统计 / 调试与诊断默认折叠）+ **底部维护栏**（恢复默认 + 同行存档状态）」的紧凑布局：首屏展开仅约 14 行、零滚屏即可总览全部模块并随时触发预览；按需条件展开子项（勾选物理/属性拆分时展开物属格式与拆分字号；招式名开启时展开连击折叠重复招式名开关），高频模式下方实时给出单行模式说明，单选行按中英文分别对齐列宽、全部滑块/选色条/输入框统一 12em 宽度。支持独立调节**总字号 / 伤害数字字号 / 招式名字号 / 物理/属性字号**（均为 `50–200%`、默认 `100%`）；内置 2 套默认配色预设（原生风格 / 曙光风格，默认曙光风格且命中当前配色时蓝底高亮，不可删除，均含招式名与 6 档伤害颜色）与最多 16 套自定义预设（支持**一键覆盖保存**、同名保存原地覆盖、当前编辑预设及微调待保存高亮与 4 秒反馈提示）；「配色与预设」展开后内部 **自定义颜色与显示** 默认展开（首行为招式名配色条，左侧勾选框与招式名显示双向同步 + 同行 RGB 选色器，样式与下方「弱点（会心）」等 6 档完全一致）；调整字号、颜色或点击任意默认/自定义预设时自动在屏幕居中弹出 **1 秒** 实时预览（连续拖动原地续期不刷屏，重复点击同一预设同样预览），调整停留时长、上升距离或淡入/淡出开关与滑块（均统一为毫秒单位：`0–500 ms` 淡入时长、`0–2000 ms` 淡出时长，默认 `50 ms` / `300 ms`）时自动从头播放完整上浮预览；提供置顶的 **测试飘字**、**六连预览**（4 秒）以及底栏带内联二次确认的 **恢复默认**，加载默认/自定义名称表后按钮下方即时显示 4 秒彩色反馈提示及名称表状态。
- 调试与诊断：开启 **诊断日志（Diagnostic log）** 后，命中与空挥/空射/空放带攻击判定的狩技及本机猎猫攻击都会写入日志（无需开启屏幕调试显示），并直接附带可复制修改的 `[dmgtext] user_names.tsv: KEY = EN | ZH` 与 `[dmgtext] move_names.tsv: KEY<TAB>source<TAB>EN<TAB>ZH` 格式行；另可开启 **屏幕调试显示（空挥/命中）** 实时在屏幕上查看并自由调节位置与大小。
- Forge 菜单支持中文 / 英文（默认中文，`中文菜单` / `Chinese menu` 开关），与招式名语言相互独立，见下文 [Forge 菜单](#forge-菜单中文--英文)。
- 设置保存到 `savedata:/custom_damage_text.ini`，重启游戏后保持（格式见
  [docs/CONFIG-PERSISTENCE.md](docs/CONFIG-PERSISTENCE.md)）。
- **个人自定义招式名与热切换**：发布包直接自带 `romfs/nativeNX/dmgtext/user_names.tsv`（默认全为注释行、生效 0 条，直接编辑即可生效）与按武器分组速查表 [`release/Custom-Damage-Text/MOVE-NAMES.md`](release/Custom-Damage-Text/MOVE-NAMES.md)；支持 `@原名 = 新名字` 一行批量替换全部关联近战/远程招式、精确上下文 `ctx:XXXXXXXX` 覆写、16 位 `key` 精确覆写，以及 Forge 菜单 **加载默认名称表（Load default names）** / **加载自定义名称表（Load custom names）** 实时切换、热重载并持久化选择；`dmgtext-name.ttf` 已扩充至完整 GB2312 全部 6,763 个简体汉字（共 6,989 字符），自定义改名无需重编字体。
- 发布包使用 Noto Sans SC 子集字体，安装后不需要 Rust/Python。

## Forge 菜单（中文 / 英文）

菜单文字在 [`plugin/src/text.rs`](plugin/src/text.rs) 的英文 / 中文两张表里；控件 ID 是
`###custom_damage_text_<名字>`，两张表相同，切换语言不影响控件状态，也不会和别的插件串在一起。
节标题 `Custom Damage Text` 保持 ASCII。

| 控件 ID（`###` 之后） | English | 中文 |
| --- | --- | --- |
| `custom_damage_text_sec_basic` / `sec_names` / `sec_appearance` / `sec_colors` / `sec_stats` / `sec_debug` | Basic & burst / Move names & tables / Style, size & motion / Colors & presets / Hunt statistics / Debug & diagnostics | 基础与高频显示 / 招式名与词库 / 外观、字号与动效 / 配色与预设 / 任务统计 / 调试与诊断（可折叠分类面板） |
| `custom_damage_text_enabled` | Enabled | 启用 |
| `custom_damage_text_menu_language` | Chinese menu | 中文菜单 |
| `custom_damage_text_others` | Show hits from other hunters and companions | 显示其他猎人和随从的伤害 |
| `custom_damage_text_split_element_damage` | Show physical/element breakdown (experimental) | 显示物理/属性拆分（实验性） |
| `custom_damage_text_split_style_full` / `split_style_compact` | Full (P/E) / Compact (12+3) | 完整 (物/属) / 紧凑 (12+3) |
| `custom_damage_text_names_off` | Off | 关闭 |
| `custom_damage_text_names_signature` | Signature moves | 仅特色招式 |
| `custom_damage_text_names_all` | All moves | 全部招式 |
| `custom_damage_text_burst_mode_compact` / `companion` / `accumulate` | Compact / Attach sub-hits / Accumulate part | 逐跳紧凑 / 伴生整合 / 同部位累加 |
| `custom_damage_text_fold_burst_names` | Fold repeated burst names | 连击折叠重复招式名 |
| `custom_damage_text_name_lang_game` | Game | 跟随游戏 |
| `custom_damage_text_name_lang_en` | English | 英文 |
| `custom_damage_text_name_lang_zh` | Chinese | 中文 |
| `custom_damage_text_layout_stacked` | Stacked | 上下堆叠 |
| `custom_damage_text_layout_inline` | Inline | 左右并排 |
| `custom_damage_text_size` | Size (%) | 总字号 (%) |
| `custom_damage_text_number_size` | Number size (%) | 伤害数字字号 (%) |
| `custom_damage_text_name_size` | Name size (%) | 招式名字号 (%) |
| `custom_damage_text_split_size` | Split damage size (%) | 物理/属性字号 (%) |
| `custom_damage_text_duration` | Duration (ms) | 停留时长 (ms) |
| `custom_damage_text_rise` | Rise (px) | 上升距离 (px) |
| `custom_damage_text_opacity` | Opacity (%) | 不透明度 (%) |
| `custom_damage_text_fade_in` | Fade in | 淡入 |
| `custom_damage_text_fade_in_ms` | Fade-in (ms) | 淡入时长 (ms) |
| `custom_damage_text_fade_out` | Fade out | 淡出 |
| `custom_damage_text_fade_out_ms` | Fade-out (ms) | 淡出时长 (ms) |
| `custom_damage_text_outline_none` | None | 无 |
| `custom_damage_text_outline_shadow` | Shadow | 微阴影 |
| `custom_damage_text_outline_thin` | Thin | 细 |
| `custom_damage_text_outline_thick` | Thick | 粗 |
| `custom_damage_text_preset_native` | Native | 原生风格 |
| `custom_damage_text_preset_sunbreak` | Sunbreak | 曙光风格 |
| `custom_damage_text_preset_name` | Preset name input | 预设名称输入框（可选） |
| `custom_damage_text_preset_add` | Add preset | 新增预设（同名非空预设自动原地覆盖） |
| `custom_damage_text_preset_overwrite` | Overwrite | 覆盖保存（用当前配色原地覆盖该自定义预设，保留原名，满 16 套时仍可用） |
| `custom_damage_text_preset_delete` | Delete | 删除（仅自定义预设，默认 2 套不可删） |
| `custom_damage_text_colors` | Custom colors & visibility | 自定义颜色与显示 |
| `custom_damage_text_show_name` / `custom_damage_text_color_name` | Move name (checkbox + color) | 招式名（左侧显示勾选框 + 同行 RGB 选色条，随配色预设联动） |
| `custom_damage_text_show_*` | 6 per-tier visibility checkboxes | 6 档各自独立显示勾选框（取消勾选即隐藏对应飘字） |
| `custom_damage_text_color_*` | Weakpoint (Crit / Normal / Feeble) / Non-weak (Crit / Normal / Feeble) | 弱点（会心 / 不会心 / 负会心） / 非弱点（会心 / 不会心 / 负会心） |
| `custom_damage_text_test_popup` | Test popup | 测试飘字 |
| `custom_damage_text_burst_preview` | Burst preview | 六连预览 |
| `custom_damage_text_load_default_names` | Load default names | 加载默认名称表 |
| `custom_damage_text_load_custom_names` | Load custom names | 加载自定义名称表 |
| `custom_damage_text_reset` | Reset to defaults | 恢复默认（弹出内联二次确认） |
| `custom_damage_text_reset_confirm` / `custom_damage_text_reset_cancel` | Confirm reset / Cancel | 确认恢复 / 取消 |
| `custom_damage_text_stats_hud` | In-game stats overlay | 游戏内实时统计窗口 |
| `custom_damage_text_stats_others` | Include other hunters & companions | 统计其他猎人与随从的伤害 |
| `custom_damage_text_stats_x` / `stats_y` / `stats_size` | Stats X (%) / Stats Y (%) / Stats size (%) | 统计横坐标 (%) / 统计纵坐标 (%) / 统计大小 (%) |
| `custom_damage_text_stats_log` | Write review to log | 输出复盘到日志 |
| `custom_damage_text_stats_clear` | Clear current stats | 清空本局统计 |
| `custom_damage_text_stats_last` / `stats_current` | Last hunt review / Current hunt (live) | 上一局复盘 / 本局实时统计 |
| `custom_damage_text_diagnostic` | Diagnostic log | 诊断日志 |
| `custom_damage_text_debug_hud` | On-screen debug (whiff / hit) | 屏幕调试显示（空挥/命中） |
| `custom_damage_text_debug_x` | Debug X (%) | 调试横坐标 (%) |
| `custom_damage_text_debug_y` | Debug Y (%) | 调试纵坐标 (%) |
| `custom_damage_text_debug_size` | Debug size (%) | 调试大小 (%) |
| `custom_damage_text_debug_clear` | Clear debug | 清空调试记录 |

没有控件 ID 的说明行同样有中文版本：`Move names` / 招式名、`Name language` / 招式名语言、
`Outline` / 描边、`Not active…` / 未启用…，以及状态行（招式名显示语言、名称表、飘字字体缺失、
设置写盘状态，例如 `Settings: saved` / `设置：已保存`）。

- **配置键 `menu_language`**：`[menu]` 节，0 英文 / 1 中文，默认 1；追加在配置文件最后，旧配置缺这个键时
  用默认值，非法值记一条 warn 后用默认值。菜单开关立即生效，按现有的 1.5 s 防抖写盘。
- **菜单语言与招式名语言相互独立**：`language`（`auto` / `en` / `zh`，`Name language` 单选）只决定
  飘字里的招式名（默认 `zh` 中文；缺名字字体时自动退回英文）；`menu_language` 只决定菜单用哪张表，不影响飘字、招式名和它们的字体。切换其中一个
  不会改另一个。`Reset to defaults` / `恢复默认` 把飘字设置（含招式名语言）恢复默认，但**保留菜单语言**
  （界面偏好；否则英文菜单一点就变回中文）。
- **字体**：Forge 只带拉丁字体，中文菜单用插件自带的
  `romfs/nativeNX/custom_damage_text/custom-damage-text-cjk.ttf`（Noto Sans SC 子集，TrueType `glyf`，
  SIL OFL 1.1；95 个可打印 ASCII + 菜单用到的汉字与全角标点，共 496 字符）。它由
  `scripts/build_menu_font.py` 从仓库的 Noto Sans SC TrueType 子集裁出（裁字逻辑是仓库公共的
  `common/mhgu/menu_font.py`），与飘字的 `dmgtext-name.ttf` / `dmgtext-num.ttf` 无关：三只字体在同一个
  `forge_onImGuiInit` 里按默认参数加载（飘字两只在前），菜单字体只在本节的 push/pop 之间使用，
  字号固定为 Forge 菜单基准字号。
- **字体缺失**：选了中文但找不到菜单字体（或图集还没重建）时，菜单画英文表，并在中文开关下方显示一行
  `Chinese font custom-damage-text-cjk.ttf missing; menu shown in English.`。
- **未实机验证**：中文菜单的实际显示（字形、字号、图集重建时机）只在 Unicorn 模拟器里检查过。

## 安装

成品在 [`release/Custom-Damage-Text/`](release/Custom-Damage-Text/)（入库）。先关掉模拟器，
在仓库根运行：

```powershell
python scripts/mod.py install custom-damage-text   # 拷到 ../Windows-MHGURecomp/mods/Custom-Damage-Text/
```

手动安装时把 `Custom-Damage-Text/` 整个放进对应 title 的 mod 目录，最终结构：

```text
<mods>/0100770008DD8000/Custom-Damage-Text/
├─ MOVE-NAMES.md                      按武器分组的招式名与 key 速查表
├─ romfs/nativeNX/plugins/custom_damage_text.nro
├─ romfs/nativeNX/dmgtext/            飘字字体与招式名表
│  ├─ dmgtext-name.ttf                完整 GB2312 + 表字符 (6,989 字符)
│  ├─ dmgtext-num.ttf
│  ├─ move_names.tsv                  默认运行时表
│  └─ user_names.tsv                  个人改名文件（默认全注释，直接编辑生效）
└─ romfs/nativeNX/custom_damage_text/ 中文菜单字体
   ├─ custom-damage-text-cjk.ttf
   └─ OFL.txt
```

玩家自定义招式名直接编辑 `user_names.tsv` 即可（支持 `@原名 = 新名字` 批量改名、精确上下文 `ctx:XXXXXXXX` / 16 位 `key` 覆写及菜单内「加载默认名称表 / 加载自定义名称表」实时切换与热重载；更新模组目录前请注意先备份个人改名）；完整操作步骤见 [release/Custom-Damage-Text/README.zh-CN.md](release/Custom-Damage-Text/README.zh-CN.md)。源码维护默认招式名则编辑 `data/move_names.tsv` 并运行 `scripts/dmgtext_moves.py`。

Forge 需单独安装。完整安装步骤、菜单说明、语言设置和卸载方式见
[release/Custom-Damage-Text/README.zh-CN.md](release/Custom-Damage-Text/README.zh-CN.md)。

> 不要只复制 NRO 而漏掉字体，也不要在 mod 目录里多套一层文件夹。
> 本插件不能与 `damage_numbers_capture.nro`（damage numbers r25）同时使用。
> 从 0.4.x 升级：旧的 `savedata:/damage_text.ini` 不再读取，设置需要在菜单里重新调一次。

## 从源码构建

需要 Rust nightly + `rust-src`（仓库共享工具链 `mhgu.forge_build` 直接完成编译与 ELF→NRO 打包，不需要安装 `cargo-mhgu-forge` 或 devkitARM）。
目标描述、链接脚本、`build.rs` 和 cargo 配置是仓库公共的（`common/forge/`、仓库根
`.cargo/config.toml` 与 `rust-toolchain.toml`），本目录不再放副本。

```powershell
rustup toolchain install nightly --component rust-src

# 仓库根: 编译并转 NRO，同步进 release/Custom-Damage-Text/ 并打包 dist/
python scripts/mod.py build custom-damage-text
```

改了名称表、字体或要刷新清单时，在本目录生成完整发布目录：

```powershell
python -m pip install -r requirements.txt
python scripts/dmgtext_moves.py                  # data/move_names.tsv -> plugin/src/moves.rs + 发布目录的 move_names.tsv + MOVE-NAMES.md
python -B scripts/build_menu_font.py             # 改了 plugin/src/text.rs 的中文后重新裁菜单字体(--check 只检查)
python scripts/dmgtext_package.py --skip-build   # 发布目录 + 测试 + 哈希清单
```

`mhgu-forge` 的 `=2.0.0` 版本锁不要去掉，防止后续 2.x 升级无意抬高版本下限。
完整工具链、字体/招式表再生成和排错见 [docs/BUILD.md](docs/BUILD.md)。

## 测试

在本目录运行：

```powershell
python -m pip install -r requirements.txt
python -m unittest discover -s tests -p "test_*.py" -v
```

解包数据默认取仓库根的 `extracted/mhgu_1.4.0`，可用 `MHGU_EXTRACTED` 覆盖；没有时
`test_dmgtext_game.MainImage` 和依赖 HDP/字体/GMD 的用例会自动跳过。插件测试默认运行发布目录里的
NRO，测新构建时：

```powershell
$env:DMGTEXT_REBUILT = "$PWD\plugin\custom_damage_text.nro"
python -m unittest discover -s tests -p "test_*.py" -v
```

测试分组与跳过规则见 [tests/README.md](tests/README.md)。`tests/test_menu_text.py` 静态检查菜单文字表、控件 ID、字体接线、`menu_language` 与 `language` 的独立性，并运行 `build_menu_font.py --check`；菜单语言的运行时行为在 `test_dmgtext_plugin.MenuLanguage`（模拟器）。

## 目录结构

| 路径 | 内容 |
| --- | --- |
| [`docs/`](docs/) | [EVIDENCE](docs/EVIDENCE.md)（游戏偏移的证据）、[BUILD](docs/BUILD.md)、[CONFIG-PERSISTENCE](docs/CONFIG-PERSISTENCE.md)、[PERFORMANCE](docs/PERFORMANCE.md)、[ACTIONS](docs/ACTIONS.md)；原版 NRO 的逆向报告 [ARCHITECTURE](docs/ARCHITECTURE.md)、[HIT_PATH](docs/HIT_PATH.md)、[RENDER](docs/RENDER.md)、[INIT](docs/INIT.md) |
| [`plugin/`](plugin/) | Rust 源码，可直接 `cargo forge build`；`src/moves.rs` 是生成的内置招式表，`assets/` 是构建用字体 |
| [`scripts/`](scripts/) | Python 工具：招式表、动作表、字体、Unicorn 模拟器、NRO 逆向、打包 |
| [`tests/`](tests/) | 离线测试：在 Unicorn 里运行插件 NRO、游戏偏移复核、字体、动作表 |
| [`data/`](data/) | 招式名源表、狩技表、动作目录、键冲突、官方/中文名映射、HDP 模板、武器名与操作说明 |
| [`fonts/`](fonts/) | 字体构建元数据、预览与历史字体 |
| [`reverse/`](reverse/) | 反汇编、符号、重定位、字符串、游戏侧 hook 反汇编、`mhgu-forge` 源码副本 |
| [`original/`](original/) | 原版 65536 字节 NRO，逆向研究对象（游戏派生资源） |
| [`release/`](release/) | 可安装成品 `Custom-Damage-Text/`（入库），由 `mod.py build` / `dmgtext_package.py` 更新 |
| `../../extracted/` | 仓库根的解包游戏数据，**不入库** |

## 它怎么工作

```text
游戏线程(hook)                                      绘制线程(Forge 每帧回调)
命中分发 main+0x170968 ─┐
  会心肉质 main+0x17885C │
  部位伤害 main+0x9D6F8 ─┼─ hit.rs ── 命中/空挥队列 ───┐
  类型分量 main+0x9D8B4  │                              │
  中毒更新 main+0xA2664  │                              │
  爆破触发 main+0xAAC54  │                              │
  近战/狩技 main+0x2B72D4│                              ├─ popup.rs + style.rs + debug_hud.rs: 查名字 → 投影 → 画字/调试面板
  弹道/壳   main+0x4A2790│                              │
  猎猫近战 main+0x113729C┘                              │
视口渲染 main+0xB8909C ─┐                               │
  相机提交 main+0x885844 ┴─ camera.rs ── 相机快照(缓存) ┘
```

- 游戏偏移只写在 `plugin/src/game.rs`，每一项的证据在 [docs/EVIDENCE.md](docs/EVIDENCE.md)，
  `tests/test_dmgtext_game.py` 用 `memory.bin` 复核。装 hook 前逐个核对十八个入口的前两条指令，
  对不上（版本不对或已被别的插件改写）就不启用，菜单里说明原因。三个判定构建 hook 会在无锁原子缓存
  `CTX_CACHE` 中记录精确上下文（未知怪物壳 1 次虚表读即跳过，不碰浮点），调试记录仅在开启
  「屏幕调试显示」或「诊断日志」时写入队列。
- 招式查表采用**精确上下文优先 + FNV-1a 64 兜底**双层架构：优先命中 1,383 条 `EXACT_MOVES`（及太刀 18 条 `ACT_OVERRIDES`），无上下文时回退 906 条 `MOVES`（9 字段 20 字节 FNV-1a 64，已修正 `rec+0x25 == 1` 清零与 `rec+0x30 → hit+0x9C` 并覆盖 `setupShell`），运行时二分查找。另支持毒（`Poison`/`毒`）与爆破（`Blast`/`爆破`）异常伤害飘字（始终显示名称），以及实验性物理/属性拆分显示开关（`split_element_damage`，覆盖火/水/雷/冰/龙五属性，开启后显示 `总伤害(物:物理/属:属性)`，并可通过 `split_size` 独立调节拆分字号）。
- hook 里只做整数运算，不加锁、不写日志、不碰文件；查名字、投影、绘制、写日志、读写配置都在绘制线程上。

模块划分见 [plugin/README.md](plugin/README.md)；原版 NRO 的逆向见 [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)。

## 数据、字体与版权

- 招式名的源表是 [`data/move_names.tsv`](data/move_names.tsv)（`key / source / en / zh`）；改完运行
  `python scripts/dmgtext_moves.py`，生成编译进 NRO 的 `plugin/src/moves.rs` 和发布目录里的
  `move_names.tsv`。`moves.rs` 是生成物，不要手改。
- 狩技名直接取游戏的 `hunterArtsData` 表和中英文 GMD，不另存副本；
  `python scripts/dmgtext_actions.py apply-arts` 把官方基名写进 `move_names.tsv` 的狩技行。动作表
  [`data/action_catalog.tsv`](data/action_catalog.tsv) 按武器 → 普通 → 风格 → 狩技排序。
- name/num 字体是 **Noto Sans SC Medium** 经 `Cu2QuPen` 转换的 TrueType (`glyf`) 子集（SIL OFL 1.1），
  确保 Switch Forge 2.0.0 与 MHGURecomp 的 `stb_truetype` 正常光栅化；源文件是
  `plugin/assets/NotoSansSC-Medium.otf`；发布包附带 `LICENSE-Fonts.txt`。
- 游戏资源与游戏文本版权归 CAPCOM 所有；本项目与 CAPCOM 无关联。再分发游戏派生数据前
  请自行确认权利，或只分发源码并在本地生成数据与测试基准。
- 完整的第三方组件、字体和 Python 依赖许可见
  [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md)。

## 已知限制

1. **没有实机验证**：投影约定、攻击者判定、伤害数字是否等于扣血、savedata 写入都来自
   静态分析和 Unicorn 模拟；[docs/EVIDENCE.md](docs/EVIDENCE.md) 文末列出了未实机验证的结论。
2. **精确上下文与 FNV 兜底**：通过 `PLAYER_HIT_APPLY` / `SHELL_HIT_SETUP` / `PROWLER_HIT_APPLY` 捕获精确上下文后，1,383 条 HDP+HDS 记录（含 40 类远程/炮击/瓶爆/猎虫/猎猫/道具/攻城壳）逐条 100% 消歧且 0 缺失中文；若某个特殊路径未经过上述三个入口，仍自动回退至 906 条 FNV 兜底表，详见 [docs/ACTIONS.md](docs/ACTIONS.md)。
3. **偏移只对 1.4.0 国际版成立**（含语言检测用的 GOT 槽与 40 张壳虚表）；入口指令字对不上时插件不启用。
4. **空槽位与非攻击判定**：MHGU 1.4.0 没有 `we05` 武器槽；纯增益/回避/未触发反击类狩技或无瓶能量刃本身不创建判定框，不会显示飘字。
5. **Noto 字体的行高/字宽与原生字形不同**：换字体后飘字的视觉位置可能有少量偏移。

## 参与贡献

开发入口、不能破坏的约束、常见任务和验证清单见 [AI-GUIDE.md](AI-GUIDE.md)；
仓库级规则见 [`../../AGENTS.md`](../../AGENTS.md)。提交前请阅读
[CONTRIBUTING.md](CONTRIBUTING.md)，并遵守 [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)。
安全问题请按 [SECURITY.md](SECURITY.md) 私下报告。

## 致谢

- [Fexty12573/forge-rs](https://github.com/Fexty12573/forge-rs)：Forge 加载器与
  `mhgu-forge` crate（MIT）。
- [lick-mee/mhgu-hd-hunter-font](https://github.com/lick-mee/mhgu-hd-hunter-font)：
  字体解码/采样思路参考（MIT）。
- 社区 HDP 模板与动作值索引的作者。

## 许可证

代码、文档和 Python 工具以 [MIT License](LICENSE) 发布。字体按 SIL OFL 1.1 发布；
游戏资源和第三方组件适用各自许可，详见 [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md)。

## English summary

A Forge plugin for **Monster Hunter Generations Ultimate 1.4.0 (international)** that shows
floating `move name damage` popups at the hit point, coloured by critical / weak hitzone / feeble,
plus poison/blast status damage popups and an experimental physical + element split display toggle.
The runtime is Rust (`no_std`, ARMv7-A soft-float) and hooks eleven game functions; every game
offset lives in `plugin/src/game.rs` with its evidence in `docs/EVIDENCE.md`.

- **Install**: copy [`release/Custom-Damage-Text/`](release/Custom-Damage-Text/) into the
  title's mod folder, or run `python scripts/mod.py install custom-damage-text` from the repo root.
- **Build**: `python scripts/mod.py build custom-damage-text` from the repo root (Rust nightly,
  `rust-src`; shared build config & ELF→NRO toolchain live in `common/forge/` and `common/mhgu/forge_build.py`).
- **Test**: `python -m unittest discover -s tests -p "test_*.py" -v`
  (offline suite; game-data tests skip when `../../extracted/mhgu_1.4.0` or `MHGU_EXTRACTED` is missing).
- **Settings**: `savedata:/custom_damage_text.ini` (0.4.x's `damage_text.ini` is no longer read).
- **Menu**: English / Chinese Forge menu (`menu_language`, default Chinese, bundled font
  `romfs/nativeNX/custom_damage_text/custom-damage-text-cjk.ttf`); independent of the move-name
  `language`. Chinese menu rendering is not verified on hardware.
- **License**: code is MIT; fonts are Noto Sans SC subsets under SIL OFL 1.1; game assets
  are not. See [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
- **Status**: `0.6.0`, 224 offline tests passing (high-frequency burst clarity: chained fold cache, edge move ticker, companion sub-hit attach, same-part accumulation, compact/full element split, layered shadow & age-based dimming; in-quest hunt statistics with live overlay + previous-hunt review/log; exact-context recognition across 1,383 melee/ranged/shelling/phial/kinsect/prowler moves + 906 FNV fallback keys, 0 missing Chinese names; poison/blast damage popups), experimental, not yet verified on hardware or live gameplay.
