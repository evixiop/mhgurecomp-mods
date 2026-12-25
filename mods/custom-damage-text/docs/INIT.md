# Custom Damage Text — 初始化 / 菜单 / 语言 / 设置 逆向定稿

> **版本说明**：本文描述原版 NRO 及 0.4.x 的逐指令重建（`state.rs` / `probe.rs` / `render.rs`、
> `damage_text.ini`）。0.5.0 起插件已重写，现行结构见 [../plugin/README.md](../plugin/README.md)，
> 设置见 [CONFIG-PERSISTENCE.md](CONFIG-PERSISTENCE.md)，游戏偏移证据见 [EVIDENCE.md](EVIDENCE.md)。

> 说明：本文记录原始 NRO 的地址与行为；为便于对照重建版，控件/日志标签统一写作
> `##dmgtext` / `[dmgtext]`。原始二进制的字符串转储保留在 `reverse/`。
>
> 对象：`original/damage_text_original.nro`（原版，地址 = 插件相对 = 文件偏移）；重建版见 `release/Custom-Damage-Text/romfs/nativeNX/plugins/custom_damage_text.nro`。
> 游戏侧地址 = main 模块相对；SDK 侧 = nnSdk 模块相对。
> 标记：**[读]** = 直接从指令/字节读出；**[推]** = 推断（理由写在旁边）。
> S = 静态块 `plugin+0x1729C`（BSS+0x729C）；SET = 设置块 `plugin+0xF2F0`（.data）。

## 0. 摘要（含对旧笔记的更正）

1. **`plugin+0x173D0` 不是语言状态**，而是 `log` crate 的 `MAX_LOG_LEVEL_FILTER`（AtomicUsize，0=Off…5=Trace）；`plugin+0x173D4` 是 `log::STATE`（0/1/2）；`.data 0xF3C0/0xF3C4` 是 `log::LOGGER: &dyn Log`（初值 `(0x1, &NopLogger vtable 0xF3A8)`）。`.data 0xF454` 只是指向它的 GOT 槽。所有 `ldr [0x173D0]; cmp #3; blo skip` 都是 `log::info!` 的级别门控 **[读]**（0x4EB0 写 5 = `set_max_level(Trace)`；0x5758 = `set_logger`；0x57F4 = `logger().log(&record)`）。
2. **语言状态在 S 块**：`S+0x08` = 主机（console）语言分类，`S+0x0C` = 菜单"招式名语言"模式，`S+0x10` = 游戏期望（desired）语言分类。均为 u32，BSS 零初始化 **[读]**。
3. **两个语言来源（已用 NSO 动态符号核实）**：
   - 游戏期望语言：main GOT 槽 `main+0x183822C` = `R_ARM_JUMP_SLOT nn::oe::GetDesiredLanguage()` **[读，main 的 rel.plt]**；
   - 主机语言：`sdk_base + 0x188A90` = `nn::settings::detail::GetLanguageCode(nn::settings::LanguageCode*)`，`sdk_base = (slot & ~1) - 0x1770A8`，其中 `sdk+0x1770A8` = `nn::oe::GetDesiredLanguage` 导出 **[读，nnSdk dynsym]**。插件代码写作 `slot_clean + 0x119E8`。
4. **SET 块共 0x18 字节（0xF2F0..0xF307，无重定位）**：`+0 u8 诊断日志生效副本(初值1)`、`+4 u32 毫秒时钟(初值1)`、`+8 f32 Size=1.0`、`+0xC f32 Duration=1.3 s`、`+0x10 f32 Rise=46 px`、`+0x14 bool Enabled=true`、`+0x15 bool Diagnostic log=false`、`+0x16..0x17 填充`。0xF308 起是 forge `log/util.rs` 的 `Location`，与设置无关。
5. 日志全部是 `log::info!`（Record.level=3），target = 模块路径；格式串用的是**新版 nightly `fmt::Arguments` 模板编码**（长度前缀字面量 + 0xC0.. 占位符字节），已全部解码，见 §5。
6. onLoad 只写 `required_version = 1.4.1`，**不写 `name[64]`**（加载器 "Loaded Plugins" 列表里不显示名字）。hook 安装无任何目标字节校验、不检查失败。

## 1. 入口：forge_onLoad / forge_onInit

### 1.1 forge_onLoad @0x490C [读]
```
strh #1,      [r0+4]        ; patch = 1
str  0x00040001,[r0]        ; major = 1, minor = 4
```
= `#[forge::entry]` 宏生成：`(*params).required_version = ForgeVersion{1,4,1}`。加载器（`tools/upstream/forge-1.4.1/source/forge/plugin.cpp:308` `satisfies`）只比较 major/minor。

### 1.2 forge_onInit @0x41D0（宏体 + 用户 `main` 内联）

