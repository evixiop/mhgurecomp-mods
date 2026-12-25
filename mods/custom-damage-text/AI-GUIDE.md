# AI 二次开发指南

本文件给后续接手的 AI / 开发者一个最短上下文：哪些是定稿、改哪里、不能破坏什么、
怎么验证。深入细节再读 `docs/` 对应分册。仓库级规则（目录约定、公共构建环境、
`scripts/mod.py`、禁止事项）在仓库根的 [`AGENTS.md`](../../AGENTS.md)，先读那份。

## 1. 先建立事实

| 事实 | 值 |
| --- | --- |
| 游戏 | MHGU 1.4.0 国际版，title `0100770008DD8000` |
| main build id | `FB08F1D20FD1204FE7070672777F869B` |
| 加载器 | Forge 2.0.0（声明 2.0.0，显示名 `Custom Damage Text`，面向 MHGURecomp 内置 Forge 2.0.0 及 Forge 2.0.0+ 加载器） |
| 插件 ABI | ARMv7-A / ARM 模式 / soft-float / PIC / `panic = "abort"` / `no_std` |
| Rust | nightly + `rust-src`，`build-std = core, alloc` |
| 插件版本 | `0.6.0`（视觉、性能、全武器肉质与 TrueType 字体全面优化）；发布 NRO 与 SHA-256 见 `BUILD-MANIFEST.json` / `SHA256SUMS` |
| 原版 NRO | 65536 B，SHA-256 `f4c9d57e…aea4`，只作逆向研究对象 |
| 字体 | Noto Sans SC Medium TrueType (`glyf`) 子集（SIL OFL 1.1，name 6,989 字符含完整 GB2312 全部 6,763 简体汉字 / num 95 字符）；中文菜单字体 `custom-damage-text-cjk.ttf`（460 字符） |
| 当前测试 | 224 个离线测试通过；**没有实机验证**（含任务内统计与复盘、伴生整合/同部位累加、精确上下文识别、远程/壳招式、中文菜单、TrueType 飘字与近战弱点显示） |

地址约定：`plugin+X` = 插件相对地址 = 文件偏移；`main+X` = 游戏 main 模块相对地址。
不要混用。

`docs/ARCHITECTURE.md`、`HIT_PATH.md`、`RENDER.md`、`INIT.md` 描述的是**原版 NRO**（以及
0.4.x 按原版逐指令重建的版本）；0.5.0 的模块、数据结构和菜单都不同，以源码头注释、
本文和 `docs/EVIDENCE.md` 为准。

## 2. 源码地图与修改入口

