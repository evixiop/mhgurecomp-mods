# Custom Damage Text — Monster Hunter Generations Ultimate

> This folder is the complete, ready-to-install mod. It is regenerated from source with
> `python scripts/dmgtext_package.py --skip-build` (see `docs/BUILD.md`).

Floating damage text for **Monster Hunter Generations Ultimate**: every hit on a monster shows
`move name damage` at the hit point, hit quality picks the colour, and digits and names use a
Noto Sans SC font subset.

This folder is the complete installation artifact: a Release `custom_damage_text.nro`, the
required fonts and the move-name table. No Rust, Python or compilation is needed to use it.
Install the Forge loader separately.

Made for Eden + Forge; Ryujinx uses the same mod layout (see Forge's README for its PPTC setting).

## Requirements

* **Monster Hunter Generations Ultimate v1.4.0 (international)** — `main` build ID
  `FB08F1D20FD1204FE7070672777F869B`. All offsets are build-specific; the Japanese MHXX build is
  **not** supported. On any other build the plugin stays inactive and the Forge menu says `Not active`.
* **Forge 2.0.0+** (or **MHGURecomp**, which includes a built-in Forge 2.0.0 runtime) — <https://github.com/Fexty12573/forge>
  The plugin declares version 2.0.0 (`Custom Damage Text`); version compatibility and every import
  were checked against MHGURecomp's built-in Forge 2.0.0.
* HD texture packs, the 60/120 FPS cheats and button-layout mods are unrelated and can stay enabled.

## Install

1. Use **MHGURecomp** (built-in Forge 2.0.0, no separate `exefs/subsdk9` needed) or install Forge 2.0.0+ for title `0100770008DD8000`.
2. Copy the whole `Custom-Damage-Text` folder into the mod folder of title `0100770008DD8000`,
   so that the result looks like `…/0100770008DD8000/Custom-Damage-Text/romfs/...`
   When using `Custom-Damage-Text.zip`, extract its named folder directly into the mod directory.
   Do not add another directory level or copy only the NRO without the fonts. Prefer the emulator's
   right-click game action to open its mod directory.
   * Eden on Linux: `~/.local/share/eden/load/0100770008DD8000/`
   * Eden / yuzu on Windows: `%APPDATA%\eden\load\0100770008DD8000\`
   * Ryujinx: right-click the game → *Open Mods Directory*, and extract it there
     (`mods/contents/0100770008DD8000/`)
3. Start the game and open the Forge overlay: **Custom Damage Text** uses a compact layout with a persistent
   top quick bar, 6 full-width framed collapsible category panels, and a persistent maintenance footer:
   * **Top quick bar**: **Enabled**, **Chinese menu**, **Test popup**, **Burst preview** (clears previous previews
     and stacks all enabled tones for 4 seconds), and top-level font-missing alerts if needed.
   * **Basic & burst** (open by default): show other hunters/companions, physical/element split (reveals indented
     **Full (P/E) (default) / Compact (12+3)** format toggle when checked), and **Burst mode** (**Compact / Attach sub-hits /
     Accumulate part**) with a live 1-line description of the active mode.
   * **Move names & tables** (collapsed by default): move name filter (Off / Signature / All, revealing burst-name
     folding when enabled; move names stay on the hit point), **Name language**,
     and **Load default names / Load custom names** (live hot-reload without restarting, 4 s feedback, plus live
     active-language & table status right beneath).
   * **Style, size & motion** (collapsed by default): **Stacked / Inline** layout, **Outline** (None / Shadow /
     Thin / Thick), independent **Size / Number size / Name size** (plus **Split damage size** when split is on),
     and **Duration / Rise / Opacity** sliders plus inline toggleable **Fade-in (ms) / Fade-out (ms)** sliders (default `50 ms` / `300 ms`).
   * **Colors & presets** (collapsed by default): 2 non-deletable built-in presets (**Native / Sunbreak**, with the
     matching active preset highlighted), up to 16 custom presets (add, one-click **Overwrite**, delete; duplicate
     names overwrite in place), and **Custom colors & visibility** (open inside the panel: move-name toggle + RGB
     at top, followed by 6 hit-tier toggles + RGB pickers). Adjusting size, colours, or presets pops a live **1 s**
     centred preview; adjusting duration/rise/fade replays the full rise animation.
   * **Hunt statistics** & **Debug & diagnostics** (collapsed by default): live overlay HUD, current hunt & last
     hunt review, diagnostic logging, and on-screen whiff/hit debug HUD.
   * **Footer**: **Reset to defaults** (inline confirmation keeping menu language and custom presets) paired on the
     same line with the live `savedata:/custom_damage_text.ini` save status.
4. If the menu shows `Font dmgtext-name.ttf missing` or `Font dmgtext-num.ttf missing`, check that
   both fonts in `romfs/nativeNX/dmgtext/` were installed alongside the NRO; without the name font,
   names are shown in English only. Source tests are not a live-game test; check positioning,
   colours and names on your first launch.

> Upgrading from 0.4.x: the settings file is now `custom_damage_text.ini`; the old
> `damage_text.ini` is no longer read, so set your preferences once more in the menu.

## Customising move names (no rebuild, live hot reload)

Different players prefer different move names or abbreviations (e.g. renaming *Super Amped Element Discharge*
to `SAED` / `超解`, or shortening *Sakura Slash* to `樱花斩`). The plugin supports a dedicated personal
override file `user_names.tsv` with one-line batch renaming and live hot reload:

* **Ready to edit out of the box**: the release includes `romfs/nativeNX/dmgtext/user_names.tsv` with all
  example lines commented out (0 active rules by default). Back up your `user_names.tsv` before overwriting
  the whole mod folder on future updates.
* **Full Simplified Chinese glyph coverage out of the box**: the bundled `dmgtext-name.ttf` covers all
  **6,763 GB2312 Simplified Chinese characters** plus every character in the move table, CJK punctuation
  and Roman numerals (6,989 characters total, TrueType `glyf`), so custom names won't turn into `□` boxes.

### Quick start (4 steps — batch rename by original name)

Many moves span dozens of hitbox keys in MHGU (for instance *Super Amped Element Discharge* has 12 keys and
*Trance Slash* has 83). One `@OriginalName = NewName` line renames all of them at once:

1. **Open the override file**
   Open `romfs/nativeNX/dmgtext/user_names.tsv` inside the mod folder directly.
2. **Look up the move's current name**
   Open [`MOVE-NAMES.md`](MOVE-NAMES.md) in the mod root (all 904 FNV fallback keys + 1,381 exact-context entries grouped across all 14 weapons, ranged ammo, shelling, phials, kinsects, Prowler, and common moves, with 0 missing Chinese names) and copy the move's current English or Chinese name.
3. **Add your rename rules**
   Edit `user_names.tsv` in any UTF-8 editor (Notepad, VS Code, Notepad++; save as **UTF-8**). Uncomment an
   example (remove leading `# `) or add lines using:

   | Example | Effect |
   | --- | --- |
   | `@Amped Element Discharge = AED` | Both sides pure ASCII → updates English only (Chinese unchanged) |
   | `@斧：超解 = 超解` | Updates Chinese only (English unchanged) |
   | `@斧：超解 = SAED` | Non-ASCII left-hand side → sets Chinese display to `SAED` |
   | `@Aerial Draw Slash = 空中拔刀斩` | Case-insensitive English match, non-ASCII right-hand side → sets Chinese (even for moves without a built-in Chinese name) |
   | `@Super Amped Element Discharge = SAED \| 超解` | `\|` sets both `EN \| ZH`; leave either side empty to keep it unchanged (e.g. `= \| SAED`) |
   | `@Super Amped Element Discharge<TAB>SAED<TAB>超解` | Tab-separated form is also accepted |

   Lines starting with `#` or `;` and blank lines are ignored. If the same target appears more than once, the
   last line wins.
4. **Hot-reload or switch in game (no restart needed)**
   Save `user_names.tsv`, open the Forge menu → **Custom Damage Text** → click **Load custom names**
   (or click **Load default names** anytime to switch back to the default table without deleting
   `user_names.tsv`; your selection is saved to `custom_damage_text.ini`). Live
   popups on screen update immediately, and the status line at the bottom of the menu confirms
   `user_names.tsv sets N` (a freshly copied comment-only template shows `user_names.tsv sets 0`,
   and default-only mode shows `default names only`).
   If the status line says `user_names.tsv ignored (bad file)`, check that the file is valid UTF-8, under
   512 KB, and has valid `@... = ...` or 16-hex `key` syntax.

### Advanced: exact `ctx:XXXXXXXX` / 16-hex `key` overrides & unlisted moves

Use an exact 8-hex context ID (`ctx:XXXXXXXX`) or 16-hex `key` when you need per-move precision (including moves that share a name across weapons or share an FNV key) or want to name an unlisted move:

* **Exact context ID (`ctx:XXXXXXXX`)**: overrides a single hitbox record unambiguously (works for both melee HDP and ranged/shelling/phial/kinsect/Prowler HDS records). Find `ctx=XXXXXXXX` in **Diagnostic log** or **On-screen debug (whiff / hit)**:
  ```text
  ctx:01031006 = Shield Poke | 盾戳
  ctx:02020003 = Pierce 1 | 贯1
  ```
* **Disambiguating cross-weapon names by 16-hex `key`**: moves marked `⚠ 跨武器重名` in [`MOVE-NAMES.md`](MOVE-NAMES.md)
  (such as *Draw Slash*, *Rising Slash*, *Jumping Slash*, *Roundslash*) share a name across multiple weapons.
  To rename only one weapon's version, copy the 16-hex key(s) from that weapon's table in `MOVE-NAMES.md`:
  ```text
  C808C1838C651C6E = SnS Draw | 片手拔刀
  C808C1838C651C6E = 片手拔刀
  C808C1838C651C6E	signature	SnS Draw	片手拔刀
  ```
  (The 4-column tab format matches `move_names.tsv`, so copying rows directly from `move_names.tsv` works.)
* **Naming unlisted moves**: enable **Diagnostic log** in the Forge menu,
  swing or fire in empty air (no monster needed, works even with On-screen debug off), copy the logged
  `ctx=XXXXXXXX` or `[dmgtext] user_names.tsv: <KEY> = <EN> | <ZH>` line into
  `user_names.tsv`, edit the name, and click **Load custom names**. Brand-new keys added in
  `user_names.tsv` default to `signature` so they show under both *Signature moves* and *All moves*.

### Merge priority & custom fonts

* **Priority (high → low)**: `user_names.tsv` `ctx:XXXXXXXX` exact override > `user_names.tsv` 16-hex `key` override >
  `user_names.tsv` `@name` batch alias > user-edited/added rows in `move_names.tsv` > built-in exact-context table (`EXACT_MOVES` + Long Sword `act_no` overrides) > built-in FNV fallback table (`MOVES`). Unmodified shipped rows in `move_names.tsv` do not mask built-in exact disambiguation.
* **Custom font / extra scripts (Traditional Chinese, Japanese kana, custom typeface)**: drop any TrueType
  (`.ttf` with `glyf` outlines, not `.otf`/CFF) renamed to `dmgtext-name.ttf` into
  `romfs/nativeNX/dmgtext/dmgtext-name.ttf` and restart the game (or convert any `.otf`/`.ttf` with
  `scripts/dmgtext_font.py` from the dev package).

## What it does

* Exact-context move recognition across **1,381 moves** (all 14 weapons' signature & normal attacks, common `com`/`airou_com` attacks, and all **40 active projectile/shell classes** — LBG/HBG ammo, Gunlance shells & Wyvern's Fire, Bow shots/Arc/Power Shot, Charge Blade Impact & Element Phials, Insect Glaive Kinsects, Prowler boomerangs/bombs/support actions, items, and siege weapons) plus **904 FNV fallback keys**, with **100% Simplified Chinese coverage (0 missing)**. Exact context captured at hitbox setup eliminates melee FNV hash collisions, survives SnS Destroyer Oil `hit+0x98` mutation, and disambiguates Long Sword `Fade Slash` / `Left Sidestep Slash` / `Right Sidestep Slash` by player `act_no`. **Move names** in the menu picks Off / Signature moves / All moves. Only hunter and local Prowler attacks get a name.
* Names use **the game's own terminology** (English and Simplified Chinese, taken from the weapon
  control notes and the hunter arts) wherever the game names a move; the rest keep the community labels.
