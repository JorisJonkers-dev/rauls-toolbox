// SPDX-License-Identifier: GPL-3.0-only

//! The registry: every job, once, sorted by command path.

use std::collections::BTreeSet;
use std::fmt;
use std::sync::Arc;

use serde_json::{Value, json};

use crate::face::{Face, ToolSet};
use crate::job::Job;
use crate::spec::JobSpec;

/// Why a registry cannot be built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegistryError {
    /// Two jobs have the same name.
    DuplicateName(String),
    /// Two jobs have the same command path.
    DuplicatePath(String),
    /// A job that is also a group of commands takes a value by its place, which could be the word of such a command.
    PlaceInGroup(String),
    /// A group of commands has no summary.
    GroupWithoutSummary(String),
    /// A summary is given for a group no job is in.
    SummaryWithoutGroup(String),
    /// A summary is given for a group that is also a job, which has its own summary.
    SummaryOfJob(String),
    /// A job has a plan and its spec does not say it changes anything.
    PlanWithoutChanges(String),
    /// A job changes something and has neither a plan nor a reason for having none.
    ChangesWithoutPlan(String),
    /// A job that has a plan also has a parameter with the name of an option that the command line adds to it.
    PlanOption {
        /// The job.
        job: String,
        /// The parameter: `dry_run` or `yes`.
        param: String,
    },
    /// The plan tool of a job (`<name>_plan`) has the name of another job.
    PlanToolClash(String),
}

impl fmt::Display for RegistryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateName(name) => write!(f, "two jobs are named `{name}`"),
            Self::DuplicatePath(path) => write!(f, "two jobs have the command path `{path}`"),
            Self::PlaceInGroup(path) => write!(
                f,
                "`{path}` takes a value by its place and is also a group of commands, so a word could mean either"
            ),
            Self::GroupWithoutSummary(path) => write!(f, "the group `{path}` has no summary"),
            Self::SummaryWithoutGroup(path) => {
                write!(f, "a summary is given for `{path}`, which is no group")
            }
            Self::SummaryOfJob(path) => write!(
                f,
                "a summary is given for the group `{path}`, which is a job and has its own"
            ),
            Self::ChangesWithoutPlan(name) => write!(
                f,
                "`{name}` changes something and has no plan: give it one, or say why it has none"
            ),
            Self::PlanWithoutChanges(name) => write!(
                f,
                "`{name}` has a plan but its spec does not say that it changes anything"
            ),
            Self::PlanOption { job, param } => write!(
                f,
                "`{job}` has a plan and a parameter `{param}`: the command line adds that option itself"
            ),
            Self::PlanToolClash(name) => write!(
                f,
                "the plan tool of `{name}` is called `{name}_plan`, which is the name of another job"
            ),
        }
    }
}

impl std::error::Error for RegistryError {}

/// The options that the command line adds to a job with a plan, as names of parameters.
const PLAN_OPTIONS: [&str; 2] = ["dry_run", "yes"];

/// The name of the tool that offers only the first phase of the job `name`.
#[must_use]
pub fn plan_tool_name(name: &str) -> String {
    format!("{name}_plan")
}

/// Every job of a build, and a summary for each group of commands (`game` for `game find`).
#[derive(Clone)]
pub struct Registry {
    jobs: Vec<Arc<dyn Job>>,
    groups: Vec<(Vec<String>, String)>,
}

impl fmt::Debug for Registry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Registry")
            .field(
                "jobs",
                &self
                    .jobs
                    .iter()
                    .map(|job| job.spec().name.clone())
                    .collect::<Vec<_>>(),
            )
            .field("groups", &self.groups)
            .finish()
    }
}

