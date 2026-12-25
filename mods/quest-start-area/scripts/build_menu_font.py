#!/usr/bin/env python3
"""生成 quest-start-area 中文菜单用的字体子集。

Forge 加载器只给 ImGui 装一只拉丁字体(没有中日韩字形), 中文菜单靠插件自带字体:

    mods/quest-start-area/assets/quest-start-area-cjk.ttf                                (源文件, 提交进仓库)
    mods/quest-start-area/release/Quest-Start-Area/romfs/nativeNX/quest_start_area/…     (安装包里的副本)

裁字逻辑在 `common/mhgu/menu_font.py`(各插件共用): 从 cat-food-lock 已提交的
Noto Sans SC 子集(TrueType `glyf`, SIL OFL 1.1)裁成 ASCII + `plugin/src/text.rs` 里用到的汉字。
改了 text.rs 的中文之后运行:

    python -B mods/quest-start-area/scripts/build_menu_font.py          # 重新生成并同步到 release/
    python -B mods/quest-start-area/scripts/build_menu_font.py --check  # 只检查覆盖与同步
"""
from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "common"))
from mhgu.menu_font import MenuFont, cli  # noqa: E402
from mhgu.paths import mod_dir  # noqa: E402

MOD = mod_dir("quest-start-area")
FONT = MenuFont(
    root=MOD,
    out=MOD / "assets/quest-start-area-cjk.ttf",
    license=MOD / "assets/OFL.txt",
    package=MOD / "release/Quest-Start-Area/romfs/nativeNX/quest_start_area",
    sources=(MOD / "plugin/src/text.rs", MOD / "plugin/src/lib.rs", MOD / "plugin/src/toast.rs"),
)

if __name__ == "__main__":
    cli(FONT, __doc__)
