"""Convert locally extracted MHGU GFD/TEX glyphs to a small, outline-based TTF.

GFD packing, Tegra deswizzling and Catmull-Rom sampling are adapted from
lick-mee/mhgu-hd-hunter-font at 0a90ce686b6e637ea01365854a379371bcfa3c07.
Those portions are MIT licensed; the notice is in
release/Custom-Damage-Text/LICENSE-HD-Hunter-Font.txt. Game glyphs are not
covered by that MIT license. This module never downloads or patches game data.
"""
from __future__ import annotations

from dataclasses import dataclass
import hashlib
import math
from pathlib import Path
import struct

import numpy as np

UPSTREAM = 'https://github.com/lick-mee/mhgu-hd-hunter-font'
UPSTREAM_COMMIT = '0a90ce686b6e637ea01365854a379371bcfa3c07'
UNITS_PER_PIXEL = 64
CONTOUR_TOLERANCE = 0.06
ALIASES = {0x00B7: 0x30FB}  # The game has a Japanese middle dot, but no U+00B7.


@dataclass(frozen=True)
class Glyph:
    codepoint: int
    page: int
    x: int
    y: int
    width: int
    height: int
    advance: int
    baseline: int
    x_offset: int
    y_offset: int


@dataclass(frozen=True)
class FontTable:
    size: int
    ascent: float
    descent: float
    page_count: int
    glyphs: dict[int, Glyph]


def parse_gfd(data: bytes) -> FontTable:
    if len(data) < 0x49 or data[:4] != b'GFD\0':
        raise ValueError('not a complete MHGU GFD font table')
    size, pages, count = struct.unpack_from('<3I', data, 0x14)
    name_length = struct.unpack_from('<I', data, 0x44)[0]
    start = 0x49 + name_length
    if start > len(data) or data[start - 1] != 0 or start + count * 20 != len(data):
        raise ValueError('GFD glyph count/name length does not match the file size')
    metrics = struct.unpack_from('<6f', data, 0x28)
    if not 1 <= size <= 256 or not 1 <= pages <= 256:
        raise ValueError('unsupported GFD font size/page count')
    if not all(math.isfinite(value) and value >= 0 for value in metrics):
        raise ValueError('invalid GFD line metrics')
    if metrics[2] + metrics[3] <= 0:
        raise ValueError('GFD has an empty line height')

    glyphs = {}
    for index in range(count):
        cp, a, b, c, e = struct.unpack_from('<5I', data, start + index * 20)
        if cp > 0x10FFFF or 0xD800 <= cp <= 0xDFFF or (a & 0xFF) >= pages:
            raise ValueError(f'invalid GFD glyph {index}')
        xoff, yoff = struct.unpack('<bb', struct.pack('<I', e)[:2])
        glyph = Glyph(cp, a & 0xFF, (a >> 8) & 0xFFF, a >> 20,
                      b & 0xFFF, (b >> 12) & 0xFFF, c & 0xFFF, c >> 24, xoff, yoff)
        # Vanilla has three duplicate Unicode entries; the first is deterministic.
        glyphs.setdefault(cp, glyph)
    return FontTable(size, metrics[2], metrics[3], pages, glyphs)


def _block_height(height: int) -> int:
    bh = 1
    while bh < 16 and bh * 8 < height:
        bh *= 2
    return bh


