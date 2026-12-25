// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-api
//! The Mods of a profile: list them, enable or disable some, move one.

use crate::{CancelToken, ErrorKind, Event, JobError, Outcome, Progress};
pub use nvmod_install::lifecycle::Report as EditReport;
pub use nvmod_install::lifecycle::{CategorisedRow, CategoryRef, UnlistedRow};
use nvmod_install::mods::{self as inner, ModsError};
pub use nvmod_install::mods::{ModRow, Report};
use nvmod_mo2::categories::Category;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

const LIST: &str = "mods.list";
const CHANGE: &str = "mods.change";
const REMOVE: &str = "mods.remove";
const UNLISTED: &str = "mods.unlisted";
const SEPARATOR: &str = "mods.separator";
const ADOPT: &str = "mods.adopt";
const EDIT: &str = "mods.edit";
const CATEGORIES: &str = "mods.categories";

/// What [`list`] needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListRequest {
    /// The Instance folder.
    pub instance: PathBuf,
    /// The profile, `None` for the only one there is.
    pub profile: Option<String>,
    /// Only the Mods that have this category id.
    #[serde(default)]
    pub category: Option<u32>,
}

/// The result of [`list`].
#[derive(Debug, Clone, Serialize)]
pub struct ListOutput {
    /// The profile that was listed.
    pub profile: String,
    /// Its Mods in priority order (1 is the highest and wins a file conflict), with their categories.
    pub mods: Vec<CategorisedRow>,
}

/// The Mods of a profile in priority order, with their categories. Reads only.
///
/// # Errors
/// [`ErrorKind::Refused`] when the folder is not an Instance or the profile cannot be chosen.
pub fn list(
    request: &ListRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<ListOutput>, JobError> {
    let _scope = cancel.scope();
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    progress.report(&Event::step("read-modlist", "mods.list.reading"));
    let instance = crate::open(&request.instance, false, LIST)?;
    let profile = crate::profile(&instance, request.profile.as_deref(), LIST)?;
    let mods = nvmod_install::lifecycle::list_categorised(&instance, &profile, request.category);
    Ok(Outcome::Done(ListOutput { profile, mods }))
}

/// A place in the priority list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", tag = "at", content = "of")]
pub enum Place {
    /// The highest priority.
    Top,
    /// The lowest priority.
    Bottom,
    /// Just above (higher priority than) another entry.
    Before(String),
    /// Just below (lower priority than) another entry.
    After(String),
    /// This 1-based position, counted before the move.
    Position(usize),
}

/// What to change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", tag = "action")]
pub enum Change {
    /// Enable these Mods.
    Enable {
        /// The Mods, by folder name.
        mods: Vec<String>,
    },
    /// Disable these Mods.
    Disable {
        /// The Mods, by folder name.
        mods: Vec<String>,
    },
    /// Move one entry.
    Move {
        /// The entry to move.
        name: String,
        /// Where it goes.
        to: Place,
    },
}

impl Place {
    fn inner(&self) -> inner::Place {
        match self {
            Self::Top => inner::Place::Top,
            Self::Bottom => inner::Place::Bottom,
            Self::Before(other) => inner::Place::Before(other.clone()),
            Self::After(other) => inner::Place::After(other.clone()),
            Self::Position(at) => inner::Place::Position(*at),
        }
    }
}

impl Change {
    fn inner(&self) -> inner::Change {
        match self {
            Self::Enable { mods } => inner::Change::Enable(mods.clone()),
            Self::Disable { mods } => inner::Change::Disable(mods.clone()),
            Self::Move { name, to } => inner::Change::Move {
                name: name.clone(),
                to: to.inner(),
            },
        }
    }
}

/// What [`change`] needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangeRequest {
    /// The Instance folder.
    pub instance: PathBuf,
    /// The profile, `None` for the only one there is.
    pub profile: Option<String>,
    /// The change.
    pub change: Change,
    /// Plan only: nothing is written.
    pub dry_run: bool,
}

