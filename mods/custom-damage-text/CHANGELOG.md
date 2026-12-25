# Changelog

本项目遵循 [Semantic Versioning](https://semver.org/)；格式参考
[Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/)。

## [0.6.0] - 2026-12-07

全面优化视觉审美、渲染性能、全武器肉质准确性与字体格式；以下结论均来自静态分析、离线测试与 Unicorn 模拟器，**未实机验证**。

### Fixed

- **字体格式修复（CID-keyed CFF → TrueType `glyf`）与完整 GB2312 扩展**：`scripts/dmgtext_font.py` 自动经 `Cu2QuPen` 将
  `NotoSansSC-Medium.otf` 转为确定性 TrueType `glyf` 轮廓并裁去未使用的 GSUB/GPOS 字形，修复 Switch
  Forge 2.0.0 与 MHGURecomp 的 `stb_truetype` 无法渲染 CID-keyed CFF 字体的问题；`dmgtext-name.ttf`
  默认覆盖**完整 GB2312 全部 6,763 简体汉字** + 招式表字符与常用标点/罗马数字（6,989 字符，2.13 MB，保留 `--minimal` 最小子集选项），
  确保玩家自定义改名不出现 `□` 缺字框；`dmgtext-num.ttf` 为 16 KB（95 ASCII 字符）。
  `tests/test_dmgtext_font.py` 改为严格校验 `glyf` 且不含 `CFF ` 并断言完整 GB2312 覆盖。
- **全武器物理肉质与弱点判定修复**：将仅覆盖远程弹丸的 hook `main+0x178660` 替换为全武器（猎人近战/远程/猎虫/特殊近战、猎猫、随从）共用的 `AFFINITY (main+0x17885C)`，按游戏弱点特效逻辑逐指令计算精确整数物理肉质（`WEAK_HITZONE = 45`），固定伤害（炮击/榴弹瓶/爆弹）不误标弱点；全程纯整数、零 VFP、零游戏虚函数调用。
- **五属性码映射修复（`TYPE_DAMAGE` 龙 `8` ↔ 冰 `9`）**：经反汇编核对 `main+0x159FF3C` 属性强化表、`main+0x2ACFB8` 武器属性位、`main+0x176C60` 龙气活性与全部 5 条命中路径的 `TYPE_DAMAGE` 分支，修正此前 `DMG_TYPE_ICE = 8` / `DMG_TYPE_DRAGON = 9` 写反的 Bug（实际为 `8 = 龙 / 9 = 冰`），解决复盘与紧凑拆分着色中龙属性武器误显为冰、冰属性误显为龙的问题。
- **狩猎统计总伤封顶校准（消除斩杀溢出、死后命中与 1 HP 锁血虚高）**：在 `PART_DAMAGE` / 毒 / 爆破前读取怪物当前 HP（`enemy_param+0x370`）并扣除本帧待结算部位伤（`+0x488[0..8]`）与残血待结算毒伤（`+0x5D66`），在统计层将单次有效计伤封顶于怪物剩余血量，并按怪物指针追踪击杀线以拦截骑乘/超特不可死动作帧期间的 1 HP 锁血重复计伤（回血 > 1 自动解除）；物理/属性/打点/怒态统计均基于同一有效伤害保持严格守恒，飘字画面本身仍保留原始未封顶伤害数字。
- `lib.rs::advance_clock` 过滤非有限 `+Inf` 帧时长。

### Added

- **6 档语义命中配色与视觉层次**（新增 `plugin/src/style.rs`）：保留弱点/非弱点 × 会心/不会心/负会心 6 档独立自定义与开关（默认全部开启），
  原生风格默认为 **弱点（会心）**（红色 `#FF3B30`，×1.20）、**弱点（不会心）**（粉红 `#FF7EB6`，×1.05）、
  **弱点（负会心）**（鲜紫 `#B45CFF`，×0.95）、**非弱点（会心）**（淡金 `#FFF0A6`，×1.12）、
  **非弱点（不会心）**（纯白 `#FFFFFF`，×1.00）、**非弱点（负会心）**（钢蓝 `#4E82D6`，×0.92）。
- **2 套默认配色预设 + 可增删自定义预设 + 7 项配色条与独立开关**：内置 **原生风格 / 曙光风格**
  两套默认预设（不可删除，均含招式名颜色：原生 `#F4F6FA` / 曙光 `#E2E4E8`）；支持在配色方案中自由新增或删除最多 16 套自定义预设（可选名称、留空自动编号，按 `[presets]` 7 色格式持久化并兼容旧 6 色格式，
  `恢复默认` 保留已保存的自定义预设）；默认展开的 `自定义颜色与显示` 顶部首行为 `招式名` 配色条（样式与下方 6 档伤害颜色完全一致：左侧勾选框与招式名显示双向同步 + 同行 RGB 选色器），随后为 6 档伤害 RGB 及独立显示开关，取消勾选某档即隐藏对应飘字且不影响队列与诊断日志，
  以 6 位十六进制与 `show_*` 开关写入 `[colors]` 节并完全兼容 0.5.0 旧配置文件。
- **双排版模式与自适应描边**：默认 **上下堆叠**（招式名轻盈居于伤害数字正上方，数字居中锚定 3D 命中点），
  一键可切回 **左右并排**；亮色字配同色系深墨描边、极暗/黑色字自动改配浅灰白描边。
- **六连预览（Burst preview）、测试飘字与样式/动效自动预览**：点击六连预览会先清空之前的预览飘字，按自定义颜色顺序同屏叠出已勾选档位并固定停留 **4 秒**；调整字号（总字号 / 伤害数字字号 / 招式名字号）、单档颜色、招式名颜色或点击任意默认/自定义配色预设（支持重复点击同一预设）时自动在屏幕居中弹出 **1 秒** 实时预览（单档调色精准预览对应档位、点击预设同屏预览全部已勾选档位，连续拖动时原地续期不闪烁不刷屏，停手 1 秒后淡出）；调整停留时长或上升距离时按新参数从头播放完整上浮预览。
- **高频武器清晰度与防遮挡全面升级**：
  - **独立折名缓存**：将同招式连击折叠状态从旧飘字淘汰中解耦（16 槽 `MoveFoldCache`，同目标单步 320 px 轨迹链式跟随，彻底修复局部拥挤退让导致的恶性反折叠复读与大跨度突进/贯通折名失效），招式名固定跟随打点显示。
  - **三种高频模式（`burst_mode`）**：`逐跳紧凑`（默认，首次投影锁锚防突进/转视角视差互撞、避中心安全区向上/两侧扇形排布、修复开拆分横向扩散无封顶 Bug、默认上升距离 36 px、局部舒适上限 6 条 + 视觉优先级批量 180 ms 快速退让 + 高频自适应停留压缩）、`伴生整合`（95 ms 内双剑饿狼等伴生低伤追击附着主数字 `[+N]`，减少半数同屏跳字）、`同部位累加`（220 ms 内同怪物同部位同弱点连续伤害原地累加并标 `xN`）。
  - **物属拆分完整/紧凑切换（`split_style`）**：默认展示完整格式 `(物:12/属:3)` / `(P:12/E:3)`，并在菜单支持切换紧凑格式 `(12+3)`（纯 ASCII 复用数字字体零 CJK 图集开销 + 火水雷冰龙五属性着色，单条宽度压缩约 65%）。
  - **分层微阴影描边与新锐旧透视觉层级**：描边升级为 `无 / 微阴影（默认，仅 1 次右下轻影）/ 细 / 粗`，细/粗档对招式名与物属后缀自动降一档防糊屏；新增全局 `不透明度` 滑块（40–100%，默认 95%），实战飘字 220 ms 后平滑衰减至 0.62 余韵层透出背后刀光，队友/随从透明度 ×0.72 且不抢占退让本机飘字。
- **高频武器打点聚焦与连击折名优化**：
  - 新增 **连击折叠重复招式名（`fold_burst_names`，默认开启）**：同攻手在 600 ms / 320 px 窗口内连续打出同名招式（含双剑乱舞/连斩等多键同名连段及远程/瓶爆）时，仅首击与招式名淡出/过期后的刷新击显示招式名，其余连击紧贴打点仅绘制伤害数字；切换招式、队友攻击或远距离目标互不误折，可在 Forge 菜单独立开关并持久化至 `[display] fold_burst_names`。
  - `Stacked` 模式升级为数字盒与上方招式名盒分离的 **T 形精确两盒包围**，后续伤害数字可利用宽招式名下方两侧空隙紧贴打点排布，不再被整块招式名矩形推飞。
  - `pick_slot` 改为**打点中心限幅紧凑环绕簇**（1~3 击沿打点中轴紧贴纵向排布，高频连击由近到远对称环绕并严格封顶扩散半径，保留共同清晰期上升防追尾检测）；淡出中的旧飘字（淡出因子 `< 0.45`）自动让出槽位，局部簇超过 8 条非退场飘字时平滑启动最旧飘字 220 ms 加速淡出，持续高频倾泻下新伤害及时回到打点正中。
- **屏幕边缘安全夹取**：贴近视口边界的飘字自动收进安全留白内，避免被裁切出画外。
- 兜底相机支持 16:10 / 21:9 带鱼屏比例，同时继续拦截方形阴影贴图、偏移/过小/正交视口。
- **个人自定义招式名系统（四层合并 + 批量改名 + 游戏内热重载 + 武器速查表）**：
  - 新增可选个人覆盖文件 `romfs/nativeNX/dmgtext/user_names.tsv`（发布包仅附带模板 `user_names.example.tsv`，永不自带 `user_names.tsv`，更新模组不覆盖用户配置）；
  - 支持 `@原名 = 新名字` / `@原名 = 新英文 | 新中文` / `@原名<TAB>新英文<TAB>新中文` 一行批量改掉同招式全部关联 `key`（解决多段招式分散 12~83 个键的问题），同时支持 16 位 `key` 精确覆写（`key = 新名` 与 4 列 TSV，优先级高于 `@原名`，新增未知 key 默认归为特色招式）；
  - Forge 菜单提供 **加载默认名称表（Load default names）** 与 **加载自定义名称表（Load custom names）** 按钮，重写 `names.rs` 为零 `Box::leak` 缓冲区，点击即可实时切换默认表（跳过 `user_names.tsv`）或热重载 `user_names.tsv`、即时刷新屏幕上活飘字的文字与测量宽度缓存并持久化 `name_source`，按钮正下方立刻显示 4 秒彩色反馈提示（生效条数 / 文件缺失 / 格式无效），底部运行状态同步展示；
  - `scripts/dmgtext_moves.py` 自动生成按 14 类武器分组的速查表 `release/Custom-Damage-Text/MOVE-NAMES.md`（标注跨武器重名招式与精确 key）。
- **统一字号默认与防误触恢复默认**：总字号（`size`）、伤害数字字号（`number_size`）、招式名字号（`name_size`，基准 24 px 保持原默认视觉比例）三项统一为 `50–200%`、默认均为 `100%`；点击「恢复默认」后先在原地展开内联二次确认（「确认恢复」红底危险按钮 + 「取消」按钮，折叠顶层节自动取消），确认后才执行重置并显示 4 秒完成提示。
- **屏幕调试显示与空挥/空放狩技诊断日志（实时查看与一键复制改名模板）**（新增 `plugin/src/debug_hud.rs` 及 `PLAYER_HIT_APPLY` `main+0x2B72D4` / `SHELL_HIT_SETUP` `main+0x4A2790` / `PROWLER_HIT_APPLY` `main+0x113729C` 三个纯整数 hook）：覆盖猎人近战、近战狩技、17 处 `0x2B7520` 狩技壳（樱花延迟剑气、大剑地裂斩、大锤/长枪/斩斧/双剑/狩猎笛/操虫棍狩技壳等，在 `hit+0x70` 补写玩家指针及片手 `hit+0x98` 修正之后捕获）、全部 `uShell` 弹道/炮击/弓箭/瓶爆/狩技壳与本机猎猫近战/狩技（排除 NPC 随从），同时通过调用前后 `active`/`seq` 对比过滤 `rec == 0` 提前返回并兼容大锤 `0x2B7510` 场景。开启「屏幕调试显示（空挥/命中）」后无需命中怪物即可查看当前武器/动作编号、16 位 `KEY`、中英文招式名、收录状态、动作值、全部 9 个哈希字段与最近 6 条连招记录；支持在菜单实时调整横纵坐标（`debug_x` / `debug_y` 0..100%）与缩放大小（`debug_size` 50..200%）并持久化至 `[debug]`。开启「诊断日志」后（即使关闭屏幕调试显示）同样捕获空挥/空射/空放狩技，并输出 `[dmgtext] swing ...` 及可直接复制修改的 `[dmgtext] user_names.tsv: KEY = EN | ZH` 与 `[dmgtext] move_names.tsv: KEY<TAB>source<TAB>EN<TAB>ZH` 格式行（每帧上限 8 条、同 `seq` 500 ms 去重）；两者均关闭时三个空挥 hook 零内存查询开销。
- **狩猎统计新增怒态输出占比（对应挑战者技能收益）**：在 `note_affinity_zone` 单次范围检查中合并读取 `enemy_param+0x518` 怒态字节（仅 `== 1` 计为怒态，排除 `== 2` 疲劳态与小型怪，与挑战者判定 `main+0x8172C` / `0x69538` 完全一致，常规命中零额外 `svcQueryMemory` 查询）；游戏内悬浮窗紧凑附在标题行尾部（`怒 XX.X%` / `Enr XX.X%`，不增加额外行高），Forge 菜单复盘在弱点行下方新增对称的 `怒态 / 非怒` 命中与伤害占比行，日志 `[dmgtext] hunt_stats hitzone` 追加 `enraged=...`；菜单中文字库 `custom-damage-text-cjk.ttf` 同步补入「怒」字（共 461 字符）。
- 离线测试增至 227 项：新增五属性码（`5..9` 含龙 `8`/冰 `9`）、斩杀溢出/同帧多段/死后残留/1 HP 锁血/回血/爆破封顶、怒态输出占比（含排除疲劳与小型怪、HUD/菜单/日志与有界内存查询检查）等回归测试。

### Changed

- **汉字招式名字号锁定本机/他人两档**（不随会心/弱点档位翻倍烘焙 CJK 图集），实测 4 人 6 击/秒场景仅 104 个不同字形光栅。
- **单飘字文字测量宽度按布局签名缓存**：正常生命周期内仅首帧调用 `CalcTextSizeA`，后续帧降为 0 次。
- **动画曲线与高频多段防重叠优化**：50 ms 二次缓出利落淡入、三次缓出上浮、末尾 28% 二次平滑淡出；防重叠升级为 5 列 35 槽精确 2D 包围盒网格与上升期防追尾检测。
- **相机顺序锁序列号缓存**：同一快照下跳过重复的 4×4 矩阵乘法。
- **Forge 菜单整体重构与紧凑分层布局**：由原本 48+ 行的长平铺页面升级为「**顶部快捷栏**（启用 / 中文菜单 / 置顶测试飘字与六连预览 / 字体缺失告警）+ **6 个全宽带框可折叠分类面板**（`tree_node_ex` `Framed | SpanAvailWidth`，零新增 Forge FFI 符号，带稳定 `###` ID 切换中英文保持展开状态；仅「基础与高频显示」默认展开，首屏缩至约 14 行，大幅减少手柄与鼠键滚屏）+ **底部维护栏**（恢复默认 + 同行垂直居中存档状态）」。按需条件展开从属项（物理/属性拆分下缩进显示物属格式与字号；开启招式名后缩进显示连击折名开关），高频模式新增动态单行说明，内置预设（原生/曙光）同步当前激活蓝底高亮，名称语言与词库状态就近归入「招式名与词库」面板，单选列宽按中英文两级树缩进分别校准防重叠；菜单中文字体同步更新为 459 字符。

## [Unreleased]

### Added

- Forge 菜单中文 / 英文切换：文字表 `plugin/src/text.rs`（控件 ID `###custom_damage_text_*`），
  `中文菜单` / `Chinese menu` 开关；新配置键 `[menu] menu_language`（0 英文 / 1 中文，默认 1，追加在最后）。
  与招式名语言 `language` 相互独立；`Reset to defaults` 保留菜单语言。**中文显示未实机验证**。
- 中文菜单字体 `romfs/nativeNX/custom_damage_text/custom-damage-text-cjk.ttf`（Noto Sans SC 子集，
  SIL OFL 1.1，207 字符）及 `OFL.txt`；`scripts/build_menu_font.py` 生成 / `--check`。缺字体时菜单退回英文。
- `tests/test_menu_text.py`（13 项）与 `test_dmgtext_plugin.MenuLanguage`（8 项）；离线测试 131 → 152。
- 诊断日志的命中行增加：`frame=` / `t=`（入队时的帧号和插件毫秒时钟，紧跟在 `dmg=` 后面，行尾被
  Forge 的 512 字节缓冲区截掉时也还在；相邻两行相减就是两次命中隔了几帧、几毫秒）、`at=` 命中点 XYZ
  （读不到为 `-`；非有限或绝对值 ≥ 1e6 的浮点显示 `#` 加十六进制）、`target=` 部位伤害的目标对象地址。
  都是 hook 本来就拿到的值，不多读游戏内存：一次命中仍是 4 次可读性查询。队列每条 14 → 16 字。**未实机验证**。
- 离线测试 155 → 160：`Diagnostics` 新增命中点与目标、命中点不可读、垃圾浮点、帧号 / 时间位置、
  诊断开着时查询次数五项。

### Changed

- 同一处连续命中（贯通弹、多段攻击）的伤害数字改为**纵向分行**：新飘字第一次画出时，从命中点那一行
  往下找第一行与已画飘字不重叠的（最多 4 行，行距 = 本机会心数字字号 × 0.9），先打的在上；行号定下后
  不再变。替代原来按出队序号轮转的 5 列横向错位（错位只有 0.45 字号，3 位数字仍然叠在一起）。
  字号集合与 `AddText` 次数不变。**未实机验证**。
- 离线测试 152 → 155：`Popups` 新增同点分行、空行复用、远处不分行三项。
- 菜单控件 ID 由 `##dmgtext*` 改为 `###custom_damage_text_*`（ImGui 状态按新 ID 记）。
- 测试发现模式改为 `test_*.py`（`dmgtext_package.py` 与文档），以便包含 `test_menu_text.py`。

### Removed

- `data/hunter_arts.tsv` 及发布目录里的副本：178 行与游戏 `hunterArtsData` 表 + 中英文 GMD
  逐行一致。`apply-arts` / `catalog` 改为直接读游戏数据（需要 `MHGU_EXTRACTED`）；
  `hunter-arts` 只打印游戏的狩技表，去掉 `--check` / `--rebuild`。
- `data/action_names_zh.json`、`data/action_names_zh.tsv` 及发布目录里的副本，以及 `zh-tsv`：
  49 条社区译名在生成 `moves.rs` 时没有改变任何一行，其中 8 条与官方名冲突。
  `data/move_names.tsv` 现在是唯一需要人工维护的名字表。
- 没有任何脚本或测试引用的 `data/moves_table.json`、`move_names_table.tsv`、`_hdp_records.tsv`、
  `_hdp_summary.json`、`_template_names.json`、`weapon01_msg.txt`。

### Changed

- `table` 不再整表覆盖：保留 `move_names.tsv` 已有的非空 `en` / `zh` 和游戏数据里没有的键，
  只补新键和空单元格，狩技行直接套用官方基名。
- `action_catalog.tsv` 的 `display_zh` 取 `move_names.tsv` 里该键的中文，与游戏显示一致。
- 字体字符集改从 `move_names.tsv` 收集，替代两张已删除的表。
- 离线测试 134 → 131：删掉针对已删除表的用例，新增“`table` 重建不丢已有名字”“单表是唯一名字表”两项。

## [0.5.0] - 2026-11-23

插件整体重写；以下结论都来自静态分析和 Unicorn 模拟器，**未实机验证**。

### Changed

- 模块重新划分：`game`（唯一写游戏偏移的地方）、`hooks`、`hit`、`camera`、`queue`、`popup`、
  `names`、`config`、`files`、`menu`、`diag`、`lang`、`mem`。hook 路径只做整数运算，不加锁、
  不写日志、不碰文件；查名字、绘制、日志、配置都移到绘制线程。
- 每个游戏偏移的证据写进 `docs/EVIDENCE.md`，`tests/test_dmgtext_game.py` 用 `memory.bin` 复核。
- 装 hook 前核对五个入口的第一条指令；对不上（版本不对或已被别的插件改写）时不启用，菜单显示
  `Not active`。
- 菜单与设置：`Move names`（Off / Signature moves / All moves）、`Show hits from other hunters and
  companions`、`Name language`、`Size (%)`、`Name size (%)`、`Duration (ms)`、`Rise (px)`、
  `Outline`（None / Thin / Thick）。设置改存 `savedata:/custom_damage_text.ini`，值都是整数。
- 配色新增负会心（蓝灰）；会心字号 ×1.15，其它来源的伤害 ×0.8；只有猎人的攻击显示招式名。
- 一条飘字的字号一生不变，动画只动位置和透明度；时钟按 `DeltaTime` 累积微秒，暂停时停住，
  一帧最多算 250 ms。
- 运行时只读 `move_names.tsv`：非空字段覆盖内置值，新键直接新增；超过 512 KB、不是 UTF-8 或
  没有有效行时整份忽略。`hunter_arts.tsv`、`action_names_zh.tsv` 仍随包附带，只在生成阶段使用。
- 诊断日志改为每次命中一行 `hit … key=… fields=…`（每帧最多 8 行），每 5 s 一行统计。
- `plugin/src/moves.rs` 改由 `scripts/dmgtext_moves.py` 生成（`dmgtext_actions.py rust` 转调它），
  新增 `key` 子命令从日志字段复算招式键。
- 字体改为 `plugin/assets/NotoSansSC-Medium.otf` 的 Noto Sans SC Medium 子集（SIL OFL 1.1），
  覆盖 611 个名字字符和 95 个 ASCII 数字字符；发布包附带 `LICENSE-Fonts.txt`。
- `data/action_catalog.tsv` 按武器 → 普通招式 → 风格招式 → 狩技排序，新增
  `weapon_en` / `weapon_zh` / `category` / `style` 列；`catalog` / `hunter-arts` 支持 `--check`。
- 测试改为 134 个：`test_dmgtext_plugin.py`（在 Unicorn 里运行插件 NRO）与
  `test_dmgtext_game.py`（偏移复核）取代原来的差分、渲染、配置测试。
- `dmgtext_package.py` 在算哈希前把发布目录的文本文件统一成 LF，源码哈希也按 LF 计算，
  Windows 检出的 CRLF 副本不再让 `SHA256SUMS` 与入库内容对不上。
- 发布 NRO 从 167936 B 降到 110592 B。

### Added

- `data/hunter_arts.tsv`：178 条可维护的狩技名称表（`weapon / family / tier / en / zh`），
  按武器、招式组、等级排序；`hunter-arts` 只校验，`--rebuild` 才从游戏数据重建。
- `apply-arts`：用 `hunter_arts.tsv` 的官方基名批量校正 `move_names.tsv` 的狩技行；本次已
  校正 215 行（Ground Slash→拖刀斩、Moonbreaker→碎月斩、Ripper Shield→盾锯、
  Trance Slash→变形斜斩等）。
- `data/action_names_zh.tsv`：由 `action_names_zh.json` 生成，也是字体字符来源。
- 菜单 `Test popup` 依次生成普通 / 弱点 / 会心 / 负会心四种样例。

### Removed

- 柔光描边与弹出缩放、查不到名字时的资源路径探测（`probe`）、`Number size` 设置。
- 0.4.x 的 `savedata:/damage_text.ini` 不再读取（也不删除）。
- `test_dmgtext_port.py`、`test_dmgtext_render.py`、`test_dmgtext_config.py`；不再与原版 NRO
  做逐调用差分。

### Fixed

- hook 记录溢出：`forge_hook_create` 按加载器版本写出 64 B（1.4.1）或 24 B（1.5.0）的 `Hook`，
  旧写法栈上只留 24 B，在 1.4.x 加载器上会冲掉保存的 `lr`。现在每条记录留 128 B 静态存储。
- 读不了的配置文件（非 UTF-8、过大）不再被覆盖。

## [0.4.1] - 2026-11-04

### Removed

- 移除第三方字体后备、第三方字体构建路径和对应发布变体；发布包只包含从游戏字形转换的
  `dmgtext-name.ttf` 与 `dmgtext-num.ttf`。
- 移除对应的字体源文件、许可文件、打包参数和文档说明。

### Changed

- 原生名字字体按当前单表重新生成，字符数从 547 收紧到 537。
- 测试调整为 61 个。

## [0.4.0] - 2026-11-04

### Added

- GitHub 发布形态：MIT LICENSE、第三方许可说明、CI/Release 工作流、
  Dependabot、Issue 表单、PR 模板、`.editorconfig` / `.gitattributes`。
- `CONTRIBUTING.md`、`SECURITY.md`、`CODE_OF_CONDUCT.md` 和面向 GitHub 的 README。
- 补全片手剑、重弩的官方招式名与中文名；`weapon_names.json` 增加未使用的 `we05`
  和无判定框表的轻弩 `we06`。

### Changed

- 招式表合并为**单表**：`data/move_names.tsv` 是唯一编辑来源，`plugin/src/moves.rs` 是唯一
  运行时表；删除 `plugin/src/actions.rs` 和双表查询。
- 362 个签名键 + 468 个普通攻击键（覆盖 662 条记录），共 830 个唯一键。
- 原版表优先：重叠键不再生成第二份普通攻击名，修复 `Valor Counter`（太刀 `刚·气刃斩Ⅰ`）、
  `Adept Slash`（`一文字斩`）、`Spirit Rushing Slash` 等跨武器/跨表串名。
- 普通攻击精度按普通攻击记录单独统计：67% 与离线标注一致，89% 至少匹配基础招式。
- 测试增至 63 个；新增单表排序/唯一性、原版表优先、TSV/Rust 同步和单次二分查找测试。

## [0.3.0] - 2026-11-04

### Added

- MHGU 1.4.0 国际版 Forge 插件：命中时显示 `[招式名] 数字 !`。
- 会心红色 + `!`、弱点黄色、普通白色；字号/时长/上升距离可调。
- 原版 362 条特色招式名 + 新建的 672 条普通攻击名。
- 系统语言跟随与英文/中文强制切换。
- 原生字形 name/num 字体与发布包。
- Forge 菜单与 `savedata:/damage_text.ini` 配置持久化。
- 53 个离线测试：Unicorn 差分、字体、动作表、渲染和配置持久化。
- 逆向文档：架构、命中路径、渲染、初始化、动作表、配置持久化、构建说明。

### Known limitations

- 尚未在模拟器或真机上实机测试。
- 普通攻击名约 71% 完全正确，91% 至少同一基础招式。
- `we05` 是 MHGU 1.4.0 的空槽位；`we06` 轻弩没有 `pl_we06_hitdata`，射击不在动作表里。
- 配置持久化和语言检测偏移只在 MHGU 1.4.0 国际版上验证。
