---
topic: jip-ln
third-party: JIP LN NVSE
status: draft
---

# JIP LN NVSE: documented interface

Path `port, reviewed` in [docs/third-party.md](../../docs/third-party.md); rule: [ADR 0048](../../docs/adr/0048-third-party-code.md), point 2. A piece that does not pass the reviewer's note is rebuilt from the documented interface, and this file with its behaviour specs is that interface. It is written from public documentation only: the plugin's source was not read for it.

How to ask for a page that is missing: [docs/source-archive.md](../../docs/source-archive.md).
Facts in the tables are tagged `[documented]` with the address of the page they come from.

## What players and mods use it for

JIP LN NVSE is a plugin of the script extender that adds more than a thousand script functions, repairs faults of the original game and restores features. Nearly every larger mod list has it; the menus of the Mod Configuration Menu and of lStewieAl's Tweaks are built on its interface functions.

Not a source: the plugin's source, its DLL, and any translation of them in another project.

## Sources allowed for this rebuild

| Source | Address | Licence of its text | Covers | Saved copy |
| --- | --- | --- | --- | --- |
| GECK Wiki, the pages of the plugin's functions (1038 names in the register, also the ones the reference credits to the Lutana plugin) | https://geckwiki.com/index.php?title=Category:Functions_(JIP) | non-commercial: reword and cite, never quoted here | Commands and event handlers | `geckwiki/` (saved 2026-11-21) |
| GECK Wiki, NVSE Opcode Base | https://geckwiki.com/index.php?title=NVSE_Opcode_Base | non-commercial: reword and cite, never quoted here | The opcode range | `geckwiki/NVSE_Opcode_Base.md` (saved 2026-11-21) |
| Nexus: JIP LN NVSE Plugin, description and changelog | https://www.nexusmods.com/newvegas/mods/58277 (and `?tab=logs`) | all rights reserved: reword and cite | Features by version | `nexusmods-com/JIP_LN_NVSE.md`, `JIP_LN_NVSE_LOGS.md` (saved 2026-11-21); the changelog has not been worked through yet |
| Independent Fallout Wiki, the plugin's article | not recorded here; see the saved copy's front matter | not yet read here | Overview | `fallout-wiki/wiki_Mod_JIP_LN_NVSE_Plugin.md`; not yet read |

## Interface facts

Facts that dependent mods rely on. Each row has its source.

| Kind | Value | Source |
| --- | --- | --- |
| Plugin name | `JIP NVSE Plugin` | [documented] see [xnvse-identity-and-load-order](../script/xnvse-identity-and-load-order.md) |
| Version dependent mods accept | A number with a fraction: version 57.30 reports 57.30. lStewieAl's Tweaks asks for 52.70 for its menu | [documented] the same file; [identity-and-settings-model](../tweaks/identity-and-settings-model.md) |
| Old version query | `GetLNVersion`, also `GetJIPLNVersion`, always returns 0 now | [documented] https://geckwiki.com/index.php?title=GetLNVersion (saved 2026-11-21) |
| Opcode range | 0x2200 to 0x2FFF, 4096 opcodes; `GetNVSEVersionFull` sits on an unused opcode of the base game instead | [documented] https://geckwiki.com/index.php?title=NVSE_Opcode_Base, https://geckwiki.com/index.php?title=GetNVSEVersionFull (saved 2026-11-21) |
| Needs | The script extender | [documented] https://www.nexusmods.com/newvegas/mods/58277 (saved 2026-11-21) |
| Co-save | The plugin stores data with the save: script variables added at run time, linked references, permanent auxiliary variables and reference-keyed arrays. The layout is not documented | [documented] https://geckwiki.com/index.php?title=ClearJIPSavedData (saved 2026-11-21) |
| Files it writes | `Mod Logs/<plugin file name>.log` in the game folder; INI files under `Data/Config/` | [documented] https://geckwiki.com/index.php?title=ModLogPrint, https://geckwiki.com/index.php?title=GetINIString (saved 2026-11-21) |

### Commands

The commands are too many for a table here. The family specs under Behaviour specs give, per function, the name, the short form, whether it is called on a reference, each parameter with type and whether it is optional, the result and the version where a page states one. No reference page states an opcode.

### Settings

| File | Section | Key | Default | Source |
| --- | --- | --- | --- | --- |
| `Data/NVSE/Plugins/jip_nvse.ini` | not stated | `bIgnoreDTDRFix`, `bEnableFO3Repair`, `bEnableBigGunsSkill`, `bProjImpactDmgFix`, `bGameDaysPassedFix`, `bHardcoreNeedsFix`, `bNoFailedScriptLocks`, `bDoublePrecision`, `bQttSelectShortKeys`, `bMultiProjectileFix`, `bLocalizedDTDR`, `bVoiceModulationFix`, `bSneakBoundingBoxFix`, `bEnableNVACAlerts`, `bLoadScreenFix`, `bNPCWeaponMods`, `bCreatureSpreadFix`, `uNPCPerks` | not stated | [documented] https://geckwiki.com/index.php?title=SetOptionalPatch (saved 2026-11-21); what each does is in [jip-utility](../script/jip-utility.md) |

