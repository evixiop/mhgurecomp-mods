# 猫饭技能锁定 (Cat Food Skill Lock)

把 MHGU 1.4.0 的自定义猫饭金手指改成 forge-rs 插件，并去掉"必须先吃一次猫饭"的前置条件：
三个技能 ID 常驻在猫饭记录里，村里和任务中都生效；还可以直接按**餐品ID**套用整份饭
（体力/耐力 + 攻击/防御/耐性等食事效果）。

```text
[攻大短催磨刀猫饭]
540D0000 01896C20
780D0000 00000029
610D0000 00000000 0000003B
780D0000 00000001
610D0000 00000000 00000035
780D0000 00000001
610D0000 00000000 00000031
```

- 目标：`0100770008DD8000` v1.4.0，Build ID `FB08F1D20FD1204F`，ARM32。
- 默认技能：`0x3B` 猫之骑乘高手、`0x35` 猫之短期催眠术、`0x31` 猫之打磨术（与原金手指一致）。
- 产物：`plugin/food_skill_lock.nro`，放进 `romfs/nativeNX/plugins/`。

## 1. 原金手指逐条解码

DMNT cheat VM 语义（`common/dmnt-vm/upstream/dmnt_cheat_vm.cpp`）：

| 行 | 语义 | 结果 |
| --- | --- | --- |
| `540D0000 01896C20` | `5TMR0000`：寄存器 D = `*(u32*)(main + 0x1896C20)` | D = 技能表对象指针 |
| `780D0000 00000029` | `7T0RC000`：寄存器 D += 0x29 | 指向技能记录的三个技能槽 |
| `610D0000 … 0000003B` | `6T0RIor0`：`*(u8*)D = 0x3B` | 第 1 个技能 |
| `780D0000 00000001` | D += 1 | |
| `610D0000 … 00000035` | `*(u8*)D = 0x35` | 第 2 个技能 |
| `780D0000 00000001` | D += 1 | |
| `610D0000 … 00000031` | `*(u8*)D = 0x31` | 第 3 个技能 |

即：把 `技能表对象 + 0x29` 起的三个字节写成 `3B 35 31`。

## 2. 逆向结论（main 1.4.0）

| 偏移 | 含义 | 证据 |
| --- | --- | --- |
| `main+0x1838BC4` | GOT 槽，值为 `main+0x1896C20` | `.data` 表项；`scripts/re/pic_xref.py refs 01896C20` |
| `main+0x1896C20` | 全局指针（技能表对象，.bss，构造时写入） | 构造 `main+0x4CF438` 在 `0x4CF554` 执行 `str this, [&global]` |
| `技能表对象+0x1C` | 料理记录（访问器 `main+0x4D31AC`） | `add r0, r0, #0x1C` |
| `技能表对象+0x2C` | 酱料/饮品记录（访问器 `main+0x4D31BC`） | `add r0, r0, #0x2C` |
| `main+0x1A5D5C` | 吃猫饭：清空两条记录后按菜谱项写入 | 唯一调用者 `main+0x731718`（食堂状态机） |
| `main+0x4D3A08` | `(record, skillId) -> bool` | 多处技能判定经 `main+0x26FE10` 转发 |

### 2.1 记录结构

两条记录都是 16 字节：

| 偏移 | 含义 |
| --- | --- |
| `+0x04` | 料理的体力 / 调理法的体力（菜谱项 `+0x0D` / `+0x0F` 原值，面板就显示这个） |
| `+0x05` | 耐力：料理那条是 `菜谱项+0x0E + 0x19`（上限 `0x32`），调理法那条是 `+0x10` 原值 |
| `+0x06..+0x0C` | 7 字节食事效果（攻击 / 防御 / 耐性） |
| `+0x0D..+0x0F` | 三个技能 ID |

吃一次饭时 `main+0x1A5D5C` 会同时写两条：

```text
料理记录(+0x1C):  +4 = 菜谱项+0x0D                        +5 = 菜谱项+0x0E+0x19(上限0x32)  +6..+0xC = +0x11..+0x17
酱料记录(+0x2C):  +4 = 菜谱项+0x0F                        +5 = 菜谱项+0x10(不加0x19)       +6..+0xC = +0x18..+0x1E
```

