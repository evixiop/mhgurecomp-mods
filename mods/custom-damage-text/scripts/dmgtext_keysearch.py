#!/usr/bin/env python3
"""Try to reproduce the plugin's move keys from the game's own hit-data records.

The plugin's table (830 keys: 362 signature + 468 plain, FNV-1a 64 over 20 attack-object
bytes) names both signature moves and labeled plain attacks.  This script tests whether
those keys could be reproduced from the shipped `pl_weXX_hitdata` records by brute force:
for each record of one weapon it tries every combination of plausible record fields for the
hash slots that `attack_init` (main+0x168BFC) does *not* copy out of the record, and looks
for a hit in the known key set.

Result (2026-11-03, all 14 weapons' records): **no combination reproduces any of the 362 keys**,
so the run-time hit record is not the shipped 56-byte record (`pl_get_hitdata` walks 32-byte
entries, and the fields the hash needs are filled in later at run time).  That is why
`dmgtext_actions.py` names plain attacks by record fingerprint instead.  Kept for the record and
for re-testing after new reverse-engineering findings.

Usage:
    python scripts/dmgtext_keysearch.py [weapon]     # default we07 (long sword)
"""
from __future__ import annotations

import itertools
import os
import re
import struct
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
GAME_ROOT = Path(os.environ.get('MHGU_EXTRACTED', ROOT.parents[1] / 'extracted' / 'mhgu_1.4.0'))
HDP_DIR = GAME_ROOT / 'resources/assets/player/hit'
MOVES_RS = ROOT / 'plugin/src/moves.rs'

# Hash slot order: (object offset, size).  Slots 0x40, 0x52 and 0x6C come straight out of the
# record; the rest are constants at init time and are the unknowns this script searches.
SLOTS = ((0x6C, 1), (0x57, 1), (0x9C, 2), (0xA6, 2), (0xA8, 2), (0x40, 2), (0x52, 2), (0x94, 4), (0x98, 4))


def fnv1a64(payload: bytes) -> int:
    value = 0xCBF29CE484222325
    for byte in payload:
        value = ((value ^ byte) * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
    return value


def load_keys() -> dict[int, tuple[str, str]]:
    text = MOVES_RS.read_text(encoding='utf-8')
    rows = re.findall(r'Move \{ key_lo: 0x([0-9A-Fa-f]{8}), key_hi: 0x([0-9A-Fa-f]{8}), '
                      r'plain: (?:true|false), zh: "([^"]*)", en: "([^"]*)" \}', text)
    return {((int(hi, 16) << 32) | int(lo, 16)): (zh, en) for lo, hi, zh, en in rows}


def load_records(weapon: str) -> list[bytes]:
    data = (HDP_DIR / f'pl_{weapon}_hitdata.rHitDataPlayer').read_bytes()
    _magic, _version, count, _skip = struct.unpack_from('<4sIII', data, 0)
    return [data[16 + 56 * i:16 + 56 * (i + 1)] for i in range(count)]


def field(record: bytes, offset: int, size: int) -> bytes:
    return record[offset:offset + size]


# Candidate sources for each unknown slot: (label, record offset, size).  "zero"/"one" are the
# constants attack_init writes, kept as a control.
CANDIDATES = {
    0x57: [('zero', None, 1), ('b07', 0x07, 1), ('b09', 0x09, 1), ('b0D', 0x0D, 1), ('b0F', 0x0F, 1),
           ('b21', 0x21, 1), ('b25', 0x25, 1), ('b1D', 0x1D, 1)],
    0x9C: [('zero', None, 2), ('h1A', 0x1A, 2), ('h26', 0x26, 2), ('h30', 0x30, 2), ('h32', 0x32, 2),
           ('h34', 0x34, 2), ('h36', 0x36, 2), ('h0C', 0x0C, 2), ('h08', 0x08, 2)],
    0xA6: [('zero', None, 2), ('h1A', 0x1A, 2), ('h26', 0x26, 2), ('h30', 0x30, 2), ('h32', 0x32, 2),
           ('h34', 0x34, 2), ('h36', 0x36, 2), ('h0C', 0x0C, 2)],
    0xA8: [('zero', None, 2), ('h1A', 0x1A, 2), ('h26', 0x26, 2), ('h30', 0x30, 2), ('h32', 0x32, 2),
           ('h34', 0x34, 2), ('h36', 0x36, 2), ('h0C', 0x0C, 2)],
    0x94: [('one', None, 4), ('f28', 0x28, 4), ('f2C', 0x2C, 4), ('w10', 0x10, 4), ('w14', 0x14, 4),
           ('zero', None, 4)],
    0x98: [('one', None, 4), ('f28', 0x28, 4), ('f2C', 0x2C, 4), ('w10', 0x10, 4), ('w14', 0x14, 4),
           ('zero', None, 4)],
}
CONSTANTS = {'zero': b'\x00', 'one': b'\x00\x00\x80\x3f'}
UNKNOWN_SLOTS = (0x57, 0x9C, 0xA6, 0xA8, 0x94, 0x98)


def value_of(record: bytes, label: str, offset: int | None, size: int) -> bytes:
    if offset is None:
        return CONSTANTS[label] * (size // len(CONSTANTS[label]) or 1)
    return field(record, offset, size)


def search(weapon: str, keys: dict[int, tuple[str, str]], max_hits: int = 40) -> None:
    records = load_records(weapon)
    combos = list(itertools.product(*[CANDIDATES[slot] for slot in UNKNOWN_SLOTS]))
    print(f'{weapon}: {len(records)} records x {len(combos)} combinations = '
          f'{len(records) * len(combos)} hashes')
    started, hits = time.time(), []
    for index, record in enumerate(records):
        head = bytes([0 if record[0x1E] == 1 else record[0x1E]])
        middle = field(record, 0x0C, 2) + field(record, 0x1A, 2)
        for combo in combos:
            payload = head + b''.join(value_of(record, *candidate) for candidate in combo[:4]) \
                + middle + b''.join(value_of(record, *candidate) for candidate in combo[4:])
            key = fnv1a64(payload)
            if key in keys:
                hits.append((index, [candidate[0] for candidate in combo], keys[key]))
        if hits and len(hits) >= max_hits:
            break
    print(f'done in {time.time() - started:.1f}s, hits {len(hits)}')
    for index, labels, (zh, en) in hits:
        print(f'  record {index:3d}  {",".join(labels)}  -> {en} | {zh}')


if __name__ == '__main__':
    search(sys.argv[1] if len(sys.argv) > 1 else 'we07', load_keys())
