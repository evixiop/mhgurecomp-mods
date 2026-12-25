# Hyper Parts — Forge 插件

MHGU 1.4.0 国际版，Title ID `0100770008DD8000`，main Build ID `FB08F1D20FD1204F`，AArch32。
依赖 `mhgu-forge = "=2.0.0"`（适用于 MHGURecomp 内置 Forge 2.0.0 及 Forge 2.0.0+ 加载器）。

按**怪物形态 + 分组**指定狞猛个体任务开局（以及游戏 reset 清空后重新选择）时的狞猛部位。
由原“任务初始狞猛部位”金手指（120 个 yuzu 模组目录）改写而来，原条目归档在 `reverse/cheats/`。

- 覆盖 44 种形态、151 个候选，直接从游戏解包资源 `extracted/mhgu_1.4.0/resources/assets/enemy/dou_mou_ka/*.rEmDouMouKaData`（88 个 XFS 文件，上位与 G 位各 44 个）提取，包含原始 `BuiFirstRandomFlag` 与 `mPartsAuraData.mpPaElements` 原始顺序；菜单里标注 `HR/G`、`HR only`、`G only`。
- 菜单采用紧凑单怪编辑布局，避免 44 种形态平铺导致列表过长：同一行左侧 `筛选`（支持怪名、拼音全拼/首字母、英文名或 `em` 编号）、右侧浮动 `怪物` 下拉框切换当前形态，下方直接编辑该形态的组 0 / 组 1 下拉框（下拉框宽度按最长选项文本自适应计算）；底部 `已配置形态` 折叠区集中列出已自定义的怪物（超过 8 项自动切入固定高度滚动区），支持点击跳转编辑或单行 `X` 重置。
- 每个形态有组 0、组 1 两个下拉框，每组只能选一个候选；`原生（随机）`（`Native`）= 保留原生选择。
- **非原生初始值提醒**：
  - 原生开局固定形态（`BuiFirstRandomFlag = 0`）：**轰龙（`em032_00`：组 0 = 头，组 1 = 尾）**、**迅龙（`em037_00`：组 0 = 刃翼 B，组 1 = 刃翼 A）**、**冰牙龙（`em042_00`：组 0 = 头，组 1 = 尾；原生数组顺序 `4=尾` 在 `3=翼 B` 之前）**。这些形态的下拉框会标出 `原生开局` / `非原生开局`，并在编辑区显示原生固定开局部位。
  - 若玩家将开局固定形态改成非原生开局部位，或给**金狮子（`em023_00`）** / **夜鸟（`em079_00`）**选了无法在同一任务生效的跨位阶组合（如组 0 仅上位 + 组 1 仅 G 位），菜单顶部、下拉框与 `已配置形态` 列表（`[!]`）及分组下拉框下方会立刻以琥珀黄高亮提醒，并提供一键 `清除非原生开局`（`Reset non-vanilla`）按钮；加载含非原生初始值的 INI 时也会写入 Forge 警告日志。
  - 进入任务实际生成怪物时，插件会同步核对实时资源 `[ip + 0x24]`（`BuiFirstRandomFlag`）与当前任务位阶：若覆盖了原生固定开局，或所选候选不在当前位阶（例如上位任务选了 `G only` 并回退为原生），会在屏幕上方弹出约 8 秒的琥珀黄提醒横幅并写日志。
- 只改槽为 0 时的选择；战斗中按血量 / 动作触发的狞猛部位轮换、普通怪、未配置形态都走原流程。
- 当前怪物资源里没有所选 `ID|组|部位` 时保留原生结果（例如上位任务选了 `G only` 的候选）。
- 在出发前设置；已经生成的怪物不会马上改变。关闭 `启用`（`Enabled`）或选 `原生（随机）`（`Native`）后，下一次选择就恢复原生，不再需要“恢复原生部位”模组。
- A/B 只区分原生部位索引，**不表示已核实的左右**；手 = 前肢，脚 = 后肢 / 腿。命名依据见
  `data/anatomy_evidence.json`。
- 菜单支持中文 / 英文（默认中文）。中文用插件自带的字体子集；字体缺失时自动显示英文。
- **未实机验证**：插件版（含新增的菜单提醒与屏幕横幅）尚未在模拟器 / 实机里进任务确认；狞猛特效、联机（客机可能被房主覆盖）未测；
  中文字体也还没在模拟器里确认能正常显示。菜单里的 `本次运行已替换`（英文 `Applied this session`）
  计数可用于实机核对替换是否发生。

