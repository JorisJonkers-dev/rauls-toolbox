---
topic: knvse
third-party: kNVSE
status: draft
---

# kNVSE: clean-room rebuild

Path `rebuild` in [docs/third-party.md](../../docs/third-party.md); rule: [ADR 0048](../../docs/adr/0048-third-party-code.md). Its repository states no licence; nothing is taken from its code.

How to ask for a page that is missing: [docs/source-archive.md](../../docs/source-archive.md).
Facts in the tables are tagged `[documented]` with the address of the page they come from.
Where a row says "per the nv-rs index", the fact is recorded from the owner's nv-rs fork
(source index of 2026-12-14) and the cited page has not been re-read for this file.

## What players and mods use it for

kNVSE is a script extender plugin for animations. Animation mods put files in folders that it
reads to replace or add animations per actor or per weapon, and scripts call its commands to play
or blend them. Any mod list with such animation mods needs it. The behaviour claims are in the four spec files listed under
"Behaviour specs"; they were written on 2026-12-14 from the saved pages named in the table below.

## Sources allowed for this rebuild

| Source | Address | Licence of its text | Covers | Saved copy |
| --- | --- | --- | --- | --- |
| GECK Wiki, category of the kNVSE functions, and one page per command | https://geckwiki.com/index.php?title=Category:Functions_(kNVSE) | non-commercial: reword and cite, never quoted here | Syntax, parameters and results of the 29 commands | `geckwiki/Category_Functions_(kNVSE).md` (saved 2026-12-14), `geckwiki/KNVSE_Plugin.md` (saved 2026-11-21), `geckwiki/<Command>.md` |
| GECK Wiki, NVSE Opcode Base | https://geckwiki.com/index.php?title=NVSE_Opcode_Base | non-commercial: reword and cite, never quoted here | The opcode range of the author | `geckwiki/NVSE_Opcode_Base.md` (saved 2026-11-21) |
| Nexus: kNVSE Animation Plugin, description, documentation tab, changelog | https://www.nexusmods.com/newvegas/mods/71336 (and `?tab=docs`, `?tab=logs`) | all rights reserved: reword and cite | The animation folder rules (the override folder, per actor, per weapon) and the features by version | `nexusmods-com/kNVSE.md`, `kNVSE_LOGS.md` (saved 2026-11-21), `kNVSE_DOCS.md` (saved 2026-12-14) |
| The repository's README and wiki (prose only; its code is never read) | https://github.com/korri123/kNVSE | none stated: reword and cite | An overview | `github/korri123_kNVSE_blob_master_README.md.md`, `github/korri123_kNVSE.md`, `github/korri123_kNVSE_wiki.md` (saved 2026-11-21) |
| GECK Wiki, Engine Bugs (Fallout New Vegas), the part on kNVSE | https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas) | non-commercial: reword and cite, never quoted here | A fault of the original program that kNVSE works around | `geckwiki/Engine_Bugs_(Fallout_New_Vegas).md` (saved 2026-12-14) |
| GECK Wiki, Packing Assets in BSA Tutorial | https://geckwiki.com/index.php?title=Packing_Assets_in_BSA_Tutorial | non-commercial: reword and cite, never quoted here | The rule for packing animation files into an archive | `geckwiki/Packing_Assets_in_BSA_Tutorial.md` (saved 2026-12-14) |
| Animation mods that use it: their folders, files and scripts | not a web page | the mods' own; the player's data files, read as data (rung 2) | What they rely on | not saved |

## Interface facts

Facts that dependent mods rely on. Each row has its source.

| Kind | Value | Source |
| --- | --- | --- |
| Plugin name | `kNVSE`: the name given to `GetPluginVersion`, which answers the version or -1 when absent | [documented] https://fallout.wiki/wiki/Mod:KNVSE_Animation_Plugin (saved 2026-11-21) |
| Plugin file name | `kNVSE.dll` (per the nv-rs index; no saved page states it) | none yet |
| Version of the mod | A whole number; the saved changelog ends at 47. Version 30 brought most commands, archives and additive animations; version 40 an in-game settings page and more text keys | [documented] https://www.nexusmods.com/newvegas/mods/71336?tab=docs (saved 2026-12-14) |
| Version dependent mods accept | Not stated. Mods compare the number from `GetPluginVersion`; which least numbers they ask for is in their own scripts | none yet |
| Least script extender version | xNVSE 6 | [documented] https://www.nexusmods.com/newvegas/mods/71336?tab=docs |
| Folder mods ship files in | `Meshes/AnimGroupOverride/` under the data folder, with plugin-named and form-named folders and `.json` files | [documented] https://www.nexusmods.com/newvegas/mods/71336?tab=docs |
| Opcode range | 3911 to 3960 under the author, 80 opcodes. The base 0x3920 in the nv-rs index is not confirmed by any saved page | [documented] https://geckwiki.com/index.php?title=NVSE_Opcode_Base (saved 2026-11-21) |
| Number of commands | 29 documented; the changelog names three more without a page (`SetFormAnimationPath`, `GetkNVSESetting`, `SetkNVSESetting`) and a console command `kNVSEReset` | [documented] https://geckwiki.com/index.php?title=Category:Functions_(kNVSE) (saved 2026-12-14) and the changelog |
| Co-save id | Not stated on any saved page. Script overrides are set again by mods' scripts after a load in every documented pattern | none yet |