| 顺序 | 地址 | 动作 | 证据 |
|---|---|---|---|
| 1 | 0x41DC | `forge::log::init()`（0x4EB0）；失败 → 0x4848 `unwrap_failed("Failed to initialize logger", &SetLoggerError, vt 0xF2D0, &Location src/lib.rs:192:1 @0xF2E0)`（0x6B18，不返回） | [读] |
| 2 | 0x41E8 | `base = forge::mem::text_addr()`（0x494C → `forge_mem_getMainTextAddr@plt`），存 sp+4 | [读] |
| 3 | 0x4214 | `forge_hook_create(base+0x170968, 0xEA0, &S+0x30)` hook1 | [读] |
| 4 | 0x4234 | `forge_hook_create(base+0x178660, 0x1D4, &S+0x04)` hook2 | [读] |
| 5 | 0x4258 | `forge_hook_create(base+0x09D6F8, 0x206C, &S+0x50)` hook3 | [读] |
| 6 | 0x427C | `forge_hook_create(base+0xB8909C, 0x1D5C, &S+0x48)` hook4 | [读] |
| 7 | 0x42A4 | `forge_hook_create(base+0x885844, 0x1DC0, &S+0x4C)` hook5 | [读] |
| 8 | 0x42A8–0x4340 | `info!("[dmgtext] loaded, hooks installed at text base {:08x}", base)` target `custom_damage_text`, `src/lib.rs:200` | [读] |
| 9 | 0x4344–0x4780 | `lang::detect()`（内联，见 §3） | [读] |
| 10 | 0x4784–0x483C | `probe` 自检：`heap = forge::mem::heap_addr()`（0x493C）；`info!("[dmgtext] memory query self-test: heap {:08x} readable={}", heap, readable(heap, 4))`，target `custom_damage_text::probe`，`src/probe.rs:85`；`readable` (0x904) 只在 info 级启用时才调用（宏惰性求值） | [读] |

- `Hook` 结构按 sret 返回到 sp+8，随后被丢弃（宏里的 `static __HOOK` 只写不读，被 LLVM 删掉）**[读/推]**。只导入了 `forge_hook_create`，没有 `forge_hook_createWithContext` → 全部是 `install_hook!(base, h)` 无上下文形式 **[读 symbols.tsv]**。
- 失败处理：无。加载器 `hook.c:219` 在 JIT 创建失败时自己 `forge_log_error` 并把 `*original = NULL`，插件不检查。
- 无目标字节校验、无版本/特征码校验。

### 1.3 logger 初始化 0x4EB0 / 0x5758 [读]
```
0x4EB0  fn forge::log::init() -> Result<(), SetLoggerError>:
            if log::set_logger(&LOGGER /*ZST, ptr=0xA0BB*/, vtable 0xF340) == Ok  // 0x5758
                MAX_LOG_LEVEL_FILTER(0x173D0) = 5   // LevelFilter::Trace
0x5758  log::set_logger_inner: CAS STATE(0x173D4) 0→1; 成功则写 LOGGER(0xF3C0,0xF3C4)=(data,vt)，stl STATE=2；
        若 STATE==1 则 yield 自旋等待；返回 Err(=1)/Ok(=0)
0x57F4  (r0 无用, r1=&Record) → STATE==2 ? LOGGER : NopLogger(0xA0E1, vt 0xF3A8)；调 vt[4] (log)
0x15C   log::__private_api::log 的 Info 特化：(template, args, &(target, module_path, &Location)) → 组 Record(level=3) → 0x57F4
```
ForgeLogger 的 vtable @0xF340 = {drop 0, size 0, align 1, enabled 0x50C4, log 0x4FA8, flush 0x50B8}；0x4FA8 = forge `log.rs` 的 `ForgeLogger::log`（Level→SysLevel 表 @0xA0BC/0xA0C0：Error→3, Warn→2, Info→1, Debug/Trace→0；与 `forge_log_getLevel()` 比较；`FixedCStringWriter` 512B 缓冲，vtable 0xF358 = {0x495C write_str, 0x4AB0 write_char, 0x4CD8 write_fmt}；最后 `forge_log(sys, "%s"@0x87F3, buf)`）。全是框架代码，重写时直接用 `forge::log::init`（由 `#[forge::entry]` 自动生成）。

## 2. 设置块 SET @plugin+0xF2F0（.data，24 字节）定稿

