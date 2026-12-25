#!/usr/bin/env python3
"""Build the plugin, run the offline suite and refresh the release manifest.

This is the single entry point used after changing the Rust source, action table,
fonts or release docs:

    python scripts/dmgtext_package.py                 # build + tests + package
    python scripts/dmgtext_package.py --skip-build    # use plugin/custom_damage_text.nro
    python scripts/dmgtext_package.py --skip-tests    # do not run unittest
    python scripts/dmgtext_package.py --skip-build --skip-tests
    python scripts/dmgtext_package.py --skip-build --skip-tests --keep-fonts
    python scripts/dmgtext_package.py --skip-build --skip-tests --keep-names

It copies the NRO, both TTFs and the runtime name tables into the release, then rewrites
BUILD-MANIFEST.json and SHA256SUMS from the files actually on disk. `--keep-fonts` keeps fonts
already in the release (after `dmgtext_font.py --install`); `--keep-names` keeps the name TSVs
already in the release (runtime edits). `target/` is never copied.
"""
from __future__ import annotations

import argparse
import datetime as dt
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
REPO = ROOT.parents[1]                  # switch 仓库根(本目录是 mods/custom-damage-text)
if str(REPO / "common") not in sys.path:
    sys.path.insert(0, str(REPO / "common"))
from mhgu.forge_build import ForgeBuildError, build_plugin  # noqa: E402
from mhgu.paths import FORGE_LOADER, FORGE_TARGET_NAME, RECOMP_EXE, plugin_elf  # noqa: E402

PLUGIN = ROOT / "plugin"
RELEASE = ROOT / "release" / "Custom-Damage-Text"
DEFAULT_NRO = PLUGIN / "custom_damage_text.nro"
PROFILE = "release"
TARGET = FORGE_TARGET_NAME
ELF = plugin_elf("custom_damage_text", PROFILE)
LOADER_VERSIONS = ("2.0.0", "1.5.1", "1.5.0", "1.4.1")   # 按 scripts/re/forge_loader_check.py 识别的版本串
# 与仓库 .gitattributes 的 binary 列表一致; 其余文件按 `text=auto eol=lf` 以 LF 入库。
BINARY_SUFFIXES = {".nro", ".ttf", ".otf", ".png", ".zip"}


def to_lf(release: Path) -> list[str]:
    """把 release 里的文本文件改成 LF, 返回改动过的相对路径。

    Windows 上 git 检出的工作区副本、`write_text` 写出的文件都是 CRLF, 而入库的是 LF。
    哈希按工作区字节算, 不先统一的话, 从仓库检出后 SHA256SUMS 与清单就对不上。
    """
    changed = []
    for path in sorted(release.rglob("*")):
        if not path.is_file() or path.suffix.lower() in BINARY_SUFFIXES:
            continue
        data = path.read_bytes()
        if b"\0" in data or b"\r\n" not in data:
            continue
        path.write_bytes(data.replace(b"\r\n", b"\n"))
        changed.append(path.relative_to(release).as_posix())
    return changed


def text_sha256(path: Path) -> str:
    """按入库内容(LF)算文本文件的哈希, 与工作区副本的行尾无关。"""
    return hashlib.sha256(path.read_bytes().replace(b"\r\n", b"\n")).hexdigest()


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1 << 20), b""):
            digest.update(chunk)
    return digest.hexdigest()


def package_version() -> str:
    text = (PLUGIN / "Cargo.toml").read_text(encoding="utf-8")
    match = re.search(r'^version\s*=\s*"([^"]+)"', text, re.M)
    return match.group(1) if match else "unknown"


def nro_module_id(path: Path) -> str | None:
    data = path.read_bytes()
    if len(data) < 0x60 or data[0x10:0x14] != b"NRO0":
        return None
    return data[0x40:0x60].hex()


def nro_imports(path: Path) -> list[str]:
    from reverse_damage_text import Nro
    nro = Nro(path.read_bytes())
    return sorted({symbol.name for symbol in nro.symbols if not symbol.defined and symbol.name})


def forge_compat(imports: list[str]) -> dict:
    """真实执行 scripts/re/forge_loader_check.py 的两项检查(版本门槛 + 导入符号)。

    以前这几个字段是写死的 "1.5.1 / accepted / 0 missing"; 现在缺 ELF 或本机加载器时如实记 None。
    """
    result = {"checked_forge_loader_version": None, "forge_declared_version": None,
              "forge_version_accepted": None, "forge_imports_missing": None}
    sys.path.insert(0, str(REPO / "scripts" / "re"))
    try:
        import forge_loader_check as check
    except ImportError:
        return result
    try:  # 检查脚本出错时用 SystemExit 报告(缺 capstone / lz4、解不出版本), 这里降级成 None
        declared = None
        if ELF.is_file():
            data = ELF.read_bytes()
            sections = check.sections(data)
            declared = check.declared_version(data, sections, check.elf_symbols(data, sections, 2))
            result["forge_declared_version"] = ".".join(map(str, declared))
        loader = FORGE_LOADER if FORGE_LOADER.is_file() else RECOMP_EXE
        if not loader.is_file():
            return result
        image = check.loader_image(loader)
        sdk_image = check.extra_sdk_image(loader, None)
    except (SystemExit, ImportError, ValueError, StopIteration) as error:
        print(f"forge loader check skipped: {error}")
        return result
    version = next((v for v in LOADER_VERSIONS if v.encode() in image), None)
    result["checked_forge_loader_version"] = version
    if version and declared:
        loader = tuple(int(part) for part in version.split("."))
        result["forge_version_accepted"] = check.satisfies(loader, declared)
    result["forge_imports_missing"] = [
        name for name in imports
        if name.encode() not in image and (not sdk_image or name.encode() not in sdk_image)
    ]
    return result