* Colour by hit quality across all weapon types (melee cut/impact weighted, shot, kinsect, special
  melee; fixed damage ignored) — 6 independently customizable tiers (Weakpoint / Non-weak × Crit /
  Normal / Feeble), via 2 built-in presets (Native / Sunbreak, non-deletable), user-added custom
  presets, or individual RGB pickers & visibility toggles (**Sunbreak default**, all 6 tiers on by default):
  * Weakpoint (Crit, hitzone 45+) → blazing orange with `!`, larger (×1.20)
  * Weakpoint (Normal, hitzone 45+) → vivid gold (×1.05)
  * Weakpoint (Feeble, hitzone 45+) → violet indigo (×0.95)
  * Non-weak (Crit) → vivid rose with `!`, larger (×1.12)
  * Non-weak (Normal) → crisp white (×1.00)
  * Non-weak (Feeble) → deep cerulean (×0.92)
* Layout, clarity, and high-frequency burst handling: **Stacked** by default (move name on the hit point at **100%** = 24 px with softened alpha above the damage number, paired with independent burst name folding immune to crowd-eviction cascades) or **Inline**; **Outline** defaults to **Shadow** (single crisp drop-shadow pass for bright hit VFX, plus None / Thin / Thick with lighter secondary text outlines); default rise **36 px**, global **Opacity** slider (default **95%**) with smooth age-based dimming after 220 ms so hit VFX shines through, and screen-locked spawn anchors to prevent parallax collisions during dashes or camera rotation.
  Choose **Burst mode**: **Compact** (center-avoiding upward fan + priority batch crowding fade-out + adaptive burst dwell), **Attach sub-hits** (attaches rapid low-damage follow-ups like Wolf's Maw as `[+N]` onto the host hit), or **Accumulate part** (rolls consecutive same-part same-weakness hits within 220 ms into an in-place total with `xN`). Physical/element breakdown defaults to **Full `(P:12/E:3)`** / `(物:12/属:3)` and can be switched to **Compact `(12+3)`** (element-tinted ASCII using the number font).
* Damage from other hunters, companions and other sources is drawn smaller (×0.78), softer (×0.72 alpha), and never evicts local player popups; switch it off with
  **Show hits from other hunters and companions**.
* Names and digits use TrueType (`glyf`) subsets of **Noto Sans SC Medium** (`dmgtext-name.ttf` /
  `dmgtext-num.ttf`, SIL OFL 1.1) compatible with stb_truetype in Switch Forge 2.0.0 and MHGURecomp.
  The name font covers all **6,763 GB2312 Simplified Chinese characters** plus the full move table, CJK
  punctuation and Roman numerals (6,989 characters total, including 95 printable ASCII) so player renames
  do not render missing glyphs; the digit font covers those 95 ASCII characters alone. Original game font
  resources are untouched.
* Outline: None / Shadow (default) / Thin / Thick (secondary metadata automatically uses one lighter outline tier).
* An optional diagnostic log (off by default) writes one line per hit to the emulator log, and also
  captures every local weapon whiff / ranged shot (even when On-screen debug is off), logging
  `[dmgtext] swing ...` plus ready-to-copy `[dmgtext] user_names.tsv: KEY = EN | ZH` and
  `[dmgtext] move_names.tsv: KEY<TAB>source<TAB>EN<TAB>ZH` lines for direct editing.
  Hit lines also include the frame number `frame=` and plugin clock `t=` (right after `dmg=`), the hit
  point `at=` (`-` if it could not be read) and the target object address `target=`.
* An optional **On-screen debug (whiff / hit)** overlay (off by default, with adjustable X/Y position
  `0–100%`, scale `50–200%`, and a **Clear debug** button) shows your live weapon/action IDs and the
  latest 6 melee whiffs, ranged/shell shots, or monster hits — complete with the 16-hex `KEY`,
  current ZH/EN move name, `sig`/`plain`/`unlisted` tag, base MV, and all 9 hash fields — so you can
  maintain `user_names.tsv` / `move_names.tsv` simply by swinging in empty air without hunting a
  monster. (Not verified on real hardware.)
* **Hunt statistics (live overlay + post-hunt review & log)**: automatically tracks every hit's
  **hitspot distribution** (weakpoint / non-weak / fixed & status ratios, per-hitzone & part buckets,
  crit/feeble rate), **enraged output share** (Challenger / Agitator uptime on large monsters, excluding
  exhausted state and small monsters; shown compactly as `Enr XX.X%` on the HUD header and `Enraged | Calm`
  in menu review & logs), and **physical / elemental (5 elements) / status (poison & blast) damage ratios**
  in the background across each hunt, clamping counted damage to the monster's remaining HP so overkill,
  post-death hits, and 1-HP lock animations do not inflate total hunt damage (floating popups still show raw damage). Enable **In-game stats overlay** (off by default; configurable
  X/Y position `0–100%` and scale `50–200%`) to view live stats during quests (auto-hides in the hub
  with a 3-second positioning preview when adjusting controls). Damage accumulation stops once the
  monster dies or the quest enters its ending phase (clear, fail, or abandon), but the live stats
  and overlay keep showing the in-quest data normally for as long as the hunter is
  still in the quest (regardless of whether the monster is dead). Only after returning to the hub
  (quest object idle) is the completed hunt archived under **Last hunt review** in the Forge menu and
  written to the Forge log (`[dmgtext] hunt_stats ...`) for post-hunt review; 0-hit quest resets never
  overwrite a real previous hunt, and post-clear carving hits are ignored. (Not verified on real
  hardware.) The **Hunt statistics** menu section shows **Current hunt (live)** first and
  **Last hunt review** below it, and also provides **Include other hunters & companions**,
  **Write review to log**, and **Clear current stats**.

## Language

Move names default to **Chinese** (`language = zh`, falling back to English automatically if
`dmgtext-name.ttf` is missing or a move has no Chinese name).

To follow the console/emulator system language or force English instead, use
`Name language: Game / English / Chinese` in the Forge menu; the status line below shows the
active language (and the detected game language when set to `Game`).

## Menu language

The Forge menu is shown in **Chinese** by default; untick `中文菜单` (`Chinese menu` in the English
menu) to switch to English. The choice is saved at the end of `custom_damage_text.ini` as
`[menu] menu_language = 0` (English) / `1` (Chinese).

The menu language only changes the menu text. It is independent of the move-name language above
(`Name language`): changing one never changes the other, and popups / move names are not affected.
`Reset to defaults` keeps the menu language.

The Chinese menu uses the bundled `romfs/nativeNX/custom_damage_text/custom-damage-text-cjk.ttf`
(a Noto Sans SC subset, SIL OFL 1.1, licence text in `OFL.txt` next to it), separate from the popup
fonts in `dmgtext/`. If it is missing the menu falls back to English and shows
`Chinese font custom-damage-text-cjk.ttf missing; menu shown in English.`
Chinese menu rendering has **not been verified on hardware**.

## Not compatible with

* The **damage numbers r25** mod (`damage_numbers_capture.nro`) — both hook the same hit path, so
  install only one of them. If the entry points are already hooked by another plugin, this one stays
  inactive and the menu says `Not active`.

## Credits and licence

See `CREDITS.md`, `FONT-PROVENANCE.md` and `FONT-BUILD.json`. The fonts are subsets of Noto Sans SC
Medium (© 2014-2021 Adobe) under the SIL Open Font License 1.1; the full text is in
`LICENSE-Fonts.txt`. `LICENSE-HD-Hunter-Font.txt` applies only to the optional `--native` font
decoding/sampling path.

Game text, HDP data and the hunter-arts table are derived from Monster Hunter Generations Ultimate,
© CAPCOM. Confirm the relevant rights before redistributing game-derived data.

## Uninstall

Delete the `Custom-Damage-Text` folder from the title's mod folder. If you installed an older
build under a different folder name, delete that too so two plugins do not hook the same hit path.
The `custom_damage_text.ini` in your save data (and 0.4.x's `damage_text.ini`) is harmless and can stay.
