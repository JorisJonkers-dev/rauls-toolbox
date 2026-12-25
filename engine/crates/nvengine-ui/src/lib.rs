// SPDX-License-Identifier: GPL-3.0-only

//! Every menu as one tree of parts.
//!
//! Everything on the screen that is not the world goes this way: the menus of the engine, those of
//! mods and later the menu files of mods. An owner describes a menu as a [`UiModel`], a list of parts
//! with a name each, and asks for it with a [`UiRequest`]. [`UiTree::check`] refuses what is none, with
//! the reason. The [`UiHost`] knows what is open and what has the focus, moves it, and gives back what
//! the player did as [`UiAnswer`]s. A [`UiRenderer`] shows it.
//!
//! So how large it is, the way of a controller and what a screen reader says are the same for all of
//! them, and no owner of a menu does anything for it.
//!
//! This crate knows no engine and no device, and it reads and writes nothing. [`PlainText`] shows a
//! menu as text.

#![forbid(unsafe_code)]

mod host;
mod keyboard;
mod model;
pub mod parts;
mod places;
mod plain;
mod renderer;
mod texts;
mod theme;
mod tree;
mod value;

pub use host::{Device, Did, UiAnswer, UiHost};
pub use model::{
    Branch, MenuId, Node, NodeId, NodeKind, Owner, PlayerId, UiAction, UiChange, UiModel, UiPatch,
    UiRequest,
};
pub use parts::{Kind, Look};
pub use places::{Direction, Places, Rect, Scroll};
pub use plain::{PlainText, spoken};
pub use renderer::{Shown, UiRenderer};
pub use texts::{ENGLISH, Texts};
pub use theme::{Colour, Theme};
pub use tree::{Limits, Part, UiProblem, UiTree};
pub use value::{Value, Values};
