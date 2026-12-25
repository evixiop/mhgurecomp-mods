#!/usr/bin/env python3
"""Compile all Forge mods under mods/, verify outputs, and pack release archives.

Usage:
    python scripts/build_all.py
    python scripts/build_all.py --out-dir dist/release --notes-file dist/release-notes.md
    python scripts/build_all.py --mod cat-food-lock --mod quest-reset
    python scripts/build_all.py --skip-build

Outputs inside `--out-dir` (default `dist/release`):
    <Mod-Name>.7z                Per-mod archive (extracts `<Mod-Name>/` into `mods/`)
    MHGURecomp-Mods-All.7z       All-in-one bundle containing every `<Mod-Name>/`
    SHA256SUMS.txt               SHA-256 checksums for all `.7z` archives
"""
from __future__ import annotations

import argparse
import datetime as dt
import hashlib
import os
import shutil
import struct
import subprocess
import sys
import tempfile
from dataclasses import dataclass
from pathlib import Path

_LOCAL_COMMON = str(Path(__file__).resolve().parents[1] / "common")
if _LOCAL_COMMON not in sys.path:
    sys.path.insert(0, _LOCAL_COMMON)

from mhgu.forge_build import ForgeBuildError, build_plugin, read_crate_name  # noqa: E402
from mhgu.paths import DIST_RELEASE, MODS, ROOT  # noqa: E402

LOADABLE = ("romfs", "exefs", "cheats")
SKIP_NAMES = {".gitkeep", "__pycache__", "sync.ffs_db"}
MAX_NRO_MEM_BYTES = 5 * 1024 * 1024  # Forge 5 MB single-plugin warning threshold

# MHGURecomp-only Forge extensions: must never be strongly imported (only STB_WEAK allowed)
RECOMP_ONLY_SYMBOLS = frozenset({
    "forge_graphics_isMenuOpen",
    "forge_graphics_isInitialized",
    "forge_input_getMouse",
    "forge_input_getMouseMove",
    "forge_input_setMouseFree",
    "forge_input_getKeybind",
    "forge_input_setKeybind",
    "forge_input_getModKeybind",
    "forge_input_getKeyPressed",
})


@dataclass
class ModArtifact:
    slug: str
    release_name: str
    release_dir: Path
    crate: str | None
    nro_bytes: int | None
    nro_mem_bytes: int | None
    archive_path: Path
    archive_bytes: int
    archive_sha256: str


def configure_stdio() -> None:
    for stream in (sys.stdout, sys.stderr):
        try:
            stream.reconfigure(encoding="utf-8", errors="replace")
        except AttributeError:
            pass


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b""):
            digest.update(chunk)
    return digest.hexdigest()


def format_size(num_bytes: int) -> str:
    if num_bytes < 1024:
        return f"{num_bytes} B"
    if num_bytes < 1024 * 1024:
        return f"{num_bytes / 1024:.1f} KiB"
    return f"{num_bytes / (1024 * 1024):.2f} MiB"


def find_seven_zip() -> str:
    candidates = [
        os.environ.get("SEVEN_ZIP"),
        shutil.which("7z"),
        shutil.which("7za"),
        shutil.which("7zz"),
    ]
    if os.name == "nt":
        candidates.extend([
            r"C:\Program Files\7-Zip\7z.exe",
            r"C:\Program Files (x86)\7-Zip\7z.exe",
        ])
    for candidate in candidates:
        if candidate and Path(candidate).is_file():
            return str(candidate)
    raise SystemExit("7-Zip not found: install p7zip-full / 7-Zip or set SEVEN_ZIP")


def seven_zip_pack(archive: Path, cwd: Path, targets: list[str]) -> None:
    archive.parent.mkdir(parents=True, exist_ok=True)
    archive.unlink(missing_ok=True)
    cmd = [
        find_seven_zip(),
        "a",
        "-t7z",
        "-mx=9",
        "-bso0",
        "-bsp0",
        str(archive.resolve()),
        *targets,
        "-xr!.gitkeep",
        "-xr!__pycache__",
        "-xr!*.pyc",
        "-xr!sync.ffs_db",
    ]
    subprocess.run(cmd, cwd=cwd, check=True)


def release_dirs(mod_root: Path) -> list[Path]:
    release_root = mod_root / "release"
    if not release_root.is_dir():
        return []
    return [
        d
        for d in sorted(release_root.iterdir())
        if d.is_dir() and any((d / sub).is_dir() for sub in LOADABLE)
    ]


