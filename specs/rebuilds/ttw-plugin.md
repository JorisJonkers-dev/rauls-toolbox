---
topic: ttw-plugin
third-party: Tale of Two Wastelands plugin
status: draft
---

# Tale of Two Wastelands plugin: clean-room rebuild (stub)

Path `rebuild` in [docs/third-party.md](../../docs/third-party.md); rule: [ADR 0048](../../docs/adr/0048-third-party-code.md). The nv-rs fork has no source index for it yet, so this is a stub: identity and the pages that exist in the archive. Its command list is still to be found.

How to ask for a page that is missing: [docs/source-archive.md](../../docs/source-archive.md).
Facts in the tables are tagged `[documented]` with the address of the page they come from.
Where a row says "per the nv-rs index", the fact is recorded from the owner's nv-rs fork
(source index of 2026-12-14) and the cited page has not been re-read for this file.

## What players and mods use it for

The plugin that comes with Tale of Two Wastelands (TTW) and adds the commands its scripts use. TTW
mod lists need it. Behaviour is not written here yet. A spec session fills this in (see the brief in [README.md](README.md)).

## Sources allowed for this rebuild

| Source | Address | Licence of its text | Covers | Saved copy |
| --- | --- | --- | --- | --- |
| GECK Wiki, NVSE Opcode Base | https://geckwiki.com/index.php?title=NVSE_Opcode_Base | non-commercial: reword and cite, never quoted here | The opcode range of the plugin | `geckwiki/NVSE_Opcode_Base.md` (saved 2026-11-21) |
| GECK Wiki, TTW Mod Conversion Package and Guidelines | https://geckwiki.com/index.php?title=TTW_Mod_Conversion_Package_and_Guidelines | non-commercial: reword and cite, never quoted here | Not checked whether it lists commands of the plugin | `geckwiki/TTW_Mod_Conversion_Package_and_Guidelines.md` (saved 2026-11-21) |
| GECK Wiki, List of Tale Of Two Wastelands Global Variables | https://geckwiki.com/index.php?title=List_of_Tale_Of_Two_Wastelands_Global_Variables | non-commercial: reword and cite, never quoted here | Not checked whether it concerns the plugin | `geckwiki/List_of_Tale_Of_Two_Wastelands_Global_Variables.md` (saved 2026-11-21) |
| GECK Wiki, TTW (the page the opcode page links for the plugin) | https://geckwiki.com/index.php?title=TTW | non-commercial: reword and cite, never quoted here | Expected: the public command list | not saved; ask the owner ([how](../../docs/source-archive.md)) |
| Mods that depend on it: their scripts and files | not a web page | the mods' own; the player's data files, read as data (rung 2) | What they call and check | not saved |

## Interface facts

Facts that dependent mods rely on. Each row has its source.

| Kind | Value | Source |
| --- | --- | --- |
| Plugin name | `ttw_nvse` (recorded in the nv-rs register on 2026-12-14; the exact name string is not yet read here) | none yet |
| Opcode range | 3800 to 38FF, 256 opcodes, listed under TTW (checked in the saved page) | [documented] https://geckwiki.com/index.php?title=NVSE_Opcode_Base |
| Plugins its start-up check asks for | JIP LN, JohnnyGuitar, ShowOff, Tweaks and `ttw_nvse` (recorded from the nv-rs fork on 2026-12-14, not yet read here) | none yet |
| Version dependent mods accept | not stated | none yet |
| Co-save id | not stated | none yet |

### Commands

Not listed yet: the command list is not in the archive.

### Settings

| File | Section | Key | Default | Source |
| --- | --- | --- | --- | --- |
| not stated |  |  |  | none yet |

## Compatibility list

What must keep working, and the test that proves each line (ADR 0048, point 5).

- [ ] Mods that check for the plugin get the same name and an accepted version. Test: to be written by a spec session.
- [ ] Every command above compiles from the same script text to the same opcode and parameters. Test: to be written by a spec session.
- [ ] Co-saves written by the original load. Test, with the id of the private recording: to be written by a spec session.
- [ ] The same settings files and keys are read. Test: to be written by a spec session.

## Behaviour specs

None yet. A spec session fills this in (see the brief in [README.md](README.md)). Each behaviour goes in an ordinary spec file under `specs/<system>/`, tagged
as [specs/README.md](../README.md) asks, and is listed here with what it covers.

## Not rebuilt

Nothing is listed yet.
