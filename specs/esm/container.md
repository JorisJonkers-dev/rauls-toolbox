---
topic: container
system: esm
status: draft
---

# The container of a plugin file

## Scope

How the file of a plugin (ESM or ESP) is laid out as records, groups and subrecords, and what a reader does with a
compressed record. The crate `nvdata-esm` (modules `container` and `plugin`) is written from this. What a record type
means is not here: that is the schemas of `nvdata-records`. The zlib streams are in `specs/inflate/zlib-streams.md`.

The claims below are hypotheses from the lead, except those that an observation of the player's data files has since confirmed (tag observed) and C7, which a public page states for a tool (tag documented). The public document the lead cites for the layout (the UESP page "Tes4Mod:Mod File
Format", en.uesp.net/wiki/Tes4Mod:Mod_File_Format) could not be fetched when this was written: the server refused the
request. When it can be read, the claims it confirms go to `documented` with its address as the source.

## Claims

### C1

- claim: A record starts with a 24-byte header: a four-byte type, the data size as a little-endian 32-bit number (not counting the header), the flags (32 bits), the form id (32 bits), a 32-bit version-control field, a 16-bit form version and a 16-bit second version-control field; the data follows at once.
- tag: observed
- source: observation:plugin-container-headers
- method: counted in the owner's data files, read as data and never decoded for content; the lane tests and the numbers are in the observation
- tried: earlier: rung 1: the public page named above (refused, no answer); the xEdit definitions that the lead names were not opened. Rung 2 and 3: not tried yet. Rung 2: observation:plugin-container-headers.
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A plugin of the player's whose record header, read in this order, gives a data size that does not end at the next header.

### C2

- claim: A group is a record-like block that starts with the four bytes GRUP and a 24-byte header: the size as a 32-bit number that counts the header itself, a four-byte label, a signed 32-bit type, then four 16-bit fields (a date stamp, two unknown, a version). The children (records and groups) follow up to the size.
- tag: hypothesis
- source: lead:nvforever@fe9e966b4c576b2809a0fd732417b2bf523808e7:crates/fnv-esm/src/raw.rs
- method: read the lead; no player's file was opened for this spec
- tried: rung 1: the public page named above (refused, no answer); the xEdit definitions that the lead names were not opened. Rung 2 and 3: not tried yet.
- date: 2026-12-14
- by: porter
- confidence: low
- falsified-by: A group in the player's plugins whose size does not end at the next sibling of the group, when the size counts the header, or that has a size below 24.

### C3

- claim: The group types are numbers 0 to 10: top (label is a record type), world children, interior cell block, interior cell sub-block, exterior cell block, exterior cell sub-block, cell children, topic children, cell persistent children, cell temporary children, cell visible-distant children. The label is a form id for types 1, 6, 7, 8, 9 and 10, a block number for 2 and 3, and two 16-bit grid numbers (y first, then x) for 4 and 5.
- tag: hypothesis
- source: lead:nvforever@fe9e966b4c576b2809a0fd732417b2bf523808e7:crates/fnv-esm/src/raw.rs
- method: read the lead; no player's file was opened for this spec
- tried: rung 1: the public page named above (refused, no answer); the xEdit definitions that the lead names were not opened. Rung 2 and 3: not tried yet.
- date: 2026-12-14
- by: porter
- confidence: low
- falsified-by: A group of one of these types in the player's plugins whose label does not read as stated, or a group type above 10.

### C4

- claim: A record whose flags have bit 0x00040000 set holds a 32-bit inflated size followed by a zlib stream that inflates to exactly that size; the result is the subrecord data.
- tag: observed
- source: observation:plugin-record-compression
- method: counted in the owner's data files, read as data and never decoded for content; the lane tests and the numbers are in the observation
- tried: earlier: rung 1: the public page named above (refused, no answer); the xEdit definitions that the lead names were not opened. Rung 2 and 3: not tried yet. Rung 2: observation:plugin-record-compression.
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A compressed record in the player's plugins whose first four bytes are not the size its stream inflates to.

### C5

