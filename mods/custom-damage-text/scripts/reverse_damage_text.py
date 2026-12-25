"""Read-only NRO analysis for the supplied MHGU damage-text plugin.

Offsets in the reports are relative to the plugin, not to the game main module.
The NRO source is never modified. Capstone is needed only for disassembly.
"""
from __future__ import annotations

import argparse
import csv
import hashlib
import json
import re
import struct
from dataclasses import asdict, dataclass
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
DEFAULT_NRO = ROOT / 'original/damage_text_original.nro'
DEFAULT_OUTPUT = ROOT / 'reverse'
SOURCE_SHA256 = 'f4c9d57e064cdf15a5e6ebebe7d97e87fe5644359078aa2313ffe7488e3aaea4'
TAG_NAMES = {
    0: 'DT_NULL', 2: 'DT_PLTRELSZ', 3: 'DT_PLTGOT', 4: 'DT_HASH',
    5: 'DT_STRTAB', 6: 'DT_SYMTAB', 10: 'DT_STRSZ', 11: 'DT_SYMENT',
    12: 'DT_INIT', 13: 'DT_FINI', 17: 'DT_REL', 18: 'DT_RELSZ',
    19: 'DT_RELENT', 20: 'DT_PLTREL', 22: 'DT_TEXTREL', 23: 'DT_JMPREL',
    25: 'DT_INIT_ARRAY', 26: 'DT_FINI_ARRAY', 27: 'DT_INIT_ARRAYSZ',
    28: 'DT_FINI_ARRAYSZ', 0x6FFFFFFA: 'DT_RELCOUNT',
}
RELOCATION_NAMES = {2: 'R_ARM_ABS32', 21: 'R_ARM_GLOB_DAT',
                    22: 'R_ARM_JUMP_SLOT', 23: 'R_ARM_RELATIVE'}


def require(condition: bool, message: str) -> None:
    if not condition:
        raise ValueError(message)


def hex32(value: int) -> str:
    return f'0x{value:08X}'


@dataclass(frozen=True)
class Symbol:
    index: int
    name: str
    value: int
    size: int
    info: int
    other: int
    section: int

    @property
    def defined(self) -> bool:
        return self.section != 0


@dataclass(frozen=True)
class Relocation:
    table: str
    entry_offset: int
    offset: int
    kind: int
    symbol_index: int
    symbol_name: str
    addend: int


