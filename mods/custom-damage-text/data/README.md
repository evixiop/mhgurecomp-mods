# data — 招式与命中数据

这里的表大多由解包数据和社区 HDP 模板生成；**只有 `move_names.tsv` 需要人工维护**，
其它都是生成物或生成时的输入。业务说明见 [`../docs/ACTIONS.md`](../docs/ACTIONS.md)。

| 文件 | 内容 |
| --- | --- |
| `move_names.tsv` | **单表来源**：`key / source(signature/plain) / en / zh`；日常改显示文本只改这里。同名多行是不同 FNV 键（武器/风格/等级/多段），不是重复数据 |
| `action_catalog.tsv` | 1026 条玩家攻击记录，按武器 → 普通招式 → 风格招式 → 狩技排序；`category` 为 `normal/style/art`，`style` 为 `aerial/adept/valor/alchemy/striker` |
| `action_collisions.tsv` | 按键分组的冲突报告；`python scripts/dmgtext_audit.py` 的输出 |
| `action_names_official.json` | 官方英文/简中术语映射（来自武器操作说明与狩技） |
| `font_extra.txt` | 额外显示字符：给运行时 TSV 的自定义名字补字，重建字体时并入子集 |
| `action_labels_override.json` | 按 `weXX:下标` 修正单条记录的模板标注 |
| `moves_table.tsv` | 原版 NRO `.data 0xD0D0` 的 362 条招式表（偏移、键、中英文） |
| `weapon_names.json` | 武器 id → 中英文名、操作说明前缀、识别置信度（含未使用的 `we05` 与无判定框表的轻弩 `we06`） |
| `weapon_controls_dump.txt` | 从游戏文本导出的武器操作说明（官方术语来源） |
| `_official_names.json` | 官方术语的中间池（生成 `action_names_official.json` 用） |
| `templates/hdp_weXX.bt` | 社区 010 Editor 模板，标注每条 HDP 记录的招式名 |

重新生成：

```powershell
$env:MHGU_EXTRACTED = "D:\...\extracted\mhgu_1.4.0"
python scripts/dmgtext_actions.py table               # 重建 data/move_names.tsv
python scripts/dmgtext_actions.py rust                # -> plugin/src/moves.rs
python scripts/dmgtext_actions.py hunter-arts         # 打印游戏的狩技表（只读）
python scripts/dmgtext_actions.py apply-arts         # 把 move_names 的狩技行改成官方基名
python scripts/dmgtext_actions.py catalog --weapons   # -> data/action_catalog.tsv
python scripts/dmgtext_actions.py quality
```

狩技名直接从游戏的 `hunterArtsData` 表和中英文 GMD 读取，不再提交副本；`apply-arts` 把
`move_names.tsv` 里狩技行的 `zh` 改成官方基名，`catalog` 用同一份数据把狩技记录归到 `art` 段。
`table` 从游戏数据重建时**保留 `move_names.tsv` 里已有的非空 `en` / `zh`**，只补新键和空单元格，
手工修改不会被覆盖。

日常只改显示文本时，只编辑 `move_names.tsv` 的 `en` / `zh`，再运行
`python scripts/dmgtext_moves.py`。`action_catalog.tsv`、`action_collisions.tsv` 和
`plugin/src/moves.rs` 是生成物，不要手改。名字来源见 `docs/ACTIONS.md` §3。
