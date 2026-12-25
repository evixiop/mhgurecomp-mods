# Custom Damage Text —— 怪物猎人 GU

> 此目录就是可直接安装的完整模组；源码改动后用 `python scripts/dmgtext_package.py --skip-build`
> 重新生成（见 `docs/BUILD.md`）。

给《怪物猎人 GU》（Monster Hunter Generations Ultimate）用的飘字伤害文本：打中怪物时在命中点
飘出 `招式名 伤害`，颜色按命中质量区分，数字和招式名使用 Noto Sans SC 子集字体。

此目录是完整安装产物，已包含 Release 版 `custom_damage_text.nro`、所需字体和招式名表；
使用时不需要安装 Rust、Python 或再次编译。Forge 加载器仍需单独安装。

面向 Eden + Forge；Ryujinx 的 MOD 目录结构相同（其 PPTC 设置见 Forge 自己的说明）。

## 前置要求

* **怪物猎人 GU v1.4.0 国际版** —— `main` build ID 必须是
  `FB08F1D20FD1204FE7070672777F869B`。所有偏移都是针对这个构建的，日版 MHXX **不支持**。
  版本不对时插件不会启用，Forge 菜单里会显示 `Not active`（中文菜单：`未启用`）。
* **Forge 2.0.0+**（或内置 Forge 2.0.0 的 **MHGURecomp**） —— <https://github.com/Fexty12573/forge>
  插件声明版本为 2.0.0（显示名 `Custom Damage Text`），已对 MHGURecomp 内置 Forge 2.0.0 检查版本兼容性及全部导入符号。
* 高清纹理包、60/120 帧金手指、按键布局 MOD 与本 MOD 无关，可以继续启用。

## 安装

