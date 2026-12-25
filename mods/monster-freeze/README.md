# Monster Freeze — Forge 插件

MHGU 1.4.0 国际版，Title ID `0100770008DD8000`，main Build ID
`FB08F1D20FD1204F`，AArch32。依赖 `mhgu-forge = "=2.0.0"`（适用于 MHGURecomp 内置 Forge 2.0.0 及 Forge 2.0.0+ 加载器）。

锁定当前前两只活动大型怪物的动画速度、AI/动作、XYZ 位置与朝向（旋转），使怪物彻底静止在原地，同时保留正常受击、扣血、部位破坏与死亡结算。保留原金手指的操作：

- **L + R + 十字键上**：选择怪物，在其下一次原生更新前捕获位置与朝向。
- **L + R + 十字键下**：恢复；上下同时按住时，下优先。
- 松开按键后继续锁定；再次按上不重新捕获。换目标时先下、再上。
- Forge 菜单 `Monster Freeze`（节标题保持 ASCII）支持中文 / 英文（默认中文），见下表。
  关闭 `启用` / `Enable` 会在下一帧恢复已有记录。
- 菜单还有一行诊断：`怪物管理器：不存在` / `Monster manager: not present` 表示当前不在任务里；
  `上次扫描：占用 N 个槽位，N 只大型怪物可冻结。` / `Last scan: N slot(s) occupied, N large monster(s) eligible.`
  是最近一次冻结/恢复扫到的对象槽位数和符合条件的大型怪物数。按了没反应时先看这一行。

| 中文菜单 | 英文菜单 | 作用 |
| --- | --- | --- |
| `启用` | `Enable` | 总开关 |
| `中文菜单` | `Chinese menu` | 切换菜单语言，立即生效 |
| `诊断日志` | `Diagnostic log` | 冻结 / 恢复时写 Forge 日志（默认关，见下文“诊断日志”） |
| `冻结前两只` | `Freeze first two` | 同 L + R + 上 |
| `恢复` | `Restore` | 同 L + R + 下 |
| `已锁定怪物：N` | `Latched monsters: N` | 当前锁定数量 |

中文用插件自带的字体子集 `romfs/nativeNX/monster_freeze/monster-freeze-cjk.ttf`（从 cat-food-lock 的
Noto Sans SC 子集裁出，TrueType `glyf` 轮廓，SIL OFL 1.1，只含 ASCII 和菜单用到的字）；字体缺失或图集
还没重建时自动显示英文，不会画出乱码。字体模块共用 `common/forge/menu_font.rs`，裁字共用
`common/mhgu/menu_font.py`。**中文显示未实机验证。**

冻结时不修改 `actor+0x4A4` 动画层数，而是采用与 `MHGU_DUMMY` 同源的速度归零机制（`param+0x398`、
`actor+0x50C`、`actor+0x64C` 及 `actor+0x13B4/0x13B8` 置零，并拦截 `FN_EN_SPEED` 防止动作脚本改回），
同时跳过 `uEnemy` AI/动作推进（`main+0xA59FC`）与头部追踪（`main+0xA8724`）、锁定 XYZ 与朝向（欧拉角与四元数）、
清零垂直速度与位移增量；受击结算（`main+0xA5900 -> 0x97DDC`）照常运行，当怪物血量降至 `<= 0` 时自动释放锁定并还原速度，
让死亡动画和任务结算正常完成。恢复时还原冻结前记录的原速度倍率（若手动恢复未记录但速度为 0 的对象，则回退写 `1.0f`）。
切换区域或结束任务前先恢复；用于离线单人。**未实机验证**，任务内碰撞、弹药命中、
死亡与显示效果仍需游戏验证。

## 安装与迁移

1. 完全关闭游戏及模拟器，确保旧金手指的运行时 hook 已退出。
2. 已安装旧版时，删除
   `load/0100770008DD8000/Monster-Freeze/cheats/`，并清理其他金手指文件里的
   旧 monster-freeze 条目。通用安装命令是覆盖复制，不会删除这些旧文件。
3. 安装 Forge 加载器，再从仓库根执行：

   ```powershell
   python scripts/mod.py install monster-freeze
   ```

4. 启用模拟器中的 Forge 和 `Monster-Freeze` 模组，重新启动游戏。

成品沿用既有模组目录名：

```text
mods/monster-freeze/release/Monster-Freeze/
  romfs/nativeNX/plugins/monster_freeze.nro
```

插件自动安装 hook，初始锁定数量为零。加载时发现 hook 入口或原金手指 guard 指令不符，
或 Forge 创建 hook 失败，会保持未安装状态，并在 Forge 日志和菜单中说明。替换 NRO 后须
重新启动游戏。

插件可在 MHGU Recomp 上加载：它只用 Forge 的整函数 hook，不改 main 里的单条指令。
旧版在函数内部打的 4 字节补丁会被移植程序忽略，入口跳到空洞 veneer 会在进任务时报
`FATAL: no function at ...` 闪退，详见 [docs/REVERSE.md](docs/REVERSE.md)。