**耐力的 `+0x19`**（`0x1A5DB8..0x1A5DF8`）：只有"今天还没吃饭"（`玩家+0x1D`、`玩家+0x1E` 都是 0）
**且**餐品已解锁（`main+0x1A6B40(player, 餐品序号) == 1`）时才用 `+0x0E + 0x19`，否则直接写
`0x32`。所以菜谱项里写 25 的餐品（例如 16 号），面板上显示的是 **50**，不是 25 ——
[data/meals.tsv](data/meals.tsv) 里 `stamina` 是菜谱项原值，`stamina_applied` 才是面板值。
插件 `apply_meal` 复刻了这条换算（`main+0x1A6B40` 那个解锁判断没有复制）。

**关键**：三个技能在**第一条记录**（`+0x0D..+0x0F`），食事效果（攻击力UP / 防御力UP /
耐性UP）两条记录各有一段，游戏两段都会读。只写第一条记录的技能、不写效果字节时，
面板上就看不到攻击加成——这是之前"面板没有攻大"的原因。

### 2.2 三个技能 ID 对应哪个技能

`romfs/nativeNX/table/catSkillData_eng.gmd` 共 66 条，ID = 消息序号 ÷ 3：

| ID | 中文 | English | 效果 |
| --- | --- | --- | --- |
| `0x3B` | 猫之骑乘高手 | Felyne Rider | 更容易骑乘 |
| `0x35` | 猫之短期催眠术 | Felyne Booster | 任务开始时临时提升攻/防 |
| `0x31` | 猫之打磨术 | Felyne Polisher | 加快研磨速度 |

66 个猫饭技能里**没有**"攻击力UP【大】"。攻撃力UP / 防御力UP / 耐性UP 属于
**食事效果**（`Kitchen_eng.gmd` 226–246：Attack (S/M/L)、Defense (S/M/L)、各属性耐性），
写在记录的 `+0x06..+0x0C` 里。

### 2.3 餐品ID

**餐品ID = 食堂列表里的位置**（菜单顺序与游戏内看到的一致）。它指向 `kitchenListMenu.kcm`
里的餐品项（99 项 × 0x23 字节），运行时会整表拷到玩家菜谱表（`玩家+0x1E4`）。

| 餐品项 | 含义 |
| --- | --- |
| `+0x04` / `+0x08` | 料理编号 / 调理法编号（`-1` = 空项；料理编号会在多行里复用） |
| `+0x0C` | 菜单等级 1/2/3 |
| `+0x0D` / `+0x0E` | 料理的体力 / 耐力（菜单里的原值；耐力进记录时 `+0x19` 后封顶 `0x32`，见 §2.1） |
| `+0x0F` / `+0x10` | 调理法的体力 / 耐力 |
| `+0x11..+0x17` | 料理的 7 字节食事效果 = 面板加成 |
| `+0x18..+0x1E` | 调理法的 7 字节食事效果（同一档位的另一套刻度） |

效果字节的**下标就是效果种类**：

```text
下标  0    1    2    3    4    5    6
名称  攻击 防御 火耐 水耐 雷耐 冰耐 龙耐
```

料理那一段的数值就是人物面板上看到的加成，档位阈值严格取自游戏代码 `main+0x1A74A4..0x1A77B0`
（`Kitchen_*.gmd[226..246]` 仅含小/中/大三档，无“特大”）：

```text
攻击 3/5/7 = 小/中/大 (<=4 / <=6 / >=7, 0x1A775C..0x1A7780)
防御 7/10/15 = 小/中/大 (<=9 / <=14 / >=15, 0x1A7784..0x1A77A4)
耐性 3/5/7/10 = 小/中/中/大 (<=4 / <=9 / >=10, 0x1A74E0..0x1A773C; 5 与 7 均显示【中】)
```

