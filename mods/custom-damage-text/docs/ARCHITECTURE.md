# Custom Damage Text (MHGU) 逆向总报告

> **版本说明**: 本文和 HIT_PATH / RENDER / INIT 三个分册描述的是**原版 NRO**, 以及 0.4.x 按原版逐指令
> 重建的插件(`render.rs` / `state.rs` / `probe.rs`、224 B Entry、与原版的逐调用差分测试)。
> 0.5.0 起插件已重写, 模块、数据结构、菜单和配置都不再与本文对应: 现行结构见
> [../plugin/README.md](../plugin/README.md), 游戏侧偏移的证据见 [EVIDENCE.md](EVIDENCE.md)。

> 说明: 本文记录原始 NRO 的地址与行为; 为便于对照重建版, 控件/日志标签统一写作
> `##dmgtext` / `[dmgtext]`。原始二进制的字符串转储保留在 `reverse/`。
>
> 对象: `original/damage_text_original.nro`(原版 65536 字节, 来源 GameBanana mod 727751),
> SHA-256 `f4c9d57e064cdf15a5e6ebebe7d97e87fe5644359078aa2313ffe7488e3aaea4`;
> 当前重建版见 `release/Custom-Damage-Text/romfs/nativeNX/plugins/custom_damage_text.nro`,与原版的有意差异见 §13。
> 目标游戏: MHGU 1.4.0 国际版,main build id `FB08F1D20FD1204F…`;加载器 Forge 1.4.1
> 地址约定: `plugin+X` 为插件相对地址(等于文件偏移);`main+X` 为游戏 main 模块相对地址。
>
> 分册(逐指令证据与伪代码): [HIT_PATH.md](HIT_PATH.md) 命中→入队 · [RENDER.md](RENDER.md) 绘制 · [INIT.md](INIT.md) 初始化/菜单/语言 · [ACTIONS.md](ACTIONS.md) 普通攻击名表 · [BUILD.md](BUILD.md) 构建/测试 · [PERFORMANCE.md](PERFORMANCE.md) 重建版的成本模型。
> 本文是定稿; [archive/REVERSE-NOTES.md](archive/REVERSE-NOTES.md) 是早期阶段笔记,其中若干结论已被推翻(见 §11)。
> 二次开发入口与约束见 [../AI-GUIDE.md](../AI-GUIDE.md)。

## 0. 结论速览

- 插件用 **Rust nightly + mhgu-forge 1.4.1**(forge-rs)编译,armv7-a ARM 模式、soft-float ABI。原版源码模块为 `lib / moves / state / lang / probe / render`;重建版另加 `mem / config / names`(重建版路径见 `plugin/src/`)。
- 插件挂 5 个游戏函数。命中时,它把 **命中对象前 0xB8 字节 + 位置/伤害/肉质等** 拼成 224 字节快照,写入 64 项环形队列。每帧再用抓到的 **相机 view/proj 矩阵** 把命中点投影到屏幕上,在 ImGui 背景层画出带三层描边的 `[招式名] 数字 [!]`。
- 招式名表有 830 个唯一键(362 签名 + 468 普通攻击),键是 9 个命中对象字段的 **FNV-1a 64**,运行时二分查找。语言由游戏语言和主机语言自动判断,也可以在菜单强制指定。
- **已产出可编译的 Rust 重建工程**(`plugin/`)。它与原版做了差分模拟比对:同一组场景下,日志、菜单控件、文字测量和每一次 AddText 调用全部逐项一致(§10)。

## 1. 构建链与加载契约

