#!/usr/bin/env python3
"""Find which shipped HDP record a logged hit came from, and where its fields landed.

The earlier field-probe version could not answer this: zero-valued fields match everywhere, and the
object does not follow the layout the disassembly suggested.  This version takes the opposite
direction -- it scores every record of a weapon table by how many of its *non-zero* values appear
somewhere in the logged attack object, then prints the record-offset to object-offset pairs for the
best record.  Those pairs are the real mapping, and the ones that hold across hits are the fields a
fingerprint may use (they are copied verbatim from the file; anything else is computed at run time).

Usage:
    python scripts/dmgtext_align.py path/to/yuzu_log.txt [--weapon we07] [--top 3]
"""
from __future__ import annotations

import argparse
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'scripts'))
import dmgtext_move_key as move_key  # noqa: E402


def load_actions():
    import importlib.util

    spec = importlib.util.spec_from_file_location('dmgtext_actions', ROOT / 'scripts/dmgtext_actions.py')
    module = importlib.util.module_from_spec(spec)
    sys.modules['dmgtext_actions'] = module
    spec.loader.exec_module(module)
    return module


actions = load_actions()
OBJECT_SIZE = 0xB8
RECORD_SIZE = 56


def record_fields(record: bytes) -> list[tuple[int, int, bytes]]:
    """Every non-zero byte / halfword / word of a record, plus its i16-as-f32 forms."""
    fields: list[tuple[int, int, bytes]] = []
    for offset in range(RECORD_SIZE):
        for size in (1, 2, 4):
            if offset + size > RECORD_SIZE:
                continue
            blob = record[offset:offset + size]
            if any(blob):
                fields.append((offset, size, blob))
    for offset in range(0, RECORD_SIZE - 1, 2):
        value = struct.unpack_from('<h', record, offset)[0]
        if value:
            fields.append((offset, 4, struct.pack('<f', float(value))))
    return fields


def find_all(obj: bytes, blob: bytes) -> list[int]:
    return [offset for offset in range(OBJECT_SIZE - len(blob) + 1) if obj[offset:offset + len(blob)] == blob]


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('log', type=Path)
    parser.add_argument('--weapon', default='we07')
    parser.add_argument('--top', type=int, default=2)
    args = parser.parse_args()

    data = (actions.HDP_DIR / f'pl_{args.weapon}_hitdata.rHitDataPlayer').read_bytes()
    _magic, _version, count, _skip = struct.unpack_from('<4sIII', data, 0)
    records = [data[16 + RECORD_SIZE * i:16 + RECORD_SIZE * (i + 1)] for i in range(count)]
    labels = actions.load_labels().get(args.weapon, [])
    fields = [record_fields(record) for record in records]

    for header, obj in move_key.parse_hits(args.log.read_text(encoding='utf-8', errors='replace')):
        mv = struct.unpack_from('<h', obj, 0x38)[0]
        scored = []
        for index, record in enumerate(records):
            if struct.unpack_from('<h', record, 4)[0] != mv:
                continue
            hits = 0
            pairs = []
            for offset, size, blob in fields[index]:
                where = find_all(obj, blob)
                if where:
                    hits += 1
                    pairs.append((offset, size, where[0]))
            scored.append((hits, index, pairs))
        scored.sort(key=lambda item: -item[0])
        print(f'--- dmg={header.group(1)} mv={mv}  (记录按命中字段数排序)')
        for hits, index, pairs in scored[:args.top]:
            total = len(fields[index])
            label = labels[index] if index < len(labels) else '?'
            print(f'  #{index:3d} {label.strip()!r}: {hits}/{total} 个字段出现在对象里')
            for offset, size, where in pairs:
                blob = records[index][offset:offset + size]
                text = f'{int.from_bytes(blob, "little")}' if size <= 2 else f'{struct.unpack("<f", blob)[0]:.6g}f'
                print(f'      记录 0x{offset:02X} (+{size}) = {text:>12}  ->  obj+0x{where:02X}')


if __name__ == '__main__':
    main()
