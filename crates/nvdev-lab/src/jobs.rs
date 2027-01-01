// SPDX-License-Identifier: GPL-3.0-only

//! The requests of the lab as jobs of Raul's registry: the commands `raul lab …` and the tools of
//! `raul mcp --tools lab`.
//!
//! A job is a request, the policy and the text of the result, and no logic of its own. The
//! program that adds the jobs to its registry says where their results go ([`Destination`]) and
//! how a lab is opened. The folder of the store and the engine program are paths, so only a
//! command line may name them: a tool passes ids, numbers and made-up names.

use std::path::PathBuf;
use std::sync::Arc;

use nvbase_jobs::{CancelToken, Failure, Outcome, ProgressSink};
use raul_job::{Entry, Face, Faces, Job, JobSpec, SpecDraft, SpecError, ToolSet, Verdict as Found};
use schemars::JsonSchema;
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::policy::{Classified, Destination, Withheld};
use crate::request::{
    EngineCheckResult, FixtureGenerate, FixtureResult, Reply, Request, RequestKind, RunsListResult,
    StatusResult, Verdict,
};
use crate::store::StoreError;
use crate::{Lab, LabError};

/// The feature page of the lab.
const PAGE: &str = "lab";

/// The help of the parameter `store`, which every job has.
const STORE: &str = "The folder of the lab store. It must be outside every git repository. Default: the variable \
                     `RAUL_LAB_STORE`, then `$XDG_STATE_HOME/raul-lab`.";

/// The help of the parameter `engine`.
const ENGINE: &str = "The engine program to drive. Default: the variable `RAUL_LAB_ENGINE`.";

/// The groups of the commands, as `(path, summary)`.
const GROUPS: [(&[&str], &str); 4] = [
    (
        &["lab"],
        "The development lab: checks for developers and their agents.",
    ),
    (&["lab", "engine"], "Work with the engine program."),
    (&["lab", "fixture"], "Work with synthetic fixtures."),
    (&["lab", "runs"], "Work with stored runs."),
];

/// What a command line says about where the lab is. What it leaves out comes from the environment.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Places {
    /// The folder of the lab store.
    pub store: Option<PathBuf>,
    /// The engine program to drive.
    pub engine: Option<PathBuf>,
}

/// The parameters of a job that needs the store alone.
#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
struct InStore {
    /// The folder of the lab store.
    store: Option<PathBuf>,
}

/// The parameters of a job that asks for the engine too.
#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
struct WithEngine {
    /// The folder of the lab store.
    store: Option<PathBuf>,
    /// The engine program to drive.
    engine: Option<PathBuf>,
}

impl WithEngine {
    fn places(self) -> Places {
        Places {
            store: self.store,
            engine: self.engine,
        }
    }
}

/// The parameters of `lab fixture generate`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Fixture {
    /// The name of the fixture: 1 to 40 lower-case letters, digits, `-` and `_`. It is an id, not a path.
    name: String,
    /// A made-up master file name ending in `.esm` or `.esp`. May be given several times.
    #[serde(default)]
    master: Vec<String>,
    /// Mark the plugin as a master file.
    #[serde(default)]
    master_flag: bool,
    /// The record count the header claims. Default: 0.
    #[serde(default)]
    records: u32,
    /// The folder of the lab store.
    #[serde(default)]
    store: Option<PathBuf>,
}

impl From<LabError> for Failure {
    fn from(error: LabError) -> Self {
        let text = error.to_string();
        match error {
            LabError::Invalid(_) => Self::invalid(text),
            LabError::FixtureExists
            | LabError::Store(
                StoreError::InsideRepository | StoreError::NoRoot | StoreError::Sandbox(_),
            ) => Self::refused(text),
            LabError::Store(_) => Self::failed(text),
        }
    }
}

impl From<Withheld> for Failure {
    fn from(withheld: Withheld) -> Self {
        Self::refused(withheld.to_string())
    }
}

/// How the jobs reach the lab, and where what they answer goes.
struct Shared {
    destination: Destination,
    open: Box<dyn Fn(Places) -> Result<Lab, LabError> + Send + Sync>,
}

impl Shared {
    fn answer(&self, places: Places, request: &Request) -> Result<Reply, Failure> {
        self.release((self.open)(places)?.handle(request)?)
    }

