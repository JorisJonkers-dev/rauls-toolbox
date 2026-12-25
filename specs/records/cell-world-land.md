---
topic: cell-world-land
system: records
status: draft
---

# The ground of a cell in New Vegas: the records WRLD, CELL and LAND

## Scope

What a reader of the ground needs: where a cell lies, the heights, normals, colours and texture layers of its land,
the defaults and the parent of its worldspace, and in which group of the file a cell and its land are. Water beyond
its height, lighting, ownership, grass, navigation and collision are not here. Where only the public pages on Oblivion
say a thing, the claim says so; [the pages on Oblivion](cell-world-land-oblivion.md) are read in their own file.

## Sources

Pages read for this file. Each is cited by its live address; a saved copy, where there is one, is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| fopdoc, CELL of Fallout: New Vegas | https://tes5edit.github.io/fopdoc/FalloutNV/Records/CELL.html | read 2026-12-25 |
| fopdoc, WRLD of Fallout: New Vegas | https://tes5edit.github.io/fopdoc/FalloutNV/Records/WRLD.html | read 2026-12-25 |
| fopdoc, LAND of Fallout: New Vegas | https://tes5edit.github.io/fopdoc/FalloutNV/Records/LAND.html | read 2026-12-25 |
| GECK Wiki, GetExteriorCellState | https://geckwiki.com/index.php?title=GetExteriorCellState&oldid=41302 | 2026-11-21 |
| UESP, Oblivion Mod:Mod File Format | https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format | 2026-11-21 |
| UESP, Oblivion Mod:Mod File Format/LAND | https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/LAND | 2026-11-21 |
| UESP, Oblivion Mod:Mod File Format/CELL | https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/CELL | 2026-11-21 |

## Claims

**Where a cell lies**

### C1

- claim: A cell of the grid of a worldspace has the subrecord XCLC: its X and its Y as signed 32-bit numbers, then 32 bits of flags of which the lowest four each hide the land of one of four quarters.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/CELL.html
- method: read 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An exterior CELL record in the data files whose XCLC is shorter than 8 bytes.

### C2

- claim: A cell of the grid is a square of 4096 game units, and its number on an axis is the position on that axis divided by 4096 and rounded down.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetExteriorCellState&oldid=41302
- method: read; page last edited 2026-10-20, saved 2026-11-21; the rule is in the example of the page
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An exterior reference in the data files whose position, divided in this way, is not in the cell that holds it, for more than a few references per plugin.

### C3

- claim: X grows to the east and Y to the north.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: claim C5 of [placed-reference](placed-reference.md). Rung 2: the request placed-axes-from-map-bounds is open.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: What the request placed-axes-from-map-bounds names.

### C4

- claim: The subrecord DATA of a CELL is one byte of flags: 0x01 the cell is an interior, 0x02 it has water, 0x80 an interior behaves like an exterior.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/CELL.html
- method: read 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A cell with an XCLC subrecord and the interior bit set.

### C5

- claim: The subrecord XCLW of a CELL is the height of its water as a 32-bit float.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/CELL.html
- method: read 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An XCLW subrecord in the data files that is not 4 bytes long.

### C6

- claim: A cell with the water bit and no XCLW, or one whose XCLW is the largest 32-bit float, has its water at the default water height of its worldspace (of which one in a child worldspace, see C26).
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: the page on the cell names the field and gives no default. The record game-lod-water-height of the far view saw the largest float used so in the terrain files the game ships; no observation request states it.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Water drawn by the original in such a cell at another height.

**Where the records are**

### C7

- claim: In Oblivion, in the top group of WRLD the record of a worldspace is followed by the group of its children. An exterior cell lies in a block and a sub-block group inside it, and its LAND record lies in the group of the temporary children of the cell.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format
- method: read; page saved 2026-11-21. Only the page on Oblivion says it; claims C8 and C11 of [the group hierarchy](../esm/group-hierarchy.md), and C13 of that file counted the blocks of New Vegas
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A LAND record of New Vegas outside the temporary children of a cell.

**The land**

### C8

- claim: The subrecord VHGT of a LAND record is a 32-bit float offset, then 33 rows of 33 values of one byte, then 3 bytes of no known use.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/LAND.html
- method: read 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A VHGT subrecord in the data files that is not 1096 bytes long.

### C9