## Compatibility list

What must keep working, and the test that proves each line (ADR 0048, point 5).

- [ ] `IsPluginInstalled` and `GetPluginVersion` answer with the name above and a version that dependent mods accept. Test: a script fixture with the thresholds found in the player's mods (rung 2).
- [ ] Every function of the family specs compiles from the same script text to the original's opcode and argument list. Test: compiled calls recorded by an observation request still to be written for this plugin, after the pattern of [xnvse-function-opcodes](../observations/xnvse-function-opcodes.md).
- [ ] The interface functions reach the same tiles as the original, the short path form with an id included, since the menus of the Mod Configuration Menu and of lStewieAl's Tweaks use them. Test: a synthetic menu tree and one fixture per path form.
- [ ] INI files under `Data/Config/` written by the original are read with the same sections, keys and values, and files written here are read by the original. Test: synthetic files per value kind.
- [ ] Strings from `RefToString` made by the original resolve here. Test: waits for the layout (open question in [jip-ini-and-files](../script/jip-ini-and-files.md)).
- [ ] Co-saves written by the original load. Test, with the id of the private recording: none yet; the layout is not documented.
- [ ] The settings file `jip_nvse.ini` is read with the keys above. Test: a synthetic file per key.

Compatibility notes:

- Load-order places are numbers that fit one byte in the documented interface. Here they are wide (ADR 0049); see the note in [jip-ini-and-files](../script/jip-ini-and-files.md).
- File functions take Windows-style paths relative to the game folder or its Data folder. Both slash directions are documented as accepted.
- `GetIsLAA` asks about a property of the original program; see [jip-utility](../script/jip-utility.md).

## Behaviour specs

All under `specs/script/`.

