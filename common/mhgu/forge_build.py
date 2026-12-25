"""MHGU Forge-RS 插件公共构建与 ELF -> NRO 打包工具链。

所有 `mods/*/plugin/` 共用仓库根 `.cargo/config.toml`、`rust-toolchain.toml`、
`common/forge/` 以及仓库根共享 Cargo 产物目录 `target/`(`build.target-dir = "target"`),
不再在每个插件下各自生成 `plugin/target/`。

上游 `cargo-mhgu-forge`(`cargo forge build`) 把 ELF 查找路径写死为
`<plugin>/target/armv7a-none-eabi/<profile>/`, 无法配合共享 `target-dir` 使用。
本模块按同一份 ELF -> NRO 算法直接承接编译与打包, 产物与 `cargo-mhgu-forge 2.0.0` 逐字节一致,
也不再要求额外安装 `cargo-mhgu-forge`。

命令行用法:
    python -m mhgu.forge_build mods/backroll/plugin
    python -m mhgu.forge_build mods/backroll/plugin --debug
    python -m mhgu.forge_build mods/backroll/plugin --out path/to/out.nro
"""
from __future__ import annotations

import argparse
import json
import os
import re
import struct
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path
from typing import Sequence

from mhgu.paths import FORGE_TARGET_DIR, FORGE_TARGET_NAME

# ELF / NRO 常量(与 cargo-mhgu-forge 2.0.0 src/nro.rs 保持一致)
PT_LOAD = 1
EM_ARM = 40
SHT_NOTE = 7
NT_GNU_BUILD_ID = 3

ELF_HEADER_SIZE = 52
PHDR_SIZE = 32
PAGE = 0x1000

# crt0 写入的前置 NroStart(MOD0 指针块)长 0x10, 其后紧跟 0x70 字节的 NRO0 头。
NRO_START_SIZE = 0x10
NRO_HEADER_SIZE = 0x70


class ForgeBuildError(RuntimeError):
    """Forge 插件编译或 ELF -> NRO 转换失败。"""


@dataclass(frozen=True)
class BuildResult:
    crate: str
    elf: Path
    nro: Path
    target_dir: Path


def read_crate_name(plugin_dir: Path) -> str:
    """从 `<plugin_dir>/Cargo.toml` 读取 `[package].name` 并把 `-` 转成 `_`。"""
    manifest = plugin_dir / "Cargo.toml"
    if not manifest.is_file():
        raise ForgeBuildError(f"找不到 Cargo.toml: {manifest}")
    text = manifest.read_text(encoding="utf-8")
    section = re.search(r"(?m)^\[package\]\s*$(.*?)(?:^\[|\Z)", text, re.S)
    body = section.group(1) if section else text
    match = re.search(r'(?m)^name\s*=\s*"([^"]+)"', body)
    if not match:
        raise ForgeBuildError(f"{manifest} 里没有 package.name")
    return match.group(1).replace("-", "_")


def resolve_target_dir(plugin_dir: Path) -> Path:
    """解析当前插件实际使用的 Cargo target 目录(与 `.cargo/config.toml` 和 `CARGO_TARGET_DIR` 一致)。"""
    env_dir = os.environ.get("CARGO_TARGET_DIR")
    if env_dir:
        p = Path(env_dir)
        return p if p.is_absolute() else (plugin_dir / p).resolve()
    proc = subprocess.run(
        ["cargo", "metadata", "--no-deps", "--format-version", "1"],
        cwd=plugin_dir,
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
    )
    if proc.returncode == 0:
        try:
            meta = json.loads(proc.stdout)
            target_dir = meta.get("target_directory")
            if target_dir:
                return Path(target_dir)
        except ValueError:
            pass
    return FORGE_TARGET_DIR


def _align_up(value: int, align: int = PAGE) -> int:
    aligned = (value + (align - 1)) & ~(align - 1)
    if aligned > 0xFFFF_FFFF:
        raise ForgeBuildError("alignment overflow")
    return aligned


