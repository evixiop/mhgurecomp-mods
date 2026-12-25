#!/usr/bin/env python3
"""mods/ 下功能的通用操作: 列表 / 构建 Forge 插件 / 安装到模拟器 / 从模板新建。

    python scripts/mod.py list
    python scripts/mod.py build   cat-food-lock            # 共用工具链编译并转 NRO, 产物同步进 release/, 再打两份包(见下)
    python scripts/mod.py build   cat-food-lock --no-pack  # 只构建, 不打包
    python scripts/mod.py pack    cat-food-lock            # 只重新打两份包
    python scripts/mod.py install cat-food-lock            # release/<模组名>/ 拷到 ../Windows-MHGURecomp/mods/<模组名>/
    python scripts/mod.py install cat-food-lock --load D:/other/mods
    python scripts/mod.py new     my-feature --release My-Feature

约定(见 mods/README.md):
    mods/<功能>/plugin/                         Forge 插件 crate(可选; 共用仓库根 target/ 与 mhgu.forge_build)
    mods/<功能>/release/<模组名>/romfs/nativeNX/plugins/<crate>.nro
    mods/<功能>/release/<模组名>/cheats/<BUILD_ID>.txt   (金手指类)
`install` 只拷贝模组目录里模拟器认识的 romfs/ exefs/ cheats/ 三个子目录; 先关掉模拟器, 否则 NRO 被占用。
`pack` 产出两份包(旧包先删再建, 都不含 .gitkeep):
    dist/release/<模组名>.7z   直接可用: 整个 release/<模组名>/, 包内顶层 <模组名>/, 解压进 mods/ 即可;
    dist/dev/<模组名>-dev.7z   二次开发: 包内顶层 <模组名>-dev/, 按仓库相对路径放 mods/<功能>/ (不含 target/、
                               plugin/*.nro、__pycache__) + DEV_SHARED 列出的公共构建环境, 解压后可直接再构建。
需要 7-Zip: PATH 里的 7z / 7za, 或环境变量 SEVEN_ZIP 指向 7z 可执行文件。
"""
from __future__ import annotations

import argparse
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

# 优先加载当前脚本所在仓库的 common/mhgu, 确保解压后的 dist/dev/<模组名>-dev/ 独立可用
_LOCAL_COMMON = str(Path(__file__).resolve().parents[1] / "common")
if _LOCAL_COMMON not in sys.path:
    sys.path.insert(0, _LOCAL_COMMON)

from mhgu.forge_build import ForgeBuildError, build_plugin, read_crate_name  # noqa: E402
from mhgu.paths import DIST_DEV, DIST_RELEASE, MOD_INSTALL, MODS, ROOT  # noqa: E402

TEMPLATE = MODS / "_template"
LOADABLE = ("romfs", "exefs", "cheats")
# 二次开发包里除 mods/<功能>/ 外还要带的公共文件(仓库相对路径): 插件 build.rs / 链接脚本 / 共享 .rs 都在 common/forge
DEV_SHARED = (
    "AGENTS.md",
    ".cargo/config.toml",
    "rust-toolchain.toml",
    "pyproject.toml",
    "requirements.txt",
    "common/forge",
    "common/mhgu",
    "scripts/mod.py",
)
DEV_SKIP_NAMES = {"target", "__pycache__", ".pytest_cache", ".gitkeep"}


def mod_root(name: str) -> Path:
    root = MODS / name
    if not root.is_dir() or name.startswith("_"):
        raise SystemExit(f"没有这个功能目录: {root}")
    return root


def crate_name(plugin: Path) -> str:
    try:
        return read_crate_name(plugin)
    except ForgeBuildError as err:
        raise SystemExit(str(err)) from err


def release_dirs(root: Path) -> list[Path]:
    release = root / "release"
    if not release.is_dir():
        return []
    return [d for d in sorted(release.iterdir()) if d.is_dir() and any((d / x).is_dir() for x in LOADABLE)]


def only_release_dir(root: Path) -> Path:
    dirs = release_dirs(root)
    if len(dirs) != 1:
        raise SystemExit(f"{root / 'release'} 下应恰好有一个模组目录(含 romfs/ 或 cheats/), 实际 {len(dirs)} 个")
    return dirs[0]


def cmd_list(_args) -> None:
    for root in sorted(MODS.iterdir()):
        if not root.is_dir() or root.name.startswith("_"):
            continue
        kinds = []
        if (root / "plugin" / "Cargo.toml").is_file():
            kinds.append("plugin")
        for d in release_dirs(root):
            kinds.append(f"release/{d.name}")
        print(f"  {root.name:<22} {', '.join(kinds) or '研究资料'}")


def cmd_build(args) -> None:
    root = mod_root(args.mod)
    plugin = root / "plugin"
    if not (plugin / "Cargo.toml").is_file():
        raise SystemExit(f"{args.mod} 没有 Forge 插件(plugin/Cargo.toml)")
    try:
        result = build_plugin(plugin, release=True)
    except ForgeBuildError as err:
        raise SystemExit(str(err)) from err
    built = result.nro
    shipped = only_release_dir(root) / "romfs/nativeNX/plugins" / built.name
    shipped.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(built, shipped)
    print(f"synced {built.relative_to(MODS.parent)} -> {shipped.relative_to(MODS.parent)}")
    if not args.no_pack:
        pack(root)


