---
topic: xnvse
third-party: xNVSE
status: draft
---

# xNVSE: clean-room rebuild

Path `rebuild` in [docs/third-party.md](../../docs/third-party.md); rule: [ADR 0048](../../docs/adr/0048-third-party-code.md). Its repository states no licence. The authors' recorded permission is not a licence until the owner decides (see [docs/open-decisions.md](../../docs/open-decisions.md)); until then it counts for nothing.

How to ask for a page that is missing: [docs/source-archive.md](../../docs/source-archive.md).
Facts in the tables are tagged `[documented]` with the address of the page they come from.
Where a row says "per the nv-rs index", the fact is recorded from the owner's nv-rs fork
(source index of 2026-12-14) and the cited page has not been re-read for this file.

## What players and mods use it for

xNVSE is the script extender that nearly every other plugin and many mods build on: it adds script
commands, a richer script language and events. What the engine must offer is its documented
interface. Behaviour is not written here yet. A spec session fills this in (see the brief in [README.md](README.md)). The rebuild is large; a spec session
splits it by topic (commands, events, the language, the plugin interface, the co-save format).

Not a source: the headers and the example plugin sources in the archive's `github/` folder. They
are code from a repository with no licence, and header files are not documentation (research-method,
rung 1). A session that has read them does not write this spec.

## Sources allowed for this rebuild

| Source | Address | Licence of its text | Covers | Saved copy |
| --- | --- | --- | --- | --- |
| GECK Wiki, category of the NVSE functions (558 pages per the nv-rs index), the event handlers (221) and the scripting pages | https://geckwiki.com/index.php?title=Category:Functions_(NVSE) | non-commercial: reword and cite, never quoted here | Commands, events and the script language | `geckwiki/` (saved 2026-11-21); for example `geckwiki/NVSE.md`, `NVSE_Event_Handling.md`, `NVSE_Expressions.md`, `NVSEScript.md`, `NVSE_Config_Options.md`, `NVSE_Error.md` |
| GECK Wiki, NVSE Opcode Base | https://geckwiki.com/index.php?title=NVSE_Opcode_Base | non-commercial: reword and cite, never quoted here | The opcode ranges of the plugins | `geckwiki/NVSE_Opcode_Base.md` (saved 2026-11-21) |
| The xNVSE wiki, and its page on what is new in 6.1 to 6.4 | https://github.com/xNVSE/NVSE/wiki | none stated: reword and cite | Language features by version | `github/xNVSE_NVSE_wiki.md`, `github/xNVSE_NVSE_wiki_xNVSE-6.1,-6.2,-6.3,-6.4_-What's-New.md` (saved 2026-11-21) |
| Nexus: New Vegas Script Extender (NVSE xNVSE), description and changelog | https://www.nexusmods.com/newvegas/mods/67883 (and `?tab=logs`) | all rights reserved: reword and cite | Features by version | `nexusmods-com/xNVSE.md`, `xNVSE_LOGS.md` (saved 2026-11-21) |

## Interface facts

Facts that dependent mods rely on. Each row has its source.

| Kind | Value | Source |
| --- | --- | --- |
| How mods ask for it | `GetNVSEVersion`, `GetNVSERevision` and `GetNVSEBeta`, three whole numbers; the extender is not asked for by a plugin name | [documented] https://geckwiki.com/index.php?title=GetNVSEVersion (saved 2026-11-21) |
| Version dependent mods accept | Not stated as numbers on the pages read. Features carry the versions that added them, from 4 up to 6.4.9, in the family specs | none yet |
| How it starts | `nvse_loader.exe`, or the game's own program once patched for 4 GB; files in the game's root folder | [documented] https://github.com/xNVSE/NVSE (README, saved 2026-11-21) |
| Opcode range | 0x1400 to 0x1FFF, 3072 opcodes; 0x0000 to 0x13FF belong to the game | [documented] https://geckwiki.com/index.php?title=NVSE_Opcode_Base (saved 2026-11-21) |
| Count of documented functions | 600 saved pages carry the reference's category for the extender; the names are in the register files | [documented] the saved pages' category labels, see [register-xnvse-1](../script/register-xnvse-1.md) |
| Log file | `nvse.log`; run-time script errors go there and to the console | [documented] https://geckwiki.com/index.php?title=NVSE_Error (saved 2026-11-21) |
| Co-save | The extender writes a co-save and warns when it grows past a size limit. Layout and file name are not stated on the pages read | [documented] https://geckwiki.com/index.php?title=NVSE_Config_Options (saved 2026-11-21) |

### Commands

The commands are too many for a table here. The family specs under Behaviour specs give, per function,
the name, the short form, whether it is called on a reference, each parameter with type and whether it
is optional, the result and the version that added it. No reference page states an opcode; the request
[xnvse-function-opcodes](../observations/xnvse-function-opcodes.md) asks for them.

### Settings

