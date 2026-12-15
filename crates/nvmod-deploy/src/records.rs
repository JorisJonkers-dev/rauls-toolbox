// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-stage
//! The per-path record of the staging manifest: who provides a file of the tree and what the file looked like when
//! the tree was built, so that a later sweep can tell what a program did to it.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// What one file of the Staging tree was when it was built.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    /// The owner of the file: a Mod folder name, `Overwrite` or `the base copy`.
    pub provider: String,
    /// The path as the provider spells it (`/` separated, relative to the provider's folder).
    pub source: String,
    /// The file's identity (inode, or the file index on Windows); 0 when the system gives none.
    pub id: u64,
    /// Size in bytes.
    pub size: u64,
    /// Modification time in nanoseconds since the epoch.
    pub mtime_ns: u64,
    /// Names the file had (hard links); more than 1 means the provider's file and the tree's are one file.
    pub links: u64,
    /// Built as a hard link (a plugin detached for its file time still counts: it was linked first).
    #[serde(default)]
    pub linked: bool,
    /// The provider's file when the tree was built: identity, size and time, to tell a changed Mod file later.
    #[serde(default)]
    pub from_id: u64,
    /// Size of the provider's file.
    #[serde(default)]
    pub from_size: u64,
    /// Modification time of the provider's file in nanoseconds since the epoch.
    #[serde(default)]
    pub from_mtime_ns: u64,
}

/// The identity and the number of names of the file at `path`.
#[cfg(unix)]
pub(crate) fn identity(_: &Path, meta: &fs::Metadata) -> (u64, u64) {
    use std::os::unix::fs::MetadataExt;
    (meta.ino(), meta.nlink())
}

/// The identity and the number of names of the file at `path`, from its handle.
#[cfg(windows)]
pub(crate) fn identity(path: &Path, _: &fs::Metadata) -> (u64, u64) {
    fs::File::open(path)
        .and_then(|file| winapi_util::file::information(&file))
        .map_or((0, 2), |info| (info.file_index(), info.number_of_links()))
}

#[cfg(not(any(unix, windows)))]
pub(crate) fn identity(_: &Path, _: &fs::Metadata) -> (u64, u64) {
    (0, 1)
}

/// The modification time of `meta` in nanoseconds since the epoch (0 when it cannot be read).
pub(crate) fn mtime_ns(meta: &fs::Metadata) -> u64 {
    meta.modified().ok().map_or(0, nanos)
}

/// `time` in nanoseconds since the epoch (0 before the epoch or beyond what 64 bits hold).
pub(crate) fn nanos(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|d| u64::try_from(d.as_nanos()).ok())
        .unwrap_or(0)
}

/// What a file looks like from outside: the values a record keeps of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Stat {
    /// The file's identity (see [`Record::id`]).
    pub(crate) id: u64,
    /// The number of names of the file.
    pub(crate) links: u64,
    /// Size in bytes.
    pub(crate) size: u64,
    /// Modification time in nanoseconds since the epoch.
    pub(crate) mtime_ns: u64,
}

impl Stat {
    /// The stat of the file at `path` whose metadata is `meta`.
    pub(crate) fn of(path: &Path, meta: &fs::Metadata) -> Stat {
        let (id, links) = identity(path, meta);
        Stat {
            id,
            links,
            size: meta.len(),
            mtime_ns: mtime_ns(meta),
        }
    }
}

impl Record {
    /// The record of the tree file with stat `tree`, made from the provider's file with stat `origin`.
    pub(crate) fn from_stats(
        tree: &Stat,
        origin: &Stat,
        provider: &str,
        source: &str,
        linked: bool,
    ) -> Record {
        Record {
            provider: provider.to_owned(),
            source: source.to_owned(),
            id: tree.id,
            size: tree.size,
            mtime_ns: tree.mtime_ns,
            links: tree.links,
            linked,
            from_id: origin.id,
            from_size: origin.size,
            from_mtime_ns: origin.mtime_ns,
        }
    }

    /// The record of the tree file at `path`, made from `from` (the provider's file) as `source` of `provider`.
    pub(crate) fn of(
        path: &Path,
        from: &Path,
        provider: &str,
        source: &str,
        linked: bool,
    ) -> Option<Record> {
        let meta = fs::metadata(path).ok()?;
        let origin = fs::metadata(from).ok()?;
        Some(Record::from_stats(
            &Stat::of(path, &meta),
            &Stat::of(from, &origin),
            provider,
            source,
            linked,
        ))
    }

    /// Whether the provider's file, now with stat `now`, is still the file the tree was built from.
    pub(crate) fn source_is(&self, now: &Stat) -> bool {
        now.id == self.from_id && now.size == self.from_size && now.mtime_ns == self.from_mtime_ns
    }

    /// Whether the tree file, now with stat `now`, is still the file this record made.
    pub(crate) fn tree_is(&self, now: &Stat) -> bool {
        now.id == self.id && now.size == self.size && now.mtime_ns == self.mtime_ns
    }

    /// Whether the provider's file at `from` is still the file the tree was built from.
    pub(crate) fn source_unchanged(&self, from: &Path) -> bool {
        fs::metadata(from).is_ok_and(|m| self.source_is(&Stat::of(from, &m)))
    }

