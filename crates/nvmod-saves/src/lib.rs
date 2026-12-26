// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-saves
//! Saves are never damaged (requirement R4). The save folder of a profile is its own `saves/` with
//! `LocalSaves=true`, else `Saves` in the folder of the game in the prefix's `My Games`. This crate lists the saves (the header read is
//! bounded and read only), backs the folder up with a manifest of hashes, restores a backup byte for byte,
//! transfers saves between profiles with their co-saves (`.nvse`, or `.fose` for Fallout 3), checks the plugin list of each save against the
//! profile, moves saves to the trash, and guards the folders across a run. It reads and writes only the save folders,
//! `.nvmod/saves-backup/` and `.nvmod/trash/saves/` (and the profile's `plugins.txt`, which `check` reads).
#![forbid(unsafe_code)]

mod backup;
mod check;
mod delete;
mod guard;
mod list;
mod os;
mod transfer;

use nvbase_files::{FileSystem, Kind};
use nvmod_instance::{Game, values};
use nvmod_profile::Target;
use std::path::{Path, PathBuf};

pub use backup::{BackupReport, KeptBackup, RestoreReport};
pub use check::{CheckReport, SaveCheck};
pub use delete::DeleteReport;
pub use guard::{Change, Guard, GuardReport};
pub use list::SaveInfo;
pub use os::{
    backup, backups, check, checksums, chosen, delete, find_backup, list, locate, restore, transfer,
};
pub use transfer::TransferReport;

/// Why a command did nothing (or stopped).
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    /// Refused before anything was changed (exit code 2).
    Refused(String),
    /// A backup does not match its manifest (exit code 3); nothing was changed.
    Corrupt(String),
    /// A step failed and what was started has been removed (exit code 4).
    Failed(String),
}

/// Where the saves of a profile are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Location {
    /// The save folder (it may not exist yet).
    pub dir: PathBuf,
    /// True when it is the profile's own `saves/` folder (`LocalSaves=true`).
    pub local: bool,
    /// The game that the saves are of.
    pub game: Game,
}

/// What the effects of this crate go through: the file system, the safe point between sub-steps, the check for a
/// running game and the resolution of a folder to its real path. `os.rs` makes the real one; a test passes fakes.
pub(crate) struct Env<'a> {
    pub fs: &'a dyn FileSystem,
    /// Called between sub-steps of a writing step, with the step's name; an `Err` stops the step.
    pub step: &'a dyn Fn(&str) -> Result<(), String>,
    /// The command line of a running game, if one holds the Instance.
    pub running: &'a dyn Fn() -> Option<String>,
    /// The real path of a folder (links resolved), when it can be found.
    pub canonical: &'a dyn Fn(&Path) -> Option<PathBuf>,
    /// Takes a save folder for one command. Two Instances can keep their saves in one folder, and the lock of an Instance
    /// says nothing about the other.
    pub alone: &'a dyn Fn(&Path) -> Result<Alone, Error>,
}

/// A save folder that one command has for itself, until this is dropped (`None` in memory, where nobody else is).
pub(crate) type Alone = Option<nvbase_files::SystemLock>;

impl Env<'_> {
    /// Takes the save folder `dir` to read from it. One that is not there needs no lock.
    pub fn alone_if_there(&self, dir: &Path) -> Result<Alone, Error> {
        if is_missing(self.fs, dir) {
            return Ok(None);
        }
        (self.alone)(dir)
    }
}

/// The save folder of the profile `profile`, whose folder is `profile_dir` and `exists`: its `saves/` with local
/// saves on, else `Saves` under the `My Games` folder of the prefix.
///
/// # Errors
/// `Refused` when the profile does not exist, or it uses the shared folder and no prefix was found.
pub(crate) fn decide_location(
    profile: &str,
    profile_dir: &Path,
    exists: bool,
    local_saves: bool,
    my_games: Option<&Path>,
    game: Game,
) -> Result<Location, Error> {
    if !exists {
        return Err(Error::Refused(format!(
            "the Instance has no profile `{profile}`"
        )));
    }
    if local_saves {
        return Ok(Location {
            dir: profile_dir.join("saves"),
            local: true,
            game,
        });
    }
    let my_games = my_games.ok_or_else(|| {
        Error::Refused(format!(
            "profile `{profile}` keeps its saves in the prefix, and no prefix was found (give --prefix)"
        ))
    })?;
    Ok(Location {
        dir: my_games.join("Saves"),
        local: false,
        game,
    })
}

