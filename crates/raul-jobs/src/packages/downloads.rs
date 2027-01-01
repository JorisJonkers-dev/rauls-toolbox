// SPDX-License-Identifier: GPL-3.0-only

//! `raul mods downloads`: the archives in the downloads folder of an Instance.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use nvmod_api::Outcome;
use nvmod_api::downloads::{
    self as api, Action, Archive, ChangeOutput, InstallChoices, ListOutput, State,
};
use nvmod_api::fomod::NextRequest;
use nvmod_api::install::Report;
use raul_job::{Job, JobSpec, SpecDraft, SpecError};
use schemars::JsonSchema;
use serde::Serialize;

use super::DOWNLOADS;
use super::install::{OTHER_GAME, answered, shown};
use super::requests::{
    DownloadInstallRequest, DownloadRequest, DownloadShowRequest, DownloadsListRequest, answers,
    placement,
};
use super::terminal::asking;
use crate::env::Env;
use crate::instance::{Changed, Shown, WITH_PATHS, changing, clean, reading};

const FOLDER: &str = "downloads";

/// The parameter for another folder, which only a person may give.
fn with_folder(spec: SpecDraft) -> SpecDraft {
    spec.path_param(FOLDER).param_faces(FOLDER, WITH_PATHS)
}

/// What became of an archive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum DownloadState {
    /// A Mod came from it.
    Installed,
    /// No Mod came from it, or the Mod is gone.
    NotInstalled,
    /// It is hidden in the list.
    Hidden,
    /// It is not downloaded to its end.
    Unfinished,
}

impl DownloadState {
    fn word(self) -> &'static str {
        match self {
            Self::Installed => "installed",
            Self::NotInstalled => "not installed",
            Self::Hidden => "hidden",
            Self::Unfinished => "unfinished",
        }
    }
}

/// An archive of the downloads folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Download {
    /// The name of the file.
    pub file: String,
    /// Its size in bytes.
    pub size: u64,
    /// What became of it.
    pub state: DownloadState,
    /// The Mod that came from it.
    pub installed_as: Option<String>,
    /// The name that its page gives it.
    pub name: Option<String>,
    /// Its version.
    pub version: Option<String>,
    /// The newest version that was known when the file beside it was written.
    pub newest_version: Option<String>,
    /// The number of the Mod at Nexus Mods, as text.
    pub nexus_mod: Option<String>,
    /// The number of the file at Nexus Mods, as text.
    pub nexus_file: Option<String>,
    /// The MD5 checksum, when it was asked for.
    pub md5: Option<String>,
    /// The SHA-256 checksum, when it was asked for.
    pub sha256: Option<String>,
}

/// The downloads folder of an Instance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Downloads {
    /// Where the folder is.
    pub folder: String,
    /// The archives, sorted by name.
    pub archives: Vec<Download>,
    /// With `unmatched`, the Mods that none of the archives belongs to.
    pub mods_without_archive: Vec<String>,
}

fn download(archive: Archive) -> Download {
    let text = |number: u64| number.to_string();
    Download {
        file: archive.file,
        size: archive.size,
        state: match archive.state {
            State::Installed => DownloadState::Installed,
            State::Uninstalled => DownloadState::NotInstalled,
            State::Hidden => DownloadState::Hidden,
            State::Paused => DownloadState::Unfinished,
        },
        installed_as: archive.matched_mod.map(|found| found.name),
        name: archive.mod_name.or(archive.name),
        version: archive.version,
        newest_version: archive.newest_version,
        nexus_mod: archive.nexus_mod_id.map(text),
        nexus_file: archive.nexus_file_id.map(text),
        md5: archive.md5,
        sha256: archive.sha256,
    }
}

fn listed(list: ListOutput) -> Downloads {
    Downloads {
        folder: list.downloads_dir,
        archives: list.archives.into_iter().map(download).collect(),
        mods_without_archive: list
            .mods_without_archive
            .into_iter()
            .map(|found| found.name)
            .collect(),
    }
}

fn list_text(list: &Downloads) -> String {
    let mut lines = vec![format!(
        "{} in {}",
        crate::instance::plural(list.archives.len(), "archive"),
        list.folder
    )];
    lines.extend(list.archives.iter().map(|archive| {
        let of = archive
            .installed_as
            .as_ref()
            .map_or_default(|name| format!(" -> {name}"));
        format!("  {:<13} {}{of}", archive.state.word(), archive.file)
    }));
    if !list.mods_without_archive.is_empty() {
        lines.push("Mods without an archive here:".to_owned());
        lines.extend(
            list.mods_without_archive
                .iter()
                .map(|name| format!("  {name}")),
        );
    }
    lines.join("\n")
}

