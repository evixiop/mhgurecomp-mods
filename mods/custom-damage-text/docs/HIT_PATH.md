# Custom Damage Text — 命中 → 入队路径(hook3 及相关 detour)逆向

> **版本说明**: 本文描述原版 NRO 及 0.4.x 的逐指令重建(`lib.rs` 的 `#[forge::hook]`、`state.rs`、
> `probe.rs`)。0.5.0 起命中捕获在 `plugin/src/hit.rs`, 现行结构见 [../plugin/README.md](../plugin/README.md),
> 游戏偏移证据见 [EVIDENCE.md](EVIDENCE.md)。

> 说明: 本文记录原始 NRO 的地址与行为; 为便于对照重建版, 控件/日志标签统一写作
> `##dmgtext` / `[dmgtext]`。原始二进制的字符串转储保留在 `reverse/`。
>
> 范围:hook3 detour `0x206C–0x3098`(main+0x9D6F8),辅助函数 `0x904` / `0x494C` / `0x15C`,以及 hook1/2/4/5 小 detour 的复核。
> 地址基准:插件相对地址 = 文件偏移;游戏侧 = main 模块相对偏移。S = 静态块 `plugin+0x1729C`;SET = 设置块 `plugin+0xF2F0`。
> 标注:**[读]** 指令直接读出;**[推]** 推断(附置信度)。

## 0. 摘要

- hook3 = `fn(target, part, val, mode) -> i16`(游戏函数:怪物部位伤害累加)。原函数返回值 `(ret as i16) > 0`,且记录栈**栈顶**满足 `rec.a2 == target` 时,把命中对象 `obj = rec.a1` 的前 **0xB8 字节原样**拷进 Entry,再追加位置、伤害、参数、时间戳、肉质、kind、local 共 0x28 字节,组成 224B Entry,在自旋锁内压入 64 项环形队列。**入队本身没有任何开关**:不受 Enabled 控制,也不按攻击者过滤。
- 入队后的一切内容都受 `SET+0x00` 控制。这个字节是 FreeRender 每帧从 `SET+0x15`(菜单 “Diagnostic log”)复制来的镜像,.data 初值为 1。打开时输出 `dmg=` 日志和 6 行十六进制转储;如果 `0x550(entry, cn=1)` 查不到招式名,再按 150 ms 节流做一次 probe:扫描对象内指针,寻找形如资源路径的字符串。
- 招式名**不在**入队时查找。Entry 里带的是 hash 所需的原始字节(0x00..0xB8),渲染器(0xFC8 内的 0x13CC)直接拿 Entry 指针调 `0x550`。
- 需要更正 FINDINGS 的几处:
  - `plugin+0x173D0` 是 `log::MAX_LOG_LEVEL_FILTER`,不是语言状态(见 §6)。
  - `rec+0x14` 是 hook2 第 6 个参数指向的 **f32 肉质系数**(hitzone/100),不是 vtable。
  - `S+0x28` 自增和 4 个指针校验都在 **hook5**,不在 hook4。
  - `0x494C` 只是一个 16 字节的 `forge_mem_getMainTextAddr` 尾调用。
  - `0x904` 直接用 `svc 0x6`(svcQueryMemory)实现,带 16 槽缓存,没有用 forge_mem_*。
  - hook3 拷贝的是 `obj[0x00..0xB8]`,不是 `0x2C..0xB4`。

## 1. Hook 签名表

