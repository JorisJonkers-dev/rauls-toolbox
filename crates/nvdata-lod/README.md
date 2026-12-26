# nvdata-lod

The files of the far land of a worldspace, as New Vegas and Fallout 3 have them: their names, the settings, the blocks of land and of far things, and the lists of far trees. `lodwright` writes them and the engine reads them, and both take the names and the layouts from here.

A caller hands over names and bytes, and gets plain values.

| Module | Does |
| --- | --- |
| `names` | The path of each file for a worldspace and a block, and with `parse` the way back: which file a path means. The names that stand inside a block are here too. |
| `files` | `FarFiles`: which files each worldspace has, from the paths of all files of a game. `WorldFiles::corner` says at which cell the grid of the blocks begins, and `take_strays` takes out what lies on another grid. `BlockId` knows the four finer blocks of its square and the block around a cell. |
| `settings` | `LodSettings`: the settings of a worldspace (`.dlodsettings`), read and written. |
| `block` | `FarBlock`: what a block has, by part: land, water, things or points of light, with its size and its pictures. `nvdata-nif` reads the model and writes it. |
| `trees` | The list of far trees of a block (`.dtl`) and the list of their kinds (`treetypes.lst`), read and written. |
| `kinds` | `TreeKinds`: the far trees of a block with the size and the piece of the picture that their kind has. |

## Role

`domain`. It computes over names and bytes: no file, process, environment or clock access.

## What is refused

- A settings file of another size than 24 bytes, and a list of trees that ends too soon or too late.
- A block whose model `nvdata-nif` refuses, a block of land without land, and one whose land is not where its name says. The land may reach 128 units over its square. That number is a choice of this reader.
- A block on another grid than the others of its worldspace, or at a cell that the settings could not name in 16 bits. It would show something twice. The grid that counts is the one whose blocks cover the most cells, all levels together, and of two that are equal that of the settings. That is a choice of this reader.
- A tree whose kind the list lacks, or with a number that is none. The others of its block are there.

A refused file costs what is in it and nothing else. The caller names it.

## What it takes from the claims

The rows are those of [the provenance records](../../notices/lodwright-rs/README.md), and [the specs of lodwright](../../docs/components/lodwright/spec/README.md) say the same in words. They were measured on files of New Vegas, and the names on those of both games.

| Row | Tag | What the code does with it |
| --- | --- | --- |
| `game-lod-terrain-layout`, `game-lod-object-layout` | `[observed]` | The names of the blocks and their pictures. |
| `game-lod-block-grid` | `[observed]` | All blocks of a worldspace begin at one cell, which need not be a multiple of anything. |
| `game-dlodsettings-layout` | `[observed]` | The fields of the settings. The last one has no known meaning and is kept. |
| `game-lod-terrain-block-nif`, `game-lod-object-block-nif` | `[observed]` | A block has its place in its file, the land fills its square, and far things stand over the edge of theirs. |
| `game-lod-water-shape`, `game-lod-water-placeholder` | `[observed]` | A part of a block of land without a picture is water, or an empty shape before it. |
| `xedit-tree-lod-files`, `game-tree-lod-dtl`, `game-tree-lod-lst` | `[documented]`, `[observed]` | The lists of trees and of their kinds. |

That the settings of Fallout 3 have the same layout is a `[hypothesis]`: the measured files are of New Vegas. Nothing depends on it, because the blocks say themselves where the grid begins. The meaning of the segments of a block is not known (section 4 of the spec on objects), so they are not here.

## Tests

`cargo nextest run -p nvdata-lod`. The fuzz target is `far_land` in [`fuzz/nvdata/`](../../fuzz/nvdata/). `crates/lodwright-gen/tests/far_land_is_read.rs` reads everything that `lodwright` writes for a made-up world.

## Where it came from

`names`, `settings` and `trees` are moved from `lodwright-core` (ledger `ports/ledger/lodwright-rs/lodwright-lod.toml`), which has them under their old names. `src/trees.rs` is MPL-2.0 (text in `LICENSE-MPL-2.0`), because its layouts are translated from xEdit. Everything else is GPL-3.0-only.