    /// Lets go of a result only as far as its class allows, for every job in one place.
    fn release(&self, reply: Classified<Reply>) -> Result<Reply, Failure> {
        Ok(reply.release(self.destination)?)
    }
}

fn entry<R: DeserializeOwned + 'static>(
    spec: JobSpec,
    shared: &Arc<Shared>,
    read: fn(R) -> (Places, Request),
) -> Arc<dyn Job> {
    let shared = Arc::clone(shared);
    Arc::new(Entry::new(
        spec,
        move |request: R, _: &mut dyn ProgressSink, cancel: &CancelToken| {
            if cancel.is_cancelled() {
                return Outcome::Cancelled;
            }
            let (places, request) = read(request);
            Outcome::<Reply, Failure>::from_result(shared.answer(places, &request))
        },
        text,
        found,
    ))
}

/// A spec of the lab: in its tool set, for the command line and the tool server.
fn draft<R: JsonSchema, O: JsonSchema>(path: &[&str], kind: RequestKind, help: &str) -> SpecDraft {
    JobSpec::of::<R, O>(path, kind.about(), help, PAGE)
        .tool_set(ToolSet::Lab)
        .faces(Faces::only(Face::Cli).with(Face::Mcp))
        .path_param("store")
        .param_help("store", STORE)
        .param_faces("store", Faces::only(Face::Cli))
}

/// The engine is a program, so a tool does not name it.
fn engine_of_the_command_line(draft: SpecDraft) -> SpecDraft {
    draft
        .path_param("engine")
        .param_help("engine", ENGINE)
        .param_faces("engine", Faces::only(Face::Cli))
}

/// The jobs of the lab, one for each request.
///
/// `open` opens the lab for one run of a job. Every result goes to `destination`, and one that may not go there is
/// refused.
///
/// # Errors
///
/// Fails when a spec is malformed, which a test of this crate rules out.
pub fn jobs(
    destination: Destination,
    open: impl Fn(Places) -> Result<Lab, LabError> + Send + Sync + 'static,
) -> Result<Vec<Arc<dyn Job>>, SpecError> {
    let shared = Arc::new(Shared {
        destination,
        open: Box::new(open),
    });
    let status = engine_of_the_command_line(draft::<WithEngine, StatusResult>(
        &["lab", "status"],
        RequestKind::Status,
        "Prints the version of the lab and of the engine protocol, how many runs the store holds, and whether an \
         engine program and a folder with game data are configured. It never says where they are. Makes no run.",
    ))
    .finish()?;
    let runs = draft::<InStore, RunsListResult>(
        &["lab", "runs", "list"],
        RequestKind::RunsList,
        "Prints the id, the verdict and the kind of every stored run. Makes no run.",
    )
    .finish()?;
    let fixture = draft::<Fixture, FixtureResult>(
        &["lab", "fixture", "generate"],
        RequestKind::FixtureGenerate,
        "The file holds the name, the masters and the numbers given here and nothing else, and is read back after it \
         is written. A fixture that exists is refused and never overwritten. Stores a run.",
    )
    .positional("name")
    .changes(true)
    .no_plan("It writes a new file into the lab store and never over one that is there.")
    .report(true)
    .finish()?;
    let engine = engine_of_the_command_line(draft::<WithEngine, EngineCheckResult>(
        &["lab", "engine", "check"],
        RequestKind::EngineCheck,
        "Starts the engine program, which lists its verbs, and compares them with the protocol. Of its answer only \
         the verbs are kept; other lines are counted. Without an engine program the verdict is `unavailable`, which \
         is no error. Stores a run.",
    ))
    .changes(true)
    .no_plan("It asks the engine program what it can do and stores the answer as a new run.")
    .report(true)
    .finish()?;
    Ok(vec![
        entry(status, &shared, |given: WithEngine| {
            (given.places(), Request::Status)
        }),
        entry(runs, &shared, |given: InStore| {
            let places = Places {
                store: given.store,
                engine: None,
            };
            (places, Request::RunsList)
        }),
        entry(fixture, &shared, |given: Fixture| {
            let places = Places {
                store: given.store,
                engine: None,
            };
            let request = FixtureGenerate {
                name: given.name,
                masters: given.master,
                master_flag: given.master_flag,
                record_count: given.records,
            };
            (places, Request::FixtureGenerate(request))
        }),
        entry(engine, &shared, |given: WithEngine| {
            (given.places(), Request::EngineCheck)
        }),
    ])
}