| # | 游戏函数 | detour | original 槽 | 参数(detour 转发数) | 返回 | 作用 |
|---|---|---|---|---|---|---|
| 1 | main+0x170968 | 0xEA0 | S+0x30 | 8 个:r0..r3 + 栈 4 个(游戏函数只用到 3 个栈参)。a1 = 命中对象,a2 = 目标对象,a3 = `*const [f32;3]` 位置 | 透传 r0 | 压记录 → 调原函数 → 弹记录 |
| 2 | main+0x178660 | 0x1D4 | S+0x04 | 7 个:a0..a3,s4,s5 = `*mut f32` 肉质系数输出,s6 = 另一个 `*mut f32` | 透传 | 原函数返回后,把 `*s5` 写入栈顶 `rec.hz` |
| 3 | main+0x9D6F8 | 0x206C | S+0x50 | 4 个:a0 = 目标(怪物),a1 = 部位号,a2 = 原始伤害值,a3 = 模式 | i16(透传) | 构建 Entry、入队、诊断 |
| 4 | main+0xB8909C | 0x1D5C | S+0x48 | 4 个 | 透传 | `S+0x20 = a0` 期间调用原函数,返回后恢复 |
| 5 | main+0x885844 | 0x1DC0 | S+0x4C | 4 个整型(a1 = view 4×4,a2 = proj 4×4,a3 = viewport {x,y,w,h});游戏函数还有一个 **s0 浮点参数**(`vmov.f32 s16,s0` @0x885864),detour 原样透传 | 透传 | 相机捕获 |

每个 detour 开头都调用一次 `forge_hook_getContext()` 并丢弃结果(0xECC/0x1FC/0x209C/0x1D84/0x1DE8),这是 `#[forge::hook]` 的样板代码。
**ABI 注意**:游戏是 hard-float,插件是 soft-float。hook5 的原函数需要 s0 中的 float,detour 在调用原函数之前不能改动 s0–s15。原二进制里这段只有整数指令。用 Rust 重写时要确认 `forge_hook_getContext` 和 detour 前导代码都不碰 VFP。

## 2. Entry(224 B,生产者视角)——全部字段 [读]

栈快照起点 `sp+0xC0`;入队代码 `0x24DC–0x2514` 用 `memcpy(0x7478)` 拷进 `QUEUE[w & 63]`。

| off | 类型 | 来源(地址) | 含义 |
|---|---|---|---|
| 0x00..0xB8 | `[u32;46]` | `obj[0x00..0xB8]` 逐字读取(0x21BC–0x2314 读,0x231C–0x24AC 写) | 命中对象原始字节。招式 hash 的输入 u8@0x6C、u8@0x57、u16@0x9C/0xA6/0xA8/0x40/0x52、u32@0x94/0x98 都在这一段里;渲染器还读 u8@0x54 |
| 0xB8 | `[f32;3]`(按 u32 拷贝) | `rec.pos`(`rec+8..+0x14`,0x20F0 vldr d16 + 0x20F4),即 hook1 的 `*a3` | 世界坐标 [推:高] |
| 0xC4 | i32 | `(ret as i16) as i32`;实现为 `ret & 0x7FFF`(0x2468 bfc),已知 >0 | 显示的伤害值(日志 `dmg=`,用 i32 Display 0x5A90) |
| 0xC8 | u32 | hook3 的 a1(0x2494) | part = 部位号 |
| 0xCC | u32 | hook3 的 a2(0x2490 stm) | val = 原函数入参中的伤害值 |
| 0xD0 | u32 | hook3 的 a3 | mode |
| 0xD4 | u32 | `SET+0x04` 的普通 load(0x2330) | 毫秒时钟 t,渲染器用它算寿命(0xFE0) |
| 0xD8 | u32(实为 f32 位模式) | `rec.hz`(`rec+0x14`,0x20E8) | 肉质系数 = hitzone/100,或 1.0;hook1 压栈时初始化为 0 |
| 0xDC | u8 | kind(见 §3 第 6 步) | `obj+0x10` 为 0 或 3 时取它本身,否则取 `obj+0x6E` |
| 0xDD | u8 | local(0/1) | 攻击者是否为本地玩家 |
| 0xDE..0xE0 | — | 不写入(栈上残值) | 填充 |

