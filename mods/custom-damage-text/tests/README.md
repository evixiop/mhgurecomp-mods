# tests — 155 个离线测试

在 `mods/custom-damage-text/` 下运行：

```powershell
python -m pip install -r requirements.txt
$env:MHGU_EXTRACTED = "D:\...\extracted\mhgu_1.4.0"   # 可选; 默认取仓库根 extracted/mhgu_1.4.0
python -m unittest discover -s tests -p "test_*.py" -v
```

| 文件 | 用例数 | 内容 |
| --- | ---: | --- |
| `test_dmgtext_actions.py` | 31 | 记录键推导、原版键覆盖、单表排序/唯一性、可维护狩技表、官方狩技基名、运行时中文表、动作表武器/风格排序、生成物（`moves.rs`、发布目录 `move_names.tsv`）与源表同步 |
| `test_dmgtext_font.py` | 20 | GFD/TEX 解析、轮廓/孔洞、覆盖、TTF 转换、子集可复现、成品 Noto 字体 |
| `test_dmgtext_game.py` | 14 | `plugin/src/game.rs` 的偏移 vs `memory.bin`：入口指令字、调用者、证据指令、重定位；`game.rs` 与模拟器常量一致 |
| `test_dmgtext_plugin.py` | 74 | 在 Unicorn 里运行插件 NRO：加载、飘字、名字、字体、字号、队列、诊断日志、相机、hook 不碰 VFP、时钟、语言、配置持久化、菜单语言（`MenuLanguage`） |
| `test_menu_text.py` | 13 | 中文菜单静态检查：中英文字表一一对应、控件 ID 各两次、`menu.rs` 无旧 `##` 标签、字体接线（唯一的 `forge_onImGuiInit`）、`menu_language` 与 `language` 独立、no-panic（含 `text.rs` 与 `common/forge/menu_font.rs`）、`build_menu_font.py --check`、TrueType 轮廓、NRO 内嵌字体路径 |

`test_dmgtext_plugin.py` 的模拟器是 `scripts/dmgtext_emu.py`：它把 Forge / ImGui / malloc 换成 Python
实现、摆一个假的 main 模块，再像游戏那样调用五个 hook 和 Forge 回调，只检查插件对外可见的行为
（`AddText`、日志、菜单、写出的文件、寄存器）。这些都是模拟器里的结论，**不等于实机验证**。
0.5.0 起不再与 `original/` 里的原版 NRO 做逐调用差分。

默认测入库的 `release/Custom-Damage-Text/romfs/nativeNX/plugins/custom_damage_text.nro`；测新构建：

```powershell
$env:DMGTEXT_REBUILT = "$PWD\plugin\custom_damage_text.nro"
python -m unittest discover -s tests -p "test_*.py" -v
```

跳过规则：

- `test_dmgtext_game.MainImage` 需要 `extracted/mhgu_1.4.0/nso/main/memory.bin`；`Constants` 不需要。
- `test_dmgtext_actions` 的 `Catalog` / `HunterArts` 部分用例、`test_dmgtext_font.NativeGameAssets`
  需要解包数据。
- `MoveTable` / `GeneratedRust` 不依赖解包数据：只在内存里从 `data/move_names.tsv` 生成，
  与 `plugin/src/moves.rs` 或发布目录的 `move_names.tsv` 不一致时直接失败（先运行
  `python scripts/dmgtext_moves.py`）；测试不会改写源码。这项比对按字节进行，CRLF 的检出副本会失败，
  `dmgtext_package.py` 会先把发布目录统一成 LF。

`unicorn` / `fontTools` 也可以装在仓库根的 `.test-deps/`（`pip install --target`），
`scripts/dmgtext_emu.py` 会自动加入搜索路径。
