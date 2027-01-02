// SPDX-License-Identifier: GPL-3.0-only

//! The versions of nv-rs on this machine: which one runs, which one is kept to roll back to, and which releases an
//! update takes. Every Instance that is played with nv-rs uses the same one. The store and its rules are in
//! `raul_core::engine`; this is what the person asks and is told. `engine install` also gets nvengine, which has no
//! channel and no check of an Instance yet.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use nvbase_jobs::{CancelToken, Event, Failure, NoProgress, Outcome, ProgressSink};
use raul_core::build_info;
use raul_core::engine::{self, Candidate, Channel, Kept, Kind, Probe, Status, UpdateError};
use raul_job::{ChangingEntry, Face, Faces, Job, JobSpec, Planned, SpecError};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{EngineName, ask, chosen};
use crate::env::Env;
use crate::family::Family;
use crate::instance::clean;
use crate::seams::Held;

const PAGE: &str = "engines-and-versions";

/// A program of the engine is fetched, changed or removed by a person: a tool server does none of it.
pub(super) const PERSON: Faces = Faces::only(Face::Cli).with(Face::Window);

const OUT_OF_DATE: &str = "the plan is out of date: the versions of nv-rs on this machine changed since it was made. \
                           Nothing was done; make the plan again";

/// Where the releases of the engine come from, for this build.
#[derive(Clone)]
pub(super) struct Releases {
    /// Whether this build was made from a checkout. It is offered none.
    pub development: bool,
    /// The part of the name of an archive that says which system it is for.
    pub system: &'static str,
    /// The versions that this Raul was tested with.
    pub tested: &'static [&'static str],
    /// Asks a version what it is, and lets it check an Instance.
    pub probe: Arc<dyn Probe + Send + Sync>,
    /// The engine product whose releases are read. nv-rs stays the one the commands manage, as before.
    pub product: engine::Product,
}

impl Releases {
    /// Those of this program.
    pub(super) fn of_this_program() -> Self {
        Self {
            development: build_info::development(),
            system: engine::system_marker(),
            tested: engine::TESTED,
            probe: Arc::new(engine::Program),
            product: engine::Product::NvRs,
        }
    }
}

/// Which releases an update of nv-rs takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum EngineChannel {
    /// Only the versions that this Raul was tested with.
    Stable,
    /// The newest one, also a development build.
    Rolling,
}

impl EngineChannel {
    const fn of(channel: Channel) -> Self {
        match channel {
            Channel::Stable => Self::Stable,
            Channel::Rolling => Self::Rolling,
        }
    }

    const fn channel(self) -> Channel {
        match self {
            Self::Stable => Channel::Stable,
            Self::Rolling => Channel::Rolling,
        }
    }

    fn word(self) -> &'static str {
        self.channel().name()
    }
}

/// What a release is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum EngineBuild {
    /// A release for players.
    Release,
    /// A development build.
    Dev,
    /// A preview.
    Preview,
}

impl EngineBuild {
    const fn of(kind: Kind) -> Self {
        match kind {
            Kind::Release => Self::Release,
            Kind::Dev => Self::Dev,
            Kind::Preview => Self::Preview,
        }
    }

    /// What to say of it after its version.
    const fn words(self) -> &'static str {
        match self {
            Self::Release => "",
            Self::Dev => ", a development build",
            Self::Preview => ", a preview",
        }
    }
}

/// A release that `engine update` gets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct EngineOffer {
    /// Its version.
    pub version: String,
    /// What it is.
    pub build: EngineBuild,
    /// What is new in it, one line for each change, from the manifest of the nv-rs release. Only nv-rs is offered
    /// here; `engine install` of nvengine shows no notes yet.
    pub notes: Vec<String>,
}

/// The versions of nv-rs on this machine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct EngineVersions {
    /// Which releases an update takes.
    pub channel: EngineChannel,
    /// The version that runs. None when there is none.
    pub active: Option<String>,
    /// The version that `engine rollback` rolls back to.
    pub previous: Option<String>,
    /// Every version that is here, the newest first.
    pub installed: Vec<String>,
    /// The release that `engine update` downloads, when it was looked up and the channel has one.
    pub offered: Option<EngineOffer>,
}

/// What `engine channel` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EngineChannelRequest {
    /// Which releases an update takes: `stable`, those this Raul was tested with, or `rolling`, the newest one.
    pub channel: EngineChannel,
}