### Commands

"actor." or "reference." in front of the parameters means the command is called on one; "optional"
marks where the optional parameters begin. Which opcode belongs to which command is on no saved
page ([observation request](../observations/knvse-command-opcodes.md)). The claims are in
[commands-sequences](../knvse/commands-sequences.md) and
[commands-overrides-and-queries](../knvse/commands-overrides-and-queries.md).

| Command | Opcode | Parameters | Returns | Source |
| --- | --- | --- | --- | --- |
| ActivateAnim | in 0x3911 to 0x3960; not stated per command | actor. path:string; optional firstPerson:0/1, priority:int, startOver:0/1, weight:float, easeInTime:float, timeSyncPath:string | 0 on failure (stated for a failed time sync) | [documented] https://geckwiki.com/index.php?title=ActivateAnim |
| AddAnimTextKey | in 0x3911 to 0x3960; not stated per command | path:string, time:float, textKey:string | float per the page's syntax line | [documented] https://geckwiki.com/index.php?title=AddAnimTextKey |
| AllowAttack | in 0x3911 to 0x3960; not stated per command | reference. none | not stated | [documented] https://geckwiki.com/index.php?title=AllowAttack |
| BlendToAnim | in 0x3911 to 0x3960; not stated per command | actor. sourcePath:string, destPath:string, firstPerson:0/1, duration:float, destFrame:float, sourceWeight:float, destWeight:float, priority:int, timeSyncPath:string | 0 when the blend cannot start | [documented] https://geckwiki.com/index.php?title=BlendToAnim |
| BlendToAnimFromPose | in 0x3911 to 0x3960; not stated per command | reference. path:string, firstPerson:0/1, duration:float, destFrame:float, priority:int, timeSyncPath:string | not stated | [documented] https://geckwiki.com/index.php?title=BlendToAnimFromPose |
| CanFireWeapon | in 0x3911 to 0x3960; not stated per command | actor. none | 0 or 1 | [documented] https://geckwiki.com/index.php?title=CanFireWeapon |
| CopyAnimationsToForm | in 0x3911 to 0x3960; not stated per command | fromForm:form, toForm:form | not stated | [documented] https://geckwiki.com/index.php?title=CopyAnimationsToForm |
| CrossFadeAnims | in 0x3911 to 0x3960; not stated per command | actor. sourcePath:string, destPath:string, firstPerson:0/1, easeInTime:float, priority:int, startOver:0/1, weight:float, timeSyncPath:string | 0 or 1 | [documented] https://geckwiki.com/index.php?title=CrossFadeAnims |
| DeactivateAnim | in 0x3911 to 0x3960; not stated per command | actor. path:string; optional easeOutTime:float | 0 or 1 | [documented] https://geckwiki.com/index.php?title=DeactivateAnim |
| ForceFireWeapon | in 0x3911 to 0x3960; not stated per command | actor. none | not stated | [documented] https://geckwiki.com/index.php?title=ForceFireWeapon |
| ForcePlayIdle | in 0x3911 to 0x3960; not stated per command | reference. idle:form; optional playerPOV:1 or 2 | not stated | [documented] https://geckwiki.com/index.php?title=ForcePlayIdle |
| ForceStopIdle | in 0x3911 to 0x3960; not stated per command | reference. optional playerPOV:1 or 2 | not stated | [documented] https://geckwiki.com/index.php?title=ForceStopIdle |
| GetActiveAnims | in 0x3911 to 0x3960; not stated per command | actor. optional firstPerson:0/1 | array of path strings | [documented] https://geckwiki.com/index.php?title=GetActiveAnims |
| GetAnimCurrentTime | in 0x3911 to 0x3960; not stated per command | reference. path:string | a time (number) | [documented] https://geckwiki.com/index.php?title=GetAnimCurrentTime |
| GetAnimationAttributes (short form GetAnimAttrs) | in 0x3911 to 0x3960; not stated per command | reference optional. path:string | string map | [documented] https://geckwiki.com/index.php?title=GetAnimationAttributes |
| GetAnimationsByAnimGroup | in 0x3911 to 0x3960; not stated per command | reference. animGroup | array of path strings | [documented] https://geckwiki.com/index.php?title=GetAnimationsByAnimGroup |
| GetGlobalAnimTime | in 0x3911 to 0x3960; not stated per command | reference. optional firstPerson:0/1 | a time (number) | [documented] https://geckwiki.com/index.php?title=GetGlobalAnimTime |
| GetPlayingAnimBySequenceType (short form GetAnimByType) | in 0x3911 to 0x3960; not stated per command | reference. sequenceType:int | string map, or an empty array | [documented] https://geckwiki.com/index.php?title=GetPlayingAnimBySequenceType |
| GetPlayingAnimSequencePaths (short form GetAnimsByType) | in 0x3911 to 0x3960; not stated per command | reference. none | array of eight path strings | [documented] https://geckwiki.com/index.php?title=GetPlayingAnimSequencePaths |
| IsAnimPlayingAlt | in 0x3911 to 0x3960; not stated per command | reference. animGroup | 0 or 1 | [documented] https://geckwiki.com/index.php?title=IsAnimPlayingAlt |
| IsAnimSequencePlaying | in 0x3911 to 0x3960; not stated per command | reference. path:string | 0 or 1 | [documented] https://geckwiki.com/index.php?title=IsAnimSequencePlaying |
| PlayAnimationPath | in 0x3911 to 0x3960; not stated per command | actor. path:string; optional firstPerson:0/1 | 0 or 1 | [documented] https://geckwiki.com/index.php?title=PlayAnimationPath |
| SetActorAnimationPath | in 0x3911 to 0x3960; not stated per command | actor optional. firstPerson:0/1, enable:0/1, path:string; optional pollCondition:0/1, condition:function | 0 or 1 | [documented] https://geckwiki.com/index.php?title=SetActorAnimationPath |
| SetAnimAdditive | in 0x3911 to 0x3960; not stated per command | actor. path:string; optional firstPerson:0/1, referencePosePath:string, referencePoseTime:float | 0 or 1 | [documented] https://geckwiki.com/index.php?title=SetAnimAdditive |
| SetAnimCurrentTime | in 0x3911 to 0x3960; not stated per command | reference. path:string, time:float | not stated | [documented] https://geckwiki.com/index.php?title=SetAnimCurrentTime |
| SetAnimTextKeys | in 0x3911 to 0x3960; not stated per command | reference (needed once a game is loaded). path:string, times:array, values:array | not stated | [documented] https://geckwiki.com/index.php?title=SetAnimTextKeys |
| SetAnimWeight | in 0x3911 to 0x3960; not stated per command | actor. path:string, weight:float | not stated | [documented] https://geckwiki.com/index.php?title=SetAnimWeight |
| SetGlobalAnimTime | in 0x3911 to 0x3960; not stated per command | reference. time:float; optional firstPerson:0/1 | not stated | [documented] https://geckwiki.com/index.php?title=SetGlobalAnimTime |
| SetWeaponAnimationPath | in 0x3911 to 0x3960; not stated per command | weapon:form, firstPerson:0/1, enable:0/1, path:string | 0 or 1 | [documented] https://geckwiki.com/index.php?title=SetWeaponAnimationPath |

