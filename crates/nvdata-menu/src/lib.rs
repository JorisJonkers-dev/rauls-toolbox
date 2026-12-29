// SPDX-License-Identifier: GPL-3.0-only

//! The menu files of Fallout: New Vegas and Fallout 3 as documents.
//!
//! Bytes go in and a [`MenuDoc`] comes out: the elements in the order of the file, the attributes that the format has,
//! what stands in each element, and the line of each. The files that a menu puts into itself come through the seam
//! [`Includes`], so nothing here opens a file. What the values mean and how they follow each other is in `nvsim-menu`.
//!
//! The claims about the format are in `specs/menus/menu-files.md`; a `C` with a number in a comment is one of them. The
//! README says for each fault of a file whether the file is refused, a part is left out or the reading goes on.

#![forbid(unsafe_code)]

mod count;
mod doc;
mod limits;
mod names;
mod problem;
mod read;
mod scan;
mod source;

pub use count::{Inventory, NameUse, NamedFile, Role, SourceForm};
pub use doc::{Added, Content, Element, FileOfMenu, Kind, MenuDoc, number};
pub use limits::Limits;
pub use names::{Object, Operator, TRAITS, WORDS};
pub use problem::{Fault, MenuProblem, Note, Why};
pub use read::{Includes, More, NoIncludes, Opened, Place};
pub use source::Source;

/// The text of a file that was written by hand: UTF-8, or the letters of the game's time.
#[must_use]
pub fn text_of(bytes: &[u8]) -> String {
    nvdata_text::decode(bytes)
}