1. 使用内置 Forge 2.0.0 的 **MHGURecomp**（无需单独安装 `exefs/subsdk9`），或在模拟器/Switch 上为 `0100770008DD8000` 安装 Forge 2.0.0+。
2. 把整个 `Custom-Damage-Text` 文件夹放进 `0100770008DD8000` 这个 title 的 MOD 目录，最终形如
   `…/0100770008DD8000/Custom-Damage-Text/romfs/...`
   如果使用 `Custom-Damage-Text.zip`，直接把压缩包内的同名文件夹解压到 MOD 目录；不要再套
   一层文件夹，也不要只复制 NRO 而漏掉字体。可优先通过模拟器里右键游戏打开 MOD 目录。
   * Linux 的 Eden：`~/.local/share/eden/load/0100770008DD8000/`
   * Windows 的 Eden / yuzu：`%APPDATA%\eden\load\0100770008DD8000\`
   * Ryujinx：右键游戏 → *Open Mods Directory*，解压进去即可
     （`mods/contents/0100770008DD8000/`）
3. 启动游戏，打开 Forge 菜单，**Custom Damage Text** 采用「顶部快捷栏 + 6 个全宽带框可折叠分类面板 + 底部维护栏」结构，首屏更紧凑、零滚屏即可操作：
   * **顶部快捷栏**（常驻）：**启用** / **中文菜单**开关、**测试飘字（Test popup）** 与 **六连预览（Burst preview，清空旧预览后同屏叠出已勾选档位并持续 4 秒）**，以及字体缺失时的置顶告警；
   * **基础与高频显示**（默认展开）：队友/随从开关、物理/属性拆分（勾选后就地展开 **完整 `(物/属)`（默认）/ 紧凑 `(12+3)`** 格式切换）与三种 **高频模式（逐跳紧凑 / 伴生整合 / 同部位累加）** 及实时单行模式说明；
   * **招式名与词库**（默认折叠）：招式名范围（关闭 / 仅特色招式 / 全部招式，开启后展开连击折叠开关，招式名固定跟随打点显示）、招式名语言，以及 **加载默认名称表 / 加载自定义名称表**（不重启热重载，4 秒彩色反馈并紧接展示当前名称语言与词库生效状态）；
   * **外观、字号与动效**（默认折叠）：**上下堆叠 / 左右并排**排版与描边（无 / 微阴影 / 细 / 粗）、独立**总字号 / 伤害数字字号 / 招式名字号 / 物理/属性字号**，以及停留时长、上升距离、不透明度滑块与同行带开关的**淡入时长 (ms) / 淡出时长 (ms)** 滑块（默认 `50 ms` / `300 ms`）；
   * **配色与预设**（默认折叠）：2 套不可删除的内置预设（原生风格 / 曙光风格，命中当前配色时蓝底高亮）、最多 16 套自定义预设（支持新增、一键**覆盖保存**与删除，同名保存自动原地覆盖）以及默认展开的 **自定义颜色与显示**（首行招式名配色条 + 6 档伤害 RGB 与独立显示开关）；调整字号、颜色或点击任意预设时自动屏幕居中弹出 **1 秒** 实时预览，调整停留时长、上升距离或淡入/淡出时自动从头播放完整上浮预览；
   * **任务统计** / **调试与诊断**（默认折叠）：实时统计悬浮窗、本局实时统计与上一局复盘、诊断日志与屏幕调试显示（空挥/命中）；
   * **底部维护栏**（常驻）：**恢复默认（Reset to defaults）**（先展开内联 **确认恢复 / 取消**，确认后重置并保留菜单语言与自定义预设）及同行实时显示 `savedata:/custom_damage_text.ini` 的保存状态。
4. 菜单里出现 `Font dmgtext-name.ttf missing` 或 `Font dmgtext-num.ttf missing` 时，检查
   `romfs/nativeNX/dmgtext/` 下的两个字体是否随 NRO 一起安装；缺名字字体时招式名只显示英文。
   源码测试不等于实机验证，首次使用请检查飘字位置、颜色和招式名。

> 从 0.4.x 升级：配置文件改名为 `custom_damage_text.ini`，旧的 `damage_text.ini` 不再读取，
> 需要在菜单里重新调一次。

## 自定义招式名（不用编译，支持游戏内热重载）

每个人习惯的招式简称不同（比如把「超高出力属性解放斩」叫成「超解」或 `SAED`、把「樱花气刃斩」叫成「樱花斩」）。
插件支持**独立的个人覆盖文件 `user_names.tsv`**，并支持**一行按原名批量改名**和**游戏内热重载**：

* **开箱即可编辑**：发布包直接自带 `romfs/nativeNX/dmgtext/user_names.tsv`（默认全为 `# ` 注释行、生效 0 条），直接打开修改即可；日后整体覆盖更新模组目录前，请注意先备份你自己改过的 `user_names.tsv`。
* **字库开箱即用**：自带的 `dmgtext-name.ttf` 已包含**完整 GB2312 全部 6,763 个常用简体汉字** + 表内字符与中文标点/罗马数字（共 6,989 字符），常用简称、俗称和怪猎生僻字（如「鏖」「冥」「岚」「铳」「铠」「螳」「螂」等）都不会显示为 `□` 方块。

### 四步上手（推荐：按原名批量改名）

同一招式在游戏里往往拆成十几个甚至几十个判定框 `key`（例如「斧：超解」有多段与风格键、「变形斜斩」有 83 个键）。用 `@原名 = 新名字` 写法**只需写一行**就能全部改完：

1. **打开个人覆盖文件**
   打开模组里的 `romfs/nativeNX/dmgtext/user_names.tsv` 文件。
2. **查找原招式名**
   打开模组根目录的 [`MOVE-NAMES.md`](MOVE-NAMES.md)（按 14 类武器、远程弹药/炮击/瓶爆/猎虫/猎猫与通用动作分组列出了全部 904 个兜底键与 1,381 条精确招式，100% 完整中文），找到你想改的招式的**当前中文**或**当前英文**。