| 项 | 内容 |
|---|---|
| 工具链 | Rust nightly + `rust-src`,`build-std = core, alloc`,自定义 target `armv7a-none-eabi.json`(仓库公共, 在 `common/forge/`;os=switch,PIC,panic=abort,软浮点,`+v8,+crc,+crypto`) |
| 框架 | `mhgu-forge` / `-sys` / `-rt` / `-macros` **1.4.1**(源码副本在 `deps/`) |
| 链接 | 原版用 devkitARM `arm-none-eabi-gcc` + `switch32.ld`。重建工程改用 Rust 自带的 `rust-lld`,`--hash-style=sysv`,**无需安装 devkitARM**。动态段与原版同构 |
| 打包 | `cargo forge build --release`(cargo-mhgu-forge 1.4.1):编译后由纯 Rust 代码把 ELF 转成 NRO |
| 加载 | Forge 扫描 `app:/nativeNX/plugins/*.nro`,经 `nn::ro::LoadModule` 载入,依次调用 `forge_onLoad → forge_onInit → forge_onImGuiInit`,之后每帧调用 `forge_onImGuiRender`(Forge 菜单内)和 `forge_onImGuiFreeRender`(自由绘制)。插件没有导出 `forge_onUpdate` |
| 版本 | onLoad 写入 `required_version = 1.4.1`,加载器只校验 major.minor。**依赖必须写成 `=1.4.1`**:`"1.4.1"` 会被解析到 1.5.0,产出的插件会被 Forge 1.4.1 拒绝加载 |

hook 机制:Forge 在目标函数入口写入 2 条指令的跳转,`original` 指向 JIT 跳板。插件只调用 `install_hook!`,不带 context。

## 2. 数据流

```
游戏命中处理 main+0x170968 ──hook1── 压记录 {命中对象, 目标, 命中位置}
   ├─ main+0x178660 ──hook2── 肉质系数(*a5 = hitzone/100 或 1.0) → 写入栈顶记录
   └─ main+0x9D6F8  ──hook3── 部位伤害(返回 i16)
                         栈顶记录.target == 怪物 → 224B Entry → QUEUE[w & 63](自旋锁)
                         └─ 诊断开启时: dmg= 日志 + move key 行 + 6 行十六进制转储 + (查不到名时) 资源路径探测
游戏渲染 main+0xB8909C ──hook4── 当前对象 = a0(调用期间)
   └─ main+0x885844 ──hook5── 当前对象的相机: vtable == main+0x1730D0C → 槽 0, 否则全屏视口 → 槽 1
                         seqlock 写入 {view 4x4, proj 4x4, viewport}
每帧 FreeRender: 时钟 += dt → 收集 500ms 内的相机 → 收集未过期 Entry → 投影 → 绘制
```

## 3. 五个 hook

| # | 游戏函数 | 原 detour | 重建版函数 | 签名 | 作用 |
|---|---|---|---|---|---|
| 1 | main+0x170968 | 0xEA0 | `hit_dispatch` | 8 参,a1=命中对象,a2=目标,a3=`*[f32;3]` 位置 | 调用期间压入记录栈(8 层,满则不压) |
| 2 | main+0x178660 | 0x1D4 | `hitzone_factor` | 7 参,a5=`*mut f32` | 调用原函数后,若栈顶 `hit == a1`,写入 `hz = *a5` |
| 3 | main+0x9D6F8 | 0x206C | `part_damage` / `on_damage` | (怪物, 部位, 伤害, 模式) → i16 | `ret>0` 且栈顶 `target == a0` 时入队,并输出诊断 |
| 4 | main+0xB8909C | 0x1D5C | `render_owner` | 4 参 | 调用期间 `CURRENT_OBJ = a0` |
| 5 | main+0x885844 | 0x1DC0 | `camera_matrices` | (_, view, proj, viewport),**另有 s0 浮点参数** | 抓取相机;detour 全程不得改动 VFP 寄存器 |

本地玩家判定:`atk == (*(main+0x1885B58))+0x1C)[(*(main+0x188CA48)+0x30)]`(玩家指针数组[本地槽位])。atk 的取法:`obj+0x10 ∈ {0,3}` 时取 `obj+0x0C`,否则取 `obj+0x70`。

## 4. 数据结构

