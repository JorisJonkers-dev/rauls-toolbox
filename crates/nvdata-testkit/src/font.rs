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
    use super::FontMaker;

    #[test]
    fn the_two_files_are_as_long_as_those_of_a_game() {
        let font = FontMaker::new("made_up");
        assert_eq!(font.table().len(), 14_632);
        let side = 512_usize;
        assert_eq!(font.sheet().len(), 8 + side * side * 4);
        assert_eq!(font.sheet()[..8], [0, 2, 0, 0, 0, 2, 0, 0]);
    }
}
