// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-stage
//! The files that an owner (the base copy, a Mod, the Overwrite folder) gives to a Staging tree.

use std::path::{Path, PathBuf};

/// Every file under `dir` as (original relative path with `/`, full path), sorted; symbolic links are skipped.
fn walk(dir: &Path, prefix: &str, out: &mut Vec<(String, PathBuf)>) {
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .collect();
    entries.sort_by_key(std::fs::DirEntry::file_name);
    for entry in entries {
        let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() {
            walk(&entry.path(), &format!("{name}/"), out);
        } else if kind.is_file() {
            out.push((name, entry.path()));
        }
    }
}

/// Whether a file at `relative` in a Mod folder is not a game file: the `meta.ini` at the top is MO2's metadata,
/// a file ending in `.mohidden` is one MO2 hid (it is not a provider, so the next Mod's file shows), and the
/// `.nvmod` folder at the top holds nvmod's own records of the Mod (the saved FOMOD answers).
#[must_use]
pub fn is_mod_metadata(relative: &str) -> bool {
    let lower = relative.to_lowercase();
    lower == "meta.ini" || lower.ends_with(".mohidden") || lower.starts_with(".nvmod/")
}

/// The game files of a Mod (or Overwrite) folder as (path with `/` as the Mod spells it, full path), sorted,
/// without what [`is_mod_metadata`] names. Symbolic links are skipped.
#[must_use]
pub fn mod_files(dir: &Path) -> Vec<(String, PathBuf)> {
    let mut files = Vec::new();
    walk(dir, "", &mut files);
    files.retain(|(relative, _)| !is_mod_metadata(relative));
    files
}

/// The files an owner gives.
#[derive(Default)]
pub(crate) struct Files {
    /// The owner's folder.
    pub(crate) root: PathBuf,
    /// Each file: the path as the owner spells it with `/`, and the full path when that does not follow from the
    /// folder and the spelling. A full path for every file is a lot of memory.
    pub(crate) list: Vec<(String, Option<PathBuf>)>,
}

impl Files {
    /// Every file under the folder `dir`. One that cannot be read has no files.
    pub(crate) fn under(dir: &Path) -> Self {
        let mut found = Vec::new();
        walk(dir, "", &mut found);
        Self::new(dir, found)
    }

    /// The files `found` below the folder `root`, each with its full path.
    pub(crate) fn new(root: &Path, found: Vec<(String, PathBuf)>) -> Self {
        // A name that is not Unicode text is spelled with this character, and is something else on the disk.
        let odd = |spelling: &str| spelling.contains(char::REPLACEMENT_CHARACTER);
        let list = found.into_iter().map(|(spelling, path)| {
            let path = odd(&spelling).then_some(path);
            (spelling, path)
        });
        Self {
            list: list.collect(),
            root: root.to_path_buf(),
        }
    }

    /// The paths as the owner spells them.
    pub(crate) fn spellings(&self) -> impl Iterator<Item = &str> {
        self.list.iter().map(|(spelling, _)| spelling.as_str())
    }

    /// The files whose spelling is `wanted`, each with its full path.
    pub(crate) fn with_paths(mut self, wanted: &dyn Fn(&str) -> bool) -> Self {
        self.list.retain(|(spelling, _)| wanted(spelling));
        for (spelling, path) in &mut self.list {
            path.get_or_insert_with(|| below(&self.root, spelling));
        }
        self
    }

    /// The files without what [`is_mod_metadata`] names.
    pub(crate) fn of_the_game(self) -> impl Iterator<Item = (String, Option<PathBuf>)> {
        let files = self.list.into_iter();
        files.filter(|(relative, _)| !is_mod_metadata(relative))
    }
}

/// The full path of the file that an owner with the folder `root` spells `spelling`.
pub(crate) fn below(root: &Path, spelling: &str) -> PathBuf {
    let mut path = root.to_path_buf();
    path.extend(spelling.split('/'));
    path
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdata_testkit::{TempDir, write_file};

    #[test]
    fn the_meta_ini_at_the_top_of_a_mod_is_metadata_and_one_deeper_is_not() {
        assert!(is_mod_metadata("meta.ini"));
        assert!(is_mod_metadata("META.INI"));
        assert!(!is_mod_metadata("docs/meta.ini"));
    }

    #[test]
    fn a_file_ending_in_mohidden_is_metadata_in_any_case_and_folder() {
        assert!(is_mod_metadata("meshes/a.nif.mohidden"));
        assert!(is_mod_metadata("A.MOHIDDEN"));
        assert!(!is_mod_metadata("a.mohidden.nif"));
    }

    #[test]
    fn the_nvmod_folder_at_the_top_is_metadata_and_one_deeper_is_not() {
        assert!(is_mod_metadata(".nvmod/fomod.json"));
        assert!(is_mod_metadata(".NVMOD/answers"));
        assert!(!is_mod_metadata("textures/.nvmod/x"));
        assert!(!is_mod_metadata(".nvmodel"));
    }

    #[test]
    fn an_ordinary_path_is_not_metadata() {
        assert!(!is_mod_metadata("meshes/rock.nif"));
        assert!(!is_mod_metadata(""));
    }

    #[test]
    fn a_mods_game_files_are_listed_sorted_without_its_metadata() {
        let dir = TempDir::new("plan-mod-files");
        for p in [
            "b/two.txt",
            "a.txt",
            "meta.ini",
            "b/x.mohidden",
            ".nvmod/k.json",
        ] {
            write_file(dir.path(), p, b"x");
        }
        let names: Vec<String> = mod_files(dir.path()).into_iter().map(|(n, _)| n).collect();
        assert_eq!(names, ["a.txt", "b/two.txt"]);
    }

    #[test]
    fn a_missing_folder_has_no_files() {
        let dir = TempDir::new("plan-missing");
        assert_eq!(mod_files(&dir.path().join("nope")), []);
    }

    #[cfg(unix)]
    #[test]
    fn a_symbolic_link_is_not_a_file_of_the_mod() {
        let dir = TempDir::new("plan-symlink");
        write_file(dir.path(), "real.txt", b"x");
        std::os::unix::fs::symlink(dir.path().join("real.txt"), dir.path().join("link.txt"))
            .expect("link");
        let names: Vec<String> = mod_files(dir.path()).into_iter().map(|(n, _)| n).collect();
        assert_eq!(names, ["real.txt"]);
    }
}
