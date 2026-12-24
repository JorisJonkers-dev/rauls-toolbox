// SPDX-License-Identifier: GPL-3.0-only

//! Looking a name up without regard to case. The game's folders are case-insensitive on Windows;
//! a copy on Linux or macOS often differs in case from the names in a load order or a list.

use std::ffi::OsString;
use std::path::{Component, Path, PathBuf};

use crate::system::{DirEntry, FileSystem, Kind};

/// How two names are compared.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaseFold {
    /// Only `A` to `Z` fold to `a` to `z`.
    Ascii,
    /// Every letter that has a lower case folds to it (`str::to_lowercase`).
    Unicode,
}

/// What a match has to be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Want {
    /// A file or a folder.
    Any,
    /// A file, links followed.
    File,
    /// A folder, links followed.
    Dir,
}

impl CaseFold {
    fn same(self, a: &str, b: &str) -> bool {
        match self {
            Self::Ascii => a.eq_ignore_ascii_case(b),
            Self::Unicode => a.to_lowercase() == b.to_lowercase(),
        }
    }
}

fn fits(fs: &dyn FileSystem, dir: &Path, entry: &DirEntry, want: Want) -> bool {
    if want == Want::Any {
        return true;
    }
    let kind = if entry.kind == Kind::Symlink {
        match fs.stat(&dir.join(&entry.name)) {
            Ok(meta) => meta.kind,
            Err(_) => return false,
        }
    } else {
        entry.kind
    };
    kind == if want == Want::File {
        Kind::File
    } else {
        Kind::Dir
    }
}

/// The entry of `dir` called `name`, compared as `fold` says. `None` when there is none or `dir` cannot
/// be read.
///
/// An entry spelled exactly as `name` wins. Among others the first by name wins, so the answer does not
/// depend on the order the disk lists entries in.
#[must_use]
pub fn find_ci(
    fs: &dyn FileSystem,
    dir: &Path,
    name: &str,
    want: Want,
    fold: CaseFold,
) -> Option<PathBuf> {
    let mut hits: Vec<OsString> = fs
        .list(dir)
        .ok()?
        .into_iter()
        .flatten()
        .filter(|entry| fold.same(&entry.name.to_string_lossy(), name))
        .filter(|entry| fits(fs, dir, entry, want))
        .map(|entry| entry.name)
        .collect();
    hits.sort();
    let pick = hits
        .iter()
        .find(|hit| hit.to_string_lossy() == name)
        .or_else(|| hits.first())?;
    Some(dir.join(pick))
}

/// `relative` below `base`, each part found with [`find_ci`]; the folders on the way are folders and the last
/// part is what `last` says. `None` when a part is missing, or when `relative` is not made of plain names
/// (a `..`, a root or a drive).
#[must_use]
pub fn resolve_ci(
    fs: &dyn FileSystem,
    base: &Path,
    relative: &Path,
    last: Want,
    fold: CaseFold,
) -> Option<PathBuf> {
    let mut parts = Vec::new();
    for part in relative.components() {
        match part {
            Component::Normal(name) => parts.push(name.to_string_lossy().into_owned()),
            Component::CurDir => {}
            _ => return None,
        }
    }
    let mut path = base.to_path_buf();
    for (index, part) in parts.iter().enumerate() {
        let want = if index + 1 == parts.len() {
            last
        } else {
            Want::Dir
        };
        path = find_ci(fs, &path, part, want, fold)?;
    }
    Some(path)
}

