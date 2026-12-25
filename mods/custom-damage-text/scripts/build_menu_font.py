#!/usr/bin/env python3
"""生成 custom-damage-text 中文 **Forge 菜单** 用的字体子集。

只管菜单。飘字的两只字体(`dmgtext-num.ttf` / `dmgtext-name.ttf`, 招式名和伤害数字)另由
`scripts/dmgtext_font.py` 从 Noto Sans SC 生成, 与这里无关, 也不会被这里改动。

Forge 加载器只给 ImGui 装一只拉丁字体(没有中日韩字形), 中文菜单靠插件自带字体:

    mods/custom-damage-text/assets/custom-damage-text-cjk.ttf                                (提交进仓库)
    mods/custom-damage-text/release/Custom-Damage-Text/romfs/nativeNX/custom_damage_text/…    (安装包里的副本)

裁字逻辑在 `common/mhgu/menu_font.py`(各插件共用): 从 cat-food-lock 已提交的
Noto Sans SC 子集(TrueType `glyf`, SIL OFL 1.1)裁成 ASCII + `plugin/src/text.rs` 里用到的汉字。
改了 text.rs 的中文之后运行:

    python -B mods/custom-damage-text/scripts/build_menu_font.py          # 重新生成并同步到 release/
    python -B mods/custom-damage-text/scripts/build_menu_font.py --check  # 只检查覆盖与同步

改完要再跑 `scripts/dmgtext_package.py --skip-build` 刷新清单与 SHA256SUMS。
"""
from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "common"))
from mhgu.menu_font import MenuFont, cli  # noqa: E402
from mhgu.paths import mod_dir  # noqa: E402

MOD = mod_dir("custom-damage-text")
FONT = MenuFont(
    root=MOD,
    out=MOD / "assets/custom-damage-text-cjk.ttf",
    license=MOD / "assets/OFL.txt",
    package=MOD / "release/Custom-Damage-Text/romfs/nativeNX/custom_damage_text",
    sources=(
        MOD / "plugin/src/text.rs",
        MOD / "plugin/src/menu.rs",
        MOD / "plugin/src/hunt_stats.rs",
        MOD / "plugin/src/body_parts.rs",
        MOD / "plugin/src/lib.rs",
    ),
)

if __name__ == "__main__":
    cli(FONT, __doc__)
