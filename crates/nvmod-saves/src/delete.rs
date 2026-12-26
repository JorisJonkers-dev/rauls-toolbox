// SPDX-License-Identifier: GPL-3.0-only
//! Saves that the player does not want any more. They are moved to the trash of the Instance with their co-saves, never
//! deleted here; the retention of the Instance (`nvmod-journal`) removes them later, by the milliseconds in the name of
//! their folder.

use crate::{Env, Error, Location, cosave_name, io, save_files};
use nvbase_files::{Kind, move_to};
use std::path::{Path, PathBuf};

/// Which saves went to the trash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeleteReport {
    /// The folder in the trash that holds them now.
    pub trashed_to: PathBuf,
    /// The files that were moved: each save, and its co-save after it.
    pub files: Vec<String>,
}

/// The files that go when the saves `names` of `location` go: each save once, and its co-save after it.
///
/// # Errors
/// `Refused` when no save is named, when one of the names is no save of the folder, or when it cannot be read whole.
pub(crate) fn chosen_on(
    env: &Env<'_>,
    location: &Location,
    names: &[String],
) -> Result<Vec<String>, Error> {
    if names.is_empty() {
        return Err(Error::Refused("no save is named".to_owned()));
    }
    let saves = save_files(env.fs, &location.dir)?;
    let mut files: Vec<String> = Vec::new();
    for name in names {
        if !saves.iter().any(|(save, _)| save == name) {
            return Err(Error::Refused(format!(
                "there is no save `{name}` in {}; nothing was deleted",
                location.dir.display()
            )));
        }
        let partner = cosave_name(name, location.game);
        let has_partner = env
            .fs
            .lstat(&location.dir.join(&partner))
            .is_ok_and(|meta| meta.kind == Kind::File);
        for file in std::iter::once(name.clone()).chain(has_partner.then_some(partner)) {
            if !files.contains(&file) {
                files.push(file);
            }
        }
    }
    Ok(files)
}

/// Move the saves `names` of `location`, each with its co-save, to `folder`, a new folder in the trash.
///
/// # Errors
/// `Refused` as [`chosen_on`], or when the game runs; `Failed` when a move fails (what was moved is put back).
pub(crate) fn delete_on(
    env: &Env<'_>,
    folder: &Path,
    location: &Location,
    names: &[String],
) -> Result<DeleteReport, Error> {
    if let Some(name) = (env.running)() {
        return Err(Error::Refused(format!(
            "the game is running (`{name}`); close it first"
        )));
    }
    let _alone = env.alone_if_there(&location.dir)?;
    let files = chosen_on(env, location, names)?;
    let fs = env.fs;
    if fs.lstat(folder).is_ok() {
        return Err(Error::Refused(format!(
            "{} is in the trash already; nothing was deleted, try again",
            folder.display()
        )));
    }
    fs.create_dir_all(folder)
        .map_err(|e| Error::Failed(io(folder, &e)))?;
    for (at, file) in files.iter().enumerate() {
        let moved = (env.step)("saves-delete").and_then(|()| {
            move_to(fs, &location.dir.join(file), &folder.join(file)).map_err(|e| e.to_string())
        });
        if let Err(why) = moved {
            let left: Vec<String> = files[..at]
                .iter()
                .filter(|file| move_to(fs, &folder.join(file), &location.dir.join(file)).is_err())
                .cloned()
                .collect();
            if left.is_empty() {
                let _ = fs.remove_dir(folder);
                return Err(Error::Failed(format!("{why}; every save is where it was")));
            }
            return Err(Error::Failed(format!(
                "{why}; these files are in {} now: {}",
                folder.display(),
                left.join(", ")
            )));
        }
    }
    Ok(DeleteReport {
        trashed_to: folder.to_path_buf(),
        files,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{at, env};
    use nvbase_files::{FileSystem, MemFs, Op};

    fn saves() -> MemFs {
        MemFs::new()
            .file_bytes("/s/One.fos", b"one")
            .file_bytes("/s/One.nvse", b"co")
            .file_bytes("/s/Two.fos", b"two")
            .file_bytes("/s/other.txt", b"mine")
    }

    fn delete(fs: &MemFs, names: &[&str]) -> Result<DeleteReport, Error> {
        let names: Vec<String> = names.iter().map(|&name| name.to_owned()).collect();
        delete_on(&env(fs), Path::new("/t/1"), &at("/s"), &names)
    }

    fn has(fs: &MemFs, path: &str) -> bool {
        fs.stat(Path::new(path)).is_ok()
    }

    #[test]
    fn a_save_goes_to_the_trash_with_its_cosave_and_nothing_else_does() {
        let fs = saves();
        let report = delete(&fs, &["One.fos", "One.fos"]).unwrap();
        assert_eq!(report.files, ["One.fos", "One.nvse"]);
        assert_eq!(fs.read(Path::new("/t/1/One.fos")).unwrap(), b"one");
        assert_eq!(fs.read(Path::new("/t/1/One.nvse")).unwrap(), b"co");
        assert!(!has(&fs, "/s/One.fos") && !has(&fs, "/s/One.nvse"));
        assert!(has(&fs, "/s/Two.fos") && has(&fs, "/s/other.txt"));
    }

    #[test]
    fn a_name_that_is_no_save_of_the_folder_is_refused_and_nothing_goes() {
        for names in [
            &[][..],
            &["Two.fos", "Gone.fos"],
            &["other.txt"],
            &["../s/Two.fos"],
        ] {
            let fs = saves();
            assert!(matches!(delete(&fs, names), Err(Error::Refused(_))));
            assert!(has(&fs, "/s/Two.fos") && !has(&fs, "/t/1"), "{names:?}");
        }
    }

    #[test]
    fn while_the_game_runs_and_when_the_folder_in_the_trash_is_taken_it_is_refused() {
        let fs = saves();
        let running = || Some("game".to_owned());
        let busy = Env {
            running: &running,
            ..env(&fs)
        };
        let names = ["Two.fos".to_owned()];
        let done = delete_on(&busy, Path::new("/t/1"), &at("/s"), &names);
        assert!(matches!(done, Err(Error::Refused(why)) if why.contains("close it first")));
        let fs = saves().file_bytes("/t/1/Two.fos", b"an older one");
        assert!(matches!(delete(&fs, &["Two.fos"]), Err(Error::Refused(_))));
        assert_eq!(fs.read(Path::new("/t/1/Two.fos")).unwrap(), b"an older one");
    }

    #[test]
    fn a_move_that_fails_puts_back_what_was_moved() {
        let fs = saves().fail(Op::Rename, "/t/1/Two.fos");
        let Err(Error::Failed(why)) = delete(&fs, &["One.fos", "Two.fos"]) else {
            panic!("it did not fail");
        };
        assert!(why.ends_with("every save is where it was"), "{why}");
        for file in ["/s/One.fos", "/s/One.nvse", "/s/Two.fos"] {
            assert!(has(&fs, file), "{file}");
        }
        assert!(!has(&fs, "/t/1"));
    }
}
