// SPDX-License-Identifier: GPL-3.0-only

//! The sizes of a texture that are needed, and the budget in bytes they are held to.
//!
//! Why here: `docs/architecture.md` keeps the rule a picture system applies in
//! `nvsim` and lets the system only move values between the simulation and the graphics library, so the rule
//! lives in this crate and not in the engine's render crate; this crate is the one for what only looks. The rule
//! is pure — [need] says how large a size a thing needs from how it is seen and bands that need, [aim] gives
//! the size each texture in sight should hold under a limit in bytes as a pure function of the needs, and
//! [steps] brings what is held nearer to the aim, step by step — and its state is a plain value the caller
//! owns. The crate has no store, and nothing here is in a hash or in a save.
//!
//! Nothing outside this crate calls it yet: no setting names it and no system reads it.

mod aim;
mod need;
mod plan;
mod steps;

use nvsim_core::FormKinds;

pub use aim::{Aim, BadChain, Chain, Level, MAX_SIZE, TextureId, Wanted, aim};
pub use need::{BAND, Setting, Sight, banded_need, needed_size};
pub use plan::{Change, LoadId, Plan, Planned, ThingId};
pub use steps::{Budget, RETRY_STEPS};

/// Adds the forms of this kind: there are none, because the rule reads no records. The build calls it.
pub const fn register(_: &mut FormKinds) {}
