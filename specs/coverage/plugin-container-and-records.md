---
topic: plugin-container-and-records
system: coverage
status: draft
---

# Specs: Plugin container and records (esm, records)

## Scope

The spec files of this group, counted by the rule of [the map](README.md#how-the-counts-are-made): 9 spec files, 111 claims (78 documented, 17 observed, 0 analysed, 16 hypothesis, 0 refuted). Counts, names, ids and the files' own question sentences only; what a claim says is in its spec file. Open questions are quoted from the spec files and the observation files; none is answered here.

## Spec files

| Spec file | Claims | documented | observed | analysed | hypothesis | refuted | Open questions |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [esm/container-oblivion-page.md](../esm/container-oblivion-page.md) | 16 | 15 | 1 | 0 | 0 | 0 | 4 |
| [esm/container.md](../esm/container.md) | 9 | 0 | 6 | 0 | 3 | 0 | 0 |
| [esm/editor-active-file.md](../esm/editor-active-file.md) | 5 | 5 | 0 | 0 | 0 | 0 | 2 |
| [esm/form-ids.md](../esm/form-ids.md) | 18 | 16 | 2 | 0 | 0 | 0 | 5 |
| [esm/group-hierarchy.md](../esm/group-hierarchy.md) | 13 | 12 | 1 | 0 | 0 | 0 | 4 |
| [esm/header-record.md](../esm/header-record.md) | 8 | 7 | 1 | 0 | 0 | 0 | 5 |
| [inflate/zlib-streams.md](../inflate/zlib-streams.md) | 8 | 5 | 2 | 0 | 1 | 0 | 1 |
| [records/cell-world-land-oblivion.md](../records/cell-world-land-oblivion.md) | 19 | 18 | 1 | 0 | 0 | 0 | 6 |
| [records/layouts.md](../records/layouts.md) | 15 | 0 | 3 | 0 | 12 | 0 | 0 |
| **Total** | 111 | 78 | 17 | 0 | 16 | 0 | 27 |

## Pages cited

Pages the spec files of this group name in their Sources tables; the saved date is the one the spec file states. A page counts as covered in [the map](README.md) when its address is the source of a claim.

| Page | Address | Saved | Cited by |
| --- | --- | --- | --- |
| UESP, Oblivion Mod:Mod File Format | https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format | 2026-11-21 | container-oblivion-page, group-hierarchy |
| GECK Wiki, Active File | https://geckwiki.com/index.php?title=Active_File&oldid=34963 | 2026-11-21 | editor-active-file |
| GECK Wiki, Data | https://geckwiki.com/index.php?title=Data&oldid=1224 | 2026-11-21 | editor-active-file |
| UESP, Oblivion Mod:Formid | https://en.uesp.net/wiki/Oblivion_Mod:Formid | 2026-11-21 | form-ids |
| UESP, Oblivion Mod:Mod File Format/TES4 | https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/TES4 | 2026-11-21 | form-ids, header-record |
| GECK Wiki, Scripting for Beginners | https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631 | 2026-11-21 | form-ids |
| UESP, Oblivion Mod:Mod File Format/CELL | https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/CELL | 2026-11-21 | group-hierarchy, cell-world-land-oblivion |
| UESP, Oblivion Mod:Mod File Format/WRLD | https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/WRLD | 2026-11-21 | cell-world-land-oblivion |
| UESP, Oblivion Mod:Mod File Format/LAND | https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/LAND | 2026-11-21 | cell-world-land-oblivion |

## Observation files

| Observation | Status | Date | Question | First sentence of the result |
| --- | --- | --- | --- | --- |
| [plugin-container-headers](../observations/plugin-container-headers.md) | done | 2026-12-14 | How many bytes are the record header and the group header of the plugins of New Vegas and Fallout 3, in which order are their fields, which group types occur and how is a group label read, and do the subrecords of every record tile its data? | Supported. |
| [plugin-form-id-byte-order](../observations/plugin-form-id-byte-order.md) | done | 2026-12-14 | Are the form ids in the texture fields of LAND records, and in the reference fields of placed references, worlds and land textures, stored low byte first (little-endian) or high byte first, as the land page of the Oblivion editor says for some of its fields? | Supported, and the big-endian reading of the land page is refuted for these games. |
| [plugin-form-id-top-byte](../observations/plugin-form-id-top-byte.md) | done | 2026-12-14 | Is the top byte of a form id in a plugin an index into the plugin's own list of masters, with the number of masters naming the plugin itself, and does a plugin follow this for every record? | Supported with exceptions that stay unexplained. |
| [plugin-record-compression](../observations/plugin-record-compression.md) | done | 2026-12-14 | Does every compressed record of the plugins hold an inflated size and a zlib stream that inflates to exactly that size, which header bytes do the streams have, and does the Adler-32 at the end always match? | Supported. |
| [script-variables-and-layout-sets](../observations/script-variables-and-layout-sets.md) | done | 2026-12-14 | Which type values do script variables and globals hold in the data, do the layouts of the two games differ in the record types the layouts page names, and does every fully decoded record encode back to its bytes? | Supported for the parts counted. |

## Open contradictions

Statements of two pages that a spec file keeps side by side (the file says both are kept or that the matter is not settled). Quoted by their opening words; the file holds the full text.

| Spec file | Open question | Opening words |
| --- | --- | --- |
| [esm/form-ids.md](../esm/form-ids.md) | Q1 | "One section of the page says that ..." |
| [esm/form-ids.md](../esm/form-ids.md) | Q2 | "The glossary of the wiki page calls ..." |

Kept as a contradiction until the observation named in the file settled it:

| Spec file | Open question | Opening words |
| --- | --- | --- |
| [records/cell-world-land-oblivion.md](../records/cell-world-land-oblivion.md) | Q1 | "The land page calls the form ids ..." |

## Questions left for the running game and for the next pages

Every bullet under "Open questions" in the spec files, by file and number, as the file asks it (a bullet that opens with a statement is shown by its question sentence, or by its opening words when it has none).

| Spec file | Q | Question |
| --- | ---: | --- |
| [esm/container-oblivion-page.md](../esm/container-oblivion-page.md) | 1 | Are the four extra header bytes of New Vegas a form version and a second version-control field, as the lead-based spec says? |
| [esm/container-oblivion-page.md](../esm/container-oblivion-page.md) | 2 | Does New Vegas use the same record flag values? |
| [esm/container-oblivion-page.md](../esm/container-oblivion-page.md) | 3 | "The page gives no byte order for ..." |
| [esm/container-oblivion-page.md](../esm/container-oblivion-page.md) | 4 | Which group types beyond 10, if any, does New Vegas know? |
| [esm/editor-active-file.md](../esm/editor-active-file.md) | 1 | In which order does the editor load the files that are not the active file? |
| [esm/editor-active-file.md](../esm/editor-active-file.md) | 2 | What does the editor do when a master named by a file is missing from the data folder? |
| [esm/form-ids.md](../esm/form-ids.md) | 1 | "One section of the page says that ..." |
| [esm/form-ids.md](../esm/form-ids.md) | 2 | "The glossary of the wiki page calls ..." |
| [esm/form-ids.md](../esm/form-ids.md) | 3 | What does the game do with a top byte greater than the number of masters of the file? |
| [esm/form-ids.md](../esm/form-ids.md) | 4 | Does the counter of FF ids wrap in the same way there? |
| [esm/form-ids.md](../esm/form-ids.md) | 5 | Which further record types are placed references in New Vegas? |
| [esm/group-hierarchy.md](../esm/group-hierarchy.md) | 1 | How are negative grid coordinates rounded into block and sub-block numbers? |
| [esm/group-hierarchy.md](../esm/group-hierarchy.md) | 2 | Where do the record types New Vegas adds (among them the navigation mesh and the further kinds of placed reference) sit in this nesting? |
| [esm/group-hierarchy.md](../esm/group-hierarchy.md) | 3 | What is the order of top groups in the New Vegas master? |
| [esm/group-hierarchy.md](../esm/group-hierarchy.md) | 4 | Which top group orders does the original game refuse or crash on? |
| [esm/header-record.md](../esm/header-record.md) | 1 | What does OFST hold? |
| [esm/header-record.md](../esm/header-record.md) | 2 | What is DELE in the header record? |
| [esm/header-record.md](../esm/header-record.md) | 3 | Which version number does HEDR carry in New Vegas plugins, and does the game refuse other values? |
| [esm/header-record.md](../esm/header-record.md) | 4 | Does New Vegas have header subrecords the page does not list, such as the ONAM of the lead-based spec? |
| [esm/header-record.md](../esm/header-record.md) | 5 | Is the 512-byte limit of author and description a limit of the editor only, or does the game also cut or refuse longer text? |
| [inflate/zlib-streams.md](../inflate/zlib-streams.md) | 1 | "Which of C6 to C8 the player's ..." |
| [records/cell-world-land-oblivion.md](../records/cell-world-land-oblivion.md) | 1 | "The land page calls the form ids ..." |
| [records/cell-world-land-oblivion.md](../records/cell-world-land-oblivion.md) | 2 | Which subrecords do the CELL, WRLD and LAND records of New Vegas have, and which of the above changed size or meaning? |
| [records/cell-world-land-oblivion.md](../records/cell-world-land-oblivion.md) | 3 | What are the fields of the lighting structure XCLL? |
| [records/cell-world-land-oblivion.md](../records/cell-world-land-oblivion.md) | 4 | What do the last three bytes of the LAND DATA subrecord and the unknown bytes of BTXT, ATXT and VTXT hold? |
| [records/cell-world-land-oblivion.md](../records/cell-world-land-oblivion.md) | 5 | Which bit of the first DATA byte stands for which optional subrecord? |
| [records/cell-world-land-oblivion.md](../records/cell-world-land-oblivion.md) | 6 | How many texture layers does the game itself accept on a quarter? |

## Still hypothesis

16 claims of this group are tagged hypothesis.

- [esm/container.md](../esm/container.md): 3: C2, C3, C7
- [inflate/zlib-streams.md](../inflate/zlib-streams.md): 1: C8
- [records/layouts.md](../records/layouts.md): 12: C1, C2, C3, C4, C5, C6, C7, C8, C9, C10, C11, C12
