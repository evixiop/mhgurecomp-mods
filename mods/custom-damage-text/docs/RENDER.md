# Custom Damage Text — 绘制路径逆向(RENDER)

> **版本说明**: 本文描述原版 NRO 及 0.4.x 的逐指令重建(`render.rs`、柔光描边、弹出缩放)。
> 0.5.0 起绘制在 `plugin/src/popup.rs` / `camera.rs`, 成本约束见 [PERFORMANCE.md](PERFORMANCE.md),
> 现行结构见 [../plugin/README.md](../plugin/README.md)。

> 说明: 本文记录原始 NRO 的地址与行为; 为便于对照重建版, 控件/日志标签统一写作
> `##dmgtext` / `[dmgtext]`。原始二进制的字符串转储保留在 `reverse/`。
>
> 对象:`custom_damage_text.nro`(插件相对地址 = 文件偏移)。范围:`forge_onImGuiFreeRender` 0x3098–0x3D6C、`draw_entry` 0xFC8–0x16BC、`draw_text_outlined` 0x16BC–0x1D5C、`read_camera` 0xC6C–0xEA0 及小工具函数。
> 标注:**[读]** = 直接由指令/数据读出;**[推]** = 推断。所有浮点常量均已核对为对应十进制字面量的最近 f32(Rust 写同样的字面量即可逐位一致)。
> 调用约定提示:插件内部函数(0xFC8、0x16BC)用 VFP 寄存器传 f32(s0..s3),对外 C 调用(cimgui)走软浮点(r0–r3/栈)。Rust 重写不需要关心。

## 0. 摘要

- 每帧:用 `io.DeltaTime` 推进一个毫秒时钟(settings+0x04),把菜单的 Diagnostic 勾选镜像到 settings+0x00;`Enabled`(settings+0x14)≠1 直接返回。
- 队列**不被消费**:持自旋锁扫描全部 64 个槽(按槽序 0..63,不按写入顺序),把 `damage ≥ 1 && now − ts ≤ duration_ms` 的条目整条拷到静态暂存数组 `VISIBLE[64]`(plugin+0x13A9C),解锁后逐个投影绘制。过期完全靠时间,环形覆盖靠生产者。
- 相机:从两个 seqlock 槽(main / fallback)读快照,槽写入时间须在 500 ms 内。矩阵 A = view,B = projection;支持行向量 / 列向量两种约定,首次成功投影时自动判定并锁定(S+0x34)。屏幕映射用 `io.DisplaySize`,**不用**相机槽里的 viewport。
- 字号 = `max(H/1080, 0.5) × Size × 62`;非本地玩家 ×0.8;会心(Entry+0x54==2)×1.15;前 8% 生命周期有 1.32→1.0 的线性“弹出”。
- 动画:**线性**上升 `t × Rise(px)`(无缓动、不随分辨率缩放);t≥0.7 后线性淡出到 0。
- 文本:`[招式名] 伤害数字 [!]` 横排,整体以投影点水平居中、数字垂直居中;名字字号 0.72×,间距 0.28×,基线偏移 0.78×字号差;会心加粉色 "!"(1.12×,上移)。
- 描边:每段文字画 29 次 AddText:半径 R=max(0.09×size,2) 的 12 方向环(α×0.10)、R/2 的 12 方向环(α×0.16)、1px 十字 4 次(α×0.55)、最后正文(α×1.0)。
- 三套配色(名字/数字/描边 RGB):普通(白)、弱点(肉质×100 ∈ [44.5,1000) → 黄)、会心(红);会心优先。
- "Show test number":点击记录时间戳 S+0x3C;在屏幕 (W×0.5, H×0.45) 画一个测试条目,数值/样式由该时间戳伪随机决定,名字固定 "气刃大回旋斩"。

## 1. 对既有结论的修正

