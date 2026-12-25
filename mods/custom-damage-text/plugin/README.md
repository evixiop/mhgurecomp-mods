# plugin — Rust / Forge 源码

`custom_damage_text` 插件（0.6.0）。构建产物是 `plugin/custom_damage_text.nro`（不入库），
`python scripts/mod.py build custom-damage-text` 会把它同步到入库的
`release/Custom-Damage-Text/romfs/nativeNX/plugins/`。插件源码以 MIT 发布，
随包字体是 Noto Sans SC 子集（SIL OFL 1.1）。

## 源码地图

```text
游戏线程(hook)                              绘制线程(Forge 每帧回调)
hit     命中分发 / 肉质 / 部位伤害 ── queue ──┐  lib::forge_onImGuiFreeRender
camera  视口渲染 / 相机提交 ────── 快照 ─────┤    config  读写设置
                                           ├─→ popup   收命中、查名字、投影、画字
                                           │    diag    诊断日志
                                           └─→ menu    Forge 菜单(forge_onImGuiRender)
```

| 文件 | 线程 | 内容 |
| --- | --- | --- |
| `src/lib.rs` | — | Forge 入口（`forge_onLoad` / `onInit` / `onImGuiInit` / `onImGuiRender` / `onImGuiFreeRender`）、毫秒时钟、`Owned<T>` |
| `src/game.rs` | — | **唯一写游戏偏移的地方**；证据在 `../docs/EVIDENCE.md` |
| `src/hooks.rs` | 初始化 | 用 `forge_hook_create` 安装 hook、核对入口指令字；记录 128 B 静态存储 |
| `src/hit.rs` | 游戏 | 命中分发 / 会心肉质(`AFFINITY`) / 部位伤害三个 hook，把一次命中写进队列 |
| `src/camera.rs` | 游戏 + 绘制 | 视口渲染 / 相机提交两个 hook，抓主画面的 view/proj，带序号缓存与投影 |
| `src/queue.rs` | 跨线程 | 单生产者单消费者环形队列，64 槽 × 16 字，双方都不等待 |
| `src/style.rs` | 绘制 | 6 档 `Tone`、`ToneVisible` 开关、2 套内置配色预设（原生/曙光）、`Stacked`/`Inline` 排版、柔色招式名、自适应描边与缓动曲线 |
| `src/popup.rs` | 绘制 | 字体加载、宽度缓存、6 行 2D 防重叠、边缘夹取、描边、测试/六连预览 |
| `src/names.rs` | 绘制 | 招式键（FNV-1a 64）、四层合并（`user_names.tsv` 精确 key > `@原名` 批量改名 > `move_names.tsv` > 内置 `MOVES`）、零泄漏热重载 |
| `src/moves.rs` | — | **生成物**：830 键（362 特色 + 468 普通攻击），`scripts/dmgtext_moves.py` 生成（同时生成 `release/.../MOVE-NAMES.md`） |
| `src/config.rs` | 绘制 | 设置、夹取、`savedata:/custom_damage_text.ini` 读写与防抖 |
| `src/files.rs` | 绘制 | 经 `MtFile` 读写文件、挂载 savedata；失败都是返回值 |
| `src/menu.rs` | 绘制 | Forge 菜单里的 "Custom Damage Text" 一节 |
| `src/diag.rs` | 绘制 | 诊断日志：每次命中一行、每 5 s 一行统计 |
| `src/lang.rs` | 绘制 | 游戏语言检测（`nn::oe::GetDesiredLanguage`）与强制语言 |
| `src/mem.rs` | 任意 | `svcQueryMemory` 可读性检查 |
| `assets/` | — | `NotoSansSC-Medium.otf`（字体源）与 name/num 子集；发布时复制子集到 `romfs/nativeNX/dmgtext/` |

目标描述、链接脚本、`build.rs` 和 cargo 配置不在本目录：见仓库根 `.cargo/config.toml`、
`rust-toolchain.toml` 和 `common/forge/`（`Cargo.toml` 用 `build = "../../../common/forge/build.rs"` 引用）。

## 构建

```powershell
python scripts/mod.py build custom-damage-text   # 仓库根; 或在本目录 cargo forge build --release
```

完整工具链、测试、字体/招式表再生成和打包步骤见
[`../docs/BUILD.md`](../docs/BUILD.md)。

## 不要破坏的约束

- **不要去掉 `mhgu-forge` 的 `=2.0.0` 版本锁**：面向 Forge 2.0.0+ / 新版 MHGURecomp。
- **detour 调原函数前不碰 VFP 寄存器**：游戏是 hard-float，插件是 soft-float；相机提交的
  浮点参数在 `s0`。所以不用 `#[forge::hook]`，detour 只做整数运算。
- **hook 记录不要缩小**：Forge 2.0.0 的 `Hook` 为 24 B，每条静态记录仍保留 128 B 冗余。
- **游戏偏移只写在 `game.rs`**，并在 `docs/EVIDENCE.md` 和 `tests/test_dmgtext_game.py` 里有证据。
- **hook 里不加锁、不写日志、不碰文件、不用浮点**；跨线程只经 `queue` 和相机快照。
- **不要手改 `moves.rs`**：改 `data/move_names.tsv` 后运行 `python scripts/dmgtext_moves.py`。
- 插件是 `no_std` + `panic = "abort"`：不要引入依赖 `std` 的 crate，处理外部数据不用 `unwrap` / `expect`。
