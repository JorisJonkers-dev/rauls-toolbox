// SPDX-License-Identifier: GPL-3.0-only

//! What the page may ask for, and the runs that it started. The page names a job and gives its request; the runner of
//! `raul-jobs` checks both as the command line does. Nothing else is taken from it but the key of Nexus Mods and
//! what somebody types who signs in to a store. Both have a call of their own, so that no request holds them. A plan is only applied when this window made it, because a plan holds more
//! than a request may.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use nvbase_jobs::CancelToken;
use raul_jobs::{Answers, Plan, RunEvent, RunHandle, RunResult, Runner, StartError, TypedKey};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::closing::{Closing, Next, Running};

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
    /// Raul itself is not able to: its list of jobs is broken, or the window is closing.
    Unable,
}

impl Refused {
    pub(crate) fn unable(message: impl Into<String>) -> Self {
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

/// What the window does about a request to close it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Close {
    /// It goes: nothing runs.
    Now,
    /// It stays for now. The caller waits with [`Calls::until_it_may_go`] and closes it then.
    Wait,
    /// Nothing: somebody waits already.
    Patience,
    /// It goes although a run has not ended, because it was asked again long after the run was asked to stop.
    End,
}

/// A run that goes on.
struct Live {
    job: String,
    running: Running,
    cancel: CancelToken,
    /// Where the answers of the player go, when it is a sign-in.
    answers: Option<Answers>,
}

#[derive(Default)]
struct State {
    started: u64,
    live: BTreeMap<String, Live>,
    /// The tokens of the plans that were made here. A token says what is in its plan, but a page could work one out.
    plans: BTreeSet<String>,
    closing: Option<Closing>,
    /// Whether the window goes without waiting for the runs that are left. The log has their end already.
    has_let_go: bool,
}

impl State {
    /// Asks the runs that `closing` does not spare to stop.
    fn stop(&self, closing: Closing) {
        for run in self.live.values() {
            if !closing.spares(&run.running) {
                run.cancel.cancel();
            }
        }
    }

    /// Gives up on the runs that go on, which end with the program.
    fn let_go(&mut self) {
        self.has_let_go = true;
        for (run, live) in &self.live {
            tracing::warn!(run, job = live.job, how = "cut off", "run ended");
        }
    }