fn show_text(archive: &Download) -> String {
    let mut lines = vec![
        archive.file.clone(),
        format!("  state: {}", archive.state.word()),
        format!("  size: {}", super::size(archive.size)),
    ];
    for (what, value) in [
        ("Mod", &archive.installed_as),
        ("name", &archive.name),
        ("version", &archive.version),
        ("newest version", &archive.newest_version),
        ("Nexus Mods number", &archive.nexus_mod),
        ("Nexus Mods file", &archive.nexus_file),
        ("SHA-256", &archive.sha256),
        ("MD5", &archive.md5),
    ] {
        if let Some(value) = value {
            lines.push(format!("  {what}: {value}"));
        }
    }
    lines.join("\n")
}

/// `mods downloads list`.
pub(super) fn list(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = with_folder(JobSpec::of::<DownloadsListRequest, Downloads>(
        &["mods", "downloads", "list"],
        "List the archives in the downloads folder.",
        "Lists the archives in the downloads folder of the Instance with their state and the Mod that came from each. \
         With --unmatched, only what does not fit together: archives without a Mod, and Mods without an archive. It \
         reads only and never uses the network.",
        DOWNLOADS,
    ))
    .finish()?;
    Ok(reading(
        env,
        spec,
        |folder, request: &DownloadsListRequest, progress, cancel| {
            let list = api::ListRequest {
                instance: folder.to_owned(),
                downloads: request.downloads.clone(),
                unmatched: request.unmatched,
                hash: request.hash,
            };
            api::list(&list, progress, cancel)
        },
        |_, list| listed(list),
        list_text,
        clean,
    ))
}

/// `mods downloads show`.
pub(super) fn show(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = with_folder(JobSpec::of::<DownloadShowRequest, Download>(
        &["mods", "downloads", "show"],
        "Show what is known about one download.",
        "Shows the state of one archive of the downloads folder, the Mod that came from it, and what the file beside it \
         says about its origin. It reads only and never uses the network.",
        DOWNLOADS,
    ))
    .positional("archive")
    .finish()?;
    Ok(reading(
        env,
        spec,
        |folder, request: &DownloadShowRequest, progress, cancel| {
            let show = api::ShowRequest {
                instance: folder.to_owned(),
                downloads: request.downloads.clone(),
                archive: request.archive.clone(),
                hash: request.hash,
            };
            api::show(&show, progress, cancel)
        },
        |_, shown| download(shown.archive),
        show_text,
        clean,
    ))
}

/// An install from the downloads folder: the Mod, and why the archive could not be marked as installed.
#[derive(Debug, Serialize)]
struct Installed {
    #[serde(flatten)]
    report: Report,
    #[serde(skip_serializing_if = "Option::is_none")]
    not_marked: Option<String>,
}

fn installed_shown(done: &Installed) -> Shown {
    let mut shown = shown(&done.report);
    if let Some(why) = &done.not_marked {
        shown.lines.push(format!(
            "the Mod is installed, and only the note beside the archive that says so could not be written: {why}"
        ));
    }
    shown
}

