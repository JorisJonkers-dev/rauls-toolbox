# nvsim-menu

The tiles of a menu of Fallout: New Vegas or Fallout 3, made from its file. Traits follow each other as the file says, rows come from templates, the program and scripts set values, and the tree says which tiles look different then. It draws nothing.

Role: `domain`. No file, no clock, no Bevy. **It is no part of the simulation**: a tree is what one player sees, so it is never saved, hashed or sent (P28 of the [design](../../docs/design/menus-like-the-original.md)). The file itself is read by [`nvdata-menu`](../nvdata-menu/README.md).

```rust
use nvdata_menu::MenuDoc;
use nvsim_menu::{Setup, TileTree, TreeProblem};

fn one_frame(doc: &MenuDoc) -> Result<(), TreeProblem> {
    let mut tree = TileTree::build(doc, &Setup::default())?;
    let list = tree.find("Menu/list").ok_or(TreeProblem::NoTile)?;
    let row = tree.row("entry", list, None)?;
    tree.set(row, "string", "a line".into());
    for tile in tree.settle().changed {
        match tree.seen(tile) {
            Some(seen) => println!("{tile:?} is at {:?}", seen.rect),
            None => println!("a tile is hidden or gone"),
        }
    }
    Ok(())
}
```

| Item | Is |
| --- | --- |
| `TileTree` | The tiles of one menu |
| `set`, `value`, `set_io`, `set_screen` | What the program sets and reads |
| `row`, `insert`, `remove` | A row from a template, a piece that a script puts in, and taking either away |
| `find`, `read`, `write`, `by_id`, `path` | The paths of scripts and mods: `Menu/list/*:2/string`, `Menu#5`. `path` gives only one that leads back to the tile |
| `at`, `point`, `click`, `next_frame` | The pointer and clicks: `mouseover` and `clicked` |
| `picture_size` | How large a texture is, for `filewidth` and `fileheight` |
| `settle` | Works out what depends on a change. `Settled` names the tiles that look different, traits that go round in a circle, and hidden texts whose size another tile reads |
| `words` | What a text says and with which font, also when it is hidden, so that somebody can measure it |
| `join` | Which pieces of which mods go into which menu, out of the text files that mods bring for it: `join::Joined::new` once, then `joining` for each menu that `nvdata-menu` reads, and `left_out` says what is not in it and why |
| `Debug` of every type | Numbers and lengths only, so no text of a game gets into a log |
| `seen`, `back_to_front` | Where a tile is, its depth, its colour, what cuts it and what is drawn in it; and which tile lies above which |

## What mods add

`join` reads no file itself: it gets the bytes of the lists, in the order of the mods, and somebody to ask which files and plugins are there. The plan is worked out once. Reading a menu then asks it which pieces belong at the end of a file and of a tile, and the reader puts them in like a file that the menu names itself, with the same limits. A piece that is damaged costs itself. Afterwards `left_out` compares the plan with the menu: a condition that does not hold, a tile or a file that is not there, a piece that the menu has already. Where two pieces set the same trait of one tile, `both` names the mods, and the last one counts.

A player without such mods has an empty plan, and nothing is asked.

## How values follow

`settle` looks only at the traits that a change can reach. It puts them in an order in which each comes after those that it reads, and works one out only when something that it reads really is another value. So a trait is worked out once, however many ways lead to it. `value` and `read` work out what is waiting first, so a script that sets a value and reads another one behind it gets the new one in the same run (C7).

Which trait a name means is found when tiles come or go, for the whole tree, because a name can mean another tile then.

Traits that depend on themselves are worked out together at most 8 times and keep what they have then. `Settled::circles` names one that did not come to rest, once.

A frame goes in this order: `next_frame`, then `at` and `point`, also when the mouse rests, because the tile below it can be hidden or gone, then `click` for what the player did, then whatever the program and the scripts set, then `settle`.

## Limits and speed

Aims of this engine, which say nothing about the original games: 200,000 tiles, traits and steps in a tree, 2,000 rows from one template at one time, 128 tiles in each other, 200,000 steps in one settle. What templates hold is counted by itself, up to 200,000 as well, before any of it is kept: a file or a piece with too much is refused, and a row never is for it. Names that nothing uses any more go too, at the latest when there are twice as many as are used and 1,024 more, so a script that makes up new names for ever does no harm. A settle that reaches its limit comes back with `unfinished`, and the next one goes on. A property test sets, adds and takes away at random and compares the result with one that is worked out from nothing.

`cargo bench -p nvsim-menu --bench settle`, on one thread of a Ryzen 7 5800X3D while other builds ran. The design wants the second row in at most 200 µs and the first reading of a menu in 50 ms.

| What | Middle | 99 of 100 | Longest |
| --- | --- | --- | --- |
| A display of 1,000 tiles, 10 of them set in each frame | 8 µs | 13 µs | 167 µs |
| The same, and 9 tiles follow each of the 10 | 61 µs | 98 µs | 252 µs |
| A menu of 20,000 elements, with one value set in each frame, which 9 tiles follow | 8 µs | 13 µs | 20 µs |
| The same menu, and all its tiles move in each frame | 0.9 ms | 1.0 ms | 1.1 ms |
| The same menu, and nothing is set | below 0.1 µs | 0.1 µs | 0.2 µs |
| That menu, read, made into tiles and settled for the first time | 7 ms | 13 ms | 13 ms |
| A list, 1,999 rows made and settled | 2.4 ms | 2.9 ms | 3.8 ms |
| One row more in that list | 0.25 ms | 0.31 ms | 0.31 ms |

