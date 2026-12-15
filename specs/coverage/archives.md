---
topic: archives
system: coverage
status: draft
---

# Specs: Archives (bsa)

## Scope

The spec files of this group, counted by the rule of [the map](README.md#how-the-counts-are-made): 1 spec files, 23 claims (19 documented, 4 observed, 0 analysed, 0 hypothesis, 0 refuted). Counts, names, ids and the files' own question sentences only; what a claim says is in its spec file. Open questions are quoted from the spec files and the observation files; none is answered here.

## Spec files

| Spec file | Claims | documented | observed | analysed | hypothesis | refuted | Open questions |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [bsa/archive-layout.md](../bsa/archive-layout.md) | 23 | 19 | 4 | 0 | 0 | 0 | 7 |
| **Total** | 23 | 19 | 4 | 0 | 0 | 0 | 7 |

## Pages cited

Pages the spec files of this group name in their Sources tables; the saved date is the one the spec file states. A page counts as covered in [the map](README.md) when its address is the source of a claim.

| Page | Address | Saved | Cited by |
| --- | --- | --- | --- |
| UESP, Skyrim Mod:Archive File Format | https://en.uesp.net/w/index.php?title=Skyrim_Mod:Archive_File_Format&oldid=3098605 | 2026-11-21 | archive-layout |
| UESP, Oblivion Mod:BSA File Format | https://en.uesp.net/wiki/Oblivion_Mod:BSA_File_Format | 2026-11-21 | archive-layout |
| UESP, Oblivion Mod:Hash Calculation | https://en.uesp.net/wiki/Oblivion_Mod:Hash_Calculation | 2026-11-21 | archive-layout |

## Observation files

| Observation | Status | Date | Question | First sentence of the result |
| --- | --- | --- | --- | --- |
| [archive-layout-and-compression](../observations/archive-layout-and-compression.md) | done | 2026-12-14 | Does an archive of the two games follow the layout of version 104 on the archive page, which flag says that files are compressed by default, does bit ... (quoted in full in the file) | Supported in the main, with one claim that the data cannot decide. |
| [archive-name-hash-prose](../observations/archive-name-hash-prose.md) | done | 2026-12-14 | Does the preparation of a name described on the archive page (lower case, backslash, no separator at the ends of a folder path, the file name alone with its extension) give, with the crate's own hash function, the hash that every archive stores, and are the records stored in rising order? | Supported. |

## Open contradictions

Statements of two pages that a spec file keeps side by side (the file says both are kept or that the matter is not settled). Quoted by their opening words; the file holds the full text.

| Spec file | Open question | Opening words |
| --- | --- | --- |
| [bsa/archive-layout.md](../bsa/archive-layout.md) | Q2 | "The page on version 103 says in ..." |
| [bsa/archive-layout.md](../bsa/archive-layout.md) | Q3 | "The page on version 103 says that ..." |

## Questions left for the running game and for the next pages

Every bullet under "Open questions" in the spec files, by file and number, as the file asks it (a bullet that opens with a statement is shown by its question sentence, or by its opening words when it has none).

| Spec file | Q | Question |
| --- | ---: | --- |
| [bsa/archive-layout.md](../bsa/archive-layout.md) | 1 | "The arithmetic of the 64-bit hash. The ..." |
| [bsa/archive-layout.md](../bsa/archive-layout.md) | 2 | "The page on version 103 says in ..." |
| [bsa/archive-layout.md](../bsa/archive-layout.md) | 3 | "The page on version 103 says that ..." |
| [bsa/archive-layout.md](../bsa/archive-layout.md) | 4 | What does flag ... (quoted in full in the file) |
| [bsa/archive-layout.md](../bsa/archive-layout.md) | 5 | Which archive flags and file-type flags does New Vegas itself act on, and does it refuse an archive without ... (quoted in full in the file) |
| [bsa/archive-layout.md](../bsa/archive-layout.md) | 6 | Does any archive shipped with New Vegas set ... (quoted in full in the file) |
| [bsa/archive-layout.md](../bsa/archive-layout.md) | 7 | How do archive files and loose files rank against each other, and archives among themselves? |

## Still hypothesis

0 claims of this group are tagged hypothesis.

None.