| 旧说法 | 更正 | 证据 |
|---|---|---|
| .data 0xF454 → plugin+0x173D0 是“语言状态” | 是 `log` crate 的 `MAX_LOG_LEVEL_FILTER`;各 `info!` 调用点比较 `≥3`(Info) | 0x4EB0–0x4EDC:`set_logger`(0x5758,CAS BSS+0x73D4 0→1)成功后写 5(Trace);0x335C/0x34C4/0x3B10/0x3B74/0x2538 均为 `cmp #2 bls`/`cmp #3 blo` |
| 语言状态 | 在 S 块:S+0x08 控制台语言类(1=中文),S+0x0C 菜单“招式名”模式(0 系统 / 1 英文 / 2 中文),S+0x10 游戏语言类(1=中文) | 0x1378–0x13C4;菜单 0x3FA4–0x40A8 |
| S+0x54/+0x58 是 cam_calls 计数 | 是两个相机槽的 **seqlock 序号**(写前 +1 Acquire,写后 +1 Release,奇数=写入中);S+0x5C/+0x60 是对应槽的写入时刻(ms 时钟) | 写端 0x1EF0–0x2054;读端 0xC6C |
| 0xC6C“格式化 C 字符串” | 是**相机快照读取**(seqlock),返回 `Option<(CameraSlot, slot_idx)>`;菜单 0x411C 用它显示 camera: main/fallback/none | 0xC6C–0xE74 |
| record+0x14 = vtable(hook2 写) | hook2 在调原函数后写入 `*(u32*)arg6`;渲染器把对应 Entry+0xD8 当 **f32 肉质**用(×100 与 44.5 比较;测试条目写 0.3/0.6;hook3 日志名 `hz=`) | 0x228–0x268、0x141C、0x324C/0x327C、模板 0x90F1 |
| Entry 的 “kind” 决定颜色 | 日志里的 `kind=` 是 Entry+0xDC(≠0 → 不显示招式名);**会心样式由 Entry+0x54 == 2** 决定(这是命中对象原始数据中的一个字节) | 0x1358、0x1040/0x1054;hook3 日志参数 0x2564 |
| 设置块字段名 | 见 §2.1(已用菜单 0x3ED0 交叉验证) | |
| plugin/src/render.rs 骨架 | 其中 radio 值(系统=0、英文=1、中文=2)与滑条范围(Size 0.5–3.0、Duration 0.4–3.0、Rise 0–150)与原版不符,重写时以本文为准 | 0x3F14–0x3FF4 |
| 重建版额外字号 | 在 Size 后增加 Name size / Number size 两个相对倍率(0.5–2.0),分别调节招式名和伤害数字;不改变原版 SET 布局 | `plugin/src/render.rs`、`plugin/src/state.rs` |

## 2. 数据布局(渲染视角)

### 2.1 设置块 `SETTINGS` @ plugin+0xF2F0(.data,24 B)

| 偏移 | 类型 | 默认 | 菜单控件(0x3ED0) | 渲染用途 |
|---|---|---|---|---|
| +0x00 | u8 | 1 | — | `diag_mirror`:FreeRender 每帧 `= +0x15`(0x30EC–0x30F0);hook3 0x2520 与 stats 日志 0x32D4 读它。首帧前为 1 **[读]** |
| +0x04 | u32 原子 | 1 | — | 毫秒时钟 `clock`;每帧 `fetch_add(max((DeltaTime*1000) as u32, 1))`(Relaxed,0x30D8);“0 = 从未”语义靠初值 1 |
| +0x08 | f32 | 1.0 | `Size##dmgtext` Slider [0.5, 3.0] | 字号倍率(×62×scale) |
| +0x0C | f32 | 1.3 | `Duration (s)##dmgtext` Slider [0.4, 3.0] | 寿命;`duration_ms = (dur*1000.0) as u32` |
| +0x10 | f32 | 46.0 | `Rise (px)##dmgtext` Slider [0, 150] | 全寿命上升像素(0x10AC,未乘分辨率缩放) |
| +0x14 | u8 | 1 | `Enabled##dmgtext` Checkbox | `== 1` 才绘制(0x30F4) |
| +0x15 | u8 | 0 | `Diagnostic log##dmgtext` Checkbox | 经 +0x00 镜像生效 |
| +0x16..17 | pad | 0 | | |

### 2.2 静态块 `S` @ plugin+0x1729C(BSS+0x729C)— 渲染相关字段

| 偏移 | 类型 | 含义 | 证据 |
|---|---|---|---|
| +0x00 | u8 | 队列自旋锁(ldaexb/strexb 获取,stlb 释放) | 0x359C–0x35B4、0x362C、0x3CB8 |
| +0x01 | u8 | “camera captured”日志已打印标志 | 0x347C、0x34BC |
| +0x08 | u32 | 控制台语言类:0 未知 / 1 中文 / 其它 | 0x13A8;菜单 0x404C |
| +0x0C | u32 | 招式名模式:0 系统 / 1 英文 / 2 中文 | 0x1384;菜单 0x3FA4–0x4018 |
| +0x10 | u32 | 游戏语言类:0 未知 / 1 中文 / 其它 | 0x13B8 |
| +0x18 | u32 | stats 日志 `other_vt`(main 相对偏移,hook5 写) | 0x337C |
| +0x1C | u32 | stats 日志 `other_vp` = hi16 `x` lo16 | 0x32FC、0x3384–0x338C |
| +0x24 | u32 原子 | `proj_ok`:成功投影并绘制的条目数 | 0x3C10 |
| +0x28 | u32 | stats `cam_calls`(hook4 递增,非本范围) | 0x3370 |
| +0x2C | u32 原子 | `proj_fail`:投影失败条目数(无相机时 += n) | 0x3AEC、0x3C60 |
| +0x34 | u32 | 投影约定:0 未定 / 1 行向量 / 2 列向量;只有 FreeRender 写 | 0x3750、0x3B08、0x3B6C |
| +0x38 | u32 | 上次 stats 日志时刻(ms) | 0x32E0–0x32F8 |
| +0x3C | u32 | 测试数字生成时刻(ms;0 = 无);菜单按钮写 `= clock` | 0x3194;菜单 0x40CC |
| +0x40 | `*mut ImFont` | 数字字体(dmgtext-num.ttf),null → `igGetFont()` | 0x3130、0x325C |
| +0x44 | `*mut ImFont` | 名字字体(dmgtext-name.ttf),null → `igGetFont()` | 0x3140、0x3274 |
| +0x54/+0x58 | u32 原子 | 相机槽 0/1 seqlock 序号 | 0xCA8、0xD84;写端 0x1EF4/0x203C |
| +0x5C/+0x60 | u32 | 相机槽 0/1 最后写入时刻(ms) | 0xC90、0xD68;写端 0x2054 |

