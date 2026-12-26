// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-saves
//! `saves check`: the warning of MO2's Saves tab, a save made with a plugin the profile does not have active.

use crate::{Error, Location, save_files};
use nvbase_files::{CaseFold, FileSystem, Want, find_ci};
use nvdata_fos::savegame;
use nvdata_loadorder::pluginlist::parse_plugin_list;
use nvdata_vfs::limited::MAX_TEXT_FILE;
use nvmod_instance::{Game, values};
use serde::Serialize;
use std::path::Path;

/// The result for one save.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SaveCheck {
    /// The file name.
    pub name: String,
    /// `ok`, `missing-plugins` or `unreadable`.
    pub status: &'static str,
    /// The plugins of the save that the profile has not active (in the save's order).
    pub missing: Vec<String>,
    /// Why the header could not be read.
    pub problem: Option<String>,
}

/// What `check` found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CheckReport {
    /// The profile.
    pub profile: String,
    /// The save folder that was checked.
    pub dir: String,
    /// Number of active plugins of the profile.
    pub active: usize,
    /// Every save.
    pub saves: Vec<SaveCheck>,
    /// True when every save is `ok`.
    pub clean: bool,
}

/// The plugins that count as active: those of `plugins.txt` in lower case, and the main file of the game, which is always
/// active (it is last, and is not counted by [`active_count`]).
fn active_set(plugins_txt: &[u8], game: Game) -> Vec<String> {
    let mut active: Vec<String> = parse_plugin_list(plugins_txt)
        .into_iter()
        .map(|n| n.to_ascii_lowercase())
        .collect();
    active.push(values(game).main_file.to_ascii_lowercase());
    active
}

/// The plugins of a save that are not in `active` (lower case), in the save's order.
fn missing_plugins(plugins: Vec<String>, active: &[String]) -> Vec<String> {
    plugins
        .into_iter()
        .filter(|p| !active.contains(&p.to_ascii_lowercase()))
        .collect()
}

/// The verdict on one save, from what its header says.
fn judge(
    name: String,
    header: Result<savegame::SaveHeader, savegame::SaveError>,
    active: &[String],
) -> SaveCheck {
    match header {
        Err(e) => SaveCheck {
            name,
            status: "unreadable",
            missing: Vec::new(),
            problem: Some(e.to_string()),
        },
        Ok(h) => {
            let missing = missing_plugins(h.plugins, active);
            SaveCheck {
                name,
                status: if missing.is_empty() {
                    "ok"
                } else {
                    "missing-plugins"
                },
                missing,
                problem: None,
            }
        }
    }
}

/// The header of the save file at `path`: at most the first [`savegame::MAX_READ`] bytes are read.
pub(crate) fn read_header(
    fs: &dyn FileSystem,
    path: &Path,
) -> Result<savegame::SaveHeader, savegame::SaveError> {
    let bytes = fs
        .read_prefix(path, savegame::MAX_READ)
        .map_err(|e| savegame::SaveError::Io(format!("{}: {e}", path.display())))?;
    savegame::parse(&bytes)
}

