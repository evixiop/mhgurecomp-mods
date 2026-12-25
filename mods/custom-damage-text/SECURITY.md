# 安全策略

## 支持范围

| 版本 | 支持 |
| --- | --- |
| 0.5.x | 是 |
| < 0.5 | 否 |

只支持 **MHGU 1.4.0 国际版**（title `0100770008DD8000`，main build ID
`FB08F1D20FD1204FE7070672777F869B`）。日版 MHXX 和其他游戏版本不在支持范围内。

## 报告安全问题

请**不要**在公开 issue 中披露可利用细节。优先使用 GitHub 的
[私密漏洞报告](https://github.com/Evilmass/custom-damage-text/security/advisories/new)，
或通过仓库所有者公开的邮箱联系。

报告时请尽量包含：

- 受影响的版本/commit；
- 运行环境（Eden/Ryujinx/真机、Forge 版本、游戏版本）；
- 复现步骤、崩溃日志或内存转储；
- 影响评估（崩溃、存档损坏、代码执行等）。

## 处理预期

这是个人维护的业余项目，响应时间为尽力而为。确认的问题会优先修复并在
CHANGELOG/Release 中说明；修复前请避免公开 PoC。

## 范围说明

- 插件运行在游戏进程内，使用 `no_std` Rust 和固定地址 hook；内存安全、
  越界读写、hook 参数错误都属于安全范围。
- 配置持久化会写入 `savedata:/custom_damage_text.ini`；插件还会读取模组目录里的
  `move_names.tsv`。存档损坏、路径穿越或坏文件导致的崩溃也属于安全范围。
- 游戏本体、Forge 加载器、模拟器自身的漏洞请报告给对应上游。
- 从不可信来源下载的 NRO/TTF 不在本项目控制范围内；请只使用本仓库 `release/` 下的成品或自己构建的产物，
  并用 `SHA256SUMS` 核对。