### Settings

| File | Section | Key | Default | Source |
| --- | --- | --- | --- | --- |
| Any `.json` file directly in `Meshes/AnimGroupOverride/` | an array of objects | `mod`, `form` (text or array of texts), `folder`, optional `condition` (script line), optional `pollCondition` (true or false) | without `mod` and `form` the entry is global; `pollCondition` is off | [documented] https://www.nexusmods.com/newvegas/mods/71336?tab=docs |
| The plugin's own settings (an in-game page since version 40, for example Blend Smoothing; read by `GetkNVSESetting`) | not stated | not stated | not stated | [documented] the changelog on the same page |

## Compatibility list

What must keep working, and the test that proves each line (ADR 0048, point 5).

- [ ] `GetPluginVersion "kNVSE"` answers a version that dependent mods accept. Test: a script fixture that asks and compares with the highest version named in the saved changelog (47); the least versions mods ask for come from their scripts (rung 2).
- [ ] Each of the 29 names and the three short forms compiles to the original's opcode and argument list. Test: compiled calls recorded by [knvse-command-opcodes](../observations/knvse-command-opcodes.md), compared byte for byte.
- [ ] A mod's `AnimGroupOverride` tree gives the same file for the same actor, weapon and anim group as with the original: form folders, plugin-wide folders, form lists, races, JSON entries, conditions, variants and context folders. Test: a synthetic tree from the testkit, resolved for a table of actors and weapons; precedence from [knvse-override-precedence](../observations/knvse-override-precedence.md); folder spellings from [knvse-override-folder-names](../observations/knvse-override-folder-names.md).
- [ ] The eleven text keys of the category page act at their time in a file. Test: synthetic animation files with one key each, played in the simulation, with the event each key should cause.
- [ ] The attribute map of `GetAnimationAttributes` has the documented keys and numbered values. Test: a fixture that reads every key for a synthetic file, with and without an actor.
- [ ] Script overrides stack and unstack per actor and per weapon. Test: two enabling calls and one disabling call, then a query with `GetAnimationsByAnimGroup`.
- [ ] Co-saves written by the original load. No co-save data of this plugin is documented; the test is that a co-save from a session with the original plugin loads without a complaint. Test, with the id of the private recording: none yet.

