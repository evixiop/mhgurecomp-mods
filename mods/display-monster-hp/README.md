# Display Monster HP — Forge 插件

MHGU 1.4.0 国际版，Title ID `0100770008DD8000`，main Build ID `FB08F1D20FD1204F`，AArch32。
依赖 `mhgu-forge = "=2.0.0"`。可在 **MHGU Recomp**（内置 Forge 2.0.0，不需要 Forge 本体）和
yuzu + Forge 加载器上使用。

在画面上实时显示当前区域内大型怪物的**当前血量 / 最大血量、百分比和血条**。

- 每只大型怪物一行：`Monster N   12345 / 20000  61.7%`，下方血条；>50% 绿、>25% 黄、其余红。
- 编号是怪物 manager 十个槽位里大型怪物的顺序（与 Monster Size 相同），跳过空槽和小怪；
  怪物换区、离开、加入后会变化，不是任务记录编号。
- 只显示同区域的怪物（manager 只放当前区域的对象）；不在任务里或区域里没有大型怪物时什么都不画。
- 每 6 帧读一次，只读不写，不装 hook、不改代码；悬浮窗关闭且菜单没在看时不访问游戏内存。
- 联机时显示本机看到的血量，客机可能比房主略有延迟。
- 画面上的悬浮窗始终是英文 / ASCII（用 Forge 自带的拉丁字体），菜单语言不影响它。
- **未实机验证**：任务内显示、各分辨率下的位置与多人联机未测。

## 安装