| File | Section | Key | Default | Source |
| --- | --- | --- | --- | --- |
| `Data/nvse/nvse_config.ini` | `Release` | `bWarnScriptErrors` | 0 | [documented] https://geckwiki.com/index.php?title=NVSE_Config_Options |
| the same file | `Release` | `bAllowScriptsToCrash` | 1 | the same page |
| the same file | `Release` | `bNoSaveWarnings` | 0 | the same page |
| the same file | `Release` | `LogLevel` | 3; 0 is read as 3 | the same page |
| the same file | `Release` | `AlternateUpdate3D` | 0 | the same page |
| the same file | `Logging` | `EnableGameErrorLog`, `bAppendErrorLogs` | 0 and 0 | the same page |
| the same file | `Memory` | `DefaultHeapInitialAllocMB`, `ScrapHeapSizeMB` | 200 (at most 500) and 64 (at most 128) | the same page |
| the same file | `Fixes` | `DisableSCOFfixes` | 0 | the same page |
| the same file | `Tests` | `EnableRuntimeTests` | 0, since 6.2.7 | the same page |

## Compatibility list

What must keep working, and the test that proves each line (ADR 0048, point 5).

- [ ] The three version queries return numbers that the checks in the player's mods accept. Test: thresholds found by reading the mods' scripts as data, and a script fixture with those comparisons.
- [ ] Every function of the family specs compiles from the same script text to the original's opcode and argument list. Test: compiled calls recorded by [xnvse-function-opcodes](../observations/xnvse-function-opcodes.md), compared byte for byte with the compiler's output for the same line.
- [ ] Every function of the family specs returns what its claim says; each claim's falsifier names the check. Test: one script fixture per family, written when the family is implemented.
- [ ] Scripts compiled by the original editor with the extender run unchanged: extender expressions, the loop statements, the compiler override blocks and user-defined functions. Test: synthetic plugins compiled once with the original tools (private fixtures), run here, and their console output compared.
- [ ] `IsPluginInstalled` and `GetPluginVersion` answer for every plugin this project rebuilds with the name and number the original plugin registers. Test: a script fixture per rebuilt plugin.
- [ ] `GetModIndex`, `GetNthModName`, `BuildRef` and `GetSourceModIndex` agree with each other for every plugin of a load order, also beyond 255 plugins. Test: a synthetic load order of 300 plugins.
- [ ] The trait functions reach the same tiles as the original, the faulty old forms included, since the Mod Configuration Menu depends on them. Test: values of [xnvse-templated-tile-paths](../observations/xnvse-templated-tile-paths.md).
- [ ] Co-saves written by the original load. Test, with the id of the private recording: a co-save from a session with the original extender and no plugins loads, and string and array variables of a test script have their values. The layout is not documented; this line waits for a recording.
- [ ] The settings file `nvse_config.ini` is read with the keys and defaults above. Test: a synthetic file per key.

Compatibility notes:

- Load-order places pass through scripts as plain numbers, and 255 means "not loaded" in `GetModIndex`. The documented interface assumes at most 255 plugins and 32-bit form ids. Here places and ids are wide (ADR 0049); the claims and the open question are in [xnvse-identity-and-load-order](../script/xnvse-identity-and-load-order.md).
- Format strings print a form id as eight hexadecimal digits in the original. Here an id may be wider; see [xnvse-string-formatting](../script/xnvse-string-formatting.md).
- Sample output on two pages shows run-time-made references with ids that start with FF. Scripts must not depend on that prefix; the claims are in [xnvse-arrays-4](../script/xnvse-arrays-4.md) and [xnvse-inventory-refs](../script/xnvse-inventory-refs.md).
- Key numbers are DirectX scan codes and stay the script-facing names of keys on every platform (ADR 0050); see [xnvse-input](../script/xnvse-input.md).
- `GetFalloutDirectory` returns a Windows path in the original; see [xnvse-paths-and-logs](../script/xnvse-paths-and-logs.md).

## Behaviour specs

All under `specs/script/`. The family files hold 1033 claims on all 600 names of the register.

