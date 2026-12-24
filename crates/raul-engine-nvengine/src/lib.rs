// SPDX-License-Identifier: GPL-3.0-only

//! Starts an engine program that speaks `nvplay-contract`, and passes the launch plan on as it is.

#![forbid(unsafe_code)]

use std::ffi::OsString;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use nvbase_jobs::{CancelToken, ProgressSink};
use nvplay_contract::describe::Description;
use nvplay_contract::events::Event;
use nvplay_contract::invoke::{Invocation, STOP_FILE};
use nvplay_contract::plan::LaunchPlan;
use nvplay_contract::protocol::Verb;
use raul_engine::{Answer, Ended, EngineAdapter, EngineError};
use raul_runner::{Call, Runner, STOP_GRACE, StopHandle, Streamed};

/// How often a running engine is looked at for a stop.
const LOOK_EVERY: Duration = Duration::from_millis(50);
/// How long `describe` may take.
const DESCRIBE: Duration = Duration::from_secs(30);
/// How long a player may play. It is only there because the runner needs a limit.
const FOREVER: Duration = Duration::from_hours(24 * 365);

/// An engine program that speaks the contract.
#[derive(Debug, Clone)]
pub struct ProgramEngine {
    program: PathBuf,
    work: PathBuf,
    /// How long a game may take to save and end after a stop.
    pub grace: Duration,
}

impl ProgramEngine {
    /// The engine at `program`. The launch plans go into the folder `work`, which is made when it is
    /// needed.
    #[must_use]
    pub const fn new(program: PathBuf, work: PathBuf) -> Self {
        Self {
            program,
            work,
            grace: Duration::from_secs(30),
        }
    }

    /// Starts the program and waits for its end. Gives how it ended, and whether `cancel` was passed on
    /// to it before.
    fn start(
        &self,
        invocation: &Invocation,
        timeout: Duration,
        cancel: &CancelToken,
        on_line: &mut dyn FnMut(&str),
    ) -> Result<(Streamed, bool), EngineError> {
        // A game without a stop file gets its time to save after the signal. Otherwise it had it before.
        let (stop_file, after_signal) = match invocation {
            Invocation::Play {
                stop_file: None, ..
            } => (None, self.grace),
            Invocation::Play { stop_file, .. } => (stop_file.as_deref(), STOP_GRACE),
            _ => (None, STOP_GRACE),
        };
        let runner = Runner {
            timeout,
            // A long game may say a lot, and that is no reason to end it.
            max_output: usize::MAX,
            ..Runner::default()
        }
        .inherit_all();
        let args: Vec<OsString> = invocation.args();
        let call = Call::new("engine", &self.program, &args);
        // The stop comes through `stop` only. The runner would hear the one of this thread itself,
        // and end the game before it could save.
        let _own = CancelToken::new().scope();
        let stop = StopHandle::new();
        let (over, ended) = mpsc::channel::<()>();
        thread::scope(|scope| {
            // It goes with this closure, also after a panic, and the thread below ends with it.
            let over = over;
            let stop = &stop;
            let passing = scope.spawn(move || pass_on(cancel, &ended, stop_file, self.grace, stop));
            let result = runner.run_streaming(&call, stop, after_signal, on_line);
            drop(over);
            let asked = passing.join().unwrap_or_default();
            result
                .map(|streamed| (streamed, asked))
                .map_err(|error| EngineError::DidNotRun(error.to_string()))
        })
    }

    /// Asks the engine what it is. `None` when `cancel` ended that.
    fn ask(&self, cancel: &CancelToken) -> Result<Option<Description>, EngineError> {
        let (answer, asked) = self.start(&Invocation::Describe, DESCRIBE, cancel, &mut |_| {})?;
        if asked {
            return Ok(None);
        }
        if answer.exit_code != Some(0) {
            // The words for a failed verb; there is no event stream here, so this always fails.
            let end = Answer::new(Verb::Describe).end(answer.exit_code, &answer.stderr);
            end?;
        }
        let description = Description::from_json(&answer.stdout)
            .map_err(|error| EngineError::Contract(error.to_string()))?;
        match description.problems().first() {
            Some(problem) => Err(EngineError::Contract(format!("{problem:?}"))),
            None => Ok(Some(description)),
        }
    }