/// The groups of the commands of [`jobs`], as a registry takes them.
#[must_use]
pub fn groups() -> Vec<(Vec<String>, String)> {
    GROUPS
        .iter()
        .map(|(path, summary)| {
            let path = path.iter().map(|word| (*word).to_owned()).collect();
            (path, (*summary).to_owned())
        })
        .collect()
}

/// A run that failed is a problem found. One that could not be done is none: nothing was looked at.
fn found(reply: &Reply) -> Found {
    match reply {
        Reply::Fixture(FixtureResult {
            verdict: Verdict::Fail,
            ..
        })
        | Reply::EngineCheck(EngineCheckResult {
            verdict: Verdict::Fail,
            ..
        }) => Found::Problem,
        _ => Found::Clean,
    }
}

/// The reply as a few plain lines.
fn text(reply: &Reply) -> String {
    match reply {
        Reply::Status(status) => format!(
            "lab {}\nengine protocol: {}\nruns: {}\nengine configured: {}\ngame data configured: {}\nrequests: {}",
            status.lab_version,
            status.engine_protocol,
            status.runs,
            yes_no(status.engine_configured),
            yes_no(status.game_data_configured),
            status.requests.join(", ")
        ),
        Reply::RunsList(list) if list.runs.is_empty() => "no runs".to_owned(),
        Reply::RunsList(list) => {
            let lines: Vec<String> = list
                .runs
                .iter()
                .map(|run| format!("{}  {:<11}  {}", run.run_id, verdict(run.verdict), run.kind))
                .collect();
            lines.join("\n")
        }
        Reply::Fixture(fixture) => format!(
            "{}: {}\nrun: {}\n{} bytes, {} records, master file: {}\nmasters: {}",
            verdict(fixture.verdict),
            fixture.handle,
            fixture.run_id,
            fixture.bytes,
            fixture.record_count,
            yes_no(fixture.is_master),
            list_or_none(&fixture.masters)
        ),
        Reply::EngineCheck(check) => format!(
            "{}\nrun: {}\nverbs: {}\nmissing verbs: {}\nother lines: {}\nexit code: {}",
            verdict(check.verdict),
            check.run_id,
            list_or_none(&check.verbs),
            list_or_none(&check.missing_verbs),
            check.unknown_lines,
            check
                .exit_code
                .map_or_else(|| "none".to_owned(), |code| code.to_string())
        ),
    }
}

fn list_or_none(words: &[String]) -> String {
    if words.is_empty() {
        "none".to_owned()
    } else {
        words.join(", ")
    }
}

const fn yes_no(value: bool) -> &'static str {
    if value { "yes" } else { "no" }
}