def _u16(buf: bytes, off: int) -> int:
    if off < 0 or off + 2 > len(buf):
        raise ForgeBuildError("unexpected end of ELF while reading u16")
    return struct.unpack_from("<H", buf, off)[0]


def _u32(buf: bytes, off: int) -> int:
    if off < 0 or off + 4 > len(buf):
        raise ForgeBuildError("unexpected end of ELF while reading u32")
    return struct.unpack_from("<I", buf, off)[0]


def _read_build_id(elf: bytes) -> bytes:
    """从 SHT_NOTE 节读取 GNU build-id(不足 0x20 字节补 0, 缺失则全 0)。"""
    build_id = bytearray(0x20)
    e_shoff = _u32(elf, 32)
    e_shnum = _u16(elf, 48)
    e_shentsize = _u16(elf, 46) or 40

    for k in range(e_shnum):
        sh = e_shoff + k * e_shentsize
        if _u32(elf, sh + 4) != SHT_NOTE:
            continue
        note_off = _u32(elf, sh + 16)
        n_namesz = _u32(elf, note_off)
        n_descsz = _u32(elf, note_off + 4)
        n_type = _u32(elf, note_off + 8)

        name_off = note_off + 12
        desc_off = name_off + n_namesz
        if n_type == NT_GNU_BUILD_ID and n_namesz == 4 and elf[name_off:name_off + 4] == b"GNU\0":
            length = min(n_descsz, 0x20)
            if desc_off + length > len(elf):
                raise ForgeBuildError("invalid ELF: build-id note extends past end of file")
            build_id[:length] = elf[desc_off:desc_off + length]
    return bytes(build_id)


def elf_to_nro(elf: bytes) -> bytes:
    """把链接好的 32-bit ARM ELF 字节转换成 Switch NRO 字节(与 cargo-mhgu-forge 2.0.0 一致)。"""
    if len(elf) < ELF_HEADER_SIZE:
        raise ForgeBuildError("input is too small to be an ELF")
    if elf[0:4] != b"\x7fELF":
        raise ForgeBuildError("not an ELF file (bad magic)")
    if elf[4] != 1:
        raise ForgeBuildError("expected a 32-bit ELF (EI_CLASS != ELFCLASS32)")
    if elf[5] != 1:
        raise ForgeBuildError("expected a little-endian ELF (EI_DATA != ELFDATA2LSB)")
    e_machine = _u16(elf, 18)
    if e_machine != EM_ARM:
        raise ForgeBuildError(f"expected an ARM ELF (e_machine = {e_machine}, want {EM_ARM})")

    e_phoff = _u32(elf, 28)
    e_phnum = _u16(elf, 44)
    ph_end = e_phoff + e_phnum * PHDR_SIZE
    if ph_end > len(elf):
        raise ForgeBuildError("invalid ELF: program headers extend past end of file")

    loads: list[tuple[int, int, int, int]] = []
    for k in range(e_phnum):
        base = e_phoff + k * PHDR_SIZE
        if _u32(elf, base) == PT_LOAD:
            loads.append((
                _u32(elf, base + 4),   # p_offset
                _u32(elf, base + 8),   # p_vaddr
                _u32(elf, base + 16),  # p_filesz
                _u32(elf, base + 20),  # p_memsz
            ))
    if len(loads) < 3:
        raise ForgeBuildError(f"invalid ELF: expected at least 3 loadable segments, found {len(loads)}")

    seg_off = [0, 0, 0]
    seg_size = [0, 0, 0]
    total = 0
    for i in range(3):
        size = _align_up(loads[i][2], PAGE)
        seg_off[i] = loads[i][1]
        seg_size[i] = size
        total = _align_up(total + size, PAGE)

    _, _, data_filesz, data_memsz = loads[2]
    data_filesz_aligned = _align_up(data_filesz, PAGE)
    bss_size = _align_up(data_memsz - data_filesz_aligned, PAGE) if data_memsz > data_filesz_aligned else 0

    build_id = _read_build_id(elf)

    image = bytearray(total)
    for i in range(3):
        src, dst, n, _ = loads[i]
        if src + n > len(elf):
            raise ForgeBuildError("invalid ELF: segment data extends past end of file")
        if dst + n > len(image):
            raise ForgeBuildError("invalid ELF: segment does not fit within the NRO image (unexpected segment layout)")
        image[dst:dst + n] = elf[src:src + n]

    if NRO_START_SIZE + NRO_HEADER_SIZE > len(image):
        raise ForgeBuildError("NRO image is too small to hold its header")

    hdr = bytearray(NRO_HEADER_SIZE)
    hdr[0:4] = b"NRO0"
    struct.pack_into("<I", hdr, 0x08, total)
    for i in range(3):
        struct.pack_into("<II", hdr, 0x10 + i * 8, seg_off[i], seg_size[i])
    struct.pack_into("<I", hdr, 0x28, bss_size)
    hdr[0x30:0x50] = build_id

    image[NRO_START_SIZE:NRO_START_SIZE + NRO_HEADER_SIZE] = hdr
    return bytes(image)


