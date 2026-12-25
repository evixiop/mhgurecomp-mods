# fonts — 字体构建元数据与历史

当前发布字体在 `plugin/assets/`（构建用）和
`release/Custom-Damage-Text/romfs/nativeNX/dmgtext/`（安装用，入库；由
`python scripts/dmgtext_package.py --skip-build` 从 `plugin/assets/` 复制）：

| 文件 | 字形/字符 | 说明 |
| --- | ---: | --- |
| `dmgtext-name.ttf` | 961 字形 / 611 字符 | Noto Sans SC Medium 子集，ASCII + 招式名用字 |
| `dmgtext-num.ttf` | 431 字形 / 95 字符 | Noto Sans SC Medium 子集，可打印 ASCII |

源文件是 `plugin/assets/NotoSansSC-Medium.otf`（SIL OFL 1.1）。插件路径固定为 `.ttf`，
所以子集沿用该扩展名；内容可以是 OpenType/CFF，ImGui 的 stb_truetype 两者都支持。
运行时自定义名字用到的额外字符写在 `data/font_extra.txt`，重建时会并入子集。

本目录：

| 文件 | 内容 |
| --- | --- |
| `build.json` | 字体来源、字符覆盖、哈希；发布为 `FONT-BUILD.json` |
| `preview.png` | 历史字体预览（游戏位图 / 原生轮廓 / 旧 Noto 子集） |
| `smoke.ttf` | 测试用小字体 |
| `previous-name.ttf` / `previous-num.ttf` | 旧版 Noto 子集（历史，不再发布） |
| `previous-OFL.txt` | 旧字体的 SIL OFL 许可 |
| `OFL.txt` | 当前 Noto Sans SC 子集的 SIL OFL 1.1 许可全文 |

重建：

```powershell
python scripts/dmgtext_font.py plugin/assets/NotoSansSC-Medium.otf --install
python scripts/dmgtext_font.py --check
```

使用任意字体（TTF/OTF/TTC）：

```powershell
python scripts/dmgtext_font.py "D:\fonts\MyFont.ttf" --install
```

会生成 name/num 两份子集，写入 `plugin/assets/`，并复制到
`release/Custom-Damage-Text/romfs/nativeNX/dmgtext/`；缺字会直接报错。
子集构建保留源字体的 `head.modified`，同一输入会得到相同哈希。
`--native` 仍可从本机解包的游戏 GFD/TEX 生成字体，但当前发布包不使用该路径。

版权：Noto Sans SC © 2014-2021 Adobe，按 SIL OFL 1.1 使用；许可见
`release/Custom-Damage-Text/LICENSE-Fonts.txt`。游戏派生字体只在本地
`--native` 路径生成，不进入当前发布包。
