// SPDX-License-Identifier: GPL-3.0-only

//! The input of the player.
//!
//! A device tells [`RawInput`]. The [`InputMap`] says which key does which action, from the
//! [`ActionDef`]s that the crates of the engine and the mods declare and from what the player chose,
//! which is a setting of the player for every action. What a key does depends on the
//! [`InputContext`].

#![forbid(unsafe_code)]

mod action;
mod control;
mod map;

pub use action::{ActionDef, ActionDefs, ActionId, InputContext, NotAnAction};
pub use control::{
    ActionKind, Binding, Control, Device, NotABinding, RawInput, Side, read_bindings,
    write_bindings,
};
pub use map::{Conflict, InputMap, NotBound};
