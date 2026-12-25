#!/usr/bin/env python3
"""生成并校验 Toadversary Training (0030109) 的增量训练任务 RomFS 资源。

本脚本不修改任何原版 `.arc` 归档(不改 `vq.arc`、不覆盖村 4★ `q0000404.arc`), 仅生成新增的
训练任务 `0030109`(位于 村任务 → 训练任务 → 猎人训练)相关文件:

    release/Toadversary-Training/romfs/nativeNX/
      loc/arc/quest/q0030109.arc                         完整 16 项训练任务包(斗技场 map 9)
      arc/forge/toadversary_vq.arc                       增量 8 项迷你包(questData_0030109 + 7 语 GMD)
      arc/forge/toadversary_fx.arc                       增量 6 项狞猛黑红雾特效包(cm202_100 + toadversary_hyper PEL)
      loc/quest/questData/questData_0030109.ext          松散兜底
      loc/quest/questLink/questLink_0030109.qdl          松散兜底
      {eng,fre,ger,ita,spa,chT,chS}/quest/questData/
        questData_0030109_{lang}.gmd                     7 语松散兜底

用法:
    python -B mods/toadversary-training/scripts/build_quest_assets.py          # 生成并校验
    python -B mods/toadversary-training/scripts/build_quest_assets.py --check  # 仅校验产物一致性
"""
from __future__ import annotations

import argparse
import struct
import sys
import zlib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "common"))
from mhgu.paths import EXTRACTED, ROOT, mod_dir  # noqa: E402

MOD = mod_dir("toadversary-training")
RELEASE_ROMFS = MOD / "release/Toadversary-Training/romfs/nativeNX"

QUEST_ID = 30109
QUEST_STR = f"{QUEST_ID:07d}"
LANGS = ("eng", "fre", "ger", "ita", "spa", "chT", "chS")

# MT Framework Switch ARC v17 扩展名哈希
EXT_QDL = 0x00E0BB1C   # rQuestLink
EXT_QDT = 0x1BBFD18E   # rQuestData (.ext)
EXT_GMD = 0x242BB29A   # rGUIMessage (.gmd)
EXT_EM_SET = 0x2553701D  # rSetEmMain (b_mXXemYYY_00)
EXT_PLUS = 0x26BEC21C  # rQuestPlus
EXT_ZAKO = 0x32CA92F8  # rEmSetList (z_mXXd_YYY)
EXT_SUPP = 0x54539AEE  # rSupplyList (supp_XXXXXXX)
EXT_REM = 0x5B3C302D   # rRewardList (rem_XXXXXX)
EXT_PEL = 0x5A525C16   # rEffectList (PEL v15)
EXT_EFL = 0x6D5AE854   # rEffectAnim (effect\cm\cm202_100)
EXT_TEX = 0x241F5DEB   # rTexture
EXT_MRL = 0x2749C8A8   # rMaterial
EXT_MOD = 0x58A15856   # rModel
EXT_XFS = 0x4E397417   # rEffect2D / emitter data

# 狞猛黑红雾 effect\cm\cm202_100 相对 arena_toadversary.arc 缺失的全部 5 个传递依赖(全部提取自原版 em001_00.arc)
# 按严格拓扑依赖顺序排列(TEX -> XFS -> MRL -> MOD -> EFL, 最后追加 PEL), 确保同步解包时前置依赖已就绪
HYPER_FX_ASSETS: tuple[tuple[str, int], ...] = (
    ("effect\\base\\cm110_001_GSM_HQ_NOMIP", EXT_TEX),
    ("effect\\base\\cm110_001", EXT_XFS),
    ("effect\\base\\cm200_108", EXT_MRL),
    ("effect\\base\\cm200_108", EXT_MOD),
    ("effect\\cm\\cm202_100", EXT_EFL),
)

