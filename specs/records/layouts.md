---
topic: layouts
system: records
status: draft
---

# The layouts of the records

## Scope

How the subrecords of a record are read as typed fields: the primitive encodings, the shapes that build on them and the
names of header flag bits. The records crate of the data family, with its schema, decode and encode modules and its layout data, is written from this. The container (records, groups, subrecord headers) has its own spec, `specs/esm/container.md`. What a field means in the game is not here.

Claims C1 to C12 are hypotheses: the basis is the lead (the NVForever decoder and the schemas of NVForever and NVRE,
which cite public definitions and readings of the player's own files), and no player's file was opened for them. C13 to
C15 were counted in the player's files. C16 to C19 come from the public record pages, for the records that people, their
factions and the ground for paths need, and list the fields in the order of the bytes. C20 says where the lead knows
more than the pages. What the fields mean is in [tasks-of-a-person](../actors/tasks-of-a-person.md),
[factions](../actors/factions.md) and [ground-for-paths](../world/ground-for-paths.md).
The record lane of `nvdev-systest` (`game_data_records`) decodes every record of every covered type of the player's
plugins, counts them as in full, partial or failed, counts the fields with trailing bytes and writes the decoded
records back; those counts are the falsifiers in practice. No layout, name or value of the game is written here.

## Claims

### C1

- claim: Every number in a subrecord is stored little-endian. The integer types are 8, 16, 32 and 64 bits, signed or not; floats are IEEE 754 binary32 and binary64; a form id is 32 bits, its top byte the index into the plugin's master list.
- tag: hypothesis
- source: lead:nvforever@ca22c0a419c7c0a4e4fc5c9c6425c0e14b217836:crates/fnv-esm/src/decode.rs
- method: read the lead; no player's file was opened for this spec
- tried: rung 1 and 2: not tried yet. Rung 3: the lane counts records that do not read as stated, by record type and error kind.
- date: 2026-12-14
- by: porter
- confidence: low
- falsified-by: A decoded subrecord of a typed layout in which a number, read this way, is outside what the field is for in every record of the player's plugins (a float that is not finite in all records, a form id whose master index is beyond the master list in all records), while the same bytes read big-endian are sensible.

### C2

- claim: A zero-terminated string field is its text bytes followed by one NUL; it ends at the first NUL, and whatever follows belongs to the next field of the subrecord. A subrecord with no NUL in a field of this kind is not this layout.
- tag: hypothesis
- source: lead:nvforever@ca22c0a419c7c0a4e4fc5c9c6425c0e14b217836:crates/fnv-esm/src/decode.rs
- method: read the lead; no player's file was opened for this spec
- tried: rung 1 and 2: not tried yet. Rung 3: the lane counts records that do not read as stated, by record type and error kind.
- date: 2026-12-14
- by: porter
- confidence: low
- falsified-by: A subrecord of a layout that names a zero-terminated string, in the player's plugins, whose text continues after its first NUL, or that has no NUL where the field ends.

### C3

- claim: A list of zero-terminated strings is each string with its NUL, then one more NUL that closes the list; an empty list is no bytes at all.
- tag: hypothesis
- source: lead:nvforever@ca22c0a419c7c0a4e4fc5c9c6425c0e14b217836:crates/fnv-esm/src/decode.rs
- method: read the lead; no player's file was opened for this spec
- tried: rung 1 and 2: not tried yet. Rung 3: the lane counts records that do not read as stated, by record type and error kind.
- date: 2026-12-14
- by: porter
- confidence: low
- falsified-by: A subrecord of a layout that names a list of strings that, in the player's plugins, ends after its last string's NUL with no closing NUL, or holds a closing NUL when empty.

### C4

- claim: A length-prefixed string is a 32-bit length followed by that many text bytes, with no terminator. The layouts of NVRE call this `len_string`, those of NVForever `lstring`; this repository reads the two as one.
- tag: hypothesis
- source: lead:nvforever@ca22c0a419c7c0a4e4fc5c9c6425c0e14b217836:crates/fnv-esm/src/decode.rs and lead:nvre@f77966517d914ec3c8956568763af9b1ff59608d:schemas/ (the fields that use both names for the same bytes agree)
- method: read the lead; no player's file was opened for this spec
- tried: rung 1 and 2: not tried yet. Rung 3: the lane counts records that do not read as stated, by record type and error kind.
- date: 2026-12-14
- by: porter
- confidence: low
- falsified-by: A subrecord of a layout with a length-prefixed string in which the length does not equal the bytes of the string up to the next field in the player's plugins.

### C5

- claim: The text of a subrecord is Windows-1252, one byte per character, where the game's own data is meant for a Western edition. A character that Windows-1252 cannot hold cannot be written back.
- tag: hypothesis
- source: lead:nvforever@ca22c0a419c7c0a4e4fc5c9c6425c0e14b217836:crates/fnv-esm/src/decode.rs
- method: read the lead; no player's file was opened for this spec
- tried: rung 1 and 2: not tried yet. Rung 3: the lane counts records that do not read as stated, by record type and error kind.
- date: 2026-12-14
- by: porter
- confidence: low
- falsified-by: A string field in the player's plugins that holds bytes only a different code page explains (for example a run of high bytes that read as another script in many records).

### C6

- claim: A counted array is a count of 8, 16 or 32 bits followed by that many elements; an array without a count fills the rest of the subrecord; an array of fixed count holds that many elements.
- tag: hypothesis
- source: lead:nvforever@ca22c0a419c7c0a4e4fc5c9c6425c0e14b217836:crates/fnv-esm/src/decode.rs
- method: read the lead; no player's file was opened for this spec
- tried: rung 1 and 2: not tried yet. Rung 3: the lane counts records that do not read as stated, by record type and error kind.
- date: 2026-12-14
- by: porter
- confidence: low
- falsified-by: A subrecord whose layout has a count prefix, in which the elements that follow do not fill the subrecord exactly (apart from trailing bytes counted as such) in the player's plugins.

### C7

- claim: Some subrecords change size with the version of the record or of the game: a layout with several variants is read by the number of bytes left, the first variant whose size equals it, else the variant without a size.
- tag: hypothesis
- source: lead:nvforever@ca22c0a419c7c0a4e4fc5c9c6425c0e14b217836:crates/fnv-esm/src/decode.rs
- method: read the lead; no player's file was opened for this spec
- tried: rung 1 and 2: not tried yet. Rung 3: the lane counts records that do not read as stated, by record type and error kind.
- date: 2026-12-14
- by: porter
- confidence: low
- falsified-by: A subrecord that, in the player's plugins, has a size no variant holds and that a different rule (by flag or by field) would explain.

### C8

- claim: A struct may end early: fields marked optional at its end may be absent, and once one is absent every later one is.
- tag: hypothesis
- source: lead:nvforever@ca22c0a419c7c0a4e4fc5c9c6425c0e14b217836:crates/fnv-esm/src/decode.rs
- method: read the lead; no player's file was opened for this spec
- tried: rung 1 and 2: not tried yet. Rung 3: the lane counts records that do not read as stated, by record type and error kind.
- date: 2026-12-14
- by: porter
- confidence: low
- falsified-by: A subrecord of a struct layout in which an optional field is absent but a later optional field is present, in the player's plugins.

### C9

- claim: The flag bits of the record header (the 32-bit flags of the record) have names that depend on the record type; the layouts list the named bits per record type and the other bits are kept as unknown.
- tag: hypothesis
- source: lead:nvre@f77966517d914ec3c8956568763af9b1ff59608d:schemas/fnv/header_flags.json and lead:nvforever@ca22c0a419c7c0a4e4fc5c9c6425c0e14b217836:schemas/fnv/
- method: read the lead; no player's file was opened for this spec
- tried: rung 1 and 2: not tried yet. Rung 3: the lane counts records that do not read as stated, by record type and error kind.
- date: 2026-12-14
- by: porter
- confidence: low
- falsified-by: A bit of the header flags of a record type that the layouts name, which is set in no record of that type in the player's plugins but set in records of other types in the same role, or that is set only together with a field the name does not suggest.

### C10

- claim: Fallout 3 shares the record layouts of New Vegas except for the record types CONT, DOBJ, PACK and REGN (and one header flag name set, of NAVM); the Fallout 3 layouts replace those of New Vegas as a whole.
- tag: hypothesis
- source: lead:nvre@f77966517d914ec3c8956568763af9b1ff59608d:schemas/fo3/
- method: read the lead; no player's file was opened for this spec
- tried: rung 1 and 2: not tried yet. Rung 3: the lane counts records that do not read as stated, by record type and error kind.
- date: 2026-12-14
- by: porter
- confidence: low
- falsified-by: A record of one of these types in the player's Fallout 3 plugins that decodes in full with the New Vegas layout, and not in full with the Fallout 3 one; or a record of another type that decodes better with a changed layout.

### C11

- claim: Where the two projects disagree on a layout, one of the two layouts reads the player's data and the other does not; the shipped data keeps both and uses the one of NVRE as the main one. The records and subrecords concerned are ARMA DATA, ARMA DNAM, CAMS DATA, CPTH ANAM, CREA ACBS, CREA CSDT, CSTY CSTD, DOBJ DATA, ECZN DATA, LSCT DATA, REFR TNAM, REGN RDSD, RGDL DATA, TERM ITXT, TERM RNAM, and the header flag names of ACTI, ALCH, CONT, MSTT, SCOL, STAT, WEAP.
- tag: hypothesis
- source: lead:nvre@f77966517d914ec3c8956568763af9b1ff59608d:schemas/ and lead:nvforever@ca22c0a419c7c0a4e4fc5c9c6425c0e14b217836:schemas/fnv/
- method: read the lead; no player's file was opened for this spec
- tried: rung 1 and 2: not tried yet. Rung 3: the lane counts records that do not read as stated, by record type and error kind.
- date: 2026-12-14
- by: porter
- confidence: low
- falsified-by: A count over the player's plugins in which the alternative layout of one of these subrecords decodes more records in full than the main layout.

### C12

- claim: A decoded subrecord, written back with the same layout, gives the same bytes: nothing in the shipped layouts is stored in a form that the decoded value loses (floats keep their bits, a number keeps its value whether or not an enum or flag name covers it).
- tag: hypothesis
- source: lead:nvforever@ca22c0a419c7c0a4e4fc5c9c6425c0e14b217836:crates/fnv-esm/src/encode.rs
- method: read the lead; no player's file was opened for this spec
- tried: rung 1 and 2: not tried yet. Rung 3: the lane counts records that do not read as stated, by record type and error kind.
- date: 2026-12-14
- by: porter
- confidence: low
- falsified-by: A record of the player's plugins that decodes in full and does not encode back to the same payload (the lane counts these as `reencode.differs`).

### C13

- claim: In the plugins of New Vegas and Fallout 3 the form ids of the reference fields that were counted are stored low byte first with the top byte as the index into the master list, as claim C1 says; the rest of C1 (the integer and float types) was not counted.
- tag: observed
- source: observation:plugin-form-id-byte-order
- method: counted in the owner's data files of New Vegas and Fallout 3, read as data and never decoded for content; the numbers are in the observation
- tried: rung 1: the claims of this page that bear on it; rung 2: observation:plugin-form-id-byte-order.
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A reference field in the player's plugins whose form id resolves only high byte first.

### C14

- claim: Decoding the Fallout 3 plugins with the layouts of New Vegas decodes fewer records in full only for the record types DOBJ, PACK and REGN, and decoding the New Vegas plugins with the layouts of Fallout 3 decodes fewer only for DOBJ. CONT shows no difference in the number of records decoded in full, so the part of claim C10 that names CONT is not shown by this.
- tag: observed
- source: observation:script-variables-and-layout-sets
- method: counted in the owner's data files of New Vegas and Fallout 3, read as data and never decoded for content; the numbers are in the observation
- tried: rung 1: the claims of this page that bear on it; rung 2: observation:script-variables-and-layout-sets.
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A record type other than DOBJ, PACK and REGN that decodes in full under one set of layouts and not under the other.

### C15

- claim: In the plugins of the two game roots every record of a type with a layout that decodes in full encodes back to the same bytes: 1,561,570 records the same and none that differs; 386 records decode only in part, so claim C12 is shown for the fully decoded records only.
- tag: observed
- source: observation:script-variables-and-layout-sets
- method: counted in the owner's data files of New Vegas and Fallout 3, read as data and never decoded for content; the numbers are in the observation
- tried: rung 1: the claims of this page that bear on it; rung 2: observation:script-variables-and-layout-sets.
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A fully decoded record that encodes back to other bytes.

### C16

- claim: A task (PACK) has these structs. PKDT: marks of 32 bits, kind of 8 bits, one unused byte, marks for the behaviour towards others of 16 bits, marks of the kind of 16 bits, two unused bytes; the third set of marks may be absent. PSDT: month, day of the week, date and time of 8 bits each, then a duration of 32 bits. PLDT and PLD2: kind, value and radius of 32 bits each. PTDT and PTD2: kind, value, a count or distance of 32 bits each, and a float without a name. Of these PKDT and PSDT are in every task. After the other fields come three groups for the start, the end and the change, each with a marker, an idle animation, a script and a topic.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/PACK.html
- method: read 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A PSDT of another size than 8 bytes, or a PLDT of another size than 12.

### C17

- claim: A mesh (NAVM) has these arrays, in this order, after its version and a DATA with the form id of the cell and five counts of 32 bits. NVVX: three floats for a corner. NVTR: 16 bytes for a triangle, which are three corner numbers and three edge numbers of 16 bits and 32 bits of marks. NVCA: numbers of 16 bits, which the page takes for triangles without being sure. NVDP: 8 bytes for a door, which are the form id of its reference, a triangle number of 16 bits and two unused bytes. NVGD: a divisor of 32 bits, two floats for the greatest distances, six floats for the box, then the lists of triangle numbers of 16 bits. NVEX: 10 bytes for a connection, which are four bytes without a name, the form id of a mesh or none, and a triangle number of 16 bits.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/NAVM.html
- method: read 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An NVTR whose size is no multiple of 16, or an NVEX whose size is no multiple of 10.

### C18

- claim: The map of all meshes (NAVI) has a version and two repeated structs. NVMI: four bytes without a name, the form id of the mesh, the form id of its cell or its worldspace, two signed numbers of 16 bits for the place in the grid of cells, and a rest without a name whose length differs. NVCI: the form id of a mesh, two lists of meshes and one of doors. The page gives neither the lengths of the lists nor what joins them. The layouts that this repository ships have no NVMI.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/NAVI.html
- method: read 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An NVMI whose third field is neither a cell nor a worldspace.

### C19

- claim: The records behind the relations of people have these structs. XNAM, in FACT and RACE: the form id of a faction or race, a signed number of 32 bits, and a reaction of 32 bits. DATA of FACT: two bytes of marks and two unused bytes. RNAM: the number of a rank in 32 bits, followed by its titles. WMI1: the form id of a REPU. DATA of REPU: one float. SNAM of a person: the form id of a faction, a rank of 8 bits, three unused bytes. AIDT of a person has 20 bytes: aggression, confidence, energy, responsibility and mood of 8 bits each, three unused bytes, 32 bits of services, the skill he teaches and its limit of 8 bits each, help and the mark for the aggro radius of 8 bits each, and the radius of 32 bits.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/XNAM%20(FACT,%20RACE).html
- method: read 2026-12-25; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/FACT.html (read 2026-12-25), https://tes5edit.github.io/fopdoc/FalloutNV/Records/REPU.html (read 2026-12-25), https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/SNAM%20(CREA,%20NPC_).html (read 2026-12-25), https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/AIDT.html (read 2026-12-25)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An AIDT of another size than 20 bytes.

### C20

- claim: Where the shipped layouts say more than the record pages, they are right. The 32 bits of marks of a triangle are 16 bits of marks and 16 bits of cover. The marks 0x8, 0x10, 0x20 and 0x800 are deleted, no large creatures, overlapping and found. The first field of a connection is its kind (0 a border, 1 a ledge up, 2 a ledge down, 3 a border that can be switched off). NVCA lists the triangles with cover. The two lists of meshes in NVCI are those over ordinary and over preferred ground. XNDP has a triangle number of 16 bits after the mesh. The three groups at the end of a task begin with three different markers and not with the same one, and the duration of a task is in hours.
- tag: hypothesis
- source: lead:nvre@f77966517d914ec3c8956568763af9b1ff59608d:schemas/fnv/
- method: compared the shipped layouts with the record pages; no player's file was opened. The request [actor-ground-link-kinds](../observations/actor-ground-link-kinds.md) asks for the part on meshes, [actor-task-schedule](../observations/actor-task-schedule.md) for the duration. The rest changes nothing that is built now and has no request
- tried: rung 1: the record pages have these fields without a name, as other types, or not at all
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A connection with 2 as its first field whose other triangle lies higher, or a task whose second group begins with the marker of the first.
