#!/usr/bin/env python3
"""生成插件菜单用的中文字体子集。

Forge 加载器只给 ImGui 装一只拉丁字体(`app:/nativeNX/forge/fonts/Roboto-Medium.ttf`,
896 个字形, 没有中日韩), 所以中文预设名会画成乱码。插件改成自带一只字体:

    mods/cat-food-lock/assets/catfood-cjk.ttf                           (源文件, 提交进仓库)
    mods/cat-food-lock/release/Cat-Food-Lock/romfs/nativeNX/catfood/…  (安装包里的副本)

字体 = Noto Sans SC(SIL Open Font License 1.1)在 wght=400 定住的静态实例,
裁成 ASCII + GB2312 子集, 覆盖常用汉字, 约 2.4 MB。

**必须是 TrueType 轮廓(`glyf`)**。ImGui 用 stb_truetype 光栅化, 它不认
Noto 的 CID-keyed CFF(OTF)那种轮廓 —— 字形能进图集但像素是乱的(菜单里就是乱码)。
所以这里取 Google Fonts 的可变 TTF, 定住字重后再裁。

**这只字体是其他所有模组菜单字体子集的来源**(`common/mhgu/menu_font.py` 从它裁字),
所以只能加字、不能删字。Forge 菜单的中文(`plugin/src/text.rs`)也直接用这只字体, 不另做子集。

用法:
    python -B mods/cat-food-lock/scripts/build_menu_font.py --check         # 只检查, 不生成(有问题返回 1)
    python -B mods/cat-food-lock/scripts/build_menu_font.py                 # 重新生成; 没有缓存时自动下载
    python -B mods/cat-food-lock/scripts/build_menu_font.py --source X.ttf  # 用本地可变 TTF

`--check` 检查: GB2312 全集一个不少、覆盖本模组菜单用字、覆盖其他模组 `mods/*/assets/*-cjk.ttf`
子集里的全部字、`glyf` 轮廓、`release/` 副本与 `assets/` 一致。
"""
from __future__ import annotations

import argparse
import shutil
import urllib.request
from pathlib import Path

from mhgu.paths import ROOT, mod_dir

MOD = mod_dir("cat-food-lock")
CACHE = ROOT / ".fonttmp/NotoSansSC-var.ttf"   # 下载缓存, .gitignore 已排除
OUT = MOD / "assets/catfood-cjk.ttf"
LICENSE = MOD / "assets/OFL.txt"
PACKAGE = MOD / "release/Cat-Food-Lock/romfs/nativeNX/catfood"

FONT_URL = (
    "https://raw.githubusercontent.com/google/fonts/main/ofl/notosanssc/"
    "NotoSansSC%5Bwght%5D.ttf"
)
LICENSE_URL = "https://raw.githubusercontent.com/google/fonts/main/ofl/notosanssc/OFL.txt"


def download(url: str, target: Path) -> None:
    if target.exists() and target.stat().st_size > 0:
        return
    target.parent.mkdir(parents=True, exist_ok=True)
    print(f"downloading {url}")
    with urllib.request.urlopen(url, timeout=300) as response:
        target.write_bytes(response.read())


def gb2312_chars() -> set[str]:
    chars = {chr(code) for code in range(0x20, 0x7F)}
    for lead in range(0xA1, 0xF8):
        for trail in range(0xA1, 0xFF):
            try:
                chars.add(bytes([lead, trail]).decode("gb2312"))
            except UnicodeDecodeError:
                continue
    return chars


#: 含菜单字符串的源文件(中文表 + 餐品名表 + 技能表 + 字体缺失提示)。
MENU_SOURCES = (
    MOD / "plugin/src/text.rs",
    MOD / "plugin/src/meals.rs",
    MOD / "plugin/src/skills.rs",
    MOD / "plugin/src/lib.rs",
)


def check() -> list[str]:
    """只读检查, 返回问题列表(空 = 通过)。不写任何文件。"""
    from mhgu.menu_font import cmap, menu_chars  # 共用模块只读使用; 会把 .test-deps 加进 sys.path

    if not OUT.exists():
        return [f"missing {OUT}"]
    problems = []
    covered = cmap(OUT)
    lost = sorted(ch for ch in gb2312_chars() if ord(ch) not in covered)
    if lost:
        problems.append(f"{OUT.name} lost {len(lost)} GB2312 char(s): {''.join(lost[:40])!r}")
    missing = sorted(ch for ch in menu_chars(MENU_SOURCES) if ord(ch) not in covered)
    if missing:
        problems.append(f"{OUT.name} lacks menu char(s) {''.join(missing)!r}")
    for subset_font in sorted(ROOT.glob("mods/*/assets/*-cjk.ttf")):
        if subset_font.resolve() == OUT.resolve():
            continue
        extra = sorted(chr(code) for code in cmap(subset_font) if code not in covered)
        if extra:
            problems.append(
                f"{subset_font.relative_to(ROOT).as_posix()} has {''.join(extra)!r} not in {OUT.name}"
            )

    from fontTools.ttLib import TTFont

    font = TTFont(str(OUT), lazy=True)
    if "glyf" not in font or "CFF " in font:
        problems.append(f"{OUT.name} must use TrueType (glyf) outlines")
    for asset in (OUT, LICENSE):
        packaged = PACKAGE / asset.name
        if not asset.exists():
            problems.append(f"missing {asset}")
        elif not packaged.exists() or packaged.read_bytes() != asset.read_bytes():
            problems.append(f"{packaged} out of sync")
    return problems


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, help="本地 Noto Sans SC 可变 TTF")
    parser.add_argument("--check", action="store_true", help="只检查不生成, 有问题时返回 1")
    args = parser.parse_args()

    if args.check:
        problems = check()
        for problem in problems:
            print(problem)
        if not problems:
            print(f"ok: {OUT.name} covers GB2312, menu text and every mods/*/assets/*-cjk.ttf subset")
        raise SystemExit(1 if problems else 0)

    from fontTools import subset
    from fontTools.ttLib import TTFont
    from fontTools.varLib.instancer import instantiateVariableFont

    source = args.source
    if source is None:
        download(FONT_URL, CACHE)
        source = CACHE
    download(LICENSE_URL, LICENSE)

    font = TTFont(str(source))
    if "glyf" not in font:
        raise SystemExit(f"{source} 没有 glyf 表(stb_truetype 画不出 CFF/CID 轮廓)")
    font = instantiateVariableFont(font, {"wght": 400}, updateFontNames=False)

    chars = gb2312_chars()
    options = subset.Options()
    options.layout_features = ["*"]
    options.name_IDs = ["*"]
    options.notdef_outline = True
    options.recalc_bounds = False
    options.drop_tables += ["DSIG"]
    subsetter = subset.Subsetter(options=options)
    subsetter.populate(text="".join(sorted(chars)))
    subsetter.subset(font)
    font.flavor = None

    OUT.parent.mkdir(parents=True, exist_ok=True)
    font.save(str(OUT))
    print(f"wrote {OUT} ({OUT.stat().st_size} bytes, {len(chars)} chars)")

    PACKAGE.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(OUT, PACKAGE / OUT.name)
    shutil.copyfile(LICENSE, PACKAGE / LICENSE.name)
    print(f"copied to {PACKAGE}")


if __name__ == "__main__":
    main()