## 实现与依据

- 用 `forge_hook_create` 挂 9 个函数入口，安装前均校验前两条指令字：
  - 三个对象更新分派函数 `main+0xC07640/0xC078A4/0xC079C4`（含原先的六个 `BLX r1`
    更新点），每次分派前后对已锁定怪物各钳制一次；
  - `main+0x6F5A4` 变换入口在原生变换前钳制；
  - `main+0x6D8C4` 构造入口清除同地址旧记录，防止对象分配地址复用；
  - `main+0xB0870`（`FN_EN_SPEED`）对已锁定怪物纯整数清零速度并返回，未锁定怪物尾调用原函数（保留 `s0`）；
  - `main+0xA59FC`（`uEnemy` AI 与动作更新，紧跟受击结算 `0xA5900 -> 0x97DDC` 之后）对存活的已锁定怪物跳过并返回 `1`，血量归零时自动释放并放行死亡流程；
  - `main+0xA8138`（叠加位移并重建矩阵/碰撞体前）入口先钳制位置、旋转并清零位移增量；
  - `main+0xA8724`（头部/颈部朝向追踪）对已锁定怪物直接返回。
- 全部采用纯整数位模式写入：速度字段（`parameter+0x398`、`actor+0x50C/0x64C/0x13B4/0x13B8`）、
  XYZ 坐标（`actor+0x40`、`actor+0x1370`、`parameter+0/+0x40`、本地矩阵第 4 行 `+0xA0..0xA8`、
  世界矩阵第 4 行 `+0xE0..0xE8`）、旋转（`parameter+0x50..0x58`、`actor+0x1390..0x1398`、
  `actor+0xFE8..0xFF0`、四元数 `actor+0x50..0x5C`）以及速度/位移清零（`parameter+0x5C`、`actor+0x1380..0x1388`）；
  不触碰动画层数 `actor+0x4A4` 与世界矩阵齐次列 `+0xBC/+0xCC/+0xDC`（否则会破坏 `MtMatrix44::inverse` 与包围球缩放导致贴图/渲染异常）。
- 快照保存在插件内；不写 main 的任何字节，不再使用 `main+0x13F1E00` 空洞。
- 选中对象的条件与原金手指一致：活动对象、`actor+0xB5F7` 分类字节**等于 0**、
  参数指针有效（`parameter..parameter+0x39C` 可读写）且未死亡，取前两只。
- 每帧重新解析 manager，每次处理用一次 `svcQueryMemory` 验证其内存区间。actor 与
  parameter 与 manager 同块时不再追加系统调用；不同块时逐块确认可读写（最多 16 块），
  任何一块不满足即跳过。原生分派返回后重新检查成员关系和内存区间，不沿用分派前的
  对象引用。没有锁定怪物时全部 hook 均不做系统调用。

### 诊断日志

菜单勾选 `诊断日志` / `Diagnostic log`（配置键 `diagnostic`，**默认关**）后，冻结、恢复时各写一行 Forge
日志（`info`），行在每帧回调里输出，hook 里只往插件内 8 条的队列记数。关着时 hook 不入队；
刚关掉时队列里剩下的事件直接丢弃，重新打开也不补写：

```text
[monster_freeze] freeze actor=30010000 xyz=100.00,4.00,-200.00
[monster_freeze] restore actor=30010000 xyz=100.00,4.00,-200.00
```

- `freeze`：原生 pin 第一次采样坐标、开始锁定的那一刻（按 L+R+Up / Freeze 选中时还没有坐标，不记）。
- `restore`：L+R+Down、Restore 按钮或关掉 Enable 放开的对象；还没采样过坐标的写 `xyz=-`。
- `release`：对象的参数指针变了（换模型）或怪物 HP 归零（死亡），插件主动放开并还原速度；`lost`：对象离开 manager、失效或被构造
  入口复用，插件只丢记录、不读对象。
- `actor=` 怪物地址；`xyz=` 锁定的 `+0x40/+0x44/+0x48`（冻结时本来就记下的值，写日志不另读怪物内存）。
- 浮点非有限或绝对值 ≥ 1e6 时显示 `#` 加十六进制。队列满时多出的事件计数，下一帧写一行 `warn`。
- 不新增导入（`forge_log` 原本就在）。**未实机验证。**

地址、指令字、调用者、寄存器及栈约定见 [docs/REVERSE.md](docs/REVERSE.md)。
插件不修改 `main+0x954640` 的动画申请入口；离线测试覆盖该入口已有 Backroll 跳转时
仍能安装本插件。

## 构建与离线验证

使用仓库公共 nightly、ARM32 目标和 rust-lld 配置：

