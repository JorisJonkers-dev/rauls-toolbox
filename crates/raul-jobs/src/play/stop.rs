// SPDX-License-Identifier: GPL-3.0-only

//! `raul play --stop`: ends the games that Raul started, from another terminal, and how the one that waits for a game
//! hears that. The rules about who holds an Instance are those of `raul_core::instance_lock::stop`.

use std::path::Path;
use std::sync::Arc;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use nvbase_jobs::{CancelToken, Event, Failure, Outcome, ProgressSink};
use raul_core::instance_lock::stop::Holding;
use raul_job::{ChangingEntry, Done, Job, JobSpec, Plan, Planned, Verdict};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::game::{PlayAnswer, PlayRequest};
use crate::env::{Env, KnownInstance};

/// The words in the lock of an Instance whose game runs.
const PLAY: &str = "play";
/// How often a running game is looked at for a request to stop, and a stopped one for its end.
const LOOK_EVERY: Duration = Duration::from_millis(200);
/// How long a stopped game may take until it is said that it has not ended. An engine gets half of it to save.
const PATIENCE: Duration = Duration::from_mins(1);

/// Runs `work`, and cancels `cancel` when somebody asks the game of the Instance in `folder` to stop.
pub(super) fn listening<T>(
    env: &Env,
    folder: &Path,
    cancel: &CancelToken,
    work: impl FnOnce() -> T,
) -> T {
    let Some(locks) = env.locks.clone() else {
        return work();
    };
    let (over, ended) = mpsc::channel::<()>();
    thread::scope(|scope| {
        // It goes with this closure, also after a panic, and the thread below ends with it.
        let over = over;
        scope.spawn(move || {
            while matches!(
                ended.recv_timeout(LOOK_EVERY),
                Err(RecvTimeoutError::Timeout)
            ) {
                if locks.stop_asked(folder) {
                    cancel.cancel();
                    break;
                }
            }
        });
        let done = work();
        drop(over);
        done
    })
}

/// A game that was asked to stop.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct StoppedGame {
    /// The Instance that is played.
    pub instance: String,
    /// Whether it has ended. A game that takes longer to save ends later.
    pub ended: bool,
}

/// A game that runs, as far as a plan has to know it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Running {
    instance: String,
    holding: Holding,
}

/// The game that runs in `instance`.
fn game_in(env: &Env, instance: &KnownInstance) -> Result<Option<Holding>, Failure> {
    let holding = env.locks()?.holding(&instance.folder).map_err(|failure| {
        Failure::refused(format!(
            "whether a game runs in the Instance `{}` is not certain: {}. Nothing was stopped; end the game itself",
            instance.name, failure.summary
        ))
    })?;
    Ok(holding.filter(|holding| holding.command == PLAY))
}

fn plan(env: &Env, request: &PlayRequest) -> Result<Planned<Vec<Running>>, Failure> {
    let only = PlayRequest {
        instance: request.instance.clone(),
        stop: true,
        ..PlayRequest::default()
    };
    if *request != only {
        return Err(Failure::refused(
            "an Instance has one game at a time, so --stop goes with --instance only. Nothing was stopped",
        ));
    }
    let named = match &request.instance {
        Some(name) => vec![env.resolve_instance(Some(name))?.clone()],
        None if env.instances.is_empty() => vec![env.resolve_instance(None)?.clone()],
        None => env.instances.clone(),
    };
    let (mut data, mut changes, mut unsure) = (Vec::new(), Vec::new(), Vec::new());
    for instance in &named {
        match game_in(env, instance) {
            Ok(None) => {}
            Ok(Some(holding)) => {
                changes.push(format!(
                    "end the game of the Instance `{}`, as Ctrl+C does in its terminal (process {})",
                    instance.name, holding.pid
                ));
                data.push(Running {
                    instance: instance.name.clone(),
                    holding,
                });
            }
            Err(failure) => unsure.push(failure),
        }
    }
    match unsure.first() {
        Some(failure) if data.is_empty() => Err(failure.clone()),
        _ => {
            changes.extend(unsure.iter().map(|why| format!("note: {}", why.summary)));
            Ok(Planned { changes, data })
        }
    }
}