impl Registry {
    /// A registry of `jobs`, sorted by command path, with `groups` as `(path, summary)`. A path may be a job and a
    /// group at once, such as `sort` next to `sort check`; the summary of the job is then that of the group.
    ///
    /// # Errors
    ///
    /// Fails on a duplicate name or command path, on a group that has no summary or two, on a summary for something
    /// that is no group, on a job that is also a group and takes a value by its place, and on a job that changes
    /// something and has neither a plan nor a reason for having none.
    pub fn new(
        mut jobs: Vec<Arc<dyn Job>>,
        groups: Vec<(Vec<String>, String)>,
    ) -> Result<Self, RegistryError> {
        jobs.sort_by(|a, b| a.spec().path.cmp(&b.spec().path));
        let mut names = BTreeSet::new();
        let mut paths = BTreeSet::new();
        for job in &jobs {
            let spec = job.spec();
            if !paths.insert(spec.path.clone()) {
                return Err(RegistryError::DuplicatePath(spec.command()));
            }
            if !names.insert(spec.name.clone()) {
                return Err(RegistryError::DuplicateName(spec.name.clone()));
            }
        }
        for job in &jobs {
            let spec = job.spec();
            if !job.plans() {
                if spec.changes && spec.no_plan.is_none() {
                    return Err(RegistryError::ChangesWithoutPlan(spec.name.clone()));
                }
                continue;
            }
            if !spec.changes {
                return Err(RegistryError::PlanWithoutChanges(spec.name.clone()));
            }
            if let Some(param) = PLAN_OPTIONS.iter().find(|name| spec.param(name).is_some()) {
                return Err(RegistryError::PlanOption {
                    job: spec.name.clone(),
                    param: (*param).to_owned(),
                });
            }
            if names.contains(&plan_tool_name(&spec.name)) {
                return Err(RegistryError::PlanToolClash(spec.name.clone()));
            }
        }
        let mut needed = BTreeSet::new();
        for path in &paths {
            for end in 1..path.len() {
                needed.insert(path[..end].to_vec());
            }
        }
        if let Some(job) = jobs
            .iter()
            .find(|job| needed.contains(&job.spec().path) && !job.spec().positionals().is_empty())
        {
            return Err(RegistryError::PlaceInGroup(job.spec().command()));
        }
        if let Some((path, _)) = groups
            .iter()
            .find(|(given, _)| paths.contains(given) && needed.contains(given))
        {
            return Err(RegistryError::SummaryOfJob(path.join(" ")));
        }
        if let Some(path) = needed.iter().find(|group| {
            !paths.contains(*group) && !groups.iter().any(|(given, _)| given == *group)
        }) {
            return Err(RegistryError::GroupWithoutSummary(path.join(" ")));
        }
        if let Some((path, _)) = groups.iter().find(|(given, _)| !needed.contains(given)) {
            return Err(RegistryError::SummaryWithoutGroup(path.join(" ")));
        }
        Ok(Self { jobs, groups })
    }

    /// The jobs, sorted by command path.
    #[must_use]
    pub fn jobs(&self) -> &[Arc<dyn Job>] {
        &self.jobs
    }

    /// The job called `name`.
    #[must_use]
    pub fn by_name(&self, name: &str) -> Option<&Arc<dyn Job>> {
        self.jobs.iter().find(|job| job.spec().name == name)
    }

    /// The job at the command path `path`.
    #[must_use]
    pub fn by_path<S: AsRef<str>>(&self, path: &[S]) -> Option<&Arc<dyn Job>> {
        self.jobs.iter().find(|job| {
            job.spec()
                .path
                .iter()
                .map(String::as_str)
                .eq(path.iter().map(AsRef::as_ref))
        })
    }

    /// The jobs `face` shows, in the set `tool_set`.
    pub fn visible(&self, face: Face, tool_set: ToolSet) -> impl Iterator<Item = &Arc<dyn Job>> {
        self.jobs.iter().filter(move |job| {
            let spec = job.spec();
            spec.faces.contains(face) && spec.tool_set == tool_set
        })
    }

    /// The groups that are no job, as `(path, summary)`.
    #[must_use]
    pub fn groups(&self) -> &[(Vec<String>, String)] {
        &self.groups
    }

