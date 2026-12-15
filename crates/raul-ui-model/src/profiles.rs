// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-model
//! Pure profile model for the RAUL redesign (F-PROF-01..04).
//!
//! This module is toolkit-free: it decides what the profile menu contains, which
//! actions are disabled, and the text of toasts and dialogs, so a GUI adapter can
//! render it without owning the behaviour.

use crate::dialog::{NameError, validate_name};

/// One saved profile.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Profile {
    /// Stable identifier, independent of the display name.
    pub id: String,
    /// Display name shown in menus and dialogs.
    pub name: String,
    /// If this profile was created by duplicating another, the source profile name.
    pub copied_from: Option<String>,
}

/// All profiles and the currently active one.
///
/// Read back from a file it is checked: an empty list or an active id that names no profile is refused, so a
/// damaged file never builds a model that panics.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "RawProfiles")]
pub struct Profiles {
    /// Profiles in display order.
    list: Vec<Profile>,
    /// `id` of the active profile. Kept in sync with `list` by every mutation.
    active: String,
}

/// The stored shape of [`Profiles`], before it is checked.
#[derive(serde::Deserialize)]
struct RawProfiles {
    list: Vec<Profile>,
    active: String,
}

impl TryFrom<RawProfiles> for Profiles {
    type Error = &'static str;

    fn try_from(raw: RawProfiles) -> Result<Self, Self::Error> {
        if raw.list.is_empty() {
            return Err("a profile list is never empty");
        }
        if !raw.list.iter().any(|p| p.id == raw.active) {
            return Err("the active profile is not in the list");
        }
        Ok(Profiles {
            list: raw.list,
            active: raw.active,
        })
    }
}

/// Action carried by a profile menu item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProfileAction {
    /// Switch to the profile with this id.
    Switch(String),
    /// Open the new-profile name dialog.
    New,
    /// Open the duplicate-profile name dialog.
    Duplicate,
    /// Open the rename-profile name dialog.
    Rename,
    /// Open the delete-profile confirmation dialog.
    Delete,
}

/// One row in the profile dropdown menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuItem {
    /// Visible text.
    pub label: String,
    /// Intent the UI should forward when the item is activated.
    pub action: ProfileAction,
    /// Whether the item shows the active checkmark.
    pub checked: bool,
    /// Whether the item cannot be activated.
    pub disabled: bool,
    /// Whether the item uses danger styling.
    pub danger: bool,
    /// Optional right-aligned note, e.g. `"not tested"`.
    pub note: Option<&'static str>,
}

/// Body text of the "New profile" name dialog.
pub const NEW_PROFILE_BODY: &str =
    "<p>Starts with every mod off. Your installed mods are shared.</p>";

/// Body text of the "Duplicate profile" name dialog.
pub const DUPLICATE_PROFILE_BODY: &str = concat!(
    "<p>Copies mods, groups, load order, settings, LOD ",
    "and known stable setups. Test history starts fresh.</p>"
);

/// Body text of the delete-profile confirmation dialog.
const DELETE_PROFILE_BODY: &str = concat!(
    "Its mod choices, load order, settings and test history go. ",
    "Installed mod files stay for other profiles."
);

/// Parts of state that are shared across all profiles (F-PROF-04).
pub const SHARED: &[&str] = &["installed mods", "group names", "group members"];

/// Parts of state that are kept per profile (F-PROF-04).
pub const PER_PROFILE: &[&str] = &[
    "enabled set",
    "order",
    "settings",
    "LOD",
    "test history",
    "versions",
];

impl Profiles {
    /// Creates the model from an ordered list and the id of the active profile.
    ///
    /// # Panics
    /// Panics when `list` is empty: the Toolbox always has at least one profile.
    #[must_use]
    pub fn new(list: Vec<Profile>, active: String) -> Self {
        assert!(!list.is_empty(), "a profile list is never empty");
        Self { list, active }
    }

    /// All profiles in display order.
    #[must_use]
    pub fn list(&self) -> &[Profile] {
        &self.list
    }

    /// The currently active profile.
    #[must_use]
    pub fn active(&self) -> &Profile {
        &self.list[self.active_index()]
    }