/// Enable, disable or move Mods of a profile. Only `modlist.txt` changes; the profile is staged again when it was
/// staged, and `raul instance undo` undoes the change. The token is checked before the change starts; once the
/// journaled write has begun it runs to its end, so the profile is never left half changed.
///
/// # Errors
/// [`ErrorKind::Refused`] before anything was written (no Instance, no profile, an unknown Mod, the game is
/// running); [`ErrorKind::Failed`] when a step failed and the Instance was put back.
pub fn change(
    request: &ChangeRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<Report>, JobError> {
    let _scope = cancel.scope();
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    let instance = crate::open(&request.instance, !request.dry_run, CHANGE)?;
    let profile = crate::profile(&instance, request.profile.as_deref(), CHANGE)?;
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    progress.report(&Event::step("write-modlist", "mods.change.writing"));
    inner::apply(
        &instance,
        &profile,
        &request.change.inner(),
        request.dry_run,
    )
    .map(Outcome::Done)
    .map_err(|e| match e {
        ModsError::Refused(why) => JobError::new(ErrorKind::Refused, CHANGE, why),
        ModsError::Failed(why) => JobError::new(ErrorKind::Failed, CHANGE, why),
    })
}

/// What [`remove`] needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemoveRequest {
    /// The Instance folder.
    pub instance: PathBuf,
    /// The profile, `None` for the only one there is.
    #[serde(default)]
    pub profile: Option<String>,
    /// The Mod, by folder name.
    pub name: String,
    /// Remove although active plugins of other Mods need its plugins.
    #[serde(default)]
    pub force: bool,
    /// Plan only: nothing is written.
    #[serde(default)]
    pub dry_run: bool,
}

/// The active plugins of other Mods that need a plugin the Mod `target` provides. Empty when the plugins cannot be
/// read.
#[must_use]
pub fn plugin_dependants(
    instance: &nvmod_instance::NvmodInstance,
    profile: &str,
    target: &str,
) -> Vec<String> {
    let Ok(list) = nvmod_plugins::list(instance, profile) else {
        return Vec::new();
    };
    let theirs: Vec<&str> = list
        .plugins
        .iter()
        .filter(|p| {
            p.provider
                .as_deref()
                .is_some_and(|m| m.eq_ignore_ascii_case(target))
        })
        .map(|p| p.name.as_str())
        .collect();
    list.plugins
        .iter()
        .filter(|p| p.active && !theirs.contains(&p.name.as_str()))
        .filter(|p| {
            p.masters
                .iter()
                .any(|m| theirs.iter().any(|t| t.eq_ignore_ascii_case(&m.name)))
        })
        .map(|p| p.name.clone())
        .collect()
}

/// Remove a Mod as `raul mods remove` does: the folder goes to `.nvmod/trash`, its line leaves `modlist.txt`, its
/// plugins leave `plugins.txt` and `loadorder.txt`, the profile is staged again when it was staged, and
/// `raul instance undo` undoes it. The token is checked before the change starts; once the journaled change has begun
/// it runs to its end, so the Instance is never left half changed.
///
/// # Errors
/// [`ErrorKind::Refused`] before anything was written (no Instance or profile, an unknown Mod, active plugins of
/// other Mods need its plugins and `force` is not set, the game or Mod Organizer 2 is running); [`ErrorKind::Failed`]
/// when a step failed and the Instance was put back.
pub fn remove(
    request: &RemoveRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<nvmod_install::lifecycle::Report>, JobError> {
    use nvmod_install::lifecycle::{self, Action};
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    let instance = crate::open(&request.instance, !request.dry_run, REMOVE)?;
    let profile = crate::profile(&instance, request.profile.as_deref(), REMOVE)?;
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    if !request.dry_run
        && let Some(busy) = nvmod_backup::in_use(&instance.root)
    {
        return Err(JobError::new(ErrorKind::Refused, REMOVE, busy.to_string()));
    }
    let action = Action::Remove {
        force: request.force,
        dependants: plugin_dependants(&instance, &profile, &request.name),
    };
    progress.report(&Event::step("remove-mod", "mods.remove.removing"));
    lifecycle::apply(&instance, &profile, &request.name, &action, request.dry_run)
        .map(Outcome::Done)
        .map_err(|e| match e {
            ModsError::Refused(why) => JobError::new(ErrorKind::Refused, REMOVE, why),
            ModsError::Failed(why) => JobError::new(ErrorKind::Failed, REMOVE, why),
        })
}

/// What [`unlisted`] needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnlistedRequest {
    /// The Instance folder.
    pub instance: PathBuf,
    /// The profile, `None` for the only one there is.
    #[serde(default)]
    pub profile: Option<String>,
}

