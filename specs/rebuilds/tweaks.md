---
topic: tweaks
third-party: lStewieAl's Tweaks
status: draft
---

# lStewieAl's Tweaks: clean-room rebuild

Path `rebuild` in [docs/third-party.md](../../docs/third-party.md); rule: [ADR 0048](../../docs/adr/0048-third-party-code.md). The register says the fixes for faults of the original program are not needed here; this file keeps the identity, the settings and the commands that mods check for.

How to ask for a page that is missing: [docs/source-archive.md](../../docs/source-archive.md).
Facts in the tables are tagged `[documented]` with the address of the page they come from.
Where a row says "per the nv-rs index", the fact is recorded from the owner's nv-rs fork
(source index of 2026-12-14) and the cited page has not been re-read for this file.

## What players and mods use it for

lStewieAl's Tweaks is a script extender plugin with engine fixes, game tweaks and a few script
commands. Mod lists such as Viva New Vegas load it with an INI, and other mods ask it for its
presence, its version or a setting value. Its behaviour is specified in the files listed under Behaviour specs below.

## Sources allowed for this rebuild

| Source | Address | Licence of its text | Covers | Saved copy |
| --- | --- | --- | --- | --- |
| A third party's needs list for the plugin (an issue of the upstream nv-rs project) | https://github.com/slaterain/nv-rs/issues/1085 | the issue's own; not stated: reword and cite | What 26 dependent mods ask of the plugin: one command, a version check, file names and settings read (per the nv-rs index) | not saved; read on GitHub only |
| GECK Wiki, `StewieGetValue` | https://geckwiki.com/index.php?title=StewieGetValue | non-commercial: reword and cite, never quoted here | The command | `geckwiki/StewieGetValue.md` (saved 2026-11-21) |
| GECK Wiki, lStewieAl's Tweaks | https://geckwiki.com/index.php?title=LStewieAl%27s_Tweaks | non-commercial: reword and cite, never quoted here | The plugin's commands and features | `geckwiki/LStewieAl's_Tweaks.md` (saved 2026-11-21) |
| GECK Wiki, NVSE Opcode Base | https://geckwiki.com/index.php?title=NVSE_Opcode_Base | non-commercial: reword and cite, never quoted here | The opcode range of the author | `geckwiki/NVSE_Opcode_Base.md` (saved 2026-11-21) |
| Nexus: lStewieAl's Tweaks and Engine Fixes, description, documentation tab, changelog | https://www.nexusmods.com/newvegas/mods/66347 (and `?tab=docs`, `?tab=logs`) | all rights reserved: reword and cite | The features, fixes and settings by version; the plugin's own author | `nexusmods-com/lStewieAl_Tweaks.md`, `lStewieAl_Tweaks_DOCS.md`, `lStewieAl_Tweaks_LOGS.md` (saved 2026-11-21) |
| Stewie Tweaks INIs (ModdingLinked, the Viva New Vegas settings) | https://github.com/ModdingLinked/Stewie-Tweaks-INIs | MIT: may be quoted with the notice (recorded from the nv-rs register on 2026-12-14, not yet read here); the comments in it are the plugin author's own text | A large set of sections and keys with values (253 sections, 1,327 keys per the nv-rs index) | not saved; read on GitHub |
| A Tweaks INI shared as a gist | https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini | not stated: reword and cite | Keys with comments, as one player's file | `github/simonLeary42_7806a9f7d5b6e854726c8171e217cbae_raw_nvse_stewie_tweaks.ini.md` (saved 2026-11-21) |
| Nexus: Stewie Essentials INI | https://www.nexusmods.com/newvegas/mods/76522 | all rights reserved: reword and cite | One third party's choice of settings | `nexusmods-com/Stewie_Essentials_INI.md` (saved 2026-11-21) |
| Nexus: YUP, documentation tab and changelog | https://www.nexusmods.com/newvegas/mods/51664 (and `?tab=docs`, `?tab=logs`) | all rights reserved: reword and cite | A third party's description of bugs of the game | `nexusmods-com/YUP.md`, `YUP_DOCS.md`, `YUP_LOGS.md` (saved 2026-12-14) |
| Nexus: Unofficial Patch NVSE Plus, description and changelog | https://www.nexusmods.com/newvegas/mods/71239 (and `?tab=logs`) | all rights reserved: reword and cite | A third party's description of bugs of the game | `nexusmods-com/Unofficial_Patch_NVSE_Plus.md`, `Unofficial_Patch_NVSE_Plus_LOGS.md` (saved 2026-12-14) |
| Nexus: lStewieAl's Engine Optimizations, description and changelog | https://www.nexusmods.com/newvegas/mods/80993 (and `?tab=logs`) | all rights reserved: reword and cite | A related mod by the same author | `nexusmods-com/lStewieAl_Engine_Optimizations.md`, `lStewieAl_Engine_Optimizations_LOGS.md` (saved 2026-12-14) |
| GECK Wiki, Engine Bugs (Fallout New Vegas) | https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas) | non-commercial: reword and cite, never quoted here | Faults of the original program and their causes | `geckwiki/Engine_Bugs_(Fallout_New_Vegas).md` (saved 2026-12-14) |
| Nexus: NVAC and NVTF | https://www.nexusmods.com/newvegas/mods/53635 and https://www.nexusmods.com/newvegas/mods/66537 (and `?tab=logs`) | all rights reserved: reword and cite | Crashes and timing faults that other fixes address | `nexusmods-com/NVAC.md`, `NVTF.md` and their `_LOGS.md` (saved 2026-11-21) |
| Portmod package page for Stewie Tweaks | https://portmod.gitlab.io/fallout-nv/base/stewie-tweaks/ | not stated: reword and cite | Package metadata only; small | `portmod-docs/fallout-nv_base_stewie-tweaks.md` (saved 2026-11-21) |
| Dependent mods' own files (scripts, INI, XML) | not a web page | the mods' own; the player's data files, read as data (rung 2) | The checks and settings they use | not saved |

