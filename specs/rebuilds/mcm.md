---
topic: mcm
third-party: Mod Configuration Menu plugin
status: draft
---

# Mod Configuration Menu plugin: clean-room rebuild

Path `rebuild` in [docs/third-party.md](../../docs/third-party.md); rule: [ADR 0048](../../docs/adr/0048-third-party-code.md).

How to ask for a page that is missing: [docs/source-archive.md](../../docs/source-archive.md).
Facts in the tables are tagged `[documented]` with the address of the page they come from.
Where a row says "per the nv-rs index", the fact is recorded from the owner's nv-rs fork
(source index of 2026-12-14) and the cited page has not been re-read for this file.

## What players and mods use it for

The Mod Configuration Menu (MCM) gives mods a shared settings screen. Its script extender plugin
adds the commands that the menu scripts of those mods call to read and store values. Any mod list
that has a mod with an MCM page needs it. The behaviour claims are in the four spec files listed under
"Behaviour specs"; they were written on 2026-12-14 from the saved pages named in the table below.

## Sources allowed for this rebuild

| Source | Address | Licence of its text | Covers | Saved copy |
| --- | --- | --- | --- | --- |
| GECK Wiki, category of the MCM functions | https://geckwiki.com/index.php?title=Category:Functions_(MCM) | non-commercial: reword and cite, never quoted here | The list of the nine commands | `geckwiki/MCM.md` (saved 2026-11-21) |
| GECK Wiki, one page per command (`GetMCMFloat` and the eight others) | https://geckwiki.com/index.php?title=GetMCMFloat (the page name is the command name) | non-commercial: reword and cite, never quoted here | Syntax, parameters and results of each command | `geckwiki/<Command>.md` (saved 2026-11-21) |
| GECK Wiki, MCM Extender | https://geckwiki.com/index.php?title=MCM_Extender | non-commercial: reword and cite, never quoted here | How menus are built on MCM, for the separate extender plugin | `geckwiki/MCM_Extender.md` (saved 2026-11-21) |
| GECK Wiki, NVSE Opcode Base | https://geckwiki.com/index.php?title=NVSE_Opcode_Base | non-commercial: reword and cite, never quoted here | The opcode range of the plugin | `geckwiki/NVSE_Opcode_Base.md` (saved 2026-11-21) |
| Nexus: The Mod Configuration Menu, description and changelog | https://www.nexusmods.com/newvegas/mods/42507 (and `?tab=logs`) | all rights reserved: reword and cite | What the mod is for and which version added which command | `nexusmods-com/MCM.md` (saved 2026-12-14), `MCM_LOGS.md` (saved 2026-11-21) |
| Nexus: MCM Extender, description and changelog | https://www.nexusmods.com/newvegas/mods/93642 (and `?tab=logs`) | all rights reserved: reword and cite | The extender plugin that builds on MCM | `nexusmods-com/MCM_Extender.md`, `MCM_Extender_LOGS.md` (saved 2026-11-21) |
| Nexus: MCM Guide v6, the modder's guide shipped as a file | https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000 | all rights reserved: reword and cite | How a menu is described in XML, the tile traits and the mod-list option | `nexusmods-com/MCM_Guide_v6.txt.md` (saved 2026-12-14) |
| Nexus forums: Making your own menu with MCM, first page | https://forums.nexusmods.com/topic/8504413-making-your-own-menu-with-mcm/ | all rights reserved: reword and cite | A walk-through of building a menu | `nexusmods-com/Nexus_forums_Making_your_own_menu_with_MCM.md` (saved 2026-12-14) |
| Portmod package page for MCM | https://portmod.gitlab.io/fallout-nv/ui/mcm/ | not stated: reword and cite | Package metadata only; small | `portmod-docs/fallout-nv_ui_mcm.md` (saved 2026-11-21) |
| The player's installed MCM mod: its `.esp` scripts and its `StartMenu/MCM/` XML | not a web page | the mod's own; the player's data files, read as data (rung 2) | How MCM itself calls its commands | not saved |

## Interface facts

Facts that dependent mods rely on. Each row has its source.

