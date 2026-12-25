---
topic: face-files
system: face
status: draft
---

# The files of a face

## Scope

What the maker of the software behind the faces says about four kinds of file, and what is known of how Fallout 3 and New Vegas use them: the mesh of a head with its expressions (`.tri`), the shapes that it can take (`.egm`), the colours that its skin can take (`.egt`), and which mix of them a control such as age stands for (`.ctl`). `nvdata-face` reads them.

Left out are the two other kinds of file on the same page, the exchange of one face (`.fg`) and the map for small detail (`.fim`), because no public page says that the games have them. Also left out is what the game does with a face: how it lights skin, which picture it takes, and how fast an expression comes and goes. The meshes that are drawn and the pictures under the colours are NIF and DDS files, which other crates read.

## Sources

Nothing is quoted from them. The first three pages are the property of their maker, all rights reserved: names of files, orders, sizes and formulas are facts, and only those were taken.

| Page | Address | Read |
| --- | --- | --- |
| Singular Inversions, FaceGen SDK Manual, File Formats | https://facegen.com/dl/sdk/doc/manual/fileformats.html | 2026-12-26 |
| The same, Overview | https://facegen.com/dl/sdk/doc/manual/overview.html | 2026-12-26 |
| The same, In Depth | https://facegen.com/dl/sdk/doc/manual/indepth.html | 2026-12-26 |
| PyFFI 2.1.10, the page of the module for `.egm`, which shows the numbers of one file | https://pyffi.sourceforge.net/pyffi.formats.egm.html | 2026-12-26 |
| PyFFI 2.1.10, the page of the module for `.tri`, which shows the numbers of one file | https://pyffi.sourceforge.net/pyffi.formats.tri.html | 2026-12-26 |
| fopdoc, the records NPC_ and RACE | https://tes5edit.github.io/fopdoc/FalloutNV/Records/NPC_.html and https://tes5edit.github.io/fopdoc/FalloutNV/Records/RACE.html | 2026-12-26 |

The page on Engine Integration of the first manual refuses automated requests and was not read. So do the wikis of the Creation Kit; a search result says that they list the names of the expressions.

## Claims

### C1

- claim: All numbers in these files are little endian.
- tag: documented
- source: https://facegen.com/dl/sdk/doc/manual/fileformats.html
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: high
- falsified-by: A file of the game that reads only the other way round.

### C2

- claim: The game has 50 symmetric and 30 asymmetric modes of the shape, and 50 symmetric modes of the colour. A person has as many numbers: three lists of 50, 30 and 50, in the subrecords FGGS, FGGA and FGTS.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/NPC_.html
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file of the game with another number of modes ([face-file-layouts](../observations/face-file-layouts.md)).

### C3

- claim: An `.egm` file starts with the letters FREGM002, then whole numbers of 32 bits: the vertices, the symmetric modes, the asymmetric modes and the number of the basis, and 40 bytes without a meaning. The modes follow, the symmetric ones first. Each has a scale, a number of 32 bits with a fraction, and for each vertex three signed whole numbers of 16 bits, for x, y and z. The vertices are those of the `.tri` file with those that its expressions go to behind them.
- tag: documented
- source: https://facegen.com/dl/sdk/doc/manual/fileformats.html
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: high
- falsified-by: A file of the game that these fields do not use up exactly.

### C4

- claim: A vertex of a face stands at its place in the plain face, plus for each mode the number of the face for that mode times the scale times the three whole numbers of the vertex. A mode is as large as one standard deviation, and the modes are in order of their size, so those at the end may be left out.
- tag: documented
- source: https://facegen.com/dl/sdk/doc/manual/indepth.html
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A face put together this way that differs in form from the mesh that the game ships for the same person.

### C5

- claim: An `.egt` file starts with the letters FREGT003, then whole numbers of 32 bits: the rows and the columns of the picture, the symmetric modes, the asymmetric modes and the number of the basis, and 36 bytes without a meaning. Each mode has a scale and three pictures, for red, green and blue, one signed byte for each pixel, from left to right and from the top row down.
- tag: documented
- source: https://facegen.com/dl/sdk/doc/manual/fileformats.html
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: high
- falsified-by: A file of the game that these fields do not use up exactly.

### C6

- claim: A pixel of the skin is that of the plain picture, plus for each mode the number of the face for that mode times the scale times the signed byte.
- tag: documented
- source: https://facegen.com/dl/sdk/doc/manual/indepth.html
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Skin put together this way that differs from the picture that the game ships for the same person.

### C7