供消费端参考(不在本次范围,只做了粗看):渲染器 `0xFC8` 读取以下字段。
- +0xD4:寿命。
- +0xDD:为 0 时字号 ×0.8,即非本地玩家的数字缩小显示,但不过滤。
- +0x54:等于 2 时字号 ×1.15。
- +0xC4:数字。
- +0xDC:kind。
- +0xD8:`hz*100` 落在 `[44.5, 1000)` 时用黄色 `ff e2 82 ff`(plugin+0x80D2),否则用白色 `ec ee f4 ff`(plugin+0x93EF)。所谓 “≥45 → 黄色” 指的就是这个。

## 3. hook3 伪代码(1:1 可译)

```rust
#[repr(C)] struct Record { a1_hit: u32, a2_target: u32, pos: [u32; 3], hz_bits: u32 } // 24B
static mut RECS: [Record; 8];   // plugin+0x139D8
static mut REC_COUNT: u32;      // plugin+0x13A98 (RECS+0xC0)
#[repr(C)] struct Entry { raw: [u32;46], pos: [u32;3], dmg: i32, part: u32, val: u32, mode: u32,
                          t_ms: u32, hz_bits: u32, kind: u8, local: u8, _pad: [u8;2] } // 0xE0
static QUEUE_LOCK: AtomicU8;    // S+0x00 = plugin+0x1729C
static mut QUEUE: [Entry; 64];  // plugin+0x100B0
static mut QUEUE_W: u32;        // plugin+0x138B0 (= QUEUE+0x3800)
fn valid(p: u32) -> bool { p >= 0x10000 && p & 3 == 0 }

extern "C" fn hook3(a0: u32, a1: u32, a2: u32, a3: u32) -> u32 {
    let orig = S.orig_hook3;                          // [S+0x50] 0x2098
    forge_hook_getContext();                          // 0x209C
    let ret = orig(a0, a1, a2, a3);                   // 0x20B0
    if (ret as i16) <= 0 { return ret; }              // 0x20B4
    let n = REC_COUNT;                                // 0x20C8
    if n == 0 { return ret; }
    if n > 8 { panic_bounds_check(n - 1, 8); }        // 0x2EDC
    let rec = &RECS[n as usize - 1];                  // 只看栈顶,不做搜索
    let (obj, hz, pos) = (rec.a1_hit, rec.hz_bits, rec.pos);
    if rec.a2_target != a0 { return ret; }            // 0x20F8
    if !valid(obj) { return ret; }                    // 0x2108
    // kind / atk  (0x2118–0x2130)
    let b = *(obj + 0x10) as u8;
    let (kind, atk) = if b == 0 || b == 3 { (b, *(obj + 0x0C) as u32) }
                      else { (*(obj + 0x6E) as u8, *(obj + 0x70) as u32) };
    // local  (0x2140–0x21B8)
    let local = if atk == 0 { false } else {
        let base = forge_mem_getMainTextAddr();       // 0x494C
        let ga = *(base + 0x188CA48) as u32;          // main .bss 全局指针(GOT 槽 main+0x1838BB4)
        let gb = *(base + 0x1885B58) as u32;          // main .bss 全局指针(GOT 槽 main+0x1838D80)
        if valid(ga) && valid(gb) {
            let idx = *(ga + 0x30) as u32;            // 本地玩家槽位
            idx <= 3 && atk == *(gb + 0x1C + idx * 4) // 玩家指针数组 [4]
        } else { false }
    };
    let e = Entry { raw: read_words(obj, 46), pos, dmg: (ret as i16) as i32, part: a1, val: a2,
                    mode: a3, t_ms: SET.clock_ms /*plain load*/, hz_bits: hz,
                    kind, local: local as u8, _pad: _ };
    // 入队  0x24B4–0x2514
    while QUEUE_LOCK.compare_exchange_weak(0, 1, Acquire, Relaxed).is_err() { spin_loop(); } // ldaexb/strexb; 冲突走 clrex+yield (0x2EF0)
    let w = QUEUE_W; QUEUE[(w & 63) as usize] = e; QUEUE_W = w.wrapping_add(1);
    QUEUE_LOCK.store(0, Release);                     // stlb
    // 诊断
    if SET.diag_mirror == 0 { return ret; }           // byte @plugin+0xF2F0, 0x2520
    log::info!("[dmgtext] dmg={} local={} kind={} atk={:08x} part={} val={} mode={} t={} hz={:08x}",
        e.dmg, e.local, e.kind, atk, e.part, e.val, e.mode, e.t_ms, e.hz_bits); // lib.rs:142
    for line in 0..6usize {                           // 0x2654–0x27BC
        let mut b = LineBuf::<96>::new();             // {[u8;96], len}
        for &wd in &e.raw[line * 8..core::cmp::min(line * 8 + 8, 46)] {
            if b.len + 9 <= 96 { b.push_hex8(wd); b.push(b' '); } // 小写 nibble 表 plugin+0x9051
        }
        log::info!("[dmgtext]   +{:02x}: {}", line * 32,
                   core::str::from_utf8(&b.buf[..b.len]).unwrap_or("")); // lib.rs:154
    }
    if move_name(&e as *const _ as u32, true).is_some() { return ret; } // 0x2958 bl 0x550
    let now = SET.clock_ms;                           // 0x297C
    if now.wrapping_sub(S.last_probe_ms) < 150 { return ret; } // S+0x14, cmp #0x96
    S.last_probe_ms = now;
    probe::probe(&e, obj, e.dmg);                     // 内联在 0x2990–0x2EC4
    ret                                               // 0x2EC8 返回原值
}
```