| 偏移 | 绝对 | 类型 | 初值(字节) | 含义 | 写者 | 读者 |
|---|---|---|---|---|---|---|
| +0x00 | 0xF2F0 | u8/bool | 1 (`01`) | **诊断日志生效副本**（每帧从 +0x15 复制） | FreeRender 0x30F0 `strb [r6]` ← `[r6+0x15]` | hook3 0x2520（为 0 则跳过 `dmg=` 日志，0x2528→0x2EC8）；FreeRender 0x32D4（为 0 则跳过每 10000 ms 的 stats 日志，S+0x38 节流） |
| +0x01..0x03 | | pad | 0 | — | — | — |
| +0x04 | 0xF2F4 | u32（原子） | 1 | **毫秒时钟**（单调，永不为 0） | FreeRender 0x30D8 `ldrex/strex` += `max(1, (io.DeltaTime*1000.0) as u32)`（DeltaTime = `ImGuiIO+0x18`，imgui 1.92 布局） | FreeRender 0x3100（now）；菜单按钮 0x40CC；hook3 0x2330（Entry 出生时刻）、0x297C（与 S+0x14 比较，<150 ms 节流 probe）；hook5 0x2050（→ S+0x5C 相机槽时间戳）；0xC6C（相机快照新鲜度 ≤500 ms） |
| +0x08 | 0xF2F8 | f32 | 1.0 (`0x3F800000`) | **Size**（字号倍率） | 菜单 slider 0x3F34 | FreeRender 0x3158：`num_px = size*62.0*max(io.DisplaySize.y/1080.0, 0.5)`（NaN→0.5）[读，含义推] |
| +0x0C | 0xF2FC | f32 | 1.3 (`0x3FA66666`) | **Duration (s)** | 菜单 slider 0x3F54 | FreeRender 0x3108/0x3124：`dur_ms = (dur*1000.0) as u32`（飘字寿命 + 测试数字显示时长） |
| +0x10 | 0xF300 | f32 | 46.0 (`0x42380000`) | **Rise (px)** | 菜单 slider 0x3F78 | 0xFC8（绘制单条）0x10AC `vldr s30,[r0,#0x10]` |
| +0x14 | 0xF304 | bool | 1 | **Enabled** | 菜单 checkbox 0x3F0C | FreeRender 0x30F4：`!= 1` → 跳到 0x3C78（整帧不绘制/不出队） |
| +0x15 | 0xF305 | bool | 0 | **Diagnostic log**（用户开关） | 菜单 checkbox 0x3F8C | FreeRender 0x30EC（复制到 +0x00） |
| +0x16..0x17 | | pad | 0 | — | — | — |

说明：
- 引用 0xF2F0 的全部位置（`add rX, pc, rX ; plugin+0xF2F0`）：0xC84、0x1098、0x204C、0x2328、0x251C、0x2978、0x30C0、0x3F00；没有任何代码以其它基址引用 0xF2F4..0xF307 **[读，grep]**。0xF2F0..0xF307 无重定位 **[读 relocations.tsv]**。
- +0x00 初值为 1 而 +0x15 初值为 0：第一帧 FreeRender 之前若有命中，hook3 会打 `dmg=` 日志；第一帧后跟随用户开关 **[读，语义推]**。
- 这 24 字节很可能是 LLVM ARM `GlobalMerge` 合并的若干独立 static（S 块同理：各 hook 的 `__ORIGINAL`、字体指针等都被合并），也可能是一个 `#[repr(C)]` 结构；行为上二者等价 **[推]**。

### 2.1 S 块中本范围代码触及的字段（u32 除非注明）

| S 偏移 | 绝对 | 含义 | 本范围写/读 |
|---|---|---|---|
| +0x04 | 0x172A0 | hook2 `__ORIGINAL` | onInit 0x421C（作为 `original` 出参） |
| +0x08 | 0x172A4 | **console_lang**：0=未知/失败，1=中文，2=其它 | 写 onInit 0x4780；读 菜单 0x404C、0x13A8 |
| +0x0C | 0x172A8 | **move_names_mode**：0=系统语言，1=English，2=Chinese | 读 菜单 0x3FA4/0x401C、0x1384；写 菜单 0x4018 |
| +0x10 | 0x172AC | **game_lang**：0=未知/失败，1=中文，2=其它 | 写 onInit 0x4514；读 菜单 0x4054、0x13B8 |
| +0x30 | 0x172CC | hook1 `__ORIGINAL` | onInit 0x420C |
| +0x34 | 0x172D0 | 投影约定：0=未定，1=row-vector，2=column-vector | 读 菜单 0x40D4（写者 FreeRender 0x3B08/0x3B6C） |
| +0x3C | 0x172D8 | **测试数字触发时刻**（ms 时钟；0=从未按过） | 写 菜单 0x40D0；读 FreeRender 0x3194：`ts!=0 && now-ts <= dur_ms` 时构造一条测试 Entry 并经 0xFC8 绘制 |
| +0x48 | 0x172E4 | hook4 `__ORIGINAL` | onInit 0x4270 |
| +0x4C | 0x172E8 | hook5 `__ORIGINAL` | onInit 0x429C |
| +0x50 | 0x172EC | hook3 `__ORIGINAL` | onInit 0x424C |
| +0x54/+0x58, +0x5C/+0x60 | | 相机槽 0/1 的 seqlock 计数与时间戳 | 菜单经 0xC6C 间接读 |

其它可变静态：
- `plugin+0x173D0` `MAX_LOG_LEVEL_FILTER`、`+0x173D4` `STATE`、`.data 0xF3C0..0xF3C7` `LOGGER`（见 §1.3）。
- `BSS+0x1C..0xAF`（plugin+0x1001C..）：`readable()`(0x904) 的 16 项区间缓存 {flags u8[16] @BSS+0x1C，start u32[16] @BSS+0x2C，end u32[16] @BSS+0x6C，轮转下标 @BSS+0xAC}；未命中时 `svc 0x6`（QueryMemory）。onInit 的 heap 自检会触及。

## 3. 语言检测（`src/lang.rs`，内联在 onInit 0x4344–0x4780）

