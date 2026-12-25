#!/usr/bin/env python3
"""Build the per-action and exact-context name tables for custom_damage_text from game hit-data.

Data sources
------------
* ``pl_weXX_hitdata.rHitDataPlayer`` / ``pl_com_hitdata.rHitDataPlayer`` /
  ``pl_airou_com_hitdata.rHitDataPlayer`` (extracted RomFS, ``assets/player/hit/``): 56-byte HDP
  records, one per hitbox of every player/prowler attack.
* ``resources/assets/shell/{pl,ot,st}/**/*.rHitDataShell``: 56-byte HDS records for bowgun ammo,
  gunlance shelling, bow shots/arc shots, charge blade phials, kinsect, prowler boomerangs/bombs,
  items, and stage siege weapons (mapped by ``data/shell_specs.json``).
* ``data/templates/hdp_weXX.bt`` + ``data/action_labels_override.json`` +
  ``data/action_names_official.json``.

Why the keys can be computed offline (verified from main/memory.bin disassembly)
--------------------------------------------------------------------------------
1. ``cAttackHit::setup`` (``main+0x168960``, called by ``PLAYER_HIT_APPLY`` & ``PROWLER_HIT_APPLY``):
     hit+0x6C <- 0 if rec+0x25 == 1 else rec+0x25   (main+0x168A90..0x168A9C)
     hit+0x57 <- rec+0x26                           (main+0x168A70..0x168A78)
     hit+0x9C <- rec+0x30 (HunterArtGen, NOT +0x04) (main+0x168A2C..0x168A30)
     hit+0xA6 <- rec+0x34                           (main+0x168A54..0x168A58)
     hit+0xA8 <- rec+0x36                           (main+0x168A5C..0x168A60)
     hit+0x40 <- rec+0x0C (DamageType & flags, 2B)  (main+0x1689DC..0x1689E0)
     hit+0x52 <- rec+0x10                           (main+0x1689F0..0x1689F4)
     hit+0x94 <- rec+0x28 (AilmentMod, f32)         (main+0x168A1C..0x168A20)
     hit+0x98 <- rec+0x2C (StaggerMod, f32)         (main+0x168A24..0x168A28)

2. ``cAttackHit::setupShell`` (``main+0x168E98``, called by ``SHELL_HIT_SETUP``):
     hit+0x6C <- 0 if rec+0x20 == 1 else rec+0x20   (main+0x169004..0x169010)
     hit+0x57 <- rec+0x21                           (main+0x168FE8..0x168FEC)
     hit+0x9C <- rec+0x26                           (main+0x168FA8..0x168FAC)
     hit+0xA6 <- rec+0x2E                           (main+0x168FB8..0x168FBC)
     hit+0xA8 <- rec+0x30                           (main+0x168FC0..0x168FC4)
     hit+0x40 <- rec+0x0C                           (main+0x168EE8..0x168EEC)
     hit+0x52 <- rec+0x1A                           (main+0x168F20..0x168F24)
     hit+0x94 <- 1.0f (0x3F800000 constant)         (main+0x168F78..0x168F80)
     hit+0x98 <- rec+0x28                           (main+0x168F98..0x168FA0)

Commands
--------
    python scripts/dmgtext_actions.py table [--rebuild] [--check]
    python scripts/dmgtext_actions.py exact [--check]
    python scripts/dmgtext_actions.py catalog [--weapons] [--check]
    python scripts/dmgtext_actions.py hunter-arts
    python scripts/dmgtext_actions.py apply-arts [--check]
    python scripts/dmgtext_actions.py quality
    python scripts/dmgtext_moves.py [--check]
"""
from __future__ import annotations

import argparse
import collections
import csv
import json
import os
import re
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
# 解包数据: 环境变量优先, 否则用 switch 仓库根的 extracted/(本目录是 mods/custom-damage-text)。
GAME_ROOT = Path(os.environ.get('MHGU_EXTRACTED', ROOT.parents[1] / 'extracted' / 'mhgu_1.4.0'))
HDP_DIR = GAME_ROOT / 'resources/assets/player/hit'
SHELL_DIR = GAME_ROOT / 'resources/assets/shell'
TEMPLATE_DIR = ROOT / 'data/templates'
CATALOG = ROOT / 'data/action_catalog.tsv'
OFFICIAL_NAMES = ROOT / 'data/action_names_official.json'
LABEL_OVERRIDES = ROOT / 'data/action_labels_override.json'
SHELL_SPECS = ROOT / 'data/shell_specs.json'
WEAPON_IDS = ROOT / 'data/weapon_names.json'
MOVE_TABLE = ROOT / 'data/move_names.tsv'
EXACT_TABLE = ROOT / 'data/exact_moves.tsv'
ORIGINAL_TABLE = ROOT / 'data/moves_table.tsv'
HUNTER_ART_TABLE = GAME_ROOT / 'resources/assets/table/hunterArtsData.rHunterArtsData'
HUNTER_ART_GMD = {
    'en': GAME_ROOT / 'romfs/nativeNX/eng/table/hunterArtsData_eng.gmd',
    'zh': GAME_ROOT / 'romfs/nativeNX/chS/table/hunterArtsData_chS.gmd',
}

RECORD_SIZE = 56
HEADER_SIZE = 16
GMD_VERSION = 0x00010302
ART_HEADER_SIZE = 8
ART_RECORD_SIZE = 25

# Display order for the action catalog and the hunter-arts table: common first, then the
# weapon slots in the order `weapon_names.json` uses, palico tables last.
WEAPON_ORDER = ('common', 'we00', 'we01', 'we02', 'we03', 'we04', 'we05', 'we06', 'we07', 'we08',
                'we09', 'we10', 'we11', 'we12', 'we13', 'we14', 'we15_slash', 'we15_strike',
                'airou_com', 'com')
WEAPON_RANK = {weapon: rank for rank, weapon in enumerate(WEAPON_ORDER)}

# Numeric weapon IDs used in exact ctx_id packing (matches game.rs PLAYER_WEAPON_VTABLES).
WEAPON_NUM_ID = {
    'we00': 0, 'we01': 1, 'we02': 2, 'we03': 3, 'we04': 4, 'we06': 6, 'we07': 7,
    'we08': 8, 'we09': 9, 'we10': 10, 'we11': 11, 'we12': 12, 'we13': 13, 'we14': 14,
    'we15': 15, 'we15_slash': 15, 'we15_strike': 15,
    'com': 0xFE, 'airou_com': 0xFF,
}

CTX_KIND_PLAYER_HDP = 1
CTX_KIND_SHELL_HDS = 2