/// The channel, before and after.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct EngineChannelChange {
    /// What an update took.
    pub old: EngineChannel,
    /// What it takes now.
    pub new: EngineChannel,
}

/// What `engine update` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct EngineUpdateRequest {
    /// The name of the Instance that the new version checks before it runs. Without it, the current Instance.
    pub instance: Option<String>,
    /// The version to update to, such as 0.27.0. Without it, the newest one of the channel.
    pub to: Option<String>,
}

/// What `engine update` did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct EngineUpdated {
    /// The version that runs now.
    pub version: String,
    /// The version that ran before, which is kept to roll back to.
    pub before: Option<String>,
    /// Whether it was downloaded. It was not when it was here already.
    pub downloaded: bool,
    /// The Instances that are played with nv-rs, by name.
    pub players: Vec<String>,
}

/// What `engine rollback` is asked: nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct EngineRollbackRequest {}

/// What `engine rollback` did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct EngineRolledBack {
    /// The version that ran before. The next rollback rolls back to it.
    pub from: Option<String>,
    /// The version that runs now.
    pub to: String,
    /// The Instances that are played with nv-rs, by name.
    pub players: Vec<String>,
}

/// What `engine remove` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EngineRemoveRequest {
    /// The version to remove, such as 0.27.0.
    pub release: String,
}

/// What `engine remove` did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct EngineRemoved {
    /// The version that is gone.
    pub version: String,
    /// The versions that are still here, the newest first.
    pub installed: Vec<String>,
}

/// What `engine update` is about to get.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Wanted {
    version: String,
    build: EngineBuild,
    /// The version that runs now.
    before: Option<String>,
    /// Whether it is on this machine already.
    here: bool,
    /// The Instance that it checks.
    instance: String,
    players: Vec<String>,
}

/// The folder of the versions. The commands of this file manage nv-rs, as before.
fn store(env: &Env) -> Result<PathBuf, Failure> {
    let data = env.data.as_ref().ok_or_else(|| {
        Failure::refused("this machine has no folder where Raul keeps the engines")
    })?;
    Ok(engine::store(data, engine::Product::NvRs))
}

fn state(env: &Env) -> Result<Status, Failure> {
    engine::status(&store(env)?).map_err(Failure::failed)
}

/// A version as a person writes it: a `v` before it may be there.
fn version_of(text: &str) -> &str {
    text.strip_prefix('v').unwrap_or(text)
}

/// The names in `names` as one part of a sentence.
fn listed(names: &[String]) -> String {
    let names: Vec<String> = names.iter().map(|name| format!("`{name}`")).collect();
    names.join(", ")
}

/// The Instances that are played with nv-rs. One whose file cannot be read is played with nothing.
fn players(env: &Env, cancel: &CancelToken) -> Vec<String> {
    let with_nv_rs = env.instances.iter().filter(|instance| {
        let engine = chosen(instance, &mut NoProgress, cancel);
        matches!(engine, Outcome::Completed(EngineName::NvRs))
    });
    with_nv_rs.map(|instance| instance.name.clone()).collect()
}

/// The line of a plan, or of an answer, that says which Instances the change is for.
fn for_whom(players: &[String]) -> String {
    if players.is_empty() {
        "no Instance is played with nv-rs; `raul engine use nv-rs` chooses it".to_owned()
    } else {
        format!(
            "these Instances are played with it from the next start: {}",
            listed(players)
        )
    }
}

/// What `one` says of every Instance, and why the engine does not change now when it refuses one.
fn of_all<T>(env: &Env, one: impl Fn(&Path) -> Result<T, Failure>) -> Result<Vec<T>, Failure> {
    let mut seen = BTreeSet::new();
    let mut all = Vec::new();
    for instance in &env.instances {
        let folder = &instance.folder;
        if !seen.insert(folder.canonicalize().unwrap_or_else(|_| folder.clone())) {
            continue;
        }
        all.push(one(folder).map_err(|failure| Failure {
            summary: format!(
                "the engine does not change while a game or a command works on the Instance `{}`: {}",
                instance.name, failure.summary
            ),
            ..failure
        })?);
    }
    Ok(all)
}

