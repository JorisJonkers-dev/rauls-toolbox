// SPDX-License-Identifier: GPL-3.0-only

//! `raul ttw install`: the package becomes one Mod of an Instance, or the files of a folder. They are one job with two
//! entries: the one for an Instance holds its lock, and the one for a folder has no Instance.

use std::path::PathBuf;
use std::sync::Arc;

use nvbase_jobs::{CancelToken, Event, Failure, FailureKind, Outcome, ProgressSink};
use nvplay_install::Game;
use raul_drivers::Stop;
use raul_drivers::events::{Event as Step, Status};
use raul_drivers::ttw::package::{Package, size_text};
use raul_drivers::ttw::{
    Checked, DEFAULT_TIMEOUT, MOD_NAME, Target, TtwRequest, check, install_with_stop,
};
use raul_job::{ChangingEntry, Face, Faces, Job, JobSpec, Planned, Shell, SpecError, Verdict};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ttwright_api::app::LocationBindings;
use ttwright_api::package::Inspected;
use ttwright_contract::ErrorCode;

use super::verify::{NOT_BOTH, Place, Unfinished, unfinished};
use super::{inspected, name_of, only_copy, package_at, why_not};
use crate::env::Env;
use crate::on_instance::{NamesInstance, on_instance, or_plain};

/// What `ttw install` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct InstallRequest {
    /// The package: the `.mpi` file, or the download that holds it.
    pub package: PathBuf,
    /// The name of the Instance to install into. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// The name of the Profile to enable the mod in. Without it, the active Profile of the Instance, or the only one
    /// it has.
    #[serde(default)]
    pub profile: Option<String>,
    /// Install into this folder instead of an Instance. It gets the files as they are, and no mod is made. The folder is
    /// new or empty.
    #[serde(default)]
    pub folder: Option<PathBuf>,
    /// The Fallout 3 folder. Without it, the copy that the settings name, or the only one of this machine.
    #[serde(default)]
    pub fallout3: Option<PathBuf>,
    /// The Fallout: New Vegas folder. Without it, the game of the Instance; for a folder as for Fallout 3.
    #[serde(default)]
    pub new_vegas: Option<PathBuf>,
    /// The Oblivion folder, for a package that needs it.
    #[serde(default)]
    pub oblivion: Option<PathBuf>,
    /// `NAME=PATH`: a folder or an archive that the package asks for by name. `raul ttw inspect` lists the names.
    #[serde(default)]
    pub location: Vec<String>,
    /// Install a version of Tale of Two Wastelands that Raul was not tried with.
    #[serde(default)]
    pub allow_unsupported_version: bool,
    /// Go on with an install that stopped, instead of starting again.
    #[serde(default)]
    pub resume: bool,
}

impl NamesInstance for InstallRequest {
    fn instance(&self) -> Option<&str> {
        self.instance.as_deref()
    }
}

/// What a plan of an install keeps: everything that it was made from. When one of these is another by the time of the
/// yes, the plan is out of date.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct InstallPlan {
    profile: Option<String>,
    fallout3: Option<PathBuf>,
    new_vegas: Option<PathBuf>,
    package_bytes: u64,
}

/// What `ttw install` did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub(super) struct InstallOutcome {
    /// The Instance. None for an install into a folder.
    pub instance: Option<String>,
    /// The Profile that the mod is enabled in. None when it is in no Profile yet.
    pub profile: Option<String>,
    /// The mod. None for an install into a folder.
    pub mod_name: Option<String>,
    /// The folder that has the files. None for an install into an Instance.
    pub folder: Option<PathBuf>,
    /// The title of the package.
    pub title: String,
    /// The version of the package.
    pub version: Option<String>,
    /// How many files were made.
    pub files: u64,
    /// The plugins that were enabled, in their Load order.
    pub plugins: Vec<String>,
    /// What did not go as planned and did not stop the install.
    pub warnings: Vec<String>,
}

/// Where `request` puts the files, when it names a folder.
fn folder_of(request: &InstallRequest) -> Result<Option<Place>, Failure> {
    let Some(folder) = &request.folder else {
        return Ok(None);
    };
    if request.instance.is_some() || request.profile.is_some() {
        return Err(Failure::invalid(NOT_BOTH));
    }
    Place::folder(folder).map(Some)
}

/// The run of the driver that `request` means, for the folders in `plan`.
fn driver_request(
    env: &Env,
    place: &Place,
    request: &InstallRequest,
    fallout3: Option<PathBuf>,
    new_vegas: Option<PathBuf>,
) -> TtwRequest {
    TtwRequest {
        target: place.target.clone(),
        fallout3,
        newvegas: new_vegas,
        oblivion: request.oblivion.clone(),
        locations: request.location.clone(),
        allow_unsupported_version: request.allow_unsupported_version,
        package: Some(request.package.clone()),
        dry_run: false,
        resume: request.resume,
        timeout: DEFAULT_TIMEOUT,
        free_space: env.free_space,
    }
}