- claim: A `.tri` file starts with the letters FRTRI003, then ten whole numbers of 32 bits: vertices, triangles, quads, named vertices, named places on the surface, points of the picture, a word whose two lowest bits are switches, expressions that move every vertex, expressions with a target, and the vertices of all targets together; then 16 bytes without a meaning. It goes on with the vertices and those of the targets, the corners of the triangles and the quads, the named vertices, the named places (a whole number, three numbers with a fraction and a name), and the points of the picture if the first switch is on. If their number is 0 there is one for each vertex; if not, the points are followed by three of them for each triangle and four for each quad. The second switch says that the names of places have letters of 16 bits. What the number of a named vertex counts is not said; the reader looks for it among the vertices of the mesh, from 0, and says when there is none.
- tag: documented
- source: https://facegen.com/dl/sdk/doc/manual/fileformats.html
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: high
- falsified-by: A file of the game that these fields do not use up exactly.

### C8

- claim: An expression that moves every vertex has a name, a scale and three signed whole numbers of 16 bits for each vertex. It adds as much of them as it is strong. An expression with a target has a name and the numbers of some vertices. The places where they go are taken in order from those behind the vertices, and the modes of the shape move them too, so that the target fits every face. A vertex goes as much of the way as the expression is strong. Targets come before the other expressions.
- tag: documented
- source: https://facegen.com/dl/sdk/doc/manual/indepth.html
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A face of the game whose mouth or eyelids leave their place with the shape of another face.

### C9

- claim: The shapes of a mouth that speaks are expressions like the others. In the one file that a public page shows, 18 expressions have the names Fear, Surprise, Aah, BigAah, BMP, ChJSh, DST, Eee, Eh, FV, I, K, N, Oh, OohQ, R, Th and W; the first two belong to a feeling.
- tag: documented
- source: https://pyffi.sourceforge.net/pyffi.formats.tri.html
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A head of the game without expressions of these names ([face-file-layouts](../observations/face-file-layouts.md)).

### C10

- claim: A name has its length in front, as 32 bits. The names of expressions end with a zero, which is part of the length. The reader takes zeros away from the end of every name.
- tag: documented
- source: https://facegen.com/dl/sdk/doc/manual/fileformats.html
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file in which the length leaves the zero out.

### C11

- claim: A `.ctl` file starts with the letters FRCTL001 and says for which bases of shape and colour it is made. It has the numbers of the four kinds of modes, four lists of named controls, two for age and sex for each of five groups of people, 20 ways between the groups, and for each group its average face with how others differ from it. Newer files add the last for men and for women. The page does not say how to tell a newer file from an older one.
- tag: documented
- source: https://facegen.com/dl/sdk/doc/manual/fileformats.html
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file of the game that these fields do not use up exactly.

### C12

- claim: The file is named `si.ctl`, and it fits only shapes and colours with the same numbers of the basis.
- tag: documented
- source: https://facegen.com/dl/sdk/doc/manual/indepth.html
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file of the game with another basis than its heads ([face-file-layouts](../observations/face-file-layouts.md)).

### C13

- claim: A named control is a direction of length 1 in the numbers of a face. Its value is the sum of the products of both. To give it another value, add the direction times the difference. The page prints a plus where the difference stands; the lines below it only hold for a minus.
- tag: documented
- source: https://facegen.com/dl/sdk/doc/manual/indepth.html
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A control whose value is not the one asked for after this.

### C14

- claim: Age and sex are read in the same way, plus an offset, apart for shape and colour. Age is in years; a man is -1 and a woman 1. To change one, add its direction times the difference divided by the square of its length.
- tag: documented
- source: https://facegen.com/dl/sdk/doc/manual/indepth.html
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file of the game whose average man has a number near 1.

### C15

- claim: The heads, hair, beards and eyes of the game move with the same numbers of a face, each with an `.egm` file of its own beside its mesh and with the same name. Fallout 3 and New Vegas read these four kinds as their maker describes them.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A mesh of a head without an `.egm` beside it, or a file that the reader refuses ([face-file-layouts](../observations/face-file-layouts.md)).

### C16

- claim: The numbers of a race are added to those of a person before the face is put together.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A person with all numbers 0 whose face is not that of the race.

### C17

- claim: A `.ctl` file is a newer one when, behind the last part of an older one, exactly as many bytes are left as the newer part has. In all other cases it is an older one, and what is left has no meaning.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A file of the game that is read as a newer one and has averages that no face can have, or one that is read as an older one with bytes behind its end ([face-file-layouts](../observations/face-file-layouts.md)).