def only_release_dir(mod_root: Path) -> Path:
    dirs = release_dirs(mod_root)
    if len(dirs) != 1:
        raise SystemExit(
            f"{mod_root / 'release'} must contain exactly 1 mod directory (with romfs/exefs/cheats), "
            f"found {len(dirs)}"
        )
    return dirs[0]


def discover_mods(selected: list[str] | None) -> list[Path]:
    if not MODS.is_dir():
        raise SystemExit(f"mods directory not found: {MODS}")
    if selected:
        result: list[Path] = []
        for slug in selected:
            root = MODS / slug
            if not root.is_dir() or slug.startswith(("_", ".")):
                raise SystemExit(f"unknown mod directory: {root}")
            result.append(root)
        return result

    mods: list[Path] = []
    for entry in sorted(MODS.iterdir()):
        if not entry.is_dir() or entry.name.startswith(("_", ".")):
            continue
        has_plugin = (entry / "plugin" / "Cargo.toml").is_file()
        has_release = bool(release_dirs(entry))
        if not has_plugin and not has_release:
            print(f"[skip] {entry.name}: neither plugin/Cargo.toml nor release/<Mod>/ found")
            continue
        mods.append(entry)
    if not mods:
        raise SystemExit(f"no buildable mods found under {MODS}")
    return mods


def verify_nro(nro_path: Path) -> tuple[int, int]:
    data = nro_path.read_bytes()
    if len(data) < 0x80:
        raise SystemExit(f"invalid NRO (too small: {len(data)} B): {nro_path}")
    if data[0x10:0x14] != b"NRO0":
        raise SystemExit(f"invalid NRO magic (expected NRO0): {nro_path}")
    img_size = struct.unpack_from("<I", data, 0x18)[0]
    bss_size = struct.unpack_from("<I", data, 0x38)[0]
    if img_size != len(data):
        raise SystemExit(f"NRO header size mismatch ({img_size} != {len(data)}): {nro_path}")
    total_mem = img_size + bss_size
    if total_mem >= MAX_NRO_MEM_BYTES:
        raise SystemExit(
            f"NRO image+bss exceeds 5 MiB limit ({total_mem} bytes): {nro_path}"
        )
    return len(data), total_mem


