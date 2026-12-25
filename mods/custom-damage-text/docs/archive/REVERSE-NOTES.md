# Custom Damage Text (MHGU) 逆向 — 阶段结论

> **已被取代**: 本文是早期阶段笔记, 其中若干字段/函数结论已被推翻(更正列表见 ARCHITECTURE.md §11)。以 [../ARCHITECTURE.md](../ARCHITECTURE.md) 及分册 HIT_PATH.md / RENDER.md / INIT.md 为准。

> 对象: `original/damage_text_original.nro`(原版)
> SHA-256 `f4c9d57e064cdf15a5e6ebebe7d97e87fe5644359078aa2313ffe7488e3aaea4`,65536 字节
> 地址基准:**插件相对**(文件偏移 = 插件地址);游戏侧地址 = main 模块相对偏移。
> 本目录产出:`plugin_arm.asm`(线性反汇编,含字面量/字符串注释)、`symbols.tsv`、`relocations.tsv`、`strings_ascii.tsv`、`strings_utf8.tsv`、`metadata.json`、`moves_table.{tsv,json}`、`deps/`(mhgu-forge 等 crate 源码)、`game_hooks/`(5 个被挂钩游戏函数的反汇编)。

## 1. 容器与构建链

- NRO0 / ELF32,ARM(v7)小端、ARM 模式。段:text `0x0-0x8000`、rodata `0x8000-0xD000`、data `0xD000-0x10000`;BSS 追加分配 0x8000 字节(BSS 基址 = 插件+0x10000,镜像到 +0x173D8)。
- 由 **Rust nightly + `mhgu-forge` 1.4.1**(forge / forge-rt / forge-sys / forge-macros)+ `cargo-mhgu-forge` 构建;自定义 target `armv7a-none-eabi.json`(os=switch、软浮点、PIC、panic=abort、动态链接),链接脚本 `switch32.ld`,linker=`arm-none-eabi-gcc`。
- 插件自带源码模块(panic 路径泄露):`src/lib.rs`、`src/moves.rs`、`src/state.rs`、`src/lang.rs`、`src/probe.rs`、`src/render.rs`。
- 导出入口: `forge_onLoad@0x490C`、`forge_onInit@0x41D0`、`forge_onImGuiInit@0x3D6C`、`forge_onImGuiRender@0x3ED0`、`forge_onImGuiFreeRender@0x3098`;`init/fini@0x574C`。
- 宏对应关系(`mhgu-forge-macros`):`#[forge::entry]` → onLoad 写 `required_version=1.4.1` + onInit 内初始化 logger;`#[forge::hook(offset=…)]` + `install_hook!` 生成 detour(会调用 `forge_hook_getContext`);`#[forge::imgui_render]` / `#[forge::imgui_free_render]`。
- 加载器(Fexty forge, C++)契约:扫描 `app:/nativeNX/plugins/*.nro`;只校验 `major.minor`(需 1.4.x);依次调 onLoad → onInit → ImGui 三件套;`forge_onUpdate` 仅在插件导出时调用(本插件**未导出**,改用自己的 hook)。hook 机制 = 2 指令内联补丁(`ldr pc,[pc,#-4]` + 目标字),`original` 指向 JIT 跳板;`forge_hook_getContext` 用 TLS(本插件未用带上下的 install,getContext 是宏样板)。

## 2. 五个游戏侧 hook(均为函数入口)

