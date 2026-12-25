# Equipment Sets 30 — 装备组合拓展到 30 页（MHGU 1.4.0 Forge 2.0.0 插件）

> 适用版本：**MHGU 1.4.0 国际版**（Title ID `0100770008DD8000`，main Build ID `FB08F1D20FD1204F`，ARMv7-A / AArch32，**Forge 2.0.0**）。
>
> 将猎人「装备的个人组合」（Equipment Sets）从原版 **5 页（40 套）** 扩展至最高 **30 页（240 套）**，支持 Switch 实机、Ryujinx + Forge 2.0.0 与 MHGURecomp。
>
> **状态说明**：本插件已完成指令级逆向核验、Forge 2.0.0 符号校验、零 VFP/NEON 静态审计与离线单元测试，并在 **MHGURecomp** 下实测通过（第 30 页登记/命名/预览、游戏内保存生成 `equipment_sets_30_slot0.bin` 与重启后自动恢复，`log.txt` 无 `[forge] [WARN]` 与内存告警）；**尚未在 Switch 实机或 Ryujinx + Forge 2.0.0 环境验证（未实机验证）**。

---

## 功能特性

- **30 页 / 240 套猎人装备组合**：每页 8 套，页码自动切换为两位格式（`01/30` ~ `30/30`），组合编号 `01` ~ `240`；原版翻页、触摸、预览、着彩、风格、狩技、装饰珠自动拆装与软件键盘重命名全部沿用游戏原生逻辑。
- **不破坏原版存档格式**：
  - 第 1~5 页（编号 `01~40`）继续保存在游戏原版 `system` 存档中，随时卸下插件也不影响原版 40 套组合；
  - 第 6~30 页（编号 `41~240`）按游戏存档槽 1/2/3 分别保存至 `savedata:/equipment_sets_30_slot0.bin`、`equipment_sets_30_slot1.bin`、`equipment_sets_30_slot2.bin`（每文件固定 `27,216` 字节，含魔数 `MHEQ`、版本号与 IEEE CRC32 校验）。
- **与游戏存档事务级同步**：扩展组合只在游戏正常存档时落盘、在读取存档槽时加载；不存档直接退回标题不会把未保存的组合写入磁盘，彻底避免与装备箱索引失步。
- **装备箱维护全兼容**：
  - 装备箱自动整理（`sEquipBox` 整理后通过旧→新槽位表同步更新全部 200 条扩展组合的装备索引）；
  - 装备箱手动互换位置、出售装备（自动解除引用该装备的扩展组合）、炼金/出售/幻化前的「已登记在装备组合中」提示、卸除装饰珠、装备外观合成（幻化）默认着彩刷新；
  - 跨页调序：支持在原版页（1~5）与扩展页（6~30）之间或扩展页内部任意互换组合位置。
- **仅扩展猎人装备组合**：随从艾露装备组合（3 页 / 24 套）与道具组合（3 页 / 24 套）保持原版不变。

---

## Forge 菜单（ImGui → `Equipment Sets 30`）

中 / 英双语切换，默认中文（内置 Noto Sans SC TrueType 子集字体 `romfs/nativeNX/equipment_sets_30/equipment-sets-30-cjk.ttf`，缺失时自动回退英文不画方块）。

| 中文菜单项 | English menu | 说明 |
| --- | --- | --- |
| `启用插件` | `Enabled` | 总开关；关闭后下次进入装备组合界面恢复原版 5 页（后台仍维护扩展页的装备箱索引同步，不会损坏数据） |
| `中文` | `Chinese` | 菜单语言开关（即时生效，`language`） |
| `装备组合总页数 (5-30)` | `Total Pages (5-30)` | 自定义总页数，默认 `30` 页（240 套）；调小页数不会删除隐藏页中已有组合 |
| 状态栏 | Status readout | 实时显示当前生效页/套数、当前存档槽（`#1/#2/#3`）、已用组合数（原版 + 扩展）与扩展文件读写状态 |
| `立即保存插件配置` | `Save Config Now` | 立即写入并提交 `savedata:/equipment_sets_30.ini`（平时改动静置约 1.5 秒也会在存储空闲时自动保存） |

---

## 配置文件与扩展数据文件（`savedata:`）