**MHGU Recomp**：把 `release/Display-Monster-HP/` 整个文件夹放进 recomp 的 `mods\` 目录：

```text
MHGURecomp\mods\Display-Monster-HP\romfs\nativeNX\plugins\display_monster_hp.nro
MHGURecomp\mods\Display-Monster-HP\romfs\nativeNX\display_monster_hp\display-monster-hp-cjk.ttf
MHGURecomp\mods\Display-Monster-HP\romfs\nativeNX\display_monster_hp\OFL.txt
```

启动后 `log.txt` 里应有 `[forge] [INFO] [display_monster_hp] loaded at ...` 和
`[display_monster_hp] cjk font loaded, ...`。设置菜单按 Insert 打开
（或设置界面 Mods 页底部的 **Open the Forge menu**）。

**yuzu + Forge**：`python scripts/mod.py install display-monster-hp`（先关模拟器），需要另装 Forge 加载器。

## 配置

Forge 菜单 `Display Monster HP`（节标题保持 ASCII）支持中文 / 英文（默认中文），下面列出当前读到的每只怪物。
改动静置约 45 帧（30 fps 约 1.5 s）后自动写盘，没有保存按钮（未实机验证）。

| 中文菜单 | 英文菜单 | 作用 |
| --- | --- | --- |
| `启用` | `Enabled` | 显示悬浮窗 |
| `中文菜单` | `Chinese menu` | 切换菜单语言，立即生效 |
| `血条` | `HP bar` | 每行下方的血条 |
| `百分比` | `Percent` | 显示剩余百分比 |
| `背景` | `Background` | 半透明黑色底板 |
| `位置 X (%)` / `位置 Y (%)` | `Position X (%)` / `Position Y (%)` | 悬浮窗左上角位置 |
| `大小 (%)` | `Scale (%)` | 字号与尺寸，50–300 |
| `大型怪物 N：当前 / 最大 (百分比)` | `Monster N: hp / max (percent)` | 菜单里的怪物列表 |
| `不在任务中（没有怪物列表）。` | `Monster manager: not present (not in a quest).` | 不在任务里 |
| `当前区域没有大型怪物。` | `No large monster in this area.` | 区域里没有大型怪物 |
| `改动会自动保存。` | `Changes are saved automatically.` | 自动保存提示 |

中文用插件自带的字体子集 `romfs/nativeNX/display_monster_hp/display-monster-hp-cjk.ttf`（从 cat-food-lock 的
Noto Sans SC 子集裁出，TrueType `glyf` 轮廓，SIL OFL 1.1，只含 ASCII 和菜单用到的字），只用于 Forge 菜单；
字体缺失或图集还没重建时自动显示英文，不会画出乱码（勾着 `Chinese menu` 而字体缺失时菜单里会有英文提示）。
字体模块共用 `common/forge/menu_font.rs`，裁字共用 `common/mhgu/menu_font.py`；改了 `plugin/src/text.rs`
的中文后运行 `python -B mods/display-monster-hp/scripts/build_menu_font.py`。**中文显示未实机验证。**

配置文件 `savedata:/display_monster_hp.ini`（首次运行自动生成，坏文件不会被覆盖）。`language` 追加在最后
（`0` = 英文，`1` = 中文，其他值写日志警告后按默认值 `1`），旧版本的配置文件照常读取，缺的键按默认值：

```ini
[general]
enabled = 1
x = 78
y = 3
scale = 100
bar = 1
percent = 1
background = 1
language = 1
```

`x` / `y` 是悬浮窗左上角占屏幕宽 / 高的百分比，超出屏幕时自动贴边。

## 构建与测试

```powershell
python -B mods/display-monster-hp/scripts/build_menu_font.py   # 改了 text.rs 的中文后
python scripts/mod.py build display-monster-hp
python mods/display-monster-hp/tests/test_display_monster_hp.py -v
python mods/display-monster-hp/tests/test_menu_text.py -v
```

产物：`release/Display-Monster-HP/romfs/nativeNX/plugins/display_monster_hp.nro`，以及中文字体
`release/Display-Monster-HP/romfs/nativeNX/display_monster_hp/display-monster-hp-cjk.ttf` + `OFL.txt`。

## 实现与依据

怪物选择与 Monster Size 相同：`[main+0x1851FE0]` 非空，`manager+0x1C` 十个槽位，
`actor+0xB5F7` 分类字节等于 0 的是大型怪物，`param = [actor+0x1428]`。血量在 param 里：

| 偏移 | 类型 | 含义 |
| --- | --- | --- |
| `param+0x370` | i32 | 当前血量 |
| `param+0x374` | i32 | 最大血量 |

证据是扣血函数 `main+0x97DDC`（入口 `r0 = actor`）：

| 地址 | 指令字 | 含义 |
| --- | --- | --- |
| `97DEC` | `E1A09000` | `mov r9, r0`：r9 = actor |
| `97DF0` | `E3010428` | `movw r0, #0x1428` |
| `97DF8` | `E7BA6000` | `ldr r6, [r10, r0]!`：r10 = actor + 0x1428，r6 = param |
| `98BA4` | `E59A1000` | `ldr r1, [r10]`：r1 = param |
| `98BB0` | `E5910370` | `ldr r0, [r1, #0x370]`：当前血量 |
| `98BB4` | `E5912374` | `ldr r2, [r1, #0x374]`：最大血量 |
| `98BB8` | `E0403006` | `sub r3, r0, r6`：减去伤害 |
| `98BC0` | `E5813370` | `str r3, [r1, #0x370]`：写回 |
| `98BCC`…`98BFC` | — | 重读 `+0x370`，`< 0` 写 0、`> max` 写最大值 |

公开的 Switch overlay（jinghaihan/mhgu-overlay）用 actor 相对 `0x17B0` / `0x17B4` 读血量、
`0x15F0` 读体型倍率，与这里的 `param = actor + 0x1440` 内嵌时一致（`0x1440 + 0x370`、
`0x1440 + 0x1B0`）；插件仍按游戏代码的路径走 `[actor+0x1428]`，不假设内嵌。

安装前核对上表中 `5CEC8`（槽位表）、`97DF0`、`97DF8`、`98BB4`、`98BC0`、`98BCC` 六个指令字，
不匹配就不安装并写日志。`98BB0` 不核对：秒杀 / 留 1 血类金手指会改写它。
读内存前用 `svcQueryMemory`（`common/forge/mem.rs`，与 Monster Size 共用）确认 manager 槽位表、
`actor..actor+0xB5F8` 和 `param+0x370..+0x378` 可读；最大血量要在 1–10,000,000 且当前血量不超过最大值，
否则跳过该对象。

`forge_onImGuiInit` 只有一个：`common/forge/menu_font.rs` 的 `init` 先 `igSetCurrentContext`（悬浮窗
绘制用加载器的 ImGui 上下文，原来这里只做这一步），再 `ImFont::load` 装中文菜单字体。新字体只在菜单里
`push_font` / `pop_font` 之间使用，不改默认字体；悬浮窗在每帧回调里用 `igGetFont()` 取当前（默认）字体。