> 注：99 项中 `meal_id = 0, 43, 58, 71, 84, 97, 98` 的 7 项在 kcm 里 `dish_id / sauce_id = -1`，
> 它们是游戏的**推车摊基础套餐**（如 `#0 推车摊的究极套餐` / `Ultimate Rice`），在 `Kitchen_*.gmd`
> 里有真实名称，也会正常写入体力/耐力（例如 `#0` 提供体力 +50、耐力 +50），只是 7 字节攻防/耐性为 0。

酱料那一段（`+0x18..+0x1E`）是同一档位在另一套刻度上的取值（攻击 7/14/20、耐性 10/20/30），
**不与上面相加**；它同样由 `main+0x1A5D5C` 写进酱料记录，插件的做法是把两段原样抄进
两条记录，所以结果和真吃一次饭完全一致。

**餐品名**：全部取自 `Kitchen_chS.gmd` / `Kitchen_eng.gmd`，不是推测。菜单 99 项的名字在
GMD 里分成两段，中间夹着 UI 文本、食材名和调理法名：

```text
134..210  菜单前 77 项(表内序 0..76)  →  餐品名 = GMD[134 + 表内序]
211..250  UI 文本(211 = "请选择第一种食材")
251..264  14 个食材名
265..286  菜单后 22 项(表内序 77..98, G 级) →  餐品名 = GMD[265 + 表内序 - 77]
287..300  14 个调理法/口味名(287 = "【清淡】")
```

`scripts/export_cat_food_meals.py` 的 `validate_names()` 每次导出都用 `211` / `287` 这两个
标记句钉住两段名字的边界，并要求 99 条名字齐全、不重复，再拿 4 个游戏内实测锚点
（meal 96 / 89 / 50 / 16）校验偏移；任一条不成立就报错退出，不会静默产出错名。
所以 `meals.tsv` 的 `name_source` 只有 `gmd`（游戏文本）和 `verified`（另外在游戏里核对过）。

完整 99 项（含餐品名、体力/耐力、七种效果数值与大/中/小）见
[data/meals.tsv](data/meals.tsv) 与 [docs/MEALS.md](docs/MEALS.md)，由
`scripts/export_cat_food_meals.py` 从 kcm + `Kitchen_*.gmd` 生成。

表里还有 `dish_skills` / `sauce_skills` 两列：按料理编号 / 调理法编号直接索引
`kitchenListSkillSet.kcs` 得到的**技能行内容**（`id(名称)`）。kcs 每行
`{group, level, skill0..2}`，最多 3 个技能，占位值是 0/66/67。

> 这两列**不等于**该餐品最终拿到的技能。游戏把技能先算进 `玩家+0x24`（3 组 × 3 字节），
> 再由 `main+0x1A5D5C` 从 `玩家+0xF0..0xF2` 抄进记录；具体取哪几行还需要一份
> 游戏内实测样本才能定死。`MEALS.md` 底部附了 0x01–0x41 的技能 ID 对照表
> （来自 `reverse/NS怪猎GU_v1.4猫饭自定义.txt`），配置里的 `skill1..3` 直接填十进制值。

几个关键条目：

| 用途 | meal_id | 餐品 | 体力 | 耐力(面板) | 效果 |
| --- | --- | --- | --- | --- | --- |
| 攻击最高（默认） | **16** | 伏特加蒸贝鲁纳茄子 | 50 | 50 | 攻击大 7 + 龙耐小 3 |
| 防御最高 | **11** | 吟酿酒糟腌贝鲁纳茄子 | 50 | 50 | 防御大 15 + 龙耐小 3 |

（`耐力(面板)` 是记录里的值；菜谱项 `+0x0E` 原值两份都是 25，见 §2.1。）

游戏里显示的顺序与表内顺序相反，插件内部做 `98 - meal_id` 换算，所以配置里直接写
**游戏里看到的序号**即可。套用餐品ID 会：

1. 按上表把两条记录一起写好（和吃一次饭完全相同的数据）；
2. 标记"今天吃过饭"（`玩家+0x1F = 1`、`玩家+0x21 = 餐品ID`）；
3. 之后每帧锁定，换场景 / 重进任务都不会丢。