3. **写入改名规则**
   用支持 UTF-8 的文本编辑器（Windows 记事本、VS Code、Notepad++ 等，保存编码选 **UTF-8**）打开 `user_names.tsv`，去掉示例行前的 `# ` 或按下面格式添加规则：

   | 写法示例 | 作用说明 |
   | --- | --- |
   | `@斧：超解 = 超解` | 只改中文显示（英文不变） |
   | `@斧：超解 = SAED` | 左侧含中文时，右侧纯英文也会改到中文显示 |
   | `@Aerial Draw Slash = 空中拔刀斩` | 按英文原名匹配（不区分大小写），右侧含中文时改中文显示；原本无中文的招式也能补上中文 |
   | `@Amped Element Discharge = AED` | 两侧都是纯英文时，只改英文显示（中文不变） |
   | `@Super Amped Element Discharge = SAED \| 超解` | 用 `\|` 同时改英文和中文；留空一侧表示保持原样（如 `= \| 超解` 只改中文、`= SAED \|` 只改英文） |
   | `@Super Amped Element Discharge<TAB>SAED<TAB>超解` | 也支持 Tab 分隔 |

   `#` 或 `;` 开头的行为注释，空行自动忽略；同一原名写多行时以最后一行生效。
4. **游戏内一键加载 / 切换（无需重启）**
   保存 `user_names.tsv` 后，切回游戏打开 Forge 菜单 → **Custom Damage Text** → 点击 **加载自定义名称表（Load custom names）** 即可立刻生效（屏幕中正在飘的字也会立刻换名）；点击 **加载默认名称表（Load default names）** 可随时切回默认招式名（不删 `user_names.tsv`），选择会自动保存。
   查看菜单最底部的状态行：
   * 显示 `user_names.tsv 生效 N 条` → 自定义表读取成功（刚复制模板尚未取消注释时会显示 `生效 0 条`，属正常现象）。
   * 显示 `仅默认名称表` → 当前已切换为默认名称表模式（忽略 `user_names.tsv`）。
   * 显示 `user_names.tsv 已忽略（文件无效）` → 检查文件编码是否为 UTF-8（不要选 ANSI/GBK/UTF-16）、大小是否超过 512 KB、规则是否漏了行首 `@` 或 `=` / Tab。

### 进阶：按精确上下文 `ctx:XXXXXXXX` 或 16 位 `key` 精确覆写

有三种情况适合精确覆写：

* **按精确上下文 `ctx:XXXXXXXX` 单招式覆写**（最高优先，可彻底区分任何跨武器或同 FNV 键招式，近战与远程/炮击/瓶爆/猎虫/猎猫均适用）：开启 **诊断日志** 或 **屏幕调试显示** 后空挥/空射即可看到 `ctx=XXXXXXXX`，写成：
  ```text
  ctx:01031006 = Shield Poke | 盾戳
  ctx:02020003 = Pierce 1 | 贯1
  ```
* **按 16 位 `key` 区分跨武器重名招式**：[`MOVE-NAMES.md`](MOVE-NAMES.md) 中标有 `⚠ 跨武器重名` 的招式（例如「拔刀斩」「捞斩」「跳跃斩」「回旋斩」），用 `@原名` 会同时改所有武器。如果只想改**某一把武器**，复制该武器对应行的 16 位 `key`，写成：
  ```text
  C808C1838C651C6E = 片手拔刀
  C808C1838C651C6E = SnS Draw | 片手拔刀
  C808C1838C651C6E	signature	SnS Draw	片手拔刀
  ```
  （第 3 种 4 列 Tab 格式与 `move_names.tsv` 完全一致，可直接从 `move_names.tsv` 复制整行粘贴过来改；第 2 列 `source` 写 `signature` 或 `plain`，留空沿用原值。）
* **给未收录的特殊判定命名**：
  1. 在 Forge 菜单勾选 **诊断日志（Diagnostic log）**；
  2. 进任务直接**空挥武器 / 空射弹道 / 空放带攻击判定的狩技**（无需打中怪物，也不必开屏幕调试显示），在模拟器/MHGURecomp 日志里找到对应的 `ctx=XXXXXXXX` 或 `[dmgtext] user_names.tsv: 0123456789ABCDEF = <EN> | <ZH>` 行；
  3. 复制到 `user_names.tsv` 修改名字，保存后点击 **加载自定义名称表** 即可（手动新增的未知 `key` 默认归为特色招式，在「仅特色招式」和「全部招式」模式下都会显示）。

### 生效优先级与更换字体

