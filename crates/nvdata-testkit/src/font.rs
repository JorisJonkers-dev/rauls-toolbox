// SPDX-License-Identifier: GPL-3.0-only

//! Made-up fonts: the table of the letters and the picture with them.
//!
//! No letter looks like one. Each is a plain block with a soft edge, as wide as its number says, so a test knows how wide
//! a text has to be, and whoever looks at a picture sees where the letters stand.

/// The first and the last letter that a font has by default: those of the English keyboard.
const FIRST: u8 = b' ';
const LAST: u8 = b'~';
/// The numbers before the letters, and how long the name of the picture can be.
const NAME: usize = 284;

/// A font that is not made yet. Lengths are in pixels.
#[derive(Debug, Clone)]
pub struct FontMaker {
    /// The name of the picture, without its ending.
    pub name: String,
    /// The number that the file has for the height of a line.
    pub height: f32,
    /// How high a capital is, without its soft edge.
    pub capital: u8,
    /// How wide the soft edge around a letter is. The next letter begins in it.
    pub edge: u8,
    /// The letters that the font has.
    pub letters: Vec<u8>,
}

impl FontMaker {
    /// A font with the letters of the English keyboard.
    #[must_use]
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            height: 24.0,
            capital: 16,
            edge: 3,
            letters: (FIRST..=LAST).collect(),
        }
    }

    /// How far a text goes on with a letter.
    #[must_use]
    pub fn advance(letter: u8) -> u8 {
        if letter == b' ' { 7 } else { 8 + letter % 5 }
    }

    /// The table with the letters, as a file.
    #[must_use]
    pub fn table(&self) -> Vec<u8> {
        let mut file = Vec::new();
        file.extend_from_slice(&self.height.to_le_bytes());
        file.extend_from_slice(&1_u32.to_le_bytes());
        file.extend_from_slice(&1_u32.to_le_bytes());
        let mut name = self.name.clone().into_bytes();
        name.resize(NAME, 0);
        file.extend_from_slice(&name);
        let side = f32::from(self.side());
        for letter in 0..=u8::MAX {
            let mut numbers = [0.0_f32; 14];
            if self.letters.contains(&letter) {
                let edge = f32::from(self.edge);
                let advance = f32::from(Self::advance(letter));
                if letter == b' ' {
                    numbers[12] = advance;
                } else {
                    let [left, top] = self.place(letter).map(f32::from);
                    let (width, height) =
                        (advance + 2.0 * edge, f32::from(self.capital) + 2.0 * edge);
                    let [left, top, right, bottom] =
                        [left, top, left + width, top + height].map(|at| at / side);
                    numbers[1..9]
                        .copy_from_slice(&[left, top, right, top, left, bottom, right, bottom]);
                    numbers[9..].copy_from_slice(&[
                        width,
                        height,
                        -edge,
                        -edge,
                        f32::from(self.capital) + edge,
                    ]);
                }
            }
            file.extend(numbers.iter().flat_map(|number| number.to_le_bytes()));
        }
        file
    }

    /// The picture with the letters, as a file.
    #[must_use]
    pub fn sheet(&self) -> Vec<u8> {
        let side = usize::from(self.side());
        let mut pixels = vec![0; side * side * 4];
        for &letter in self.letters.iter().filter(|letter| **letter != b' ') {
            let [left, top] = self.place(letter).map(usize::from);
            let edge = usize::from(self.edge);
            // The next letter begins where this one ends, so a block leaves its last pixel free.
            let block = [
                edge + usize::from(Self::advance(letter)) - 2,
                edge + usize::from(self.capital) - 1,
            ];
            for y in 0..=block[1] + edge {
                for x in 0..=block[0] + edge {
                    let away = |at: usize, last: usize| {
                        edge.saturating_sub(at).max(at.saturating_sub(last))
                    };
                    let away = away(x, block[0]).max(away(y, block[1]));
                    let solid = if away == 0 {
                        255
                    } else {
                        120 * (edge + 1 - away) / (edge + 1)
                    };
                    let solid = u8::try_from(solid).unwrap_or(u8::MAX);
                    let light = if away == 0 { 255 } else { 200 };
                    let at = ((top + y) * side + left + x) * 4;
                    pixels[at..at + 4].copy_from_slice(&[light, light, light, solid]);
                }
            }
        }
        let side = u32::from(self.side()).to_le_bytes();
        [&side[..], &side[..], &pixels].concat()
    }

    /// How wide and how high the picture is: 16 letters stand beside each other, in 16 lines.
    const fn side(&self) -> u16 {
        let (letter, line) = (
            12 + 2 * self.edge as u16,
            self.capital as u16 + 2 * self.edge as u16,
        );
        let longer = if letter > line { letter } else { line };
        (16 * longer).next_power_of_two()
    }

    /// The left and the upper end of a letter in the picture.
    const fn place(&self, letter: u8) -> [u16; 2] {
        let cell = self.side() / 16;
        [(letter % 16) as u16 * cell, (letter / 16) as u16 * cell]
    }
}

