// SPDX-License-Identifier: GPL-3.0-only

//! Updates of the program itself: `raul update`. The steps and their rules are in `raul_core::selfupdate`; this is what
//! the person asks and is told. Only `check` and `download` ask the release page, and each only when it is run.

use std::path::Path;
use std::sync::Arc;

use nvbase_jobs::{Failure, Outcome};
use raul_core::build_info;
use raul_core::config::{ConfigError, SettingsText};
use raul_core::selfupdate::flow::{self, Staged};
use raul_core::selfupdate::layout::Layout;
use raul_core::selfupdate::{Running, selfcheck, swap, verify};
use raul_core::update;
use raul_job::{ChangingEntry, Entry, Face, Faces, Job, JobSpec, Planned, SpecError, Verdict};
use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::env::Env;
use crate::family::Family;
use crate::instance::clean;

const PAGE: &str = "self-update";

/// The setting of the check when the window starts, in the settings of the window.
const AT_START: &str = "check_for_updates";

const OUT_OF_DATE: &str = "the plan is out of date: another version is ready or installed now. Nothing was done; make \
                           the plan again";

/// What asks a program whether it is the version that it should be and works: [`selfcheck::run_child`].
type Check = dyn Fn(&Path, &str) -> Result<(), String> + Send + Sync;

/// The copy of raul that the commands work on.
#[derive(Clone)]
struct Install {
    running: Running,
    check: Arc<Check>,
}

/// What a command without options is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct UpdateRequest {}

/// Which release `update download` gets.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct UpdateDownloadRequest {
    /// The release to get, such as 0.6.0. Without it, the newest one.
    pub tag: Option<String>,
    /// Get the release of --tag also when it is older than the version you have.
    pub allow_older: bool,
}

/// What `update self-check` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct UpdateSelfCheckRequest {
    /// The version that this program should be.
    pub expect: Option<String>,
}

/// On or off.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum AtStart {
    /// The window looks for a newer release when it starts.
    On,
    /// It does not.
    Off,
}

/// What `update auto` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateAutoRequest {
    /// Whether the window looks for a newer release when it starts: on or off.
    pub at_start: AtStart,
}

/// What `update check` found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct UpdateChecked {
    /// The version of this program.
    pub current: String,
    /// Whether it was compared with the releases. A build from a checkout is not.
    pub compared: bool,
    /// Every release that is newer, the newest first.
    pub newer: Vec<NewRelease>,
    /// Why this copy cannot update itself, when it cannot; used only for the text, not in the JSON answer.
    #[serde(skip)]
    pub reason: Option<String>,
}

/// A release that is newer than this program.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct NewRelease {
    /// Its version.
    pub version: String,
    /// Its page.
    pub url: String,
    /// The day it came out, as year, month and day. Empty when the release page does not say.
    pub published: String,
    /// What is new in it, for each part of the program.
    pub notes: Vec<ReleaseNotes>,
}

/// What is new in one part of the program.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ReleaseNotes {
    /// The name of the part.
    pub part: String,
    /// One line for each change.
    pub lines: Vec<String>,
}

/// The update state of this program.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct UpdateStatus {
    /// The version of this program.
    pub current: String,
    /// Whether this copy can be updated by itself.
    pub updatable: bool,
    /// Why not, when it cannot.
    pub reason: Option<String>,
    /// The version that is downloaded and ready to install.
    pub ready: Option<String>,
    /// The version before the last update, which is kept to roll back to.
    pub previous: Option<String>,
    /// Whether the window looks for a newer release when it starts.
    pub check_at_start: bool,
}

/// What `update download` is about to get.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Wanted {
    /// The tag of the release. None when there is no newer one.
    tag: Option<String>,
}

/// What `update download` did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct UpdateDownloaded {
    /// The version of this program.
    pub current: String,
    /// The version that is ready to install. None when there is no newer one.
    pub ready: Option<String>,
}

/// What `update install` and `update rollback` did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct VersionChanged {
    /// The version that was installed before.
    pub from: String,
    /// The version that is installed now.
    pub to: String,
}