| # | main 偏移 | 插件 detour | original 槽(BSS 偏移) | 作用(现状结论) |
|---|-----------|-------------|------------------------|----------------|
| 1 | +0x170968 | 0xEA0 | +0x72CC | 对象作用域派发:把 {arg1, arg2(对象指针), [arg3+0], [arg3+4], [arg3+8], 0} 压入 [Record;8] 栈,调用原函数,返回时弹栈 |
| 2 | +0x178660 | 0x1D4 | +0x72A0 | 7 参数;第 6 参(sb)对象首字 = vtable;校验对齐后在记录数组中按 arg1 命中并写 rec+0x14 = vtable |
| 3 | +0x9D6F8 | 0x206C | +0x72EC | 命中/攻击处理(返回 s16 > 0);匹配 rec+4 == arg0 后拷贝对象 +0x0C..+0x64 命中数据,查招式表,组装 Entry 入队;诊断模式走 probe 日志 |
| 4 | +0xB8909C | 0x1D5C | +0x72E4 | 原子保存 state+0x20 = arg0 → 调原函数 → 还原(「当前对象」跟踪) |
| 5 | +0x885844 | +0x1DC0 | +0x72E8 | 每帧相机/变换:计数 [state+0x54/0x58]++,拷贝两块 16B 数据到 BSS+0x38B8 相机槽;含分辨率范围校验 |

- 5 个 detour 各有一处 `forge_hook_getContext@plt` 调用(0xECC/0x1FC/0x209C/0x1D84/0x1DE8),与 `#[forge::hook]` 宏样板一一对应。
- 游戏侧函数身份识别详见 `game_hooks/HOOKS_IDENTIFIED.md`(待子代理完成)。

## 3. BSS 布局(BSS 基址 = 插件+0x10000)

- `BSS+0x00B0 .. +0x38B0`:**伤害飘字队列 `[Entry; 64]`,每条 224 字节**;写指针 u32 @`BSS+0x38B0`(环形,`idx & 0x3F`);队列自旋锁字节 @`BSS+0x729C`(ldaexb/strexb)。
- `BSS+0x38B8`、`BSS+0x3948`:相机/变换捕获槽 ×2(每个 144 字节,含两个 64B 矩阵块,由 hook5 detour 写入)。
- `BSS+0x39D8`:**记录栈 `[Record; 8]`**(每条 24B),count u32 @`BSS+0x3A98`(= 结构 +0xC0)。
- `Record` = { +0x00 u32; +0x04 对象指针(命中匹配用); +0x08 u64(由 arg3 指向的 3 个字,含 vldr d16 读取); +0x10 u32; +0x14 vtable(由 hook2 写入) }。
- `BSS+0x72xx` 杂项静态:hook original 指针(+0x72A0/0x72CC/0x72E4/0x72E8/0x72EC)、队列锁标志(+0x729C)、hook5 暂存(+0x72B4/0x72B8)、相机计数(+0x72F0/0x72F4)。

## 4. 招式表(.data `0xD0D0` 起,362 条 × 24 字节)

- 布局:**{ +0x00 zh: &str(ptr,len); +0x08 key_lo(k1): u32; +0x0C key_hi(k2): u32; +0x10 en: &str(ptr,len) }**。
- 排序:按 64 位键 `(k2 << 32) | k1` 升序(观察:k2 严格递增);运行时**二分查找**(插件 `0x550` 函数,LLVM 展开,首探下标 181,首个比较键被烘成常量 `0x4F5199FE`(低) / `0x887D2E02`(高) — 待与 record[181] 核对)。
- 键 = **FNV-1a 64 位哈希**(初始 `0xCBF29CE484222325`,质数 `0x100000001B3` 以 `h*0x1B3 + (h<<40)` 展开),输入 = 命中对象的 20 字节字段序列(按 0x550 指令流):`u8@0x6C, u8@0x57, u16@0x9C, u16@0xA6, u16@0xA8, u16@0x40, u16@0x52, u32@0x94, u32@0x98`(小端)。
- 362 条记录中英文名唯一值只有 99 / 100 个:同一显示名对应多条动作记录(如 `Trance Slash`×43、`Energy Blade`×15、`Super Amped Element Discharge`×12),即一次招式按多段动作记录展开。
- 全表已导出(`moves_table.tsv/json`,含键、串偏移);配对语义已用可靠样本验证(升龙击↔Shoryugeki、樱花气刃斩↔Sakura Slash、混沌刃药↔Chaos Oil、练气解放圆月斩↔Unhinged Spirit、暴风之斧↔Tempest Axe、镜花之式↔Critical Juncture 等)。
- 表引用点:函数 `0x550`(哈希+二分,返回记录指针/名字);其调用者 = `0x13CC`(待定函数)与 hook3 detour 的 `0x2958`。