Compatibility notes:

- Folder and JSON overrides name a form by plugin file name and a hexadecimal local id of at most six digits. That is a load-order-free key, so it needs no change for a load order beyond 255 plugins (ADR 0049); the resolved form is a 64-bit id.
- `SetWeaponAnimationPath`, `CopyAnimationsToForm` and `ForcePlayIdle` take forms from the script. They take the wide id as it is.
- The player is addressed as form 14 of the game's master file in folders and JSON; that stays valid.
- Sequence types (0 to 7), states (0 to 6) and key types (0 to 10) are small numbers of the documented interface and are kept as they are.

## Behaviour specs

- [specs/knvse/animation-folders.md](../knvse/animation-folders.md): the override root, plugin and form folders, JSON files, conditions and polling, variants, context folders, precedence, archives and reloading (42 claims).
- [specs/knvse/text-keys.md](../knvse/text-keys.md): the eleven documented text keys and those named by the changelog, the plugin's identity and versions, and five faults of the original program that the plugin fixes, kept apart (29 claims).
- [specs/knvse/commands-sequences.md](../knvse/commands-sequences.md): priority, weight, easing and time synchronisation, and the twelve commands that play, blend, weight and time a sequence by path (44 claims).
- [specs/knvse/commands-overrides-and-queries.md](../knvse/commands-overrides-and-queries.md): the seventeen commands that set overrides, query animations, edit text keys and drive attacks and idles (39 claims).

## What to observe

Questions the saved pages cannot settle. The first three have requests under `specs/observations/`.

- [knvse-command-opcodes](../observations/knvse-command-opcodes.md): the opcode and argument kinds of each command (rung 2, dependent mods' compiled scripts).
- [knvse-override-folder-names](../observations/knvse-override-folder-names.md): the spelling of view folders and form folders in installed mods (rung 2).
- [knvse-override-precedence](../observations/knvse-override-precedence.md): the order of preference between the kinds of override (rung 3).
- The least plugin version that popular animation mods ask for (rung 2).
- The results of the commands whose page names none, and the defaults of the optional arguments of the transition commands (rung 3).
- The text keys beyond the eleven documented ones, once the plugin's documentation site is saved (see below); until then, which key texts occur in installed mods' animation files, as counts (rung 2).

Wanted page (not in the archive; ask the owner, [how](../../docs/source-archive.md)): the plugin's own documentation site, https://korri123.github.io/kNVSE/ , which the mod's page names since version 40 as holding all settings, text keys and script commands.

## Not rebuilt

- The fixes for faults of the original program (looping reloads that cannot be cancelled, the velocity fault when holstering mid-reload, first-person animations that play twice at high speed, no diagonal movement during idles, and the later crash and blend fixes of the changelog). They are recorded as claims about the original in [text-keys](../knvse/text-keys.md); the engine is checked for each by observation and is not expected to share them.
- The compatibility switches for named mods that relied on older faulty timing (B42 Inject, B42 Interact, B42 Loot). Recorded only; whether to imitate the old timing is decided when one of those mods is on a supported list.
- The in-game settings page of version 40 and the functions the plugin exports to other plugin DLLs since version 33. No saved page documents them, and a DLL is not loaded into the engine (ADR 0050).
- The automatic repairs of animation files on load that the `noFix` key switches off: not documented.