### 2.3 其它全局

| 地址 | 内容 |
|---|---|
| plugin+0x100B0 | `QUEUE: [Entry; 64]`(环,生产者 `slot = idx & 63`);写索引 u32 @plugin+0x138B0 —— **渲染器不读写索引** |
| plugin+0x138B8 | `CAM_SLOTS: [CameraSlot; 2]`(0x90 B 每个) |
| plugin+0x13A9C | `VISIBLE: [Entry; 64]` 静态暂存(0x3800 B,紧接记录栈,止于 S) |

```rust
#[repr(C)] struct CameraSlot {          // 0x90 B,hook5 写 (0x1F18–0x2030)
    a: [f32; 16],   // +0x00 视图矩阵 (hook5 第一个 64B 源)            [推:用途]
    b: [f32; 16],   // +0x40 投影矩阵 (b[10] 从不使用 → 只算 x,y,w)    [推:用途]
    viewport: [u32; 4], // +0x80;渲染只在日志里用 [2],[3] 作 "WxH"     [推:x,y,w,h]
}
```

### 2.4 Entry(224 B)— 渲染器视角

| 偏移 | 类型 | 含义 | 渲染读点 | 生产者来源(hook3 0x206C) |
|---|---|---|---|---|
| +0x00..+0xB7 | `[u8; 0xB8]` | 命中对象前 0xB8 字节原样拷贝 | 见下两行 | `*(rec.arg1)` 逐字拷 0x21BC–0x2314 |
| +0x54 | u8 | **会心样式标志**:`== 2` → 会心配色、×1.15、"!" | 0x1040 → 0x1054/0x13EC/0x14F8/0x160C | 原始对象 +0x54 [推:会心] |
| (哈希输入) | — | `0x550(entry, use_cn)` 读 u8@0x6C、u8@0x57、u16@0x9C、u16@0xA6、u16@0xA8、u16@0x40、u16@0x52、u32@0x94、u32@0x98(FINDINGS 已确认) | 0x13CC | 原始对象字段 |
| +0xB8/+0xBC/+0xC0 | f32×3 | 世界坐标 x,y,z | 0x373C/0x3734/0x3744 | record+8..+0x13(hook1 的 arg3 三个字) |
| +0xC4 | i32 | 伤害值;`< 1` 的槽被跳过 | 0x35E4、0x1090 | 原函数返回值 `& 0x7FFF`(0x2468) |
| +0xC8 | u32 | hook3 arg1(日志 `part=`) | 未用 | |
| +0xCC | u32 | hook3 arg2(日志 `val=`) | 未用 | |
| +0xD0 | u32 | hook3 arg3(日志 `mode=`) | 未用 | |
| +0xD4 | u32 | 时间戳(ms 时钟) | 0x35F0、0xFE0 | settings.clock(0x2330) |
| +0xD8 | f32 | 肉质(分数,0.45 = 45) | 0x141C | record+0x14(hook2 写入 `*arg6`) |
| +0xDC | u8 | 日志 `kind=`;`!= 0` → **不查/不画招式名** | 0x1358 | `b=obj[0x10]; (b==0\|\|b==3) ? b : obj[0x6E]`(0x2118–0x2130) |
| +0xDD | u8 | 日志 `local=`:攻击者==本地玩家;`== 0` → 字号 ×0.8 | 0x1000 | 0x2150–0x21AC 比较玩家表 |
| +0xDE..DF | pad | | | |

```rust
#[repr(C)] struct Entry {
    raw: [u8; 0xB8],      // +0x00 (raw[0x54] = crit style byte)
    pos: [f32; 3],        // +0xB8
    damage: i32,          // +0xC4
    part: u32, val: u32, mode: u32, // +0xC8/+0xCC/+0xD0
    ts: u32,              // +0xD4
    hz: f32,              // +0xD8
    kind: u8,             // +0xDC
    local: u8,            // +0xDD
    _pad: [u8; 2],
}
```

## 3. 常量(全部 [读])