const fn verdict(verdict: Verdict) -> &'static str {
    match verdict {
        Verdict::Running => "running",
        Verdict::Pass => "pass",
        Verdict::Fail => "fail",
        Verdict::Unavailable => "unavailable",
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use nvbase_jobs::{FailureKind, NoProgress};
    use raul_job::{Done, ParamKind, Registry, request_from_json, tool_description};
    use serde_json::{Value, json};

    use super::*;
    use crate::LabConfig;

    /// A fixed time: 2026-12-13 00:00:00 UTC.
    const NOW: u64 = 1_797_120_000;

    /// The jobs on a store in `folder`, with a clock that stands still. The places that a job is given are not used.
    fn registry(folder: &Path) -> Registry {
        let store = folder.join("store");
        let open = move |_: Places| {
            let mut config = LabConfig::new(store.clone());
            config.clock = || NOW;
            Lab::open(config)
        };
        Registry::new(jobs(Destination::Remote, open).unwrap(), groups()).unwrap()
    }

    /// An output without the version of Raul, which every release changes.
    fn unversioned(output: &str) -> String {
        output.replace(include_str!("../../raul/version.txt").trim(), "[version]")
    }

    fn run(registry: &Registry, name: &str, request: Value) -> Outcome<Done, Failure> {
        let job = registry.by_name(name).unwrap();
        job.run(request, &mut NoProgress, &CancelToken::new())
    }

    fn done(registry: &Registry, name: &str, request: Value) -> Done {
        match run(registry, name, request) {
            Outcome::Completed(done) => done,
            other => panic!("{name}: {other:?}"),
        }
    }

    #[test]
    fn every_request_of_the_lab_is_a_job_with_its_name_and_its_words() {
        let dir = tempfile::tempdir().unwrap();
        let registry = registry(dir.path());
        let mut jobs: Vec<(String, String)> = registry
            .specs()
            .map(|spec| (spec.name.clone(), spec.summary.clone()))
            .collect();
        jobs.sort();
        let mut requests =
            RequestKind::ALL.map(|kind| (format!("lab_{}", kind.name()), kind.about().to_owned()));
        requests.sort();
        assert_eq!(jobs, requests);
        for spec in registry.specs() {
            assert_eq!(spec.tool_set, ToolSet::Lab, "{}", spec.name);
            assert_eq!(spec.faces.list(), [Face::Cli, Face::Mcp], "{}", spec.name);
        }
    }

    #[test]
    fn the_feature_page_shows_every_command() {
        let page = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/features/lab.md");
        let page = std::fs::read_to_string(page).unwrap();
        let dir = tempfile::tempdir().unwrap();
        for spec in registry(dir.path()).specs() {
            let command = format!("cargo xtask {}", spec.command());
            assert!(page.contains(&command), "{command}");
        }
    }

    #[test]
    fn a_tool_passes_ids_and_numbers_and_never_a_path() {
        let dir = tempfile::tempdir().unwrap();
        let registry = registry(dir.path());
        for spec in registry.specs() {
            for param in &spec.params {
                let path = param.kind == ParamKind::Path;
                assert_eq!(path, ["store", "engine"].contains(&param.name.as_str()));
                assert_eq!(
                    path,
                    !param.faces.contains(Face::Mcp),
                    "{} {}",
                    spec.name,
                    param.name
                );
            }
        }
        let fixture = registry.by_name("lab_fixture_generate").unwrap().spec();
        let tool = tool_description(fixture);
        let taken: Vec<&String> = tool.input_schema["properties"]
            .as_object()
            .unwrap()
            .keys()
            .collect();
        assert_eq!(taken, ["master", "master_flag", "name", "records"]);
        for (job, param) in [
            ("lab_status", "store"),
            ("lab_status", "engine"),
            ("lab_engine_check", "engine"),
            ("lab_fixture_generate", "store"),
        ] {
            let spec = registry.by_name(job).unwrap().spec();
            let refused = request_from_json(spec, Face::Mcp, &json!({param: "/made/up"}));
            assert_eq!(
                refused.unwrap_err().to_string(),
                format!("`{param}` cannot be given on the mcp"),
                "{job}"
            );
        }
        let unknown = json!({"name": "a", "path": "/made/up"});
        assert!(request_from_json(fixture, Face::Mcp, &unknown).is_err());
    }

    #[test]
    fn the_command_line_says_where_the_store_and_the_engine_are() {
        let refuse = |places: Places| {
            assert_eq!(places.store.as_deref(), Some(Path::new("S")));
            Err(if places.engine.as_deref() == Some(Path::new("E")) {
                LabError::FixtureExists
            } else {
                LabError::Store(StoreError::NoRoot)
            })
        };
        let registry =
            Registry::new(jobs(Destination::LocalSession, refuse).unwrap(), groups()).unwrap();
        for (name, request, engine) in [
            ("lab_status", json!({"store": "S", "engine": "E"}), true),
            (
                "lab_engine_check",
                json!({"store": "S", "engine": "E"}),
                true,
            ),
            ("lab_runs_list", json!({"store": "S"}), false),
            (
                "lab_fixture_generate",
                json!({"store": "S", "name": "a"}),
                false,
            ),
        ] {
            let Outcome::Failed(failure) = run(&registry, name, request) else {
                panic!("{name}");
            };
            let seen = failure.summary.contains("fixture");
            assert_eq!(seen, engine, "{name}: {failure}");
        }
    }

    #[test]
    fn a_result_goes_only_where_its_class_allows() {
        let shared = |destination| Shared {
            destination,
            open: Box::new(|_| Err(LabError::FixtureExists)),
        };
        let reply = || Reply::RunsList(RunsListResult { runs: Vec::new() });
        let (remote, local) = (
            shared(Destination::Remote),
            shared(Destination::LocalSession),
        );
        assert!(remote.release(Classified::shareable(reply())).is_ok());
        assert!(local.release(Classified::local_only(reply())).is_ok());
        for (shared, value) in [
            (&remote, Classified::local_only(reply())),
            (&remote, Classified::private(reply())),
            (&local, Classified::private(reply())),
        ] {
            assert_eq!(
                shared.release(value).unwrap_err().kind,
                FailureKind::Refused
            );
        }
    }

    #[test]
    fn what_was_refused_is_told_by_its_kind_and_without_the_value() {
        let dir = tempfile::tempdir().unwrap();
        let made = registry(dir.path());
        let failure = |registry: &Registry, name: &str| {
            let request = json!({"name": name});
            match run(registry, "lab_fixture_generate", request) {
                Outcome::Failed(failure) => failure,
                other => panic!("{other:?}"),
            }
        };
        let path = failure(&made, "../made/up");
        assert_eq!(path.kind, FailureKind::Invalid);
        assert!(!path.summary.contains("made/up"), "{path}");
        done(&made, "lab_fixture_generate", json!({"name": "once"}));
        assert_eq!(failure(&made, "once").kind, FailureKind::Refused);

        let checkout = tempfile::tempdir().unwrap();
        std::fs::create_dir(checkout.path().join(".git")).unwrap();
        let inside = failure(&registry(checkout.path()), "a");
        assert_eq!(inside.kind, FailureKind::Refused);
        assert_eq!(
            inside.summary,
            "the lab store must be outside every git repository"
        );
        assert!(!checkout.path().join("store").exists());
    }

    #[test]
    fn only_a_run_that_failed_is_a_problem() {
        let check = |verdict| {
            Reply::EngineCheck(EngineCheckResult {
                run_id: String::new(),
                verbs: Vec::new(),
                missing_verbs: Vec::new(),
                unknown_lines: 0,
                exit_code: None,
                verdict,
            })
        };
        assert_eq!(found(&check(Verdict::Fail)), Found::Problem);
        assert_eq!(found(&check(Verdict::Pass)), Found::Clean);
        assert_eq!(found(&check(Verdict::Unavailable)), Found::Clean);
    }

    #[test]
    fn a_job_that_was_stopped_before_it_began_makes_no_run() {
        let dir = tempfile::tempdir().unwrap();
        let registry = registry(dir.path());
        let stopped = CancelToken::new();
        stopped.cancel();
        let job = registry.by_name("lab_engine_check").unwrap();
        let outcome = job.run(json!({}), &mut NoProgress, &stopped);
        assert_eq!(outcome, Outcome::Cancelled);
        assert!(!dir.path().join("store").exists());
    }

    #[test]
    fn json_output() {
        let dir = tempfile::tempdir().unwrap();
        let registry = registry(dir.path());
        let output = |name: &str, request: Value| {
            let done = done(&registry, name, request);
            let schema = &registry.by_name(name).unwrap().spec().outcome_schema;
            let described: Vec<&String> =
                schema["properties"].as_object().unwrap().keys().collect();
            let mut given: Vec<&String> = done.value.as_object().unwrap().keys().collect();
            given.sort();
            assert_eq!(given, described, "{name}");
            serde_json::to_string_pretty(&done.value).unwrap()
        };
        insta::assert_snapshot!("status_json", unversioned(&output("lab_status", json!({}))));
        insta::assert_snapshot!(
            "fixture_json",
            output(
                "lab_fixture_generate",
                json!({"name": "made-up", "master": ["Made Up.esm"]})
            )
        );
        insta::assert_snapshot!("engine_check_json", output("lab_engine_check", json!({})));
        insta::assert_snapshot!("runs_json", output("lab_runs_list", json!({})));
    }

    #[test]
    fn plain_output() {
        let dir = tempfile::tempdir().unwrap();
        let registry = registry(dir.path());
        let output = |name: &str, request: Value| done(&registry, name, request).text;
        insta::assert_snapshot!("runs_plain_empty", output("lab_runs_list", json!({})));
        insta::assert_snapshot!(
            "fixture_plain",
            output("lab_fixture_generate", json!({"name": "made-up"}))
        );
        insta::assert_snapshot!("engine_check_plain", output("lab_engine_check", json!({})));
        insta::assert_snapshot!("runs_plain", output("lab_runs_list", json!({})));
        insta::assert_snapshot!(
            "status_plain",
            unversioned(&output("lab_status", json!({})))
        );
    }
}