# 机关蛙 7 个狞猛黑红雾 PEL 条目(Group 2, eid 1300..1306):
# (eid, joint_id, (base_x, base_y, base_z), scale) — 与 plugin/src/body.rs 中 HYPER_SLOTS 逐项一致
HYPER_PEL_SLOTS: tuple[tuple[int, int, tuple[float, float, float], float], ...] = (
    (1300, 208, (0.5, -5.0, 62.0), 1.15),     # 0: 头部 (part 0, j1=208)
    (1301, 205, (0.0, 30.0, 86.4), 1.35),     # 1: 腹部 (part 1, j1=205)
    (1302, 205, (0.0, 95.0, -115.0), 1.30),   # 2: 背壳 (part 2, j1=205)
    (1303, 217, (75.0, 0.0, 22.0), 0.95),     # 3: 左前肢 (part 3, j1=217)
    (1304, 218, (-75.0, 0.0, 22.0), 0.95),    # 4: 右前肢 (part 3, j1=218)
    (1305, 222, (0.0, -6.0, 42.0), 0.95),     # 5: 左后肢 (part 4, j1=222)
    (1306, 226, (0.0, -6.0, 42.0), 0.95),     # 6: 右后肢 (part 4, j1=226)
)

# 机关蛙在斗技场(map 9)的初始刷怪坐标与朝向(与原版 arena_toadversary 一致):
# area=1, yaw=-173.0°(0x84FA), pos=(1127.0, 15.0, 813.0)
BOSS_SPAWN_B_M09EM062 = struct.pack(
    "<fIIIffff",
    1.0,
    1,
    0,
    1,
    -173.0,
    1127.0,
    15.0,
    813.0,
)

# 7 种语言的完整任务文本(来自原版 Toadversary Training 资源)
GMD_TEXTS: dict[str, tuple[str, ...]] = {
    "eng": (
        "Toadversary Training",
        "Treshi",
        "Practice against the Toadversary. Abandon the quest to leave.",
        "—",
        "Toadversary Training",
        "Reward hits 0, or time\r\nexpires",
        "—",
    ),
    "fre": (
        "Entraînement au Tetranabot",
        "Treshi",
        "Entraînez-vous puis abandonnez la quête pour sortir.",
        "—",
        "Entraînement au Tetranabot",
        "Prime à 0/Temps expiré",
        "—",
    ),
    "ger": (
        "Training am Kröterich",
        "Treshi",
        "Übe Angriffe und brich die Quest zum Beenden ab.",
        "—",
        "Training am Kröterich",
        "Belohnung auf 0 oder Zeit\r\nläuft ab.",
        "—",
    ),
    "ita": (
        "Allenamento con Toadversary",
        "Treshi",
        "Allenati e abbandona la missione per uscire.",
        "—",
        "Allenamento con Toadversary",
        "Premio a zero o tempo scaduto",
        "—",
    ),
    "spa": (
        "Entrenamiento con Toadversary",
        "Treshi",
        "Entrena y abandona la misión para salir.",
        "—",
        "Entrenamiento con Toadversary",
        "La recompensa cae a 0\r\no se acaba el tiempo.",
        "—",
    ),
    "chT": (
        "機關蛙訓練場",
        "尋寶爺",
        "攻擊場內的機關蛙練習招式。結束時請選擇放棄任務。",
        "—",
        "機關蛙訓練場",
        "報酬金0\r\n時間結束",
        "—",
    ),
    "chS": (
        "机关蛙训练场",
        "探宝爷",
        "攻击场内的机关蛙练习招式。结束时请选择放弃任务。",
        "—",
        "机关蛙训练场",
        "报酬金额为零\r\n时间耗尽",
        "—",
    ),
}


def find_vanilla_romfs(explicit: Path | None = None) -> Path:
    candidates = [explicit] if explicit is not None else [
        EXTRACTED / "romfs/nativeNX",
        ROOT.parent / "Windows-MHGURecomp/data/romfs/nativeNX",
    ]
    for path in candidates:
        if (
            path is not None
            and (path / "loc/arc/quest/q0000404.arc").is_file()
            and (path / "loc/arc/quest/q0030106.arc").is_file()
            and (path / "arc/enemy/em001_00.arc").is_file()
        ):
            return path
    raise SystemExit(
        "找不到原版 MHGU 1.4.0 RomFS (需要 q0000404.arc、q0030106.arc 与 arc/enemy/em001_00.arc); "
        "请用 --romfs 指定 nativeNX 目录"
    )