## 5. 设置与静态数据(.data)

- `0xF2F0`:默认值组 `{1, 1, 1.0f, 1.3f, 46.0f, 1, …}`(候选:enabled / 诊断 / size=1.0 / rise?=1.3 / 时长?=46 / …),被菜单、hook3 detour(0x2328、0x251C、0x2978)等多处引用;菜单各控件读写的就是这片字段(字段映射由 `PLUGIN_RENDER_MENU.md` 给出)。
- `0xF328` 起:若干 Rust vtable/函数指针表(0x495C、0x4AB0、0x4CD8、0x50C4、0x4FA8、0x50B8)。
- **未发现配置文件读写字符串** → 设置只驻内存,不落盘,重启重置。

## 6. 字符串/日志/资源

- 菜单:`Custom Damage Text` / `Enabled##dmgtext` / `Size##dmgtext` / `Duration (s)##dmgtext` / `Rise (px)##dmgtext` / `Diagnostic log##dmgtext` / `Move names: {system language, English, Chinese}##dmgtext` / `Show test number##dmgtext`。
- 字体(romfs):`app:/nativeNX/dmgtext/dmgtext-num.ttf`(95 字形,ASCII 0x20-0x7E)、`dmgtext-name.ttf`(234 字形,ASCII + 134 个汉字)。
- 日志格式:`[dmgtext] loaded, hooks installed at text base …`;`[dmgtext] dmg= … local= … kind= … atk= … part= … val= … mode= … hz= …`;`[dmgtext] src dmg= … atk+ … path= …` / `… no resource path found`;`[dmgtext] camera captured: … viewport …`;`[dmgtext] stats cam_calls= … cam_now= … other_vt=main+ … other_vp= … proj_ok= … proj_fail= …`;`[dmgtext] projection: row-vector / column-vector / not yet determined`;`camera: main! / none / fallback`;语言检测 `[dmgtext] language: …`(console language 经 `main+0x183822C` 的 GOT 槽取函数调用;`game desired language` 另有来源)。
- 语言显示文案:`Move names: English (forced)/Chinese (forced)/language unreadable, using English/Chinese (console language)/Chinese (game language)/English (console language)`。

## 7. 构建链与二次开发路径

- 重建:`cargo install cargo-mhgu-forge --version 1.4.1` → `cargo forge new` → `cargo forge build --release`;依赖 nightly + `rust-src` + `arm-none-eabi-gcc`(链接器)。
- 本机现状(2026-10-28):rustup 已有 nightly(msvc);**arm-none-eabi-gcc 未安装**;`cargo forge` 未安装。
- 免重编译改造:
  - (a) 字体:直接替换 romfs 中两个 TTF(同名即可,无需改 nro);
  - (b) 招式名:表在 .data 0xD0D0;等长改名可直接原地替换字符串字节;更长/更短名可写入 rodata/data 的空白区(已扫描,见后)后改 (ptr,len) — **键(k1/k2)不需要改**,因为哈希输入是游戏侧字段而非名字。
- 已解出的 362 条名表可直接生成 `moves.rs` 源码,用于从源码重建。

## 7.5 第二轮补充(2026-10-28 晚)

