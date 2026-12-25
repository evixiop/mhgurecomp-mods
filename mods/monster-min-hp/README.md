# Monster Min HP — Forge 插件

MHGU 1.4.0 国际版，Title ID `0100770008DD8000`，main Build ID `FB08F1D20FD1204F`，AArch32。
依赖 `mhgu-forge = "=2.0.0"`（适用于 MHGURecomp 内置 Forge 2.0.0 及 Forge 2.0.0+ 加载器）。

任务里勾选的怪物记录固定抽到**原生权重表里的最低血量档**。由原
“Quest monster 1 / 2 minimum HP tier”金手指改写而来，原金手指归档在
`reverse/monster_min_hp.FB08F1D20FD1204F.txt`。

- 支持任务记录第 1–5 只（原金手指只有 1、2），默认开启 1、2。
- “第 N 只”按任务参数记录编号，不是当前实体槽位，也不是地图显示顺序。
- 只影响普通抽档：固定档、弱小招来、Weakener 调整和 0–140 边界钳制都走原流程。
- 在出发前生效；已经生成的怪物不会马上改变血量。
- 关闭插件或取消勾选后，下一次抽档就恢复原生随机；不需要“恢复”条目。
- **未实机验证**：任务画面、输入时机与多人联机未测；客机仍可能被房主参数覆盖。

## 配置

Forge 菜单 `Monster Min HP`（节标题保持 ASCII），菜单支持中文 / 英文（默认中文）。中文用插件自带的字体子集；
字体缺失或图集还没重建时自动显示英文，不会画出乱码。**中文显示未实机验证。**

| 中文菜单 | 英文菜单 | 作用 |
| --- | --- | --- |
| `启用` | `Enabled` | 总开关 |
| `中文菜单` | `Chinese menu` | 切换菜单语言，立即生效 |
| `任务怪物 1..5` | `Quest monster 1..5` | 任务记录第 N 只固定抽最低血量档 |

改动静置约 45 帧（30 fps 约 1.5 s）后自动写盘（未实机验证）。
配置文件 `savedata:/monster_min_hp.ini`（首次运行自动生成，坏文件不会被覆盖）。`language`：`0` = 英文，
`1` = 中文（默认；其他值按默认处理并写日志）。旧版本生成的配置没有 `language` 键，照常读取，按默认中文：

```ini
[general]
enabled = 1
monster1 = 1
monster2 = 1
monster3 = 0
monster4 = 0
monster5 = 0
language = 1      ; 0 = English, 1 = 中文
```

### 中文字体

MHGURecomp 本身**不给 Forge 插件菜单提供中文字形**：它自带的 `mhgurecomp-cjk.otf`（Noto Sans CJK SC 子集）
只用于它自己的设置菜单（F1），日志 `[forge] ImGui 1.92.8 overlay: ... font .../Roboto-Medium.ttf, 15 px;
mod's Chinese glyphs none; ...` 表明 Forge 菜单只有 Roboto 拉丁字体。而且那只字体是 CFF 轮廓，
stb_truetype 画不出来，不能借用。

所以插件自带 `romfs/nativeNX/monster_min_hp/monster-min-hp-cjk.ttf`：从 cat-food-lock 已提交的
Noto Sans SC（wght 400 静态实例，TrueType `glyf` 轮廓，SIL OFL 1.1）裁出，只含 ASCII 和
`plugin/src/text.rs`、`plugin/src/lib.rs` 字符串里用到的字（154 个字符，约 83 KB），不需要联网。
裁字逻辑在 `common/mhgu/menu_font.py`（与 hyper-parts 共用）。加载方式与 hyper-parts 相同：
`forge_onImGuiInit` 里 `ImFont::load(path)`，不传字体配置 / 字形范围；绘制时按加载时的菜单基准字号压入，
字号不随帧变化。改了中文文字后要重跑脚本，测试会检查字体是否覆盖全部菜单字、release 副本是否同步。

## 构建与安装

```powershell
$py = "D:\Software\miniconda\envs\mh\python.exe"
& $py -B mods/monster-min-hp/scripts/build_menu_font.py   # 菜单中文有变化之后(需要 fontTools)
& $py scripts/mod.py build monster-min-hp
& $py scripts/mod.py install monster-min-hp     # 先关游戏
& $py mods/monster-min-hp/tests/test_monster_min_hp.py -v
```

产物：

```text
release/Monster-Min-HP/romfs/nativeNX/plugins/monster_min_hp.nro
release/Monster-Min-HP/romfs/nativeNX/monster_min_hp/monster-min-hp-cjk.ttf   中文菜单字体
release/Monster-Min-HP/romfs/nativeNX/monster_min_hp/OFL.txt                  字体许可证
```

`assets/monster-min-hp-cjk.ttf` 由 `scripts/build_menu_font.py` 生成，不要手改。
装过旧金手指的，删除模拟器里的 `Monster_1_min_hp`、`Monster_2_min_hp`、`Restore_monster_HP`
模组目录。旧金手指在插件加载后会因 `main+0x68310` 守卫不匹配而自动失效。

## 实现与依据

插件用 Forge hook 挂在 selector 入口，**不再使用代码空洞**（原金手指占用
`main+0x13F1E90..0x13F1EEB`，并要避让 Hyper 相关金手指）。安装前核对下表前四个指令字，
不匹配就不安装并写日志。

| 地址 | 指令字 | 含义 |
| --- | --- | --- |
| `68310` | `E92D48F0` | selector 入口 `push {r4-r7, r11, lr}`；`(this, mode, id, roll) -> HP 索引` |
| `6832C` | `EB0D02F0` | `bl 0x3A8EF4`，cache getter(任务对象, id) |
| `68424` | `E713F114` | `sdiv r3, r4, r1`：`roll % 权重和` 选表项（r4 = `roll`） |
| `3A8EF4` | `E59020A4` | getter 入口；按 `quest+0x12D4 + 0x10k`（k = 0..4）比 id，返回 `quest+0x14E0 + 8k` |
| `68314`/`68324` | `E59F0170`/`E79F0000` | 经 GOT `main+0x1838D28` 取任务对象；GOT 值 = `main+0x188AD90` |
| `6837C`/`68380` | `E5D06007`/`E2801003` | mode 0：权重表下标 `cache[7]`，基础档 `cache[3]` |
| `1733678` | — | 5 个权重表指针，表项 `(u16 权重, i16 delta)`，`0xFFFF` 结尾 |

插件逻辑：`mode == 0` 且 getter 对该 id 返回的是勾选记录 `quest+0x14E0+8k` 时，把 `roll` 换成 0
再调用原函数。`0 % 和 = 0`，于是选中表的第一项；离线测试确认每张非空表的第一项都是 delta 最小的一档。
这与原金手指跳板（`mode == 0` 且 getter 结果等于 `[0x188AD90]+0x14E0/0x14E8` 时 `mov r4, #0`）等价。
getter 只读不写，插件在原函数之前用同样的参数多调用一次，不会多访问任何地址。hook 只用整数寄存器。
