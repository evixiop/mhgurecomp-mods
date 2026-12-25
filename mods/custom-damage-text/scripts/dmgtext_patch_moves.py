#!/usr/bin/env python3
"""custom_damage_text.nro 招式名修改工具(逆向研究产物, 2026-10-28)

用途: 不重新编译插件, 直接修改 NRO 内 362 条招式显示名(中文/英文)。

原理(详见 docs/ARCHITECTURE.md):
  .data 0xD0D0 起为 362 条 x 24 字节记录:
    +0x00 zh: (ptr: u32, len: u32)  中文名
    +0x08 key_lo: u32               FNV-1a64 键的低 32 位
    +0x0C key_hi: u32               键的高 32 位(表按键升序)
    +0x10 en: (ptr: u32, len: u32)  英文名
  运行时对命中对象做 FNV-1a64 求键后二分查找。只改显示名不动键, 不影响查找与排序。

做法: 新字符串写入文件内已验证无任何引用(无重定位、无 pc 相对引用)的全零区域,
      然后更新对应记录的 ptr/len。输入文件只读, 输出写新文件; 文件大小保持不变。

注意: 新名字需使用字体子集内的字符(当前原生字体覆盖 537 个字符),
      否则游戏内会缺字; 需要更多字形时应同时替换字体 TTF。

用法:
  python dmgtext_patch_moves.py dump  moves.json
  python dmgtext_patch_moves.py list  --match 升龙
  python dmgtext_patch_moves.py apply patch.json out.nro
  patch.json: {"changes": [{"index": 145, "en": "New Name"}, {"index": 145, "zh": "新名"}]}
"""
from __future__ import annotations

import argparse
import hashlib
import json
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_NRO = ROOT / 'original/damage_text_original.nro'

SOURCE_SHA256 = 'f4c9d57e064cdf15a5e6ebebe7d97e87fe5644359078aa2313ffe7488e3aaea4'
TABLE_OFF = 0xD0D0
COUNT = 362
STRIDE = 24
SENTINEL_INDEX = 181
SENTINEL_KEY = 0x887D2E02_4F5199FE  # (key_hi << 32) | key_lo, 从查表函数烘入常量验证

# 文件内已扫描确认无引用(无重定位、无 add-pc/字面量指向)的全零区域, 按顺序用作新字符串池
FREE_REGIONS = ((0xC200, 0xD000), (0xF53D, 0x10000))


class NroMoveTable:
    def __init__(self, data: bytes, label: str):
        self.label = label
        self.data = bytearray(data)
        self.sha256 = hashlib.sha256(data).hexdigest()
        self.records = []
        for i in range(COUNT):
            base = TABLE_OFF + STRIDE * i
            zp, zl, k1, k2, ep, el = struct.unpack_from('<IIIIII', self.data, base)
            self.records.append({
                'index': i, 'off': base, 'key_lo': k1, 'key_hi': k2,
                'zh_off': zp, 'zh_len': zl, 'en_off': ep, 'en_len': el,
                'zh': self._text(zp, zl), 'en': self._text(ep, el),
            })
        self._verify()

    def _text(self, off: int, size: int) -> str:
        raw = bytes(self.data[off:off + size])
        try:
            return raw.decode('utf-8')
        except UnicodeDecodeError as exc:
            raise SystemExit(f'记录字符串解码失败 @0x{off:05X}+{size}: {exc}') from None

    def _verify(self) -> None:
        keys = [(r['key_hi'] << 32) | r['key_lo'] for r in self.records]
        if keys != sorted(keys):
            raise SystemExit('表未按 64 位键升序排列, 拒绝继续(文件可能不是原版或被其它工具改过)')
        if len(set(keys)) != COUNT:
            raise SystemExit('键出现重复, 拒绝继续')
        sentinel = self.records[SENTINEL_INDEX]
        if (sentinel['key_hi'] << 32) | sentinel['key_lo'] != SENTINEL_KEY:
            raise SystemExit('哨兵校验失败: record[181] 的键与原版不符, 拒绝继续')


def allocate(pool: bytearray, blob: bytes, cursors: dict[int, int], cache: dict[bytes, int]) -> int:
    if blob in cache:
        return cache[blob]
    for idx, (lo, hi) in enumerate(FREE_REGIONS):
        cur = cursors.get(idx, lo)
        if cur + len(blob) <= hi:
            pool[cur:cur + len(blob)] = blob
            cursors[idx] = cur + len(blob)
            cache[blob] = cur
            return cur
    raise SystemExit('空闲区不足以容纳新字符串, 请缩短名字或分批修改')