probe(`src/probe.rs`,日志 target 为 `custom_damage_text::probe`):

```rust
pub fn probe(e: &Entry, obj: u32, dmg: i32) {
    let mut buf = [0u8; 64];                          // 只在开头清零一次 (0x29A8)
    let mut found: i32 = 0;                           // [sp+0xA8]
    for k in 0..46usize {                             // 0x29E4: off = k*4 < 0xB8
        let w = e.raw[k];
        let ok = valid(w) && is_readable(w, 0x200);   // 先算可读性,再比较
        if !ok || w == obj { continue; }
        for i in 0..128u32 {                          // 0x2A30
            let p = *(w + i * 4) as u32;
            if valid(p) {
                if is_readable(p, 0x48) {
                    if let Some(n) = read_path(p + 8, &mut buf) {
                        log::info!("[dmgtext] src dmg={} atk+{:02x}>+{:x} path={}", dmg, k * 4, i * 4,
                            core::str::from_utf8(&buf[..n]).unwrap_or("?")); // probe.rs:138
                        found += 1; if found > 11 { return; }
                        continue;
                    }
                }
                if is_readable(p, 0x80) {             // 0x2C10: 第二层
                    for j in 0..32u32 {
                        let q = *(p + j * 4) as u32;
                        if !valid(q) || !is_readable(q, 0x48) { continue; }
                        if let Some(n) = read_path(q + 8, &mut buf) {
                            log::info!("[dmgtext] src dmg={} atk+{:02x}>+{:x}>+{:x} path={}",
                                dmg, k * 4, i * 4, j * 4,
                                core::str::from_utf8(&buf[..n]).unwrap_or("?")); // probe.rs:145
                            found += 1; if found > 11 { return; }
                            break;
                        }
                    }
                }
            }
        }
    }
    if found == 0 { log::info!("[dmgtext] src dmg={} no resource path found", dmg); } // probe.rs:158, 走 0x15C
}
fn read_path(s: u32, buf: &mut [u8; 64]) -> Option<usize> {  // 0x2A60 / 0x2C78
    let c0 = *s as u8; if (c0 & 0xDF).wrapping_sub(b'A') > 25 { return None; } // 首字符须为字母
    let mut sep = false;
    for k in 0..64 {
        let c = *(s + k) as u8;
        if c == 0 { return if k >= 6 && sep { Some(k) } else { None }; }
        if !(0x20..=0x7E).contains(&c) { return None; }
        buf[k] = c; sep |= c == b'\\' || c == b'/';
    }
    None                                              // 64 字节内没有 NUL
}
```

