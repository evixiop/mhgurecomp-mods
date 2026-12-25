# 构建、测试与打包

本文是 `custom-damage-text` 的可复现构建说明。研究结论见
[ARCHITECTURE.md](ARCHITECTURE.md)，普通攻击名字表见 [ACTIONS.md](ACTIONS.md)。

## 1. 工具链

| 组件 | 版本 / 说明 |
| --- | --- |
| Rust | nightly，仓库根 `rust-toolchain.toml` 已固定 `channel = "nightly"`；本包验证于 `rustc 1.101.0-nightly (41089d07a 2026-10-27)` |
| `rust-src` | 必需，仓库根 `.cargo/config.toml` 使用 `build-std = ["core", "alloc"]` |
| 共享构建工具链 | `common/mhgu/forge_build.py`（无需额外安装 `cargo-mhgu-forge`） |
| Python | 3.10+，仅用于研究脚本和测试；运行时不需要 |
| Forge 加载器 | **2.0.0+**（MHGURecomp 内置 Forge 2.0.0；本包已对 `mhgurecomp.exe` + `sdk` 核对全部导入兼容性） |

安装示例（PowerShell）：

```powershell
rustup toolchain install nightly --component rust-src
```

构建环境是仓库公共的，**插件目录里不放副本**：

| 文件 | 作用 |
| --- | --- |
| 仓库根 `.cargo/config.toml` | target、`build-std`、`rust-lld` 链接器；cargo 从 `plugin/` 逐级向上找到它 |
| 仓库根 `rust-toolchain.toml` | nightly + `rust-src` |
| `common/forge/armv7a-none-eabi.json` | 目标描述（os=switch、PIC、soft-float、`panic = "abort"`） |
| `common/forge/switch32.ld` | 链接脚本 |
| `common/forge/build.rs` | `plugin/Cargo.toml` 用 `build = "../../../common/forge/build.rs"` 引用 |

**不需要 devkitARM。** 仓库根 `.cargo/config.toml` 指定 `linker = "rust-lld"`，
`common/forge/build.rs` 只在检测到 gcc 驱动时才补 `-Wl,` 前缀。若本机设置了 `DEVKITARM` /
`DEVKITPRO`，`cargo forge` 会优先使用 `arm-none-eabi-gcc`；两条路径都可以。

## 2. 构建插件

在仓库根运行（构建后把 NRO 同步进 `release/Custom-Damage-Text/romfs/nativeNX/plugins/`）：

```powershell
python scripts/mod.py build custom-damage-text
```

或只编译、不同步：

```powershell
python -m mhgu.forge_build mods/custom-damage-text/plugin
```

产物：

| 文件 | 说明 |
| --- | --- |
| `plugin/custom_damage_text.nro` | 可直接放进 `romfs/nativeNX/plugins/` 的 NRO |
| `target/armv7a-none-eabi/release/libcustom_damage_text.so`（仓库根共享目录） | 中间 ELF（调试/反汇编用） |

共享工具链 `mhgu.forge_build` 会读取 `Cargo.toml` 的 `package.name`，在仓库根共享 `target/` 下编译并把 ELF 转成
`<package.name>.nro`（不再在 `plugin/target/` 生成私有目录，也不再需要安装 `cargo-mhgu-forge`）。因此 `Cargo.toml` 的包名必须保持 `custom_damage_text`，否则
输出文件名会变，发布目录里的名字也要跟着改。

### 版本锁 `=2.0.0`

`mhgu-forge = { version = "=2.0.0", features = ["imgui"] }` 中的 `=` **不要删**。
版本号会写进插件的 `forge_onLoad`（同时经 `common/forge/plugin_init.rs` 写入 `PluginInitParams.name`）；
Forge 加载器只比较 major.minor 且要求加载器不低于插件声明的版本，声明 `2.0.0` 的插件面向 Forge 2.0.0+
与内置 Forge 2.0.0 的 MHGURecomp（旧版 Forge 1.4.x / 1.5.x 会拒绝）。

