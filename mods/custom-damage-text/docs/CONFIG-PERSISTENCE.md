# 设置持久化

> 状态：0.6.0，`plugin/src/config.rs`。菜单改动写进 `savedata:/custom_damage_text.ini`，下次进游戏
> 第一帧读回，完全兼容 0.5.0 旧配置文件。**未实机验证**：以下行为来自代码和 Unicorn 模拟器里的测试。

## 为什么走 savedata + MtFile

Forge 只导出挂载 / 卸载 / 取挂载点 / 查询文件是否存在（`forge_sys::fs`），**没有读/写文件的导入**。
游戏运行中唯一可写的是 savedata（`app:` 是只读 romfs），读写文件只能借游戏自己的 `MtFile`：

```text
MtDti::find("MtFile") -> 实例 -> open(path, mode) -> read / write -> close -> destroy
```

`plugin/src/files.rs` 通过 `MtFile` 的虚表自己调用这几步，不用 forge 的 `MtFile::open`（它打开失败时
不销毁刚创建的对象）。也不用 forge 的 `config` 特性：它的 INI 读取遇到 BOM 或首节之前的键会 panic。
任何一步失败都只是返回值，设置留在内存里继续生效。

## 流程

| 时机 | 函数 | 行为 |
| --- | --- | --- |
| 第一帧（`lib.rs::first_frame`） | `config::load()` | 挂载 savedata 读文件。文件不存在、不是 UTF-8、超过 8 KB → 用默认值，**不动那个文件**；开头的 UTF-8 BOM 会去掉 |
| 菜单每帧 | `config::update()` | 夹到合法范围；与当前值不同时立即生效，标记为待写盘并记下时刻 |
| 每帧 | `config::tick()` | 最后一次改动后等 **1500 ms** 写盘；写失败每 **10 s** 重试，连续失败 **3 次**后放弃，直到下一次改动 |

拖动滑块或调整调色板时每帧都在改值，防抖保证整个拖动过程只写一次。每次写盘都要挂载、卸载 savedata，
卸载会提交存档分区（`nn::fs::CommitSaveData`），所以不能每帧写。

菜单底部显示状态：

| 状态 | 英文菜单 | 中文菜单 |
| --- | --- | --- |
| `Pending` | `Settings: not loaded yet` | `设置：尚未读取` |
| `Defaults` | `Settings: defaults (nothing saved yet)` | `设置：默认值（尚未保存）` |
| `Synced` | `Settings: saved` | `设置：已保存` |
| `Dirty` | `Settings: saving...` | `设置：保存中...` |
| `Failed` | `Settings: could not write savedata, changes last until the game closes` | `设置：无法写入存档，改动只在本次游戏中有效` |

`Reset to defaults`（中文菜单：`恢复默认`）把飘字与颜色设置换成 `Settings::DEFAULT`，但保留 `menu_language`
（界面偏好，否则英文菜单一点就变回中文）以及用户已保存的自定义预设（`[presets]`），随后按同样的防抖写盘。

## 文件格式

```ini
[display]
enabled = 1
names = 2            ; 0 不显示招式名 / 1 只显示特色招式 / 2 全部
burst_mode = compact ; compact 逐跳紧凑 / companion 伴生整合 / accumulate 同部位累加
fold_burst_names = 1 ; 高频同招式连击折叠重复招式名(仅首击/刷新时显示, 其余仅画伤害数字)
name_source = custom ; default 仅默认名称表 / custom 叠加 user_names.tsv
others = 1           ; 是否显示队友、随从等其它来源的伤害
split_element_damage = 0 ; 实验性: 显示物理/属性拆分
split_style = full   ; full 完整 (物:12/属:3) / compact 紧凑 (12+3)
language = zh        ; auto / en / zh
layout = stacked     ; stacked 上下堆叠 / inline 左右并排
size = 100           ; 总字号, 百分比
number_size = 100    ; 伤害数字字号, 百分比
name_size = 100      ; 招式名字号, 百分比(100% = 1080p 下 24 px)
split_size = 100     ; 物理/属性拆分字号, 百分比(完整 100% = 24 px / 紧凑 100% = 20 px)
duration_ms = 1100
rise = 36            ; 上升距离, 1080p 下的像素
opacity = 95         ; 飘字最大不透明度, 百分比(40..100)
fade_in = 1          ; 是否启用淡入动画
fade_in_ms = 50      ; 淡入时长, 毫秒(0..500)
fade_out = 1         ; 是否启用淡出动画
fade_out_ms = 300    ; 淡出时长, 毫秒(0..2000)
outline = 1          ; 0 无 / 1 微阴影 / 2 细 / 3 粗

[colors]
color_name = E2E4E8
color_crit_weak = FF6D1A
color_weak = FFD000
color_feeble_weak = 9A5BFF
color_crit = FF3B7F
color_normal = F7F9FC
color_feeble = 3888E8
show_crit_weak = 1
show_weak = 1
show_feeble_weak = 1
show_crit = 1
show_normal = 1
show_feeble = 1

[presets]            ; 可选, 存在自定义预设时写出(最多 16 条)
preset = 名称|FF3B30,FF7EB6,B45CFF,FFF0A6,FFFFFF,4E82D6,F4F6FA

[stats]
stats_hud = 0        ; 游戏内实时统计窗口(打点分布 / 物理属性伤害占比)
stats_others = 0     ; 是否把其他猎人/随从的伤害计入任务统计
stats_x = 2          ; 统计窗口横坐标, 屏幕宽度百分比(0..100)
stats_y = 52         ; 统计窗口纵坐标, 屏幕高度百分比(0..100)
stats_size = 100     ; 统计窗口字号缩放, 百分比(50..200)

[debug]
diagnostic = 0
debug_hud = 0        ; 屏幕调试显示(空挥/命中招式 key 与字段)
debug_x = 2          ; 调试面板横坐标, 屏幕宽度百分比(0..100)
debug_y = 12         ; 调试面板纵坐标, 屏幕高度百分比(0..100)
debug_size = 100     ; 调试面板字号缩放, 百分比(50..200)

[menu]
menu_language = 1    ; Forge 菜单语言: 0 英文 / 1 中文
```