说明:
- 外层扫描 Entry 快照里的 46 个字。它们是命中对象字段在拷贝时的值,只是复用了栈上的数组。
- `atk+XX` 打印的是这个字在命中对象里的偏移,与日志 `atk=` 打印的攻击者指针不是一回事。
- `+{:02x}` 和 `>+{:x}` 的格式器都是 `<u32 as LowerHex>`(0x6A30)。
- 日志级别检查(`*plugin+0x173D0 >= 3`,§6)跳过的只是输出,`found` 照常累加。

## 4. 辅助函数

**0x904 `is_readable(ptr, len) -> bool`** [读]。缓存位于 `plugin+0x1001C`(BSS+0x1C):`readable: [u8;16]` @+0,`start: [u32;16]` @+0x10,`end: [u32;16]` @+0x50,`next: u32` @+0x90。缓存从不失效;除 hook3 外,只有 onInit 的自检(0x479C)调用它。

```rust
fn is_readable(ptr: u32, len: u32) -> bool {
    let Some(last) = ptr.checked_add(len) else { return false };         // 0x910
    for i in 0..16 {                                                     // 0x920–0xB5C
        let (s, e) = (C.start[i], C.end[i]);
        if ptr < e && e > s && ptr >= s { return C.readable[i] != 0 && last <= e; } // 0xB60
    }
    let mut mi = MemoryInfo::default(); let mut pi = 0u32;               // 0x28B 清零
    if svcQueryMemory(&mut mi, &mut pi, ptr) != 0 { return false; }      // svc 0x6 @0xBA8
    if mi.size == 0 { return false; }
    let start = mi.addr as u32;
    let end = { let s = mi.addr + mi.size; if s >> 32 != 0 { u32::MAX } else { s as u32 } };
    let ok = (mi.type_ > 1) && (mi.perm & 1 != 0);                       // MemoryInfo +0x10 / +0x18
    if ptr >= end || ptr < start { return false; }
    if end <= start { return false; }                                    // 不写缓存
    let slot = C.next; C.next = (slot + 1) & 0xF;                        // slot>15 → panic_bounds(slot,16)
    C.readable[slot] = ok as u8; C.start[slot] = start; C.end[slot] = end;
    ok && last <= end
}
```

**0x494C**:`push {fp,lr}; pop; b forge_mem_getMainTextAddr@plt`,即 `fn main_base() -> u32`,只有 16 字节。0x495C 是另一个函数(带 '?' 填充的写缓冲),与此无关。

**0x15C**:非内联的 `log::__private_api::log(args, Level::Info /*常量 3*/, &(target, module_path, &Location))`。它在栈上组装 `log::Record`:line `Some(loc.line)`、module/file、level=3、target、`Arguments{template, args}`,然后调用 `0x57F4`。
**0x57F4** = `log::logger().log(&record)`:检查 STATE `plugin+0x173D4 == 2`,取 `&dyn Log`(plugin+0xF3C0),调用 vtable+0x10。最终由 forge `ForgeLogger::log` 写入 512B 缓冲后调用 `forge_log`。重写时直接用 `log::info!` 即可。

其他库函数,仅作识别:
- `0x6B80` = `core::str::from_utf8`
- `0x6E74` = `panic_bounds_check(index, len, loc)`
- `0x65D4` = 切片区间越界 panic
- `0x7478` = memcpy
- `0x3080` = `<&str as Display>::fmt`(→ `Formatter::pad` 0x65B4)
- `0x5880` = `<u8 as Display>`
- `0x5934` = `<u32 as Display>`
- `0x5A90` = `<i32 as Display>`
- `0x6A30` = `<u32 as LowerHex>`
- `0x5F30` 不在这条路径上

## 5. 诊断日志格式(由 nightly 新 fmt 模板字节解出)[读]