如果点预设时还没进存档（玩家/技能表指针还没出现），插件会把它记成"待套用"，
每 64 帧重试一次，进存档后自动补上，不需要再点一遍。

## 3. 配置文件

存在**存档目录**（Forge 只能写 savedata）：

```text
<savedata>:/cat_food_lock.ini
```

yuzu / Eden 一般是
`%APPDATA%\yuzu\nand\user\save\0000000000000000\0100770008DD8000\<uid>\cat_food_lock.ini`
（Eden 把 `yuzu` 换成 `eden`）。首次启动自动生成模板（若存档里已有旧版 `food_skill_lock.ini` 会自动读取并迁移至 `cat_food_lock.ini`）；仓库里也放了一份带注释的
[cat_food_lock.ini](./cat_food_lock.ini) 可直接复制过去。

```ini
[general]
enabled = 1
active = 0
skill1 = 59        ; 0x3B 猫之骑乘高手
skill2 = 53        ; 0x35 猫之短期催眠术
skill3 = 49        ; 0x31 猫之打磨术
meal = -1          ; 餐品ID: -1 = 不改, -2 = 自动攻击最高, N = 指定
language = 1       ; Forge 菜单语言: 0 = 英文, 1 = 中文(默认)

[preset.0]
name = default
skill1 = 59
skill2 = 53
skill3 = 49
meal = 16
```

- 最多 16 个 `[preset.N]`（N 不必连续），缺项用 `[general]` 补。
- 数值支持十进制与 `0x` 十六进制（例如 `skill1 = 59` 或 `skill1 = 0x3B`），后面可以写行尾注释（`;` 或 `#`），解析时会自动忽略；解析失败会在日志里提示
  `config value ... is not a number`。
- `diagnostic = 1` 等同于菜单里的 `Diagnostic log` 勾选框：打开后每次写内存都会打日志。
- `meal = -1` 只换技能、不动饭餐；`meal >= 0` 套用该餐品；`meal = -2` 自动挑
  **攻击加成最高**的一份（先比料理段、再比酱料段，并列取序号最小，结果是 16，
  与手写 `16` 等价）。
- 默认 `16` = 攻击大 7 + 龙耐小 3、体力 50 / 耐力 50（菜谱项原值 25，面板值走 §2.1 的 `+0x19`）。
- `language`（追加在 `[general]` 最后）：Forge 菜单的语言，`0` = 英文、`1` = 中文（默认）。
  旧配置没有这个键时用默认值 `1`；写了 `0`/`1` 以外的值会在日志里记一条
  `language = N unknown (0 = English, 1 = Chinese); using default` 再用默认值。
  菜单里的 `中文菜单` / `Chinese menu` 勾选框改的就是它，并随自动保存写回。
  它**只管菜单文字**，与 `[preset.N] name` 无关：预设名照原样显示（本模组原来没有别的语言设置，
  所以键名就叫 `language`）。

### 3.1 效果字节怎么读

记录 `+0x06..+0x0C` 的 7 字节，下标即效果种类，数值就是加成：

```text
记录 +6..+0xC = 07 00 00 00 00 00 03   → 攻击 7 + 龙耐 3
```

这正是你之前看到的"人物面板攻击力 +7"。完整 99 份餐品的数值见
[data/meals.tsv](data/meals.tsv)。

## 4. 菜单

Forge 主窗口 → `Cat Food Skill Lock`（节标题保持 ASCII，与其他插件一致）。
菜单有中文 / 英文两套文字（`plugin/src/text.rs` 的 `EN_TEXT` / `ZH_TEXT`），默认中文；
勾掉 `中文菜单` 立即切回英文，再勾上立即切回中文（不需要重启）。