| 想改什么 | 改哪里 | 注意 |
| --- | --- | --- |
| 游戏偏移（hook 入口、命中对象字段、全局） | `plugin/src/game.rs` | 插件里唯一写偏移的地方；改动要同步 `docs/EVIDENCE.md` 和 `tests/test_dmgtext_game.py`（它还核对 `game.rs` 与 `scripts/dmgtext_emu.py` 的同名常量） |
| 装 hook、入口指令字核对 | `plugin/src/hooks.rs` | 不用 `#[forge::hook]`；每条记录 128 B 静态存储，见 §3 |
| 命中捕获（命中分发 / 会心肉质 / 部位伤害 / 精确上下文缓存） | `plugin/src/hit.rs` | 游戏线程；`AFFINITY (main+0x17885C)` 读取全武器真实整数肉质，3 个判定构建入口写入 128 槽 2 路无锁原子缓存 `CTX_CACHE`（2 KB `.bss`，纯整数零 VFP） |
| 命中队列 | `plugin/src/queue.rs` | 单生产者单消费者，64 槽 × 18 字（含 `MoveCtx`），生产者不等待 |
| 相机抓取与投影 | `plugin/src/camera.rs` | 只认视口渲染里的相机提交；主相机按虚表 `main+0x1730D0C` 识别，绘制端按序号缓存 `view·proj`，兜底兼容 16:10 / 21:9 |
| 样式、配色、排版与缓动 | `plugin/src/style.rs` | 6 档 `Tone`（弱点/非弱点 × 会心/不会心/负会心）、`ToneVisible` 独立开关、2 套内置配色预设（原生/曙光）、`Stacked`/`Inline` 排版、`SplitStyle`（完整默认/紧凑）、`BurstMode`（逐跳紧凑/伴生整合/同部位累加）、五属性强调色、自适应描边与新锐旧透衰减；不读菜单语言 |
| 飘字：生命周期、缓存与描边 | `plugin/src/popup.rs` | 单飘字字号恒定且按签名缓存测量宽度（汉字字号固定本机/他人两档，紧凑拆分 `(12+3)` 与高频角标走数字字体）；独立 16 槽折名缓存（不因退让级联失效）、首次锁锚防视差互撞、避中心安全区扇形排布、分层微阴影/描边、新锐旧透 + 全局不透明度（默认 95%）、优先批量快速退让与高频自适应压缩 |
| 任务内统计、实时悬浮窗与上一局复盘 | `plugin/src/hunt_stats.rs` | 绘制线程运行、零堆分配、零新 hook；只读轮询 `DEPART (main+0x188AD90)` 检测任务阶段: 怪物死亡/进入结算时冻结伤害累计但保留本局数据与悬浮窗, 只在回到集会所(任务对象空闲)时归档上一局 + 输出 `[dmgtext] hunt_stats ...` 日志并清空本局数据；不读 `menu_language` / `crate::text`（属于 `POPUP_SIDE`） |
| 菜单 | `plugin/src/menu.rs` | 顶部快捷栏 + 6 个带框可折叠分类面板（`tree_node_ex` `Framed \| SpanAvailWidth`，零新增 FFI）+ 底部维护栏；条件展开子项、中英文分离对齐列宽、内置预设高亮；标签全部来自 `text.rs`，仅留顶层节标题与字体缺失提示两段 ASCII |
| 菜单文字（中 / 英） | `plugin/src/text.rs` | 两张表一一对应；控件 ID `###custom_damage_text_<名字>` 两表相同；改了中文要跑 `scripts/build_menu_font.py` |
| 中文菜单字体 | `common/forge/menu_font.rs`（共用，本模组不改）、`assets/custom-damage-text-cjk.ttf`、`release/.../romfs/nativeNX/custom_damage_text/` | 只在菜单 push/pop 之间用；缺失时菜单退回英文 |
| 设置与持久化 | `plugin/src/config.rs` | `savedata:/custom_damage_text.ini`；范围常量 `(最小, 最大, 默认)` 菜单和解析共用；`menu_language`（菜单语言）与 `language`（招式名语言）是两个独立键；见 `docs/CONFIG-PERSISTENCE.md` |
| 文件读写 | `plugin/src/files.rs` | 经 `MtFile` 虚表自己调用；所有失败都变成返回值 |
| 诊断日志 | `plugin/src/diag.rs` | 只在绘制线程输出：每帧最多 8 行命中，每 5 s 一行统计 |
| 招式键与精确上下文查名 | `plugin/src/names.rs` | 五层合并（`user_names.tsv` `ctx:` / 16 位 `key` > `user_names.tsv` `@原名` > 用户修改过的 `move_names.tsv` > 内置 `ACT_OVERRIDES` / `EXACT_MOVES` > 内置 `MOVES`）；零 `Box::leak`，支持菜单热重载 |
| 内置招式表 / 速查表 | `plugin/src/moves.rs`、`release/.../MOVE-NAMES.md` | **生成物**，由 `scripts/dmgtext_moves.py` 从 `data/move_names.tsv` + `data/exact_moves.tsv` 生成，不要手改；发布包自带注释模板 `user_names.tsv`（默认生效 0 条） |
| 招式名与壳源表 | `data/move_names.tsv`、`data/exact_moves.tsv`、`data/shell_specs.json` | 904 条 FNV 兜底键 + 1,381 条精确上下文招式（883 HDP + 498 HDS，40 张活跃壳虚表），0 缺失中文；改完运行 `dmgtext_actions.py exact` / `dmgtext_moves.py` |
| 狩技名 | 游戏 `hunterArtsData` + 中英文 GMD（不入库副本） | `dmgtext_actions.py apply-arts` 把官方基名写进 `move_names.tsv`；需要 `MHGU_EXTRACTED` |
| 动作表（1026 条 HDP 记录） | `data/action_catalog.tsv` | 生成物：按武器 → 普通 → 风格 → 狩技排序 |
| 语言检测 / 强制语言 | `plugin/src/lang.rs` | `nn::oe::GetDesiredLanguage` 的 GOT 槽 `main+0x183822C`，只对 1.4.0 成立 |
| 可读性检查 | `plugin/src/mem.rs` | `svcQueryMemory` |
| 入口、每帧调度、时钟 | `plugin/src/lib.rs` | `Owned<T>` 是只归一个线程的全局；`DeltaTime` 按微秒累积，一帧最多算 250 ms |
| 字体 | `plugin/assets/NotoSansSC-Medium.otf`（源）、`plugin/assets/dmgtext-{name,num}.ttf`（子集）、`release/.../romfs/nativeNX/dmgtext/`（安装用） | 用 `scripts/dmgtext_font.py` 重新生成，见 §4 |