### 3.1 算法 [读]
```
text = text_addr()                                   ; 0x4344（第二次调用 0x494C）
slot = *(u32*)(text + 0x183822C)                     ; GOT: nn::oe::GetDesiredLanguage
clean = slot & ~1
if slot < 0x10000 || (text <= clean && clean < text + 0x184AD78):     ; 0x184AD78 = main 镜像大小(不含 BSS)
    info!("[dmgtext] language: GOT slot = main+{:x}, not resolved", slot - text)   ; lang.rs:96
    return                                           ; 两个来源都不检测
// ---- 来源 A：游戏期望语言 ----
buf = [0u8;16]; ((fn(*mut [u8;16]))slot)(&buf)      ; 0x4434 blx r1（AArch32: LanguageCode 8B 按 sret 返回）
if valid(buf):                                        ; 无效则静默跳过（不记日志，不写）
    log_code("game desired language", buf)           ; 0x294
    S+0x10 = classify(buf)                            ; 0x4514
// ---- 来源 B：主机语言（nnSdk 内部函数）----
if clean <= 0x1770A8: return                          ; 0x4520，静默
sdk = clean - 0x1770A8
if (sdk & 0xFFF) != 0 || *(u32*)(sdk+8) != 'MOD0'(0x30444F4D):    ; 先判对齐再解引用；无可读性检查
    info!("[dmgtext] language: SDK base check failed (slot - {:#x} = main+{:x})", 0x1770A8 /*常量@0x91C0*/, sdk - text)  ; lang.rs:113
    return
info!("[dmgtext] language: SDK module loaded at main+{:x}", sdk - text)            ; 0x15C, lang.rs:120
buf = [0u8;16]; ((fn(*mut [u8;16]))(clean + 0x119E8))(&buf)   ; = sdk+0x188A90 nn::settings::detail::GetLanguageCode(LanguageCode*)；返回的 nn::Result 被忽略
if valid(buf):
    log_code("console language", buf)
    S+0x08 = classify(buf)                            ; 0x4780
else:
    info!("[dmgtext] language: console language call failed")                       ; 0x15C, lang.rs:127, Arguments::from_str
```

```
valid(c) =  (c[0] in b'a'..=b'z' && c[1] in b'a'..=b'z')                          ; 0x4438–0x4468
         || (1 <= c[0] <= 31 && c[1..8] 全为 0)                                    ; 0x446C–0x4494（数字枚举形式）
classify(c) = if c[0]==b'z' && c[1]==b'h' { 1 }                                   ; 0x44DC
              else { v = u32::from_le_bytes(c[0..4]);
                     if v-6 <= 10 { TABLE_A0B0[v-6] } else { 2 } }                 ; 0x44E8–0x4510
```
`TABLE @0xA0B0`（11 字节）= `01 02 02 02 02 01 02 02 02 01 01`，下标 = `nn::settings::Language - 6`：

| v | Language | 结果 |
|---|---|---|
| 6 | Chinese | 1 |
| 7 | Korean | 2 |
| 8 | Dutch | 2 |
| 9 | Portuguese | 2 |
| 10 | Russian | 2 |
| 11 | Taiwanese | 1 |
| 12 | BritishEnglish | 2 |
| 13 | CanadianFrench | 2 |
| 14 | LatinAmericanSpanish | 2 |
| 15 | SimplifiedChinese | 1 |
| 16 | TraditionalChinese | 1 |

实际系统返回的是字符串码（"ja"、"en-US"、"zh-CN"、"zh-Hans"、"zh-Hant"、"zh-TW"…）→ 所有 `zh*` 得 1，其余 u32 很大得 2；表只在函数返回数字枚举时生效（Japanese=0 因全零被判无效）。
（枚举名对应为 [推]，依据 Nintendo SDK `nn::settings::Language` 顺序；表字节为 [读]。）

### 3.2 log_code @0x294（`lang.rs:82`）[读]
```
fn log_code(label: &str, code: &[u8;16]):
    n = code 中首个 0 的下标(0..=15)，16 字节都非 0 时为 8        ; 0x2A4–0x3E0（注意回退值是 8 不是 16）
    if max_level < Info: return
    s = core::str::from_utf8(&code[..n]).unwrap_or("?")         ; 0x6B80；"?" @0x92DE
    info!("[dmgtext] language: {} = \"{}\" ({:02x}{:02x}{:02x}{:02x} {:02x}{:02x}{:02x}{:02x})",
          label, s, code[0],code[1],code[2],code[3],code[4],code[5],code[6],code[7])
```
参数 `code` 按值传（调用处先 16 字节拷到 fp-0x30，classify 也读这份拷贝）。

### 3.3 use_cn 推导（0x1384–0x13C4，Entry 名称查表前）[读]
```
use_cn = match S+0x0C { 1 => false, 2 => true,
                        _ => S+0x08 == 1 || S+0x10 == 1 }    ; 主机语言优先，其次游戏语言；均非中文 → 英文
```
另：0x1358 若 `entry+0xDC != 0` 则不查名字（渲染方负责）。检测只在 onInit 执行一次，之后不重试。

## 4. 菜单 forge_onImGuiRender @0x3ED0

加载器把它放在 Forge 主窗口 `CollapsingHeader("Plugin UI")` 内（`graphics.cpp`）。全部 label 以 `&CStr`（ptr, len 含 NUL）传给薄封装：

