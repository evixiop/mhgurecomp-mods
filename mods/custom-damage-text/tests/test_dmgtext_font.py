"""Native font parsing, contour topology, coverage and local TTF conversion."""
import argparse
import contextlib
import io
import math
from pathlib import Path
import struct
import sys
import tempfile
import unittest

import numpy as np
from fontTools.ttLib import TTFont

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'scripts'))
import dmgtext_font as fonts
import mhgu_native_font as native


def gfd_fixture(rows, *, pages=1):
    data = bytearray(0x49 + 20 * len(rows))
    data[:4] = b'GFD\0'
    struct.pack_into('<3I', data, 0x14, 24, pages, len(rows))
    struct.pack_into('<6f', data, 0x28, 24, 24, 21, 3, 3, 2.375)
    for index, row in enumerate(rows):
        struct.pack_into('<5I', data, 0x49 + index * 20, *row)
    return bytes(data)


def glyph_row(cp, x=0, width=12, advance=12, xoff=0, yoff=0, page=0):
    e = struct.unpack('<I', struct.pack('<bbH', xoff, yoff, 0xFFFF))[0]
    return cp, page | x << 8, width | 24 << 12, advance | 24 << 12 | 20 << 24, e


def tex_fixture(alpha):
    """Independent byte-address GOB encoder, including padding in small test pages."""
    height, width = alpha.shape
    rgba = np.full((height, width, 4), 255, np.uint8)
    rgba[:, :, 3] = alpha
    bh = min(16, 1 << max(0, math.ceil(math.log2(height / 8))))
    gobs_x = (width * 4 + 63) // 64
    padded_height = math.ceil(height / (8 * bh)) * (8 * bh)
    body = bytearray(gobs_x * 64 * padded_height)
    for y in range(height):
        for xb, value in enumerate(rgba[y].reshape(-1)):
            address = ((y // (8 * bh)) * gobs_x * bh * 512 + (xb // 64) * bh * 512
                       + ((y % (8 * bh)) // 8) * 512 + ((xb % 64) // 32) * 256
                       + ((y % 8) // 2) * 64 + ((xb % 32) // 16) * 32 + (y % 2) * 16 + xb % 16)
            body[address] = int(value)
    head = bytearray(0x18)
    head[:4] = b'TEX\0'
    struct.pack_into('<I', head, 8, 1 | width << 6 | height << 19)
    head[13] = 0x07
    struct.pack_into('<I', head, 0x10, len(body))
    return bytes(head + body)


def synthetic_assets(directory):
    alpha = np.zeros((24, 64), np.uint8)
    rows = [glyph_row(ord(' '), width=6, advance=6)]
    for cp, x, width in ((ord('?'), 6, 8), (ord('0'), 14, 12), (ord('1'), 26, 12), (ord('A'), 38, 16)):
        rows.append(glyph_row(cp, x, width, width))
        alpha[4:20, x + 1:x + width - 1] = 255
        alpha[8:16, x + 3:x + width - 3] = 0
    (directory / 'font_festa.rGUIFont').write_bytes(gfd_fixture(rows))
    (directory / 'font_festa_00_HQ.rTexture').write_bytes(tex_fixture(alpha))
    return native.NativeFont(directory)


def area(points):
    return sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(points, points[1:] + points[:1])) / 2


class Formats(unittest.TestCase):
    def test_gfd_advances_are_not_texture_widths(self):
        font = native.parse_gfd(gfd_fixture([glyph_row(ord('A'), width=13, advance=12, xoff=-1, yoff=-2)]))
        glyph = font.glyphs[ord('A')]
        self.assertEqual((glyph.width, glyph.advance, glyph.baseline, glyph.x_offset, glyph.y_offset),
                         (13, 12, 20, -1, -2))
        self.assertEqual((font.size, font.ascent, font.descent), (24, 21, 3))

    def test_gfd_rejects_bad_counts_magic_pages_and_metrics(self):
        data = gfd_fixture([glyph_row(ord('A'))])
        bad_page = gfd_fixture([glyph_row(ord('A'), page=1)])
        bad_metric = bytearray(data)
        struct.pack_into('<f', bad_metric, 0x30, float('nan'))
        for bad in (data[:-1], b'BAD\0' + data[4:], bad_page, bytes(bad_metric)):
            with self.subTest(header=bad[:4]), self.assertRaises(ValueError):
                native.parse_gfd(bad)

    def test_texture_deswizzle_handles_partial_gobs(self):
        for width, height in ((1, 1), (7, 9), (17, 21), (32, 32)):
            y, x = np.indices((height, width))
            alpha = ((x * 19 + y * 7) % 256).astype(np.uint8)
            with self.subTest(size=(width, height)):
                np.testing.assert_array_equal(native.texture_alpha(tex_fixture(alpha)), alpha)

    def test_texture_rejects_truncation_non_rgba8_and_bad_offsets(self):
        data = tex_fixture(np.full((8, 16), 255, np.uint8))
        bc3, offset = bytearray(data), bytearray(data)
        bc3[13] = 0x17
        struct.pack_into('<I', offset, 0x14, 4)
        for bad in (data[:-1], b'BAD\0' + data[4:], bytes(bc3), bytes(offset)):
            with self.subTest(header=bad[:4]), self.assertRaises(ValueError):
                native.texture_alpha(bad)


class Contours(unittest.TestCase):
    def test_blank_space_has_no_outline(self):
        self.assertEqual(native.trace_contours(np.zeros((24, 6), np.uint8)), [])

    def test_holes_have_opposite_winding(self):
        alpha = np.zeros((16, 16), np.uint8)
        alpha[1:15, 1:15] = 255
        alpha[5:11, 5:11] = 0
        contours = native.trace_contours(alpha)
        self.assertEqual(len(contours), 2)
        self.assertEqual(sorted(a > 0 for a in map(area, contours)), [False, True])

    def test_disconnected_strokes_stay_disconnected(self):
        alpha = np.zeros((12, 12), np.uint8)
        alpha[1:4, 1:4] = 255
        alpha[7:10, 7:10] = 255
        contours = native.trace_contours(alpha)
        self.assertEqual(len(contours), 2)
        self.assertTrue(all(area(contour) > 0 for contour in contours))

    def test_random_coverage_closes_every_contour(self):
        rng = np.random.default_rng(727751)
        for _ in range(40):
            contours = native.trace_contours(rng.integers(0, 256, size=(8, 8), dtype=np.uint8))
            for contour in contours:
                self.assertGreaterEqual(len(contour), 3)
                self.assertTrue(np.isfinite(contour).all())


class Conversion(unittest.TestCase):
    def test_needed_characters_include_space_and_runtime_symbols(self):
        required = fonts.needed_characters()
        self.assertTrue(set(' !0123456789') <= required)
        self.assertIn('\u00b7', required)
        self.assertNotIn('\n', required)

    def test_needed_characters_include_the_name_table(self):
        required = fonts.needed_characters()
        for name in ('move_names.tsv',):
            path = fonts.ROOT / 'data' / name
            for line in path.read_text(encoding='utf-8').splitlines()[1:]:
                for field in line.split('\t'):
                    self.assertTrue(set(field) <= required, f'{name}: {field}')
        extra = ''.join(line.split('#', 1)[0]
                        for line in fonts.EXTRA_CHARS.read_text(encoding='utf-8').splitlines())
        self.assertTrue(set(extra.strip()) <= required, extra)

    def test_conversion_preserves_advances_space_and_ttf_winding(self):
        with tempfile.TemporaryDirectory(prefix='dmgtext-font-') as directory:
            path = Path(directory)
            source = synthetic_assets(path)
            output = path / 'native.ttf'
            native.build_ttf(source, set(' 01A?'), output, 'Native Test')
            with TTFont(output) as font:
                cmap = font.getBestCmap()
                self.assertEqual(set(cmap), {ord(c) for c in ' 01A?'})
                self.assertEqual(font['head'].unitsPerEm, 24 * 64)
                self.assertEqual(font['hmtx'][cmap[ord(' ')]][0], 6 * 64)
                self.assertEqual(font['glyf'][cmap[ord(' ')]].numberOfContours, 0)
                self.assertEqual(font['hmtx'][cmap[ord('0')]][0], 12 * 64)
                glyph = font['glyf'][cmap[ord('0')]]
                coordinates, ends, _flags = glyph.getCoordinates(font['glyf'])
                start, areas = 0, []
                for end in ends:
                    areas.append(area(list(coordinates[start:end + 1])))
                    start = end + 1
                self.assertEqual(sorted(a > 0 for a in areas), [False, True])

    def test_conversion_is_deterministic_and_source_is_read_only(self):
        with tempfile.TemporaryDirectory(prefix='dmgtext-font-') as directory:
            path = Path(directory)
            source = synthetic_assets(path)
            before = {p.name: p.read_bytes() for p in path.iterdir()}
            a, b = path / 'a.ttf', path / 'b.ttf'
            native.build_ttf(source, set(' 01A?'), a, 'Native Test')
            native.build_ttf(source, set(' 01A?'), b, 'Native Test')
            self.assertEqual(a.read_bytes(), b.read_bytes())
            for filename, contents in before.items():
                self.assertEqual((path / filename).read_bytes(), contents)

    def test_generic_subset_keeps_a_fixed_timestamp(self):
        source = ROOT / 'fonts/previous-name.ttf'
        if not source.is_file():
            self.skipTest('historical Noto subset is not present')
        with tempfile.TemporaryDirectory(prefix='dmgtext-font-') as directory:
            a, b = Path(directory) / 'a.ttf', Path(directory) / 'b.ttf'
            fonts.build_subset(source, a, set('0123A?'))
            fonts.build_subset(source, b, set('0123A?'))
            self.assertEqual(a.read_bytes(), b.read_bytes())

    def test_cff_source_is_converted_to_deterministic_truetype_glyf(self):
        source = ROOT / 'plugin/assets/NotoSansSC-Medium.otf'
        if not source.is_file():
            self.skipTest('NotoSansSC-Medium.otf is not present')
        with tempfile.TemporaryDirectory(prefix='dmgtext-font-') as directory:
            a, b = Path(directory) / 'a.ttf', Path(directory) / 'b.ttf'
            chars = set(' 018!斩气')
            fonts.build_subset(source, a, chars)
            fonts.build_subset(source, b, chars)
            self.assertEqual(a.read_bytes(), b.read_bytes())
            with TTFont(a) as font:
                self.assertIn('glyf', font)
                self.assertNotIn('CFF ', font)
                self.assertNotIn('CFF2', font)
                self.assertEqual(font.sfntVersion, '\x00\x01\x00\x00')
                cmap = font.getBestCmap()
                self.assertTrue({ord(c) for c in chars} <= set(cmap))
                # '0' has an outer contour and an inner hole with opposite TrueType winding.
                glyph = font['glyf'][cmap[ord('0')]]
                coordinates, ends, _flags = glyph.getCoordinates(font['glyf'])
                start, areas = 0, []
                for end in ends:
                    areas.append(area(list(coordinates[start:end + 1])))
                    start = end + 1
                self.assertEqual(sorted(v > 0 for v in areas), [False, True])

    def test_missing_glyph_fails_without_overwriting_output(self):
        with tempfile.TemporaryDirectory(prefix='dmgtext-font-') as directory:
            path = Path(directory)
            source = synthetic_assets(path)
            output = path / 'native.ttf'
            output.write_bytes(b'keep the previous font')
            with self.assertRaisesRegex(ValueError, r'U\+10FFFF'):
                native.build_ttf(source, {'\U0010ffff'}, output, 'Native Test')
            self.assertEqual(output.read_bytes(), b'keep the previous font')

    def test_check_returns_failure_for_missing_characters(self):
        with tempfile.TemporaryDirectory(prefix='dmgtext-font-') as directory:
            path = Path(directory)
            source = synthetic_assets(path)
            output = path / 'native.ttf'
            native.build_ttf(source, set(' 01A?'), output, 'Native Test')
            with contextlib.redirect_stdout(io.StringIO()), self.assertRaises(SystemExit) as error:
                fonts.cmd_check(argparse.Namespace(out=output, num_out=output))
            self.assertEqual(error.exception.code, 1)


@unittest.skipUnless(fonts.NATIVE_ASSETS.is_dir(), 'extracted native game font is not present')
class NativeGameAssets(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = native.NativeFont(fonts.NATIVE_ASSETS)

    def test_native_coverage_and_explicit_middle_dot_alias(self):
        for character in fonts.needed_characters():
            with self.subTest(codepoint=f'U+{ord(character):04X}'):
                glyph = self.source.glyph(ord(character))
                self.assertEqual(glyph.codepoint, native.ALIASES.get(ord(character), ord(character)))

    def test_outline_fidelity_against_the_game_bitmap(self):
        from PIL import Image, ImageDraw, ImageFont

        with tempfile.TemporaryDirectory(prefix='dmgtext-font-') as directory:
            output = Path(directory) / 'native.ttf'
            characters = set('0AOg\u6c14\u65a9')
            native.build_ttf(self.source, characters, output, 'Native Test')
            # FreeType otherwise keeps a Windows file handle open through temp-dir cleanup.
            font = ImageFont.truetype(io.BytesIO(output.read_bytes()), 96)
            for character in characters:
                glyph = self.source.glyph(ord(character))
                mask = self.source.mask(glyph)
                size = glyph.width * 4, glyph.height * 4
                expected = np.array(Image.fromarray(mask).resize(size, Image.Resampling.BICUBIC)) >= 128
                image = Image.new('L', size)
                ImageDraw.Draw(image).text((0, (glyph.baseline - glyph.y_offset) * 4), character,
                                          font=font, fill=255, anchor='ls')
                actual = np.array(image) >= 128
                overlap = np.count_nonzero(expected & actual) / np.count_nonzero(expected | actual)
                with self.subTest(character=character):
                    self.assertGreater(overlap, 0.88)


@unittest.skipUnless(fonts.MOD_FONT.is_file() and fonts.NUM_FONT.is_file(), 'built mod fonts are not present')
class PackagedFonts(unittest.TestCase):
    def test_names_cover_every_required_character(self):
        covered = fonts.font_codepoints(fonts.MOD_FONT)
        self.assertTrue({ord(c) for c in fonts.needed_characters()} <= covered)
        # 面向公开发布: 随包字体覆盖全部 GB2312 常用简中汉字(6,763 字)与常用标点, 玩家自由改名不缺字。
        self.assertTrue({ord(c) for c in fonts.gb2312_characters()} <= covered)
        self.assertTrue({ord(c) for c in fonts.CUSTOM_EXTRA} <= covered)

    def test_digit_font_covers_ascii(self):
        self.assertTrue(set(range(0x20, 0x7F)) <= fonts.font_codepoints(fonts.NUM_FONT))

    def test_both_fonts_are_noto_subsets(self):
        for path in (fonts.MOD_FONT, fonts.NUM_FONT):
            with self.subTest(path=path), TTFont(path) as font:
                self.assertTrue(font['name'].getDebugName(1).startswith('Noto Sans SC'))
                self.assertNotIn('fvar', font)
                self.assertIn('glyf', font)
                self.assertNotIn('CFF ', font)
                self.assertNotIn('CFF2', font)
                self.assertEqual(font.sfntVersion, '\x00\x01\x00\x00')


if __name__ == '__main__':
    unittest.main()