/// Takes the lock of every Instance. A game that runs holds the lock of its own, so no engine changes under it.
fn hold_all(env: &Env, command: &str) -> Result<Vec<Box<dyn Held>>, Failure> {
    of_all(env, |folder| env.lock(folder, command))
}

/// Refuses while somebody works on an Instance. It is for a plan, which takes no lock: the change takes them all, and looks
/// again whether the versions are still those of the plan.
fn all_free(env: &Env) -> Result<(), Failure> {
    of_all(env, |folder| env.is_free(folder)).map(drop)
}

/// What the versions on this machine are, with what an update would get when `releases` are to be asked.
pub(super) fn versions(
    env: &Env,
    releases: Option<&Releases>,
) -> Result<(EngineVersions, Option<String>), Failure> {
    let status = state(env)?;
    let (offered, note) = match releases {
        None => (None, None),
        Some(releases) if releases.development => (None, Some(not_for_a_checkout())),
        Some(releases) => {
            let fetcher = env.fetcher()?;
            let wanted = engine::wanted(
                &store(env)?,
                fetcher,
                releases.system,
                releases.tested,
                None,
                releases.product,
            );
            match wanted {
                Ok(candidate) => (
                    Some(offer(&candidate, engine::notes(fetcher, &candidate))),
                    None,
                ),
                Err(UpdateError::NotOffered(why)) => (None, Some(why)),
                Err(error) => return Err(failure(&error)),
            }
        }
    };
    let versions = EngineVersions {
        channel: EngineChannel::of(status.channel),
        active: status.active,
        previous: status.previous,
        installed: status.installed,
        offered,
    };
    Ok((versions, note))
}

fn offer(candidate: &Candidate, notes: Vec<String>) -> EngineOffer {
    // Text of the release page, of which a terminal shows the plain characters only.
    let plain = |line: String| line.chars().filter(|c| !c.is_control()).collect();
    EngineOffer {
        version: candidate.version.clone(),
        build: EngineBuild::of(candidate.kind),
        notes: notes.into_iter().map(plain).collect(),
    }
}

impl EngineVersions {
    /// The lines for `engine status`.
    pub(super) fn lines(&self) -> Vec<String> {
        let version = |version: &String| {
            if self.active.as_ref() == Some(version) {
                format!("{version} (runs)")
            } else if self.previous.as_ref() == Some(version) {
                format!("{version} (kept to roll back to)")
            } else {
                version.clone()
            }
        };
        let here: Vec<String> = self.installed.iter().map(version).collect();
        let here = if here.is_empty() {
            "none".to_owned()
        } else {
            here.join(", ")
        };
        let mut lines = vec![format!(
            "versions of nv-rs on this machine: {here}; an update takes the {} channel",
            self.channel.word()
        )];
        if let Some(offer) = &self.offered {
            let (version, build) = (&offer.version, offer.build.words());
            lines.push(if self.active.as_ref() == Some(version) {
                format!(
                    "nv-rs {version}{build} is the one that the channel offers, and it runs already"
                )
            } else {
                format!(
                    "the channel offers nv-rs {version}{build}; `raul engine update` downloads it"
                )
            });
            lines.extend(offer.notes.iter().map(|note| format!("    - {note}")));
        }
        lines
    }
}

fn not_for_a_checkout() -> String {
    "this raul was built from a checkout, so it is offered no version of nv-rs. Install a release of raul to get them"
        .to_owned()
}

/// Why a version did not come.
fn failure(error: &UpdateError) -> Failure {
    match error {
        UpdateError::NotOffered(why) => Failure::refused(format!("{why}. Nothing was downloaded")),
        UpdateError::Bad(why) => Failure::corrupt(format!(
            "{why}. Nothing was installed, and the version that you have still runs"
        )),
        UpdateError::Failed(why) => Failure::failed(format!(
            "nv-rs was not updated, and the version that you have still runs: {why}"
        )),
    }
}