| 键 | 范围 / 取值 | 默认 | 菜单 |
| --- | --- | --- | --- |
| `enabled` | 0 / 1 | 1 | `Enabled` / `启用` |
| `names` | 0..2 | 2 | `Move names` / `招式名` |
| `burst_mode` | `compact` / `companion` / `accumulate`（亦认 0..2） | `compact` | `Burst mode` / `高频模式`（逐跳紧凑 / 伴生整合 / 同部位累加） |
| `fold_burst_names` | 0 / 1 | 1 | `Fold repeated burst names` / `连击折叠重复招式名` |
| `name_source` | `default` / `custom`（亦认 0 / 1） | `custom` | `Load default names` / `加载默认名称表` 与 `Load custom names` / `加载自定义名称表` |
| `others` | 0 / 1 | 1 | `Show hits from other hunters and companions` / `显示其他猎人和随从的伤害` |
| `split_element_damage` | 0 / 1 | 0 | `Show physical/element breakdown (experimental)` / `显示物理/属性拆分（实验性）` |
| `split_style` | `full` / `compact`（亦认 1 / 0） | `full` | `Split format` / `物属格式`（完整 `(物/属)` / 紧凑 `(12+3)`） |
| `language` | `auto` / `en` / `zh` | `zh` | `Name language` / `招式名语言` |
| `layout` | `stacked` / `inline`（亦认 0 / 1） | `stacked` | `Layout` / `排版方式` |
| `size` | 50..200 | 100 | `Size (%)` / `总字号 (%)` |
| `number_size` | 50..200 | 100 | `Number size (%)` / `伤害数字字号 (%)` |
| `name_size` | 50..200 | 100 | `Name size (%)` / `招式名字号 (%)` |
| `split_size` | 50..200 | 100 | `Split damage size (%)` / `物理/属性字号 (%)` |
| `duration_ms` | 500..5000 | 1100 | `Duration (ms)` / `停留时长 (ms)` |
| `rise` | 0..200 | 36 | `Rise (px)` / `上升距离 (px)` |
| `opacity` | 40..100 | 95 | `Opacity (%)` / `不透明度 (%)` |
| `fade_in` | 0 / 1 | 1 | `Fade in` / `淡入` |
| `fade_in_ms` | 0..500 | 50 | `Fade-in (ms)` / `淡入时长 (ms)`（开启淡入后出现） |
| `fade_out` | 0 / 1 | 1 | `Fade out` / `淡出`（关闭或设为 0 ms 时同步停用中段余韵衰减与拥挤加速淡出） |
| `fade_out_ms` | 0..2000 | 300 | `Fade-out (ms)` / `淡出时长 (ms)`（同行开关开启时显示，兼容读取旧键 `fade_out_pct`） |
| `outline` | 0..3（亦认 `none`/`shadow`/`thin`/`thick`） | 1 | `Outline` / `描边`（无 / 微阴影 / 细 / 粗） |
| `color_name` | 6 位十六进制 RGB（`RRGGBB` / `0xRRGGBB`） | `E2E4E8` | `Custom colors & visibility` → `Move name` / `招式名`（默认曙光风格，随预设切换） |
| `color_crit_weak` | 6 位十六进制 RGB | `FF6D1A` | `Custom colors & visibility` → `Weakpoint (Crit)` / `弱点（会心）` |
| `color_weak` | 6 位十六进制 RGB | `FFD000` | `Custom colors & visibility` → `Weakpoint (Normal)` / `弱点（不会心）` |
| `color_feeble_weak` | 6 位十六进制 RGB | `9A5BFF` | `Custom colors & visibility` → `Weakpoint (Feeble)` / `弱点（负会心）` |
| `color_crit` | 6 位十六进制 RGB | `FF3B7F` | `Custom colors & visibility` → `Non-weak (Crit)` / `非弱点（会心）` |
| `color_normal` | 6 位十六进制 RGB | `F7F9FC` | `Custom colors & visibility` → `Non-weak (Normal)` / `非弱点（不会心）` |
| `color_feeble` | 6 位十六进制 RGB | `3888E8` | `Custom colors & visibility` → `Non-weak (Feeble)` / `非弱点（负会心）` |
| `show_crit_weak` | 0 / 1 | 1 | `弱点（会心）` 同行左侧勾选框（默认开启） |
| `show_weak` | 0 / 1 | 1 | `弱点（不会心）` 同行左侧勾选框（默认开启） |
| `show_feeble_weak` | 0 / 1 | 1 | `弱点（负会心）` 同行左侧勾选框（默认开启） |
| `show_crit` | 0 / 1 | 1 | `非弱点（会心）` 同行左侧勾选框（默认开启） |
| `show_normal` | 0 / 1 | 1 | `非弱点（不会心）` 同行左侧勾选框（默认开启） |
| `show_feeble` | 0 / 1 | 1 | `非弱点（负会心）` 同行左侧勾选框（默认开启） |
| `preset` | `<名称>\|<7个6位RGB逗号分隔>`（兼容旧 6 色格式，可重复，最多 16 条；名称可留空自动编号） | 无 | `Color presets` / `配色方案`（新增 / 覆盖保存 / 同名覆盖 / 应用 / 删除；默认 2 套不可删不可覆盖） |
| `stats_hud` | 0 / 1 | 0 | `In-game stats overlay` / `游戏内实时统计窗口` |
| `stats_others` | 0 / 1 | 0 | `Include other hunters & companions` / `统计其他猎人与随从的伤害` |
| `stats_x` | 0..100 | 2 | `Stats X (%)` / `统计横坐标 (%)`（开启游戏内实时统计窗口后出现） |
| `stats_y` | 0..100 | 52 | `Stats Y (%)` / `统计纵坐标 (%)`（开启游戏内实时统计窗口后出现） |
| `stats_size` | 50..200 | 100 | `Stats size (%)` / `统计大小 (%)`（开启游戏内实时统计窗口后出现） |
| `diagnostic` | 0 / 1 | 0 | `Diagnostic log` / `诊断日志` |
| `debug_hud` | 0 / 1 | 0 | `On-screen debug (whiff / hit)` / `屏幕调试显示（空挥/命中）` |
| `debug_x` | 0..100 | 2 | `Debug X (%)` / `调试横坐标 (%)`（开启屏幕调试显示后出现） |
| `debug_y` | 0..100 | 12 | `Debug Y (%)` / `调试纵坐标 (%)`（开启屏幕调试显示后出现） |
| `debug_size` | 50..200 | 100 | `Debug size (%)` / `调试大小 (%)`（开启屏幕调试显示后出现） |
| `menu_language` | 0 / 1 | 1 | `Chinese menu` / `中文菜单`（只切换菜单语言） |