def read_arc_typed(path: Path) -> dict[tuple[str, int], bytes]:
    """按 `(内部路径, ext_hash)` 键读取 ARC v17(保留同名多类型资源, 如 MOD+MRL)。"""
    raw = path.read_bytes()
    magic, ver, count = struct.unpack_from("<4sHH", raw, 0)
    if magic != b"ARC\x00" or ver != 17:
        raise ValueError(f"{path}: 非预期的 ARC 头 magic={magic!r} ver={ver}")
    off = 12 if raw[8:12] == b"\x00\x00\x00\x00" else 8
    entries: dict[tuple[str, int], bytes] = {}
    for _ in range(count):
        name = raw[off : off + 64].split(b"\x00", 1)[0].decode("ascii")
        ext_hash, csize, usize_flags, foff = struct.unpack_from("<IIII", raw, off + 64)
        data = zlib.decompress(raw[foff : foff + csize])
        if len(data) != (usize_flags & 0x1FFFFFFF):
            raise ValueError(f"{path}:{name}: 解压长度不匹配")
        entries[(name, ext_hash)] = data
        off += 80
    return entries


def extract_hyper_pel_template(em001_pel: bytes) -> bytes:
    """从原版 em001_00u PEL v15 提取 Group 2 eid=1301 (effect\\cm\\cm202_100) 的 0xA0 字节模板体。"""
    magic, ver = struct.unpack_from("<4sI", em001_pel, 0)
    if magic != b"PEL\x00" or ver != 15:
        raise ValueError(f"em001_00u 非预期 PEL 头: magic={magic!r} ver={ver}")
    pos = 8
    for g in range(3):
        cnt = struct.unpack_from("<I", em001_pel, pos)[0]
        pos += 4
        for _ in range(cnt):
            l1 = em001_pel[pos]
            pos += 1
            s1 = em001_pel[pos : pos + l1].decode("ascii", "replace")
            pos += l1
            l2 = em001_pel[pos]
            pos += 1
            pos += l2
            body = em001_pel[pos : pos + 0xA0]
            pos += 0xA0
            if g == 2 and s1 == "effect\\cm\\cm202_100":
                eid = struct.unpack_from("<H", body, 0x30)[0]
                if eid == 1301:
                    return body
    raise ValueError("在 em001_00u 中找不到 Group 2 eid=1301 (effect\\cm\\cm202_100) 模板")


def build_hyper_pel(em001_pel: bytes) -> bytes:
    """生成 `effect\\pel\\em\\toadversary_hyper` (PEL v15, Group 2 含 7 条 cm202_100 狞猛黑红雾)。"""
    template = extract_hyper_pel_template(em001_pel)
    s1 = b"effect\\cm\\cm202_100"
    out = bytearray(struct.pack("<4sIIII", b"PEL\x00", 15, 0, 0, len(HYPER_PEL_SLOTS)))
    for eid, jid, (ox, oy, oz), scale in HYPER_PEL_SLOTS:
        body = bytearray(template)
        # +0x00..0x0C: 局部偏移 vec3; +0x0C..0x18: 局部旋转(归零); +0x20..0x2C: 缩放 vec3
        struct.pack_into("<fff", body, 0x00, ox, oy, oz)
        struct.pack_into("<fff", body, 0x0C, 0.0, 0.0, 0.0)
        struct.pack_into("<fff", body, 0x20, scale, scale, scale)
        # +0x30: u16 effect_id; +0x32: u16 joint_id
        struct.pack_into("<HH", body, 0x30, eid, jid)
        out.append(len(s1))
        out.extend(s1)
        out.extend(b"\x01\x00")
        out.extend(body)
    return bytes(out)


