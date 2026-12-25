# All Rotating Quests

适用版本：**MHGU 1.4.0 国际版**（Title ID `0100770008DD8000`）与 **Forge 2.0.0**（兼容 Switch 实机、Ryujinx + Forge 2.0.0 与 MHGURecomp）。

## 效果

- 让当前存档**已解锁的全部 41 个随机/轮换古龙任务**（各星级麒麟、钢龙、霞龙、炎王龙、天彗龙，含多地图互斥轮换版本）100% 常驻显示；
- 保留原生进度解锁规则与剧情/一次性互斥任务（村 3★ 四天王初见、村 7★ 骸龙采集、村 10★ 初见天彗龙），不会出现重复任务，也不修改存档数据。

## 安装

将整个 `All-Rotating-Quests/` 目录复制到：
- **MHGURecomp**：`Windows-MHGURecomp/mods/All-Rotating-Quests/`
- **Ryujinx / Switch（Forge 2.0.0）**：对应 `0100770008DD8000` 的模组目录

## 菜单与配置

在 Forge ImGui 菜单中展开 **`All Rotating Quests`** 可切换开关与中/英文界面，配置保存在 `savedata:/all_rotating_quests.ini`（`enabled` / `language`）。

> 本版本已完成离线指令核验与 Forge 2.0.0 符号检查，尚未在实机或 MHGURecomp 运行环境中实测（未实机验证）。
