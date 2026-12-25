#!/usr/bin/env python3
"""生成 all-rotating-quests 中文菜单用的字体子集。

Forge 加载器只给 ImGui 装一只拉丁字体(没有中日韩字形), 中文菜单靠插件自带字体:

    mods/all-rotating-quests/assets/all-rotating-quests-cjk.ttf                                    (源文件, 提交进仓库)
    mods/all-rotating-quests/release/All-Rotating-Quests/romfs/nativeNX/all_rotating_quests/…      (安装包里的副本)

裁字逻辑在 `common/mhgu/menu_font.py`(各插件共用): 从 cat-food-lock 已提交的
Noto Sans SC 子集(TrueType `glyf`, SIL OFL 1.1)裁成 ASCII + 菜单实际用到的汉字。
改了中文文案之后运行:

    D:/Software/miniconda/envs/mh/python.exe -B mods/all-rotating-quests/scripts/build_menu_font.py          # 重新生成并同步到 release/
    D:/Software/miniconda/envs/mh/python.exe -B mods/all-rotating-quests/scripts/build_menu_font.py --check  # 只检查覆盖与同步
"""
from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "common"))
from mhgu.menu_font import MenuFont, cli  # noqa: E402
from mhgu.paths import mod_dir  # noqa: E402

MOD = mod_dir("all-rotating-quests")
FONT = MenuFont(
    root=MOD,
    out=MOD / "assets/all-rotating-quests-cjk.ttf",
    license=MOD / "assets/OFL.txt",
    package=MOD / "release/All-Rotating-Quests/romfs/nativeNX/all_rotating_quests",
    sources=(
        MOD / "plugin/src/text.rs",
        MOD / "plugin/src/lib.rs",
    ),
)

if __name__ == "__main__":
    cli(FONT, __doc__)