模板编码:
- `n` + n 字节:字面量
- `0xC0`:`{}` 按顺序取下一个参数
- `0xC3` + u32 flags + u16 width:带选项的占位符。`0x69000020` 表示 fill=' '、零填充、带宽度;宽度为 8 或 2
- `0x00`:结束
- 显示形式(十进制或十六进制)由参数的 fn 指针决定

| 模板地址 | 文件:行 | 文本 | 参数来源 |
|---|---|---|---|
| 0x90F1 | lib.rs:142 | `[dmgtext] dmg={} local={} kind={} atk={:08x} part={} val={} mode={} t={} hz={:08x}` | e+0xC4 i32;e+0xDD u8;e+0xDC u8;atk 指针 u32;e+0xC8、0xCC、0xD0、0xD4 u32;e+0xD8 u32 |
| 0x9148 | lib.rs:154 | `[dmgtext]   +{:02x}: {}` | line*0x20;8 个 `%08x ` 字 |
| 0x938F | probe.rs:138 | `[dmgtext] src dmg={} atk+{:02x}>+{:x} path={}` | dmg;外层偏移;内层偏移;路径(UTF-8 失败时为 "?") |
| 0x93BD | probe.rs:145 | `[dmgtext] src dmg={} atk+{:02x}>+{:x}>+{:x} path={}` | 同上,多一层偏移 |
| 0x80A5 | probe.rs:158 | `[dmgtext] src dmg={} no resource path found` | dmg |

> 重建版在 `dmg=` 行后额外输出一行
> `[dmgtext] move key={:016X} index={} en="{}" zh="{}"`（查不到键时为 `index=none`），
> 方便人工和 `data/move_names.tsv` 对照；原版 NRO 没有这一行。

门控与节流:
- 全部日志都要求 `SET+0x00 != 0`,并通过 `log` 的最大级别检查(Info,初始化后恒为真)。
- probe 只在“查不到招式名”时运行,且受 `S+0x14` 节流,两次之间至少隔 150 ms。
- 每次 probe 最多输出 12 条路径。
- target:lib.rs 中为 `custom_damage_text`,probe 中为 `custom_damage_text::probe`(即默认 module_path)。

## 6. 全局量(本路径涉及部分)

- **SET @plugin+0xF2F0**(24B):
  - `+0x00 u8`:diag 镜像。FreeRender 在 0x30EC 每帧写 `= +0x15`;初值 1,所以第一帧之前诊断处于开启状态。
  - `+0x04 u32`:毫秒时钟。FreeRender 在 0x30D8 用 ldrex/strex 执行 `+= max(1, (io.DeltaTime*1000) as u32)`;初值 1。
  - `+0x08 f32`:Size,初值 1.0,滑条 0.5..3。
  - `+0x0C f32`:Duration(s),初值 1.3,范围 0.4..3。
  - `+0x10 f32`:Rise(px),初值 46,范围 0..150。
  - `+0x14 u8`:Enabled,初值 1,只控制 FreeRender 绘制。
  - `+0x15 u8`:Diagnostic log,初值 0。
  - 以上均由菜单 0x3F00–0x3F8C 读出 [读]。
- **S @plugin+0x1729C**:
  - +0x00:队列锁
  - +0x04:hook2 orig
  - +0x0C:招式名语言单选(0 = 系统,1 = EN,2 = CN;菜单 0x3FA4)
  - +0x14:last_probe_ms
  - +0x18:other_vt(main 相对)
  - +0x1C:other_vp `(w<<16)|(h&0xFFFF)`
  - +0x20:cur_obj(hook4)
  - +0x28:hook5 调用计数
  - +0x30:hook1 orig
  - +0x48 / +0x4C / +0x50:hook4 / hook5 / hook3 的 orig
  - +0x54 / +0x58:相机槽 0/1 的 seqlock
  - +0x5C / +0x60:相机槽 0/1 的时间戳(ms)