| 封装 | = forge API | 实际调用 |
|---|---|---|
| 0x4F00 | `imgui::tree_node(&CStr)` | `igTreeNode_Str(label)` |
| 0x4EF0 | `imgui::tree_pop()` | `igTreePop()` |
| 0x4F94 | `imgui::checkbox(&CStr, &mut bool)` | `igCheckbox(label, v)` |
| 0x4F10 | `imgui::slider_float(&CStr, &mut f32, min, max, flags)` | `igSliderFloat(label, v, min, max, format=NULL, flags)`（重排：min→r2, max→r3, NULL→[sp], flags→[sp+4]） |
| 0x4F50 | `imgui::radio_button_int(&CStr, &mut i32, i32)` | `igRadioButton_IntPtr(label, v, v_button)` |
| 0x4F68 | `imgui::text(&str)` | `igTextUnformatted(p, p+len)` |
| 0x4F7C | `imgui::button(&CStr, ImVec2)` | `igButton(label, size)`（软浮点：x→r1, y→r2） |
| 0x4F40 | `imgui::get_io()` | `igGetIO_Nil()` |
| 0x494C / 0x493C / 0x492C | `mem::text_addr()` / `mem::heap_addr()` / `igGetFont` 封装 | — |

控件序列 [读]：

| # | 地址 | 控件 | label（len 含 NUL） | 绑定 | 参数 |
|---|---|---|---|---|---|
| 0 | 0x3EE8 | TreeNode | `Custom Damage Text` (17) | — | 返回 false → 直接 return（不 TreePop） |
| 1 | 0x3F0C | Checkbox | `Enabled##dmgtext` (17) | SET+0x14 | — |
| 2 | 0x3F34 | SliderFloat | `Size##dmgtext` (14) | SET+0x08 | min 0.5 (`0x3F000000`)，max 3.0 (`0x40400000`)，format NULL（→ImGui 默认 `"%.3f"`），flags 0 |
| 3 | 0x3F54 | SliderFloat | `Duration (s)##dmgtext` (22) | SET+0x0C | min 0.4 (`0x3ECCCCCD`)，max 3.0，NULL，0 |
| 4 | 0x3F78 | SliderFloat | `Rise (px)##dmgtext` (19) | SET+0x10 | min 0.0，max 150.0 (`0x43160000`)，NULL，0 |
| 5 | 0x3F8C | Checkbox | `Diagnostic log##dmgtext` (24) | SET+0x15 | — |
| 6 | 0x3FB8 | RadioButton | `Move names: system language##dmgtext` (37) | 局部 `mode`（= S+0x0C 拷贝） | v_button 0 |
| 7 | 0x3FD4 | RadioButton | `Move names: English##dmgtext` (29) | 同上 | 1 |
| 8 | 0x3FF4 | RadioButton | `Move names: Chinese##dmgtext` (29) | 同上 | 2 |
| — | 0x3FF8–0x4018 | 三个返回值都已求值后：任一为真 → `S+0x0C = (mode as u32) < 2 ? mode : 2` | | | |
| 9 | 0x40AC | Text | 语言状态行（见下） | 读 S+0x0C/+0x08/+0x10 | |
| 10 | 0x40C4 | Button | `Show test number##dmgtext` (26) | 按下 → `S+0x3C = SET+0x04`（当前 ms 时钟） | size (0,0) |
| 11 | 0x4114 | Text | S+0x34: 1→`projection: row-vector`，2→`projection: column-vector`，其它→`projection: not yet determined` | | |
| 12 | 0x4160 | Text | `snap = camera_snapshot()`(0xC6C)：`snap.some==0`→`camera: none`；`snap.slot(+0x94)==0`→`camera: main`（12 字节，不含后面的 `!`）；否则→`camera: fallback` | | |
| 13 | 0x4164 | TreePop | | | |

控件返回值（checkbox/slider）全部忽略。

语言状态行（0x401C–0x40A8）[读]：
```
match S+0x0C {
  1 => "Move names: English (forced)",
  2 => "Move names: Chinese (forced)",
  _ => match (S+0x08 /*console*/, S+0x10 /*game*/) {
         (1, _) => "Move names: Chinese (console language)",
         (0, 0) => "Move names: language unreadable, using English",
         (_, 1) => "Move names: Chinese (game language)",
         _      => "Move names: English (console language)",   // 含 (0,2) 的情形：主机语言未知但游戏语言=其它，也显示这一行
       }
}
```
与 §3.3 的 use_cn 结果一致。

0xC6C `camera_snapshot()`（渲染方共享 helper，仅给出菜单所需语义）[读]：`now=SET+4`；若 `S+0x5C!=0 && now-S+0x5C<=500` 则以 seqlock(S+0x54) 读 144B 槽 0（BSS+0x38B8，最多 4 次），成功 → `out={1, data, slot=0}`；否则若 `S+0x60!=0 && now-S+0x60<=500` 读槽 1（seq S+0x58，BSS+0x3948）→ slot=1；都不成 → `out[0]=0`。返回布局：`+0 u32 some，+4..+0x94 数据，+0x94 u32 slot`。

## 5. 日志格式串（新版 `fmt::Arguments` 模板，已解码）[读]

