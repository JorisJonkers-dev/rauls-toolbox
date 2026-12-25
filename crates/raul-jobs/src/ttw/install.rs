// SPDX-License-Identifier: GPL-3.0-only

//! `raul ttw install`: the package becomes one Mod of an Instance.

use std::path::PathBuf;
use std::sync::Arc;

use nvbase_jobs::{CancelToken, Event, Failure, FailureKind, Outcome, ProgressSink};
use nvplay_install::Game;
use raul_drivers::Stop;
use raul_drivers::events::{Event as Step, Status};
use raul_drivers::ttw::package::{Package, size_text};
use raul_drivers::ttw::{Checked, DEFAULT_TIMEOUT, MOD_NAME, TtwRequest, check, install_with_stop};
use raul_job::{Face, Faces, Job, JobSpec, Planned, SpecError, Verdict};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ttwright_contract::ErrorCode;

use super::verify::{Unfinished, unfinished};
use super::{inspected, name_of, only_copy, why_not};
use crate::env::{Env, KnownInstance};
use crate::on_instance::{NamesInstance, on_instance};

/// What `ttw install` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct InstallRequest {
    /// The package: the `.mpi` file, or the download that holds it.
    pub package: PathBuf,
    /// The name of the Instance to install into. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// The name of the Profile to enable the Mod in. Without it, the active Profile of the Instance, or the only one
    /// it has.
    #[serde(default)]
    pub profile: Option<String>,
    /// The Fallout 3 folder. Without it, the one copy that this machine has.
    #[serde(default)]
    pub fallout3: Option<PathBuf>,
    /// The Fallout: New Vegas folder. Without it, the game of the Instance.
    #[serde(default)]
    pub new_vegas: Option<PathBuf>,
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
    fallout3: PathBuf,
    new_vegas: PathBuf,
    package_bytes: u64,
}

/// What `ttw install` did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub(super) struct InstallOutcome {
    /// The Instance.
    pub instance: String,
    /// The Profile that the Mod is enabled in. None when it is in no Profile yet.
    pub profile: Option<String>,
    /// The Mod.
    pub mod_name: String,
    /// The version of the package.
    pub version: Option<String>,
    /// How many files the Mod has.
    pub files: u64,
    /// The plugins that were enabled, in their Load order.
    pub plugins: Vec<String>,
    /// What did not go as planned and did not stop the install.
    pub warnings: Vec<String>,
}

