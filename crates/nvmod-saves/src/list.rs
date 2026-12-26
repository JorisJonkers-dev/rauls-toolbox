// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-saves
//! `saves list`: the saves of a folder with the plugin count from the header.

use crate::check::read_header;
use crate::{Error, cosave_name, save_files};
use nvbase_files::{FileSystem, Kind};
use nvmod_instance::Game;
use serde::Serialize;
use std::path::Path;

/// One save as `list` shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SaveInfo {
    /// The file name.
    pub name: String,
    /// Size in bytes.
    pub size: u64,
    /// Modification time, Unix seconds.
    pub modified: Option<i64>,
    /// `ok`, or `unreadable` when the header could not be read.
    pub status: &'static str,
    /// Why the header could not be read.
    pub problem: Option<String>,
    /// The number of plugins in the save's list.
    pub plugins: Option<usize>,
    /// The player's name.
    pub player: Option<String>,
    /// Whether the co-save of the script extender is next to it: `.nvse`, or `.fose` for Fallout 3.
    pub cosave: bool,
}

/// The saves of `game` in `dir`, sorted by name. A save whose header cannot be read is listed as `unreadable`. The modification
/// time is not known to the file system trait: it is `None` here and filled in by the caller.
///
/// # Errors
/// The folder is there and cannot be read whole.
pub(crate) fn list_on(fs: &dyn FileSystem, dir: &Path, game: Game) -> Result<Vec<SaveInfo>, Error> {
    let saves = save_files(fs, dir)?
        .into_iter()
        .map(|(name, path)| {
            let (status, problem, plugins, player) = match read_header(fs, &path) {
                Ok(h) => ("ok", None, Some(h.plugins.len()), Some(h.player)),
                Err(e) => ("unreadable", Some(e.to_string()), None, None),
            };
            SaveInfo {
                size: fs.stat(&path).map_or(0, |m| m.len),
                modified: None,
                cosave: fs
                    .stat(&dir.join(cosave_name(&name, game)))
                    .is_ok_and(|m| m.kind == Kind::File),
                name,
                status,
                problem,
                plugins,
                player,
            }
        })
        .collect();
    Ok(saves)
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvbase_files::MemFs;
    use nvdata_testkit::SaveBuilder;

    fn list_on(fs: &MemFs, dir: &Path) -> Result<Vec<SaveInfo>, Error> {
        super::list_on(fs, dir, Game::NewVegas)
    }

    #[test]
    fn a_readable_save_shows_its_size_player_and_plugin_count() {
        let bytes = SaveBuilder::new(3).plugins(&["A.esm", "B.esp"]).build();
        let fs = MemFs::new().file_bytes("/s/Save 3.fos", bytes.clone());
        let got = list_on(&fs, Path::new("/s")).unwrap();
        assert_eq!(
            got,
            [SaveInfo {
                name: "Save 3.fos".to_owned(),
                size: bytes.len() as u64,
                modified: None,
                status: "ok",
                problem: None,
                plugins: Some(2),
                player: Some("Courier".to_owned()),
                cosave: false,
            }]
        );
    }

    #[test]
    fn a_save_with_a_damaged_header_is_listed_as_unreadable_with_its_size() {
        let fs = MemFs::new().file_bytes("/s/Cut.fos", "FO3SAVEGAME");
        let got = list_on(&fs, Path::new("/s")).unwrap();
        assert_eq!(got.len(), 1);
        assert_eq!((got[0].status, got[0].size), ("unreadable", 11));
        assert!(got[0].problem.is_some());
        assert_eq!((got[0].plugins, got[0].player.clone()), (None, None));
    }

    #[test]
    fn the_cosave_is_seen_only_when_it_is_a_file_next_to_the_save() {
        let fs = MemFs::new()
            .file("/s/A.fos", 1)
            .file("/s/A.nvse", 1)
            .file("/s/B.fos", 1)
            .dir("/s/C.nvse")
            .file("/s/C.fos", 1)
            .file("/t/B.nvse", 1);
        let of_fallout_3 = super::list_on(&fs, Path::new("/s"), Game::Fallout3).unwrap();
        assert!(of_fallout_3.iter().all(|save| !save.cosave));
        let got: Vec<(String, bool)> = list_on(&fs, Path::new("/s"))
            .unwrap()
            .into_iter()
            .map(|s| (s.name, s.cosave))
            .collect();
        assert_eq!(
            got,
            [
                ("A.fos".to_owned(), true),
                ("B.fos".to_owned(), false),
                ("C.fos".to_owned(), false)
            ]
        );
    }

    #[test]
    fn saves_are_listed_by_name_and_other_files_are_not_listed() {
        let fs = MemFs::new()
            .file("/s/b.fos", 1)
            .file("/s/a.fos", 1)
            .file("/s/notes.txt", 1);
        let names: Vec<String> = list_on(&fs, Path::new("/s"))
            .unwrap()
            .into_iter()
            .map(|s| s.name)
            .collect();
        assert_eq!(names, ["a.fos", "b.fos"]);
    }

    #[test]
    fn a_folder_that_is_not_there_lists_nothing() {
        let got = list_on(&MemFs::new(), Path::new("/none")).unwrap();
        assert_eq!(got.len(), 0);
    }

    #[test]
    fn a_folder_that_cannot_be_read_whole_is_not_shown_as_empty() {
        let saves = || MemFs::new().file("/s/a.fos", 1).file("/s/b.fos", 1);
        for fs in [saves().unreadable("/s"), saves().bad_entry("/s/b.fos")] {
            let got = list_on(&fs, Path::new("/s"));
            assert!(
                matches!(&got, Err(Error::Refused(why)) if why.starts_with("/s: ")),
                "{got:?}"
            );
        }
    }
}