解析规则：

- 宽松解析，不区分节（全部键名全局唯一）；`;` / `#` 之后是注释（颜色值写 6 位十六进制 `RRGGBB`，不带 `#`，
  避免被注释截断）。
- 缺的键、解析不了的值用默认值，不认识的键忽略，越界的数值夹回范围（0.5.0 旧配置文件可直接平滑升级）。
- `menu_language` 只认 `0` / `1`；别的值记一条 warn 后用默认值 1，始终写在文件最后的 `[menu]` 节。
- `language`（招式名语言，只影响飘字）与 `menu_language`（菜单语言，只影响菜单文字）相互独立。
- 删除该文件即可回到默认值。

实际字号：伤害数字 = `40 px × size% × number_size% × (屏幕高 / 1080) × 他人(0.78) × 档位倍率`（弱点会心 `1.20` /
非弱点会心 `1.12` / 弱点不会心 `1.05` / 非弱点不会心 `1.00` / 弱点负会心 `0.95` / 非弱点负会心 `0.92`）；招式名 = `24 px × size% × name_size% × (屏幕高 / 1080)
× 他人(0.78)`（不随档位变化，减少 CJK 图集烘焙）。两者均取整，见 `PERFORMANCE.md`。

## 风险 / 未验证

- `MtDti::find` 依赖 main 模块里的固定偏移，只对 1.4.0 国际版成立。
- 没有在模拟器/真机上实际写过 savedata；`MtFile` 的真实返回值（`size()`、`read()`、`write()`）仍需实机确认。
- 若 Forge 的未来版本改变 `forge_sys::fs` 的导入，需同步调整 `files.rs`。
