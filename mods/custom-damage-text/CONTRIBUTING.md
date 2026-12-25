# 贡献指南

感谢你愿意改进 Custom Damage Text。这个项目同时包含 Rust 插件、Python 研究/生成工具、
逆向文档和字体构建数据，改动前请先读 [AI-GUIDE.md](AI-GUIDE.md) 中的约束。
参与讨论和提交请遵守 [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)。

## 开发环境

| 组件 | 版本 |
| --- | --- |
| Rust | nightly + `rust-src`（仓库根 `rust-toolchain.toml` 已固定 channel） |
| 共享构建工具链 | `common/mhgu/forge_build.py`（无需额外安装 `cargo-mhgu-forge`） |
| Python | 3.10+ |
| 游戏数据 | 可选；默认取仓库根 `extracted/mhgu_1.4.0`，`MHGU_EXTRACTED` 可覆盖 |

```powershell
rustup toolchain install nightly --component rust-src
python -m pip install -r requirements.txt
```

## 常用命令

```powershell
# 构建插件(仓库根; NRO 同步进 release/Custom-Damage-Text/)
python scripts/mod.py build custom-damage-text
Set-Location mods/custom-damage-text

# 全量离线测试
$env:DMGTEXT_REBUILT = "$PWD\plugin\custom_damage_text.nro"
python -m unittest discover -s tests -p "test_*.py" -v

# 重新生成招式/狩技/动作表（需要 MHGU_EXTRACTED）
python scripts/dmgtext_actions.py rust
python scripts/dmgtext_actions.py hunter-arts
python scripts/dmgtext_actions.py catalog --weapons

# 重新生成字体（Noto 子集，不需要游戏数据）
python scripts/dmgtext_font.py plugin/assets/NotoSansSC-Medium.otf --install
python scripts/dmgtext_font.py --check

# 重打发布目录与哈希清单
python scripts/dmgtext_package.py --skip-build
```

没有游戏解包数据时，相关测试会跳过；这不算失败，但 PR 描述里请注明实际运行的用例数。

## 不能破坏的约束

1. **`mhgu-forge = "=2.0.0"` 不要去掉 `=`**：面向 Forge 2.0.0+ / 新版 MHGURecomp。
2. **hook5 不能碰 VFP 寄存器**：游戏 hard-float，插件 soft-float；相机函数的浮点参数
   在 `s0`，detour 只能用整数指令。
3. **`plugin/src/moves.rs` 是生成物**：由 `data/move_names.tsv` 生成，键必须严格升序且唯一；
   改文本改 TSV，不要手改 Rust 文件。
4. **命中对象 9 个键字段的偏移和顺序固定**，`raw` 固定为前 `0xB8` 字节。
5. **查表只用 FNV 键**；动作值 `obj+0x9C` 只用于诊断，不参与名字选择。
6. **原版键优先**：`signature` 键不能再生成一条 `plain` 记录；`table`/`rust` 会校验。
7. **发布 NRO 的包名必须是 `custom_damage_text`**。

逐条解释见 [AI-GUIDE.md](AI-GUIDE.md) 和 [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)。

## 代码与文档

- Rust 代码保持 `cargo fmt` 风格，不引入依赖 `std` 的 crate。
- Python 工具以本目录（`mods/custom-damage-text/`）为工作目录运行；新增脚本请更新 [scripts/README.md](scripts/README.md)。
- 修改行为、数据格式、hook 或构建方式时，同步更新 `docs/` 对应分册。
- 名字只维护 `data/move_names.tsv` 一张表。改完重新生成 `plugin/src/moves.rs`
  （`python scripts/dmgtext_moves.py`）；需要游戏数据时再刷新 `data/action_catalog.tsv`（`catalog`）、
  `move_names.tsv` 的狩技行（`apply-arts`）以及 `plugin/assets/` 和 `fonts/build.json`，不要只改生成物。
  运行时名称表新增的汉字必须被 `dmgtext-name.ttf` 覆盖（`python scripts/dmgtext_font.py --check`）。

## 提交与 PR

- 提交信息建议使用 Conventional Commits，例如 `fix(render): keep digits when name font fails`。
- 一个 PR 聚焦一件事；请附上复现步骤、测试命令和实际结果。
- 涉及游戏内行为时，说明使用的环境（Eden/Ryujinx/真机、Forge 版本、游戏版本）。
- 不要提交 `extracted/`、`plugin/target/`、`plugin/*.nro`；`release/Custom-Damage-Text/` 的成品要提交，
  且提交前用 `python scripts/dmgtext_package.py --skip-build` 刷新 `SHA256SUMS`。

## 资源与许可

- 代码、文档和 Python 工具按 MIT 发布。
- Noto Sans SC 字体子集按 SIL OFL 1.1 发布，需保留 `fonts/OFL.txt` 和发布包里的
  `LICENSE-Fonts.txt`；`original/damage_text_original.nro` 等游戏派生资源不属于 MIT，
  提交或再分发前请确认权利。
- 不要提交从游戏提取的完整资源包、密钥、账号信息或本机绝对路径。

详见 [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md)。
