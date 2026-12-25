# nvdata-tree

The description of a tree of the original games: how it grows, what it is covered with and how it is lit.

Part of the `nvdata` family (file formats). GPL-3.0-only. A `.spt` file holds no mesh. It has the settings of the program that the trees were made with, and a tree is grown from them when it is needed. The notes that the list of sections comes from, claim by claim, are in [the spec](../../specs/trees/tree-files.md). **No file of a game has been read with it yet.** The request [tree-file-layout](../../specs/observations/tree-file-layout.md) does that on a machine that has the games.

## What it reads

| Module | Gives |
| --- | --- |
| `section` | The file as it is stored: numbered sections, one in the other. `write` gives the same bytes again |
| `tree` | `Tree`: the settings as plain values with names. The type definitions are the table of what is known, each field with the number of its section |
| `curve` | `Curve`: how something changes along a branch, as the two ends of its values, a variance and the points |

A section has no length, so one that nobody described ends the reading of the file. A described section without a known meaning does not: `Tree::left_out` names it with its place. Every file has some of these. When a section says a second time what can be said only once, the first one counts and the second is there too.

## What it promises

- Bytes in, plain values out. It opens no file and depends on no other crate of this repository.
- Every length is compared with the bytes that are left before memory is taken for it. A file may have 262,144 sections, 8 blocks deep.
- A damaged file is refused with a `TreeError` that says what is wrong, in which section and at which byte. An end without its block, a count that does not agree and a number that is none are damage, and so is a file without a section that all example files have.
- What `section::read` refuses, `section::write` refuses too, with the same error.
- Numbers of vertices and of meshes are given out only by `LeafMesh::triangles` and `LeafMeshes::of`, which say when there is no such thing. The numbers of levels are as the file has them.
- What a value means is in the words of the program that made the file. How exactly a tree grows from it is not known.

## Role

`domain`, and `parser = true`. The fuzz target `tree_file` is in [`fuzz/`](fuzz/README.md).