/// The two phases of a command as one job. The second one holds every Instance, unless the command locks nothing.
fn changing<R, P, O>(
    spec: JobSpec,
    plan: impl Fn(&R, &CancelToken) -> Result<Planned<P>, Failure> + Send + Sync + 'static,
    apply: impl Fn(R, P, &mut dyn ProgressSink, &CancelToken) -> Result<O, Failure>
    + Send
    + Sync
    + 'static,
    text: fn(&O) -> String,
) -> Arc<dyn Job>
where
    R: serde::de::DeserializeOwned + 'static,
    P: Serialize + serde::de::DeserializeOwned + 'static,
    O: Serialize + 'static,
{
    // Nothing is half done after a stop: a version is there, or it is not.
    fn ended<T>(result: Result<T, Failure>, cancel: &CancelToken) -> Outcome<T, Failure> {
        match result {
            Err(_) if cancel.is_cancelled() => Outcome::Cancelled,
            result => Outcome::from_result(result),
        }
    }
    Arc::new(ChangingEntry::new(
        spec,
        move |request: &R, _: &mut dyn ProgressSink, cancel: &CancelToken| {
            // A fetch and a program obey the token of the run that this thread works for.
            let _scope = cancel.scope();
            if cancel.is_cancelled() {
                return Outcome::Cancelled;
            }
            ended(plan(request, cancel), cancel)
        },
        move |request: R, planned: P, progress: &mut dyn ProgressSink, cancel: &CancelToken| {
            let _scope = cancel.scope();
            if cancel.is_cancelled() {
                return Outcome::Cancelled;
            }
            ended(apply(request, planned, progress, cancel), cancel)
        },
        text,
        clean,
    ))
}

/// `engine channel`.
fn channel(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<EngineChannelRequest, EngineChannelChange>(
        &["engine", "channel"],
        "Choose which releases an update of nv-rs takes.",
        "Sets which releases `raul engine update` takes: `stable`, only those that this Raul was tested with, or \
         `rolling`, the newest one, also a development build. Nothing is downloaded, and the version that runs stays. \
         `raul engine status` shows the channel. The command asks first; --yes does not ask, and --dry-run only shows.",
        PAGE,
    )
    .positional("channel")
    .faces(PERSON)
    .changes(true)
    .finish()?;
    let change = |env: &Env, request: &EngineChannelRequest| {
        state(env).map(|status| EngineChannelChange {
            old: EngineChannel::of(status.channel),
            new: request.channel,
        })
    };
    let (planning, applying) = (env.clone(), env.clone());
    Ok(changing(
        spec,
        move |request: &EngineChannelRequest, _| {
            let change = change(&planning, request)?;
            let (old, new) = (change.old, change.new);
            Ok(Planned {
                changes: if old == new {
                    Vec::new()
                } else {
                    vec![format!(
                        "take the {} channel instead of the {} one for updates of nv-rs",
                        new.word(),
                        old.word()
                    )]
                },
                data: change,
            })
        },
        move |request, planned: EngineChannelChange, _, _| {
            if change(&applying, &request)? != planned {
                return Err(Failure::refused(OUT_OF_DATE));
            }
            if planned.old != planned.new {
                engine::set_channel(&store(&applying)?, planned.new.channel())
                    .map_err(Failure::failed)?;
            }
            Ok(planned)
        },
        |change| format!("an update of nv-rs takes the {} channel", change.new.word()),
    ))
}

impl Wanted {
    fn changes(&self) -> Vec<String> {
        let (version, instance) = (&self.version, &self.instance);
        if self.before.as_ref() == Some(version) {
            return Vec::new();
        }
        let build = self.build.words();
        vec![
            if self.here {
                format!(
                    "let nv-rs {version}{build}, which is on this machine, check the Instance `{instance}`"
                )
            } else {
                format!(
                    "download nv-rs {version}{build}, check it against its checksum, and let it check the Instance \
                     `{instance}`"
                )
            },
            match &self.before {
                Some(before) => {
                    format!(
                        "run nv-rs {version} in the place of {before}, which is kept to roll back to"
                    )
                }
                None => format!("run nv-rs {version}"),
            },
            for_whom(&self.players),
        ]
    }
}

fn updated_text(done: &EngineUpdated) -> String {
    let version = &done.version;
    if done.before.as_ref() == Some(version) {
        return format!("nv-rs {version} is the one that runs already; nothing changed");
    }
    let mut lines = vec![
        format!("nv-rs {version} is the one that runs now"),
        for_whom(&done.players),
    ];
    let before = done.before.iter();
    lines.extend(before.map(|before| format!("roll back to {before} with `raul engine rollback`")));
    lines.join("\n")
}