    fn running(&self) -> impl Iterator<Item = &Running> {
        self.live.values().map(|run| &run.running)
    }
}

/// The runner of now. It is made again for each call, so that a run knows the Instance that a terminal added a minute ago.
type Jobs = dyn Fn() -> Result<Runner, String> + Send + Sync;

/// The calls of the page, and the runs behind them.
pub struct Calls {
    jobs: Box<Jobs>,
    state: Mutex<State>,
    changed: Condvar,
}

/// The least time between two events that only say how far a job is. A job may say it for every file.
const PROGRESS_EVERY: Duration = Duration::from_millis(50);

/// How often the wait for the end looks at the clock.
const LOOK: Duration = Duration::from_millis(200);

impl Calls {
    /// The calls over the jobs that `jobs` gives.
    pub fn new(jobs: impl Fn() -> Result<Runner, String> + Send + Sync + 'static) -> Arc<Self> {
        Arc::new(Self {
            jobs: Box::new(jobs),
            state: Mutex::default(),
            changed: Condvar::new(),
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
    /// Fails as [`Runner`] does, and when the window is closing. Then no event comes.
    pub fn start(
        self: &Arc<Self>,
        ask: Ask,
        on: impl FnMut(RunEvent) + Send + 'static,
    ) -> Result<String, Refused> {
        self.begin(on, |runner, plans| match ask {
            Ask::Run { job, request } => Ok((runner.start(&job, &request)?, None)),
            Ask::Plan { job, request } => Ok((runner.plan(&job, &request)?, None)),
            Ask::Apply { plan } if plans.contains(&plan.token) => Ok((runner.apply(plan)?, None)),
            Ask::Apply { .. } => Err(Refused {
                kind: Why::Request,
                message: "this window did not make the plan: plan it again".to_owned(),
            }),
        })
    }

    /// Saves the key of Nexus Mods that the player typed, and gives the id of the run as [`Calls::start`] does. The key is in
    /// no event and in no line of the log.
    ///
    /// # Errors
    ///
    /// Fails when the window is closing, or when the jobs of this build do not fit together. Then no event comes.
    pub fn save_nexus_key(
        self: &Arc<Self>,
        key: TypedKey,
        on: impl FnMut(RunEvent) + Send + 'static,
    ) -> Result<String, Refused> {
        self.begin(on, |runner, _| Ok((runner.save_nexus_key(key)?, None)))
    }

    /// Starts to sign in to a store, and gives the id of the run as [`Calls::start`] does. What the store asks comes as
    /// parts of the result; [`Calls::answer`] takes what the player types to it.
    ///
    /// # Errors
    ///
    /// Fails when the request does not fit, and when the window is closing. Then no event comes.
    pub fn sign_in(
        self: &Arc<Self>,
        request: &Value,
        on: impl FnMut(RunEvent) + Send + 'static,
    ) -> Result<String, Refused> {
        self.begin(on, |runner, _| {
            let (handle, answers) = runner.sign_in(request)?;
            Ok((handle, Some(answers)))
        })
    }

    /// Hands `text`, which the player typed, to the sign-in `run`. Nothing keeps it here. One that has ended takes no more,
    /// which is no fault.
    pub fn answer(&self, run: &str, text: String) {
        if let Some(answers) = self
            .state()
            .live
            .get(run)
            .and_then(|live| live.answers.as_ref())
        {
            answers.give(text);
        }
    }

    /// Starts a run with `start`, which also gets the tokens of the plans that were made here.
    fn begin(
        self: &Arc<Self>,
        mut on: impl FnMut(RunEvent) + Send + 'static,
        start: impl FnOnce(&Runner, &BTreeSet<String>) -> Result<(RunHandle, Option<Answers>), Refused>,
    ) -> Result<String, Refused> {
        let runner = (self.jobs)().map_err(Refused::unable)?;
        // Held over the start, so that no run begins behind the back of a window that closes.
        let mut state = self.state();
        if state.closing.is_some() {
            return Err(Refused::unable("Raul is closing"));
        }
        let (handle, answers) = start(&runner, &state.plans)?;
        let job = handle.job().to_owned();
        state.started += 1;
        let id = format!("run-{}", state.started);
        let running = Running::new(&job, handle.writes());
        // The request may name folders of the player, so it is not in the log.
        tracing::info!(run = id, job, writes = handle.writes(), "run started");
        state.live.insert(
            id.clone(),
            Live {
                job: job.clone(),
                running,
                cancel: handle.cancel_token(),
                answers,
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
            calls.changed.notify_all();
        });
        Ok(id)
    }

    /// Keeps what the end of a run says, before the page hears of it.
    fn ended(&self, run: &str, job: &str, result: &RunResult) {
        let mut state = self.state();
        if let RunResult::Planned { plan, .. } = result {
            state.plans.insert(plan.token.clone());
        }
        if !state.has_let_go {
            log_end(run, job, result);
        }
    }

    /// Asks a run to stop at its next safe point. One that has ended is no fault.
    pub fn cancel(&self, run: &str) {
        if let Some(live) = self.state().live.get(run) {
            live.cancel.cancel();
        }
    }

    /// A new page is about to load, so nobody listens to the runs of the one before and nobody can cancel them. They are
    /// asked to stop, but for the game, which the player still sees.
    pub fn page_left(&self) {
        let state = self.state();
        state.stop(Closing::gentle(Instant::now()));
    }

    /// The window was asked to close at `now`. Nothing starts from here on, and what runs is asked to stop.
    pub fn close(&self, now: Instant) -> Close {
        let mut state = self.state();
        let (closing, answer) = match state.closing {
            None => (Closing::first(now, state.running()), Close::Wait),
            Some(closing) => match closing.again(now) {
                Some(harder) => (harder, Close::Patience),
                None if closing.is_over(now) => (closing, Close::End),
                None => (closing, Close::Patience),
            },
        };
        state.closing = Some(closing);
        state.stop(closing);
        if state.live.is_empty() {
            return Close::Now;
        }
        if answer == Close::End {
            state.let_go();
        }
        answer
    }

    /// Waits until the window may go, and tells `say` what its title is to say meanwhile. A run that may change something
    /// is waited for as long as it takes. [`Close::End`] is the way out.
    pub fn until_it_may_go(&self, mut say: impl FnMut(&str)) {
        let mut said = String::new();
        let mut state = self.state();
        while let Some(closing) = state.closing {
            match closing.next(Instant::now(), state.running()) {
                Next::Go => return state.let_go(),
                Next::Say(text) if text != said => {
                    // Not while the runs wait for the lock.
                    drop(state);
                    say(&text);
                    said = text;
                    state = self.state();
                }
                Next::Say(_) => {
                    state = self
                        .changed
                        .wait_timeout(state, LOOK)
                        .unwrap_or_else(PoisonError::into_inner)
                        .0;
                }
            }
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