### 4.1 设置 SET @ .data 0xF2F0(重建版:`state::SETTINGS` + `DIAG` + `CLOCK_MS`)

| 偏移 | 类型 | 初值 | 含义 |
|---|---|---|---|
| +0x00 | u8 | **1** | 诊断开关镜像,每帧从 +0x15 复制;hook3 读它。初值为 1,所以第一帧之前的命中也会打日志 |
| +0x04 | u32 原子 | 1 | 毫秒时钟,每帧 `+= max(1, (DeltaTime*1000) as u32)` |
| +0x08 | f32 | 1.0 | Size(0.5–3) |
| +0x0C | f32 | 1.3 | Duration 秒(0.4–3) |
| +0x10 | f32 | 46.0 | Rise 像素(0–150),不随分辨率缩放 |
| +0x14 | bool | 1 | Enabled,只控制绘制,入队不受影响 |
| +0x15 | bool | 0 | Diagnostic log |

原始 NRO 只把设置保存在内存里,重启后恢复默认。重建版由 `src/config.rs` 持久化到
`savedata:/damage_text.ini`; 菜单另有状态行与 `Reset to defaults`。重建版的
`Settings` 在 Size 之外增加 `name_size` / `number_size` 两个相对倍率,分别调节招式名和
伤害数字,不改变原版 SET 布局。

### 4.2 静态块 S @ BSS plugin+0x1729C

| 偏移 | 含义 | 重建版 |
|---|---|---|
| +0x00 | 队列自旋锁 | `state::QUEUE_LOCK` |
| +0x01 | "camera captured" 已打印 | `render::CAMERA_LOGGED` |
| +0x04/+0x30/+0x48/+0x4C/+0x50 | hook2/1/4/5/3 的 original | 宏生成 |
| +0x08 / +0x10 | 主机 / 游戏语言(0 未知,1 中文,2 其它) | `lang::CONSOLE_LANG / GAME_LANG` |
| +0x0C | 招式名模式(0 系统,1 英,2 中) | `Settings::move_names` |
| +0x14 | 上次探测时刻 | `LAST_PROBE_MS` |
| +0x18 / +0x1C | 最近一次非主相机的 vtable(main 相对)/ 视口 `(w<<16)\|h` | `OTHER_VT / OTHER_VP` |
| +0x20 | 当前渲染对象 | `CURRENT_OBJ` |
| +0x24 / +0x2C | proj_ok / proj_fail | `PROJ_OK / PROJ_FAIL` |
| +0x28 | hook5 调用计数 | `HOOK5_CALLS` |
| +0x34 | 投影约定(0 未定,1 行向量,2 列向量) | `PROJECTION` |
| +0x38 | 上次 stats 日志时刻 | `LAST_STATS_MS` |
| +0x3C | 测试数字触发时刻 | `TEST_NUMBER_AT` |
| +0x40 / +0x44 | 数字 / 名字字体 `ImFont*` | `NUM_FONT / NAME_FONT` |
| +0x54/+0x58,+0x5C/+0x60 | 相机槽 seqlock 序号 / 写入时刻 | `CAMERA_SEQ / CAMERA_TIME` |

其它全局:队列 `[Entry;64]` @plugin+0x100B0,写索引 @+0x138B0;相机槽 `[Camera;2]` @+0x138B8;记录栈 `[Record;8]` @+0x139D8,计数 @+0x13A98;可读性缓存(16 槽)@+0x1001C;绘制暂存 `VISIBLE[64]` @+0x13A9C。`plugin+0x173D0` 是 `log` crate 的最大级别,**不是语言状态**。

### 4.3 Entry(224 B,重建版 `state::Entry`)