/// What `update self-check` found. An older version reads this answer after an update, so its fields do not change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct SelfChecked {
    /// The version of this program.
    pub version: String,
    /// Whether it works.
    pub ok: bool,
    /// What does not.
    pub problems: Vec<String>,
}

/// The setting that `update auto` changes, before and after.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct UpdateAutoChange {
    /// Whether the window looked for a newer release when it started.
    pub old: bool,
    /// Whether it does now.
    pub new: bool,
}

/// The characters of a text from the release page that a terminal only shows.
fn shown(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).collect()
}

impl From<update::Release> for NewRelease {
    fn from(release: update::Release) -> Self {
        let notes = release.notes.into_iter().map(|part| ReleaseNotes {
            part: shown(&part.part),
            lines: part.lines.iter().map(|line| shown(line)).collect(),
        });
        Self {
            version: release.version,
            url: shown(&release.url),
            published: shown(&release.published),
            notes: notes.collect(),
        }
    }
}

impl UpdateChecked {
    fn text(&self) -> String {
        if !self.compared {
            return format!(
                "raul {} is not a release, so it is not compared with the releases",
                build_info::label()
            );
        }
        let Some(newest) = self.newer.first() else {
            return format!("raul {} is the newest release", self.current);
        };
        let how = self.reason.as_deref().map_or_else(
            || "Get it with `raul update download`".to_owned(),
            |why| lower(why).trim_end_matches('.').to_owned(),
        );
        let mut lines = vec![format!(
            "raul {} is out; you have {}. {how}",
            newest.version, self.current
        )];
        for release in &self.newer {
            lines.push(format!(
                "\n{} {}\n{}",
                release.version, release.published, release.url
            ));
            for part in &release.notes {
                lines.push(format!("  {}", part.part));
                lines.extend(part.lines.iter().map(|line| format!("    - {line}")));
            }
        }
        lines.join("\n")
    }
}

impl UpdateStatus {
    fn text(&self) -> String {
        let mut lines = vec![format!("raul {}", self.current)];
        lines.push(self.reason.as_deref().map_or_else(
            || "this copy can update itself".to_owned(),
            |why| lower(why).trim_end_matches('.').to_owned(),
        ));
        if let Some(version) = &self.ready {
            lines.push(format!(
                "version {version} is downloaded; `raul update install` installs it"
            ));
        }
        if let Some(version) = &self.previous {
            lines.push(format!(
                "version {version} is kept; `raul update rollback` rolls back to it"
            ));
        }
        lines.push(format!(
            "the window {} for a newer release when it starts",
            looks(self.check_at_start)
        ));
        lines.join("\n")
    }
}

fn looks(on: bool) -> &'static str {
    if on { "looks" } else { "does not look" }
}

impl UpdateDownloaded {
    fn text(&self) -> String {
        self.ready.as_ref().map_or_else(
            || format!("raul {} is the newest release", self.current),
            |version| {
                format!(
                    "version {version} is downloaded and checked. `raul update install` installs it"
                )
            },
        )
    }
}

impl VersionChanged {
    fn text(&self) -> String {
        format!(
            "version {} is installed in the place of {}. The next start of raul uses it",
            self.to, self.from
        )
    }
}

impl SelfChecked {
    fn text(&self) -> String {
        if self.ok {
            format!("raul {} works", self.version)
        } else {
            self.problems.join("\n")
        }
    }

    fn verdict(&self) -> Verdict {
        if self.ok {
            Verdict::Clean
        } else {
            Verdict::Unverified
        }
    }
}

impl UpdateAutoChange {
    fn text(&self) -> String {
        format!(
            "the window {} for a newer release when it starts",
            looks(self.new)
        )
    }
}

/// A sentence of the update rules as a message, which starts with a small letter.
fn lower(sentence: &str) -> String {
    let mut chars = sentence.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_lowercase().chain(chars).collect()
    })
}

