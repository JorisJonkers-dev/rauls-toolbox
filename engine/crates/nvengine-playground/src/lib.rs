// SPDX-License-Identifier: GPL-3.0-only

//! A small made-up world in which the author of a code mod plays it, without the game and without a window.
//!
//! A [`Playground`] is one room with a mod in it. The room comes from a plugin that a generator makes, which the readers
//! of the game read, and the mod runs in the host of the engine with the limits that a player has. A test places a
//! thing, uses it, lets ticks pass and asks what came out:
//!
//! ```
//! use nvengine_playground::Playground;
//!
//! let mut w = Playground::without_mod();
//! let lamp = w.place("lamp", &[("radius", 100.0)]);
//! w.call("SetRadius", &[lamp.into(), 150.0.into()]);
//! w.tick();
//! w.call("GetRadius", &[lamp.into()]).equals(150.0);
//! ```
//!
//! Nothing here asks for the time or for chance, so a test gives the same on every machine.

#![forbid(unsafe_code)]

mod around;
mod came;
mod compare;
mod event;
mod moment;
mod native;
mod playground;
mod scene;
mod tested;
mod things;
mod values;
mod world;

pub use came::Came;
pub use compare::{Comparison, Difference, Differs, Late, compare, compare_twins};
pub use nvengine_codemod::{Limits, ModRuntime, Usage};
pub use nvengine_codemod_wasm::WasmRuntime;
pub use nvengine_modsdk::guest::{FormId, Value};
pub use playground::{Message, Playground};
pub use scene::Scene;
pub use tested::{Tested, run_tests};