/// The `Saves` folder the prefix of `target` keeps.
pub(crate) fn shared_saves(target: &Target) -> PathBuf {
    target.my_games.join("Saves")
}

pub(crate) fn io(path: &Path, e: &std::io::Error) -> String {
    format!("{}: {e}", path.display())
}

/// Whether there is nothing at `path`. Something that cannot be looked at is there: what it holds is not known.
pub(crate) fn is_missing(fs: &dyn FileSystem, path: &Path) -> bool {
    matches!(fs.stat(path), Err(e) if e.kind() == std::io::ErrorKind::NotFound)
}

/// What is directly in a save folder (nothing in one that is not there).
///
/// # Errors
/// The folder cannot be read whole.
pub(crate) fn entries_of(
    fs: &dyn FileSystem,
    dir: &Path,
) -> Result<Vec<nvbase_files::DirEntry>, Error> {
    if is_missing(fs, dir) {
        return Ok(Vec::new());
    }
    fs.list(dir)
        .and_then(|entries| entries.into_iter().collect())
        .map_err(|e| {
            Error::Refused(format!(
                "{}; the save folder cannot be read whole",
                io(dir, &e)
            ))
        })
}

/// Whether the name of `file` is that of a save.
pub(crate) fn is_save(file: &Path) -> bool {
    file.extension()
        .is_some_and(|x| x.eq_ignore_ascii_case("fos"))
}

/// The `.fos` saves of a folder, sorted by name (a folder that is not there has none). Links are skipped.
///
/// # Errors
/// The folder cannot be read whole.
pub(crate) fn save_files(fs: &dyn FileSystem, dir: &Path) -> Result<Vec<(String, PathBuf)>, Error> {
    let mut out = Vec::new();
    for entry in entries_of(fs, dir)? {
        if entry.kind == Kind::File && is_save(Path::new(&entry.name)) {
            out.push((
                entry.name.to_string_lossy().into_owned(),
                dir.join(&entry.name),
            ));
        }
    }
    out.sort();
    Ok(out)
}

/// The name of the co-save of `save`, which the script extender of `game` writes beside it (`X.fos` has `X.nvse`, or
/// `X.fose` in Fallout 3).
pub(crate) fn cosave_name(save: &str, game: Game) -> String {
    let stem = Path::new(save)
        .file_stem()
        .map_or_else(|| save.to_owned(), |s| s.to_string_lossy().into_owned());
    format!("{stem}.{}", values(game).extender.save_ending)
}

/// The size and SHA-256 of the file at `path`.
pub(crate) fn hash_file(fs: &dyn FileSystem, path: &Path) -> Result<(u64, String), String> {
    let bytes = fs.read(path).map_err(|e| io(path, &e))?;
    Ok((
        bytes.len() as u64,
        nvbase_digest::Sha256::of(&bytes).to_hex(),
    ))
}

/// Copy `from` to `to` through a temporary file in the same folder and a rename, and give the size and SHA-256 of
/// what is at `to` afterwards.
pub(crate) fn copy_atomic(
    fs: &dyn FileSystem,
    from: &Path,
    to: &Path,
) -> Result<(u64, String), String> {
    let bytes = fs.read(from).map_err(|e| io(from, &e))?;
    nvbase_files::Atomic::new()
        .write(fs, to, &bytes)
        .map_err(|e| io(e.path(), e.io()))?;
    hash_file(fs, to)
}