/// Why an update step did not happen.
fn failure(error: &flow::Error) -> Failure {
    use verify::Error as Release;
    let why = lower(&error.to_string());
    match error {
        flow::Error::NothingStaged => {
            Failure::refused("no update is downloaded, so there is nothing to install")
                .with_first("update_download", json!({}))
        }
        flow::Error::NotHere(_)
        | flow::Error::Verify(
            Release::NotThatRelease(_) | Release::NotNewer { .. } | Release::Missing(_),
        )
        | flow::Error::Swap(
            swap::Error::NothingToRollBack
            | swap::Error::Locked
            | swap::Error::LockUnclear(_)
            | swap::Error::Unsettled,
        ) => Failure::refused(why),
        flow::Error::Verify(Release::Fetch(_)) => Failure::failed(format!(
            "the update could not be downloaded, and nothing changed: {why}"
        )),
        flow::Error::Verify(_) | flow::Error::Unpack(_) => {
            Failure::corrupt(format!("{why} Nothing was installed"))
        }
        flow::Error::Io(detail) => Failure::failed(format!("{why} {detail}")),
        flow::Error::Install(_) | flow::Error::Swap(_) => Failure::failed(why),
    }
}

impl Install {
    fn current(&self) -> String {
        self.running.version.clone()
    }

    /// Whether there are releases to compare this program with.
    fn is_release(&self) -> bool {
        !self.running.development && !update::unstamped(&self.running.version)
    }

    /// The layout of a copy that can be updated.
    fn updatable(&self) -> Result<Layout, Failure> {
        match self.running.layout() {
            Layout::NotHere(reason) => Err(failure(&flow::Error::NotHere(reason.plain()))),
            layout @ Layout::Folder { .. } => Ok(layout),
        }
    }

    fn releases(&self, env: &Env) -> Result<Vec<NewRelease>, Failure> {
        let newer = update::check(env.fetcher()?, &self.running.version).map_err(|why| {
            Failure::failed(format!("the list of releases could not be read: {why}"))
        })?;
        Ok(newer.into_iter().map(NewRelease::from).collect())
    }

    fn look(&self, env: &Env) -> Result<UpdateChecked, Failure> {
        let compared = self.is_release();
        let reason = match self.running.layout() {
            Layout::NotHere(r) => Some(r.plain().to_owned()),
            Layout::Folder { .. } => None,
        };
        Ok(UpdateChecked {
            current: self.current(),
            compared,
            newer: if compared {
                self.releases(env)?
            } else {
                Vec::new()
            },
            reason,
        })
    }

    fn status(&self, env: &Env) -> Result<UpdateStatus, Failure> {
        let status = flow::status(&self.running.layout()).map_err(|error| failure(&error))?;
        Ok(UpdateStatus {
            current: self.current(),
            updatable: status.updatable,
            reason: status.reason,
            ready: status.staged,
            previous: status.previous,
            // The window takes settings that it cannot read as not set.
            check_at_start: at_start(env).is_ok_and(|(on, _)| on),
        })
    }

    fn wanted(
        &self,
        env: &Env,
        request: &UpdateDownloadRequest,
    ) -> Result<Planned<Wanted>, Failure> {
        // Said before anything is fetched.
        self.updatable()?;
        let current = &self.running.version;
        let tag = match &request.tag {
            Some(asked) => {
                let tag = update::tag_of(asked).ok_or_else(|| {
                    Failure::invalid("--tag takes the version of a release, such as 0.6.0")
                })?;
                if !request.allow_older && !update::is_newer(&tag, current) {
                    return Err(Failure::refused(format!(
                        "{tag} is not newer than the version you have ({current}). Nothing was downloaded; add \
                         --allow-older to get it"
                    )));
                }
                Some(tag)
            }
            None if request.allow_older => {
                return Err(Failure::invalid(
                    "--allow-older goes with --tag, which names the release",
                ));
            }
            None if !self.is_release() => {
                return Err(Failure::refused(lower(build_info::NO_UPDATES)));
            }
            None => self
                .releases(env)?
                .first()
                .map(|newest| update::tag_of(&newest.version).unwrap_or_default()),
        };
        let changes = tag.iter().map(|tag| {
            format!(
                "download release {tag}, check it and keep it ready to install. Version {current} stays in place"
            )
        });
        Ok(Planned {
            changes: changes.collect(),
            data: Wanted { tag },
        })
    }