/// `engine update`.
fn update(env: &Env, releases: &Releases) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<EngineUpdateRequest, EngineUpdated>(
        &["engine", "update"],
        "Update nv-rs to a newer version and run it.",
        "Updates to the newest version of nv-rs that the channel offers, or the one that --to names. The download is \
         checked against the checksum of its release before it is unpacked, and the new version checks your Instance \
         before it runs. The version before it is kept, and stays the one that runs when anything fails. It refuses \
         while a game runs. The command asks first; --yes does not ask, and --dry-run only shows. Exit code 2 when the \
         channel offers no version, 3 when the download is damaged.",
        PAGE,
    )
    .faces(PERSON)
    .changes(true)
    .finish()?;
    let command = spec.command();
    let (planning, applying) = (
        (env.clone(), releases.clone()),
        (env.clone(), releases.clone()),
    );
    Ok(changing(
        spec,
        move |request: &EngineUpdateRequest, cancel| {
            let (env, releases) = &planning;
            if releases.development {
                return Err(Failure::refused(not_for_a_checkout()));
            }
            let instance = env.resolve_instance(request.instance.as_deref())?;
            all_free(env)?;
            let status = state(env)?;
            let to = request.to.as_deref().map(version_of);
            let candidate = engine::wanted(
                &store(env)?,
                env.fetcher()?,
                releases.system,
                releases.tested,
                to,
                releases.product,
            )
            .map_err(|error| failure(&error))?;
            let wanted = Wanted {
                build: EngineBuild::of(candidate.kind),
                here: status.installed.contains(&candidate.version),
                version: candidate.version,
                before: status.active,
                instance: instance.name.clone(),
                players: players(env, cancel),
            };
            Ok(Planned {
                changes: wanted.changes(),
                data: wanted,
            })
        },
        move |_: EngineUpdateRequest, wanted: Wanted, progress, _| {
            let (env, releases) = &applying;
            let done = |downloaded| EngineUpdated {
                version: wanted.version.clone(),
                before: wanted.before.clone(),
                downloaded,
                players: wanted.players.clone(),
            };
            let instance = env.resolve_instance(Some(&wanted.instance))?;
            let _held = hold_all(env, &command)?;
            let status = state(env)?;
            if status.active != wanted.before {
                return Err(Failure::refused(OUT_OF_DATE));
            }
            if wanted.before.as_ref() == Some(&wanted.version) {
                return Ok(done(false));
            }
            let installed = engine::install(
                &store(env)?,
                env.fetcher()?,
                releases.probe.as_ref(),
                releases.system,
                releases.tested,
                Some(&instance.folder),
                Some(&wanted.version),
                &mut |step| progress.report(&Event::new(step.message, 0, 0)),
                releases.product,
            );
            installed
                .map(|installed| done(!installed.reused))
                .map_err(|error| failure(&error))
        },
        updated_text,
    ))
}

/// What `engine install` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EngineInstallRequest {
    /// The engine to get: `nvengine`. nv-rs comes with `engine update`.
    pub engine: EngineName,
    /// The version to get, such as 0.2.0. Without it, the newest release.
    #[serde(default)]
    pub to: Option<String>,
}

/// What `engine install` did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct EngineInstalled {
    /// The version of nvengine that is used now.
    pub version: String,
    /// The version that was used before.
    pub before: Option<String>,
    /// Whether it was downloaded. It was not when it was here already.
    pub downloaded: bool,
}

/// What `engine install` is about to get.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Fetched {
    version: String,
    before: Option<String>,
    here: bool,
}

impl Fetched {
    fn changes(&self) -> Vec<String> {
        let version = &self.version;
        if self.before.as_ref() == Some(version) {
            return Vec::new();
        }
        vec![if self.here {
            format!("use nvengine {version}, which is on this machine")
        } else {
            format!("download nvengine {version}, check it against its checksum, and use it")
        }]
    }
}

/// The folder of the versions of nvengine.
fn nvengine_store(env: &Env) -> Result<PathBuf, Failure> {
    let data = env.data.as_ref().ok_or_else(|| {
        Failure::refused("this machine has no folder where Raul keeps the engines")
    })?;
    Ok(engine::store(data, engine::Product::NvEngine))
}