```powershell
$py = "D:\Software\miniconda\envs\mh\python.exe"
& $py -B mods/monster-freeze/scripts/build_menu_font.py   # 菜单中文有变化之后(需要 fontTools)
& $py scripts/mod.py build monster-freeze
& $py -B -m unittest discover -s mods/monster-freeze/tests -v
& $py -B scripts/re/forge_loader_check.py --plugin target/armv7a-none-eabi/release/libmonster_freeze.so --loader ../Windows-MHGURecomp/mhgurecomp.exe --loader-version 2.0.0
```

`test_menu_text.py` 检查中英文两张表一一对应（`###` 之后的 ImGui ID 相同）、字体覆盖全部菜单字、
release 副本已同步、字体是 `glyf` 轮廓。

测试依赖见 `tests/requirements.txt`。`test_forge_plugin.py` 在 Unicorn 中装载构建后的
ELF、应用 ARM 动态重定位并模拟 `forge_hook_create`（按 64 字节写 sret 记录，原函数用
跳板代替），直接执行 Rust 状态机和 9 个 detour。覆盖按键组合、十个槽位、菜单命令、
重复冻结、槽位重排、参数变化、构造复用、分派中删除对象、速度拦截与还原、AI/动作跳过、
HP 归零自动释放（死亡放行）、旋转与位移清零、头部追踪跳过、内存权限（含 `parameter+0x39C` 尾部跨页）、
跨内存块对象、菜单诊断、冻结 / 恢复日志行（含 `lost` 不查内存、垃圾浮点显示十六进制、诊断日志关闭时不输出）、
安装冲突、hook 创建失败和安装不写 main，并对同一组分类字节同时回放原金手指与
插件，要求选中的对象一致；同时审计全部 hook 可达代码无 VFP/NEON、自旋原语或 panic 调用，
并检查 detour 前后的 callee-saved 寄存器、32 个 D 寄存器（含 `FN_EN_SPEED` 的 `s0`）和栈指针。

真实 `memory.bin` 的坐标/朝向拷贝指令（`0xC27CC`）也参与回放：延迟位移、朝向改动与连续二十次合成受击同时发生时，
插件仍锁住 XYZ 与朝向。测试中的生命值和受击队列字段是合成数据，游戏偏移证据列在逆向文档中。
缺少解包镜像时，相应原生指令用例会跳过。

## 配置文件

菜单里的 Enable 开关、菜单语言和诊断日志开关保存到 `savedata:/monster_freeze.ini`：

```ini
[general]
enabled = 1
language = 1      ; 0 = English, 1 = 中文
diagnostic = 0    ; 1 = 冻结 / 恢复时写 Forge 日志
```

- 启动时读取；文件不存在或为空时写入默认值。`language`：`0` = 英文，`1` = 中文（默认；其他值按默认
  处理并写日志）。`diagnostic`：非 `0` 即开。旧版本生成的配置没有 `language` / `diagnostic` 键，照常读取，
  按默认（中文、诊断关）。
- 改了设置后自动保存：每帧回调发现设置与文件里的值不同、且静置约 45 帧（30 fps 约 1.5 s）后写一次盘
  （`common/forge/autosave.rs`；未实机验证）。
- 读在加载时、写在每帧回调（绘制线程）里进行，hook 里不碰文件。
- 解析与 monster-min-hp、hyper-parts 共用 `common/forge/config.rs`：文件不是 UTF-8 或超过
  4 KB 时用默认值，不覆盖原文件。

导入符号（25 个）：`forge_hook_create`、`forge_input_isDown`、`forge_mem_getMainTextAddr`、
`forge_log`、`forge_log_getLevel`、`forge_fs_mountSaveData`、`forge_fs_getSaveDataMountPoint`、
`forge_fs_unmountSaveData`、13 个 ImGui 函数（含中文字体用的 `ImFontAtlas_AddFontFromFileTTF`、
`igPushFont`/`igPopFont`、`igGetStyle`、`igGetFrameCount`、`igSetCurrentContext`），以及
`malloc`/`realloc`/`free`、`__aeabi_unwind_cpp_pr0`；不再导入 `forge_patch_*`。已用
`forge_loader_check.py` 对本机加载器（`../Windows-MHGURecomp/mhgurecomp.exe`，Forge 2.0.0）核对，全部存在。

## 历史回归

旧版成品已移到 `reverse/monster_freeze.position_latch.FB08F1D20FD1204F.txt`。
`scripts/build_monster_freeze.py` 只生成或核对这个归档文件，不再写 `release/`。
原版动画冻结 fixture 与 DMNT/ARM 回归保留；修改模拟器金手指和启用状态的旧
`restore_monster_freeze.py` 已移除。

```powershell
python -B mods/monster-freeze/scripts/build_monster_freeze.py --check
python -B mods/monster-freeze/tests/run_yuzu_vm_tests.py
```

第二条命令使用哈希核对过的 `common/dmnt-vm/upstream/` Yuzu 源码和 MSVC 工具链，
独立回放归档金手指。游戏验证步骤：干净重启后，在移动攻击中冻结怪物，松开按键等待
原先的延迟位移时间，连续使用通常弹与贯通弹，再按下恢复，最后确认切换区域前锁定
数量为零。