/// Asks each game of `games` that still runs, and waits until they have ended, for `patience` at most.
fn stop(
    env: &Env,
    games: Vec<Running>,
    patience: Duration,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Result<Vec<StoppedGame>, Failure> {
    let locks = env.locks()?;
    // Every game is looked at before the first one is asked, so a failure here stopped nothing.
    let mut waiting = Vec::new();
    for game in games {
        let folder = env.resolve_instance(Some(&game.instance))?.folder.clone();
        // The one of the plan, and not another one that was started since.
        let still = locks
            .holding(&folder)?
            .is_some_and(|now| same(&now, &game.holding));
        waiting.push((folder, game, still));
    }
    for (at, (folder, game, still)) in waiting.iter().enumerate() {
        if *still && let Err(mut failure) = locks.ask_to_stop(folder, &game.holding) {
            let before: Vec<&str> = waiting[..at]
                .iter()
                .map(|(_, game, _)| game.instance.as_str())
                .collect();
            if !before.is_empty() {
                failure.summary = format!(
                    "{}. The games of these Instances were asked to stop before: {}",
                    failure.summary,
                    before.join(", ")
                );
            }
            return Err(failure);
        }
    }
    progress.report(&Event::new("the game ends", 0, 0));
    let mut checks_left = patience.as_millis() / LOOK_EVERY.as_millis();
    let runs = |folder: &Path, game: &Running| {
        // Nobody can say who holds it: then it is not known to have ended.
        locks
            .holding(folder)
            .map_or(true, |now| now.is_some_and(|now| same(&now, &game.holding)))
    };
    while waiting.iter().any(|(folder, game, _)| runs(folder, game))
        && checks_left > 0
        && !cancel.is_cancelled()
    {
        thread::sleep(LOOK_EVERY);
        checks_left -= 1;
    }
    let stopped = waiting.into_iter().map(|(folder, game, _)| {
        let ended = !runs(&folder, &game);
        if ended {
            locks.forget_stop(&folder, &game.holding);
        }
        StoppedGame {
            instance: game.instance,
            ended,
        }
    });
    Ok(stopped.collect())
}

/// Whether both are the same process.
fn same(one: &Holding, other: &Holding) -> bool {
    (one.pid, &one.mark) == (other.pid, &other.mark)
}

/// What a person reads of the games that ran.
pub(super) fn stopped_text(games: &[StoppedGame]) -> String {
    if games.is_empty() {
        return "no game that Raul started runs".to_owned();
    }
    let line = |game: &StoppedGame| {
        let instance = &game.instance;
        if game.ended {
            format!("the game of the Instance `{instance}` has ended")
        } else {
            format!(
                "the game of the Instance `{instance}` was asked to stop and has not ended yet. When it does not, end \
                 it yourself"
            )
        }
    };
    games.iter().map(line).collect::<Vec<_>>().join("\n")
}

/// Whether every game has ended.
pub(super) fn stopped_verdict(games: &[StoppedGame]) -> Verdict {
    if games.iter().all(|game| game.ended) {
        Verdict::Clean
    } else {
        Verdict::Problem
    }
}

/// `play`: the start of a game, or with `stop` the end of those that run. The first holds the Instance for as long as
/// the game runs, and the second cannot take it.
struct Play {
    start: Arc<dyn Job>,
    stop: Box<dyn Job>,
}

impl Play {
    fn of(&self, request: &Value) -> &dyn Job {
        if request.get("stop").and_then(Value::as_bool) == Some(true) {
            &*self.stop
        } else {
            &*self.start
        }
    }
}

impl Job for Play {
    fn spec(&self) -> &JobSpec {
        self.start.spec()
    }

    fn plans(&self) -> bool {
        true
    }

    fn plan(
        &self,
        request: Value,
        progress: &mut dyn ProgressSink,
        cancel: &CancelToken,
    ) -> Outcome<Plan, Failure> {
        self.of(&request).plan(request, progress, cancel)
    }

    fn apply(
        &self,
        plan: Plan,
        progress: &mut dyn ProgressSink,
        cancel: &CancelToken,
    ) -> Outcome<Done, Failure> {
        self.of(&plan.request).apply(plan, progress, cancel)
    }

    fn run(
        &self,
        request: Value,
        progress: &mut dyn ProgressSink,
        cancel: &CancelToken,
    ) -> Outcome<Done, Failure> {
        self.of(&request).run(request, progress, cancel)
    }
}

/// `start` with `--stop`.
pub(super) fn with_stop(env: &Env, start: Arc<dyn Job>) -> Arc<dyn Job> {
    let (planning, stopping) = (env.clone(), env.clone());
    let entry = ChangingEntry::new(
        start.spec().clone(),
        move |request: &PlayRequest, _progress, _cancel| {
            Outcome::from_result(plan(&planning, request))
        },
        move |_: PlayRequest, games: Vec<Running>, progress, cancel| {
            let stopped = stop(&stopping, games, PATIENCE, progress, cancel);
            Outcome::from_result(stopped.map(|games| PlayAnswer {
                played: None,
                stopped: Some(games),
            }))
        },
        PlayAnswer::text,
        PlayAnswer::verdict,
    );
    Arc::new(Play {
        start,
        stop: Box::new(entry),
    })
}
