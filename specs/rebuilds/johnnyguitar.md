---
topic: johnnyguitar
third-party: JohnnyGuitar NVSE
status: draft
---

# JohnnyGuitar NVSE: documented interface

Path `port, reviewed` in [docs/third-party.md](../../docs/third-party.md); rule: [ADR 0048](../../docs/adr/0048-third-party-code.md), point 2. A piece that does not pass the reviewer's note is rebuilt from the documented interface. This file with its behaviour specs is the documented interface. It is written from public documentation only: the plugin's source was not read for it.

How to ask for a page that is missing: [docs/source-archive.md](../../docs/source-archive.md).
Facts in the tables are tagged `[documented]` with the address of the page they come from.

## What players and mods use it for

JohnnyGuitar NVSE is a plugin of the script extender that adds script functions, features and repairs of faults of the original game. Mods use its functions for actors, sounds, notes, weather, textures and the interface, and its own event handlers.

Not a source: the plugin's source, its DLL, and any translation of them in another project.

## Sources allowed for this rebuild

| Source | Address | Licence of its text | Covers | Saved copy |
| --- | --- | --- | --- | --- |
| GECK Wiki, the pages of the plugin's functions (359 names in the register) | https://geckwiki.com/index.php?title=Category:Functions_(JohnnyGuitar_NVSE) | non-commercial: reword and cite, never quoted here | Commands and event handlers | `geckwiki/` (saved 2026-11-21) |
| GECK Wiki, NVSE Opcode Base | https://geckwiki.com/index.php?title=NVSE_Opcode_Base | non-commercial: reword and cite, never quoted here | The opcode range | `geckwiki/NVSE_Opcode_Base.md` (saved 2026-11-21) |
| Nexus: JohnnyGuitar NVSE, description and changelog | https://www.nexusmods.com/newvegas/mods/66927 (and `?tab=logs`) | all rights reserved: reword and cite | Requirements, features by version | `nexusmods-com/JohnnyGuitar_NVSE.md`, `JohnnyGuitar_NVSE_LOGS.md` (saved 2026-11-21); the changelog has not been worked through yet |
| The project's README | https://raw.githubusercontent.com/carxt/JohnnyGuitarNVSE/dev/README.md | LGPL-2.1-only, as the README states | What the plugin is, where its documentation lives | `github/carxt_JohnnyGuitarNVSE_dev_README.md` (saved 2026-11-21) |
| Independent Fallout Wiki, the plugin's article | not recorded here; see the saved copy's front matter | not yet read here | Overview | `fallout-wiki/wiki_Mod_JohnnyGuitar_NVSE.md`; not yet read |

## Interface facts

Facts that dependent mods rely on. Each row has its source.

| Kind | Value | Source |
| --- | --- | --- |
| Plugin name | `JohnnyGuitarNVSE` | [documented] see [xnvse-identity-and-load-order](../script/xnvse-identity-and-load-order.md) |
| Opcode range | 0x3100 to 0x35FF, 1280 opcodes | [documented] https://geckwiki.com/index.php?title=NVSE_Opcode_Base (saved 2026-11-21) |
| Needs | The script extender, 6.4.7 or newer; JIP LN NVSE 57.30 when the settings key `bJIPFixes` is on | [documented] https://www.nexusmods.com/newvegas/mods/66927 (saved 2026-11-21) |
| Co-save | Not documented on the pages read so far | none |

### Commands

The commands are too many for a table here. The family specs under Behaviour specs give, per function, the name, the alias, whether it is called on a reference, each parameter with type and whether it is optional, the result and the version where a page states one. No reference page states an opcode.

### Settings

The requirements table of the Nexus page names one key, `bJIPFixes`. The file name, the section and the other keys have not been read from a saved page yet.

## Compatibility list

What must keep working, and the test that proves each line (ADR 0048, point 5).

- [ ] `IsPluginInstalled` and `GetPluginVersion` answer with the name above and a version that dependent mods accept. Test: a script fixture with the thresholds found in the player's mods (rung 2).
- [ ] Every function of the family specs compiles from the same script text to the original's opcode and argument list. Test: compiled calls recorded by an observation request still to be written for this plugin, after the pattern of [xnvse-function-opcodes](../observations/xnvse-function-opcodes.md).
- [ ] The functions marked outdated by the reference still compile and run, since old mods call them. Test: one fixture per such function.

Compatibility notes:

- Functions that take an actor value as a code number use the numbering of the original game.

