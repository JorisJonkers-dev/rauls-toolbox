// SPDX-License-Identifier: GPL-3.0-only

//! The tools and data files that Raul did not make and that it pins: `raul tools`. The rules of the lock file, the
//! store and the confirmations are those of `nvmod-tools`. The add-ons that Raul makes itself are here too.

pub(crate) mod addons;
#[cfg(test)]
mod tests;

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use nvbase_jobs::{CancelToken, Event, Failure, Outcome, Part, ProgressSink};
use nvmod_tools::{Acquire, AcquireError, Store, ToolEntry, ToolState, Toolbox};
use raul_job::{ChangingEntry, Entry, Job, JobSpec, Planned, SpecError, Verdict};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::env::{Env, KnownInstance};
use crate::family::Family;
use crate::instance::{WITH_PATHS, clean, names_instance};
use crate::on_instance::on_instance;
use crate::seams::Program;

const PAGE: &str = "pinned-tools";

/// What `tools list` and `tools verify` are asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct ToolsRequest {
    /// The name of the Instance whose confirmed checksums count. Without it, the current Instance, if there is one.
    pub instance: Option<String>,
    /// Another lock file than the one of Raul. It is trusted as written.
    pub lock: Option<PathBuf>,
}

/// What `tools fetch` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ToolFetchRequest {
    /// The name of the tool.
    pub tool: String,
    /// The name of the Instance whose confirmed checksums count. Without it, the current Instance, if there is one.
    #[serde(default)]
    pub instance: Option<String>,
    /// Another lock file than the one of Raul. It is trusted as written.
    #[serde(default)]
    pub lock: Option<PathBuf>,
}

/// What `tools trust` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ToolTrustRequest {
    /// The name of the tool.
    pub tool: String,
    /// Its version in the lock file.
    pub tool_version: String,
    /// The SHA-256 of the file, once you compared it with what the publisher says. Without it, the command only shows
    /// which one the download has.
    #[serde(default)]
    pub sha256: Option<String>,
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// Another lock file than the one of Raul. It is trusted as written.
    #[serde(default)]
    pub lock: Option<PathBuf>,
}

names_instance!(ToolTrustRequest);

/// What `tools run` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ToolRunRequest {
    /// The name of the tool.
    pub tool: String,
    /// The arguments of the tool, one word each. Those that start with a hyphen come after `--`.
    #[serde(default)]
    pub args: Vec<String>,
    /// How many seconds the tool may run. After that it is made to stop, which is a failure. Without it, there is no
    /// limit.
    #[serde(default)]
    pub time_limit: Option<u64>,
    /// The name of the Instance whose confirmed checksums count. Without it, the current Instance, if there is one.
    #[serde(default)]
    pub instance: Option<String>,
    /// Another lock file than the one of Raul. It is trusted as written.
    #[serde(default)]
    pub lock: Option<PathBuf>,
}

/// One pinned tool.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Tool {
    /// Its name.
    pub name: String,
    /// Its version.
    pub version: String,
    /// `linked`, `no-asset`, `needs-trust`, `not-fetched`, `verified` or `corrupt`.
    pub state: String,
    /// What a person should know about it.
    pub detail: String,
}

/// The pinned tools.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Tools {
    /// The tools, in the order of the lock file.
    pub tools: Vec<Tool>,
}

/// A tool that is in the store now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ToolFetched {
    /// Its name.
    pub tool: String,
    /// Its version.
    pub version: String,
    /// Its file.
    pub path: PathBuf,
    /// The SHA-256 of the file.
    pub sha256: String,
    /// Whether it was downloaded now. If not, it was here already.
    pub fetched: bool,
    /// The checks it passed, one line each.
    pub checks: Vec<String>,
}

/// A checksum that is confirmed now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ToolTrusted {
    /// The name of the tool.
    pub tool: String,
    /// Its version.
    pub version: String,
    /// The confirmed SHA-256.
    pub sha256: String,
    /// The file of the Instance that records it.
    pub recorded_in: PathBuf,
}