def cmd_dump(args: argparse.Namespace) -> None:
    table = load(args)
    out = [
        {
            'index': r['index'],
            'en': r['en'], 'zh': r['zh'],
            'key_lo': f"0x{r['key_lo']:08X}", 'key_hi': f"0x{r['key_hi']:08X}",
        }
        for r in table.records
    ]
    args.out.write_text(json.dumps(out, ensure_ascii=False, indent=1) + '\n', encoding='utf-8')
    print(f'已导出 {len(out)} 条招式名 -> {args.out}')


def cmd_list(args: argparse.Namespace) -> None:
    table = load(args)
    shown = 0
    for r in table.records:
        if args.index is not None and r['index'] != args.index:
            continue
        if args.match and args.match not in r['en'] and args.match not in r['zh']:
            continue
        print(f"[{r['index']:>3}] {r['en']}  |  {r['zh']}")
        shown += 1
    print(f'-- 共 {shown} 条')


def cmd_apply(args: argparse.Namespace) -> None:
    table = load(args)
    spec = json.loads(args.patch.read_text(encoding='utf-8'))
    changes = spec.get('changes', spec) if isinstance(spec, dict) else spec
    if not isinstance(changes, list) or not changes:
        raise SystemExit('patch 文件必须是非空列表, 或 {"changes": [...]}')

    cursors: dict[int, int] = {}
    cache: dict[bytes, int] = {}
    edited = 0
    for change in changes:
        idx = int(change['index'])
        if not 0 <= idx < COUNT:
            raise SystemExit(f'index 越界: {idx}')
        rec = table.records[idx]
        for field, field_off in (('zh', 0x00), ('en', 0x10)):
            if field not in change or change[field] is None:
                continue
            text = str(change[field])
            if not text:
                raise SystemExit(f'index {idx} 的 {field} 为空字符串, 已中止')
            blob = text.encode('utf-8')
            if len(blob) > 512:
                raise SystemExit(f'index {idx} 的 {field} 过长({len(blob)} 字节)')
            ptr = allocate(table.data, blob, cursors, cache)
            struct.pack_into('<II', table.data, rec['off'] + field_off, ptr, len(blob))
            edited += 1
            print(f"[{idx:>3}] {field}: {rec[field]!r} -> {text!r} (str @0x{ptr:05X}, {len(blob)}B)")

    if edited == 0:
        raise SystemExit('没有实际修改')
    args.out.write_bytes(bytes(table.data))
    NroMoveTable(args.out.read_bytes(), str(args.out))  # 重新解析输出, 校验表结构完好
    print(f'完成: {edited} 处修改 -> {args.out}')
    print(f'原文件 SHA-256: {table.sha256}')
    print(f'新文件 SHA-256: {hashlib.sha256(args.out.read_bytes()).hexdigest()}')
    print('提示: 放入 mod 的 romfs/nativeNX/plugins/ 覆盖原 NRO 即可(文件名须为 custom_damage_text.nro)')


def load(args: argparse.Namespace) -> NroMoveTable:
    path = args.nro
    if not path.is_file():
        raise SystemExit(f'找不到 NRO: {path}')
    table = NroMoveTable(path.read_bytes(), str(path))
    if table.sha256 != SOURCE_SHA256 and not args.no_sha_check:
        raise SystemExit(
            f'警告: 输入文件 SHA-256 与已知原版不符\n  got      {table.sha256}\n  expected {SOURCE_SHA256}\n'
            '确认风险后可用 --no-sha-check 强制继续'
        )
    return table


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = parser.add_subparsers(dest='cmd', required=True)

    def add_common(p: argparse.ArgumentParser) -> None:
        p.add_argument('--nro', type=Path, default=DEFAULT_NRO, help='输入原版 NRO(默认: original/ 中的原版备份, 不支持重建版)')
        p.add_argument('--no-sha-check', action='store_true', help='跳过原版 SHA-256 校验')

    p_dump = sub.add_parser('dump', help='导出全部招式名 JSON')
    add_common(p_dump)
    p_dump.add_argument('out', type=Path)
    p_dump.set_defaults(func=cmd_dump)

    p_list = sub.add_parser('list', help='按条件列出招式名')
    add_common(p_list)
    p_list.add_argument('--index', type=int)
    p_list.add_argument('--match', type=str)
    p_list.set_defaults(func=cmd_list)

    p_apply = sub.add_parser('apply', help='应用 JSON 修改并输出新 NRO')
    add_common(p_apply)
    p_apply.add_argument('patch', type=Path)
    p_apply.add_argument('out', type=Path)
    p_apply.set_defaults(func=cmd_apply)

    args = parser.parse_args()
    args.func(args)


if __name__ == '__main__':
    sys.exit(main())
