"""Forge 插件中文菜单用的字体子集与菜单文字表检查(各插件共用; Rust 侧见 `common/forge/menu_font.rs`)。

Forge 加载器只给 ImGui 装一只拉丁字体(没有中日韩字形), 中文菜单靠插件自带字体。
来源是 cat-food-lock 已提交的 Noto Sans SC 子集(wght=400 静态实例, TrueType `glyf` 轮廓,
SIL Open Font License 1.1), 这里再裁成 ASCII + 菜单实际用到的汉字, 不需要联网。
菜单字 = 给定 Rust 源文件里字符串字面量(含 `c"..."`)中的非 ASCII 字符, 整行 `//` 注释跳过。

**必须是 TrueType 轮廓(`glyf`)**: ImGui 用 stb_truetype 光栅化, 画不出 CID-keyed CFF。
需要 fontTools(仓库的 `.test-deps/` 里有)。

功能目录里的 `scripts/build_menu_font.py` 只描述自己的路径, 然后调用 [`cli`]:

    python -B mods/<功能>/scripts/build_menu_font.py          # 重新生成并同步到 release/
    python -B mods/<功能>/scripts/build_menu_font.py --check  # 只检查覆盖与同步
"""
from __future__ import annotations

import argparse
import re
import shutil
import sys
from dataclasses import dataclass
from pathlib import Path

from .paths import COMMON, TEST_DEPS, mod_dir

COMMON_SOURCE = COMMON / "fonts/noto-sans-sc-gb2312.ttf"
COMMON_SOURCE_LICENSE = COMMON / "fonts/OFL.txt"
SOURCE = mod_dir("cat-food-lock") / "assets/catfood-cjk.ttf"
SOURCE_LICENSE = mod_dir("cat-food-lock") / "assets/OFL.txt"
RX_LITERAL = re.compile(r'"((?:[^"\\\n]|\\.)*)"')


def resolve_source(explicit: Path | None = None) -> tuple[Path, Path | None]:
    """解析裁剪源字体与对应许可文件: 优先 `--source`, 其次 `common/fonts/`, 最后兼容回退到 cat-food-lock。"""
    if explicit is not None:
        if not explicit.is_file():
            raise SystemExit(f"找不到源字体: {explicit}")
        sibling = explicit.with_name("OFL.txt")
        return explicit, sibling if sibling.is_file() else None
    for font_path, license_path in (
        (COMMON_SOURCE, COMMON_SOURCE_LICENSE),
        (SOURCE, SOURCE_LICENSE),
    ):
        if font_path.is_file():
            return font_path, license_path if license_path.is_file() else None
    raise SystemExit(
        f"找不到菜单中文字体源({COMMON_SOURCE} 或 {SOURCE}); "
        "请用 --source <TrueType glyf TTF> 指定源字体"
    )


@dataclass(frozen=True)
class MenuFont:
    """一个功能的菜单字体: 路径都是绝对路径, `root`(功能目录)只用于打印相对路径。"""

    root: Path
    out: Path                       # assets/<名字>.ttf (提交进仓库)
    license: Path                   # assets/OFL.txt
    package: Path                   # release/<模组名>/romfs/nativeNX/<目录>
    sources: tuple[Path, ...]       # 含菜单字符串的 Rust 源文件

    def rel(self, path: Path) -> str:
        try:
            return path.relative_to(self.root).as_posix()
        except ValueError:
            return str(path)


def _fonttools() -> None:
    if str(TEST_DEPS) not in sys.path:
        sys.path.append(str(TEST_DEPS))


def menu_chars(sources: tuple[Path, ...]) -> set[str]:
    """ASCII 可打印字符 + 菜单字符串里出现的非 ASCII 字符(跳过整行注释)。"""
    chars = {chr(code) for code in range(0x20, 0x7F)}
    for path in sources:
        for line in path.read_text(encoding="utf-8").splitlines():
            if line.lstrip().startswith("//"):
                continue
            for literal in RX_LITERAL.findall(line):
                chars.update(ch for ch in literal if not ch.isascii())
    return chars


def cmap(path: Path) -> dict[int, str]:
    _fonttools()
    from fontTools.ttLib import TTFont

    return TTFont(str(path), lazy=True).getBestCmap()


