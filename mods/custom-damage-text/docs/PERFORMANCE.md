# 绘制成本模型

本文解释 `plugin/src/popup.rs` 与 `plugin/src/style.rs` 的绘制路径为什么长成现在这样，以及改绘制代码前怎么量成本。
结论来自代码与 ImGui 1.92 的字体机制；本文**没有** Switch 实机耗时数据。

## 1. 成本从哪里来

Forge 加载器里的 ImGui 是 1.92（动态字体，`stb_truetype` 光栅化）：

- 字体文件必须是 TrueType (`glyf`) 轮廓（`stb_truetype` 不支持 CID-keyed CFF）；`scripts/dmgtext_font.py`
  会在裁字时自动把 CFF/OTF 转为 `glyf`。
- 字形按**整数字号**分别光栅化并缓存，字号取整规则是 `(int)(size + 0.5)`。
  同一个字换一个字号，就要再光栅化一次；首次画一个汉字的成本远高于缓存命中。
- 字形 atlas 写满后，ImGui 会丢掉暂时没用到的字号并**整张重建**。
- 每次 `AddText` 都要生成顶点；描边是多次 `AddText` 叠出来的，成本按次数线性增长。

所以总成本主要由三件事决定：**出现过多少个不同的整数字号**（尤其是 CJK 汉字字号）、
**每帧调用多少次 `CalcTextSizeA`**，以及**每段文字调用几次 `AddText`**。

## 2. `popup.rs` / `style.rs` 的约束

| 规则 | 代码 | 原因 |
| --- | --- | --- |
| 一条飘字的字号一生不变 | `popup::frame`：`number_px = whole(BASE_PX × size × ui × 他人 0.78 × 档位倍率)`；**`name_px` 不乘档位倍率**，固定为本机 / 他人两档 | 汉字最贵：招式名在固定设置和分辨率下最多仅 **2 个整数字号**，避免会心/弱点翻倍烘焙 CJK 图集 |
| 动画只动位置和透明度 | 50 ms 二次缓出淡入、三次缓出上升（默认 36 px）、220 ms 后新锐旧透衰减至 0.62 余韵层、末尾 28% 二次平滑淡出 | 不为动画产生新字号，且透出背后刀光特效 |
| 单飘字测量宽度缓存 | `Popup.metrics` 按布局签名缓存 `number_w` / `name_w` / `badge_w` / `split_w` | 正常生命周期内仅首帧调 `CalcTextSizeA`，后续帧 0 次测量；紧凑物属 `(12+3)` 与伴生/累加角标纯 ASCII 走数字字体，零额外 CJK 图集开销 |
| 坐标、描边偏移取整 | `style::whole` 对坐标与 `reach = whole(px / 18)` 取整 | ImGui 截断坐标，不取整时描边厚度随小数部分抖动 |
| 分层描边次数随档位固定 | `Pen::text`：None 1 次、Shadow 1 次右下微阴影 = 2 次（默认）、Thin 4 次对角 = 5 次、Thick 再加 4 次轴向 = 9 次；招式名与物属后缀在 Thin/Thick 下自动轻一档 | 默认微阴影仅 2 次 `AddText`，兼顾强光特效可读性与低顶点开销 |
| 相机矩阵按序号缓存 + 首次锁锚 | `camera::load` 对比顺序锁 `seq` 复用上次乘好的 `view · proj`；实战飘字首次有效投影后锁定归一化屏幕坐标 | 省去重复矩阵乘法与逐帧重投影，消除突进/转镜头视差互撞 |
| 投影不到屏幕的不画 | `camera.project` 返回 `None` 或相机过期时跳过；在画面内时对边缘做安全夹取 | 不为看不见的飘字测量、绘制，也不把可见字裁出边缘 |
| 字体加载后先空 3 帧 | `WARMUP_FRAMES` | 等 atlas 重建完成 |
| 同时最多 64 条 | `CAPACITY`，满了新的顶掉最旧的 | 多段攻击、多人时成本有上限 |
| 独立折名缓存 + 高频聚合 | `popup::frame` + `pick_slot`：独立 16 槽折名缓存（不因退让级联失效，单步 320 px 轨迹链式跟随）；支持逐跳紧凑 / 伴生整合 / 同部位累加三种高频模式；避中心安全区扇形排布、局部超 6 条按视觉优先级批量 180 ms 快速退让并自适应压缩高频普通击停留时长 | 大幅降低高频连击下的 `AddText` 与遮挡面积，保持中心清晰与 O(1) 后续帧开销 |

因此在固定设置和分辨率下，汉字招式名最多只有 **2 个整数字号**（本机 / 他人），数字最多 10 个字号（仅 `0-9!`
共 11 个字符，图集占用极小）。`dmgtext_bench.py` 在 4 人、每秒 6 次中文招式命中的场景下测得（`--outline 1`）：
游戏线程每次命中 454 ARM 指令、绘制端每帧约 11.2k ARM 指令、平均每帧仅 11.6 次 `AddText` 与 44.1 个字形面片；高频同招式连击下折叠重复招式名进一步降低 `AddText` 与字形面片开销。

## 3. 怎么量

`scripts/dmgtext_bench.py` 用 Unicorn 跑插件 NRO（`dmgtext_emu.py`），记录每次 `CalcTextSizeA` /
`AddText`，并可选将调用回放到 Forge `subsdk9` 里真实的 ImGui 上：

```powershell
# 在 mods/custom-damage-text 下; 需要解包数据(攻击记录)
python scripts/dmgtext_bench.py --nro plugin\custom_damage_text.nro --hits-per-s 6 --players 4
python scripts/dmgtext_bench.py --loader <forge>\exefs\subsdk9 --outline 2
```

读数是 **ARM 指令数**，不是 Switch 上的时间；只用来比较两个版本或两种设置的相对成本。

## 4. 改绘制代码前

1. 新增字号、动画或描边方式前，先用 `dmgtext_bench.py` 量改动前后的读数并写进提交说明。
2. 不要让字号随时间连续变化，也不要让 CJK 招式名字号随命中档位分裂。
3. 不要增加每段文字的 `AddText` 次数；需要更粗的描边时调偏移距离，不要加方向。
4. 改完跑 `python -m unittest discover -s tests -p "test_*.py" -v`；
   `tests/test_dmgtext_plugin.py` 的 `FontSizes` 检查字号集合、宽度缓存与整像素描边。