    /// The specs of every job.
    pub fn specs(&self) -> impl Iterator<Item = &JobSpec> {
        self.jobs.iter().map(|job| job.spec())
    }

    /// Every spec as one JSON document: the source of the window's TypeScript types and of the generated docs.
    #[must_use]
    pub fn schema_document(&self) -> Value {
        let jobs: Vec<Value> = self
            .specs()
            .map(|spec| serde_json::to_value(spec).unwrap_or(Value::Null))
            .collect();
        json!({ "jobs": jobs })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exit::Verdict;
    use crate::job::Entry;
    use crate::spec::fixtures::{Demo, Out};

    fn job(path: &[&str]) -> Arc<dyn Job> {
        let spec = JobSpec::of::<Demo, Out>(path, "S.", "H.", "p")
            .finish()
            .unwrap();
        Arc::new(Entry::<Demo, Out>::new(
            spec,
            |_request, _progress, _cancel| {
                nvbase_jobs::Outcome::<Out, nvbase_jobs::Failure>::Completed(Out { found: 0 })
            },
            |_| String::new(),
            |_| Verdict::Clean,
        ))
    }

    fn group(path: &[&str]) -> (Vec<String>, String) {
        (
            path.iter().map(|word| (*word).to_owned()).collect(),
            "A group.".to_owned(),
        )
    }

    #[test]
    fn jobs_are_sorted_by_path_and_found_by_name_and_path() {
        let registry = Registry::new(
            vec![
                job(&["zeta"]),
                job(&["game", "find"]),
                job(&["game", "check"]),
                job(&["alpha"]),
            ],
            vec![group(&["game"])],
        )
        .unwrap();
        let names: Vec<&str> = registry.specs().map(|spec| spec.name.as_str()).collect();
        assert_eq!(names, ["alpha", "game_check", "game_find", "zeta"]);
        assert_eq!(
            registry.by_name("game_find").unwrap().spec().command(),
            "game find"
        );
        assert_eq!(
            registry.by_path(&["game", "check"]).unwrap().spec().name,
            "game_check"
        );
        assert!(registry.by_name("nope").is_none());
        assert!(registry.by_path(&["game"]).is_none());
        assert_eq!(registry.groups().len(), 1);
        assert_eq!(registry.jobs().len(), 4);
        assert!(format!("{registry:?}").contains("game_find"));
    }

    #[test]
    fn a_duplicate_name_is_refused() {
        let error =
            Registry::new(vec![job(&["a-b"]), job(&["a", "b"])], vec![group(&["a"])]).unwrap_err();
        assert_eq!(error, RegistryError::DuplicateName("a_b".to_owned()));
        assert_eq!(error.to_string(), "two jobs are named `a_b`");
    }

    #[test]
    fn a_duplicate_command_path_is_refused() {
        let error = Registry::new(vec![job(&["x"]), job(&["x"])], vec![]).unwrap_err();
        assert_eq!(error, RegistryError::DuplicatePath("x".to_owned()));
        assert_eq!(error.to_string(), "two jobs have the command path `x`");
    }

    #[test]
    fn a_path_may_be_a_job_and_a_group_and_the_job_has_the_summary() {
        let both = || vec![job(&["sort"]), job(&["sort", "check"])];
        let registry = Registry::new(both(), vec![]).unwrap();
        assert_eq!(registry.by_path(&["sort"]).unwrap().spec().name, "sort");
        assert_eq!(
            registry.by_path(&["sort", "check"]).unwrap().spec().name,
            "sort_check"
        );
        assert_eq!(registry.groups(), &[]);
        let error = Registry::new(both(), vec![group(&["sort"])]).unwrap_err();
        assert_eq!(error, RegistryError::SummaryOfJob("sort".to_owned()));
        assert_eq!(
            error.to_string(),
            "a summary is given for the group `sort`, which is a job and has its own"
        );
    }

    #[test]
    fn a_job_that_is_also_a_group_takes_no_value_by_its_place() {
        let spec = JobSpec::of::<Demo, Out>(&["sort"], "S.", "H.", "p")
            .positional("name")
            .finish()
            .unwrap();
        let placed: Arc<dyn Job> = Arc::new(Entry::<Demo, Out>::new(
            spec,
            |_r, _p, _c| {
                nvbase_jobs::Outcome::<Out, nvbase_jobs::Failure>::Completed(Out { found: 0 })
            },
            |_| String::new(),
            |_| Verdict::Clean,
        ));
        assert!(Registry::new(vec![Arc::clone(&placed)], vec![]).is_ok());
        let error = Registry::new(vec![placed, job(&["sort", "check"])], vec![]).unwrap_err();
        assert_eq!(error, RegistryError::PlaceInGroup("sort".to_owned()));
        assert!(error.to_string().contains("a word could mean either"));
    }

    #[test]
    fn a_job_that_changes_something_has_a_plan_or_says_why_not() {
        let direct = |reason: Option<&str>| -> Arc<dyn Job> {
            let mut draft = JobSpec::of::<Demo, Out>(&["play"], "S.", "H.", "p").changes(true);
            if let Some(reason) = reason {
                draft = draft.no_plan(reason);
            }
            Arc::new(Entry::<Demo, Out>::new(
                draft.finish().unwrap(),
                |_r, _p, _c| {
                    nvbase_jobs::Outcome::<Out, nvbase_jobs::Failure>::Completed(Out { found: 0 })
                },
                |_| String::new(),
                |_| Verdict::Clean,
            ))
        };
        let error = Registry::new(vec![direct(None)], vec![]).unwrap_err();
        assert_eq!(error, RegistryError::ChangesWithoutPlan("play".to_owned()));
        assert!(error.to_string().contains("say why it has none"));
        assert!(Registry::new(vec![direct(Some("It starts a program."))], vec![]).is_ok());
    }

    #[test]
    fn a_group_needs_a_summary_and_a_summary_needs_a_group() {
        let error = Registry::new(vec![job(&["a", "b", "c"])], vec![group(&["a"])]).unwrap_err();
        assert_eq!(error, RegistryError::GroupWithoutSummary("a b".to_owned()));
        assert_eq!(error.to_string(), "the group `a b` has no summary");
        let error = Registry::new(vec![job(&["a"])], vec![group(&["a"])]).unwrap_err();
        assert_eq!(error, RegistryError::SummaryWithoutGroup("a".to_owned()));
        assert_eq!(
            error.to_string(),
            "a summary is given for `a`, which is no group"
        );
        assert!(
            Registry::new(
                vec![job(&["a", "b", "c"])],
                vec![group(&["a"]), group(&["a", "b"])]
            )
            .is_ok()
        );
    }

    #[test]
    fn visible_filters_by_face_and_tool_set() {
        let hidden = JobSpec::of::<Demo, Out>(&["hidden"], "S.", "H.", "p")
            .faces(crate::Faces::only(Face::Cli))
            .finish()
            .unwrap();
        let lab = JobSpec::of::<Demo, Out>(&["lab"], "S.", "H.", "p")
            .tool_set(ToolSet::Lab)
            .finish()
            .unwrap();
        let make = |spec: JobSpec| -> Arc<dyn Job> {
            Arc::new(Entry::<Demo, Out>::new(
                spec,
                |_r, _p, _c| {
                    nvbase_jobs::Outcome::<Out, nvbase_jobs::Failure>::Completed(Out { found: 0 })
                },
                |_| String::new(),
                |_| Verdict::Clean,
            ))
        };
        let registry =
            Registry::new(vec![job(&["shown"]), make(hidden), make(lab)], vec![]).unwrap();
        let names = |face, set| -> Vec<String> {
            registry
                .visible(face, set)
                .map(|job| job.spec().name.clone())
                .collect()
        };
        assert_eq!(names(Face::Cli, ToolSet::Player), ["hidden", "shown"]);
        assert_eq!(names(Face::Mcp, ToolSet::Player), ["shown"]);
        assert_eq!(names(Face::Mcp, ToolSet::Lab), ["lab"]);
        assert_eq!(names(Face::Window, ToolSet::Lab), ["lab"]);
    }

    #[test]
    fn the_schema_document_has_every_job_with_its_schemas() {
        let registry = Registry::new(vec![job(&["a"])], vec![]).unwrap();
        let document = registry.schema_document();
        let jobs = document["jobs"].as_array().unwrap();
        assert_eq!(jobs.len(), 1);
        assert_eq!(jobs[0]["name"], "a");
        assert_eq!(jobs[0]["request_schema"]["type"], "object");
        assert_eq!(jobs[0]["outcome_schema"]["type"], "object");
        assert_eq!(jobs[0]["faces"], json!(["cli", "window", "mcp"]));
        assert_eq!(jobs[0]["params"][0]["name"], "count");
    }

    fn changing(path: &[&str], changes: bool, dry_run_param: bool) -> Arc<dyn Job> {
        use crate::job::{ChangingEntry, fixtures::Move};
        use crate::plan::Planned;
        let outcome = |_: &Out| String::new();
        if dry_run_param {
            let spec = JobSpec::of::<Demo, Out>(path, "S.", "H.", "p")
                .changes(changes)
                .finish()
                .unwrap();
            return Arc::new(ChangingEntry::<Demo, (), Out>::new(
                spec,
                |_r, _p, _c| {
                    nvbase_jobs::Outcome::<Planned<()>, nvbase_jobs::Failure>::Completed(Planned {
                        changes: vec![],
                        data: (),
                    })
                },
                |_r, (), _p, _c| nvbase_jobs::Outcome::Completed(Out { found: 0 }),
                outcome,
                |_| Verdict::Clean,
            ));
        }
        let spec = JobSpec::of::<Move, Out>(path, "S.", "H.", "p")
            .changes(changes)
            .finish()
            .unwrap();
        Arc::new(ChangingEntry::<Move, (), Out>::new(
            spec,
            |_r, _p, _c| {
                nvbase_jobs::Outcome::<Planned<()>, nvbase_jobs::Failure>::Completed(Planned {
                    changes: vec![],
                    data: (),
                })
            },
            |_r, (), _p, _c| nvbase_jobs::Outcome::Completed(Out { found: 0 }),
            outcome,
            |_| Verdict::Clean,
        ))
    }

    #[test]
    fn a_job_with_a_plan_must_say_it_changes_something() {
        let error = Registry::new(vec![changing(&["x"], false, false)], vec![]).unwrap_err();
        assert_eq!(error, RegistryError::PlanWithoutChanges("x".to_owned()));
        assert_eq!(
            error.to_string(),
            "`x` has a plan but its spec does not say that it changes anything"
        );
        assert!(Registry::new(vec![changing(&["x"], true, false)], vec![]).is_ok());
    }

    #[test]
    fn a_job_with_a_plan_cannot_have_a_parameter_that_the_command_line_adds() {
        let error = Registry::new(vec![changing(&["x"], true, true)], vec![]).unwrap_err();
        assert_eq!(
            error,
            RegistryError::PlanOption {
                job: "x".to_owned(),
                param: "dry_run".to_owned()
            }
        );
        assert!(error.to_string().contains("adds that option itself"));
        // A job that only runs may have the parameter: it is its own.
        assert!(Registry::new(vec![job(&["x"])], vec![]).is_ok());
    }

    #[test]
    fn the_plan_tool_of_a_job_cannot_take_the_name_of_another_job() {
        let error = Registry::new(
            vec![changing(&["x"], true, false), job(&["x-plan"])],
            vec![],
        )
        .unwrap_err();
        assert_eq!(error, RegistryError::PlanToolClash("x".to_owned()));
        assert_eq!(plan_tool_name("x"), "x_plan");
        assert!(error.to_string().contains("`x_plan`"));
    }
}