## 配置

Forge 菜单 `Hyper Parts`（节标题保持英文）：

| 中文菜单 | 英文菜单 | 作用 |
| --- | --- | --- |
| `启用` | `Enabled` | 总开关 |
| `中文菜单` | `Chinese menu` | 切换菜单语言，立即生效 |
| `定位最近：<怪名>` | `Last seen: <name>` | 仅在本次运行见到狞猛怪物后显示，点击快速定位到该形态 |
| `全部原生` | `All native` | 所有分组恢复原生随机 |
| `清除非原生开局` | `Reset non-vanilla` | 仅当存在非原生开局或跨位阶冲突时显示，将异常分组恢复原生 |
| `改动会自动保存。` | `Changes are saved automatically.` | 提示行：改动静置约 45 帧（30 fps 约 1.5 s）后自动写回 INI（含语言；未实机验证） |
| `筛选` / `怪物` / `清除` | `Filter` / `Monster` / `Clear` | 同行左侧筛选（支持中文名、拼音全拼/首字母、英文名或 `em` 编号，空格分词），右侧浮动 `怪物` 下拉框（含 `*` / `[!]` 标记，宽度按最长标题自适应） |
| `组 0` / `组 1` | `Group 0` / `Group 1` | 当前选中形态的两个分组下拉框（宽度由该怪物最长选项文本决定）；`原生（随机）`（`Native`）= 保留原生 |
| `重置当前形态` | `Reset this form` | 仅当前形态已配置时显示，将该形态两组恢复原生 |
| `已配置形态 (N/44)` | `Configured forms (N/44)` | 折叠区（默认展开；超过 8 项时启用固定高度滚动区），单行展示已配置部位，点击行跳转编辑、点 `X` 单独重置 |

切换语言或触发提醒都不影响展开和选择状态；启动时默认选中首个带提醒的形态（否则首个已配置形态，默认配置下为雄火龙 `em002_00`）。

配置文件 `savedata:/hyper_parts.ini`（首次运行自动生成，坏文件不会被覆盖）。`language`：`0` = 英文，
`1` = 中文（默认；其他值按默认处理并写日志）。形态键名是 `<形态>_g0` / `<形态>_g1`，值是 DouMouKaID，
`0` = 原生；不是该组候选的值会被忽略并写日志。默认值沿用原 `000-三怪示例`：

```ini
[general]
enabled = 1
language = 1      ; 0 = English, 1 = 中文
em002_00_g0 = 1   ; 雄火龙 头
em002_00_g1 = 3   ; 雄火龙 脚 B
em057_00_g0 = 2   ; 雷狼龙 前肢(手) B
em057_00_g1 = 4   ; 雷狼龙 尾
em081_00_g0 = 1   ; 电龙 头
em081_00_g1 = 3   ; 电龙 翼 B
; 其余 <形态>_g0 / _g1 = 0
```

完整候选表（形态、type_id、中英文名、组、ID、原生部位、签名、位阶）见 `data/parts.tsv`。

## 构建与安装

```powershell
$py = "D:\Software\miniconda\envs\mh\python.exe"
& $py mods/hyper-parts/scripts/gen_parts.py              # 从解包 rEmDouMouKaData 重新生成表
& $py -B mods/hyper-parts/scripts/build_menu_font.py     # 菜单中文有变化之后(需要 fontTools)
& $py scripts/mod.py build hyper-parts                   # 编译、同步 release/ 并打包 dist/dev/ + dist/release/
& $py scripts/mod.py install hyper-parts                 # 先关游戏; 安装到 ../Windows-MHGURecomp/mods/Hyper-Parts/
& $py mods/hyper-parts/tests/test_hyper_parts.py -v
```

产物：

```text
release/Hyper-Parts/romfs/nativeNX/plugins/hyper_parts.nro
release/Hyper-Parts/romfs/nativeNX/hyper_parts/hyper-parts-cjk.ttf   中文菜单字体(约 122 KB)
release/Hyper-Parts/romfs/nativeNX/hyper_parts/OFL.txt               字体许可证
```

装过旧金手指的，删除模组目录里所有 `000-…`～`118-…`、`restore-native-恢复原生部位` 等狞猛模组目录。
两者互斥：旧金手指先生效时插件核对 `main+0xCA41C` 失败、不安装并写日志；插件先生效时旧金手指的
`14050000 000CA41C E5D01004` 守卫不成立，不会写入。