def read_arc(path: Path) -> dict[str, tuple[int, int, bytes]]:
    """读取 Switch MHGU ARC v17 归档, 返回 {内部路径: (ext_hash, flags_top3, 解压后字节)}。"""
    raw = path.read_bytes()
    magic, ver, count = struct.unpack_from("<4sHH", raw, 0)
    if magic != b"ARC\x00" or ver != 17:
        raise ValueError(f"{path}: 非预期的 ARC 头 magic={magic!r} ver={ver}")
    off = 12 if raw[8:12] == b"\x00\x00\x00\x00" else 8
    entries: dict[str, tuple[int, int, bytes]] = {}
    for _ in range(count):
        name = raw[off : off + 64].split(b"\x00", 1)[0].decode("ascii")
        ext_hash, csize, usize_flags, foff = struct.unpack_from("<IIII", raw, off + 64)
        data = zlib.decompress(raw[foff : foff + csize])
        if len(data) != (usize_flags & 0x1FFFFFFF):
            raise ValueError(f"{path}:{name}: 解压长度不匹配")
        entries[name] = (ext_hash, usize_flags >> 29, data)
        off += 80
    return entries


def build_arc(entries: list[tuple[str, int, bytes]]) -> bytes:
    """按 Switch MHGU ARC v17 规范打包(12 字节头 + 80 字节索引项, flags=2)。"""
    count = len(entries)
    header_size = 12 + count * 80
    # 数据区按 16 字节对齐(与原版 q*.arc 一致)
    data_offset = (header_size + 15) & ~15
    table = bytearray(struct.pack("<4sHHI", b"ARC\x00", 17, count, 0))
    payload = bytearray(b"\x00" * (data_offset - header_size))

    for name, ext_hash, data in entries:
        raw_name = name.encode("ascii")
        if len(raw_name) >= 64:
            raise ValueError(f"ARC 内部路径超长 (>=64): {name}")
        compressed = zlib.compress(data, level=9)
        usize_flags = (2 << 29) | len(data)
        entry_off = header_size + len(payload)
        table.extend(raw_name.ljust(64, b"\x00"))
        table.extend(struct.pack("<IIII", ext_hash, len(compressed), usize_flags, entry_off))
        payload.extend(compressed)

    return bytes(table) + bytes(payload)


def build_gmd(quest_name: str, items: tuple[str, ...]) -> bytes:
    """构建 MHGU GMD v0x00010302 文件(与原版 questData_*_{lang}.gmd 结构逐字节一致)。"""
    name_bytes = quest_name.encode("ascii")
    body = b"".join(item.encode("utf-8") + b"\x00" for item in items)
    header = struct.pack(
        "<4sIIIIIIIII",
        b"GMD\x00",
        0x00010302,
        0,  # lang_id (原版所有 questData GMD 均为 0)
        0,
        0,
        0,  # label_count
        len(items),
        0,  # label_size
        len(body),
        len(name_bytes),
    )
    return header + name_bytes + b"\x00" + body


def build_quest_data(vanilla_404: bytes) -> bytes:
    """基于原版 0000404 的 em062 数值构建训练任务 0030109 的 369 字节 questData。"""
    if len(vanilla_404) != 369:
        raise ValueError(f"vanilla questData_0000404 长度应为 369, 实际 {len(vanilla_404)}")
    buf = bytearray(vanilla_404)

    # 0x0C..0x0F: quest_id = 30109 (0x0000759D)
    struct.pack_into("<I", buf, 0x0C, QUEST_ID)
    # 0x10: 任务类型 0x00 (狩猎/讨伐)
    buf[0x10] = 0x00
    # 0x11: 委托人 0x0A (龙历院 / 训练任务, 同 30101..30298)
    buf[0x11] = 0x0A
    # 0x12: 星级 0x00 (训练任务分类, 同 30101..30298)
    buf[0x12] = 0x00
    # 0x14: 地图 0x09 (斗技场 Arena)
    buf[0x14] = 0x09
    # 0x18..0x1F: 无预设装备限制, 正常猎人出发 (00 00 00 00 00 00 00 01)
    buf[0x18:0x20] = bytes((0, 0, 0, 0, 0, 0, 0, 1))
    # 0x29..0x2C: 清空副任务
    buf[0x29:0x2D] = b"\x00\x00\x00\x00"
    # 0x31..0x34, 0x3D..0x40, 0x49..0x4C, 0x51..0x54: 契约金 / 报酬金 / 副报酬归零(同原版训练场)
    buf[0x31] = 0x00
    buf[0x32] = 0x00
    buf[0x3D] = 0x00
    buf[0x3E] = 0x00
    buf[0x49] = 0x00
    buf[0x51] = 0x00
    # 0x6D: 200% 体型; 0x6F: 固定体型表 0 (同原版 arena_toadversary)
    buf[0x6D] = 0xC8
    buf[0x6F] = 0x00

    # 0xE3..0x168: 更新 7 条内嵌 GMD 文件名后缀 0000404_<lang> -> 0030109_<lang>
    for idx, lang in enumerate(LANGS):
        slot = 0xDF + idx * 20
        ext = struct.unpack_from("<I", buf, slot)[0]
        if ext != EXT_GMD:
            raise ValueError(f"questData 偏移 0x{slot:x} 预期 GMD 哈希 0x{EXT_GMD:08x}, 实际 0x{ext:08x}")
        suffix = f"{QUEST_STR}_{lang}".encode("ascii")
        buf[slot + 4 : slot + 20] = suffix.ljust(16, b"\x00")

    # 0x16F..0x170: 0x00C2 (与全部原版训练任务 30101..30298 一致)
    struct.pack_into("<H", buf, 0x16F, 0x00C2)
    return bytes(buf)


