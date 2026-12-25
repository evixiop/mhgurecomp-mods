# Toadversary Training（机关蛙训练场）

适用版本：**MHGU 1.4.0**（Title ID `0100770008DD8000`）与 **Forge 2.0.0**。

## 简介

在 **村任务 → 训练任务 → 猎人训练** 下新增独立训练任务 **机关蛙训练场 / Toadversary Training（`0030109`）**：

- 不替换原版任何任务，也不修改原版 `.arc` 归档，可携带任意自定义装备、风格与狩技入场练习。
- 与 `Custom-Damage-Text`、`Monster-Freeze`、`Monster-Move-Control`、`Display-Monster-HP`、`All-Rotating-Quests`、`Favorite-Quests`、`Hyper-Parts` 等插件完全兼容（任意加载顺序）。
- 内置中英双语 Forge 2.0.0 菜单（`Toadversary Training`）：
  - **训练行为**：**头部姿态：低头固定（不动）/ 默认抬头（可动）**（默认零混合定格在低头最低点完全静止不动，3D 模型与受击框 1:1 一致，近战武器可直接命中头部；切回默认抬头后支持自动攻击、综合/践踏/水球模式与攻击间隔）以及 **不怒 / 怒** 状态即时切换。
  - **部位肉质（默认启用）**：支持 **头部 / 腹部 / 背壳 / 前肢 / 后肢** 5 个部位的斩/打/弹与五属性（火/水/雷/冰/龙）实时自定义及 3 套一键预设（原版默认 / 崛起木桩 / 弱特临界），下一击立即生效。
  - **狞猛部位**：5 个部位独立勾选狞猛状态，对应部位实时出现原生 **黑红狞猛雾气特效**，命中获得 1.5 倍狩技/支援槽（远程 1.05 倍）并触发蓄槽闪光。
  - **部位位置**：默认受击框与 3D 模型 1:1 对齐；支持按需启用自定义受击框 X/Y/Z 与半径微调，并支持 3D 受击框实时预览与常驻显示。
  - **伤害统计与自动保存**：右上角伤害浮窗实时显示上次伤害与 **[命中部位]**，支持缩放与清空统计，全部设置自动保存至 `savedata:/toadversary_training.ini`。

## 安装方法

- **MHGURecomp**：将本 `Toadversary-Training` 目录复制到 `mods/Toadversary-Training/`（请先移除旧版 `toadversary-training` 或 `arena_training.nro`）。
- **Ryujinx（Forge 2.0.0）**：将本目录放入游戏模组目录 `mods/contents/0100770008DD8000/Toadversary-Training/`。
- **Switch 实机（Atmosphère + Forge 2.0.0）**：将 `romfs/` 内容复制到 `/atmosphere/contents/0100770008DD8000/romfs/`。

## 进入方法

在村任务柜台（或开启 `[vqhub]` 的集会所柜台）选择：
**训练任务 → 猎人训练 → 机关蛙训练场**，练习结束后选择 **放弃任务** 离开。
