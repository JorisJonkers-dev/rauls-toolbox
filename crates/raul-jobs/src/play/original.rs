// SPDX-License-Identifier: GPL-3.0-only

//! The game's own engine as an engine of Raul. It speaks no contract, so what is started is worked out by the run plan
//! of `nvmod`: the game itself on Windows, and the game through Proton elsewhere.

use std::sync::Arc;

use nvbase_jobs::{CancelToken, FailureKind, Outcome, ProgressSink};
use nvplay_contract::describe::Description;
use nvplay_contract::events::{Event, Level};
use nvplay_contract::plan::LaunchPlan;
use nvplay_contract::protocol::Verb;
use raul_engine::{Ended, EngineAdapter, EngineError};

use crate::seams::{Program, Programs};

/// The original engine, started as `program`.
pub(super) struct Original {
    pub programs: Arc<dyn Programs>,
    pub program: Program,
}

impl EngineAdapter for Original {
    fn describe(&self) -> Result<Description, EngineError> {
        // The version of the game says nothing about what Raul can do with it.
        Ok(raul_engine::original("unknown"))
    }

    fn check(
        &self,
        _: &LaunchPlan,
        _: &mut dyn ProgressSink<Event>,
        _: &CancelToken,
    ) -> Result<Ended, EngineError> {
        Err(EngineError::Lacks(Verb::Check))
    }

    /// Starts the game. It reads its own files where they are, so nothing of the launch plan is handed over.
    fn play(
        &self,
        _: &LaunchPlan,
        progress: &mut dyn ProgressSink<Event>,
        cancel: &CancelToken,
    ) -> Result<Ended, EngineError> {
        let mut line = |line: &str| {
            progress.report(&Event::Log {
                level: Level::Debug,
                message: line.to_owned(),
            });
        };
        match self.programs.run(&self.program, &mut line, cancel) {
            Outcome::Completed(0) => Ok(Ended::Done),
            Outcome::Completed(code) => Err(EngineError::Crashed(format!(
                "it ended with the exit code {code}"
            ))),
            Outcome::Cancelled => Ok(Ended::Stopped),
            Outcome::Failed(failure) if failure.kind == FailureKind::Refused => {
                Err(EngineError::DidNotRun(failure.summary))
            }
            Outcome::Failed(failure) => Err(EngineError::Failed(vec![failure.summary])),
        }
    }
}
