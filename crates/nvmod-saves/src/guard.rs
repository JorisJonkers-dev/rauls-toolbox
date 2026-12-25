// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-saves
//! The check around a run. [`Guard::take`] takes the checksums of every save folder that matters, and
//! [`Guard::compare`] compares them afterwards: a change in the folder the profile saves to is expected (new and
//! overwritten saves), a removed save there is not, and any change in another folder (the shared `Saves` folder while
//! the profile saves locally, or another profile's `saves/`) is not. Nothing calls the guard yet: `nvmod run` does not
//! take or compare the checksums, and only `nvmod saves checksum` prints them.

use crate::{Error, entries_of, hash_file};
use nvbase_files::{FileSystem, Kind};
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub(crate) type Sums = BTreeMap<String, (u64, String)>;

/// The size and SHA-256 of every regular file directly in `dir` (links and folders are skipped; a folder that is not
/// there has none).
///
/// # Errors
/// The folder, or a file in it, cannot be read. Left out, a save would count as removed.
pub(crate) fn checksums_on(fs: &dyn FileSystem, dir: &Path) -> Result<Sums, Error> {
    let mut out = Sums::new();
    for entry in entries_of(fs, dir)? {
        if entry.kind == Kind::File {
            let sum = hash_file(fs, &dir.join(&entry.name)).map_err(Error::Refused)?;
            out.insert(entry.name.to_string_lossy().into_owned(), sum);
        }
    }
    Ok(out)
}

/// One save folder the guard watches.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Watch {
    pub label: String,
    pub dir: PathBuf,
    pub active: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct Watched {
    pub watch: Watch,
    pub before: Sums,
}

/// The checksums taken before a run.
#[derive(Debug, Clone)]
pub struct Guard {
    pub(crate) profile: String,
    pub(crate) watched: Vec<Watched>,
}

/// One save file that changed during the run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Change {
    /// The folder, as `active`, `shared` or `profile <name>`.
    pub folder: String,
    /// The file name.
    pub name: String,
    /// `added`, `modified` or `removed`.
    pub kind: &'static str,
    /// Whether the profile expected it.
    pub expected: bool,
}

/// What changed across the run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GuardReport {
    /// Every change.
    pub changes: Vec<Change>,
    /// One line per change that the profile did not expect.
    pub warnings: Vec<String>,
}

/// The folders to watch for a run of `profile`: the folder it saves to (`active`), the shared `Saves` folder when
/// it saves locally (`shared`, only when a prefix is known), and the `saves/` of every other profile. A folder
/// is watched once, under the first label that names it.
pub(crate) fn watch_plan(
    active: Option<(&Path, bool)>,
    shared: Option<PathBuf>,
    profile: &str,
    profiles: &[(String, PathBuf)],
) -> Vec<Watch> {
    let mut watches: Vec<Watch> = Vec::new();
    let mut add = |label: String, dir: PathBuf, active: bool| {
        if !watches.iter().any(|w| w.dir == dir) {
            watches.push(Watch { label, dir, active });
        }
    };
    if let Some((dir, local)) = active {
        add("active".to_owned(), dir.to_path_buf(), true);
        if local && let Some(shared) = shared {
            add("shared".to_owned(), shared, false);
        }
    }
    for (name, dir) in profiles {
        if name != profile {
            add(format!("profile {name}"), dir.join("saves"), false);
        }
    }
    watches
}

/// What changed in one watched folder, from its checksums `before` and `now`: added and modified files in the
/// order of their names, then removed ones. Only the active folder expects changes, and not a removal.
pub(crate) fn diff(watch: &Watch, before: &Sums, now: &Sums) -> Vec<Change> {
    let mut changes = Vec::new();
    let mut note = |name: &str, kind: &'static str| {
        changes.push(Change {
            folder: watch.label.clone(),
            name: name.to_owned(),
            kind,
            expected: watch.active && kind != "removed",
        });
    };
    for (name, sum) in now {
        match before.get(name) {
            None => note(name, "added"),
            Some(old) if old != sum => note(name, "modified"),
            Some(_) => {}
        }
    }
    for name in before.keys().filter(|n| !now.contains_key(*n)) {
        note(name, "removed");
    }
    changes
}

/// One line for each change the profile did not expect.
pub(crate) fn warnings(changes: &[Change], profile: &str) -> Vec<String> {
    changes
        .iter()
        .filter(|c| !c.expected)
        .map(|c| {
            format!(
                "save file `{}` ({}) was {} during the run, which profile `{profile}` did not expect",
                c.name,
                c.folder,
                match c.kind {
                    "added" => "added",
                    "modified" => "changed",
                    _ => "removed",
                }
            )
        })
        .collect()
}