    fn download(
        &self,
        env: &Env,
        wanted: Wanted,
        allow_older: bool,
    ) -> Result<UpdateDownloaded, Failure> {
        let ready = match wanted.tag {
            None => None,
            Some(tag) => {
                let (layout, running) = (self.updatable()?, &self.running.version);
                let staged = flow::download(env.fetcher()?, &layout, &tag, running, allow_older)
                    .map_err(|error| failure(&error))?;
                Some(staged.to)
            }
        };
        Ok(UpdateDownloaded {
            current: self.current(),
            ready,
        })
    }

    /// What is downloaded and ready.
    fn ready(&self) -> Result<Staged, Failure> {
        let layout = self.updatable()?;
        layout
            .root()
            .map_or(Ok(None), flow::staged)
            .and_then(|staged| staged.ok_or(flow::Error::NothingStaged))
            .map_err(|error| failure(&error))
    }

    fn installing(&self) -> Result<Planned<Staged>, Failure> {
        let staged = self.ready()?;
        Ok(Planned {
            changes: vec![
                format!(
                    "install version {} in the place of {}, which is kept to roll back to",
                    staged.to, self.running.version
                ),
                "start the new version once to see that it works, and roll back when it does not"
                    .to_owned(),
            ],
            data: staged,
        })
    }

    fn install(&self, planned: &Staged) -> Result<VersionChanged, Failure> {
        if self.ready()? != *planned {
            return Err(Failure::refused(OUT_OF_DATE));
        }
        let done =
            flow::install(&self.updatable()?, &*self.check).map_err(|error| failure(&error))?;
        Ok(VersionChanged {
            from: done.from,
            to: done.to,
        })
    }

    /// The version that a rollback leaves and the one that it brings back.
    fn before(&self) -> Result<VersionChanged, Failure> {
        let layout = self.updatable()?;
        let journal = layout
            .root()
            .map_or(Ok(None), swap::journal)
            .map_err(|error| failure(&flow::Error::Swap(error)))?;
        let known = flow::status(&layout).map_err(|error| failure(&error))?;
        journal
            .filter(|_| known.previous.is_some())
            .map(|update| VersionChanged {
                from: update.to,
                to: update.from,
            })
            .ok_or_else(|| failure(&flow::Error::Swap(swap::Error::NothingToRollBack)))
    }

    fn going_back(&self) -> Result<Planned<VersionChanged>, Failure> {
        let back = self.before()?;
        let mut changes = vec![format!(
            "restore version {} in place of {}",
            back.to, back.from
        )];
        let status = flow::status(&self.updatable()?).map_err(|error| failure(&error))?;
        if let Some(ready) = status.staged {
            changes.push(format!("remove version {ready}, which is downloaded"));
        }
        Ok(Planned {
            changes,
            data: back,
        })
    }

    fn go_back(&self, planned: VersionChanged) -> Result<VersionChanged, Failure> {
        if self.before()? != planned {
            return Err(Failure::refused(OUT_OF_DATE));
        }
        flow::rollback(&self.updatable()?).map_err(|error| failure(&error))?;
        Ok(planned)
    }

    fn check_itself(&self, request: &UpdateSelfCheckRequest) -> SelfChecked {
        let report = self.running.check_itself(request.expect.as_deref());
        SelfChecked {
            version: report.version,
            ok: report.ok,
            problems: report.problems,
        }
    }
}

/// Whether the window checks at its start, and the file that says it.
fn at_start(env: &Env) -> Result<(bool, SettingsText), Failure> {
    let failed = |error: ConfigError| Failure::refused(error.to_string());
    let config = env.settings_file.as_ref().ok_or_else(|| {
        Failure::refused("there is no folder for the settings, because no home folder is set")
    })?;
    let text = SettingsText::read(&config.with_file_name("settings.toml"), "").map_err(failed)?;
    let table: toml::Table = text
        .text()
        .parse()
        .map_err(|_| Failure::refused("the settings of the window cannot be read"))?;
    let on = table.get(AT_START).and_then(toml::Value::as_bool);
    Ok((on.unwrap_or(false), text))
}

fn auto_change(
    env: &Env,
    request: &UpdateAutoRequest,
) -> Result<(UpdateAutoChange, SettingsText), Failure> {
    let (old, mut text) = at_start(env)?;
    let new = request.at_start == AtStart::On;
    if old != new {
        text.put(None, AT_START, Some(&toml::Value::Boolean(new)))
            .map_err(|error| Failure::refused(error.to_string()))?;
    }
    Ok((UpdateAutoChange { old, new }, text))
}

