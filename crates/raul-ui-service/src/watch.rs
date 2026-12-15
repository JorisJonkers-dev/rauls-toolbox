// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-service
//! The folder watch (ADR-0032): changes made to the Instance outside the app (a file manager, another tool, a run of
//! `raul` in a terminal) become change events on the [`Bus`], like the ones the app's own jobs publish.
//!
//! It looks, once a second, at what is cheap to read: the names, sizes and times of the entries of the Instance's
//! `mods` and `downloads` folders, and the mod and plugin lists of each Profile. No file is opened, and no
//! dependency is added for it: a native watch would need a crate per platform, and these few folders are read in
//! well under a millisecond. A change is reported once the folders have held still for one look ([`Debounce`]), so
//! a copy in progress is one event and not one per second; a change that goes on for longer than [`HOLD`] looks is
//! reported anyway, so a long install shows its mods as they arrive.

use crate::bus::{Bus, Change, Topic};
use std::collections::BTreeMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// How often the folders are looked at.
pub const EVERY: Duration = Duration::from_secs(1);

/// How many looks a change that does not hold still is held back at most.
pub const HOLD: u32 = 3;

/// What the folders of an Instance look like, as hashes of their entries.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Look {
    /// The entries of `mods`.
    pub mods: u64,
    /// The entries of `downloads`.
    pub archives: u64,
    /// Each Profile's `modlist.txt`.
    pub mod_lists: BTreeMap<String, u64>,
    /// Each Profile's `plugins.txt` and `loadorder.txt`.
    pub plugin_lists: BTreeMap<String, u64>,
}

/// A hash of the names, sizes and modification times of the entries of `folder`; a folder that is not there hashes
/// as empty.
fn entries(folder: &Path) -> u64 {
    let mut found: Vec<(String, u64, u128)> = std::fs::read_dir(folder).map_or_else(
        |_| Vec::new(),
        |rd| {
            rd.flatten()
                .map(|e| {
                    let meta = e.metadata().ok();
                    (
                        e.file_name().to_string_lossy().into_owned(),
                        meta.as_ref().map_or(0, std::fs::Metadata::len),
                        meta.and_then(|m| m.modified().ok())
                            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                            .map_or(0, |d| d.as_nanos()),
                    )
                })
                .collect()
        },
    );
    found.sort();
    let mut h = DefaultHasher::new();
    found.hash(&mut h);
    h.finish()
}

/// A hash of the size and modification time of each of `files`.
fn files(files: &[PathBuf]) -> u64 {
    let mut h = DefaultHasher::new();
    for f in files {
        let meta = std::fs::metadata(f).ok();
        meta.as_ref().map(std::fs::Metadata::len).hash(&mut h);
        meta.and_then(|m| m.modified().ok()).hash(&mut h);
    }
    h.finish()
}

impl Look {
    /// Looks at the folders of `instance`.
    pub fn of(instance: &Path) -> Look {
        let mut look = Look {
            mods: entries(&instance.join("mods")),
            archives: entries(&instance.join("downloads")),
            ..Look::default()
        };
        if let Ok(rd) = std::fs::read_dir(instance.join("profiles")) {
            for e in rd.flatten().filter(|e| e.path().is_dir()) {
                let name = e.file_name().to_string_lossy().into_owned();
                let dir = e.path();
                look.mod_lists
                    .insert(name.clone(), files(&[dir.join("modlist.txt")]));
                look.plugin_lists.insert(
                    name,
                    files(&[dir.join("plugins.txt"), dir.join("loadorder.txt")]),
                );
            }
        }
        look
    }

    /// The changes from `self` to `now`.
    pub fn changes_to(&self, now: &Look) -> Vec<Change> {
        let mut changes = Vec::new();
        if self.mods != now.mods {
            // A Mod folder came or went: every Profile may list it.
            changes.push(Change::new(Topic::Mods, None));
        }
        let per_profile = |old: &BTreeMap<String, u64>, new: &BTreeMap<String, u64>, topic| {
            let names: std::collections::BTreeSet<&String> = old.keys().chain(new.keys()).collect();
            names
                .into_iter()
                .filter(|n| old.get(*n) != new.get(*n))
                .map(|n| Change::new(topic, Some(n)))
                .collect::<Vec<_>>()
        };
        changes.extend(per_profile(&self.mod_lists, &now.mod_lists, Topic::Mods));
        changes.extend(per_profile(
            &self.plugin_lists,
            &now.plugin_lists,
            Topic::Plugins,
        ));
        if self.archives != now.archives {
            changes.push(Change::new(Topic::Archives, None));
        }
        changes
    }
}

/// Holds a change back until the folders hold still, or for [`HOLD`] looks at most.
#[derive(Debug, Clone, Default)]
pub struct Debounce {
    /// What was last reported.
    reported: Option<Look>,
    /// What the last look saw, and how many looks in a row saw something new.
    last: Option<Look>,
    moving: u32,
}

