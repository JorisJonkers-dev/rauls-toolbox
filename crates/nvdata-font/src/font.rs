// SPDX-License-Identifier: GPL-3.0-only

//! The table of a font.

use std::fmt;

use nvdata_text::{decode_windows_1252, decode_windows_1252_z, encode_windows_1252};

/// The numbers before the letters, and the room for the name of the sheet (C2, C3).
const HEAD: usize = 296;
/// Where the name of the sheet begins (C3).
const NAME: usize = 12;
/// How many letters a table has (C4).
const LETTERS: usize = 256;
/// How many numbers a letter has, and how many bytes they are (C4).
const NUMBERS: usize = 14;
const ENTRY: usize = NUMBERS * 4;

/// How long the table of a font is: every one of the two games is exactly so long (C1).
pub const FILE_BYTES: usize = HEAD + LETTERS * ENTRY;
/// The most pixels that a length in a font may have. It is a limit of this reader, and far above those of the games.
pub const MOST_PIXELS: f32 = 4096.0;

/// What is wrong with the table of a font.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FontProblem {
    /// It has fewer bytes than a table.
    Short {
        /// How many bytes it has.
        has: usize,
    },
    /// The height of its lines is no height.
    Height,
    /// It has another number of sheets than one, and what follows then is not known.
    Sheets(u32),
    /// The name of its sheet is no name of a file.
    Name,
    /// A number of this letter is none, or further away than anything on a screen.
    Number {
        /// Its number in the code page.
        letter: u8,
    },
    /// This letter stands beyond the edges of the sheet.
    Outside {
        /// Its number in the code page.
        letter: u8,
    },
    /// It has no letter that can be seen.
    Empty,
}

impl std::error::Error for FontProblem {}

impl fmt::Display for FontProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Short { has } => write!(f, "it has {has} bytes and needs {FILE_BYTES}"),
            Self::Height => f.write_str("the height of its lines is no height"),
            Self::Sheets(count) => write!(f, "it has {count} pictures of letters and not one"),
            Self::Name => f.write_str("it names no picture of its letters"),
            Self::Number { letter } => write!(f, "a number of the letter {letter} is none"),
            Self::Outside { letter } => {
                write!(f, "the letter {letter} stands beyond its picture")
            }
            Self::Empty => f.write_str("it has no letters"),
        }
    }
}

/// One letter. Lengths are in pixels of the sheet as the games have it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Letter {
    /// The left, upper, right and lower edge in the sheet, as shares of its size (C5).
    pub share: [f32; 4],
    /// How wide and how high it is (C6).
    pub size: [f32; 2],
    /// How far it is from where the text has come to its left edge. Letters with a glow stand less than nothing away from
    /// each other, so that the glow of one lies over the next one (C7).
    pub before: f32,
    /// From its right edge to where the next letter begins to count (C7).
    pub after: f32,
    /// How far its upper edge is above the line on which the letters stand (C8).
    pub above: f32,
}

impl Letter {
    /// How far the text goes on with it.
    #[must_use]
    pub const fn advance(&self) -> f32 {
        self.before + self.size[0] + self.after
    }

    /// Whether there is something to see.
    #[must_use]
    pub const fn is_seen(&self) -> bool {
        self.size[0] > 0.0 && self.size[1] > 0.0
    }
}

/// The table of a font: what each letter looks like and how much room it takes.
#[derive(Clone, PartialEq)]
pub struct Font {
    height: f32,
    baseline: f32,
    sheet: String,
    letters: Box<[Option<Letter>]>,
}

impl fmt::Debug for Font {
    /// Numbers only, so that no name of a file gets into a log.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let letters = self.letters.iter().flatten().count();
        write!(f, "Font({letters} letters, {} high)", self.height)
    }
}

/// The numbers of one place of the file.
fn number<const COUNT: usize>(bytes: &[u8], at: usize) -> Option<[[u8; 4]; COUNT]> {
    let (numbers, _) = bytes.get(at..at + 4 * COUNT)?.as_chunks::<4>();
    numbers.try_into().ok()
}

/// A length of a letter: a number that something on a screen can have.
fn is_length(number: f32) -> bool {
    number.is_finite() && number.abs() <= MOST_PIXELS
}