- **plugin+0x173D0 = `log::MAX_LOG_LEVEL_FILTER`**:0x4EB0 在 `set_logger` 成功后写入 5(Trace)。.data 0xF454 存的是它的地址,所有 `cmp #2/#3` 都是 `log` 宏的级别检查。语言状态不在这里;FINDINGS 7.5 中 0x13CC 所谓 “lang==2 / [lang+8]” 的解读需要重查。

## 7. 小 detour 复核

```rust
extern "C" fn hook1(a0,a1,a2,a3,s4,s5,s6,s7) -> u32 {            // 0xEA0
    let orig = S.orig_hook1; forge_hook_getContext();
    let (x,y,z) = if valid(a3) { (*a3, *(a3+4), *(a3+8)) } else { (0,0,0) };
    if REC_COUNT >= 8 { return orig(a0,a1,a2,a3,s4,s5,s6,s7); }  // 尾调用,不压栈
    RECS[REC_COUNT] = Record { a1_hit: a1, a2_target: a2, pos: [x,y,z], hz_bits: 0 };
    REC_COUNT += 1;                                                // 非原子
    let r = orig(a0,a1,a2,a3,s4,s5,s6,s7);
    if REC_COUNT != 0 { REC_COUNT -= 1; }
    r
}
extern "C" fn hook2(a0,a1,a2,a3,s4,s5,s6) -> u32 {                // 0x1D4
    let orig = S.orig_hook2; forge_hook_getContext();
    let r = orig(a0,a1,a2,a3,s4,s5,s6);
    if valid(s5) { let hz = *s5 as u32; let n = REC_COUNT;
        if n != 0 { if n > 8 { panic_bounds_check(n-1, 8) }
                    if RECS[n-1].a1_hit == a1 { RECS[n-1].hz_bits = hz; } } }
    r
}
extern "C" fn hook4(a0,a1,a2,a3) -> u32 {                         // 0x1D5C
    let orig = S.orig_hook4; forge_hook_getContext();
    let prev = S.cur_obj.swap(a0, Relaxed);   // ldrex/strex,无屏障
    let r = orig(a0,a1,a2,a3);
    S.cur_obj = prev;                         // 普通 str
    r
}
extern "C" fn hook5(a0, view: u32, proj: u32, vp: u32) -> u32 {   // 0x1DC0
    let orig = S.orig_hook5; forge_hook_getContext();
    let r = orig(a0, view, proj, vp);
    let cur = S.cur_obj;  S.hook5_calls.fetch_add(1, Relaxed);   // S+0x28
    if !(valid(cur) && valid(view) && valid(proj) && valid(vp)) { return r; }
    let p = *(cur + 0x24); let vt = if valid(p) { *p } else { 0 };
    let base = forge_mem_getMainTextAddr();
    let slot = if vt == base + 0x1730D0C { 0 } else {
        S.other_vt = vt.wrapping_sub(base);
        S.other_vp = (vp[2] << 16) | (vp[3] & 0xFFFF);
        if vp[0] != 0 || vp[1] != 0 { return r; }
        if vp[2].wrapping_sub(0x280) > 0xD80 { return r; }        // w ∈ [640,4096]
        if vp[3].wrapping_sub(0x168) >= 0xE99 { return r; }       // h ∈ [360,4096]
        1 };
    S.cam_seq[slot].fetch_add(1, Acquire);                       // 变为奇数
    CAM[slot] /*plugin+0x138B8 + slot*0x90*/ = { m0: view[0..16], m1: proj[0..16], vp: vp[0..4] }; // +0x00 / +0x40 / +0x80
    S.cam_seq[slot].fetch_add(1, Release);                       // 变为偶数
    S.cam_time[slot] = SET.clock_ms;                             // S+0x5C + slot*4
    r
}
```

