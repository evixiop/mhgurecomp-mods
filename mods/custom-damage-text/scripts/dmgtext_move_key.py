#!/usr/bin/env python3
"""从 Custom Damage Text 的诊断日志算招式键, 用于给未命名的招式补表。

开启菜单里的 "Diagnostic log" 后, 每次命中都会输出:
  [dmgtext] dmg=123 local=1 kind=0 atk=... part=... val=... mode=... t=... hz=...
  [dmgtext] move key=0123456789ABCDEF index=123 en="Move Name" zh="招式名"
  [dmgtext]   +00: xxxxxxxx xxxxxxxx ...   (共 6 行, 命中对象前 0xB8 字节)
`move key` 行可以直接和 moves.rs / data/move_names.tsv 对照; 本脚本仍会从下面的字节
重新计算键, 两者一致才说明日志和表对得上。
本脚本解析这些块, 按插件的 FNV-1a 64 算法求键, 与 moves.rs 的表比对; 对未收录的键
输出可直接粘贴的 `Move { .. }` 行, 并指出应插在哪一行之后(表必须按键升序)。

用法:
  python dmgtext_move_key.py eden.log
  python dmgtext_move_key.py eden.log --moves path/to/moves.rs --all
"""
from __future__ import annotations

import argparse
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_MOVES = ROOT / 'plugin/src/moves.rs'
KEY_FIELDS = ((0x6C, 1), (0x57, 1), (0x9C, 2), (0xA6, 2), (0xA8, 2), (0x40, 2), (0x52, 2), (0x94, 4), (0x98, 4))
HEADER = re.compile(r'\[dmgtext\] dmg=(\d+) local=(\d) kind=(\d+) ')
LOG_KEY = re.compile(r'\[dmgtext\] move key=([0-9A-Fa-f]{16}) index=(\S+)')
DUMP = re.compile(r'\[dmgtext\]\s+\+([0-9a-f]{2}): ((?:[0-9a-f]{8} ?)+)')
MOVE = re.compile(r'Move \{ key_lo: 0x([0-9A-Fa-f]{8}), key_hi: 0x([0-9A-Fa-f]{8}), '
                  r'plain: (true|false), zh: "([^"]*)", en: "([^"]*)" \}')


def fnv1a64(raw: bytes) -> int:
    value = 0xCBF29CE484222325
    for offset, size in KEY_FIELDS:
        for byte in raw[offset:offset + size]:
            value = ((value ^ byte) * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
    return value


def parse_hits_with_key(text: str):
    """产出 (日志头, 0xB8 字节原始数据, 插件打印的 key 或 None)。"""
    header, words, logged = None, {}, None
    for line in text.splitlines():
        if match := HEADER.search(line):
            header, words, logged = match, {}, None
            continue
        if header and (match := LOG_KEY.search(line)):
            logged = int(match.group(1), 16)
            continue
        if header and (match := DUMP.search(line)):
            base = int(match.group(1), 16)
            for index, word in enumerate(match.group(2).split()):
                words[base + 4 * index] = int(word, 16)
            if len(words) == 46:
                raw = b''.join(words[offset].to_bytes(4, 'little') for offset in range(0, 0xB8, 4))
                yield header, raw, logged
                header, words, logged = None, {}, None


def parse_hits(text: str):
    """产出 (日志头, 0xB8 字节原始数据)。转储不完整的块会被跳过。"""
    for header, raw, _logged in parse_hits_with_key(text):
        yield header, raw


def load_table(path: Path) -> list[tuple[int, bool, str, str]]:
    table = [((int(hi, 16) << 32) | int(lo, 16), plain == 'true', zh, en)
             for lo, hi, plain, zh, en in MOVE.findall(path.read_text(encoding='utf-8'))]
    if not table:
        raise SystemExit(f'{path} 里没有找到 Move 表')
    return table


def fields(raw: bytes) -> str:
    return ' '.join(f'{offset:02X}={int.from_bytes(raw[offset:offset + size], "little"):#x}'
                    for offset, size in KEY_FIELDS)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('log', type=Path, help='含 [dmgtext] 诊断输出的模拟器日志')
    parser.add_argument('--moves', type=Path, default=DEFAULT_MOVES, help='moves.rs 路径')
    parser.add_argument('--all', action='store_true', help='同时列出已收录的命中')
    args = parser.parse_args()

    table = load_table(args.moves)
    known = {key: (zh, en) for key, _plain, zh, en in table}
    seen = set()
    for header, raw, logged in parse_hits_with_key(args.log.read_text(encoding='utf-8', errors='replace')):
        key = fnv1a64(raw)
        if logged is not None and logged != key:
            print(f'[警告] 日志 key={logged:016X} 与字节重算的 key={key:016X} 不一致')
        if key in seen:
            continue
        seen.add(key)
        dmg, kind = header.group(1), header.group(3)
        if key in known:
            if args.all:
                print(f'[已收录] dmg={dmg} key={key:016X} {known[key][1]} / {known[key][0]}')
            continue
        note = ('  (kind != 0: 只有开启 Name plain attacks 时才会显示普通攻击名; '
                '签名招式不会显示)') if kind != '0' else ''
        before = [entry for entry in table if entry[0] < key]
        anchor = f'插在 "{before[-1][3]}" (key {before[-1][0]:016X}) 之后' if before else '插在表首'
        print(f'[未收录] dmg={dmg} kind={kind}{note}\n  字段: {fields(raw)}\n  {anchor}:\n'
              f'    Move {{ key_lo: 0x{key & 0xFFFFFFFF:08X}, key_hi: 0x{key >> 32:08X}, '
              f'plain: true, zh: "TODO", en: "TODO" }},')
    if not seen:
        print('日志里没有找到完整的 [dmgtext] 命中转储(需开启 Diagnostic log)')


if __name__ == '__main__':
    main()