def check(font: MenuFont) -> list[str]:
    """字体覆盖全部菜单字、release/ 副本与 assets/ 一致; 返回问题列表。"""
    if not font.out.exists():
        return [f"missing {font.rel(font.out)}"]
    problems = []
    covered = cmap(font.out)
    missing = sorted(ch for ch in menu_chars(font.sources) if ord(ch) not in covered)
    if missing:
        problems.append(f"font lacks {''.join(missing)!r}")
    for asset in (font.out, font.license):
        packaged = font.package / asset.name
        if not asset.exists():
            problems.append(f"missing {font.rel(asset)}")
        elif not packaged.exists() or packaged.read_bytes() != asset.read_bytes():
            problems.append(f"{font.rel(packaged)} out of sync")
    return problems


def build(font: MenuFont, source_path: Path | None = None) -> int:
    """从 TrueType(glyf) 源字体裁出子集, 写 assets/ 并同步到 release/; 返回字符数。"""
    _fonttools()
    from fontTools import subset
    from fontTools.ttLib import TTFont

    resolved_source, resolved_license = resolve_source(source_path)
    source = TTFont(str(resolved_source))
    if "glyf" not in source or "CFF " in source:
        raise SystemExit(f"{resolved_source} 必须是 TrueType(glyf)轮廓(stb_truetype 画不出 CFF/CID)")
    chars = menu_chars(font.sources)
    source_cmap = source.getBestCmap()
    missing = sorted(ch for ch in chars if ord(ch) not in source_cmap)
    if missing:
        raise SystemExit(f"{resolved_source.name} 缺少 {''.join(missing)!r}; 换字或改用更大的源字体")

    options = subset.Options()
    options.layout_features = ["*"]
    options.name_IDs = ["*"]
    options.notdef_outline = True
    options.recalc_bounds = False
    options.drop_tables += ["DSIG"]
    subsetter = subset.Subsetter(options=options)
    subsetter.populate(text="".join(sorted(chars)))
    subsetter.subset(source)
    source.flavor = None

    font.out.parent.mkdir(parents=True, exist_ok=True)
    source.save(str(font.out))
    if resolved_license is not None:
        shutil.copyfile(resolved_license, font.license)
    print(f"wrote {font.rel(font.out)} ({font.out.stat().st_size} bytes, {len(chars)} chars)")

    font.package.mkdir(parents=True, exist_ok=True)
    for asset in (font.out, font.license):
        if asset.exists():
            shutil.copyfile(asset, font.package / asset.name)
    print(f"copied to {font.rel(font.package)}")
    return len(chars)


RX_TABLE_LITERAL = re.compile(r'c?"((?:[^"\\\n]|\\.)*)"')


def code_only(path: Path) -> str:
    """去掉整行 `//` 注释(文档注释里有中文说明)。"""
    lines = path.read_text(encoding="utf-8").splitlines()
    return "\n".join(line for line in lines if not line.lstrip().startswith("//"))


def text_table(path: Path, name: str) -> list[str]:
    """`text.rs` 里 `static <name>` 的全部字符串字面量, 按出现顺序。"""
    body = code_only(path).split(f"static {name}", 1)[1].split("};", 1)[0]
    return RX_TABLE_LITERAL.findall(body)


def table_problems(path: Path, en_name: str = "EN_TEXT", zh_name: str = "ZH_TEXT") -> list[str]:
    """英文 / 中文两张表一一对应: 条数相同、英文全 ASCII、`###` 之后的 ImGui ID 相同、中文表确有汉字。"""
    en, zh = text_table(path, en_name), text_table(path, zh_name)
    problems = []
    if len(en) != len(zh):
        problems.append(f"{en_name} has {len(en)} strings, {zh_name} has {len(zh)}")
    for e, z in zip(en, zh):
        if not e.isascii():
            problems.append(f"{en_name} not ASCII: {e!r}")  # 英文表用 Forge 的拉丁字体画
        if e.partition("###")[2] != z.partition("###")[2]:
            problems.append(f"ImGui ID differs: {e!r} / {z!r}")  # 切换语言不能改控件 ID
    if not any(not z.isascii() for z in zh):
        problems.append(f"{zh_name} has no Chinese text")
    return problems


def cli(font: MenuFont, description: str | None = None) -> None:
    parser = argparse.ArgumentParser(description=description, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--check", action="store_true", help="只检查, 有问题时返回 1")
    parser.add_argument("--source", type=Path, help="指定 TrueType(glyf) 源字体(默认依次查找 common/fonts/ 与 cat-food-lock)")
    args = parser.parse_args()
    if args.check:
        problems = check(font)
        for problem in problems:
            print(problem)
        raise SystemExit(1 if problems else 0)
    build(font, args.source)
