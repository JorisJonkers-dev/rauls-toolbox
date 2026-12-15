// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-stage
//! Plugin file modification times: plugin number `n` of the Load order gets `BASE_TIME_SECS + n * STEP_SECS`, so the
//! times are strictly increasing in Load order and the same for the same order (running twice changes nothing).

use crate::{Slot, staged_file};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Time of the first plugin: 2001-09-09 01:46:40 UTC, long before any file of a real install.
pub const BASE_TIME_SECS: u64 = 1_000_000_000;
/// Seconds between two plugins; more than the 2-second resolution of some file systems.
pub const STEP_SECS: u64 = 60;

/// The modification time plugin number `index` of the Load order gets.
#[must_use]
pub fn target_time(index: usize) -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(BASE_TIME_SECS + STEP_SECS * index as u64)
}

/// Whether a plugin file last modified at `modified` (`None` when the system does not say) is not at the target time
/// of plugin number `index`.
fn wrong_time(modified: Option<SystemTime>, index: usize) -> bool {
    modified != Some(target_time(index))
}

/// Whether plugin number `index` needs a stamp: it still shares its inode with a Mod folder's file (`linked`), or
/// its time is not the target time.
fn needs_stamp(linked: bool, modified: Option<SystemTime>, index: usize) -> bool {
    linked || wrong_time(modified, index)
}

/// A plugin file that needs a new time.
#[derive(Debug)]
pub struct Stamp {
    path: PathBuf,
    time: SystemTime,
    linked: bool,
}

/// Whether the file has more than one name (a hard link), so that a new time would show in the Mod folder too.
#[cfg(unix)]
fn shares_inode(_: &Path, meta: &fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    meta.nlink() > 1
}

/// Whether the file has more than one name (a hard link). NTFS keeps the times with the file, not the name, just
/// like an inode does, so a hard-linked plugin needs a copy of its own there too. The link count comes from the
/// file's handle; the standard library does not give it on stable Rust. When it cannot be read the file counts as
/// linked: a copy too many costs a little time, a stamp through a link changes the Mod folder.
#[cfg(windows)]
fn shares_inode(path: &Path, _: &fs::Metadata) -> bool {
    fs::File::open(path)
        .and_then(|file| winapi_util::file::information(&file))
        .map_or(true, |info| info.number_of_links() > 1)
}

#[cfg(not(any(unix, windows)))]
fn shares_inode(_: &Path, _: &fs::Metadata) -> bool {
    false
}

/// Whether a plugin file of `order` in the Staging tree `data` has a time that is not its target time (links are
/// not looked at: they matter for writing, not for what the game reads).
#[must_use]
pub fn times_stale(data: &Path, order: &[Slot]) -> bool {
    order.iter().enumerate().any(|(index, slot)| {
        staged_file(data, &slot.name)
            .and_then(|path| fs::metadata(path).ok())
            .is_some_and(|meta| wrong_time(meta.modified().ok(), index))
    })
}

/// The plugin files of `order` that are in the Staging tree and whose time is not right yet, or that still share
/// their inode with a Mod folder's file.
#[must_use]
pub fn plan(data: &Path, order: &[Slot]) -> Vec<Stamp> {
    let mut stamps = Vec::new();
    for (index, slot) in order.iter().enumerate() {
        let Some(path) = staged_file(data, &slot.name) else {
            continue;
        };
        let Ok(meta) = fs::metadata(&path) else {
            continue;
        };
        let linked = shares_inode(&path, &meta);
        if needs_stamp(linked, meta.modified().ok(), index) {
            stamps.push(Stamp {
                path,
                time: target_time(index),
                linked,
            });
        }
    }
    stamps
}

/// Replace the link of a plugin file by a copy: a new inode with the same content under the same name.
fn detach(path: &Path) -> Result<(), String> {
    let io = |e: std::io::Error| format!("{}: {e}", path.display());
    let tmp = path.with_extension("nvmod-copy");
    fs::copy(path, &tmp).map_err(io)?;
    fs::rename(&tmp, path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        io(e)
    })
}

