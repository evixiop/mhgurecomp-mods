#!/usr/bin/env python3
"""toadversary-training 离线单元测试: 逆向证据核对、ARC/GMD 资源校验、字体与双语表、ELF/NRO 跨平台合规与 VFP 安全检查。"""
from __future__ import annotations

import re
import struct
import subprocess
import sys
import unittest
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "common"))
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))

from mhgu.forge_build import elf_to_nro  # noqa: E402
from mhgu.menu_font import check as check_font, table_problems  # noqa: E402
from mhgu.paths import MAIN_IMAGE, mod_dir, plugin_elf  # noqa: E402
import build_menu_font  # noqa: E402
import build_quest_assets  # noqa: E402

MOD = mod_dir("toadversary-training")
PLUGIN_SRC = MOD / "plugin/src"
RELEASE = MOD / "release/Toadversary-Training"
ROMFS = RELEASE / "romfs/nativeNX"
SHIPPED_NRO = ROMFS / "plugins/toadversary_training.nro"
GAME_RS = PLUGIN_SRC / "game.rs"
TEXT_RS = PLUGIN_SRC / "text.rs"

RECOMP_ONLY_SYMS = {
    "forge_graphics_isMenuOpen",
    "forge_graphics_isInitialized",
    "forge_input_getMouse",
    "forge_input_getMouseMove",
    "forge_input_setMouseFree",
    "forge_input_getKeybind",
    "forge_input_setKeybind",
    "forge_input_getModKeybind",
    "forge_input_getKeyPressed",
}

# 与常见高频模组的已知 Hook 点做防冲突回归断言
OTHER_MOD_HOOKS = {
    0x09D6F8: "custom-damage-text (PART_DAMAGE)",
    0x0B0870: "monster-freeze (FN_EN_SPEED)",
    0x0A59FC: "monster-freeze (AI_ACT)",
    0x0A8138: "monster-freeze (APPLY_POS)",
    0x0A8724: "monster-freeze (LOOKAT)",
    0x0BCE6C: "monster-move-control (set_rage)",
    0x0CA41C: "hyper-parts (DouMouKa selector)",
    0x54AF8C: "all-rotating-quests (is_quest_unlocked)",
    0xB8909C: "custom-damage-text (VIEW_RENDER)",
    0x885844: "custom-damage-text (CAMERA_SUBMIT)",
}


def parse_consts(src: str) -> dict[str, int]:
    return {
        m.group(1): int(m.group(2).replace("_", ""), 16)
        for m in re.finditer(r"pub const (\w+):\s*u32\s*=\s*(0x[0-9A-Fa-f_]+);", src)
    }


def parse_evidence_pairs(src: str, array_name: str, consts: dict[str, int]) -> list[tuple[str, int, int, int]]:
    block = src.split(f"pub const {array_name}", 1)[1].split("];", 1)[0]
    out = []
    for m in re.finditer(r"\((\w+),\s*(0x[0-9A-Fa-f_]+),\s*(0x[0-9A-Fa-f_]+)\)", block):
        name = m.group(1)
        out.append((name, consts[name], int(m.group(2), 16), int(m.group(3), 16)))
    return out


