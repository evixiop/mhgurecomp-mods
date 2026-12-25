#!/usr/bin/env python3
"""Draft the "official terminology" mapping for the action table.

The move names in the table come from the community HDP templates (dev vocabulary: "Charge Lv0",
"Step Slash").  The game's own text (`weapon_controls_dump.txt`, extracted from the weapon-controls
screen) has official English and Simplified/Traditional Chinese names for hunter arts, combo
entries and control notes.  This tool matches the two lists per weapon and writes a draft mapping,
which is then reviewed by hand into `action_names_official.json`.

Usage:
    python scripts/dmgtext_official_map.py            # write the draft + a confidence summary
    python scripts/dmgtext_official_map.py --show 0.5 # also print suggestions below this score
"""
from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'scripts'))
import dmgtext_actions as actions  # noqa: E402

OFFICIAL = ROOT / 'data/_official_names.json'
DRAFT = ROOT / 'data/action_names_official.draft.json'

# HDP table -> weapon-controls prefix, from `weapon_names.json` (`controls`).  we05 is an unused
# weapon slot in MHGU 1.4.0; we06 is the Light Bowgun and ships no pl_we06_hitdata table, so
# neither contributes rows to the action catalog.
WEAPON_CODES = {key: info['controls'] for key, info in actions.load_weapons().items()
                if info.get('controls')}
STOP = {'the', 'a', 'of', 'and', 'to', 'in', 'on', 'with', 'only', 'state', 'valor', 'lvl', 'lv'}


def normalize(text: str) -> set[str]:
    text = text.lower()
    text = re.sub(r'\([^)]*\)', ' ', text)
    text = re.sub(r'\b(?:i{1,3}|iv|v|lv\.?\s*\d+)\b', ' ', text)
    tokens = re.findall(r'[a-z]+', text)
    return {t for t in tokens if t not in STOP}


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('--show', type=float, default=None,
                        help='print suggestions at or below this score, for review')
    parser.add_argument('--min-score', type=float, default=0.4)
    args = parser.parse_args()

    official = json.loads(OFFICIAL.read_text(encoding='utf-8'))
    by_weapon: dict[str, list[dict]] = {}
    for entry in official:
        if entry['kind'] == 'combotitle':
            continue
        by_weapon.setdefault(entry['weapon'], []).append(entry)
    generic = by_weapon.get('*', [])

    rows = actions.usable_rows(actions.build())
    labels = actions.load_labels()
    draft: dict[str, dict] = {}
    buckets = {'exact': 0, 'good': 0, 'weak': 0, 'none': 0}
    weak: list[tuple[float, str, str, str]] = []

    seen: set[str] = set()
    for row in rows:
        name = row['display']
        if name in seen:
            continue
        seen.add(name)
        code = WEAPON_CODES.get(row['weapon'])
        candidates = list(by_weapon.get(code, [])) + generic
        want = normalize(name)
        best, best_score = None, 0.0
        for entry in candidates:
            have = normalize(entry['en'])
            if not want or not have:
                continue
            score = len(want & have) / max(len(want), len(have))
            if score > best_score:
                best, best_score = entry, score
        if best is None or best_score < args.min_score:
            buckets['none'] += 1
            continue
        en = ' '.join(best['en'].replace('\r', ' ').replace('\n', ' ').split())
        sc = best['sc'].replace('\r', '').replace('\n', '')
        draft[name] = {'en': en, 'sc': sc, 'source': f"{best['weapon']}/{best['kind']}/{best['index']}"}
        if best_score >= 0.999:
            buckets['exact'] += 1
        elif best_score >= 0.7:
            buckets['good'] += 1
        else:
            buckets['weak'] += 1
            weak.append((best_score, name, en, sc))
    DRAFT.write_text(json.dumps(draft, ensure_ascii=False, indent=1) + '\n', encoding='utf-8')
    print(f'草稿 {len(draft)} 条 / 共 {len(seen)} 个名字 -> {DRAFT.relative_to(ROOT)}')
    print(f'  完全一致 {buckets["exact"]}  相似 {buckets["good"]}  勉强 {buckets["weak"]}  '
          f'无候选 {buckets["none"]}')
    if args.show is not None:
        print(f'--- 分数 ≤ {args.show} 的建议 ---')
        for score, name, en, sc in sorted(weak):
            if score <= args.show:
                print(f'  {score:.2f}  {name!r} -> {en!r} / {sc}')


if __name__ == '__main__':
    main()
