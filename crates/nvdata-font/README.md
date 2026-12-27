# nvdata-font

The fonts of the original games: where each letter is in its picture, how much room it takes, and how a text is measured, broken and set with them.

Part of the `nvdata` family (file formats). GPL-3.0-only. A font is two files: a table (`.fnt`) and a picture with all letters (`.tex`), the sheet. What they hold comes from counts over the font files of both games, read as data; [the spec](../../specs/menus/fonts.md) has it claim by claim.

```rust
use nvdata_font::{Font, FontProblem, Set};

/// Prints where each letter of a text stands.
fn show(table: &[u8], text: &str) -> Result<(), FontProblem> {
    let font = Font::read(table)?;
    // A letter that the font lacks comes from another one, which says how wide it is.
    let lacking = |_| 0.5 * font.height();
    for line in font.lines(text, Some(300.0), &lacking) {
        for set in font.set(&text[line.text], &lacking) {
            if let Set::Letter { left, letter } = set {
                println!("{left}: {:?}", letter.share);
            }
        }
    }
    Ok(())
}
```

| Item | Is |
| --- | --- |
| `Font::read`, `FontProblem` | The table, or what is wrong with it |
| `Font::sheet` | The path of the picture, for a table at a path |
| `Font::letter`, `Letter` | A letter: its box in the picture, its size, the room before and after it, and how far it is above the line |
| `Font::height`, `Font::baseline` | How far lines are from each other, and where the letters of a line stand |
| `Font::width`, `Font::lines`, `Font::set` | How wide a text is, where it breaks, and where each letter stands. Runs of letters that the font lacks come as `Set::Lacking` |
| `Sheet::read`, `SheetProblem` | The picture, or what is wrong with it |
| `Sheet::without_dark_edges` | Its pixels, with the colour of a letter also where nothing is solid beside it |

## What it promises

- Bytes in, plain values out. It opens no file and draws nothing.
- A damaged file is refused with a reason: too short, a number that is none, a letter beyond its picture, no letter at all. A font with more than one picture is refused too, because nobody has seen one.
- `Debug` gives numbers only, so no name out of a file gets into a log.
- What the program of the games does with these numbers is a guess in three places, each in one function: the distance of two lines (`Font::height`), where the first line stands (`baseline` in `src/font.rs`), and a word that is wider than its line (`Font::lines`).

## Role

`domain`, and `parser = true`. The fuzz target `font_files` is in [`fuzz/nvdata/`](../../fuzz/nvdata/README.md). Fonts for tests come from `nvdata_testkit::FontMaker`: plain blocks, no letter of anybody.
