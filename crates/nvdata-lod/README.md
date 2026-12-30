# nvdata-lod

The files of the far land of a worldspace, as New Vegas and Fallout 3 have them: their names, the settings, the blocks of land and of far things, and the lists of far trees. `lodwright` writes them and the engine reads them, and both take the names and the layouts from here.

A caller hands over names and bytes, and gets plain values.

| Module | Does |
| --- | --- |
| `names` | The path of each file for a worldspace and a block, and with `parse` the way back: which file a path means. The names that stand inside a block are here too. |
| `files` | `FarFiles`: which files each worldspace has, from the paths of all files of a game. `WorldFiles::corner` says at which cell the grid of the blocks begins, and `take_strays` takes out what lies on another grid. The lists of trees have a grid of their own, and things can have one. `BlockId` knows the four finer blocks of its square and the block around a cell. |
| `settings` | `LodSettings`: the settings of a worldspace (`.dlodsettings`), read and written. |
| `block` | `FarBlock`: what a block has, by part: land, water, things or points of light, with its size and its pictures. `nvdata-nif` reads the model and writes it. |
| `trees` | The list of far trees of a block (`.dtl`) and the list of their kinds (`treetypes.lst`), read and written. `TreeList` also keeps the bytes that nobody knows, so it writes the same file again. |
| `kinds` | `TreeKinds`: the far trees of a block with the size and the piece of the picture that their kind has. |

## Role

`domain`. It computes over names and bytes: no file, process, environment or clock access.

## What is refused

- A settings file of another size than 24 bytes, and a list of trees that ends too soon, or has a rest that is not a multiple of 8 bytes.
- A block whose model `nvdata-nif` refuses, a block of land without land, and one whose land is not where its name says. The land may reach 128 units over its square. That number is a choice of this reader.
- A block on another grid than the others of its worldspace, or at a cell that the settings could not name in 16 bits. It would show something twice. The grid that counts is the one whose blocks cover the most cells, all levels together, and of two that are equal that of the settings. Lists of trees are held against the grid that most of them are on, and things of which none is on the grid of the land against the one that most of them are on. That is a choice of this reader.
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

### Lists with a rest

`[observed]`, counted over the archives of both games on 2026-12-27:

- New Vegas has no `.dtl` file. Fallout 3 has 108 with 32,275 trees, and 38 of them have more bytes than their count of groups covers: 32 to 6,640 bytes, 62,856 together. How many it is does not follow from the number of the groups or of the trees.
- The rest is the end of an older and longer list over which the shorter one was written: 98.6 percent of it are 1,915 whole trees and 84 heads of groups. 1,598 of those trees are in the list itself, at the same place.
- Every rest is a multiple of 8 bytes long, so that is what the reader asks for. It is never shown: it would put trees twice, and others that the makers took away.
- The last eight bytes of a tree are its group again and a word without a known meaning. `lodwright` writes zeros there, as xEdit does.

### Grids

`[observed]`, from the names of the blocks and the places of the trees in both games, 2026-12-27:

- In four worldspaces of Fallout 3 all lists of trees lie on another grid than the land and the things. Their 641 trees stand in the squares that the names of the lists say, and in no other list. In a fifth one the lists were many enough to outvote four blocks of things. So trees have a grid of their own.
- Two worldspaces have real leftovers: in one 7 of 14 blocks of things lie one cell beside the others, and one without settings has 40 blocks on five grids. They stay out, with one line for each worldspace.

`[observed]`, from the archives of Tale of Two Wastelands 3.4 over New Vegas, the names of the blocks and the places of their corners, 2026-12-27:

- It has no list of far trees.
- In seven worldspaces far things are there twice, on two grids: of the corners in the 229 blocks that are left out, 96 to 100 of 100 have one that stays within two steps of 32 units. In four of the seven there are more blocks on the other grid than on that of the land, so their number says nothing. The grid of the land counts as soon as one block is on it.
- In two worldspaces no block of things is on the grid of the land, 58 blocks in all, and each is there once. They stand in the right place: in the larger one, `000C617E` of `Fallout3.esm`, the far things fill the box of 211 of the 223 near things that were compared, and only of 74 to 88 when they are moved by one cell. In the large worldspace of Fallout 3, where the land and the things have one grid, it is 593 of 703. So things of which none is on the grid of the land keep their own.

That the settings of Fallout 3 have the same layout is a `[hypothesis]`: the measured files are of New Vegas. Nothing depends on it, because the blocks say themselves where the grid begins. The meaning of the segments of a block is not known (section 4 of the spec on objects), so they are not here.

## Tests

`cargo nextest run -p nvdata-lod`. The fuzz target is `far_land` in [`fuzz/nvdata/`](../../fuzz/nvdata/). `crates/lodwright-gen/tests/far_land_is_read.rs` reads everything that `lodwright` writes for a made-up world.

## Where it came from

`names`, `settings` and `trees` are moved from `lodwright-core` (ledger `ports/ledger/lodwright-rs/lodwright-lod.toml`), which has them under their old names. `src/trees.rs` is MPL-2.0 (text in `LICENSE-MPL-2.0`), because its layouts are translated from xEdit. Everything else is GPL-3.0-only.