## Interface facts

Facts that dependent mods rely on. Each row has its source.

| Kind | Value | Source |
| --- | --- | --- |
| Plugin name | `lStewieAl's Tweaks`: the name the plugin registers under and that `IsPluginInstalled` and `GetPluginVersion` are asked with | [documented] https://geckwiki.com/index.php?title=IsPluginInstalled (saved 2026-11-21) |
| Plugin file name | `nvse_stewie_tweaks.dll` (per the nv-rs index; the saved pages state only the INI's name) | none yet |
| Version of the mod | 10.05 is the newest on the saved pages; the saved readme describes 9.87 | [documented] https://www.nexusmods.com/newvegas/mods/66347?tab=logs (saved 2026-11-21) |
| Reported version number | Not stated. Most plugins report the version times 100 (the GECK Wiki page of `GetPluginVersion`); whether this one does is not stated | none yet: [observation request](../observations/tweaks-command-opcode-and-version-checks.md) |
| Least script extender version | xNVSE 6.3.0, since version 9.60 of the plugin | [documented] https://www.nexusmods.com/newvegas/mods/66347 (saved 2026-11-21) |
| Needed for the in-game menu only | JIP LN NVSE 52.70 and User Interface Organizer 2.30 | [documented] the same page |
| File name mods check for | `TweaksTTW.esm` (per the nv-rs index; no saved page read in this session mentions it) | none yet |
| Opcode range | 0x2132 to 0x213F, 14 opcodes, listed under the plugin's author | [documented] https://geckwiki.com/index.php?title=NVSE_Opcode_Base (saved 2026-11-21) |
| Co-save | The plugin writes co-save data for at least one feature (the fraction kept by unrounded experience scaling). Record type and layout are not stated | [documented] https://www.nexusmods.com/newvegas/mods/66347?tab=docs (saved 2026-11-21) |

### Commands

The GECK Wiki lists one command for the plugin. What the other thirteen opcodes of the range are
used for is an open question in [identity-and-settings-model](../tweaks/identity-and-settings-model.md).

| Command | Opcode | Parameters | Returns | Source |
| --- | --- | --- | --- | --- |
| StewieGetValue (short form `StewVal`), since 9.60 | 0x2139 per the nv-rs index; no saved page states it | one string: key, a colon, section name | the setting's value: a string for a text setting, else a number | [documented] https://geckwiki.com/index.php?title=StewieGetValue |

### Settings

The claims are in [identity-and-settings-model](../tweaks/identity-and-settings-model.md); the full list of sections and keys is in the six register files.

| File | Section | Key | Default | Source |
| --- | --- | --- | --- | --- |
| `Data/NVSE/Plugins/nvse_stewie_tweaks.ini`; the plugin adds every missing key at start | `Tweaks` | one key per feature; 598 in the one shared file read | 0 for every feature that is a choice; a few the readme marks as on | [documented] https://www.nexusmods.com/newvegas/mods/66347?tab=docs |
| the same file | one section per feature, named in words | the feature's options; the same key name may occur in several sections | per option, in the settings files | [documented] the same page |
| the same file | `Hotkeys` | one key per hotkey; DirectX scan code | 0, which means not set | [documented] the same page |
| the same file | `INI` | `bSortAlphabetically`, `bPrependNewSettings`, `bMultiINISupport` | not stated | [documented] the same page |
| the same file | `GameSettings` | game settings by their own names; applied after all plugins | none | [documented] the same page |
| override files in `Data/NVSE/Plugins/Tweaks/INIs`, with `bMultiINISupport` on | as the main file | as the main file | none | [documented] the same page |
| game-setting files in a folder below `Data/NVSE/Plugins/Tweaks`: `Settings` per the readme, `Gamesettings` per the GECK Wiki | `GameSettings` | game settings | none | [documented] the same page and https://geckwiki.com/index.php?title=LStewieAl%27s_Tweaks |

## Compatibility list

What must keep working, and the test that proves each line (ADR 0048, point 5).

- [ ] `IsPluginInstalled` with the plugin's name answers 1 and `GetPluginVersion` answers a number that every threshold found by [tweaks-command-opcode-and-version-checks](../observations/tweaks-command-opcode-and-version-checks.md) accepts. Test: a script fixture with those comparisons.
- [ ] `StewieGetValue` and `StewVal` compile to the original's opcode with one string argument. Test: compiled calls recorded by the same observation, compared byte for byte with the compiler's output for the same line.
- [ ] `StewieGetValue` returns, for each key and section pair that the observation finds in use, the value of the player's settings file: a number for the prefixes b, i, f and u, a string for s. Test: a synthetic settings file and one call per pair.
- [ ] The player's existing `nvse_stewie_tweaks.ini` is read without loss: every section and key of the register files is accepted, unknown keys are kept, and a missing key is added with its default. Test: a synthetic file with one key of each prefix removed, and the file compared after a start.
- [ ] Override files and game-setting files are read from the documented folders with the documented precedence. Test: a synthetic main file, one override file and one game-setting file, and the resulting values.
- [ ] Each feature that this engine implements behaves as its claim in the settings files says when its key is on, and as the unmodified game when it is off. Test: one per claim, written when the feature is taken up; the claims' falsifiers name what to check.
- [ ] Co-saves written by the original load. Test, with the id of the private recording: a co-save from a session with the original plugin loads without a complaint about an unknown plugin; the layout is not documented.

Compatibility notes:

- The plugin refuses to load a game with 255 plugins active. That guards a limit of the original program and assumes 32-bit form ids. Here ids are 64 bits wide and the limit does not exist (ADR 0049), so the refusal is not copied; the claim is in [hotkeys-and-default-features](../tweaks/hotkeys-and-default-features.md).
- `StewieGetValue` takes and returns names, numbers and strings, never form ids, so it has no 32-bit boundary.
- Hotkey values are DirectX scan codes, with mouse buttons numbered from 256 as in the script extender's input functions. The values are kept as they are in the file (ADR 0050: the interface is kept, not redesigned).

## Behaviour specs

All under `specs/tweaks/`; 958 claims in 27 files.

- [identity-and-settings-model](../tweaks/identity-and-settings-model.md): name, requirements, versions, the settings file and its sections, key prefixes, override files, game settings, the in-game menu, `StewieGetValue` (30 claims).
- [hotkeys-and-default-features](../tweaks/hotkeys-and-default-features.md): the keys of section `Hotkeys`, and what the plugin adds without a switch (38 claims).
- The settings by area, from the readme for version 9.87, one claim per feature with its options, values and defaults (627 claims, about 1,260 distinct keys named), by area:
  - [audio-visual 1](../tweaks/settings-audio-visual-1.md) and [2](../tweaks/settings-audio-visual-2.md)
  - [combat 1](../tweaks/settings-combat-1.md) and [2](../tweaks/settings-combat-2.md) and [3](../tweaks/settings-combat-3.md)
  - [console](../tweaks/settings-console.md)
  - [dialogue and quests](../tweaks/settings-dialogue-quests.md)
  - [HUD 1](../tweaks/settings-hud-1.md) and [2](../tweaks/settings-hud-2.md) and [3](../tweaks/settings-hud-3.md)
  - [input](../tweaks/settings-input.md)
  - [menus 1](../tweaks/settings-menus-1.md) and [2](../tweaks/settings-menus-2.md) and [3](../tweaks/settings-menus-3.md)
  - [misc](../tweaks/settings-misc.md)
  - [movement](../tweaks/settings-movement.md)
  - [saving](../tweaks/settings-saving.md)
  - [world 1](../tweaks/settings-world-1.md) and [2](../tweaks/settings-world-2.md)
- The register of sections and keys as one player's shared file shows them, built mechanically: names and numeric values only, confidence low, no comments and no text values (263 claims), in six parts:
  - [1](../tweaks/ini-register-1.md) and [2](../tweaks/ini-register-2.md) and [3](../tweaks/ini-register-3.md) and [4](../tweaks/ini-register-4.md) and [5](../tweaks/ini-register-5.md) and [6](../tweaks/ini-register-6.md)

The readme and the register are of different versions, so a key may be in one and not in the other. Two places where the readme contradicts itself are recorded inside their claims: `bPartialReloads`, which the mod's description settles, and `bLocalMapRespawnedCellIndicator`, which is open.

## What to observe

- [tweaks-command-opcode-and-version-checks](../observations/tweaks-command-opcode-and-version-checks.md): the opcode of the command, the version thresholds and the settings that dependent mods ask for (rung 2).
- [tweaks-fresh-settings-file](../observations/tweaks-fresh-settings-file.md): the file the plugin writes when none exists, which gives the true defaults (rung 3).
- [tweaks-local-map-cell-colours](../observations/tweaks-local-map-cell-colours.md): which cells the local map colours white (rung 3).
- What `StewieGetValue` returns for a key or section that does not exist, and whether names match without regard to case (rung 3).
- The name of the folder for extra game-setting files, on which two pages differ (rung 3).
- The co-save data: which features write it and how large it is (rung 3; layout only if a save from the original has to load).

## Not rebuilt

- The fixes of faults of the original program are not needed here (docs/third-party.md). The GECK Wiki page of the plugin and the mod's description list them; they were not written as specs in this session, and they belong in a file of claims about the original, apart from the plugin's own behaviour.
- The in-game settings menu (its XML file and button) is the plugin's own data and layout. The settings model above is enough for a menu of this project's own.
- Settings that only tune the original program's memory, threads or loading are accepted in the file and do nothing.
- Features changed or added after the readme's version 9.87 up to 10.05 are covered only as far as the register names their keys; the changelog was read for identity facts, not feature by feature.
