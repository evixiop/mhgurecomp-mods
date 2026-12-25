#!/usr/bin/env python3
"""玩家指令表解析: `rPlBaseCmd`(单条指令)与 `rPlCmdTblList`(每武器 × 每风格的指令表)。

都是 MT Framework XFS 文件(见 docs/FINDINGS.md §5、§16):
  头: 'XFS\\0', u32@0x14 = 数据区偏移(相对 0x18)。
  数据流里每个对象: u16 (类号<<1 | 1), u16 对象序号, u32 size; 对象结束 = 起点 + 4 + size。
  每个字段: u32 计数 + 值; 资源引用 = u8 kind(非 0 时后跟 类型 cstr + 路径 cstr)。

用法(仓库根目录):
  python -m mhgu.plcmd base player/cmd/com/plcmd_com_0x0001_006e
  python -m mhgu.plcmd table w07 guild [表号|all|freq]
  python -m mhgu.plcmd evade      # 全部回避类 base cmd + 各武器表的覆盖
"""
from __future__ import annotations

import collections
import struct
import sys
from pathlib import Path

from mhgu.paths import ASSETS

CMD_DIR = ASSETS / "player" / "cmd"
BASE_FIELDS = (("quality", "<I", 4), ("act_st", "<H", 2), ("act_no", "<H", 2), ("act_param", "<H", 2),
               ("cmd_type", "<H", 2), ("p0", "<i", 4), ("p1", "<i", 4), ("p2", "<i", 4), ("p3", "<i", 4))
# 太刀 guild 出刀后的三条回避(表内顺序: 左 → 右 → 前/非后), 见 FINDINGS §16。
TRIO = ("plcmd_com_0x0001_013a", "plcmd_com_0x0001_014a", "plcmd_com_0x0001_006e")


class FormatError(ValueError):
    pass


def _check(condition: bool, what: str) -> None:
    if not condition:
        raise FormatError(what)


def read_base(path: Path) -> dict:
    """rPlBaseCmd 的 9 个字段(文件里的叫法: mQuality/act_st/act_no/act_param/cmd_type/cmd_param0..3)。"""
    data = path.read_bytes()
    _check(data[:4] == b"XFS\0", f"{path.name}: not XFS")
    off = struct.unpack_from("<I", data, 0x14)[0] + 0x18 + 8   # 跳过根对象头
    row = {}
    for name, fmt, size in BASE_FIELDS:
        _check(struct.unpack_from("<I", data, off)[0] == 1, f"{path.name}: field {name} count != 1")
        row[name] = struct.unpack_from(fmt, data, off + 4)[0]
        off += 4 + size
    return row


def base_by_ref(ref: str) -> dict:
    """表条目里的资源路径(`player\\cmd\\com\\plcmd_com_0x0001_006e`) → base cmd 字段。"""
    return read_base(ASSETS / (ref.replace("\\", "/") + ".rPlBaseCmd"))


class _Reader:
    def __init__(self, data: bytes, off: int):
        self.d, self.o = data, off

    def u8(self) -> int:
        value = self.d[self.o]
        self.o += 1
        return value

    def u32(self) -> int:
        value = struct.unpack_from("<I", self.d, self.o)[0]
        self.o += 4
        return value

    def f32(self) -> float:
        value = struct.unpack_from("<f", self.d, self.o)[0]
        self.o += 4
        return value

    def cstr(self) -> str:
        end = self.d.index(b"\0", self.o)
        text = self.d[self.o:end].decode("latin1")
        self.o = end + 1
        return text

    def header(self) -> tuple[int, int]:
        """(类号, 对象结束位置)。"""
        cls = struct.unpack_from("<H", self.d, self.o)[0]
        size = struct.unpack_from("<I", self.d, self.o + 4)[0]
        end = self.o + 4 + size
        self.o += 8
        return cls >> 1, end

    def one(self) -> None:
        _check(self.u32() == 1, f"field count != 1 @ {self.o - 4:#x}")


