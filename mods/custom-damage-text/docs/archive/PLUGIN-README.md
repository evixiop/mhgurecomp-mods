# custom_damage_text 重建工程（归档）

> 归档说明：本文是早期重建工程 README，`src/` 等路径按 `plugin/` 源码树书写。
> 当前目录结构与构建步骤见 [`../../README.md`](../../README.md) 和
> [`../BUILD.md`](../BUILD.md)。

根据原版 `custom_damage_text.nro` 逆向重建的 Rust 源码，用于二次开发。
在差分模拟测试中,本工程的行为与原版逐项一致(见下文"验证")。完整逆向文档见 [../ARCHITECTURE.md](../ARCHITECTURE.md)。

## 构建

```sh
rustup toolchain install nightly --component rust-src   # rust-toolchain.toml 会自动选用 nightly
cargo install cargo-mhgu-forge --version 1.4.1 --locked
cargo forge build --release                              # 产物: ./custom_damage_text.nro
```

- 链接使用 Rust 自带的 `rust-lld`(配置见 `.cargo/config.toml`),**不需要 devkitARM**。如果想改用 `arm-none-eabi-gcc`,删掉其中的 `[target.armv7a-none-eabi]` 段,并设置 `DEVKITARM`。
- `Cargo.toml` 必须保持 `mhgu-forge = "=1.4.1"`。版本号会写进插件,Forge 1.4.x 加载器只接受 1.4 的插件;若写成 `"1.4.1"`,Cargo 会解析到 1.5.0。
- 安装:用产物替换 mod 里的 `romfs/nativeNX/plugins/custom_damage_text.nro`,字体沿用原 mod 的 `romfs/nativeNX/dmgtext/*.ttf`。

## 源码结构

| 文件 | 内容 |
|---|---|
| `src/lib.rs` | 入口(装 5 个 hook、语言检测、自检)、5 个 hook、命中 → 入队 → 诊断日志 |
| `src/state.rs` | 设置、记录栈、`Entry`(224 B)与环形队列、相机槽(seqlock) |
| `src/render.rs` | 字体加载、Forge 菜单、每帧绘制:投影、布局、配色、描边、测试数字 |
| `src/moves.rs` | 362 条招式名表 + FNV-1a 64 键 + 二分查找(编译期检查表是否有序) |
| `src/lang.rs` | 游戏 / 主机语言检测、中英文选择 |
| `src/probe.rs` | 诊断用资源路径探测 |
| `src/mem.rs` | 指针可读性检查(svcQueryMemory + 缓存) |

每个函数注释里标了原版地址,对应关系见 ARCHITECTURE.md §10。

## 常见改法

| 想做的事 | 位置 |
|---|---|
| 改颜色 | `render.rs` 的 `NORMAL / WEAK / CRIT / CRIT_MARK`(ImU32 低 24 位 = R \| G<<8 \| B<<16) |
| 改弱点阈值(默认 hz×100 ≥ 44.5) | `render.rs` `draw_entry` 的 `scheme` 判断 |
| 改字号、间距、弹出、淡出曲线 | `render.rs` `draw_entry`;基准字号在 `BASE_FONT_PX` |
| 改描边 | `render.rs` `draw_text_outlined` / `RING` |
| 只显示自己的伤害 | `lib.rs` `on_damage`:在 `let local = …` 之后加 `if !local { return; }`(原版对他人伤害只缩小 0.8) |
| 新增菜单项 | `state.rs` `Settings` 加字段,`render.rs` `menu()` 加控件。设置不会保存;需要持久化时,可开启 mhgu-forge 的 `config` feature(ini) |
| 给新招式加名字 | 见下 |
| 给普通攻击补名字(拔刀斩等) | `python scripts/dmgtext_actions.py rust` 重生成 `src/actions.rs`; 精度与限制见 [../ACTIONS.md](../ACTIONS.md) |

**给新招式加名字**:
1. 游戏里在 Forge 菜单打开 *Diagnostic log*,然后用该招式命中怪物。
2. 运行 `python scripts/dmgtext_move_key.py <模拟器日志>`。它会为每个未收录的命中输出一行 `Move { … }`,并指出应插在哪一行之后。
3. 把这一行粘进 `moves.rs` 的 `TABLE`,填上中英文名。表必须按键升序;插错位置会编译失败。
4. 中文名用到的字必须在 `dmgtext-name.ttf` 里(现在是 554 字形的 Noto Sans SC 子集,覆盖游戏
   自带术语的全部用字);要再加字用 `python scripts/dmgtext_font.py <完整 Noto Sans SC 字体>`
   重做子集。招式名优先用游戏自带术语,映射在 `../action_names_official.json`。

**只改招式名、不想重编译**:对原版 NRO 用 `scripts/dmgtext_patch_moves.py`。

**普通攻击的名字**走另一张表:`src/actions.rs`(生成物, 勿手改)。原版 FNV 表只收录特色招式,
这张表用**同一把键**覆盖全部判定框记录——键的 9 个字段经实机诊断日志核对后确认都是记录字段的
拷贝,所以 1026 条记录的键都能离线算出。菜单里的 *Name plain attacks* 是它的开关。改模板或
`action_names_zh.json` 后重新生成即可;推导过程、精度与限制见 [../ACTIONS.md](../ACTIONS.md)。

查表用的动作值取自攻击对象的 `0x9C`(记录 MotionValue 的拷贝),不是 `0x38`(练气加成后的有效值)。
单条记录的标注有误时改 `../action_labels_override.json`(键 `weXX:下标`),不要动生成的模板缓存。

## 注意事项

- hook5(`camera_matrices`)对应的游戏函数是 hard-float,通过 s0 传入浮点参数。detour 里只能用整数指令:不要在这里做浮点运算,也不要拷贝 `f32` 数组;拷贝已经写成逐字 volatile 拷贝。其它 detour 在调用 `original!` 之前也应避免浮点运算。
- 所有游戏偏移只适用于 MHGU 1.4.0 国际版(main build id `FB08F1D20FD1204F`);语言检测还依赖 1.4.0 自带 nnSdk 的偏移。
- `examples/` 是 `scripts/dmgtext_patch_moves.py` 的改名示例,与本工程编译无关。

## 验证

```sh
cargo forge build --release
python tests/test_dmgtext_port.py -v        # 在仓库根目录运行; 需要 .test-deps 里的 unicorn
```

`scripts/dmgtext_emu.py` 用 Unicorn 同时加载原版和本工程的 NRO,并把所有导入替换成记录桩。测试对两者喂入同一组合成命中、相机、语言和菜单操作,要求日志、控件、文字测量和每一次 AddText 调用完全一致。改动行为后测试必然会报差异;这类有意的改动可以把相应断言改成针对新行为的检查。

**尚未在模拟器或真机上实测。** 首次使用时请确认菜单可调、飘字位置和颜色正确、招式名语言符合预期。