| 英文 | 中文 | 控件 ID | 作用 |
| --- | --- | --- | --- |
| `Enabled` | `启用` | `###cat_food_lock_enabled` | 总开关；关掉后不再写内存 |
| `Chinese menu` | `中文菜单` | `###cat_food_lock_language` | 菜单语言，对应 INI `language` |
| `Meal id (-2 auto, -1 keep)` | `餐品ID (-2 自动, -1 不改动)` | `###cat_food_lock_meal` | 位于配置项最上方；餐品ID 滑条：`0..98` = 游戏内看到的序号，拖完松手即套用；`-2` = 自动挑攻击最高，`-1` = 不改动当前饭餐 |
| 滑条下面两行 | 同左 | — | 中英本地化即时详情（**未实机验证**）：第 1 行为餐品名（如 `餐品：伏特加蒸贝鲁纳茄子` / `Meal: Steamed Bherna Eggplant`；选 `-2` 自动且菜谱表就绪时直接显示实际选中的餐品，如 `自动 → #16 伏特加蒸贝鲁纳茄子`），第 2 行为 `体力 +50  耐力 +50  \|  ` 与按属性分色高亮的食事效果（攻=橙红、防=蓝、火=红、水=青、雷=黄、冰=浅蓝、龙=紫，如 `攻击【大】+7  龙耐性【小】+3` / `Attack (L) +7  Dragon Res (S) +3`）；7 份推车摊基础套餐显示灰色 `无攻防/耐性加成`；若遇到全 0 空占位项则显示 `（空占位项，无效果）`；平时隐藏内部字段（表内序 / 原始耐力），仅勾选 `诊断日志` 后额外多显示一行灰色 `[diag] table ... raw_sta ...` |
| `Skill slot 1/2/3` | `技能槽 1/2/3` | `###cat_food_lock_skill1/2/3` | 下拉框（`0x00..=0x41`，**未实机验证**），直接显示 `0x3B 猫之骑乘高手` / `0x3B Felyne Rider`，每个槽下方附一行灰色自动换行的官方效果说明（来源 `catSkillData_*.gmd`） |
| `Preset name` | `预设名` | `###cat_food_lock_preset_name` | 新增/覆盖预设时的自定义名称输入框（**未实机验证**）；留空时新增会按当前餐品主效果与技能自动命名（如 `攻大 骑乘高手/短期催眠术/打磨术`），覆盖时留空则保留原名 |
| `Save as new preset` | `存为新预设` | `###cat_food_lock_preset_add` | 把当前餐品ID 与 3 个技能追加为新预设（最多 16 个，满额显示上限提示），随自动保存写回 `cat_food_lock.ini` |
| `P0 - default` … + `Update` / `Del` | `P0 - ...` + `覆盖` / `删除` | `###cat_food_lock_preset0` / `_update0` / `_delete0` … | 点击主按钮整套套用（技能 + 餐品ID，**立即生效**）；点 `覆盖` 用当前配置更新该预设（输入框非空时同步改名）；点 `删除` 移除该预设；名字为空或画不出来时显示 `P0 - preset` / `P0 - 预设` |
| `Diagnostic log` | `诊断日志` | `###cat_food_lock_diagnostic` | 打印诊断日志：技能表对象地址、两条记录的饭参数、每次写回改了几字节，并在餐品详情下多显示一行 `[diag]` 内部调试字段 |
| `Changes are saved automatically.` | `改动会自动保存。` | — | 提示行：改动静置约 45 帧（30 fps 约 1.5 s）后自动把开关、预设列表、技能、餐品选择（含 `-2` 自动）和菜单语言写回 `cat_food_lock.ini`（`common/forge/autosave.rs`；未实机验证） |

两种语言的控件 ID（`###` 之后）相同，切换语言不影响控件状态。预设按钮的 ID 只含下标，
在 `lib.rs` 的 `preset_label` 里运行时拼出（`###cat_food_lock_preset<N>`）。

`Diagnostic log` 打开后，日志里会出现这些行（关掉后只剩启动时的加载信息）：

```text
[foodlock] rewrote 6 byte(s) at 50ad93c0                      每次钉回记录改了字节
[foodlock] skill list 50ad93c0: dish [32, ...] sauce [...]    首次拿到技能表对象
[foodlock] meal_apply: dish [32, ...] sauce [...]             游戏写记录之后
```

### 4.1 菜单里的中文

Forge 加载器只给 ImGui 装了一只拉丁字体
（`app:/nativeNX/forge/fonts/Roboto-Medium.ttf`，896 个字形，**没有任何中日韩字形**），
所以 `name = 攻大短催磨刀骑乘` 这样的中文在菜单里必然是乱码。