def convert_elf_to_nro(elf_path: Path, nro_path: Path) -> Path:
    """读取 ELF 文件并写出转换后的 NRO 文件。"""
    elf_bytes = elf_path.read_bytes()
    nro_bytes = elf_to_nro(elf_bytes)
    nro_path.parent.mkdir(parents=True, exist_ok=True)
    nro_path.write_bytes(nro_bytes)
    return nro_path


def find_elf(target_dir: Path, crate: str, *, release: bool = True) -> Path | None:
    profile = "release" if release else "debug"
    out_dir = target_dir / FORGE_TARGET_NAME / profile
    for name in (f"lib{crate}.so", f"lib{crate}"):
        candidate = out_dir / name
        if candidate.is_file():
            return candidate
    return None


def build_plugin(
    plugin_dir: Path,
    *,
    release: bool = True,
    out_nro: Path | None = None,
    extra_args: Sequence[str] = (),
) -> BuildResult:
    """使用共享 Cargo 工具链编译 Forge 插件并把产物 ELF 转成 NRO。"""
    plugin_dir = Path(plugin_dir).resolve()
    crate = read_crate_name(plugin_dir)

    cmd = ["cargo", "build"]
    if release:
        cmd.append("--release")
    cmd.extend(extra_args)

    proc = subprocess.run(cmd, cwd=plugin_dir)
    if proc.returncode != 0:
        raise ForgeBuildError(f"cargo build failed ({proc.returncode}) in {plugin_dir}")

    target_dir = resolve_target_dir(plugin_dir)
    elf_path = find_elf(target_dir, crate, release=release)
    if elf_path is None:
        profile = "release" if release else "debug"
        expected = target_dir / FORGE_TARGET_NAME / profile / f"lib{crate}.so"
        raise ForgeBuildError(f"could not find built ELF: {expected}")

    nro_path = Path(out_nro).resolve() if out_nro is not None else (plugin_dir / f"{crate}.nro")
    convert_elf_to_nro(elf_path, nro_path)
    print(f"Built ELF: {elf_path}")
    print(f"Output NRO: {nro_path}")
    return BuildResult(crate=crate, elf=elf_path, nro=nro_path, target_dir=target_dir)


def main(argv: Sequence[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("plugin_dir", type=Path, help="插件 crate 目录(含 Cargo.toml), 如 mods/backroll/plugin")
    parser.add_argument("--debug", action="store_true", help="使用 debug profile 构建(默认 release)")
    parser.add_argument("--out", type=Path, default=None, help="NRO 输出路径(默认 <plugin_dir>/<crate>.nro)")
    args = parser.parse_args(argv)
    try:
        build_plugin(args.plugin_dir, release=not args.debug, out_nro=args.out)
    except ForgeBuildError as err:
        raise SystemExit(str(err)) from err
    return 0


if __name__ == "__main__":
    sys.exit(main())