fn auto(env: &Env, spec: JobSpec) -> Arc<dyn Job> {
    let (for_plan, for_apply) = (env.clone(), env.clone());
    Arc::new(ChangingEntry::new(
        spec,
        move |request: &UpdateAutoRequest, _progress, _cancel| {
            Outcome::from_result(auto_change(&for_plan, request).map(|(change, _)| Planned {
                changes: if change.old == change.new {
                    Vec::new()
                } else {
                    vec![change.text()]
                },
                data: change,
            }))
        },
        move |request: UpdateAutoRequest, planned: UpdateAutoChange, _progress, _cancel| {
            Outcome::from_result(auto_change(&for_apply, &request).and_then(|(now, text)| {
                if now != planned {
                    return Err(Failure::refused(
                        "the plan is out of date: the setting changed since it was made. Nothing was done; make the \
                         plan again",
                    ));
                }
                text.write()
                    .map_err(|error| Failure::failed(error.to_string()))?;
                Ok(now)
            }))
        },
        UpdateAutoChange::text,
        clean,
    ))
}

const CHECK_HELP: &str = "Reads the list of releases on the project's release page and shows each one that is newer \
than this program, with what is new in it. It downloads nothing else and sends nothing about you. A build from a checkout \
is not a release, so it is not compared and nothing is downloaded. Exit code 4 when the list cannot be read.";

const STATUS_HELP: &str = "Shows the version of this program, whether this copy can update itself and why not, which \
version is downloaded and ready, which one is kept to roll back to, and whether the window looks for a newer release when \
it starts. It reads only and asks nobody.";

const DOWNLOAD_HELP: &str = "Downloads the newest release, or the one that --tag names, checks it against the checksums \
of that release, and keeps it ready to install. The version you have stays in place. The command asks first; --yes does \
not ask and --dry-run only shows. Nothing is ready when a download fails. Exit code 2 when this copy cannot update \
itself or the release is not newer, 3 when the download is damaged.";

const INSTALL_HELP: &str = "Installs the version that `raul update download` got. The version before it is kept. The \
command starts the new version once and rolls back at once when it does not work. It asks first; --yes does not ask and \
--dry-run only shows. Exit code 2 when nothing is downloaded, 4 when the update did not stay.";

const ROLLBACK_HELP: &str = "Rolls back to the version before the last update, which is kept beside the program. The \
command asks first; --yes does not ask and --dry-run only shows. Your Instances and your settings stay as they are. Exit \
code 2 when there is no earlier version.";

const SELF_CHECK_HELP: &str = "Checks that the files of this program are those of its release and that it can read your \
settings. `raul update install` runs it on a new version. Exit code 3 when something is wrong.";

const AUTO_HELP: &str = "Sets whether the window looks for a newer release when it starts. It is off until you turn it \
on. The check reads the list of releases and downloads nothing. `raul update status` shows the setting. The command asks \
first; --yes does not ask and --dry-run only shows.";

/// Every step of an update is for the person: a tool server neither looks for releases nor changes the program.
const PERSON: Faces = Faces::only(Face::Cli).with(Face::Window);

/// A command of this family that reads.
fn reading<R, O>(path: &str, summary: &str, help: &str) -> Result<JobSpec, SpecError>
where
    R: JsonSchema + DeserializeOwned,
    O: JsonSchema + Serialize,
{
    JobSpec::of::<R, O>(&["update", path], summary, help, PAGE)
        .faces(PERSON)
        .finish()
}

