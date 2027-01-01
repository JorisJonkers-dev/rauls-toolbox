---
topic: lod-settings
system: coverage
status: draft
---

# Specs: LOD settings (lod)

## Scope

The spec files of this group, counted by the rule of [the map](README.md#how-the-counts-are-made): 1 spec files, 5 claims (3 documented, 2 observed, 0 analysed, 0 hypothesis, 0 refuted). Counts, names, ids and the files' own question sentences only; what a claim says is in its spec file. Open questions are quoted from the spec files and the observation files; none is answered here.

## Spec files

| Spec file | Claims | documented | observed | analysed | hypothesis | refuted | Open questions |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [lod/lod-settings-file.md](../lod/lod-settings-file.md) | 5 | 3 | 2 | 0 | 0 | 0 | 3 |
| **Total** | 5 | 3 | 2 | 0 | 0 | 0 | 3 |

## Pages cited

Pages the spec files of this group name in their Sources tables; the saved date is the one the spec file states. A page counts as covered in [the map](README.md) when its address is the source of a claim.

| Page | Address | Saved | Cited by |
| --- | --- | --- | --- |
| UESP, Skyrim Mod:LOD Settings File Format | https://en.uesp.net/wiki/Skyrim_Mod:LOD_Settings_File_Format | 2026-11-21 | lod-settings-file |
| Nexus Mods Wiki, LOD Generation For New Vegas and Fallout 3 | https://wiki.nexusmods.com/index.php?title=LOD_Generation_For_New_Vegas_and_Fallout_3&oldid=40231 | 2026-11-21 | lod-settings-file |

## Observation files

| Observation | Status | Date | Question | First sentence of the result |
| --- | --- | --- | --- | --- |
| [lod-settings-field-layout](../observations/lod-settings-field-layout.md) | refuted | 2026-12-24 | Do all 53 files with the extension dlodsettings follow one layout of eight fields: lowest level, highest level, width in cells, south-west cell x and y, north-east cell x and y, and a last number? | Refuted: the width does not follow from the corners as stated. |
| [lod-settings-field-meaning](../observations/lod-settings-field-meaning.md) | open | 2026-12-24 | Which fields of the settings file of a worldspace change which blocks of distant terrain the original loads, and what does each change do? | Not run yet. |
| [lod-settings-files](../observations/lod-settings-files.md) | done | 2026-12-14 | Does the data of New Vegas or Fallout 3 hold a settings file for distant terrain of the 16-byte layout and the extension lod that Skyrim uses? | Supported for the extension and the size, not for the fields. |
| [lod-settings-numbers](../observations/lod-settings-numbers.md) | done | 2027-01-01 | Which rules do the width, the levels and the last number of the 24-byte settings files of both games follow? | Supported. |

## Open contradictions

Statements of two pages that a spec file keeps side by side (the file says both are kept or that the matter is not settled). Quoted by their opening words; the file holds the full text.

| Spec file | Open question | Opening words |
| --- | --- | --- |
| - | - | - |

## Questions left for the running game and for the next pages

Every bullet under "Open questions" in the spec files, by file and number, as the file asks it (a bullet that opens with a statement is shown by its question sentence, or by its opening words when it has none).

| Spec file | Q | Question |
| --- | ---: | --- |
| [lod/lod-settings-file.md](../lod/lod-settings-file.md) | 1 | "Byte order of the five numbers: the ..." |
| [lod/lod-settings-file.md](../lod/lod-settings-file.md) | 2 | Is the step stored as the exponent or as the power of two itself, and in which unit (cells) are the edges and sizes? |
| [lod/lod-settings-file.md](../lod/lod-settings-file.md) | 3 | What does the game do with each of the 24 bytes of the file of New Vegas? |

## Still hypothesis

0 claims of this group are tagged hypothesis.

None.