| 值 | 位置 | 用途 |
|---|---|---|
| 1000.0 | 0x333C | DeltaTime→ms;Duration→ms |
| 1080.0 | 0x3340 | 分辨率缩放基准 `H/1080` |
| 0.5 | vmov imm | 缩放下限;NDC→屏幕;测试 X;字号/宽度一半 |
| 62.0 | 0x3344 | 基准字号 px(Size=1、1080p) |
| 0.45 | 0x3620 | 测试数字 Y = H×0.45 |
| 10000 (0x2710) | 0x32E4 | stats 日志间隔 ms |
| 500 (0x1F4) | 0xCA0/0xD7C | 相机槽有效期 ms |
| 1e-4 | 0x3B64/0x3CE8 | 裁剪:`w > 1e-4` |
| 1.6 | 0x3CA0/0x3CEC | 裁剪:`|ndc| < 1.6` |
| 0.08, 4.0 | 0x1404, imm | 弹出:`t<0.08 → ×(1+(0.08−t)×4)` |
| 0.8 | 0x1408 | 非本地玩家字号 |
| 1.15 | 0x140C | 会心字号 |
| 0.7, −0.7, −0.3 | 0x1410/14/18 | 淡出 `α = (t−0.7)/(−0.3)+1` |
| 100.0, 44.5, 1000.0 | 0x1674/7C/78 | 弱点判定 `44.5 ≤ hz×100 < 1000` |
| 0.72 | 0x1684 | 名字字号比例 |
| 0.28 | 0x1680 | 名字与数字间距(×数字字号) |
| 1.12 | 0x168C | "!" 字号比例 |
| 0.06 | 0x1690 | "!" 与数字间距 |
| 0.78 | 0x1694 | 名字下移 = (数字字号−名字字号)×0.78 |
| −0.9 | 0x1698 | "!" 上移 = ("!"字号−数字字号)×−0.9 |
| 0.09, 2.0 | 0x1AC8, imm | 描边半径 `max(size×0.09, 2)` |
| 0.10 / 0.16 / 0.55 | 0x1ACC/0x1D54/0x1D58 | 三层描边 α 系数 |
| 0.866, 0.5, 0.0, ±1.0 | 0x1AD8/0x1ADC/0x1D50, imm | 12 方向单位向量(30° 步进,0.866 是字面量,不是 √3/2) |
| 255.0 | 0x1AD4 | α→u8 |
| FLT_MAX 0x7F7FFFFF | movw/movt | CalcTextSizeA max_width |
| 0x00B054FF | 0x1630 | "!" 颜色(R255 G84 B176),正文和描边同色 |
| "气刃大回旋斩"(18 B UTF-8) | 0x9419 | 测试名字 |
| "?" | 0x92DE | 数字串 from_utf8 失败兜底 |
| "!" | 0x94B8 | 会心后缀 |

配色表(每套 9 字节 = 名字 RGB、数字 RGB、描边 RGB;ImU32 = R | G<<8 | B<<16 | A<<24,A 被替换):

| 表 | 地址 | 名字 | 数字 | 描边 |
|---|---|---|---|---|
| NORMAL | 0x93EF | (236,238,244) `0x00F4EEEC` | (255,255,255) `0x00FFFFFF` | (120,130,160) `0x00A08278` |
| CRIT | 0x93F8 | (255,160,150) `0x0096A0FF` | (255,186,176) `0x00B0BAFF` | (235,28,22) `0x00161CEB` |
| WEAK | 0x80D2 | (255,226,130) `0x0082E2FF` | (255,238,160) `0x00A0EEFF` | (255,150,0) `0x000096FF` |

## 4. 伪代码

forge API 对应:`0x4F40 = imgui::get_io()`、`0x4E50 = DrawList::background()`、`0x492C = ImFont::current()`(igGetFont)、`0x4E60 = DrawList::add_text_with_font(font, size, pos, col, text)`(wrap 0.0、clip null)。`ImFont_CalcTextSizeA` forge 无封装,直接用 `forge::sys::imgui::ImFont_CalcTextSizeA(font.raw(), size, f32::MAX, 0.0, begin, end, null_mut())`。

### 4.1 `forge_onImGuiFreeRender` @0x3098

