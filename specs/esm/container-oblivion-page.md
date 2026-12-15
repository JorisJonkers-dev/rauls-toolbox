---
topic: container-oblivion-page
system: esm
status: draft
---

# The plugin container as the public page on the Oblivion format describes it

## Scope

Records, groups, subrecords and compressed records of a plugin file, as far as one public page states them. The page describes the format of Oblivion, the older game of the same engine family; every documented claim below is about that variant and says so. What differs in New Vegas is written as a hypothesis or an open question. The claims of [container](container.md), written from a lead, are not changed here; the section after the claims says which of them this page supports. The order of groups is in [group-hierarchy](group-hierarchy.md), the header record in [header-record](header-record.md).

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| UESP, Oblivion Mod:Mod File Format | https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format | 2026-11-21 |

## Claims

**The file as a whole**

### C1

- claim: In the Oblivion variant a plugin file is exactly one header record of type TES4 followed by any number of top groups; nothing else stands at the top level.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An Oblivion plugin that the game loads and that has a record other than TES4 at the top level outside every group.

### C2

- claim: The Oblivion editor reads files whose records and groups are ordered or nested with some freedom, but it always writes one fixed arrangement; the page advises a writer to produce that arrangement.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file saved by the Oblivion editor whose group order differs from one saved by the same editor from the same content.

**Records**

### C3

- claim: In the Oblivion variant a record header is 20 bytes: a four-character type, a 32-bit unsigned size of the data that does not count the header, 32 bits of flags, the form id, and a 32-bit version-control field. The data follows the header and is as long as the size says.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An Oblivion plugin in which walking records with a 20-byte header and the stated size does not land on the next record or group header.

### C4

- claim: The record flags the page names are: 0x00000001 the file is a master (on the header record only), 0x00000020 deleted, 0x00000200 casts shadows, 0x00000400 quest item or persistent reference, 0x00000800 initially disabled, 0x00001000 ignored, 0x00008000 visible when distant, 0x00020000 dangerous or off limits (on an interior cell), 0x00040000 the data is compressed, 0x00080000 waiting is not allowed.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A record in an Oblivion plugin with bit 0x00040000 set whose data is a plain run of subrecords, or an initially disabled reference without bit 0x00000800.

### C5

- claim: The header record always has form id 0, and some records of type GMST have form id 0 as well.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An Oblivion master whose TES4 record has a form id other than 0.

### C6

- claim: The data of a compressed record is a 32-bit unsigned number, the size of the data once inflated, followed by a zlib stream that fills the rest of the data (the record size minus 4). Inflated, it is the same run of subrecords an uncompressed record holds. The page says the stream is made with zlib at level 6.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A compressed record of an Oblivion plugin whose first four data bytes differ from the length its stream inflates to.

**Subrecords**

### C7

- claim: A subrecord, which the page calls a field, is a four-character type, a 16-bit unsigned size and then data of that size; like a record, its size does not count its own six header bytes. How the data reads depends on the record type and the subrecord type.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A record of an Oblivion plugin whose data, walked as six-byte headers and sizes, does not end exactly at the end of the record.

### C8

- claim: A subrecord larger than a 16-bit size can say is written in two parts: first a subrecord of type XXXX whose data is the real size as a 32-bit number, then the subrecord itself with 0 in its own size field. The page counts one such case in the master file of Oblivion.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A subrecord that follows an XXXX subrecord in an Oblivion file and has a size field other than 0.

**Groups**

### C9

- claim: In the Oblivion variant a group starts with a 20-byte header: the four characters GRUP, a 32-bit unsigned size, four bytes of label, a 32-bit group type and a 32-bit version-control field. The size counts the whole group with its header, unlike the sizes of records and subrecords.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A group of an Oblivion plugin whose size, taken as including the 20 header bytes, does not end at the next sibling.

### C10