### 1. 插件配置：`savedata:/equipment_sets_30.ini`

首次运行无文件时自动创建；损坏或非 UTF-8 文件保持原样不覆盖、回退默认值。

```ini
[general]
enabled = 1
pages = 30
language = 1
```

| 节 | 键 | 默认值 | 含义 |
| --- | --- | --- | --- |
| `[general]` | `enabled` | `1` | 总开关（`0` 关闭 / `1` 开启） |
| `[general]` | `pages` | `30` | 总页数（`5` ~ `30`，每页 8 套，即 40 ~ 240 套） |
| `[general]` | `language` | `1` | ImGui 菜单语言：`0` = English，`1` = 中文 |

### 2. 扩展组合数据：`savedata:/equipment_sets_30_slot{0|1|2}.bin`

| 偏移 | 大小 | 字段 | 说明 |
| --- | --- | --- | --- |
| `+0x00` | `4 B` | `magic` | 固定 `MHEQ` |
| `+0x04` | `4 B` | `version` | `1`（LE `u32`） |
| `+0x08` | `4 B` | `count` | `200`（LE `u32`，对应组合编号 `41..240`） |
| `+0x0C` | `4 B` | `crc32` | 载荷 `[0x10..0x6A50]` 的 IEEE CRC32（`0xEDB88320`） |
| `+0x10` | `27,200 B` | `entries[200]` | 200 条原版 `HunterMySetInfo`（每条 `0x88` = 136 字节） |

读取时严格校验长度、魔数、版本与 CRC32，并对所有装备箱索引做 `< 2000` 边界净化及名称末尾 NUL 保证。

---

## 构建、打包与安装

使用 conda 环境 `mh`（`D:\Software\miniconda\envs\mh\python.exe`）：

```powershell
$py = "D:\Software\miniconda\envs\mh\python.exe"

# 修改 plugin/src/{text.rs,lib.rs} 中中文文案后重新裁剪子集字体
& $py -B mods/equipment-sets-30/scripts/build_menu_font.py

# 编译 NRO（共用仓库根 target/）、同步至 release/ 并自动打 dist/dev 与 dist/release 两份 7z 包
& $py scripts/mod.py build equipment-sets-30

# 运行本功能离线测试、共享工具链合规测试与 Forge 2.0.0 符号核对
& $py mods/equipment-sets-30/tests/test_equipment_sets_30.py -v
& $py common/tests/test_forge_build.py -v
& $py scripts/re/forge_loader_check.py --plugin target/armv7a-none-eabi/release/libequipment_sets_30.so

# 安装到 ../Windows-MHGURecomp/mods/Equipment-Sets-30/（请先关闭游戏）
& $py scripts/mod.py install equipment-sets-30
```

安装后目录结构（与 `release/Equipment-Sets-30/` 同构）：

- `romfs/nativeNX/plugins/equipment_sets_30.nro`
- `romfs/nativeNX/equipment_sets_30/equipment-sets-30-cjk.ttf`
- `romfs/nativeNX/equipment_sets_30/OFL.txt`
- `README.md`

---

## 逆向依据（MHGU 1.4.0 `main` Build ID `FB08F1D20FD1204F`）

所有地址均为 `main+0x偏移`（与 `extracted/mhgu_1.4.0/nso/main/memory.bin` 文件偏移一致），全部在 `tests/test_equipment_sets_30.py` 中对镜像逐字断言复核。全部代码挂钩均走 `forge_hook_create`（不使用 `forge_patch_create`），且所有 `hooks::*` / `game::*` 路径经反汇编验证含 **0 条 VFP/NEON 指令**。

### 1. 关键结构与全局单例