## Behaviour specs

All under `specs/script/`.

- [johnnyguitar-actors](../script/johnnyguitar-actors.md): actors, actor values, animation state, alternate textures of armour, array helpers, numeric helpers (32 claims).
- [johnnyguitar-events](../script/johnnyguitar-events.md): the plugin's event handlers, their filters and handler arguments (24 claims).
- [johnnyguitar-records](../script/johnnyguitar-records.md): notes and holotapes, books, casinos, factions, encounter zones, quest queries, alarms, hotkey slot, karma title (22 claims).
- [johnnyguitar-versions](../script/johnnyguitar-versions.md): the version that added each function, optional argument and alias, from the Nexus changelog (18 claims; written from a page that names parts of the program, so it waits for a second read).
- [johnnyguitar-sound-and-weather](../script/johnnyguitar-sound-and-weather.md): sounds of forms, media sets, music types, sounds by path, region weather, sky colour (13 claims).
- [johnnyguitar-forms-and-files](../script/johnnyguitar-forms-and-files.md): debugging helpers, dialogue flags, race and armour models, hashes, flags, base effects, interior lighting, the barber menu (20 claims).
- [johnnyguitar-world-and-player](../script/johnnyguitar-world-and-player.md): node distances, velocity, cells, the player's karma, movement and HUD, custom map data, weapon models and VATS data (17 claims).
- [johnnyguitar-markers-shaders-nodes](../script/johnnyguitar-markers-shaders-nodes.md): audio markers, acoustic spaces and encounter zones of cells, the crosshair prompt, related dialogue topics, effect types, effect shaders, editor ids, item effect text, location names, lighting templates, model nodes, navigation meshes, eleven unfinished pages (14 claims).
- [johnnyguitar-particles-radios-sounds-weapons](../script/johnnyguitar-particles-radios-sounds-weapons.md): particle values, the yield timer, armed mines, radios, sounds from files and their stopping, custom statistics, texture file headers, frame time, blocking saves, weapon damage per second, spread, poison, casings, alternate textures, scope overlays, region weather (15 claims).
- [johnnyguitar-ui](../script/johnnyguitar-ui.md): terminal menu entries, the custom map marker and marker icons, world map textures, HUD shudder, menu arrow keys, screen splatters, compass hostiles, system colours, the Pip-Boy, the level-up menu, cinematic and objective text, message icons, hiding items in barter (12 claims).
- [johnnyguitar-camera-idle-markers-misc](../script/johnnyguitar-camera-idle-markers-misc.md): running a script per reference or per actor of a processing level, camera overrides and camera shots, screen positions, idle markers, colour conversion, body part highlights, primitives, land remapping, player movement switches, ingestible effects, equip types, moon phase and other state readers (13 claims).
- [johnnyguitar-second-read](../script/johnnyguitar-second-read.md): changing the time left of a temporary effect, the HUD visibility flags, the test for hostiles nearby (3 claims; the pages touch the inside of the plugin, so this file waits for a second read).
- The register of names: [1](../script/register-johnnyguitar-1.md), [2](../script/register-johnnyguitar-2.md).

Not yet specified: 0 of the 359 register names (counting rule: a name counts when a spec file of this extender other than the version file has a claim about its behaviour or parameters; a name that appears only as a pointer in another function's claim does not. Counted mechanically as: the name's own reference page is cited by such a file). Eleven of them have only an unfinished page behind them and are on the thin list. The changelog is covered in [johnnyguitar-versions](../script/johnnyguitar-versions.md).

Thin spots, where the saved page gives little more than a name: `FaceGenGetNthProperty`, `FaceGenSetNthProperty`, `GetAlphaPropertyValue`, `SetAlphaPropertyValue`, `GetStencilPropertyValue`, `SetStencilPropertyValue`, `IsNiSequenceActive`, `UpdateScenegraph`, `RemoveHighlightedRef`, `SetOnGeneralSubtitleEventHandler`, `SetOnTakeBackItemEventHandler` (unfinished template pages: argument names only), `GetSwitchNodeIndex` (its syntax line is the setter's), `RollCredits`, `SetAutoMove`, `GetTalkingActivatorActor` and the camera shot functions (one sentence each), `IsRadioRefPlaying` (documented as broken).

## Not rebuilt

- The repairs of faults of the original program: the engine does not share the faults, or repairs them from observation.
- Everything about how the original plugin attaches to the original program.