```rust
#[forge::imgui_free_render]
fn free_render() {
    let io = get_io();                                                   // 0x30AC
    let dt_ms = ((io.DeltaTime * 1000.0) as u32).max(1);                 // 0x30B0–0x30D4
    SETTINGS.clock.fetch_add(dt_ms, Relaxed);                            // 0x30D8 ldrex/strex
    SETTINGS.diag_mirror = SETTINGS.diag;                                // 0x30EC (+0x15 → +0x00)
    if SETTINGS.enabled != 1 { return; }                                 // 0x30F4
    let now = SETTINGS.clock.load(Relaxed);                              // 0x3100
    let (w, h) = (io.DisplaySize.x, io.DisplaySize.y);                   // 0x3104/0x3110
    let duration_ms = (SETTINGS.duration * 1000.0) as u32;               // 0x3108,0x3114,0x3124
    let dl = DrawList::background();                                     // 0x311C
    let fonts: [ImFont; 2] = [                                           // 0x3130–0x3148
        S.num_font.unwrap_or_else(ImFont::current),
        S.name_font.unwrap_or_else(ImFont::current),
    ];
    let scale = (h / 1080.0).max(0.5);                                   // 0x314C–0x3188 (NaN→0.5)
    let base_size = scale * (SETTINGS.size * 62.0);                      // 0x3174,0x318C

    // ---- 测试数字 (0x3194–0x32D0) ----
    let tts = S.test_ts;
    if tts != 0 && now.wrapping_sub(tts) <= duration_ms {
        let mut e: Entry = zeroed();                                     // 0x31AC memclr(0xE0)
        e.raw[0x08..0x0C] = 15u32;          // +0x08 (无渲染作用)
        e.raw[0x54..0x58] = 0x1A00_0000u32; // u8@0x54=0, u8@0x57=0x1A (哈希字段)
        e.raw[0xA4..0xA8] = 0x002A_0000u32; // u16@0xA6=42 (哈希字段)
        e.damage = ((tts / 7) % 900 + 100) as i32;                       // 0x31C8–0x3230
        e.ts = tts;  e.local = 1;  /* e.kind = 0, e.hz = 0.0 */
        match (tts / 1000) % 3 {                                         // 0x3234–0x3290
            0 => e.hz = 0.3,                       // 普通(白)
            1 => e.hz = 0.6,                       // 弱点(黄) 0x3E99999A+0x800000
            _ => e.raw[0x54..0x58] = 2u32,         // 会心(红+!),同时 u8@0x57 变 0
        }
        draw_entry(&dl, &fonts, &e, now, base_size, w * 0.5, h * 0.45,
                   duration_ms, Some("气刃大回旋斩"));                    // 0x32D0
    }

    // ---- 诊断 stats(每 10s)(0x32D4–0x3478) ----
    if SETTINGS.diag_mirror != 0 && now.wrapping_sub(S.last_stats) >= 10_000 {
        S.last_stats = now;
        let vp = S.other_vp;
        let cam_now = match read_camera() { Some((_, 0)) => "main", Some(_) => "fallback", None => "none" };
        info!("[dmgtext] stats cam_calls={} cam_now={} other_vt=main+{:x} other_vp={}x{} proj_ok={} proj_fail={}",
              S.cam_calls, cam_now, S.other_vt, vp >> 16, vp & 0xFFFF, S.proj_ok, S.proj_fail); // render.rs:362
    }
    // ---- 一次性 "camera captured"(0x347C–0x3598) ----
    if S.camera_logged == 0 {
        if let Some((cam, slot)) = read_camera() {
            S.camera_logged = 1;
            info!("[dmgtext] camera captured: {} viewport {}x{}",
                  if slot == 0 { "main" } else { "fallback" }, cam.viewport[2], cam.viewport[3]); // render.rs:286
        }
    }

    // ---- 收集可见条目(持锁)(0x359C–0x362C) ----
    S.queue_lock.lock();               // while cas(0→1, Acquire) fails { yield }
    let mut n = 0usize;
    for e in QUEUE.iter() {            // 槽序 0..63
        if e.damage >= 1 && now.wrapping_sub(e.ts) <= duration_ms {
            VISIBLE[n] = *e;  n += 1;   // memcpy 0xE0 (0x7478);n>63 → panic(0x6E74),实际不可达
        }
    }
    S.queue_lock.unlock();             // stlb 0 (Release)
    if n == 0 { return; }

    let Some((cam, _slot)) = read_camera() else {                        // 0x3638
        S.proj_fail.fetch_add(n as u32, Relaxed);  return;               // 0x3C60
    };
    for e in &VISIBLE[..n] {                                              // 0x3648 越界检查 n≤64
        let Some((ndc_x, ndc_y)) = project(&cam, e.pos) else {           // §4.3
            S.proj_fail.fetch_add(1, Relaxed);  continue;                // 0x3AEC
        };
        let sx = w * (0.5 + ndc_x * 0.5);                                // 0x3BF0–0x3C0C
        let sy = h * (0.5 - ndc_y * 0.5);
        S.proj_ok.fetch_add(1, Relaxed);                                 // 0x3C10
        draw_entry(&dl, &fonts, e, now, base_size, sx, sy, duration_ms, None); // 0x3C44
    }
}
```

### 4.2 `read_camera` @0xC6C

```rust
fn read_camera() -> Option<(CameraSlot, usize)> {   // 返回布局:tag@0, slot 0x90B @4, idx@0x94
    let now = SETTINGS.clock.load(Relaxed);                  // 0xC8C
    for slot in 0..2 {
        let ts = S.cam_ts[slot];                              // S+0x5C / S+0x60
        if ts == 0 || now.wrapping_sub(ts) > 500 { continue; }
        for _attempt in 0..4 {                                // 展开 4 次
            let s = S.cam_seq[slot].load(Acquire);           // lda S+0x54/+0x58
            if s & 1 != 0 { continue; }
            let copy = core::ptr::read(&CAM_SLOTS[slot]);     // memcpy 0x90 (0x75D4)
            if S.cam_seq[slot].load(Acquire) == s {
                if s == 0 { break; }                          // 从未写过 → 试下一槽
                return Some((copy, slot));
            }
        }
    }
    None
}
```