* **优先级（高 → 低）**：`user_names.tsv` 精确上下文 `ctx:XXXXXXXX` > `user_names.tsv` 精确 16 位 `key` > `user_names.tsv` 的 `@原名` 批量改名 > 默认表 `move_names.tsv` 中被手动改过/新增的行 > 插件内置精确上下文表（`EXACT_MOVES` + 太刀 `act_no` 特判） > 插件内置 FNV 兜底表（`MOVES`）。随包未改动过的 `move_names.tsv` 默认行不会遮盖内置精确识别。
* **想用自定义字体或生僻繁体字/日文假名**：把任意 **TrueType（`.ttf`，`glyf` 轮廓，非 `.otf`/CFF）** 字体文件改名为 `dmgtext-name.ttf`，替换 `romfs/nativeNX/dmgtext/dmgtext-name.ttf` 后重启游戏即可（如需把 `.otf` 自动转为兼容的 TrueType 子集，可用开发包里的 `scripts/dmgtext_font.py`）。

## 功能

* 全部十四种武器近战/狩技、通用动作（`com` / `airou_com`）及全部 **40 类活跃远程/弹道/炮击/瓶爆/猎虫/猎猫/道具/攻城壳**（轻重弩全部子弹、铳枪炮击/龙击炮、弓箭/曲射/刚射、盾斧榴弹瓶与强属性瓶爆、操虫棍猎虫、猎猫回旋镖/爆弹/支援行动、攻城设施等）共 **1,381 条精确上下文招式 + 904 条 FNV 兜底键**，**100% 完整中文（0 条缺失）**。菜单 **Move names** 可选 Off / Signature moves / All moves。仅猎人及本机猎猫攻击显示招式名；精确上下文识别彻底消除近战键冲突、免疫片手刃药修改 `hit+0x98`，并按玩家动作号准确区分太刀后袈裟斩/侧袈裟斩。
* 招式名优先用**游戏自带的术语**（英文与简体中文，取自武器操作说明与狩技文本），游戏没有命名的
  动作沿用社区标注。
* 按全武器真实物理肉质（近战、远程、猎虫、猎猫均有效）与会心结果分 6 档上色（支持 2 套默认预设、自定义预设增删与独立 RGB/显示开关；默认**曙光风格**且全部 6 档开启）：
  * 弱点（会心，肉质 ≥ 45）→ 绯橙 + `!`，字号 ×1.20
  * 弱点（不会心，肉质 ≥ 45）→ 亮金黄，字号 ×1.05
  * 弱点（负会心，肉质 ≥ 45）→ 紫靛，字号 ×0.95
  * 非弱点（会心）→ 玫红 + `!`，字号 ×1.12
  * 非弱点（不会心）→ 纯白，字号 ×1.00
  * 非弱点（负会心）→ 沉青蓝，字号 ×0.92
* 招式名默认**上下堆叠**于伤害数字正上方（固定跟随打点，默认字号 **100%** = 24 px，柔和降权突出主数字）、**微阴影（Shadow）**（1 次右下轻影，亮刀光下清晰且不发黑），默认上升 **36 px**、全局不透明度 **95%** 且命中 220 ms 后平滑衰减至 **0.62** 余韵半透层透出刀光，首次投影锁锚避免突进/转视角半空互撞；
  可在三种**高频模式**间自由切换：**逐跳紧凑**（默认，独立折名缓存杜绝退让级联复读、避中心安全区扇形排布、局部超 6 条按视觉优先级批量 180 ms 快速退让与高频自适应压缩）/ **伴生整合**（双剑饿狼等低伤伴生追击附着主数字 `[+N]`，减少 50% 跳字数量）/ **同部位累加**（220 ms 内同部位同弱点连续伤害原地累加并标 `xN`）；物理/属性拆分默认展示 **完整 `(物:12/属:3)`**，也可在菜单切换 **紧凑 `(12+3)`（五属性着色、纯 ASCII 零汉字开销）**。
