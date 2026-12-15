---
topic: small-fixes
third-party: Psycho, VATS Lag Fix, ActorCause Save Bloat Fix
status: draft
---

# Small fix plugins and faults of the original program: sources and index

Path `reference` in [docs/third-party.md](../../docs/third-party.md), so this file is not a rebuild. It lists the pages that say what these plugins fix. They fix faults of the original program; a fault the engine shares is fixed from observation ([research-method.md](../../docs/research-method.md)), and the pages say what to observe. Nothing here is taken as code.

How to ask for a page that is missing: [docs/source-archive.md](../../docs/source-archive.md).
Facts in the tables are tagged `[documented]` with the address of the page they come from.
Where a row says "per the nv-rs index", the fact is recorded from the owner's nv-rs fork
(source index of 2026-12-14) and the cited page has not been re-read for this file.

## What players and mods use it for

Three small plugins that fix faults of the original program: a delay before hit chances show in
V.A.T.S., saves that grow through a list of actors that noticed the player, and a plugin (Psycho)
that addresses radio song lengths and a thread fault. Players install them from mod lists; no mod calls them.

## Sources allowed for this rebuild

| Source | Address | Licence of its text | Covers | Saved copy |
| --- | --- | --- | --- | --- |
| Nexus: VATS Lag Fix, description, changelog, comments | https://www.nexusmods.com/newvegas/mods/84823 (and `?tab=logs`, `?tab=posts`) | all rights reserved: reword and cite | What the fix changes and what players report | `nexusmods-com/VATS_Lag_Fix.md`, `VATS_Lag_Fix_LOGS.md`, `VATS_Lag_Fix_POSTS.md` (saved 2026-12-14) |
| Nexus: ActorCause Save Bloat Fix, description, changelog, comments | https://www.nexusmods.com/newvegas/mods/80666 (and `?tab=logs`, `?tab=posts`) | all rights reserved: reword and cite | What the fix changes and what players report | `nexusmods-com/ActorCause_Save_Bloat_Fix.md`, `_LOGS.md`, `_POSTS.md` (saved 2026-12-14) |
| Nexus: the Fallout 4 collection that carries an ActorCause Save Bloat Fix section | https://www.nexusmods.com/fallout4/mods/91565 | all rights reserved: reword and cite | A second description of the same fix | `nexusmods-com/ActorCause_Save_Bloat_Fix_Fallout_4.md` (saved 2026-12-14) |
| Nexus: ActorCause Save Debloater, description and comments | https://www.nexusmods.com/newvegas/mods/80833 (and `?tab=posts`) | all rights reserved: reword and cite | A tool that shrinks saves already grown | `nexusmods-com/ActorCause_Save_Debloater.md`, `_POSTS.md` (saved 2026-12-14) |
| Viva New Vegas, the bug fixes page | https://vivanewvegas.moddinglinked.com/bugfix.html | not stated: reword and cite | Why the guide recommends the V.A.T.S. fix and the save fix | `viva-new-vegas/bugfix.html.md` (saved 2026-11-21) |
| The Best of Times, the essentials page | https://thebestoftimes.moddinglinked.com/essentials.html | not stated: reword and cite | The same recommendations in the other guide | `best-of-times/essentials.html.md` (saved 2026-11-21) |
| Psycho, the design notes in its repository (prose only; never the code) | https://github.com/acidpointer/psycho | none stated: reword and cite | Radio song lengths and a thread fault in a post-processing step (per the nv-rs index) | not in the archive; ask the owner if a spec needs them |
| GECK Wiki, Engine Bugs (Fallout New Vegas) | https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas) | non-commercial: reword and cite, never quoted here | The list of faults of the original program, open and fixed, by fixing plugin. The page holds two addresses of the program in two entries; they are not used | `geckwiki/Engine_Bugs_(Fallout_New_Vegas).md` (saved 2026-12-14) |
| Nexus: FNV Mod Limit Fix, description and changelog | https://www.nexusmods.com/newvegas/mods/68714 (and `?tab=logs`) | all rights reserved: reword and cite | Why the original cannot load 255 plugins, and what the fix changes by version | `nexusmods-com/Mod_Limit_Fix.md`, `Mod_Limit_Fix_LOGS.md` (saved 2026-11-21) |
| Nexus: NVTF - New Vegas Tick Fix, description and changelog | https://www.nexusmods.com/newvegas/mods/66537 (and `?tab=logs`) | all rights reserved: reword and cite | Timing, high frame rate and loading stutter faults; setting names by version | `nexusmods-com/NVTF.md`, `NVTF_LOGS.md` (saved 2026-11-21) |
| Nexus: NVAC - New Vegas Anti Crash, description | https://www.nexusmods.com/newvegas/mods/53635 | all rights reserved: reword and cite | A few outward failure cases. Its changelog lists places inside the program: read in part only, and not a source | `nexusmods-com/NVAC.md` (saved 2026-11-21); `NVAC_LOGS.md` not read |
| Nexus: Unofficial Patch NVSE Plus, description with changelog | https://www.nexusmods.com/newvegas/mods/71239 | all rights reserved: reword and cite | The few entries that describe the program and not the data | `nexusmods-com/Unofficial_Patch_NVSE_Plus.md` (saved 2026-12-14) |
| Nexus: YUP, description | https://www.nexusmods.com/newvegas/mods/51664 | all rights reserved: reword and cite | One program-level fault (pale faces after edits in a master file) | `nexusmods-com/YUP.md` (saved 2026-12-14); `YUP_DOCS.md` not read |
| Nexus: lStewieAl's Engine Optimizations, description and changelog | https://www.nexusmods.com/newvegas/mods/80993 (and `?tab=logs`) | all rights reserved: reword and cite | A speed plugin that requires the save fix; no fault of its own | `nexusmods-com/lStewieAl_Engine_Optimizations.md`, `_LOGS.md` (saved 2026-12-14) |

