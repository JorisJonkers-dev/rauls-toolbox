// SPDX-License-Identifier: GPL-3.0-only
//! The picture that a shape is made from, and why some pictures stay flat.

use std::fmt;

/// The largest width and height of a picture. It is that of the reader of textures.
pub const LARGEST: u32 = 16_384;

/// A picture of a plant, or the part of a picture that a card shows.
#[derive(Debug, Clone, Copy)]
pub struct Picture<'a> {
    /// How many pixels it is wide.
    pub width: u32,
    /// How many pixels it is high.
    pub height: u32,
    /// Four bytes for each pixel, from the top left: red, green, blue, and how solid it is.
    pub rgba: &'a [u8],
    /// The part that the card shows: left, top, right and bottom, each from 0 to 1. [`WHOLE`] is everything.
    pub part: [f32; 4],
    /// From which fourth byte on a pixel is drawn. Whoever has the model knows it, and 128 is a good guess.
    pub cutoff: u8,
}

/// All of a picture.
pub const WHOLE: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

impl<'a> Picture<'a> {
    /// All of a picture, in which a pixel is seen when it is half solid.
    #[must_use]
    pub const fn new(width: u32, height: u32, rgba: &'a [u8]) -> Self {
        Self {
            width,
            height,
            rgba,
            part: WHOLE,
            cutoff: 128,
        }
    }

    /// The same picture, of which a card shows this part.
    #[must_use]
    pub const fn part(self, part: [f32; 4]) -> Self {
        Self { part, ..self }
    }

    pub(crate) fn check(&self) -> Result<(), Reason> {
        let pixels = u64::from(self.width) * u64::from(self.height);
        let has_size = (1..=LARGEST).contains(&self.width) && (1..=LARGEST).contains(&self.height);
        if !has_size || u64::try_from(self.rgba.len()) != Ok(pixels * 4) {
            return Err(Reason::BrokenPicture);
        }
        let [left, top, right, bottom] = self.part;
        let is_within = |side: f32| (0.0..=1.0).contains(&side);
        if !self.part.into_iter().all(is_within) || left >= right || top >= bottom {
            return Err(Reason::BrokenPicture);
        }
        Ok(())
    }
}

/// Why a picture keeps its cards.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Reason {
    /// The pixels do not fit to the width and the height, or the part is no part.
    BrokenPicture,
    /// The card has no width or no height, or one that no card can have, or is more than 32 times as long as wide.
    BrokenSize,
    /// No pixel is solid enough to be seen.
    NothingToSee,
    /// No pixel can be seen through.
    NothingSeeThrough,
    /// All that is seen is one block, such as a sign or a hedge that was cut.
    OneBlock,
    /// It has more blades than [`crate::tuft::MOST_FOUND`], or as many loose pieces.
    TooManyBlades,
    /// The blades that were found do not cover the picture.
    OutlineLost,
    /// The picture of the leaves of a tree has nothing to see, or was not given.
    NoLeaves,
}

impl fmt::Display for Reason {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str(match self {
            Self::BrokenPicture => "the picture does not have the size that it says",
            Self::BrokenSize => "the card has no usable size",
            Self::NothingToSee => "nothing in the picture can be seen",
            Self::NothingSeeThrough => "the picture has no see-through pixels",
            Self::OneBlock => "the picture is one block and has no blades",
            Self::TooManyBlades => "the picture has too many blades",
            Self::OutlineLost => "the blades would not cover the picture",
            Self::NoLeaves => "the tree has no picture of its leaves",
        })
    }
}

impl std::error::Error for Reason {}