/// The result of [`unlisted`].
#[derive(Debug, Clone, Serialize)]
pub struct UnlistedOutput {
    /// The profile that was checked.
    pub profile: String,
    /// The installed Mods its `modlist.txt` does not list, by name.
    pub mods: Vec<UnlistedRow>,
}

/// The Mods installed in the Instance that a profile's `modlist.txt` does not list (what a new profile has none of
/// yet). Separators and MO2's backup folders are left out. Reads only.
///
/// # Errors
/// [`ErrorKind::Refused`] when the folder is not an Instance, the profile cannot be chosen, or a list or the `mods`
/// folder cannot be read.
pub fn unlisted(
    request: &UnlistedRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<UnlistedOutput>, JobError> {
    let _scope = cancel.scope();
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    progress.report(&Event::step("read-mods", "mods.unlisted.reading"));
    let instance = crate::open(&request.instance, false, UNLISTED)?;
    let profile = crate::profile(&instance, request.profile.as_deref(), UNLISTED)?;
    let mods = nvmod_install::lifecycle::unlisted(&instance, &profile)
        .map_err(|e| lifecycle_error(UNLISTED, e))?;
    Ok(Outcome::Done(UnlistedOutput { profile, mods }))
}

/// What to do to a separator (a group of the Mods page).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", tag = "op")]
pub enum SeparatorOp {
    /// Make a separator. It closes a group: the entries above it, back to the previous separator, join it, so an
    /// empty group is a separator placed straight after another one (or first in the list).
    Add {
        /// The label.
        label: String,
        /// Where its line goes.
        to: Place,
    },
    /// Rename it.
    Rename {
        /// The label now.
        label: String,
        /// The new label.
        to: String,
    },
    /// Remove it. Its Mods stay where they are and join the group below.
    Remove {
        /// The label.
        label: String,
    },
    /// Move it with all the entries of its group.
    Move {
        /// The label.
        label: String,
        /// `top`, `bottom`, `before` or `after` another separator's label.
        to: Place,
    },
}

/// What [`separator`] needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeparatorRequest {
    /// The Instance folder.
    pub instance: PathBuf,
    /// The profile, `None` for the only one there is.
    #[serde(default)]
    pub profile: Option<String>,
    /// What to do.
    pub op: SeparatorOp,
    /// Also change the other profiles that list the separator (rename, remove, move).
    #[serde(default)]
    pub all_profiles: bool,
    /// Plan only: nothing is written.
    #[serde(default)]
    pub dry_run: bool,
}

fn guard(
    instance: &nvmod_instance::NvmodInstance,
    dry_run: bool,
    job: &'static str,
) -> Result<(), JobError> {
    if !dry_run && let Some(busy) = nvmod_backup::in_use(&instance.root) {
        return Err(JobError::new(ErrorKind::Refused, job, busy.to_string()));
    }
    Ok(())
}

fn lifecycle_error(job: &'static str, e: ModsError) -> JobError {
    match e {
        ModsError::Refused(why) => JobError::new(ErrorKind::Refused, job, why),
        ModsError::Failed(why) => JobError::new(ErrorKind::Failed, job, why),
    }
}

