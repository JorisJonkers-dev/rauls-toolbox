---
topic: group-hierarchy
system: esm
status: draft
---

# The order of top groups and the nesting of cell, worldspace and dialogue groups

## Scope

Which groups follow which in a plugin file and how the records of cells, worldspaces and dialogue topics hang under their parents, as two public pages state it for Oblivion. The headers themselves are in [container-oblivion-page](container-oblivion-page.md). Every documented claim is about the Oblivion variant; New Vegas has record types the pages do not know, and those are open questions.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| UESP, Oblivion Mod:Mod File Format | https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format | 2026-11-21 |
| UESP, Oblivion Mod:Mod File Format/CELL | https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/CELL | 2026-11-21 |

## Claims

**Top groups**

### C1

- claim: A top group holds the records whose type its label names. For all but three record types it holds nothing else; in the top groups of CELL, WRLD and DIAL a record may be followed by child groups that hold records of other types.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An Oblivion plugin with a child group directly after a record in a top group other than CELL, WRLD or DIAL.

### C2

- claim: The game needs some top groups to come before others: a record that refers to a record not yet loaded can crash it. The master file of Oblivion has 56 top groups in this order: GMST, GLOB, CLAS, FACT, HAIR, EYES, RACE, SOUN, SKIL, MGEF, SCPT, LTEX, ENCH, SPEL, BSGN, ACTI, APPA, ARMO, BOOK, CLOT, CONT, DOOR, INGR, LIGH, MISC, STAT, GRAS, TREE, FLOR, FURN, WEAP, AMMO, NPC_, CREA, LVLC, SLGM, KEYM, ALCH, SBSP, SGST, LVLI, WTHR, CLMT, REGN, CELL, WRLD, DIAL, QUST, IDLE, PACK, CSTY, LSCR, LVSP, ANIO, WATR, EFSH.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A listing of the top group labels of the Oblivion master file, read as data, that gives another order.

**Dialogue**

### C3

- claim: In the DIAL top group each DIAL record is followed by a group of type 7 that holds the INFO records of that topic.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An INFO record in an Oblivion plugin that sits outside a type 7 group, or a type 7 group whose label is not the form id of the DIAL record before it.

**Interior cells**

### C4

- claim: The CELL top group holds only interior cells. It is split into block groups (type 2), each split into sub-block groups (type 3), and the CELL records sit in the sub-blocks. Each CELL record is followed by its group of children (type 6), which holds up to three groups: persistent children (type 8), children visible when distant (type 10) and temporary children (type 9).
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format
- method: read; page saved 2026-11-21; also read https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/CELL (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An interior CELL record in an Oblivion plugin that lies directly in the top group, or the placed references of a cell found outside a type 6 group.

### C5

- claim: The block and the sub-block of an interior cell come from the object index of its form id, the low three bytes without the load-order byte, written as a decimal number: the last digit is the block and the digit before it is the sub-block. A cell whose object index is 250 in decimal lies in block 0, sub-block 5.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/CELL
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An interior cell in an Oblivion plugin whose block and sub-block labels are not the last and the second-last decimal digit of its object index.

### C6

- claim: The placed references of a cell are records of type REFR, ACHR and ACRE; any of the three child groups may hold them. The path grid record PGRD of a cell sits among the temporary children.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A PGRD record in an Oblivion plugin inside a persistent-children group.

### C7

- claim: Inside the children of an interior cell the persistent group has to come before the temporary group.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/CELL
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An Oblivion plugin, loaded by the game without fault, in which the temporary children of an interior cell come first and its persistent references still appear in play.

**Worldspaces and exterior cells**

### C8

- claim: In the WRLD top group each WRLD record is followed by a group of type 1. That group holds first the ROAD record, then one CELL record with its children that stands for the whole worldspace, then block groups (type 4), each holding sub-block groups (type 5) with the exterior CELL records and their children.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format
- method: read; page saved 2026-11-21; also read https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/CELL (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An exterior CELL record in an Oblivion plugin outside a type 5 group other than the one cell that directly follows ROAD.

### C9

- claim: The persistent references of all exterior cells of a worldspace are not stored with their own cells: they are stored in the persistent children of the one stand-in cell at the start of the worldspace group. The cells in the blocks hold only references visible when distant and temporary ones.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/CELL
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A persistent reference in the Oblivion master file stored under an exterior cell inside a block group.

### C10

- claim: For an exterior cell the group of children visible when distant has to come before the group of temporary children; in the other order the game does not draw the distant objects.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/CELL
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A plugin with the two groups swapped for one exterior cell whose distant objects still show from afar in the original game.

### C11

- claim: The temporary children of an exterior cell hold its LAND record and its PGRD record besides the placed references.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A LAND record in an Oblivion plugin outside a temporary-children group.

### C12

- claim: Exterior cells are sorted into blocks by their grid coordinates. A sub-block covers 8 by 8 cells and a block covers 4 by 4 sub-blocks, so a block covers 32 by 32 cells, 1024 in all.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/CELL
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two exterior cells of one Oblivion worldspace that lie more than 31 grid steps apart on one axis and sit in the same block group.

### C13

- claim: In the plugins of New Vegas and Fallout 3 the block and sub-block of an interior cell are the last decimal digit of the object index of its form id and the digit before it (516 of 516 and 637 of 637 cells), and the exterior blocks and sub-blocks hold the grid with y first, 32 by 32 cells in a block (44,042 and 50,408 groups) and 8 by 8 in a sub-block, with all counted groups agreeing.
- tag: observed
- source: observation:plugin-container-headers
- method: counted in the owner's data files of New Vegas and Fallout 3, read as data and never decoded for content; the numbers are in the observation
- tried: rung 1: the claims of this page that bear on it; rung 2: observation:plugin-container-headers.
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An interior cell in a group whose number is not its object index digit, or an exterior group whose grid is not 32 by 32 or 8 by 8.

## Open questions

- How are negative grid coordinates rounded into block and sub-block numbers? The pages give the sizes and no rounding rule.
- Where do the record types New Vegas adds (among them the navigation mesh and the further kinds of placed reference) sit in this nesting? No saved page says.
- What is the order of top groups in the New Vegas master? It can be read from the player's own file as data (rung 2).
- Which top group orders does the original game refuse or crash on? The page states the risk and names no pair.
