#!/usr/bin/env python3
"""Audit the action table: which moves the game's lookup key cannot tell apart.

The plugin names a move from one FNV-1a 64 key over nine attack-object fields, then picks between
records that share that key by motion value.  Where several *different* moves share a key, only one
name can be shown -- that is a property of the game's own key, and the shipped table has the same
limit.  This tool reports those cases per weapon:

    python scripts/dmgtext_audit.py                      # collision report, all weapons
    python scripts/dmgtext_audit.py --weapon we07
    python scripts/dmgtext_audit.py --log <emulator log> # also hunt for a second discriminator

With a log it additionally tries to find an object field that separates the records inside a
colliding group, using the same search that recovered the key mapping: for every field the group's
records differ in, look for that value anywhere in the logged attack object and keep the offset that
shows up consistently.
"""
from __future__ import annotations

import argparse
import collections
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'scripts'))
import dmgtext_actions as actions  # noqa: E402
import dmgtext_move_key as move_key  # noqa: E402

OUT = ROOT / 'data/action_collisions.tsv'
OBJECT_SIZE = 0xB8
RECORD_SIZE = 56
# Object offsets the plugin's key already uses.
KEY_OBJECT_OFFSETS = {0x6C, 0x57, 0x9C, 0xA6, 0xA8, 0x40, 0x52, 0x94, 0x98}


def record_bytes() -> dict[tuple[str, int], bytes]:
    records = {}
    for name in sorted(actions.HDP_DIR.glob('pl_*_hitdata.rHitDataPlayer')):
        weapon = name.name.replace('pl_', '').replace('_hitdata.rHitDataPlayer', '')
        data = name.read_bytes()
        _magic, _version, count, _skip = struct.unpack_from('<4sIII', data, 0)
        for index in range(count):
            records[(weapon, index)] = data[16 + 56 * index:16 + 56 * (index + 1)]
    return records


def write_collisions(rows, records) -> int:
    shipped = actions.shipped_names()
    chosen = actions.choose_names(rows)
    groups: dict[tuple[str, int], list] = collections.defaultdict(list)
    for row in actions.usable_rows(rows):
        groups[(row['weapon'], row['key'])].append(row)
    collisions = 0
    with OUT.open('w', encoding='utf-8', newline='\n') as fh:
        fh.write('weapon\tkey\tsource\tmv\trecords\tdisplay_names\tshown\tambiguous\n')
        for (weapon, key), group in sorted(groups.items(), key=lambda kv: kv[0]):
            names = sorted({row['display'] for row in group})
            source = 'signature' if key in shipped else 'plain'
            shown = shipped[key][1] if key in shipped else chosen[key]
            ambiguous = len(names) > 1
            collisions += ambiguous
            fh.write('\t'.join((
                weapon, f'{key:016X}', source, str(group[0]['mv']),
                ' | '.join(f"#{row['index']}" for row in group),
                ' | '.join(names), shown, 'yes' if ambiguous else '')) + '\n')
    return collisions


def hunt_discriminator(rows, records, log: Path) -> None:
    """For each colliding plain-attack group seen in the log, look for a second discriminator."""
    shipped = actions.shipped_names()
    groups: dict[tuple[str, int], list] = collections.defaultdict(list)
    for row in actions.usable_rows(rows):
        if row['key'] not in shipped:
            groups[(row['weapon'], row['key'])].append(row)
    candidates = {group_key: group for group_key, group in groups.items()
                  if len(group) > 1}

    findings: dict[tuple[str, int], collections.Counter] = collections.defaultdict(collections.Counter)
    hits = 0
    for _header, obj in move_key.parse_hits(log.read_text(encoding='utf-8', errors='replace')):
        hits += 1
        key = move_key.fnv1a64(obj)
        for group_key, group in candidates.items():
            if group_key[1] != key:
                continue
            # Fields the group's records differ in.
            for offset in range(RECORD_SIZE):
                values = {record[offset] for record in (records[(group_key[0], row['index'])]
                                                        for row in group)}
                if len(values) < 2:
                    continue
                for record in (records[(group_key[0], row['index'])] for row in group):
                    blob = record[offset:offset + 1]
                    where = [o for o in range(OBJECT_SIZE) if obj[o:o + 1] == blob
                             and o not in KEY_OBJECT_OFFSETS]
                    if len(where) == 1:
                        findings[(group_key[0] + f"#{group[0]['index']}", offset)][where[0]] += 1
    print(f'--- 判别字段搜索: {hits} 次命中, {len(candidates)} 个多名字键 ---')
    for (label, offset), counter in sorted(findings.items()):
        where, count = counter.most_common(1)[0]
        if count >= 2:
            print(f'  {label} 记录 +0x{offset:02X} → 对象 +0x{where:02X} ({count} 次一致)')


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('--weapon', help='only this table, e.g. we07')
    parser.add_argument('--log', type=Path, help='emulator log, to hunt for a second discriminator')
    args = parser.parse_args()

    rows = actions.build()
    records = record_bytes()
    collisions = write_collisions(rows, records)
    shipped = actions.shipped_names()
    groups: dict[tuple[str, int], list] = collections.defaultdict(list)
    for row in actions.usable_rows(rows):
        if row['key'] not in shipped:
            groups[(row['weapon'], row['key'])].append(row)
    ambiguous = {gk: g for gk, g in groups.items() if len({r['display'] for r in g}) > 1}
    print(f'普通攻击键 {len(groups)} 个, 其中 {len(ambiguous)} 个覆盖多个不同名字 -> {OUT.relative_to(ROOT)}')
    print(f'(另有 {len(shipped)} 个签名键由原版表直接覆盖, 不参与普通攻击冲突统计)')
    per_weapon = collections.Counter(gk[0] for gk in ambiguous)
    print('按武器:', dict(per_weapon))
    print('--- 明细 ---')
    for (weapon, key), group in sorted(ambiguous.items()):
        if args.weapon and weapon != args.weapon:
            continue
        members = ', '.join('#{}={!r}'.format(row['index'], row['display']) for row in group)
        print('  {} {:016X} mv={:3d}  {}'.format(weapon, key, group[0]['mv'], members))
    if args.log:
        hunt_discriminator(rows, records, args.log)


if __name__ == '__main__':
    main()
