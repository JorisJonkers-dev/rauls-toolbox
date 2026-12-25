// SPDX-License-Identifier: GPL-3.0-only

//! Every menu as one tree of parts.
//!
//! Everything on the screen that is not the world goes this way: the menus of the engine, those of
//! mods and later the menu files of mods. An owner describes a menu as a [`UiModel`], a list of parts
//! with a name each, and [`UiTree::check`] refuses what is none, with the reason.
//!
//! This crate knows no engine and no device, and it reads and writes nothing.

#![forbid(unsafe_code)]

mod model;
pub mod parts;
mod tree;
mod value;

pub use model::{
    Branch, MenuId, Node, NodeId, NodeKind, Owner, PlayerId, UiAction, UiChange, UiModel, UiPatch,
    UiRequest,
};
pub use parts::{Kind, Look};
pub use tree::{Limits, Part, UiProblem, UiTree};
pub use value::{Value, Values};