- claim: In Oblivion, the 1089 bytes of VHGT are signed. The page on New Vegas calls them unsigned, so the two pages differ.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/LAND
- method: read; page saved 2026-11-21. Only the page on Oblivion says it, so it is a statement about Oblivion until a source on New Vegas agrees
- tried: rung 1: the page on the record of New Vegas (https://tes5edit.github.io/fopdoc/FalloutNV/Records/LAND.html, read 2026-12-25) does not say it
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Heights of two neighbouring cells that meet at their shared edge only when the bytes are read as unsigned.

### C10

- claim: In Oblivion, the bytes are differences. Rows run from the south and the values of a row from the west. The first value of a row is added to the first height of the row south of it, the southmost row starting from the offset; each later value is added to the height west of it.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/LAND
- method: read; page saved 2026-11-21. Only the page on Oblivion says it, so it is a statement about Oblivion until a source on New Vegas agrees
- tried: rung 1: the page on the record of New Vegas (https://tes5edit.github.io/fopdoc/FalloutNV/Records/LAND.html, read 2026-12-25) does not say it
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Neighbouring cells whose shared edges differ under this rule and agree under another.

### C11

- claim: In Oblivion, the offset and each difference count in steps of 8 game units.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/LAND
- method: read; page saved 2026-11-21. Only the page on Oblivion says it, so it is a statement about Oblivion until a source on New Vegas agrees
- tried: rung 1: the page on the record of New Vegas (https://tes5edit.github.io/fopdoc/FalloutNV/Records/LAND.html, read 2026-12-25) does not say it
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Placed objects that rest on the ground standing, over many cells, at heights that fit another step.

### C12

- claim: In Oblivion, neighbouring cells share their edge: the southmost row of a cell repeats the northmost row of the cell south of it, and the westmost column the eastmost column of the cell west of it.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/LAND
- method: read; page saved 2026-11-21. Only the page on Oblivion says it, so it is a statement about Oblivion until a source on New Vegas agrees
- tried: rung 1: the page on the record of New Vegas (https://tes5edit.github.io/fopdoc/FalloutNV/Records/LAND.html, read 2026-12-25) does not say it
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Two neighbouring LAND records of New Vegas with different heights along the whole shared edge.

### C13

- claim: VNML holds three bytes, X, Y and Z, for each point of a grid of 33 by 33: its normal. The page calls the bytes unsigned and does not say how a byte stands for a part of a direction.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/LAND.html
- method: read 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A VNML subrecord that is not 3267 bytes long.

### C14

- claim: VCLR holds three bytes for each point of the same grid: its vertex colour.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/LAND.html
- method: read 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A VCLR subrecord that is not 3267 bytes long.

### C15

- claim: In Oblivion, the three bytes of VCLR are red, green and blue, and the colour is blended with the textures of the land.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/LAND
- method: read; page saved 2026-11-21. Only the page on Oblivion says it, so it is a statement about Oblivion until a source on New Vegas agrees
- tried: rung 1: the page on the record of New Vegas (https://tes5edit.github.io/fopdoc/FalloutNV/Records/LAND.html, read 2026-12-25) does not say it
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Land of one painted colour that is drawn with red and blue exchanged.

**The texture layers**

### C16

- claim: BTXT and ATXT are 8 bytes: the form id of a land texture (LTEX) or none, one byte for the quarter (0 bottom left, 1 bottom right, 2 top left, 3 top right; that bottom is south and left is west is the reading of C10), one unused byte and a signed 16-bit layer number. BTXT is the base texture of a quarter, ATXT a further layer on it.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/LAND.html
- method: read 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A BTXT or ATXT subrecord that is not 8 bytes long, or one that names a quarter above 3.

### C17

- claim: VTXT goes with the ATXT before it, as the two make one layer. It is a list of entries of 8 bytes: a 16-bit position, 2 unused bytes and a 32-bit float opacity.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/LAND.html
- method: read 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A VTXT subrecord whose length is not a multiple of 8, or one that follows no ATXT.

### C18

- claim: In Oblivion, a quarter has a grid of 17 by 17 points, and a position of VTXT, from 0 to 288, counts them row by row from the south-west point. Two quarters that touch share the middle row or column of the 33 by 33 grid. A point without an entry is not covered by the layer.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/LAND
- method: read; page saved 2026-11-21. Only the page on Oblivion says it, so it is a statement about Oblivion until a source on New Vegas agrees
- tried: rung 1: the page on the record of New Vegas (https://tes5edit.github.io/fopdoc/FalloutNV/Records/LAND.html, read 2026-12-25) does not say it
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A VTXT position above 288 in the data files, or layers that only meet across a quarter border with another numbering.

### C19

- claim: In Oblivion, the layer number orders the further layers of a quarter from 0 upwards, above the base texture, and an opacity runs from 0.0 to 1.0.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/LAND
- method: read; page saved 2026-11-21. Only the page on Oblivion says it, so it is a statement about Oblivion until a source on New Vegas agrees
- tried: rung 1: the page on the record of New Vegas (https://tes5edit.github.io/fopdoc/FalloutNV/Records/LAND.html, read 2026-12-25) does not say it
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An opacity outside that range in the data files, or two layers of one quarter drawn in the other order.

### C20

- claim: The form ids in BTXT and ATXT are stored low byte first and are read through the master list of the plugin like every form id.
- tag: observed
- source: observation:plugin-form-id-byte-order
- method: counted in the owner's data files of New Vegas and Fallout 3, read as data and never decoded for content; the numbers are in the observation
- tried: rung 2: observation:plugin-form-id-byte-order
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A LAND record of the player's in which a texture id resolves only when read high byte first.

### C21

- claim: A quarter without a BTXT, or with one that names no texture, is drawn with the default land texture that the ini file of the game names.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: the pages on the record say only that the form id may be none. The record game-default-land-texture of the far view compared one picture by eye; the request land-quadrant-without-texture asks.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: What the request land-quadrant-without-texture names.

**The worldspace**

### C22

- claim: WNAM of a WRLD record is the form id of its parent worldspace.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/WRLD.html
- method: read 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A WNAM that resolves to a record that is no WRLD.

### C23

- claim: PNAM of a WRLD record is 16 bits that say what it takes from its parent: 0x01 land data, 0x02 data of the far view, 0x04 map data, 0x08 water data, 0x10 climate data, 0x20 image space data.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/WRLD.html
- method: read 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A PNAM subrecord that is not 2 bytes long.

### C24

- claim: DNAM of a WRLD record is two 32-bit floats: the default height of its land, then the default height of its water.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/WRLD.html
- method: read 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A DNAM subrecord that is not 8 bytes long.

### C25

- claim: NAM0 and NAM9 of a WRLD record are the lower and the upper corner of the objects of the worldspace, each X and Y as 32-bit floats. The page shows them divided by 4096, that is in cells.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/WRLD.html
- method: read 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A NAM0 or NAM9 subrecord that is not 8 bytes long.

### C26

- claim: A worldspace whose PNAM has the land data bit takes the default heights of its parent, and not the LAND records of its parent's cells.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: the page names the bit and does not say what it covers. The request wrld-parent-land-data asks.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: What the request wrld-parent-land-data names.

**What is taken over from Oblivion**

### C27

- claim: New Vegas follows what C7, C9 to C12, C15, C18 and C19 say of Oblivion.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: the pages on the records of New Vegas say none of it. Claim C13 of the group hierarchy counted the blocks of New Vegas, which bears on C7, and the requests land-neighbour-edges and land-normal-encoding ask about the heights.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: What the falsifiers of those claims name, seen in the data of New Vegas.

## Open questions

- How does a byte of VNML stand for a part of a normal: as a signed number, or as an unsigned one with the middle of
  its range meaning zero? Request [land-normal-encoding](../observations/land-normal-encoding.md).
- Do the heights, the sign of their bytes and the direction of the grid of New Vegas follow C9 to C12? Request
  [land-neighbour-edges](../observations/land-neighbour-edges.md).
- Which way do X and Y grow? Request
  [placed-axes-from-map-bounds](../observations/placed-axes-from-map-bounds.md).
- What does a child worldspace take from its parent with the land data bit? Request
  [wrld-parent-land-data](../observations/wrld-parent-land-data.md).
- Which quarter does each of the four hide bits of XCLC hide? Request
  [land-hidden-quadrants](../observations/land-hidden-quadrants.md).
- With which texture is a quarter drawn that names none? Request
  [land-quadrant-without-texture](../observations/land-quadrant-without-texture.md).
