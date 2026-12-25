// SPDX-License-Identifier: GPL-3.0-only

//! What the jobs of `raul mods` are asked and what they answer.

use nvmod_api::mods::Place;
use nvmod_api::{ErrorKind, JobError};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::instance::names_instance;

/// The one place that the five ways to name one give. More than one is refused.
pub(super) fn place(
    top: bool,
    bottom: bool,
    before: Option<&str>,
    after: Option<&str>,
    position: Option<u64>,
) -> Result<Option<Place>, JobError> {
    let mut places = Vec::new();
    if top {
        places.push(Place::Top);
    }
    if bottom {
        places.push(Place::Bottom);
    }
    if let Some(name) = before {
        places.push(Place::Before(name.to_owned()));
    }
    if let Some(name) = after {
        places.push(Place::After(name.to_owned()));
    }
    if let Some(at) = position {
        places.push(Place::Position(usize::try_from(at).unwrap_or(usize::MAX)));
    }
    if places.len() > 1 {
        return Err(JobError::new(
            ErrorKind::Refused,
            "mods.place",
            "give one place only: top, bottom, before, after or position",
        ));
    }
    Ok(places.pop())
}

/// The place of a request that cannot do without one.
pub(super) fn needed(place: Option<Place>) -> Result<Place, JobError> {
    place.ok_or_else(|| {
        JobError::new(
            ErrorKind::Refused,
            "mods.place",
            "say where it goes: top, bottom, before, after or position",
        )
    })
}

/// A request that names an entry of the Mod list and may say where it goes.
macro_rules! placed {
    ($(#[$meta:meta])* pub struct $name:ident { $($(#[$field_meta:meta])* pub $field:ident: $kind:ty,)* }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
        #[serde(deny_unknown_fields)]
        pub struct $name {
            /// The name of the Instance. Without it, the current Instance.
            #[serde(default)]
            pub instance: Option<String>,
            /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
            #[serde(default)]
            pub profile: Option<String>,
            $($(#[$field_meta])* pub $field: $kind,)*
            /// Put it at the top of the list: the highest priority.
            #[serde(default)]
            pub top: bool,
            /// Put it at the bottom of the list: the lowest priority.
            #[serde(default)]
            pub bottom: bool,
            /// Put it just above this entry of the list.
            #[serde(default)]
            pub before: Option<String>,
            /// Put it just below this entry of the list.
            #[serde(default)]
            pub after: Option<String>,
            /// Put it at this position of the list, counted from 1 at the top.
            #[serde(default)]
            pub position: Option<u64>,
        }

        impl $name {
            pub(super) fn place(&self) -> Result<Option<Place>, JobError> {
                place(
                    self.top,
                    self.bottom,
                    self.before.as_deref(),
                    self.after.as_deref(),
                    self.position,
                )
            }
        }
    };
}

/// What `mods list` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct ModsListRequest {
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    pub profile: Option<String>,
    /// Only the Mods that have this category, by its number.
    pub category: Option<u32>,
}

/// What a job on a Profile that needs nothing else is asked: `mods unlisted`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct OfProfileRequest {
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    pub profile: Option<String>,
}

/// What `mods enable` and `mods disable` are asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ModsNamedRequest {
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    #[serde(default)]
    pub profile: Option<String>,
    /// The Mods, by the names of their folders.
    pub mods: Vec<String>,
}

placed! {
    /// What `mods reorder` is asked.
    pub struct ReorderRequest {
        /// The Mod or the separator to move.
        pub name: String,
    }
}

placed! {
    /// What `mods create` is asked.
    pub struct ModCreateRequest {
        /// The name of the new Mod.
        pub name: String,
    }
}

placed! {
    /// What `mods adopt` is asked.
    pub struct AdoptRequest {
        /// The folder under `mods/` to list.
        pub name: String,
        /// List it enabled. Without this it is listed disabled.
        #[serde(default)]
        pub enabled: bool,
    }
}

placed! {
    /// What `mods separator add` is asked.
    pub struct SeparatorAddRequest {
        /// The label of the new separator.
        pub label: String,
    }
}

placed! {
    /// What `mods separator move` is asked.
    pub struct SeparatorMoveRequest {
        /// The label of the separator.
        pub label: String,
        /// Move the group in the other Profiles that have the separator too.
        #[serde(default)]
        pub all_profiles: bool,
    }
}

/// What `mods remove` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ModRemoveRequest {
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    #[serde(default)]
    pub profile: Option<String>,
    /// The Mod, by the name of its folder.
    pub name: String,
    /// Remove it although active plugins of other Mods need its plugins.
    #[serde(default)]
    pub force: bool,
}

/// What `mods rename` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RenameRequest {
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    #[serde(default)]
    pub profile: Option<String>,
    /// The name it has now.
    pub name: String,
    /// The new name.
    pub to: String,
}

/// What `mods separator rename` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SeparatorRenameRequest {
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    #[serde(default)]
    pub profile: Option<String>,
    /// The label it has now.
    pub label: String,
    /// The new label.
    pub to: String,
    /// Rename it in the other Profiles that have it too.
    #[serde(default)]
    pub all_profiles: bool,
}

/// What `mods clone` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ModCloneRequest {
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    #[serde(default)]
    pub profile: Option<String>,
    /// The Mod to copy.
    pub name: String,
    /// The name of the copy. Without it, `<name> backup`, or the first free `<name> backup<n>`.
    #[serde(default)]
    pub to: Option<String>,
    /// Make hard links where the disk allows it, and copies elsewhere.
    #[serde(default)]
    pub hardlink: bool,
}