def parse_table(path: Path) -> list[list[tuple]]:
    """rPlCmdTblList → [表][条目] = (active, 资源路径, PreFrame, StartFrame, EndFrame)。"""
    data = path.read_bytes()
    _check(data[:4] == b"XFS\0", f"{path.name}: not XFS")
    r = _Reader(data, struct.unpack_from("<I", data, 0x14)[0] + 0x18)
    r.header()                    # root
    r.one(); r.u32()              # mQuality
    r.one()                       # TblList
    r.header()                    # array
    r.one(); r.u8()               # mAutoDelete
    tables = []
    for _ in range(r.u32()):      # mpArray
        cls, end = r.header()
        _check(cls == 2, f"{path.name}: expected cPlCmdTbl, class {cls}")
        r.one()                   # Command
        r.header()
        r.one(); r.u8()
        commands = []
        for _ in range(r.u32()):
            cls, cend = r.header()
            _check(cls == 3, f"{path.name}: expected cPlCmd, class {cls}")
            r.one(); active = r.u8()
            r.one(); kind = r.u8()
            ref = ""
            if kind:
                r.cstr()
                ref = r.cstr()
            r.one(); pre = r.f32()
            r.one(); start = r.f32()
            r.one(); stop = r.f32()
            _check(r.o == cend, f"{path.name}: cPlCmd ends at {r.o:#x}, header says {cend:#x}")
            commands.append((active, ref, pre, start, stop))
        _check(r.o == end, f"{path.name}: cPlCmdTbl ends at {r.o:#x}, header says {end:#x}")
        tables.append(commands)
    return tables


def table_path(weapon: str, style: str) -> Path:
    return CMD_DIR / weapon / f"plcmd_{weapon}_{style}.rPlCmdTblList"


def short(ref: str) -> str:
    return ref.split("\\")[-1]


def describe(row: dict) -> str:
    return (f"st={row['act_st']} no={row['act_no']:3d} par={row['act_param']:2d} type={row['cmd_type']:#06x} "
            f"p0={row['p0']:#x} p1={row['p1']:#x} p2={row['p2']:#x} p3={row['p3']:#x}")


def evade_survey() -> None:
    print("== 全部 act_st=1 且 act_no 为 6/13/14 的 rPlBaseCmd ==")
    groups = collections.defaultdict(list)
    for path in sorted(CMD_DIR.rglob("*.rPlBaseCmd")):
        row = read_base(path)
        if row["act_st"] == 1 and row["act_no"] in (6, 13, 14):
            groups[(row["act_no"], row["cmd_type"], row["p0"])].append(path.stem)
    for (no, ctype, p0), names in sorted(groups.items()):
        print(f"  no={no:2d} type={ctype:#06x} p0={p0:#04x}  x{len(names):3d}  {' '.join(names[:6])}"
              f"{' ...' if len(names) > 6 else ''}")

    print("\n== 各指令表里引用到的 act 6/13/14 回避(去重, 按表计数) ==")
    for path in sorted(CMD_DIR.rglob("*.rPlCmdTblList")):
        try:
            tables = parse_table(path)
        except (FormatError, struct.error, ValueError) as exc:
            print(f"  !! {path.name}: {exc}")
            continue
        counter = collections.Counter()
        for commands in tables:
            for ref in {c[1] for c in commands if c[1]}:
                try:
                    row = base_by_ref(ref)
                except (OSError, FormatError):
                    continue
                if row["act_st"] == 1 and row["act_no"] in (6, 13, 14):
                    counter[f"{short(ref)[-4:]}:p0={row['p0']:#x}"] += 1
        print(f"  {path.parent.name}/{path.stem:<30} tables={len(tables):3d} {dict(sorted(counter.items()))}")


def main(argv: list[str]) -> int:
    if len(argv) >= 2 and argv[0] == "base":
        print(describe(base_by_ref(argv[1])))
        return 0
    if len(argv) >= 3 and argv[0] == "table":
        tables = parse_table(table_path(argv[1], argv[2]))
        mode = argv[3] if len(argv) > 3 else "freq"
        print(f"{len(tables)} tables, {sum(map(len, tables))} commands")
        if mode == "freq":
            freq = collections.Counter(ref for commands in tables for ref in {c[1] for c in commands})
            for ref, count in freq.most_common(40):
                print(f"  {count:3d}/{len(tables)}  {short(ref):<26} {describe(base_by_ref(ref)) if ref else ''}")
            return 0
        for index, commands in enumerate(tables):
            if mode != "all" and index != int(mode):
                continue
            print(f"-- table {index} ({len(commands)} commands)")
            for active, ref, pre, start, stop in commands:
                print(f"   a={active} {short(ref):<26} pre={pre:5.1f} start={start:5.1f} end={stop:6.1f}  "
                      f"{describe(base_by_ref(ref)) if ref else ''}")
        return 0
    if argv[:1] == ["evade"]:
        evade_survey()
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
