# Faces, lips and trees: what public pages say of their files

Date: 2026-12-26. Status: research note for Task #538. It says which public page describes each kind of file, under
which terms, and what no page says. The facts themselves are in the specs, one claim at a time.

No code of another project was opened for it, and no file of a game. Where a page belongs to a project with code, only the
page was read.

## In short

| Kind | Files | Described | Reader | Asked of the player's files |
| --- | --- | --- | --- | --- |
| Faces | `.tri`, `.egm`, `.egt`, `.ctl` | Yes, byte for byte, by their maker | [`nvdata-face`](../../crates/nvdata-face/) | [face-file-layouts](../../specs/observations/face-file-layouts.md) |
| Lips | `.lip` | No | None | [lip-length-and-duration](../../specs/observations/lip-length-and-duration.md), [lip-record-size](../../specs/observations/lip-record-size.md) |
| Trees | `.spt` | The sections and what most are called. Not how a tree grows from them | [`nvdata-tree`](../../crates/nvdata-tree/) | [tree-file-layout](../../specs/observations/tree-file-layout.md) |

Two tests do the asking: `cargo xtask game-data -- -E 'test(observed_faces) or test(observed_lips)'`. They print counts, no
name of a file and none of its bytes.

## Faces

Specs: [faces/face-files](../../specs/faces/face-files.md).

| Page | Says | Terms |
| --- | --- | --- |
| [FaceGen SDK Manual, File Formats](https://facegen.com/dl/sdk/doc/manual/fileformats.html) | Every field of the four kinds, and of two more | © 2024 Singular Inversions, all rights reserved. Facts only |
| [Overview](https://facegen.com/dl/sdk/doc/manual/overview.html), [In Depth](https://facegen.com/dl/sdk/doc/manual/indepth.html) and [Requirements](https://facegen.com/dl/sdk/doc/manual/requirements.html) of the same manual | How a face is put together from its numbers, how expressions are added, and how age and sex are read and changed | The same |
| [PyFFI, `.egm`](https://pyffi.sourceforge.net/pyffi.formats.egm.html) and [`.tri`](https://pyffi.sourceforge.net/pyffi.formats.tri.html) | The numbers of one mouth of Oblivion, with the names of its expressions | © 2007 to 2011, Amorilia. Facts only |
| [fopdoc, NPC_](https://tes5edit.github.io/fopdoc/FalloutNV/Records/NPC_.html) and [RACE](https://tes5edit.github.io/fopdoc/FalloutNV/Records/RACE.html) | Where the 50, 30 and 50 numbers of a person and a race are. `nvdata-records` reads them | Facts only |

What they do not say:

- That Fallout 3 and New Vegas follow the pages to the byte. The request asks that.
- What the whole number and the three others of a named place on the surface mean. The reader passes them on.
- How the game adds the numbers of a race to those of a person, which picture the colours go on, and how fast an
  expression comes and goes. That matters when faces are drawn, which is another Task.

The page describes two more kinds: `.fg`, one face to be handed from program to program, and `.fim`, which lays small
detail on a picture. Nothing public says that the games have them, so there is no reader.

## Lips

Specs: [lips/lip-files](../../specs/lips/lip-files.md), with guesses only.

Searched on 2026-12-26 for the format of `.lip` files of Oblivion, Fallout 3, New Vegas and Skyrim, for the editor's step that
makes them, for programs that read or make them, and in the lists of file formats of modding sites. What was found:

| Page | Says |
| --- | --- |
| [FaceFXWrapper](https://github.com/Nukem9/FaceFXWrapper) | How to call a program that makes the files out of a voice and its text. It needs a data file of the editor. The page says nothing of the bytes. Some of its parts come from the editor, so its code is not to be opened |
| Pages on Fallout 2, Arma and Knights of the Old Republic | Formats of other games with the same ending |
| A thread on a modding forum, seen as a search result only | That nobody has described the format |

So there is no reader and no crate. Until the two requests are answered, a mouth can move with the loudness of the voice:
the shapes of the mouth are known from the faces, and only the times are missing. If the measurement finds records of a
fixed size, their meaning can be asked next, for example which value is large while a voice says one long vowel.

## Trees

Specs: [trees/tree-files](../../specs/trees/tree-files.md).

| Page | Says | Terms |
| --- | --- | --- |
| [spttools](https://github.com/anahuj/spttools/tree/fab346b4382f3f3c538939fd97fff4ef729c4824): the notes FORMAT, NOTES, README and speedtreecadnotesv4 | All sections with their numbers, what each holds, in which order they stand, how often they occur, and which setting of the program each one is. Found by changing one setting at a time | © 2006 to 2008 Juhana Sadeharju, GPL. The code beside the notes was not opened |
| [A guide to testing trees](https://ftp.funet.fi/pub/graphics/projects/tes/juhana/speedtreetesttreeguide) by the same author | That the file holds settings, and that the mesh is made when the game runs | Facts only |
| [filext, SPT](https://filext.com/de/dateiendung/SPT) | Words that are typical for the files, and sizes from 5 to 14 kB | Facts only |
| [fopdoc, TREE](https://tes5edit.github.io/fopdoc/FalloutNV/Records/TREE.html) | The record that names the file of a tree, its leaves and its numbers for chance. `nvdata-records` reads it | Facts only |

What they do not say:

- How wide the numbers are and in which order their bytes stand. A file reads to its end only when the reader is right.
- What a curve looks like in the file. The reader takes both forms that the pages allow.
- What about twenty of the sections mean. The reader names each one that it finds.
- How a tree grows out of the settings. A tree that is only near the real one can be grown from what is known; the same
  tree cannot. The picture of the whole tree for the distance is a file of its own and needs none of this.

## Not read

These pages refuse automated requests, and were left alone: the wikis of the Construction Set and of the Creation Kits,
Nexus Mods, and the page Engine Integration of the FaceGen manual. A search result says that the first lists the names of
the expressions. If the owner looks something up there, the specs have a place for it.
