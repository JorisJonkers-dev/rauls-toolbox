# nvdata-face

The files that make the faces of the original games: the mesh of a head with its expressions, the shapes it can take, the colours of its skin, and what a control such as age stands for.

Part of the `nvdata` family (file formats). GPL-3.0-only. The maker of the formats describes them on public pages; what was taken from there, claim by claim, is in [the spec](../../specs/faces/face-files.md). **No file of a game has been read with it yet.** The request [face-file-layouts](../../specs/observations/face-file-layouts.md) does that on a machine that has the games.

## What it reads

| Module | File | Gives |
| --- | --- | --- |
| `tri` | `.tri` | `FaceMesh`: vertices, triangles and quads, the points of the picture, named vertices and places, and the expressions. `Expression` says how far every vertex moves, `Target` says where some of them go. The shapes of a mouth that speaks are among them, by name |
| `egm` | `.egm` | `Shapes`: how far each vertex moves in each mode of the shape |
| `egt` | `.egt` | `Colours`: how much red, green and blue each pixel changes in each mode of the colour |
| `ctl` | `.ctl` | `Controls`: the named controls, age and sex, the ways between groups of people, and which faces are usual |

Every type has `read` and `write`. `write` is for tests and made-up worlds. `Moves::of` and `Shade::of` give the move of one vertex and the change of one pixel, and `FaceMesh::place_of` the place of a vertex with a name. Putting a face together, lighting it and moving it is the business of whoever draws it.

## What it promises

- Bytes in, plain values out. It opens no file and depends on no other crate of this repository.
- Every count is compared with the bytes that are left before memory is taken for it. The limits are in `lib.rs`: 1,048,576 vertices, 1,024 modes, 8,192 rows or columns of a picture, 65,536 things with a name.
- A damaged file is refused with a `FaceError` that says what is wrong and at which byte. A vertex or a point that is not there, a number that is none and counts that do not agree are damage.
- Bytes behind the last described one are no damage. They are counted in `trailing`, and a value with some cannot be written.
- Nothing in a `.ctl` file says which of its two layouts it has. The reader guesses it by the bytes that are left, and `Controls::layout` says what it took. After a wrong guess `trailing` is not 0, but for an older file with exactly as many bytes behind its end as the newer part has.
- What a reader refuses, its writer refuses too, with the same error. A file that was written reads back as the same value.
- A value that was read has only finite numbers, and every number of a vertex in it is one that is there. What the number of a vertex with a name counts is not described, so a file with a strange one is not refused, and only `FaceMesh::place_of` gives it out, when there is such a vertex.

## Role

`domain`, and `parser = true`. The fuzz target `face_files` is in [`fuzz/`](fuzz/README.md).