/// `mods downloads install`.
pub(super) fn install(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let help = format!(
        "Installs the Mod in an archive of the downloads folder, as `raul mods install` does with the path of it, and \
         marks the archive as installed. {OTHER_GAME} When the installer of the Mod asks something, nothing is installed and the \
         questions are listed (exit code 2): answer them with --choose or --answers. At a terminal the command asks them \
         one by one. The command shows what it would \
         change and asks first; --yes does not ask and --dry-run only shows. `raul instance undo` removes the Mod again."
    );
    let spec = with_folder(JobSpec::of::<DownloadInstallRequest, Changed>(
        &["mods", "downloads", "install"],
        "Install a Mod from the downloads folder.",
        &help,
        DOWNLOADS,
    ))
    .positional("archive")
    .path_param("answers")
    .param_faces("answers", WITH_PATHS)
    .changes(true)
    .finish()?;
    let job = changing(
        env,
        spec,
        |folder, request: &DownloadInstallRequest, dry_run, progress, cancel| {
            let install = api::InstallRequest {
                instance: folder.to_owned(),
                downloads: request.downloads.clone(),
                archive: request.archive.clone(),
                profile: request.profile.clone(),
                name: request.name.clone(),
                dry_run,
                answers: None,
                placement: placement(request.after.as_ref(), request.position)?,
                max_extract_bytes: None,
                extract_limits: request.limits(),
            };
            let choices = InstallChoices {
                fomod_answers: Some(answers(request.answers.as_deref(), &request.choose)?),
                on_conflict: request.on_conflict.into(),
                other_game: request.other_game,
            };
            let output = match api::install_with(&install, &choices, progress, cancel)? {
                Outcome::Done(output) => output,
                Outcome::Cancelled => return Ok(Outcome::Cancelled),
            };
            Ok(match answered(Outcome::Done(output.install))? {
                Outcome::Done(report) => Outcome::Done(Installed {
                    report,
                    not_marked: output.meta.and_then(|meta| meta.warning),
                }),
                Outcome::Cancelled => Outcome::Cancelled,
            })
        },
        installed_shown,
    )?;
    let installer = |folder: &Path, request: &DownloadInstallRequest| {
        let (downloads, _) = api::downloads_dir(folder, request.downloads.as_deref());
        Ok(NextRequest {
            instance: folder.to_owned(),
            profile: request.profile.clone(),
            archive: Some(downloads.join(&request.archive)),
            answers: answers(request.answers.as_deref(), &request.choose)?,
            previous: BTreeMap::new(),
            every_choice: false,
            reconfigure: None,
            max_extract_bytes: None,
            extract_limits: request.limits(),
        })
    };
    Ok(asking(env, job, installer, |_| false))
}

fn change_shown(done: &ChangeOutput) -> Shown {
    let archive = &done.archive;
    let mut lines = Vec::new();
    if done.changed {
        lines.push(match done.action {
            Action::Hide => format!("hide `{archive}` in the list of downloads"),
            Action::Unhide => format!("show `{archive}` in the list of downloads again"),
            Action::Forget => format!("move `{archive}` to the trash of the Instance"),
        });
        if done.action == Action::Forget {
            lines.push(
                "no Mod changes; the archive is deleted when its time in the trash is over"
                    .to_owned(),
            );
        }
        if let Some(folder) = &done.trashed_to {
            lines.push(format!("until then it is in `{folder}` of the Instance"));
        }
    }
    Shown {
        profile: None,
        lines,
        undo: false,
    }
}

/// `mods downloads hide`, `unhide` and `forget`.
pub(super) fn change(env: &Env, action: Action) -> Result<Arc<dyn Job>, SpecError> {
    let (word, summary, help) = match action {
        Action::Hide => (
            "hide",
            "Hide a download in the list.",
            "Marks an archive of the downloads folder as hidden, as Mod Organizer 2 does. The archive stays where it is, \
             and `raul mods downloads unhide` shows it again.",
        ),
        Action::Unhide => (
            "unhide",
            "Show a hidden download in the list again.",
            "Takes the mark off that hides an archive of the downloads folder.",
        ),
        Action::Forget => (
            "forget",
            "Move a download to the trash.",
            "Moves an archive of the downloads folder to the trash of the Instance, where it stays 14 days unless the \
             Instance says otherwise. The Mod that came from it stays, but can no longer be installed again without it. \
             `raul instance undo` does not bring it back: move the file out of the trash yourself.",
        ),
    };
    let help = format!(
        "{help} The command shows what it would change and asks first; --yes does not ask and --dry-run only shows."
    );
    let spec = with_folder(JobSpec::of::<DownloadRequest, Changed>(
        &["mods", "downloads", word],
        summary,
        &help,
        DOWNLOADS,
    ))
    .positional("archive")
    .changes(true)
    .finish()?;
    macro_rules! run {
        ($action:expr) => {
            |folder, request: &DownloadRequest, dry_run, progress, cancel| {
                let change = api::ChangeRequest {
                    instance: folder.to_owned(),
                    downloads: request.downloads.clone(),
                    archive: request.archive.clone(),
                    action: $action,
                    dry_run,
                };
                api::change(&change, progress, cancel)
            }
        };
    }
    match action {
        Action::Hide => changing(env, spec, run!(Action::Hide), change_shown),
        Action::Unhide => changing(env, spec, run!(Action::Unhide), change_shown),
        Action::Forget => changing(env, spec, run!(Action::Forget), change_shown),
    }
}
