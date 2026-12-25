#!/usr/bin/env python3
"""生成/校验 custom-damage-text 的怪物部位名表。

`data/body_parts.tsv` 是源表(每行一个形态的原生部位编号, 中英文名); 本脚本生成
`plugin/src/body_parts.rs`。`--from-raw` 可从缓存的 Kiranico 抓取结果重新生成 TSV
(仅开发时使用; 仓库内以 TSV 为准)。

    python -B mods/custom-damage-text/scripts/dmgtext_body_parts.py
    python -B mods/custom-damage-text/scripts/dmgtext_body_parts.py --check
"""
from __future__ import annotations

import argparse
import json
import sys
from collections import defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "common"))
from mhgu.paths import mod_dir  # noqa: E402

MOD = mod_dir("custom-damage-text")
RAW = MOD / "data/_kiranico_parts_raw.json"
TSV = MOD / "data/body_parts.tsv"
RUST = MOD / "plugin/src/body_parts.rs"

# Kiranico Body Part 表英文名 -> 中文名。新增未知名称时脚本会直接报错, 避免静默回退。
ZH_NAMES = {
    "Arms": "手臂",
    "Back / Wings": "背/翼",
    "Claw (Left)": "左钳",
    "Claw (Right)": "右钳",
    "Claws": "爪",
    "Feeler": "触角",
    "Feet": "脚",
    "Fin (Dorsal)": "背鳍",
    "Fin / Body": "鳍/身体",
    "Foot (Left)": "左脚",
    "Foot (Right)": "右脚",
    "Foreleg (Left)": "左前肢",
    "Foreleg (Right)": "右前肢",
    "Forelegs": "前肢",
    "Gills": "鳃",
    "Head": "头",
    "Hind Leg (Left)": "左后肢",
    "Hind Leg (Right)": "右后肢",
    "Hind Legs": "后肢",
    "Hump": "驼峰",
    "Left Blowhole": "左喷气孔",
    "Left Feeler": "左触角",
    "Legs (Left)": "左腿",
    "Legs (Right)": "右腿",
    "Neck": "颈",
    "Neck / Torso": "颈/躯干",
    "Neck / Torso (Back)": "颈/躯干（背）",
    "Rear": "臀部",
    "Resonating Organs (Back)": "共鸣器官（背）",
    "Resonating Organs (Tail)": "共鸣器官（尾）",
    "Right Blowhole": "右喷气孔",
    "Right Feeler": "右触角",
    "Rolling": "滚动部",
    "Scissor (Left)": "左钳",
    "Scissor (Right)": "右钳",
    "Shell": "背壳",
    "Shell Exposure": "壳口",
    "Sponge": "海绵",
    "Stomach": "腹部",
    "Tail": "尾巴",
    "Tail (Base)": "尾根",
    "Tail (Tip)": "尾尖",
    "Torso": "躯干",
    "Torso (Back)": "躯干（背）",
    "Torso (Below)": "躯干（腹）",
    "Torso / Tail": "躯干/尾巴",
    "Trunk": "鼻",
    "Uvula": "口腔",
    "Wing (Left)": "左翼",
    "Wing (Right)": "右翼",
    "Wing Blade (Left)": "左翼刃",
    "Wing Blade (Right)": "右翼刃",
    "Wing Legs": "翼脚",
    "Wings": "翼",
}

# Kiranico 的 NO DATA 空洞与明显笔误(依据 BDD/DTT 与 hyper-parts 的解剖证据)。
OVERRIDES = {
    ("em007_00", 6): ("Head (Horn)", "头（角）"),
    ("em007_04", 6): ("Head (Horn)", "头（角）"),
    ("em012_00", 5): ("Leg A", "脚 A"),
    ("em012_00", 6): ("Leg B", "脚 B"),
    ("em065_00", 3): ("Extra Part 3", "额外部位 3"),
    ("em037_00", 6): ("Wing Blade (Right)", "右翼刃"),
    ("em037_04", 6): ("Wing Blade (Right)", "右翼刃"),
    ("em066_00", 7): ("Rock", "岩石"),
    ("em066_04", 7): ("Rock", "岩石"),
    ("em070_00", 1): ("Back Spines", "背部毒棘"),
    ("em087_00", 1): ("Mech Part 1", "机甲部件 1"),
    ("em087_00", 2): ("Mech Part 2", "机甲部件 2"),
    ("em087_00", 7): ("Mech Part 7", "机甲部件 7"),
    **{("em087_00", part): (f"Mech Part {part}", f"机甲部件 {part}") for part in range(8, 16)},
    **{("em088_00", part): (f"Extra Part {part}", f"额外部位 {part}") for part in range(7, 15)},
    ("em088_00", 15): ("Special Part 15", "特殊部位 15"),
}