/// `path` itself when it exists, else the path of the entry that has the same parts apart from case:
/// each part, from the first, is taken as spelled when it exists and found with [`find_ci`] when it does not.
/// The first part (a root, or the first name of a relative path) has to exist as spelled.
#[must_use]
pub fn find_path_ci(fs: &dyn FileSystem, path: &Path, fold: CaseFold) -> Option<PathBuf> {
    if fs.stat(path).is_ok() {
        return Some(path.to_path_buf());
    }
    let mut current = PathBuf::new();
    for part in path.components() {
        let Component::Normal(name) = part else {
            current.push(part);
            continue;
        };
        let exact = current.join(name);
        current = if fs.stat(&exact).is_ok() {
            exact
        } else {
            find_ci(fs, &current, &name.to_string_lossy(), Want::Any, fold)?
        };
    }
    Some(current)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MemFs;

    const A: CaseFold = CaseFold::Ascii;

    fn game() -> MemFs {
        MemFs::new()
            .file("/g/Data/FalloutNV.esm", 1)
            .file("/g/Fallout.ini", 1)
            .dir("/g/Textures")
    }

    #[test]
    fn a_name_is_found_in_any_case_and_comes_back_as_spelled_on_disk() {
        let fs = game();
        let dir = Path::new("/g");
        assert_eq!(
            find_ci(&fs, dir, "FALLOUT.INI", Want::Any, A),
            Some(PathBuf::from("/g/Fallout.ini"))
        );
        assert_eq!(
            find_ci(&fs, dir, "data", Want::Any, A),
            Some(PathBuf::from("/g/Data"))
        );
        assert_eq!(find_ci(&fs, dir, "missing", Want::Any, A), None);
    }

    #[test]
    fn an_exact_spelling_wins_and_otherwise_the_first_by_name() {
        let fs = MemFs::new()
            .file("/d/Foo.esp", 1)
            .file("/d/foo.esp", 1)
            .file("/d/FOO.esp", 1);
        let dir = Path::new("/d");
        assert_eq!(
            find_ci(&fs, dir, "foo.esp", Want::Any, A),
            Some("/d/foo.esp".into())
        );
        assert_eq!(
            find_ci(&fs, dir, "Foo.esp", Want::Any, A),
            Some("/d/Foo.esp".into())
        );
        assert_eq!(
            find_ci(&fs, dir, "fOO.esp", Want::Any, A),
            Some("/d/FOO.esp".into())
        );
    }

    #[test]
    fn want_keeps_a_file_from_standing_in_for_a_folder_and_the_reverse() {
        let fs = MemFs::new()
            .file("/d/data", 1)
            .file("/d/Data/x", 1)
            .file("/d/real", 1)
            .link("/d/ToFile", "real")
            .link("/d/ToDir", "Data")
            .link("/d/Broken", "none");
        let dir = Path::new("/d");
        assert_eq!(
            find_ci(&fs, dir, "DATA", Want::Dir, A),
            Some("/d/Data".into())
        );
        assert_eq!(
            find_ci(&fs, dir, "DATA", Want::File, A),
            Some("/d/data".into())
        );
        assert_eq!(
            find_ci(&fs, dir, "tofile", Want::File, A),
            Some("/d/ToFile".into())
        );
        assert_eq!(find_ci(&fs, dir, "tofile", Want::Dir, A), None);
        assert_eq!(
            find_ci(&fs, dir, "todir", Want::Dir, A),
            Some("/d/ToDir".into())
        );
        assert_eq!(find_ci(&fs, dir, "broken", Want::File, A), None);
        assert_eq!(
            find_ci(&fs, dir, "broken", Want::Any, A),
            Some("/d/Broken".into())
        );
    }

    #[test]
    fn ascii_folding_leaves_other_letters_alone_and_unicode_folding_does_not() {
        let fs = MemFs::new().file("/d/\u{c9}t\u{e9}.esp", 1);
        let dir = Path::new("/d");
        assert_eq!(
            find_ci(&fs, dir, "\u{e9}T\u{c9}.ESP", Want::Any, CaseFold::Ascii),
            None
        );
        assert_eq!(
            find_ci(&fs, dir, "\u{e9}T\u{c9}.ESP", Want::Any, CaseFold::Unicode),
            Some(PathBuf::from("/d/\u{c9}t\u{e9}.esp"))
        );
        assert!(find_ci(&fs, dir, "\u{c9}T\u{c9}.esp", Want::Any, A).is_none());
    }

    #[test]
    fn a_folder_that_cannot_be_read_finds_nothing() {
        let fs = MemFs::new().file("/d/a", 1).unreadable("/d");
        assert_eq!(find_ci(&fs, Path::new("/d"), "a", Want::Any, A), None);
        assert_eq!(find_ci(&fs, Path::new("/none"), "a", Want::Any, A), None);
    }

    #[test]
    fn an_entry_that_cannot_be_read_is_not_a_match() {
        let fs = MemFs::new().file("/d/a", 1).bad_entry("/d/a");
        assert_eq!(find_ci(&fs, Path::new("/d"), "a", Want::Any, A), None);
    }

    #[test]
    fn a_relative_path_is_resolved_part_by_part() {
        let fs = game();
        let base = Path::new("/g");
        assert_eq!(
            resolve_ci(&fs, base, Path::new("data/FALLOUTNV.ESM"), Want::File, A),
            Some("/g/Data/FalloutNV.esm".into())
        );
        assert_eq!(
            resolve_ci(&fs, base, Path::new("./data"), Want::Dir, A),
            Some("/g/Data".into())
        );
        assert_eq!(
            resolve_ci(&fs, base, Path::new("data/none"), Want::Any, A),
            None
        );
        assert_eq!(
            resolve_ci(&fs, base, Path::new("fallout.ini/x"), Want::Any, A),
            None
        );
        assert_eq!(
            resolve_ci(&fs, base, Path::new("data"), Want::File, A),
            None
        );
    }

    #[test]
    fn a_relative_path_that_leaves_its_base_or_is_empty_is_handled() {
        let fs = game();
        let base = Path::new("/g");
        assert_eq!(resolve_ci(&fs, base, Path::new("../x"), Want::Any, A), None);
        assert_eq!(resolve_ci(&fs, base, Path::new("/etc"), Want::Any, A), None);
        assert_eq!(
            resolve_ci(&fs, base, Path::new(""), Want::Any, A),
            Some(base.into())
        );
    }

    #[test]
    fn a_path_that_exists_is_returned_as_given() {
        let fs = game();
        let path = Path::new("/g/Data/FalloutNV.esm");
        assert_eq!(find_path_ci(&fs, path, A), Some(path.into()));
    }

    #[test]
    fn a_path_is_matched_in_every_part() {
        let fs = game();
        assert_eq!(
            find_path_ci(&fs, Path::new("/G/data/fallout.ini"), A),
            None,
            "the first part after the root has to exist as spelled"
        );
        assert_eq!(
            find_path_ci(&fs, Path::new("/g/DATA/falloutnv.ESM"), A),
            Some("/g/Data/FalloutNV.esm".into())
        );
        assert_eq!(
            find_path_ci(&fs, Path::new("/g/textures/../DATA"), A),
            Some("/g/Textures/../Data".into()),
            "a `..` exists in every folder"
        );
        assert_eq!(find_path_ci(&fs, Path::new("/g/DATA/none"), A), None);
    }

    #[test]
    fn a_path_with_a_step_up_is_found_on_the_disk_as_in_memory() {
        let dir = tempfile::tempdir().unwrap();
        for name in ["Textures", "Data"] {
            std::fs::create_dir(dir.path().join(name)).unwrap();
        }
        let found = find_path_ci(&crate::OsFs, &dir.path().join("Textures/../Data"), A);
        assert_eq!(found, Some(dir.path().join("Textures/../Data")));
    }

    #[test]
    fn a_relative_path_needs_its_first_part_to_exist_as_spelled() {
        let fs = MemFs::new().file("Data/a.esp", 1);
        assert_eq!(
            find_path_ci(&fs, Path::new("Data/A.ESP"), A),
            Some("Data/a.esp".into())
        );
        assert_eq!(find_path_ci(&fs, Path::new("data/a.esp"), A), None);
    }
}
