---
topic: header-record
system: esm
status: draft
---

# The header record of a plugin file

## Scope

The subrecords of the TES4 record with which a plugin file starts, as one public page states them for Oblivion. The page marks itself as unfinished. The record header and its flags are in [container-oblivion-page](container-oblivion-page.md); how the master list is used for form ids is in [form-ids](form-ids.md). Claim C6 of [container](container.md), written from a lead, is not changed; the section after the claims compares.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| UESP, Oblivion Mod:Mod File Format/TES4 | https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/TES4 | 2026-11-21 |

## Claims

### C1

- claim: Whether a file is a master is decided by bit 0x1 of the flags in the header of its TES4 record and by nothing else: with the bit clear the file is an ordinary plugin whatever its file extension is.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/TES4
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file with extension esm and the bit clear that the Oblivion editor or game treats as a master.

### C2

- claim: HEDR is required and holds three values in this order: a 32-bit float version, which is 1.0 in Oblivion; a 32-bit signed count of the records and groups in the file, the TES4 record itself not counted; and a 32-bit unsigned number, the next free object id. The page notes that the third value varies more than its meaning explains.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/TES4
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An Oblivion plugin whose HEDR count differs from the number of records plus groups after the header record.

### C3

- claim: OFST is optional and the game ignores it. It occurs in the Oblivion master file, not in plugins, and a master does not need it.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/TES4
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An Oblivion master that the game loads differently after its OFST subrecord is removed and the sizes are corrected.

### C4

- claim: CNAM is the author and SNAM the description. Both are optional zero-terminated strings of at most 512 bytes with the terminator. Neither has a fixed length, so changing one moves everything after it in the file.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/TES4
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A plugin saved by the Oblivion editor with a description longer than 511 characters stored in full.

### C5

- claim: For a file it treats as a master the Oblivion editor shows a fixed author in its details view and does not show what CNAM holds.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/TES4
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A master file with its own text in CNAM that the details view of the Oblivion editor shows unchanged.

### C6

- claim: Each master a file depends on is one pair of subrecords: MAST, the file name of the master as a zero-terminated string, directly followed by DATA, a 64-bit number that is always 0. The pair repeats once per master.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/TES4
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A plugin saved by the Oblivion editor with a MAST subrecord that no DATA follows, or with a non-zero DATA.

### C7

- claim: The masters are listed in the order in which they were loaded when the file was saved, and the top byte of every form id in the file counts positions in that list.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/TES4
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A plugin with two masters in which a form id with top byte 01 names a record of the first master in the list.

### C8

- claim: In the plugins of New Vegas and Fallout 3 the header record has the subrecords HEDR, CNAM, then pairs of MAST and DATA, then ONAM, in this order; every MAST is followed by a DATA of eight zero bytes; the HEDR count equals the records and groups after the header record counted at every depth (10 of 10 and 6 of 6 plugins), and never the top-level items only; flag 0x1 is set in all 16 plugins, all with the extension esm; the version float is 1.32, 1.33 or 1.34 in New Vegas and 0.94 in Fallout 3.
- tag: observed
- source: observation:plugin-container-headers
- method: counted in the owner's data files of New Vegas and Fallout 3, read as data and never decoded for content; the numbers are in the observation
- tried: rung 1: the claims of this page that bear on it; rung 2: observation:plugin-container-headers.
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A plugin of the player's whose HEDR count differs from the records and groups after the header record at every depth.

## Notes for the reader

Which parts of claim C6 of [container](container.md) the page bears on (that claim stays as it is):

| Part of C6 | What the page says |
| --- | --- |
| TES4 is the header record and flag 0x1 marks a master | Supports it, and adds that the extension does not count. |
| HEDR: float version, count without the header record, next object id | Supports all three for Oblivion. |
| MAST followed by a DATA of eight bytes | Supports it for Oblivion, with the value always 0. |
| ONAM, a list of overridden form ids | The page does not know this subrecord. |

## Open questions

- What does OFST hold? The page lists, with doubt, entries of three bytes of unknown use, a one-byte running index, a four-character record type and a 32-bit number that is 0 except for CELL.
- What is DELE in the header record? The page has seen it in the Oblivion master only and does not know its content.
- Which version number does HEDR carry in New Vegas plugins, and does the game refuse other values? No saved page says.
- Does New Vegas have header subrecords the page does not list, such as the ONAM of the lead-based spec?
- Is the 512-byte limit of author and description a limit of the editor only, or does the game also cut or refuse longer text?