#[cfg(test)]
pub(crate) mod testing {
    use super::{Alone, Env, Error, Game, Location};
    use nvbase_files::MemFs;
    use std::path::{Path, PathBuf};

    #[allow(clippy::unnecessary_wraps)]
    pub fn ok_step(_: &str) -> Result<(), String> {
        Ok(())
    }

    pub fn no_game() -> Option<String> {
        None
    }

    #[allow(clippy::unnecessary_wraps)]
    pub fn same(path: &Path) -> Option<PathBuf> {
        Some(path.to_path_buf())
    }

    #[allow(clippy::unnecessary_wraps)]
    pub fn nobody_else(_: &Path) -> Result<Alone, Error> {
        Ok(None)
    }

    pub fn env(fs: &MemFs) -> Env<'_> {
        Env {
            fs,
            step: &ok_step,
            running: &no_game,
            canonical: &same,
            alone: &nobody_else,
        }
    }

    pub fn at(dir: &str) -> Location {
        Location {
            dir: PathBuf::from(dir),
            local: true,
            game: Game::NewVegas,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::testing::env;
    use super::*;
    use nvbase_files::{MemFs, Op};

    fn decide_location(
        profile: &str,
        profile_dir: &Path,
        exists: bool,
        local_saves: bool,
        my_games: Option<&Path>,
    ) -> Result<Location, Error> {
        let game = Game::NewVegas;
        super::decide_location(profile, profile_dir, exists, local_saves, my_games, game)
    }

    #[test]
    fn a_missing_profile_is_refused_before_anything_else() {
        let why = decide_location("A", Path::new("/p/A"), false, true, None).unwrap_err();
        assert_eq!(
            why,
            Error::Refused("the Instance has no profile `A`".to_owned())
        );
    }

    #[test]
    fn local_saves_live_in_the_profile_whether_or_not_a_prefix_is_known() {
        for my_games in [None, Some(Path::new("/pfx/My Games"))] {
            let got = decide_location("A", Path::new("/p/A"), true, true, my_games).unwrap();
            assert_eq!(
                got,
                Location {
                    dir: PathBuf::from("/p/A/saves"),
                    local: true,
                    game: Game::NewVegas,
                }
            );
        }
    }

    #[test]
    fn shared_saves_live_under_the_prefix_my_games_folder() {
        let got = decide_location(
            "A",
            Path::new("/p/A"),
            true,
            false,
            Some(Path::new("/pfx/MG")),
        )
        .unwrap();
        assert_eq!(
            got,
            Location {
                dir: PathBuf::from("/pfx/MG/Saves"),
                local: false,
                game: Game::NewVegas,
            }
        );
    }

    #[test]
    fn shared_saves_without_a_prefix_are_refused_naming_the_profile_and_the_flag() {
        let Err(Error::Refused(why)) = decide_location("A", Path::new("/p/A"), true, false, None)
        else {
            panic!("not refused");
        };
        assert!(why.contains("`A`") && why.contains("--prefix"), "{why}");
    }

    #[test]
    fn the_shared_folder_of_a_target_is_saves_under_my_games() {
        let target = Target::new("/r".into(), "/r/MG".into(), "/r/AD".into());
        assert_eq!(shared_saves(&target), Path::new("/r/MG/Saves"));
    }

    #[test]
    fn saves_are_the_fos_files_of_a_folder_sorted_and_without_regard_to_case() {
        let fs = MemFs::new()
            .file("/s/b.fos", 1)
            .file("/s/A.FOS", 1)
            .file("/s/a.nvse", 1)
            .file("/s/fos", 1)
            .dir("/s/d.fos")
            .link("/s/l.fos", "/s/b.fos");
        let names: Vec<String> = save_files(&fs, Path::new("/s"))
            .unwrap()
            .into_iter()
            .map(|(n, _)| n)
            .collect();
        assert_eq!(names, ["A.FOS", "b.fos"]);
    }

    #[test]
    fn a_save_is_paired_with_its_path_in_the_folder() {
        let fs = MemFs::new().file("/s/x.fos", 1);
        assert_eq!(
            save_files(&fs, Path::new("/s")).unwrap(),
            [("x.fos".to_owned(), PathBuf::from("/s/x.fos"))]
        );
    }

    #[test]
    fn a_folder_that_is_not_there_has_no_saves() {
        assert_eq!(
            save_files(&MemFs::new(), Path::new("/none")).unwrap().len(),
            0
        );
    }

    #[test]
    fn a_folder_that_cannot_be_read_whole_is_not_a_folder_without_saves() {
        let saves = || MemFs::new().file("/s/a.fos", 1).file("/s/b.fos", 1);
        for fs in [saves().unreadable("/s"), saves().bad_entry("/s/b.fos")] {
            let Err(Error::Refused(why)) = save_files(&fs, Path::new("/s")) else {
                panic!("not refused");
            };
            assert!(why.starts_with("/s: "), "{why}");
        }
    }

    #[test]
    fn the_cosave_replaces_the_extension_and_keeps_the_rest_of_the_name() {
        assert_eq!(cosave_name("Save 1.fos", Game::NewVegas), "Save 1.nvse");
        assert_eq!(cosave_name("a.b.fos", Game::NewVegas), "a.b.nvse");
        assert_eq!(cosave_name("noext", Game::NewVegas), "noext.nvse");
        assert_eq!(cosave_name("a.b.fos", Game::Fallout3), "a.b.fose");
    }

    #[test]
    fn the_hash_of_a_file_is_its_size_and_sha256() {
        let fs = MemFs::new().file_bytes("/f", "abc");
        assert_eq!(
            hash_file(&fs, Path::new("/f")).unwrap(),
            (
                3,
                "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".to_owned()
            )
        );
    }

    #[test]
    fn a_file_that_cannot_be_read_is_an_error_naming_it() {
        let why = hash_file(&MemFs::new(), Path::new("/none")).unwrap_err();
        assert!(why.starts_with("/none: "), "{why}");
    }

    #[test]
    fn a_copy_makes_the_folder_and_leaves_no_temporary_file() {
        let fs = MemFs::new().file_bytes("/a/x", "abc");
        let (size, sha) = copy_atomic(&fs, Path::new("/a/x"), Path::new("/b/c/y")).unwrap();
        assert_eq!(fs.content("/b/c/y").unwrap(), b"abc");
        assert_eq!(size, 3);
        assert_eq!(sha, hash_file(&fs, Path::new("/a/x")).unwrap().1);
        assert!(
            fs.paths()
                .iter()
                .all(|p| !p.to_string_lossy().ends_with(".tmp"))
        );
    }

    #[test]
    fn a_copy_of_a_file_that_is_not_there_is_an_error_naming_the_source() {
        let fs = MemFs::new();
        let why = copy_atomic(&fs, Path::new("/a/x"), Path::new("/b/y")).unwrap_err();
        assert!(why.starts_with("/a/x: "), "{why}");
        assert_eq!(fs.paths().len(), 0);
    }

    #[test]
    fn a_copy_that_cannot_rename_keeps_the_old_target_and_names_it() {
        let fs = MemFs::new()
            .file_bytes("/a/x", "new")
            .file_bytes("/b/y", "old")
            .fail(Op::Rename, "/b/y");
        let why = copy_atomic(&fs, Path::new("/a/x"), Path::new("/b/y")).unwrap_err();
        assert!(why.starts_with("/b/y: "), "{why}");
        assert_eq!(fs.content("/b/y").unwrap(), b"old");
        assert_eq!(fs.paths().len(), 2);
    }

    #[test]
    fn the_test_environment_never_stops_a_step_and_finds_no_game() {
        let fs = MemFs::new();
        let e = env(&fs);
        assert!((e.step)("any").is_ok());
        assert!((e.running)().is_none());
        assert_eq!((e.canonical)(Path::new("/x")), Some(PathBuf::from("/x")));
    }
}