/// How a tool ended.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ToolRan {
    /// The name of the tool.
    pub tool: String,
    /// Its exit code.
    pub exit_code: i32,
    /// The first line that it wrote to its standard error, when it did not end well.
    pub first_error: Option<String>,
}

impl ToolRan {
    fn text(&self) -> String {
        let ended = format!("{} ended with exit code {}", self.tool, self.exit_code);
        match &self.first_error {
            Some(line) => format!("{ended}: {line}"),
            None => ended,
        }
    }
}

/// What a plan to confirm a checksum depends on.
#[derive(Debug, Serialize, Deserialize)]
struct TrustPlan {
    sha256: String,
}

/// The failure that `error` is, with the same words.
fn fail(error: &AcquireError) -> Failure {
    match error {
        AcquireError::Refused(why) => Failure::refused(why),
        AcquireError::Verification(why) => Failure::corrupt(format!("{why}; the file is not used")),
        AcquireError::Failed(why) => Failure::failed(why),
    }
}

/// The pinned tools with the confirmations of the Instance `instance`, or without a name of the current one, if there
/// is one.
fn toolbox(env: &Env, instance: Option<&str>, lock: Option<&Path>) -> Result<Toolbox, Failure> {
    let instance = match env.resolve_instance(instance) {
        Ok(known) => Some(known.folder.as_path()),
        Err(failure) if instance.is_some() => return Err(failure),
        Err(_) => None,
    };
    opened(env, instance, lock)
}

fn opened(env: &Env, instance: Option<&Path>, lock: Option<&Path>) -> Result<Toolbox, Failure> {
    let Some(store) = env.tools.clone() else {
        return Err(Failure::refused(
            "this program does not know where the tools are kept",
        ));
    };
    Toolbox::open(lock, Store::new(store), instance).map_err(|error| fail(&error))
}

/// Calls `run` with what fetches a tool.
fn fetching<T>(
    env: &Env,
    cancel: &CancelToken,
    run: impl FnOnce(&Acquire) -> Result<T, AcquireError>,
) -> Outcome<T, Failure> {
    let fetcher = match env.fetcher() {
        Ok(fetcher) => fetcher,
        Err(failure) => return Outcome::Failed(failure),
    };
    // The fetch obeys the token of the run that this thread works for.
    let _scope = cancel.scope();
    let done = run(&Acquire {
        fetcher,
        gh: Path::new("gh"),
        retry_delay: Duration::from_secs(1),
        // The toolbox puts its own store and its own confirmations here.
        store: &Store::new(PathBuf::new()),
        trust: None,
    });
    match done {
        Err(_) if cancel.is_cancelled() => Outcome::Cancelled,
        done => Outcome::from_result(done.map_err(|error| fail(&error))),
    }
}

/// `entry` as a person reads it.
fn tool_of(toolbox: &Toolbox, entry: &ToolEntry) -> Tool {
    let ToolEntry { name, version, .. } = entry;
    let (state, detail) = match toolbox.state(entry) {
        ToolState::Linked { tag } => ("linked", format!("part of Raul, from the tag {tag}")),
        ToolState::NoAsset { platform } => ("no-asset", format!("no file for {platform}")),
        ToolState::NeedsTrust => (
            "needs-trust",
            format!("no pinned checksum; `raul tools trust {name} {version}` confirms one"),
        ),
        ToolState::NotFetched { .. } => (
            "not-fetched",
            format!("`raul tools fetch {name}` downloads it"),
        ),
        ToolState::Verified { sha256 } => ("verified", format!("SHA-256 {sha256}")),
        ToolState::Corrupt { sha256, found } => (
            "corrupt",
            format!(
                "the stored file has SHA-256 {found}, expected {sha256}; it is not used, and `raul tools fetch {name}` \
                 downloads it again"
            ),
        ),
    };
    Tool {
        name: name.clone(),
        version: version.clone(),
        state: state.to_owned(),
        detail,
    }
}

impl Tools {
    fn text(&self) -> String {
        let line = |tool: &Tool| {
            let Tool {
                name,
                version,
                state,
                detail,
            } = tool;
            format!("{name} {version}: {} ({detail})", state.replace('-', " "))
        };
        let lines: Vec<String> = self.tools.iter().map(line).collect();
        lines.join("\n")
    }