- [jip-ui-1](../script/jip-ui-1.md): component paths, injected components, templates, text traits, the highlighted component, clicks, the cursor, animated traits (18 claims).
- [jip-ui-2](../script/jip-ui-2.md): the active menu and its items, barter, recipes, messages, input boxes, colours and fonts, menu event handlers (34 claims).
- [jip-ini-and-files](../script/jip-ini-and-files.md): INI files of mods, folders, text and array files, plugins and forms (33 claims).
- [jip-utility](../script/jip-utility.md): numbers, regular expressions, string settings, console access, version checks, optional patches, the main-loop callback (27 claims).
- [jip-auxiliary-variables](../script/jip-auxiliary-variables.md): auxiliary variables on forms and reference-keyed arrays (27 claims).
- [jip-scripts-and-events](../script/jip-scripts-and-events.md): disabling scripts and blocks, added variables, waiting, script text run at run time, event handlers (24 claims).
- [jip-input-and-math](../script/jip-input-and-math.md): controller state, disabled and faked input, held controls, mouse limits, fast trigonometry and distances (21 claims).
- [jip-inventory](../script/jip-inventory.md): adding, removing, dropping and equipping items, base containers, item references, values and the unique mark (33 claims).
- [jip-hotkeys](../script/jip-hotkeys.md): the player's hotkeys (6 claims).
- [jip-miscellaneous-1](../script/jip-miscellaneous-1.md): game state, time, hardcore needs, the player, the reticle, gravity, navigation meshes (27 claims).
- [jip-miscellaneous-2](../script/jip-miscellaneous-2.md): forms, loaded-type lists, idle animations, textures, worldspace flags, condition penalties, key and control handlers (24 claims).
- [jip-actors-1](../script/jip-actors-1.md) to [jip-actors-6](../script/jip-actors-6.md): the actor functions: effects, appearance, limbs, detection, movement and processing levels (21 claims); velocity, perks, combat information, creature data (18); equipment, factions, falling and the hit being processed (21); perks, state checks, service flags, base values (21); setters, pushing, models, combat exclusions (22); event handlers, perk ranks, races, speed, travel (22).
- [jip-actors-teammate-health](../script/jip-actors-teammate-health.md): the teammate health toggle (1 claim; written from a page that describes the plugin's own working, so it waits for a second read).
- [jip-script-runner](../script/jip-script-runner.md): the script runner: folder, prefixes, limits, reaching forms from it (10 claims).
- [jip-versions-1](../script/jip-versions-1.md) to [jip-versions-4](../script/jip-versions-4.md) and [jip-version-changes](../script/jip-version-changes.md): the version that added each function, optional argument, alias and optional patch, from the Nexus changelog (120 version claims, 18 change claims).
- [jip-ai-activator-ammo-armor](../script/jip-ai-activator-ammo-armor.md): AI package flags, activators, carry weight rate, ammo effects, ammo, animation sequences, armour (21 claims).
- [jip-body-part-casino](../script/jip-body-part-casino.md): body-part data, casinos (10 claims).
- [jip-cell](../script/jip-cell.md): cells, water, buffering, moving and placing, cell events (11 claims).
- [jip-challenge-class-climate](../script/jip-challenge-class-climate.md): challenges, classes, climates (9 claims).
- [jip-combat-destruction-explosions](../script/jip-combat-destruction-explosions.md): firing a weapon from a node, combat styles, the crosshair list condition, deprecated names, destruction data, encounter zone flags, key and control handlers by event name, explosions, extra data on references, faction reputation, form flags, active effects, game settings (20 claims).
- [jip-effects](../script/jip-effects.md): effect entries of ingestibles, object and actor effects, effect and base effect flags, addiction, poison and magazine tests, actor effects, the unarmed effect, casting with a caster, temporary effects (14 claims).
- [jip-globals-grass-imagespace-impact](../script/jip-globals-grass-imagespace-impact.md): global variables and references kept in them, grass, image spaces and their modifiers, impact data and sets, keywords (12 claims).
- [jip-land-leveled-light-loadscreen-lock](../script/jip-land-leveled-light-loadscreen-lock.md): land textures and their grasses, leveled lists with their short names, lights, radius, loading screens, locked-out states and keys (16 claims).
- [jip-map-markers-raycasts-perks](../script/jip-map-markers-raycasts-perks.md): map markers, ray casts from nodes and from points, names of forms and references, perk levels, flags and entries with the entry point codes (9 claims).
- [jip-projectiles](../script/jip-projectiles.md): projectile base forms, values of projectiles in flight, mines and detonation timers, the impact handler (9 claims).
- [jip-quests-radio-terminals](../script/jip-quests-radio-terminals.md): quests, quest flags, objectives and their targets, radio references, terminal locks and password notes, session time, VATS targets, ash piles from a custom activator, picking from a list (11 claims).
- [jip-recipes-and-sounds](../script/jip-recipes-and-sounds.md): recipe inputs, outputs, skill, category, recipes of an item; sound flags, traits, source files, pick-up sounds, playing and stopping, music state, volumes (13 claims).
- [jip-textures-water-weather-worldspace](../script/jip-textures-water-weather-worldspace.md): texture sets, water types and their traits, weather forms, colours and textures, wind, lightning, the transition time override, world spaces (11 claims).
- [jip-weapons](../script/jip-weapons.md): calculated damage, on-hit setting, critical flags, impulses, fire delay, VATS effect, impact data set, embedded weapons, models, sounds, mod slots (8 claims).
- [jip-references-1](../script/jip-references-1.md): attached models, lines, extra cameras and interface parts, primitives, reference map markers, model blocks read, collision properties, velocities, contact tests, editor positions, enable children and linked children, the crosshair at any range, interaction state (14 claims).
- [jip-references-2](../script/jip-references-2.md) and [jip-references-3](../script/jip-references-3.md): model blocks read and changed, inserted nodes, sizes, reference flags, animation tests, moving and pushing, the extra camera projection; physics setters, positions and rotations, persistence, base form, names, interaction switches, hit handlers (12 and 13 claims).
- The register of names: [1](../script/register-jip-ln-1.md), [2](../script/register-jip-ln-2.md), [3](../script/register-jip-ln-3.md).

Not yet specified: 0 of the 1050 register names (counting rule: a name counts when a spec file of this extender other than the version files has a claim about its behaviour or parameters; a name that appears only as a pointer in another function's claim does not. Counted mechanically as: the name's own reference page is cited by such a file). Every family of the register now has a file. Two names of the changelog that the register does not hold, `AuxVarGetFltCond` (it has a page) and `SetMouseSensitivity` (it has none), are in claim C19 of [jip-version-changes](../script/jip-version-changes.md).

Thin spots, where the saved page gives little more than a name: `GetLeveledActorBase`, `GetActorTemplate`, `ToggleNoGunWobble` (its page shows the syntax under the name `SetNoGunWobble`), `ToggleTeammateKillable`. Added by the later families: `GetStringHash` and `HasKeywordCond` (pages marked incomplete, with empty syntax), `IsPCInCombat` (syntax only), `AddRecipeCondition` (syntax only, description still to be written), `SynchronizePosition` (one sentence and argument names), `GetCollisionObjLayerType` and `SetCollisionObjLayerType` (the layer numbers are not listed), the ray cast functions (their collision flag values are on a page that is not saved), `FreePlayer` (a joke entry), `SetMouseSensitivity` (changelog only).

## Not rebuilt

- The repairs of faults of the original program that the optional patches switch on: the engine does not share the faults, or repairs them from observation. The patches that change the rules of play are features to decide on one by one.
- Everything about how the original plugin attaches to the original program.