/// Add, rename, remove or move a separator as `raul mods separator` does. One journal entry per change, so one
/// `raul instance undo` takes it back; a move to where the group already is changes nothing and writes no journal.
/// The token is checked before the change starts; once the journaled change has begun it runs to its end.
///
/// # Errors
/// [`ErrorKind::Refused`] before anything was written (no Instance or profile, an unknown or ambiguous label, a
/// label that exists, the game or Mod Organizer 2 is running); [`ErrorKind::Failed`] when a step failed and the
/// Instance was put back.
pub fn separator(
    request: &SeparatorRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<nvmod_install::lifecycle::Report>, JobError> {
    use nvmod_install::lifecycle::{self, Action};
    let _scope = cancel.scope();
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    let instance = crate::open(&request.instance, !request.dry_run, SEPARATOR)?;
    let profile = crate::profile(&instance, request.profile.as_deref(), SEPARATOR)?;
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    guard(&instance, request.dry_run, SEPARATOR)?;
    let all_profiles = request.all_profiles;
    let (label, action) = match &request.op {
        SeparatorOp::Add { label, to } => (label, Action::SeparatorAdd { place: to.inner() }),
        SeparatorOp::Rename { label, to } => (
            label,
            Action::SeparatorRename {
                to: to.clone(),
                all_profiles,
            },
        ),
        SeparatorOp::Remove { label } => (label, Action::SeparatorRemove { all_profiles }),
        SeparatorOp::Move { label, to } => (
            label,
            Action::SeparatorMove {
                place: to.inner(),
                all_profiles,
            },
        ),
    };
    progress.report(&Event::step("write-modlist", "mods.separator.writing"));
    lifecycle::apply(&instance, &profile, label, &action, request.dry_run)
        .map(Outcome::Done)
        .map_err(|e| lifecycle_error(SEPARATOR, e))
}

/// What [`adopt`] needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdoptRequest {
    /// The Instance folder.
    pub instance: PathBuf,
    /// The profile, `None` for the only one there is.
    #[serde(default)]
    pub profile: Option<String>,
    /// The Mod folder under `mods/`.
    pub name: String,
    /// List it enabled. Off by default.
    #[serde(default)]
    pub enabled: bool,
    /// Where its line goes. `None` is the bottom of the list (the lowest priority, after every group).
    #[serde(default)]
    pub to: Option<Place>,
    /// Plan only: nothing is written.
    #[serde(default)]
    pub dry_run: bool,
}

/// List an installed Mod that a profile lacks, as `raul mods adopt` does: one line in `modlist.txt`, disabled
/// unless `enabled`, at `to` (the bottom by default). Nothing else changes (no plugin list, no file of the Mod); one
/// `raul instance undo` takes it back.
///
/// # Errors
/// [`ErrorKind::Refused`] before anything was written (no Instance or profile, no such folder, a separator or backup
/// folder, a Mod the profile lists already, a bad place, the game or Mod Organizer 2 is running);
/// [`ErrorKind::Failed`] when a step failed and the Instance was put back.
pub fn adopt(
    request: &AdoptRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<nvmod_install::lifecycle::Report>, JobError> {
    use nvmod_install::lifecycle::{self, Action};
    let _scope = cancel.scope();
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    let instance = crate::open(&request.instance, !request.dry_run, ADOPT)?;
    let profile = crate::profile(&instance, request.profile.as_deref(), ADOPT)?;
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    guard(&instance, request.dry_run, ADOPT)?;
    let action = Action::Adopt {
        enabled: request.enabled,
        place: request
            .to
            .as_ref()
            .map_or(inner::Place::Bottom, Place::inner),
    };
    progress.report(&Event::step("write-modlist", "mods.adopt.writing"));
    lifecycle::apply(&instance, &profile, &request.name, &action, request.dry_run)
        .map(Outcome::Done)
        .map_err(|e| lifecycle_error(ADOPT, e))
}

/// What to do to one Mod, other than to its state and its place.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", tag = "edit")]
pub enum Edit {
    /// Give the folder of the Mod and its line in `modlist.txt` a new name.
    Rename {
        /// The new name.
        to: String,
    },
    /// Make an empty Mod; the name of the request is its name.
    Create {
        /// Where its line goes. `None` is the top of the list.
        #[serde(default)]
        to: Option<Place>,
    },
    /// Copy the folder of the Mod.
    Clone {
        /// The name of the copy. `None` is `<mod> backup`, or the first free `<mod> backup<n>`.
        #[serde(default)]
        name: Option<String>,
        /// Make hard links where the disk allows it, and copies elsewhere.
        #[serde(default)]
        hardlink: bool,
    },
    /// Hide a file of the Mod: it gets the suffix `.mohidden` and leaves the Staging tree.
    Hide {
        /// The path inside the folder of the Mod.
        path: String,
    },
    /// Take the suffix `.mohidden` off a file of the Mod again.
    Unhide {
        /// The path inside the folder of the Mod, with or without the suffix.
        path: String,
    },
    /// Set the note of the Mod. An empty text clears it.
    Note {
        /// The text.
        text: String,
    },
    /// Set the categories of the Mod.
    Categories {
        /// Their numbers in the `categories.dat` of the Instance, the main one first ([`find_categories`] knows them by
        /// name). None clears them.
        ids: Vec<u32>,
    },
}

/// What [`edit`] needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditRequest {
    /// The Instance folder.
    pub instance: PathBuf,
    /// The profile, `None` for the only one there is.
    #[serde(default)]
    pub profile: Option<String>,
    /// The Mod, by folder name.
    pub name: String,
    /// What to do to it.
    pub edit: Edit,
    /// Plan only: nothing is written.
    #[serde(default)]
    pub dry_run: bool,
}

