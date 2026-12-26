// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-profile
//! Where the game looks for its INIs, saves and plugin lists: found by reading the prefix layout, never hard
//! coded. On Linux that is a Proton or Wine prefix; the Windows backend builds a [`Target`] from the real folders
//! with [`Target::new`] and the rest of the crate does not change.

use nvmod_instance::{Game, values};
use std::path::{Path, PathBuf};

/// The two folders profile files are placed in, and the root nothing may be written outside of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    /// The prefix as named (the root under which `raul profile apply` may write).
    pub root: PathBuf,
    /// The folder of the game in `Documents/My Games`, such as `FalloutNV`: the game INIs and the save folder.
    pub my_games: PathBuf,
    /// The folder of the game in `AppData/Local`, with the same name: `plugins.txt` and `loadorder.txt`.
    pub app_data: PathBuf,
}

impl Target {
    /// A target from folders the caller has already found (the Windows backend).
    #[must_use]
    pub fn new(root: PathBuf, my_games: PathBuf, app_data: PathBuf) -> Target {
        Target {
            root,
            my_games,
            app_data,
        }
    }

    /// Find the folders of `game` in the prefix `dir`: Proton keeps the Wine prefix in `pfx` (`dir` may name either), the
    /// user is `steamuser` (else the one user folder that is not `Public`). The game folders themselves are made
    /// by the first apply when they are missing.
    ///
    /// # Errors
    /// A reason, when `dir` holds no `drive_c/users` or no user folder.
    pub fn from_prefix(dir: &Path, game: Game) -> Result<Target, String> {
        let wine = [dir.join("pfx"), dir.to_path_buf()]
            .into_iter()
            .find(|c| c.join("drive_c").join("users").is_dir())
            .ok_or_else(|| {
                format!(
                    "{} is not a Wine or Proton prefix (no drive_c/users, also not under pfx)",
                    dir.display()
                )
            })?;
        let users = wine.join("drive_c").join("users");
        let user = if users.join("steamuser").is_dir() {
            users.join("steamuser")
        } else {
            let mut names: Vec<PathBuf> = std::fs::read_dir(&users)
                .into_iter()
                .flatten()
                .flatten()
                .filter(|e| e.path().is_dir())
                .filter(|e| {
                    let n = e.file_name().to_string_lossy().to_ascii_lowercase();
                    !["public", "default", "default user", "all users"].contains(&n.as_str())
                })
                .map(|e| e.path())
                .collect();
            names.sort();
            names
                .into_iter()
                .next()
                .ok_or_else(|| format!("{} has no user folder", users.display()))?
        };
        let own = values(game).user_folder;
        Ok(Target {
            root: dir.to_path_buf(),
            my_games: user.join("Documents").join("My Games").join(own),
            app_data: user.join("AppData").join("Local").join(own),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdata_testkit::TempDir;
    use std::fs;

    fn users(dir: &Path, names: &[&str]) {
        for n in names {
            fs::create_dir_all(dir.join("drive_c/users").join(n)).unwrap();
        }
    }

    #[test]
    fn a_target_keeps_the_three_folders_it_was_given() {
        let t = Target::new("/r".into(), "/g".into(), "/a".into());
        assert_eq!(
            (t.root, t.my_games, t.app_data),
            ("/r".into(), "/g".into(), "/a".into())
        );
    }

    #[test]
    fn a_proton_prefix_under_pfx_is_found_with_the_steam_user() {
        let dir = TempDir::new("target-pfx");
        users(&dir.path().join("pfx"), &["steamuser", "public"]);
        let t = Target::from_prefix(dir.path(), Game::NewVegas).unwrap();
        let user = dir.path().join("pfx/drive_c/users/steamuser");
        assert_eq!(t.root, dir.path());
        assert_eq!(t.my_games, user.join("Documents/My Games/FalloutNV"));
        assert_eq!(t.app_data, user.join("AppData/Local/FalloutNV"));
        let other = Target::from_prefix(dir.path(), Game::Fallout3).unwrap();
        assert_eq!(other.my_games, user.join("Documents/My Games/Fallout3"));
        assert_eq!(other.app_data, user.join("AppData/Local/Fallout3"));
    }

    #[test]
    fn a_wine_prefix_given_directly_is_found_and_its_first_user_in_name_order_is_taken() {
        let dir = TempDir::new("target-wine");
        users(
            dir.path(),
            &[
                "zed",
                "Public",
                "Default",
                "Default User",
                "All Users",
                "amy",
            ],
        );
        let t = Target::from_prefix(dir.path(), Game::NewVegas).unwrap();
        assert!(
            t.my_games.starts_with(dir.path().join("drive_c/users/amy")),
            "{t:?}"
        );
    }

    #[test]
    fn the_steam_user_wins_over_another_user_of_an_earlier_name() {
        let dir = TempDir::new("target-steam");
        users(dir.path(), &["amy", "steamuser"]);
        let t = Target::from_prefix(dir.path(), Game::NewVegas).unwrap();
        assert!(
            t.my_games
                .starts_with(dir.path().join("drive_c/users/steamuser"))
        );
    }

    #[test]
    fn a_prefix_with_only_the_built_in_users_has_no_user_folder() {
        let dir = TempDir::new("target-none");
        users(
            dir.path(),
            &["Public", "Default", "default user", "all users"],
        );
        let why = Target::from_prefix(dir.path(), Game::NewVegas).unwrap_err();
        assert!(why.contains("has no user folder"), "{why}");
    }

    #[test]
    fn a_folder_that_is_not_a_prefix_is_refused_naming_it() {
        let dir = TempDir::new("target-not");
        let why = Target::from_prefix(dir.path(), Game::NewVegas).unwrap_err();
        assert!(why.contains("is not a Wine or Proton prefix"), "{why}");
        assert!(why.contains(&dir.path().display().to_string()), "{why}");
    }
}