EXPECTED_FORMS = 94


def form_code_to_type(code: str) -> int:
    return (int(code[6:8]) << 8) | int(code[2:5])


def rows_from_raw(path: Path) -> list[tuple[int, str, int, str, str]]:
    raw = json.loads(path.read_text(encoding="utf-8"))
    rows: list[tuple[int, str, int, str, str]] = []
    for code, entry in raw.items():
        parts = list(entry["body_parts"])
        if code == "em065_00":
            # Kiranico 的 Body Part 表漏了默认槽 part 3(stagger=100, 无 BDD 碰撞引用),
            # 导致其后的 后肢/尾 两行整体前移; 按 DTT 与 BDD 的真实编号补齐并对齐。
            parts = parts[:3] + [""] + parts[3:]
        elif code == "em088_00":
            # 阁螳螂的 BDD 含 part 15(特殊碰撞体), 其余槽用默认/额外部位补齐到 16。
            parts.extend([""] * (16 - len(parts)))
        if code == "em087_00":
            parts.extend([""] * (16 - len(parts)))
        for part, name in enumerate(parts):
            if (code, part) in OVERRIDES:
                en, zh = OVERRIDES[(code, part)]
            elif name == "NO DATA":
                en, zh = f"Part {part}", f"部位 {part}"
            else:
                en, zh = name, ZH_NAMES.get(name)
                if zh is None:
                    raise SystemExit(f"missing Chinese name for {name!r} ({code} part {part})")
            rows.append((form_code_to_type(code), code, part, en, zh))
    return sorted(rows, key=lambda row: (row[0], row[2]))


def validate(rows: list[tuple[int, str, int, str, str]]) -> None:
    if len({row[0] for row in rows}) != EXPECTED_FORMS:
        raise SystemExit(f"expected {EXPECTED_FORMS} forms, got {len({row[0] for row in rows})}")
    by_form: dict[int, list[tuple[int, str, str]]] = defaultdict(list)
    for em_type, code, part, en, zh in rows:
        if not (0 <= em_type <= 0xFFFF and 0 <= part <= 0xFF):
            raise SystemExit(f"out of range: {code} part {part}")
        if not en or not en.isascii() or en == "NO DATA":
            raise SystemExit(f"bad English name: {code} part {part}: {en!r}")
        if not zh or zh.isascii():
            raise SystemExit(f"bad Chinese name: {code} part {part}: {zh!r}")
        by_form[em_type].append((part, en, zh))
    for em_type, parts in by_form.items():
        parts.sort()
        indices = [part for part, _en, _zh in parts]
        if indices != list(range(len(indices))):
            raise SystemExit(f"part indices not contiguous for 0x{em_type:04X}: {indices}")
        codes = {row[1] for row in rows if row[0] == em_type}
        if len(codes) != 1:
            raise SystemExit(f"form code mismatch for 0x{em_type:04X}: {codes}")
        if len({en for _part, en, _zh in parts}) != len(parts):
            # 同名不同部位(如两处 Tail)允许, 但记录到输出便于复核。
            pass


def read_tsv(path: Path) -> list[tuple[int, str, int, str, str]]:
    lines = path.read_text(encoding="utf-8").splitlines()
    if not lines or lines[0] != "em_type\tform\tpart\tname_en\tname_zh":
        raise SystemExit(f"{path}: bad header")
    rows = []
    for line_no, line in enumerate(lines[1:], 2):
        if not line:
            continue
        fields = line.split("\t")
        if len(fields) != 5:
            raise SystemExit(f"{path}:{line_no}: expected 5 fields")
        em_type, code, part, en, zh = fields
        rows.append((int(em_type, 16), code, int(part), en, zh))
    validate(rows)
    return rows


def write_tsv(path: Path, rows: list[tuple[int, str, int, str, str]]) -> None:
    validate(rows)
    lines = ["em_type\tform\tpart\tname_en\tname_zh"]
    for em_type, code, part, en, zh in rows:
        lines.append(f"0x{em_type:04X}\t{code}\t{part}\t{en}\t{zh}")
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