| 偏移 | 内容 |
|---|---|
| 0x00..0xB8 | 命中对象原样拷贝。其中:u8@0x54 等于 2 表示会心样式;招式键输入为 u8@0x6C、u8@0x57、u16@0x9C/0xA6/0xA8/0x40/0x52、u32@0x94/0x98 |
| 0xB8 | `[f32;3]` 命中位置(世界坐标) |
| 0xC4 | i32 伤害,取 `ret & 0x7FFF`(显示的是部位伤害累加函数的返回值;mode==2 时为 10000) |
| 0xC8/0xCC/0xD0 | 部位 / 原始伤害 / 模式 |
| 0xD4 | 入队时刻(ms) |
| 0xD8 | f32 肉质系数 hz |
| 0xDC | kind:≠0 时不显示招式名 |
| 0xDD | local:0 时字号 ×0.8 |

队列不做消费:每帧持锁扫描全部 64 槽,取 `dmg ≥ 1 && now - t ≤ duration` 的条目。旧条目只会被环形写入覆盖。

## 5. 绘制(详见 RENDER.md §4)

- **字号**:`base = max(H/1080, 0.5) × Size × 62`。出现后前 8% 时间有弹出效果,系数 `×(1+(0.08−t)×4)`。非本地玩家 ×0.8,会心 ×1.15。名字字号为数字的 0.72 倍,`!` 为 1.12 倍。重建版另有相对倍率:`数字 = base × Number size`，`名字 = base × Name size × 0.72`。
- **动画**:`t = 经过时间/duration`。线性上升 `t×Rise`;`t ≥ 0.7` 后线性淡出。
- **投影**:约定未定时先试行向量 `p·V·P`,再试列向量 `P·(V·p)`,首次成功后锁定。要求 `w > 1e-4` 且 `|ndc| < 1.6`;`sx = W(0.5+0.5x)`,`sy = H(0.5−0.5y)`。
- **布局**:`[名字] 间距(0.28×字号) 数字 [!]` 整体以命中点为中心;名字下沉 `(数字字号−名字字号)×0.78`。
- **配色**(名字 / 数字 / 描边 RGB):

  | 档位 | 条件 | 名字 | 数字 | 描边 |
  |---|---|---|---|---|
  | NORMAL | 其余 | (236,238,244) | (255,255,255) | (120,130,160) |
  | WEAK | `44.5 ≤ hz×100 < 1000` | (255,226,130) | (255,238,160) | (255,150,0) |
  | CRIT | `raw[0x54]==2` | (255,160,150) | (255,186,176) | (235,28,22) |

  `!` 为 (255,84,176)。注意:未套用肉质的命中 hz=1.0,对应 hz×100=100,也会落进 WEAK(黄色)档。
- **描边**:每段文字画 29 次。外环 12 方向,半径 `max(0.09×字号, 2)`,α×0.10;内环半径减半,α×0.16;1px 十字,α×0.55;最后画正文。
- **测试数字**:菜单按钮触发。屏幕位置 (W/2, 0.45H),名字固定为「气刃大回旋斩」,伤害 = `(t/7)%900+100`,样式每秒在普通 / 弱点 / 会心之间轮换。
- **字体**:`app:/nativeNX/dmgtext/dmgtext-num.ttf`(95 字形,ASCII)和 `dmgtext-name.ttf`(234 字形 = ASCII + 134 个汉字, 原版 NRO 的数据)。字号在 AddText 时显式传入(ImGui 1.92 动态字体)。当前发布包的两份字体已替换为 Noto Sans SC 子集。

## 6. 招式表

- 原版位于 `.data 0xD0D0`,共 362 条 × 24 B,结构为 `{zh: &str, key_lo, key_hi, en: &str}`,按 64 位键升序排列。中英文名去重后只有约 100 个,因为同一个招式会展开成多段动作记录。
- 键 = FNV-1a 64(初值 `0xCBF29CE484222325`,质数 `0x100000001B3`),输入为上面列出的 9 个字段,共 20 字节(小端)。已用 Unicorn 模拟原版 0x550 验证(`verify_moves_hash.py`)。
- 使用中文名的条件:模式 2;或模式 0 且 主机语言==中文 或 游戏语言==中文。
- **普通攻击的名不在原表里**:原表只收录特色招式(狩技、各风格专属动作)。重建版把普通攻击名并入
  `plugin/src/moves.rs` 单表(362 签名键 + 468 普通攻击键,共 830 个唯一键);键的 9 个字段经
  实机诊断日志核对后确认**全部是记录字段的拷贝**,因此 1026 条记录的键都能离线算出
  (204 条与原表键重合,统一使用原版名字)。可编辑来源是 `data/move_names.tsv`;生成器、
  精度与限制见 [ACTIONS.md](ACTIONS.md);原版 NRO 不含此表。