| 地址 | 解码后 | 参数格式化函数 | 位置 |
|---|---|---|---|
| 0x9009 | `[dmgtext] loaded, hooks installed at text base {:08x}` | 0x6A30 `<u32 as LowerHex>` | lib.rs:200 |
| 0x8062 | `[dmgtext] language: GOT slot = main+{:x}, not resolved` | 0x6A30 | lang.rs:96 |
| 0x91C4 | `[dmgtext] language: SDK base check failed (slot - {:#x} = main+{:x})` | 0x6A30 ×2 | lang.rs:113 |
| 0x8025 | `[dmgtext] language: SDK module loaded at main+{:x}` | 0x6A30 | lang.rs:120 (Location @0xD050) |
| 0x918D | `[dmgtext] language: console language call failed`（from_str，args=`48<<1|1`=0x61） | — | lang.rs:127 (Location @0xD060) |
| 0x92DF | `[dmgtext] language: {} = "{}" ({:02x}{:02x}{:02x}{:02x} {:02x}{:02x}{:02x}{:02x})` | 0x3080 `<&str as Display>` ×2，0x6AA4 `<u8 as LowerHex>` ×8 | lang.rs:82 |
| 0x933C | `[dmgtext] memory query self-test: heap {:08x} readable={}` | 0x6A30，0x6564 `<bool as Display>` | probe.rs:85 |

target 分别为 `custom_damage_text`（@0x9041）、`custom_damage_text::lang`（@0x9177）、`custom_damage_text::probe`（@0x9378），即各模块默认 target。模板编码规则见 nightly `library/core/src/fmt/mod.rs` 注释（本机 rust-src 有）：`n<0x80` 字面量长度前缀；`0xC0` 默认占位；`0xC1|0xC3` 带 flags(u32)/width(u16)；`0` 结束。flags `0x69000020` = `0` 填充 + width，`0x60800020` = `#`。

## 6. 0x5110–0x7478 库代码速认

| 地址 | 身份 | 依据 |
|---|---|---|
| 0x5110 | panic handler（forge-rt，被 0x6EB8 调用） | [推] |
| 0x5200 / 0x5240 | `<Arguments as Display>`→`fmt::write` / `<&str>` 转发 | [推] 尾跳 0x6308 / 0x65B4 |
| 0x5258/0x53AC/0x55D4 | 另一 `fmt::Write` 实现（vtable 0xF390；疑 `PadAdapter`） | [推] |
| 0x574C | `init`/`fini`（空） | [读] |
| 0x5758 | `log::set_logger` | [读] |
| 0x57F4 | `log::__private_api::log_impl` 尾部：`logger().log(record)` | [读] |
| 0x5858/0x5864/0x5870 | NopLogger log/flush/enabled(false) | [读] vtable 0xF3A8 |
| 0x5880 | `<u8 as Display>` | [读] 两位十进制 LUT @0xA0E6 |
| 0x5934 / 0x5A90 | `<u32 as Display>` / 另一整数 Display | [推] 同一 LUT |
| 0x5BF4 | `Formatter::pad_integral` | [推] 由 0x6A30 调用，传 "0x" |
| 0x5F30 | Formatter 填充辅助 | [推] |
| 0x60C4 | `Formatter::pad` | [推] bool/str Display 用 |
| 0x6308 | `core::fmt::write` | [读] logger 用模板 `{}`@0x8D7D 调用 |
| 0x6514 / 0x652C | unwrap_failed 用的 `<&str as Display>` / `<&dyn Debug as Debug>` | [推] |
| 0x6564 | `<bool as Display>` | [读] |
| 0x65B4 | `<str as Display>` | [读] |
| 0x65D4 / 0x66C0 | 切片越界 panic / 另一 fmt 辅助 | [推] |
| 0x6A30 / 0x6AA4 | `<u32 as LowerHex>` / `<u8 as LowerHex>` | [读] digits @0x9051 |
| 0x6B18 | `core::result::unwrap_failed` | [读] |
| 0x6B80 | `core::str::from_utf8` → `Result<&str,Utf8Error>` | [读] |
| 0x6E74 / 0x6EB8 | `panic_bounds_check` / `panic_fmt` | [读] 字符串 "index out of bounds" |
| 0x6EE4/0x6F58/0x71B4 | panic 路径的 Write 实现（vtable 0xF3C8） | [推] |
| 0x71F0 / 0x7510 | memset / memclr | [推] |
| 0x728C | memcmp/memchr 类 | [推] |
| 0x7478 / 0x7488 / 0x75D4 / 0x75E4 | memcpy 系列 | [读 0x7478]/[推] |

## 7. 可 1:1 翻译的 Rust 伪代码（mhgu-forge 1.4.1，`features = ["imgui"]`）

