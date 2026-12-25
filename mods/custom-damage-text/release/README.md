# release — 可安装成品

`Custom-Damage-Text/` 的目录结构与模拟器 `load/0100770008DD8000/Custom-Damage-Text/` 一致，
**整个目录入库**（仓库根 `.gitignore` 用 `!mods/*/release/**/*.nro` 放行 NRO）。

```text
Custom-Damage-Text/
├─ README.md / README.zh-CN.md     安装与功能说明（给玩家看）
├─ CREDITS.md / FONT-PROVENANCE.md 来源与字体许可
├─ LICENSE-Fonts.txt / LICENSE-HD-Hunter-Font.txt
├─ FONT-BUILD.json / BUILD-MANIFEST.json / SHA256SUMS（打包脚本生成）
└─ romfs/nativeNX/
   ├─ plugins/custom_damage_text.nro
   └─ dmgtext/dmgtext-name.ttf
      dmgtext-num.ttf
      move_names.tsv
```

## 更新

```powershell
# 仓库根: 编译并把 NRO 同步进来
python scripts/mod.py build custom-damage-text

# mods/custom-damage-text: 复制字体/名称表, 跑离线测试, 重写 BUILD-MANIFEST.json 与 SHA256SUMS
python scripts/dmgtext_moves.py --check
python scripts/dmgtext_package.py --skip-build
```

`--skip-tests` 跳过测试，`--keep-fonts` 保留已安装的字体，`--keep-names` 保留发布目录里已手工改过的
名称表。任何改动本目录的操作之后都要重跑打包脚本，`SHA256SUMS` 与目录内容一致后再提交。
打包脚本在算哈希前把本目录的文本文件统一成 LF（与 `.gitattributes` 一致），从仓库检出后照样能校验。

插件运行时只读 `move_names.tsv` 和两个字体。

## 安装

先关掉模拟器，在仓库根运行 `python scripts/mod.py install custom-damage-text`
（只拷 `romfs/`，默认目标 `../Windows-MHGURecomp/mods/Custom-Damage-Text/`）。
对外分发时把 `Custom-Damage-Text/` 整个打成 zip，zip 顶层就是这个目录。

当前版本 `0.5.0`；NRO 大小和各文件 SHA-256 以 `BUILD-MANIFEST.json` 与 `SHA256SUMS` 为准
（不同 nightly 工具链可能产生不同哈希）。
