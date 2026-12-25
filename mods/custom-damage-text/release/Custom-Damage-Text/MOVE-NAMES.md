# 招式名与 Key 速查表 / Move Names & Key Reference

本表由 `scripts/dmgtext_moves.py` 根据 `data/move_names.tsv` 与 `data/exact_moves.tsv` 自动生成，共收录 **1387** 条精确上下文映射与 **909** 个 FNV 回退键（覆盖全部 14 种武器、猎猫、远程弹药、炮击、弓箭、瓶爆、猎虫、道具与攻城兵器），方便编写个人自定义改名文件 `romfs/nativeNX/dmgtext/user_names.tsv`。

## 使用方法

1. 直接编辑 `romfs/nativeNX/dmgtext/user_names.tsv`（默认全为注释行、生效 0 条；更新模组时请注意先备份个人改动）。
2. **大多数招式（推荐）**：直接复制下表的「当前中文」或「当前英文」，在 `user_names.tsv` 中写一行 `@原名 = 新名字`（自动替换该招式的全部精确上下文与回退键）。
   - 例如：`@斧：超解 = 超解`、`@樱花气刃斩 = 樱花斩`、`@LV1贯穿弹 = 贯1`、`@Super Amped Element Discharge = SAED | 超解`。
3. **标有 `⚠ 跨武器重名` 的招式**：用 `@原名` 会同时改掉所有武器上的同名招式；如果只想改**某一把武器或某一条具体判定**，可以使用最后一列的 16 位 `key`（`KEY = 新名字`）或 8 位精确上下文 ID（`ctx:CTX_ID = 新名字`）。
4. 保存后在游戏内打开 Forge 菜单 → **Custom Damage Text** → 点击 **加载自定义名称表（Load custom names）** 即可实时生效，无需重启游戏；点击 **加载默认名称表（Load default names）** 可随时切回默认名称表。
5. **查未知/定制招式**：勾选 Forge 菜单里的「诊断日志（Diagnostic log）」或「调试显示（Debug HUD）」，打出该招式后查看 `key=...` 与 `ctx=...`，即可在 `user_names.tsv` 中精准覆写。

## 武器目录

