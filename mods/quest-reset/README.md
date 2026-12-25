# MHGU 1.4.0 Quest Reset (Forge 2.0.0 plugin)

Applicable versions: **MHGU 1.4.0** (Title ID: `0100770008DD8000`, Build ID: `FB08F1D20FD1204F`, ARM32) and **Forge 2.0.0**.

Forge plugin that replaces the two DeepDuckFantasy text cheats in
[`FB08F1D20FD1204F.txt`](FB08F1D20FD1204F.txt):

| what | how | cheat it replaces |
| --- | --- | --- |
| **Restart quest**: abandon, skip the abandon animation, go back to before departure and depart again automatically; Felyne meal kept | `L + R + Right` (customizable, 1–3 keys) or menu `Restart quest` | `一键重置当前任务 L+R+→` |
| **Return to hub**: abandon the quest immediately, normal return (meal cleared as usual) | `ZL + ZR + Right` (customizable, 1–3 keys) or menu `Return to hub` | `立即放弃任务ZR+ZL+↑` (chord changed from Up to Right) |
| **No save**: `nn::fs::CommitSaveData` returns success without committing | menu checkbox `No save` | (repo's own L+R+Minus/Plus entry) |

## Why the previous build crashed on entering the game

The earlier plugin source (only `game.rs` survived) wrote the meal-hook words
`main+0x38BB20 / 0x38BB2C` directly. A text cheat can do that because dmnt
writes through the debugger; a plugin sees `.text` as read/execute only, so a
plain store is an access violation and the game exits. The plugin now changes
code **only** through Forge 2.0.0's `forge_hook_create` (no `forge_patch_*`),
and exports its own `forge_onLoad` / `forge_onInit` via
`common/forge/plugin_init.rs` (declaring `2.0.0` + `"Quest Reset"`, avoiding
`forge::entry`'s panicking `log::init().expect(...)`).

## Installation

```powershell
python scripts/mod.py build   quest-reset
python scripts/mod.py install quest-reset   # close the game first
```

Installed path: `../Windows-MHGURecomp/mods/Quest-Reset/romfs/nativeNX/plugins/quest_reset.nro`,
plus the Chinese menu font `romfs/nativeNX/quest_reset/quest-reset-cjk.ttf` + `OFL.txt`
(both come from `release/Quest-Reset/`; regenerate them with `scripts/build_menu_font.py`).

**Remove the old text cheats** (`Quest-Reset/cheats/`, the original DeepDuckFantasy
file, any other entry that patches `main+0x38BB20`, `0x38BB2C` or `0x13F0DB4`).
At start-up the plugin checks the original instruction words; if a cheat has
already patched them, the matching feature is disabled and the menu says so
(restart still works, but the meal is then cleared).

## Menu (Forge window → `Quest Reset`)

The section title stays ASCII (`Quest Reset`); the menu itself is shown in Chinese or English
(菜单支持中文 / 英文, **默认中文**), switched by the `中文菜单` / `Chinese menu` checkbox (takes effect
immediately).

| 中文菜单 | English menu | effect |
| --- | --- | --- |
| `启用` | `Enabled` | master switch; off = chords and buttons ignored, No save withdrawn (see below) |
| `中文菜单` | `Chinese menu` | menu language, takes effect immediately (`language` in the ini) |
| `重开任务（回到出发前）` | `Restart quest (back to departure)` | same as the restart chord (hidden while disabled) |
| `回集会所（放弃任务）` | `Return to hub (abandon quest)` | same as the return-to-hub chord (hidden while disabled) |
| `手柄组合键` | `Controller chords` | enable / disable both controller chords |
| `重开组合键：…` / `回集会所组合键：…` | `Restart chord: …` / `Return-to-hub chord: …` | live summary of the active chords (or `无` / `none` when all 3 slots are `-1`) |
| `自定义触发键` | `Customize hotkeys` | collapsible section with 3 key slots for Restart (`重开按键 1..3`) and 3 for Return to hub (`回集会所按键 1..3`), each `-1` = unused or `0..15` (with live `[Key]` badge), plus `恢复默认触发键` / `Reset to defaults`, key legend, and slider input hint |
| `允许任务完成后重置（结算前，放弃完成与奖励）` | `Allow reset after quest clear (before results; discards clear)` | opt-in (**off by default**): allow Restart / Return to hub after quest/subquest clear while still on the quest map (`cQuestScene`, before `sQuestResult`); discards the clear and rewards (see below) |
| `不存档（不写入存档文件）` | `No save (nothing is written to the save file)` | patch / restore the `CommitSaveData` thunk |
| status lines (`正在重开…` / `已拒绝…` / `重开完成…` …) | `Restarting…` / `Refused…` / `Restart finished…` … | last result (refused / restarting / finished / timed out / locked) and the in-flight step (`进行中：…（第 N 步）` / `In flight: … (step N)`) |
| `解锁（仅在任务进行中使用）` | `Unlock (only while in a running quest)` | shown while locked; clears the lock by hand |
| `诊断日志` | `Diagnostic log` | log every step change |
| `改动会自动保存。` | `Changes are saved automatically.` | hint line: settings are written to `savedata:/quest_reset.ini` about 45 frames (~1.5 s at 30 fps) after the last change (not verified on hardware) |

The Forge log stays English (`reset::status_text`); the English menu table repeats those lines
verbatim (a test keeps them equal).

Chinese is drawn with the plugin's own font subset
`romfs/nativeNX/quest_reset/quest-reset-cjk.ttf` (cut from cat-food-lock's Noto Sans SC subset,
TrueType `glyf` outlines, SIL OFL 1.1, ASCII + the characters the menu uses only). If the font is
missing, or the ImGui atlas has not been rebuilt yet, the menu falls back to English (with the ASCII
hint `Chinese font quest-reset-cjk.ttf missing; menu shown in English.` when the file is absent), so
no tofu is drawn. The font module is shared (`common/forge/menu_font.rs`), and so is the subsetter
(`common/mhgu/menu_font.py`); after changing Chinese text in `plugin/src/text.rs` run
`python -B mods/quest-reset/scripts/build_menu_font.py`. **中文显示未实机验证 (Chinese rendering not
verified in game).**

`quest_reset.ini` (`[general]`, integers, written with defaults on first run). Newly added keys are
appended in order; ini files from older versions load as before and missing keys take their defaults.
An unknown `language` value is logged as a warning and the default is used; out-of-range key numbers
(outside `-1..=15`) are logged as a warning and treated as unused (`-1`):

| key | default | meaning |
| --- | --- | --- |
| `enabled` | 1 | master switch |
| `chords` | 1 | controller chords enabled |
| `no_save` | 0 | no-save on at start-up |
| `diagnostic` | 0 | diagnostic log |
| `language` | 1 | menu language: `0` = English, `1` = Chinese (中文) |
| `restart_key1` | 6 (`L`) | restart chord slot 1 (`-1` = none, `0..15` = button) |
| `restart_key2` | 7 (`R`) | restart chord slot 2 (`-1` = none, `0..15` = button) |
| `restart_key3` | 14 (`Right`) | restart chord slot 3 (`-1` = none, `0..15` = button) |
| `hub_key1` | 8 (`ZL`) | return-to-hub chord slot 1 (`-1` = none, `0..15` = button) |
| `hub_key2` | 9 (`ZR`) | return-to-hub chord slot 2 (`-1` = none, `0..15` = button) |
| `hub_key3` | 14 (`Right`) | return-to-hub chord slot 3 (`-1` = none, `0..15` = button) |
| `allow_after_clear` | 0 | allow Restart / Return to hub after quest clear before results (`0` = off, `1` = on) |

Button numbers (matching Forge `Button` and `moon-jump`): `0` A, `1` B, `2` X, `3` Y, `4` L-stick,
`5` R-stick, `6` L, `7` R, `8` ZL, `9` ZR, `10` +, `11` -, `12` Left, `13` Up, `14` Right, `15` Down;
`-1` = none. Setting all three slots of an action to `-1` disables its chord; duplicate slots collapse
to a single button.

With `Enabled` off the plugin stops acting but does not abandon work in
progress: a restart already in flight still runs to the end (and restores the
meal hooks), and the lock after abandon is still tracked, because dropping the
state machine half-way would leave the game stuck. The `chords` / `no_save`
settings are kept and apply again when the switch is turned back on.

A chord fires once, on the frame it becomes complete (holding it does nothing
more; changing key slots re-syncs button state so held menu buttons do not
misfire). If both chords complete on the same frame, restart wins. Requests are refused, with the reason shown in the menu, outside a
running quest (hub, quest still starting, quest failed, results screen; and
post-clear countdown unless `allow_after_clear` is enabled), while a restart is
already in flight, or while **locked** (below).

### Reset after quest clear (opt-in, off by default)

When `allow_after_clear` is enabled (`0` by default), both `Restart quest` and
`Return to hub` are also accepted after a main quest clear or subquest clear
**while the player is still on the quest map (`cQuestScene`)** — i.e., during
the carving / return countdown, the victory stamp / pose, or the fade-out
before `sQuestResult` opens.

- **Guard (`is_cleared_in_quest` + `cQuestScene` mode)**: requires
  `departure+0xA4 != 0` (loaded `rQuestData` pointer, cleared to `0` at
  `main+0x39E188` immediately before switching to `sQuestResult`),
  `departure+0x4C` in `{3, 4}`, and either `(departure+0x50 in {3, 4} && +0x51 == 4)`
  (main quest clear / Harvest Tour) or `(departure+0x50 in {7, 4} && +0x51 == 7)`
  (subquest clear), with `cQuestScene+0xC4` (`S_MODE`) in `{0, 2}`.
  Quest failed (`+0x50 == 5`), already abandoned (`+0x50 == 6`), mid-quest stage
  transitions (`+0x4C == 2, +0x50 == 8, +0x51 == 9, S_MODE == 1`), and the
  results screen (`+0xA4 == 0`) remain refused.
- **Effect (zero extra code hooks)**: writes `departure+0xD0 = 0`,
  `**flow+0x1B88 = 2` (same flow flag written by normal abandon at `main+0x3A945C`),
  `departure+0x51 = 6`, `departure+0x50 = 6`, and clears `cQuestScene+0xBC`
  (`S_TIMER`, signed `i32`) to `0` whenever `S_TIMER > 0` and the scene has not
  yet entered fade-out (`S_MODE == 0`, or `S_MODE == 2` with `S_END_STEP == 0`
  or `S_END_STEP == 1 && S_SUBSTEP <= 2`). For `Restart quest`, Stage 1 keeps
  skipping `S_TIMER` (covering special clear reloads when `departure+0x55` is
  `0xC..=0xF`) until `cQuestScene` reaches fade-out (`S_SUBSTEP >= 3` /
  `S_END_STEP >= 2`) or leaves the quest map (`departure+0xA4 == 0`), then
  hands off to Stage 2 (including DLC restoration and meal keep) unchanged.
- **Clear & reward rollback**: because `departure+0x50 = 6` is set before
  `cQuestScene` transitions into `sQuestResult`, `main+0x3C6180` skips reward
  generation, `main+0x3B123C` skips arena rank, `sQuestResult` state 1
  (`main+0x384FB0`) restores pre-quest item pouch / Zenny / Points (`main+0x3C7234`),
  state 7 (`main+0x385A54`) jumps to state 16, and state 16 (`main+0x38B904`)
  skips clear commits and jumps to `main+0x38BB10` (where the existing meal-keep
  hook preserves Felyne meal on restart).
- **In-RAM clear counter note**: on a normal quest clear (`main+0x3A027C` →
  `main+0x3A0810`), `main+0x526F70` increments in-RAM clear/HR-point counters
  at the moment the quest clears; these are only persisted if the player later
  saves without `No save`.

Reverse-engineering evidence (`extracted/mhgu_1.4.0/nso/main/memory.bin`, verified by `test_quest_reset_plugin.py`):

| symbol / site | offset | evidence |
| --- | --- | --- |
| `cQuestScene::update` (`S_MODE`) | `main+0x69FAD0` | `E59400C4` (`ldr r0, [r4, #0xc4]`): `0` running/watching, `1` mid-quest stage change, `2` end flow (`0x6A11C8`) |
| `cQuestScene::end_flow` (`S_END_STEP`) | `main+0x6A11D4` | `E5940004 E7E71850` (`ubfx r1, r0, #16, #8`, byte `+0x06`): `0` init HUD, `1` countdown/substeps, `2` BGM fade-out → `sQuestResult` |
| `cQuestScene::end_flow` (`S_TIMER`) | `main+0x6A1268` | `E59400BC` … `E3500000 A2400001 A58400BC`: signed `i32` at `+0xBC`, decremented while `>= 0` (stops at `-1`) |
| `cQuestScene::end_substep` (`S_SUBSTEP`) | `main+0x6A16CC` | `E5940004 E1A01C20` (`lsr r1, r0, #24`, byte `+0x07`): `0` carving/return timer, `1` stamp/pose, `2` final wait, `3` fade-out, `4` done |
| `sQuest::end_kind` | `main+0x3AE21C` | maps `departure+0x50` in `3..=9` via table `main+0x162A800` `[1, 1, -1, -1, 1, 2, 2]` |
| `sQuest::cleanup` (`D_A4 = 0`) | `main+0x39E188` | `E58400A4` (`str r0, [r4, #0xa4]`): clears `rQuestData*` right before switching scene to `sQuestResult` |
| `sQuestResult` state 1 / 7 / 16 | `main+0x384FB0` / `0x385A68` / `0x38B914` | `ldrb rX, [r0, #0x50]; cmp rX, #6`: restores pouch/items, skips rewards & clear commits, jumps to `0x38BB10` (before meal-keep hook `0x38BB20`) |
| Normal abandon flow flag | `main+0x3A945C` | `E3011B88 E3A02002`: writes `2` to `**flow+0x1B88` (overwriting quest clear's `4` from `0x3A05E0`) |

### Lock after abandon (hub freeze fix, 2026-11-23)

After `Return to hub` the game is back in the hub but `departure` still reads
`+0x4C == 1`, `+0x50 == 2`, i.e. the "quest running" guard passes. In the
Windows-MHGURecomp test a `Restart` fired in the hub was accepted, wrote the
restart state (`**flow+0x1B88`, `departure+0x4C = 3`, ...) into the hub, never
finished (`a restart is already in flight` from then on) and the game froze.

So `Return to hub`, and a restart that times out, now **lock** both commands.
The plugin records `(quest ptr, departure ptr, departure+0xE0)` and unlocks when

- any of the three changes, or the objects go away (a new quest session), or
- with the same three values, `departure` is seen leaving `1 / 2` and coming
  back to it (the same quest taken again).

A restart that finishes normally (the game clears `quest+0xD68`) does not lock,
so back-to-back restarts still work. While locked the plugin reads the three
values and `departure+0x4C/+0x50` each frame; the log shows `locked: ...` and
`session changed: ...` with the raw values.

### DLC quest restart fix (Event `101xxxx`/`111xxxx` & Challenge `102xxxx`/`112xxxx`, 2026-12-07)

DLC quests (matched by `(quest_id / 1_000_000) % 10 == 1`, e.g. G-rank Event Quest
`1011028` *Bequest Quest* / 简中《冲天怒发去向何处》, client *Badly Injured Hunter*)
are not loaded from romfs at quest departure. When accepted at the counter
(`main+0x784E94` → `main+0x3BA078`), the game copies the quest's raw ARC container
into static buffer `main+0x184E31C` (`+0` `quest_id`, `+4` `arc_size`, `+8..+0x1C00`
raw `"ARC\0"` payload; Challenge DLC also copies `0x800` B to `main+0x184FF1C`)
and stores the `rArchive*` returned by `main+0x3AE90(*G_DLC_MGR)` in
`sQuestSelector+0xD96C` (`mpQuestArchiveFixDL`).

During a quest restart, returning to the hub runs `main+0xFD90` → `DEPART::cleanup`
(`main+0x3AD95C`) → `sQuestSelector::clear_dlc` (`main+0x3B6290`), which releases
`sQuestSelector+0xD96C` and calls `main+0x3AE60` (`FN_DLC_CLEAR`), zeroing the
8-byte headers at `main+0x184E31C` and `main+0x184FF1C` (the ARC payload at `+8..`
remains untouched). Without restoring them, Stage 2 departs with both wiped:
`NowLoading` (`main+0x5C5E74` → `0x3BD96C` → `0x3BA50C` → `0x3BA3C8`) gets `NULL`
from `[sQuestSelector+0xD96C]` and skips updating the quest title/client widgets,
and the quest loader State 3 (`main+0x72D8` / `main+0x8CFC`) calls
`main+0x3AE90(*G_DLC_MGR)`, gets `NULL` because `*(u32*)(main+0x184E31C) == 0`,
and spins forever (infinite hang).

Reverse-engineering evidence (`extracted/mhgu_1.4.0/nso/main/memory.bin`, verified by `test_quest_reset_plugin.py`):

| symbol / site | offset | evidence |
| --- | --- | --- |
| `G_DLC_MGR` | `main+0x184E318` | GOT `main+0x1838DB4`, read by `0x72D8`, `0x3B62B8`, `0x3BA0B0`, `0x3BA0E0` |
| `DLC_FIX_BUF` | `main+0x184E31C` | GOT `main+0x1839468`, zeroed (`+0/+4`) by `0x3AE60`, read by `0x3AE90` (`+8` = `"ARC\0"` `0x00435241`, max size `0x1BF8`) |
| `DLC_CHL_BUF` | `main+0x184FF1C` | GOT `main+0x183946C`, zeroed (`+0/+4`) by `0x3AE60`, populated by `0x3AAE8` for Challenge DLC |
| `Q_DLC_ARC` | `sQuestSelector+0xD96C` | `mpQuestArchiveFixDL`, cleared by `0x3B6290` (`E92D4830 E1A04000 E30D096C E1A05004`), filled by `0x3BA0C4..0x3BA0F0` |
| `FN_DLC_CLEAR` | `main+0x3AE60` | `E59F0020 E3A01000 E79F0000 E5801000 E5801004 E59F0010 E79F0000 E5801000 E5801004 E12FFF1E` |
| `FN_DLC_CREATE_ARC` | `main+0x3AE90` | `E92D4830 E24DD028` (`BL` callers: `0x72E4`, `0x8D08`, `0x3BA0EC`); synchronously creates `rArchive*` (+1 ref) from `DLC_FIX_BUF` |
| `FN_RES_RELEASE` | `main+0x887660` | `E1A01000 E59F0010` (`BL` at `0x3B62AC`, `0x3BA0D4`); releases one `rResource*` reference |

Fix (no extra code hooks required):

- At `forge_onInit`, verify the prologues of `FN_DLC_CREATE_ARC` (`0x3AE90`) and `FN_RES_RELEASE` (`0x887660`).
- At **Stage 0b** (`try_restart`), if `is_dlc_quest(carried)`, validate `DLC_FIX_BUF` (`quest_id == carried`, `size` in `12..=0x1BF8`, magic `"ARC\0"`) and capture the 8-byte headers of `DLC_FIX_BUF` (and `DLC_CHL_BUF` if matching); refuse cleanly if invalid so the plugin never abandons into a hang.
- At **Stage 2** (`stage2`): as soon as `main+0xFD90` / `0xFDC4` zeroes `DLC_FIX_BUF[0]` (hundreds of frames before the hub finishes loading), re-verify `"ARC\0"`, restore `DLC_FIX_BUF` (and `DLC_CHL_BUF`) headers, release any existing `[quest+0xD96C]`, and call `FN_DLC_CREATE_ARC(*G_DLC_MGR)` to repopulate `[quest+0xD96C]`. Restoring this early prevents MHGURecomp's `[vqhub]` (`VillageQuestsInHub` hook on `main+0x3BA50C`) from seeing `NULL` during hub init and loading a loose `loc\quest\questData\questData_XXXXXXX.ext` without `chS`/`chT` GMD (which only live inside the DLC ARC and would otherwise poison `sResource` and make `NowLoading` fall back to English). Right before setting `Q_STEP = 0x0D` / `Q_STATE = 4`, Stage 2 re-verifies the buffer and slot (rolling back and aborting safely in the hub if creation fails).

Verified in game on Windows-MHGURecomp (2026-12-07): DLC event quests (`1011028`, `1011020`) restart cleanly and `NowLoading` displays Chinese quest text (Challenge DLC `102xxxx`/`112xxxx` covered by offline Unicorn replay, not yet verified in game).

## How the restart works

`plugin/src/reset.rs` is a direct port of the cheat's three-stage state machine;
the fields and values are identical:

| stage | guard | effect |
| --- | --- | --- |
| 0b (trigger) | `departure+0x4C == 1`, `+0x50 == 2`, `+0x51 == 0`, `quest+0xD68 == 0`, `quest+0xD65 == 0`, `departure+0xE0 != 0`, `**flow` readable | meal hooks → `nop`, `quest+0xD68 = departure+0xE0`, `quest+0xD65 = 1`, `departure+0xD0 = 600`, `**flow+0x1B88 = 2`, `departure+0x51 = 6`, `+0x50 = 6`, `+0x4C = 3` |
| 1 | step 1, `departure+0x4C == 4`, timer `*(*(main+0x2126498)+0x3830)+0xBC` in `(0, 600]` | timer = 0, step = 2 |
| 2 | step 2, `departure+0xA4/+0x4C/+0x50/+0x51 == 0`, `quest+0x1E0 == 0`, `*(main+0x18979F0)+0x1E0 == 1`, `+0x1E4 == 0x20`, `+0x384 != 0` | step = 13, `obj+0x1E4 = 8`, `obj+0x1E0 = 2`, `quest+0x1E0 = 4` |
| 0a (end) | `quest+0xD68 == 0` (the game cleared it: new quest started) | meal hooks restored |

Differences from the cheat, none game-visible:

- every object and pointer chain is checked with `svcQueryMemory` before use;
- stages 1/2 only advance a restart **this plugin** started, and nothing is read
  from game memory on idle frames;
- the hooks are restored when the restart finishes or after ~5 min (timeout),
  not on every tick;
- `Return to hub` adds a guard (`departure+0x4C == 1`, `+0x50 == 2`) that the
  original `ZR+ZL+↑` entry did not have; the writes are the same
  (`departure+0xD0` u16 = 0, `+0x50` = 6);
- commands are refused while locked after an abandon (see above); the cheats
  had no such state and could fire a restart in the hub.

The save-progress page still appears after a restart (the original cheat does
not skip it either); `No save` makes answering it harmless.

## The two hooked BLs keep the meal

`main+0x38BB20` and `main+0x38BB2C` are two `BL` calls to the 12-byte clear
helper `main+0x4D0070`:

```
ldr r0, [r4]        ; r4 = &main+0x1896C20
bl  main+0x4D31AC   ; r0 += 0x1C   (meal record accessor)
bl  main+0x4D0070   ; clear 12 bytes: object+0x20 .. +0x2B
ldr r0, [r4]
bl  main+0x4D31BC   ; r0 += 0x2C
bl  main+0x4D0070   ; clear 12 bytes: object+0x30 .. +0x3B
```

`main+0x1896C20` is the Felyne-kitchen skill table documented in
[`mods/cat-food-lock/README.md`](../cat-food-lock/README.md); the three meal skill
IDs sit at `object+0x29 .. +0x2B`, inside the first cleared window.

## No save

`nn::fs::CommitSaveData(const char*)` is PLT entry 350 of `main` (index 349 of
694, measured from the first thunk at `main+0x13EFD58`); its thunk is at
`main+0x13F0DB4`:

| address | word | meaning |
| --- | --- | --- |
| `main+0x13F0DB4` | `E28FC604` | `add ip, pc, #0x400000` |
| `main+0x13F0DB8` | `E28CCA47` | `add ip, ip, #0x47000` |
| `main+0x13F0DBC` | `E5BCF7C4` | `ldr pc, [ip, #0x7C4]!` → GOT `0x1838580` |

The GOT slot resolves through `.rel.plt` (at `main+0x1542C5C`) to
`_ZN2nn2fs14CommitSaveDataEPKc`. The five call sites (`main+0x877EA4`,
`0x87818C`, `0x878500`, `0x878FD0`, `0x879244`) are all inside the save manager
(`main+0x877B00 .. 0x879300`). The patch is `mov r0, #0` / `bx lr` / `nop`: the
save path still runs and reports success, nothing is committed.

Ruled out while looking for the save page itself: `main+0x27745C` (all four
call sites nop-ed, page still shown); the `SaveLoadMsg` / `MSG_X044` / `MSG_X026`
hashes are not in `main`; `departure+0x4C == 4` marks the page but `+0x4C` is too
common a struct offset for a static search. A runtime watchpoint is needed and
the yuzu GDB stub drops the connection under one, so that hunt is still open.

## Windows-MHGURecomp (static recompilation port, built-in Forge 2.0.0)

The earlier version used `forge_patch_*` on `main+0x38BB20`, `main+0x38BB2C`, and
`main+0x13F0DB4`, which MHGURecomp ignored (`code patch at main+0x... cannot apply
to recompiled code: ignored`). The plugin now installs two `forge_hook_create`
hooks once at `forge_onInit` and toggles them with atomics (zero `forge_patch_*`):

- **Meal keep (`main+0x38BB20`)**: inline hook inside function `main+0x38B904`
  (no branch in `0x38B904..0x38BCB8` targets `0x38BB20..0x38BB30`). On MHGURecomp,
  `hook_inside` moves `main+0x38B904` to the interpreter/JIT; the 3-instruction A32
  trampoline calls integer-only `quest_reset_meal_dispatch` to run or skip both
  `BL 0x4D0070` meal-clear calls and jumps back to `main+0x38BB30`.
- **No save (`main+0x13F0DB4`)**: entry hook on `CommitSaveData`'s PLT stub. Before
  hooking, `install_commit` reads the already-resolved target from GOT `main+0x1838580`
  (HLE stub on MHGURecomp, `sdk` function on Switch Forge 2.0.0), so forwarding never
  executes relocated PC-relative PLT instructions. Forge's own `forge_fs_unmountSaveData`
  calls `sdk` directly, so plugin `.ini` saves still work while `No save` is enabled.

The port crash `FATAL: no function at 15f1e10` (virtual call at `main+0x6DE78`,
slot `+0x130`, from `main+0xACC94`) logged on 2026-11-23 11:21 happened with
`Quest-Reset` and both text cheats **off**; it is not caused by this plugin.

## Text cheats (reference only)

`scripts/build_quest_reset.py` still generates the cheat port into
`legacy/cheats/FB08F1D20FD1204F.txt`. It is **not** shipped in `release/`:
installed together with the plugin, `L+R+Right` would fire twice and both would
fight over the same code words. It stays as the reference the plugin is tested
against. Gotcha for anyone re-deriving it: `6T0RIor0` (opcode 6) always consumes
two value words regardless of the width nibble.

## Verification

```powershell
& 'D:/Software/miniconda/envs/mh/python.exe' -B mods/quest-reset/scripts/build_quest_reset.py --check
& 'D:/Software/miniconda/envs/mh/python.exe' -B mods/quest-reset/tests/test_quest_reset.py -v
& 'D:/Software/miniconda/envs/mh/python.exe' -B mods/quest-reset/tests/test_quest_reset_plugin.py -v
& 'D:/Software/miniconda/envs/mh/python.exe' -B mods/quest-reset/tests/test_menu_text.py -v
& 'D:/Software/miniconda/envs/mh/python.exe' -B mods/quest-reset/scripts/build_menu_font.py --check
& 'D:/Software/miniconda/envs/mh/python.exe' -B scripts/re/forge_loader_check.py --plugin target/armv7a-none-eabi/release/libquest_reset.so --loader ../Windows-MHGURecomp/mhgurecomp.exe --loader-version 2.0.0
```

- `test_quest_reset.py`: every patched word and global re-checked against the
  1.4.0 `memory.bin`; each cheat stage replayed on upstream yuzu's DMNT VM.
- `test_quest_reset_plugin.py`: `game.rs` / `reset.rs` constants equal the
  cheat builder's and `memory.bin`; no raw store into `.text` and no
  `forge_patch_*` (code only via `forge_hook_create`); no `unwrap/expect/panic`,
  no `forge::entry`; `=2.0.0` pin; `release/` ships only the plugin and it equals
  the freshly built NRO; `try_restart` / `try_hub` both check the lock and
  `try_hub` sets it; `allow_after_clear` defaults to `0` (off); ELF declares
  `2.0.0` + `"Quest Reset"`, has zero VFP/NEON in hook paths, all imports
  present in Forge 2.0.0, all DLC and post-clear addresses/call sites match
  `memory.bin`, and Unicorn end-to-end replay passes for both code hooks, the
  full DLC Event/Challenge/abort restart lifecycle, and post-clear restart/hub
  paths (including opt-in guard, special-clear reload, fade-out, `D_A4` race,
  subquest clear, DLC post-clear, and failure/results/transition refusals).
- `test_menu_text.py`: English / Chinese tables line up (same count, English
  ASCII-only, same ImGui ID after `###`), the English status lines equal
  `reset::status_text`, menu / font wiring, `language` saved and in the autosave
  fingerprint, the font covers every menu character and has `glyf` outlines,
  `release/` copies are in sync, and the NRO embeds the font path.
- Loader check (Forge 2.0.0): plugin declares `2.0.0` + `"Quest Reset"`,
  accepted by `mhgurecomp.exe` (Forge 2.0.0), zero `forge_patch_*` imports,
  all imports present in `mhgurecomp.exe` + `sdk`.

**Not verified in game (未实机验证).** The restart drives the game's own
state machine with the cheat's writes, so it inherits the cheat's behaviour;
whether the plugin now loads without crashing and the restart completes has not
been observed on the emulator yet. Offline single-player only.