/// Detach and stamp every file. Returns how many were detached.
///
/// # Errors
/// The reason, naming the file, when a copy or a time could not be written.
pub fn apply(stamps: &[Stamp]) -> Result<usize, String> {
    let mut detached = 0;
    for stamp in stamps {
        let io = |e: std::io::Error| format!("{}: {e}", stamp.path.display());
        if stamp.linked {
            detach(&stamp.path)?;
            detached += 1;
        }
        fs::OpenOptions::new()
            .write(true)
            .open(&stamp.path)
            .and_then(|file| file.set_modified(stamp.time))
            .map_err(io)?;
    }
    Ok(detached)
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdata_testkit::{TempDir, write_file};

    fn slot(name: &str) -> Slot {
        Slot {
            name: name.to_owned(),
            active: true,
        }
    }

    fn set_time(path: &Path, time: SystemTime) {
        fs::OpenOptions::new()
            .write(true)
            .open(path)
            .and_then(|f| f.set_modified(time))
            .expect("set the time");
    }

    fn modified(path: &Path) -> SystemTime {
        fs::metadata(path).and_then(|m| m.modified()).expect("time")
    }

    #[test]
    fn the_first_plugin_gets_the_base_time_and_each_next_one_a_step_more() {
        assert_eq!(
            target_time(0),
            UNIX_EPOCH + Duration::from_secs(BASE_TIME_SECS)
        );
        assert_eq!(
            target_time(3),
            UNIX_EPOCH + Duration::from_secs(BASE_TIME_SECS + 3 * STEP_SECS)
        );
    }

    #[test]
    fn target_times_rise_strictly_with_the_position_in_the_load_order() {
        for i in 0..50 {
            assert!(target_time(i) < target_time(i + 1));
        }
    }

    #[test]
    fn a_time_that_is_the_target_is_not_wrong_and_any_other_or_unknown_time_is() {
        assert!(!wrong_time(Some(target_time(2)), 2));
        assert!(wrong_time(Some(target_time(1)), 2));
        assert!(wrong_time(None, 2));
    }

    #[test]
    fn a_stamp_is_needed_for_a_shared_inode_or_a_wrong_time_and_not_otherwise() {
        let right = Some(target_time(0));
        assert!(!needs_stamp(false, right, 0));
        assert!(
            needs_stamp(true, right, 0),
            "linked, however right the time"
        );
        assert!(needs_stamp(false, Some(target_time(9)), 0));
        assert!(needs_stamp(false, None, 0));
    }

    #[test]
    fn a_plugin_with_the_wrong_time_is_stamped_and_then_the_plan_is_empty() {
        let dir = TempDir::new("stamp-plan");
        write_file(dir.path(), "a.esp", b"a");
        write_file(dir.path(), "b.esp", b"b");
        let order = [slot("a.esp"), slot("b.esp")];
        assert_eq!(plan(dir.path(), &order).len(), 2);
        assert_eq!(apply(&plan(dir.path(), &order)), Ok(0));
        assert_eq!(modified(&dir.path().join("a.esp")), target_time(0));
        assert_eq!(modified(&dir.path().join("b.esp")), target_time(1));
        assert!(plan(dir.path(), &order).is_empty(), "twice changes nothing");
        assert!(!times_stale(dir.path(), &order));
    }

    #[test]
    fn a_tree_whose_times_do_not_follow_the_order_is_stale() {
        let dir = TempDir::new("stamp-stale");
        write_file(dir.path(), "a.esp", b"a");
        write_file(dir.path(), "b.esp", b"b");
        set_time(&dir.path().join("a.esp"), target_time(1));
        set_time(&dir.path().join("b.esp"), target_time(0));
        assert!(times_stale(dir.path(), &[slot("a.esp"), slot("b.esp")]));
        assert!(!times_stale(dir.path(), &[slot("b.esp"), slot("a.esp")]));
    }

    #[test]
    fn a_plugin_that_is_not_in_the_tree_is_skipped_and_still_takes_its_place_in_the_order() {
        let dir = TempDir::new("stamp-skip");
        write_file(dir.path(), "b.esp", b"b");
        let order = [slot("a.esp"), slot("b.esp")];
        apply(&plan(dir.path(), &order)).expect("stamp");
        assert_eq!(modified(&dir.path().join("b.esp")), target_time(1));
        assert!(!times_stale(dir.path(), &order));
    }

    #[test]
    fn plugins_are_found_ignoring_case() {
        let dir = TempDir::new("stamp-case");
        write_file(dir.path(), "far.esp", b"a");
        apply(&plan(dir.path(), &[slot("Far.ESP")])).expect("stamp");
        assert_eq!(modified(&dir.path().join("far.esp")), target_time(0));
    }

    #[test]
    fn an_empty_load_order_stamps_nothing_and_is_not_stale() {
        let dir = TempDir::new("stamp-empty");
        write_file(dir.path(), "a.esp", b"a");
        assert!(plan(dir.path(), &[]).is_empty());
        assert!(!times_stale(dir.path(), &[]));
        assert_eq!(apply(&[]), Ok(0));
    }

    #[cfg(unix)]
    #[test]
    fn a_hard_linked_plugin_is_copied_before_its_time_is_set_so_the_mod_file_keeps_its_time() {
        let dir = TempDir::new("stamp-detach");
        write_file(dir.path(), "mod/a.esp", b"content");
        let (from, tree) = (dir.path().join("mod/a.esp"), dir.path().join("data/a.esp"));
        fs::create_dir_all(tree.parent().expect("parent")).expect("folder");
        fs::hard_link(&from, &tree).expect("hard link");
        let before = modified(&from);
        let stamps = plan(&dir.path().join("data"), &[slot("a.esp")]);
        assert_eq!(stamps.len(), 1);
        assert!(stamps[0].linked);
        assert_eq!(apply(&stamps), Ok(1), "one detached");
        assert_eq!(modified(&tree), target_time(0));
        assert_eq!(modified(&from), before, "the Mod's own file is untouched");
        assert_eq!(fs::read(&tree).expect("read"), b"content");
        assert!(!tree.with_extension("nvmod-copy").exists());
    }

    #[test]
    fn a_stamp_on_a_file_that_is_gone_names_the_file_in_its_error() {
        let dir = TempDir::new("stamp-gone");
        write_file(dir.path(), "a.esp", b"a");
        let stamps = plan(dir.path(), &[slot("a.esp")]);
        fs::remove_file(dir.path().join("a.esp")).expect("remove");
        let error = apply(&stamps).expect_err("the file is gone");
        assert!(error.contains("a.esp"), "{error}");
    }

    #[cfg(unix)]
    #[test]
    fn a_link_that_cannot_be_detached_is_an_error_that_leaves_no_copy_behind() {
        let dir = TempDir::new("stamp-detach-fail");
        write_file(dir.path(), "mod/a.esp", b"x");
        let tree = dir.path().join("data/a.esp");
        fs::create_dir_all(tree.parent().expect("parent")).expect("folder");
        fs::hard_link(dir.path().join("mod/a.esp"), &tree).expect("hard link");
        let stamps = plan(&dir.path().join("data"), &[slot("a.esp")]);
        // The temporary name is a folder: the copy onto it fails.
        fs::create_dir(tree.with_extension("nvmod-copy")).expect("block the name");
        let error = apply(&stamps).expect_err("the copy fails");
        assert!(error.contains("a.esp"), "{error}");
        assert_eq!(
            fs::read(&tree).expect("read"),
            b"x",
            "the tree file is as it was"
        );
    }
}