def deswizzle(data: bytes, width: int, height: int, bpp: int = 4) -> bytes:
    """Decode a Tegra block-linear mip, including partial GOBs and row padding."""
    if width <= 0 or height <= 0 or bpp <= 0:
        raise ValueError('invalid texture dimensions')
    row_bytes = width * bpp
    bh = _block_height(height)
    gobs_x = (row_bytes + 63) // 64
    padded_rows = ((height + 8 * bh - 1) // (8 * bh)) * 8 * bh
    if len(data) < gobs_x * 64 * padded_rows:
        raise ValueError('truncated block-linear texture mip')
    out = bytearray(row_bytes * height)
    for y in range(height):
        base = ((y // (8 * bh)) * gobs_x * bh * 512
                + ((y % (8 * bh)) // 8) * 512
                + ((y % 8) // 2) * 64 + (y % 2) * 16)
        for xb in range(0, row_bytes, 16):
            address = (base + (xb // 64) * bh * 512 + ((xb % 64) // 32) * 256
                       + ((xb % 32) // 16) * 32)
            length = min(16, row_bytes - xb)
            offset = y * row_bytes + xb
            out[offset:offset + length] = data[address:address + length]
    return bytes(out)


def texture_alpha(data: bytes) -> np.ndarray:
    """Read mip 0 of an original RGBA8 font page, rejecting other TEX formats."""
    if len(data) < 0x18 or data[:4] != b'TEX\0':
        raise ValueError('not a complete MHGU TEX texture')
    packed = struct.unpack_from('<I', data, 8)[0]
    mips, width, height = packed & 63, (packed >> 6) & 0x1FFF, packed >> 19
    size = struct.unpack_from('<I', data, 0x10)[0]
    header = 0x14 + 4 * mips
    if not mips or not width or not height or header + size != len(data):
        raise ValueError('invalid TEX dimensions/mip count/payload size')
    if data[13] != 0x07:
        raise ValueError('use original RGBA8 font pages (BC3/HD-pack TEX is not supported)')
    offsets = list(struct.unpack_from(f'<{mips}I', data, 0x14)) + [size]
    if offsets[0] != 0 or any(a >= b for a, b in zip(offsets, offsets[1:])):
        raise ValueError('invalid TEX mip offsets')
    pixels = deswizzle(data[header:header + offsets[1]], width, height)
    return np.frombuffer(pixels, np.uint8).reshape(height, width, 4)[:, :, 3].copy()


def _cr(t: float) -> np.ndarray:
    return np.array([(-t ** 3 + 2 * t ** 2 - t) / 2,
                     (3 * t ** 3 - 5 * t ** 2 + 2) / 2,
                     (-3 * t ** 3 + 4 * t ** 2 + t) / 2,
                     (t ** 3 - t ** 2) / 2], dtype=np.float32)


W_EVEN, W_ODD = _cr(0.75), _cr(0.25)


def _up_axis0(a: np.ndarray) -> np.ndarray:
    padded = np.pad(a, ((2, 2), (0, 0)))
    n = a.shape[0]
    even = sum(W_EVEN[i] * padded[i:i + n] for i in range(4))
    odd = sum(W_ODD[i] * padded[i + 1:i + 1 + n] for i in range(4))
    out = np.empty((2 * n, a.shape[1]), dtype=np.float32)
    out[0::2], out[1::2] = even, odd
    return out


def upscale_coverage(alpha: np.ndarray) -> np.ndarray:
    """The upstream per-glyph 2x cubic field, before steepening its edge ramp."""
    a = np.asarray(alpha, dtype=np.float32) / 255.0
    if a.ndim != 2:
        raise ValueError('glyph coverage must be a 2D mask')
    return _up_axis0(_up_axis0(a).T).T


def _simplify_open(points: list[tuple[float, float]], tolerance: float) -> list:
    if len(points) <= 2:
        return points
    p = np.asarray(points)
    a, b = p[0], p[-1]
    line = b - a
    length2 = float(line @ line)
    t = np.clip(((p - a) @ line) / length2, 0, 1) if length2 else np.zeros(len(p))
    distances = np.sum((p - (a + t[:, None] * line)) ** 2, axis=1)
    index = int(np.argmax(distances))
    if distances[index] <= tolerance ** 2:
        return [points[0], points[-1]]
    return (_simplify_open(points[:index + 1], tolerance)[:-1]
            + _simplify_open(points[index:], tolerance))


def _simplify_closed(points: list[tuple[float, float]], tolerance: float) -> list:
    if len(points) < 4 or tolerance <= 0:
        return points
    p = np.asarray(points)
    split = int(np.argmax(np.sum((p - p[0]) ** 2, axis=1)))
    return (_simplify_open(points[:split + 1], tolerance)[:-1]
            + _simplify_open(points[split:] + points[:1], tolerance)[:-1])


def trace_contours(alpha: np.ndarray, tolerance: float = CONTOUR_TOLERANCE) -> list[list[tuple[float, float]]]:
    """Trace closed 50%-coverage contours in original-pixel coordinates.

    Ink stays on the left in image coordinates, hence on the right after the
    TTF Y flip. Outer contours and counters therefore have opposite windings.
    """
    field = np.pad(upscale_coverage(alpha), 1)
    links, positions = {}, {}
    pairs = {1: [(0, 3)], 2: [(1, 0)], 3: [(1, 3)], 4: [(2, 1)],
             6: [(2, 0)], 7: [(2, 3)], 8: [(3, 2)], 9: [(0, 2)],
             11: [(1, 2)], 12: [(3, 1)], 13: [(0, 1)], 14: [(3, 0)]}
    high = field > 0.5
    cells = (high[:-1, :-1].astype(np.uint8) + 2 * high[:-1, 1:]
             + 4 * high[1:, 1:] + 8 * high[1:, :-1])
    ys, xs = np.nonzero((cells != 0) & (cells != 15))
    for y, x in zip(ys.tolist(), xs.tolist()):
        values = [float(field[y, x]), float(field[y, x + 1]),
                  float(field[y + 1, x + 1]), float(field[y + 1, x])]
        case = int(cells[y, x])
        if case in (5, 10):
            # Asymptotic decider for a bilinear saddle; ties keep ink islands separate.
            q = (values[0] - 0.5) * (values[2] - 0.5) - (values[1] - 0.5) * (values[3] - 0.5)
            connected = q > 0 if case == 5 else q < 0
            segments = ([(0, 1), (2, 3)] if connected else [(0, 3), (2, 1)]) if case == 5 else (
                [(3, 0), (1, 2)] if connected else [(1, 0), (3, 2)])
        else:
            segments = pairs[case]
        keys = [(0, y, x), (1, y, x + 1), (0, y + 1, x), (1, y, x)]
        endpoints = [((x, y), (x + 1, y), values[0], values[1]),
                     ((x + 1, y), (x + 1, y + 1), values[1], values[2]),
                     ((x, y + 1), (x + 1, y + 1), values[3], values[2]),
                     ((x, y), (x, y + 1), values[0], values[3])]
        for begin, end in segments:
            if keys[begin] in links:
                raise ValueError('non-manifold glyph contour')
            links[keys[begin]] = keys[end]
            for edge in (begin, end):
                if keys[edge] not in positions:
                    a, b, va, vb = endpoints[edge]
                    t = (0.5 - va) / (vb - va)
                    positions[keys[edge]] = ((a[0] + t * (b[0] - a[0])) / 2 - 0.25,
                                            (a[1] + t * (b[1] - a[1])) / 2 - 0.25)

    contours = []
    while links:
        start = next(iter(links))
        key, points = start, []
        while key in links:
            points.append(positions[key])
            key = links.pop(key)
        if key != start:
            raise ValueError('open glyph contour')
        points = _simplify_closed(points, tolerance)
        if len(points) >= 3:
            contours.append(points)
    return contours


class NativeFont:
    def __init__(self, assets: Path, gfd: Path | None = None):
        self.assets = Path(assets)
        self.gfd_path = gfd or self.assets / 'font_festa.rGUIFont'
        raw = self.gfd_path.read_bytes()
        self.table = parse_gfd(raw)
        self.gfd_sha256 = hashlib.sha256(raw).hexdigest()
        self.pages: dict[int, np.ndarray] = {}
        self.page_hashes: dict[int, str] = {}

    def glyph(self, cp: int) -> Glyph:
        if cp not in self.table.glyphs:
            cp = ALIASES.get(cp, cp)
        if cp not in self.table.glyphs:
            raise ValueError(f'native font has no glyph for U+{cp:04X}')
        return self.table.glyphs[cp]

    def mask(self, glyph: Glyph) -> np.ndarray:
        if glyph.page not in self.pages:
            path = self.assets / f'font_festa_{glyph.page:02d}_HQ.rTexture'
            raw = path.read_bytes()
            self.pages[glyph.page] = texture_alpha(raw)
            self.page_hashes[glyph.page] = hashlib.sha256(raw).hexdigest()
        page = self.pages[glyph.page]
        if glyph.x + glyph.width > page.shape[1] or glyph.y + glyph.height > page.shape[0]:
            raise ValueError(f'out-of-bounds GFD glyph U+{glyph.codepoint:04X}')
        return page[glyph.y:glyph.y + glyph.height, glyph.x:glyph.x + glyph.width]

    def source_report(self) -> dict:
        return {'gfd': self.gfd_path.name, 'gfd_sha256': self.gfd_sha256,
                'page_sha256': {f'{page:02d}': sha for page, sha in sorted(self.page_hashes.items())},
                'upstream': UPSTREAM, 'upstream_commit': UPSTREAM_COMMIT,
                'sampling': 'per-glyph Catmull-Rom 2x, 50% contour, quadratic-free TTF outlines',
                'tolerance_original_px': CONTOUR_TOLERANCE}


def build_ttf(source: NativeFont, characters: set[str], output: Path, family: str) -> dict:
    from fontTools.fontBuilder import FontBuilder
    from fontTools.pens.ttGlyphPen import TTGlyphPen

    output = Path(output)
    if output.suffix.lower() != '.ttf' or output.resolve() == source.gfd_path.resolve():
        raise ValueError('output must be a .ttf file, separate from the game font source')
    codepoints = sorted({ord(c) for c in characters})
    if not codepoints:
        raise ValueError('cannot build an empty font')
    for cp in codepoints + [ord('?')]:
        source.glyph(cp)
    em = source.table.size * UNITS_PER_PIXEL
    glyf, metrics, cmap = {}, {}, {}
    order = ['.notdef'] + [f'uni{cp:04X}' for cp in codepoints]
    aliases = {}
    empty = []
    for name, cp in [('.notdef', ord('?'))] + list(zip(order[1:], codepoints)):
        glyph = source.glyph(cp)
        if glyph.codepoint != cp:
            aliases[f'U+{cp:04X}'] = f'U+{glyph.codepoint:04X}'
        mask = source.mask(glyph)
        contours = trace_contours(mask) if mask.size else []
        if not contours and not chr(cp).isspace():
            empty.append(f'U+{cp:04X}')
        pen = TTGlyphPen(None)
        for contour in contours:
            points = [(round((x + glyph.x_offset) * UNITS_PER_PIXEL),
                       round((glyph.baseline - glyph.y_offset - y) * UNITS_PER_PIXEL))
                      for x, y in contour]
            points = [p for i, p in enumerate(points) if p != points[i - 1]]
            if len(set(points)) < 3:
                continue
            pen.moveTo(points[0])
            for point in points[1:]:
                pen.lineTo(point)
            pen.closePath()
        outline = pen.glyph()
        outline.recalcBounds(None)
        glyf[name] = outline
        metrics[name] = (glyph.advance * UNITS_PER_PIXEL, outline.xMin if outline.numberOfContours else 0)
        if name != '.notdef':
            cmap[cp] = name
    if empty:
        raise ValueError(f'no visible outline for {", ".join(empty)}')

    ascent = round(source.table.ascent * UNITS_PER_PIXEL)
    descent = -round(source.table.descent * UNITS_PER_PIXEL)
    builder = FontBuilder(em, isTTF=True)
    builder.setupGlyphOrder(order)
    builder.setupCharacterMap(cmap)
    builder.setupGlyf(glyf)
    builder.setupHorizontalMetrics(metrics)
    builder.setupHorizontalHeader(ascent=ascent, descent=descent, lineGap=0)
    builder.setupOS2(version=4, sTypoAscender=ascent, sTypoDescender=descent, sTypoLineGap=0,
                     usWinAscent=max(ascent, max(g.yMax for g in glyf.values())),
                     usWinDescent=max(-descent, max(-g.yMin for g in glyf.values())), fsSelection=0xC0)
    builder.setupNameTable({'familyName': family, 'styleName': 'Regular',
                            'uniqueFontIdentifier': f'{family}-local-v1', 'fullName': family,
                            'psName': family.replace(' ', '') + '-Regular', 'version': 'Version 1.000',
                            'copyright': 'Locally converted from MHGU game glyphs. Game (c) CAPCOM.',
                            'licenseDescription': 'Game-derived glyphs; not MIT or SIL OFL. See LICENSE-Fonts.txt.'})
    builder.setupPost()
    builder.setupMaxp()
    builder.font['head'].created = builder.font['head'].modified = 2082844800
    builder.font.recalcTimestamp = False
    output.parent.mkdir(parents=True, exist_ok=True)
    builder.save(output)
    data = output.read_bytes()
    return {'file': output.name, 'family': family, 'bytes': len(data),
            'sha256': hashlib.sha256(data).hexdigest(), 'characters': len(codepoints),
            'glyphs': len(order), 'units_per_em': em, 'aliases': aliases,
            'codepoints': [f'U+{cp:04X}' for cp in codepoints]}
