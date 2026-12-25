#!/usr/bin/env python3
"""Check the unified move table against a live emulator log.

Turn on *Diagnostic log* in the Forge menu, hit a monster, quit, then run this over the emulator log
(yuzu: `user/log/yuzu_log.txt`, suyu: `user/log/*_suyu_log.txt`).  For every distinct hit snapshot it
prints the plugin's key and the name from `data/move_names.tsv` (signature move or plain attack),
plus the matching HDP record when the extracted game data is available.

If a hit prints no name, the key is not in the table: the record is either unlabelled in the
community template or belongs to a table the templates do not cover (`com`, `airou_com`).
`scripts/dmgtext_align.py` then shows which record the object came from.

The plugin also prints a `[dmgtext] move key=... index=...` line for every hit.  This script
recomputes the key from the following byte dump, so both values can be compared by eye.

Usage:
    python scripts/dmgtext_actions_log.py path/to/yuzu_log.txt [--all]
"""
from __future__ import annotations

import argparse
import collections
import importlib.util
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'scripts'))
import dmgtext_move_key as move_key  # noqa: E402  (shared log parsing)


def load_actions():
    spec = importlib.util.spec_from_file_location('dmgtext_actions', ROOT / 'scripts/dmgtext_actions.py')
    module = importlib.util.module_from_spec(spec)
    sys.modules['dmgtext_actions'] = module
    spec.loader.exec_module(module)
    return module


actions = load_actions()

# The plugin's hash slots as they sit in a live attack object.
LIVE_SLOTS = ((0x6C, 1), (0x57, 1), (0x9C, 2), (0xA6, 2), (0xA8, 2), (0x40, 2), (0x52, 2),
              (0x94, 4), (0x98, 4))


def live_key(obj: bytes) -> int:
    return actions.fnv1a64(b''.join(obj[offset:offset + size] for offset, size in LIVE_SLOTS))


def motion_value(obj: bytes) -> int:
    # 仅用于日志展示; 单表按 FNV 键查询, 不再用动作值区分记录。
    return int.from_bytes(obj[0x9C:0x9E], 'little', signed=True)


def load_names() -> tuple[dict[int, tuple[str, str]], dict[int, tuple[str, str]]]:
    signature: dict[int, tuple[str, str]] = {}
    plain: dict[int, tuple[str, str]] = {}
    for entry in actions.load_move_table():
        target = plain if entry['plain'] else signature
        target[entry['key']] = (entry['zh'], entry['en'])
    return signature, plain


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('log', type=Path)
    parser.add_argument('--all', action='store_true', help='print every hit, not only new snapshots')
    args = parser.parse_args()

    signature, plain = load_names()
    rows = actions.usable_rows(actions.build()) if actions.HDP_DIR.is_dir() else []
    labels = actions.load_labels() if rows else {}
    records: dict[int, list[dict]] = collections.defaultdict(list)
    for row in rows:
        records[row['key']].append(row)

    seen: set[bytes] = set()
    hits = 0
    for header, obj in move_key.parse_hits(args.log.read_text(encoding='utf-8', errors='replace')):
        hits += 1
        if not args.all and obj in seen:
            continue
        seen.add(obj)
        key, mv = live_key(obj), motion_value(obj)
        print(f'--- dmg={header.group(1)} kind={header.group(3)} mv={mv} key={key:016X}')
        if key in plain:
            zh, en = plain[key]
            source = '普通攻击'
        elif key in signature:
            zh, en = signature[key]
            source = '签名招式'
        else:
            print('    统一表: 未命中(模板里没有这条记录的名字)')
            continue
        print(f'    统一表[{source}]: {en}' + (f' / {zh}' if zh else ''))
        if key in records:
            labels_for_weapon = labels.get(records[key][0]['weapon'], [])
            def record_label(row: dict) -> str:
                return (labels_for_weapon[row['index']].strip()
                        if row['index'] < len(labels_for_weapon) else '?')
            where = ', '.join(f"{row['weapon']}#{row['index']} {record_label(row)!r}"
                              for row in records[key][:4])
            print(f'    HDP 记录: {where}')

    print(f'\n共 {hits} 次命中, {len(seen)} 条唯一快照')


if __name__ == '__main__':
    main()