| Kind | Value | Source |
| --- | --- | --- |
| Plugin name | MCM Extensions, version 1 (per the nv-rs index; no saved page states the name the plugin reports) | none yet: open question in [commands](../mcm/commands.md) |
| Plugin file name | `MCM.dll` (per the nv-rs index; no saved page states it) | none yet |
| Version of the mod | 1.5; 1.4 was the first with the plugin and had the two INI commands, 1.5 added the other seven | [documented] https://www.nexusmods.com/newvegas/mods/42507?tab=logs (saved 2026-11-21) |
| Least script extender version | 2.0 beta 3 | [documented] https://www.nexusmods.com/newvegas/mods/42507 (saved 2026-12-14) |
| File name mods check for | `The Mod Configuration Menu.esp`, asked for with `IsModLoaded` and `GetModIndex` | [documented] https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000 (saved 2026-12-14) |
| Form that mods register in | The form list with local form id 2790 decimal (0xAE6) in that plugin | [documented] the same guide |
| Menu and tile | Menu type 1013; tile path `StartMenu/MCM` | [documented] the same guide |
| Version dependent mods accept | Not stated. The guide's check is only for the plugin file; no saved page shows a mod asking for a plugin version | none yet |
| Opcode base | 0x21C0; the range 21C0 to 21C8 holds nine opcodes | [documented] https://geckwiki.com/index.php?title=NVSE_Opcode_Base (saved 2026-11-21) |
| Co-save id | Not stated on any saved page. Nothing documented needs one: values live in tiles and INI files | none yet |

### Commands

Which opcode belongs to which command is not stated on any saved page
([observation request](../observations/mcm-command-opcodes.md)). The claims are in
[commands](../mcm/commands.md) and [ini-storage](../mcm/ini-storage.md).

| Command | Opcode | Parameters | Returns | Source |
| --- | --- | --- | --- | --- |
| GetMCMFloat | in 0x21C0 to 0x21C8 | Child:int, Grandchild:int, Setting:string | float | [documented] https://geckwiki.com/index.php?title=GetMCMFloat |
| SetMCMFloat | in 0x21C0 to 0x21C8 | Child:int, Grandchild:int, Setting:string, Value:float | float per the page's syntax line; meaning not stated | [documented] https://geckwiki.com/index.php?title=SetMCMFloat |
| SetMCMString | in 0x21C0 to 0x21C8 | Child:int, Grandchild:int, Setting (typed int on the page, a string in its example), format string, up to 20 format arguments | nothing stated | [documented] https://geckwiki.com/index.php?title=SetMCMString |
| SetMCMFloatMass | in 0x21C0 to 0x21C8 | not stated: the page is a stub | not stated | [documented] https://geckwiki.com/index.php?title=SetMCMFloatMass |
| SetMCMStringMass | in 0x21C0 to 0x21C8 | not stated: the page is a stub | not stated | [documented] https://geckwiki.com/index.php?title=SetMCMStringMass |
| SetMCMModList | in 0x21C0 to 0x21C8 | not stated: the page is a stub | not stated | [documented] https://geckwiki.com/index.php?title=SetMCMModList |
| GetMCMListWidth | in 0x21C0 to 0x21C8 | not stated: the page is a stub | not stated | [documented] https://geckwiki.com/index.php?title=GetMCMListWidth |
| GetModINISetting (short form GetModINI) | in 0x21C0 to 0x21C8 | one string: file, section, key | a number; 0 when missing | [documented] https://geckwiki.com/index.php?title=GetModINISetting |
| SetModINISetting (short form SetModINI) | in 0x21C0 to 0x21C8 | the same string, then a value | nothing stated | [documented] https://geckwiki.com/index.php?title=SetModINISetting |

### Settings

| File | Section | Key | Default | Source |
| --- | --- | --- | --- | --- |
| `Data/Config/<name>.ini`, one per mod, named by the mod in its call | chosen by the mod | chosen by the mod | a read of a missing key gives 0 | [documented] https://geckwiki.com/index.php?title=GetModINISetting |
| MCM's own INI (tutorial messages since 1.4; list width, greatest list width and first message since 1.5) | not stated | not stated | not stated | [documented] https://www.nexusmods.com/newvegas/mods/42507?tab=logs |
| `mcm.log` in the game's root folder: a log, not a setting | | | | [documented] the guide |

