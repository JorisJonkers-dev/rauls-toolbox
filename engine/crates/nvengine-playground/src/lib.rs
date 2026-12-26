// SPDX-License-Identifier: GPL-3.0-only

//! A small made-up world in which the author of a code mod plays it, without the game and without a window.
//!
//! A [`Playground`] is one room with a mod in it. The room comes from a plugin that a generator makes, which the readers
//! of the game read, and the mod runs in the host of the engine with the limits that a player has. A test places a
//! thing, uses it and lets ticks pass:
//!
//! ```
//! use nvengine_playground::Playground;
//!
//! let mut w = Playground::without_mod();
//! let lamp = w.place("lamp", &[("radius", 100.0)]);
//! w.activate(lamp);
//! w.tick();
//! assert_eq!(w.now(), 1);
//! ```
//!
//! Nothing here asks for the time or for chance, so a test gives the same on every machine.

#![forbid(unsafe_code)]

mod around;
mod event;
mod native;
mod playground;
mod scene;
mod things;
mod values;
mod world;

pub use nvengine_codemod::{Limits, Usage};
pub use nvengine_modsdk::guest::{FormId, Value};
pub use playground::{Message, Playground};
pub use scene::Scene;