* 队友、随从等其它来源的伤害字号小一些（×0.78）、更轻透（×0.72）且不抢占退让本机飘字，可用 **显示其他猎人和随从的伤害** 关闭。
* 招式名与数字使用 **Noto Sans SC Medium** 的 TrueType (`glyf`) 子集字体（`dmgtext-name.ttf` /
  `dmgtext-num.ttf`，按 SIL OFL 1.1 发布），兼容 Switch Forge 2.0.0 与 MHGURecomp。名字字体覆盖
  **完整 GB2312 全部 6,763 个简体汉字**、招式表全字符与常用标点/罗马数字（共 6,989 个字符，含 95 个
  可打印 ASCII 字符），玩家自定义改名不易缺字；数字字体单独覆盖这 95 个 ASCII 字符。不需要替换游戏的原始字体资源。
* 描边可选 None / Shadow（微阴影，默认）/ Thin / Thick（细/粗档对招式名与物属后缀自动轻一档）。
* 可选诊断日志（默认关闭），开启后每次命中把伤害、来源和招式键写进模拟器日志，每次**空挥近战 / 空射弹道 / 空放带攻击判定的狩技与本机猎猫攻击**也会自动记录武器、动作编号、动作值、`key=`、9 字段，并紧跟着输出可直接复制修改的 `[dmgtext] user_names.tsv: KEY = EN | ZH` 与 `[dmgtext] move_names.tsv: KEY<TAB>source<TAB>EN<TAB>ZH` 行（未收录招式自动填 `signature` 与 `<EN> | <ZH>` 占位）。命中行还带帧号 `frame=`、插件时钟 `t=`（紧跟 `dmg=`）、命中点 `at=`（读不到显示 `-`）和目标对象地址 `target=`。
* 可选 **屏幕调试显示（空挥/命中）**（默认关闭，开启后可调横纵坐标 `0–100%`、大小 `50–200%` 与清空记录）：
  在屏幕上实时显示当前武器/动作编号，以及最近 6 次**空挥近战、空射弹道/炮击、空放攻击类狩技或命中怪物**的 16 位 `KEY`、
  当前中英文招式名、收录状态（特色/普通/未收录）、动作值与全部 9 个哈希字段，不用打怪就能直接空挥对照维护
  `user_names.tsv` / `move_names.tsv`（未实机验证；纯增益/回避/未触发反击类狩技或无瓶能量刃本身不生成攻击判定）。

## 语言

招式名默认显示**中文**（`language = zh`；若缺少 `dmgtext-name.ttf` 字体或招式没有中文名，自动
退回英文）。

如需改为跟随主机/模拟器游戏语言或强制英文，可在 Forge 菜单中切换
`招式名语言：跟随游戏 / 英文 / 中文`（`Name language: Game / English / Chinese`），下方状态行会
显示当前生效的语言（选“跟随游戏”时同时显示检测到的游戏语言）。

## 菜单语言

Forge 菜单默认显示**中文**；勾掉 `中文菜单`（英文菜单里叫 `Chinese menu`）即切回英文。设置保存在
`custom_damage_text.ini` 最后的 `[menu]` 节：`menu_language = 0`（英文）/ `1`（中文）。

菜单语言只影响菜单文字，和上面的招式名语言（`招式名语言` / `Name language`）相互独立：切换一个不会
改另一个，飘字和招式名不受菜单语言影响。`恢复默认` / `Reset to defaults` 不会改菜单语言。

中文菜单使用随包附带的 `romfs/nativeNX/custom_damage_text/custom-damage-text-cjk.ttf`（Noto Sans SC
子集，SIL OFL 1.1，许可全文是同目录的 `OFL.txt`），与飘字字体 `dmgtext/*.ttf` 无关。缺这个字体时
菜单自动显示英文，并提示 `Chinese font custom-damage-text-cjk.ttf missing; menu shown in English.`。
中文菜单的实际显示**未实机验证**。