/// The run of the driver that `request` means, for the folders in `plan`.
fn driver_request(
    env: &Env,
    instance: &KnownInstance,
    request: &InstallRequest,
    fallout3: PathBuf,
    new_vegas: Option<PathBuf>,
) -> TtwRequest {
    TtwRequest {
        instance: instance.folder.clone(),
        profile: request.profile.clone(),
        fallout3: Some(fallout3),
        newvegas: new_vegas,
        package: Some(request.package.clone()),
        dry_run: false,
        resume: request.resume,
        timeout: DEFAULT_TIMEOUT,
        free_space: env.free_space,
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
            "go on with the install that stopped after {} files and {} archives",
            stopped.files, stopped.archives
        )),
        (Some(stopped), false) => lines.push(format!(
            "remove what an install that stopped has made, {} files and {} archives, and start again (--resume goes \
             on with it instead)",
            stopped.files, stopped.archives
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
    lines.push(format!(
        "make the files of {title} from Fallout 3 in {} and Fallout: New Vegas in {}, which stay as they are",
        checked.fallout3.display(),
        checked.newvegas.display()
    ));
    lines.push(match &checked.profile {
        Some(profile) => format!(
            "add them as the Mod `{MOD_NAME}`, enable it and its plugins in the Profile `{profile}`, and sort the Load \
             order"
        ),
        None => format!("add them as the Mod `{MOD_NAME}`, enabled in no Profile yet"),
    });
    lines
}

fn plan(
    env: &Env,
    instance: &KnownInstance,
    request: &InstallRequest,
) -> Result<Planned<InstallPlan>, Failure> {
    let fallout3 = match &request.fallout3 {
        Some(folder) => folder.clone(),
        None => only_copy(env, Game::Fallout3, "--fallout3")?,
    };
    let run = driver_request(env, instance, request, fallout3, request.new_vegas.clone());
    let checked = check(&run).map_err(|(_, why)| Failure::refused(why))?;
    let stopped = unfinished(&instance.name, &instance.folder);
    Ok(Planned {
        changes: lines(request, &checked, stopped.as_ref())?,
        data: InstallPlan {
            profile: checked.profile,
            fallout3: checked.fallout3,
            new_vegas: checked.newvegas,
            package_bytes: checked.package_bytes,
        },
    })
}

/// What the install of the package in `checked` would do, one line each.
///
/// # Errors
/// A refusal of a package that Raul does not install.
pub(crate) fn lines(
    request: &InstallRequest,
    checked: &Checked,
    stopped: Option<&Unfinished>,
) -> Result<Vec<String>, Failure> {
    // A download is not unpacked for the plan; the install checks what is in it before it writes a file of the Mod.
    let title = match &checked.package {
        Package::Archive { .. } => MOD_NAME.to_owned(),
        Package::Mpi { path, .. } => {
            let package = inspected(path)?;
            if let Some(why) = why_not(&package).first() {
                let name = name_of(path);
                return Err(Failure::refused(format!(
                    "{name} cannot be installed: {why}"
                )));
            }
            let words = [package.title, package.version];
            words.into_iter().flatten().collect::<Vec<_>>().join(" ")
        }
    };
    Ok(changes(request, &title, checked, stopped))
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
        "add_mod" => "adding the Mod",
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
    instance: &KnownInstance,
    request: &InstallRequest,
    plan: InstallPlan,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Outcome<InstallOutcome, Failure> {
    let run = driver_request(env, instance, request, plan.fallout3, Some(plan.new_vegas));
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
        return Outcome::Completed(InstallOutcome {
            instance: instance.name.clone(),
            profile: Some(result.profile).filter(|name| !name.is_empty()),
            mod_name: result.mod_name.unwrap_or_else(|| MOD_NAME.to_owned()),
            version: result
                .ttwright
                .as_ref()
                .and_then(|doc| doc["package"]["version"].as_str())
                .map(str::to_owned),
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
    let mut lines = vec![match &done.profile {
        Some(profile) => format!(
            "{}{version} is installed in the Instance `{}` and enabled in the Profile `{profile}`: {} files, {} plugins",
            done.mod_name,
            done.instance,
            done.files,
            done.plugins.len()
        ),
        None => format!(
            "{}{version} is installed in the Instance `{}`: {} files. It is enabled in no Profile yet",
            done.mod_name, done.instance, done.files
        ),
    }];
    lines.extend(done.warnings.iter().map(|why| format!("warning: {why}")));
    lines.join("\n")
}

const HELP: &str = "Installs a package of Tale of Two Wastelands into an Instance as one Mod, from your own copies of \
Fallout 3 and Fallout: New Vegas, which it only reads. The package is the .mpi file, or the download that holds it. \
Before it starts it shows what it will do; --dry-run stops there. It takes from minutes to an hour and needs tens of \
gigabytes of free space while it runs. When it is stopped or fails halfway, --resume goes on with it. The exit code \
is 0 when the Mod is installed, 2 when the install is refused before it changes anything, 3 when the package or a game \
copy is damaged or not the expected one, and 4 when it failed or was stopped.";

/// `ttw install`: a package becomes a Mod.
///
/// # Errors
///
/// Fails when the spec is malformed, which a test of this crate rules out.
pub(super) fn install(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<InstallRequest, InstallOutcome>(
        &["ttw", "install"],
        "Install Tale of Two Wastelands into an Instance as a Mod.",
        HELP,
        "ttw-install",
    )
    .faces(Faces::only(Face::Cli).with(Face::Window))
    .changes(true)
    .path_param("package")
    .path_param("fallout3")
    .path_param("new_vegas")
    .positional("package")
    .finish()?;
    let (planning, applying) = (env.clone(), env.clone());
    on_instance(
        env,
        spec,
        move |instance, request: &InstallRequest, _progress, _cancel| match plan(
            &planning, instance, request,
        ) {
            Ok(planned) => Outcome::Completed(planned),
            Err(failure) => Outcome::Failed(failure),
        },
        move |instance, request: InstallRequest, plan: InstallPlan, progress, cancel| {
            apply(&applying, instance, &request, plan, progress, cancel)
        },
        text,
        |_| Verdict::Clean,
    )
}