/// The two jobs that change the program: `install` and `rollback`.
fn replacing(install: &Install) -> Result<[Arc<dyn Job>; 2], SpecError> {
    let changing = |path, summary, help| {
        JobSpec::of::<UpdateRequest, VersionChanged>(&["update", path], summary, help, PAGE)
            .faces(PERSON)
            .changes(true)
            .finish()
    };
    let (to_install, installs) = (install.clone(), install.clone());
    let (to_go_back, goes_back) = (install.clone(), install.clone());
    Ok([
        Arc::new(ChangingEntry::new(
            changing(
                "install",
                "Install the version that is ready.",
                INSTALL_HELP,
            )?,
            move |_request: &UpdateRequest, _progress, _cancel| {
                Outcome::from_result(to_install.installing())
            },
            move |_request: UpdateRequest, planned: Staged, _progress, _cancel| {
                Outcome::from_result(installs.install(&planned))
            },
            VersionChanged::text,
            clean,
        )),
        Arc::new(ChangingEntry::new(
            changing(
                "rollback",
                "Roll back to the version before the last update.",
                ROLLBACK_HELP,
            )?,
            move |_request: &UpdateRequest, _progress, _cancel| {
                Outcome::from_result(to_go_back.going_back())
            },
            move |_request: UpdateRequest, planned: VersionChanged, _progress, _cancel| {
                Outcome::from_result(goes_back.go_back(planned))
            },
            VersionChanged::text,
            clean,
        )),
    ])
}

/// The jobs of this family for the copy `install`.
fn jobs(env: &Env, install: &Install) -> Result<Family, SpecError> {
    let download_spec = JobSpec::of::<UpdateDownloadRequest, UpdateDownloaded>(
        &["update", "download"],
        "Download a newer release and get it ready.",
        DOWNLOAD_HELP,
        PAGE,
    )
    .faces(PERSON)
    .changes(true)
    .finish()?;
    let auto_spec = JobSpec::of::<UpdateAutoRequest, UpdateAutoChange>(
        &["update", "auto"],
        "Turn the check when the window starts on or off.",
        AUTO_HELP,
        PAGE,
    )
    .faces(PERSON)
    .changes(true)
    .positional("at_start")
    .finish()?;
    let self_check_spec = JobSpec::of::<UpdateSelfCheckRequest, SelfChecked>(
        &["update", "self-check"],
        "Check that this program works.",
        SELF_CHECK_HELP,
        PAGE,
    )
    .faces(Faces::only(Face::Cli))
    .finish()?;
    let with = || (env.clone(), install.clone());
    let (check, status, plan, get) = (with(), with(), with(), with());
    let itself = install.clone();
    let [installs, goes_back] = replacing(install)?;
    Ok(Family::new()
        .group(&["update"], "Update raul itself, or roll back.")
        .job(Arc::new(Entry::new(
            reading::<UpdateRequest, UpdateChecked>(
                "check",
                "Look for a newer release.",
                CHECK_HELP,
            )?,
            move |_request: UpdateRequest, _progress, _cancel| {
                Outcome::from_result(check.1.look(&check.0))
            },
            UpdateChecked::text,
            clean,
        )))
        .job(Arc::new(Entry::new(
            reading::<UpdateRequest, UpdateStatus>(
                "status",
                "Show the version and what is ready to install.",
                STATUS_HELP,
            )?,
            move |_request: UpdateRequest, _progress, _cancel| {
                Outcome::from_result(status.1.status(&status.0))
            },
            UpdateStatus::text,
            clean,
        )))
        .job(Arc::new(ChangingEntry::new(
            download_spec,
            move |request: &UpdateDownloadRequest, _progress, _cancel| {
                Outcome::from_result(plan.1.wanted(&plan.0, request))
            },
            move |request: UpdateDownloadRequest, wanted: Wanted, _progress, _cancel| {
                Outcome::from_result(get.1.download(&get.0, wanted, request.allow_older))
            },
            UpdateDownloaded::text,
            clean,
        )))
        .job(installs)
        .job(goes_back)
        .job(Arc::new(Entry::new(
            self_check_spec,
            move |request: UpdateSelfCheckRequest, _progress, _cancel| {
                Outcome::<_, Failure>::Completed(itself.check_itself(&request))
            },
            SelfChecked::text,
            SelfChecked::verdict,
        )))
        .job(auto(env, auto_spec)))
}

/// The jobs and the groups of this family.
pub(crate) fn family(env: &Env) -> Result<Family, SpecError> {
    let install = Install {
        running: Running::this_program(crate::VERSION),
        check: Arc::new(selfcheck::run_child),
    };
    jobs(env, &install)
}

#[cfg(test)]
mod tests;
