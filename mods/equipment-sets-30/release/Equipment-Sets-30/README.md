# Equipment Sets 30 — 装备组合拓展到 30 页

- **适用游戏版本**：MHGU 1.4.0 国际版（Title ID `0100770008DD8000`，Build ID `FB08F1D20FD1204F`）
- **所需运行环境**：**Forge 2.0.0**（Switch 实机 / Ryujinx + Forge 2.0.0 / 内置 Forge 2.0.0 的 MHGURecomp）
- **验证说明**：已完成离线逆向指令核验、Forge 2.0.0 符号校验与单元测试，并已在 **MHGURecomp** 下验证 30 页登记/保存/重启读取（`log.txt` 无 `[forge] [WARN]` 与内存告警）；Switch 实机与 Ryujinx + Forge 2.0.0 **未实机验证**。

## 安装

将整个 `Equipment-Sets-30/` 目录放入模组目录：
- **MHGURecomp**：`Windows-MHGURecomp/mods/Equipment-Sets-30/`
- **Switch / Ryujinx**：与 Forge 2.0.0 对应的 RomFS 模组路径（保持 `romfs/nativeNX/plugins/equipment_sets_30.nro` 与 `romfs/nativeNX/equipment_sets_30/equipment-sets-30-cjk.ttf` 相对结构不变）

## 使用说明

1. 打开装备箱 → 「装备的个人组合」（Equipment Sets），默认已拓展至 **30 页 / 240 套**（`01/30` ~ `30/30`）。
2. 打开 Forge 菜单 → `Equipment Sets 30` 可开关插件、切换中/英菜单语言、或将总页数在 `5 ~ 30` 页间调整（配置保存至 `savedata:/equipment_sets_30.ini`，键：`enabled`、`pages`、`language`）。
3. 第 1~5 页（01~40）保持在原版存档中；第 6~30 页（41~240）按存档槽 1/2/3 分别随游戏存档自动保存/读取于 `savedata:/equipment_sets_30_slot0.bin` / `slot1.bin` / `slot2.bin`（含 CRC32 校验），不修改原版存档格式。