### 4.3 投影 `project`(FreeRender 内联,0x3734–0x3BEC)

```rust
fn project(cam: &CameraSlot, p: [f32; 3]) -> Option<(f32, f32)> {
    let (a, b) = (&cam.a, &cam.b);
    let (px, py, pz) = (p[0], p[1], p[2]);
    let row = || { // mode 1:p·A·B(行向量,平移在 a[12..15])
        let vx = a[0]*px + a[4]*py + a[8]*pz  + a[12];
        let vy = a[1]*px + a[5]*py + a[9]*pz  + a[13];
        let vz = a[2]*px + a[6]*py + a[10]*pz + a[14];
        let vw = a[3]*px + a[7]*py + a[11]*pz + a[15];
        let cw = b[3]*vx + b[7]*vy + b[11]*vz + b[15]*vw;
        if !(cw > 1e-4) { return None; }
        let cx = b[0]*vx + b[4]*vy + b[8]*vz + b[12]*vw;
        let cy = b[1]*vx + b[5]*vy + b[9]*vz + b[13]*vw;
        Some((cx / cw, cy / cw))
    };
    let col = || { // mode 2:B·(A·p)(列向量,平移在 a[3],a[7],a[11])
        let vx = a[0]*px + a[1]*py + a[2]*pz  + a[3];
        let vy = a[4]*px + a[5]*py + a[6]*pz  + a[7];
        let vz = a[8]*px + a[9]*py + a[10]*pz + a[11];
        let vw = a[12]*px + a[13]*py + a[14]*pz + a[15];
        let cw = b[12]*vx + b[13]*vy + b[14]*vz + b[15]*vw;
        if !(cw > 1e-4) { return None; }
        let cx = b[0]*vx + b[1]*vy + b[2]*vz + b[3]*vw;
        let cy = b[4]*vx + b[5]*vy + b[6]*vz + b[7]*vw;
        Some((cx / cw, cy / cw))
    };
    let ok = |(x, y): (f32, f32)| x.is_finite() && y.is_finite() && y.abs() < 1.6 && x.abs() < 1.6;
    match S.proj_mode {                                     // 每条目重新读 S+0x34
        1 => row().filter(|v| ok(*v)),                      // 0x3804
        2 => col().filter(|v| ok(*v)),                      // 0x3768
        _ => {                                               // 0x38FC 自动判定
            if let Some(v) = row().filter(|v| ok(*v)) {
                S.proj_mode = 1; info!("[dmgtext] projection: row-vector");    // 0x3B08, render.rs:105
                return Some(v);
            }
            if let Some(v) = col().filter(|v| ok(*v)) {
                S.proj_mode = 2; info!("[dmgtext] projection: column-vector"); // 0x3B68, render.rs:109
                return Some(v);
            }
            None
        }
    }
}
```
浮点逐位一致性:原码每个和式是 `((p0 + p1) + p2) + p3`,只是前两项的乘积顺序不同(加法交换律对 IEEE 精确),上面的写法逐位一致;VFP `vmla/vmls` 不是融合乘加,**不要用 `mul_add`**。b[10](行模式)/b[8..11](列模式)不参与计算,也没有深度裁剪。屏幕 Y 向下:`sy = H*(0.5 − 0.5·ndc_y)`。

### 4.4 `draw_entry` @0xFC8