`data/parts.tsv`、`plugin/src/parts.rs` 由 `scripts/gen_parts.py` 直接从解包 `rEmDouMouKaData`（缺解包时回读 `data/parts.tsv`）生成，`assets/hyper-parts-cjk.ttf` 由
`scripts/build_menu_font.py` 生成，都不要手改。

### 中文字体

Forge 只带拉丁字体。字体子集从 cat-food-lock 已提交的 Noto Sans SC（wght 400 静态实例，TrueType `glyf`
轮廓，SIL OFL 1.1）裁出，只含 ASCII 和 `plugin/src/text.rs`、`plugin/src/parts.rs` 字符串里实际用到的字
（共 307 个字符），不需要联网。加载方式与 cat-food-lock 相同：`forge_onImGuiInit` 里 `ImFont::load(path)`，
不传字体配置 / 字形范围；绘制时按加载时的菜单基准字号压入，字号不随帧变化。
改了中文文字后要重跑脚本，测试会检查字体是否覆盖全部菜单字、release 副本是否同步。

## 实现与依据

原生选择器 `main+0xCA2B4(this)` 对 `r8 = 0, 1` 两个分组各选一次：

| 地址 | 指令字 | 含义 |
| --- | --- | --- |
| `CA2B4` | `E92D4FF0` | 入口 `push {r4-r11, lr}`；`r7 = this` |
| `CA2E0` / `CA2E8` | `EBFE1C72` / `E59C6048` | `ip = this+0xCA80` 的资源（`bl 0x514B0` = `+0x68`）；`r6 = [ip+0x48]` 候选数 |
| `CA388` / `CA394` | `E0879100` / `E7F91000` | `sb = this + 0xCA88 + 20·g` 分组槽，读当前 DouMouKaID |
| `CA398` | `E3510000` | 槽为 0（开局 / reset）→ 跳 `CA3D4`；否则轮换到下一个候选 |
| `CA3D4`–`CA3E0` | `E5DC0024` / `E3A04000` / `E3500000` / `0A00000A` | 读 `[ip+0x24]`（`BuiFirstRandomFlag`），`r4 = 0`；若为 0 直接跳 `CA410` 取组内第 0 项，不走 RNG |
| `CA3F4` | `EB0CB7D7` | `bl 0x3F8358` RNG（纯函数，种子在 `this+0xB722`） |
| `CA410`–`CA418` | `E79B0104` / `E59C1054` / `E7910100` | `r0 = [ip+0x54][fp[r4]]` 选中的候选项 |
| `CA41C` | `E5D01004` | `ldrb r1, [r0, #4]` 取 ID —— **被替换** |
| `CA420` | `E5C91000` | `strb r1, [sb]` 写槽 —— **被替换** |
| `CA424` | `E59D4028` | 返回点 |
| `CA588` | `E3580002` | `cmp r8, #2` |
| `202A0` / `202A4` | `E30B05F0` / `E1B400B0` | 原生也按 u16 读 `this+0xB5F0` 的形态号 |

解包资源 `extracted/mhgu_1.4.0/resources/assets/enemy/dou_mou_ka/em*_doumouka[_G].rEmDouMouKaData`（MT Framework XFS）：
- `mpData`（`cEmDouMouKaData`）里的 `BuiFirstRandomFlag` 对应运行时 `[ip + 0x24]`；全 88 个文件中仅 `em032_00`（轰龙）、`em037_00`（迅龙）、`em042_00`（冰牙龙）在上位与 G 位均为 `false`（0）。
- `mPartsAuraData.mpPaElements.mpArray` 按原生顺序给出每个候选项的 `DouMouKaID`（`+4`）、`SpecificPartsGroup`（`+5`）、`SpecificParts`（`+6`）；其中 `em042_00` 组 1 顺序为 `[4(尾), 3(翼 B)]`，故冰牙龙原生开局固定为 头(1) + 尾(4)。
- 候选项 `+4..+6` 三字节签名 = `part<<16 | group<<8 | id`，与原金手指表（`main+0x172E700`：数量 + `(type_id, 组0签名, 组1签名)`）相同。

原金手指把 `CA41C` 改成 `b 0x13F1F00`，代码洞先执行原 `ldrb`，槽为 0 且 `this+0xB5F0` 命中表里的形态时，
在 `[ip+0x54]` 的候选里找低 24 位等于该组签名的项，命中就把 `r1` 换成签名低 8 位，再跳回 `CA420`。