- **查表函数 0x550 已完全确认**。record[181] 的键 = `key_lo=0x4F5199FE, key_hi=0x887D2E02`,与 0x770 处 `movw/movt` 立即数一致 → 表为 `const` 有序数组,LLVM 将首探下标 181 的键常量折叠进代码;二分步进序列 181→90→45→23→11→6→3→1→1(共 361)。
- 0x550 返回 `Option<&str>`:`(r0=ptr, r1=len)`;参数 `(obj, use_cn)`:`use_cn == 0` 返回英文名(rec+0x10/+0x14),非 0 返回中文名(rec+0/+4);未命中返回空 `(0,0)`。
- 0x550 调用者:① 函数 0xFC8 内 0x13CC(`use_cn` 由语言枚举推得:枚举==2 → CN、`[lang+8]==1` → CN、`[lang+0x10]==1` → CN);② hook3 detour 0x2958(诊断分支,`use_cn=1`;调用前有 150 单位节流 `cmp r1,#0x96`;仅“未命中”时继续 probe 的 path 扫描逻辑)。
- **伤害入队细节**(hook3 detour 0x24BC-0x2514):队列自旋标志字节 @BSS+0x729C(ldaexb/strexb);目标槽 = BSS+0xB0 + 224×(idx & 0x3F),idx u32 @BSS+0x38B0;把 sp+0xC0 处的 224B 快照经 helper 0x7478 拷入;idx++ 后释放标志。随后 0x2518 检查 `settings[0]`(字节)决定是否构建 `[dmgtext] dmg= …` 日志 → 该字节更像 **Diagnostic log 开关**(待与菜单映射核对;`Enabled` 若为独立字段则门控在别处)。
- **补丁可用空白区**:rodata 尾部 `0xC200-0xD000`(≈3.5KB)与 data 尾部 `0xF53D-0x10000`(≈2.7KB)全零;引用扫描(见下方脚本输出)若无命中即可安全写入替换字符串。
- **本机工具链现状**:`nightly-x86_64-pc-windows-msvc` 安装损坏(`missing manifest`);未装 `arm-none-eabi-gcc`;`cargo forge` 未安装 → 重建前需先 `rustup toolchain install nightly --component rust-src` + 安装 ARM GNU Toolchain。
- 已生成重建素材:`../../plugin/src/moves.rs`(362 条,含中英名与键)。
- hook4 detour 补充:交换 `state+0x20` 前后还原子自增 `state+0x28` 计数;并校验 4 个参数指针(≥0x10000 且 4 字节对齐)后读取 `[arg0+0x24]`。
- hook5 detour 补充:相机槽写入 BSS+0x38B8/0x3948(每个 144B,含两个 64B 块),带分辨率范围校验;计数 [BSS+0x72F0/0x72F4]++。

## 7.6 第三轮补充(2026-10-28 深夜,续)

- **五个 detour 的语义(定稿)**:
  - **hook1**(0xEA0, main+0x170968, 8 参数):实体帧分发。把 `{arg1, arg2, [arg3], [arg3+4], [arg3+8], 0}` 压入记录栈 `[Record; 8]`(BSS+0x39D8,count u32 @BSS+0x3A98),调用原函数,返回后弹栈。arg3 为 3 个字的位置/朝向向量。
  - **hook2**(0x1D4, main+0x178660, 7 参数):若 arg5 为有效对象指针且记录栈顶 `rec[0] == arg1`,把 `[arg5]`(vtable)写入 `rec+0x14`。
  - **hook3**(0x206C, main+0x9D6F8):命中处理(返回值 s16 ≤ 0 提前退出)。匹配 `rec[4] == arg0` 后:读 `[rec+0]` 对象、`[rec+0x14]` vtable、rec 位置向量;把命中记录字段 `[obj+0x2C..0xB4]` 逐字拷到栈;构建 **224B Entry**;入队(见下);再走诊断日志(probe:`src dmg= atk+ path=` 与状态:`dmg= local= kind= atk= part= val= mode= hz=`)。
  - **hook4**(0x1D5C, main+0xB8909C):原子交换 globals+0x20(当前对象)=arg0 → 调原函数 → 还原;递增 globals+0x28。另校验 4 个指针参数并读 `[arg0+0x24]`。
  - **hook5**(0x1DC0, main+0x885844):相机/渲染捕获。校验 `[当前对象+0x24]` 的 vtable:与 `main+0x1730D0C`(已知类)相等则取槽 0,否则把 vtable 主模块偏移记入 globals+0x18(日志的 other_vt)、把两个 u16 打包记入 +0x1C(other_vp);校验视口(width 0x280..0x1000,height 0x168..0x1001);计数 globals+0x54/0x58(cam_calls);把 2×64B 矩阵 + 16B 视口数据存入 BSS+0x38B8/0x3948(每槽 144B)。
