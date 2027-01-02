// SPDX-License-Identifier: GPL-3.0-only

//! The reader over fonts that `nvdata-testkit` makes up.

use nvdata_testkit::{FontMaker, covers, ids};

use super::*;

fn made() -> (FontMaker, Font) {
    let maker = FontMaker::new("made_up_0");
    let font = Font::read(&maker.table()).unwrap();
    (maker, font)
}

/// How wide a letter is that the font lacks.
const LACKING: f32 = 5.0;

fn lacking(_: char) -> f32 {
    LACKING
}

fn width(text: &str) -> f32 {
    text.bytes().map(FontMaker::advance).map(f32::from).sum()
}

fn is_near(one: f32, other: f32) -> bool {
    (one - other).abs() < 0.01
}

#[test]
fn a_font_says_where_its_letters_are_and_how_much_room_they_take() {
    covers(&[ids::formats::fonts::FONT_TABLE]);
    let (maker, font) = made();
    assert!(is_near(font.height(), maker.height));
    let letter = *font.letter('B').unwrap();
    let edge = f32::from(maker.edge);
    assert!(is_near(letter.advance(), width("B")));
    assert!(is_near(letter.size[0], width("B") + 2.0 * edge));
    assert!(is_near(letter.before, -edge));
    let sheet = maker.sheet();
    let sheet = Sheet::read(&sheet).unwrap();
    // The shares and the pixels say the same.
    let side = f32::from(u16::try_from(sheet.width).unwrap());
    let [left, top, right, bottom] = letter.share.map(|share| share * side);
    assert!(is_near(right - left, letter.size[0]) && is_near(bottom - top, letter.size[1]));
    let pixel = |x: f32, y: f32| {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "they are within the picture"
        )]
        let [x, y] = [x, y].map(|at| at as usize);
        sheet.pixels[(y * sheet.width as usize + x) * 4 + 3]
    };
    assert_eq!(
        pixel(f32::midpoint(left, right), f32::midpoint(top, bottom)),
        255
    );
    assert_eq!(pixel(left, top), 30);
    assert_eq!(pixel(right - 1.0, top), 0);
    // A capital begins at the upper end of a text, and its glow is above that.
    assert!(is_near(font.baseline(), f32::from(maker.capital)));
    assert_eq!(font.letters().count(), 95);
    assert_eq!(format!("{font:?}"), "Font(95 letters, 24 high)");
}

#[test]
fn the_picture_lies_beside_the_table() {
    let (_, font) = made();
    assert_eq!(
        font.sheet("Textures\\Fonts\\one.fnt"),
        "Textures\\Fonts\\made_up_0.tex"
    );
    assert_eq!(
        font.sheet("textures/fonts/one.fnt"),
        "textures/fonts/made_up_0.tex"
    );
    assert_eq!(font.sheet("one.fnt"), "made_up_0.tex");
}

#[test]
fn a_letter_is_found_by_its_number_in_the_code_page() {
    let mut maker = FontMaker::new("made_up");
    maker.letters.extend([0x80, 0xE9]);
    let font = Font::read(&maker.table()).unwrap();
    assert!(font.letter('\u{20ac}').is_some() && font.letter('\u{e9}').is_some());
    assert_eq!(font.letter('\u{e8}'), None);
    assert_eq!(font.letter('\u{6f22}'), None);
    assert_eq!(font.letter('\u{a0}'), font.letter(' '));
}

#[test]
fn a_letter_without_a_width_is_one_that_the_font_lacks() {
    covers(&[ids::formats::fonts::FONT_TABLE]);
    // The heading font of both games has such entries: 1 wide, and the text would go backwards (C9).
    let mut table = FontMaker::new("made_up").table();
    let at = |code: u8, number: usize| 296 + 56 * usize::from(code) + 4 * number;
    let mut put = |code: u8, number: usize, value: f32| {
        table[at(code, number)..][..4].copy_from_slice(&value.to_le_bytes());
    };
    for (number, value) in [(9, 1.0), (11, -7.0), (12, -7.0)] {
        put(b'~', number, value);
    }
    // And one that takes room without anything to see is only a blank when it is one.
    put(b'}', 9, 0.0);
    put(b'}', 11, 9.0);
    let font = Font::read(&table).unwrap();
    assert_eq!((font.letter('~'), font.letter('}')), (None, None));
    assert!(font.letter(' ').is_some());
    assert!(is_near(
        font.width("a~}a", &lacking),
        width("aa") + 2.0 * LACKING
    ));
}