/// The categories that the Instance knows, from its `categories.dat`; none without the file.
fn known_categories(
    instance: &nvmod_instance::NvmodInstance,
    job: &'static str,
) -> Result<Vec<Category>, JobError> {
    nvmod_mo2::categories_in(&instance.root).map_err(|e| {
        JobError::new(
            ErrorKind::Refused,
            job,
            format!("the file `categories.dat` of the Instance cannot be read: {e}"),
        )
    })
}

/// What [`find_categories`] needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CategoriesRequest {
    /// The Instance folder.
    pub instance: PathBuf,
    /// Each category by its number or its name. Upper and lower case are the same.
    pub wanted: Vec<String>,
}

/// How many categories a refusal names.
const NAMED: usize = 20;

/// The category of `known` that `wanted` means, by its number or its name.
fn category(known: &[Category], wanted: &str) -> Result<CategoryRef, String> {
    let wanted = wanted.trim();
    let id = wanted.parse::<u32>().ok();
    let by_id = known.iter().find(|c| Some(c.id) == id);
    let name = wanted.to_lowercase();
    let named = || {
        known
            .iter()
            .filter(|c| c.name.trim().to_lowercase() == name)
    };
    let found: Vec<&Category> = by_id.map_or_else(|| named().collect(), |found| vec![found]);
    match found.as_slice() {
        [one] => Ok(CategoryRef {
            id: one.id,
            name: Some(one.name.clone()),
        }),
        [] if known.is_empty() => Err(format!(
            "the Instance knows no category `{wanted}`: it has no `categories.dat` with their names. Copy that file into the \
             folder of the Instance from the folder of Mod Organizer 2"
        )),
        [] => {
            let mut all: Vec<String> = known
                .iter()
                .take(NAMED)
                .map(|c| format!("{} ({})", c.name, c.id))
                .collect();
            if known.len() > NAMED {
                all.push(format!("and {} more", known.len() - NAMED));
            }
            Err(format!(
                "the Instance knows no category `{wanted}`; its `categories.dat` has {}",
                all.join(", ")
            ))
        }
        several => Err(format!(
            "`{wanted}` is the name of several categories; give its number: {}",
            several
                .iter()
                .map(|c| c.id.to_string())
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

/// The categories of the Instance that a person names, in that order and each once: their numbers are what
/// [`Edit::Categories`] takes. Reads only.
///
/// # Errors
/// [`ErrorKind::Refused`] when the folder is not an Instance, its `categories.dat` cannot be read, or a category is not
/// in it.
pub fn find_categories(
    request: &CategoriesRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<Vec<CategoryRef>>, JobError> {
    let _scope = cancel.scope();
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    progress.report(&Event::step("read-categories", "mods.categories.reading"));
    let instance = crate::open(&request.instance, false, CATEGORIES)?;
    let known = known_categories(&instance, CATEGORIES)?;
    let mut found: Vec<CategoryRef> = Vec::new();
    for wanted in &request.wanted {
        let one = category(&known, wanted)
            .map_err(|why| JobError::new(ErrorKind::Refused, CATEGORIES, why))?;
        if found.iter().all(|before| before.id != one.id) {
            found.push(one);
        }
    }
    Ok(Outcome::Done(found))
}

/// Rename, create, copy or annotate a Mod, set its categories, or hide one of its files, as `raul mods rename|create|
/// clone|hide|unhide|note|category set` do. One journal entry per change, so one `raul instance undo` takes it back.
/// The token is checked before the change starts; once the journaled change has begun it runs to its end.
///
/// # Errors
/// [`ErrorKind::Refused`] before anything was written (no Instance or profile, an unknown Mod, a name that is exists
/// or not usable, a file that is not there, the game or Mod Organizer 2 is running); [`ErrorKind::Failed`] when a
/// step failed and the Instance was put back.
pub fn edit(
    request: &EditRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<EditReport>, JobError> {
    use nvmod_install::lifecycle::{self, Action};
    let _scope = cancel.scope();
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    let instance = crate::open(&request.instance, !request.dry_run, EDIT)?;
    let profile = crate::profile(&instance, request.profile.as_deref(), EDIT)?;
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    guard(&instance, request.dry_run, EDIT)?;
    let action = match &request.edit {
        Edit::Rename { to } => Action::Rename { to: to.clone() },
        Edit::Create { to } => Action::Create {
            place: to.as_ref().map(Place::inner),
        },
        Edit::Clone { name, hardlink } => Action::Clone {
            name: name.clone(),
            hardlink: *hardlink,
        },
        Edit::Hide { path } => Action::Hide { path: path.clone() },
        Edit::Unhide { path } => Action::Unhide { path: path.clone() },
        Edit::Note { text } => Action::Note { text: text.clone() },
        Edit::Categories { ids } => Action::Categories {
            ids: ids.clone(),
            known: known_categories(&instance, EDIT)?
                .iter()
                .map(|category| category.id)
                .collect(),
        },
    };
    progress.report(&Event::step("edit-mod", "mods.edit.writing"));
    lifecycle::apply(&instance, &profile, &request.name, &action, request.dry_run)
        .map(Outcome::Done)
        .map_err(|e| lifecycle_error(EDIT, e))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::NoProgress;
    use nvdata_testkit::TempDir;
    use nvmod_testkit::{BaseBuilder, snapshot};

    #[test]
    fn a_category_is_found_by_its_number_or_its_name_once() {
        let temp = TempDir::new("mods-categories");
        let root = instance(&temp);
        let find = |wanted: &[&str]| {
            let request = CategoriesRequest {
                instance: root.clone(),
                wanted: wanted.iter().map(|w| (*w).to_owned()).collect(),
            };
            match find_categories(&request, &mut NoProgress, &CancelToken::new()) {
                Ok(Outcome::Done(found)) => Ok(found.iter().map(|c| c.id).collect::<Vec<_>>()),
                Ok(Outcome::Cancelled) => panic!("cancelled"),
                Err(e) => Err(e.summary),
            }
        };
        assert_eq!(find(&[]), Ok(Vec::new()));
        assert!(find(&["1"]).unwrap_err().contains("no `categories.dat`"));
        let file = b"1|Roads||0\r\n2|Rocks||0\r\n3|Rocks||1\r\n7|2||0\r\n";
        std::fs::write(root.join("categories.dat"), file).unwrap();
        assert_eq!(find(&["2", " roads ", "1"]), Ok(vec![2, 1]));
        let several = find(&["rocks"]).unwrap_err();
        assert!(several.ends_with("give its number: 2, 3"), "{several}");
        let none = find(&["1", "Trees"]).unwrap_err();
        assert!(none.contains("no category `Trees`"), "{none}");
        assert!(none.contains("Roads (1), Rocks (2)"), "{none}");
        std::fs::remove_file(root.join("categories.dat")).unwrap();
        std::fs::create_dir(root.join("categories.dat")).unwrap();
        let unreadable = find(&["1"]).unwrap_err();
        assert!(
            unreadable.starts_with("the file `categories.dat` of the Instance cannot be read: ")
        );
    }

    #[test]
    fn a_refusal_counts_the_categories_that_it_leaves_out_only_when_there_are_some() {
        let said = |count: u32| {
            let known: Vec<Category> = (1..=count)
                .map(|id| Category {
                    id,
                    name: format!("Kind{id}"),
                    nexus_ids: String::new(),
                    parent: 0,
                })
                .collect();
            category(&known, "Trees").unwrap_err()
        };
        assert!(said(20).ends_with("Kind20 (20)"), "{}", said(20));
        assert!(
            said(21).ends_with("Kind20 (20), and 1 more"),
            "{}",
            said(21)
        );
    }

    fn instance(temp: &TempDir) -> PathBuf {
        let base = temp.path().join("base");
        BaseBuilder::steam().write(&base);
        let root = temp.path().join("fnv");
        let made = nvmod_instance::NvmodInstance::create(&root, &base).unwrap();
        made.create_profile("Default").unwrap();
        root
    }

    fn run(
        root: &std::path::Path,
        name: &str,
        edit: Edit,
        dry_run: bool,
    ) -> Result<EditReport, JobError> {
        let request = EditRequest {
            instance: root.to_owned(),
            profile: None,
            name: name.to_owned(),
            edit,
            dry_run,
        };
        match edit_job(&request)? {
            Outcome::Done(report) => Ok(report),
            Outcome::Cancelled => panic!("cancelled"),
        }
    }

    fn edit_job(request: &EditRequest) -> Result<Outcome<EditReport>, JobError> {
        edit(request, &mut NoProgress, &CancelToken::new())
    }

    #[test]
    fn an_edit_makes_renames_annotates_and_copies_a_mod_and_each_is_journaled() {
        let temp = TempDir::new("mods-edit");
        let root = instance(&temp);
        let made = run(&root, "Made", Edit::Create { to: None }, false).unwrap();
        assert_eq!((made.action, made.status), ("create", "changed"));
        assert!(made.journal.is_some());
        assert!(root.join("mods/Made").is_dir());
        let renamed = run(
            &root,
            "Made",
            Edit::Rename {
                to: "Named".to_owned(),
            },
            false,
        )
        .unwrap();
        assert_eq!(renamed.new_name.as_deref(), Some("Named"));
        assert!(root.join("mods/Named").is_dir() && !root.join("mods/Made").exists());
        let noted = run(
            &root,
            "Named",
            Edit::Note {
                text: "a made-up note".to_owned(),
            },
            false,
        )
        .unwrap();
        assert_eq!(noted.action, "note");
        let copied = run(
            &root,
            "Named",
            Edit::Clone {
                name: Some("Second".to_owned()),
                hardlink: false,
            },
            false,
        )
        .unwrap();
        assert_eq!(copied.action, "clone");
        assert!(root.join("mods/Second").is_dir());
    }

    #[test]
    fn a_file_is_hidden_and_shown_again() {
        let temp = TempDir::new("mods-edit-hide");
        let root = instance(&temp);
        run(&root, "Made", Edit::Create { to: None }, false).unwrap();
        std::fs::write(root.join("mods/Made/a.txt"), b"made up").unwrap();
        let hide = |path: &str| Edit::Hide {
            path: path.to_owned(),
        };
        run(&root, "Made", hide("a.txt"), false).unwrap();
        assert!(root.join("mods/Made/a.txt.mohidden").is_file());
        assert!(!root.join("mods/Made/a.txt").exists());
        run(
            &root,
            "Made",
            Edit::Unhide {
                path: "a.txt".to_owned(),
            },
            false,
        )
        .unwrap();
        assert!(root.join("mods/Made/a.txt").is_file());
        let refused = run(&root, "Made", hide("nothing.txt"), false).unwrap_err();
        assert_eq!(refused.kind, ErrorKind::Refused);
    }

    #[test]
    fn a_dry_run_a_refusal_and_a_cancel_write_nothing() {
        let temp = TempDir::new("mods-edit-dry");
        let root = instance(&temp);
        run(&root, "Made", Edit::Create { to: None }, false).unwrap();
        let before = snapshot(temp.path());
        let planned = run(
            &root,
            "Other",
            Edit::Create {
                to: Some(Place::Bottom),
            },
            true,
        )
        .unwrap();
        assert_eq!(planned.status, "dry-run");
        assert!(planned.journal.is_none());
        let exists = run(&root, "Made", Edit::Create { to: None }, false).unwrap_err();
        assert_eq!(exists.kind, ErrorKind::Refused);
        let unknown = run(&root, "Nope", Edit::Rename { to: "X".to_owned() }, false).unwrap_err();
        assert_eq!(unknown.kind, ErrorKind::Refused);
        let token = CancelToken::new();
        token.cancel();
        let request = EditRequest {
            instance: root.clone(),
            profile: None,
            name: "Later".to_owned(),
            edit: Edit::Create { to: None },
            dry_run: false,
        };
        assert!(matches!(
            edit(&request, &mut NoProgress, &token),
            Ok(Outcome::Cancelled)
        ));
        assert_eq!(snapshot(temp.path()), before);
    }

    #[test]
    fn an_edit_round_trips_through_json_by_its_name() {
        let request: EditRequest = serde_json::from_str(
            r#"{"instance": "/games/fnv", "name": "A", "edit": {"edit": "clone"}}"#,
        )
        .expect("parses");
        assert_eq!(
            request.edit,
            Edit::Clone {
                name: None,
                hardlink: false
            }
        );
        let text = serde_json::to_string(&request).expect("writes");
        assert_eq!(
            serde_json::from_str::<EditRequest>(&text).expect("parses"),
            request
        );
    }
}