/// Check every save of `location` against the active plugins of `profile` (`plugins.txt` in `profile_dir`;
/// the main file of the game is always active). Plugin names are compared without regard to case.
///
/// # Errors
/// `Refused` when the profile has no `plugins.txt`, or it is too large to read.
pub(crate) fn check_on(
    fs: &dyn FileSystem,
    profile: &str,
    profile_dir: &Path,
    location: &Location,
) -> Result<CheckReport, Error> {
    let path = find_ci(fs, profile_dir, "plugins.txt", Want::Any, CaseFold::Ascii)
        .ok_or_else(|| Error::Refused(format!("profile `{profile}` has no plugins.txt")))?;
    let bytes = fs
        .read_prefix(&path, MAX_TEXT_FILE + 1)
        .map_err(|e| Error::Refused(format!("{}: {e}", path.display())))?;
    if bytes.len() as u64 > MAX_TEXT_FILE {
        return Err(Error::Refused(format!(
            "{}: larger than {MAX_TEXT_FILE} bytes",
            path.display()
        )));
    }
    let active = active_set(&bytes, location.game);
    let saves: Vec<SaveCheck> = save_files(fs, &location.dir)?
        .into_iter()
        .map(|(name, file)| judge(name, read_header(fs, &file), &active))
        .collect();
    Ok(CheckReport {
        profile: profile.to_owned(),
        dir: location.dir.display().to_string(),
        active: active.len() - 1,
        clean: saves.iter().all(|s| s.status == "ok"),
        saves,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::at;
    use nvbase_files::{MemFs, Op};
    use nvdata_testkit::SaveBuilder;

    fn save(plugins: &[&str]) -> Vec<u8> {
        SaveBuilder::new(1).plugins(plugins).build()
    }

    fn strings(list: &[&str]) -> Vec<String> {
        list.iter().map(ToString::to_string).collect()
    }

    fn run(fs: &MemFs) -> Result<CheckReport, Error> {
        check_on(fs, "A", Path::new("/p/A"), &at("/s"))
    }

    fn by_name<'a>(report: &'a CheckReport, name: &str) -> &'a SaveCheck {
        report.saves.iter().find(|s| s.name == name).unwrap()
    }

    #[test]
    fn the_active_plugins_are_lower_case_and_the_game_master_is_always_among_them() {
        let active = active_set(
            b"# c\r\n*Starred.ESP\r\n  Padded.esp  \r\n\r\n",
            Game::NewVegas,
        );
        assert_eq!(active, ["starred.esp", "padded.esp", "falloutnv.esm"]);
        assert_eq!(active_set(b"", Game::NewVegas), ["falloutnv.esm"]);
        assert_eq!(active_set(b"", Game::Fallout3), ["fallout3.esm"]);
    }

    #[test]
    fn the_missing_plugins_keep_their_spelling_and_the_order_of_the_save() {
        let active = strings(&["a.esp", "falloutnv.esm"]);
        let missing = missing_plugins(
            strings(&["Z.esp", "A.ESP", "FalloutNV.esm", "B.esm"]),
            &active,
        );
        assert_eq!(missing, ["Z.esp", "B.esm"]);
        assert_eq!(missing_plugins(Vec::new(), &active), Vec::<String>::new());
    }

    #[test]
    fn a_save_with_all_its_plugins_active_is_ok() {
        let header = savegame::parse(&save(&["FalloutNV.esm", "A.esp"]));
        let got = judge(
            "s.fos".to_owned(),
            header,
            &strings(&["a.esp", "falloutnv.esm"]),
        );
        assert_eq!(
            got,
            SaveCheck {
                name: "s.fos".to_owned(),
                status: "ok",
                missing: Vec::new(),
                problem: None
            }
        );
    }

    #[test]
    fn a_save_with_a_plugin_that_is_not_active_says_which() {
        let header = savegame::parse(&save(&["Gone.esp"]));
        let got = judge("s.fos".to_owned(), header, &strings(&["falloutnv.esm"]));
        assert_eq!(
            (got.status, got.missing, got.problem),
            ("missing-plugins", strings(&["Gone.esp"]), None)
        );
    }

    #[test]
    fn a_save_whose_header_cannot_be_read_is_unreadable_with_the_reason() {
        let got = judge("s.fos".to_owned(), savegame::parse(b"nonsense"), &[]);
        assert_eq!(got.status, "unreadable");
        assert_eq!(got.missing.len(), 0);
        assert!(got.problem.is_some());
    }

    #[test]
    fn a_header_that_cannot_be_read_from_the_file_system_names_the_file() {
        let fs = MemFs::new();
        let Err(savegame::SaveError::Io(why)) = read_header(&fs, Path::new("/s/x.fos")) else {
            panic!("not an io error");
        };
        assert!(why.starts_with("/s/x.fos: "), "{why}");
    }

    #[test]
    fn a_header_is_read_from_the_start_of_a_file_with_more_after_it() {
        let mut bytes = save(&["A.esp"]);
        bytes.extend_from_slice(&[7; 100]);
        let fs = MemFs::new().file_bytes("/s/x.fos", bytes);
        assert_eq!(
            read_header(&fs, Path::new("/s/x.fos")).unwrap().plugins,
            ["A.esp"]
        );
    }

    #[test]
    fn a_profile_without_a_plugin_list_is_refused_naming_it() {
        let fs = MemFs::new().dir("/p/A").file("/s/x.fos", 1);
        let Err(Error::Refused(why)) = run(&fs) else {
            panic!("not refused");
        };
        assert_eq!(why, "profile `A` has no plugins.txt");
    }

    #[test]
    fn the_plugin_list_is_found_whatever_its_case() {
        let fs = MemFs::new().file_bytes("/p/A/Plugins.TXT", "a.esp\r\n");
        assert_eq!(run(&fs).unwrap().active, 1);
    }

    #[test]
    fn a_plugin_list_that_cannot_be_read_is_refused_naming_the_file() {
        let fs = MemFs::new()
            .file_bytes("/p/A/plugins.txt", "a")
            .fail(Op::Read, "/p/A/plugins.txt");
        let Err(Error::Refused(why)) = run(&fs) else {
            panic!("not refused");
        };
        // The file is named with `Path::display`, so its path is built with `join`, not written with `/`.
        let list = Path::new("/p/A").join("plugins.txt");
        assert!(why.starts_with(&format!("{}: ", list.display())), "{why}");
    }

    #[test]
    fn saves_that_cannot_be_listed_are_not_called_clean() {
        let fs = MemFs::new()
            .file_bytes("/p/A/plugins.txt", "a.esp\r\n")
            .file("/s/x.fos", 1)
            .unreadable("/s");
        let Err(Error::Refused(why)) = run(&fs) else {
            panic!("not refused");
        };
        assert!(why.starts_with("/s: "), "{why}");
    }

    #[test]
    fn a_plugin_list_over_the_size_limit_is_refused() {
        let fs = MemFs::new().file("/p/A/plugins.txt", MAX_TEXT_FILE + 1);
        let Err(Error::Refused(why)) = run(&fs) else {
            panic!("not refused");
        };
        assert!(why.contains("larger than"), "{why}");
        let fits = MemFs::new().file("/p/A/plugins.txt", MAX_TEXT_FILE);
        assert!(run(&fits).is_ok());
    }

    #[test]
    fn a_folder_of_good_saves_is_clean_and_counts_the_active_plugins_without_the_game_master() {
        let fs = MemFs::new()
            .file_bytes("/p/A/plugins.txt", "Active.esp\r\n")
            .file_bytes("/s/Fine.fos", save(&["FalloutNV.esm", "ACTIVE.esp"]));
        let report = run(&fs).unwrap();
        assert!(report.clean);
        assert_eq!(
            (report.profile.as_str(), report.dir.as_str(), report.active),
            ("A", "/s", 1)
        );
        assert_eq!(by_name(&report, "Fine.fos").status, "ok");
    }

    #[test]
    fn one_bad_save_makes_the_report_unclean_and_the_others_keep_their_verdict() {
        let fs = MemFs::new()
            .file_bytes("/p/A/plugins.txt", "Active.esp\r\n")
            .file_bytes("/s/Fine.fos", save(&["Active.esp"]))
            .file_bytes(
                "/s/Broken.fos",
                save(&["Gone.esp", "Active.esp", "Also.esm"]),
            )
            .file_bytes("/s/Cut.fos", "FO3SAVEGAME");
        let report = run(&fs).unwrap();
        assert!(!report.clean);
        assert_eq!(by_name(&report, "Fine.fos").status, "ok");
        assert_eq!(
            by_name(&report, "Broken.fos").missing,
            ["Gone.esp", "Also.esm"]
        );
        assert_eq!(by_name(&report, "Cut.fos").status, "unreadable");
        let names: Vec<&str> = report.saves.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, ["Broken.fos", "Cut.fos", "Fine.fos"]);
    }

    #[test]
    fn a_profile_with_no_saves_is_clean() {
        let fs = MemFs::new().file_bytes("/p/A/plugins.txt", "a.esp");
        let report = run(&fs).unwrap();
        assert!(report.clean && report.saves.is_empty());
    }
}