def seven_zip() -> str:
    exe = os.environ.get("SEVEN_ZIP") or shutil.which("7z") or shutil.which("7za")
    if not exe:
        raise SystemExit("找不到 7-Zip: 把 7z 加进 PATH, 或设置环境变量 SEVEN_ZIP")
    return exe


def seven_zip_dir(archive: Path, cwd: Path, top: str) -> None:
    """把 cwd/top/ 打成 archive (包内顶层目录就是 top/); 旧包先删, 7z a 对已有包是增量更新。"""
    archive.parent.mkdir(parents=True, exist_ok=True)
    archive.unlink(missing_ok=True)
    cmd = [seven_zip(), "a", "-t7z", "-mx=9", "-bso0", "-bsp0", str(archive), top, "-xr!.gitkeep"]
    subprocess.run(cmd, cwd=cwd, check=True)
    print(f"packed -> {archive.relative_to(ROOT)} ({archive.stat().st_size} bytes)")


def pack_release(root: Path) -> Path:
    """直接可用包: release/<模组名>/ -> dist/release/<模组名>.7z (解压进 mods/ 即可用)。"""
    source = only_release_dir(root)
    archive = DIST_RELEASE / f"{source.name}.7z"
    seven_zip_dir(archive, source.parent, source.name)
    return archive


def _dev_ignore(directory: str, names: list[str]) -> set[str]:
    skip = {n for n in names if n in DEV_SKIP_NAMES or n.endswith(".pyc")}
    if Path(directory).name == "plugin":  # plugin/*.nro 是 cargo forge 的本地产物; release/ 里的 NRO 保留
        skip |= {n for n in names if n.endswith(".nro")}
    return skip


def pack_dev(root: Path) -> Path:
    """二次开发包: 按仓库相对路径收集功能源码 + 公共构建环境 -> dist/dev/<模组名>-dev.7z。

    解压后的 <模组名>-dev/ 就是一个最小仓库, 在里面 `python scripts/mod.py build <功能>` 即可重新构建。
    """
    name = only_release_dir(root).name
    top = f"{name}-dev"
    with tempfile.TemporaryDirectory(prefix="mod-dev-") as tmp:
        stage = Path(tmp) / top
        shutil.copytree(root, stage / root.relative_to(ROOT), ignore=_dev_ignore)
        for rel in DEV_SHARED:
            src = ROOT / rel
            if src.is_dir():
                shutil.copytree(src, stage / rel, ignore=_dev_ignore)
            elif src.is_file():
                (stage / rel).parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(src, stage / rel)
        archive = DIST_DEV / f"{top}.7z"
        seven_zip_dir(archive, Path(tmp), top)
    return archive


def pack(root: Path) -> list[Path]:
    """编译后两份包: dist/dev/<模组名>-dev.7z (二次开发) + dist/release/<模组名>.7z (直接可用)。"""
    return [pack_dev(root), pack_release(root)]


def cmd_pack(args) -> None:
    pack(mod_root(args.mod))


def cmd_install(args) -> None:
    source = only_release_dir(mod_root(args.mod))
    load = Path(args.load)
    if not load.is_dir():
        raise SystemExit(f"模组安装目录不存在: {load}")
    target = load / source.name
    for sub in LOADABLE:
        if (source / sub).is_dir():
            shutil.copytree(source / sub, target / sub, dirs_exist_ok=True)
    for file in sorted(p for p in target.rglob("*") if p.is_file()):
        print(f"{file.stat().st_size:>9}  {file}")


def cmd_new(args) -> None:
    slug = args.mod
    if not re.fullmatch(r"[a-z0-9][a-z0-9-]*", slug):
        raise SystemExit("功能目录名用小写字母、数字和连字符, 例如 quest-start-area")
    root = MODS / slug
    if root.exists():
        raise SystemExit(f"{root} 已存在")
    release = args.release or "-".join(part.capitalize() for part in slug.split("-"))
    crate = slug.replace("-", "_")
    shutil.copytree(TEMPLATE, root, ignore=shutil.ignore_patterns("target", "*.nro"))
    (root / "release" / "Mod-Template").rename(root / "release" / release)
    for path in root.rglob("*"):
        if path.is_file() and path.suffix in {".md", ".toml", ".rs", ".lock"}:
            text = path.read_text(encoding="utf-8")
            text = text.replace("mod_template", crate).replace("Mod-Template", release).replace("mod-template", slug)
            path.write_text(text, encoding="utf-8")
    print(f"created {root.relative_to(MODS.parent)} (crate {crate}, release/{release})")
    print(f"next: python scripts/mod.py build {slug}")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = parser.add_subparsers(dest="command", required=True)
    sub.add_parser("list").set_defaults(func=cmd_list)
    p = sub.add_parser("build")
    p.add_argument("mod")
    p.add_argument("--no-pack", action="store_true", help="构建后不打包 dist/dev/、dist/release/")
    p.set_defaults(func=cmd_build)
    p = sub.add_parser("pack")
    p.add_argument("mod")
    p.set_defaults(func=cmd_pack)
    p = sub.add_parser("install")
    p.add_argument("mod")
    p.add_argument("--load", default=str(MOD_INSTALL), help=f"模组安装目录(默认 {MOD_INSTALL})")
    p.set_defaults(func=cmd_install)
    p = sub.add_parser("new")
    p.add_argument("mod", help="功能目录名, 例如 my-feature")
    p.add_argument("--release", help="模组目录名(默认由功能目录名转成 My-Feature)")
    p.set_defaults(func=cmd_new)
    args = parser.parse_args()
    args.func(args)


if __name__ == "__main__":
    sys.exit(main())