## 3. 不能破坏的约束

1. **`mhgu-forge` 锁 `=2.0.0`**。通过 `common/forge/plugin_init.rs` 在 `forge_onLoad` 中写入
   `2.0.0` 与显示名 `"Custom Damage Text"`；仅面向 Forge 2.0.0+ / 新版 MHGURecomp。
2. **detour 在调原函数之前不碰 VFP 寄存器**。游戏 hard-float，插件 soft-float；相机提交的
   第 5 个参数在 `s0`。所以不用 `#[forge::hook]`（它在函数体前多调一次
   `forge_hook_getContext`），detour 是普通 `extern "C"` 函数、只做整数运算。
   `tests/test_dmgtext_plugin.py` 的 `Hooks` 逐条指令检查。
3. **hook 记录留 128 B**。`forge_hook_create` 经 sret 写出 `Hook` 结构体（Forge 2.0.0 为 24 B），
   每条记录保留 128 B 静态存储留足冗余。
4. **偏移只在 `game.rs`，并且有证据**。新地址写进 `docs/EVIDENCE.md`（入口、指令字、调用者），
   `tests/test_dmgtext_game.py` 用 `memory.bin` 复核；`ENTRY_WORDS` 核对不过时插件不启用。
5. **hook 路径不加锁、不自旋、不写日志、不碰文件、不用浮点**。跨线程的数据只有 `queue` 和
   `camera` 的快照（原子量）；`Owned<T>` 必须注明归哪个线程。
6. **插件里不能 panic**。处理游戏内存、文件内容、用户配置的代码不用
   `unwrap` / `expect` / 可能越界的下标。
7. **`plugin/src/moves.rs` 按键严格升序且不重复**（运行时二分查找），由
   `data/move_names.tsv` 生成，不要手改。
8. **命中对象的 9 个键字段偏移和顺序固定**：`u8@0x6C, u8@0x57, u16@0x9C/0xA6/0xA8/0x40/0x52,
   u32@0x94/0x98`，共 20 字节。注意 `cAttackHit::setup` 从 `rec+0x30`（`HunterArtGen`）写入 `hit+0x9C`（不是 `rec+0x04` 动作值），且当 `rec+0x25 == 1`（或 `setupShell` `rec+0x20 == 1`）时强制将 `hit+0x6C` 清零为 `0`。
9. **`Enabled` 只控制绘制**。队列照常清空，诊断日志照常输出。
10. **字体路径固定**：`app:/nativeNX/dmgtext/dmgtext-num.ttf`、`dmgtext-name.ttf`；只用默认配置
    加载（不传 `ImFontConfig` / 字形范围）。缺名字字体时退回 Forge 字体、名字只显示英文。
    中文菜单字体 `app:/nativeNX/custom_damage_text/custom-damage-text-cjk.ttf` 由 `common/forge/menu_font.rs`
    在同一个 `forge_onImGuiInit` 里随后加载，只给菜单用，与这两只无关。
11. **一条飘字的字号一生不变**。ImGui 1.92 按整数字号分别光栅化字形；要加新字号或动画，先用
    `scripts/dmgtext_bench.py` 量，见 `docs/PERFORMANCE.md`。
12. **发布 NRO 的包名是 `custom_damage_text`**（`Cargo.toml` 的 `package.name` 决定文件名）。
13. **菜单语言与招式名语言互不影响**：`menu_language` 只给 `menu.rs` 选表，飘字一侧（`popup.rs` /
    `lang.rs` / `names.rs` …）不读它；菜单开关只写 `menu_language`，`Name language` 只写 `language`；
    `Reset to defaults` 保留 `menu_language`。`tests/test_menu_text.py` 静态检查，
    `test_dmgtext_plugin.MenuLanguage` 在模拟器里检查。
