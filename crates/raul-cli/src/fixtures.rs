// SPDX-License-Identifier: GPL-3.0-only

//! Jobs and registries for the tests of this crate.

use std::sync::{Arc, Mutex};

use nvbase_jobs::{CancelToken, Failure, Outcome, ProgressSink};
use raul_job::{
    ChangingEntry, Done, Entry, Job, JobSpec, Person, Plan, Planned, Registry, Verdict,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A request with one parameter of every kind.
#[derive(Debug, Default, Deserialize, Serialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Req {
    /// The name.
    pub name: String,
    /// How many.
    pub count: u32,
    /// Change nothing.
    pub dry_run: bool,
    /// A folder.
    pub folders: Vec<String>,
    /// Which mode: `fast` or `slow`.
    pub mode: Mode,
}

/// A choice.
#[derive(Debug, Default, Clone, Copy, Deserialize, Serialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Mode {
    /// The default.
    #[default]
    Fast,
    /// The other.
    Slow,
}

/// An outcome.
#[derive(Debug, Serialize, JsonSchema)]
pub struct Out {
    /// A count.
    pub n: u32,
}

/// A request whose values have a place on the command line.
#[derive(Debug, Default, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Placed {
    /// The new place.
    pub to: i64,
    /// The mods.
    #[serde(default)]
    pub mods: Vec<String>,
}

/// `order <to> [mods]...`.
pub fn placed() -> Arc<dyn Job> {
    let spec = JobSpec::of::<Placed, Out>(&["order"], "Orders.", "Orders the mods.", "page")
        .positional("to")
        .positional("mods")
        .finish()
        .unwrap();
    Arc::new(Entry::new(
        spec,
        |request: Placed, _progress, _cancel| {
            let n = u32::try_from(request.mods.len()).unwrap();
            nvbase_jobs::Outcome::<Out, nvbase_jobs::Failure>::Completed(Out { n })
        },
        |out| out.n.to_string(),
        |_| Verdict::Clean,
    ))
}

/// A job at `path` that counts one.
pub fn job(path: &[&str], changes: bool) -> Arc<dyn Job> {
    let spec = JobSpec::of::<Req, Out>(path, "Does it.", "Does it for real.", "page")
        .path_param("folders")
        .changes(changes)
        .finish()
        .unwrap();
    Arc::new(Entry::new(
        spec,
        |_request: Req, _progress, _cancel| {
            nvbase_jobs::Outcome::<Out, nvbase_jobs::Failure>::Completed(Out { n: 1 })
        },
        |out| out.n.to_string(),
        |_| Verdict::Clean,
    ))
}

/// `tool run`, `tool list` and `top`.
pub fn registry() -> Registry {
    Registry::new(
        vec![
            job(&["tool", "run"], false),
            job(&["tool", "list"], false),
            job(&["top"], false),
        ],
        vec![(vec!["tool".to_owned()], "The tools.".to_owned())],
    )
    .unwrap()
}

/// The request of the fake changing job.
#[derive(Debug, Default, Deserialize, Serialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Move {
    /// The file to move.
    pub from: String,
    /// Where to move it.
    pub to: String,
}

/// What the fake job's plan keeps.
#[derive(Debug, Serialize, Deserialize)]
pub struct MovePlan {
    pub from: String,
    pub to: String,
}

/// What the fake job did.
#[derive(Debug, Serialize, JsonSchema)]
pub struct Moved {
    /// How many files it moved.
    pub moved: u32,
}

/// `files move`, a job that moves a file in a made-up file system: a list of names that the test holds.
pub fn changing(disk: &Arc<Mutex<Vec<String>>>) -> Arc<dyn Job> {
    let spec =
        JobSpec::of::<Move, Moved>(&["files", "move"], "Move a file.", "Moves a file.", "page")
            .changes(true)
            .finish()
            .unwrap();
    let (planning, applying) = (Arc::clone(disk), Arc::clone(disk));
    Arc::new(ChangingEntry::new(
        spec,
        move |request: &Move, progress, _cancel| {
            progress.report(&nvbase_jobs::Event::new("planning", 0, 0));
            if !planning.lock().unwrap().contains(&request.from) {
                return nvbase_jobs::Outcome::Failed(nvbase_jobs::Failure::refused(format!(
                    "no file {}",
                    request.from
                )));
            }
            let mut changes = vec![format!("move {} to {}", request.from, request.to)];
            if request.from == request.to {
                changes.clear();
            }
            nvbase_jobs::Outcome::Completed(Planned {
                changes,
                data: MovePlan {
                    from: request.from.clone(),
                    to: request.to.clone(),
                },
            })
        },
        move |_request: Move, data: MovePlan, progress, cancel| {
            progress.report(&nvbase_jobs::Event::new("moving", 1, 2));
            if cancel.is_cancelled() {
                return nvbase_jobs::Outcome::Cancelled;
            }
            let mut files = applying.lock().unwrap();
            files.retain(|name| *name != data.from);
            files.push(data.to);
            nvbase_jobs::Outcome::<Moved, nvbase_jobs::Failure>::Completed(Moved { moved: 1 })
        },
        |out| format!("moved {}", out.moved),
        |_| Verdict::Clean,
    ))
}

/// `files move`, which asks where to when the request does not say it.
struct AsksWhere(Arc<dyn Job>);

impl Job for AsksWhere {
    fn spec(&self) -> &JobSpec {
        self.0.spec()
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
        if request["to"].is_null() {
            return Outcome::Failed(Failure::refused("say where to"));
        }
        self.0.plan(request, progress, cancel)
    }

    fn ask(
        &self,
        request: &Value,
        refused: Option<&Failure>,
        person: &mut dyn Person,
        _cancel: &CancelToken,
    ) -> Outcome<Option<Value>, Failure> {
        if refused.is_none_or(|why| why.summary != "say where to") {
            return Outcome::Completed(None);
        }
        person.tell("the file needs a new place");
        let Some(to) = person.answer("where to? ") else {
            return Outcome::Cancelled;
        };
        let mut request = request.clone();
        request["to"] = Value::from(to.trim());
        Outcome::Completed(Some(request))
    }

    fn apply(
        &self,
        plan: Plan,
        progress: &mut dyn ProgressSink,
        cancel: &CancelToken,
    ) -> Outcome<Done, Failure> {
        self.0.apply(plan, progress, cancel)
    }

    fn run(
        &self,
        request: Value,
        progress: &mut dyn ProgressSink,
        cancel: &CancelToken,
    ) -> Outcome<Done, Failure> {
        match self.plan(request, progress, cancel) {
            Outcome::Completed(plan) => self.apply(plan, progress, cancel),
            Outcome::Cancelled => Outcome::Cancelled,
            Outcome::Failed(why) => Outcome::Failed(why),
        }
    }
}

/// `files move` that asks what its request leaves open.
pub fn asking_registry(disk: &Arc<Mutex<Vec<String>>>) -> Registry {
    Registry::new(
        vec![Arc::new(AsksWhere(changing(disk)))],
        vec![(vec!["files".to_owned()], "The files.".to_owned())],
    )
    .unwrap()
}

/// `files move` and `top`.
pub fn changing_registry(disk: &Arc<Mutex<Vec<String>>>) -> Registry {
    Registry::new(
        vec![changing(disk), job(&["top"], false)],
        vec![(vec!["files".to_owned()], "The files.".to_owned())],
    )
    .unwrap()
}
