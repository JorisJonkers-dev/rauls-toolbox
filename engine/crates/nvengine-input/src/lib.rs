// SPDX-License-Identifier: GPL-3.0-only

//! The input of the player.
//!
//! A device tells [`RawInput`]. The [`InputMap`] says which key does which action, from the
//! [`ActionDef`]s that the crates of the engine and the mods declare and from what the player chose,
//! which is a setting of the player for every action. What a key does depends on the
//! [`InputContext`].
//!
//! The [`InputBridge`] is the one place where that becomes a command for the simulation or a
//! [`MenuStep`].
//!
//! What a menu and a field need beside that is in [`Hands`]: what is written, and what the mouse does there.
//!
//! In the app the [`Controls`] are a resource. [`InputPlugins`] is this crate's one plugin group.

#![forbid(unsafe_code)]

mod action;
mod bridge;
mod control;
mod devices;
mod grants;
mod hands;
mod held;
mod map;
mod menu;
mod plugin;

pub use action::{ActionDef, ActionDefs, ActionId, InputContext, NotAnAction};
pub use bridge::{Act, Gives, InputBridge, MenuStep, Way};
pub use control::{
    ActionKind, Binding, Control, Device, NotABinding, RawInput, Side, read_bindings,
    write_bindings,
};
pub use grants::grant_here;
pub use hands::{Hands, HandsPlugin, Pointed, Typed};
pub use held::{ActionChange, InputChange};
pub use map::{Conflict, InputMap, NotBound};
pub use menu::menu_actions;
pub use plugin::{
    Acts, Controls, ControlsPlugin, InputPlugins, MenuSteps, Recording, declare_actions, send,
};
