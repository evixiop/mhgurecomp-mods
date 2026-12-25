#!/usr/bin/env python3
"""Build MHGU-native digit/name fonts, or subset a user-supplied outline font.

Native mode reads the user's extracted GFD/TEX files, preserving the game's
glyph shapes, advances and baseline. It does not modify resident.arc or the
game's loose font files. See mhgu_native_font.py for format/provenance details.

The generic path accepts any TTF/OTF/TTC and writes the two files the plugin needs:
`dmgtext-name.ttf` and `dmgtext-num.ttf`. With `--install` they are copied
straight into the release's `romfs/nativeNX/dmgtext/` folder.

Usage:
    python scripts/dmgtext_font.py MyFont.ttf --install
    python scripts/dmgtext_font.py MyFont.otf --install
    python scripts/dmgtext_font.py MyFont.ttf --out plugin/assets/dmgtext-name.ttf
    python scripts/dmgtext_font.py --native --preview fonts/preview.png
    python scripts/dmgtext_font.py --check
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
MOD_FONT = ROOT / 'plugin/assets/dmgtext-name.ttf'
NUM_FONT = MOD_FONT.with_name('dmgtext-num.ttf')
GAME_ROOT = Path(os.environ.get('MHGU_EXTRACTED', ROOT.parents[1] / 'extracted' / 'mhgu_1.4.0'))
NATIVE_ASSETS = GAME_ROOT / 'resources/assets/GUI/02_common/font'
FONT_REPORT = ROOT / 'fonts/build.json'
RELEASE_DMGTEXT = ROOT / 'release' / 'Custom-Damage-Text' / 'romfs' / 'nativeNX' / 'dmgtext'
CATALOG = ROOT / 'data/action_catalog.tsv'
MOVE_NAMES = ROOT / 'data/move_names.tsv'
EXACT_MOVES = ROOT / 'data/exact_moves.tsv'
EXTRA_CHARS = ROOT / 'data/font_extra.txt'
OFFICIAL = ROOT / 'data/_official_names.json'
# Symbols the names use besides ASCII and hanzi.
EXTRA = 'ⅠⅡⅢ·×'
# Extra punctuation & symbols bundled into custom outline fonts so player renames never hit □.
CUSTOM_EXTRA = '，。！？、：；（）【】「」『』《》—…·×ⅠⅡⅢⅣⅤⅥⅦⅧⅨⅩ★☆◆◇▲△'


def gb2312_characters() -> set[str]:
    """All 6,763 GB2312 Simplified Chinese hanzi (Level 1 + Level 2: 0xB0A1..0xF7FE)."""
    chars: set[str] = set()
    for row in range(0xB0, 0xF8):
        for col in range(0xA1, 0xFF):
            if row == 0xD7 and col >= 0xFA:
                continue
            try:
                ch = bytes((row, col)).decode('gb2312')
            except UnicodeDecodeError:
                continue
            if len(ch) == 1:
                chars.add(ch)
    return chars


def custom_name_characters(source_cmap: set[int] | None = None) -> set[str]:
    """Required move-table characters plus full GB2312 hanzi and common CJK symbols.

    When `source_cmap` is provided, every required character from `needed_characters()` is
    still mandatory (so missing glyphs fail loudly), while optional GB2312/symbol expansion
    includes everything present in `source_cmap`.
    """
    required = needed_characters()
    expansion = gb2312_characters() | set(CUSTOM_EXTRA)
    if source_cmap is not None:
        expansion = {c for c in expansion if ord(c) in source_cmap}
    return required | expansion

sys.path.insert(0, str(ROOT / 'scripts'))
import dmgtext_actions as actions  # noqa: E402


def needed_characters() -> set[str]:
    """Every character the move names can show: ASCII, hanzi from every name source, symbols."""
    chars = {chr(code) for code in range(0x20, 0x7F)}
    chars.update(EXTRA)
    if OFFICIAL.exists():
        for entry in json.loads(OFFICIAL.read_text(encoding='utf-8')):
            chars.update(entry.get('sc', ''))
            chars.update(entry.get('tc', ''))
            chars.update(entry.get('en', ''))
    if MOVE_NAMES.exists():
        for line in MOVE_NAMES.read_text(encoding='utf-8').splitlines()[1:]:
            fields = line.split('\t')
            if len(fields) == 4:
                chars.update(fields[2])
                chars.update(fields[3])
    if EXACT_MOVES.exists():
        for line in EXACT_MOVES.read_text(encoding='utf-8').splitlines()[1:]:
            fields = line.split('\t')
            if len(fields) == 6:
                chars.update(fields[4])
                chars.update(fields[5])
    if EXTRA_CHARS.exists():
        for line in EXTRA_CHARS.read_text(encoding='utf-8').splitlines():
            chars.update(line.split('#', 1)[0].strip())
    if CATALOG.exists():
        for line in CATALOG.read_text(encoding='utf-8').splitlines()[1:]:
            fields = line.split('\t')
            if len(fields) >= 13:
                chars.update(fields[11])
                chars.update(fields[12])
    if actions.HDP_DIR.is_dir() and actions.TEMPLATE_DIR.is_dir():
        for row in actions.usable_rows(actions.build()):
            chars.update(row['display'])
            chars.update(row['base'])
    # 插件唯一的招式表(moves.rs)里的 zh/en 字符串: 字体只需要覆盖这些名字。
    table = ROOT / 'plugin/src/moves.rs'
    if table.exists():
        for literal in re.findall(r'(?:zh|en): "([^"]*)"', table.read_text(encoding='utf-8')):
            chars.update(literal)
    # A space has no ink, but still needs a cmap entry and an advance for English names.
    return {c for c in chars if c == ' ' or not c.isspace()}


def font_codepoints(path: Path, font_number: int = 0) -> set[int]:
    from fontTools.ttLib import TTFont

    with TTFont(path, fontNumber=font_number) as font:
        return set(font.getBestCmap() or {})


def cmd_check(args: argparse.Namespace) -> None:
    from fontTools.ttLib import TTFont

    failed = False
    checks = [('names', args.out, needed_characters()),
              ('digits', args.num_out, {chr(cp) for cp in range(0x20, 0x7F)})]
    for label, path, chars in checks:
        with TTFont(path, lazy=True) as font:
            if 'glyf' not in font or 'CFF ' in font or 'CFF2' in font:
                print(f'{label}: {path} 必须是 TrueType (glyf) 轮廓 (ImGui stb_truetype 不支持 CFF/CID)')
                failed = True
        covered = font_codepoints(path)
        missing = sorted(c for c in chars if ord(c) not in covered)
        print(f'{label}: 需要 {len(chars)} 个字符, 当前字体覆盖 {len(chars) - len(missing)}')
        if missing:
            print('缺字:', repr(''.join(missing)))
            failed = True
    if failed:
        raise SystemExit(1)


def cmd_build(args: argparse.Namespace) -> None:
    """Subset any user-supplied TTF into the two font files the plugin loads."""
    from fontTools.ttLib import TTFont

    source = args.source
    if not source.is_file():
        raise ValueError(f'source font is missing: {source}')
    outputs = [args.out, args.num_out, args.report]
    if len({path.resolve() for path in outputs}) != len(outputs):
        raise ValueError('fonts and report must be different output files')
    if source.resolve() in {path.resolve() for path in outputs}:
        raise ValueError('source and output fonts must be different files')

    with (TTFont(source, fontNumber=args.font_number, lazy=True) if source.suffix.lower() == '.ttc'
          else TTFont(source, lazy=True)) as probe:
        source_cmap = set(probe.getBestCmap() or {})
    chars = needed_characters() if args.minimal else custom_name_characters(source_cmap)
    ascii_chars = {chr(cp) for cp in range(0x20, 0x7F)}

    names = build_subset(source, args.out, chars, args.font_number)
    digits = build_subset(source, args.num_out, ascii_chars, args.font_number)
    report = {
        'mode': 'custom',
        'source': {'file': source.name, 'sha256': sha256_file(source)},
        'names': names,
        'digits': digits,
        'notice': 'Subset made from a user-supplied TTF/OTF. Check that font\'s licence before redistributing.',
    }
    args.report.parent.mkdir(parents=True, exist_ok=True)
    args.report.write_text(json.dumps(report, indent=2, ensure_ascii=True) + '\n', encoding='utf-8')
    for font in (names, digits):
        print(f"wrote {font['file']}: {font['characters']} characters, {font['bytes']} bytes")
    print(f'provenance: {args.report}')

    if args.install:
        target = (args.install_release if args.install_release.is_absolute()
                  else ROOT / args.install_release)
        target.mkdir(parents=True, exist_ok=True)
        for path in (args.out, args.num_out):
            shutil.copy2(path, target / path.name)
            print(f'installed: {target / path.name}')
        if len(target.parents) < 3:
            raise ValueError(f'--install-release must be a .../romfs/nativeNX/dmgtext path: {target}')
        release_root = target.parents[2]
        shutil.copy2(args.report, release_root / 'FONT-BUILD.json')
        print(f'provenance installed: {release_root / "FONT-BUILD.json"}')
        print('next: python scripts/dmgtext_package.py --skip-build --skip-tests --keep-fonts')


def write_preview(source, name_path: Path, number_path: Path, output: Path) -> None:
    from PIL import Image, ImageDraw, ImageFont

    previous = FONT_REPORT.parent
    old_num, old_name = previous / 'previous-num.ttf', previous / 'previous-name.ttf'
    have_previous = old_num.is_file() and old_name.is_file()
    columns = 3 if have_previous else 2
    canvas = Image.new('RGB', (740 * columns, 700), '#19231e')
    draw = ImageDraw.Draw(canvas)
    labels = ['Game bitmap (nearest)', 'Native outline conversion']
    if have_previous:
        labels.append('Previous Noto subsets')
    samples = [('123 456 7890 !', 82, 174, True), ('Spirit Roundslash', 48, 302, False),
               ('气刃大回旋斩', 60, 442, False), ('斧·强变形斩', 60, 582, False)]
    label_font = ImageFont.load_default(size=22)
    small_font = ImageFont.load_default(size=17)
    for column, label in enumerate(labels):
        x = column * 740 + 36
        draw.text((x, 26), label, fill='#dfcc9f', font=label_font)
        draw.line((x, 68, x + 662, 68), fill='#63745b', width=2)
        for text, pixels, baseline, digits in samples:
            draw.line((x, baseline, x + 662, baseline), fill='#35483b')
            if column == 0:
                cursor = float(x)
                scale = pixels / source.table.size
                for character in text:
                    glyph = source.glyph(ord(character))
                    mask = source.mask(glyph)
                    if mask.size:
                        image = Image.fromarray(mask).resize((round(glyph.width * scale),
                                                              round(glyph.height * scale)), Image.Resampling.NEAREST)
                        canvas.paste('#f3eddd', (round(cursor + glyph.x_offset * scale),
                                                round(baseline + (glyph.y_offset - glyph.baseline) * scale)), image)
                    cursor += glyph.advance * scale
            else:
                path = ((old_num if digits else old_name) if column == 2
                        else (number_path if digits else name_path))
                font = ImageFont.truetype(str(path), pixels)
                draw.text((x, baseline), text, fill='#f3eddd', font=font, anchor='ls')
        draw.text((x, 646), 'Offline font comparison - not an emulator screenshot',
                  fill='#aebca8', font=small_font)
    output.parent.mkdir(parents=True, exist_ok=True)
    canvas.save(output)


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open('rb') as handle:
        for chunk in iter(lambda: handle.read(1 << 20), b''):
            digest.update(chunk)
    return digest.hexdigest()


def convert_cff_to_glyf(font, *, max_err: float = 0.5) -> None:
    """Convert CFF/CFF2 cubic outlines to TrueType quadratic `glyf` outlines.

    ImGui (both Switch Forge 2.0.0 and MHGURecomp) rasterizes fonts with stb_truetype,
    which cannot render CID-keyed CFF OpenType fonts. Converting to TrueType `glyf`
    with clockwise outer winding (`reverse_direction=True`) ensures reliable rendering
    on every target while preserving clean Noto Sans SC typography.
    """
    from fontTools.pens.cu2quPen import Cu2QuPen
    from fontTools.pens.ttGlyphPen import TTGlyphPen
    from fontTools.ttLib import newTable

    glyph_set = font.getGlyphSet()
    glyph_order = font.getGlyphOrder()
    glyf = newTable('glyf')
    glyf.glyphs = {}
    glyf.glyphOrder = glyph_order
    for name in glyph_order:
        tt_pen = TTGlyphPen(glyph_set)
        glyph_set[name].draw(Cu2QuPen(tt_pen, max_err=max_err, reverse_direction=True))
        glyph = tt_pen.glyph()
        glyph.recalcBounds(glyf)
        glyf.glyphs[name] = glyph

    for tag in ('CFF ', 'CFF2', 'VORG'):
        if tag in font:
            del font[tag]

    font.sfntVersion = '\x00\x01\x00\x00'
    font['glyf'] = glyf
    font['loca'] = newTable('loca')

    maxp = font['maxp']
    maxp.tableVersion = 0x00010000
    maxp.maxZones = 1
    maxp.maxTwilightPoints = 0
    maxp.maxStorage = 0
    maxp.maxFunctionDefs = 0
    maxp.maxInstructionDefs = 0
    maxp.maxStackElements = 0
    maxp.maxSizeOfInstructions = 0
    maxp.maxComponentElements = 0
    maxp.recalc(font)

    font['head'].indexToLocFormat = 1
    if 'post' in font:
        font['post'].formatType = 3.0


def build_subset(source: Path, output: Path, chars: set[str], font_number: int = 0) -> dict:
    """Subset an outline font to `chars`, outputting deterministic TrueType (`glyf`)."""
    from fontTools import subset
    from fontTools.ttLib import TTFont

    font = TTFont(source, fontNumber=font_number) if source.suffix.lower() == '.ttc' else TTFont(source)
    missing = sorted(c for c in chars if ord(c) not in (font.getBestCmap() or {}))
    if missing:
        font.close()
        raise ValueError(f'{source.name} is missing: ' + ''.join(missing))
    if 'fvar' in font:
        from fontTools.varLib import instancer
        font = instancer.instantiateVariableFont(font, {'wght': 400}, inplace=False)
    # Keep the source timestamp: TTFont.save() otherwise stamps head.modified with the current
    # time, so identical inputs would produce different hashes in FONT-BUILD.json.
    modified = font['head'].modified
    options = subset.Options()
    # ImGui stb_truetype only reads cmap + glyf + hmtx + kern; dropping unused GSUB/GPOS
    # features avoids bundling hundreds of unreachable vertical/alternate glyphs.
    options.layout_features = ['kern']
    options.name_IDs = ['*']
    options.notdef_outline = True
    options.recalc_bounds = True
    options.drop_tables += ['DSIG']
    subsetter = subset.Subsetter(options=options)
    subsetter.populate(text=''.join(sorted(chars)))
    subsetter.subset(font)
    if 'CFF ' in font or 'CFF2' in font:
        convert_cff_to_glyf(font)
    font['head'].modified = modified
    output.parent.mkdir(parents=True, exist_ok=True)
    font.flavor = None
    font.recalcTimestamp = False
    font.save(output)
    with TTFont(output, lazy=True) as verified:
        if 'glyf' not in verified or 'CFF ' in verified or 'CFF2' in verified:
            raise ValueError(f'{output.name} failed TrueType glyf conversion')
    covered = font_codepoints(output)
    missing = sorted(c for c in chars if ord(c) not in covered)
    family = font['name'].getDebugName(1) or ''
    glyphs = len(font.getGlyphOrder())
    font.close()
    if missing:
        raise SystemExit(1)
    return {'file': output.name, 'family': family, 'bytes': output.stat().st_size,
            'sha256': sha256_file(output), 'characters': len(chars), 'glyphs': glyphs,
            'format': 'glyf', 'aliases': {}}


def cmd_native(args: argparse.Namespace) -> None:
    chars = needed_characters()
    ascii_chars = {chr(cp) for cp in range(0x20, 0x7F)}
    outputs = [args.out, args.num_out, args.report] + ([args.preview] if args.preview else [])
    if len({path.resolve() for path in outputs}) != len(outputs):
        raise ValueError('fonts, report and preview must be different output files')

    from mhgu_native_font import NativeFont, build_ttf
    source = NativeFont(args.assets, args.gfd)
    names = build_ttf(source, chars, args.out, 'MHGU Native Names')
    digits = build_ttf(source, ascii_chars, args.num_out, 'MHGU Native Digits')

    report = {'mode': 'native', 'names': names, 'digits': digits,
              'source': source.source_report(),
              'notice': 'Locally generated game-derived glyphs. Not MIT/SIL OFL font assets.'}
    args.report.parent.mkdir(parents=True, exist_ok=True)
    args.report.write_text(json.dumps(report, indent=2, ensure_ascii=True) + '\n', encoding='utf-8')
    for font in (names, digits):
        print(f"wrote {font['file']}: {font['characters']} characters, {font['bytes']} bytes, aliases={font['aliases']}")
    print(f'provenance: {args.report}')
    if args.preview:
        write_preview(source, args.out, args.num_out, args.preview)
        print(f'preview: {args.preview}')


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('source', type=Path, nargs='?', help='outline source font (.ttf/.ttc)')
    parser.add_argument('--out', type=Path, default=MOD_FONT)
    parser.add_argument('--font-number', type=int, default=0, help='face index inside a .ttc')
    parser.add_argument('--check', action='store_true', help='validate --out and --num-out coverage (nonzero on missing glyphs)')
    parser.add_argument('--native', action='store_true', help='convert the local game GFD/TEX font to both TTFs')
    parser.add_argument('--assets', type=Path, default=NATIVE_ASSETS, help='extracted native font asset directory')
    parser.add_argument('--gfd', type=Path, help='optional loose font_festa.gfd instead of the asset GFD')
    parser.add_argument('--num-out', type=Path, default=NUM_FONT)
    parser.add_argument('--report', type=Path, default=FONT_REPORT)
    parser.add_argument('--install', action='store_true',
                        help='copy the two built fonts into the release dmgtext folder')
    parser.add_argument('--install-release', type=Path, default=RELEASE_DMGTEXT,
                        help='release dmgtext folder used by --install')
    parser.add_argument('--minimal', action='store_true',
                        help='only include the 551 move-table characters (skip GB2312 expansion)')
    parser.add_argument('--preview', type=Path, help='write an offline bitmap/outline comparison PNG')
    args = parser.parse_args()
    if sum((args.check, args.native, args.source is not None)) != 1:
        parser.error('choose exactly one of --native, --check, or a source font')
    try:
        if args.check:
            cmd_check(args)
        elif args.native:
            cmd_native(args)
        else:
            cmd_build(args)
    except (ValueError, OSError) as exc:
        parser.exit(1, f'font build failed: {exc}\n')


if __name__ == '__main__':
    sys.exit(main())
