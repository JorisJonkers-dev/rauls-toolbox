// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-instance
//! Storefront detection of a base copy, from marker files. The markers are the ones the research notes name; they
//! are unverified against real copies of every edition (see `docs/DECISIONS.md`).

use nvmod_core::Storefront;
use nvmod_core::games::{Game, GameValues, values};
use std::path::{Path, PathBuf};

/// The entry in `dir` called `name`, ignoring case (the game's folders are case-insensitive on Windows). An entry
/// spelled exactly as `name` wins; otherwise the first by name.
#[must_use]
pub fn find_ci(dir: &Path, name: &str) -> Option<PathBuf> {
    nvbase_files::find_ci(
        &nvbase_files::OsFs,
        dir,
        name,
        nvbase_files::Want::Any,
        nvbase_files::CaseFold::Ascii,
    )
}

/// Detect the storefront of the base copy in `dir`, from marker files. Epic is checked first because its copies
/// can carry a Steam-like library too; then GOG, then Steam.
#[must_use]
pub fn detect_storefront(dir: &Path) -> Storefront {
    let has = |name: &str| find_ci(dir, name).is_some();
    let of_gog = |game| has(&format!("goggame-{}.info", values(game).gog));
    if has(".egstore") {
        Storefront::Epic
    } else if Game::ALL.into_iter().any(of_gog) || has("goglog.ini") {
        Storefront::Gog
    } else if has("steam_api.dll") {
        Storefront::Steam
    } else {
        Storefront::Unknown
    }
}

/// The game of the copy in `dir`, from the program in it. The `Data` folder says nothing about it while there is one: a
/// New Vegas with Tale of Two Wastelands has the main file of Fallout 3 in it. A copy that lost its program is of the game
/// whose main file it has, and one without either counts as New Vegas; the Doctor says what it lacks.
#[must_use]
pub fn game_of(dir: &Path) -> Game {
    let data = find_ci(dir, "Data");
    let has_main_file = |game: &Game| {
        data.as_ref()
            .is_some_and(|data| find_ci(data, values(*game).main_file).is_some())
    };
    nvplay_install::executable_of(dir)
        .map(|(game, _)| game)
        .or_else(|| Game::ALL.into_iter().find(has_main_file))
        .unwrap_or(Game::NewVegas)
}

/// The patcher that changed the program of the copy of `game` in `dir`, when that makes the program start the script
/// extender by itself. The patcher leaves the old program beside the new one, and that alone is not enough: a store that
/// repairs the game puts the old program back, and then the two files are the same.
#[must_use]
pub fn patched_by(game: &GameValues, dir: &Path) -> Option<&'static str> {
    let patcher = game.extender.patched_by?;
    find_ci(dir, game.extender.library)?;
    let old = std::fs::read(find_ci(dir, game.backup_program)?).ok()?;
    let now = std::fs::read(find_ci(dir, game.program())?).ok()?;
    (old != now).then_some(patcher)
}