```rust
// ===== src/state.rs（或 lib.rs）=====
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};

// .data 0xF2F0..0xF307
pub static DIAG_ACTIVE: AtomicBool = AtomicBool::new(true);   // +0x00，每帧 = SETTINGS.diag_log
pub static CLOCK_MS:    AtomicU32  = AtomicU32::new(1);       // +0x04
#[repr(C)]
pub struct Settings { pub size: f32, pub duration: f32, pub rise: f32, pub enabled: bool, pub diag_log: bool }
pub static mut SETTINGS: Settings =                            // +0x08..+0x15
    Settings { size: 1.0, duration: 1.3, rise: 46.0, enabled: true, diag_log: false };

// BSS S 块（零初始化）
pub static CONSOLE_LANG:   AtomicU32 = AtomicU32::new(0);     // S+0x08  0 未知 / 1 中文 / 2 其它
pub static MOVE_NAMES:     AtomicU32 = AtomicU32::new(0);     // S+0x0C  0 系统 / 1 EN / 2 CN
pub static GAME_LANG:      AtomicU32 = AtomicU32::new(0);     // S+0x10
pub static PROJECTION:     AtomicU32 = AtomicU32::new(0);     // S+0x34  (渲染方写)
pub static TEST_NUMBER_AT: AtomicU32 = AtomicU32::new(0);     // S+0x3C

// ===== src/lib.rs =====
#[forge::entry]                                   // lib.rs:192 → onLoad 写 1.4.1；onInit 先 log::init().expect(..)
fn main() {
    let base = forge::mem::text_addr();
    forge::install_hook!(base, hook_entity_dispatch); // OFFSET 0x170968, detour 0xEA0
    forge::install_hook!(base, hook_vtable_tag);      // OFFSET 0x178660, detour 0x1D4
    forge::install_hook!(base, hook_hit);             // OFFSET 0x09D6F8, detour 0x206C
    forge::install_hook!(base, hook_current_obj);     // OFFSET 0xB8909C, detour 0x1D5C
    forge::install_hook!(base, hook_camera);          // OFFSET 0x885844, detour 0x1DC0
    log::info!("[dmgtext] loaded, hooks installed at text base {:08x}", base);
    lang::detect();
    probe::memory_self_test();
}

// ===== src/probe.rs =====
pub fn memory_self_test() {
    let heap = forge::mem::heap_addr();
    log::info!("[dmgtext] memory query self-test: heap {:08x} readable={}", heap, readable(heap, 4));
}

// ===== src/lang.rs =====
const GOT_GET_DESIRED_LANGUAGE: u32 = 0x0183_822C;   // main rel.plt JUMP_SLOT nn::oe::GetDesiredLanguage
const MAIN_IMAGE_SIZE: u32         = 0x0184_AD78;
const SDK_GET_DESIRED_LANGUAGE: u32 = 0x0017_70A8;  // nnSdk 导出
const SDK_GET_LANGUAGE_CODE: u32    = 0x0018_8A90;  // nn::settings::detail::GetLanguageCode(LanguageCode*)
static LANGUAGE_ENUM_MAP: [u8; 11] = [1, 2, 2, 2, 2, 1, 2, 2, 2, 1, 1]; // rodata 0xA0B0

type LangFn = unsafe extern "C" fn(out: *mut [u8; 16]);

fn valid(c: &[u8; 16]) -> bool {
    (c[0].is_ascii_lowercase() && c[1].is_ascii_lowercase())
        || ((1..=31).contains(&c[0]) && c[1..8].iter().all(|&b| b == 0))
}
fn classify(c: &[u8; 16]) -> u32 {
    if c[0] == b'z' && c[1] == b'h' { return 1; }
    let v = u32::from_le_bytes([c[0], c[1], c[2], c[3]]);
    match v.wrapping_sub(6) { i @ 0..=10 => LANGUAGE_ENUM_MAP[i as usize] as u32, _ => 2 }
}
#[inline(never)]
fn log_code(label: &str, code: [u8; 16]) {                       // 0x294
    let n = code.iter().position(|&b| b == 0).unwrap_or(8);
    // info! 惰性求值实参 → from_utf8 只在 Info 启用时执行，与 0x3E4 门控后再调 0x6B80 一致
    log::info!("[dmgtext] language: {} = \"{}\" ({:02x}{:02x}{:02x}{:02x} {:02x}{:02x}{:02x}{:02x})",
        label, core::str::from_utf8(&code[..n]).unwrap_or("?"),
        code[0], code[1], code[2], code[3], code[4], code[5], code[6], code[7]);
}
pub fn detect() {
    let text = forge::mem::text_addr();
    let slot = unsafe { core::ptr::read((text + GOT_GET_DESIRED_LANGUAGE) as *const u32) };
    let clean = slot & !1;
    if slot < 0x1_0000 || (clean >= text && clean < text + MAIN_IMAGE_SIZE) {
        log::info!("[dmgtext] language: GOT slot = main+{:x}, not resolved", slot.wrapping_sub(text));
        return;
    }
    let mut buf = [0u8; 16];
    unsafe { core::mem::transmute::<u32, LangFn>(slot)(&mut buf) };
    if valid(&buf) { log_code("game desired language", buf); GAME_LANG.store(classify(&buf), Relaxed); }

    if clean <= SDK_GET_DESIRED_LANGUAGE { return; }
    let sdk = clean - SDK_GET_DESIRED_LANGUAGE;
    if sdk & 0xFFF != 0 || unsafe { core::ptr::read((sdk + 8) as *const u32) } != u32::from_le_bytes(*b"MOD0") {
        log::info!("[dmgtext] language: SDK base check failed (slot - {:#x} = main+{:x})",
                   SDK_GET_DESIRED_LANGUAGE, sdk.wrapping_sub(text));
        return;
    }
    log::info!("[dmgtext] language: SDK module loaded at main+{:x}", sdk.wrapping_sub(text));
    let mut buf = [0u8; 16];
    unsafe { core::mem::transmute::<u32, LangFn>(sdk + SDK_GET_LANGUAGE_CODE)(&mut buf) };
    if valid(&buf) { log_code("console language", buf); CONSOLE_LANG.store(classify(&buf), Relaxed); }
    else { log::info!("[dmgtext] language: console language call failed"); }
}
pub fn use_chinese() -> bool {                                   // 0x1384
    match MOVE_NAMES.load(Relaxed) {
        1 => false,
        2 => true,
        _ => CONSOLE_LANG.load(Relaxed) == 1 || GAME_LANG.load(Relaxed) == 1,
    }
}

// ===== 菜单 =====
use forge::imgui;
#[forge::imgui_render]
fn menu() {
    if !imgui::tree_node(c"Custom Damage Text") { return; }
    unsafe {
        let s = &mut *core::ptr::addr_of_mut!(SETTINGS);
        imgui::checkbox(c"Enabled##dmgtext", &mut s.enabled);
        imgui::slider_float(c"Size##dmgtext", &mut s.size, 0.5, 3.0, 0);
        imgui::slider_float(c"Duration (s)##dmgtext", &mut s.duration, 0.4, 3.0, 0);
        imgui::slider_float(c"Rise (px)##dmgtext", &mut s.rise, 0.0, 150.0, 0);
        imgui::checkbox(c"Diagnostic log##dmgtext", &mut s.diag_log);
    }
    let mut mode = MOVE_NAMES.load(Relaxed) as i32;
    let a = imgui::radio_button_int(c"Move names: system language##dmgtext", &mut mode, 0);
    let b = imgui::radio_button_int(c"Move names: English##dmgtext", &mut mode, 1);
    let c = imgui::radio_button_int(c"Move names: Chinese##dmgtext", &mut mode, 2);
    if a || b || c { MOVE_NAMES.store(if (mode as u32) < 2 { mode as u32 } else { 2 }, Relaxed); }
    imgui::text(match MOVE_NAMES.load(Relaxed) {
        1 => "Move names: English (forced)",
        2 => "Move names: Chinese (forced)",
        _ => match (CONSOLE_LANG.load(Relaxed), GAME_LANG.load(Relaxed)) {
            (1, _) => "Move names: Chinese (console language)",
            (0, 0) => "Move names: language unreadable, using English",
            (_, 1) => "Move names: Chinese (game language)",
            _      => "Move names: English (console language)",
        },
    });
    if imgui::button(c"Show test number##dmgtext", forge::sys::imgui::ImVec2::new(0.0, 0.0)) {
        TEST_NUMBER_AT.store(CLOCK_MS.load(Relaxed), Relaxed);
    }
    imgui::text(match PROJECTION.load(Relaxed) {
        1 => "projection: row-vector", 2 => "projection: column-vector", _ => "projection: not yet determined",
    });
    imgui::text(match render::camera_snapshot() {           // 0xC6C
        None => "camera: none",
        Some(snap) if snap.slot == 0 => "camera: main",
        Some(_) => "camera: fallback",
    });
    imgui::tree_pop();
}

// FreeRender 开头（与菜单相关的部分，0x30AC–0x30FC）
// let io = imgui::get_io();
// CLOCK_MS.fetch_add(core::cmp::max(1, (io.DeltaTime * 1000.0) as u32), Relaxed);
// DIAG_ACTIVE.store(SETTINGS.diag_log, Relaxed);
// if !SETTINGS.enabled { /* 跳到 0x3C78 */ }
```

