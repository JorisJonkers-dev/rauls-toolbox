---
topic: cell-world-land-oblivion
system: records
status: draft
---

# The cell, worldspace and land records as the public pages on Oblivion describe them

## Scope

The subrecords of the record types CELL, WRLD and LAND, as three public pages state them for Oblivion. Every documented claim is about the Oblivion variant; the layouts of New Vegas for these three types are not on any saved page and are open questions. Where the records sit in the file is in the group-hierarchy spec of the esm folder. The claims of [layouts](layouts.md), written from a lead, are not changed.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| UESP, Oblivion Mod:Mod File Format/CELL | https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/CELL | 2026-11-21 |
| UESP, Oblivion Mod:Mod File Format/WRLD | https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/WRLD | 2026-11-21 |
| UESP, Oblivion Mod:Mod File Format/LAND | https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/LAND | 2026-11-21 |

## Claims

**CELL**

### C1

- claim: A CELL record of Oblivion can hold these subrecords: EDID, the editor id, and FULL, the name, both zero-terminated strings; DATA, one byte of flags; XCLL, a structure of lighting values; XCMT, one byte for the music type; XOWN, XGLB and XRNK for ownership; XCCM, XCWT and XCLW for climate and water; XCLR, a list of form ids of the regions the cell lies in; XCLC, two 32-bit numbers.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/CELL
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A CELL record in the Oblivion master with a DATA subrecord longer than one byte.

### C2

- claim: The flag byte of a cell has these bits: 0x01 travel from here is not allowed, 0x02 the cell has water, 0x08 the land is hidden when the cell is an exterior and the cell is an interior of the Oblivion planes when it is an interior, 0x20 public place, 0x40 changed by hand, 0x80 the interior behaves like an exterior.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/CELL
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An interior cell of the Oblivion master with water whose flag byte has bit 0x02 clear.

### C3

- claim: XCLL is used for interior cells only, and XCLC, the grid position as X then Y, for exterior cells only. XCCM names a climate and is used when an interior cell behaves like an exterior. XCWT names the water and XCLW is the water height as a float, written only when it is not 0.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/CELL
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An exterior CELL record in the Oblivion master without XCLC, or an interior one with it.

### C4

- claim: The owner of a cell is XOWN, the form id of a non-player character or of a faction. XGLB, the form id of a global variable, goes with an owner that is a character; XRNK, a 32-bit faction rank, goes with an owner that is a faction.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/CELL
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A CELL record in the Oblivion master that has XRNK and whose XOWN names a character.

### C5

- claim: XCMT is written only when the music type of the cell is not the default; the values are 0x01 public and 0x02 dungeon.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/CELL
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A CELL record in the Oblivion master with an XCMT value above 2.

**WRLD**

### C6

- claim: A WRLD record of Oblivion can hold these subrecords: EDID and FULL as in a cell; WNAM, the form id of the parent worldspace; SNAM, a 32-bit number for the sound, written when not the default, 1 public and 2 dungeon; ICON, the file name of the map as a zero-terminated string; CNAM, the form id of the climate when one is set; NAM2, the form id of the water; DATA, one byte of flags; NAM0 and NAM9, each two 32-bit numbers, the coordinates of the lower left and of the upper right corner of the worldspace.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/WRLD
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A WRLD record in the Oblivion master whose NAM0 or NAM9 is not eight bytes.

### C7

- claim: The flag byte of a worldspace has these bits: 0x01 small world, 0x02 fast travel is not allowed, 0x04 a worldspace of the Oblivion planes, 0x10 no water in the distant view.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/WRLD
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A worldspace of the Oblivion master in which fast travel is refused in play and bit 0x02 is clear.

### C8

- claim: A worldspace that has a parent takes its climate, its water and its map data from the parent.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/WRLD
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A child worldspace in original Oblivion that shows the weather of its own CNAM and not that of its parent.

**LAND**

### C9

- claim: A LAND record holds the heights, the normals, the vertex colours and the texture layers of one exterior cell on a grid of 33 by 33 points. In large worldspaces the record is nearly always compressed; in the child worldspaces of the Oblivion master it often is not.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/LAND
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A LAND record of the Oblivion master whose height data has a number of points other than 1089.

### C10

- claim: DATA is required in a LAND record and is 4 bytes. Its first byte is a bit mask that says which of the optional subrecords may be present; the page does not know the other three bytes. All other subrecords of the record are optional: VNML, VHGT, VCLR, BTXT, ATXT, VTXT and VTEX.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/LAND
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A LAND record in the Oblivion master without a DATA subrecord.

