# 第三方组件与资源说明

本仓库的**代码、文档和 Python 工具**以 [MIT License](LICENSE) 发布。
以下组件、字体和游戏资源适用各自的许可，**不在 MIT 覆盖范围内**。

## 游戏资源（CAPCOM）

Monster Hunter Generations Ultimate 及其资源版权归 CAPCOM 所有。本项目与 CAPCOM
无关联，也未获得 CAPCOM 授权。以下文件是为了研究、测试和本地使用的便利而保留的
游戏派生资源，**不得**被视为 MIT/OFL 授权内容：

| 路径 | 说明 |
| --- | --- |
| `original/damage_text_original.nro` | 原版插件 NRO（65536 字节），逆向研究对象 |
| `data/action_catalog.tsv`、`data/move_names.tsv` 等 | 从游戏 HDP/GMD 数据生成的招式/狩技文本，内容派生自游戏 |
| `extracted/`（未入库） | 本机解包的游戏文件，仅用于离线生成/测试 |
| `reverse/*.asm`、`reverse/strings_*.tsv`、`data/moves_table.*` 等 | 静态分析/反汇编证据，内容派生自游戏二进制 |

`scripts/dmgtext_font.py --native` 可以从本机解包的游戏 GFD/TEX 生成游戏派生字体，但当前
发布包不使用该路径；如果本地生成并再分发，请自行确认 CAPCOM 的权利要求。

## Rust 依赖

| 组件 | 版本 | 许可 | 来源 |
| --- | --- | --- | --- |
| `mhgu-forge` | 2.0.0（锁定） | MIT | <https://github.com/Fexty12573/forge-rs> |
| `mhgu-forge-sys` | 2.0.0 | MIT | <https://github.com/Fexty12573/forge-rs> |
| `mhgu-forge-rt` / `mhgu-forge-macros` | 2.0.0 | MIT | <https://github.com/Fexty12573/forge-rs> |

`reverse/deps/` 中的 crate 源码副本仅用于离线阅读，遵循上游各自的许可。

<details>
<summary>mhgu-forge MIT 许可全文</summary>

```text
MIT License

Copyright (c) 2026 Fexty

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

</details>

## 字体

| 字体 / 文件 | 许可 | 说明 |
| --- | --- | --- |
| `NotoSansSC-Medium.otf` → `dmgtext-name.ttf` / `dmgtext-num.ttf` | SIL OFL 1.1 | 子集字体；源文件 `plugin/assets/NotoSansSC-Medium.otf`，版权 © 2014-2021 Adobe；全文见 `fonts/OFL.txt` 和 `release/Custom-Damage-Text/LICENSE-Fonts.txt` |
| cat-food-lock 的 Noto Sans SC 子集 → `custom-damage-text-cjk.ttf`（中文菜单字体） | SIL OFL 1.1 | 再次子集化（TrueType `glyf`，207 字符），由 `scripts/build_menu_font.py` 生成；全文见 `assets/OFL.txt` 和 `release/Custom-Damage-Text/romfs/nativeNX/custom_damage_text/OFL.txt` |
| `fonts/previous-*`（旧版 Noto 子集） | SIL OFL 1.1（历史文件） | 仅作历史参考 |
| `--native` 生成的原生 name/num TTF | CAPCOM 游戏派生资源（本地使用） | 当前发布包不包含；见上文“游戏资源” |

## 参考代码与社区数据

| 来源 | 许可 | 用途 |
| --- | --- | --- |
| [lick-mee/mhgu-hd-hunter-font](https://github.com/lick-mee/mhgu-hd-hunter-font) | MIT | 字体解码/采样思路参考；许可见 `release/Custom-Damage-Text/LICENSE-HD-Hunter-Font.txt`（生成发布包时附带） |
| 社区 HDP 模板（`data/templates/`）与 MV 索引（`reverse/mv_index/`） | 未明确 | 仅用于互操作研究与名字标注；如权利人有异议请开 issue，我们会移除相关文件 |

## Python 依赖（仅开发/测试）

| 包 | 版本 | 许可 |
| --- | --- | --- |
| `lz4` | 4.4.5 | BSD-2-Clause |
| `numpy` | 2.2.6 | BSD-3-Clause |
| `pillow` | 12.3.0 | HPND |
| `capstone` | 5.0.9 | BSD-3-Clause |
| `fonttools` | 4.65.0 | MIT |
| `unicorn` | 2.1.3 | GPL-2.0 |

`unicorn` 仅被离线测试/研究脚本导入，不会进入插件运行时产物。若再分发这些脚本，
请同时遵守 GPL-2.0 的要求。