def verify_elf_imports(elf_path: Path, slug: str) -> None:
    data = elf_path.read_bytes()
    shoff = struct.unpack_from("<I", data, 0x20)[0]
    shentsize = struct.unpack_from("<H", data, 0x2E)[0]
    shnum = struct.unpack_from("<H", data, 0x30)[0]
    secs = [struct.unpack_from("<10I", data, shoff + i * shentsize) for i in range(shnum)]
    for sec in secs:
        if sec[1] != 11:  # SHT_DYNSYM
            continue
        strtab = secs[sec[6]]
        for idx in range(sec[5] // 16):
            n_off, _val, _sz, info, _other, shndx = struct.unpack_from("<3I2BH", data, sec[4] + idx * 16)
            if n_off and shndx == 0:
                end = data.index(b"\0", strtab[4] + n_off)
                sym = data[strtab[4] + n_off:end].decode("utf-8", errors="replace")
                bind = info >> 4
                if sym in RECOMP_ONLY_SYMBOLS and bind != 2:  # STB_WEAK = 2
                    raise SystemExit(
                        f"{slug}: strongly imports MHGURecomp-only symbol '{sym}' (bind={bind}); "
                        "must use #[linkage = \"extern_weak\"]"
                    )


def run_post_package_hook(mod_root: Path) -> None:
    """Refresh Custom-Damage-Text's BUILD-MANIFEST.json & SHA256SUMS after building."""
    dmgtext_pkg = mod_root / "scripts" / "dmgtext_package.py"
    if dmgtext_pkg.is_file():
        print(f"  -> running {dmgtext_pkg.relative_to(ROOT)} --skip-build --skip-tests")
        subprocess.run(
            [sys.executable, str(dmgtext_pkg), "--skip-build", "--skip-tests"],
            cwd=mod_root,
            check=True,
        )


def copy_ignore(_directory: str, names: list[str]) -> set[str]:
    return {n for n in names if n in SKIP_NAMES or n.endswith(".pyc")}


def git_output(args: list[str]) -> str:
    try:
        proc = subprocess.run(
            ["git", *args],
            cwd=ROOT,
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            check=True,
        )
        return proc.stdout.strip()
    except (OSError, subprocess.CalledProcessError):
        return "unknown"


def rustc_version() -> str:
    try:
        proc = subprocess.run(
            ["rustc", "--version"],
            cwd=ROOT,
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            check=True,
        )
        return proc.stdout.strip()
    except (OSError, subprocess.CalledProcessError):
        return "unknown"


def write_release_notes(
    notes_path: Path,
    artifacts: list[ModArtifact],
    bundle_path: Path | None,
    bundle_sha256: str | None,
) -> None:
    commit_full = os.environ.get("GITHUB_SHA") or git_output(["rev-parse", "HEAD"])
    commit_short = commit_full[:7] if len(commit_full) >= 7 else commit_full
    built_at = dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%d %H:%M UTC")
    rustc = rustc_version()

    lines = [
        "## MHGURecomp / MHGU 1.4.0 Forge 2.0.0 Mods",
        "",
        f"- **Game**: Monster Hunter Generations Ultimate 1.4.0 (`0100770008DD8000`)",
        f"- **Runtime**: Forge `2.0.0` (MHGURecomp / Ryujinx / Switch)",
        f"- **Commit**: `{commit_short}` (`{commit_full}`)",
        f"- **Built at**: `{built_at}`",
        f"- **Compiler**: `{rustc}`",
        "",
        "### Installation / 安装说明",
        "",
        "- **Single mod / 按需安装**: Download `<Mod-Name>.7z` and extract the `<Mod-Name>/` folder into `MHGURecomp/mods/`.",
        f"- **All mods / 整合包**: Download `{bundle_path.name}` and extract desired mod folders into `MHGURecomp/mods/`."
        if bundle_path is not None
        else "- Check `SHA256SUMS.txt` to verify archive integrity.",
        "- Verify file integrity with `SHA256SUMS.txt`.",
        "",
        f"### Included Mods ({len(artifacts)})",
        "",
        "| Mod | Type / Crate | NRO Size | Archive | Size | SHA-256 (prefix) |",
        "| --- | --- | ---: | --- | ---: | --- |",
    ]
    for item in artifacts:
        kind = f"`{item.crate}`" if item.crate else "RomFS / Data"
        nro_col = format_size(item.nro_bytes) if item.nro_bytes is not None else "-"
        lines.append(
            f"| **{item.release_name}** (`{item.slug}`) | {kind} | {nro_col} | "
            f"`{item.archive_path.name}` | {format_size(item.archive_bytes)} | `{item.archive_sha256[:12]}` |"
        )

    if bundle_path is not None and bundle_sha256 is not None:
        lines.extend([
            "",
            "### All-in-One Bundle / 全量整合包",
            "",
            f"- `{bundle_path.name}` — {format_size(bundle_path.stat().st_size)} (SHA-256: `{bundle_sha256}`)",
        ])

    notes_path.parent.mkdir(parents=True, exist_ok=True)
    notes_path.write_bytes(("\n".join(lines) + "\n").encode("utf-8"))
    print(f"wrote release notes -> {notes_path}")


def main(argv: list[str] | None = None) -> int:
    configure_stdio()
    parser = argparse.ArgumentParser(
        description=__doc__,
        formatter_class=argparse.RawDescriptionHelpFormatter,
    )
    parser.add_argument(
        "--out-dir",
        type=Path,
        default=DIST_RELEASE,
        help=f"Output directory for release archives and SHA256SUMS.txt (default: {DIST_RELEASE})",
    )
    parser.add_argument(
        "--bundle-name",
        default="MHGURecomp-Mods-All.7z",
        help="Filename of the all-in-one bundle archive (default: MHGURecomp-Mods-All.7z)",
    )
    parser.add_argument(
        "--notes-file",
        type=Path,
        default=None,
        help="Optional path to write Markdown release notes (place outside --out-dir)",
    )
    parser.add_argument(
        "--mod",
        action="append",
        dest="mods",
        help="Build only the specified mod slug (repeatable; defaults to all mods)",
    )
    parser.add_argument(
        "--skip-build",
        action="store_true",
        help="Skip Cargo compilation and package existing release/ directories",
    )
    parser.add_argument(
        "--skip-verify",
        action="store_true",
        help="Skip NRO/ELF verification checks",
    )
    parser.add_argument(
        "--no-bundle",
        action="store_true",
        help="Do not create the all-in-one bundle archive",
    )
    args = parser.parse_args(argv)

    out_dir = args.out_dir if args.out_dir.is_absolute() else (ROOT / args.out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)

    # Clear stale archives when running a full build
    if not args.mods:
        for old in list(out_dir.glob("*.7z")) + [out_dir / "SHA256SUMS.txt"]:
            old.unlink(missing_ok=True)

    mod_roots = discover_mods(args.mods)
    print(f"Discovered {len(mod_roots)} mod(s): {', '.join(m.name for m in mod_roots)}")

    seen_release_names: dict[str, str] = {}
    artifacts: list[ModArtifact] = []

    for idx, mod_root in enumerate(mod_roots, start=1):
        slug = mod_root.name
        rel_dir = only_release_dir(mod_root)
        rel_name = rel_dir.name
        if rel_name in seen_release_names:
            raise SystemExit(
                f"duplicate release directory name '{rel_name}' in {seen_release_names[rel_name]} and {slug}"
            )
        seen_release_names[rel_name] = slug

        plugin_dir = mod_root / "plugin"
        has_plugin = (plugin_dir / "Cargo.toml").is_file()
        crate: str | None = read_crate_name(plugin_dir) if has_plugin else None
        elf_path: Path | None = None

        print(f"\n[{idx}/{len(mod_roots)}] {slug} -> {rel_name}")
        if has_plugin and not args.skip_build:
            try:
                built = build_plugin(plugin_dir, release=True)
            except ForgeBuildError as err:
                raise SystemExit(str(err)) from err
            elf_path = built.elf
            shipped = rel_dir / "romfs" / "nativeNX" / "plugins" / built.nro.name
            shipped.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(built.nro, shipped)
            print(f"  synced -> {shipped.relative_to(ROOT).as_posix()}")
            run_post_package_hook(mod_root)

        nro_bytes: int | None = None
        nro_mem_bytes: int | None = None
        if not args.skip_verify:
            if elf_path is not None:
                verify_elf_imports(elf_path, slug)
            nros = sorted(rel_dir.rglob("*.nro"))
            if has_plugin and not nros:
                raise SystemExit(f"{slug}: expected built .nro under {rel_dir}, found none")
            for nro in nros:
                size, mem = verify_nro(nro)
                nro_bytes = size
                nro_mem_bytes = mem
                print(
                    f"  verified {nro.name}: {format_size(size)} "
                    f"(img+bss {format_size(mem)})"
                )
        else:
            nros = sorted(rel_dir.rglob("*.nro"))
            if nros:
                nro_bytes = nros[0].stat().st_size

        archive_path = out_dir / f"{rel_name}.7z"
        seven_zip_pack(archive_path, rel_dir.parent, [rel_name])
        archive_size = archive_path.stat().st_size
        archive_sha = sha256_file(archive_path)
        print(f"  packed -> {archive_path.name} ({format_size(archive_size)}, sha256={archive_sha[:12]})")

        artifacts.append(
            ModArtifact(
                slug=slug,
                release_name=rel_name,
                release_dir=rel_dir,
                crate=crate,
                nro_bytes=nro_bytes,
                nro_mem_bytes=nro_mem_bytes,
                archive_path=archive_path,
                archive_bytes=archive_size,
                archive_sha256=archive_sha,
            )
        )

    bundle_path: Path | None = None
    bundle_sha: str | None = None
    if not args.no_bundle and len(artifacts) > 0:
        bundle_path = out_dir / args.bundle_name
        with tempfile.TemporaryDirectory(prefix="mhgu-bundle-") as tmp:
            stage = Path(tmp)
            names: list[str] = []
            for item in artifacts:
                shutil.copytree(item.release_dir, stage / item.release_name, ignore=copy_ignore)
                names.append(item.release_name)
            seven_zip_pack(bundle_path, stage, sorted(names))
        bundle_sha = sha256_file(bundle_path)
        print(
            f"\npacked bundle -> {bundle_path.name} "
            f"({format_size(bundle_path.stat().st_size)}, sha256={bundle_sha[:12]})"
        )

    # Write SHA256SUMS.txt covering every .7z archive in out_dir
    checksum_lines: list[str] = []
    for archive in sorted(out_dir.glob("*.7z"), key=lambda p: p.name):
        checksum_lines.append(f"{sha256_file(archive)}  {archive.name}")
    checksums_path = out_dir / "SHA256SUMS.txt"
    checksums_path.write_bytes(("\n".join(checksum_lines) + "\n").encode("utf-8"))
    print(f"wrote checksums -> {checksums_path} ({len(checksum_lines)} entries)")

    if args.notes_file is not None:
        notes_path = args.notes_file if args.notes_file.is_absolute() else (ROOT / args.notes_file)
        write_release_notes(notes_path, artifacts, bundle_path, bundle_sha)

    print(f"\nDone: built & packed {len(artifacts)} mod(s) into {out_dir}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
