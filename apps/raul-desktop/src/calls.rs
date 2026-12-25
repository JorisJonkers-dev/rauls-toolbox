// SPDX-License-Identifier: GPL-3.0-only

//! What the page may ask for, and the runs that it started. The page names a job and gives its request; the runner of
//! `raul-jobs` checks both as the command line does. Nothing else is taken from it: a plan is only applied when this
//! window made it, because a plan holds more than a request may.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use nvbase_jobs::CancelToken;
use raul_jobs::{Plan, RunEvent, RunResult, Runner, StartError};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// What a page starts. A job that changes something is planned, and then applied with the plan that the player has seen;
/// the runner refuses to start it in one go.
#[derive(Debug, Deserialize)]
#[serde(tag = "phase", rename_all = "snake_case")]
pub enum Ask {
    /// Run a job that changes nothing, or one that has no plan.
    Run {
        /// The name of the job.
        job: String,
        /// Its request.
        request: Value,
    },
    /// Make the plan of a job, which changes nothing.
    Plan {
        /// The name of the job.
        job: String,
        /// Its request.
        request: Value,
    },
    /// Do what a plan lists.
    Apply {
        /// The plan, as it came.
        plan: Plan,
    },
}

impl Ask {
    fn job(&self) -> &str {
        match self {
            Self::Run { job, .. } | Self::Plan { job, .. } => job,
            Self::Apply { plan } => &plan.job,
        }
    }
}

/// Why nothing was started, for the page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Refused {
    /// Which of the three it is.
    pub kind: Why,
    /// The reason in words.
    pub message: String,
}

/// The kinds of [`Refused`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Why {
    /// There is no such job for the window, or the request does not fit it.
    Request,
    /// The job has no plan, so it is started as it is.
    NoPlan,
    /// Raul itself is not able to: its list of jobs is broken.
    Unable,
}

impl Refused {
    fn unable(message: impl Into<String>) -> Self {
        Self {
            kind: Why::Unable,
            message: message.into(),
        }
    }
}

impl From<StartError> for Refused {
    fn from(error: StartError) -> Self {
        Self {
            kind: match error {
                StartError::NoPlan(_) => Why::NoPlan,
                StartError::UnknownJob(_)
                | StartError::BadRequest(_)
                | StartError::NeedsPlan(_) => Why::Request,
            },
            message: error.to_string(),
        }
    }
}

/// A run that goes on.
struct Live {
    cancel: CancelToken,
}

#[derive(Default)]
struct State {
    started: u64,
    live: BTreeMap<String, Live>,
    /// The tokens of the plans that were made here. A token says what is in its plan, but a page could work one out.
    plans: BTreeSet<String>,
}

/// The runner of now. It is made again for each call, so that a run knows the Instance that a terminal added a minute ago.
type Jobs = dyn Fn() -> Result<Runner, String> + Send + Sync;

/// The calls of the page, and the runs behind them.
pub struct Calls {
    jobs: Box<Jobs>,
    state: Mutex<State>,
}

/// The least time between two events that only say how far a job is. A job may say it for every file.
const PROGRESS_EVERY: Duration = Duration::from_millis(50);

impl Calls {
    /// The calls over the jobs that `jobs` gives.
    pub fn new(jobs: impl Fn() -> Result<Runner, String> + Send + Sync + 'static) -> Arc<Self> {
        Arc::new(Self {
            jobs: Box::new(jobs),
            state: Mutex::default(),
        })
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// What the jobs are, as `raul schema` prints it.
    ///
    /// # Errors
    ///
    /// Fails when the jobs of this build do not fit together.
    pub fn describe(&self) -> Result<Value, Refused> {
        Ok((self.jobs)().map_err(Refused::unable)?.describe())
    }

    /// Starts what `ask` says and gives the id of the run. Its events go to `on`, in order and the end last, and may come
    /// before the id does.
    ///
    /// # Errors
    ///
    /// Fails as [`Runner`] does. Then no event comes.
    pub fn start(
        self: &Arc<Self>,
        ask: Ask,
        mut on: impl FnMut(RunEvent) + Send + 'static,
    ) -> Result<String, Refused> {
        let runner = (self.jobs)().map_err(Refused::unable)?;
        let job = ask.job().to_owned();
        let mut state = self.state();
        if let Ask::Apply { plan } = &ask
            && !state.plans.contains(&plan.token)
        {
            return Err(Refused {
                kind: Why::Request,
                message: "this window did not make the plan: plan it again".to_owned(),
            });
        }
        let handle = match ask {
            Ask::Run { job, request } => runner.start(&job, &request),
            Ask::Plan { job, request } => runner.plan(&job, &request),
            Ask::Apply { plan } => runner.apply(plan),
        }?;
        state.started += 1;
        let id = format!("run-{}", state.started);
        // The request may name folders of the player, so it is not in the log.
        tracing::info!(run = id, job, writes = handle.writes(), "run started");
        state.live.insert(
            id.clone(),
            Live {
                cancel: handle.cancel_token(),
            },
        );
        drop(state);
        let (calls, run) = (Arc::clone(self), id.clone());
        std::thread::spawn(move || {
            pass_on(handle.events(), |event| {
                if let RunEvent::Finished { result } = &event {
                    calls.ended(&run, &job, result);
                }
                on(event);
            });
            calls.state().live.remove(&run);
        });
        Ok(id)
    }

    /// Keeps what the end of a run says, before the page hears of it.
    fn ended(&self, run: &str, job: &str, result: &RunResult) {
        if let RunResult::Planned { plan, .. } = result {
            self.state().plans.insert(plan.token.clone());
        }
        log_end(run, job, result);
    }

    /// Asks a run to stop at its next safe point. One that has ended is no fault.
    pub fn cancel(&self, run: &str) {
        if let Some(live) = self.state().live.get(run) {
            live.cancel.cancel();
        }
    }
}

/// Hands the events of a run on, in order. Of the events that only say how far it is, the newest is enough: the page
/// would otherwise be busy with drawing long after the job is done.
fn pass_on(events: &Receiver<RunEvent>, mut on: impl FnMut(RunEvent)) {
    let mut held: Option<RunEvent> = None;
    let mut next = Instant::now();
    loop {
        let event = if held.is_some() {
            events.recv_timeout(next.saturating_duration_since(Instant::now()))
        } else {
            events.recv().map_err(|_| RecvTimeoutError::Disconnected)
        };
        match event {
            Ok(event @ RunEvent::Progress { .. }) if Instant::now() < next => held = Some(event),
            other => {
                let older = held.take();
                let newer = matches!(other, Ok(RunEvent::Progress { .. }));
                if newer || older.is_some() {
                    next = Instant::now() + PROGRESS_EVERY;
                }
                if let Some(progress) = older.filter(|_| !newer) {
                    on(progress);
                }
                match other {
                    Ok(event) => on(event),
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => return,
                }
            }
        }
    }
}

/// Puts the end of a run into the log: how it ended, and of a failure the words that the player reads too.
fn log_end(run: &str, job: &str, result: &RunResult) {
    let (how, exit_code) = match result {
        RunResult::Completed { exit_code, .. } => ("completed", exit_code),
        RunResult::Planned { exit_code, .. } => ("planned", exit_code),
        RunResult::Cancelled { exit_code } => ("cancelled", exit_code),
        RunResult::Failed { failure, exit_code } => {
            tracing::warn!(run, job, "the job failed: {failure}");
            ("failed", exit_code)
        }
    };
    tracing::info!(
        run,
        job,
        how,
        exit_code = u64::from(*exit_code),
        "run ended"
    );
}

#[cfg(test)]
mod tests;