[大剑](#we00) · [片手剑](#we01) · [双剑](#we11) · [太刀](#we07) · [大锤](#we02) · [狩猎笛](#we12) · [长枪](#we03) · [铳枪](#we09) · [斩击斧](#we08) · [盾斧](#we14) · [操虫棍](#we13) · [轻/重弩](#we04) · [弓](#we10) · [猎猫](#we15) · [通用 / 道具 / 攻城](#com)

<a id="we00"></a>
## 大剑（Great Sword）

共 52 项招式 / 55 个 FNV 键。

| 类型 | 当前中文 | 当前英文 | 键数 | 说明 / 精确覆写用 Key |
| --- | --- | --- | ---: | --- |
| 特色 | 拖刀斩 | Ground Slash | 4 | `35FFADF8D1973219` `6D2D78D8DD717B56` 等 4 个（推荐 `@` 批量改） |
| 特色 | 兽魂附身【雄狮】 | Lion's Maw | 3 | `179BC522B7FD8FB2` `40E24CBA6EDDF46E` `B59F73622D2102F4` |
| 特色 | 震怒龙怨斩 | Brimstone Slash | 4 | `0A0AB821F3643D67` `887D2E024F5199FE` 等 4 个（推荐 `@` 批量改） |
| 特色 | 碎月斩 | Moonbreaker | 5 | `06220BDF2EA86B16` `340B9AE37D23B468` 等 5 个（推荐 `@` 批量改） |
| 特色 | 拖刀斩（0） | Adept Upswing Charge | 1 | `9B23041AA2115CAA` |
| 特色 | 跳跃蓄力斩（0） | Jumping Charged Slash | 1 | `7D2A4A0961EF0210` |
| 特色 | 跳跃蓄力斩（1） | Jumping Charged Slash | 1 | `89D8C54D8FF12E41` |
| 特色 | 跳跃蓄力斩（2） | Jumping Charged Slash | 1 | `D67A6EC39475C701` |
| 特色 | 跳跃蓄力斩（3） | Jumping Charged Slash | 1 | `6ADD63E641B7358E` |
| 特色 | 蓄力斩（0） | Valor Sheathe Charge | 1 | `B4D9D3868E235E04` |
| 特色 | 蓄力斩（1） | Valor Sheathe Charge | 1 | `0AD69E0E88778A64` |
| 特色 | 蓄力斩（2） | Valor Sheathe Charge | 1 | `0745DFBEAC14067B` |
| 特色 | 蓄力斩（3） | Valor Sheathe Charge | 1 | `1C724A0F8719873B` |
| 特色 | 蓄力斩 | Charged Slash | 2 | ⚠ 跨武器重名；`23E9C51779F51E8A` `B07C1722F0B48127` |
| 特色 | 强蓄力移动斩（2） | Valor Charge Dash | 1 | `042CB89A122C1C79` |
| 特色 | 强蓄力移动斩（3） | Valor Charge Dash | 1 | `138B9DC86CB563E5` |
| 特色 | 拖刀斩（1） | Adept Upswing Charge | 1 | `A21AD3D69BA9DBBF` |
| 特色 | 拖刀斩（2） | Adept Upswing Charge | 1 | `8CC0DE91700F4734` |
| 特色 | 拖刀斩（3） | Adept Upswing Charge | 1 | `307FA74D948F48DD` |
| 特色 | 勇气高速强蓄（2） | Valor Draw Charge | 1 | `2CE015E0A75A17C7` |
| 特色 | 勇气高速强蓄（3） | Valor Draw Charge | 1 | `98864731F3A7FA1A` |
| 特色 | 盾锯 | Ripper Shield | 1 | ⚠ 跨武器重名；`33CE6BA1E2A9F6FB` |
| 特色 | 蓄力斩（1） | Charged Slash I | 1 | `3A13ED6A5AC5C3B2` |
| 特色 | 蓄力斩（2） | Charged Slash II | 1 | `4EF9B8EEE63EA573` |
| 特色 | 蓄力斩（3） | Charged Slash III | 1 | `94634626CBFE2EC7` |
| 特色 | 强蓄力（1） | Strong Charged Slash I | 1 | `AC0BC8F98640510B` |
| 特色 | 强蓄力（2） | Strong Charged Slash II | 1 | `3447A5E5A76838E4` |
| 特色 | 强蓄力（3） | Strong Charged Slash III | 1 | `77C06B06EC370F52` |
| 特色 | 强横扫（0） | Strong Wide Slash | 1 | `F3701D752E414A83` |
| 特色 | 强横扫（2） | Strong Wide Slash | 1 | `EAB6BF85056A4252` |
| 特色 | 强横扫（3） | Strong Wide Slash | 1 | `701180B10F40CABA` |
| 精确 | 拖刀斩 | Ground Slash I | 0 | 精确上下文 `we00:1:21`（用 `@` 改名） |
| 精确 | 拖刀斩 | Ground Slash II | 0 | 精确上下文 `we00:1:22`（用 `@` 改名） |
| 精确 | 拖刀斩 | Ground Slash III | 0 | 精确上下文 `we00:1:23`（用 `@` 改名） |
| 精确 | 强横扫（1） | Strong Wide Slash Lv1 | 0 | 精确上下文 `we00:1:16`（用 `@` 改名） |
| 精确 | 强蓄力移动斩（0） | Valor Charge Dash Lv0 | 0 | 精确上下文 `we00:1:50`（用 `@` 改名） |
| 精确 | 强蓄力移动斩（1） | Valor Charge Dash Lv1 | 0 | 精确上下文 `we00:1:51`（用 `@` 改名） |
| 精确 | 勇气高速强蓄（0） | Valor Draw Charge Lv0 | 0 | 精确上下文 `we00:1:57`（用 `@` 改名） |
| 精确 | 勇气高速强蓄（1） | Valor Draw Charge Lv1 | 0 | 精确上下文 `we00:1:58`（用 `@` 改名） |
| 普通 | 跳斩 | Aerial Draw Slash | 1 | `93C9A567A3D2D903` |
| 普通 | 强横扫（0） | Alchemy Side Slash | 1 | `6BA0AEF001CE7623` |
| 普通 | 横扫 | Valor Sheath Side Swing | 1 | ⚠ 跨武器重名；`E5F8DDD428A5F894` |
| 普通 | 纵斩 | Overhead Slash | 1 | ⚠ 跨武器重名；`AAD8D5F0A86887E3` |
| 普通 | 挑斩 | Rising Slash | 1 | ⚠ 跨武器重名；`82B9F5451D9C69A7` |
| 普通 | 横扫 | Side Slash | 1 | ⚠ 跨武器重名；`6103402EB96A3F33` |
| 普通 | 空中纵斩 | Jumping Slash | 1 | ⚠ 跨武器重名；`AD5A31940654CD30` |
| 普通 | 踢 | Kick | 1 | ⚠ 跨武器重名；`E9A849BCB3E57037` |
| 普通 | 横拍 | Side Blow | 1 | `D3B52CE17F975FA8` |
| 普通 | 强蓄力（0） | Strong Charged Slash | 1 | `DEE936ACE32C1DBF` |
| 普通 | 横扫（侧翻滚后） | Roll Side Slash | 1 | `CA329A5B45F27382` |
| 精确 | 蓄力斩（0） | Charged Slash Lv0 | 0 | 精确上下文 `we00:1:1`（用 `@` 改名） |
| 精确 | 强蓄力（0） | Strong Charged Slash Lv0 | 0 | 精确上下文 `we00:1:10`（用 `@` 改名） |

<a id="we01"></a>
## 片手剑（Sword & Shield）

共 29 项招式 / 52 个 FNV 键。

| 类型 | 当前中文 | 当前英文 | 键数 | 说明 / 精确覆写用 Key |
| --- | --- | --- | ---: | --- |
| 特色 | 升龙击 | Shoryugeki | 4 | `6BB11D605CBF8AD0` `8BB13D57E55ABD57` 等 4 个（推荐 `@` 批量改） |
| 特色 | 剑舞 | Sword Dance | 8 | `22ADAB5D428E1674` `3A84A201D6CB6FBE` 等 8 个（推荐 `@` 批量改） |
| 特色 | 回旋斩 | Round Force | 5 | `028434C64C9F6E69` `6141DEC266CC2A36` 等 5 个（推荐 `@` 批量改） |
| 特色 | 混沌刃药 | Chaos Oil | 3 | `23F6CD6FD8D330E1` `CEFB81B82A5B569B` `ED59A43EADEF5135` |
| 特色 | 跳跃突进二连斩 | Jumping Slashes | 2 | `B5C15FFAC62EB08C` `EB62995A879FB956` |
| 特色 | 身躲斩 | Backstep Counter | 1 | `C702CB252FA71151` |
| 特色 | 跳跃连击（强） | Valor Sheathe Rush | 3 | `5AF269009F7F71B8` `C8008A0BCF36293A` `D2BBAC38B58EDD42` |
| 特色 | 回旋斩 | Valor Sheathe Roundslash | 1 | `87806D1FC0E6AE60` |
| 特色 | 真回旋斩 | Valor Double Roundslash | 2 | `C17C951D990F163F` `D79E51F1A4775A84` |
| 特色 | 蓄力斩 | Charged Slash | 2 | ⚠ 跨武器重名；`DE556B7EFDBDD102` `FA24559801FB4C45` |
| 普通 | 空战捞斩 | Aerial Rising Slash | 1 | `C339E00AFDB9A16C` |
| 普通 | 跳跃上方二连斩 | Adept Lunging Slashes | 2 | `1D4ECF316BB6553A` `2258E39021630D17` |
| 普通 | 后跳连击 | Valor Backflip Slash | 1 | `9B5A8F42F9C7F521` |
| 普通 | 后跳连击 | Valor Backflip Followup | 1 | `0B418B2042B2837E` |
| 普通 | 跳跃连击（弱） | Valor Rushing Slashes | 3 | `AEBCECA4DE8B34BA` `BE59D6DE19F9A324` `C2B58DD883C6923C` |
| 普通 | 下斩 | Chop | 1 | `3D37F3BB0B6CAB9B` |
| 普通 | 横斩 | Lateral Slash | 1 | `F2BEBFABE91B2C14` |
| 普通 | 剑盾连击 | Sword/Shield Combo | 2 | `1FCC400F25459ECB` `7AC2EB0012DC8F8C` |
| 普通 | 突进斩 | Draw Slash | 1 | ⚠ 跨武器重名；`C808C1838C651C6E` |
| 普通 | 水平斩 | Strong Side Slash | 1 | `428E765D4D7A5078` |
| 普通 | 捞斩 | Draw Chop | 1 | ⚠ 跨武器重名；`F64DC661A0F75D39` |
| 普通 | 跳跃斩 | Jumping Slash | 1 | ⚠ 跨武器重名；`0D95BBE2BC66DF13` |
| 普通 | 盾击 | Shield Bash | 1 | `E941E5B533D603B7` |
| 普通 | 反打 | Shield Thrust | 1 | ⚠ 跨武器重名；`26047F8C9074515E` |
| 普通 | 回斩 | Strong Up Slash | 1 | `70E0CB9CD72F9A95` |
| 普通 | 回旋斩 | Roundslash | 1 | ⚠ 跨武器重名；`67B64AC6E43ECBFE` |
| 普通 | 跳跃突进斩（高向低） | Jumping Double Forward Slash | 1 | `A2277B3552DEDD0B` |
| 精确 | 上捞斩 | Another Chop | 0 | ⚠ 跨武器重名；精确上下文 `we01:1:11`（用 `@` 改名） |
| 精确 | 跳跃突进斩（低向高） | Jumping Rising Slash | 0 | 精确上下文 `we01:1:14`（用 `@` 改名） |

<a id="we11"></a>
## 双剑（Dual Blades）

共 35 项招式 / 72 个 FNV 键。

| 类型 | 当前中文 | 当前英文 | 键数 | 说明 / 精确覆写用 Key |
| --- | --- | --- | ---: | --- |
| 特色 | 血风陀螺 | Blood Wind | 2 | `9CD224DC0C284F1A` `BAAFE2FD6A25B70F` |
| 特色 | 翔天破空断 | Aerial Slam | 6 | `0C3FD2A18E7EB358` `269C850F5BC7C58F` 等 6 个（推荐 `@` 批量改） |
| 特色 | 螺旋斩 | Spiral Slice | 5 | `1CD0C117AFFF92E9` `89CC90F35C725829` 等 5 个（推荐 `@` 批量改） |
| 特色+普通 | 鬼人突进连斩 | Demon Flurry Rush | 6 | `37162A1CEB7EEA04` `4276793EE6223CFA` 等 6 个（推荐 `@` 批量改） |
| 特色 | 鬼人连斩 | Hurricane Dance | 8 | `23986191EAB23B54` `2561D855CBE2FA4E` 等 8 个（推荐 `@` 批量改） |
| 特色 | 真鬼人乱舞 | Valor Demon Dance | 1 | `C84D14B8D97C3E9F` |
| 特色 | 磨刀斩 | Valor Counter | 2 | ⚠ 跨武器重名；`33722495AE85827D` `BCD14BADC675EB78` |
| 特色 | 乱舞 | Demon Dance | 3 | `1BC457F675A48C3F` `88CDB5A69BF8A537` `99C1BB8C3BC7D7E5` |
| 特色 | 六段斩 | Demon Six-Way Slash | 5 | `181F9E30347C9FD0` `30689BAA341B58D4` 等 5 个（推荐 `@` 批量改） |
| 特色 | 空中回旋乱舞 | Aerial Spinning Slash | 2 | ⚠ 跨武器重名；`22F1E592A3F26C67` `A31C72DBE60FB8DA` |
| 普通 | 鬼人回天连斩 | Aerial Rising Slashes | 2 | `61866A9AAD2EF485` `9AD38D7B1B994000` |
| 普通 | 鬼人回避 | Adept Dodge Slashes | 3 | `2A0A2EB105D13971` `BB8BA324AD487661` `DFA7199896D9FEA6` |
| 普通 | 突进斩 | Valor Sheath Lunging Slashes | 2 | ⚠ 跨武器重名；`21F9EB8F52C65F89` `DB8246A45004ABF3` |
| 普通 | 二段斩 | Double Slash I | 1 | ⚠ 跨武器重名；`2819A6F7FFD089AA` |
| 普通 | 二段回斩 | Double Slash | 1 | ⚠ 跨武器重名；`EF23EB3BF43A8E90` |
| 普通 | 右二连斩 | Circle Slash | 2 | `D3D61919B8A6A3DC` `FFB000A717E86A3B` |
| 普通 | 上捞斩 | Up Slash | 1 | ⚠ 跨武器重名；`DC23B7CBA74BE1BA` |
| 普通 | 二段斩 | Double Slash | 1 | ⚠ 跨武器重名；`9CC1C342F37E2954` |
| 普通 | 突进斩 | Draw Attack | 1 | ⚠ 跨武器重名；`5AE729B168FA28B3` |
| 普通 | 右回旋斩 | Right Demon Spinning Slashes | 2 | `4D07FAB3D4FFD680` `E3E1A56F4043AC24` |
| 普通 | 左回旋斩 | Left Demon Spinning Slashes | 2 | `72117C6493A68E76` `73D234ABDD57D160` |
| 普通 | 左二连斩 | Left Dual Side Slashes | 2 | `01F4C59D2A449771` `5335AD9F8E7C3A36` |
| 普通 | 左/右二回旋斩 | Demon Double Roundslash | 3 | `634A3FD6DCF40254` `A6D43E39B6DF5AFA` `BD4F7860DD0D8430` |
| 普通 | 左/右回旋斩 | Arch Spinning Slashes | 2 | `C646BCB77DEB8918` `D5A49EEC5F3BF872` |
| 普通 | 左回旋斩 | Left Arch Spinning Slashes | 1 | `2D7BAC48F101864A` |
| 普通 | 左/右二回旋斩 | Arch Double Roundslash | 2 | `35A8835A3A8ACAEE` `6C3B04B58ED1BE04` |
| 普通 | 跳跃终结连斩 | Jumping Finishing Slashes | 3 | `B6045E420783894C` `C900D88613DCE283` `EE9B04BEA8EE2AE4` |
| 普通 | 跳跃二段斩 | Jumping Double Slash | 1 | `5247759F5B2AC0AB` |
| 精确 | 二段回斩 | Double Slash II | 0 | 精确上下文 `we11:1:2` `we11:1:3`（用 `@` 改名） |
| 精确 | 左二回旋斩 | Left Arch Double Roundslash | 0 | 精确上下文 `we11:1:55` `we11:1:57` 等 3 项（用 `@` 改名） |
| 精确 | 左二回旋斩 | Left Demon Double Roundslash | 0 | 精确上下文 `we11:1:40` `we11:1:41` 等 3 项（用 `@` 改名） |
| 精确 | 右二回旋斩 | Right Arch Double Roundslash | 0 | 精确上下文 `we11:1:53` `we11:1:54` 等 3 项（用 `@` 改名） |
| 精确 | 右回旋斩 | Right Arch Spinning Slashes | 0 | 精确上下文 `we11:1:47` `we11:1:48` 等 3 项（用 `@` 改名） |
| 精确 | 右二回旋斩 | Right Demon Double Roundslash | 0 | 精确上下文 `we11:1:37` `we11:1:38` 等 3 项（用 `@` 改名） |
| 精确 | 右二连斩 | Right Dual Side Slashes | 0 | 精确上下文 `we11:1:27` `we11:1:28`（用 `@` 改名） |

<a id="we07"></a>
## 太刀（Long Sword）

共 44 项招式 / 66 个 FNV 键。

| 类型 | 当前中文 | 当前英文 | 键数 | 说明 / 精确覆写用 Key |
| --- | --- | --- | ---: | --- |
| 特色 | 樱花气刃斩 | Sakura Slash | 7 | `0D9F80A395E3A22F` `27238E5835281BE9` 等 7 个（推荐 `@` 批量改） |
| 特色 | 练气解放圆月斩 | Unhinged Spirit | 3 | `17DE3497C36DFCA2` `20AC1F4ADD9A38BC` `BB71BB3BDC6CF688` |
| 特色 | 镜花构 | Critical Juncture | 3 | `9F8ED28257652A0F` `AEA9702651BEE354` `B5BE1AEE08686FBD` |
| 特色 | 跳跃气刃三连斩 | Aerial Spirit Blade | 3 | `B8D745D90A0A1CFC` `C624B132C4A0698D` `FDF0DAACD6C531BF` |
| 特色 | 一文字（武） | Adept Slash | 1 | `9DC9551252F75439` |
| 特色 | 气刃无双斩 | Spirit Reckoning | 2 | `761CB9E42C99169F` `EB5710608F7DAE44` |
| 特色 | 一文字（勇） | Valor Sheathe Slash | 1 | `7FE0002390D51F4E` |
| 特色 | 刚气刃斩3 | Spirit Reckoning | 2 | `38D64178E63520C7` `9998AB4EA62FDC96` |
| 特色 | 后袈裟斩 | Valor Sheathe Slash | 1 | `6CDBD21F161DF7E1` |
| 特色 | 气刃斩2 | Spirit Blade II | 2 | `590CFC656F557D8C` `DFBC8D0D4017EE0A` |
| 特色 | 气刃斩3 | Spirit Blade III | 6 | `4330F15A2FD35875` `55741BBDCD20DF87` 等 6 个（推荐 `@` 批量改） |
| 特色 | 气刃大回旋 | Spirit Roundslash | 3 | `33E1DE2C3A1E366F` `BCF0E61B96A35925` `EC9FF557F1CD4D89` |
| 特色 | 刚气刃斩1 | Valor Counter | 1 | ⚠ 跨武器重名；`B9C1A6167D84F3DD` |
| 特色 | 刚气刃斩1 | Valor Spirit Blade I | 1 | `7749E9CFAAA3BC90` |
| 特色 | 刚气刃斩2 | Valor Spirit Blade II | 1 | `6B3AA1085A79CCC2` |
| 特色 | 逆袈裟斩 | Spirit Rushing Slash | 2 | `1A4736E40514631E` `C4C479D577FC090E` |
| 特色 | 逆袈裟斩（无气） | Valor Sheathe Slash | 1 | `687E4F232728005F` |
| 特色 | 气刃斩1 | Spirit Blade I | 1 | `8644B564104BEFC8` |
| 特色 | 跳跃气刃斩 | Jumping Spirit Blade | 1 | `89A34525C65D15D7` |
| 特色 | 跳跃气刃二连斩 | Jumping Spirit Blade | 2 | `965C8CEEB1791187` `EF71A1A3D1BA36E9` |
| 精确 | 樱花气刃斩 | Sakura Slash I | 0 | 精确上下文 `we07:1:37`（用 `@` 改名） |
| 精确 | 樱花气刃斩 | Sakura Slash II | 0 | 精确上下文 `we07:1:34` `we07:1:38`（用 `@` 改名） |
| 精确 | 樱花气刃斩 | Sakura Slash III | 0 | 精确上下文 `we07:1:35` `we07:1:39`（用 `@` 改名） |
| 普通 | 跳跃二连斩 | Aerial Slashes | 2 | `2027332D1F6C45ED` `CF7322118E549079` |
| 普通 | 跳跃气刃三连（无气） | Aerial Spiritless Slash | 3 | `1B8639DE8608F5D9` `466F86D5EAC57AFA` `D4E7524AA414124B` |
| 普通 | 踏步纵斩 | Step Slash | 2 | `33B32B02759A5226` `E6EA48F3CBF83652` |
| 普通 | 突刺 | Thrust | 1 | ⚠ 跨武器重名；`03415AEF87CF942B` |
| 普通 | 纵斩 | Overhead Slash | 1 | ⚠ 跨武器重名；`E3DD8B5576AFF732` |
| 普通 | 挑斩 | Rising Slash | 2 | ⚠ 跨武器重名；`56023B2F39C3EA5B` `F44ECD7750DB9A4D` |
| 普通 | 挑斩 | Spirit Rising Slash | 2 | ⚠ 跨武器重名；`2FA433651AD82902` `D9CEF88351D3D79F` |
| 普通 | 侧袈裟斩 | Sidestep Slash | 1 | `28D4658476585637` |
| 普通 | 气刃斩1（无气） | Spiritless Slash | 1 | `55C42EA849B853AF` |
| 普通 | 跳跃纵斩 | Jumping Slash | 1 | ⚠ 跨武器重名；`F8E0797C1948221D` |
| 普通 | 跳跃气刃斩（无气） | Jumping Spiritless Slash | 1 | `70ED6F78EA9533AB` |
| 普通 | 跳跃气刃二连（无气） | Jumping Spiritless Slash | 2 | `069C0BD3E22625C3` `DDEFC2DFE8D8A6D7` |
| 普通 | 逆袈裟斩（无气） | Spiritless Rushing Slash | 1 | `8EC7F44CE376F9F9` |
| 普通 | 后袈裟斩 | Fade Slash | 2 | `743CCA5D1346161D` `C24418C88F404763` |
| 精确 | 跳跃气刃三连（无气） | Aerial Spiritless Slash III | 0 | 精确上下文 `we07:1:58` `we07:1:59` 等 4 项（用 `@` 改名） |
| 精确 | 跳跃气刃斩（无气） | Jumping Spiritless Slash I | 0 | 精确上下文 `we07:1:16`（用 `@` 改名） |
| 精确 | 跳跃气刃二连（无气） | Jumping Spiritless Slash II | 0 | 精确上下文 `we07:1:19` `we07:1:20`（用 `@` 改名） |
| 精确 | 侧袈裟斩 | Left Sidestep Slash | 0 | 精确上下文 `we07:1:7#28` `we07:1:26#28` 等 3 项（用 `@` 改名） |
| 精确 | 突刺 | Mid-Spirit Thrust | 0 | ⚠ 跨武器重名；精确上下文 `we07:1:4`（用 `@` 改名） |
| 精确 | 侧袈裟斩 | Right Sidestep Slash | 0 | 精确上下文 `we07:1:7#29` `we07:1:26#29` 等 3 项（用 `@` 改名） |
| 精确 | 气刃斩1（无气） | Spiritless Slash I | 0 | 精确上下文 `we07:1:9`（用 `@` 改名） |

<a id="we02"></a>
## 大锤（Hammer）

共 49 项招式 / 65 个 FNV 键。

| 类型 | 当前中文 | 当前英文 | 键数 | 说明 / 精确覆写用 Key |
| --- | --- | --- | ---: | --- |
| 特色 | 流星回旋 | Spinning Meteor | 9 | `58D3712B1D530DF5` `7689E1F193403647` 等 9 个（推荐 `@` 批量改） |
| 特色 | 强势挑衅 | Provoke | 1 | `6291A943DC473385` |
| 特色 | 台风预警 | Typhoon Trigger | 8 | `44559946A1AB31A9` `7F93B135554513E0` 等 8 个（推荐 `@` 批量改） |
| 特色 | 冲击浪潮余波 | Impact Press Shockwave | 1 | `33BB5CD8194638BF` |
| 特色 | 蓄力攻击3（强袭） | Charged Overhead Smash | 2 | `89AA48F98B22B235` `E97B87C0E88B801E` |
| 特色 | 跳跃连续叩击 | Aerial Double Down | 2 | `CE749E9CE54ED46B` `D45DC9CD88D036E2` |
| 特色 | 强蓄力攻击1 | Strong Charged Upswing | 1 | `75F7C3EF225C6137` |
| 特色 | 强蓄力攻击 | Strong Charge | 2 | `23208D2A79EF8FBA` `6BF505AAF4431FB0` |
| 特色 | 空中强蓄力攻击1 | Jumping Charge | 1 | `1D3761F9D66E2D43` |
| 特色 | 蓄力攻击1 | Charged Side Swing | 1 | `BA990B861A647898` |
| 特色 | 蓄力攻击2 | Valor Charge I | 1 | `9F0FE92705F706C3` |
| 特色 | 真蓄力攻击1 | Valor Charge III | 2 | `E0E381CF422B2409` `F52FF277AFD81D05` |
| 特色 | 真蓄力攻击2 | Valor Charge III | 2 | `7C1879F53BED8536` `E5F0E1E5778D0F34` |
| 特色 | 刚蓄力攻击1 | Valor Charge II | 1 | `DD34B464ED8EEAF7` |
| 特色 | 刚蓄力攻击2 | Valor Charge II | 1 | `28F9B2203A461697` |
| 特色 | 空中真蓄力攻击1 | Jumping Charge | 1 | `1E0CFC837E78CF84` |
| 特色 | 空中真蓄力攻击2 | Jumping Charge | 1 | `579218CA07E302BA` |
| 特色 | 挥舞攻击 | Golf Swing | 1 | `25B538E033666802` |
| 特色 | 撩击 | Golf Swing | 1 | `E7CE9D557CA6FB43` |
| 特色 | 蓄力攻击3 | Charged Overhead Smash | 4 | `239343728628AA72` `2B12100A59F192C7` 等 4 个（推荐 `@` 批量改） |
| 特色 | 回旋攻击1 | Spinning Bludgeon | 2 | `756901F51FCB068C` `DCEB204C67B42A92` |
| 特色 | 回旋攻击2 | Spinning Bludgeon | 1 | `3DFD0FF176998AC7` |
| 特色 | 回旋攻击4 | Spinning Bludgeon | 1 | `A42BDBBA9D6587E0` |
| 特色+普通 | 蓄力攻击2 | Charged Upswing | 2 | `6D8DDBA1E930453D` `9DCBA60558B27EDB` |
| 特色 | 跳跃蓄力攻击1 | Jumping Charge | 1 | `DC44D06127B15AF5` |
| 特色 | 跳跃蓄力攻击2 | Jumping Charge | 1 | `98F2B347F457E884` |
| 特色 | 跳跃蓄力攻击3 | Jumping Charge | 1 | `144DF0DF3258136E` |
| 特色 | 回旋攻击3 | Golf Swing | 1 | `637B302679F8EA9E` |
| 精确 | 空中强蓄力攻击2 | Adept Jump Charge Lv2 | 0 | 精确上下文 `we02:1:88`（用 `@` 改名） |
| 精确 | 空中强蓄力攻击3 | Adept Jump Charge Lv3 | 0 | 精确上下文 `we02:1:89`（用 `@` 改名） |
| 精确 | 蓄力攻击1 | Valor Charged Side Swing | 0 | 精确上下文 `we02:1:90`（用 `@` 改名） |
| 普通 | 蓄力攻击3 | Alchemy Charged Overhead Smash | 1 | `282C79D6B4BAD53A` |
| 普通 | 纵振连打2 | Striker Finishing Pound | 1 | `13334F4BFE649CB1` |
| 普通 | 蓄力攻击3（空战） | Aerial Strong Charged Upswing | 1 | `5B2A12A8E9BDA389` |
| 普通 | 蓄力攻击2（横振） | Adept Rushing Side Swing | 1 | `0E56CE995AF61E23` |
| 普通 | 蓄力攻击1追加攻击 | Charged Followup | 1 | `13CC1ADB0FF56921` |
| 普通 | 炼金强蓄力撩击 | Alchemy Strong Charged Upswing | 1 | `34DE48469EC9624B` |
| 普通 | 横振 | Valor Sheath Side Smash | 1 | `7B91A293EAEDF33E` |
| 普通 | 横振 | Side Smash | 1 | `E497271CD4A9700E` |
| 普通 | 纵振 | Overhead Smash | 1 | ⚠ 跨武器重名；`0EADAF1F9F58A333` |
| 普通 | 纵振连打 | Weak Pound | 1 | `15DAA20E6A307C87` |
| 普通 | 跳跃叩击 | Jumping Smash | 1 | ⚠ 跨武器重名；`663CB2FAAB82D806` |
| 普通 | 虫连携攻击 | Kinsect Assist Attack | 1 | ⚠ 跨武器重名；`57670AE8E24C0ADE` |
| 精确 | 移动强蓄力攻击3 | Adept Charged Brutal Overhead Smash | 0 | 精确上下文 `we02:1:85` `we02:1:86`（用 `@` 改名） |
| 精确 | 强蓄力攻击3 | Adept Strong Charged Brutal Overhead Smash | 0 | 精确上下文 `we02:1:83` `we02:1:84`（用 `@` 改名） |
| 精确 | 强蓄力攻击2 | Adept Strong Charged Brutal Upswing | 0 | 精确上下文 `we02:1:81`（用 `@` 改名） |
| 精确 | 蓄力攻击2（横振） | Adept Strong Charged Side Swing | 0 | 精确上下文 `we02:1:75`（用 `@` 改名） |
| 精确 | 蓄力攻击1追加攻击 | Charged Followup/Draw Attack | 0 | 精确上下文 `we02:1:16` `we02:1:21`（用 `@` 改名） |
| 精确 | 上振 | Draw Upswing | 0 | ⚠ 跨武器重名；精确上下文 `we02:1:5`（用 `@` 改名） |

<a id="we12"></a>
## 狩猎笛（Hunting Horn）

共 35 项招式 / 37 个 FNV 键。

| 类型 | 当前中文 | 当前英文 | 键数 | 说明 / 精确覆写用 Key |
| --- | --- | --- | ---: | --- |
| 特色 | 音波震荡 | Sonic Smash | 4 | `4C60F074BF7670E1` `8DD2FFD077748099` 等 4 个（推荐 `@` 批量改） |
| 特色 | 演奏（狩技） | Invigoration Recital | 1 | `E8A0CE143362FD16` |
| 特色 | 三连音攻击 | Triple Swings | 1 | `02F90DA351599C05` |
| 特色 | 强演奏攻击 | Valor Recital | 4 | `644A7145987728F4` `6C64FF31D63237AF` 等 4 个（推荐 `@` 批量改） |
| 特色 | 强重音色演奏攻击 | Valor Encore | 2 | `5382C04C6CE4A42D` `C39CB389F261ECD2` |
| 普通 | 跳跃连音攻击 | Jumping Flourish | 2 | `47D98E60F3B4FBCC` `8BFCF474838FF184` |
| 普通 | 前方演奏 | Recital Kick Up | 1 | `F9C55FBE8F254652` |
| 普通 | 左挥 | Draw Slam | 1 | ⚠ 跨武器重名；`F679780EF5E3156C` |
| 普通 | 前叩 | Valor Sheath Forward Slam | 1 | `0C5C83F3D9C690AD` |
| 普通 | 后叩 | Valor Sheath Backwards Slam | 1 | `6737316F426D709A` |
| 普通 | 横演奏 | Valor Sheath Recital Right Side Swing | 1 | `E722D9395EE62FF1` |
| 普通 | 连音攻击 | Valor Sheath Flourish | 2 | `1884E05FB936A98A` `BCE6206C83439416` |
| 普通 | 演奏（狩技） | Valor Sheath Invigoration Recital | 1 | `3B432E41B3466238` |
| 普通 | 前叩 | Forward Smash | 1 | `C99925455851F625` |
| 普通 | 柄攻击 | Hilt Stab | 1 | `D735EAF8F9B5405A` |
| 普通 | 敲打 | Overhead Smash | 3 | ⚠ 跨武器重名；`94E3279640540AD0` `F5747585445002C7` `F6B5753D1128F070` |
| 普通 | 后叩 | Backwards Strike | 1 | `49E4079A897A50D1` |
| 普通 | 左/右挥（弹刀后派生） | Post-Bounce Swing | 1 | `43D18D5C2A8B479B` |
| 普通 | 重音色后演奏（2音） | Encore Backswing | 1 | `33245FC73374D106` |
| 普通 | 重音色横演奏（2音） | Encore Swing | 1 | `E7FE9CD838697253` |
| 普通 | 横演奏 | Recital Right Side Swing | 1 | `41B16BC1723C03D1` |
| 普通 | 后方演奏（柄） | Recital Upswing | 1 | `4CEEA041DECF248D` |
| 普通 | 跳跃叩击 | Jumping Smash | 1 | ⚠ 跨武器重名；`5B532D5D58C77EA6` |
| 普通 | 连音攻击 | Flourish | 1 | `F773AE1610E2DFB1` |
| 普通 | 连音攻击 | Flourish Second Hit | 1 | `4C822F6164215909` |
| 普通 | 高频音波 | Sonic Wave | 1 | `6F4967BFA3671CB4` |
| 精确 | 三连音攻击 | Adept Triple Swings | 0 | 精确上下文 `we12:1:36` `we12:1:37`（用 `@` 改名） |
| 精确 | 重音色横演奏（2音） | Left Encore Swing | 0 | 精确上下文 `we12:1:12`（用 `@` 改名） |
| 精确 | 左挥 | Left Swing | 0 | ⚠ 跨武器重名；精确上下文 `we12:1:2`（用 `@` 改名） |
| 精确 | 左挥（弹刀后派生） | Post-Bounce Left Swing | 0 | 精确上下文 `we12:1:9`（用 `@` 改名） |
| 精确 | 右挥（弹刀后派生） | Post-Bounce Right Swing | 0 | 精确上下文 `we12:1:22`（用 `@` 改名） |
| 精确 | 后方演奏 | Recital Backswing | 0 | 精确上下文 `we12:1:16`（用 `@` 改名） |
| 精确 | 重音色横演奏（2音） | Right Encore Swing | 0 | 精确上下文 `we12:1:13`（用 `@` 改名） |
| 精确 | 右挥 | Right Swing | 0 | 精确上下文 `we12:1:4`（用 `@` 改名） |
| 精确 | 重音色横演奏（3音） | Triple Encore | 0 | 精确上下文 `we12:1:8`（用 `@` 改名） |

<a id="we03"></a>
## 长枪（Lance）

共 23 项招式 / 33 个 FNV 键。

| 类型 | 当前中文 | 当前英文 | 键数 | 说明 / 精确覆写用 Key |
| --- | --- | --- | ---: | --- |
| 特色 | 强袭盾冲 | Shield Assault | 4 | `5887EB20150D6B4B` `784B01CA2191A8AA` 等 4 个（推荐 `@` 批量改） |
| 特色 | 螺旋推进 | Corkscrew Jab | 4 | `7F81762B38B010CB` `8F33D8AE8843BD19` 等 4 个（推荐 `@` 批量改） |
| 特色 | 人车终结刺 | Finishing Thrust | 3 | `0C07F443470EB8F2` `24A0A45B7336F8DE` `D0EE5C7CF69E45CF` |
| 特色 | 跳跃强突刺 | Aerial Triple Thrust | 1 | `F118D0D23D7A0DEC` |
| 特色 | 十字切（武） | Counter Swipes | 2 | `2AAE9F2671A8BD2D` `C5E1440CE774C7AA` |
| 特色 | 人车终结横扫 | Reverse Sweep | 2 | `022550B146FE2986` `23CAB0BB0018252A` |
| 特色 | 人车跳跃突刺 | Finishing Thrust | 2 | `AA65B1431732C8C1` `D38FF7F06141C45D` |
| 特色 | 防御突刺（满蓄力） | Counter-thrust | 1 | `35AB688AB1F95E94` |
| 普通 | 挥盾攻击 | Valor Shield Bash | 1 | `8ECA753C4AF39D1F` |
| 普通 | 十字切（勇） | Valor Sheath Double Swipe | 2 | `981A6081E85F5936` `F1ED82082F005ECD` |
| 普通 | 防御突刺 | Guard Thrust | 1 | ⚠ 跨武器重名；`3FBBBDF03D9007DF` |
| 普通 | 拔刀突刺 | Draw Thrust | 1 | `B72730CEC28CBBC6` |
| 普通 | 中段突刺3 | Mid Thrust v.3 | 1 | `A206BE5E311C11C2` |
| 普通 | 上段突刺1，2 | High Thrust v.1 | 1 | `9B29D6DFA0202929` |
| 普通 | 上段突刺3 | High Thrust v.3 | 1 | `FAC7045DCD07FA14` |
| 普通 | 人车 | Dash Attack | 1 | `8EFD7A3CCAAE8826` |
| 普通 | 跳跃突刺 | Jumping Thrust | 1 | ⚠ 跨武器重名；`1B815CD07FDC5305` |
| 普通 | 空中突进 | Jumping Dash | 1 | `C2B779F886E276DF` |
| 普通 | 横扫 | Cross Sweep | 1 | ⚠ 跨武器重名；`7C598479D930F9CC` |
| 普通 | 盾攻击 | Shield Smash | 1 | `4B03A933A6BCE451` |
| 普通 | 中段强突 | Strong Mid Thrust | 1 | `C32F6205CD0C1D38` |
| 精确 | 中段突刺1，2 | Mid Thrust v.1 | 0 | 精确上下文 `we03:1:1`（用 `@` 改名） |
| 精确 | 上段强突 | Strong High Thrust | 0 | 精确上下文 `we03:1:18`（用 `@` 改名） |

<a id="we09"></a>
## 铳枪（Gunlance）

共 28 项招式 / 87 个 FNV 键。

| 类型 | 当前中文 | 当前英文 | 键数 | 说明 / 精确覆写用 Key |
| --- | --- | --- | ---: | --- |
| 特色 | 爆风突进 | Blast Dash | 2 | `42A54F96DDDA1502` `919488A53209555C` |
| 特色 | 对空炮火 | AA Flare | 18 | `2660EDE4BDA89FC2` `2A70D02646FF3914` 等 18 个（推荐 `@` 批量改） |
| 特色 | 霸山龙击炮 | Dragon Blast | 4 | `40CA504952DC596D` `79CF966C384EDF7F` 等 4 个（推荐 `@` 批量改） |
| 精确 | 爆风突进 | Blast Dash III Aerial Slam | 0 | 精确上下文 `we09:1:17`（用 `@` 改名） |
| 精确 | 爆风突进敲打 | Blast Dash Slam | 0 | 精确上下文 `we09:1:16`（用 `@` 改名） |
| 精确 | 龙之气息 | Dragon Breath | 0 | 精确上下文 `sh:pl_w09_001:0`（用 `@` 改名） |
| 普通 | 上突刺装填（武） | Adept Reload Upswing | 1 | `47CA585831729A55` |
| 普通 | 强叩击 | Adept Slam | 1 | ⚠ 跨武器重名；`E1CAD4A47F5DAEFA` |
| 普通 | 上突刺装填（勇） | Valor Reload Upswing | 1 | `EB90E14E7BCFAC89` |
| 普通 | 前突刺1，2 | Forward Thrust v.1 | 1 | `0FBFC4F5088E3130` |
| 普通 | 前突刺3 | Forward Thrust v.3 | 1 | `2405483509DA080F` |
| 普通 | 上方突刺1，2，3 | Guard Thrust | 1 | ⚠ 跨武器重名；`9213BB43628724A7` |
| 普通 | 上捞 | Rising Slash | 1 | ⚠ 跨武器重名；`511746E9FE3A8344` |
| 普通 | 踏步上突刺 | Lunging Upward Thrust | 1 | `3F675C8F52F37E6F` |
| 普通 | 原地上突刺 | Stationary Upward Thrust | 1 | `2BA5772B19F2F2AE` |
| 普通 | 踏步上突刺 | Draw Upswing | 1 | ⚠ 跨武器重名；`48C7AEE69F63C3ED` |
| 普通 | 叩击 | Smash | 1 | ⚠ 跨武器重名；`A71009DD5CAEE939` |
| 普通 | 跳跃突刺 | Jumping Thrust | 1 | ⚠ 跨武器重名；`63AF4D2B245D2497` |
| 普通 | 跳跃叩击（持刀） | Jumping Smash | 1 | ⚠ 跨武器重名；`360B84F3451D5682` |
| 普通 | 蓄力炮击 | Charged Shelling | 14 | `08871D4E1CC6E52C` `1A8F1018D6DB4BBC` 等 14 个（推荐 `@` 批量改） |
| 普通 | 炮击 | Fire Shell | 15 | `0A36E66792607670` `1B5B484706ECC08C` 等 15 个（推荐 `@` 批量改） |
| 普通 | 勇气蓄力炮击 | Valor Charged Shelling | 3 | `157F1A23B9484B22` `33BE2FD76CE1C248` `D9096194EC9D70E4` |
| 普通 | 勇气全弹发射 | Valor Full Burst | 1 | `EB0BDDC0A9975D46` |
| 普通 | 勇气连发炮击 | Valor Rapid Shelling | 3 | `2BD0B3B1E42AF17C` `6D350AF834A2707A` `DC083F02F1879CF0` |
| 普通 | 纳刀炮击 | Valor Sheath Shelling | 3 | `663F8269B2B42963` `CA984CC992D15309` `D956BEA83281CF47` |
| 普通 | 纳刀龙击炮 | Valor Sheath Wyvern's Fire | 1 | `0313D8E988A18BA2` |
| 普通 | 勇气龙击炮 | Valor Wyvern's Fire | 5 | `3441AEB4C53C098F` `43361AD2C90586C9` 等 5 个（推荐 `@` 批量改） |
| 普通 | 龙击炮 | Wyvern's Fire | 5 | `06A42293BB41DE99` `095102BF7327C0B3` 等 5 个（推荐 `@` 批量改） |

<a id="we08"></a>
## 斩击斧（Switch Axe）

共 43 项招式 / 97 个 FNV 键。

| 类型 | 当前中文 | 当前英文 | 键数 | 说明 / 精确覆写用 Key |
| --- | --- | --- | ---: | --- |
| 特色 | 变形斜斩 | Trance Slash | 42 | `0BC48D461A5103D5` `224C2F828357748F` 等 42 个（推荐 `@` 批量改） |
| 特色 | 能量累积 | Energy Charge | 1 | `9DF6157961220756` |
| 特色 | 暴风狂斧 | Tempest Axe | 1 | `92175164F6505AD2` |
| 特色 | 属性解放突刺（连打） | Element Discharge | 1 | `0DD9258F4D132858` |
| 特色 | 斧：横扫斩终结 | Wild Sweep | 6 | `139BEDB9345F1E3F` `A1F81ED5F7EA5B64` 等 6 个（推荐 `@` 批量改） |
| 特色 | 跳跃属性解放突刺 | Jumping Element Discharge | 1 | `25886E86FB6DC3BB` |
| 特色 | 属性解放终结 | Discharge Finisher | 3 | `3D98BC5E765306D7` `4EF840468C3907E6` `F9AC62B8058A0F32` |
| 特色 | 简易属性解放终结 | Discharge Finisher | 3 | `5A27F58E072BBAFE` `BC8D3DD67DEEA482` `E24545B52EDED0E1` |
| 特色 | 剑：强变形斩 | Valor Morph Swing | 2 | `8D07FF0B771895C5` `AB4D9E19D0D3CFD1` |
| 特色 | 剑：属性解放二连终结 | Valor Double Discharge | 6 | `1ECBADDB54231176` `3CADDB429E330CFF` 等 6 个（推荐 `@` 批量改） |
| 精确 | 能量累积 | Energy Charge I | 0 | 精确上下文 `we08:1:34`（用 `@` 改名） |
| 精确 | 能量累积 | Energy Charge II | 0 | 精确上下文 `we08:1:35`（用 `@` 改名） |
| 精确 | 能量累积 | Energy Charge III | 0 | 精确上下文 `we08:1:36`（用 `@` 改名） |
| 精确 | 变形斜斩 | Trance Slash I | 0 | 精确上下文 `we08:1:52` `we08:1:55`（用 `@` 改名） |
| 精确 | 变形斜斩 | Trance Slash III | 0 | 精确上下文 `we08:1:48` `we08:1:60`（用 `@` 改名） |
| 普通 | 斧：纵斩 | Axe: Overhead Slash | 1 | ⚠ 跨武器重名；`8BEF5A2979F1498C` |
| 普通 | 斧：横斩 | Axe: Side Slash | 1 | ⚠ 跨武器重名；`759BC850A30B3FED` |
| 普通 | 斧：上捞斩 | Axe: Upward Slash | 1 | ⚠ 跨武器重名；`F32963FEF6E1048D` |
| 普通 | 斧：突进斩 | Axe: Forward Slash | 1 | `FB81BA468B13E8A1` |
| 普通 | 斧：挥舞 | Axe: Wild Swing | 1 | `EF32BF2955D4E31D` |
| 普通 | 剑：纵斩 | Sword: Overhead Slash | 1 | `5823733E3DE7F1D7` |
| 普通 | 剑：上捞斩 | Sword: Upward Slash | 1 | `ABC803A4C64268E4` |
| 普通 | 剑：横斩 | Sword: Side Slash | 1 | `2A1B807E6070D003` |
| 普通 | 剑：二连上捞斩 | Sword: Adept Double Upswing | 2 | `0D9BB3C7C8A630B1` `BBDDBE4B98BACD97` |
| 普通 | 剑：二连斩 | Sword: Double Slash | 2 | `01F9129B5407C1C3` `893818BCB8DD6D8B` |
| 普通 | 斧：跳跃斩 | Axe: Jumping Slash | 1 | ⚠ 跨武器重名；`ABB2D44A7475D7B1` |
| 普通 | 剑：跳跃斩 | Sword: Jumping Downward Slash | 2 | ⚠ 跨武器重名；`44530A3C622AD371` `BBFF26E6A0325733` |
| 普通 | 剑：踩踏斩 | Sword: Aerial Upslash | 1 | `A9ECD3E4015C50BC` |
| 普通 | 暴风狂斧重击 | Axe: Heavy Slam | 2 | `18B2CE6CBE5F18CD` `88DCD6EB31B1C8C1` |
| 普通 | 剑：强变形斩 | Axe: Valor Morph Wild Swing | 1 | `3720EA2EB9447AE0` |
| 普通 | 斧：装填横扫 | Sword: Alchemy Reload | 1 | `BB0B5488833A71EC` |
| 普通 | 剑：变形斩 | Sword: Valor Sheath Morph Slash | 1 | ⚠ 跨武器重名；`E44E9144C69134F1` |
| 普通 | 剑：上捞斩 | Sword: Valor Sheath Upward Slash | 1 | `CD6C25E68B8FD128` |
| 普通 | 剑：二连斩 | Sword: Valor Sheath Double Slash | 2 | `1A170CB2B8BA1F03` `6726CB4F8E56C46B` |
| 普通 | 斧：变形斩 | Axe: Valor Sheath Morph Slash | 1 | ⚠ 跨武器重名；`48F04F9066CF858D` |
| 普通 | 斧：强变形斩 | Axe: Valor Strong Morph Slash | 2 | `6E481DCD00645AF3` `BB83A4F69EF67D7B` |
| 普通 | 斧：纵斩 | Axe: Valor State Overhead Slash | 1 | ⚠ 跨武器重名；`47A1EB5E2182E272` |
| 普通 | 斧：上捞斩 | Axe: Valor State Upswing | 1 | ⚠ 跨武器重名；`E6F953CC5F1932F1` |
| 普通 | 剑：二连斩 | Sword: Valor State Dodge Double Slash | 2 | `790211DFEABABFE1` `8ED4332952B6F139` |
| 精确 | 斧：挥舞 | Axe: Left Wild Swing | 0 | 精确上下文 `we08:1:5` `we08:1:7`（用 `@` 改名） |
| 精确 | 斧：挥舞 | Axe: Right Wild Swing | 0 | 精确上下文 `we08:1:6` `we08:1:8`（用 `@` 改名） |
| 精确 | 斧：上捞斩 | Axe: Upswing | 0 | ⚠ 跨武器重名；精确上下文 `we08:1:114`（用 `@` 改名） |
| 精确 | 属性解放突刺 | Sword: Element Discharge | 0 | 精确上下文 `we08:1:11`（用 `@` 改名） |

<a id="we14"></a>
## 盾斧（Charge Blade）

共 46 项招式 / 74 个 FNV 键。

| 类型 | 当前中文 | 当前英文 | 键数 | 说明 / 精确覆写用 Key |
| --- | --- | --- | ---: | --- |
| 特色 | 聚能光刃 | Energy Blade | 15 | `0B8CDCA6357DFF7A` `5DBA5B9E64CDAA0D` 等 15 个（推荐 `@` 批量改） |
| 特色 | 盾锯 | Ripper Shield | 3 | ⚠ 跨武器重名；`5D0E69C9AE175EF1` `DB16E3F55311ADF3` `E5F6C6E240A1C047` |
| 特色 | 剑：蓄力二连斩 | Charged Double Slash | 4 | `1E74F5CB78E4EEA5` `3F2BF506E9F31628` 等 4 个（推荐 `@` 批量改） |
| 特色 | 斧：属性解放斩1 | Element Discharge I | 1 | `3CA681C7770825DE` |
| 特色 | 斧：属性解放斩2 | Element Discharge II | 4 | `34362FD1F8613650` `6606A7DF4962C488` 等 4 个（推荐 `@` 批量改） |
| 特色 | 斧：大解 | Amped Element Discharge | 4 | `1032979DD860592A` `228EC4BA13DBC443` 等 4 个（推荐 `@` 批量改） |
| 特色 | 斧：大解（无瓶） | Amped Element Discharge | 2 | `813E788BF3FF7014` `DA2C88D7DB72C335` |
| 特色 | 斧：超解 | Super Amped Element Discharge | 6 | `45A44DF4624BA3D5` `5A2260E7A7CDA7A7` 等 6 个（推荐 `@` 批量改） |
| 特色 | 斧：超解（无瓶） | Super Amped Element Discharge | 6 | `26115EE18E1A8984` `31E7EB0A01AD3634` 等 6 个（推荐 `@` 批量改） |
| 特色 | 斧：跳跃大解 | Aerial Amped Discharge | 1 | `87B7AB66A3566E29` |
| 特色 | 斧：跳跃大解（无瓶） | Aerial Amped Discharge | 1 | `AE228007CE2E7C9C` |
| 特色 | 斧：跳跃超解 | Aerial Amped Discharge | 2 | `49F9292C065C36B3` `F6B17F6F68FA5B64` |
| 特色 | 斧：跳跃超解（无瓶） | Aerial Amped Discharge | 2 | `6994E9F23F5AC77C` `91DE90802DE2961B` |
| 特色 | 斧：属性解放斩3 | Element Discharge III | 2 | `19D6561E3777AFC0` `C7347C8E4997CFF9` |
| 精确 | 斧：大解（无瓶） | Axe: Alchemy Amped Elemental Discharge No Phials | 0 | 精确上下文 `we14:1:75`（用 `@` 改名） |
| 精确 | 斧：大解（无瓶） | Axe: Amped Element Discharge No Phials | 0 | 精确上下文 `we14:1:22`（用 `@` 改名） |
| 精确 | 斧：属性解放斩1 | Axe: ED I after loading | 0 | 精确上下文 `we14:1:17`（用 `@` 改名） |
| 精确 | 斧：属性解放斩1 | Axe: Element Discharge | 0 | 精确上下文 `we14:1:18`（用 `@` 改名） |
| 普通 | 剑：回斩 | Sword: Return Stroke | 1 | `EB94762B0FFA799A` |
| 普通 | 剑：牵制斩 | Sword: Weak Slash | 1 | `9A34D603748532F1` |
| 普通 | 剑：突进斩 | Sword: Draw Slash | 1 | `1498CEBBB400D7F5` |
| 普通 | 斧：叩击 | Axe: Draw Slash | 1 | `E7A0793DCB95575D` |
| 普通 | 斧：上捞斩 | Axe: Upswing | 1 | ⚠ 跨武器重名；`39F42B2272CAAB78` |
| 普通 | 剑：蓄力上斩 | Sword: Charge | 1 | `A1BD2B67D318CCA3` |
| 普通 | 斧：纵斩 | Axe: Downswing | 1 | ⚠ 跨武器重名；`0DD4294DBB72C12B` |
| 普通 | 剑：回旋斩 | Roundslash | 1 | ⚠ 跨武器重名；`CD0008AC9BA42A2D` |
| 普通 | 剑：跳跃斩 | Sword: Jumping Slash | 2 | ⚠ 跨武器重名；`4362B4D760DB819B` `FE6F49E675CE2E45` |
| 普通 | 斧：跳跃斩 | Axe: Jumping Slash | 1 | ⚠ 跨武器重名；`F3C28352D15630F8` |
| 普通 | 斧：横斩 | Axe: Side Slash | 1 | ⚠ 跨武器重名；`8ADDA6CDD519FB74` |
| 普通 | 盾突 | Shield Thrust | 2 | ⚠ 跨武器重名；`67CA2EC424683E5D` `EB90042CD60A9578` |
| 普通 | 剑：跳跃扫斩 | Sword: Aerial Charge Slash | 1 | `19F52C11B465A444` |
| 普通 | 剑：回旋斩 | Sword: Valor Sheath Roundslash | 1 | `755C381361995F64` |
| 普通 | 斧：变形斩 | Axe: Valor Sheath Morph Slash | 1 | ⚠ 跨武器重名；`ADFAB234CECAFEB8` |
| 普通 | 剑：变形斩 | Sword: Valor Sheath Morph Slash | 1 | ⚠ 跨武器重名；`FEE956FB1BEB97A0` |
| 普通 | 斧：上捞斩 | Axe: Valor Sheath Upswing | 1 | ⚠ 跨武器重名；`AA4DC1AC571291A3` |
| 普通 | 高出力榴弹瓶爆 | Amped Impact Phial | 1 | `AA4287725A9B248D` |
| 普通 | 超高出力强属性瓶爆 | Ultra Element Phial | 1 | `6503AE914D392157` |
| 精确 | 高出力强属性瓶爆 | Amped Element Phial | 0 | 精确上下文 `sh:pl_w14_002:2` `sh:pl_w14_002:6` 等 3 项（用 `@` 改名） |
| 精确 | 斧：叩击 | Axe: Forward Slam | 0 | 精确上下文 `we14:1:15`（用 `@` 改名） |
| 精确 | 强属性瓶爆炸 | Element Phial Burst | 0 | 精确上下文 `sh:pl_w14_002:0` `sh:pl_w14_002:4`（用 `@` 改名） |
| 精确 | 剑盾属性瓶爆 | Element Shield Phial | 0 | 精确上下文 `sh:pl_w14_001:1` `sh:pl_w14_001:2` 等 5 项（用 `@` 改名） |
| 精确 | 榴弹瓶爆炸 | Impact Phial Burst | 0 | 精确上下文 `sh:pl_w14_002:1` `sh:pl_w14_002:5`（用 `@` 改名） |
| 精确 | 剑盾瓶爆 | Shield Phial Burst | 0 | 精确上下文 `sh:pl_w14_001:0`（用 `@` 改名） |
| 精确 | 剑：突进斩 | Sword: Forward Slash | 0 | 精确上下文 `we14:1:3`（用 `@` 改名） |
| 精确 | 剑：变形斩 | Sword: Morph Slash | 0 | ⚠ 跨武器重名；精确上下文 `we14:1:4`（用 `@` 改名） |
| 精确 | 超高出力榴弹瓶爆 | Ultra Impact Phial | 0 | 精确上下文 `sh:pl_w14_003:0` `sh:pl_w14_003:1` 等 5 项（用 `@` 改名） |

<a id="we13"></a>
## 操虫棍（Insect Glaive）

共 41 项招式 / 64 个 FNV 键。

| 类型 | 当前中文 | 当前英文 | 键数 | 说明 / 精确覆写用 Key |
| --- | --- | --- | ---: | --- |
| 特色 | 飞翔虫斩破 | Bug Blow | 8 | `0871E6DD6707B7A5` `2E9123EDDE680191` 等 8 个（推荐 `@` 批量改） |
| 特色 | 精华猎人 | Extract Hunter | 1 | `A6BB963400E01012` |
| 特色 | 斗虫缠身 | Swarm | 1 | `03F9451B9994F3E0` |
| 特色 | 强化跳跃回旋斩 | Aerial Spinning Slash | 1 | ⚠ 跨武器重名；`E33E8CA2C2EBC681` |
| 特色 | 飞圆斩 | Tornado Slash | 2 | `124936CFD692C775` `3E4B97D910498028` |
| 精确 | 飞翔虫斩破 | Bug Blow I | 0 | 精确上下文 `we13:1:41`（用 `@` 改名） |
| 精确 | 飞翔虫斩破 | Bug Blow II | 0 | 精确上下文 `we13:1:42`（用 `@` 改名） |
| 精确 | 飞翔虫斩破 | Bug Blow III | 0 | 精确上下文 `we13:1:43`（用 `@` 改名） |
| 普通 | 操虫斩 | Adept Slam | 1 | ⚠ 跨武器重名；`16A4F24EBCA75B93` |
| 普通 | 武士道回旋斩 | Adept Roundhouse | 1 | `A5997491382B21D6` |
| 普通 | 二段斩 | Valor Sheath Double Slash | 2 | ⚠ 跨武器重名；`288B319AB577D461` `610D56EF3FDB2A9B` |
| 普通 | 强化二段斩 | Valor Sheath Strong Double Slash | 3 | `457FC13F6A410C9E` `DAB14CD7DAEADE4A` `F7A0B27EA8278008` |
| 普通 | 回避斩 | Valor Sheath Backflip | 1 | `7F3271F9F12888F7` |
| 普通 | 强化回避斩 | Valor Sheath Strong Backflip | 2 | `9286CF88FAD81FFF` `CD7E09B41DD44DA7` |
| 普通 | 跳跃斩 | Valor Sheath Jumping Slash | 1 | ⚠ 跨武器重名；`AE69F32833BA8732` |
| 普通 | 强化跳跃斩 | Valor Sheath Strong Jumping Slash | 2 | `92D85D606A191EAC` `CA49C733BAFEA04C` |
| 普通 | 袈裟斩 | Reaping Slash | 1 | `A581549882CE105D` |
| 普通 | 飞踏斩 | Draw Attack | 1 | ⚠ 跨武器重名；`45FEA81554B1CF49` |
| 普通 | 连续上捞斩 | Rising Slash | 2 | ⚠ 跨武器重名；`241726437DDB1D9C` `FB6FF0F40D3ECF86` |
| 普通 | 突刺 | Forward Thrust | 1 | ⚠ 跨武器重名；`6661AB208BE450CE` |
| 普通 | 印弹斩 | Marker Slash | 1 | `4A022F0EB6F28A1A` |
| 普通 | 跳跃斩 | Jumping Slash | 2 | ⚠ 跨武器重名；`52C437F070002DAA` `A27B8D5D1AB2261B` |
| 普通 | 回避斩 | Backflip | 1 | `56216EACCB09EB70` |
| 普通 | 强化袈裟斩 | Strong Reaping Slash | 2 | `50409097C4094C84` `753E90F7B2AECE9A` |
| 普通 | 叩击 | Overhead Slam | 1 | ⚠ 跨武器重名；`DE60DE679CCFF31E` |
| 普通 | 横扫斩 | Wide Slash | 1 | `203B684A506C823A` |
| 普通 | 强化突刺 | Strong Thrusts | 1 | `A79F60916CA74A13` |
| 普通 | 强化突刺 | Strong Thrust | 1 | `A15B3EC2298A0502` |
| 普通 | 强化跳跃斩 | Strong Jumping Slash | 3 | `043AD1968CB78B81` `08FE8AD458014146` `7124B20687E82D7D` |
| 普通 | 强化横扫斩 | Strong Wide Sweep | 2 | `2434F9651BC3118B` `37FE39E372DC2F96` |
| 普通 | 二段斩 | Double Slash | 2 | ⚠ 跨武器重名；`995BFB25C34870C8` `B080C94775D4DCC2` |
| 普通 | 强化二段斩 | Strong Double Slash | 3 | `3EDE8BDED61FA8A4` `69CA92960935EA52` `A8D506C843378986` |
| 普通 | 强化连续上捞斩 | Strong Rising Slashes | 3 | `1D3B1300D55B723A` `353A9908B042DC84` `5F8472E51A424138` |
| 普通 | 衔接斩 | Linking Slash | 1 | `D3194B726BEC6A4A` |
| 普通 | 强化回避斩 | Strong Backflip | 1 | `9E22A295C38BF305` |
| 普通 | 强化飞踏斩 | Strong Leaping Slash | 1 | `FB2C0010AB583002` |
| 普通 | 虫连携攻击 | Kinsect Assist Attack | 1 | ⚠ 跨武器重名；`ED931E8291AF4E98` |
| 普通 | 操虫 | Kinsect Attack | 1 | `2838EBABC4782AD8` |
| 普通 | 虫回旋攻击 | Kinsect Charged Attack | 2 | `710CFCDD937281EA` `F46C12443520BD62` |
| 普通 | 虫连携攻击 | Kinsect Valor Attack | 3 | ⚠ 跨武器重名；`3416B8CFA52B8BDE` `70C338C1BF22FC8B` `E686FE622DB8E2D4` |
| 精确 | 印弹 | Mark Target | 0 | 精确上下文 `sh:pl_w13_001:0`（用 `@` 改名） |

<a id="we04"></a>
## 轻/重弩（Bowguns）

共 83 项招式 / 69 个 FNV 键。

| 类型 | 当前中文 | 当前英文 | 键数 | 说明 / 精确覆写用 Key |
| --- | --- | --- | ---: | --- |
| 特色 | 射突型裂孔弹 | Void Piercer | 3 | `05559789B5B6C2F9` `13B6A7DEA603F7ED` `303F3D98FE404532` |
| 特色 | 间歇爆炸 | Bullet Geyser | 3 | `1DCCB3EA6E1FE7B0` `5BE60E7DF33FFE7A` `8471B0514268445A` |
| 特色 | 蓄力射击 | Charge Shot | 3 | `4BAC1E739DD3E495` `777E87FC7B0A82AD` `D5CEFA5E095D8ACF` |
| 特色 | 速射天堂 | Rapid Fire Rain | 1 | `0291BA23AE71A351` |
| 特色 | 超新星 | Super Nova | 7 | `1A48B561CC656D96` `1A8F51A4B2F25980` 等 7 个（推荐 `@` 批量改） |
| 普通 | 近战攻击 | Melee Attack | 1 | ⚠ 跨武器重名；`02AC1C14970CF5B4` |
| 普通 | 跳跃下砸 | Jumping Melee Attack | 1 | `7107476A41029D60` |
| 普通 | 炼金狩技弹 | Alchemy S | 1 | `A7287606EB361695` |
| 普通 | LV1大炮弹 | Cannon S Lv1 | 2 | `6F048C82DE1F5458` `C1B9DE0061B7A792` |
| 普通 | LV2大炮弹 | Cannon S Lv2 | 1 | `6D924BAA58A60F28` |
| 普通 | 扩散弹 | Clust S | 2 | `641B1FDFA7F6EE21` `89A8D82E68B36418` |
| 普通 | LV1扩散弹 | Clust S Lv1 | 1 | `708ADDB0F0FF94A9` |
| 普通 | LV1穿甲榴弹 | Crag S Lv1 | 2 | `28D9F761FB20FCFF` `9502C4DD5D8BD414` |
| 普通 | LV2穿甲榴弹 | Crag S Lv2 | 1 | `0FD97AFE77408963` |
| 普通 | LV3穿甲榴弹 | Crag S Lv3 | 1 | `EA4DA1AFAF8608B3` |
| 普通 | 烈光弹 | Dazzling S | 1 | `1E51FA5F1B0B94D4` |
| 普通 | LV2灭龙弹 | Dragon S Lv2 | 1 | `C9762821D2274418` |
| 普通 | 闪光弹 | Flash S | 1 | `33872963CD2CDB21` |
| 普通 | LV2强装弹 | Force S Lv2 | 1 | `4F08DCC5BE28B6BB` |
| 普通 | LV1重击弹 | Heavy S Lv1 | 1 | `466674DFFA5B469D` |
| 普通 | LV2重击弹 | Heavy S Lv2 | 1 | `91B264F00D4D5259` |
| 普通 | LV1远击弹 | Long S Lv1 | 1 | `752B28083A187ECA` |
| 普通 | LV2远击弹 | Long S Lv2 | 1 | `D65A8DDE67B769DE` |
| 普通 | LV1通常弹 | Normal S Lv1 | 1 | `91896653CF4605F2` |
| 普通 | LV2通常弹 | Normal S Lv2 | 1 | `23C2E0B639C2E276` |
| 普通 | LV3通常弹 | Normal S Lv3 | 1 | `CFE3C7D382100508` |
| 普通 | LV2贯穿水冷弹 | P.Water S Lv2 | 1 | `F8244DFFD1EFF209` |
| 普通 | 染色弹 | Paint S | 1 | `B33E331405652FF5` |
| 普通 | LV1麻痹弹 | Para S Lv1 | 1 | `7B9E007F54B79DF5` |
| 普通 | LV2麻痹弹 | Para S Lv2 | 1 | `D97FA3EB43ECFDBB` |
| 普通 | LV1散弹 | Pellet S Lv1 | 1 | `60A92838401C3D85` |
| 普通 | LV1贯穿弹 | Pierce S Lv1 | 1 | `6537CF166CE83590` |
| 普通 | LV2贯穿弹 | Pierce S Lv2 | 1 | `BC553D2D87F95107` |
| 普通 | LV1回复弹 | Recover S Lv1 | 1 | `97E5C98868CA4C69` |
| 普通 | 榴散弹 | Shrapnel S | 2 | `4EB472B95060B182` `8B24FEC612816123` |
| 普通 | LV1睡眠弹 | Sleep S Lv1 | 1 | `AEB53C22FF54529A` |
| 普通 | LV2睡眠弹 | Sleep S Lv2 | 1 | `64C2957D1A1E8B04` |
| 普通 | LV1斩裂弹 | Slicing S Lv1 | 2 | `594F973B89B16241` `93AACA4C8E0B29C3` |
| 普通 | LV2斩裂弹 | Slicing S Lv2 | 2 | `33BF12F2467FE888` `48C2CC925C4D4AA2` |
| 普通 | 痛击弹 | Sting S | 1 | `32C8318B02789065` |
| 普通 | 碎石弹 | Stone S | 2 | `7BAC9C72131F95BC` `A076AD24C35F0C72` |
| 普通 | 连爆榴弹 | Triblast S | 2 | `908EFD064A25C767` `BE28BACE2F6A5F9A` |
| 普通 | 勇气垫步射击 | Valor Step Shot | 2 | `5AFDD44F619A5C36` `79A692D234B079D9` |
| 普通 | LV1水冷弹 | Water S Lv1 | 1 | `9B2A7220BFA3CAC7` |
| 普通 | LV2水冷弹 | Water S Lv2 | 1 | `2ED2C08A88D17C7D` |
| 普通 | 龙击弹 | Wyvern S | 3 | `394F3DF6C19B41EB` `95D5872EDD42F1C7` `F4623335814A209F` |
| 精确 | 硬化弹 | Armor S | 0 | 精确上下文 `sh:pl_w04_000:36`（用 `@` 改名） |
| 精确 | LV1爆破弹 | Blast S Lv1 | 0 | 精确上下文 `sh:pl_w04_000:40`（用 `@` 改名） |
| 精确 | LV2爆破弹 | Blast S Lv2 | 0 | 精确上下文 `sh:pl_w04_000:50`（用 `@` 改名） |
| 精确 | LV2扩散弹 | Clust S Lv2 | 0 | 精确上下文 `sh:pl_w04_000:13`（用 `@` 改名） |
| 精确 | LV3扩散弹 | Clust S Lv3 | 0 | 精确上下文 `sh:pl_w04_000:14`（用 `@` 改名） |
| 精确 | 鬼人会心弹 | Demon Aff S | 0 | 精确上下文 `sh:pl_w04_000:35`（用 `@` 改名） |
| 精确 | 鬼人硬化弹 | Demon Armor S | 0 | 精确上下文 `sh:pl_w04_000:82`（用 `@` 改名） |
| 精确 | 鬼人弹 | Demon S | 0 | 精确上下文 `sh:pl_w04_000:34`（用 `@` 改名） |
| 精确 | LV1灭龙弹 | Dragon S Lv1 | 0 | 精确上下文 `sh:pl_w04_000:19`（用 `@` 改名） |
| 精确 | 异臭弹 | Dung S | 0 | 精确上下文 `sh:pl_w04_000:79`（用 `@` 改名） |
| 精确 | LV1减气弹 | Exhaust S Lv1 | 0 | 精确上下文 `sh:pl_w04_000:38`（用 `@` 改名） |
| 精确 | LV2减气弹 | Exhaust S Lv2 | 0 | 精确上下文 `sh:pl_w04_000:39`（用 `@` 改名） |
| 精确 | LV1火炎弹 | Flaming S Lv1 | 0 | 精确上下文 `sh:pl_w04_000:15`（用 `@` 改名） |
| 精确 | LV2火炎弹 | Flaming S Lv2 | 0 | 精确上下文 `sh:pl_w04_000:56`（用 `@` 改名） |
| 精确 | LV1强装弹 | Force S Lv1 | 0 | 精确上下文 `sh:pl_w04_000:51`（用 `@` 改名） |
| 精确 | LV1冰结弹 | Freeze S Lv1 | 0 | 精确上下文 `sh:pl_w04_000:18`（用 `@` 改名） |
| 精确 | LV2冰结弹 | Freeze S Lv2 | 0 | 精确上下文 `sh:pl_w04_000:59`（用 `@` 改名） |
| 精确 | 广域回复弹 | Group Recover S | 0 | 精确上下文 `sh:pl_w04_000:81`（用 `@` 改名） |
| 精确 | LV1贯穿火炎弹 | P.Flaming S Lv1 | 0 | 精确上下文 `sh:pl_w04_000:61`（用 `@` 改名） |
| 精确 | LV2贯穿火炎弹 | P.Flaming S Lv2 | 0 | 精确上下文 `sh:pl_w04_000:62`（用 `@` 改名） |
| 精确 | LV1贯穿冰结弹 | P.Freeze S Lv1 | 0 | 精确上下文 `sh:pl_w04_000:67`（用 `@` 改名） |
| 精确 | LV2贯穿冰结弹 | P.Freeze S Lv2 | 0 | 精确上下文 `sh:pl_w04_000:68`（用 `@` 改名） |
| 精确 | LV1贯穿电击弹 | P.Thunder S Lv1 | 0 | 精确上下文 `sh:pl_w04_000:65`（用 `@` 改名） |
| 精确 | LV2贯穿电击弹 | P.Thunder S Lv2 | 0 | 精确上下文 `sh:pl_w04_000:66`（用 `@` 改名） |
| 精确 | LV1贯穿水冷弹 | P.Water S Lv1 | 0 | 精确上下文 `sh:pl_w04_000:63`（用 `@` 改名） |
| 精确 | LV2散弹 | Pellet S Lv2 | 0 | 精确上下文 `sh:pl_w04_000:7`（用 `@` 改名） |
| 精确 | LV3散弹 | Pellet S Lv3 | 0 | 精确上下文 `sh:pl_w04_000:8`（用 `@` 改名） |
| 精确 | LV3贯穿弹 | Pierce S Lv3 | 0 | 精确上下文 `sh:pl_w04_000:5`（用 `@` 改名） |
| 精确 | LV1毒弹 | Poison S Lv1 | 0 | 精确上下文 `sh:pl_w04_000:22`（用 `@` 改名） |
| 精确 | LV2毒弹 | Poison S Lv2 | 0 | 精确上下文 `sh:pl_w04_000:23`（用 `@` 改名） |
| 精确 | 毒烟弹 | Poison Smoke S | 0 | 精确上下文 `sh:pl_w04_000:77` `sh:pl_w04_000:91`（用 `@` 改名） |
| 精确 | LV2回复弹 | Recover S Lv2 | 0 | 精确上下文 `sh:pl_w04_000:21`（用 `@` 改名） |
| 精确 | 治愈活力弹 | Remedy S | 0 | 精确上下文 `sh:pl_w04_000:80`（用 `@` 改名） |
| 精确 | 硬化强韧弹 | Super Armor S | 0 | 精确上下文 `sh:pl_w04_000:37`（用 `@` 改名） |
| 精确 | LV1电击弹 | Thunder S Lv1 | 0 | 精确上下文 `sh:pl_w04_000:17`（用 `@` 改名） |
| 精确 | LV2电击弹 | Thunder S Lv2 | 0 | 精确上下文 `sh:pl_w04_000:58`（用 `@` 改名） |
| 精确 | 捕获用麻醉弹 | Tranq S | 0 | 精确上下文 `sh:pl_w04_000:28`（用 `@` 改名） |

<a id="we10"></a>
## 弓（Bow）

共 18 项招式 / 38 个 FNV 键。

| 类型 | 当前中文 | 当前英文 | 键数 | 说明 / 精确覆写用 Key |
| --- | --- | --- | ---: | --- |
| 特色 | 躲避射法近身斩 | Tactical Retreat Melee | 1 | `E8AA9C6D47D5D39E` |
| 特色 | 钢缆箭刃 | Blade Wire | 4 | `4B41DEFF46B313D4` `64981E8EEAA8EFCA` 等 4 个（推荐 `@` 批量改） |
| 特色 | 渡鸦三飞 | Triple Volley | 6 | `189CDC0231B5336D` `221AAA80113FC37E` 等 6 个（推荐 `@` 批量改） |
| 普通 | 近战攻击1 | Melee Attack | 1 | ⚠ 跨武器重名；`A2FFF9CDD86C93AB` |
| 普通 | 近战攻击2 | Melee Attack | 1 | ⚠ 跨武器重名；`BDB3A3B9CAEE3CD7` |
| 普通 | 跳跃发射 | Jump Shot | 1 | `F7FD5D37E4534DD8` |
| 普通 | 曲射 | Arc Shot | 1 | `C0459F2D4517BF1C` |
| 普通 | 曲射箭矢 | Arc Shot Arrow | 1 | `E0D84E2B92208A84` |
| 普通 | 爆裂型曲射 | Blast Arc Shot | 1 | `41A8BA0548063BF1` |
| 普通 | 重射矢 | Heavy Shot | 5 | `17FF8F86E0841D6C` `4875B4E21933AB69` 等 5 个（推荐 `@` 批量改） |
| 普通 | 贯通矢 | Pierce Shot | 1 | `4EFCAF40F2CBB55C` |
| 普通 | 连射矢 | Rapid Shot | 4 | `7ED0179FFF61AD26` `89825DFAC5678C50` 等 4 个（推荐 `@` 批量改） |
| 普通 | 扩散矢 | Spread Shot | 3 | `43EB70C6DA5CBE62` `47491159233A16B4` `844DB39982720FD3` |
| 普通 | 勇气曲射 | Valor Arc Shot | 4 | `9A686F6053B72E51` `A7A9216DD442AAA2` 等 4 个（推荐 `@` 批量改） |
| 普通 | 勇气射击 | Valor Arrow | 1 | `1E1A9C5F3ADF73D5` |
| 普通 | 勇气刚射 | Valor Power Shot | 3 | `3FD0F671A3C0761D` `41C48895DCB05B08` `A3978C74C8B160F9` |
| 精确 | 近战攻击1 | Melee Attack 1 | 0 | 精确上下文 `we10:1:0`（用 `@` 改名） |
| 精确 | 近战攻击2 | Melee Attack 2 | 0 | 精确上下文 `we10:1:1`（用 `@` 改名） |

<a id="we15"></a>
## 猎猫（Prowler）

共 60 项招式 / 78 个 FNV 键。

| 类型 | 当前中文 | 当前英文 | 键数 | 说明 / 精确覆写用 Key |
| --- | --- | --- | ---: | --- |
| 特色 | 抢夺 | Pilfer | 1 | `41DDA1FFD9CBD383` |
| 特色 | 设置型爆弹 | Anti-Monster Mine | 1 | `8806465743D0B001` |
| 特色 | 小桶爆弹 | Barrel Bombay | 1 | ⚠ 跨武器重名；`9A4B7BEF39606DAD` |
| 特色 | 爆·喵球滚滚 | Explosive Transpurrter | 1 | `88DFC65744897A41` |
| 特色 | 闪光爆弹 | Flash Bombay | 1 | `872CCF574317F50C` |
| 特色 | 迷你桶爆弹 | Mini Barrel Bombay | 1 | `0CD21BB046726893` |
| 特色 | 猫式火龙车 | Rath-of-Meow | 5 | `0860CFC8CA4E0C46` `363DBBEA010B7547` 等 5 个（推荐 `@` 批量改） |
| 特色 | 猫式火龙车炮击 | Rath-of-Meow Acorn | 1 | `CE8606A2D0762D82` |
| 特色 | 发射回旋电虫 | Shock Tripper | 2 | `C6AFBA67003D332C` `C862BA6701AEC7AC` |
| 特色 | 踏地冲击 | Sumo Stomp | 1 | `07874FC8C9954206` |
| 特色 | 巨型回力标 | Mega Boomerang | 1 | `9709C15AA362C28F` |
| 精确 | 设置型爆弹G | Anti-Monster Mine+ | 0 | 精确上下文 `sh:ot002:5`（用 `@` 改名） |
| 精确 | 大桶爆弹 | Big Barrel Bombay | 0 | ⚠ 跨武器重名；精确上下文 `sh:ot001:12` `sh:ot001:20`（用 `@` 改名） |
| 精确 | 木桶飞弹 | Bounce Bombay | 0 | 精确上下文 `sh:ot001:15` `sh:ot001:23`（用 `@` 改名） |
| 精确 | 毛栗大炮 | Chestnut Cannon | 0 | 精确上下文 `sh:ot006:0`（用 `@` 改名） |
| 精确 | 爆·翻滚 | Explosive Roll | 0 | 精确上下文 `sh:ot001:25` `sh:ot001:26`（用 `@` 改名） |
| 精确 | 特大桶爆弹 | Giga Barrel Bombay | 0 | 精确上下文 `sh:ot001:14` `sh:ot001:22`（用 `@` 改名） |
| 精确 | 铁·喵球滚滚 | Iron Transpurrter | 0 | 精确上下文 `sh:ot011:0` `sh:ot011:1`（用 `@` 改名） |
| 精确 | 大桶爆弹G | Mega Barrel Bombay | 0 | ⚠ 跨武器重名；精确上下文 `sh:ot001:13` `sh:ot001:21`（用 `@` 改名） |
| 精确 | 远程抢夺 | Plunderang | 0 | 精确上下文 `sh:ot000:36`（用 `@` 改名） |
| 精确 | 猫式火龙车火焰 | Rath-of-Meow Flame | 0 | 精确上下文 `sh:ot010:7`（用 `@` 改名） |
| 普通 | 拔刀斩/右挥 | Draw Slash/Right Slash | 2 | `512202DF8C62ECD2` `6C3265F6EDA22BBD` |
| 普通 | 骑乘倒地 | Mount Topple | 1 | ⚠ 跨武器重名；`A26380CE4CC0DB6D` |
| 普通 | 左挥 | Left Slash | 2 | ⚠ 跨武器重名；`75CF3F83C84C8B9B` `BEFBCD3133D87BAC` |
| 普通 | 猎猫拳击 | Prowler Shadowbox | 1 | `5DFB381A024A110E` |
| 普通 | 直斩 | Overhead Slash | 2 | ⚠ 跨武器重名；`8D66B65A188E320A` `FE0EF360E118E915` |
| 普通 | 猎猫踢击 | Prowler Kick | 1 | `FC9302F132BF778C` |
| 普通 | 捞斩 | Rising Slash | 4 | ⚠ 跨武器重名；`59245AD540C3F853` `6BEEB96CDC2003E0` `85D2D338E36C2C11` `8771820EC55BEBA2` |
| 普通 | 跳跃回旋连斩 | Jumping Spinning Slashes | 2 | `9D10F0DB6DB291E2` `DE1D9D99AB3230B1` |
| 普通 | 愤怒狂舞 | Furr-ious Flurry | 2 | `45ACC40846B98EC7` `A7902D293AFEDD24` |
| 普通 | 猎猫突进 | Prowler Dash Attack | 1 | `271F253022533B8C` |
| 普通 | 跳跃斩 | Jumping Slash | 2 | ⚠ 跨武器重名；`3F711ADFBA9F2EEA` `91DD81487D809E59` |
| 普通 | 飞踏突刺 | Fur-ward Thrust | 2 | `4F871FB7EABFFB4A` `BAEA3DF419ED2BB9` |
| 普通 | 猎猫冲撞 | Prowler Evade Hit | 1 | `3C6E0C31D99F548D` |
| 普通 | 猫突击 | Felyne Comet | 2 | `759651C931666102` `DA2CF0055ACC65F1` |
| 普通 | 饿狼 | Wolf's Maw | 4 | `1868B722EAA9E437` `6954F78DABA829EC` 等 4 个（推荐 `@` 批量改） |
| 普通 | 愤怒狂舞终结 | Furr-ious Finisher | 4 | `3FC5EAFC4182C4F0` `9F28E051A6544AEA` 等 4 个（推荐 `@` 批量改） |
| 普通 | 回力标连击 | Boomerush | 2 | `26805070C6CCB7EA` `78ECB6D989AE2759` |
| 普通 | 回旋爪突击 | Assault and Cattery | 2 | `27AF097CF3C60A64` `BEFFA05BF9BA6A07` |
| 普通 | 钻地突进 | Burrowing Blow | 1 | `8004C8407F389A4B` |
| 普通 | 设置炮台 | Stunt Cannon | 2 | `AC1AE3379503735D` `AD2F697CE8346A5E` |
| 普通 | 猫咪大风车 | Furris Wheel | 2 | `49358BB87EF9AC20` `F3A5E8CF6D9AFD83` |
| 普通 | 踏步爪 | Lunging Claw | 2 | `A341C561E1463F68` `C1F7B4FB1A630E27` |
| 普通 | 三连爪攻击 | Triple Suffering | 2 | `2173A700F64409EB` `83571021EA895848` |
| 普通 | 野兽大风车 | Beast Furris Wheel | 4 | `3685CE5D32ECC49A` `679A2FB96C3FC85B` 等 4 个（推荐 `@` 批量改） |
| 普通 | 利爪终结 | Claw-some Finisher | 2 | `0A24700CC6A64ADC` `F08E11752583ED4F` |
| 普通 | 空翻爪攻击 | Mewnsault Slash | 2 | `5E2BA97DF18EF14D` `EDC8EF5BA28B15B2` |
| 普通 | 飞扑爪 | Pouncing Claw | 2 | `1A06B9B9EB6C33ED` `5301EBE12EFEFD82` |
| 普通 | 蓄力回旋爪突击 | Charged Assault and Cattery | 4 | `34F0E35788F45197` `575383B0CE00B714` 等 4 个（推荐 `@` 批量改） |
| 普通 | 贯穿回力标 | Piercing Boomerang | 2 | `67A1F78DAA36956C` `98BCC15AA4D4570F` |
| 精确 | 巨大回力标 | Big Boomerang | 0 | 精确上下文 `sh:ot000:6` `sh:ot000:7` 等 6 项（用 `@` 改名） |
| 精确 | 巨大回力标三段 | Big Boomerang 3 | 0 | 精确上下文 `we15:1:57`（用 `@` 改名） |
| 精确 | 巨大回力标连击 | Big Boomerush | 0 | 精确上下文 `we15:1:23`（用 `@` 改名） |
| 精确 | 巨大贯穿回力标 | Big Piercing Boomerang | 0 | 精确上下文 `sh:ot000:18` `sh:ot000:19` 等 12 项（用 `@` 改名） |
| 精确 | 爆弹回避 | Bombay Evade | 0 | 精确上下文 `sh:ot001:37`（用 `@` 改名） |
| 精确 | 回力标 | Boomerang | 0 | ⚠ 跨武器重名；精确上下文 `sh:ot000:0` `sh:ot000:1` 等 6 项（用 `@` 改名） |
| 精确 | 回力标三段 | Boomerang 3 | 0 | 精确上下文 `we15:1:56`（用 `@` 改名） |
| 精确 | 猫爪乱舞 | Claw Dance | 0 | 精确上下文 `we15:1:14` `we15:1:15` 等 4 项（用 `@` 改名） |
| 精确 | 攀爬小刀攻击 | Climbing Knife | 0 | ⚠ 跨武器重名；精确上下文 `airou_com:0:7` `airou_com:0:8`（用 `@` 改名） |
| 精确 | 骑乘攻击 | Mount Finisher | 0 | ⚠ 跨武器重名；精确上下文 `airou_com:0:5`（用 `@` 改名） |

<a id="com"></a>
## 通用 / 道具 / 攻城（Common / Items / Siege）

共 37 项招式 / 22 个 FNV 键。

| 类型 | 当前中文 | 当前英文 | 键数 | 说明 / 精确覆写用 Key |
| --- | --- | --- | ---: | --- |
| 特色 | 巨龙炮 | Demolisher | 1 | `489264510E4FC314` |
| 精确 | 击龙枪 | Dragonator | 0 | 精确上下文 `sh:pl_com_011:2`（用 `@` 改名） |
| 普通 | 踢腿 | Kick | 1 | ⚠ 跨武器重名；`D9442FFCE16716D2` |
| 普通 | 攀爬小刀攻击 | Climbing Knife | 1 | ⚠ 跨武器重名；`7581132D05A86B4C` |
| 普通 | 睡眠飞刀 | Sleep Knife | 1 | `BBB29D27D8661D20` |
| 普通 | 骑乘攻击 | Mount Finisher | 1 | ⚠ 跨武器重名；`FD383E2C3E5C9F1F` |
| 普通 | 空中飞刀斩 | Jumping Knife | 1 | `B1F3CD9631515927` |
| 普通 | 拳击动作 | Shadowbox | 1 | `676E904BD3FA0E07` |
| 普通 | 炼金火球 | Alchemy Fireball | 1 | `FEC56AA03CE26CAA` |
| 普通 | 弩炮弹 | Ballista Ammo | 1 | `D8409B59A4711AA3` |
| 普通 | 大桶爆弹 | Barrel Bomb L | 1 | ⚠ 跨武器重名；`20357FA6A1CF1118` |
| 普通 | 爆破异常爆炸 | Blastblight | 1 | `0B7831227A219C12` |
| 普通 | 回力标 | Boomerang | 7 | ⚠ 跨武器重名；`4004BA8402F96AAE` `487AABEA55A37A52` `80C7F7C79D16127B` `CB07024563398E35` `D4CA3E9C12CFE41D` `D9DA30026296CAC1` `EE69EB9DE30A7888` |
| 普通 | 环境伤害 | Stage Hazard | 1 | `7F7E98C039F306B7` |
| 普通 | 小石头 | Stone | 1 | `E04D7B9BDB075E13` |
| 普通 | 火山落石 | Volcanic Rock | 2 | `96C405D81CE473FD` `BD952E41BE9C845D` |
| 精确 | 对巨龙爆弹 | Anti-dragon Bomb | 0 | 精确上下文 `sh:pl_com_004:4`（用 `@` 改名） |
| 精确 | 拘束用弩炮弹 | Ballista Binder | 0 | 精确上下文 `sh:pl_com_009:1`（用 `@` 改名） |
| 精确 | 大桶爆弹G | Barrel Bomb L+ | 0 | ⚠ 跨武器重名；精确上下文 `sh:pl_com_005:2`（用 `@` 改名） |
| 精确 | 小桶爆弹 | Barrel Bomb S | 0 | ⚠ 跨武器重名；精确上下文 `sh:pl_com_004:0` `sh:pl_com_004:0#0`（用 `@` 改名） |
| 精确 | 打上桶爆弹 | Bounce Bomb | 0 | 精确上下文 `sh:pl_com_004:0#1`（用 `@` 改名） |
| 精确 | 打上桶爆弹G | Bounce Bomb+ | 0 | 精确上下文 `sh:pl_com_004:2`（用 `@` 改名） |
| 精确 | 大炮炮弹 | Cannon Ammo | 0 | 精确上下文 `sh:pl_com_011:1` `sh:pl_com_001:0#9`（用 `@` 改名） |
| 精确 | 小刀斩击 | Carving Knife | 0 | 精确上下文 `com:0:2`（用 `@` 改名） |
| 精确 | 攀爬小刀强击 | Climbing Knife Slash | 0 | 精确上下文 `com:0:11`（用 `@` 改名） |
| 精确 | 异臭球 | Dung Bomb | 0 | 精确上下文 `sh:pl_com_000:9` `sh:pl_com_000:10`（用 `@` 改名） |
| 精确 | 骑乘倒地 | Mount Topple | 0 | ⚠ 跨武器重名；精确上下文 `com:0:16`（用 `@` 改名） |
| 精确 | 单发型拘束弹 | One-shot Binder | 0 | 精确上下文 `sh:pl_com_009:0`（用 `@` 改名） |
| 精确 | 染色球 | Paintball | 0 | 精确上下文 `sh:pl_com_000:1`（用 `@` 改名） |
| 精确 | 麻痹飞刀 | Paralysis Knife | 0 | 精确上下文 `sh:pl_com_000:5`（用 `@` 改名） |
| 精确 | 毒飞刀 | Poison Knife | 0 | 精确上下文 `sh:pl_com_000:3`（用 `@` 改名） |
| 精确 | 毒烟雾球 | Poison Smoke Bomb | 0 | 精确上下文 `sh:pl_com_000:11`（用 `@` 改名） |
| 精确 | 火药岩 | Powderstone | 0 | 精确上下文 `sh:pl_com_001:0` `sh:pl_com_001:0#5`（用 `@` 改名） |
| 精确 | 飞刀 | Throwing Knife | 0 | 精确上下文 `sh:pl_com_000:2`（用 `@` 改名） |
| 精确 | 陈旧的弩炮弹 | Timeworn Ballista Shot | 0 | 精确上下文 `sh:pl_com_008:1`（用 `@` 改名） |
| 精确 | 捕获用麻醉球 | Tranq Bomb | 0 | 精确上下文 `sh:pl_com_000:7` `sh:pl_com_000:13`（用 `@` 改名） |
| 精确 | 捕获用麻醉飞刀 | Tranq Knife | 0 | 精确上下文 `sh:pl_com_000:6`（用 `@` 改名） |