class TestToadversaryTraining(unittest.TestCase):
    def test_evidence_matches_mhgu_1_4_0_main(self):
        if not MAIN_IMAGE.is_file():
            self.skipTest(f"缺少解包镜像 {MAIN_IMAGE}")
        mem = MAIN_IMAGE.read_bytes()
        src = GAME_RS.read_text(encoding="utf-8")
        consts = parse_consts(src)

        hooks = parse_evidence_pairs(src, "HOOK_EVIDENCE", consts)
        helpers = parse_evidence_pairs(src, "HELPER_EVIDENCE", consts)
        self.assertEqual(len(hooks), 9)
        self.assertEqual(len(helpers), 34)

        for name, offset, w0, w1 in hooks + helpers:
            got0, got1 = struct.unpack_from("<II", mem, offset)
            self.assertEqual(
                (got0, got1),
                (w0, w1),
                f"{name} @ main+0x{offset:X}: 实际 (0x{got0:08X}, 0x{got1:08X}) != 预期 (0x{w0:08X}, 0x{w1:08X})",
            )

        # 允许被其他插件挂钩入口的辅助函数: 核实原版入口首条指令字
        self.assertEqual(struct.unpack_from("<I", mem, consts["FN_EN_SPEED"])[0], 0xE92D4070)
        self.assertEqual(struct.unpack_from("<I", mem, consts["FN_SET_RAGE_STATE"])[0], 0xE92D4830)

    def test_no_hook_overlap_with_other_mods(self):
        src = GAME_RS.read_text(encoding="utf-8")
        consts = parse_consts(src)
        hooks = parse_evidence_pairs(src, "HOOK_EVIDENCE", consts)
        for name, offset, _, _ in hooks:
            self.assertNotIn(
                offset,
                OTHER_MOD_HOOKS,
                f"Hook {name} (main+0x{offset:X}) 与 {OTHER_MOD_HOOKS.get(offset)} 冲突",
            )

    def test_quest_assets_integrity_and_sync(self):
        # 1) 保留的原版机关蛙模型资源完整存在
        arena_arc = ROMFS / "arc/forge/arena_toadversary.arc"
        self.assertTrue(arena_arc.is_file(), "缺少 arena_toadversary.arc")
        self.assertEqual(arena_arc.stat().st_size, 13_291_849)
        self.assertEqual(arena_arc.read_bytes()[:6], b"ARC\x00\x11\x00")

        # 2) q0030109.arc (16 项)与 toadversary_vq.arc (8 项)结构完整
        q_entries = build_quest_assets.read_arc(ROMFS / "loc/arc/quest/q0030109.arc")
        self.assertEqual(len(q_entries), 16)
        self.assertIn("quest\\boss\\setEmMain\\b_m09em062_00", q_entries)
        self.assertIn("loc\\quest\\questLink\\questLink_0030109", q_entries)
        self.assertIn("loc\\quest\\questData\\questData_0030109", q_entries)

        vq_entries = build_quest_assets.read_arc(ROMFS / "arc/forge/toadversary_vq.arc")
        self.assertEqual(len(vq_entries), 8)
        self.assertIn("loc\\quest\\questData\\questData_0030109", vq_entries)
        for lang in build_quest_assets.LANGS:
            gmd_key = f"{lang}\\quest\\questData\\questData_0030109_{lang}"
            self.assertIn(gmd_key, q_entries)
            self.assertIn(gmd_key, vq_entries)
            loose = ROMFS / f"{lang}/quest/questData/questData_0030109_{lang}.gmd"
            self.assertTrue(loose.is_file(), f"缺少松散 GMD: {loose}")
            self.assertEqual(loose.read_bytes(), q_entries[gmd_key][2])

        # 3) 校验 questData_0030109 关键字段(避开教程、自由配装、斗技场 map 9、200% 体型)
        qdata = q_entries["loc\\quest\\questData\\questData_0030109"][2]
        self.assertEqual(len(qdata), 369)
        self.assertEqual(struct.unpack_from("<I", qdata, 0x0C)[0], 30109)
        self.assertEqual(qdata[0x10], 0x00)  # 狩猎任务
        self.assertEqual(qdata[0x11], 0x0A)  # 训练委托
        self.assertEqual(qdata[0x12], 0x00)  # 训练分类
        self.assertEqual(qdata[0x14], 0x09)  # 斗技场 Arena
        self.assertEqual(qdata[0x18:0x20], bytes((0, 0, 0, 0, 0, 0, 0, 1)))  # 无预设装备限制
        self.assertEqual(qdata[0x20], 0x3E)  # em062 Volvidon
        self.assertEqual(qdata[0x6D], 0xC8)  # 200% 体型
        self.assertEqual(qdata[0x6F], 0x00)  # 固定体型表 0
        self.assertEqual(struct.unpack_from("<H", qdata, 0x16F)[0], 0x00C2)

        # 4) 校验狞猛黑红雾伴随包 arc/forge/toadversary_fx.arc (6 项按严格拓扑顺序: TEX -> XFS -> MRL -> MOD -> EFL -> PEL)
        fx_path = ROMFS / "arc/forge/toadversary_fx.arc"
        self.assertTrue(fx_path.is_file(), "缺少 arc/forge/toadversary_fx.arc")
        fx_entries = build_quest_assets.read_arc_typed(fx_path)
        self.assertEqual(
            list(fx_entries.keys()),
            list(build_quest_assets.HYPER_FX_ASSETS) + [("effect\\pel\\em\\toadversary_hyper", build_quest_assets.EXT_PEL)],
        )
        pel_key = ("effect\\pel\\em\\toadversary_hyper", build_quest_assets.EXT_PEL)
        pel = fx_entries[pel_key]
        magic, ver, g0, g1, g2 = struct.unpack_from("<4sIIII", pel, 0)
        self.assertEqual((magic, ver, g0, g1, g2), (b"PEL\x00", 15, 0, 0, len(build_quest_assets.HYPER_PEL_SLOTS)))
        pos = 20
        for expected_eid, expected_jid, _, _ in build_quest_assets.HYPER_PEL_SLOTS:
            l1 = pel[pos]
            pos += 1
            s1 = pel[pos : pos + l1].decode("ascii")
            pos += l1
            l2 = pel[pos]
            pos += 1 + l2
            body = pel[pos : pos + 0xA0]
            pos += 0xA0
            self.assertEqual(s1, "effect\\cm\\cm202_100")
            eid, jid = struct.unpack_from("<HH", body, 0x30)
            self.assertEqual((eid, jid), (expected_eid, expected_jid))
        self.assertEqual(pos, len(pel), "toadversary_hyper PEL 未完整解析至 EOF")

        # 5) 校验松散 questData / questLink 与 ARC 内一致, 并不覆盖原版 q0000404 / vq.arc
        self.assertEqual((ROMFS / "loc/quest/questData/questData_0030109.ext").read_bytes(), qdata)
        self.assertEqual(
            (ROMFS / "loc/quest/questLink/questLink_0030109.qdl").read_bytes(),
            q_entries["loc\\quest\\questLink\\questLink_0030109"][2],
        )
        self.assertFalse((ROMFS / "loc/arc/quest/q0000404.arc").exists())
        self.assertFalse((ROMFS / "loc/arc/quest/vq.arc").exists())

        # 6) 若本机有原版 RomFS, 运行 build_quest_assets.py --check 验证完全可复现
        try:
            romfs_src = build_quest_assets.find_vanilla_romfs()
        except SystemExit:
            romfs_src = None
        if romfs_src is not None:
            expected = build_quest_assets.generate(romfs_src)
            for path, content in expected.items():
                self.assertEqual(path.read_bytes(), content, f"{path} 与生成脚本不同步")

    def test_hitzone_and_body_defaults_match_arena_toadversary(self):
        arc = build_quest_assets.read_arc(ROMFS / "arc/forge/arena_toadversary.arc")
        dttune = arc["enemy\\dt_tune\\em062_00_dttune"][2]
        hz_rs = (PLUGIN_SRC / "hitzone.rs").read_text(encoding="utf-8")
        text_rs = TEXT_RS.read_text(encoding="utf-8")
        # 校验默认启用自定义肉质、保留 3 套预设(已移除弹刀测试)与 MHGU 1.4.0 属性字节顺序(冰=5, 雷=6)
        self.assertIn("pub static CUSTOM_ENABLED: AtomicBool = AtomicBool::new(true);", hz_rs)
        self.assertIn("pub const PRESET_COUNT: usize = 3;", hz_rs)
        self.assertNotIn("弹刀测试", text_rs)
        self.assertNotIn("Hard Shell", text_rs)
        self.assertIn("pub const COL_ICE: usize = 5;", hz_rs)
        self.assertIn("pub const COL_THUNDER: usize = 6;", hz_rs)
        # 校验 DEFAULT_ROWS 的 5 部位 10 字节与 arena_toadversary.arc 内 em062_00_dttune 完全一致
        block = hz_rs.split("pub const DEFAULT_ROWS", 1)[1].split("= [", 1)[1].split("];", 1)[0]
        rows = [
            [int(x.strip()) for x in m.group(1).split(",")]
            for m in re.finditer(r"\[([0-9,\s]+)\]", block)
        ]
        self.assertEqual(len(rows), 5)
        for p, row in enumerate(rows):
            expected = list(dttune[0x8C + p * 10 : 0x8C + (p + 1) * 10])
            self.assertEqual(row, expected, f"DEFAULT_ROWS[{p}] 与 em062_00_dttune 不一致")

        # 校验 em062_00_bodydata 的有效受击框覆盖 0..4 全部 5 个实战部位(共 15 条有效记录)
        bdd = arc["enemy\\body_data\\em062_00_bodydata"][2]
        active_parts: list[int] = []
        off = 0x10
        while off + 44 <= len(bdd):
            j1, _j2, _sh, part, _b8, _b9, flags_hi = struct.unpack_from("<HHHHBBB", bdd, off)
            if j1 == 0xFFFF:
                break
            if j1 != 255 and (flags_hi & 0x80) == 0 and part < 5:
                active_parts.append(part)
            off += 44
        self.assertEqual(len(active_parts), 15)
        self.assertEqual(set(active_parts), {0, 1, 2, 3, 4})

    def test_menu_font_and_bilingual_text_tables(self):
        self.assertEqual(table_problems(TEXT_RS), [])
        self.assertEqual(check_font(build_menu_font.FONT), [])
        # 确保是 TTF (TrueType glyf), 严禁 OTF/CFF
        ttf = build_menu_font.FONT.out.read_bytes()
        self.assertEqual(ttf[:4], b"\x00\x01\x00\x00", "菜单字体必须是 TrueType TTF 而非 OTF/CFF")

    def test_built_elf_and_nro_compliance_and_vfp_safety(self):
        self.assertTrue(SHIPPED_NRO.is_file(), f"缺少 {SHIPPED_NRO}")
        nro = SHIPPED_NRO.read_bytes()
        self.assertEqual(nro[0x10:0x14], b"NRO0")
        img_sz = struct.unpack_from("<I", nro, 0x18)[0]
        bss_sz = struct.unpack_from("<I", nro, 0x38)[0]
        self.assertLess(img_sz + bss_sz, 5 * 1024 * 1024)

        elf_path = plugin_elf("toadversary_training")
        if not elf_path.is_file():
            self.skipTest(f"未构建 {elf_path}")
        elf = elf_path.read_bytes()
        self.assertEqual(elf_to_nro(elf), nro, "release/ 下的 NRO 与当前构建 ELF 不一致")

        # 核对动态符号表: 禁止强导入任何 MHGURecomp 专属符号
        shoff = struct.unpack_from("<I", elf, 0x20)[0]
        shentsize = struct.unpack_from("<H", elf, 0x2E)[0]
        shnum = struct.unpack_from("<H", elf, 0x30)[0]
        secs = [struct.unpack_from("<10I", elf, shoff + i * shentsize) for i in range(shnum)]
        exports: dict[str, tuple[int, int]] = {}
        text_sec = None
        for s in secs:
            if s[1] == 1 and (s[2] & 4):
                text_sec = s
            if s[1] == 11:
                strtab = secs[s[6]]
                for j in range(s[5] // 16):
                    n_off, val, sz, info, _other, shndx = struct.unpack_from("<3I2BH", elf, s[4] + j * 16)
                    if not n_off:
                        continue
                    end = elf.index(b"\0", strtab[4] + n_off)
                    sym = elf[strtab[4] + n_off : end].decode()
                    if shndx == 0:
                        if sym in RECOMP_ONLY_SYMS:
                            self.assertEqual(info >> 4, 2, f"强导入了 MHGURecomp 专属符号 {sym}")
                    else:
                        exports[sym] = (val, sz)

        # 核查 8 个纯整数 Hook / 判定函数中绝对不含任何 VFP/NEON 指令
        from capstone import CS_ARCH_ARM, CS_MODE_ARM, Cs

        md = Cs(CS_ARCH_ARM, CS_MODE_ARM)
        self.assertIsNotNone(text_sec)
        for hname in (
            "hook_resource_get",
            "hook_discovery_check",
            "hook_discovery_alert",
            "hook_update_damage",
            "hook_quest_group_load",
            "hook_check_unlocked",
            "check_hyper_ha",
            "check_hyper_sup",
        ):
            self.assertIn(hname, exports, f"ELF 缺少导出符号 {hname}")
            val, sz = exports[hname]
            foff = text_sec[4] + (val - text_sec[3])
            vfp = []
            for off in range(0, sz, 4):
                ins = list(md.disasm(elf[foff + off : foff + off + 4], val + off))
                if ins and ins[0].mnemonic.startswith(("v", "f")):
                    vfp.append(f"0x{val + off:x}: {ins[0].mnemonic} {ins[0].op_str}")
            self.assertEqual(vfp, [], f"{hname} 含 VFP/NEON 指令: {vfp}")

        # 核查 2 个 hard-float 狞猛倍率跳板已导出, 且除覆盖返回的 `vmov s0, r0` 外不含任何其他 VFP/NEON 指令
        for tname in ("hook_hyper_ha_mult", "hook_hyper_sup_mult"):
            self.assertIn(tname, exports, f"ELF 缺少导出符号 {tname}")
            val, sz = exports[tname]
            foff = text_sec[4] + (val - text_sec[3])
            vfp_ops = []
            for off in range(0, sz - 4, 4):  # 末尾 4 B 为 PC 相对 .word 常量池
                ins = list(md.disasm(elf[foff + off : foff + off + 4], val + off))
                if ins and ins[0].mnemonic.startswith(("v", "f")):
                    vfp_ops.append((ins[0].mnemonic, ins[0].op_str))
            self.assertTrue(vfp_ops, f"{tname} 缺少 hard-float 返回的 vmov s0, r0")
            for mnem, ops in vfp_ops:
                self.assertEqual((mnem, ops), ("vmov", "s0, r0"), f"{tname} 含非预期 VFP 指令: {mnem} {ops}")

        # 调用本机加载器符号检查脚本
        res = subprocess.run(
            [sys.executable, str(ROOT / "scripts/re/forge_loader_check.py"), "--plugin", str(elf_path)],
            capture_output=True,
            text=True,
            encoding="utf-8",
        )
        self.assertEqual(res.returncode, 0, f"forge_loader_check 失败:\n{res.stdout}\n{res.stderr}")


if __name__ == "__main__":
    unittest.main()