## 7. 语言检测(加载时执行一次)

1. 读 main 的 GOT 槽 `main+0x183822C`(`nn::oe::GetDesiredLanguage`)。槽值无效、或仍指向 main 内部(尚未解析)时,记录 `not resolved` 后返回。
2. 调用该函数(sret 方式返回 16 字节 LanguageCode)。结果有效时分类,`zh*` 记为 1,其它记为 2,存为游戏语言。
3. `sdk = 槽值 − 0x1770A8`。要求 sdk 页对齐,且 `sdk+8` 处为 `MOD0`。通过后调用 `sdk+0x188A90`(`nn::settings::detail::GetLanguageCode`),得到主机语言。
4. 数字枚举形式按 `[1,2,2,2,2,1,2,2,2,1,1][v-6]` 分类。真机上两个函数都返回字符串码,这个分支走不到。
5. **偏移只对 1.4.0 自带的 nnSdk(build id `CB8E7F9A74A4A854`)成立。**

## 8. 菜单(Forge 窗口 → "Custom Damage Text")

控件依次为:Enabled · Size · Name size · Number size · Duration (s) · Rise (px) · Diagnostic log · 三个单选(system language=0 / English=1 / Chinese=2)· 语言状态行 · `fonts:` 状态行 · `names:` 状态行 · `arts:` 状态行 · `zh:` 状态行 · Show test number · 投影约定行 · 相机状态行(`camera: none / main / fallback`)。滑条 format 传 NULL(即 `%.3f`),flags 为 0。

## 9. 诊断日志

| 时机 | 格式 |
|---|---|
| 加载 | `loaded, hooks installed at text base {:08x}`;`language: …`;`memory query self-test: heap {:08x} readable={}`;`imgui init, fonts num={} name={}`(值为 u8 的 1/0) |
| 首帧名称表 | `names: …`;`arts: loaded {} entries …` / `arts: no external TSV`;`zh: loaded {} overrides …` / `zh: no external TSV` |
| 每次命中 | `dmg={} local={} kind={} atk={:08x} part={} val={} mode={} t={} hz={:08x}`,后接 6 行 `  +{:02x}: ` 原始字(每行 8 个 `%08x `) |
| 每次命中(紧随 `dmg=` 行) | `move key={:016X} index={} en="{}" zh="{}"`;键查不到时为 `move key={:016X} index=none` |
| 查不到名时(距上次 ≥150ms) | `src dmg={} atk+{:02x}>+{:x}[>+{:x}] path={}`,最多 12 条;或 `src dmg={} no resource path found` |
| 每 10 s | `stats cam_calls={} cam_now={} other_vt=main+{:x} other_vp={}x{} proj_ok={} proj_fail={}` |
| 一次性 | `camera captured: {main\|fallback} viewport {}x{}`;`projection: row-vector \| column-vector` |

探测逻辑:扫描命中对象 46 个字里的指针,两级深入,寻找"字母开头、可打印、长度 6..64、含 / 或 \\"的 C 字符串。找到的路径可以用来判断该命中属于哪个动作/命中表。

## 10. 重建工程与验证

`plugin/` 的 Rust 源码与原版函数的对应:

| 原版 | 重建版 |
|---|---|
| onLoad 0x490C / onInit 0x41D0 | `lib.rs` `#[forge::entry] main` |
| 0xEA0 / 0x1D4 / 0x206C / 0x1D5C / 0x1DC0 | `lib.rs` 五个 `#[forge::hook]` |
| 0x550 查表 | `moves.rs` `key_of` / `lookup` |
| 0x904 可读性 | `mem.rs` `is_readable`(svc 0x6 + 16 槽缓存) |
| probe 0x2990–0x2EC4 | `probe.rs` |
| lang 0x4344–0x4780,0x1384 | `lang.rs` `detect` / `use_chinese` / `status_text` |
| 0x3D6C / 0x3ED0 / 0x3098 | `render.rs` `forge_onImGuiInit` / `menu` / `free_render` |
| 0xC6C / 0xFC8 / 0x16BC | `render.rs` `read_camera` / `draw_entry` / `draw_text_outlined` |

**验证方式**:
- 工具:`scripts/dmgtext_emu.py` 是一个 Unicorn 框架,负责加载 NRO、应用重定位,并把全部导入(ImGui、forge、svc)换成记录桩。
- 用例:`tests/test_dmgtext_port.py` 让原版和重建版跑同一组合成场景,要求日志、控件、CalcTextSize 调用和每一次 AddText(字体、字号、坐标、颜色、文本)逐项相等。场景覆盖:
  - 启动、菜单、测试数字(含改滑条、切分辨率、开关)
  - 主相机行向量投影 + 7 类命中:命名、会心 + 非本地、kind≠0、hz 未设、相机后方、目标不匹配、强制英文 / 跟随系统
  - 备用相机列向量 + 诊断日志 + 两级路径探测 + 节流 + stats + 视口拒绝
  - 语言检测的 4 个分支
- 结果:差分用例 7/7 通过,全套 45/45 通过。变异测试中,把描边 α 系数 0.16 改成 0.17,会被 3 个用例捕获。

**未验证**:没有在模拟器或真机上实际跑过。游戏侧字段语义(会心标志、肉质、本地玩家全局)来自静态分析,标注见各分册。

## 11. 对早期笔记(archive/REVERSE-NOTES.md)的更正

- `plugin+0x173D0` 是 log 最大级别,不是语言状态。语言状态在 S+0x08/+0x0C/+0x10。
- 记录 +0x14 是 hook2 输出的肉质系数,不是 vtable。hook3 拷贝的是 `obj[0x00..0xB8]`,不是 `0x2C..0xB4`。
- SET+0x00 是诊断镜像,不是 Enabled;SET+0x04 是毫秒时钟,不是"初值 1 的设置项"。Duration 和 Rise 的默认值分别是 1.3 和 46,早期笔记写反了。
- S+0x28 的自增和指针校验在 hook5,不在 hook4。0x494C 只是一个 16 字节的 `text_addr` 尾调用。0xC6C 是相机读取函数,不是字符串格式化。
- 单选按钮的值为 系统=0 / 英文=1 / 中文=2;滑条范围为 0.5–3 / 0.4–3 / 0–150。

## 12. 已知风险 / 未决

1. 显示的数字是部位伤害累加函数的返回值,不一定等于实际扣血量(例如 mode==2 时为 10000),需要实机确认。
2. `obj+0x10 / +0x6E / +0x70` 以及两个玩家全局对象的确切类别未识别。
3. 记录栈没有任何同步,隐含假设 hook1/2/3 在同一线程执行。可读性缓存从不失效。
4. 投影约定在自动判定时,如果第一条命中点在相机后方,可能被误锁为列向量(原版行为,已原样保留)。
5. 语言检测依赖 1.4.0 nnSdk 的固定偏移;所有游戏偏移只适用于 1.4.0 国际版。
6. 普通攻击的单表只有离线精度数据(100% 显示名字,普通攻击约 67% 与离线标注一致,89% 至少匹配基础招式;
   同一键折叠多条记录是游戏键本身的信息量上限),显示效果尚未逐条实机确认;理由与数据见
   [ACTIONS.md](ACTIONS.md)。