- **BSS 布局(插件+0x10000 起)**:`+0x00B0..0x38B0` 伤害队列 `[Entry; 64]`(每项 224B,环形);`+0x38B0` 写索引 u32;`+0x38B8/0x3948` 相机槽 ×2(144B);`+0x39D8` 记录栈 `[Record; 8]`(24B×8)+ count @+0xC0;`+0x729C`(即 plugin+0x1729C)静态块:字节锁 @+0、hook2/hook1/hook4/hook5/hook3 original 指针 @+4/+0x30/+0x48/+0x4C/+0x50、+0x18/+0x1C/+0x20/+0x28/+0x54..0x60。
- **辅助函数**:`0x550(obj, use_cn) -> Option<&str>` 招式名查表(FNV-1a64 + 二分);`0x904(ptr, len) -> bool` 内存可读性检查(forge_mem_queryMemory 包装);`0x7478` = memcpy;`0x6E74` = 越界 panic(参数=长度);`0x494C` = mem::text_addr 包装;`0x15C`/`0x57F4` = 日志输出。hook3 内 `bl 0x550` 两处:0x2958(诊断,use_cn=1)与 0x13CC(Entry 构建路径,use_cn 由语言状态算:lang==2|[lang+8]==1|[lang+0x10]==1)。
- **语言**:控制台语言经 `main+0x183822C` GOT 槽取的函数指针调用(扫描 MOD0 校验 SDK 模块);结果前缀 'z''h' → 1(中文),否则查表 `0xA0B0[u32-6]`(u32=前 4 字节)得 1/2,默认 2;`game desired language` 另有来源;结果存静态结构(指针 @.data 0xF454 → plugin+0x173D0)。
- **设置块 @plugin+0xF2F0(24B)**:+0x00 u8(enabled,闸控诊断日志)、+0x04 u32(初值 1,会快照进 globals+0x5C/0x60)、+0x08 f32 1.0、+0x0C f32 1.3、+0x10 f32 46.0、+0x14 u32 1。字段名以菜单报告(子代理 B)为准。
- **可用空白区(≥16B 全零且无任何引用)**:0xA230(66B)、0xA371(111B)、0xA405(39B)、0xC200(3585B)、0xF50A(46B)、0xF53D(2755B)。text 段内无 ≥16B 空白。
- **产物**:`../../plugin/src/moves.rs` 已生成(362 条,含中英名+键),`rustc --emit=metadata` 通过;`moves_table.tsv/json`。
- **构建链细节**:`cargo forge build` = `cargo -Zjson-target-spec build`(target=armv7a-none-eabi.json,nightly+rust-src),linker 从 `DEVKITARM`/`DEVKITPRO` 环境变量找 `arm-none-eabi-gcc`;ELF→NRO 纯 Rust 转换(无 elf2nro);输出 `<crate>.nro`。本机现状:nightly 工具链损坏(`missing manifest`)、无 arm-none-eabi-gcc、无 cargo-mhgu-forge → 重建前需修复环境。

## 8. 进行中 / 待办

- 子代理 A:游戏侧 5 个函数 identity → `game_hooks/HOOKS_IDENTIFIED.md`。
- 子代理 B:字体/菜单/绘制/语言/设置字段走读 → `PLUGIN_RENDER_MENU.md`。
- 我:0x550 尾部(语言选择返回名)、hook3 提取段(0x2288-0x2400)、Entry 组装段(0x2518+)、hook5 尾部日志、"camera captured" 引用点。
- 最终交付:`ARCHITECTURE.md` 总报告 + 重建骨架(moves.rs 等)+ BUILD 指南 +(可选)免重编译补丁脚本。