/// What `mods hide` and `mods unhide` are asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ModFileRequest {
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    #[serde(default)]
    pub profile: Option<String>,
    /// The Mod, by the name of its folder.
    pub name: String,
    /// The file, as its place inside the folder of the Mod: `textures/a.txt`.
    pub file: String,
}

/// What `mods note` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ModNoteRequest {
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    #[serde(default)]
    pub profile: Option<String>,
    /// The Mod, by the name of its folder.
    pub name: String,
    /// The note. Without it, the note is cleared.
    #[serde(default)]
    pub text: Option<String>,
}

/// What `mods category set` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CategorySetRequest {
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    #[serde(default)]
    pub profile: Option<String>,
    /// The Mod, by the name of its folder.
    pub name: String,
    /// The categories, each by its name or its number, the main one first. Without any, the Mod gets none.
    #[serde(default)]
    pub categories: Vec<String>,
}

/// What `mods separator remove` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SeparatorRemoveRequest {
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    #[serde(default)]
    pub profile: Option<String>,
    /// The label of the separator.
    pub label: String,
    /// Remove it from the other Profiles that have it too.
    #[serde(default)]
    pub all_profiles: bool,
}

/// What `mods conflicts` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct ConflictsRequest {
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    pub profile: Option<String>,
    /// Only what involves this enabled Mod.
    pub only: Option<String>,
    /// Also show the archives that the game loads, and the files in them that another source has too.
    pub archives: bool,
}

/// What `mods tree` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct TreeRequest {
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    pub profile: Option<String>,
    /// Only the files under this folder of the tree: `textures/armor`.
    pub under: Option<String>,
    /// Show what changes without this enabled Mod. Give it once for each Mod.
    pub without: Vec<String>,
}

names_instance!(
    ModsListRequest,
    OfProfileRequest,
    ModsNamedRequest,
    ReorderRequest,
    CategorySetRequest,
    ModCreateRequest,
    AdoptRequest,
    SeparatorAddRequest,
    SeparatorMoveRequest,
    ModRemoveRequest,
    RenameRequest,
    SeparatorRenameRequest,
    ModCloneRequest,
    ModFileRequest,
    ModNoteRequest,
    SeparatorRemoveRequest,
    ConflictsRequest,
    TreeRequest,
);

/// A category of a Mod.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct CategoryLine {
    /// Its number.
    pub id: u32,
    /// Its name, when the Instance knows the number.
    pub name: Option<String>,
}

/// One entry of the Mod list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ModLine {
    /// Its position, 1 at the top. The Mod at the top has the highest priority and wins a file that several have.
    pub position: u64,
    /// The name of its folder.
    pub name: String,
    /// `enabled`, `disabled`, or another word for an entry that is not a Mod of this Instance.
    pub state: String,
    /// `mod`, `separator`, or another word for an entry of another kind.
    pub kind: String,
    /// Whether its folder is there.
    pub installed: bool,
    /// The separator whose group it is in.
    pub group: Option<String>,
    /// Its categories, the main one first.
    pub categories: Vec<CategoryLine>,
    /// Its version, when its archive or a page said one.
    pub version: Option<String>,
    /// Its note.
    pub note: Option<String>,
    /// Whether Raul generated the Mod, as it does for the far view.
    pub generated: bool,
}

/// The Mod list of a Profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ModsListed {
    /// The Profile.
    pub profile: String,
    /// The entries, the highest priority first.
    pub mods: Vec<ModLine>,
}

/// An installed Mod that a Profile does not list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct UnlistedLine {
    /// The name of its folder.
    pub name: String,
    /// The plugins it has.
    pub plugins: Vec<String>,
    /// The other Profiles that list it.
    pub listed_in: Vec<String>,
}

/// The installed Mods that a Profile does not list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ModsUnlisted {
    /// The Profile.
    pub profile: String,
    /// The Mods.
    pub mods: Vec<UnlistedLine>,
}

/// The files that more than one Mod of a Profile has.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct ConflictsFound {
    /// The Profile.
    pub profile: String,
    /// The Mod that the report was limited to, when it was.
    pub only: Option<String>,
    /// How many files more than one source has, among those the report covers.
    pub contested: u64,
    /// The whole report: each Mod with what it wins and loses, each contested file with its winner, and the
    /// archives when they were asked for.
    pub report: Value,
    /// What is not in the report, and why; the report has it too.
    #[serde(skip)]
    pub notes: Vec<String>,
    /// The report as lines.
    #[serde(skip)]
    pub lines: Vec<String>,
}

/// One file of the tree the game will see.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct TreeLine {
    /// The file, in lower case, as the tree has it.
    pub path: String,
    /// The Mod it comes from, or the game.
    pub provider: String,
    /// The file as its provider spells it.
    pub source_path: String,
}

/// A file that another source gives, or none, without the Mods that are left out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct TreeChange {
    /// The file, as the tree has it.
    pub path: String,
    /// The Mod it comes from now.
    pub from: String,
    /// Where it comes from then: another Mod or the game. None when it is gone.
    pub to: Option<String>,
}

/// The files the game will see for a Profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct TreeShown {
    /// The Profile.
    pub profile: String,
    /// The folder of the tree that the list was limited to, when it was.
    pub under: Option<String>,
    /// The Mods that are left out, when some are.
    pub without: Vec<String>,
    /// What changes without them, sorted. `files` is the tree that is left then.
    pub changes: Vec<TreeChange>,
    /// The files, sorted.
    pub files: Vec<TreeLine>,
}