    /// A stored file with another checksum fails the check.
    fn verdict(&self) -> Verdict {
        if self.tools.iter().any(|tool| tool.state == "corrupt") {
            Verdict::Unverified
        } else {
            Verdict::Clean
        }
    }
}

/// `tools list` and `tools verify`, which differ in what a corrupt file means.
fn states(
    env: &Env,
    word: &str,
    summary: &str,
    help: &str,
    verdict: fn(&Tools) -> Verdict,
) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<ToolsRequest, Tools>(&["tools", word], summary, help, PAGE)
        .path_param("lock")
        .param_faces("lock", WITH_PATHS)
        .report(true)
        .finish()?;
    let env = env.clone();
    Ok(Arc::new(Entry::new(
        spec,
        move |request: ToolsRequest, _progress: &mut dyn ProgressSink, _cancel: &CancelToken| {
            let toolbox = toolbox(&env, request.instance.as_deref(), request.lock.as_deref());
            Outcome::from_result(toolbox.map(|toolbox| {
                let tools = toolbox.tools().iter();
                Tools {
                    tools: tools.map(|entry| tool_of(&toolbox, entry)).collect(),
                }
            }))
        },
        Tools::text,
        verdict,
    )))
}

/// The tool `name` of the lock file that `toolbox` reads, when something says which file is the right one. `instance`
/// and `lock` are as the request has them, for the command that comes first otherwise.
fn checkable(
    toolbox: &Toolbox,
    name: &str,
    instance: Option<&str>,
    lock: Option<&Path>,
) -> Result<ToolEntry, Failure> {
    let entry = toolbox.tool(name).map_err(|e| fail(&e))?.clone();
    if toolbox.state(&entry) != ToolState::NeedsTrust {
        return Ok(entry);
    }
    let (tool, version) = (&entry.name, &entry.version);
    let why = format!(
        "{tool} {version} has no pinned checksum, so nothing says that the download is the right file. Raul can show \
         which one the download has, for you to compare with what the publisher says"
    );
    // Without the checksum, so that the person compares it before it is recorded.
    let request =
        json!({"tool": tool, "tool_version": version, "instance": instance, "lock": lock});
    Err(Failure::refused(why).with_first("tools_trust", request))
}

/// The toolbox and the tool of `request`, when the tool can be fetched. One without a pinned checksum has to be
/// confirmed first, and the refusal says how.
fn to_fetch(env: &Env, request: &ToolFetchRequest) -> Result<(Toolbox, ToolEntry), Failure> {
    let (instance, lock) = (request.instance.as_deref(), request.lock.as_deref());
    let toolbox = toolbox(env, instance, lock)?;
    let entry = checkable(&toolbox, &request.tool, instance, lock)?;
    toolbox.may_fetch(&entry).map_err(|e| fail(&e))?;
    Ok((toolbox, entry))
}

/// The file of the tool of `request` and its checksum, when it is in the store and is the right one.
fn to_run(env: &Env, request: &ToolRunRequest) -> Result<(PathBuf, String), Failure> {
    let (instance, lock) = (request.instance.as_deref(), request.lock.as_deref());
    let toolbox = toolbox(env, instance, lock)?;
    let entry = checkable(&toolbox, &request.tool, instance, lock)?;
    toolbox.program(&request.tool).map_err(|error| {
        let failure = fail(&error);
        match toolbox.state(&entry) {
            ToolState::NotFetched { .. } | ToolState::Corrupt { .. } => failure.with_first(
                "tools_fetch",
                json!({"tool": entry.name, "instance": instance, "lock": lock}),
            ),
            _ => failure,
        }
    })
}

fn fetched_text(done: &ToolFetched) -> String {
    let did = if done.fetched {
        "downloaded"
    } else {
        "here already"
    };
    let mut lines = vec![format!(
        "{did}: {} {} is at {}",
        done.tool,
        done.version,
        done.path.display()
    )];
    lines.extend(done.checks.iter().map(|check| format!("  {check}")));
    lines.join("\n")
}