## 3. 安装到模拟器

先关掉模拟器（运行中 NRO 被占用，拷贝会失败），在仓库根运行：

```powershell
python scripts/mod.py install custom-damage-text                       # 默认 ../Windows-MHGURecomp/mods
python scripts/mod.py install custom-damage-text --load D:\other\load\0100770008DD8000
```

手动安装时把整个 `release/Custom-Damage-Text/` 目录复制到对应 title 的 mod 目录：

```text
<mods>/0100770008DD8000/Custom-Damage-Text/romfs/nativeNX/plugins/custom_damage_text.nro
<mods>/0100770008DD8000/Custom-Damage-Text/romfs/nativeNX/dmgtext/dmgtext-name.ttf
<mods>/0100770008DD8000/Custom-Damage-Text/romfs/nativeNX/dmgtext/dmgtext-num.ttf
<mods>/0100770008DD8000/Custom-Damage-Text/romfs/nativeNX/dmgtext/move_names.tsv
```

三个 `.tsv` 是可选的运行时文本表：改了直接重启游戏就生效，不需要重新编译 NRO。

常见 mod 目录：

- Eden（Windows）：`%APPDATA%\eden\load\0100770008DD8000\`
- Eden（Linux）：`~/.local/share/eden/load/0100770008DD8000/`
- Ryujinx：右键游戏 → *Open Mods Directory*，放到 `mods/contents/0100770008DD8000/`

Forge 本身需要单独安装；插件只声明 `required_version = 1.4.1`。

## 4. 测试

```powershell
python -m pip install -r requirements.txt
Set-Location mods/custom-damage-text
$env:MHGU_EXTRACTED = "D:\path\to\extracted\mhgu_1.4.0"   # 可选；默认取仓库根 extracted/mhgu_1.4.0
python -m unittest discover -s tests -p "test_*.py" -v
```

预期 **全部测试通过**（`Ran 210 tests ... OK`）。测试分五组：

| 文件 | 内容 | 需要游戏解包数据 |
| --- | --- | --- |
| `tests/test_dmgtext_actions.py` | 记录键推导、单表排序/唯一性、狩技表、动作表武器/风格排序、生成物与源表同步 | 部分（`Catalog` / `HunterArts`） |
| `tests/test_dmgtext_font.py` | GFD/TEX 解析、轮廓、字符覆盖、成品字体 | 部分（`NativeGameAssets`） |
| `tests/test_dmgtext_game.py` | `plugin/src/game.rs` 的偏移 vs `memory.bin`：入口指令字、调用者、证据指令 | 部分（`MainImage`；`Constants` 不需要） |
| `tests/test_dmgtext_plugin.py` | 在 Unicorn 里运行插件 NRO：飘字、名字、字体、字号、队列、诊断、相机、hook 不碰 VFP、时钟、语言、配置、菜单语言 | 否 |
| `tests/test_menu_text.py` | 中文菜单：文字表、控件 ID、字体接线、`menu_language` 独立性、no-panic、菜单字体 `--check` | 否 |

插件测试默认读取：
`release/Custom-Damage-Text/romfs/nativeNX/plugins/custom_damage_text.nro`。
测试新构建时：

```powershell
$env:DMGTEXT_REBUILT = "$PWD\plugin\custom_damage_text.nro"
```

这些是模拟器里的结论，不等于实机验证。0.5.0 起不再与原版 `original/damage_text_original.nro`
做逐调用差分。

`MHGU_EXTRACTED` 指向解包后的 `mhgu_1.4.0` 目录（不设时用仓库根的
`extracted/mhgu_1.4.0`，由 `scripts/extract/` 生成），需要其中这些文件：

```text
<...>\extracted\mhgu_1.4.0\resources\assets\player\hit\
<...>\extracted\mhgu_1.4.0\resources\assets\table\hunterArtsData.rHunterArtsData
<...>\extracted\mhgu_1.4.0\romfs\nativeNX\eng\table\hunterArtsData_eng.gmd
<...>\extracted\mhgu_1.4.0\romfs\nativeNX\chS\table\hunterArtsData_chS.gmd
<...>\extracted\mhgu_1.4.0\resources\assets\GUI\02_common\font\
```

没有解包数据时，涉及 HDP/原生字体的测试会 `skip`，其余测试仍可运行。

## 5. 重新生成招式表

需要 `MHGU_EXTRACTED` 和 `data/templates/` 才能从游戏数据重建表：

```powershell
python scripts/dmgtext_actions.py table              # 重建 data/move_names.tsv
python scripts/dmgtext_moves.py                      # 生成 plugin/src/moves.rs 与发布目录的 move_names.tsv
python scripts/dmgtext_moves.py --check              # 验证生成物同步(旧命令 dmgtext_actions.py rust 仍可用)
python scripts/dmgtext_actions.py hunter-arts        # 打印游戏的狩技表（只读）
python scripts/dmgtext_actions.py catalog --weapons  # 重新导出 data/action_catalog.tsv
python scripts/dmgtext_actions.py catalog --check    # 验证动作表同步
python scripts/dmgtext_actions.py quality            # 精度 / 键冲突统计
```

日常只改显示文本时，直接编辑 `data/move_names.tsv` 的 `en` / `zh`，再运行 `python scripts/dmgtext_moves.py`；
这一步不需要游戏解包数据。`moves.rs` 是生成物，不要手改。官方术语与中文名的来源是
`data/action_names_official.json` 和
`data/action_labels_override.json`，只在 `table` 命令中使用。

## 6. 重新生成字体

当前发布字体是 `plugin/assets/NotoSansSC-Medium.otf` 的子集（SIL OFL 1.1）：

```powershell
python scripts/dmgtext_font.py plugin/assets/NotoSansSC-Medium.otf --install
python scripts/dmgtext_font.py --check
```

输出写到 `plugin/assets/dmgtext-name.ttf` 和 `plugin/assets/dmgtext-num.ttf`，元数据写到
`fonts/build.json`；`--install` 会同时复制到
`release/Custom-Damage-Text/romfs/nativeNX/dmgtext/` 和 `FONT-BUILD.json`。
字体缺少招式名用字时脚本会列出缺字并停止，不会写出半成品。

仍可从本机解包的游戏 GFD/TEX 生成原生字体（本地使用，发布包不包含）：

```powershell
$env:MHGU_EXTRACTED = "D:\...\extracted\mhgu_1.4.0"
python scripts/dmgtext_font.py --native --preview fonts/preview.png
```

### 任意字体（TTF/OTF/TTC）

下载或准备好字体后，用一条命令生成插件需要的两份文件并安装到主发布目录：

```powershell
python scripts/dmgtext_font.py "D:\fonts\MyFont.ttf" --install
```

它会：

1. 把 `MyFont.ttf` 子集化为：
   - `dmgtext-name.ttf`（当前表使用的 611 个字符）
   - `dmgtext-num.ttf`（95 个可打印 ASCII）
2. 写入 `plugin/assets/` 和 `fonts/build.json`；
3. 复制两份字体到
   `release/Custom-Damage-Text/romfs/nativeNX/dmgtext/`；
4. 复制字体报告到该 release 的 `FONT-BUILD.json`。

其他选项：

```powershell
# TTC 里选择第 2 个 face
python scripts/dmgtext_font.py "D:\fonts\MyFont.ttc" --font-number 1 --install

