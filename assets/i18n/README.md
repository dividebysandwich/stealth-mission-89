# Translations

The game's texts, one folder per language (`en`, `fr`, `de`, `es`, `it`, `pl`, `pt-BR`, `ru`, `zh-Hans`, `ja`, `ko`),
in [Fluent](https://projectfluent.org/fluent/guide/) files. They are built into the game
(`crates/stealth-i18n`): no file is read at run time.

- English (`en/`) is the source. A message missing from a language is shown in English.
- `cargo test -p stealth-i18n` checks every language: no English message missing, none
  English does not have, no variable English does not pass.
- `en/briefings.ftl` is written by `python tools/i18n_briefings.py` from the mission
  generator's data (`assets/mission/briefings.json`, `missions.ron`); run it after changing
  them.
- `--lang <code>` starts the game in a language (`--lang pseudo`: English with accents and
  30% longer, to spot untranslated texts and texts that do not fit).

## What stays in English

Like in the real aircraft and in the other flight simulators:

- What the cockpit shows: HUD, MFD and panel labels, lamps, bezel and console buttons.
- Acronyms: HUD, MFD, FLIR, ILS, TACAN, RWR, ECM, IFF, CCIP, CCRP, SAM, AAA, CSAR, HARM, AWACS,
  SEAD, CAP, CAS, SOI, TGP, HSD, HSI, DED, EMV, ...
- Aircraft, weapon, unit and place names.
- The units the avionics show (ft, kt, nm, lbs on the displays).

In tooltips the title stays the cockpit's label when there is one (FLIR, MASTER CAUTION), the
description is translated.

The radio and the intercom are spoken in English too (the voices are English); the message panel
writes each call in the player's language, or in English with the *Radio messages in English*
option (`Settings::radio_language`, which the radio menu follows too). A call is one
`stealth_i18n::Text` for both (`src/radio_text.rs`; `radio.ftl`, `crew.ftl`): what the English
file says is what is heard.

## Keys

Never write a key's letter in a text: the key at the position of QWERTY's Z reads W on AZERTY, and
the player may have bound another. Name its action, in every language:

```
options-example = The radio menu ({ KEY("RadioMenu") }) gives them their orders
```

The game puts in the action's first key, as bound and as the keyboard prints it ("*" on AZERTY),
with no code to write. The names are those of `Action` in `src/input.rs`; `FreeCamera` is the
free camera's fixed keys. The test `no_key_is_written_by_hand` finds the letters left in a text.

## Fonts

- Menus, tooltips, the 2D overlays: egui's Hack (Latin, Greek, Cyrillic), then a subset of
  Noto Sans CJK for the Chinese, Japanese and Korean texts and the players' names
  (`assets/fonts`, `tools/i18n_fonts.py`; run it when a CJK text gains a character, the
  test `cjk_fonts_cover_the_texts` tells).
- The classic HUD and the displays: a 3x5 pixel font, ASCII capitals only: texts there are
  shown in capitals without accents (`stealth_i18n::ascii_upper`).
- The in-flight menu, the kneeboard, the key guide, the radio menu, the message panel: a
  stroke font with the accents of the Latin languages; the other scripts (Greek, Cyrillic,
  Han, kana, hangul) are drawn from the outlines of Hack and the CJK subsets (`src/font.rs`).
  These texts are in the player's language in every script (the `ts!` macro), as are the
  modern HUD's messages (a `stealth_i18n::Text` given to `HudMessages::show`). The other
  texts of the HUDs and displays stay in English where the script is not Latin
  (`stealth_i18n::flight_language`, the `tf!` macro).

## Fluent in short

```
message-id = Text with a { $variable }
    .attribute = Another text of the same message
multi-line =
    First line
    Second line
plural = { $n ->
    [one] { $n } hit
   *[other] { $n } hits
}
```

A line of a multi-line text must not start with `[`, `*` or `.`; braces are written
`{"{"}` and `{"}"}`; a leading or trailing space is written `{" "}`.
