# scripts — 研究 / 生成 / 验证工具

全部脚本以本目录（`mods/custom-damage-text/`）为工作目录运行。需要 `pip install -r requirements.txt`；
涉及游戏数据的脚本默认读仓库根的 `extracted/mhgu_1.4.0`，`MHGU_EXTRACTED` 可覆盖。

| 脚本 | 作用 | 需要游戏数据 |
| --- | --- | --- |
| `dmgtext_actions.py` | 单表维护：`table` 用 HDP 给 `data/move_names.tsv` 补新键和空单元格（不覆盖已有名字），`apply-arts` 把狩技行改成游戏官方基名，`hunter-arts` 打印游戏的狩技表，`rust` 转调 `dmgtext_moves.py`，`catalog` / `quality` 做研究统计 | `table` / `apply-arts` / `hunter-arts` / `catalog` 是，`rust` 否 |
| `dmgtext_actions_log.py` | 解析模拟器诊断日志，按统一表核对键与名字 | 否 |
| `dmgtext_align.py` | 把实机对象字节对齐到 HDP 记录字段，查新偏移 | 是 |
| `dmgtext_audit.py` | 按键冲突彻查，输出 `data/action_collisions.tsv` | 是 |
| `dmgtext_font.py` | 从 GFD/TEX 构建原生 name/num TTF，或子集化任意 TTF/OTF/TTC；`--install` 直接装入 release，`--check` 检查覆盖 | 仅 `--native` |
| `build_menu_font.py` | 中文 Forge 菜单字体：从 cat-food-lock 的 Noto Sans SC 子集裁出 ASCII + `plugin/src/text.rs` 用到的汉字，写 `assets/custom-damage-text-cjk.ttf` 并同步到 release；`--check` 只检查覆盖与同步（逻辑在 `common/mhgu/menu_font.py`）。与飘字字体无关 | 否 |
| `dmgtext_keysearch.py` | 穷举 HDP 字段组合，验证原版键不是记录的函数（历史实验） | 是 |
| `dmgtext_move_key.py` | 从诊断日志算 FNV-1a 64 键，与 `moves.rs` 比对 | 否 |
| `dmgtext_official_map.py` | 按英文名自动匹配官方术语，生成候选草稿 | 否 |
| `dmgtext_patch_moves.py` | 不重编译，直接改原版 NRO 的 362 条显示名 | 否（用 `original/`） |
| `dmgtext_package.py` | 构建 + 测试 + 刷新 `release/` 清单与哈希 | 否 |
| `dmgtext_emu.py` | Unicorn ARM32 模拟器，加载 NRO、替换导入、驱动 hook/ImGui | 否 |
| `dmgtext_bench.py` | 成本模型：合成战斗驱动 NRO，把 ImGui 调用回放到 Forge 里真实的 ImGui 上，可导出一帧 PNG；见 `docs/PERFORMANCE.md` | 是（攻击记录），另需 Forge 的 `subsdk9` |
| `reverse_damage_text.py` | NRO 只读逆向：段/符号/重定位/反汇编/字符串 | 否 |
| `mhgu_native_font.py` | GFD/TEX 解析、Tegra 反 swizzle、轮廓采样（被 `dmgtext_font.py` 调用） | 是 |

常用命令：

```powershell
python scripts/dmgtext_actions.py table            # 需要 MHGU_EXTRACTED
python scripts/dmgtext_actions.py rust
python scripts/dmgtext_actions.py rust --check
python scripts/dmgtext_actions.py hunter-arts      # 打印游戏的狩技表（只读）
python scripts/dmgtext_actions.py apply-arts       # 用游戏狩技官方基名校正 move_names 的狩技行
python scripts/dmgtext_actions.py catalog --check  # 需要 MHGU_EXTRACTED
python scripts/dmgtext_actions.py quality
python scripts/dmgtext_font.py plugin/assets/NotoSansSC-Medium.otf --install
python scripts/dmgtext_font.py --check
python -B scripts/build_menu_font.py               # 改了 text.rs 的中文后; --check 只检查
python scripts/dmgtext_emu.py --help
python scripts/dmgtext_package.py --skip-build
python reverse/verify_moves_hash.py
```

`dmgtext_package.py` 的完整流程是：`cargo forge build --release` → 全部 unittest →
复制 NRO/字体到 `release/` → 重写 `BUILD-MANIFEST.json` 和 `SHA256SUMS`。
`--skip-build` 使用已有 NRO（没有时回退到发布包里的 NRO），`--skip-tests` 跳过测试，
`--keep-fonts` 保留 release 里已经安装的自定义字体。
`release/Custom-Damage-Text/` 入库：改动它之后重跑本脚本，让 `BUILD-MANIFEST.json` / `SHA256SUMS`
与目录内容一致，再一起提交。清单里的 Forge 兼容性字段来自对本机加载器
（优先 `../Windows-MHGURecomp/mods/forge-2.0.0/exefs/subsdk9`，即 `mhgu.paths.FORGE_LOADER`；未放置时回退到 `../Windows-MHGURecomp/mhgurecomp.exe`，即 `mhgu.paths.RECOMP_EXE` + `sdk`）的实际检查，找不到加载器时记为 `null`。