### C11

- claim: VNML is 3267 bytes: one normal per grid point, three bytes each for X, Y and Z, 33 by 33 points.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/LAND
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A VNML subrecord in the Oblivion master with another size.

### C12

- claim: VHGT is 1096 bytes: a 32-bit float, then 1089 signed bytes, then 3 bytes of no known use that the page takes for padding and has filled with arbitrary values without effect. The float is the height of the south-west corner of the cell. One step of the float or of a byte is 8 game units, so one byte spans minus 1024 to plus 1016 units.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/LAND
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A VHGT subrecord in the Oblivion master whose size is not 1096.

### C13

- claim: The 1089 height bytes are differences, not heights, stored row by row from the south-west corner. The first value of a row changes the starting height of that row and of every row north of it; each later value of the row changes the height of its point and of every point east of it on that row. The southmost row repeats the northmost row of the cell to the south, and the westmost column repeats the eastmost column of the cell to the west.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/LAND
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two neighbouring cells of the Oblivion master whose shared edge, decoded this way, gives different heights on the two sides.

### C14

- claim: VCLR is 3267 bytes: a colour per grid point of three bytes, red, green and blue, in rows from the south-west corner; it is blended with the textures of the land. Its southmost row and westmost column repeat the edges of the cells to the south and west.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/LAND
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A VCLR subrecord in the Oblivion master with another size.

### C15

- claim: For texturing a cell is cut into four quarters, numbered 0 lower left, 1 lower right, 2 upper left, 3 upper right. BTXT, 8 bytes, gives one quarter its base texture: the form id of the texture, one byte for the quarter and three bytes the page is unsure of. A LAND record has at most four BTXT.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/LAND
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A LAND record in the Oblivion master with five BTXT subrecords, or a BTXT quarter byte above 3.

### C16

- claim: ATXT, 8 bytes, opens one further texture layer on one quarter: the form id of the texture, one byte for the quarter, one unknown byte and a 16-bit unsigned layer number from 0 to 7. The VTXT subrecord that follows belongs to it. The editor allows nine layers on a quarter, the base texture being the lowest.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/LAND
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An ATXT subrecord in the Oblivion master with a layer number above 7.

### C17

- claim: VTXT is a list of entries of 8 bytes, at most 289 of them: a 16-bit unsigned position from 0 to 288 on the 17 by 17 grid of the quarter, counted in rows from the lower left so that 17 starts the second row; two bytes of unknown use; and a 32-bit float opacity from 0.0 to 1.0.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/LAND
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A VTXT subrecord in the Oblivion master whose size is not a multiple of 8, or an entry with a position above 288.

### C18

- claim: VTEX is a list of 4-byte form ids of land texture (LTEX) records; many entries may be null.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/LAND
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A VTEX subrecord in the Oblivion master whose size is not a multiple of 4.

### C19

- claim: In the LAND records of New Vegas and Fallout 3 the form ids of the base texture, the layer textures and the texture lists are stored low byte first: 22,067 of 22,067 base textures and 68,025 of 68,025 layer textures resolve in New Vegas, and the high-byte-first reading resolves none.
- tag: observed
- source: observation:plugin-form-id-byte-order
- method: counted in the owner's data files of New Vegas and Fallout 3, read as data and never decoded for content; the numbers are in the observation
- tried: rung 1: the claims of this page that bear on it; rung 2: observation:plugin-form-id-byte-order.
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A LAND record of the player's in which a texture id resolves only when read high byte first.

## Open questions

- The land page calls the form ids in BTXT, ATXT and VTEX big-endian. Claim C1 of the layouts spec in this folder (a hypothesis from a lead) has every number of a subrecord little-endian, and the archive pages of the same site call the numbers of the PC files little-endian. Which is right is not picked here; reading one known texture id from the player's file as data settles it. Settled for New Vegas and Fallout 3 by the last claim above: low byte first.
- Which subrecords do the CELL, WRLD and LAND records of New Vegas have, and which of the above changed size or meaning? No saved page covers them.
- What are the fields of the lighting structure XCLL? The page gives the subrecord and not its content.
- What do the last three bytes of the LAND DATA subrecord and the unknown bytes of BTXT, ATXT and VTXT hold?
- Which bit of the first DATA byte stands for which optional subrecord?
- How many texture layers does the game itself accept on a quarter? The page knows the editor's limit only.