```rust
fn draw_entry(dl: &DrawList, fonts: &[ImFont; 2], e: &Entry, now: u32,
              base_size: f32, x: f32, y: f32, duration_ms: u32, name_override: Option<&str>) {
    let t = (now.wrapping_sub(e.ts) as f32) / (duration_ms as f32);       // 0xFE0–0x1014
    let mut size = base_size;
    if t < 0.08 { size = size * (1.0 + (0.08 - t) * 4.0); }              // 0x1018–0x1034 弹出 1.32→1
    let mut num_size = if e.local != 0 { size } else { size * 0.8 };    // 0x1000,0x1048–0x104C
    let crit = e.raw[0x54] == 2;                                          // 0x1040
    let crit_size = num_size * 1.15;                                      // 0x1058
    if crit { num_size = crit_size; }                                     // 0x1064
    let alpha = if t < 0.7 { 1.0 } else { (t + -0.7) / -0.3 + 1.0 };      // 0x105C–0x1084
    let rise = SETTINGS.rise;                                             // 0x10AC

    // 数字串 (0x1090–0x1364):十进制,无千分位,负数前缀 '-'(实际不可达)
    let mut buf = [0u8; 16];
    let len = itoa_i32(&mut buf, e.damage);
    let num_text = core::str::from_utf8(&buf[..len]).unwrap_or("?");      // 0x6B80 = from_utf8

    // 招式名 (0x1358–0x13E8)
    let mut name: Option<&str> = None;
    if e.kind == 0 {
        let use_cn = match S.name_mode { 1 => false, 2 => true,
                                         _ => S.console_lang == 1 || S.game_lang == 1 };
        name = move_name(e, use_cn);                                       // 0x550, 未命中 → None
    }
    if let Some(o) = name_override { name = Some(o); }                    // 0x13DC–0x13E8 (len=18)

    // 配色 (0x13EC–0x1454)
    let scheme: &[u8; 9] = if crit { &CRIT } else {
        let hz = e.hz * 100.0;
        if hz >= 44.5 && hz < 1000.0 { &WEAK } else { &NORMAL }          // NaN → NORMAL
    };
    let rgb = |o: usize| scheme[o] as u32 | (scheme[o+1] as u32) << 8 | (scheme[o+2] as u32) << 16;
    let (name_col, num_col, outline_col) = (rgb(0), rgb(3), rgb(6));

    // 测量 (0x1458–0x153C)
    let num_w = calc_text_size(fonts[0], num_size, num_text).x;
    let name_size = num_size * 0.72;
    let name_w = match name { Some(s) => calc_text_size(fonts[1], name_size, s).x, None => 0.0 };
    let gap = num_size * 0.28;
    let excl_size = num_size * 1.12;
    let excl_extra = if crit { calc_text_size(fonts[0], excl_size, "!").x + crit_size * 0.06 } else { 0.0 };

    // 布局 (0x14E4–0x1568)
    let y_top = (y - t * rise) - num_size * 0.5;                          // 线性上升 + 垂直居中
    let lead = gap + name_w;
    let total_w = (num_w + if name.is_some() { lead } else { 0.0 }) + excl_extra;
    let x_left = x - total_w * 0.5;                                       // 水平居中

    let mut x_num = x_left;
    if let Some(s) = name {                                               // 0x1570–0x15C0
        draw_text_outlined(dl, &fonts[1], s, name_size, x_left,
                           y_top + (num_size - name_size) * 0.78, alpha, name_col, outline_col);
        x_num = lead + x_left;
    }
    draw_text_outlined(dl, &fonts[0], num_text, num_size, x_num, y_top,
                       alpha, num_col, outline_col);                      // 0x1608
    if crit {                                                             // 0x1618–0x1660
        draw_text_outlined(dl, &fonts[0], "!", excl_size,
                           (num_w + crit_size * 0.06) + x_num,
                           y_top + (excl_size - crit_size) * -0.9,
                           alpha, 0x00B054FF, 0x00B054FF);
    }
}

fn calc_text_size(f: ImFont, size: f32, s: &str) -> ImVec2 {
    unsafe { ImFont_CalcTextSizeA(f.raw(), size, f32::MAX, 0.0,
                                  s.as_ptr().cast(), s.as_ptr().add(s.len()).cast(), null_mut()) }
}

/// 0x1090–0x1338:手写 itoa。n = |v|(i32 wrapping),逐位取 n%10 写入 digits[0..],
/// 直到商为 0(最多 10 位);v <= -1 时 buf[0]='-';再倒序拷入 buf。结果等同 `{}`(i32::MIN 除外)。
fn itoa_i32(buf: &mut [u8; 16], v: i32) -> usize { /* ... */ }
```
注:会心时 `crit_size == num_size`;`excl_size − crit_size = 0.12·num_size`,故 "!" 上移 0.108·num_size。名字/数字/"!" 依次绘制(后画者在上)。

### 4.5 `draw_text_outlined` @0x16BC(29 × `add_text_with_font`)

```rust
const RING: [(f32, f32); 12] = [
    (1.0, 0.0), (0.866, 0.5), (0.5, 0.866), (0.0, 1.0), (-0.5, 0.866), (-0.866, 0.5),
    (-1.0, 0.0), (-0.866, -0.5), (-0.5, -0.866), (0.0, -1.0), (0.5, -0.866), (0.866, -0.5),
];                                                    // 角度 0°,30°,…,330°,y 向下 = 屏幕坐标
const CROSS: [(f32, f32); 4] = [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)];

fn a8(a: f32) -> u32 { (a.clamp(0.0, 1.0) * 255.0) as u8 as u32 }   // NaN → 0

fn draw_text_outlined(dl: &DrawList, font: &ImFont, text: &str, size: f32,
                      x: f32, y: f32, alpha: f32, col: u32, outline: u32) {
    let orgb = outline & 0x00FF_FFFF;                                  // 0x171C:丢弃传入 alpha
    let r1 = (size * 0.09).max(2.0);                                   // 0x16E0–0x174C (NaN→2)
    let c1 = orgb | a8(alpha * 0.10) << 24;                            // 0x16E8–0x178C
    for (dx, dy) in RING { dl.add_text_with_font(font, size, ImVec2 { x: x + r1*dx, y: y + r1*dy }, c1, text); } // 0x179C–0x1964
    let r2 = r1 * 0.5;
    let c2 = orgb | a8(alpha * 0.16) << 24;                            // 0x1968–0x19C8
    for (dx, dy) in RING { dl.add_text_with_font(font, size, ImVec2 { x: x + r2*dx, y: y + r2*dy }, c2, text); } // 0x19D8–0x1BE4
    let c3 = orgb | a8(alpha * 0.55) << 24;                            // 0x1BE8–0x1C4C
    for (dx, dy) in CROSS { dl.add_text_with_font(font, size, ImVec2 { x: x + dx, y: y + dy }, c3, text); } // 0x1C5C–0x1CDC
    let c = (col & 0x00FF_FFFF) | a8(alpha) << 24;                      // 0x1CE0–0x1D2C
    dl.add_text_with_font(font, size, ImVec2 { x, y }, c, text);       // 0x1D3C
}
```
逐位说明:原码对 ±1.0 方向直接 `x ± r`,对 0.0 方向算 `y + r*0.0`,与上式逐位相同。