# Hunting styles in menu order.  Labels without one of these prefixes are normal moves.
STYLE_ORDER = {'guild': 0, 'striker': 1, 'aerial': 2, 'adept': 3, 'valor': 4, 'alchemy': 5}
STYLE_PREFIX = re.compile(r'^(Aerial|Adept|Valor|Alchemy|Striker|Guild)\b', re.IGNORECASE)

# The shipped hunter-arts table groups four art families per weapon, in this order.
ART_GROUPS = (
    (1, 10, 'common'),
    (11, 14, 'we00'), (15, 18, 'we01'), (19, 22, 'we02'), (23, 26, 'we03'),
    (27, 30, 'we04'), (31, 34, 'we15_slash'), (35, 38, 'we06'), (39, 42, 'we07'),
    (43, 46, 'we08'), (47, 50, 'we09'), (51, 54, 'we10'), (55, 58, 'we11'),
    (59, 62, 'we12'), (63, 66, 'we13'), (67, 70, 'we14'),
)
ART_TIER = re.compile(r'^(.*?)\s+(I{1,3})$')

# HDP record fields feeding cAttackHit::setup (main+0x168960), in KEY_FIELDS order.
# Note: hit+0x6C forces rec+0x25 == 1 -> 0 (main+0x168A90..0x168A9C), and
# hit+0x9C reads rec+0x30 (HunterArtGen, main+0x168A2C..0x168A30), NOT rec+0x04!
KEY_SLOTS = ((0x25, 1), (0x26, 1), (0x30, 2), (0x34, 2), (0x36, 2), (0x0C, 2), (0x10, 2),
             (0x28, 4), (0x2C, 4))
# (attack-object offset, HDP record offset, size).
OBJECT_SLOTS = ((0x6C, 0x25, 1), (0x57, 0x26, 1), (0x9C, 0x30, 2), (0xA6, 0x34, 2), (0xA8, 0x36, 2),
                (0x40, 0x0C, 2), (0x52, 0x10, 2), (0x94, 0x28, 4), (0x98, 0x2C, 4))

# HDS record fields feeding cAttackHit::setupShell (main+0x168E98), in KEY_FIELDS order.
# hit+0x94 is always constant 1.0f (0x3F800000); hit+0x6C forces rec+0x20 == 1 -> 0.
SHELL_OBJECT_SLOTS = ((0x6C, 0x20, 1), (0x57, 0x21, 1), (0x9C, 0x26, 2), (0xA6, 0x2E, 2),
                      (0xA8, 0x30, 2), (0x40, 0x0C, 2), (0x52, 0x1A, 2), (0x94, None, 4),
                      (0x98, 0x28, 4))
FLOAT_ONE = struct.pack('<f', 1.0)