/// The number on Steam that the copy of `game` in `dir` has. Fallout 3 is sold under two numbers, and the file that Steam
/// keeps about an installed game, `appmanifest_<number>.acf` in the folder `steamapps`, names the folder of the copy
/// `[hypothesis]`. A copy that no such file names has the first number.
#[must_use]
pub fn steam_number(game: Game, dir: &Path) -> u32 {
    let numbers = values(game).steam;
    let library = dir.parent().and_then(Path::parent);
    let named = dir.file_name().map(|name| name.to_string_lossy());
    let is_there = |number: &&u32| {
        let (Some(library), Some(named)) = (library, &named) else {
            return false;
        };
        let file = library.join(format!("appmanifest_{number}.acf"));
        let text = std::fs::read_to_string(file).unwrap_or_default();
        text.lines().any(|line| {
            let mut words = line.split('"').skip(1).step_by(2);
            words
                .next()
                .is_some_and(|key| key.eq_ignore_ascii_case("installdir"))
                && words
                    .next()
                    .is_some_and(|folder| folder.eq_ignore_ascii_case(named))
        })
    };
    if numbers.len() == 1 {
        return numbers[0];
    }
    *numbers.iter().find(is_there).unwrap_or(&numbers[0])
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdata_testkit::TempDir;
    use nvmod_testkit::BaseBuilder;
    use nvmod_testkit::{covers, ids};

    #[test]
    fn each_fixture_is_detected_and_only_steam_and_gog_are_supported() {
        covers(&[ids::instance::init::STOREFRONTS]);
        for (builder, store, ok) in [
            (BaseBuilder::steam(), Storefront::Steam, true),
            (BaseBuilder::gog(), Storefront::Gog, true),
            (BaseBuilder::epic(), Storefront::Epic, false),
            (BaseBuilder::unknown(), Storefront::Unknown, false),
        ] {
            let dir = TempDir::new("store");
            builder.write(dir.path());
            assert_eq!(detect_storefront(dir.path()), store);
            assert_eq!(store.refusal().is_none(), ok);
            let other = TempDir::new("store-fallout3");
            builder.of(Game::Fallout3).write(other.path());
            assert_eq!(detect_storefront(other.path()), store);
        }
    }

    #[test]
    fn the_marker_of_each_game_alone_says_that_a_copy_is_from_gog() {
        for game in Game::ALL {
            let dir = TempDir::new("store-gog");
            BaseBuilder::gog().of(game).write(dir.path());
            std::fs::remove_file(dir.path().join("goglog.ini")).unwrap();
            assert_eq!(detect_storefront(dir.path()), Storefront::Gog, "{game:?}");
        }
    }

    #[test]
    fn the_program_says_which_game_a_copy_is() {
        for game in Game::ALL {
            let dir = TempDir::new("store-game");
            BaseBuilder::steam().of(game).write(dir.path());
            assert_eq!(game_of(dir.path()), game);
        }
        let bare = TempDir::new("store-bare");
        assert_eq!(game_of(bare.path()), Game::NewVegas);
    }

    #[test]
    fn the_main_file_says_the_game_only_when_the_program_is_gone() {
        for game in Game::ALL {
            let dir = TempDir::new("store-lost");
            let copy = BaseBuilder::steam().of(game).without_executable();
            copy.write(dir.path());
            assert_eq!(game_of(dir.path()), game);
        }
        // Tale of Two Wastelands puts the main file of Fallout 3 beside that of New Vegas.
        let both = TempDir::new("store-both");
        BaseBuilder::steam().write(both.path());
        std::fs::write(both.path().join("Data").join("Fallout3.esm"), b"synthetic").unwrap();
        assert_eq!(game_of(both.path()), Game::NewVegas);
        std::fs::remove_file(both.path().join("FalloutNV.exe")).unwrap();
        assert_eq!(game_of(both.path()), Game::NewVegas);
    }

    #[test]
    fn a_program_is_patched_when_it_is_another_file_than_the_one_that_the_patcher_kept() {
        let of = |game: Game, copy: BaseBuilder| {
            let dir = TempDir::new("store-patched");
            copy.of(game).with_extender().write(dir.path());
            patched_by(values(game), dir.path())
        };
        let changed = || BaseBuilder::steam().patched_4gb();
        let patcher = Some("Fallout Anniversary Patcher");
        assert_eq!(of(Game::Fallout3, changed().with_backup()), patcher);
        // Without the kept program nothing says who changed it, and a repaired game has the old program twice.
        assert_eq!(of(Game::Fallout3, changed()), None);
        assert_eq!(of(Game::Fallout3, BaseBuilder::steam().with_backup()), None);
        assert_eq!(of(Game::NewVegas, changed().with_backup()), None);
    }

    #[test]
    fn the_file_of_steam_says_which_of_two_numbers_a_copy_has() {
        let library = TempDir::new("store-number");
        let copy = library.path().join("common").join("A copy");
        assert_eq!(steam_number(Game::NewVegas, &copy), 22380);
        assert_eq!(steam_number(Game::Fallout3, &copy), 22370);
        let says = |number: u32, folder: &str| {
            let text = format!("\"AppState\"\n{{\n\t\"installdir\"\t\t\"{folder}\"\n}}\n");
            let file = library.path().join(format!("appmanifest_{number}.acf"));
            std::fs::write(file, text).unwrap();
        };
        says(22370, "Another copy");
        says(22300, "a copy");
        assert_eq!(steam_number(Game::Fallout3, &copy), 22300);
        says(22370, "A copy");
        assert_eq!(steam_number(Game::Fallout3, &copy), 22370);
        assert_eq!(steam_number(Game::Fallout3, Path::new("/")), 22370);
    }

    #[test]
    fn markers_are_found_ignoring_case() {
        let dir = TempDir::new("store-case");
        std::fs::write(dir.path().join("STEAM_API.DLL"), b"x").unwrap();
        assert_eq!(detect_storefront(dir.path()), Storefront::Steam);
    }
}
