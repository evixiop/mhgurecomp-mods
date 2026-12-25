#!/usr/bin/env python3
"""生成 toadversary-training 中文菜单与 HUD 用的 TrueType (glyf) 字体子集。

Forge 加载器只给 ImGui 装一只拉丁字体(没有中日韩字形), 中文菜单与伤害浮窗靠插件自带字体:

    mods/toadversary-training/assets/toadversary-cjk.ttf                                      (源文件, 提交进仓库)
    mods/toadversary-training/release/Toadversary-Training/romfs/nativeNX/toadversary_training/… (安装包里的副本)

改了 `plugin/src/text.rs` 的中文之后运行:

    python -B mods/toadversary-training/scripts/build_menu_font.py          # 重新生成并同步到 release/
    python -B mods/toadversary-training/scripts/build_menu_font.py --check  # 只检查覆盖与同步
"""
from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "common"))
from mhgu.menu_font import MenuFont, cli  # noqa: E402
from mhgu.paths import mod_dir  # noqa: E402

MOD = mod_dir("toadversary-training")
FONT = MenuFont(
    root=MOD,
    out=MOD / "assets/toadversary-cjk.ttf",
    license=MOD / "assets/OFL.txt",
    package=MOD / "release/Toadversary-Training/romfs/nativeNX/toadversary_training",
    sources=(MOD / "plugin/src/text.rs", MOD / "plugin/src/menu.rs", MOD / "plugin/src/hud.rs"),
)

if __name__ == "__main__":
    cli(FONT, __doc__)