## 8. 未决 / 不确定

1. SET 块与 S 块是 GlobalMerge 合并的独立 static 还是 struct：从机器码无法区分，行为等价 [推]。
2. `valid()` 中"1..=31 且其余为 0"的数字形式与 `0xA0B0` 表是作者为"函数可能返回 `nn::settings::Language` 枚举"做的兜底；真机上两个函数都返回字符串码，表不会被用到 [推]。
3. `GOT slot … not resolved` 分支假定 GOT 槽仍指向 main 内（未绑定的 PLT 解析桩）；若 rtld 已立即绑定则不会触发。检测只在 onInit 跑一次，不重试 [读/推]。
4. SDK 基址检查只判 4K 对齐和 `+8 == 'MOD0'`，读 `sdk+8` 前没有可读性检查；`0x1770A8/0x188A90` 仅对本游戏 1.4.0 自带 nnSdk（build id `CB8E7F9A74A4A854`）成立 [读]。
5. 两次 SDK 调用的缓冲为 16 字节，只用前 8 字节（LanguageCode 为 `char[8]`）；`log_code` 的回退长度 8 是直接读到的常量 [读]。
6. `camera_snapshot` 的 144B 数据语义、S+0x34 的写入条件、测试 Entry 的内容由渲染方文档负责；本文只给出菜单所需的返回布局。