/// Reads one letter. Nothing: the font does not have it (C9).
fn letter(code: u8, numbers: [f32; NUMBERS]) -> Result<Option<Letter>, FontProblem> {
    let [
        _,
        left,
        top,
        right,
        _,
        _,
        bottom,
        _,
        _,
        width,
        height,
        before,
        after,
        above,
    ] = numbers;
    let is_number = numbers.iter().all(|number| is_length(*number));
    if !is_number || width < 0.0 || height < 0.0 {
        return Err(FontProblem::Number { letter: code });
    }
    let letter = Letter {
        share: [left, top, right, bottom],
        size: [width, height],
        before,
        after,
        above,
    };
    if letter.advance() <= 0.0 {
        return Ok(None);
    }
    let is_inside = letter.share.iter().all(|share| (0.0..=1.0).contains(share));
    if letter.is_seen() && !(is_inside && left < right && top < bottom) {
        return Err(FontProblem::Outside { letter: code });
    }
    // One without a width that is no blank has nothing to show and only takes room.
    let is_blank = decode_windows_1252(&[code])
        .chars()
        .all(char::is_whitespace);
    Ok((letter.is_seen() || is_blank).then_some(letter))
}

impl Font {
    /// Reads the table of a font.
    ///
    /// # Errors
    ///
    /// The file is too short, or a number in it cannot be meant. More bytes than a table has do not matter.
    pub fn read(bytes: &[u8]) -> Result<Self, FontProblem> {
        let short = FontProblem::Short { has: bytes.len() };
        if bytes.len() < FILE_BYTES {
            return Err(short);
        }
        let [height, _, sheets] = number::<3>(bytes, 0).ok_or(short)?;
        let height = f32::from_le_bytes(height);
        if !is_length(height) || height < 1.0 {
            return Err(FontProblem::Height);
        }
        match u32::from_le_bytes(sheets) {
            1 => {}
            other => return Err(FontProblem::Sheets(other)),
        }
        let sheet = decode_windows_1252_z(&bytes[NAME..HEAD]);
        let is_part_of_a_path =
            |letter: char| matches!(letter, '/' | '\\' | ':' | '.') || letter.is_control();
        if sheet.is_empty() || sheet.contains(is_part_of_a_path) {
            return Err(FontProblem::Name);
        }
        let mut letters = Vec::with_capacity(LETTERS);
        for (code, at) in (0..=u8::MAX).zip((HEAD..).step_by(ENTRY)) {
            let numbers = number::<NUMBERS>(bytes, at).ok_or(short)?;
            letters.push(letter(code, numbers.map(f32::from_le_bytes))?);
        }
        if !letters.iter().flatten().any(Letter::is_seen) {
            return Err(FontProblem::Empty);
        }
        let letters = letters.into_boxed_slice();
        Ok(Self {
            height,
            baseline: baseline(&letters, height),
            sheet,
            letters,
        })
    }

    /// How high a line is, in pixels (C2). The lines of a text are so far from each other `[hypothesis]` (C11).
    #[must_use]
    pub const fn height(&self) -> f32 {
        self.height
    }

    /// How far below the upper end of a text the letters of its first line stand `[hypothesis]` (C12).
    #[must_use]
    pub const fn baseline(&self) -> f32 {
        self.baseline
    }

    /// Where the sheet is, below the folder of the game's data, for a font that is at `path`: beside it (C3).
    #[must_use]
    pub fn sheet(&self, path: &str) -> String {
        let end = path.rfind(['/', '\\']).map_or(0, |at| at + 1);
        format!("{}{}.tex", &path[..end], self.sheet)
    }

    /// A letter, or nothing when the font does not have it. The place of a letter in the table is its number in the code
    /// page for western Europe (C10).
    #[must_use]
    pub fn letter(&self, letter: char) -> Option<&Letter> {
        let code = if letter.is_ascii() {
            u8::try_from(letter).ok()?
        } else {
            let mut place = [0; 4];
            *encode_windows_1252(letter.encode_utf8(&mut place))?.first()?
        };
        // A blank that breaks no line is as wide as the usual one.
        let code = if code == 0xA0 { b' ' } else { code };
        self.letters.get(usize::from(code))?.as_ref()
    }

    /// The letters that it has, each with its number in the code page.
    pub fn letters(&self) -> impl Iterator<Item = (u8, &Letter)> {
        let letters = (0..=u8::MAX).zip(&self.letters);
        letters.filter_map(|(code, letter)| Some((code, letter.as_ref()?)))
    }
}

/// How far the letters stand below the upper end of the text. The top of a capital letter is at the upper end, and the
/// glow of a letter goes over it by as much as it goes over the lower end of a capital (C12).
fn baseline(letters: &[Option<Letter>], height: f32) -> f32 {
    let capital = letters[usize::from(b'H')].filter(Letter::is_seen);
    let baseline = capital.map(|capital| {
        let glow = (capital.size[1] - capital.above).max(0.0);
        capital.above - glow
    });
    // A font without that letter has none of the other capitals either.
    baseline
        .filter(|baseline| *baseline > 0.0)
        .unwrap_or(0.7 * height)
}