/// `tools fetch`.
fn fetch(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<ToolFetchRequest, ToolFetched>(
        &["tools", "fetch"],
        "Download a tool that Raul pins.",
        "Downloads a tool or data file from the address in the lock file, checks it against the pinned checksum, and \
         keeps it in the store of Raul. A tool with a pinned attestation is checked with `gh` too. A file that fails a \
         check is thrown away. The command shows what it downloads and asks before it does; --yes does not ask, and \
         --dry-run downloads nothing.",
        PAGE,
    )
    .positional("tool")
    .path_param("lock")
    .param_faces("lock", WITH_PATHS)
    .changes(true)
    .finish()?;
    let (planning, running) = (env.clone(), env.clone());
    Ok(Arc::new(ChangingEntry::new(
        spec,
        move |request: &ToolFetchRequest, _: &mut dyn ProgressSink, _: &CancelToken| {
            Outcome::from_result(to_fetch(&planning, request).map(|(toolbox, entry)| {
                let tool = tool_of(&toolbox, &entry);
                let url = entry.asset_here().map_or("", |asset| asset.url.as_str());
                let line = format!("download {} {} from {url}", tool.name, tool.version);
                Planned {
                    changes: if tool.state == "verified" {
                        vec![]
                    } else {
                        vec![line]
                    },
                    data: tool,
                }
            }))
        },
        move |request: ToolFetchRequest,
              plan: Tool,
              progress: &mut dyn ProgressSink,
              cancel: &CancelToken| {
            let (toolbox, entry) = match to_fetch(&running, &request) {
                Ok(found) => found,
                Err(failure) => return Outcome::Failed(failure),
            };
            if tool_of(&toolbox, &entry) != plan {
                return Outcome::Failed(Failure::refused(
                    "the lock file or the store changed since the plan; nothing was downloaded. Run the command again",
                ));
            }
            progress.report(&Event::new("tools.fetch", 0, 0));
            fetching(&running, cancel, |with| toolbox.fetch(&entry, with)).map(|done| ToolFetched {
                tool: plan.name,
                version: plan.version,
                path: done.path,
                sha256: done.sha256,
                fetched: done.fetched,
                checks: done.checks,
            })
        },
        fetched_text,
        clean,
    )))
}

/// `tools trust`.
fn trust(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<ToolTrustRequest, ToolTrusted>(
        &["tools", "trust"],
        "Confirm the checksum of a tool that the lock file pins without one.",
        "Downloads the tool and says which SHA-256 it has. Compare that with what the publisher says, and give it with \
         --sha256 to record it for the Instance; then the tool can be downloaded and used. Without --sha256 nothing is \
         recorded. The command shows what it would record and asks before it does; --yes does not ask, and --dry-run \
         records nothing.",
        PAGE,
    )
    .positional("tool")
    .positional("tool_version")
    .path_param("lock")
    .param_faces("lock", WITH_PATHS)
    .changes(true)
    .finish()?;
    let (planning, running) = (env.clone(), env.clone());
    on_instance(
        env,
        spec,
        move |instance: &KnownInstance, request: &ToolTrustRequest, progress, cancel| {
            let toolbox = match opened(&planning, Some(&instance.folder), request.lock.as_deref()) {
                Ok(toolbox) => toolbox,
                Err(failure) => return Outcome::Failed(failure),
            };
            progress.report(&Event::new("tools.fetch", 0, 0));
            let ToolTrustRequest {
                tool,
                tool_version: version,
                ..
            } = request;
            let given = request.sha256.as_deref();
            let seen = fetching(&planning, cancel, |with| {
                toolbox.seen(tool, version, given, with)
            });
            match seen {
                Outcome::Completed(sha256) if given.is_some() => Outcome::Completed(Planned {
                    changes: vec![format!(
                        "record for the Instance `{}` that {tool} {version} has SHA-256 {sha256}",
                        instance.name
                    )],
                    data: TrustPlan { sha256 },
                }),
                Outcome::Completed(sha256) => Outcome::Failed(Failure::refused(format!(
                    "the download of {tool} {version} has SHA-256 {sha256}; nothing was recorded. Compare it with what \
                     the publisher says, then run the command again with --sha256 {sha256}"
                ))),
                Outcome::Cancelled => Outcome::Cancelled,
                Outcome::Failed(failure) => Outcome::Failed(failure),
            }
        },
        move |instance: &KnownInstance, request: ToolTrustRequest, plan: TrustPlan, _, _| {
            let toolbox = opened(&running, Some(&instance.folder), request.lock.as_deref());
            Outcome::from_result(toolbox.and_then(|mut toolbox| {
                let ToolTrustRequest {
                    tool,
                    tool_version: version,
                    ..
                } = request;
                let recorded_in = toolbox
                    .confirm(&tool, &version, &plan.sha256)
                    .map_err(|error| fail(&error))?;
                Ok(ToolTrusted {
                    tool,
                    version,
                    sha256: plan.sha256,
                    recorded_in,
                })
            }))
        },
        |done: &ToolTrusted| {
            format!(
                "done: recorded {} {} with SHA-256 {} in {}",
                done.tool,
                done.version,
                done.sha256,
                done.recorded_in.display()
            )
        },
        clean,
    )
}

