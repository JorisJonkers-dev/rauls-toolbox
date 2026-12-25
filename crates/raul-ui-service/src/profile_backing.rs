// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-service
//! Every profile the window shows is a real profile of the Instance. The window keeps its own list of profiles (the
//! profile menu); the Instance keeps the lists the commands read (`profiles/<name>/`). This module keeps the two
//! together: a profile made, copied, renamed or deleted in the window is made, copied, renamed or deleted in the
//! Instance too, and a profile the window knows that the Instance lacks is made when the Instance is seen.

use std::path::{Path, PathBuf};

use nvmod_api::job::{CancelToken, NoProgress, Outcome};
use nvmod_api::profile::CreateRequest;
use nvmod_api::profile_ops::{Change, ChangeRequest, SelectRequest};
use nvmod_instance::NvmodInstance;

/// The names of the profiles the Instance at `root` has; `None` when there is no Instance there yet (a first run, or
/// a folder that is not one). An empty list when they cannot be read: making one then says why.
#[must_use]
pub fn instance_profiles(root: &Path) -> Option<Vec<String>> {
    NvmodInstance::open_read_only(root)
        .ok()
        .map(|instance| instance.profile_names().unwrap_or_default())
}

/// The names in `wanted` that the Instance at `root` lacks, in the order given. Empty when there is no Instance.
#[must_use]
pub fn missing(root: &Path, wanted: &[String]) -> Vec<String> {
    let Some(have) = instance_profiles(root) else {
        return Vec::new();
    };
    wanted
        .iter()
        .filter(|name| !have.iter().any(|h| h.eq_ignore_ascii_case(name)))
        .cloned()
        .collect()
}

/// Makes the profile `name` in the Instance at `root` when it is not there.
///
/// # Errors
/// The reason the Instance refused it, in plain words.
pub fn ensure(root: &Path, name: &str) -> Result<(), String> {
    if missing(root, &[name.to_owned()]).is_empty() {
        return Ok(());
    }
    let request = CreateRequest {
        instance: PathBuf::from(root),
        name: Some(name.to_owned()),
    };
    match nvmod_api::profile::create(&request, &mut NoProgress, &CancelToken::new()) {
        Ok(Outcome::Done(_)) => Ok(()),
        Ok(Outcome::Cancelled) => Err("cancelled".to_owned()),
        Err(e) => Err(e.summary),
    }
}

/// Makes every profile in `wanted` the Instance lacks. Returns the names that could not be made, with the reason.
#[must_use]
pub fn ensure_all(root: &Path, wanted: &[String]) -> Vec<(String, String)> {
    missing(root, wanted)
        .into_iter()
        .filter_map(|name| ensure(root, &name).err().map(|why| (name, why)))
        .collect()
}

/// Copies the Instance's profile `from` to a new profile `to` (its lists and INIs, not its Mods). When `from` is not
/// in the Instance yet, `to` is made empty.
///
/// # Errors
/// The reason the Instance refused the copy, in plain words.
pub fn copy(root: &Path, from: &str, to: &str) -> Result<(), String> {
    if missing(root, &[from.to_owned()]).is_empty() {
        return change(
            root,
            from,
            Change::Copy {
                to: to.to_owned(),
                with_saves: false,
            },
        );
    }
    ensure(root, to)
}

/// The Instance's selected profile, when there is one. The Instance refuses to rename or delete the selected profile,
/// so the window moves the selection first.
fn selected(root: &Path) -> Option<String> {
    NvmodInstance::open_read_only(root)
        .ok()
        .and_then(|instance| instance.active_profile())
}

/// Selects `profile` in the Instance: the one a command without `--profile` works on.
fn select(root: &Path, profile: &str) -> Result<(), String> {
    let request = SelectRequest {
        instance: PathBuf::from(root),
        profile: profile.to_owned(),
    };
    nvmod_api::profile_ops::select(&request, &mut NoProgress, &CancelToken::new())
        .map(|_| ())
        .map_err(|e| e.summary)
}

/// Gives the Instance's profile `from` the name `to`, keeping its lists and saves. The selected profile cannot be
/// renamed, so a selected `from` is copied to `to`, `to` is selected, and `from` is removed. Nothing when `from` is
/// not in the Instance (then `to` is made when the window next checks).
///
/// # Errors
/// The reason the Instance refused a step.
pub fn rename(root: &Path, from: &str, to: &str) -> Result<(), String> {
    if missing(root, &[from.to_owned()]).is_empty() {
        if selected(root).as_deref() == Some(from) {
            change(
                root,
                from,
                Change::Copy {
                    to: to.to_owned(),
                    with_saves: true,
                },
            )?;
            select(root, to)?;
            return change(root, from, Change::Delete);
        }
        return change(root, from, Change::Rename { to: to.to_owned() });
    }
    Ok(())
}

