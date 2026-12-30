// SPDX-License-Identifier: GPL-3.0-only

//! How wide a text is, read from the fonts of our own. So one that is too long ends with three dots before Bevy sees it: Bevy
//! itself only cuts it off.
//!
//! It reads three tables of a font file and nothing else: which letter is which picture, how wide each picture is, and how
//! large the unit of the file is. Pairs that stand closer together are not looked at, so a text is never wider than it says.

use std::borrow::Cow;
use std::ops::Range;
use std::sync::LazyLock;

use nvengine_ui::Font;

use crate::free;

/// What a text ends with that was cut.
const DOTS: char = '\u{2026}';

/// The widths of the letters of one font file.
#[derive(Debug, Clone, Copy)]
struct Widths {
    file: &'static [u8],
    /// Where the table with the letters begins. It has format 4.
    letters: usize,
    /// Where the table with the widths begins, and how many it has.
    table: usize,
    count: usize,
    /// How many units are as long as the letters are high.
    unit: f32,
}

impl Widths {
    fn read(file: &'static [u8]) -> Option<Self> {
        let count = usize::from(short(file, 4)?);
        let table = |name: &[u8; 4]| {
            let entry = (0..count).map(|number| 12 + 16 * number);
            let mut entry = entry.filter(|&at| file.get(at..at + 4) == Some(name));
            long(file, entry.next()? + 8)
        };
        let cmap = table(b"cmap")?;
        let maps = usize::from(short(file, cmap + 2)?);
        let mut maps = (0..maps).filter_map(|number| {
            let at = cmap + long(file, cmap + 4 + 8 * number + 4)?;
            (short(file, at)? == 4).then_some(at)
        });
        Some(Self {
            file,
            letters: maps.next()?,
            table: table(b"hmtx")?,
            count: usize::from(short(file, table(b"hhea")? + 34)?),
            unit: f32::from(short(file, table(b"head")? + 18)?),
        })
    }

    /// How wide a letter is, as a part of how high the letters are. Nothing: the font does not have it.
    fn of(&self, letter: char) -> Option<f32> {
        let code = u16::try_from(u32::from(letter)).ok()?;
        let ranges = usize::from(short(self.file, self.letters + 6)?) / 2;
        let table = |number: usize, at: usize| {
            // After the ends comes one number that says nothing.
            let gap = if number == 0 { 0 } else { 2 };
            self.letters + 14 + gap + 2 * (ranges * number + at)
        };
        let ends = |at: &usize| short(self.file, table(0, *at)).is_some_and(|end| end >= code);
        let range = (0..ranges).find(ends)?;
        let start = short(self.file, table(1, range))?;
        let within = usize::from(code.checked_sub(start)?);
        let delta = short(self.file, table(2, range))?;
        let from = table(3, range);
        let picture = match usize::from(short(self.file, from)?) {
            0 => code.wrapping_add(delta),
            away => match short(self.file, from + away + 2 * within)? {
                0 => 0,
                picture => picture.wrapping_add(delta),
            },
        };
        if picture == 0 {
            return None;
        }
        // Those after the last one are as wide as that.
        let at = usize::from(picture).min(self.count.checked_sub(1)?);
        Some(f32::from(short(self.file, self.table + 4 * at)?) / self.unit)
    }
}

fn short(file: &[u8], at: usize) -> Option<u16> {
    let bytes = file.get(at..at + 2)?;
    bytes.try_into().ok().map(u16::from_be_bytes)
}

fn long(file: &[u8], at: usize) -> Option<usize> {
    let bytes = file.get(at..at + 4)?;
    let number = bytes.try_into().ok().map(u32::from_be_bytes)?;
    usize::try_from(number).ok()
}

/// The widths of every kind of letters.
static ALL: LazyLock<Vec<(Font, Option<Widths>)>> = LazyLock::new(|| {
    let read = |(font, file)| (font, Widths::read(file));
    free::FONTS.into_iter().map(read).collect()
});

/// How wide a letter is that no font here has.
const UNKNOWN: f32 = 1.0;

/// How wide a letter is, as a part of how high the letters are.
pub fn letter(font: Font, letter: char) -> f32 {
    let font = free::in_place_of(font);
    // What a font lacks comes from the first one.
    let of = |one: Font| ALL.iter().find(|(font, _)| *font == one)?.1?.of(letter);
    of(font).or_else(|| of(Font::Plain)).unwrap_or(UNKNOWN)
}

