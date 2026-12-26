// SPDX-License-Identifier: GPL-3.0-only

//! A trial of what a setup will install, for its plan: an archive that cannot be read, an installer with an open
//! question, a Profile name or a catalogue that nothing can be done with are then known before anyone is asked, and not
//! after an hour of work.
//!
//! The trial is an empty Instance in the temporary folder, made for the same base copy, on which the jobs of `nvmod-api`
//! run as the steps will run them, the installs as dry runs. It is gone when the trial ends. Of the plugins of Tale of
//! Two Wastelands it knows only the main one, so an installer that looks for another may still stop the run with a question.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use nvmod_api::import_mo2::Plan;
use nvmod_api::install::{InstallOutput, InstallRequest, Question, Report};
use nvmod_api::{CancelToken, ErrorKind, JobError, NoProgress, Outcome, Progress};
use nvmod_instance::NvmodInstance;

use super::{Request, Step};
use crate::game_ini::ttw::MASTER;

const JOB: &str = "setup.trial";

/// The files of a Profile that the installer of a Mod looks at.
const PLUGIN_LISTS: [&str; 2] = ["plugins.txt", "loadorder.txt"];

/// What the Instance holds when the Mods go in.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Before {
    /// The Profile they go into. None takes the default name.
    pub profile: Option<String>,
    /// The text of `plugins.txt` and of `loadorder.txt`. None keeps those of a new Profile.
    pub plugins: Option<[Vec<u8>; 2]>,
    /// The names of the Mods.
    pub mods: Vec<String>,
}

impl Before {
    /// What an import of `plan` brings over.
    #[must_use]
    pub fn of_import(plan: &Plan) -> Self {
        let text = |names: &[String]| (names.join("\r\n") + "\r\n").into_bytes();
        Self {
            profile: Some(plan.profile.clone()),
            plugins: Some([text(&plan.plugins), text(&plan.load_order)]),
            mods: plan.mods.clone(),
        }
    }

    /// What the Instance at `instance` holds, for its Profile `profile` or the only one. An Instance that has no Profile
    /// yet gets one of that name.
    ///
    /// # Errors
    /// The Instance or its Mods cannot be read.
    pub fn of_instance(instance: &Path, profile: Option<&str>) -> Result<Self, JobError> {
        let failed = |why: String| JobError::new(ErrorKind::Refused, JOB, why);
        let opened = NvmodInstance::open_read_only(instance).map_err(|e| failed(e.to_string()))?;
        let profiles = opened.profile_names().map_err(|e| failed(e.to_string()))?;
        let profile = if profiles.is_empty() {
            profile.map(str::to_owned)
        } else {
            Some(
                opened
                    .resolve_profile(profile)
                    .map_err(|e| failed(e.to_string()))?,
            )
        };
        let mods = instance.join("mods");
        let named = |e: io::Error| failed(format!("{}: {e}", mods.display()));
        let mods = fs::read_dir(&mods)
            .and_then(|entries| {
                entries
                    .map(|entry| Ok(entry?.file_name().to_string_lossy().into_owned()))
                    .collect::<io::Result<Vec<_>>>()
            })
            .map_err(named)?;
        let plugins = profile.as_ref().and_then(|name| {
            let folder = opened.profile_dir(name);
            let [active, order] = PLUGIN_LISTS.map(|list| fs::read(folder.join(list)).ok());
            Some([active?, order?])
        });
        Ok(Self {
            profile,
            plugins,
            mods,
        })
    }
}

/// An archive that the setup will install.
#[derive(Debug, Clone)]
pub struct Tried {
    /// The archive.
    pub archive: PathBuf,
    /// Its size; none for a folder.
    pub bytes: Option<u64>,
    /// What its install would do.
    pub report: Report,
}

/// Why the trial says that the setup cannot run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stopped {
    /// The installer of the archive asks something that the request does not answer.
    Asks(PathBuf, Vec<Question>),
    /// Two archives, or an archive and what is there before it, would become the Mod of this name.
    Twice(PathBuf, String),
    /// A step would be refused, and this is why. The archive is named when it is about one.
    Refused(Option<PathBuf>, JobError),
}