    /// Runs a verb that takes a plan.
    fn with_plan(
        &self,
        verb: Verb,
        plan: &LaunchPlan,
        progress: &mut dyn ProgressSink<Event>,
        cancel: &CancelToken,
    ) -> Result<Ended, EngineError> {
        let Some(can) = self.ask(cancel)? else {
            return Ok(Ended::Stopped);
        };
        if !can.verbs.contains(&verb) {
            return Err(EngineError::Lacks(verb));
        }
        let folder = self
            .write(plan)
            .map_err(|error| EngineError::DidNotRun(format!("the launch plan: {error}")))?;
        let file = folder.path().join(PLAN);
        let stop_file = (verb == Verb::Play && can.capabilities.contains(STOP_FILE))
            .then(|| folder.path().join("stop"));
        let invocation = match verb {
            Verb::Play => Invocation::Play {
                plan: file,
                stop_file,
            },
            _ => Invocation::Check { plan: file },
        };
        let mut answer = Answer::new(verb);
        let on_line = &mut |line: &str| answer.line(line, progress);
        let (result, asked) = self.start(&invocation, FOREVER, cancel, on_line)?;
        let end = answer.end(result.exit_code, &result.stderr);
        // A signal ends an engine in any way. One that ends by itself after the stop file and says why
        // it failed is believed: the player has to know that the game was not saved.
        if asked && (result.stopped || end.is_ok()) {
            return Ok(Ended::Stopped);
        }
        end.map(|()| Ended::Done)
    }

    /// A new folder in the work folder with the plan in it. It goes when the value is dropped.
    fn write(&self, plan: &LaunchPlan) -> io::Result<tempfile::TempDir> {
        std::fs::create_dir_all(&self.work)?;
        let folder = tempfile::Builder::new()
            .prefix("engine-")
            .tempdir_in(&self.work)?;
        let mut file = std::fs::File::create_new(folder.path().join(PLAN))?;
        file.write_all(plan.to_json().as_bytes())?;
        Ok(folder)
    }
}

const PLAN: &str = "launch-plan.json";

/// Waits until the engine ended or the job was cancelled, and passes a cancel on: first with the stop
/// file, so that the game can save, and when that did not help through `stop`. Gives whether it did.
fn pass_on(
    cancel: &CancelToken,
    ended: &mpsc::Receiver<()>,
    stop_file: Option<&Path>,
    grace: Duration,
    stop: &StopHandle,
) -> bool {
    let over = |wait| ended.recv_timeout(wait) == Err(mpsc::RecvTimeoutError::Disconnected);
    while !cancel.is_cancelled() {
        if over(LOOK_EVERY) {
            return false;
        }
    }
    // It may have ended in the meantime, and then nobody stopped it.
    if over(Duration::ZERO) {
        return false;
    }
    if stop_file.is_some_and(|file| std::fs::write(file, "").is_ok()) && over(grace) {
        return true;
    }
    stop.request();
    true
}

impl EngineAdapter for ProgramEngine {
    fn describe(&self) -> Result<Description, EngineError> {
        // Nobody can cancel this one, so there is always an answer.
        self.ask(&CancelToken::new())?
            .ok_or_else(|| EngineError::DidNotRun("it was stopped".to_owned()))
    }

    fn check(
        &self,
        plan: &LaunchPlan,
        progress: &mut dyn ProgressSink<Event>,
        cancel: &CancelToken,
    ) -> Result<Ended, EngineError> {
        self.with_plan(Verb::Check, plan, progress, cancel)
    }

    fn play(
        &self,
        plan: &LaunchPlan,
        progress: &mut dyn ProgressSink<Event>,
        cancel: &CancelToken,
    ) -> Result<Ended, EngineError> {
        self.with_plan(Verb::Play, plan, progress, cancel)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LONG: Duration = Duration::from_secs(60);

    fn cancelled() -> CancelToken {
        let cancel = CancelToken::new();
        cancel.cancel();
        cancel
    }

    #[test]
    fn an_engine_that_ended_is_not_stopped() {
        for cancel in [CancelToken::new(), cancelled()] {
            let (over, ended) = mpsc::channel();
            drop(over);
            let stop = StopHandle::new();
            assert!(!pass_on(&cancel, &ended, None, LONG, &stop));
            assert!(!stop.is_requested());
        }
    }

    #[test]
    fn a_game_that_ends_after_the_stop_file_is_not_stopped_in_another_way() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("stop");
        let (over, ended) = mpsc::channel();
        let stop = StopHandle::new();
        thread::scope(|scope| {
            scope.spawn(|| {
                while !file.exists() {
                    thread::sleep(Duration::from_millis(1));
                }
                drop(over);
            });
            assert!(pass_on(&cancelled(), &ended, Some(&file), LONG, &stop));
        });
        assert!(!stop.is_requested());
    }

    #[test]
    fn an_engine_without_a_stop_file_or_that_ignores_it_is_stopped() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("stop");
        // Without a folder for the file nobody waits for the game to see it.
        let nowhere = folder.path().join("no-such-folder").join("stop");
        let (_over, ended) = mpsc::channel();
        for (stop_file, grace) in [
            (None, LONG),
            (Some(file.as_path()), Duration::ZERO),
            (Some(nowhere.as_path()), LONG),
        ] {
            let stop = StopHandle::new();
            assert!(pass_on(&cancelled(), &ended, stop_file, grace, &stop));
            assert!(stop.is_requested());
        }
    }
}