/// Why nvengine did not come.
fn not_installed(error: &UpdateError) -> Failure {
    match error {
        UpdateError::NotOffered(why) => Failure::refused(format!("{why}. Nothing was downloaded")),
        UpdateError::Bad(why) => Failure::corrupt(format!("{why}. Nothing was installed")),
        UpdateError::Failed(why) => Failure::failed(format!("nvengine was not installed: {why}")),
    }
}

/// `engine install`.
fn install(env: &Env, releases: &Releases) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<EngineInstallRequest, EngineInstalled>(
        &["engine", "install"],
        "Download the engine nvengine.",
        "Downloads the newest release of nvengine, or the one that --to names, checks it against the checksum of its release, \
         asks it for its version and keeps it for `raul engine use nvengine`. nvengine cannot start a game yet. nv-rs, \
         which comes with `raul engine update`, is not changed. The command asks first; --yes does not ask, and \
         --dry-run only shows. Exit code 2 when there is no release for this system, 3 when the download is damaged.",
        PAGE,
    )
    .positional("engine")
    .faces(PERSON)
    .changes(true)
    .finish()?;
    let command = spec.command();
    let (planning, applying) = (
        (env.clone(), releases.clone()),
        (env.clone(), releases.clone()),
    );
    Ok(changing(
        spec,
        move |request: &EngineInstallRequest, _| {
            let (env, releases) = &planning;
            if request.engine != EngineName::NvEngine {
                return Err(Failure::invalid(
                    "only nvengine is installed this way; `raul engine update` downloads nv-rs",
                ));
            }
            if releases.development {
                return Err(Failure::refused(
                    "this raul was built from a checkout, so it is offered no release of nvengine",
                ));
            }
            all_free(env)?;
            let store = nvengine_store(env)?;
            let found = engine::newest(
                env.fetcher()?,
                releases.system,
                request.to.as_deref().map(version_of),
                engine::Product::NvEngine,
            )
            .map_err(|error| not_installed(&error))?;
            let status = engine::status(&store).map_err(Failure::failed)?;
            let fetched = Fetched {
                here: status.installed.contains(&found.version),
                version: found.version,
                before: status.active,
            };
            Ok(Planned {
                changes: fetched.changes(),
                data: fetched,
            })
        },
        move |_: EngineInstallRequest, fetched: Fetched, progress, _| {
            let (env, releases) = &applying;
            let _held = hold_all(env, &command)?;
            let store = nvengine_store(env)?;
            if engine::status(&store).map_err(Failure::failed)?.active != fetched.before {
                return Err(Failure::refused(OUT_OF_DATE));
            }
            let installed = engine::install_release(
                &store,
                env.fetcher()?,
                releases.system,
                Some(&fetched.version),
                &|program| ask(env, program).map(|(_, description)| description.engine_version),
                &mut |step| progress.report(&Event::new(step.message, 0, 0)),
                engine::Product::NvEngine,
            )
            .map_err(|error| not_installed(&error))?;
            Ok(EngineInstalled {
                version: installed.active,
                before: fetched.before,
                downloaded: !installed.reused,
            })
        },
        |done| {
            format!(
                "nvengine {} is on this machine; `raul engine use nvengine` chooses it for an Instance",
                done.version
            )
        },
    ))
}

/// `engine rollback`.
fn rollback(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<EngineRollbackRequest, EngineRolledBack>(
        &["engine", "rollback"],
        "Roll back to the version of nv-rs that ran before.",
        "Runs the version of nv-rs that ran before the last update. The one that runs now is kept, so the same command \
         rolls back to it. Nothing is downloaded, and your Instances and saves stay as they are. It refuses while a game \
         runs, and when there is no earlier version. The command asks first; --yes does not ask, and --dry-run only \
         shows.",
        PAGE,
    )
    .faces(PERSON)
    .changes(true)
    .finish()?;
    let command = spec.command();
    // Both phases ask what there is; the second one changes it when that is still what the plan says.
    let look = |env: &Env, cancel: &CancelToken| {
        let folder = store(env)?;
        let back = EngineRolledBack {
            from: state(env)?.active,
            to: engine::earlier(&folder).map_err(Failure::refused)?,
            players: players(env, cancel),
        };
        Ok::<_, Failure>((folder, back))
    };
    let (planning, applying) = (env.clone(), env.clone());
    Ok(changing(
        spec,
        move |_: &EngineRollbackRequest, cancel| {
            all_free(&planning)?;
            let (_, back) = look(&planning, cancel)?;
            let kept = back.from.as_ref().map_or_else(String::new, |from| {
                format!(" in the place of {from}, which is kept to roll back to")
            });
            Ok(Planned {
                changes: vec![
                    format!("run nv-rs {}{kept}", back.to),
                    for_whom(&back.players),
                ],
                data: back,
            })
        },
        move |_: EngineRollbackRequest, planned: EngineRolledBack, _, cancel| {
            let _held = hold_all(&applying, &command)?;
            let (folder, now) = look(&applying, cancel)?;
            if now != planned {
                return Err(Failure::refused(OUT_OF_DATE));
            }
            engine::rollback(&folder).map_err(Failure::failed)?;
            Ok(planned)
        },
        |done| {
            format!(
                "nv-rs {} is the one that runs now\n{}",
                done.to,
                for_whom(&done.players)
            )
        },
    ))
}

