#!/usr/bin/env python3
"""裁剪配装器专用中文 TrueType(glyf) 子集字体，覆盖全部 UI 文案与 db.bin 装备/技能/护石名。

用法:
    D:/Software/miniconda/envs/mh/python.exe -B mods/armor-set-builder/scripts/build_menu_font.py
    D:/Software/miniconda/envs/mh/python.exe -B mods/armor-set-builder/scripts/build_menu_font.py --check
"""
from __future__ import annotations

import argparse
import shutil
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
COMMON = ROOT / "common"
if str(COMMON) not in sys.path:
    sys.path.insert(0, str(COMMON))

from mhgu.menu_font import cmap, menu_chars, resolve_source  # noqa: E402
from mhgu.paths import TEST_DEPS  # noqa: E402

MOD_DIR = Path(__file__).resolve().parents[1]
OUT_FONT = MOD_DIR / "assets" / "armor-set-builder-cjk.ttf"
OUT_LICENSE = MOD_DIR / "assets" / "OFL.txt"
PKG_DIR = MOD_DIR / "release" / "Armor-Set-Builder" / "romfs" / "nativeNX" / "armor_set_builder"
DB_PATH = PKG_DIR / "db.bin"
SOURCES = (
    MOD_DIR / "plugin" / "src" / "text.rs",
    MOD_DIR / "plugin" / "src" / "ui.rs",
    MOD_DIR / "plugin" / "src" / "lib.rs",
)


def collect_all_chars() -> set[str]:
    chars = menu_chars(SOURCES)
    if DB_PATH.is_file():
        raw = DB_PATH.read_bytes()
        str_sz = struct.unpack_from("<I", raw, 0x1C)[0]
        off_str = struct.unpack_from("<I", raw, 0x3C)[0]
        pool = raw[off_str : off_str + str_sz].decode("utf-8", errors="ignore")
        chars.update(ch for ch in pool if not ch.isascii() and ch != "\x00")
    return chars


def check() -> list[str]:
    problems: list[str] = []
    if not OUT_FONT.is_file():
        return [f"missing {OUT_FONT.relative_to(MOD_DIR)}"]
    covered = cmap(OUT_FONT)
    missing = sorted(ch for ch in collect_all_chars() if ord(ch) not in covered)
    if missing:
        problems.append(f"font lacks {len(missing)} chars: {''.join(missing[:30])!r}")
    for asset in (OUT_FONT, OUT_LICENSE):
        pkg = PKG_DIR / asset.name
        if not asset.is_file():
            problems.append(f"missing {asset.relative_to(MOD_DIR)}")
        elif not pkg.is_file() or pkg.read_bytes() != asset.read_bytes():
            problems.append(f"{pkg.relative_to(MOD_DIR)} out of sync")
    return problems


def build(source_path: Path | None = None) -> None:
    if str(TEST_DEPS) not in sys.path:
        sys.path.append(str(TEST_DEPS))
    from fontTools import subset
    from fontTools.ttLib import TTFont

    resolved_source, resolved_license = resolve_source(source_path)
    src = TTFont(str(resolved_source))
    if "glyf" not in src or "CFF " in src:
        raise SystemExit(f"{resolved_source} 必须是 TrueType(glyf) 轮廓")
    chars = collect_all_chars()
    src_cmap = src.getBestCmap()
    missing = sorted(ch for ch in chars if ord(ch) not in src_cmap)
    if missing:
        raise SystemExit(
            f"{resolved_source.name} 缺少 {len(missing)} 个字符: {''.join(missing)!r}"
        )

    opts = subset.Options()
    opts.layout_features = ["*"]
    opts.name_IDs = ["*"]
    opts.notdef_outline = True
    opts.recalc_bounds = False
    opts.drop_tables += ["DSIG"]
    sub = subset.Subsetter(options=opts)
    sub.populate(text="".join(sorted(chars)))
    sub.subset(src)
    src.flavor = None

    OUT_FONT.parent.mkdir(parents=True, exist_ok=True)
    src.save(str(OUT_FONT))
    if resolved_license is not None:
        shutil.copyfile(resolved_license, OUT_LICENSE)
    PKG_DIR.mkdir(parents=True, exist_ok=True)
    for asset in (OUT_FONT, OUT_LICENSE):
        if asset.is_file():
            shutil.copyfile(asset, PKG_DIR / asset.name)
    print(
        f"wrote {OUT_FONT.relative_to(MOD_DIR)} "
        f"({OUT_FONT.stat().st_size:,} bytes, {len(chars)} chars) -> synced to release/"
    )


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--source", type=Path)
    args = ap.parse_args()
    if args.check:
        probs = check()
        for p in probs:
            print(p)
        raise SystemExit(1 if probs else 0)
    build(args.source)


if __name__ == "__main__":
    main()
