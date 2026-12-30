// SPDX-License-Identifier: GPL-3.0-only

use std::collections::HashMap;
use std::sync::Arc;

use bevy::color::Color;
use nvdata_testkit::font::FontMaker;
use nvengine_ui::tiles::{FontFiles, FontsRead, MenuFiles, NoFile};

use super::*;

const NUMBER: u8 = 3;

/// The files of one made-up font.
#[derive(Debug)]
struct Folder(HashMap<String, Vec<u8>>);

impl MenuFiles for Folder {
    fn open(&self, path: &str) -> Result<Vec<u8>, NoFile> {
        self.0.get(path).cloned().ok_or(NoFile::Missing)
    }

    fn is_of_a_mod(&self, _: &str) -> bool {
        false
    }

    fn picture_size(&self, path: &str) -> Option<[u32; 2]> {
        self.0.contains_key(path).then_some([256, 256])
    }
}

/// The font with letters that are each half as wide as this engine draws a line high, and a free letter that is 10 wide.
pub(crate) fn font(maker: &FontMaker) -> Arc<GameFont> {
    font_with(maker, NUMBER)
}

/// The same under this number.
fn font_with(maker: &FontMaker, number: u8) -> Arc<GameFont> {
    let table = nvdata_font::Font::read(&maker.table()).unwrap();
    let file = "fonts/made_up.fnt";
    let files = Folder(HashMap::from([
        (table.sheet(file), maker.sheet()),
        (file.to_owned(), maker.table()),
    ]));
    let of = FontFiles::default().with(number, file);
    let mut read = FontsRead::new(of, |_, _| 0.5);
    let font = read.get(number.into(), &files).cloned();
    assert_eq!(read.refused, []);
    font.unwrap()
}

fn setting(room: f32, unit: f32, set: Side, lines: u16) -> Setting {
    Setting {
        room,
        unit,
        colour: Color::WHITE,
        set,
        lines,
    }
}

fn written(text: &str, how: Setting) -> Written {
    let maker = FontMaker::new("made_up");
    Written::new(text, &font(&maker), nvengine_ui::Font::Game(NUMBER), how)
}

#[test]
fn each_letter_that_is_seen_has_its_place_and_its_part_of_the_picture() {
    let all = written("ab a", setting(400.0, 1.0, Side::Start, 1));
    assert_eq!(all.count(), [3, 0]);
    let lefts: Vec<_> = all.letters.iter().map(|(_, place)| place.left).collect();
    assert!(lefts.is_sorted_by(|one, next| one < next), "{lefts:?}");
    // The same letter is the same part of the picture.
    assert_eq!(all.letters[0].0, all.letters[2].0);
    assert_ne!(all.letters[0].0, all.letters[1].0);
    for (share, place) in &all.letters {
        assert!(
            share.iter().all(|share| (0.0..=1.0).contains(share)),
            "{share:?}"
        );
        assert!(place.width > 0.0 && place.height > 0.0, "{place:?}");
    }
}

#[test]
fn a_text_stands_at_its_side_and_grows_with_its_size() {
    let end = |all: &Written| {
        let ends = all.letters.iter().map(|(_, place)| place.right());
        ends.fold(0.0, f32::max)
    };
    let first = |all: &Written| all.letters[0].1.left;
    let of = |set| written("abc", setting(300.0, 1.0, set, 1));
    let [start, middle, last] = [Side::Start, Side::Middle, Side::End].map(of);
    assert!(first(&start) < first(&middle) && first(&middle) < first(&last));
    let [left, right] = [first(&middle), 300.0 - end(&middle)];
    assert!((left - right).abs() < 8.0, "{left} {right}");
    let large = written("abc", setting(600.0, 2.0, Side::Start, 1));
    assert!((large.height - 2.0 * start.height).abs() < 0.01);
    assert!((end(&large) - 2.0 * end(&start)).abs() < 0.01);
}

#[test]
fn a_text_that_is_too_long_goes_on_below_until_its_last_line() {
    let of = |lines| written("abc abc abc", setting(60.0, 1.0, Side::Start, lines));
    let (all, two) = (of(0), of(2));
    assert_eq!(all.count(), [9, 0]);
    assert_eq!(two.count(), [6, 0]);
    assert!(two.height < all.height, "{} {}", two.height, all.height);
    let tops: Vec<_> = all.letters.iter().map(|(_, place)| place.top).collect();
    assert!(tops[0] < tops[3] && tops[3] < tops[6], "{tops:?}");
}

#[test]
fn what_the_font_lacks_is_written_in_free_letters_between_the_others() {
    let all = written("a\u{17e}\u{17e}b", setting(400.0, 1.0, Side::Start, 1));
    assert_eq!(all.count(), [2, 1]);
    let (place, words) = &all.lacking[0];
    assert_eq!(words.text, "\u{17e}\u{17e}");
    assert!(place.left > all.letters[0].1.left && place.left < all.letters[1].1.left);
}

/// The files of both games put a word into a frame that is higher than it by some room, and move it down by 7 units from the
/// middle with font 7 and by 10 with font 2 (C17 of `specs/menus/fonts.md`). A row of a list has font 2 at 20 of 51.
#[test]
fn a_word_in_a_frame_of_the_games_has_as_much_free_space_above_as_below() {
    let made = |height, capital, edge| FontMaker {
        height,
        capital,
        edge,
        ..FontMaker::new("made_up")
    };
    let frames = [
        (2, made(31.0, 22, 2), 51.0, 20.0),
        (2, made(31.0, 22, 2), 46.0, 17.5),
        (7, made(36.0, 24, 6), 56.0, 17.0),
    ];
    for (number, maker, frame, top) in frames {
        let how = setting(400.0, 1.0, Side::Start, 1);
        let font = font_with(&maker, number);
        let all = Written::new("abc", &font, nvengine_ui::Font::Game(number), how);
        let edge = f32::from(maker.edge);
        for (_, place) in &all.letters {
            let above = top + place.top + edge;
            let below = frame - (above + place.height - 2.0 * edge);
            assert!((above - below).abs() <= 2.0, "{number}: {above} {below}");
        }
        // Whoever puts a word into a frame of ours has it in the middle too.
        let place = &all.letters[0].1;
        let middle = font.to_the_middle() + place.top + place.height / 2.0;
        assert!((middle - maker.height / 2.0).abs() < 0.01, "{middle}");
    }
}