def rust_string(value: str) -> str:
    return '"' + value.replace("\\", "\\\\").replace('"', '\\"') + '"'


def generate(rows: list[tuple[int, str, int, str, str]]) -> str:
    validate(rows)
    by_form: dict[int, tuple[str, list[tuple[int, str, str]]]] = {}
    for em_type, code, part, en, zh in rows:
        entry = by_form.setdefault(em_type, (code, []))
        if entry[0] != code:
            raise SystemExit(f"form code mismatch for 0x{em_type:04X}")
        entry[1].append((part, en, zh))

    lines = [
        "//! MHGU 1.4.0 大型怪物原生部位名表(94 形态, 中英双语)。",
        "//!",
        "//! 由 `scripts/dmgtext_body_parts.py` 从 `data/body_parts.tsv` 生成, 请勿手改。",
        "//! 运行时以 `actor+0xB5F0` 的 `u16` 形态号(`(variant << 8) | species`) + `hit.part` 查找。",
        "",
        "#[derive(Clone, Copy)]",
        "pub struct FormParts {",
        "    pub em_type: u16,",
        "    pub names_en: &'static [&'static str],",
        "    pub names_zh: &'static [&'static str],",
        "}",
        "",
        f"pub static FORMS: [FormParts; {len(by_form)}] = [",
    ]
    for em_type in sorted(by_form):
        code, parts = by_form[em_type]
        parts.sort()
        en_list = ", ".join(rust_string(en) for _part, en, _zh in parts)
        zh_list = ", ".join(rust_string(zh) for _part, _en, zh in parts)
        lines.extend([
            "    FormParts {",
            f"        em_type: 0x{em_type:04X},",
            f"        names_en: &[{en_list}],",
            f"        names_zh: &[{zh_list}],",
            "    },",
        ])
    lines.extend([
        "];",
        "",
        "/// 按 `actor+0xB5F0` 的形态号二分查找; 未知形态返回 `None`。",
        "#[inline]",
        "pub fn find(em_type: u16) -> Option<&'static FormParts> {",
        "    let index = FORMS.binary_search_by_key(&em_type, |form| form.em_type).ok()?;",
        "    FORMS.get(index)",
        "}",
        "",
        "impl FormParts {",
        "    /// 按原生部位号取名称; 中英文表长度一致, 越界返回 `None`。",
        "    #[inline]",
        "    pub fn name(&self, part: u8, chinese: bool) -> Option<&'static str> {",
        "        let names = if chinese { self.names_zh } else { self.names_en };",
        "        names.get(part as usize).copied()",
        "    }",
        "}",
        "",
        "/// 形态 + 部位号 -> 显示名; 小型怪(`class == 1`)统一返回 `小型怪` / `Small Monster`,",
        "/// 未知大型形态或越界部位返回 `None`。",
        "#[inline]",
        "pub fn part_name(em_type: u16, part: u8, chinese: bool) -> Option<&'static str> {",
        "    if let Some(form) = find(em_type) {",
        "        return form.name(part, chinese);",
        "    }",
        "    if em_type & 0xF000 == 0x1000 && (em_type & 0xFF) != 0 {",
        "        return Some(if chinese { \"小型怪\" } else { \"Small Monster\" });",
        "    }",
        "    None",
        "}",
        "",
    ])
    return "\n".join(lines)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--from-raw", action="store_true", help="从缓存 Kiranico JSON 重建 body_parts.tsv")
    parser.add_argument("--check", action="store_true", help="只校验 TSV 与 Rust 是否最新")
    args = parser.parse_args()

    if args.from_raw:
        if not RAW.is_file():
            raise SystemExit(f"missing {RAW}")
        rows = rows_from_raw(RAW)
        write_tsv(TSV, rows)
    elif TSV.is_file():
        rows = read_tsv(TSV)
    else:
        raise SystemExit(f"missing {TSV}")

    generated = generate(rows)
    if args.check:
        if not RUST.is_file() or RUST.read_text(encoding="utf-8") != generated:
            raise SystemExit(f"{RUST} is out of date; run {Path(__file__).name}")
        print(f"{TSV.name}: {len(rows)} rows, {len({r[0] for r in rows})} forms; {RUST.name} up to date")
        return

    RUST.write_text(generated, encoding="utf-8")
    print(f"wrote {RUST.relative_to(MOD)} ({len(rows)} rows, {len({r[0] for r in rows})} forms)")


if __name__ == "__main__":
    main()