14. **飘字视觉清晰度与高频防遮挡约束**：
    - 招式名固定跟随打点显示（不增加额外边缘招式条或招式名位置开关）；默认排版为上下堆叠 + 微阴影描边
      （`outline = 1`，仅 1 次右下轻影，细/粗档对招式名与物属后缀自动降一档）+ 95% 全局不透明度（命中
      220 ms 后平滑衰减至 0.62 余韵层透出刀光；队友/随从字号 ×0.78、透明度 ×0.72 且不抢占退让本机飘字）。
    - 物理/属性拆分默认展示完整格式 `(物:12/属:3)`（`SplitStyle::Full`），同时在菜单保留紧凑 `(12+3)`
      切换；单选顺位保持「完整」在前、「紧凑」在后。
    - 高频连击链路不得回退：独立 16 槽折名缓存（不因退让级联复读）、首次有效投影锁锚防视差互撞、避中心
      安全区向上/两侧扇形排布、横向扩散封顶、局部超 6 条按视觉优先级批量 180 ms 快速退让，以及三种高频模式
      （`逐跳紧凑` / `伴生整合` / `同部位累加`）仅影响飘字绘制、绝不改写实际伤害、任务统计或诊断日志。
15. **Forge 菜单分层与美观约束**（呼应仓库根 `AGENTS.md` §3.15）：
    - 保持「顶部快捷栏（启用 / 中文菜单 / 测试飘字 / 六连预览 / 字体缺失置顶提醒）+ 6 个全宽带框可折叠分类面板
      （`tree_node_ex` `Framed | SpanAvailWidth`，带稳定 `###custom_damage_text_sec_*` ID；仅「基础与高频显示」
      默认展开，其余 5 面板默认折叠；展开「配色与预设」/「任务统计」后内部「自定义颜色与显示」/「本局实时统计」
      默认展开实现一键直达）+ 底部维护栏（恢复默认经分隔线隔离在底栏 + 同行垂直居中存档状态）」。
    - 保持按需条件展开与统一对齐：所有滑块/选色条/输入框统一 `12.0 em`；单选行与预设行列宽按中/英文及两级树缩进
      分别校准（`LABEL_COL_ZH_EM` / `LABEL_COL_EN_EM` + 子项缩进增量），避免 `SameLine` 标签重叠；物属格式与
      拆分字号仅在开启拆分时展开，连击折名仅在招式名非关闭时缩进展开；淡入/淡出统一采用毫秒（`ms`）量纲，
      以同行 `toggle_slider`（`[x]` + 扣除复选框宽度后与 12em 右齐边的毫秒滑块 + 标签；取消勾选原地显示柔灰
      关闭说明）与上方停留时长/上升距离/不透明度滑块严丝合缝对齐；调整字号、配色、预设或动效（含停留时长/上升距离/淡入淡出）时保持自动实时预览；内置预设（原生/曙光）
      命中当前配色时同步蓝底高亮；高频模式下方动态展示单行模式说明；不新增 ImGui FFI 符号。

## 4. 常见任务

### 改招式名 / 补新键

1. 编辑 [`data/move_names.tsv`](data/move_names.tsv)：每行 `key  source  en  zh`，`source` 是
   `signature`（特色招式）或 `plain`（普通攻击），决定菜单 `Signature moves` 时显不显示。
2. 运行 `python scripts/dmgtext_moves.py`（`--check` 只检查；旧命令 `dmgtext_actions.py rust` 转调它）。
3. 只想在游戏里试一下：直接改发布目录的 `romfs/nativeNX/dmgtext/move_names.tsv` 后重启游戏。
   正式改动要回写 `data/move_names.tsv`，否则下次生成会覆盖发布目录里的表。
4. 要用游戏数据补新键：设置 `MHGU_EXTRACTED` 后运行 `python scripts/dmgtext_actions.py table`
   （已有的非空 `en` / `zh` 不会被覆盖），再运行第 2 步。

### 修改/新增狩技名

狩技行和普通招式一样直接改 `data/move_names.tsv`，再运行 `python scripts/dmgtext_moves.py`。
想把所有狩技行恢复成游戏的官方基名：设置 `MHGU_EXTRACTED` 后运行
`python scripts/dmgtext_actions.py apply-arts`（会覆盖狩技行的 `zh`）；
`python scripts/dmgtext_actions.py hunter-arts` 只打印游戏的 178 条狩技，不写文件。

### 用诊断日志补表 / 查键