| 常量 | 偏移 | 依据与结构 |
| --- | --- | --- |
| `G_EQUIPBOX` | `main+0x1856fe8` | `sEquipBox*`（大小 `0x3FBF4`）：`+0x35B80` 整理旧→新表（`2000 × 8 B`，`+0` 为 `old_idx`），`+0x3E04C` `mHunterMySetInfo[40]`（步长 `0x88`），`+0x3F58C` `mOtomoMySetInfo[24]`（步长 `0x44`） |
| `G_SAVEDATA_FLAGS` | `main+0x1897f78` | 装备箱扩容标志：`+0x958` bits 21/22、`+0x3614` bits 0/1/2（容量 `1000 + 200 × 扩容数`，最大 `2000`） |
| `G_MSG_MGR` | `main+0x1899220` | `sMessageManager*`：`FN_GET_MSG` (`main+0x55bc4c`, table=1) `0x85` 为默认名模板（`设置%02d` / `Set %02d`），`0x94` 为未登记名 `---` |
| `G_SAVEDATA_SVC` | `main+0x2120320` | `sSavedata*`：`+0x20` 异步任务忙标志、`+0xE94` 工作线程投递标志（见 `sSavedata::startWrite` `0x8775f4`；两者归零即允许插件安全挂载 `savedata:`，不依赖可被其它插件长期持有的 `+0xF1C` 共享挂载计数） |
| `HunterMySetInfo` | 大小 `0x88` (136 B) | `+0x00` `name[0x2A]`（`+0x29` NUL）、`+0x2A` `equipBoxIndex[7]`（`0xFFFF` 空）、`+0x38` `equipDeco[7][3]`、`+0x64` `armorColors[5]`、`+0x78` `colorFlags[5]`、`+0x7D` `defaultColorFlags[5]`（默认 1）、`+0x82` `style`（默认 6）、`+0x83` `specialArts[3]`、`+0x86` `extra` |
| `uUIItemBox` | `cBoxCursor` `+0x2D0` | `+0x2E4..+0x2E7` 游标行列、`+0x2E8` `cur_page` (`u16`)、`+0x2EA` `total_pages` (`u16`)、`+0x2EC` `total_items` (`u16`)；`cUIOPageCountWithTouchInput` (`main+0x600f8c`) 在 `total_pages >= 10` 时原生自动切换两位数页码显示 |

### 2. 挂钩函数清单（25 处）