    /// Finds a profile by id.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<&Profile> {
        self.list.iter().find(|profile| profile.id == id)
    }

    /// Builds the profile menu.
    ///
    /// `busy` disables switching and deleting while a job runs. `untested` decides
    /// which profiles show the `"not tested"` note.
    pub fn menu(&self, busy: bool, untested: impl Fn(&str) -> bool) -> Vec<MenuItem> {
        let active_name = self.active().name.clone();
        let can_delete = self.list.len() >= 2;
        let mut items = Vec::with_capacity(self.list.len() + 4);

        for profile in &self.list {
            let is_active = profile.id == self.active;
            items.push(MenuItem {
                label: profile.name.clone(),
                action: ProfileAction::Switch(profile.id.clone()),
                checked: is_active,
                disabled: busy && !is_active,
                danger: false,
                note: if untested(&profile.id) {
                    Some("not tested")
                } else {
                    None
                },
            });
        }

        items.push(MenuItem {
            label: "New profile…".to_owned(),
            action: ProfileAction::New,
            checked: false,
            disabled: false,
            danger: false,
            note: None,
        });
        items.push(MenuItem {
            label: format!("Duplicate “{active_name}”…"),
            action: ProfileAction::Duplicate,
            checked: false,
            disabled: false,
            danger: false,
            note: None,
        });
        items.push(MenuItem {
            label: format!("Rename “{active_name}”…"),
            action: ProfileAction::Rename,
            checked: false,
            disabled: false,
            danger: false,
            note: None,
        });
        items.push(MenuItem {
            label: format!("Delete “{active_name}”…"),
            action: ProfileAction::Delete,
            checked: false,
            disabled: !can_delete || busy,
            danger: true,
            note: None,
        });

        items
    }

    /// Switches to another profile.
    ///
    /// Returns the toast text on success, or `None` if the id is already active or
    /// does not exist.
    pub fn switch(&mut self, id: &str) -> Option<String> {
        if id == self.active || self.get(id).is_none() {
            return None;
        }
        id.clone_into(&mut self.active);
        let name = &self.active().name;
        Some(format!(
            "Switched to {name}: mods, load order, settings, LOD and tests"
        ))
    }

    /// Creates a new empty profile, makes it active, and returns it.
    ///
    /// # Errors
    /// Returns [`NameError`] when the name is empty, too long, or duplicates an
    /// existing profile name ignoring case.
    pub fn create(&mut self, name: &str, new_id: String) -> Result<&Profile, NameError> {
        let existing: Vec<&str> = self
            .list
            .iter()
            .map(|profile| profile.name.as_str())
            .collect();
        let name = validate_name(name, &existing, None)?;
        self.list.push(Profile {
            id: new_id.clone(),
            name,
            copied_from: None,
        });
        self.active = new_id;
        Ok(self.active())
    }

    /// Duplicates the active profile, makes the copy active, and returns it.
    ///
    /// # Errors
    /// Returns [`NameError`] when the name is empty, too long, or duplicates an
    /// existing profile name ignoring case.
    pub fn duplicate(&mut self, name: &str, new_id: String) -> Result<&Profile, NameError> {
        let source_name = self.active().name.clone();
        let existing: Vec<&str> = self
            .list
            .iter()
            .map(|profile| profile.name.as_str())
            .collect();
        let name = validate_name(name, &existing, None)?;
        self.list.push(Profile {
            id: new_id.clone(),
            name,
            copied_from: Some(source_name),
        });
        self.active = new_id;
        Ok(self.active())
    }

    /// Renames the active profile and returns it.
    ///
    /// # Errors
    /// Returns [`NameError`] when the name is empty, too long, or duplicates another
    /// profile name ignoring case. Renaming to the active profile's own name is
    /// allowed.
    pub fn rename(&mut self, name: &str) -> Result<&Profile, NameError> {
        let current_name = self.active().name.clone();
        let existing: Vec<&str> = self
            .list
            .iter()
            .map(|profile| profile.name.as_str())
            .collect();
        let name = validate_name(name, &existing, Some(&current_name))?;
        let index = self.active_index();
        self.list[index].name = name;
        Ok(&self.list[index])
    }

    /// Text for the delete-profile confirmation dialog.
    ///
    /// Returns `(title, body, button_text)`.
    pub fn delete_confirm_text(&self) -> (String, &'static str, &'static str) {
        let name = &self.active().name;
        (
            format!("Delete “{name}”?"),
            DELETE_PROFILE_BODY,
            "Delete profile",
        )
    }

    /// Deletes the active profile and activates the neighbouring one.
    ///
    /// Returns the toast text on success, or `None` when only one profile remains.
    pub fn delete_active(&mut self) -> Option<String> {
        if self.list.len() < 2 {
            return None;
        }
        let index = self.active_index();
        let removed = self.list.remove(index);
        let new_index = if index < self.list.len() {
            index
        } else {
            self.list.len() - 1
        };
        let new_name = self.list[new_index].name.clone();
        self.active = self.list[new_index].id.clone();
        let removed_name = &removed.name;
        Some(format!("Deleted {removed_name}. Now on {new_name}"))
    }

    /// Index of the active profile in `list`, falling back to the first entry.
    fn active_index(&self) -> usize {
        self.list
            .iter()
            .position(|profile| profile.id == self.active)
            .unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Profiles {
        Profiles::new(
            vec![
                Profile {
                    id: "p1".to_owned(),
                    name: "Vanilla+".to_owned(),
                    copied_from: None,
                },
                Profile {
                    id: "p2".to_owned(),
                    name: "Beautiful".to_owned(),
                    copied_from: None,
                },
                Profile {
                    id: "p3".to_owned(),
                    name: "Hardcore".to_owned(),
                    copied_from: None,
                },
            ],
            "p1".to_owned(),
        )
    }

    #[test]
    fn menu_contains_profiles_and_actions() {
        let profiles = fixture();
        let items = profiles.menu(false, |_| false);
        assert_eq!(items.len(), 7);
        assert_eq!(items[0].label, "Vanilla+");
        assert!(items[0].checked);
        assert_eq!(items[1].label, "Beautiful");
        assert!(!items[1].checked);
        assert_eq!(items[2].label, "Hardcore");
        assert_eq!(items[3].label, "New profile…");
        assert_eq!(items[3].action, ProfileAction::New);
        assert_eq!(items[4].label, "Duplicate “Vanilla+”…");
        assert_eq!(items[5].label, "Rename “Vanilla+”…");
        assert_eq!(items[6].label, "Delete “Vanilla+”…");
        assert!(items[6].danger);
    }

    #[test]
    fn busy_disables_non_active_switches_and_delete() {
        let profiles = fixture();
        let items = profiles.menu(true, |_| false);
        assert!(!items[0].disabled); // active stays enabled
        assert!(items[1].disabled);
        assert!(items[2].disabled);
        assert!(!items[3].disabled);
        assert!(!items[4].disabled);
        assert!(!items[5].disabled);
        assert!(items[6].disabled);
    }

    #[test]
    fn delete_disabled_with_single_profile() {
        let profiles = Profiles::new(
            vec![Profile {
                id: "only".to_owned(),
                name: "Only".to_owned(),
                copied_from: None,
            }],
            "only".to_owned(),
        );
        let items = profiles.menu(false, |_| false);
        let delete = items.iter().find(|it| it.danger).unwrap();
        assert!(delete.disabled);
    }

    #[test]
    fn not_tested_note_appears_when_requested() {
        let profiles = fixture();
        let items = profiles.menu(false, |id| id == "p2");
        assert_eq!(items[0].note, None);
        assert_eq!(items[1].note, Some("not tested"));
        assert_eq!(items[2].note, None);
    }

    #[test]
    fn switch_toasts_and_noops() {
        let mut profiles = fixture();
        assert_eq!(profiles.switch("p1"), None);
        assert_eq!(profiles.switch("missing"), None);
        let toast = profiles.switch("p2").unwrap();
        assert_eq!(
            toast,
            "Switched to Beautiful: mods, load order, settings, LOD and tests"
        );
        assert_eq!(profiles.active().id, "p2");
    }

    #[test]
    fn duplicate_name_rejected_case_insensitively() {
        let mut profiles = fixture();
        assert_eq!(
            profiles.create("beautiful", "p4".to_owned()),
            Err(NameError::Duplicate)
        );
        assert_eq!(
            profiles.duplicate("VANILLA+", "p4".to_owned()),
            Err(NameError::Duplicate)
        );
    }

    #[test]
    fn rename_to_own_name_allowed() {
        let mut profiles = fixture();
        profiles.rename("Vanilla+").unwrap();
        assert_eq!(profiles.active().name, "Vanilla+");
    }

    #[test]
    fn duplicate_sets_copied_from_and_makes_copy_active() {
        let mut profiles = fixture();
        profiles
            .duplicate("Vanilla+ Copy", "p4".to_owned())
            .unwrap();
        assert_eq!(profiles.active().id, "p4");
        assert_eq!(profiles.active().name, "Vanilla+ Copy");
        assert_eq!(profiles.active().copied_from, Some("Vanilla+".to_owned()));
    }

    #[test]
    fn delete_first_switches_to_next() {
        let mut profiles = fixture();
        profiles.delete_active().unwrap();
        assert_eq!(profiles.active().id, "p2");
    }

    #[test]
    fn delete_middle_switches_to_next() {
        let mut profiles = fixture();
        profiles.switch("p2");
        profiles.delete_active().unwrap();
        assert_eq!(profiles.active().id, "p3");
    }

    #[test]
    fn delete_last_switches_to_previous() {
        let mut profiles = fixture();
        profiles.switch("p3");
        profiles.delete_active().unwrap();
        assert_eq!(profiles.active().id, "p2");
    }

    #[test]
    fn delete_refused_with_one_profile() {
        let mut profiles = Profiles::new(
            vec![Profile {
                id: "only".to_owned(),
                name: "Only".to_owned(),
                copied_from: None,
            }],
            "only".to_owned(),
        );
        assert_eq!(profiles.delete_active(), None);
        assert_eq!(profiles.list().len(), 1);
    }

    #[test]
    fn delete_confirm_text_matches_demo() {
        let profiles = fixture();
        let (title, body, button) = profiles.delete_confirm_text();
        assert_eq!(title, "Delete “Vanilla+”?");
        assert_eq!(body, DELETE_PROFILE_BODY);
        assert_eq!(button, "Delete profile");
    }
}