The machine was doing other work in every measurement. When all its cores were busy, the middles of the frames stayed within a tenth of these, 99 of 100 in the second row stayed below 330 µs, single frames took up to 3 ms, and that menu opened in 15 ms. The worst shapes of 20,000 elements are all of them in one tile or in one trait: traits that read nothing, that form one chain or one circle, or one trait that reads 19,998 others. They are the last lines of the benchmark. The worst one is opened in 12 ms, 15 ms at the longest, and put into the same tile twice more in 11 ms.

The menus are made up by `nvdata-testkit`. The reader takes four times as many elements. The menus of the games were not measured.

## What it takes from the claims

The claims are those of [the spec](../../specs/menus/menu-files.md). `tests/claims.rs` has one test for each from C6 to C24, and for C45 to C48, C50, C53 to C55, C62 and C63, which are counts over the files of the games.

| Claim | Where |
| --- | --- |
| C6 to C8, C19, C21 | `src/pattern.rs`, `src/settle.rs`, `src/value.rs` |
| C9 to C12, C14, C15 | `src/look.rs` |
| C13, C14 (the size of a picture), C17 | `src/pointer.rs` |
| C18, C34, and `specs/script/xnvse-ui.md` C1 to C3 | `src/path.rs` |
| C20, C45 (the values that all menus share: `TileTree::build_with`) | `src/link.rs` |
| C46 | `src/value.rs` |
| C66 (`child` without a name), C68 | `src/link.rs`, `src/settle.rs` |
| C69 to C71 | `src/join.rs` and its folder, with tests beside it |
| C73 | `TileTree::reads_beside` and `set_beside` in `src/tree.rs` |
| C75 | `Maker::operand` in `src/pattern.rs` |
| C47, C50, C76, C77 (whether a file says a zoom) | `src/look.rs` |
| C53 (what a condition decides about) | `Machine::run` in `src/settle.rs` |
| C54 (yes is 1 and no is 0) | `src/value.rs` |
| C55 (one of a series of traits) | `Maker::series` in `src/pattern.rs`, `Machine` in `src/settle.rs` |
| C62 (the font of a text that names none) | `standard` in `src/names.rs`, `src/look.rs` |
| C48 | `TileTree::set_of_the_screen` in `src/tree.rs` |
| C23 | `nvdata-menu` |
| C24, C27 | `src/tree.rs` |

## What is a guess

Each stands in one place, so a measurement changes one line.

| Guess | Where |
| --- | --- |
| A value means yes when it is any number but 0 (C41) | `Value::holds` |
| A text that is no number, such as the name of a key, means yes (C63) | `Value::holds` |
| A division by zero, a number that is too large, and a step that reads a tile which is not there leave the value as it was. A tile that is not there does not hold as a condition | `apply` in `src/value.rs`, `Machine` in `src/settle.rs` |
| `io()` means the menu itself for a trait that the file writes there, and else what a script set (C45) | `find_tile` in `src/link.rs` |
| `floor`, `ceil`, `round` and `abs` do nothing with their content (C46) | `apply` |
| A text counts as the number that it begins with | `Value::number` |
| A number that no trait of a series has gives nothing, and of one with a dot the whole part counts (C55) | `Machine::operand` in `src/settle.rs` |
| `rand` takes the place of the value so far, and gives numbers with a dot | `apply` |
| `not` without a content turns the value so far around | `apply` |
| A name that several tiles have means the last one in the smallest tile around that holds any | `find_tile` in `src/link.rs` |
| A tile in one without `locus` counts from where that one counts from (`specs/script/xnvse-ui.md`, C16), and not from the screen as C9 says it in short | `see` in `src/look.rs` |
| The blanks around the name of a tile do not count, in the file, in a source and in a path | `Maker::tile` in `src/pattern.rs` |
| Around the menu itself is the screen | `find_tile` in `src/link.rs` |
| A value that a script sets stands until something changes that the trait is worked out from | `TileTree::set` |
| A trait that depends on itself is worked out 8 times (C40) | `TreeLimits::rounds` |
| What a trait is worth that nobody gave: shown, solid, white, 100 per cent, at the left | `standard` in `src/names.rs` |
| Red, green or blue of a tile count for more than the colour of the tile around it | `see` in `src/look.rs` |
| The file of a model stands in the trait `filename` | `what` in `src/look.rs` |
| A template with several objects makes them all, the first one is the row, and the others go with it | `TileTree::row` |
| The first child in a path has the number 0 (`specs/script/xnvse-ui.md`, C5) | `Setup::first_child` |
| Of several tiles that a path fits the first one is meant | `follow_path` in `src/path.rs` |

## What is missing

- The numbers that entities stand for, other than true and false. They can be given with `Setup::words`. What draws the menus gives those of the three sides and of `scale` (C50).
- Which id and which trait of a menu the program fills. That is data of its own, menu by menu (request `menu-bound-traits`).
- How wide and high a text is. What draws knows its fonts, and sets `width` and `height`.
- The old script functions that behave wrongly for tiles from a template (`specs/script/xnvse-ui.md`, C19), and sorting a list by a script. They belong to the group that joins scripts and tiles.