替换必须发生在随机数已消耗之后、写槽之前，因此插件通过 `forge_hook_create` 在函数内部的 `main+0xCA41C`
安装内联挂钩（写入 `ldr pc, [pc, #-4]` + 跳板地址；`Hook` sret 预留 128 B 静态槽，覆盖 Forge 2.0.0 的 24 B 布局并留有冗余，并在安装后复核 `original` 非空及落盘指令字）。不使用 `forge::patch::Patch`：
在 MHGURecomp（内置 Forge 2.0.0）中，`forge_patch_create` 会忽略非函数入口的代码补丁（`code patch at main+0xCA41C cannot apply to recompiled code: ignored`），而 `forge_hook_create` 的 `hook_inside` 会将所在函数 `main+0xCA2B4`
切入解释器/JIT 使跳板生效；在 Switch / yuzu Forge 2.0.0 上同样写入相同的 8 字节跳转并刷缓存。
A32 跳板（`plugin/src/lib.rs` 的 `global_asm!`）
执行原 `ldrb`，保存 `r0/r2/r3/r12/lr` 与 NZCVQ，调用 `pick(slot, native, this, resource, count, group)`，
恢复后执行原 `strb r1, [r9]` 并跳回 `CA424`。`pick` 的判断与代码洞逐项相同，只读同一次选择器调用里
原代码读过的地址（含 `[ip+0x24]` 的 `BuiFirstRandomFlag`）；不碰 VFP、不加锁、不写文件，运行时提醒通过原子槽交由绘制线程写日志并画背景绘制列表横幅。与金手指相比：不占代码洞 / 表，随机种子消耗完全一致。

离线测试核对：上表指令字（含 `CA3D4..CA3E0`）、选择器里没有分支跳到 `CA420`（补丁第二个字是地址）、原代码洞逐条指令、
88 个解包 XFS 与 `data/parts.tsv` / 归档目录的一致性、固定开局与跨位阶冲突元数据、默认配置等于原三怪示例表且全为合法开局、原 347 条金手指里出现的每个 `(type_id, 签名)` 都在菜单候选里。
另外核对：英文表是 ASCII、两种语言的 ImGui ID（`###` 之后）相同、字体是 `glyf` 轮廓且覆盖全部中文。
此外 `ElfAndRuntimeTest` 对编译产物 ELF（`target/armv7a-none-eabi/release/libhyper_parts.so`）执行无 VFP 递归检查与 Unicorn 端到端回放（覆盖 64 B sret 写入、安装失败/成功校验、开局替换、战斗中轮换保原、固定开局覆盖提醒与跨位阶回退提醒）。
构建产物已用 `scripts/re/forge_loader_check.py` 对本机 Forge 2.0.0（`../Windows-MHGURecomp/mhgurecomp.exe` + `sdk`）核对全部 47 个导入（含 `forge_hook_create`、
`igPushFont`、`igPushStyleColor_U32`、`igGetBackgroundDrawList_Nil`、`ImFontAtlas_AddFontFromFileTTF`、`igInputTextWithHint`、`igCalcTextSize`、`igGetFrameHeight`、`igBeginDisabled`、`igTreeNodeEx_Str`、`igBeginChild_Str`、`igSetItemDefaultFocus`，不再导入 `forge_patch_*`），全部存在，声明版本 `2.0.0`（显示名 `Hyper Parts`）被 `2.0.0` 接受。

## 目录

```text
assets/hyper-parts-cjk.ttf       生成: 中文菜单字体子集
assets/OFL.txt                  字体许可证
plugin/src/text.rs              菜单文字(英文 / 中文)
common/forge/menu_font.rs       共用的中文字体加载与压入(经 #[path] 引用)
data/catalog_{high,g,both}.txt   原工具导出的合法候选(上位 / G 位 / 两者共有)
data/anatomy_evidence.json      部位命名证据(BDD/DTT、Kiranico、骨骼链)
data/parts.tsv                  生成: 插件候选表
reverse/cheats/                 原金手指条目(各 yuzu 模组目录的内容都在这里)
reverse/preset_index.txt        原条目 → 原模组目录名
reverse/README.cheat.txt        原金手指说明
reverse/validation/             原工具的转换 / Unicorn 验证记录(对应金手指版, 不代表插件已实机验证)
```