## Interface facts

Facts the pages state about the fix plugins. No mod calls any of them; the rows matter for Raul's compatibility report.

| Kind | Value | Source |
| --- | --- | --- |
| Nexus ids | VATS Lag Fix 84823; ActorCause Save Bloat Fix 80666; ActorCause Save Debloater 80833; the Fallout 4 collection 91565; FNV Mod Limit Fix 68714; New Vegas Tick Fix 66537; New Vegas Anti Crash 53635; Unofficial Patch NVSE Plus 71239; lStewieAl's Engine Optimizations 80993 | [documented] the Nexus addresses above |
| Versions | VATS Lag Fix 1.0; ActorCause Save Bloat Fix 1.0; ActorCause Save Debloater 1.0; FNV Mod Limit Fix 7; New Vegas Tick Fix 10.61; New Vegas Anti Crash 7.5.1.0; Engine Optimizations 1.0 | [documented] the changelog of each page |
| Plugin file names | `ActorCauseSaveBloatFix.dll` (from the author's comment); `nvac.dll`; the tool `FalloutDetectingActorDebloater.exe`. No page read states the file names of the other plugins | [documented] https://www.nexusmods.com/newvegas/mods/80666?tab=posts, https://www.nexusmods.com/newvegas/mods/53635, https://www.nexusmods.com/newvegas/mods/80833 |
| Least script extender version | New Vegas Tick Fix: xNVSE 6.3.7 since its version 10.5. The others name xNVSE or NVSE with no version | [documented] https://www.nexusmods.com/newvegas/mods/66537?tab=logs |
| Commands and opcodes | None stated on any page: these plugins add no script commands that the pages document. New Vegas Anti Crash adds the console word `nvac` | [documented] https://www.nexusmods.com/newvegas/mods/53635 |
| Co-save ids | None stated | none |

### Settings

| File | Section | Key | Default | Source |
| --- | --- | --- | --- | --- |
| The INI of New Vegas Tick Fix, in `nvse/plugins` (file name not stated) | not stated | `iReplaceTextureCreationLocks` | 2 since 10.5 | [documented] https://www.nexusmods.com/newvegas/mods/66537?tab=logs |
| the same | not stated | `iReplaceGeometryPrecacheLocks` | not stated; the value 2 was removed in 10.5 | the same |
| the same | not stated | `bTweakMiscCriticalSections`, `bAddPauseToSpinLocks` | not stated | the same |
| the same | not stated | `bUseDefaultPoolForTextures` | off | the same |
| The INI of Unofficial Patch NVSE Plus (file name not stated) | not stated | `bNonPersActorSpawnFix`, `bRetroactiveCreatureSpawnFix`, `bY3RadRemovalEnhanced` | the last is on by default; the others not stated | [documented] https://www.nexusmods.com/newvegas/mods/71239 |
| `Data/Shaders/shaderpackage<three digits>.sdp`: a file whose presence New Vegas Anti Crash treats as an override | | | | [documented] https://www.nexusmods.com/newvegas/mods/53635 |

## Behaviour specs

All under `specs/original-faults/`. Every claim is about the original program; none is a behaviour to copy. The folder name is not a crate: these faults cut across systems, and each claim moves to its system's folder when that system gets a spec.

- [engine-bugs-open](../original-faults/engine-bugs-open.md): faults the GECK Wiki list gives as open, its notes, and those fixed by single-purpose plugins (43 claims).
- [engine-bugs-jip-jg-ttw](../original-faults/engine-bugs-jip-jg-ttw.md): faults fixed by JIP LN NVSE, JohnnyGuitar NVSE and the TTW plugin (42 claims).
- [engine-bugs-tweaks-gameplay](../original-faults/engine-bugs-tweaks-gameplay.md): combat, perk, actor, sound and world faults fixed by lStewieAl's Tweaks (47 claims).
- [engine-bugs-tweaks-menus](../original-faults/engine-bugs-tweaks-menus.md): menu, HUD, console and input faults fixed by lStewieAl's Tweaks (45 claims).
- [engine-bugs-tweaks-crashes](../original-faults/engine-bugs-tweaks-crashes.md): crashes that lStewieAl's Tweaks prevents (24 claims).
- [vats-lag](../original-faults/vats-lag.md): the wait before hit chances show (7 claims).
- [actorcause-save-growth](../original-faults/actorcause-save-growth.md): the growing list of detecting actors in saves, the fix and the cleaning tool (15 claims, one a hypothesis).
- [file-handle-limit](../original-faults/file-handle-limit.md): why the original cannot reach 255 plugins (12 claims).
- [timing-and-stutter](../original-faults/timing-and-stutter.md): tick counter stutter, behaviour above 60 frames a second, loading stutter, and the fix's settings (15 claims).
- [unofficial-patch-nvse](../original-faults/unofficial-patch-nvse.md): program-level entries of Unofficial Patch NVSE Plus (14 claims).
- [crash-guard](../original-faults/crash-guard.md): the outward failure cases the page of New Vegas Anti Crash states (9 claims).

The list's three entries on kNVSE (reloads that loop) are left to the [kNVSE rebuild](knvse.md).

## What to observe

Requests under `specs/observations/`, all open:

- [fault-vats-chance-delay](../observations/fault-vats-chance-delay.md): the length and the cases of the wait (rung 3, timing, class A only).
- [fault-nonpersistent-actor-spawn](../observations/fault-nonpersistent-actor-spawn.md): the every-other-load pattern (rung 3).
- [fault-removeallitems-unequip](../observations/fault-removeallitems-unequip.md): whether unequip blocks and effects are skipped (rung 3).
- [fault-open-file-count](../observations/fault-open-file-count.md): handles per plugin and the point of failure (rung 3).
- [fault-ini-value-length](../observations/fault-ini-value-length.md): whether an INI value is cut at 255 characters (rung 3).

Not yet requested, and worth a request when their system is built: the levelled-list bias toward template actors; armour enchantments stacking on reload of an actor; the sneak bonus sign for a player of higher level; lip movement speed above 60 frames a second; the ceiling of 1000 saves in the save list; the crash on experience gained above level 99.

Every fault claim's `falsified-by` line is the observation that would show the original does not have the fault. For the engine the test is the opposite: the same input must give the right result.

## What the engine owes each fault

A fault of the original is not something the engine must reproduce. Every claim that states a fault carries one more line, `engine`, with one of three values:

- `mods rely on the faulty behaviour: keep, behind a compatibility setting`: only where the spec gives a documented reason. No claim has it yet.
- `do not reproduce: the fixed behaviour is the target`: 207 claims.
- `unknown: needs observation`: 24 claims, where the page itself doubts the entry, calls it intended or a matter of taste, or where the file states no position.

Claims about a fix plugin, a tool or a report carry no such line.

These files were written by a session that read two pages which also show addresses of the program, and were committed after a second session read the written text without the pages ([source-archive.md](../../docs/source-archive.md)).

## Wanted pages

Not in the archive; wishes for the owner ([how](../../docs/source-archive.md)), not fetched sources:

| Page | Address | Save into | Tabs or file | Needed for | Why |
| --- | --- | --- | --- | --- | --- |
| NVTF - New Vegas Tick Fix | https://www.nexusmods.com/newvegas/mods/66537 | `nexusmods-com/` | The INI file the mod ships | [timing-and-stutter](../original-faults/timing-and-stutter.md) | The sections, keys and defaults beyond the five names of the changelog |
| Combat Lag Fix | https://www.nexusmods.com/newvegas/mods/71973 | `nexusmods-com/` | Description and changelog (`?tab=logs`) | [timing-and-stutter](../original-faults/timing-and-stutter.md) | What the plugin fixes and under which conditions |
| Psycho, design notes | https://github.com/acidpointer/psycho | `github/` | The README only; never the code | this file | Radio song lengths and the thread fault, which so far are recorded from the nv-rs index only |

## Not rebuilt

- The plugins themselves. Each fault is judged on its own: the engine is checked for it, and fixed only if it shares it.
- The record-level corrections of the unofficial patches. They are data of the player's mods and load as such.
- The speed work of lStewieAl's Engine Optimizations and of the table rework in New Vegas Tick Fix: the engine has its own code and its own measurements.
- The exception catching of New Vegas Anti Crash. The engine handles bad input where it is read.
- The save cleaning tool. A reader of original saves may skip the unused lists (a hypothesis in actorcause-save-growth), which makes the tool unnecessary here.