#[cfg(test)]
mod tests {
    use super::{FontMaker, NAME};

    /// The fourteen numbers of a letter in the table. Twelve bytes of numbers and the name come before the letters, and a
    /// letter has fourteen numbers of four bytes.
    fn numbers(table: &[u8], letter: u8) -> [f32; 14] {
        let at = 12 + NAME + usize::from(letter) * 14 * 4;
        let mut all = [0.0; 14];
        let (chunks, _) = table[at..at + 14 * 4].as_chunks::<4>();
        for (number, bytes) in all.iter_mut().zip(chunks) {
            *number = f32::from_le_bytes(*bytes);
        }
        all
    }

    /// What the picture has at (x, y) of a letter that stands in the cell at (left, top).
    fn pixel(sheet: &[u8], (left, top): (usize, usize), (x, y): (usize, usize)) -> [u8; 4] {
        let at = 8 + ((top + y) * 512 + left + x) * 4;
        sheet[at..at + 4].try_into().unwrap()
    }

    #[test]
    fn the_two_files_are_as_long_as_those_of_a_game() {
        let font = FontMaker::new("made_up");
        assert_eq!(font.table().len(), 14_632);
        let side = 512_usize;
        assert_eq!(font.sheet().len(), 8 + side * side * 4);
        assert_eq!(font.sheet()[..8], [0, 2, 0, 0, 0, 2, 0, 0]);
    }

    #[test]
    fn a_letter_in_the_table_takes_the_room_that_it_is_drawn_in() {
        let font = FontMaker::new("made_up");
        let table = font.table();
        // 'A' is 65: 8 + 65 % 5 = 8 wide, and stands in the second column of the fifth line of sixteen cells of 32 pixels.
        let a = numbers(&table, b'A');
        assert_eq!(a[..1], [0.0]);
        assert_eq!(
            a[1..9],
            [
                32.0 / 512.0,
                128.0 / 512.0,
                46.0 / 512.0,
                128.0 / 512.0,
                32.0 / 512.0,
                150.0 / 512.0,
                46.0 / 512.0,
                150.0 / 512.0
            ]
        );
        // 8 + 2 * 3 wide and 16 + 2 * 3 high, 3 before and after it, and a capital stands 16 + 3 above the line.
        assert_eq!(a[9..], [14.0, 22.0, -3.0, -3.0, 19.0]);
        // A blank takes 7 and has no picture.
        assert_eq!(
            numbers(&table, b' '),
            [
                0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 7.0, 0.0
            ]
        );
        // A letter that the font does not have takes nothing.
        assert_eq!(numbers(&table, 0xE9), [0.0; 14]);
    }

    #[test]
    fn a_letter_in_the_picture_is_a_block_with_a_soft_edge() {
        let font = FontMaker::new("made_up");
        let sheet = font.sheet();
        // 'A' stands at (32, 128) and is 8 wide. Its block goes from 3 to 3 + 8 - 2 = 9 and from 3 to 3 + 16 - 1 = 18. One
        // pixel further out is one away from the block, two are two away, three are three away: the further, the weaker.
        let a = |x, y| pixel(&sheet, (32, 128), (x, y));
        assert_eq!(a(3, 3), [255; 4], "the first pixel of the block");
        assert_eq!(a(9, 18), [255; 4], "the last pixel of the block");
        assert_eq!(a(10, 18), [200, 200, 200, 90]);
        assert_eq!(a(2, 2), [200, 200, 200, 90]);
        assert_eq!(a(1, 1), [200, 200, 200, 60]);
        assert_eq!(a(0, 0), [200, 200, 200, 30], "the outermost corner");
        assert_eq!(a(12, 21), [200, 200, 200, 30]);
        assert_eq!(a(13, 21), [0; 4], "nothing is drawn beyond the soft edge");
        // Below the block the soft edge goes on as far as beside it: one pixel down is one away, and four down is beyond it.
        assert_eq!(a(3, 19), [200, 200, 200, 90]);
        assert_eq!(a(3, 22), [0; 4]);
        // 'B' stands at (64, 128) and is 9 wide: its block is one pixel wider.
        let b = |x, y| pixel(&sheet, (64, 128), (x, y));
        assert_eq!(b(10, 9), [255; 4]);
        assert_eq!(b(11, 9), [200, 200, 200, 90]);
        // Nothing is drawn for a letter that the font does not have.
        assert_eq!(pixel(&sheet, (288, 448), (0, 0)), [0; 4]);
    }
}
