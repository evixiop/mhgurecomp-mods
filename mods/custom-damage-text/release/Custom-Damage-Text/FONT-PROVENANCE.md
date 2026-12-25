# Font Provenance

This build includes `dmgtext-name.ttf` and `dmgtext-num.ttf`, two subsets of
**Noto Sans SC Medium** made from `plugin/assets/NotoSansSC-Medium.otf`.
The source font is copyright © 2014-2021 Adobe and licensed under the SIL Open
Font License, Version 1.1; the full text is in `LICENSE-Fonts.txt`.

The name font contains 611 characters (961 glyphs), the digit font covers all
95 printable ASCII characters (431 glyphs). `FONT-BUILD.json` records the source
and output SHA-256 hashes, coverage and family names. The plugin's font paths are
fixed to `.ttf`, so the subset keeps that extension even though the source has
OpenType/CFF outlines; Dear ImGui's stb_truetype handles both CFF and TrueType
outlines.

## Rebuilding

The subset is produced by `scripts/dmgtext_font.py` in the source workspace:

```powershell
python scripts/dmgtext_font.py plugin/assets/NotoSansSC-Medium.otf --install
python scripts/dmgtext_font.py --check
```

`--native` still exists for generating fonts from the user's locally extracted
MHGU GFD/TEX resources (see `LICENSE-HD-Hunter-Font.txt` for the adapted
decoder's MIT notice), but this release does not contain game-derived font
artwork. Do not redistribute locally generated native fonts without confirming
the relevant rights with CAPCOM.

## Chinese menu font

`romfs/nativeNX/custom_damage_text/custom-damage-text-cjk.ttf` is used only by the Forge menu
and is unrelated to the popup fonts above. It is a further subset (207 characters: the 95
printable ASCII characters plus the Chinese menu text in `plugin/src/text.rs`) of the Noto Sans
SC subset committed with the cat-food-lock mod, with TrueType (`glyf`) outlines. Same licence
(SIL OFL 1.1); the full text is in `romfs/nativeNX/custom_damage_text/OFL.txt`. Rebuild with
`python -B scripts/build_menu_font.py` (`--check` verifies coverage and the release copy).
