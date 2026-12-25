#!/usr/bin/env python3
"""生成 display-monster-hp 中文菜单用的字体子集。

Forge 加载器只给 ImGui 装一只拉丁字体(没有中日韩字形), 中文菜单靠插件自带字体:

    mods/display-monster-hp/assets/display-monster-hp-cjk.ttf                               (源文件, 提交进仓库)
    mods/display-monster-hp/release/Display-Monster-HP/romfs/nativeNX/display_monster_hp/…  (安装包里的副本)

只给 Forge 菜单用; 画面上的血量悬浮窗(`plugin/src/overlay.rs`)仍用 Forge 的拉丁字体, 文本是 ASCII。

裁字逻辑在 `common/mhgu/menu_font.py`(各插件共用): 从 cat-food-lock 已提交的
Noto Sans SC 子集(TrueType `glyf`, SIL OFL 1.1)裁成 ASCII + `plugin/src/text.rs` 里用到的汉字。
改了 text.rs 的中文之后运行:

    python -B mods/display-monster-hp/scripts/build_menu_font.py          # 重新生成并同步到 release/
    python -B mods/display-monster-hp/scripts/build_menu_font.py --check  # 只检查覆盖与同步
"""
from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "common"))
from mhgu.menu_font import MenuFont, cli  # noqa: E402
from mhgu.paths import mod_dir  # noqa: E402

MOD = mod_dir("display-monster-hp")
FONT = MenuFont(
    root=MOD,
    out=MOD / "assets/display-monster-hp-cjk.ttf",
    license=MOD / "assets/OFL.txt",
    package=MOD / "release/Display-Monster-HP/romfs/nativeNX/display_monster_hp",
    sources=(MOD / "plugin/src/text.rs", MOD / "plugin/src/lib.rs"),
)

if __name__ == "__main__":
    cli(FONT, __doc__)
