// SPDX-License-Identifier: GPL-3.0-only

//! The tiles of a menu of Fallout: New Vegas or Fallout 3, made from its file.
//!
//! A [`TileTree`] is built from a document of `nvdata-menu`. Its traits follow each other as the file says; the program
//! and scripts set values, rows come from templates and go again, and [`TileTree::settle`] works out what depends on a
//! change and which tiles look different then. Nothing here draws, opens a file, asks for the time or belongs to the
//! simulation: a tree is what one player sees.
//!
//! The claims about the games are in `specs/menus/menu-files.md`; a `C` with a number in a comment is one of them, and
//! the README lists where each is built and what is a guess.

#![forbid(unsafe_code)]

pub mod join;
mod link;
mod look;
mod names;
mod path;
mod pattern;
mod pointer;
mod settle;
mod tree;
mod value;

pub use look::{Justify, Picture, Rect, Seen, Tint, What, Words, Zoom};
pub use pointer::{Click, MenuTraits};
pub use settle::Settled;
pub use tree::{Setup, TileId, TileTree, TreeLimits, TreeProblem};
pub use value::{Value, Word};

#[cfg(test)]
mod tests;