#[test]
fn a_font_without_a_capital_h_stands_its_letters_at_seven_tenths_of_the_line() {
    // 0.7 * 24 = 16.8
    let mut maker = FontMaker::new("made_up");
    maker.letters.retain(|letter| *letter != b'H');
    let font = Font::read(&maker.table()).unwrap();
    assert!(is_near(font.baseline(), 16.8));
}

#[test]
fn a_text_is_as_wide_as_its_letters_and_breaks_at_blanks() {
    covers(&[ids::formats::fonts::FONT_TEXT]);
    let (_, font) = made();
    let text = "one two three";
    assert!(is_near(font.width(text, &lacking), width(text)));
    let whole = font.lines(text, None, &lacking);
    assert_eq!(
        whole,
        [Line {
            text: 0..13,
            width: width(text)
        }]
    );
    let words = |text: &str, most: f32| -> Vec<String> {
        let lines = font.lines(text, Some(most), &lacking);
        for line in &lines {
            assert!(line.width <= most + 0.02, "{line:?}");
            assert!(is_near(line.width, width(&text[line.text.clone()])));
        }
        lines
            .into_iter()
            .map(|line| text[line.text].to_owned())
            .collect()
    };
    assert_eq!(words(text, width("one two")), ["one two", "three"]);
    assert_eq!(words(text, width("one two") - 0.1), ["one", "two", "three"]);
    // The lines of the file stay, also the empty ones.
    assert_eq!(
        words("one\n\ntwo three\n", 1000.0),
        ["one", "", "two three", ""]
    );
    // A word that has no room in any line is broken, and one letter always has room.
    assert_eq!(
        words("one threethree", width("threet")),
        ["one", "threet", "hree"]
    );
    assert_eq!(font.lines("ab", Some(0.0), &lacking).len(), 2);
    assert_eq!(font.lines("", Some(9.0), &lacking).len(), 1);
}

#[test]
fn a_line_is_set_letter_by_letter_with_gaps_for_what_the_font_lacks() {
    covers(&[ids::formats::fonts::FONT_TEXT]);
    let (maker, font) = made();
    let line = "a \u{6f22}\u{5b57}b";
    let set = font.set(line, &lacking);
    let edge = f32::from(maker.edge);
    let after = width("a ");
    let [
        Set::Letter { left: first, .. },
        Set::Lacking {
            left,
            width: gap,
            text,
        },
        Set::Letter { left: last, letter },
    ] = &set[..]
    else {
        panic!("{set:?}");
    };
    assert!(is_near(*first, -edge));
    assert!(is_near(*left, after) && is_near(*gap, 2.0 * LACKING));
    assert_eq!(*text, "\u{6f22}\u{5b57}");
    assert!(is_near(*last, after + 2.0 * LACKING - edge));
    assert_eq!(Some(*letter), font.letter('b'));
    let ends = font.set("\u{6f22}", &lacking);
    assert!(matches!(
        ends[..],
        [Set::Lacking {
            text: "\u{6f22}",
            ..
        }]
    ));
    assert_eq!(font.set("  ", &lacking), []);
}

