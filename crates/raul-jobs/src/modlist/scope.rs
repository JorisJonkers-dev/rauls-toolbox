// SPDX-License-Identifier: GPL-3.0-only

//! What a command of a list works on: the list, a Profile of an Instance, what the person chose there, and the archives
//! in the downloads folder.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use nvbase_jobs::{CancelToken, Failure, FailureKind, ProgressSink};
use nvmod_api::downloads::downloads_dir;
use nvmod_api::install::LimitOverrides;
use nvmod_api::mods::CategorisedRow;
use nvmod_api::profile::{self, CreateRequest};
use nvmod_api::{ErrorKind, JobError, Outcome, Progress};
use nvmod_install::{FomodEvent, GroupKind, Limits, Session, StepEvent};
use nvmod_instance::NvmodInstance;
use raul_core::nexus::Secret;
use raul_modlist::archives::{Staged, staged};
use raul_modlist::fomod::{
    Answers, Choices, Event, Installer, InstallerGroup, InstallerOption, InstallerStep,
};
use raul_modlist::installed::own_choices;
use raul_modlist::matcher::NoLookup;
use raul_modlist::overrides::Overrides;
use raul_modlist::profile::IntoProfile;
use raul_modlist::stack::Stack;
use raul_modlist::{ModEntry, ModList};

use super::{NamesList, called, done, mods_of, present, refused, stack_for};
use crate::env::Env;
use crate::instance::Ran;
use crate::nvmod::carry;

/// A request that names what a [`Scope`] is made of.
pub(super) trait NamesScope: NamesList {
    /// The Profile and the downloads folder.
    fn place(&self) -> (Option<&str>, Option<&Path>);

    /// Whether the command makes a Profile for the list: None when it never does, false when it does so in an Instance
    /// without one, true when a new one was asked for.
    fn makes_a_profile(&self) -> Option<bool>;
}

/// What a command of a list works on.
pub(super) struct Scope {
    /// The folder of the Instance.
    pub root: PathBuf,
    /// The Profile.
    pub profile: String,
    /// Whether that Profile is not there yet. The run makes it.
    pub new_profile: bool,
    /// The downloads folder.
    pub downloads: PathBuf,
    /// The words that name the list in another command.
    pub called: String,
    /// The whole list.
    pub list: ModList,
    /// The list that brings each Mod, by the id of the Mod, for those that come from a list below it.
    pub from: BTreeMap<String, String>,
    /// What the list says of Mods that the lists below it do not have any more.
    pub notes: Vec<String>,
    /// The answers that the person chose for its Mods.
    pub own: Overrides,
    /// The lines of the Mod list of the Profile.
    pub rows: Vec<CategorisedRow>,
    /// The names of the Mods that the Profile has.
    pub present: Vec<String>,
    /// The archives of the list in the downloads folder.
    pub staged: Staged,
}

/// The list that brings each Mod of `stack`, by the id of the Mod, for those that come from a list below it.
fn below(stack: &Stack) -> BTreeMap<String, String> {
    let mods = stack.list.mods.iter();
    mods.filter_map(|entry| Some((entry.id.clone(), stack.from_below(&entry.id)?.to_owned())))
        .collect()
}

impl Scope {
    /// Reads all that `request` names, in the Instance in `folder`. It writes nothing.
    pub fn open(
        env: &Env,
        folder: &Path,
        request: &impl NamesScope,
        progress: &mut dyn Progress,
        cancel: &CancelToken,
    ) -> Ran<Self> {
        let stack = stack_for(env, request, folder)?;
        let from = below(&stack);
        let Stack { list, notes, .. } = stack;
        let (profile, downloads) = request.place();
        let into = match request.makes_a_profile() {
            None => IntoProfile::There(profile.map(str::to_owned)),
            Some(own) => {
                let there = NvmodInstance::open_read_only(folder)
                    .and_then(|instance| instance.profile_names())
                    .map_err(|error| refused(error.to_string()))?;
                list.into_profile(&there, profile, own)
            }
        };
        let (rows, new_profile) = match into {
            IntoProfile::There(profile) => {
                let found = done!(mods_of(folder, profile.as_deref(), progress, cancel)?);
                ((found.profile, found.mods), false)
            }
            IntoProfile::Made(name) => {
                let made = CreateRequest {
                    instance: folder.to_owned(),
                    name: Some(name),
                };
                let made = done!(profile::plan(&made, progress, cancel)?);
                ((made.profile, Vec::new()), true)
            }
        };
        let (profile, rows) = rows;
        let (downloads, _) = downloads_dir(folder, downloads);
        let staged = staged(folder, &downloads, &list, &NoLookup, false)
            .map_err(|error| refused(format!("{}: {error}", downloads.display())))?;
        Ok(Outcome::Done(Self {
            own: own_choices(folder, &profile, &list.id).map_err(refused)?,
            root: folder.to_owned(),
            present: present(&rows),
            rows,
            profile,
            new_profile,
            called: called(request),
            downloads,
            list,
            from,
            notes,
            staged,
        }))
    }