def fnv1a64(payload: bytes) -> int:
    value = 0xCBF29CE484222325
    for byte in payload:
        value = ((value ^ byte) * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
    return value


def _clamp_byte_1_to_0(raw: bytes) -> bytes:
    """`cAttackHit::setup` (main+0x168A90) & `setupShell` (main+0x169004): byte == 1 -> 0."""
    return b'\x00' if raw == b'\x01' else raw


def object_slots(record: bytes, *, clamp_6c: bool = True) -> list[tuple[int, bytes]]:
    """(attack-object offset, bytes) pairs for an HDP record, as `cAttackHit::setup` writes them."""
    out: list[tuple[int, bytes]] = []
    for object_offset, record_offset, size in OBJECT_SLOTS:
        blob = record[record_offset:record_offset + size]
        if clamp_6c and object_offset == 0x6C:
            blob = _clamp_byte_1_to_0(blob)
        out.append((object_offset, blob))
    return out


def key_of(record: bytes) -> int:
    """True runtime FNV-1a 64 move key for an HDP record (matches `main+0x168960`)."""
    return fnv1a64(b''.join(blob for _off, blob in object_slots(record, clamp_6c=True)))


def legacy_orig_key_of(record: bytes) -> int:
    """Raw-byte HDP key before `rec+0x25 == 1 -> 0` (used only to migrate `moves_table.tsv`)."""
    return fnv1a64(b''.join(blob for _off, blob in object_slots(record, clamp_6c=False)))


def shell_object_slots(record: bytes, *, player_owner: bool = True) -> list[tuple[int, bytes]]:
    """(attack-object offset, bytes) pairs for an HDS record, as `cAttackHit::setupShell` writes them."""
    out: list[tuple[int, bytes]] = []
    for object_offset, record_offset, size in SHELL_OBJECT_SLOTS:
        if object_offset == 0x94:
            blob = FLOAT_ONE
        elif not player_owner and object_offset == 0x98:
            blob = FLOAT_ONE
        elif not player_owner and object_offset in (0x9C, 0xA6, 0xA8):
            blob = b'\x00' * size
        else:
            assert record_offset is not None
            blob = record[record_offset:record_offset + size]
            if object_offset == 0x6C:
                blob = _clamp_byte_1_to_0(blob)
        out.append((object_offset, blob))
    return out


def shell_key_of(record: bytes, *, player_owner: bool = True) -> int:
    """True runtime FNV-1a 64 move key for an HDS record (matches `main+0x168E98`)."""
    return fnv1a64(b''.join(blob for _off, blob in shell_object_slots(record, player_owner=player_owner)))


def pack_ctx_id(kind: int, source_id: int, table_kind: int, hit_idx: int) -> int:
    """Pack `(kind, source_id, table_kind, hit_idx)` into a 32-bit exact-lookup key."""
    assert 0 <= kind <= 0xFF and 0 <= source_id <= 0xFF
    assert 0 <= table_kind <= 0xF and 0 <= hit_idx <= 0xFFF
    return (kind << 24) | (source_id << 16) | (table_kind << 12) | hit_idx


def load_records() -> list[dict]:
    rows: list[dict] = []
    for name in sorted(os.listdir(HDP_DIR)):
        if not name.endswith('.rHitDataPlayer'):
            continue
        weapon = name.replace('pl_', '').replace('_hitdata.rHitDataPlayer', '')
        data = (HDP_DIR / name).read_bytes()
        magic, _version, count, _skip = struct.unpack_from('<4sIII', data, 0)
        if magic != b'HDP\x00':
            raise SystemExit(f'{name}: 不是 HDP 文件')
        for index in range(count):
            record = data[HEADER_SIZE + RECORD_SIZE * index:HEADER_SIZE + RECORD_SIZE * (index + 1)]
            rows.append({
                'weapon': weapon,
                'index': index,
                'mv': struct.unpack_from('<h', record, 0x04)[0],
                'damage_type': record[0x0C],
                'hunter_art': record[0x0E],
                'key': key_of(record),
                'legacy_key': legacy_orig_key_of(record),
            })
    return rows


def load_shell_specs() -> list[dict]:
    if not SHELL_SPECS.exists():
        return []
    raw = json.loads(SHELL_SPECS.read_text(encoding='utf-8'))
    return list(raw.get('shells', []))


def _expand_record_specs(spec_map: dict[str, list[str]]) -> dict[int, tuple[str, str, str]]:
    out: dict[int, tuple[str, str, str]] = {}
    for key, triple in spec_map.items():
        en, zh, source = triple
        if '..' in key:
            lo, hi = (int(part) for part in key.split('..', 1))
            indices = range(lo, hi + 1)
        else:
            indices = (int(key),)
        for idx in indices:
            out[idx] = (en, zh, source)
    return out


def load_shell_records() -> list[dict]:
    """Load all named `.rHitDataShell` records defined in `data/shell_specs.json`."""
    if not SHELL_DIR.is_dir():
        return []
    rows: list[dict] = []
    for spec in load_shell_specs():
        path = SHELL_DIR / spec['path']
        if not path.is_file():
            raise SystemExit(f"缺少 {path}; 设置 MHGU_EXTRACTED 指向解包后的 mhgu_1.4.0")
        data = path.read_bytes()
        magic, _version, count, _skip = struct.unpack_from('<4sIII', data, 0)
        if magic != b'HDS\x00':
            raise SystemExit(f'{path}: 不是 HDS 文件')
        labels = _expand_record_specs(spec['records'])
        for index in range(count):
            if index not in labels:
                continue
            record = data[HEADER_SIZE + RECORD_SIZE * index:HEADER_SIZE + RECORD_SIZE * (index + 1)]
            en, zh, source = labels[index]
            rows.append({
                'shell_id': int(spec['id']),
                'code': spec['code'],
                'class': spec['class'],
                'vtable': int(spec['vtable'], 16),
                'weapon': spec['weapon'],
                'index': index,
                'mv': struct.unpack_from('<h', record, 0x04)[0],
                'damage_type': record[0x0C],
                'key': shell_key_of(record),
                'en': en,
                'zh': zh,
                'plain': source != 'signature',
            })
    return rows


def load_labels() -> dict[str, list[str]]:
    labels: dict[str, list[str]] = {}
    for path in sorted(TEMPLATE_DIR.glob('hdp_we*.bt')):
        key = path.stem.replace('hdp_', '')
        text = path.read_text(encoding='utf-8', errors='replace')
        labels[key] = re.findall(r'name="([^"]*)"', text)
    # The prowler's slash and blunt hit tables list the same moves, and the wiki ships a single
    # `we15` template, so both tables use its labels.
    if 'we15' in labels:
        for key in ('we15_slash', 'we15_strike'):
            labels.setdefault(key, labels['we15'])
    return labels


_WEAPONS_CACHE: dict[str, dict] | None = None


def load_weapons() -> dict[str, dict]:
    global _WEAPONS_CACHE
    if _WEAPONS_CACHE is None:
        _WEAPONS_CACHE = (json.loads(WEAPON_IDS.read_text(encoding='utf-8'))
                          if WEAPON_IDS.exists() else {})
    return _WEAPONS_CACHE


def weapon_rank(weapon: str) -> int:
    return WEAPON_RANK.get(weapon, len(WEAPON_RANK))


def weapon_label(weapon: str, language: str = 'en') -> str:
    """A readable weapon name; `common` has no entry in weapon_names.json."""
    if weapon == 'common':
        return '通用' if language == 'zh' else 'Common'
    label = load_weapons().get(weapon, {}).get(language, '') or weapon
    # "Heavy Bowgun (melee)" / "Bow (melee)" only describe the melee hit table; the arts are not melee.
    return re.sub(r'\s*\((?:melee|slash|blunt)\)$', '', label)


def style_of(label: str) -> str:
    match = STYLE_PREFIX.match(label.strip())
    return match.group(1).lower() if match else ''


def gmd_messages(path: Path) -> list[str]:
    """Read the UTF-8 message strings from a GMD v0x00010302 file (as exported by the text tool)."""
    if not path.is_file():
        raise SystemExit(f'缺少 {path}; 设置 MHGU_EXTRACTED 指向解包后的 mhgu_1.4.0')
    data = path.read_bytes()
    if len(data) < 41 or data[:4] != b'GMD\0':
        raise SystemExit(f'{path}: 不是 GMD 文件')
    version, _language = struct.unpack_from('<2I', data, 4)
    if version != GMD_VERSION:
        raise SystemExit(f'{path}: 不支持的 GMD 版本 0x{version:08X}')
    labels_count, messages_count, labels_size, messages_size, name_size = \
        struct.unpack_from('<5I', data, 0x14)
    record_start = 41 + name_size
    messages_start = len(data) - messages_size
    labels_start = messages_start - labels_size
    expected_labels_start = record_start + labels_count * 20 + (1024 if labels_count else 0)
    if not 41 <= record_start <= labels_start <= messages_start <= len(data):
        raise SystemExit(f'{path}: 文本表越界')
    if labels_start != expected_labels_start:
        raise SystemExit(f'{path}: 标签表偏移与记录数不一致')
    parts = data[messages_start:].split(b'\0')
    if len(parts) != messages_count + 1 or parts[-1] != b'':
        raise SystemExit(f'{path}: 消息数量或终止符不一致')
    try:
        return [part.decode('utf-8') for part in parts[:-1]]
    except UnicodeDecodeError as exc:
        raise SystemExit(f'{path}: 消息不是 UTF-8: {exc}')


def art_weapon(group: int) -> str:
    for first, last, weapon in ART_GROUPS:
        if first <= group <= last:
            return weapon
    return ''


def split_art_name(name: str) -> tuple[str, str]:
    match = ART_TIER.match(name)
    return (match.group(1), match.group(2)) if match else (name, '-')


def art_key(name: str) -> str:
    """Comparison form for art names: case/punctuation/level letters do not matter."""
    text = name.lower().replace('’', "'")
    text = re.sub(r'[^a-z0-9]+', ' ', text)
    text = re.sub(r'\b(?:i{1,3}|iv|v)(?:\s+(?:i{1,3}|iv|v))*\b', ' ', text)
    return ' '.join(text.split())


# Community template spellings that differ from the game's own art names.
ART_ALIASES = {'swords dance': 'sword dance', 'spiral slash': 'spiral slice'}


def canonical_art_key(name: str) -> str:
    key = art_key(name)
    return ART_ALIASES.get(key, key)


def art_rows() -> list[dict]:
    """The game's complete hunter-arts table, one row per art level, sorted by weapon."""
    if not HUNTER_ART_TABLE.is_file():
        raise SystemExit(f'缺少 {HUNTER_ART_TABLE}; 设置 MHGU_EXTRACTED 指向解包后的 mhgu_1.4.0')
    names = {language: gmd_messages(path) for language, path in HUNTER_ART_GMD.items()}
    data = HUNTER_ART_TABLE.read_bytes()
    if len(data) < ART_HEADER_SIZE:
        raise SystemExit(f'{HUNTER_ART_TABLE}: 文件太短')
    version, count = struct.unpack_from('<fI', data, 0)
    if not 1.39 <= version <= 1.41:
        raise SystemExit(f'{HUNTER_ART_TABLE}: 不支持的版本 {version}')
    if len(data) != ART_HEADER_SIZE + count * ART_RECORD_SIZE:
        raise SystemExit(f'{HUNTER_ART_TABLE}: 记录数或记录大小不一致')
    for language, messages in names.items():
        if len(messages) != count * 4:
            raise SystemExit(f'{HUNTER_ART_GMD[language]}: 需要 {count * 4} 条消息, 实际 {len(messages)}')

    rows: list[dict] = []
    for art_id in range(count):
        record = data[ART_HEADER_SIZE + art_id * ART_RECORD_SIZE:
                      ART_HEADER_SIZE + (art_id + 1) * ART_RECORD_SIZE]
        group = struct.unpack_from('<I', record, 8)[0]
        weapon = art_weapon(group)
        en = names['en'][art_id * 4].strip()
        zh = names['zh'][art_id * 4].strip()
        if not weapon or not en or en in ('@', '(None)'):
            continue
        family, tier = split_art_name(en)
        rows.append({
            'weapon': weapon,
            'weapon_en': weapon_label(weapon),
            'weapon_zh': weapon_label(weapon, 'zh'),
            'family': family,
            'tier': tier,
            'en': en,
            'zh': zh,
            'art_id': art_id,
            'group': group,
        })
    rows.sort(key=lambda row: (weapon_rank(row['weapon']), row['family'], row['tier']))
    return rows


def art_families() -> set[str]:
    """Canonical art-family keys from the game's hunter-arts table."""
    return {canonical_art_key(row['family']) for row in art_rows()}


def cmd_hunter_arts(args: argparse.Namespace) -> None:
    """Print the game's hunter-arts table (read-only; nothing is written)."""
    rows = art_rows()
    print('weapon\tfamily\ttier\ten\tzh')
    for row in rows:
        print('\t'.join(str(row[key]) for key in ('weapon', 'family', 'tier', 'en', 'zh')))
    print(f'{len(rows)} 条狩技', file=sys.stderr)


def shipped_raw_names() -> dict[int, tuple[str, str]]:
    """The 362-entry original table with raw (unclamped `rec+0x25`) keys: key -> (zh, en)."""
    if not ORIGINAL_TABLE.exists():
        return {}
    with ORIGINAL_TABLE.open(encoding='utf-8', newline='') as fh:
        rows = list(csv.DictReader(fh, delimiter='\t'))
    return {((int(row['key2'], 16) << 32) | int(row['key1'], 16)): (row['zh'], row['en'])
            for row in rows}


_SHIPPED_TRUE_CACHE: dict[int, tuple[str, str]] | None = None


def shipped_names() -> dict[int, tuple[str, str]]:
    """The original signature table remapped to true runtime keys (`rec+0x25 == 1 -> 0`).

    When extracted HDP tables are available, maps every raw `moves_table.tsv` key (computed from
    unclamped `rec+0x25`) to its true runtime key (`cAttackHit::setup` main+0x168A90); 362/362
    records match and produce 361 distinct runtime keys with zero collisions.
    """
    global _SHIPPED_TRUE_CACHE
    if _SHIPPED_TRUE_CACHE is not None:
        return dict(_SHIPPED_TRUE_CACHE)
    raw = shipped_raw_names()
    if not raw or not HDP_DIR.is_dir():
        return raw
    remap: dict[int, int] = {}
    for row in load_records():
        if row['legacy_key'] in raw:
            remap[row['legacy_key']] = row['key']
    out: dict[int, tuple[str, str]] = {}
    for legacy_key, pair in raw.items():
        true_key = remap.get(legacy_key, legacy_key)
        if true_key in out and out[true_key] != pair:
            raise SystemExit(f'签名键重映射冲突: {true_key:016X} {out[true_key]} vs {pair}')
        out[true_key] = pair
    _SHIPPED_TRUE_CACHE = out
    return dict(out)


SEGMENT = re.compile(r'\s*[\(\[][^)\]]*[\)\]]')
NUMERAL = re.compile(r'\s+(?:I{1,3}|IV|V|Lv\d+|\d+)$')
TYPO = {
    'Spirtless': 'Spiritless',
    'varitant': 'variant',
    'Backfllip': 'Backflip',
    'Downsing': 'Downswing',
    'Sword:Valor': 'Sword: Valor',
    'Furrys': 'Furris',
    'Suffuring': 'Suffering',
    'Enegy': 'Energy',
    'SIde': 'Side',
    'Thurst': 'Thrust',
}
TYPO_I_II_II = re.compile(r'\bI/II/II\b')


def display_name(label: str, base: bool = False) -> str:
    """Collapse a template label to the name shown in game."""
    text = label.replace('\xa0', ' ')
    for bad, good in TYPO.items():
        text = text.replace(bad, good)
    text = TYPO_I_II_II.sub('I/II/III', text)
    text = SEGMENT.sub('', text)
    text = text.replace('variant', '').replace('?', '')
    text = ' '.join(text.split()).strip(' -')
    if base:
        text = NUMERAL.sub('', text)
    return text.strip()


def side_neutral(names: list[str]) -> str:
    """The shared name of a Left/Right pair, or "" when the names are not such a pair."""
    if len(names) < 2:
        return ''
    stripped = {re.sub('(Left |Right )', '', name) for name in names}
    if len(stripped) != 1:
        return ''
    neutral = stripped.pop()
    return neutral if neutral and neutral not in names else ''


def load_official() -> dict[str, dict]:
    if not OFFICIAL_NAMES.exists():
        return {}
    raw = json.loads(OFFICIAL_NAMES.read_text(encoding='utf-8'))
    return {key: value for key, value in raw.items() if not key.startswith('_')}


def load_label_overrides() -> dict[str, str]:
    if not LABEL_OVERRIDES.exists():
        return {}
    raw = json.loads(LABEL_OVERRIDES.read_text(encoding='utf-8'))
    return {key: value for key, value in raw.items() if not key.startswith('_')}


def build() -> list[dict]:
    rows = load_records()
    labels = load_labels()
    official = load_official()
    overrides = load_label_overrides()
    for row in rows:
        names = labels.get(row['weapon'], [])
        row['label'] = names[row['index']] if row['index'] < len(names) else ''
        row['label'] = overrides.get(f"{row['weapon']}:{row['index']}", row['label'])
        row['display'] = display_name(row['label'])
        # Prefer weapon-specific official term (sharing we15_slash across we15_strike), then global.
        w_key = f"{row['weapon']}:{row['display']}"
        w15_key = f"we15_slash:{row['display']}" if row['weapon'] == 'we15_strike' else ''
        term = official.get(w_key) or (official.get(w15_key) if w15_key else None) or official.get(row['display'])
        if term and term.get('en'):
            row['official'] = term
            row['display'] = display_name(term['en'])
        else:
            row['official'] = {}
        row['base'] = display_name(row['display'], base=True)
    return rows


def usable_rows(rows: list[dict]) -> list[dict]:
    return [row for row in rows if row['display'] and row['display'] != 'Dummy']


def choose_names(rows: list[dict]) -> dict[int, str]:
    """One display name per FNV key (fallback when exact context is unavailable)."""
    groups: dict[int, list[dict]] = collections.defaultdict(list)
    for row in usable_rows(rows):
        groups[row['key']].append(row)
    chosen: dict[int, str] = {}
    for key, group in groups.items():
        bases = {row['base'] for row in group}
        if len(bases) == 1 and group[0]['base']:
            chosen[key] = group[0]['base']
            continue
        neutral = side_neutral(sorted({row['display'] for row in group}))
        if neutral:
            chosen[key] = neutral
            continue
        counts = collections.Counter(row['display'] for row in group)
        chosen[key] = sorted(counts.items(), key=lambda item: (-item[1], len(item[0]), item[0]))[0][0]
    return chosen


def chinese_name(rows: list[dict], english: str, group: list[dict] | None = None,
                 weapon: str | None = None) -> str:
    """The Chinese term for a table entry, scoped to the record's own weapon."""
    weapon = weapon or (group[0]['weapon'] if group else None)
    if weapon is None:
        grouped = list(group or [])
        same_weapon = rows
    else:
        grouped = [row for row in (group or []) if row['weapon'] == weapon]
        same_weapon = [row for row in rows if row['weapon'] == weapon]
    for candidates in (grouped, same_weapon):
        for row in candidates:
            if row['display'] == english and row.get('official', {}).get('sc'):
                return row['official']['sc']
    # Fallback for `side_neutral` or `base` collapsed names (e.g. "Dual Side Slashes", "Axe: Wild Swing")
    official = load_official()
    if weapon:
        w15_key = f'we15_slash:{english}' if weapon == 'we15_strike' else ''
        term = official.get(f'{weapon}:{english}') or (official.get(w15_key) if w15_key else None)
        if term and term.get('sc'):
            return term['sc']
    # Also check base match within the same weapon's group
    for row in grouped:
        if row['base'] == english and row.get('official', {}).get('sc'):
            return row['official']['sc']
    term = official.get(english)
    if term and term.get('sc'):
        return term['sc']
    return ''


def _is_art_row(row: dict, known_arts: set[str]) -> bool:
    base_key = canonical_art_key(row['base'])
    # rec+0x0E: bit 0 (0x01) = Hunter Art, bit 6 (0x40) = Prowler Pilfer;
    # bit 5 (0x20) on we13#5 is the Insect Glaive pheromone marker (normal attack).
    return (bool(row['hunter_art'] & 0x41) or base_key in known_arts
            or any(base_key.startswith(f'{art} ') for art in known_arts))


def _standardized_shipped_zh(group: list[dict], sh_en: str, sh_zh: str, bases: dict[str, str]) -> str:
    """Resolve Chinese name for a shipped signature key: Hunter Art official > unanimous standard term > shipped."""
    if sh_en in bases:
        return bases[sh_en]
    scs = {r['official']['sc'] for r in group if r.get('official', {}).get('sc')}
    if len(scs) == 1:
        return next(iter(scs))
    return sh_zh


CATALOG_HEADER = ('weapon\tweapon_en\tweapon_zh\tcategory\tstyle\thunter_art\tindex\tmv\tdamage_type\t'
                  'key\tlabel\tdisplay\tdisplay_zh')


def catalog_rows() -> list[dict]:
    """All HDP records, sorted by weapon, then normal moves, style moves and hunter arts."""
    source = build()
    shipped = shipped_names()
    known_arts = art_families()
    bases = hunter_art_bases()
    groups: dict[int, list[dict]] = collections.defaultdict(list)
    for row in usable_rows(source):
        groups[row['key']].append(row)
    rows: list[dict] = []
    for row in source:
        if row['key'] in shipped:
            sh_zh, display = shipped[row['key']]
            if display in bases:
                display_zh = bases[display]
            else:
                display_zh = (row.get('official', {}).get('sc')
                              or _standardized_shipped_zh(groups[row['key']], display, sh_zh, bases))
        else:
            display = row['display']
            display_zh = chinese_name(source, display, groups[row['key']], weapon=row['weapon'])
            if display in bases:
                display_zh = bases[display]
        style = style_of(row['label'])
        is_art = _is_art_row(row, known_arts)
        rows.append({
            'weapon': row['weapon'],
            'weapon_en': weapon_label(row['weapon']),
            'weapon_zh': weapon_label(row['weapon'], 'zh'),
            'category': 'art' if is_art else ('style' if style else 'normal'),
            'style': style,
            'hunter_art': row['hunter_art'],
            'index': row['index'],
            'mv': row['mv'],
            'damage_type': row['damage_type'],
            'key': f"{row['key']:016X}",
            'label': row['label'].strip(),
            'display': display.strip(),
            'display_zh': display_zh.strip(),
        })
    category_rank = {'normal': 0, 'style': 1, 'art': 2}
    rows.sort(key=lambda row: (weapon_rank(row['weapon']),
                               category_rank[row['category']],
                               STYLE_ORDER.get(row['style'], len(STYLE_ORDER)),
                               row['index']))
    return rows


def render_catalog(rows: list[dict]) -> str:
    lines = [CATALOG_HEADER]
    fields = ('weapon', 'weapon_en', 'weapon_zh', 'category', 'style', 'hunter_art', 'index', 'mv',
              'damage_type', 'key', 'label', 'display', 'display_zh')
    for row in rows:
        lines.append('\t'.join(str(row[key]) for key in fields))
    return '\n'.join(lines) + '\n'


def cmd_catalog(args: argparse.Namespace) -> None:
    rows = catalog_rows()
    text = render_catalog(rows)
    if getattr(args, 'check', False):
        existing = CATALOG.read_text(encoding='utf-8') if CATALOG.exists() else ''
        if existing != text:
            raise SystemExit(f'{CATALOG.relative_to(ROOT)} 不是最新的; '
                             f'运行 python scripts/dmgtext_actions.py catalog')
        print(f'{CATALOG.relative_to(ROOT)} 已是最新')
        return
    CATALOG.write_text(text, encoding='utf-8', newline='\n')
    counts = collections.Counter(row['category'] for row in rows)
    print(f'wrote {CATALOG.relative_to(ROOT)} ({len(rows)} records: '
          f"{counts['normal']} normal, {counts['style']} style, {counts['art']} hunter art)")
    if args.weapons:
        labels = load_labels()
        for key in sorted(labels, key=weapon_rank):
            info = load_weapons().get(key, {})
            print(f'--- {key} ({info.get("en", "?")}), {len(labels[key])} labels')
            print('   ', ' | '.join(display_name(name) or '(blank)' for name in labels[key][:14]))


def quality(rows: list[dict]) -> None:
    chosen = choose_names(rows)
    usable = usable_rows(rows)
    shipped = shipped_names()
    signature = [row for row in usable if row['key'] in shipped]
    plain = [row for row in usable if row['key'] not in shipped]
    exact = base = 0
    for row in plain:
        name = chosen[row['key']]
        if name == row['display']:
            exact += 1
        elif name == row['base']:
            base += 1
    keys = {row['key'] for row in plain}
    print(f'records {len(rows)}  nameable {len(usable)}  signature {len(signature)}  '
          f'plain {len(plain)}  plain keys {len(keys)}')
    total = len(plain)
    print(f'FNV fallback plain names: exact {exact} ({exact / total:.0%})  '
          f'base {exact + base} ({(exact + base) / total:.0%})')
    overall_exact = len(signature) + exact
    overall_base = len(signature) + exact + base
    print(f'FNV fallback overall: {overall_exact}/{len(usable)} '
          f'({overall_exact / len(usable):.0%}) exact, '
          f'{overall_base}/{len(usable)} ({overall_base / len(usable):.0%}) base')
    exact_rows = build_exact_table()
    print(f'Exact-context table: {len(exact_rows)} entries (100% per-record disambiguated)')


def cmd_quality(args: argparse.Namespace) -> None:
    quality(build())


def build_move_table() -> list[dict]:
    """Build the full FNV-key fallback table: HDP (signature + plain) + HDS (shells).

    Signature keys from `moves_table.tsv` (remapped to true runtime keys) take precedence, followed
    by labeled HDP records (weapons + com + airou_com), followed by HDS shell records whose keys do
    not collide with HDP.
    """
    rows = build()
    shipped = shipped_names()
    chosen = choose_names(rows)
    bases = hunter_art_bases() if HUNTER_ART_TABLE.is_file() else {}
    known_arts = art_families() if HUNTER_ART_TABLE.is_file() else set()
    groups: dict[int, list[dict]] = collections.defaultdict(list)
    for row in usable_rows(rows):
        groups[row['key']].append(row)

    entries: list[dict] = []
    seen: set[int] = set()

    for key, (zh, en) in shipped.items():
        zh_eff = _standardized_shipped_zh(groups[key], en, zh, bases)
        entries.append({'key': key, 'plain': False, 'en': en, 'zh': zh_eff})
        seen.add(key)

    for key, en in chosen.items():
        if key in seen:
            continue
        group = groups[key]
        zh = bases.get(en) or chinese_name(rows, en, group)
        is_sig = any(_is_art_row(r, known_arts) for r in group) or en == 'Valor Recital'
        entries.append({'key': key, 'plain': not is_sig, 'en': en, 'zh': zh})
        seen.add(key)

    # Merge HDS (rHitDataShell) records for FNV fallback (for hits without setup-cache context).
    shell_groups: dict[int, list[dict]] = collections.defaultdict(list)
    for srow in load_shell_records():
        if srow['key'] in seen:
            continue
        shell_groups[srow['key']].append(srow)

    for key, sgroup in shell_groups.items():
        counts = collections.Counter((r['en'], r['zh']) for r in sgroup)
        (en, zh), _cnt = sorted(counts.items(), key=lambda item: (-item[1], len(item[0][0]), item[0][0]))[0]
        is_sig = any(not r['plain'] for r in sgroup)
        zh = bases.get(en, zh)
        entries.append({'key': key, 'plain': not is_sig, 'en': en, 'zh': zh})
        seen.add(key)

    entries.sort(key=lambda entry: entry['key'])

    checked: set[int] = set()
    for entry in entries:
        if not entry['en']:
            raise SystemExit(f"空英文名: key={entry['key']:016X}")
        for field in ('en', 'zh'):
            if '\t' in entry[field] or '\n' in entry[field] or '\r' in entry[field]:
                raise SystemExit(f"{field} 含制表符/换行: key={entry['key']:016X}")
        if entry['key'] in checked:
            raise SystemExit(f"重复的键: {entry['key']:016X}")
        checked.add(entry['key'])
    return entries


def render_move_table(entries: list[dict]) -> str:
    lines = ['key\tsource\ten\tzh']
    for entry in entries:
        source = 'plain' if entry['plain'] else 'signature'
        lines.append(f"{entry['key']:016X}\t{source}\t{entry['en']}\t{entry['zh']}")
    return '\n'.join(lines) + '\n'


def merged_move_table(*, rebuild: bool = False) -> list[dict]:
    """Game-derived table (art rows get the official base name) under the committed table.

    When `rebuild=False`, preserves existing non-empty `en`/`zh` cells and extra keys already in
    `data/move_names.tsv`. When `rebuild=True`, emits the pure game-derived table cleanly.
    """
    bases = hunter_art_bases()
    current = ({entry['key']: entry for entry in load_move_table()}
               if (not rebuild and MOVE_TABLE.exists()) else {})
    entries = build_move_table()
    for entry in entries:
        if entry['en'] in bases:
            entry['zh'] = bases[entry['en']]
        old = current.pop(entry['key'], None)
        if old:
            entry['en'] = old['en'] or entry['en']
            entry['zh'] = old['zh'] or entry['zh']
    entries.extend(current.values())
    entries.sort(key=lambda entry: entry['key'])
    return entries


def cmd_table(args: argparse.Namespace) -> None:
    entries = merged_move_table(rebuild=getattr(args, 'rebuild', False))
    text = render_move_table(entries)
    if getattr(args, 'check', False):
        existing = MOVE_TABLE.read_text(encoding='utf-8') if MOVE_TABLE.exists() else ''
        if existing != text:
            raise SystemExit(f'{MOVE_TABLE.relative_to(ROOT)} 不是最新的; '
                             f'运行 python scripts/dmgtext_actions.py table')
        print(f'{MOVE_TABLE.relative_to(ROOT)} 已是最新')
        return
    MOVE_TABLE.write_text(text, encoding='utf-8', newline='\n')
    signature = sum(1 for entry in entries if not entry['plain'])
    plain = len(entries) - signature
    missing_zh = sum(1 for entry in entries if not entry['zh'])
    print(f'wrote {MOVE_TABLE.relative_to(ROOT)}: {len(entries)} 条 '
          f'({signature} 签名 + {plain} 普通攻击, 缺中文 {missing_zh} 条)')


EXACT_HEADER = 'ctx_id\tctx_tag\tweapon\tsource\ten\tzh'


def build_exact_table() -> list[dict]:
    """Build exact-context lookup table covering EVERY named HDP record and EVERY named HDS record."""
    source = build()
    shipped = shipped_names()
    known_arts = art_families() if HUNTER_ART_TABLE.is_file() else set()
    bases = hunter_art_bases() if HUNTER_ART_TABLE.is_file() else {}
    groups: dict[int, list[dict]] = collections.defaultdict(list)
    for row in usable_rows(source):
        groups[row['key']].append(row)

    entries: list[dict] = []
    seen_ctx: set[int] = set()

    def add_entry(ctx_id: int, ctx_tag: str, weapon: str, plain: bool, en: str, zh: str) -> None:
        if ctx_id in seen_ctx:
            raise SystemExit(f'重复的精确上下文 ID: {ctx_id:08X} ({ctx_tag})')
        if not en:
            raise SystemExit(f'精确上下文空英文名: {ctx_id:08X} ({ctx_tag})')
        seen_ctx.add(ctx_id)
        entries.append({
            'ctx_id': ctx_id,
            'ctx_tag': ctx_tag,
            'weapon': weapon,
            'plain': plain,
            'en': en,
            'zh': zh,
        })

    # 1. HDP player & prowler melee / com / airou_com records
    for row in usable_rows(source):
        weapon = row['weapon']
        # we15_slash and we15_strike have identical move indices; emit once for weapon 15.
        if weapon == 'we15_strike':
            continue
        source_id = WEAPON_NUM_ID[weapon]
        table_kind = 0 if weapon in ('com', 'airou_com') else 1
        idx = row['index']
        is_art = _is_art_row(row, known_arts)
        is_sig = (row['key'] in shipped) or is_art or row['display'] == 'Valor Recital'
        # For exact context, preserve the record's own specific name! Only use shipped name when
        # the record's key is an unambiguous signature move (e.g. Hunter Arts / Valor Counter).
        if row['key'] in shipped and len({r['display'] for r in groups[row['key']] if r['weapon'] == weapon}) == 1:
            sh_zh, en = shipped[row['key']]
            zh = bases.get(en) or row.get('official', {}).get('sc') or sh_zh
        else:
            en = row['display']
            zh = (bases.get(en)
                  or row.get('official', {}).get('sc')
                  or chinese_name(source, en, groups[row['key']], weapon=weapon))
            if not zh and row['key'] in shipped:
                zh = bases.get(shipped[row['key']][1], shipped[row['key']][0])
        group_weapon = 'we15' if weapon == 'we15_slash' else weapon
        tag_prefix = weapon if weapon in ('com', 'airou_com') else group_weapon
        ctx_id = pack_ctx_id(CTX_KIND_PLAYER_HDP, source_id, table_kind, idx)
        add_entry(ctx_id, f'{tag_prefix}:{table_kind}:{idx}', group_weapon, not is_sig, en, zh)

        # Light Bowgun (we06) loads `pl_we04_hitdata` at runtime for melee hits (#1, #2).
        if weapon == 'we04' and idx in (1, 2):
            lbg_ctx = pack_ctx_id(CTX_KIND_PLAYER_HDP, WEAPON_NUM_ID['we06'], 1, idx)
            add_entry(lbg_ctx, f'we06:1:{idx}', 'we04', not is_sig, en, zh)

    # 2. HDS shell records (bowguns, gunlance shelling, bow, CB phials, kinsect, prowler, items, siege)
    for srow in load_shell_records():
        ctx_id = pack_ctx_id(CTX_KIND_SHELL_HDS, srow['shell_id'], 0, srow['index'])
        zh = bases.get(srow['en'], srow['zh'])
        add_entry(
            ctx_id,
            f"sh:{srow['code']}:{srow['index']}",
            srow['weapon'],
            srow['plain'],
            srow['en'],
            zh,
        )

    entries.sort(key=lambda e: e['ctx_id'])
    return entries


def render_exact_table(entries: list[dict]) -> str:
    lines = [EXACT_HEADER]
    for e in entries:
        src = 'plain' if e['plain'] else 'signature'
        lines.append(f"{e['ctx_id']:08X}\t{e['ctx_tag']}\t{e['weapon']}\t{src}\t{e['en']}\t{e['zh']}")
    return '\n'.join(lines) + '\n'


def load_exact_table(path: Path = EXACT_TABLE) -> list[dict]:
    if not path.exists():
        raise SystemExit(f'缺少 {path.relative_to(ROOT)}; 先运行 python scripts/dmgtext_actions.py exact')
    lines = path.read_text(encoding='utf-8').splitlines()
    if not lines or lines[0] != EXACT_HEADER:
        raise SystemExit(f'{path.relative_to(ROOT)}: 表头必须是 {EXACT_HEADER!r}')
    entries: list[dict] = []
    prev = -1
    for lineno, line in enumerate(lines[1:], 2):
        if not line or line.startswith('#'):
            continue
        parts = line.split('\t')
        if len(parts) != 6:
            raise SystemExit(f'{path.relative_to(ROOT)}:{lineno}: 需要 6 列')
        ctx_hex, ctx_tag, weapon, source, en, zh = parts
        ctx_id = int(ctx_hex, 16)
        if ctx_id <= prev:
            raise SystemExit(f'{path.relative_to(ROOT)}:{lineno}: ctx_id 必须严格升序: {ctx_hex}')
        prev = ctx_id
        if source not in ('signature', 'plain'):
            raise SystemExit(f'{path.relative_to(ROOT)}:{lineno}: source 必须是 signature/plain')
        if not en:
            raise SystemExit(f'{path.relative_to(ROOT)}:{lineno}: en 不能为空')
        entries.append({
            'ctx_id': ctx_id,
            'ctx_tag': ctx_tag,
            'weapon': weapon,
            'plain': source == 'plain',
            'en': en,
            'zh': zh,
        })
    return entries


def cmd_exact(args: argparse.Namespace) -> None:
    entries = build_exact_table()
    text = render_exact_table(entries)
    if getattr(args, 'check', False):
        existing = EXACT_TABLE.read_text(encoding='utf-8') if EXACT_TABLE.exists() else ''
        if existing != text:
            raise SystemExit(f'{EXACT_TABLE.relative_to(ROOT)} 不是最新的; '
                             f'运行 python scripts/dmgtext_actions.py exact')
        print(f'{EXACT_TABLE.relative_to(ROOT)} 已是最新')
        return
    EXACT_TABLE.write_text(text, encoding='utf-8', newline='\n')
    hdp_cnt = sum(1 for e in entries if (e['ctx_id'] >> 24) == CTX_KIND_PLAYER_HDP)
    hds_cnt = sum(1 for e in entries if (e['ctx_id'] >> 24) == CTX_KIND_SHELL_HDS)
    missing_zh = sum(1 for e in entries if not e['zh'])
    print(f'wrote {EXACT_TABLE.relative_to(ROOT)}: {len(entries)} 条 '
          f'(HDP {hdp_cnt} + HDS {hds_cnt}, 缺中文 {missing_zh} 条)')


def load_move_table() -> list[dict]:
    """Read the single editable table and validate its invariants."""
    if not MOVE_TABLE.exists():
        raise SystemExit(f'缺少 {MOVE_TABLE.relative_to(ROOT)}; '
                         f'先运行 python scripts/dmgtext_actions.py table')
    lines = MOVE_TABLE.read_text(encoding='utf-8').splitlines()
    if not lines or lines[0] != 'key\tsource\ten\tzh':
        raise SystemExit(f'{MOVE_TABLE.relative_to(ROOT)}: 表头必须是 '
                         f'"key\\tsource\\ten\\tzh"')
    entries: list[dict] = []
    for lineno, line in enumerate(lines[1:], 2):
        if not line or line.startswith('#'):
            continue
        parts = line.split('\t')
        if len(parts) != 4:
            raise SystemExit(f'{MOVE_TABLE.relative_to(ROOT)}:{lineno}: 需要 4 列')
        key_text, source, en, zh = parts
        try:
            key = int(key_text, 16)
        except ValueError:
            raise SystemExit(f'{MOVE_TABLE.relative_to(ROOT)}:{lineno}: 键不是十六进制: {key_text!r}')
        if not 0 <= key <= 0xFFFFFFFFFFFFFFFF:
            raise SystemExit(f'{MOVE_TABLE.relative_to(ROOT)}:{lineno}: 键超出 64 位')
        if source == 'signature':
            plain = False
        elif source == 'plain':
            plain = True
        else:
            raise SystemExit(f'{MOVE_TABLE.relative_to(ROOT)}:{lineno}: source 必须是 signature/plain')
        if not en:
            raise SystemExit(f'{MOVE_TABLE.relative_to(ROOT)}:{lineno}: 英文名不能为空')
        entries.append({'key': key, 'plain': plain, 'en': en, 'zh': zh})

    for index, entry in enumerate(entries):
        if index == 0:
            continue
        prev = entries[index - 1]
        if prev['key'] >= entry['key']:
            raise SystemExit(f'{MOVE_TABLE.relative_to(ROOT)}: 表必须按键升序且不重复 '
                             f'({prev["key"]:016X} -> {entry["key"]:016X})')
    return entries


def hunter_art_bases() -> dict[str, str]:
    """Art family -> official Chinese base name (tier numeral removed)."""
    bases: dict[str, str] = {}
    for row in art_rows():
        bases.setdefault(row['family'], row['zh'].rstrip('ⅠⅡⅢⅣⅤ '))
    return bases


def cmd_apply_arts(args: argparse.Namespace) -> None:
    """Set move_names.tsv art rows to the official hunter-art base name."""
    entries = load_move_table()
    bases = hunter_art_bases()
    changed = 0
    for entry in entries:
        base = bases.get(entry['en'])
        if base is not None and entry['zh'] != base:
            entry['zh'] = base
            changed += 1
    text = render_move_table(entries)
    if getattr(args, 'check', False):
        existing = MOVE_TABLE.read_text(encoding='utf-8') if MOVE_TABLE.exists() else ''
        if existing != text:
            raise SystemExit(f'{MOVE_TABLE.relative_to(ROOT)} 的狩技行不是官方基名; '
                             f'运行 python scripts/dmgtext_actions.py apply-arts')
        print(f'{MOVE_TABLE.relative_to(ROOT)} 的狩技行已是最新')
        return
    MOVE_TABLE.write_text(text, encoding='utf-8', newline='\n')
    print(f'wrote {MOVE_TABLE.relative_to(ROOT)}: {changed} 条狩技行使用官方基名')


def cmd_rust(args: argparse.Namespace) -> None:
    """兼容旧命令: `plugin/src/moves.rs` 只由 `scripts/dmgtext_moves.py` 生成, 这里直接转调它。"""
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import dmgtext_moves

    code = dmgtext_moves.cmd_generate(getattr(args, 'check', False))
    if code:
        raise SystemExit(code)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = parser.add_subparsers(dest='cmd', required=True)
    cat = sub.add_parser('catalog', help='write the catalog TSV')
    cat.add_argument('--weapons', action='store_true', help='also print per-weapon label samples')
    cat.add_argument('--check', action='store_true', help='verify the catalog is up to date')
    cat.set_defaults(func=cmd_catalog)
    arts = sub.add_parser('hunter-arts', help="print the game's hunter-arts table (needs game data)")
    arts.set_defaults(func=cmd_hunter_arts)
    sync = sub.add_parser('apply-arts',
                          help='rewrite move_names.tsv art rows to the official hunter-art base name')
    sync.add_argument('--check', action='store_true', help='verify the art rows are up to date')
    sync.set_defaults(func=cmd_apply_arts)
    qual = sub.add_parser('quality', help='report how many records get their exact name')
    qual.set_defaults(func=cmd_quality)
    table = sub.add_parser('table', help='add new game keys / fill empty cells of data/move_names.tsv')
    table.add_argument('--rebuild', action='store_true', help='discard stale keys and rebuild from game data')
    table.add_argument('--check', action='store_true', help='verify the table is up to date')
    table.set_defaults(func=cmd_table)
    exact = sub.add_parser('exact', help='build data/exact_moves.tsv (exact context table for HDP + HDS)')
    exact.add_argument('--check', action='store_true', help='verify exact_moves.tsv is up to date')
    exact.set_defaults(func=cmd_exact)
    rust = sub.add_parser('rust', help='alias of scripts/dmgtext_moves.py (moves.rs + runtime move_names.tsv)')
    rust.add_argument('--check', action='store_true', help='verify the generated tables are up to date')
    rust.set_defaults(func=cmd_rust)
    args = parser.parse_args()
    args.func(args)


if __name__ == '__main__':
    sys.exit(main())