/// How wide a line with these letters is.
pub fn width(font: Font, size: f32, text: &str) -> f32 {
    size * text.chars().map(|one| letter(font, one)).sum::<f32>()
}

/// The text in at most so many lines of this length. What is left out leaves three dots at the end.
pub fn cut(font: Font, size: f32, text: &str, room: f32, lines: u16) -> Cow<'_, str> {
    // Letters fall on whole pixels, so a line can be a little longer.
    let room = 0.985 * room;
    let all = broken(font, size, text, room);
    let too_wide = |line: &Range<usize>| width(font, size, text[line.clone()].trim_end()) > room;
    // Nobody breaks a word, so the text ends in the line in which one has no room.
    let last = all.iter().position(too_wide);
    let last = last.or_else(|| (all.len() > lines.into()).then(|| usize::from(lines).max(1) - 1));
    let Some(last) = last.map(|line| line.min(usize::from(lines).max(1) - 1)) else {
        return Cow::Borrowed(text);
    };
    let start = all[last].start;
    let mut left = room - size * letter(font, DOTS);
    let mut end = start;
    for (at, one) in text[start..].char_indices() {
        left -= size * letter(font, one);
        if left < 0.0 || one == '\n' {
            break;
        }
        end = start + at + one.len_utf8();
    }
    let kept = text[..end].trim_end_matches([' ', ',', '.', ';', ':', '-']);
    Cow::Owned(format!("{kept}{DOTS}"))
}

/// The text with its lines about as long as each other, as a title looks best. There are as many as without this.
pub fn evened(font: Font, size: f32, text: &str, room: f32) -> String {
    let room = 0.985 * room;
    let lines = |room: f32| broken(font, size, text, room);
    let all = lines(room).len();
    if all < 2 {
        return text.to_owned();
    }
    let widest = lines(room).into_iter();
    let widest = widest.map(|line| width(font, size, text[line].trim_end()));
    // What is added is for the rounding of the numbers.
    let mut most = 1.001 * widest.fold(0.0, f32::max);
    let mut least = 0.0;
    // Halving it this often is exact to less than a pixel.
    for _ in 0..12 {
        let middle = f32::midpoint(least, most);
        let is_longer = |line: Range<usize>| width(font, size, text[line].trim_end()) > middle;
        if lines(middle).len() > all || lines(middle).into_iter().any(is_longer) {
            least = middle;
        } else {
            most = middle;
        }
    }
    joined(text, lines(most))
}

/// The text with a new line wherever the next word has no room. A word that is wider than the room goes on in the next line too.
pub fn in_lines(font: Font, size: f32, text: &str, room: f32) -> String {
    let room = 0.985 * room;
    let lines = broken(font, size, text, room).into_iter();
    let lines = lines.flat_map(|line| within_a_word(font, size, text, line, room));
    joined(text, lines.collect())
}

/// This line in as many as its letters need. There are more than one only when it is a single word.
fn within_a_word(
    font: Font,
    size: f32,
    text: &str,
    line: Range<usize>,
    room: f32,
) -> Vec<Range<usize>> {
    let is_too_wide = width(font, size, text[line.clone()].trim_end()) > room;
    // Where there is no room for two letters nobody can read anything.
    if !is_too_wide || room < 2.0 * size {
        return vec![line];
    }
    let mut lines = Vec::new();
    let mut start = line.start;
    let mut there = 0.0;
    for (at, one) in text[line.clone()].char_indices() {
        let (at, wide) = (line.start + at, size * letter(font, one));
        if there + wide > room && !one.is_whitespace() {
            lines.push(start..at);
            (start, there) = (at, 0.0);
        }
        there += wide;
    }
    lines.push(start..line.end);
    lines
}

fn joined(text: &str, lines: Vec<Range<usize>>) -> String {
    let lines = lines.into_iter().map(|line| text[line].trim_end());
    let lines: Vec<_> = lines.collect();
    lines.join("\n")
}