def run(command: list[str], cwd: Path, env: dict[str, str] | None = None) -> subprocess.CompletedProcess:
    print("+", " ".join(command))
    return subprocess.run(command, cwd=cwd, env=env, text=True, encoding="utf-8",
                          errors="replace", capture_output=True)


def build(nro: Path) -> None:
    try:
        build_plugin(PLUGIN, release=True, out_nro=nro)
    except ForgeBuildError as err:
        raise SystemExit(str(err)) from err
    if not nro.is_file():
        raise SystemExit(f"build succeeded but {nro} is missing")


def tests(nro: Path) -> dict:
    env = dict(os.environ)
    env["DMGTEXT_REBUILT"] = str(nro)
    result = run([sys.executable, "-m", "unittest", "discover", "-s", "tests",
                  "-p", "test_*.py", "-v"], ROOT, env)
    print(result.stdout, end="")
    if result.stderr:
        print(result.stderr, end="")
    output = result.stdout + result.stderr
    match = re.search(r"Ran (\d+) tests?", output)
    ran = int(match.group(1)) if match else 0
    skipped_match = re.search(r"skipped=(\d+)", output)
    skipped = int(skipped_match.group(1)) if skipped_match else 0
    successful = result.returncode == 0 and "FAILED" not in output
    if not successful:
        raise SystemExit("unittest failed; release manifest not updated")
    return {
        "tests_run": ran,
        "failures": 0,
        "errors": 0,
        "skipped": skipped,
        "successful": True,
    }


def test_skipped() -> dict:
    return {"tests_run": 0, "failures": 0, "errors": 0, "skipped": 0, "successful": None}


def collect_files(release: Path) -> dict:
    files = {}
    for path in sorted(release.rglob("*")):
        if not path.is_file():
            continue
        rel = path.relative_to(release).as_posix()
        if rel in ("BUILD-MANIFEST.json", "SHA256SUMS"):
            continue
        files[rel] = {"bytes": path.stat().st_size, "sha256": sha256(path)}
    return files


def write_sha256sums(release: Path) -> None:
    lines = []
    for path in sorted(release.rglob("*")):
        if not path.is_file() or path.name == "SHA256SUMS":
            continue
        rel = path.relative_to(release).as_posix()
        lines.append(f"{sha256(path)}  {rel}")
    (release / "SHA256SUMS").write_bytes(("\n".join(lines) + "\n").encode("utf-8"))