### 4.6 小工具函数

| 地址 | 身份 | 说明 |
|---|---|---|
| 0x4F40 | `imgui::get_io()` | `b igGetIO_Nil`;io+0x08/+0x0C DisplaySize,io+0x18 DeltaTime(与 forge-sys `ImGuiIO` 布局一致) |
| 0x4E50 | `DrawList::background()` | `b igGetBackgroundDrawList_Nil` |
| 0x492C | `ImFont::current()` | `b igGetFont` |
| 0x4E60 | `DrawList::add_text_with_font(&self, &ImFont, size, pos, col, &str)` | → `ImDrawList_AddText_FontPtr(dl, font, size, pos, col, p, p+len, 0.0, null)` |
| 0xC6C | `read_camera()` | §4.2 |
| 0x7510 | 内存清零 `(dst, n)`(compiler-builtins `__aeabi_memclr*` 类)| 仅 0x31B4 用于测试 Entry `zeroed()` |
| 0x7478 / 0x75D4 | memcpy `(dst, src, n)`(两份指令完全相同的 compiler-builtins 变体)| 0x75D4 仅用于 seqlock 拷相机槽 |
| 0x6B80 | `core::str::from_utf8` | 返回 (tag, ptr, len) |
| 0x550 | `move_name(&Entry, use_cn) -> Option<&str>` | 见 FINDINGS |
| 0x57F4 | `log` 宏后端 | Record 中 line:105/109/286/362,file `src/render.rs`,target `custom_damage_text::render` |
| 0x65D4 / 0x6E74 | slice 末端越界 / 下标越界 panic | 0x3C9C(n>64)、0x3CB4(n>63) |
| 0x3080 / 0x5934 / 0x6A30 | `<&str as Display>` / `<u32 as Display>` / `<u32 as LowerHex>` | 日志参数 fmt 函数 |

## 5. 其它行为

- **上限**:最多 64 条同屏(环大小);无去重、无堆叠偏移、无随机抖动——同一位置的多次命中会重叠(槽序靠后者画在上面)。测试数字先画,在所有队列条目之下。
- **时间**:时钟由 DeltaTime 驱动(FreeRender 不运行时冻结),u32 wrapping;寿命是实时读取的设置,调大 Duration 会让环里尚未覆盖的旧条目“复活”。
- **相机缺失**(两槽都 >500 ms 未更新或从未写):本帧条目全部计入 proj_fail,不画(测试数字仍画)。
- **投影约定锁定**:自动模式下首个通过 `w>1e-4 且 |ndc|<1.6` 的约定被永久写入 S+0x34;行向量先试。行向量失败(含在相机后方)时会试列向量,可能误锁为列向量 [推:潜在缺陷,原样复刻即可]。
- **无视口裁剪以外的剔除**:`|ndc|<1.6` 允许屏幕外 30% 余量;没有距离衰减、没有深度测试。
- 名字:仅 `kind==0` 才查表;查不到就只画数字(布局自动去掉 lead)。

## 6. 未决 / 推断项

1. Entry+0x54(原始命中对象字节)==2 的真实游戏语义(是否“会心”)是由配色/“!”推断的;其它取值无特殊处理。
2. Entry+0xD8 = 肉质分数:由 ×100 与 44.5 比较、测试值 0.3/0.6、日志名 `hz` 推断;来源是 hook2 原函数的第 6 参数输出(本范围外)。
3. CameraSlot.a/b 为 view/projection 是按用法推断(b[10] 不用、对 b 的结果做透视除)。viewport 四元组的 x/y/w/h 次序按日志 `viewport {}x{}` 取 [2],[3] 推断。
4. `kind`(Entry+0xDC)取值 0/3/obj[0x6E] 的游戏含义未知;渲染只区分是否为 0。
5. `itoa` 源码形式(手写)未知,i32::MIN 的输出与 `{}` 不同(不可达:生产者 `&0x7FFF`,渲染过滤 `<1`)。
6. 0x7478 与 0x75D4 是哪一个 compiler-builtins 符号无法区分(指令相同),语义均为 memcpy。
7. `name_override` 的长度 18 是 LLVM 常量传播结果,源码大概率是 `Option<&str>`。
8. settings+0x00 初值为 1:首个 FreeRender 之前 hook3 的诊断日志处于开启状态(原样复刻需保留)。