/// `names` as one part of a sentence.
fn listed(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [only] => only.clone(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}

/// The lines of the plan: what is read, what is made, and what becomes of an install that stopped.
fn changes(
    request: &InstallRequest,
    title: &str,
    checked: &Checked,
    stopped: Option<&Unfinished>,
) -> Vec<String> {
    let mut lines = Vec::new();
    match (stopped, request.resume) {
        (Some(stopped), true) => lines.push(format!(
            "go on with the install that stopped after {} and {}",
            crate::instance::plural(stopped.files, "file"),
            crate::instance::plural(stopped.archives, "archive")
        )),
        (Some(stopped), false) => lines.push(format!(
            "remove what an install that stopped has made, {} and {}, and start again (--resume goes on \
             with it instead)",
            crate::instance::plural(stopped.files, "file"),
            crate::instance::plural(stopped.archives, "archive")
        )),
        (None, _) => {}
    }
    if let Package::Archive {
        entry,
        unpacked_bytes,
        ..
    } = &checked.package
    {
        lines.push(format!(
            "unpack `{entry}` from {} ({}), and check only then whether Raul installs its version; the space is free \
             again afterwards",
            name_of(&request.package),
            size_text(*unpacked_bytes)
        ));
    }
    let games = [
        (&checked.fallout3, "Fallout 3"),
        (&checked.newvegas, "Fallout: New Vegas"),
        (&request.oblivion, "Oblivion"),
    ];
    let mut sources: Vec<String> = games
        .into_iter()
        .filter_map(|(folder, game)| {
            let folder = folder.as_ref()?;
            Some(format!("{game} in {}", folder.display()))
        })
        .collect();
    let named = LocationBindings::parse(&request.location).unwrap_or_default();
    sources.extend(
        named
            .iter()
            .map(|location| format!("`{}` in {}", location.name, location.path.display())),
    );
    lines.push(if sources.is_empty() {
        format!("make the files of {title}")
    } else {
        format!(
            "make the files of {title} from {}, which stay as they are",
            listed(&sources)
        )
    });
    lines.push(match (&request.folder, &checked.profile) {
        (Some(folder), _) => format!(
            "write them to {} as they are; no mod is made",
            std::path::absolute(folder)
                .as_deref()
                .unwrap_or(folder)
                .display()
        ),
        (None, Some(profile)) => format!(
            "add them as the mod `{MOD_NAME}`, enable it and its plugins in the Profile `{profile}`, and sort the Load \
             order"
        ),
        (None, None) => format!("add them as the mod `{MOD_NAME}`, enabled in no Profile yet"),
    });
    lines
}

fn plan(
    env: &Env,
    place: &Place,
    request: &InstallRequest,
) -> Result<Planned<InstallPlan>, Failure> {
    let package = looked(request)?;
    // What a download needs is known once it is unpacked; Tale of Two Wastelands is made of both games.
    let games = package
        .as_ref()
        .and_then(|package| package.needs.as_ref().ok())
        .map(|needs| needs.games);
    let copy = |named: &Option<PathBuf>, needed: bool, game, option| match named {
        Some(folder) => Ok(Some(folder.clone())),
        None if needed => only_copy(env, game, option).map(Some),
        None => Ok(None),
    };
    let fallout3 = copy(
        &request.fallout3,
        games.is_none_or(|games| games.fallout3),
        Game::Fallout3,
        "--fallout3",
    )?;
    let new_vegas = copy(
        &request.new_vegas,
        place.instance.is_none() && games.is_none_or(|games| games.falloutnv),
        Game::NewVegas,
        "--new-vegas",
    )?;
    let run = driver_request(env, place, request, fallout3, new_vegas);
    let checked = check(&run).map_err(|(_, why)| Failure::refused(why))?;
    let stopped = unfinished(place);
    Ok(Planned {
        changes: lines(request, package.as_ref(), &checked, stopped.as_ref()),
        data: InstallPlan {
            profile: checked.profile,
            fallout3: checked.fallout3,
            new_vegas: checked.newvegas,
            package_bytes: checked.package_bytes,
        },
    })
}

/// How a person names the folder or the archive that a package calls `name`. The name is text of a stranger, so one
/// that `shell` could read as something else is not put into a command.
pub(super) fn location_option(name: &str, shell: Shell) -> String {
    shell.word(&format!("{name}=PATH")).map_or_else(
        || "name it with --location, as `raul ttw inspect` shows it".to_owned(),
        |word| format!("name it with --location {word}"),
    )
}

/// What the package of `request` says about itself. None for a download, which is not unpacked for a plan; the install
/// checks what is in it before it writes a file.
///
/// # Errors
/// A refusal of a package that Raul does not install, or that needs something that `request` does not name.
pub(crate) fn looked(request: &InstallRequest) -> Result<Option<Inspected>, Failure> {
    let path = &request.package;
    // Of a download too, which is unpacked before anything else reads them.
    LocationBindings::parse(&request.location).map_err(|why| Failure::invalid(why.to_string()))?;
    if !path.is_dir()
        && let Package::Archive { .. } =
            package_at(path).map_err(|why| Failure::refused(why.to_string()))?
    {
        return Ok(None);
    }
    let mut package = inspected(path, &request.location)?;
    if request.allow_unsupported_version {
        package.support = ttwright_contract::VersionSupport::Supported;
    }
    let mut missing = why_not(&package);
    if let Ok(needs) = &package.needs {
        if needs.games.oblivion && request.oblivion.is_none() {
            missing.push("it needs a copy of Oblivion; name its folder with --oblivion".to_owned());
        }
        missing.extend(
            needs
                .locations
                .iter()
                .filter(|location| location.required && !location.bound)
                .map(|location| {
                    format!(
                        "it needs the folder or archive `{}`; {}",
                        location.name,
                        location_option(&location.name, Shell::here())
                    )
                }),
        );
    }
    match missing.first() {
        Some(why) => Err(Failure::refused(format!(
            "{} cannot be installed: {why}",
            name_of(path)
        ))),
        None => Ok(Some(package)),
    }
}

/// What the install of the package in `checked` would do, one line each. `package` is what [`looked`] found.
pub(crate) fn lines(
    request: &InstallRequest,
    package: Option<&Inspected>,
    checked: &Checked,
    stopped: Option<&Unfinished>,
) -> Vec<String> {
    let title = package.map_or_else(
        || MOD_NAME.to_owned(),
        |package| {
            let words = [package.title.as_deref(), package.version.as_deref()];
            words.into_iter().flatten().collect::<Vec<_>>().join(" ")
        },
    );
    changes(request, &title, checked, stopped)
}

/// The words for a phase of the driver.
fn words(phase: &str) -> &str {
    match phase {
        "package" => "reading the package",
        "unpack" => "unpacking the download",
        "preflight" => "checking what the package needs",
        "checks" => "checking the game copies",
        "assets" => "making the files",
        "post_install" => "finishing the files",
        "add_mod" => "adding the mod",
        other => other,
    }
}

const GO_ON: &str = "`raul ttw install --resume` goes on with this install";

/// Why an install failed: what the driver says, the warnings before it, which often say what led to it, and how to go
/// on.
pub(super) fn reason(message: String, warnings: &[String], resumable: bool) -> String {
    let mut lines = vec![message];
    lines.extend(warnings.iter().map(|warning| format!("warning: {warning}")));
    if resumable {
        lines.push(format!("{GO_ON}, once the cause is gone"));
    }
    lines.join("\n")
}

fn apply(
    env: &Env,
    place: &Place,
    request: &InstallRequest,
    plan: InstallPlan,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Outcome<InstallOutcome, Failure> {
    let run = driver_request(env, place, request, plan.fallout3, plan.new_vegas);
    let mut warnings = Vec::new();
    let stop = || cancel.is_cancelled();
    let ended = install_with_stop(&run, Stop::Run(&stop), &mut |step| match step {
        Step::Phase { phase } => progress.report(&Event::new(words(&phase), 0, 0)),
        Step::Progress {
            phase, done, of, ..
        } => progress.report(&Event::new(words(&phase), done, of)),
        Step::Warning { message } => warnings.push(message),
        Step::Started { .. } | Step::Result { .. } | Step::Finished { .. } => {}
    });
    let result = ended.result;
    let Some(error) = result.error else {
        let about = |field: &str| {
            let package = &result.ttwright.as_ref()?["package"];
            package[field].as_str().map(str::to_owned)
        };
        return Outcome::Completed(InstallOutcome {
            instance: place.instance.clone(),
            title: about("title").unwrap_or_else(|| MOD_NAME.to_owned()),
            version: about("version"),
            profile: Some(result.profile).filter(|name| !name.is_empty()),
            mod_name: result.mod_name,
            folder: match &place.target {
                Target::Folder(folder) => Some(folder.clone()),
                Target::Instance { .. } => None,
            },
            files: result.files.unwrap_or_default(),
            plugins: result.plugins_enabled,
            warnings,
        });
    };
    if result.status == Status::Cancelled {
        if cancel.is_cancelled() {
            if result.resumable {
                progress.report(&Event::new(format!("stopped; {GO_ON}"), 0, 0));
            }
            return Outcome::Cancelled;
        }
        return Outcome::Failed(Failure::failed(format!(
            "the install was stopped because it took longer than {} hours; {GO_ON}",
            DEFAULT_TIMEOUT.as_secs() / 3600
        )));
    }
    let why = reason(error.message, &warnings, result.resumable);
    // What is damaged is told apart from a step that failed.
    let damaged = [
        ErrorCode::MpiInvalid,
        ErrorCode::ManifestInvalid,
        ErrorCode::ManifestMissing,
        ErrorCode::CheckFailed,
    ]
    .iter()
    .any(|code| error.ttwright_code.as_deref() == Some(code.to_string().as_str()));
    Outcome::Failed(match result.status {
        _ if damaged => Failure::new(FailureKind::Corrupt, why),
        Status::Refused | Status::Unsupported => Failure::refused(why),
        _ => Failure::failed(why),
    })
}

fn text(done: &InstallOutcome) -> String {
    let version = done
        .version
        .as_ref()
        .map_or_else(String::new, |version| format!(" {version}"));
    let title = &done.title;
    let instance = done.instance.as_deref().unwrap_or_default();
    let mut lines = vec![match (&done.folder, &done.profile) {
        (Some(folder), _) => format!(
            "{title}{version} is installed in {}: {}",
            folder.display(),
            crate::instance::plural(done.files, "file")
        ),
        (None, Some(profile)) => format!(
            "{title}{version} is installed in the Instance `{instance}` and enabled in the Profile `{profile}`: {}, \
             {}",
            crate::instance::plural(done.files, "file"),
            crate::instance::plural(done.plugins.len(), "plugin")
        ),
        (None, None) => format!(
            "{title}{version} is installed in the Instance `{instance}`: {}. It is enabled in no Profile yet",
            crate::instance::plural(done.files, "file")
        ),
    }];
    lines.extend(done.warnings.iter().map(|why| format!("warning: {why}")));
    lines.join("\n")
}

const HELP: &str = "Installs a package of Tale of Two Wastelands into an Instance as one mod, from your own copies of \
Fallout 3 and Fallout: New Vegas, which it only reads. With --folder the files go into that folder instead, and no \
Instance is touched. The package is the .mpi file, or the download that holds it. \
Before it starts it shows what it will do; --dry-run stops there. It takes from minutes to an hour and needs tens of \
gigabytes of free space while it runs. When it is stopped or fails halfway, --resume goes on with it. The exit code \
is 0 when the mod is installed, 2 when the install is refused before it changes anything, 3 when the package or a game \
copy is damaged or not the expected one, and 4 when it failed or was stopped.";

/// `ttw install`: a package becomes a Mod.
///
/// # Errors
///
/// Fails when the spec is malformed, which a test of this crate rules out.
pub(super) fn install(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<InstallRequest, InstallOutcome>(
        &["ttw", "install"],
        "Install Tale of Two Wastelands into an Instance as a mod, or into a folder.",
        HELP,
        "ttw-install",
    )
    .faces(Faces::only(Face::Cli).with(Face::Window))
    .changes(true)
    .path_param("package")
    .path_param("folder")
    .path_param("fallout3")
    .path_param("new_vegas")
    .path_param("oblivion")
    .positional("package")
    .finish()?;
    let (planning, applying) = (env.clone(), env.clone());
    let instance = on_instance(
        env,
        spec.clone(),
        move |instance, request: &InstallRequest, _progress, _cancel| {
            let place = Place::of(instance, request.profile.as_deref());
            Outcome::from_result(plan(&planning, &place, request))
        },
        move |instance, request: InstallRequest, plan: InstallPlan, progress, cancel| {
            let place = Place::of(instance, request.profile.as_deref());
            apply(&applying, &place, &request, plan, progress, cancel)
        },
        text,
        |_| Verdict::Clean,
    )?;
    let place = |request: &InstallRequest| {
        folder_of(request)?.ok_or_else(|| Failure::internal("no folder is named"))
    };
    let (planning, applying) = (env.clone(), env.clone());
    let folder = ChangingEntry::new(
        spec,
        move |request: &InstallRequest, _: &mut dyn ProgressSink, _: &CancelToken| {
            Outcome::from_result(place(request).and_then(|place| plan(&planning, &place, request)))
        },
        move |request: InstallRequest,
              plan: InstallPlan,
              progress: &mut dyn ProgressSink,
              cancel: &CancelToken| match place(&request) {
            Ok(place) => apply(&applying, &place, &request, plan, progress, cancel),
            Err(failure) => Outcome::Failed(failure),
        },
        text,
        |_: &InstallOutcome| Verdict::Clean,
    );
    Ok(or_plain(instance, folder, |request| {
        !request["folder"].is_null()
    }))
}
