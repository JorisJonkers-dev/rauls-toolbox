// SPDX-License-Identifier: GPL-3.0-only

//! Runs compiled scripts.
//!
//! [`run`] goes through the [`Plan`] of a script, one step after the other, and reaches everything else through a
//! [`Host`]. It has no clock, no file and no state of its own, and it uses no function whose result differs between
//! machines, so the same script on the same state does the same everywhere.
//!
//! The rules of the language are in [`rules`], one function for each, with the claim that it follows. A script that
//! cannot go on stops where it is and says [`Why`]; that is no error of the simulation.

mod held;
mod host;
mod plan;
pub mod rules;
mod run;
#[cfg(test)]
mod tests;
mod why;

pub use held::Held;
pub use host::Host;
pub use plan::Plan;
pub use run::{Limits, Ran, Stop, run, run_result};
pub use why::{NoProgram, Why};