插件的处理：在 `forge_onImGuiInit` 里再补一只自带的中文字体

```text
app:/nativeNX/catfood/catfood-cjk.ttf
```

- Noto Sans SC 的 **ASCII + GB2312 子集**（约 2.4 MB，`SIL Open Font License 1.1`，
  许可证随包放在同目录的 `OFL.txt`）；
- **必须是 TrueType 轮廓（`glyf`）**：ImGui 用 stb_truetype 光栅化，它画不出 Noto 那种
  CID-keyed CFF（`.otf`）轮廓——字形能进图集，但像素是错位的，菜单里就表现为乱码。
  脚本因此取 Google Fonts 的可变 TTF，先把 `wght` 定到 400 再裁剪；
- **只能用 `ImFont::load(path)`**（ImGui 默认配置 + 1.92 按需烘焙），不要自己传
  `ImFontConfig` / `GlyphRanges`：插件编译用的绑定结构与加载器里的 ImGui 结构体不一致时，
  那张范围表会被误读成空，每个字都退化成 **notdef 方框**——表现为 `AdvanceX = 0`、
  所有字包围盒完全相同，屏幕上就是乱码。`custom-damage-text` 加载日文字体走的正是
  `load()` 这条路，已在本加载器上验证可用；
- 按钮画的字号沿用 Forge 的 `style.FontSizeBase`（默认 15.0）——ImGui 1.92 的
  `PushFont(font, size)` 必须显式给基准字号，传 0 会画成 0 号字；
- 名字里有中文但字体文件缺失时，按钮退回 `P0 - preset`，**不会画出乱码**。

**中文菜单也用这只字体**（`plugin/src/font.rs`，不是其他模组共用的 `common/forge/menu_font.rs`）：
它是 ASCII + GB2312 全集，菜单用到的字都在里面，不另做子集、也不装第二只字体，
`forge_onImGuiInit` 仍只有一个、字体只装一次。菜单在 `font::push_menu()` / `font::pop()`
之间画中文表；字体缺失或还没进图集时 `push_menu()` 返回 false，菜单改画英文表。
选了中文但字体文件缺失时，菜单顶部多一行 ASCII 提示
`Chinese font catfood-cjk.ttf missing; menu shown in English.`，其余照常用英文显示，**不会乱码**。
预设名的显示与菜单语言无关，规则同上（英文菜单下中文预设名照样显示）。

> **`catfood-cjk.ttf` 是其他所有模组菜单字体的来源**：`common/mhgu/menu_font.py` 从它裁出
> `mods/*/assets/*-cjk.ttf` 子集。所以这只字体**只能加字，不能删字**；重新生成时必须保持
> GB2312 全集（外加现有的 `∋≅` 两个字），不能换成更小的子集。
> `build_menu_font.py --check` 与 `tests/test_menu_text.py` 会检查它仍是 GB2312 全集、覆盖本模组菜单用字、
> 覆盖其他所有模组子集里的每一个字、是 `glyf` 轮廓，且 `release/` 副本与 `assets/` 一致。

> 中文菜单的显示**未实机验证**（只做了离线检查：文字表、字体覆盖、NRO 内嵌字符串、加载器符号）。

字体文件要放在插件自己的 romfs 里：

```text
release/Cat-Food-Lock/romfs/nativeNX/catfood/catfood-cjk.ttf
```

重新生成（改了字体或想换字重时）：

```powershell
python -B mods/cat-food-lock/scripts/build_menu_font.py --check      # 只检查、不写文件(改了 text.rs 后跑这个)
python -B mods/cat-food-lock/scripts/build_menu_font.py              # 自动下载 Noto Sans SC 再裁剪(GB2312 全集)
python -B mods/cat-food-lock/scripts/build_menu_font.py --source X.ttf
```

菜单新加的中文要在 GB2312 内（`--check` 会报 `lacks menu char(s)`）；不在时优先换一种说法。
重新生成之后要对比改前改后的 cmap，确认删除数为 0，再跑一遍其他模组的 `--check`。