def build_quest_link() -> bytes:
    """构建 308 字节 questLink_0030109.qdl (斗技场 1 只 em062 + 无小怪 + 训练补给)。"""
    slots: list[tuple[int, str]] = [
        (EXT_EM_SET, "b_m09em062_00"),
        (EXT_EM_SET, "b_m00em000_00"),
        (EXT_EM_SET, "b_m00em000_00"),
        (EXT_EM_SET, "b_m00em000_00"),
        (EXT_EM_SET, "b_m00em000_00"),
        (EXT_ZAKO, "z_m00d_000"),
        (EXT_ZAKO, "z_m00d_000"),
        (EXT_ZAKO, "z_m00d_000"),
        (EXT_REM, "rem_300000"),
        (EXT_REM, "rem_000000"),
        (EXT_REM, "rem_000000"),
        (EXT_REM, "rem_000000"),
        (EXT_REM, "rem_000000"),
        (EXT_SUPP, f"supp_{QUEST_STR}"),
        (EXT_PLUS, "0000"),
    ]
    out = bytearray(struct.pack("<fI", 203.0, 1))
    for ext_hash, name in slots:
        raw = name.encode("ascii")
        if len(raw) >= 16:
            raise ValueError(f"questLink 名称超长: {name}")
        out.extend(struct.pack("<I", ext_hash))
        out.extend(raw.ljust(16, b"\x00"))
    assert len(out) == 308
    return bytes(out)