    /// Whether the tree file with `meta` at `path` is still the file this record made.
    pub(crate) fn tree_unchanged(&self, path: &Path, meta: &fs::Metadata) -> bool {
        self.tree_is(&Stat::of(path, meta))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdata_testkit::{TempDir, write_file};
    use std::time::Duration;

    fn stat(id: u64, size: u64, mtime_ns: u64) -> Stat {
        Stat {
            id,
            links: 1,
            size,
            mtime_ns,
        }
    }

    fn record() -> Record {
        Record::from_stats(&stat(1, 10, 100), &stat(2, 20, 200), "Mod", "a/B.nif", true)
    }

    #[test]
    fn nanoseconds_count_from_the_epoch() {
        assert_eq!(nanos(UNIX_EPOCH), 0);
        // 500 ns, not 5 ns: Windows file times step in 100 ns, so a 5 ns part of a time cannot be stored there.
        assert_eq!(nanos(UNIX_EPOCH + Duration::new(2, 500)), 2_000_000_500);
    }

    #[test]
    fn a_time_before_the_epoch_is_zero() {
        assert_eq!(nanos(UNIX_EPOCH - Duration::from_secs(1)), 0);
    }

    #[test]
    fn a_time_too_large_for_64_bits_of_nanoseconds_is_zero() {
        let far = UNIX_EPOCH + Duration::from_hours(8_333_333);
        assert_eq!(nanos(far), 0);
    }

    #[test]
    fn a_record_keeps_the_tree_file_and_the_provider_file_apart() {
        let r = record();
        assert_eq!(
            (r.provider.as_str(), r.source.as_str(), r.linked),
            ("Mod", "a/B.nif", true)
        );
        assert_eq!((r.id, r.size, r.mtime_ns, r.links), (1, 10, 100, 1));
        assert_eq!((r.from_id, r.from_size, r.from_mtime_ns), (2, 20, 200));
    }

    #[test]
    fn the_source_is_unchanged_only_when_identity_size_and_time_all_agree() {
        let r = record();
        assert!(r.source_is(&stat(2, 20, 200)));
        assert!(!r.source_is(&stat(3, 20, 200)), "another file");
        assert!(!r.source_is(&stat(2, 21, 200)), "another size");
        assert!(!r.source_is(&stat(2, 20, 201)), "another time");
    }

    #[test]
    fn the_tree_file_is_unchanged_only_when_identity_size_and_time_all_agree() {
        let r = record();
        assert!(r.tree_is(&stat(1, 10, 100)));
        assert!(!r.tree_is(&stat(9, 10, 100)));
        assert!(!r.tree_is(&stat(1, 11, 100)));
        assert!(!r.tree_is(&stat(1, 10, 101)));
    }

    #[test]
    fn the_link_count_does_not_decide_whether_the_tree_file_changed() {
        let r = record();
        let more_links = Stat {
            links: 5,
            ..stat(1, 10, 100)
        };
        assert!(r.tree_is(&more_links));
    }

    #[test]
    fn a_record_of_real_files_sees_them_unchanged_and_then_changed() {
        let dir = TempDir::new("records-real");
        write_file(dir.path(), "from.txt", b"one");
        write_file(dir.path(), "tree.txt", b"one");
        let (from, tree) = (dir.path().join("from.txt"), dir.path().join("tree.txt"));
        let r = Record::of(&tree, &from, "P", "from.txt", false).expect("a record");
        assert_eq!((r.size, r.from_size, r.linked), (3, 3, false));
        let meta = fs::metadata(&tree).expect("meta");
        assert!(r.source_unchanged(&from));
        assert!(r.tree_unchanged(&tree, &meta));
        write_file(dir.path(), "from.txt", b"longer");
        assert!(!r.source_unchanged(&from));
        write_file(dir.path(), "tree.txt", b"longer");
        let meta = fs::metadata(&tree).expect("meta");
        assert!(!r.tree_unchanged(&tree, &meta));
    }

    #[test]
    fn a_missing_provider_file_is_not_unchanged() {
        let dir = TempDir::new("records-gone");
        assert!(!record().source_unchanged(&dir.path().join("gone")));
    }

    #[test]
    fn no_record_is_made_when_either_file_is_missing() {
        let dir = TempDir::new("records-none");
        write_file(dir.path(), "here.txt", b"x");
        let here = dir.path().join("here.txt");
        let gone = dir.path().join("gone.txt");
        assert!(Record::of(&gone, &here, "P", "s", true).is_none());
        assert!(Record::of(&here, &gone, "P", "s", true).is_none());
    }

    #[test]
    fn a_hard_linked_tree_file_has_the_identity_of_its_source_and_two_names() {
        let dir = TempDir::new("records-link");
        write_file(dir.path(), "from.txt", b"x");
        let (from, tree) = (dir.path().join("from.txt"), dir.path().join("tree.txt"));
        fs::hard_link(&from, &tree).expect("hard link");
        let r = Record::of(&tree, &from, "P", "from.txt", true).expect("a record");
        assert_eq!(r.id, r.from_id);
        assert_eq!(r.links, 2);
    }

    #[test]
    fn a_record_survives_a_round_trip_through_json_and_old_manifests_default_the_new_fields() {
        let r = record();
        let text = serde_json::to_string(&r).expect("json");
        assert_eq!(serde_json::from_str::<Record>(&text).expect("back"), r);
        let old = r#"{"provider":"M","source":"s","id":1,"size":2,"mtime_ns":3,"links":1}"#;
        let r: Record = serde_json::from_str(old).expect("old record");
        assert_eq!(
            (r.linked, r.from_id, r.from_size, r.from_mtime_ns),
            (false, 0, 0, 0)
        );
    }
}