impl Debounce {
    /// Takes in one look; returns the changes to report now.
    pub fn look(&mut self, now: Look) -> Vec<Change> {
        let Some(reported) = &self.reported else {
            // The first look is the start: nothing changed yet.
            self.reported = Some(now.clone());
            self.last = Some(now);
            return Vec::new();
        };
        let still = self.last.as_ref() == Some(&now);
        self.moving = if still { 0 } else { self.moving + 1 };
        self.last = Some(now.clone());
        if reported == &now || (!still && self.moving < HOLD) {
            return Vec::new();
        }
        self.moving = 0;
        let changes = reported.changes_to(&now);
        self.reported = Some(now);
        changes
    }
}

/// A watch of one Instance's folders on a thread of its own. Dropping it stops the thread at its next look.
#[derive(Debug)]
pub struct Watch {
    instance: PathBuf,
    stop: Arc<AtomicBool>,
}

impl Watch {
    /// Starts watching `instance`, publishing to `bus`, looking every `every`.
    pub fn start(instance: PathBuf, bus: Bus, every: Duration) -> Watch {
        let stop = Arc::new(AtomicBool::new(false));
        let (folder, stopped) = (instance.clone(), Arc::clone(&stop));
        std::thread::spawn(move || {
            let mut debounce = Debounce::default();
            while !stopped.load(Ordering::Relaxed) {
                let changes = debounce.look(Look::of(&folder));
                bus.publish_all(changes);
                std::thread::sleep(every);
            }
        });
        Watch { instance, stop }
    }

    /// The Instance it watches.
    pub fn instance(&self) -> &Path {
        &self.instance
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdata_testkit::TempDir;

    fn temp(name: &str) -> (TempDir, PathBuf) {
        let root = TempDir::new(name);
        let dir = root.path().to_path_buf();
        std::fs::create_dir_all(dir.join("mods")).unwrap();
        std::fs::create_dir_all(dir.join("profiles/Default")).unwrap();
        (root, dir)
    }

    fn topics(changes: &[Change]) -> Vec<(Topic, Option<&str>)> {
        changes
            .iter()
            .map(|c| (c.topic, c.profile.as_deref()))
            .collect()
    }

    #[test]
    fn a_new_mod_folder_a_list_and_an_archive_are_changes() {
        let (_root, dir) = temp("watch-look");
        let before = Look::of(&dir);
        std::fs::create_dir_all(dir.join("mods/Alpha")).unwrap();
        std::fs::write(dir.join("profiles/Default/modlist.txt"), "+Alpha\n").unwrap();
        std::fs::write(dir.join("profiles/Default/plugins.txt"), "*A.esp\n").unwrap();
        std::fs::create_dir_all(dir.join("downloads")).unwrap();
        std::fs::write(dir.join("downloads/Alpha.7z"), "7z").unwrap();
        let after = Look::of(&dir);
        assert_eq!(
            topics(&before.changes_to(&after)),
            [
                (Topic::Mods, None),
                (Topic::Mods, Some("Default")),
                (Topic::Plugins, Some("Default")),
                (Topic::Archives, None),
            ]
        );
        assert!(after.changes_to(&Look::of(&dir)).is_empty());
    }

    fn look(mods: u64) -> Look {
        Look {
            mods,
            ..Look::default()
        }
    }

    #[test]
    fn a_change_is_reported_once_the_folders_hold_still() {
        let mut d = Debounce::default();
        assert!(d.look(look(1)).is_empty(), "the first look is the start");
        assert!(d.look(look(2)).is_empty(), "still moving");
        assert_eq!(topics(&d.look(look(2))), [(Topic::Mods, None)]);
        assert!(d.look(look(2)).is_empty(), "reported once");
    }

    #[test]
    fn a_change_that_keeps_moving_is_reported_every_few_looks() {
        let mut d = Debounce::default();
        d.look(look(0));
        let reported: Vec<bool> = (1..=7).map(|n| !d.look(look(n)).is_empty()).collect();
        assert_eq!(reported, [false, false, true, false, false, true, false]);
    }

    #[test]
    fn a_watch_publishes_what_changed_outside() {
        let (_root, dir) = temp("watch-thread");
        let bus = Bus::new();
        let watch = Watch::start(dir.clone(), bus.clone(), Duration::from_millis(10));
        assert_eq!(watch.instance(), dir);
        std::thread::sleep(Duration::from_millis(50));
        std::fs::create_dir_all(dir.join("mods/Beta")).unwrap();
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        while bus.head() == 0 && std::time::Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(10));
        }
        drop(watch);
        assert!(bus.head() > 0, "the new folder was published");
    }
}
