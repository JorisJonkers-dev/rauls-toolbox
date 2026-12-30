# nvdata-menu

The menu files of Fallout: New Vegas and Fallout 3 as documents. Bytes go in; a tree of elements comes out, with the line of each, or the reason why the file is refused. What the values mean and how they follow each other is in [`nvsim-menu`](../nvsim-menu/README.md).

Role: `domain`. It opens no file: the files that a menu puts into itself come through the trait `Includes`, which the reader of the player's files implements.

```rust
use nvdata_menu::{Kind, Limits, MenuDoc, MenuProblem, NoIncludes};

fn traits(name: &str, bytes: &[u8]) -> Result<usize, MenuProblem> {
    let doc = MenuDoc::read(name, bytes, &mut NoIncludes, &Limits::default())?;
    for note in doc.notes() {
        println!("{}, line {}: {}", doc.files()[note.file], note.line, note.what);
    }
    Ok(doc.elements().filter(|element| element.kind() == Kind::Trait).count())
}
```

| Item | Is |
| --- | --- |
| `MenuDoc` | A menu with every file that it puts in. `read` wants a menu; `read_piece` takes what a script puts into a menu, with any number of elements at the top |
| `Element` | One element: its `Kind`, its name, the attributes `name`, `src` and `trait`, its content and its line |
| `Kind` | Object, trait, operator, or unknown. The place decides: directly in an object, a word is an object or a trait, and in a trait it is an operator |
| `Content` | A number as it is written, a text, or an entity by its name. Which number an entity stands for is not decided here |
| `Source` | The forms of `src`: a name, `me()`, `parent()`, `sibling()`, `child()`, `screen()`, `io()`, and `grandparent()` and `globals()`, which only the files of the games have. Empty brackets can be left out |
| `Includes` | Where the files come from that a menu puts in |
| `Limits` | See below |
| `MenuProblem`, `Note` | Why a file is refused, and what was found in one that is not. `Display` is for the person who can mend the file: it names the file and the element, as one line. `Debug` of every type gives numbers and lengths only, so no text of a game gets into a log |
| `Inventory` | What the menu files of an installation are made of, as counts: the answer to the request `menu-folder-inventory`. It gives out words that stand in this crate and numbers, and nothing else of a file |

## What happens with a fault

Files of mods are written by hand. [The spec](../../specs/menus/menu-files.md) says what a right file is. What the original does with a wrong one is not published, so everything here except the first two rows and those with a claim is `[hypothesis]`: whatever has one meaning is read, and what has none is left out alone where that is possible.

| Fault | What happens |
| --- | --- |
| An object is not closed (C1) | The file is refused, with the line |
| No `menu` at the top (C4) | The file is refused, unless a piece was asked for |
| A tag, a comment or a quotation mark has no end | The file is refused: nobody can say where it was meant to end |
| The first tag of an element has no last mark, and the element is closed right after it, as in `<x</x>` | It is an empty element: that is the only thing it can mean, and the display of New Vegas has one |
| A closing tag has another name than the element that is open (C67) | That of an object closes the innermost object, with the traits in it that are still open. Any other one closes the innermost trait or operator, or the one with its name |
| A closing tag has nothing of its sort to close | It is passed over |
| A trait is closed by its first tag once more, without the slash, as in `<x> 1 <x>` | It is closed there: no trait stands in a trait |
| A trait has no closing tag | It ends before the first element that cannot stand in it. At most 2,000 tags and texts are looked at to find that out |
| An element that puts a file in is not closed | It ends where it stands: it never holds anything |
| Beyond a limit | The file is refused |
| A file that is put in is missing, refused, would put itself in, or is beyond a limit | That piece is left out, with the reason and the line in it. The menu is read on |
| More elements at the top beside the menu | The first menu counts. The others stay in the document beside it and belong to nothing |
| An element in a trait that is no operator | It is left out with what is in it, and the trait keeps its other steps |
| Text directly in an object, or behind an operator | It is left out |
| An attribute twice | The last one counts, as with traits (C6) |
| A value without quotation marks | It is read up to the next blank |
| `<` or `&` that begins nothing | It is read as text |
| Two hyphens in a comment | The comment is passed over up to its end |
| A document type with entities of its own | It is passed over. Entities are words of the program (C2), and none is ever unfolded |
| A trait or an entity that nobody knows | It is kept. It may be one that the public pages leave out |
| Bytes that are no UTF-8 | The file is read as Windows-1252 |

A piece is put in whole or not at all, and what was noted in one that is left out goes with it. Its elements then do not count. Its bytes do, because they were read: a menu that puts in one damaged file after the other comes to the end of its bytes, and what it puts in after that is left out. A menu can also be refused for what stands behind a large piece.

Every row but the refusals, the document type and the last two leaves a `Note` with the file and the line.

## Limits

Aims of this engine, which say nothing about the original games. Each is checked before anything is kept.

| What | At most |
| --- | --- |
| One file | 2 MiB |
| All files of a menu together, those that were left out too | 16 MiB |
| Elements of a menu with all its files | 80,000: the first screen has 38,000 with two well known menu mods |
| Elements in each other | 64 |
| Files that a menu puts in, one counted each time | 1,000, and 8 in each other |
| Notes | 100; further ones are counted |

16 MiB of what costs the most, attributes without a value, are read in 0.4 s on one thread of a Ryzen 7 5800X3D.

A caller can set others. Above 256 elements in each other, 64 files in each other, 10,000 files and 256 MiB they have no effect.

## What is missing

- No real menu file was read: neither game is on the machine where this was written. The tests use files that `nvdata-testkit` makes up.
- Where the path of a file counts from that is put in is not published. `Includes` gets the name as it is written and the file that it stands in.
- The file with several pictures in one, and the file with texts by name (C37, C38), are guesses in the spec and wait for the request `menu-folder-inventory`.
- The inventory does not measure the shape of pictures, because it opens none.