def generate(romfs_src: Path) -> dict[Path, bytes]:
    q404 = read_arc(romfs_src / "loc/arc/quest/q0000404.arc")
    q30106 = read_arc(romfs_src / "loc/arc/quest/q0030106.arc")
    em001 = read_arc_typed(romfs_src / "arc/enemy/em001_00.arc")

    quest_data = build_quest_data(q404["loc\\quest\\questData\\questData_0000404"][2])
    quest_link = build_quest_link()
    empty_boss = q30106["quest\\boss\\setEmMain\\b_m00em000_00"][2]
    empty_zako = q30106["quest\\zako\\emSetList\\z_m00d_000"][2]
    rem_300000 = q30106["quest\\rem\\rem_300000"][2]
    rem_000000 = q30106["quest\\rem\\rem_000000"][2]
    supp_30109 = q30106["quest\\supp\\supp_0030106"][2]
    quest_plus = q30106["quest\\plus\\questPlus_0000"][2]

    gmds: dict[str, bytes] = {
        lang: build_gmd(f"questData_{QUEST_STR}", GMD_TEXTS[lang])
        for lang in LANGS
    }

    # 1) 完整 16 项训练任务包 q0030109.arc (结构对齐原版斗技场训练任务 q0030201.arc)
    q_entries: list[tuple[str, int, bytes]] = [
        ("quest\\boss\\setEmMain\\b_m09em062_00", EXT_EM_SET, BOSS_SPAWN_B_M09EM062),
        ("quest\\boss\\setEmMain\\b_m00em000_00", EXT_EM_SET, empty_boss),
        ("quest\\zako\\emSetList\\z_m00d_000", EXT_ZAKO, empty_zako),
        ("quest\\rem\\rem_300000", EXT_REM, rem_300000),
        ("quest\\rem\\rem_000000", EXT_REM, rem_000000),
        (f"quest\\supp\\supp_{QUEST_STR}", EXT_SUPP, supp_30109),
        ("quest\\plus\\questPlus_0000", EXT_PLUS, quest_plus),
        (f"loc\\quest\\questLink\\questLink_{QUEST_STR}", EXT_QDL, quest_link),
    ]
    for lang in LANGS:
        q_entries.append((f"{lang}\\quest\\questData\\questData_{QUEST_STR}_{lang}", EXT_GMD, gmds[lang]))
    q_entries.append((f"loc\\quest\\questData\\questData_{QUEST_STR}", EXT_QDT, quest_data))

    # 2) 增量迷你包 arc/forge/toadversary_vq.arc (8 项: questData_0030109 + 7 语 GMD)
    vq_entries: list[tuple[str, int, bytes]] = [
        (f"loc\\quest\\questData\\questData_{QUEST_STR}", EXT_QDT, quest_data),
    ]
    for lang in LANGS:
        vq_entries.append((f"{lang}\\quest\\questData\\questData_{QUEST_STR}_{lang}", EXT_GMD, gmds[lang]))

    # 3) 增量狞猛黑红雾包 arc/forge/toadversary_fx.arc (6 项: 5 个缺失 cm202_100 资源 + toadversary_hyper PEL)
    hyper_pel = build_hyper_pel(em001[("effect\\pel\\em\\em001_00u", EXT_PEL)])
    fx_entries: list[tuple[str, int, bytes]] = [
        (name, ext_hash, em001[(name, ext_hash)]) for name, ext_hash in HYPER_FX_ASSETS
    ]
    fx_entries.append(("effect\\pel\\em\\toadversary_hyper", EXT_PEL, hyper_pel))

    outputs: dict[Path, bytes] = {
        RELEASE_ROMFS / f"loc/arc/quest/q{QUEST_STR}.arc": build_arc(q_entries),
        RELEASE_ROMFS / "arc/forge/toadversary_vq.arc": build_arc(vq_entries),
        RELEASE_ROMFS / "arc/forge/toadversary_fx.arc": build_arc(fx_entries),
        RELEASE_ROMFS / f"loc/quest/questData/questData_{QUEST_STR}.ext": quest_data,
        RELEASE_ROMFS / f"loc/quest/questLink/questLink_{QUEST_STR}.qdl": quest_link,
    }
    for lang in LANGS:
        outputs[RELEASE_ROMFS / f"{lang}/quest/questData/questData_{QUEST_STR}_{lang}.gmd"] = gmds[lang]
    return outputs


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--check", action="store_true", help="仅检查生成物是否与源码一致")
    parser.add_argument("--romfs", type=Path, help="原版 MHGU 1.4.0 nativeNX 目录")
    args = parser.parse_args()

    romfs_src = find_vanilla_romfs(args.romfs)
    expected = generate(romfs_src)

    if args.check:
        problems: list[str] = []
        for path, content in expected.items():
            if not path.is_file():
                problems.append(f"missing {path.relative_to(MOD).as_posix()}")
            elif path.read_bytes() != content:
                problems.append(f"out of sync {path.relative_to(MOD).as_posix()}")
        if not (RELEASE_ROMFS / "arc/forge/arena_toadversary.arc").is_file():
            problems.append("missing release/Toadversary-Training/romfs/nativeNX/arc/forge/arena_toadversary.arc")
        for p in problems:
            print(p)
        raise SystemExit(1 if problems else 0)

    for path, content in expected.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(content)
        print(f"wrote {path.relative_to(MOD).as_posix()} ({len(content)} bytes)")


if __name__ == "__main__":
    main()