- claim: There are eleven group types, and the type decides how the label reads. Type 0 is a top group and its label is a four-character record type. Types 1 (children of a worldspace), 6 (children of a cell), 7 (children of a dialogue topic), 8 (persistent children of a cell), 9 (temporary children of a cell) and 10 (children of a cell that are visible when distant) carry the form id of the parent. Types 2 and 3 (block and sub-block of interior cells) carry a 32-bit number, the block or sub-block number. Types 4 and 5 (block and sub-block of exterior cells) carry two 16-bit grid numbers, the Y one first and the X one second.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A group in an Oblivion plugin with a type above 10, or a group of type 4 whose label read as Y then X does not match the cells inside it.

### C11

- claim: The label of a group cannot be trusted as text: marking a group as ignored in the Oblivion editor changes a character of the label, the editor still reads the group, loading is not affected, and the next save writes the label clean again.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An Oblivion editor that skips the records of a top group whose label was altered by the ignore mark.

### C12

- claim: Groups exist so that a reader can skip a whole block of records it has no use for by its size alone; the child groups of worldspaces and cells also carry structure, such as the split of a cell into persistent and other references.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A group whose stated size cannot be used to skip to the next sibling in a file the game loads.

**The version-control field**

### C13

- claim: The low 16 bits of the version-control field are a date stamp or 0: its low byte is the day of the month, its high byte counts months with 1 standing for January 2003 and 13 for January 2004. The page says the count is only dependable for the years 2003 to 2010. The date is the day the editor was started, not the day of the save, so one file normally carries one date throughout.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file saved by the Oblivion editor in a session started on a known day whose groups carry a different day byte.

### C14

- claim: The high 16 bits of the version-control field are 0 unless the editor runs with version control; then the low byte of that half is the id of the user who last had the form checked out and the high byte is the id of the user who has it checked out now, 0 meaning nobody.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file saved without version control whose groups have a non-zero upper half in this field.

### C15

- claim: Records carry version-control data one by one only in master files; a plugin normally has it per group and 0 in most records, with rare exceptions.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A plugin saved by the Oblivion editor without version control in which most records have a non-zero version-control field.

**What differs in New Vegas**

### C16

- claim: The record and group headers of New Vegas are 24 bytes, four more than the 20 bytes the page gives for Oblivion, and the field order of the first 20 bytes is the same.
- tag: observed
- source: observation:plugin-container-headers
- method: counted in the owner's data files, read as data and never decoded for content; the lane tests and the numbers are in the observation
- tried: earlier: rung 1: the saved page covers only the Oblivion variant and no saved page describes the New Vegas headers. Rung 2 and 3: not tried in this session. Rung 2: observation:plugin-container-headers.
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A New Vegas plugin of the player in which walking records with a 24-byte header does not land on the next header, while a 20-byte header does.

## Notes for the reader

Which claims of [container](container.md) the page bears on (those claims stay as they are):

| Claim there | What the page says |
| --- | --- |
| C1, record header | Supports the first five fields and their order. The page gives 20 bytes for Oblivion and has no form-version field, so the 24-byte size and the last two fields stay unconfirmed. |
| C2, group header | Supports GRUP, a size that counts the header, the label and the type. The page gives 20 bytes for Oblivion and one 32-bit field after the type where the lead has four 16-bit fields. |
| C3, group types | Supports all eleven types and every label reading, including Y before X. |
| C4, compressed record | Supports the flag 0x00040000, the 32-bit inflated size and the zlib stream. |
| C5, subrecords and XXXX | Supports all of it. |

## Open questions

- Are the four extra header bytes of New Vegas a form version and a second version-control field, as the lead-based spec says? No saved page states it.
- Does New Vegas use the same record flag values? The page lists them for Oblivion only.
- The page gives no byte order for the numbers of a plugin file. A page on the land record of the same site calls form ids big-endian; see the open question in the cell, world and land spec.
- Which group types beyond 10, if any, does New Vegas know?
