---
topic: archives
system: coverage
status: draft
---

# Specs: Archives (bsa)

## Scope

The spec files of this group, counted by the rule of [the map](README.md#how-the-counts-are-made): 1 spec files, 28 claims (24 documented, 4 observed, 0 analysed, 0 hypothesis, 0 refuted). Counts, names, ids and the files' own question sentences only; what a claim says is in its spec file. Open questions are quoted from the spec files and the observation files; none is answered here.

## Spec files

| Spec file | Claims | documented | observed | analysed | hypothesis | refuted | Open questions |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [bsa/archive-layout.md](../bsa/archive-layout.md) | 28 | 24 | 4 | 0 | 0 | 0 | 9 |
| **Total** | 28 | 24 | 4 | 0 | 0 | 0 | 9 |

## Pages cited

Pages the spec files of this group name in their Sources tables; the saved date is the one the spec file states. A page counts as covered in [the map](README.md) when its address is the source of a claim.

| Page | Address | Saved | Cited by |
| --- | --- | --- | --- |
| UESP, Skyrim Mod:Archive File Format | https://en.uesp.net/w/index.php?title=Skyrim_Mod:Archive_File_Format&oldid=3098605 | 2026-11-21 | archive-layout |
| UESP, Oblivion Mod:BSA File Format | https://en.uesp.net/wiki/Oblivion_Mod:BSA_File_Format | 2026-11-21 | archive-layout |
| UESP, Oblivion Mod:Hash Calculation | https://en.uesp.net/wiki/Oblivion_Mod:Hash_Calculation | 2026-11-21 | archive-layout |
| GECK Wiki, BSA Files | https://geckwiki.com/index.php?title=BSA_Files&oldid=39589 | 2026-11-21 | archive-layout |
| GECK Wiki, Packing Assets in BSA Tutorial | https://geckwiki.com/index.php?title=Packing_Assets_in_BSA_Tutorial&oldid=40731 | 2026-11-21 | archive-layout |
| Nexus Mods Wiki, LOD Generation For New Vegas and Fallout 3 | https://wiki.nexusmods.com/index.php?title=LOD_Generation_For_New_Vegas_and_Fallout_3&oldid=40231 | 2026-11-21 | archive-layout |

## Observation files

| Observation | Status | Date | Question | First sentence of the result |
| --- | --- | --- | --- | --- |
| [archive-file-size-bit](../observations/archive-file-size-bit.md) | open | 2026-12-24 | Does the original honour bit 0x40000000 of the size field of a file record: is a file with the bit set read as compressed in an archive without flag 0x4, and as uncompressed in one with it? | Not run yet. |
| [archive-layout-and-compression](../observations/archive-layout-and-compression.md) | done | 2026-12-14 | Does an archive of the two games follow the layout of version 104 on the archive page, which flag says that files are compressed by default, does bit 0x40000000 of the size field invert this, and are there embedded names, big-endian archives and archives that deviate? | Supported in the main, with one claim that the data cannot decide. |
| [archive-name-hash-prose](../observations/archive-name-hash-prose.md) | done | 2026-12-14 | Does the preparation of a name described on the archive page (lower case, backslash, no separator at the ends of a folder path, the file name alone with its extension) give, with the crate's own hash function, the hash that every archive stores, and are the records stored in rising order? | Supported. |
| [archive-name-letters-outside-ascii](../observations/archive-name-letters-outside-ascii.md) | open | 2026-12-24 | Does the original find a file in an archive when the name it asks for differs from the stored name only in the case of a letter outside ASCII? | Not run yet. |
| [archive-same-file-winner](../observations/archive-same-file-winner.md) | open | 2026-12-15 | When two archives that the game loads both hold a file with the same path and the file is not also present as a loose file, which archive's copy does the game use? | Not run yet. |

## Open contradictions

Statements of two pages that a spec file keeps side by side (the file says both are kept or that the matter is not settled). Quoted by their opening words; the file holds the full text.

| Spec file | Open question | Opening words |
| --- | --- | --- |
| [bsa/archive-layout.md](../bsa/archive-layout.md) | Q2 | "The page on version 103 says in ..." |
| [bsa/archive-layout.md](../bsa/archive-layout.md) | Q3 | "The page on version 103 says that ..." |
| [bsa/archive-layout.md](../bsa/archive-layout.md) | Q9, claims C24 and C26 | "How do archives rank among themselves? ..." |

## Questions left for the running game and for the next pages

Every bullet under "Open questions" in the spec files, by file and number, as the file asks it (a bullet that opens with a statement is shown by its question sentence, or by its opening words when it has none).

| Spec file | Q | Question |
| --- | ---: | --- |
| [bsa/archive-layout.md](../bsa/archive-layout.md) | 1 | "The arithmetic of the 64-bit hash. The ..." |
| [bsa/archive-layout.md](../bsa/archive-layout.md) | 2 | "The page on version 103 says in ..." |
| [bsa/archive-layout.md](../bsa/archive-layout.md) | 3 | "The page on version 103 says that ..." |
| [bsa/archive-layout.md](../bsa/archive-layout.md) | 4 | Does New Vegas act on the size bit of claim C12? |
| [bsa/archive-layout.md](../bsa/archive-layout.md) | 5 | Are letters outside ASCII folded when a name is looked up? |
| [bsa/archive-layout.md](../bsa/archive-layout.md) | 6 | What does flag 0x80 do in version 103? |
| [bsa/archive-layout.md](../bsa/archive-layout.md) | 7 | Which archive flags and file-type flags does New Vegas itself act on, and does it refuse an archive without 0x1 or 0x2? |
| [bsa/archive-layout.md](../bsa/archive-layout.md) | 8 | Does any archive shipped with New Vegas set 0x100? |
| [bsa/archive-layout.md](../bsa/archive-layout.md) | 9 | How do archives rank among themselves? |

## Still hypothesis

0 claims of this group are tagged hypothesis.

None.