/// The trial's own Instance, which goes when this is dropped.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> io::Result<Self> {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let root = std::env::temp_dir();
        loop {
            let number = NEXT.fetch_add(1, Ordering::Relaxed);
            let folder = root.join(format!("raul-setup-{}-{number}", std::process::id()));
            match fs::create_dir(&folder) {
                Ok(()) => return Ok(Self(folder)),
                // What a run left that had the same number and was cut off.
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(e),
            }
        }
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Tries what is left of `request` when the steps in `done` have ended, in an Instance that holds what `before` says.
/// The Mods come back in the order of their install.
///
/// # Errors
/// The first thing that would stop the run.
pub fn run(
    request: &Request,
    done: &[String],
    before: &Before,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<Vec<Tried>>, Stopped> {
    let refused = |error| Stopped::Refused(None, error);
    let failed = |path: &Path, e: &io::Error| {
        let why = format!("{}: {e}", path.display());
        refused(JobError::new(ErrorKind::Failed, JOB, why))
    };
    let scratch = Scratch::new().map_err(|e| failed(&std::env::temp_dir(), &e))?;
    let instance = scratch.0.join("instance");
    let Outcome::Done(_) = nvmod_api::init::create(
        &nvmod_api::init::CreateRequest {
            instance: instance.clone(),
            base: request.base.clone(),
        },
        &mut NoProgress,
        cancel,
    )
    .map_err(refused)?
    else {
        return Ok(Outcome::Cancelled);
    };
    let Outcome::Done(made) = nvmod_api::profile::create(
        &nvmod_api::profile::CreateRequest {
            instance: instance.clone(),
            name: before.profile.clone(),
        },
        &mut NoProgress,
        cancel,
    )
    .map_err(refused)?
    else {
        return Ok(Outcome::Cancelled);
    };
    let lists = PLUGIN_LISTS.map(|list| instance.join("profiles").join(&made.profile).join(list));
    for (list, text) in lists.iter().zip(before.plugins.iter().flatten()) {
        fs::write(list, text).map_err(|e| failed(list, &e))?;
    }
    if !check(request, &instance, cancel).map_err(refused)? {
        return Ok(Outcome::Cancelled);
    }
    let add = |plugins: &[String]| -> Result<(), Stopped> {
        for list in &lists {
            let mut text = fs::read(list).map_err(|e| failed(list, &e))?;
            for plugin in plugins {
                text.extend_from_slice(plugin.as_bytes());
                text.extend_from_slice(b"\r\n");
            }
            fs::write(list, text).map_err(|e| failed(list, &e))?;
        }
        Ok(())
    };
    let mut names = before.mods.clone();
    if request.ttw.is_some() && !done.contains(&Step::Ttw.id()) {
        names.push(raul_drivers::ttw::MOD_NAME.to_owned());
        // The Mods come after it. Beside this plugin a Mod of Fallout 3 is none of another game.
        add(&[MASTER.to_owned()])?;
    }
    let mut tried = Vec::new();
    for archive in &request.mods {
        if done.contains(&Step::Mod(archive.clone()).id()) {
            continue;
        }
        let Some(one) = install(request, &instance, archive, progress, cancel)? else {
            return Ok(Outcome::Cancelled);
        };
        let name = &one.report.r#mod;
        if names.iter().any(|other| other.eq_ignore_ascii_case(name)) {
            return Err(Stopped::Twice(archive.clone(), name.clone()));
        }
        names.push(name.clone());
        add(&one.report.plugins)?;
        tried.push(one);
    }
    Ok(Outcome::Done(tried))
}

/// Reads the masterlist and the catalogue of the request as the last step will, with a check of the empty Instance.
/// What that finds does not count. `false` when it was cancelled.
fn check(request: &Request, instance: &Path, cancel: &CancelToken) -> Result<bool, JobError> {
    use nvmod_api::verify::{Severity, VerifyRequest, verify};
    let request = VerifyRequest {
        instance: instance.to_owned(),
        profile: None,
        masterlist: (!request.masterlist.as_os_str().is_empty())
            .then(|| request.masterlist.clone()),
        catalog: request.catalog.clone(),
        proton: None,
        fail_on: Severity::Error,
    };
    Ok(verify(&request, &mut NoProgress, cancel)?.done().is_some())
}

/// The dry run of one install. `None` when it was cancelled.
fn install(
    request: &Request,
    instance: &Path,
    archive: &Path,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Option<Tried>, Stopped> {
    let about = |error| Stopped::Refused(Some(archive.to_owned()), error);
    let size = fs::metadata(archive)
        .map_err(|e| about(JobError::new(ErrorKind::Refused, JOB, e.to_string())))?;
    let dry = InstallRequest {
        instance: instance.to_owned(),
        dry_run: true,
        ..super::run::install_request(request, archive)
    };
    match nvmod_api::install::install(&dry, progress, cancel).map_err(about)? {
        Outcome::Cancelled => Ok(None),
        Outcome::Done(InstallOutput::Questions(asked)) => {
            Err(Stopped::Asks(archive.to_owned(), asked))
        }
        Outcome::Done(InstallOutput::Installed(report)) => Ok(Some(Tried {
            archive: archive.to_owned(),
            bytes: size.is_file().then_some(size.len()),
            report,
        })),
    }
}

#[cfg(test)]
mod tests;