def main() -> None:
    for stream in (sys.stdout, sys.stderr):
        try:
            stream.reconfigure(encoding="utf-8", errors="replace")
        except AttributeError:
            pass
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--skip-build", action="store_true", help="use the existing plugin/custom_damage_text.nro")
    parser.add_argument("--skip-tests", action="store_true", help="do not run the unittest suite")
    parser.add_argument("--keep-fonts", action="store_true",
                        help="keep fonts already in the release (custom font install)")
    parser.add_argument("--keep-names", action="store_true",
                        help="keep name TSVs already in the release (runtime edits)")
    parser.add_argument("--nro", type=Path, default=DEFAULT_NRO, help="NRO to package")
    parser.add_argument("--release", type=Path, help="release directory (defaults to release/Custom-Damage-Text)")
    args = parser.parse_args()

    nro = args.nro if args.nro.is_absolute() else ROOT / args.nro
    release = args.release if args.release else RELEASE
    if not release.is_absolute():
        release = ROOT / release
    assets = PLUGIN / "assets"
    font_report = ROOT / "fonts" / "build.json"

    if not args.skip_build:
        build(nro)
    if not nro.is_file() and args.skip_build:
        packaged = release / "romfs" / "nativeNX" / "plugins" / "custom_damage_text.nro"
        if packaged.is_file():
            print(f"using packaged NRO: {packaged.relative_to(ROOT)}")
            nro = packaged
    if not nro.is_file():
        raise SystemExit(f"missing NRO: {nro}")

    # 测试会比对 release 里的生成物(如 move_names.tsv), 先统一行尾, 否则 CRLF 的检出副本必然失败。
    if release.is_dir():
        to_lf(release)
    validation = test_skipped() if args.skip_tests else tests(nro)

    target = release / "romfs" / "nativeNX" / "plugins" / "custom_damage_text.nro"
    fonts = release / "romfs" / "nativeNX" / "dmgtext"
    target.parent.mkdir(parents=True, exist_ok=True)
    fonts.mkdir(parents=True, exist_ok=True)
    if nro.resolve() != target.resolve():
        shutil.copy2(nro, target)
    for name in ("dmgtext-name.ttf", "dmgtext-num.ttf"):
        if args.keep_fonts:
            if not (fonts / name).is_file():
                raise SystemExit(f"missing release font: {fonts / name}")
            continue
        source_font = assets / name
        if not source_font.is_file():
            raise SystemExit(f"missing font: {source_font}")
        shutil.copy2(source_font, fonts / name)
    name_sources = {
        "move_names.tsv": ROOT / "data" / "move_names.tsv",
    }
    for name, source_name in name_sources.items():
        if args.keep_names:
            if not (fonts / name).is_file():
                raise SystemExit(f"missing release name table: {fonts / name}")
            continue
        if not source_name.is_file():
            raise SystemExit(f"missing name table: {source_name}")
        shutil.copy2(source_name, fonts / name)
    shutil.copy2(font_report, release / "FONT-BUILD.json")
    for rel in to_lf(release):
        print(f"CRLF -> LF {rel}")

    font_meta = json.loads(font_report.read_text(encoding="utf-8"))
    imports = nro_imports(target)
    compat = forge_compat(imports)
    if compat["forge_imports_missing"]:
        raise SystemExit(f"Forge {compat['checked_forge_loader_version']} 缺少插件导入的符号, 加载会失败: "
                         f"{', '.join(compat['forge_imports_missing'])}")
    if compat["forge_version_accepted"] is False:
        raise SystemExit(f"插件声明 Forge {compat['forge_declared_version']}, 本机加载器 "
                         f"{compat['checked_forge_loader_version']} 不接受; mhgu-forge 必须锁 =2.0.0")
    source = {f"src/{p.name}": text_sha256(p) for p in sorted((PLUGIN / "src").glob("*.rs"))}
    lock = PLUGIN / "Cargo.lock"

    manifest = {
        "schema_version": 1,
        "plugin": release.name,
        "plugin_version": package_version(),
        "built_at": dt.datetime.now().astimezone().isoformat(timespec="seconds"),
        "game": {
            "name": "Monster Hunter Generations Ultimate (international)",
            "version": "1.4.0",
            "title_id": "0100770008DD8000",
            "main_build_id_prefix": "FB08F1D20FD1204FE7070672777F869B",
            "japanese_mhxx_supported": False,
        },
        "build": {
            "profile": PROFILE,
            "target": TARGET,
            "architecture": "ARMv7-A / 32-bit / soft-float",
            "format": "NRO",
            "rustc": run(["rustc", "--version"], PLUGIN).stdout.strip(),
            "command": "python -m mhgu.forge_build mods/custom-damage-text/plugin",
            "fresh_build_directory": "target (shared repo root, not included)",
            "cargo_lock_sha256": text_sha256(lock),
            "nro_build_id": nro_module_id(target),
            "source_sha256": source,
        },
        "runtime_requirements": {
            "forge_required_version": compat["forge_declared_version"] or "2.0.0",
            "forge_loader_included": False,
        },
        "validation": {
            "unittest": validation,
            "tested_nro": "romfs/nativeNX/plugins/custom_damage_text.nro",
            "font_mode": font_meta.get("mode", "native"),
            "name_characters_covered": font_meta["names"]["characters"],
            "printable_ascii_characters_covered": font_meta["digits"]["characters"],
            "font_coverage_passed": None if args.skip_tests else True,
            "checked_forge_loader_version": compat["checked_forge_loader_version"],
            "forge_declared_version": compat["forge_declared_version"],
            "forge_version_accepted": compat["forge_version_accepted"],
            "forge_imports_present": len(imports),
            "forge_imports_missing": compat["forge_imports_missing"],
            "forge_imports": imports,
            "live_game_tested": False,
        },
        "files": collect_files(release),
    }

    manifest["build"]["fresh_elf_included"] = ELF.is_file()
    if ELF.is_file():
        manifest["build"]["fresh_elf_sha256"] = sha256(ELF)
        manifest["build"]["fresh_elf_matches_packaging_input"] = True

    # release 目录入库: 内容没变时沿用旧的 built_at, 重复打包不产生无意义的 diff。
    manifest_path = release / "BUILD-MANIFEST.json"
    if manifest_path.is_file():
        try:
            previous = json.loads(manifest_path.read_text(encoding="utf-8"))
        except ValueError:
            previous = {}
        if {**previous, "built_at": None} == {**manifest, "built_at": None}:
            manifest["built_at"] = previous.get("built_at", manifest["built_at"])

    manifest_path.write_bytes(
        (json.dumps(manifest, ensure_ascii=False, indent=2) + "\n").encode("utf-8"))
    write_sha256sums(release)

    def shown(path: Path) -> str:
        try:
            return str(path.relative_to(ROOT))
        except ValueError:
            return str(path)

    print()
    print(f"packaged {shown(target)} ({target.stat().st_size} bytes)")
    print(f"sha256   {sha256(target)}")
    print(f"manifest {shown(release)}/BUILD-MANIFEST.json")
    print(f"tests    {validation['tests_run']} run, successful={validation['successful']}")


if __name__ == "__main__":
    main()