#[test]
fn a_damaged_table_is_refused_with_a_reason() {
    covers(&[ids::formats::fonts::FONT_HOSTILE_INPUT]);
    let table = FontMaker::new("made_up").table();
    let with = |at: usize, bytes: &[u8]| {
        let mut table = table.clone();
        table[at..at + bytes.len()].copy_from_slice(bytes);
        Font::read(&table).unwrap_err()
    };
    let a = 296 + 56 * 65;
    let is = Font::read(&table[..table.len() - 1]).unwrap_err();
    assert_eq!(is, FontProblem::Short { has: 14_631 });
    assert_eq!(is.to_string(), "it has 14631 bytes and needs 14632");
    assert_eq!(with(0, &0.0_f32.to_le_bytes()), FontProblem::Height);
    assert_eq!(with(0, &f32::NAN.to_le_bytes()), FontProblem::Height);
    assert_eq!(with(8, &2_u32.to_le_bytes()), FontProblem::Sheets(2));
    assert_eq!(with(12, &[0]), FontProblem::Name);
    assert_eq!(with(12, b"../"), FontProblem::Name);
    let number = FontProblem::Number { letter: b'A' };
    assert_eq!(with(a + 36, &f32::INFINITY.to_le_bytes()), number);
    assert_eq!(with(a + 40, &(-1.0_f32).to_le_bytes()), number);
    assert_eq!(with(a + 44, &1e6_f32.to_le_bytes()), number);
    let outside = FontProblem::Outside { letter: b'A' };
    assert_eq!(with(a + 12, &1.5_f32.to_le_bytes()), outside);
    assert_eq!(with(a + 12, &0.0_f32.to_le_bytes()), outside);
    // A letter that is seen needs room in the sheet: its edges are a quarter of the sheet from its left edge on.
    let mut same = table.clone();
    same[a + 4..a + 8].copy_from_slice(&0.25_f32.to_le_bytes());
    same[a + 12..a + 16].copy_from_slice(&0.25_f32.to_le_bytes());
    assert_eq!(Font::read(&same).unwrap_err(), outside);
    // The same when its upper and its lower edge meet: the upper one of an A stands at a quarter of the sheet already.
    let mut same = table.clone();
    same[a + 24..a + 28].copy_from_slice(&0.25_f32.to_le_bytes());
    assert_eq!(Font::read(&same).unwrap_err(), outside);
    assert_eq!(
        outside.to_string(),
        "the letter 65 stands beyond its picture"
    );
    let mut none = FontMaker::new("made_up");
    none.letters = vec![b' '];
    assert_eq!(Font::read(&none.table()), Err(FontProblem::Empty));
    // What comes after a table does no harm.
    assert!(Font::read(&[&table[..], &[1]].concat()).is_ok());
}

#[test]
fn a_damaged_picture_is_refused_with_a_reason() {
    covers(&[ids::formats::fonts::FONT_HOSTILE_INPUT]);
    let file = [2, 0, 0, 0, 1, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8];
    let sheet = Sheet::read(&file).unwrap();
    assert_eq!(
        (sheet.width, sheet.height, sheet.pixels),
        (2, 1, &file[8..])
    );
    assert_eq!(format!("{sheet:?}"), "Sheet(2 by 1)");
    let short = Sheet::read(&file[..15]).unwrap_err();
    assert_eq!(short, SheetProblem::Short { has: 15, needs: 16 });
    assert_eq!(short.to_string(), "it has 15 bytes and needs 16");
    let head = SheetProblem::Short { has: 7, needs: 8 };
    assert_eq!(Sheet::read(&file[..7]), Err(head));
    for (width, height) in [(0, 1), (1, 0), (8193, 1), (1, u32::MAX)] {
        let file = [u32::to_le_bytes(width), u32::to_le_bytes(height)].concat();
        assert_eq!(
            Sheet::read(&file),
            Err(SheetProblem::Size { width, height })
        );
    }
}

#[test]
fn a_pixel_that_nobody_sees_has_the_colour_beside_it() {
    covers(&[ids::formats::fonts::FONT_SHEET]);
    let seen = [200, 200, 200, 9];
    let not = [0, 0, 0, 0];
    let pixels = [not, seen, not, not, not, not].concat();
    let sheet = Sheet {
        width: 3,
        height: 2,
        pixels: &pixels,
    };
    let edge = [200, 200, 200, 0];
    let out = sheet.without_dark_edges();
    assert_eq!(out, [edge, seen, edge, not, edge, not].concat());
}