/// Where the lines of a text begin and end when it goes on in the next one at a space.
fn broken(font: Font, size: f32, text: &str, room: f32) -> Vec<Range<usize>> {
    let mut lines = Vec::new();
    let mut start = 0;
    let mut there = 0.0;
    let mut at = 0;
    for word in text.split_inclusive([' ', '\n']) {
        let seen = width(font, size, word.trim_end());
        if there > 0.0 && there + seen > room {
            lines.push(start..at);
            (start, there) = (at, 0.0);
        }
        there += width(font, size, word);
        at += word.len();
        if word.ends_with('\n') {
            lines.push(start..at);
            (start, there) = (at, 0.0);
        }
    }
    if start < text.len() || lines.is_empty() {
        lines.push(start..text.len());
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_font_says_how_wide_its_letters_are() {
        for (font, widths) in ALL.iter() {
            let widths = widths.unwrap_or_else(|| panic!("{font:?} cannot be read"));
            for one in ['a', 'W', '0', 'é', DOTS] {
                let wide = widths.of(one).unwrap();
                assert!((0.05..1.2).contains(&wide), "{font:?} {one} {wide}");
            }
            assert!(widths.of('i') <= widths.of('m'), "{font:?}");
        }
        // The arrows on the keys are only in the first one.
        let has = |font: Font| {
            ALL.iter()
                .find(|(one, _)| *one == font)
                .unwrap()
                .1
                .unwrap()
                .of('\u{2191}')
        };
        assert_eq!(has(Font::Strong), None);
        assert!(has(Font::Plain).is_some());
        assert!(letter(Font::Strong, '\u{2191}') > 0.0);
    }

    #[test]
    fn the_lines_of_a_title_are_about_as_long_as_each_other() {
        let evened = |text, room| evened(Font::Heading, 100.0, text, room);
        assert_eq!(
            evened("THE BELLS OF SALTWELL", 500.0),
            "THE BELLS\nOF SALTWELL"
        );
        assert_eq!(
            evened("THE BELLS OF SALTWELL", 2_000.0),
            "THE BELLS OF SALTWELL"
        );
        assert_eq!(evened("PAUSED", 500.0), "PAUSED");
        // A word that has no room stays whole: it was cut before.
        assert_eq!(evened("A SALTWELL", 100.0), "A\nSALTWELL");
        assert_eq!(evened("", 100.0), "");
    }

    #[test]
    fn a_long_text_goes_on_in_the_next_line_at_a_space() {
        let lines = |text, room| in_lines(Font::Plain, 20.0, text, room);
        let text = "Three towns and one well, and the road between them.";
        let broken = lines(text, 200.0);
        assert_eq!(broken.replace('\n', " "), text);
        assert!(broken.lines().count() > 1);
        for line in broken.lines() {
            assert!(width(Font::Plain, 20.0, line) <= 200.0, "{line}");
        }
        assert_eq!(lines(text, 5_000.0), text);
        // Its own lines stay, also an empty one.
        assert_eq!(lines("One.\n\nTwo.", 5_000.0), "One.\n\nTwo.");
        // A name of a file has no spaces, and nothing of it is lost.
        let name = "of saltwell/the-road-between-the-three-towns-and-the-well.txt é";
        let broken = lines(name, 200.0);
        assert_eq!(broken.replace(['\n', ' '], ""), name.replace(' ', ""));
        for line in broken.lines() {
            assert!(width(Font::Plain, 20.0, line) <= 200.0, "{line}");
        }
        assert_eq!(lines("Well", 1.0), "Well");
    }

    #[test]
    fn a_text_with_room_stays_and_a_longer_one_ends_with_dots() {
        let cut = |text, room, lines| cut(Font::Display, 20.0, text, room, lines).into_owned();
        assert_eq!(cut("The old well", 400.0, 1), "The old well");
        let name = "The very long name of a place that somebody thought of late";
        let short = cut(name, 200.0, 1);
        assert!(short.ends_with(DOTS) && short.len() < name.len(), "{short}");
        assert!(width(Font::Display, 20.0, &short) <= 200.0);
        // In more lines there is room for more of it, and then for all.
        let two = cut(name, 200.0, 2);
        assert!(two.len() > short.len() && two.ends_with(DOTS), "{two}");
        assert_eq!(cut(name, 200.0, 9), name);
        // One word that is too long is cut too.
        let word = cut(
            "Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            100.0,
            4,
        );
        assert!(word.ends_with(DOTS) && width(Font::Display, 20.0, &word) <= 100.0);
        assert_eq!(cut("", 100.0, 1), "");
        // Without any room there are only the dots.
        assert_eq!(cut("abc", 0.0, 1), "\u{2026}");
    }
}