1. Forge 菜单打开 **Diagnostic log**。
2. 每次命中输出一行 `[dmgtext] hit dmg=… key=<16 位十六进制> fields=<9 个字段> en="…" zh="…"`
   （每帧最多 8 行，多出的计数）；每 5 s 一行统计（相机状态、飘字数量、丢失条数）。
   命中行还带 `frame=` / `t=`（入队帧号、插件毫秒时钟，紧跟 `dmg=`）、`at=` 命中点 XYZ（读不到为 `-`）、
   `target=` 部位伤害的目标对象地址，`zone=` 为真实整数物理肉质（固定伤害或超 8 部位为 `-1`）。
   都是 hook 本来就有的值，诊断日志不增加任何内存查询
   （`Hooks.test_a_hit_costs_bounded_memory_queries`、`Diagnostics.test_diagnostics_add_no_memory_queries` 会数）。
3. 把 `key=` 后面的值作为新行的 `key` 写进 `data/move_names.tsv`。
4. `python scripts/dmgtext_moves.py key <fields= 后面那段>` 从字段复算键，并显示当前表里的名字。

### 新增一个 hook

1. `game.rs` 加入口常量，在 `ENTRY_WORDS` 写它的第一条指令字。
2. `docs/EVIDENCE.md` 写证据，`tests/test_dmgtext_game.py` 加断言，`scripts/dmgtext_emu.py` 加同名常量和场景。
3. 照 `hit.rs` / `camera.rs` 的写法写 `extern "C"` detour，经 `hooks.rs` 安装；调原函数前只做整数运算。
4. `tests/test_dmgtext_plugin.py` 的 `Hooks` 覆盖 VFP、参数原样传递和返回值。
5. 新导入的 Forge 符号要能在加载器里找到（打包脚本会跑 `scripts/re/forge_loader_check.py`，缺符号时直接失败）。

### 重新生成字体

```powershell
python scripts/dmgtext_font.py plugin/assets/NotoSansSC-Medium.otf --install
python scripts/dmgtext_font.py --check
```

输出 TrueType `glyf` 轮廓的 `plugin/assets/dmgtext-{name,num}.ttf`（CFF/OTF 源字体会自动经 `Cu2QuPen`
转换，确保 ImGui `stb_truetype` 可正常渲染），并复制到 `release/.../romfs/nativeNX/dmgtext/`。
名字字体默认覆盖**完整 GB2312 全部 6,763 简体汉字** + 表内字符与中文标点/罗马数字（共 6,989 字符，含 95 个可打印 ASCII；加 `--minimal` 仅打表内字符），数字字体覆盖这 95 个 ASCII 字符。缺字或非 `glyf` 时脚本直接报错。任意 TTF/OTF/TTC：
`python scripts/dmgtext_font.py path\to\MyFont.ttf --install`。

### 改菜单文字 / 新增菜单项

1. `plugin/src/text.rs` 的 `Text` 加字段，`EN_TEXT`（只能 ASCII）和 `ZH_TEXT` 同时加；控件标签写
   `<文字>###custom_damage_text_<名字>`，两张表的 ID 必须相同。
2. `menu.rs` 从 `t.<字段>` 取标签，不要再写硬编码的 `##` 标签。
3. 中文有新字时运行 `python -B scripts/build_menu_font.py`，再 `--check`（测试也会跑）。
4. `tests/test_menu_text.py` 的 `IDS` / 表长度同步更新。

### 修改设置项

`config.rs` 里同时改 `Settings`、`DEFAULT`、`clamped`、`parse` 和写盘格式，`menu.rs` 加控件，
`docs/CONFIG-PERSISTENCE.md` 同步文件格式；`tests/test_dmgtext_plugin.py` 的 `Config` 覆盖读写、
夹取、防抖和失败分支。

## 5. 验证清单

```powershell
# 1. 构建(仓库根; 编译后 NRO 同步进 release/Custom-Damage-Text/)
python scripts/mod.py build custom-damage-text

# 2. 生成物与源表一致(本目录)
Set-Location mods/custom-damage-text
python scripts/dmgtext_moves.py --check
python -B scripts/build_menu_font.py --check   # 中文菜单字体覆盖 text.rs, release/ 已同步

# 3. 全量测试
$env:MHGU_EXTRACTED = "D:\...\extracted\mhgu_1.4.0"   # 可选; 默认取仓库根 extracted/mhgu_1.4.0
$env:DMGTEXT_REBUILT = "$PWD\plugin\custom_damage_text.nro"
python -m unittest discover -s tests -p "test_*.py" -v

# 4. 刷新发布目录的清单与 SHA256SUMS(会再跑一遍测试)
python scripts/dmgtext_package.py --skip-build
```