| 常量 | 偏移 | 首两字指令（LE） | 说明 |
| --- | --- | --- | --- |
| `FN_UI_ENTER_EQUIP_SETS` | `main+0x714be4` | `0xe92d41f0`, `0xe24dd008` | `uUIItemBox::enterEquipmentSets`，原版在 `0x714c38` 设 `0x28`（40）；返回后覆写 `+0x2EA`/`+0x2EC` 为目标页/套数 |
| `FN_EQUIPBOX_CTOR` | `main+0x14133c` | `0xe92d4bf0`, `0xe1a08000` | `sEquipBox::sEquipBox`，返回 `this` 并重置扩展区 |
| `FN_EQUIPBOX_INIT_MYSET` | `main+0x141b70` | `0xe92d4ff0`, `0xe24dd004` | `sEquipBox::initMySet`，新游戏/重置时同步清空扩展区 |
| `FN_EQUIPBOX_POST_SORT` | `main+0x149ae0` | `0xe92d4ff0`, `0xe24dd00c` | 仅在 `sEquipBox::sortBox` (`0x1428c0`) 清理 `+0x35B80` 映射表前调用；用该表同步重映射扩展区全部装备索引 |
| `FN_EQUIPBOX_ON_DELETE` | `main+0x1436c0` | `0xe92d48f0`, `0xe1a06001` | 出售/删除装备后，自动解除引用该装备箱索引的扩展组合 |
| `FN_EQUIPBOX_SWAP_BOX` | `main+0x143cc4` | `0xe92d4010`, `0xe3510000` | 装备箱互换两个槽位时，同步互换扩展组合中对应索引 |
| `FN_GET_HUNTER_MYSET` | `main+0x146408` | `0xe0812201`, `0xe3510028` | `sEquipBox::getHunterMySetInfo(this, idx)`，为 `40..239` 返回扩展槽指针 |
| `FN_CHECK_EQUIP_MYSET` | `main+0x146424` | `0xe92d4ff0`, `0xe24dd00c` | 穿戴前装饰珠/状态预检（借槽 0 暂存代理） |
| `FN_EQUIP_HUNTER_MYSET` | `main+0x146560` | `0xe92d4ff0`, `0xe24ddf6f` | 穿戴猎人装备组合（借槽 0 暂存代理，完整复用原版穿装/拆珠/着彩/狩技逻辑） |
| `FN_HAS_ANY_EQUIP` | `main+0x146ba0` | `0xe1a03000`, `0xe30fcfff` | 判断指定组合是否包含任意装备 |
| `FN_REGISTER_MYSET` | `main+0x146cb8` | `0xe92d4ff0`, `0xe24dd014` | 登记当前装备（借槽 0 暂存代理，并对新登记条目按真实编号 `41..240` 重写默认名） |
| `FN_CLEAR_HUNTER_MYSET` | `main+0x147250` | `0xe92d4070`, `0xe1a05001` | 清除指定猎人装备组合 |
| `FN_CHECK_MYSET_DECOS` | `main+0x1474fc` | `0xe92d4ff0`, `0xe24dd0fc` | 检查组合装饰珠缺失/拆装提示（借槽 0 暂存代理） |
| `FN_CLEAR_DECOS_FOR_BOX` | `main+0x147b80` | `0xe92d4800`, `0xe2800084` | 同步清除引用指定装备箱槽位的扩展组合装饰珠记录 |
| `FN_HAS_ANY_SET_EQUIP` | `main+0x147e10` | `0xe92d4800`, `0xe30fefff` | 检查全部可见页内是否存在任意含装备组合（控制主菜单按钮灰显） |
| `FN_HAS_ANY_SET_REG` | `main+0x147ed8` | `0xe92d48f0`, `0xe3510000` | 检查全部可见页内是否存在任意已登记组合（控制调序/解除按钮灰显） |
| `FN_IS_MYSET_REG` | `main+0x147f94` | `0xe92d4070`, `0xe1a06002` | 判断单条组合名称是否非 `---` |
| `FN_SET_MYSET_NAME` | `main+0x148044` | `0xe92d4010`, `0xe3510000` | 软件键盘重命名组合（支持扩展槽） |
| `FN_SWAP_MYSETS` | `main+0x1480b4` | `0xe92d4bf0`, `0xe24dde11` | 组合位置互换（支持原版↔扩展及扩展↔扩展） |
| `FN_FIND_MYSET_BY_BOX` | `main+0x148340` | `0xe3510000`, `0x0a000013` | 查询装备是否被任意组合引用（第 2 指令为 PC 相对 `beq`，挂钩时 `original = NULL` 完整替代，避免实机 JIT 跳板跳转错误） |
| `FN_UNREGISTER_MYSET` | `main+0x148410` | `0xe92d41f0`, `0xe1a04002` | 解除指定装备组合 |
| `FN_UPDATE_TRANSMOG_COL` | `main+0x14864c` | `0xe92d4ff0`, `0xe24dd00c` | 装备合成（幻化）后同步更新引用该防具的扩展组合默认着彩 |
| `FN_SAVE_COMMIT_SLOT` | `main+0x3e0980` | `0xe92d41f0`, `0xe24dd018` | `sFestaSaveData` 提交存档槽 `0..2`，快照扩展区并排队在 `sSavedata` 空闲后落盘 |
| `FN_LOAD_SLOT_STREAM` | `main+0x3e0db8` | `0xe92d4ff0`, `0xe24ddfa1` | `sFestaSaveData` 读取存档槽流，识别槽号 `0..2` 并排队读取对应扩展文件 |
| `FN_CONVERT_PAST_SAVE` | `main+0x14b2c8` | `0xe92d4ff0`, `0xe24dd054` | MHX 存档继承时重置扩展区 |

---

## 目录

| 路径 | 内容 |
| --- | --- |
| `plugin/` | Forge 2.0.0 Rust 插件源码（`src/{lib,game,store,hooks,text}.rs`） |
| `scripts/build_menu_font.py` | ImGui 中文菜单子集字体裁剪与校验脚本 |
| `assets/` | 生成的 `equipment-sets-30-cjk.ttf` 与 `OFL.txt` |
| `tests/test_equipment_sets_30.py` | 离线测试（25 处指令指纹、PIC 全局、CRC32 与整理算法、字体覆盖、Forge 符号与零 VFP/NEON 审计） |
| `release/Equipment-Sets-30/` | 可直接安装进 `../Windows-MHGURecomp/mods/` 或 Atmosphere/Ryujinx 的成品目录 |