- [xnvse-identity-and-load-order](../script/xnvse-identity-and-load-order.md): starting, supported releases, opcode ranges, version and plugin queries with the documented plugin names, load-order functions, the two once-per-script flags, the settings file, run-time errors (45 claims).
- [xnvse-expressions](../script/xnvse-expressions.md): every operator with its precedence level, what the logical operators return, array and string comparison, the compiler override (30 claims).
- [xnvse-loops-and-language](../script/xnvse-loops-and-language.md): while and foreach, break and continue, the features of 6.1.0, the second script language (28 claims).
- Arrays, 70 functions, 144 claims: [1](../script/xnvse-arrays-1.md) the model and construction, [2](../script/xnvse-arrays-2.md) size, keys, search, change, sort, [3](../script/xnvse-arrays-3.md) functions that take functions, Eval, Let, TypeOf, references in cells, [4](../script/xnvse-arrays-4.md) arrays of game data.
- Strings, 104 claims: [1](../script/xnvse-strings-1.md) the string variable and the functions on it, [2](../script/xnvse-strings-2.md) conversions, characters, names, [3](../script/xnvse-strings-3.md) derived strings, regular expressions, setting names.
- [xnvse-string-formatting](../script/xnvse-string-formatting.md): format strings of the game and the extenders (23 claims).
- [xnvse-ui](../script/xnvse-ui.md): the trait path, the trait functions old and new, list sorting, menu keys, messages, stacked references (38 claims).
- [xnvse-input](../script/xnvse-input.md): key and control numbering, queries, blocking, faked presses, bindings (40 claims).
- [xnvse-ini](../script/xnvse-ini.md): the game's own INI settings from scripts (13 claims).
- [xnvse-paths-and-logs](../script/xnvse-paths-and-logs.md): model, icon and texture paths, files in the game folder, debug mode (32 claims).
- [xnvse-scripts-and-variables](../script/xnvse-scripts-and-variables.md): scripts as forms, compiling from and to text files, variables by name (35 claims).
- Event handlers, 92 claims: [1](../script/xnvse-events-1.md) the handler model, registration, filters, priorities, [2](../script/xnvse-events-2.md) the event names with their arguments, [3](../script/xnvse-events-3.md) user-defined functions and their call.
- [xnvse-inventory-refs](../script/xnvse-inventory-refs.md): inventory references and the functions on them (33 claims).
- The register of names, built mechanically from the saved pages' category labels: [1](../script/register-xnvse-1.md) and [2](../script/register-xnvse-2.md) (57 claims, 600 names).

- [xnvse-math](../script/xnvse-math.md): rounding, powers, random numbers, vectors and quaternions in their old and new forms (31 claims).
- [xnvse-bits](../script/xnvse-bits.md): single bits, shifts, whole masks, and the flag masks of forms, actors, eyes, hair and equipment (31 claims).
- [xnvse-debugging](../script/xnvse-debugging.md): console printing, console echo and output file, assertions, documentation dumps, validity checks, console commands as functions (35 claims).
- [xnvse-scheduling](../script/xnvse-scheduling.md): calls after a delay, for a time, while or when a condition holds, and the condition form of a call (19 claims).
- Weapon fields, 104 claims: [1](../script/xnvse-weapons-1.md) shared rules, damage, ammunition, [2](../script/xnvse-weapons-2.md) range, accuracy, animation and timing, [3](../script/xnvse-weapons-3.md) type, requirements, flags, rumble, weapon mods.
- [xnvse-equipment](../script/xnvse-equipment.md): equipped items, loaded ammunition, armour fields (16 claims).
- [xnvse-items](../script/xnvse-items.md): item condition and value, playable and quest-item flags, owned items, hotkeys, tokens, base forms and clones (32 claims).
- [xnvse-form-lists](../script/xnvse-form-lists.md): reading and changing form lists (15 claims).
- [xnvse-cells-and-references](../script/xnvse-cells-and-references.md): scans of references, grids, cells, doors, keys, owners, the crosshair (31 claims).
- [xnvse-actors](../script/xnvse-actors.md): race, class, eyes, hair, body values, package lists and package fields, animation lists (30 claims).
- [xnvse-factions-perks-quests](../script/xnvse-factions-perks-quests.md): factions and ranks, perks, quest objectives, game settings, player controls per mod, mod-local data, generic lists, labels (32 claims).

Every name of the register is now named by a family file. Thin spots, where the saved page gives little
more than a name: `GetNthPackage`, `SetNthPackage`, the four animation-list functions, `GetWeaponCanUseAmmo`.

## What to observe

- [xnvse-function-opcodes](../observations/xnvse-function-opcodes.md): opcode and compiled argument list per function (rung 2).
- [xnvse-templated-tile-paths](../observations/xnvse-templated-tile-paths.md): the fault of the old trait functions that the Mod Configuration Menu depends on (rung 3).
- [xnvse-event-handler-first-and-last](../observations/xnvse-event-handler-first-and-last.md): which handler the two priority tests call first and last (rung 3).
- The numbers the three version queries return for the current release, and the thresholds mods use (rung 2 for the thresholds, rung 3 for the numbers).
- The co-save: file name, what is stored for string and array variables, and when the size warning fires (rung 3).
- The open questions at the end of each family file; most are one script fixture each on rung 3.

## Not rebuilt

- The loader program and everything about how the original extender attaches to the original program. This engine is its own program and offers the script interface directly.
- The settings of sections `Memory` and `Fixes` are read and do nothing: they tune or repair the original program.
- The plugin interface for native plugins (DLLs) is not part of this rebuild; ADR 0048 gives each third-party plugin its own path.
- The editor side: the extended script compiler inside the original editor. Scripts arrive compiled; compiling at run time (console, `CompileScript`, nameless functions in text) is a separate task and is only described in [xnvse-scripts-and-variables](../script/xnvse-scripts-and-variables.md).
