---
topic: tree-files
system: tree
status: draft
---

# The description of a tree

## Scope

What public pages say about the file of a tree (`.spt`): how it is stored, and what its parts are called in the program that made them. `nvdata-tree` reads it. Which file and which leaves a tree of the game has is in its record TREE, which [`nvdata-records`](../../crates/nvdata-records/) reads.

Left out is how a tree grows from the description. No public page says it well enough to get the same tree (C9, C10). The list of the trees seen from far away is read by `lodwright-core`, and the pictures are DDS files.

## Sources

Nothing is quoted from them. The first three pages are the notes of somebody who changed one setting at a time in the program and compared the files. They stand beside two small programs, whose code was not opened. All are under the GPL.

| Page | Address | Read |
| --- | --- | --- |
| spttools, FORMAT: the numbers of the sections, their values and their order | https://github.com/anahuj/spttools/blob/fab346b4382f3f3c538939fd97fff4ef729c4824/FORMAT | 2026-12-26 |
| spttools, NOTES: how often each section occurs in the example files | https://github.com/anahuj/spttools/blob/fab346b4382f3f3c538939fd97fff4ef729c4824/NOTES | 2026-12-26 |
| spttools, README: the points of a curve | https://github.com/anahuj/spttools/blob/fab346b4382f3f3c538939fd97fff4ef729c4824/README | 2026-12-26 |
| filext, the words that are typical for files with this ending, and their sizes | https://filext.com/de/dateiendung/SPT | 2026-12-26 |
| fopdoc, the record TREE | https://tes5edit.github.io/fopdoc/FalloutNV/Records/TREE.html | 2026-12-26 |

## Claims

### C1

- claim: A file starts with section 1000, whose text is __IdvSpt_02_. A text has its length in front of it.
- tag: documented
- source: https://github.com/anahuj/spttools/blob/fab346b4382f3f3c538939fd97fff4ef729c4824/FORMAT
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: high
- falsified-by: A tree of the game that starts otherwise ([tree-file-layout](../observations/tree-file-layout.md)).

### C2

- claim: A file is a row of sections, each a number and then a value. Nothing says how long a value is: it follows from the number. So a file can only be read up to the first section that nobody described.
- tag: documented
- source: https://github.com/anahuj/spttools/blob/fab346b4382f3f3c538939fd97fff4ef729c4824/FORMAT
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A length between a number and its value.

### C3

- claim: What each number holds is the list of the page: nothing, one byte, a whole number, one or more numbers with a fraction, a text, or a count with that many times eight numbers with a fraction. The table `KINDS` of `crates/nvdata-tree/src/section.rs` has the same list.
- tag: documented
- source: https://github.com/anahuj/spttools/blob/fab346b4382f3f3c538939fd97fff4ef729c4824/FORMAT
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file of the game in which the section after one of them has no number that is known ([tree-file-layout](../observations/tree-file-layout.md)).

### C4

- claim: Some sections start a block, and another section ends it: as a rule the number after it. The others are 71000 with 71015, 71002 with 71014, 71005 with 71011, and 72000 with 72004. 40007 ends 40006 and starts a block that 40008 ends.
- tag: documented
- source: https://github.com/anahuj/spttools/blob/fab346b4382f3f3c538939fd97fff4ef729c4824/FORMAT
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file of the game with a block that stays open ([tree-file-layout](../observations/tree-file-layout.md)).

### C5

- claim: Not every file has everything. In the example files, the sections up to 15003 always occur except 2004, 12000 and 14000, and those from 16000 on may be missing. The number of the levels is in 1014 and is from 3 to 5, that of the leaves in 1006, that of the fronds in 13008.
- tag: documented
- source: https://github.com/anahuj/spttools/blob/fab346b4382f3f3c538939fd97fff4ef729c4824/NOTES
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file of the game that lacks one of the sections that are always there ([tree-file-layout](../observations/tree-file-layout.md)).

### C6

- claim: Most curves are texts: the word BezierSpline, two values, a variance, and in braces the points. Each point has five numbers: x and y, the direction of the curve there as a vector of length 1, and how far it pulls. The first point has x 0 and the last x 1.
- tag: documented
- source: https://github.com/anahuj/spttools/blob/fab346b4382f3f3c538939fd97fff4ef729c4824/README
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A text of one of these sections with another word at its start.

### C7

- claim: The number of the points stands in front of them, inside of the braces.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A curve without it ([tree-file-layout](../observations/tree-file-layout.md)). The reader takes both.

### C8

- claim: The numbers of sections, the whole numbers and the lengths have 32 bits, those with a fraction are of 32 bits too, and all are little endian.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A file of the game that does not start with the bytes e8 03 00 00 0c 00 00 00 ([tree-file-layout](../observations/tree-file-layout.md)).

### C9

- claim: A section means what its setting is called in the program: lengths and radii of each level, how it is drawn down, how many branches grow on it and where, how its picture goes round it, what shines how, and so on. Where the program shows per cent, the file has a share, 1 for 100.
- tag: documented
- source: https://github.com/anahuj/spttools/blob/fab346b4382f3f3c538939fd97fff4ef729c4824/FORMAT
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A tree on which the setting changes something else.

### C10

- claim: Everything that has a place by chance follows from the numbers for chance in the file and those in the record of the tree, so the same tree is the same in every game.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Two trees of one record and one number that differ in the running game.

### C11

- claim: The games have files of version 4.2 of the program or older, so no section but those of the list.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A section in a file of the game that the reader does not know ([tree-file-layout](../observations/tree-file-layout.md)).

### C12

- claim: The numbers of vertices in 71013 and that of a mesh in 72003 count from 0. The page says what they name and not where the counting starts.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A mesh of a leaf in a file of the game with a corner that is not there when counted from 0 ([tree-file-layout](../observations/tree-file-layout.md)). The reader does not refuse it: it says that there are no triangles.