/// `tools run`.
fn run(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<ToolRunRequest, ToolRan>(
        &["tools", "run"],
        "Run a tool that was downloaded.",
        "Starts a tool from the store with the arguments after `--`, once its checksum is found right again, and waits \
         until it has ended, however long that takes, or until --time-limit. It gets a small environment and no shell, and \
         what it prints is shown. The command ends as a problem when the tool does, and says the first line of its \
         error output.",
        PAGE,
    )
    .positional("tool")
    .positional("args")
    .path_param("lock")
    .faces(WITH_PATHS)
    .changes(true)
    .no_plan("what a tool changes is up to its arguments, which only the tool knows")
    .finish()?;
    let env = env.clone();
    Ok(Arc::new(Entry::new(
        spec,
        move |request: ToolRunRequest, progress: &mut dyn ProgressSink, cancel: &CancelToken| {
            if request.time_limit == Some(0) {
                return Outcome::Failed(Failure::refused(
                    "a tool cannot run for 0 seconds, so it was not started; leave --time-limit out for no limit",
                ));
            }
            let ready = to_run(&env, &request)
                .and_then(|(file, sha256)| Ok((env.programs()?, file, sha256)));
            let (programs, file, sha256) = match ready {
                Ok(ready) => ready,
                Err(failure) => return Outcome::Failed(failure),
            };
            let program = Program {
                name: request.tool.clone(),
                file,
                args: request.args.into_iter().map(OsString::from).collect(),
                sha256: Some(sha256),
                time_limit: request.time_limit.map(Duration::from_secs),
                ..Program::default()
            };
            let mut line = |line: &str| {
                progress.part(Part {
                    text: line,
                    json: &json!({ "line": line }).to_string(),
                });
            };
            programs
                .run_to_exit(&program, &mut line, cancel)
                .map(|exit| ToolRan {
                    tool: request.tool,
                    exit_code: exit.code,
                    first_error: exit.first_error.filter(|_| exit.code != 0),
                })
        },
        ToolRan::text,
        |ran: &ToolRan| {
            if ran.exit_code == 0 {
                Verdict::Clean
            } else {
                Verdict::Problem
            }
        },
    )))
}

/// The jobs and the groups of this family.
pub(crate) fn family(env: &Env) -> Result<Family, SpecError> {
    let tools = Family::new()
        .group(
            &["tools"],
            "List, download, check and run the tools that Raul pins.",
        )
        .job(states(
            env,
            "list",
            "List the tools that Raul pins and where each stands.",
            "Lists the tools and data files that the lock file of Raul pins: whether each is part of Raul, downloaded, or \
             missing. It reads only.",
            clean,
        )?)
        .job(states(
            env,
            "verify",
            "Check the stored tools against their checksums.",
            "Does what `raul tools list` does, and ends with exit code 3 when a stored file is not the pinned \
             one. Such a file is never used.",
            Tools::verdict,
        )?)
        .job(fetch(env)?)
        .job(trust(env)?)
        .job(run(env)?);
    addons::jobs(env, tools)
}