- claim: The data of a record is a run of subrecords: a four-byte type, a 16-bit size and the data. A subrecord of type XXXX has a size of 4 and a 32-bit number as data; that number is the real size of the next subrecord, whose own 16-bit size is 0.
- tag: observed
- source: observation:plugin-container-headers
- method: counted in the owner's data files, read as data and never decoded for content; the lane tests and the numbers are in the observation
- tried: earlier: rung 1: the public page named above (refused, no answer); the xEdit definitions that the lead names were not opened. Rung 2 and 3: not tried yet. Rung 2: observation:plugin-container-headers.
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A plugin in which a subrecord longer than 65535 bytes is not preceded by XXXX, or an XXXX before a subrecord whose own size is not 0.

### C6

- claim: The plugin starts with a TES4 record, the header record; flag 0x1 on it marks a master file. Its HEDR subrecord holds a float version, a 32-bit count of the records and groups that follow (the header record not counted) and the next object id; each MAST subrecord names a master, followed by a DATA subrecord of eight bytes; ONAM holds a list of 32-bit form ids of overridden forms.
- tag: observed
- source: observation:plugin-container-headers
- method: counted in the owner's data files, read as data and never decoded for content; the lane tests and the numbers are in the observation
- tried: earlier: rung 1: the public page named above (refused, no answer); the xEdit definitions that the lead names were not opened. Rung 2 and 3: not tried yet. Rung 2: observation:plugin-container-headers.
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A plugin of the player's whose HEDR count differs from the number of records and groups after the header record, or a MAST that no DATA follows in a plugin the game loads.

### C7

- claim: xEdit, a tool for the plugins of Fallout 3 and New Vegas, reads the top byte of a form id as the index in the file's own list of masters, and an index equal to or above the number of masters as the file itself (claim C20 of [form-ids](form-ids.md)). A reader of plugin files can follow this. That the game does the same is not stated on any page read.
- tag: documented
- source: https://tes5edit.github.io/docs/10-fo3edit-faq.html
- method: read on 2026-12-24, question 10.4.11 of the page
- tried: earlier: hypothesis from a lead (nvforever). Rung 1: the page named above answers it for the tool. Rung 2: observation:plugin-form-id-top-byte, claim C9, agrees for plugins of 0 or 1 master. Rung 3, for the game: the requests plugin-form-id-zero-several-masters and plugin-form-id-above-master-count are open.
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The tool shows, for a plugin with three masters, an id with the top byte 01 as a record of the first or the third master.

### C8

- claim: In the plugins of New Vegas and Fallout 3 the record header and the group header are 24 bytes and the size of a group counts its own header (claims C1 and C2 above). The group types 0 to 9 occur and none above 9: type 0 has a label of four type characters, types 1, 6 and 7 have the form id of the record before the group read low byte first, types 8 and 9 repeat the label of the group around them, the block and sub-block of interior cells are the last digit and the digit before it of the cell's object index, and the exterior groups of types 4 and 5 hold y first and then x, over 32 by 32 and 8 by 8 cells. Type 10 does not occur, so the reading of type 10 in claim C3 is not shown by this.
- tag: observed
- source: observation:plugin-container-headers
- method: counted in the owner's data files of New Vegas and Fallout 3, read as data and never decoded for content; the numbers are in the observation
- tried: rung 1: the claims of this page that bear on it; rung 2: observation:plugin-container-headers.
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A group whose label does not read as stated, a group of type 10 or above, or a group smaller than 24 bytes in a plugin of the player's.

### C9

- claim: In the plugins of New Vegas and Fallout 3 the top byte of a form id is below the number of masters in 1,363 and 1,862 records, equal to it in 628,424 and 930,300, and above it in 1 and 6 records. A form id below the count names a record that the master defines in 1,324 of 1,363 and 1,862 of 1,862 cases. Two exceptions are not explained: 39 below-count ids in New Vegas that no plugin defines, and 7 above-count ids, for which no check showed whether the game loads them. The counts agree with claim C7 for plugins of 0 or 1 master.
- tag: observed
- source: observation:plugin-form-id-top-byte
- method: counted in the owner's data files of New Vegas and Fallout 3, read as data and never decoded for content; the numbers are in the observation
- tried: rung 1: the claims of this page that bear on it; rung 2: observation:plugin-form-id-top-byte.
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A plugin of the player's in which the ids above the master count are many (more than one in ten thousand) or in which most ids below the count name no record of the master.

