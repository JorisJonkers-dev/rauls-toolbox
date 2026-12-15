---
topic: showoff
third-party: ShowOff xNVSE
status: draft
---

# ShowOff xNVSE Plugin: documented interface

Path `rebuild` in [docs/third-party.md](../../docs/third-party.md); rule: [ADR 0048](../../docs/adr/0048-third-party-code.md), point 4. Its repository states no licence. This file with its behaviour specs is the documented interface. It is written from public documentation only: the plugin's source was not read for it.

How to ask for a page that is missing: [docs/source-archive.md](../../docs/source-archive.md).
Facts in the tables are tagged `[documented]` with the address of the page they come from.

## What players and mods use it for

ShowOff xNVSE is a plugin of the script extender that adds script functions: named timers on forms, INI and JSON files held in memory, seeded random numbers, matrices, calculated values of actors and items, and event handlers. Interface mods and gameplay mods call them.

Not a source: the plugin's source, its DLL, and any translation of them in another project.

## Sources allowed for this rebuild

| Source | Address | Licence of its text | Covers | Saved copy |
| --- | --- | --- | --- | --- |
| GECK Wiki, the pages of the plugin's functions (173 names in the register) | https://geckwiki.com/index.php?title=Category:Functions_(ShowOff_NVSE) | non-commercial: reword and cite, never quoted here | Commands and event handlers | `geckwiki/` (saved 2026-11-21) |
| GECK Wiki, NVSE Opcode Base | https://geckwiki.com/index.php?title=NVSE_Opcode_Base | non-commercial: reword and cite, never quoted here | The opcode range | `geckwiki/NVSE_Opcode_Base.md` (saved 2026-11-21) |
| Nexus: ShowOff xNVSE Plugin, description and changelog | https://www.nexusmods.com/newvegas/mods/72541 (and `?tab=logs`) | all rights reserved: reword and cite | Requirements, features by version | `nexusmods-com/ShowOff_xNVSE.md`, `ShowOff_xNVSE_LOGS.md` (saved 2026-11-21); the changelog has not been worked through yet |
| The project's README | https://raw.githubusercontent.com/Demorome/Showoff-NVSE/main/README.md | none stated: reword and cite | Overview | `github/Demorome_Showoff-NVSE_main_README.md` (saved 2026-11-21); not yet worked through |
| Independent Fallout Wiki, the plugin's article | not recorded here; see the saved copy's front matter | not yet read here | Overview | `fallout-wiki/wiki_Mod_ShowOff_xNVSE_Plugin.md`; not yet read |

## Interface facts

Facts that dependent mods rely on. Each row has its source.

| Kind | Value | Source |
| --- | --- | --- |
| Plugin name | `ShowOffNVSE Plugin` | [documented] see [xnvse-identity-and-load-order](../script/xnvse-identity-and-load-order.md) |
| Version number | The version times 100: version 1.80 reports 180 | [documented] the same file |
| Opcode range | 0x3C93 to 0x3D74, 226 opcodes | [documented] https://geckwiki.com/index.php?title=NVSE_Opcode_Base (saved 2026-11-21) |
| Needs | The script extender, 6.3.0 or newer | [documented] https://www.nexusmods.com/newvegas/mods/72541 (saved 2026-11-21) |
| Co-save | The plugin stores data with the save, since a function exists that clears it and timers come in a permanent class. The layout is not documented | [documented] https://geckwiki.com/index.php?title=AuxTimerStart (saved 2026-11-21); the page of the clearing function has not been read yet |
| Files it writes | INI files under `Data/Config/`; JSON files and folders at paths relative to the game folder | [documented] https://geckwiki.com/index.php?title=SetINIValue_Cached, https://geckwiki.com/index.php?title=WriteToJSON (saved 2026-11-21) |

### Commands

The commands are too many for a table here. The family specs under Behaviour specs give, per function, the name, the alias, whether it is called on a reference, each parameter with type and whether it is optional, the result and the version where a page states one. No reference page states an opcode.

### Settings

No settings file of the plugin has been read from a saved page yet.

## Compatibility list

What must keep working, and the test that proves each line (ADR 0048, point 5).

- [ ] `IsPluginInstalled` and `GetPluginVersion` answer with the name above and a version that dependent mods accept. Test: a script fixture with the thresholds found in the player's mods (rung 2).
- [ ] Every function of the family specs compiles from the same script text to the original's opcode and argument list. Test: compiled calls recorded by an observation request still to be written for this plugin, after the pattern of [xnvse-function-opcodes](../observations/xnvse-function-opcodes.md).
- [ ] INI files under `Data/Config/` written by the original are read with the same sections, keys, values and comments, and files written here are read by the original. Test: synthetic files per value kind.
- [ ] JSON files with form strings written by the original resolve to the same forms. Test: a synthetic file per value kind.
- [ ] Co-saves written by the original load. Test, with the id of the private recording: none yet; the layout is not documented.

Compatibility notes:

- Form strings in JSON files carry a plugin file name and a form id without the load order part; see the note in [showoff-timers-and-files](../script/showoff-timers-and-files.md).
- File functions take Windows-style paths relative to the game folder.

## Behaviour specs

All under `specs/script/`.

- [showoff-timers-and-files](../script/showoff-timers-and-files.md): auxiliary timers and their handlers, cached INI files, JSON files, folders (33 claims).
- [showoff-versions](../script/showoff-versions.md): the version that added each function and event, from the Nexus changelog (13 claims; written from a page that shows addresses of the program, none recorded, so it waits for a second read).
- [showoff-actors](../script/showoff-actors.md): base flags, weapon jams, weight, limbs, equipment masks, night, dialogue strings, explosions, radiation data, the corner message handler (21 claims).
- [showoff-misc](../script/showoff-misc.md): item values, ammo names, removing items and list entries, easing, matrices, temporary ownership and factions, the level-up menu, fast travel, the pause menu, weapon flags, disabling (29 claims).
- [showoff-actors-and-conditions](../script/showoff-actors-and-conditions.md): creature values, equipment weight and unequipping, melee and ranged tests, actor counts, hit location and VATS conditions (14 claims).
- [showoff-actors-items-random](../script/showoff-actors-items-random.md): actor value names, action point costs, forced stagger and recoil, equipped items and broken items, enable parents, challenge progress, compass targets, debugging helpers, explosion hit damage, hotkey icons, adding arrays and lists to form lists, seeded random numbers and easing, player state, projectile drawing and tracers, highlights, three pages without content (17 claims).
- [showoff-second-read](../script/showoff-second-read.md): pickpocketing equipped items (1 claim; the page touches the inside of the plugin, so this file waits for a second read).
- The register of names: [register-showoff](../script/register-showoff.md).

Not yet specified: 0 of the 173 register names (counting rule: a name counts when a spec file of this extender other than the version file has a claim about its behaviour or parameters; a name that appears only as a pointer in another function's claim does not. Counted mechanically as: the name's own reference page is cited by such a file). The plugin's changelog is covered in [showoff-versions](../script/showoff-versions.md).

Thin spots, where the saved page gives little more than a name: `GetActorFadeState`, `GetCalculatedActorSpread`, `IsFormLoading` (pages marked incomplete, with an empty syntax line), `PlaceAtReticleAlt` (syntax and one sentence), `SetIsPCAMurderer` (one sentence).

## Not rebuilt

- Everything about how the original plugin attaches to the original program.
