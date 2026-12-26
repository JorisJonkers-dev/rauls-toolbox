// SPDX-License-Identifier: GPL-3.0-only

//! Worn, realistic materials made by code: the colour, the bumps and the shine of walls, roads, metal and cloth, as
//! pictures that go on on the other side without a seam.
//!
//! ```
//! use nvdev_materials::{Kind, Order};
//!
//! let pictures = Order::new(Kind::PaintedBoards)
//!     .wear(0.7)
//!     .seed(3)
//!     .colour([188, 205, 196])
//!     .size(64)
//!     .make();
//! let files = pictures.files("textures\\town");
//! assert_eq!(files[1].0, "textures\\town\\painted-boards_n.dds");
//! ```
//!
//! [`Kind::ALL`] lists the materials, and [`Kind::facts`] says how many metres a tile covers. The same order gives the same
//! bytes on every system and with any number of cores.

#![forbid(unsafe_code)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    reason = "a picture has 4096 pixels a side at most, and what becomes a pixel is held between 0 and 255 before"
)]

mod grid;
mod kind;
mod line;
mod make;
mod noise;
mod number;
mod surface;
mod wear;
mod wood;

use nvdata_dds::{EncodeOptions, Filter, Format, Image, Quality, encode_with_threads};

pub use kind::{Facts, Group, Kind, Repeats, Through};
pub use nvdata_dds;

/// The sizes a picture can have, along its longer side.
pub const SIZES: std::ops::RangeInclusive<u32> = 16..=4096;

/// What somebody asks for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Order {
    kind: Kind,
    wear: f32,
    seed: u32,
    size: u32,
    colour: [u8; 3],
}

impl Order {
    /// A material with half of the wear there is, 1024 pixels a side.
    #[must_use]
    pub const fn new(kind: Kind) -> Self {
        Self {
            kind,
            wear: 0.5,
            seed: 1,
            size: 1024,
            colour: kind.facts().colour,
        }
    }

    /// How worn it is: 0 is cared for but old, 0.5 is what most of a town looks like, and 1 is a ruin.
    #[must_use]
    pub const fn wear(self, wear: f32) -> Self {
        Self {
            wear: wear.clamp(0.0, 1.0),
            ..self
        }
    }

    /// Another seed gives other cracks, stains and boards of the same material.
    #[must_use]
    pub const fn seed(self, seed: u32) -> Self {
        Self { seed, ..self }
    }

    /// The pixels along the longer side, a power of two.
    ///
    /// # Panics
    /// If it is no power of two or not one of [`SIZES`].
    #[must_use]
    pub const fn size(self, size: u32) -> Self {
        assert!(size.is_power_of_two() && size >= *SIZES.start() && size <= *SIZES.end());
        Self { size, ..self }
    }

    /// The colour of the paint, the cloth, the brick or the line, as a screen has it, before weather and dirt.
    #[must_use]
    pub const fn colour(self, colour: [u8; 3]) -> Self {
        Self { colour, ..self }
    }

    /// Makes the pictures. It uses all cores.
    #[must_use]
    pub fn make(&self) -> Pictures {
        make::surface(self).pictures(self.kind)
    }
}

/// The pictures of a material in its own colour: `Order` with everything named.
#[must_use]
pub fn make(kind: Kind, wear: f32, seed: u32, size: u32) -> Pictures {
    Order::new(kind).wear(wear).seed(seed).size(size).make()
}

/// The pictures of a material.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pictures {
    /// What it is.
    pub kind: Kind,
    /// The colours for a screen. What the alpha is for says [`Facts::through`].
    pub colour: Image,
    /// Where each spot faces: red to the right and green down in the picture, blue out of it, from -1 at 0 to 1 at 255.
    /// The alpha says how strongly it shines.
    pub bumps: Image,
}

impl Pictures {
    /// The file of the colours with all smaller sizes: BC1 without an alpha, and BC3 with one.
    #[must_use]
    pub fn colour_file(&self) -> Vec<u8> {
        file(
            &self.colour,
            match self.kind.facts().through {
                Through::No => Format::Bc1,
                Through::Holes | Through::Mixed => Format::Bc3,
            },
        )
    }

    /// The file of the bumps with the shine, and all smaller sizes: BC3.
    #[must_use]
    pub fn bumps_file(&self) -> Vec<u8> {
        file(&self.bumps, Format::Bc3)
    }

    /// Both files with their paths in a folder of the game: the name of the material, and the same with `_n` for the
    /// bumps.
    #[must_use]
    pub fn files(&self, folder: &str) -> [(String, Vec<u8>); 2] {
        let name = self.kind.facts().name;
        let path = |end: &str| format!("{folder}\\{name}{end}.dds");
        [
            (path(""), self.colour_file()),
            (path("_n"), self.bumps_file()),
        ]
    }
}

fn file(image: &Image, format: Format) -> Vec<u8> {
    let options = EncodeOptions {
        format,
        mips: true,
        filter: Filter::Box,
        quality: Quality::Normal,
    };
    let threads = rayon::current_num_threads();
    encode_with_threads(image, &options, threads).expect("an image has a size that a file can have")
}
