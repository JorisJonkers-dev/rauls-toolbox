// SPDX-License-Identifier: GPL-3.0-only

//! The fonts of the original games, as plain values.
//!
//! A font is two files: a table that says where each letter stands and how much room it takes, and a picture with all
//! letters, the sheet. [`Font::read`] reads the first and [`Sheet::read`] the second. With a [`Font`] a text is measured
//! ([`Font::width`]), broken into lines ([`Font::lines`]) and set, letter by letter ([`Font::set`]).
//!
//! The layout comes from counts over the font files of both games, read as data: claims C1 to C14 of
//! `specs/menus/fonts.md`.

#![forbid(unsafe_code)]

mod font;
mod sheet;
mod write;

pub use font::{FILE_BYTES, Font, FontProblem, Letter, MOST_PIXELS};
pub use sheet::{Sheet, SheetProblem};
pub use write::{Line, Set};

#[cfg(test)]
mod tests;