# 只生成、不安装
python scripts/dmgtext_font.py "D:\fonts\MyFont.ttf" --out plugin\assets\dmgtext-name.ttf
```

安装后刷新发布清单：

```powershell
python scripts/dmgtext_package.py --skip-build --skip-tests --keep-fonts
```

`--keep-fonts` 保留 release 里已有的字体，只重写 `BUILD-MANIFEST.json` 和
`SHA256SUMS`。注意 `--install` 会覆盖 `plugin/assets/` 和主 release 的两份字体；
想保留旧版请先复制整个 `release/Custom-Damage-Text/`。

> 当前字体是 Noto Sans SC 子集，按 SIL OFL 1.1 发布；许可见
> `fonts/OFL.txt` 和 `release/Custom-Damage-Text/LICENSE-Fonts.txt`。
> 来源与哈希见 `release/Custom-Damage-Text/FONT-PROVENANCE.md`。

## 7. 更新发布包

`release/Custom-Damage-Text/` 是**入库的可安装成品**（NRO、字体、运行时名称表、
`BUILD-MANIFEST.json`、`SHA256SUMS`、`FONT-BUILD.json` 都提交；仓库根 `.gitignore` 用
`!mods/*/release/**/*.nro` 放行 NRO）。只改了 Rust 代码时，`python scripts/mod.py build
custom-damage-text` 会编译并同步 NRO，然后刷新清单；改了名称表或字体时走完整打包：

1. 构建 `plugin/custom_damage_text.nro`（`mod.py build` 或 `cargo forge build --release`）。
2. 字体有改动时先用 §6 重新生成；`move_names.tsv`
   由打包脚本从 `data/` 复制到 `romfs/nativeNX/dmgtext/`。
3. 复制 NRO 并重新生成 `BUILD-MANIFEST.json` 和 `SHA256SUMS`：

```powershell
python scripts/dmgtext_package.py --skip-build             # 跑离线测试后打包
python scripts/dmgtext_package.py --skip-build --skip-tests
```

（该脚本读取当前 NRO / 字体 / 名称表 / 源码，重写清单与哈希；`--skip-build` 表示使用已有
`plugin/custom_damage_text.nro`，`--keep-names` 保留发布目录里已经手工改过的名称表。完整参数见 `python scripts/dmgtext_package.py --help`。）

`SHA256SUMS` 必须和发布目录里的文件一致：任何改动 release 目录的操作之后都重跑一次打包脚本，
再一起提交。

## 8. 版本与发布

本插件在 switch 仓库内开发，不再有独立仓库的 CI / GitHub Release 工作流（旧的
`.github/` 只在独立仓库根目录才会生效，已移除）。发版步骤：

1. 同步更新 `plugin/Cargo.toml` 的 `version` 与 `CHANGELOG.md`；
2. 在仓库根 `python scripts/mod.py build custom-damage-text`，再在本目录
   `python scripts/dmgtext_package.py --skip-build`（含离线测试）；
3. 提交 `release/Custom-Damage-Text/` 的变化。需要对外分发时，把该目录整个打成 zip，
   zip 内顶层就是 `Custom-Damage-Text/`。

## 9. 常见问题

| 现象 | 原因 / 处理 |
| --- | --- |
| `could not find built ELF` | `Cargo.toml` 的 `package.name` 与 target 目录里的文件名不一致；确认包名是 `custom_damage_text` |
| Forge 菜单里没有插件 | NRO 不在 `romfs/nativeNX/plugins/`，或文件名不是 `.nro` |
| 加载时报版本不兼容 | 依赖被解析到 1.5.x；确认 `mhgu-forge = "=1.4.1"` |
| 字体状态显示 missing | 两份 TTF 没有和 NRO 一起放在 `romfs/nativeNX/dmgtext/` |
| `can't find crate for core` | 没装 `rust-src`，或没有用 nightly |
| 链接器报 `arm-none-eabi-gcc` 找不到 | 删除环境变量 `DEVKITARM` / `DEVKITPRO`，让仓库根 `.cargo/config.toml` 使用 `rust-lld` |
| `target specification ... not found` / 找不到 `armv7a-none-eabi.json` | 不在仓库内构建（cargo 找不到仓库根 `.cargo/config.toml`），或 `Cargo.toml` 的 `build =` 路径层级不对 |
| `cargo forge` 找不到 | `cargo install cargo-mhgu-forge --version 1.4.1` |