| English | 中文 |
| --- | --- |
| Enabled | 启用 |
| Chinese menu | 中文菜单 |
| Show hits from other hunters and companions | 显示其他猎人和随从的伤害 |
| Show physical/element breakdown (experimental) | 显示物理/属性拆分（实验性） |
| Full (P/E) / Compact (12+3) | 完整 (物/属) / 紧凑 (12+3) |
| Off | 关闭 |
| Signature moves | 仅特色招式 |
| All moves | 全部招式 |
| Compact / Attach sub-hits / Accumulate part | 逐跳紧凑 / 伴生整合 / 同部位累加 |
| Fold repeated burst names | 连击折叠重复招式名 |
| Game | 跟随游戏 |
| English | 英文 |
| Chinese | 中文 |
| Stacked | 上下堆叠 |
| Inline | 左右并排 |
| Size (%) | 总字号 (%) |
| Number size (%) | 伤害数字字号 (%) |
| Name size (%) | 招式名字号 (%) |
| Split damage size (%) | 物理/属性字号 (%) |
| Duration (ms) | 停留时长 (ms) |
| Rise (px) | 上升距离 (px) |
| Opacity (%) | 不透明度 (%) |
| Fade in / Fade-in (ms) | 淡入开关 / 淡入时长 (ms) |
| Fade out / Fade-out (ms) | 淡出开关 / 淡出时长 (ms) |
| None | 无 |
| Shadow | 微阴影 |
| Thin | 细 |
| Thick | 粗 |
| Native / Sunbreak | 原生风格 / 曙光风格 |
| Add preset / Overwrite / Delete | 新增预设 / 覆盖保存 / 删除 |
| Custom colors & visibility | 自定义颜色与显示 |
| Move name | 招式名（配色条 + 左侧开关） |
| Test popup | 测试飘字 |
| Burst preview | 六连预览 |
| Load default names | 加载默认名称表 |
| Load custom names | 加载自定义名称表 |
| Reset to defaults | 恢复默认（需二次确认：确认恢复 / 取消） |
| In-game stats overlay | 游戏内实时统计窗口（任务内实时显示打点分布、怒态输出占比、挑战者覆盖率［时长与命中/伤害，随暂停/换区自动停表］、节弹、利刃省斩［区分技能利刃/双刀自带/刚刃免耗］、磨刀回斩分类［区分技能/风格自带/武器·狩技·道具］与物理/属性/异常伤害占比，统计层自动封顶斩杀溢出与 1 HP 锁血冗余伤害，支持 X/Y 位置与缩放；怪物死亡后停止累计但窗口继续显示本局数据；集会所自动隐藏并在调位时预览 3 秒，回到集会所后才归档上一局） |
| Include other hunters & companions | 统计其他猎人与随从的伤害 |
| Stats X (%) / Stats Y (%) / Stats size (%) | 统计横坐标 (%) / 统计纵坐标 (%) / 统计大小 (%) |
| Write review to log / Clear current stats | 输出复盘到日志 / 清空本局统计 |
| Current hunt (live) / Last hunt review | 本局实时统计（任务内及怪物死亡后持续显示，怪物死亡后不再累计） / 上一局复盘（回到集会所后自动保留并写入 Forge 日志，0 命中放弃不覆盖） |
| Diagnostic log | 诊断日志 |
| On-screen debug (whiff / hit) | 屏幕调试显示（空挥/命中） |
| Debug X (%) / Debug Y (%) / Debug size (%) | 调试横坐标 (%) / 调试纵坐标 (%) / 调试大小 (%) |
| Clear debug | 清空调试记录 |

## 不能与以下 MOD 同时使用

* **damage numbers r25**（`damage_numbers_capture.nro`）—— 两者挂接同一处命中流程，
  只能二选一。本插件发现入口已被别的插件改写时不会启用，菜单里显示 `Not active`。

## 致谢与许可

见 `CREDITS.md`、`FONT-PROVENANCE.md` 和 `FONT-BUILD.json`。字体是 Noto Sans SC Medium
的子集（© 2014-2021 Adobe），按 SIL OFL 1.1 发布，全文见 `LICENSE-Fonts.txt`。
`LICENSE-HD-Hunter-Font.txt` 只适用于可选的 `--native` 字体解码/采样代码，不授权游戏字形。

游戏文本、HDP 数据与狩技表的原始内容版权归 CAPCOM 所有；对外分发游戏派生数据前请确认
相关权利。

## 卸载

从该 title 的 MOD 目录里删掉 `Custom-Damage-Text` 文件夹即可。如果之前装过其他
文件夹名的旧版本，也一并删除，避免两个插件同时挂接命中流程。存档里的
`custom_damage_text.ini`（以及 0.4.x 留下的 `damage_text.ini`）不影响游戏，可以不管。
