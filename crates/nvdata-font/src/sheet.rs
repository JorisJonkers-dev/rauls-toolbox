// SPDX-License-Identifier: GPL-3.0-only

//! The picture with the letters of a font.

use std::fmt;

/// The two numbers before the pixels (C13).
const HEAD: usize = 8;
/// The longest side that is read. It is a limit of this reader; the sheets of the games are 256 or 512 pixels wide.
const MOST: u32 = 8192;

/// What is wrong with a sheet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SheetProblem {
    /// It ends before its pixels do.
    Short {
        /// How many bytes it has.
        has: usize,
        /// How many it would have.
        needs: usize,
    },
    /// A side is 0 or longer than what is read.
    Size {
        /// How wide it says that it is.
        width: u32,
        /// How high it says that it is.
        height: u32,
    },
}

impl std::error::Error for SheetProblem {}

impl fmt::Display for SheetProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Short { has, needs } => write!(f, "it has {has} bytes and needs {needs}"),
            Self::Size { width, height } => {
                write!(f, "{width} by {height} pixels is no size of a picture")
            }
        }
    }
}

/// The picture with the letters: red, green, blue and how solid it is, a byte for each, line by line from the top (C13).
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Sheet<'a> {
    /// How wide it is, in pixels.
    pub width: u32,
    /// How high it is, in pixels.
    pub height: u32,
    /// Four bytes for each pixel.
    pub pixels: &'a [u8],
}

impl fmt::Debug for Sheet<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Sheet({} by {})", self.width, self.height)
    }
}

impl<'a> Sheet<'a> {
    /// Reads a sheet.
    ///
    /// # Errors
    ///
    /// Its size is none, or it has fewer bytes than its size asks for. More bytes do not matter.
    pub fn read(bytes: &'a [u8]) -> Result<Self, SheetProblem> {
        let has = bytes.len();
        let (head, pixels) = bytes
            .split_first_chunk::<HEAD>()
            .ok_or(SheetProblem::Short { has, needs: HEAD })?;
        let [w0, w1, w2, w3, h0, h1, h2, h3] = *head;
        let width = u32::from_le_bytes([w0, w1, w2, w3]);
        let height = u32::from_le_bytes([h0, h1, h2, h3]);
        let is_size = |side: u32| (1..=MOST).contains(&side);
        if !(is_size(width) && is_size(height)) {
            return Err(SheetProblem::Size { width, height });
        }
        let needs = width as usize * height as usize * 4;
        let pixels = pixels.get(..needs).ok_or(SheetProblem::Short {
            has,
            needs: HEAD + needs,
        })?;
        Ok(Self {
            width,
            height,
            pixels,
        })
    }

    /// The pixels, where one that is not seen has the colour of those that are beside it. When a letter is drawn larger or
    /// smaller, its edge is mixed with what is beside it, and black pixels that nobody sees would make that edge dark.
    #[must_use]
    pub fn without_dark_edges(&self) -> Vec<u8> {
        let mut pixels = self.pixels.to_vec();
        let line = self.width as usize * 4;
        for at in (0..pixels.len()).step_by(4) {
            if self.pixels[at + 3] != 0 {
                continue;
            }
            let across = at % line;
            let around = [
                (across >= 4).then(|| at - 4),
                (across + 4 < line).then_some(at + 4),
                at.checked_sub(line),
                (at + line < pixels.len()).then_some(at + line),
            ];
            let seen = around
                .into_iter()
                .flatten()
                .filter(|at| self.pixels[at + 3] != 0);
            let brightest = seen.max_by_key(|at| self.pixels[*at]);
            if let Some(from) = brightest {
                pixels[at..at + 3].copy_from_slice(&self.pixels[from..from + 3]);
            }
        }
        pixels
    }
}