/// Moves the Instance's profile `name` to the trash. When it is the selected one, `next` is selected first (the
/// profile the window moves to). Nothing when `name` is not in the Instance.
///
/// # Errors
/// The reason the Instance refused the delete.
pub fn delete(root: &Path, name: &str, next: Option<&str>) -> Result<(), String> {
    if missing(root, &[name.to_owned()]).is_empty() {
        if selected(root).as_deref() == Some(name)
            && let Some(next) = next.filter(|n| !n.eq_ignore_ascii_case(name))
        {
            select(root, next)?;
        }
        return change(root, name, Change::Delete);
    }
    Ok(())
}

fn change(root: &Path, profile: &str, change: Change) -> Result<(), String> {
    let request = ChangeRequest {
        instance: PathBuf::from(root),
        profile: profile.to_owned(),
        change,
        dry_run: false,
    };
    match nvmod_api::profile_ops::change(&request, &mut NoProgress, &CancelToken::new()) {
        Ok(Outcome::Done(_)) => Ok(()),
        Ok(Outcome::Cancelled) => Err("cancelled".to_owned()),
        Err(e) => Err(e.summary),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdata_testkit::TempDir;
    use nvmod_testkit::BaseBuilder;

    fn instance() -> (TempDir, PathBuf) {
        let dir = TempDir::new("profile-backing");
        let base = dir.path().join("base");
        BaseBuilder::steam().write(&base);
        let root = dir.path().join("instance");
        nvmod_api::init::create(
            &nvmod_api::init::CreateRequest {
                instance: root.clone(),
                base,
            },
            &mut NoProgress,
            &CancelToken::new(),
        )
        .unwrap();
        (dir, root)
    }

    #[test]
    fn a_window_profile_the_instance_lacks_is_made_in_it() {
        let (_dir, root) = instance();
        let wanted = ["Default".to_owned(), "My profile".to_owned()];
        assert!(ensure_all(&root, &wanted).is_empty());
        let have = instance_profiles(&root).unwrap();
        assert!(have.iter().any(|p| p == "My profile"), "{have:?}");
        assert!(missing(&root, &wanted).is_empty());
    }

    #[test]
    fn a_copy_takes_the_lists_of_its_source_and_a_rename_moves_it() {
        let (_dir, root) = instance();
        ensure(&root, "Source").unwrap();
        std::fs::write(root.join("profiles/Source/modlist.txt"), "+A\n").unwrap();
        copy(&root, "Source", "Copy").unwrap();
        assert_eq!(
            std::fs::read_to_string(root.join("profiles/Copy/modlist.txt")).unwrap(),
            "+A\n"
        );
        rename(&root, "Copy", "Renamed").unwrap();
        let have = instance_profiles(&root).unwrap();
        assert!(have.iter().any(|p| p == "Renamed") && !have.iter().any(|p| p == "Copy"));
    }

    #[test]
    fn renaming_the_selected_profile_keeps_its_lists_and_moves_the_selection() {
        let (_dir, root) = instance();
        ensure(&root, "Old").unwrap();
        std::fs::write(root.join("profiles/Old/modlist.txt"), "+A\n").unwrap();
        rename(&root, "Old", "New").unwrap();
        let have = instance_profiles(&root).unwrap();
        assert!(
            have.iter().any(|p| p == "New") && !have.iter().any(|p| p == "Old"),
            "{have:?}"
        );
        assert_eq!(
            std::fs::read_to_string(root.join("profiles/New/modlist.txt")).unwrap(),
            "+A\n"
        );
        let selected = NvmodInstance::open_read_only(&root)
            .unwrap()
            .active_profile();
        assert_eq!(selected.as_deref(), Some("New"));
    }

    #[test]
    fn a_delete_takes_the_profile_out_of_the_instance() {
        let (_dir, root) = instance();
        ensure(&root, "Other").unwrap();
        ensure(&root, "Gone").unwrap();
        delete(&root, "Gone", Some("Other")).unwrap();
        assert!(
            !instance_profiles(&root)
                .unwrap()
                .iter()
                .any(|p| p == "Gone")
        );
    }

    #[test]
    fn nothing_is_made_where_there_is_no_instance() {
        let dir = TempDir::new("profile-backing-none");
        let wanted = ["Default".to_owned()];
        assert!(instance_profiles(dir.path()).is_none());
        assert!(missing(dir.path(), &wanted).is_empty());
        assert!(ensure_all(dir.path(), &wanted).is_empty());
    }
}
