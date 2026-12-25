# Credits

* **Forge / mhgu-forge** — Fexty12573 — <https://github.com/Fexty12573/forge>
  The plugin loader and Rust bindings this mod is built on.
* **MHGU-Modding HDP hit-record templates** — RTHKKona —
  <https://github.com/RTHKKona/MHGU-Modding>
  Used offline to identify the action record behind each move.
* **damage numbers r25** — PurplefinNeptuna — <https://gamebanana.com/mods/725408>
  The damage-number mod that inspired this one. No code is reused, and the two mods
  cannot run together.
* **Move names** — the official English names come from the game's own text (hunter arts) and from
  the in-game weapon control notes (regular moves). The Chinese names were cross-checked against the
  hunter-art entries on 萌娘百科 (Moegirlpedia).
* **Fonts** — `dmgtext-name.ttf` and `dmgtext-num.ttf` are subsets of
  **Noto Sans SC Medium** (© 2014-2021 Adobe), made with
  [fontTools](https://github.com/fonttools/fonttools) and licensed under the SIL Open Font
  License 1.1. See `LICENSE-Fonts.txt`, `FONT-PROVENANCE.md` and `FONT-BUILD.json`.
  The optional `scripts/dmgtext_font.py --native` path still converts a locally extracted
  game GFD/TEX font; its decoding and Catmull-Rom sampling adapt
  [lick-mee/mhgu-hd-hunter-font](https://github.com/lick-mee/mhgu-hd-hunter-font), commit
  `0a90ce686b6e637ea01365854a379371bcfa3c07` (MIT notice in `LICENSE-HD-Hunter-Font.txt`).
  That path is not used by this release.
* **Hunter arts** — hunter-art names in `move_names.tsv` come from the game's
  `hunterArtsData` table and its English/Simplified Chinese GMD text.
* **Move names** — the game's own text (weapon control notes and hunter arts, both English and
  Chinese) wherever it names a move; the rest keep the community HDP template labels.

Monster Hunter Generations Ultimate is © CAPCOM. This build contains the plugin binary, two
Noto Sans SC font subsets and documentation. The fonts are SIL OFL 1.1; game resources and
game-derived data remain © CAPCOM.

---

# 致谢

* **Forge / mhgu-forge** —— Fexty12573 —— <https://github.com/Fexty12573/forge>
  本 MOD 依赖的插件加载器与 Rust 绑定。
* **MHGU-Modding 的 HDP 命中表模板** —— RTHKKona ——
  <https://github.com/RTHKKona/MHGU-Modding>
  离线用于确定每个招式对应的动作记录。
* **damage numbers r25** —— PurplefinNeptuna —— <https://gamebanana.com/mods/725408>
  启发了本 MOD 的伤害数字 MOD。没有复用其代码，两者不能同时使用。
* **招式名** —— 英文名取自游戏自带文本（狩技）与游戏内武器操作说明（普通招式）；
  中文名参照萌娘百科的狩技词条校对。
* **字体** —— `dmgtext-name.ttf` 与 `dmgtext-num.ttf` 是 **Noto Sans SC Medium**
  （© 2014-2021 Adobe）的子集，使用 [fontTools](https://github.com/fonttools/fonttools) 生成，
  按 SIL OFL 1.1 发布。见 `LICENSE-Fonts.txt`、`FONT-PROVENANCE.md` 和 `FONT-BUILD.json`。
  可选的 `scripts/dmgtext_font.py --native` 仍可从本机解包的游戏 GFD/TEX 生成字体；
  解码与 Catmull-Rom 采样参考
  [lick-mee/mhgu-hd-hunter-font](https://github.com/lick-mee/mhgu-hd-hunter-font)，
  版本 `0a90ce686b6e637ea01365854a379371bcfa3c07`，相关代码的 MIT 许可见
  `LICENSE-HD-Hunter-Font.txt`。当前发布包不使用该路径。
* **狩技名** —— `move_names.tsv` 里的狩技名取自游戏的 `hunterArtsData` 表和英文/简中 GMD 文本。
* **招式名** —— 游戏自带文本（武器操作说明与狩技，含英文与中文）能命名的招式用官方名，
  其余沿用社区 HDP 模板的标注。

《怪物猎人 GU》版权归 CAPCOM 所有。本发布包包含插件、两份 Noto Sans SC 字体子集和文档；
字体按 SIL OFL 1.1 发布，游戏资源与游戏派生数据仍归 CAPCOM。