## 5. 构建

依赖：Rust nightly + `rust-src`（由仓库根 `rust-toolchain.toml` 自动拉取，不再需要安装 `cargo-mhgu-forge`）。
目标描述、链接脚本、cargo 配置、共享 `target/` 与 ELF → NRO 打包均由仓库共享工具链提供（`common/forge/`、`.cargo/config.toml`、`common/mhgu/forge_build.py`）。

```powershell
rustup toolchain install nightly --component rust-src
python scripts/mod.py build cat-food-lock   # 共用 Forge-RS 工具链编译并转 NRO(共享仓库根 target/), 再同步进 release/
```

| 文件 | 说明 |
| --- | --- |
| `plugin/food_skill_lock.nro` | 构建输出, `mod.py build` 会同步到 `release/Cat-Food-Lock/romfs/nativeNX/plugins/` |
| `target/armv7a-none-eabi/release/libfood_skill_lock.so`（仓库根共享目录） | 中间 ELF |

`mhgu-forge = "=2.0.0"` 的 `=` 不能去掉：防止后续 2.x 自动升级抬高版本门槛，
而加载器只比较 major/minor 且要求加载器不低于插件声明的版本。

## 6. 安装

```text
<mods>/0100770008DD8000/Cat-Food-Lock/romfs/nativeNX/plugins/food_skill_lock.nro
<mods>/0100770008DD8000/Cat-Food-Lock/romfs/nativeNX/catfood/catfood-cjk.ttf
<mods>/0100770008DD8000/Cat-Food-Lock/romfs/nativeNX/catfood/OFL.txt
```

中文菜单字体必须跟着 NRO 一起装上；只装 NRO 时按钮会显示 `P0 - preset`，菜单退回英文并显示一行
ASCII 提示（不显示乱码）。`dist/release/Cat-Food-Lock.7z` 里就是上面这三个文件。

**改 NRO 前必须先关掉模拟器**——yuzu/Eden 运行时锁着 `food_skill_lock.nro`，
不关会拷贝失败（然后跑的还是旧插件）。

```powershell
python scripts/mod.py install cat-food-lock            # 默认 ../Windows-MHGURecomp/mods
python scripts/mod.py install cat-food-lock --load D:\other\load\0100770008DD8000
```

仓库内的成品：`release/Cat-Food-Lock/romfs/`。
插件声明 `required_version = 2.0.0`（显示名 `Cat Food Skill Lock`），适用于 MHGURecomp 内置 Forge 2.0.0 及 Forge 2.0.0+ 加载器。

## 7. 验证

```powershell
python -B mods/cat-food-lock/tests/test_food_skill_lock.py -v
python -B mods/cat-food-lock/tests/test_menu_text.py -v      # 中文菜单: 文字表 / ID / language / 字体只加不删
python -B mods/cat-food-lock/scripts/build_menu_font.py --check
python -B scripts/re/forge_loader_check.py `
  --plugin target/armv7a-none-eabi/release/libfood_skill_lock.so `
  --loader ../Windows-MHGURecomp/mhgurecomp.exe --loader-version 2.0.0
```

测试用 `extracted/mhgu_1.4.0/nso/main/memory.bin` 复核指令级证据，并检查插件常量、
金手指等价模型、配置文件键名、菜单项与产物 NRO 头。加载器检查确认 2.0.0 声明被
Forge 2.0.0（`mhgurecomp.exe`）接受且所有导入符号都存在。

## 8. 限制

- 只对 1.4.0 / `FB08F1D20FD1204F` 成立；换版本必须重新核对偏移。
- 餐品ID 指向的是**当前存档已解锁的菜谱表**，不同存档的序号可能不同。
- 只改两条饭记录与"吃过饭"标记，不改存档里的食堂配置，也不改任何伤害倍率。
- 单人离线使用；多人时只影响本机的技能表对象。
- 中文预设名要求字在 GB2312 内（自带字体是 GB2312 子集）；生僻字会被退回
  `P0 - preset`，并在日志里打出完整名字。
