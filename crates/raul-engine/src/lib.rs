// SPDX-License-Identifier: GPL-3.0-only

//! One trait for every engine that Raul can start.
//!
//! An engine is a program ([`nvplay_contract`]). An [`EngineAdapter`] starts one, hands it the launch
//! plan and tells what came of it. No rule about mods or load order is in an adapter: the plan holds
//! what was decided. [`Answer`] reads the event stream of a program, for the adapters to share.

#![forbid(unsafe_code)]

mod answer;
mod error;
mod fit;

use nvbase_jobs::{CancelToken, ProgressSink};
use nvplay_contract::describe::Description;
use nvplay_contract::events::Event;
use nvplay_contract::plan::LaunchPlan;

pub use answer::Answer;
pub use error::EngineError;
pub use fit::{original, too_many_plugins};

/// How a verb ended that did not fail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ended {
    /// It did what was asked. A game was played until the player quit.
    Done,
    /// It ended because Raul asked for it.
    Stopped,
}

/// One engine that Raul can start.
pub trait EngineAdapter: Send + Sync {
    /// What the engine says about itself.
    ///
    /// # Errors
    ///
    /// Returns [`EngineError`] when the program does not start or its answer cannot be read.
    fn describe(&self) -> Result<Description, EngineError>;

    /// Compares `plan` with what is on disk, without starting the game.
    ///
    /// # Errors
    ///
    /// Returns [`EngineError`] with the reasons of the engine when the game would not start.
    fn check(
        &self,
        plan: &LaunchPlan,
        progress: &mut dyn ProgressSink<Event>,
        cancel: &CancelToken,
    ) -> Result<Ended, EngineError>;

    /// Starts the game from `plan` and waits until it ends.
    ///
    /// # Errors
    ///
    /// Returns [`EngineError`] when the game does not start or ends in another way than by the player
    /// or by `cancel`.
    fn play(
        &self,
        plan: &LaunchPlan,
        progress: &mut dyn ProgressSink<Event>,
        cancel: &CancelToken,
    ) -> Result<Ended, EngineError>;
}