/// Why `version` is not removed, with the Instances that are played with it.
fn why_kept(kept: Kept, version: &str, status: &Status, players: &[String]) -> Failure {
    Failure::refused(match kept {
        Kept::Active => {
            let whose = if players.is_empty() {
                String::new()
            } else {
                format!(
                    ", and these Instances are played with it: {}",
                    listed(players)
                )
            };
            format!(
                "nv-rs {version} is the one that runs{whose}. It is kept; `raul engine update` and `raul engine \
                 rollback` put another one in its place"
            )
        }
        Kept::Previous => format!(
            "nv-rs {version} is the one that `raul engine rollback` rolls back to, so it is kept"
        ),
        Kept::NotInstalled if status.installed.is_empty() => {
            format!("nv-rs {version} is not on this machine, and no other version is")
        }
        Kept::NotInstalled => format!(
            "nv-rs {version} is not on this machine (there are: {})",
            status.installed.join(", ")
        ),
    })
}

/// `engine remove`.
fn remove(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<EngineRemoveRequest, EngineRemoved>(
        &["engine", "remove"],
        "Delete a version of nv-rs from this machine.",
        "Deletes the files of a version of nv-rs that no Instance uses any more. The version that runs and the one that \
         `raul engine rollback` rolls back to are kept. A version that was removed can be downloaded again with `raul \
         engine update --to`. It refuses while a game runs. The command asks first; --yes does not ask, and --dry-run \
         only shows.",
        PAGE,
    )
    .positional("release")
    .faces(PERSON)
    .changes(true)
    .finish()?;
    let (planning, applying) = (env.clone(), env.clone());
    let command = spec.command();
    Ok(changing(
        spec,
        move |request: &EngineRemoveRequest, cancel| {
            all_free(&planning)?;
            let status = state(&planning)?;
            let version = version_of(&request.release);
            let players = players(&planning, cancel);
            if let Some(kept) = status.kept(version) {
                return Err(why_kept(kept, version, &status, &players));
            }
            let mut changes = vec![format!("delete nv-rs {version} from this machine")];
            changes.extend(
                status
                    .active
                    .as_ref()
                    .filter(|_| !players.is_empty())
                    .map(|active| {
                        format!(
                            "leave nv-rs {active}, with which these Instances are played: {}",
                            listed(&players)
                        )
                    }),
            );
            Ok(Planned {
                changes,
                data: version.to_owned(),
            })
        },
        move |_: EngineRemoveRequest, version: String, _, _| {
            let _held = hold_all(&applying, &command)?;
            if state(&applying)?.kept(&version).is_some() {
                return Err(Failure::refused(OUT_OF_DATE));
            }
            let left = engine::remove(&store(&applying)?, &version).map_err(Failure::failed)?;
            Ok(EngineRemoved {
                version,
                installed: left.installed,
            })
        },
        |done| {
            let left = if done.installed.is_empty() {
                "none".to_owned()
            } else {
                done.installed.join(", ")
            };
            format!(
                "nv-rs {} is deleted; still on this machine: {left}",
                done.version
            )
        },
    ))
}

/// The jobs on the versions, for `releases`.
pub(super) fn jobs(env: &Env, releases: &Releases) -> Result<Family, SpecError> {
    Ok(Family::new()
        .job(channel(env)?)
        .job(update(env, releases)?)
        .job(install(env, releases)?)
        .job(rollback(env)?)
        .job(remove(env)?))
}