    /// The Mod `id` of the list.
    pub fn entry(&self, id: &str) -> Result<&ModEntry, JobError> {
        let mods = &self.list.mods;
        mods.iter().find(|entry| entry.id == id).ok_or_else(|| {
            refused(format!(
                "the list `{}` has no Mod `{id}`; `raul modlist show {} --json` has the id of each one",
                self.list.id, self.called
            ))
        })
    }

    /// The answers that a Mod goes in with: those of the person, or those of the list.
    pub fn choices<'a>(&'a self, entry: &'a ModEntry) -> Option<&'a Choices> {
        self.own.mods.get(&entry.id).or(entry.fomod.as_ref())
    }

    /// The archive of the Mod `id`, when it is in the downloads folder.
    pub fn archive(&self, id: &str) -> Option<PathBuf> {
        let chosen = self.staged.chosen.get(id)?;
        Some(self.downloads.join(&chosen.archive))
    }

    /// Opens `archive` to ask its installer.
    pub fn ask(&self, archive: &Path) -> Result<Asked, String> {
        let instance =
            NvmodInstance::open_read_only(&self.root).map_err(|error| error.to_string())?;
        let limits = Limits::with_overrides(&LimitOverrides::default());
        Session::open(&instance, &self.profile, archive, limits).map(Asked)
    }
}

/// What `request` names, for a job that works on the list outside of `nvmod-api`. `only` is a Mod of the list, when the
/// person named one.
pub(super) fn scope_of(
    env: &Env,
    folder: &Path,
    request: &impl NamesScope,
    only: Option<&str>,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> nvbase_jobs::Outcome<Scope, Failure> {
    let open = |progress: &mut dyn Progress, cancel: &CancelToken| {
        let scope = done!(Scope::open(env, folder, request, progress, cancel)?);
        if let Some(only) = only {
            scope.entry(only)?;
        }
        Ok(Outcome::Done(scope))
    };
    carry(progress, cancel, open, |scope| scope)
}

/// An archive that is open, so its installer can be asked as often as it takes.
pub(super) struct Asked(Session);

impl Asked {
    /// Whether the archive has an installer.
    pub fn asks(&self) -> bool {
        self.0.is_fomod()
    }
}

fn step_of(step: StepEvent) -> InstallerStep {
    let groups = step.groups.into_iter().map(|group| InstallerGroup {
        id: group.id,
        name: group.name,
        one: matches!(
            group.kind,
            GroupKind::SelectExactlyOne | GroupKind::SelectAtMostOne
        ),
        decided: group.decided.map(|decided| decided.selected),
        options: group
            .options
            .into_iter()
            .map(|option| InstallerOption {
                name: option.name,
                usable: option.usable,
                ticked: option.selected,
                description: option.description,
                image: option.image,
            })
            .collect(),
    });
    InstallerStep {
        step: step.step,
        groups: groups.collect(),
    }
}

impl Installer for Asked {
    fn next(&mut self, answers: &Answers, every_choice: bool) -> Result<Event, String> {
        match self.0.next_with(answers, &Answers::new(), every_choice)? {
            FomodEvent::Step(step) => Ok(Event::Step(step_of(step))),
            FomodEvent::Plan(_) => Ok(Event::Done),
        }
    }
}

/// `failure` as an error of a job of `nvmod-api`.
pub(super) fn job_error(failure: Failure) -> JobError {
    let kind = match failure.kind {
        FailureKind::Refused | FailureKind::Invalid => ErrorKind::Refused,
        FailureKind::Corrupt => ErrorKind::Corrupt,
        FailureKind::Failed => ErrorKind::Failed,
        FailureKind::Internal => ErrorKind::Internal,
    };
    JobError::new(kind, "modlist", failure.summary)
}

/// The API key of Nexus Mods, or None when the person saved none.
pub(super) fn nexus_key(env: &Env) -> Result<Option<Secret>, JobError> {
    let Some(keys) = env.nexus_keys.as_deref() else {
        return Ok(None);
    };
    let found = keys.find().map_err(job_error)?;
    Ok(found.map(|(key, _)| key))
}
