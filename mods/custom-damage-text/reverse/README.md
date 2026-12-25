# reverse — 逆向证据

本目录是 `original/damage_text_original.nro`（65536 B，SHA-256 `f4c9d57e…aea4`）和
MHGU main 1.4.0 的静态分析产物。地址约定：`plugin+X` = 插件相对 = 文件偏移，
`main+X` = 游戏 main 模块相对。

> `original/` 中的原版 NRO 和本目录的反汇编/字符串是游戏派生资源，不属于 MIT 许可；
> 再分发前请确认版权。见 [`../THIRD-PARTY-NOTICES.md`](../THIRD-PARTY-NOTICES.md)。

> 文件名已随插件改名；`.asm` / `strings_*.tsv` 里的字符串与注释是原始二进制的逐字节
> 证据，保持原样，不随产品名替换。

| 文件 | 内容 |
| --- | --- |
| `metadata.json` | NRO 段、MOD0、动态段、符号/重定位数量、Build ID |
| `plugin_arm.asm` | 插件全量线性反汇编（含字面量/字符串注释） |
| `symbols.tsv` / `relocations.tsv` | 导出/导入符号与重定位 |
| `strings_ascii.tsv` / `strings_utf8.tsv` | 带偏移的字符串索引 |
| `game_hooks/hook1..5_*.asm` | 五个被 hook 的游戏函数反汇编 |
| `attack_*.asm` | 攻击对象初始化/驱动/命中生成路径 |
| `pl_*.asm` / `em_hit_spawn_call_140.asm` | 玩家动作/命中表加载与调用点 |
| `ls_hitdata_dump.txt` | 太刀 HDP 记录字段转储 |
| `mv_index/MHXX_*_MVs.txt` | 社区动作值索引（对照用） |
| `_dmgtext-name.orig-subset.ttf` / `_name_font_cmap.json` | 早期名字字体子集与 cmap |
| `deps/` | `mhgu-forge` 1.4.1 / macros / rt / sys 的 crates.io 源码副本 |
| `verify_moves_hash.py` | 用 Unicorn 模拟插件 `0x550`，验证键 = FNV-1a 64 |

`verify_moves_hash.py` 需要 `unicorn`（见根目录 `requirements.txt`），并读取
`../original/damage_text_original.nro`。

逐指令解释见 [`../docs/ARCHITECTURE.md`](../docs/ARCHITECTURE.md) 与分册
`HIT_PATH.md` / `RENDER.md` / `INIT.md`。