`release/Custom-Damage-Text/` 入库，`SHA256SUMS` 必须与目录内容一致。打包脚本在算哈希前把
发布目录里的文本文件统一成 LF（与 `.gitattributes` 的 `eol=lf` 一致），所以 Windows 检出的 CRLF
副本不会让校验和与入库内容对不上。

## 6. 已知未完成 / 风险

1. **没有实机验证**：投影约定、攻击者判定、伤害数字是否等于扣血、savedata 写入都来自静态分析和
   Unicorn 模拟；`docs/EVIDENCE.md` 文末逐条列出。
2. **精确上下文与 FNV 兜底**：1,381 条 HDP+HDS 记录（含 40 类远程/炮击/瓶爆/猎虫/猎猫/道具/攻城壳）逐条精确识别且 0 缺失中文；未经过 3 个构建入口的判定仍回退 904 条 FNV 兜底表，详见 `docs/ACTIONS.md`。
3. **偏移只对 1.4.0 国际版成立**，含语言检测的 GOT 槽、玩家管理器与 40 张壳虚表。
4. **字体是 Noto Sans SC 子集（SIL OFL 1.1）**，发布时随包附带 `LICENSE-Fonts.txt`；
   不要把它标成 CAPCOM 派生资源。
5. **空槽位与非攻击判定**：`we05` 是 MHGU 1.4.0 的空槽位；无攻击判定的纯增益/回避类狩技或无瓶能量刃本身不创建判定框。
6. **构建中间产物不入库**：仓库根共享 `target/`、`plugin/*.nro` 由仓库根 `.gitignore` 排除。
7. **狩技表只对 1.4.0 国际版成立**：`hunterArtsData.rHunterArtsData` 的 25 字节记录和
   GMD 槽位偏移是实测结构；其他版本要先核对 `--version` 与记录数。

## 7. 仓库与发布约定

本插件是 switch 仓库的一个功能目录（`mods/custom-damage-text/`），**不再是独立仓库**：

- **构建与打包工具链是公共的**：仓库根 `.cargo/config.toml`（含共享 `target-dir = "target"`）、`rust-toolchain.toml`、`common/forge/`（目标描述、`switch32.ld`、`build.rs`）与 `common/mhgu/forge_build.py`。`plugin/` 下只放 `Cargo.toml` / `Cargo.lock` / `src/` / `assets/`，不要再拷一份 `.cargo/`、`link/`、`build.rs`，也不再产生各自的 `plugin/target/`。
- **没有 CI / GitHub Release**：子目录里的 `.github/` 不会生效，已移除；不要再加回来。
- **入库**：源码、文档、数据表、字体构建资产，以及 `release/Custom-Damage-Text/`
  下的全部成品（NRO、字体、名称表、`BUILD-MANIFEST.json`、`SHA256SUMS`、`FONT-BUILD.json`）。
- **不入库**：仓库根共享 `target/`、`plugin/*.nro`、仓库根的 `extracted/`。
- **模组目录名是 `Custom-Damage-Text`**（不带 `-MHGU` 等游戏后缀，整个仓库都只针对 MHGU 1.4.0）。
- **许可**：代码/文档/Python 工具 MIT，见 `LICENSE`；第三方组件与游戏资源见
  `THIRD-PARTY-NOTICES.md`。Noto Sans SC 子集按 SIL OFL 1.1 发布，
  `original/damage_text_original.nro` 是 CAPCOM 派生资源，不是 MIT/OFL。
- **发版**：更新 `plugin/Cargo.toml` 版本和 `CHANGELOG.md` → `python scripts/mod.py build
  custom-damage-text` → `python scripts/dmgtext_package.py --skip-build` → 提交 release 目录。

## 8. 历史与归档

- `docs/ARCHITECTURE.md` 等四份逆向报告：原版 NRO 的地址与行为，0.4.x 重建版据此逐指令复刻；
  0.5.0 起插件结构不再与之对应。
- `docs/archive/REVERSE-NOTES.md`：早期阶段笔记，部分结论已被 `docs/ARCHITECTURE.md` §11 推翻。
- `docs/archive/PLUGIN-README.md`：早期重建工程说明。
- `reverse/deps/`：`mhgu-forge` 1.4.1 等 crate 源码副本，便于离线阅读。