impl Guard {
    /// Take the checksums of `watches` on `fs`, for a run of `profile`.
    ///
    /// # Errors
    /// A folder or a file in it cannot be read.
    pub(crate) fn take(
        fs: &dyn FileSystem,
        profile: &str,
        watches: Vec<Watch>,
    ) -> Result<Guard, Error> {
        let taken = watches
            .into_iter()
            .map(|watch| checksums_on(fs, &watch.dir).map(|before| Watched { watch, before }));
        Ok(Guard {
            profile: profile.to_owned(),
            watched: taken.collect::<Result<_, _>>()?,
        })
    }

    /// Compare with the folders as they are now on `fs`.
    ///
    /// # Errors
    /// A folder or a file in it cannot be read.
    pub(crate) fn compare(&self, fs: &dyn FileSystem) -> Result<GuardReport, Error> {
        let mut changes = Vec::new();
        for w in &self.watched {
            changes.extend(diff(&w.watch, &w.before, &checksums_on(fs, &w.watch.dir)?));
        }
        Ok(GuardReport {
            warnings: warnings(&changes, &self.profile),
            changes,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvbase_files::MemFs;

    fn watch(label: &str, dir: &str, active: bool) -> Watch {
        Watch {
            label: label.to_owned(),
            dir: PathBuf::from(dir),
            active,
        }
    }

    fn sums(list: &[(&str, &str)]) -> Sums {
        list.iter()
            .map(|(n, c)| ((*n).to_owned(), (c.len() as u64, (*c).to_owned())))
            .collect()
    }

    fn profiles(names: &[&str]) -> Vec<(String, PathBuf)> {
        names
            .iter()
            .map(|n| ((*n).to_owned(), PathBuf::from(format!("/p/{n}"))))
            .collect()
    }

    #[test]
    fn checksums_cover_the_regular_files_directly_in_the_folder_only() {
        let fs = MemFs::new()
            .file_bytes("/s/a.fos", "abc")
            .file_bytes("/s/sub/b.fos", "x")
            .link("/s/l.fos", "/s/a.fos")
            .other("/s/sock");
        let got = checksums_on(&fs, Path::new("/s")).unwrap();
        assert_eq!(got.keys().collect::<Vec<_>>(), ["a.fos"]);
        assert_eq!(got["a.fos"].0, 3);
        assert_eq!(
            got["a.fos"].1,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn a_folder_or_a_file_that_cannot_be_read_is_named_and_not_left_out_of_the_checksums() {
        let saves = || MemFs::new().file("/s/a", 1).file("/s/b", 1);
        for (fs, named) in [
            (saves().unreadable("/s"), "/s: "),
            (saves().bad_entry("/s/b"), "/s: "),
            (saves().fail(nvbase_files::Op::Read, "/s/b"), "/s/b: "),
        ] {
            let got = checksums_on(&fs, Path::new("/s"));
            assert!(
                matches!(&got, Err(Error::Refused(why)) if why.replace('\\', "/").starts_with(named)),
                "{got:?}"
            );
        }
    }

    #[test]
    fn a_folder_that_is_not_there_has_no_checksums() {
        let got = checksums_on(&MemFs::new(), Path::new("/none")).unwrap();
        assert!(got.is_empty());
    }

    #[test]
    fn a_local_profile_watches_its_folder_the_shared_folder_and_every_other_profiles_saves() {
        let plan = watch_plan(
            Some((Path::new("/p/A/saves"), true)),
            Some(PathBuf::from("/mg/Saves")),
            "A",
            &profiles(&["A", "B", "C"]),
        );
        assert_eq!(
            plan,
            [
                watch("active", "/p/A/saves", true),
                watch("shared", "/mg/Saves", false),
                watch("profile B", "/p/B/saves", false),
                watch("profile C", "/p/C/saves", false),
            ]
        );
    }

    #[test]
    fn a_profile_that_saves_to_the_shared_folder_watches_that_one_as_active_and_not_twice() {
        let plan = watch_plan(
            Some((Path::new("/mg/Saves"), false)),
            Some(PathBuf::from("/mg/Saves")),
            "A",
            &profiles(&["A", "B"]),
        );
        assert_eq!(
            plan,
            [
                watch("active", "/mg/Saves", true),
                watch("profile B", "/p/B/saves", false)
            ]
        );
    }

    #[test]
    fn a_local_profile_with_no_prefix_has_no_shared_folder_to_watch() {
        let plan = watch_plan(Some((Path::new("/p/A/saves"), true)), None, "A", &[]);
        assert_eq!(plan, [watch("active", "/p/A/saves", true)]);
    }

    #[test]
    fn without_a_known_save_folder_only_the_other_profiles_are_watched() {
        let plan = watch_plan(
            None,
            Some(PathBuf::from("/mg/Saves")),
            "A",
            &profiles(&["A", "B"]),
        );
        assert_eq!(plan, [watch("profile B", "/p/B/saves", false)]);
    }

    #[test]
    fn a_folder_two_names_point_to_is_watched_once_under_the_first_name() {
        let same = vec![
            ("B".to_owned(), PathBuf::from("/p/B")),
            ("B2".to_owned(), PathBuf::from("/p/B")),
        ];
        assert_eq!(
            watch_plan(None, None, "A", &same),
            [watch("profile B", "/p/B/saves", false)]
        );
    }

    #[test]
    fn nothing_changed_means_no_changes() {
        let s = sums(&[("a", "1"), ("b", "2")]);
        assert_eq!(diff(&watch("active", "/x", true), &s, &s).len(), 0);
    }

    #[test]
    fn in_the_active_folder_added_and_modified_saves_are_expected_and_removed_ones_are_not() {
        let before = sums(&[("keep", "1"), ("edit", "1"), ("gone", "1")]);
        let now = sums(&[("keep", "1"), ("edit", "2"), ("new", "1")]);
        let got = diff(&watch("active", "/x", true), &before, &now);
        let line = |c: &Change| (c.name.clone(), c.kind, c.expected);
        assert_eq!(
            got.iter().map(line).collect::<Vec<_>>(),
            [
                ("edit".to_owned(), "modified", true),
                ("new".to_owned(), "added", true),
                ("gone".to_owned(), "removed", false),
            ]
        );
        assert!(got.iter().all(|c| c.folder == "active"));
    }

    #[test]
    fn in_any_other_folder_every_change_is_unexpected() {
        let got = diff(
            &watch("shared", "/x", false),
            &sums(&[("a", "1")]),
            &sums(&[("a", "2"), ("b", "1")]),
        );
        assert_eq!(got.len(), 2);
        assert!(got.iter().all(|c| !c.expected && c.folder == "shared"));
    }

    #[test]
    fn a_save_with_the_same_size_and_other_content_counts_as_modified() {
        let got = diff(
            &watch("active", "/x", true),
            &sums(&[("a", "1")]),
            &sums(&[("a", "2")]),
        );
        assert_eq!(got[0].kind, "modified");
    }

    #[test]
    fn a_save_with_the_same_content_and_other_size_cannot_hide() {
        let mut now = sums(&[("a", "1")]);
        now.get_mut("a").unwrap().0 = 99;
        let got = diff(&watch("active", "/x", true), &sums(&[("a", "1")]), &now);
        assert_eq!(got[0].kind, "modified");
    }

    #[test]
    fn only_unexpected_changes_are_warned_about_each_in_words_naming_folder_file_and_profile() {
        let changes = vec![
            Change {
                folder: "active".into(),
                name: "ok".into(),
                kind: "added",
                expected: true,
            },
            Change {
                folder: "shared".into(),
                name: "a".into(),
                kind: "added",
                expected: false,
            },
            Change {
                folder: "profile B".into(),
                name: "b".into(),
                kind: "modified",
                expected: false,
            },
            Change {
                folder: "active".into(),
                name: "c".into(),
                kind: "removed",
                expected: false,
            },
        ];
        assert_eq!(
            warnings(&changes, "A"),
            [
                "save file `a` (shared) was added during the run, which profile `A` did not expect",
                "save file `b` (profile B) was changed during the run, which profile `A` did not expect",
                "save file `c` (active) was removed during the run, which profile `A` did not expect",
            ]
        );
        assert_eq!(warnings(&[], "A").len(), 0);
    }

    #[test]
    fn the_guard_reports_what_changed_in_every_watched_folder_since_it_was_taken() {
        let fs = MemFs::new()
            .file_bytes("/p/A/saves/one.fos", "1")
            .file_bytes("/p/B/saves/other.fos", "o");
        let plan = watch_plan(
            Some((Path::new("/p/A/saves"), true)),
            None,
            "A",
            &profiles(&["A", "B"]),
        );
        let guard = Guard::take(&fs, "A", plan.clone()).unwrap();
        let quiet = guard.compare(&fs).unwrap();
        assert!(quiet.changes.is_empty() && quiet.warnings.is_empty());
        let after = fs
            .clone()
            .file_bytes("/p/A/saves/two.fos", "2")
            .file_bytes("/p/B/saves/other.fos", "changed");
        let unread = fs.clone().unreadable("/p/B/saves");
        assert!(Guard::take(&unread, "A", plan).is_err());
        assert!(
            guard.compare(&unread).is_err(),
            "not every save was removed"
        );
        let report = guard.compare(&after).unwrap();
        assert_eq!(report.changes.len(), 2);
        assert_eq!(report.changes[0].folder, "active");
        assert!(report.changes[0].expected);
        assert_eq!(report.warnings.len(), 1);
        assert!(report.warnings[0].contains("`other.fos` (profile B)"));
    }
}
