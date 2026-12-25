// SPDX-License-Identifier: GPL-3.0-only

//! Which game is played, and everything that depends on it.
//!
//! [`Game`] is the word of the project for one of the two games. [`Played`] is what a launch plan
//! stands for: one of them, or both in one, which is Tale of Two Wastelands. What differs between
//! them is in the two tables of this file, [`Game::own`] and [`PLAYED`].
//!
//! Two other enums have the name `Game`, and both stay. That of `nvdata-records` names the layouts
//! that ship with it: it is below this family, so it cannot use this one, and the engine says in one
//! place which layouts belong to which game. That of `nvdev-synth` makes the test worlds: it has
//! names of its own, so a wrong name in the tables here does not make a test pass.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

// This comment and those of the two games are in the schemas of Raul's commands.
/// Which game an install is.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum Game {
    /// Fallout: New Vegas.
    NewVegas,
    /// Fallout 3.
    Fallout3,
}

/// What belongs to one game, also when both are played in one.
#[derive(Debug, PartialEq, Eq)]
pub struct OwnValues {
    /// The game.
    pub game: Game,
    /// The game in a document, which is the word that `serde` writes.
    pub word: &'static str,
    /// The file name of its executable.
    pub executable: &'static str,
    /// Its main file, which every load order of it starts with.
    pub main_file: &'static str,
    /// The main file of each DLC.
    pub dlc: &'static [&'static str],
}

/// The values of each game, in the order of [`Game::ALL`].
///
/// The names are `[documented]`: those of the plugins on
/// <https://geckwiki.com/index.php?title=TTW_Mod_Conversion_Package_and_Guidelines&oldid=38484>, the
/// four packs in <https://raw.githubusercontent.com/loot/falloutnv/master/masterlist.yaml>.
const OWN: [OwnValues; 2] = [
    OwnValues {
        game: Game::NewVegas,
        word: "new-vegas",
        executable: "FalloutNV.exe",
        main_file: "FalloutNV.esm",
        dlc: &[
            "DeadMoney.esm",
            "HonestHearts.esm",
            "OldWorldBlues.esm",
            "LonesomeRoad.esm",
            "GunRunnersArsenal.esm",
            "CaravanPack.esm",
            "ClassicPack.esm",
            "MercenaryPack.esm",
            "TribalPack.esm",
        ],
    },
    OwnValues {
        game: Game::Fallout3,
        word: "fallout3",
        executable: "Fallout3.exe",
        main_file: "Fallout3.esm",
        dlc: &[
            "Anchorage.esm",
            "ThePitt.esm",
            "BrokenSteel.esm",
            "PointLookout.esm",
            "Zeta.esm",
        ],
    },
];

impl Game {
    /// Both games. A folder that has the executable of both is taken as the first.
    pub const ALL: [Self; 2] = [Self::NewVegas, Self::Fallout3];

    /// What belongs to this game.
    #[must_use]
    pub const fn own(self) -> &'static OwnValues {
        &OWN[self as usize]
    }

    /// The main files of this game's DLC.
    #[must_use]
    pub const fn dlc(self) -> &'static [&'static str] {
        self.own().dlc
    }

    /// The file name of this game's executable.
    #[must_use]
    pub const fn executable_name(self) -> &'static str {
        self.own().executable
    }
}

/// What is played: one game, or both in one. It is a row of [`PLAYED`].
#[derive(Debug, PartialEq, Eq)]
pub struct Played {
    /// The games. The first is the one that runs: its executable is started, its folders are used, and
    /// the plugins of the other one were converted for it. Tale of Two Wastelands is a total conversion
    /// for New Vegas `[documented]`: <https://thebestoftimes.moddinglinked.com/faq.html>.
    pub games: &'static [Game],
    /// The name in a message.
    pub name: &'static str,
    /// The plugin that both in one always has, and that says that it is played.
    pub known_by: Option<&'static str>,
}

/// Everything that can be played. A plan with other games is refused.
pub const PLAYED: [Played; 3] = [
    Played {
        games: &[Game::NewVegas],
        name: "Fallout: New Vegas",
        known_by: None,
    },
    Played {
        games: &[Game::Fallout3],
        name: "Fallout 3",
        known_by: None,
    },
    Played {
        games: &[Game::NewVegas, Game::Fallout3],
        name: "Tale of Two Wastelands",
        known_by: Some("TaleOfTwoWastelands.esm"),
    },
];

impl Played {
    /// The row with exactly these games, in this order.
    #[must_use]
    pub fn of(games: &[Game]) -> Option<&'static Self> {
        PLAYED.iter().find(|played| played.games == games)
    }

    /// What is played with the program of `game` and these active plugins.
    ///
    /// # Panics
    ///
    /// Never: the table has a row for each game alone.
    #[must_use]
    pub fn with(game: Game, plugins: &[String]) -> &'static Self {
        let is_there = |name: &str| plugins.iter().any(|file| file.eq_ignore_ascii_case(name));
        let mut rows = PLAYED.iter().filter(|played| played.runs() == game);
        let both = rows.clone().find(|row| row.known_by.is_some_and(is_there));
        both.or_else(|| rows.find(|row| row.known_by.is_none()))
            .expect("the table has a row for each game alone")
    }

    /// The game that runs, the first of [`Played::games`].
    ///
    /// # Panics
    ///
    /// Never: every row of the table has a game.
    #[must_use]
    pub const fn runs(&self) -> Game {
        self.games[0]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(plugins: &[&str]) -> Vec<String> {
        plugins.iter().map(|&name| name.to_owned()).collect()
    }

    #[test]
    fn the_values_of_a_game_are_its_own_and_have_its_word() {
        for game in Game::ALL {
            assert_eq!(game.own().game, game);
            let word = serde_json::to_value(game).unwrap();
            assert_eq!(word, game.own().word);
        }
        let main_files = Game::ALL.map(|game| game.own().main_file);
        assert_eq!(main_files, ["FalloutNV.esm", "Fallout3.esm"]);
    }

    #[test]
    fn a_row_is_found_by_its_games_in_their_order() {
        use Game::{Fallout3, NewVegas};
        for played in &PLAYED {
            assert_eq!(Played::of(played.games), Some(played));
        }
        for none in [
            &[][..],
            &[Fallout3, NewVegas],
            &[NewVegas, NewVegas],
            &[NewVegas, Fallout3, Fallout3],
        ] {
            assert_eq!(Played::of(none), None, "{none:?}");
        }
    }

    #[test]
    fn the_install_and_its_plugins_say_what_is_played() {
        let alone = names(&["FalloutNV.esm", "Fallout3.esm", "Lamps.esp"]);
        let both = names(&["FalloutNV.esm", "Fallout3.esm", "taleoftwowastelands.ESM"]);
        let played = |game, plugins: &[String]| Played::with(game, plugins).name;
        assert_eq!(played(Game::NewVegas, &[]), "Fallout: New Vegas");
        assert_eq!(played(Game::NewVegas, &alone), "Fallout: New Vegas");
        assert_eq!(played(Game::NewVegas, &both), "Tale of Two Wastelands");
        // Tale of Two Wastelands is made for New Vegas, so its file changes nothing here.
        assert_eq!(played(Game::Fallout3, &both), "Fallout 3");
    }
}