- hook5 的槽布局确认:每槽 144B = 两个 64B 矩阵 + 16B viewport,共 2 槽。vtable 比较值确实是 `main+0x1730D0C`,只有不相等时才做 viewport 范围校验。读端在 `0xC6C`:每个槽做最多 4 次 seqlock 重试,要求 `clock - cam_time <= 500ms`,优先槽 0。
- 游戏 0x885844 里,r1 被用来求平移的点积,r2 被读出 `[0x28]` 和 `[0x38]`,所以判断 a1 = view、a2 = proj [推:中高]。
- 校验从 hook4 移到 hook5:`S+0x28` 的递增和 4 个指针校验都发生在 hook5;hook4 只做 swap。

## 8. 游戏字段语义

命中对象 `obj` = hook1 a1 = hook2 a1。

| 字段 | 用途/证据 | 语义 | 置信度 |
|---|---|---|---|
| +0x0C u32 | `+0x10 ∈ {0,3}` 时作为 atk,与玩家指针比较 | 攻击者对象指针 | 中高 |
| +0x10 u8 | 决定从哪里取 atk 和 kind;游戏 hook1 中也有分支 | 来源类别 | 中 |
| +0x6E u8 / +0x70 u32 | 另一种来源下的 kind / atk;游戏中有 `add r0,obj,#0x70` | 间接来源(弹药、召唤物等?) | 低中 |
| +0x30 u8 bit0 | 游戏 hook2 中 bit0 为 0 时 `*s5 = 1.0` | 是否套用肉质 | 中 |
| +0x52 u8/u16 | 游戏 hook2 按 0xC/0x12/0xD 分支,写 obj+6,可能改成 0x13;也是 hash 输入 | 攻击类型码 | 中 |
| +0x54 u8 | 渲染器中 `==2` 时字号 ×1.15 | 强调标志(会心?) | 低 |
| +0x57 u8, +0x6C u8, +0x40/+0x9C/+0xA6/+0xA8 u16, +0x94/+0x98 u32 | FNV-1a64 招式键 | 动作/招式标识 | 高(用途),含义未细分 |
| +0x6D u8 | 游戏 hook1 按 1/2/4 派发 | 命中处理类型 | 中 |

其他参数与全局:

| 字段 | 用途/证据 | 语义 | 置信度 |
|---|---|---|---|
| hook2 `*s5` f32 | 游戏中为 `(hitzone byte − 可选 15)/100.0`(常量 100.0 @main+0x178858),或 1.0 | 肉质系数 → hz | 高 |
| hook3 a0 | 游戏中 `[a0+0x1428]` 为伤害/部位块 | 目标怪物 | 高 |
| hook3 a1 | 游戏中 `<8` 才累加到 `blk+0x488+part*2`,否则调用 vfunc 0x310 并返回 0 | 部位号 | 高 |
| hook3 a2 / ret | a2 乘以 `blk+0x388` 等系数(按 mode/状态 ×2、×3、×1.05、×1.1)后截断为 ≥1;`mode==2 && dmg>0` 时 ret = 10000 | 部位伤害值。显示的是累加后的部位伤害,不一定等于 HP 伤害 | 中 |
| main+0x188CA48 → +0x30 | 0..3 号槽位 | 本地玩家索引所在的全局对象 | 中 |
| main+0x1885B58 → +0x1C[4] | 与 atk 比较 | 玩家指针数组 | 中 |

## 9. 未决 / 风险

1. hook3 游戏函数是否就是实际扣血值。从代码看是“部位伤害累加”的返回值,mode==2 时显示 10000 这一现象需要实机验证。
2. `+0x10 / +0x6E / +0x70` 的确切含义,以及 0x188CA48、0x1885B58 两个全局的类名(都位于 main .bss,静态镜像里没有值)。
3. 记录栈和 `REC_COUNT` 没有任何同步,隐含假设 hook1/2/3 在同一线程。`0x904` 的缓存从不失效,内存重映射后可能误判。
4. hook5 原函数的 s0 浮点参数需要 detour 原样保留(见 §1)。
5. FINDINGS 中 0x13CC 的语言判断依据 `plugin+0x173D0` 的部分已被推翻,需要在渲染器分析中重做。