## Compatibility list

What must keep working, and the test that proves each line (ADR 0048, point 5).

- [ ] `IsModLoaded` and `GetModIndex` for `The Mod Configuration Menu.esp` answer as with the original installed, and `BuildRef` of that index with 2790 gives the form list. Test: a script fixture that registers by the guide's pattern and finds its entry in the list; one more with the plugin beyond place 255.
- [ ] Each of the nine names, and the two short forms, compiles to the original's opcode and argument list. Test: compiled calls recorded by [mcm-command-opcodes](../observations/mcm-command-opcodes.md), compared byte for byte.
- [ ] `GetMCMFloat`, `SetMCMFloat` and `SetMCMString` give the same result as the `GetUIFloat`, `SetUIFloat` and `SetUIString` calls on the equivalent path. Test: a tile tree built by the testkit, read and written both ways.
- [ ] A file written by the original's `SetModINISetting` reads back the same numbers, and a file written here reads back in the original. Test: values of [mcm-ini-number-format](../observations/mcm-ini-number-format.md); files from the testkit.
- [ ] The traits and signals of [menu-protocol](../mcm/menu-protocol.md) and [option-traits](../mcm/option-traits.md) behave as claimed when the player's own MCM XML is loaded. Test: a synthetic menu script that answers each of the six signals, driven through a page with one option of each kind.
- [ ] Co-saves written by the original load. No co-save data of this plugin is documented; the test is that a co-save from a session with the original plugin loads without a complaint about an unknown plugin. Test, with the id of the private recording: none yet.

Compatibility notes:

- The registration pattern passes a load-order index through script numbers and through the trait `_ActiveMod`. The documented interface assumes an index below 255. Here the index may be larger (ADR 0049); `GetModIndex`, `BuildRef` and `_ActiveMod` must agree on the same wide value. Nothing is redesigned.
- The nine commands take tile positions and trait names, never form ids, so they have no 32-bit boundary.

## Behaviour specs

- [specs/mcm/commands.md](../mcm/commands.md): the nine commands, their parameters and results, versions, and the special-character fault of the original plugin (25 claims).
- [specs/mcm/ini-storage.md](../mcm/ini-storage.md): the path string, the Config folder, missing files and keys, the stored number format, the log file (13 claims).
- [specs/mcm/menu-protocol.md](../mcm/menu-protocol.md): presence check, registration in the form list, the tile and its children, the six signals, the help panel, sub-menus and several menus per mod (41 claims).
- [specs/mcm/option-traits.md](../mcm/option-traits.md): the options panel, the traits of one option, the option kinds 0 to 9, the list and the scale (47 claims).

## What to observe

Questions the saved pages cannot settle. The first two have requests under `specs/observations/`.

- [mcm-command-opcodes](../observations/mcm-command-opcodes.md): the opcode of each command and the arguments of the four undocumented ones (rung 2, MCM's own plugin).
- [mcm-ini-number-format](../observations/mcm-ini-number-format.md): how numbers are stored and what a failed read returns (rung 3).
- The name and version the plugin reports to the script extender, and whether any popular mod asks for them (rung 2, dependent mods' scripts).
- MCM's own INI file: its name, sections, keys and defaults (rung 2).
- The children of the MCM tile at positions 4, 6 and 7, and whether the scale's numbers are traits of the MCM tile or of MCM_Scale (rung 2, MCM's XML).
- Whether the form list is cleared at each start or just not saved (rung 3).

## Not rebuilt

- The menu itself (the XML, the quest scripts, the textures) is the mod's own data and stays the player's copy: the engine loads it like any other mod. Only the nine commands of the DLL are rebuilt.
- The fault that hides characters outside plain ASCII in the SetMCM commands is a fault of the original plugin. It is recorded in [commands](../mcm/commands.md) and is not copied unless a mod turns out to depend on it.
- The format of `mcm.log`. Nothing reads it.
- MCM Extender (Nexus mod 93642), the separate plugin that builds MCM pages from JSON files. Its pages are in the sources table and were not specified in this session; it is a third party of its own and needs a row in the register before a rebuild file.