class Nro:
    def __init__(self, data: bytes):
        self.data = data
        require(len(data) >= 0x80, 'NRO header is truncated')
        require(data[0x10:0x14] == b'NRO0', 'Not an NRO0 image')
        self.size = self.u32(0x18)
        require(0x80 <= self.size <= len(data), 'Invalid NRO image size')
        self.segments = {}
        previous_end = 0
        for index, name in enumerate(('text', 'rodata', 'data')):
            start, size = self.unpack('<II', 0x20 + index * 8)
            require(start >= previous_end, f'{name}: overlapping segments')
            require(start + size <= self.size, f'{name}: segment exceeds NRO size')
            self.segments[name] = (start, size)
            previous_end = start + size
        require(self.segments['text'][0] == 0, 'Expected a flat image with text at zero')
        self.bss_size = self.u32(0x38)
        self.build_id = data[0x40:0x60].hex().upper()
        self.mod0 = self.u32(4)
        require(self.read(self.mod0, 4) == b'MOD0', 'Invalid MOD0 pointer/magic')
        self.dynamic_offset = self.mod0 + self.u32(self.mod0 + 4)
        self.bss_start = self.mod0 + self.u32(self.mod0 + 8)
        self.bss_end = self.mod0 + self.u32(self.mod0 + 12)
        require(self.bss_start >= previous_end, 'MOD0 BSS overlaps a loadable segment')
        require(self.bss_end >= self.bss_start, 'Invalid MOD0 BSS range')
        require(self.bss_end <= self.bss_start + self.bss_size, 'MOD0 BSS exceeds NRO allocation')
        self.runtime_module = self.mod0 + self.u32(self.mod0 + 24)
        self.tags = {}
        self.dynamic_entries = []
        for index in range(256):
            offset = self.dynamic_offset + index * 8
            tag, value = self.unpack('<II', offset)
            self.dynamic_entries.append({'offset': offset, 'tag': tag, 'value': value,
                                         'name': TAG_NAMES.get(tag, hex32(tag))})
            if tag == 0:
                break
            require(tag not in self.tags, f'Duplicate dynamic tag {hex32(tag)}')
            self.tags[tag] = value
        else:
            raise ValueError('Unterminated dynamic table')
        require(all(tag in self.tags for tag in (4, 5, 6, 10, 11)), 'Missing ELF dynamic metadata')
        require(self.tags[11] == 16, 'Expected Elf32_Sym entries')
        self.read(self.tags[5], self.tags[10])
        buckets, chains = self.unpack('<II', self.tags[4])
        require(chains <= self.size // 16, 'Unreasonable dynamic symbol count')
        self.read(self.tags[4], 8 + 4 * (buckets + chains))
        self.symbols = []
        for index in range(chains):
            name, value, size, info, other, section = self.unpack('<IIIBBH', self.tags[6] + index * 16)
            require(name < self.tags[10], 'Symbol name offset exceeds DT_STRSZ')
            text = self.cstring(self.tags[5] + name, self.tags[5] + self.tags[10])
            if section:
                require(value + size <= self.bss_end, f'Defined symbol outside module: {text}')
            self.symbols.append(Symbol(index, text, value, size, info, other, section))
        self.relocations = []
        for table, start_tag, size_tag in (('rel.dyn', 17, 18), ('rel.plt', 23, 2)):
            if start_tag not in self.tags:
                continue
            require(size_tag in self.tags, f'{table}: missing size tag')
            start, size = self.tags[start_tag], self.tags[size_tag]
            require(size % 8 == 0, f'{table}: invalid Elf32_Rel size')
            self.read(start, size)
            for offset in range(start, start + size, 8):
                target, info = self.unpack('<II', offset)
                index, kind = info >> 8, info & 255
                require(index < len(self.symbols), 'Relocation symbol index out of range')
                require(target + 4 <= self.bss_end, 'Relocation target outside module')
                addend = self.u32(target) if target + 4 <= self.size else 0
                self.relocations.append(Relocation(table, offset, target, kind, index,
                                                   self.symbols[index].name, addend))
        self.relocations_by_target = {rel.offset: rel for rel in self.relocations}

    def read(self, offset: int, size: int) -> bytes:
        require(offset >= 0 and size >= 0 and offset + size <= len(self.data),
                f'File range out of bounds: {hex32(offset)} + {hex32(size)}')
        return self.data[offset:offset + size]

    def unpack(self, fmt: str, offset: int) -> tuple:
        return struct.unpack(fmt, self.read(offset, struct.calcsize(fmt)))

    def u32(self, offset: int) -> int:
        return self.unpack('<I', offset)[0]

    def cstring(self, offset: int, end: int | None = None) -> str:
        end = self.size if end is None else end
        source = self.read(offset, end - offset)
        terminator = source.find(b'\0')
        require(terminator >= 0, f'Unterminated C string at {hex32(offset)}')
        return source[:terminator].decode('utf-8')

    def metadata(self) -> dict:
        return {
            'format': 'NRO0/ELF32 dynamic metadata', 'architecture': 'ARM little-endian',
            'pointer_size': 4, 'source_size': len(self.data), 'image_size': self.size,
            'sha256': hashlib.sha256(self.data).hexdigest(), 'build_id': self.build_id,
            'address_basis': 'plugin-relative, NOT game-main-relative',
            'segments': {name: {'offset': offset, 'size': size, 'offset_hex': hex32(offset)}
                         for name, (offset, size) in self.segments.items()},
            'mod0': self.mod0, 'dynamic_offset': self.dynamic_offset,
            'bss_start': self.bss_start, 'bss_end': self.bss_end,
            'bss_size_allocated': self.bss_size, 'runtime_module': self.runtime_module,
            'dynamic_entries': self.dynamic_entries,
            'symbol_count': len(self.symbols), 'relocation_count': len(self.relocations),
        }

    def describe_address(self, offset: int) -> str:
        rel = self.relocations_by_target.get(offset)
        if rel:
            if rel.symbol_name:
                return f'GOT/relocation -> {rel.symbol_name}'
            if rel.kind == 23:
                return f'relocated pointer -> plugin+{hex32(rel.addend)}'
        if self.bss_start <= offset < self.bss_end:
            return f'BSS+{hex32(offset - self.bss_start)}'
        if 0 <= offset < self.size:
            match = re.match(rb'[\x20-\x7e]{4,100}', self.data[offset:offset + 100])
            if match:
                return repr(match.group().decode('ascii'))
        return ''


def disassemble(nro: Nro, start: int, end: int) -> str:
    from capstone import Cs, CS_ARCH_ARM, CS_MODE_ARM, CS_MODE_LITTLE_ENDIAN
    from capstone.arm import (ARM_OP_IMM, ARM_OP_MEM, ARM_OP_REG, ARM_REG_PC,
                              ARM_REG_R0, ARM_REG_R1, ARM_REG_R2, ARM_REG_R3, ARM_REG_IP)

    cs = Cs(CS_ARCH_ARM, CS_MODE_ARM | CS_MODE_LITTLE_ENDIAN)
    cs.detail = True
    cs.skipdata = True
    labels = {symbol.value: symbol.name for symbol in nro.symbols if symbol.defined and symbol.name}
    plt = [rel for rel in nro.relocations if rel.kind == 22]
    # Standard three-instruction ARM PLT stubs; verify each candidate GOT target.
    for offset in range(0x80, nro.segments['text'][1] - 12, 4):
        a, b, c = nro.unpack('<III', offset)
        if a == 0xE28FC600 and b == 0xE28CCA07 and c & 0xFFFFF000 == 0xE5BCF000:
            got = offset + 8 + 0x7000 + (c & 0xFFF)
            rel = nro.relocations_by_target.get(got)
            if rel and rel in plt:
                labels[offset] = f'{rel.symbol_name}@plt'
    lines = ['; ARM-mode linear sweep: literal pools / data may decode as instructions.',
             '; PC-relative comments are local observations, not a full data-flow proof.']
    known = {}
    for insn in cs.disasm(nro.read(start, end - start), start):
        if insn.address in labels:
            lines.append(f'\n{labels[insn.address]}:')
        comments = []
        if insn.id:
            ops = insn.operands
            if insn.mnemonic.startswith(('b', 'bl')) and ops and ops[0].type == ARM_OP_IMM:
                target = ops[0].imm
                if target in labels:
                    comments.append(labels[target])
            if insn.mnemonic.startswith('vldr') and len(ops) == 2 and ops[1].type == ARM_OP_MEM:
                mem = ops[1].mem
                literal = insn.address + 8 + mem.disp if mem.base == ARM_REG_PC else None
                double = insn.op_str.startswith('d')
                if literal is not None and 0 <= literal <= nro.size - (8 if double else 4):
                    value = nro.unpack('<d' if double else '<f', literal)[0]
                    comments.append(f'[{hex32(literal)}]={value!r}')
            elif insn.mnemonic.startswith('ldr') and len(ops) == 2 and ops[1].type == ARM_OP_MEM:
                mem = ops[1].mem
                literal = None
                if mem.base == ARM_REG_PC:
                    if not mem.index:
                        literal = insn.address + 8 + mem.disp
                    elif mem.index in known:
                        literal = (insn.address + 8 + known[mem.index] + mem.disp) & 0xFFFFFFFF
                if literal is not None and 0 <= literal <= nro.size - 4:
                    value = nro.u32(literal)
                    comments.append(f'[{hex32(literal)}]={hex32(value)}')
                    description = nro.describe_address(literal)
                    if description:
                        comments.append(description)
                    if ops[0].type == ARM_OP_REG:
                        known[ops[0].reg] = value
            elif insn.mnemonic.startswith('add') and len(ops) == 3 and ops[0].type == ARM_OP_REG:
                if ops[1].type == ARM_OP_REG and ops[1].reg == ARM_REG_PC:
                    value = None
                    if ops[2].type == ARM_OP_REG:
                        value = known.get(ops[2].reg)
                    elif ops[2].type == ARM_OP_IMM:
                        value = ops[2].imm
                    if value is not None:
                        target = (insn.address + 8 + value) & 0xFFFFFFFF
                        known[ops[0].reg] = target
                        comments.append(f'plugin+{hex32(target)}')
                        description = nro.describe_address(target)
                        if description:
                            comments.append(description)
            elif insn.mnemonic == 'movw' and len(ops) == 2:
                known[ops[0].reg] = ops[1].imm
            elif insn.mnemonic == 'movt' and len(ops) == 2 and ops[0].reg in known:
                value = (known[ops[0].reg] & 0xFFFF) | (ops[1].imm << 16)
                known[ops[0].reg] = value
                comments.append(f'constant={hex32(value)}')
                as_float = struct.unpack('<f', struct.pack('<I', value))[0]
                if 1e-6 < abs(as_float) < 1e7:
                    comments.append(f'f32={as_float!r}')
            elif insn.mnemonic in ('b', 'bx', 'pop'):
                known.clear()
            if insn.mnemonic in ('bl', 'blx'):
                for register in (ARM_REG_R0, ARM_REG_R1, ARM_REG_R2, ARM_REG_R3, ARM_REG_IP):
                    known.pop(register, None)
        suffix = ' ; ' + '; '.join(comments) if comments else ''
        word = insn.bytes.hex(' ')
        lines.append(f'{insn.address:08X}: {word:<11} {insn.mnemonic:<10} {insn.op_str}{suffix}')
    return '\n'.join(lines) + '\n'


def write_tsv(path: Path, fields: list[str], rows) -> None:
    with path.open('w', encoding='utf-8', newline='') as stream:
        writer = csv.DictWriter(stream, fieldnames=fields, delimiter='\t')
        writer.writeheader()
        writer.writerows(rows)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--nro', type=Path, default=DEFAULT_NRO)
    parser.add_argument('--output', type=Path, default=DEFAULT_OUTPUT)
    parser.add_argument('--range', action='append', default=[], metavar='START:END',
                        help='Print a plugin-relative ARM disassembly range (hex)')
    parser.add_argument('--no-disassembly', action='store_true')
    args = parser.parse_args()
    nro = Nro(args.nro.read_bytes())
    if args.range:
        for span in args.range:
            start, end = (int(value, 16) for value in span.split(':'))
            require(0 <= start < end <= nro.segments['text'][1], 'Range exceeds plugin text')
            print(disassemble(nro, start, end), end='')
        return
    source = args.nro.resolve()
    output = args.output.resolve()
    require(source != output and source not in output.parents, 'Output must not be the NRO path')
    output.mkdir(parents=True, exist_ok=True)
    (output / 'metadata.json').write_text(json.dumps(nro.metadata(), indent=2) + '\n', encoding='utf-8')
    write_tsv(output / 'symbols.tsv', list(asdict(nro.symbols[0])), (asdict(sym) for sym in nro.symbols))
    rel_rows = []
    for rel in nro.relocations:
        row = asdict(rel)
        row['kind_name'] = RELOCATION_NAMES.get(rel.kind, str(rel.kind))
        rel_rows.append(row)
    if rel_rows:
        write_tsv(output / 'relocations.tsv', list(rel_rows[0]), rel_rows)
    string_rows = ({'offset': hex32(match.start()), 'text': match.group().decode('ascii')}
                   for match in re.finditer(rb'[\x20-\x7e]{5,}', nro.data))
    write_tsv(output / 'strings_ascii.tsv', ['offset', 'text'], string_rows)
    if not args.no_disassembly:
        (output / 'plugin_arm.asm').write_text(disassemble(nro, 0x80, nro.segments['text'][1]), encoding='utf-8')
    print(f'NRO SHA-256: {hashlib.sha256(nro.data).hexdigest()}')
    print(f'Symbols: {len(nro.symbols)}, relocations: {len(nro.relocations)}')
    print(f'Analysis written to {output}')


if __name__ == '__main__':
    main()
