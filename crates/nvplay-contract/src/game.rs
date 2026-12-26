// SPDX-License-Identifier: GPL-3.0-only

//! Which game is played, and everything that depends on it.
//!
//! [`Game`] is the word of the project for one of the two games. [`Played`] is what a launch plan
//! stands for: one of them, or both in one, which is Tale of Two Wastelands. What differs between
//! them is in the two tables of this file, [`Game::own`] and [`PLAYED`], and nowhere else. Whoever
//! needs a value that differs takes it from here, so no other code asks which game it is. The test
//! `tests/one_table.rs` looks for code that does.
//!
//! Many numbers that differ are not here, because they come from the plugins of the game: the hour
//! at which a game starts is its global `GameHour`, and the highest level is its game setting
//! `iMaxCharacterLevel` `[documented]`:
//! <https://geckwiki.com/index.php?title=List_of_Fallout_3_Global_Variables&oldid=34415> and
//! <https://geckwiki.com/index.php?title=Settings&oldid=34339>.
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
    /// Its folder in `Documents/My Games`, which has its INIs.
    pub user_folder: &'static str,
    /// The word of the setting `sky.place` for where the game is set.
    pub sky_place: &'static str,
}

/// The values of each game, in the order of [`Game::ALL`].
///
/// The names are `[documented]`: those of the plugins on
/// <https://geckwiki.com/index.php?title=TTW_Mod_Conversion_Package_and_Guidelines&oldid=38484>, the
/// four packs in <https://raw.githubusercontent.com/loot/falloutnv/master/masterlist.yaml>, and the
/// folders on <https://thebestoftimes.moddinglinked.com/setup.html>. That page also says that the
/// copy of New Vegas from Epic has the folder `FalloutNV_Epic`.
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
        user_folder: "FalloutNV",
        sky_place: "las-vegas",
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
        user_folder: "Fallout3",
        sky_place: "washington",
    },
];

/// The INI with the game's own values, in the folder of its executable. Both games call it so.
pub const DEFAULT_INI: &str = "Fallout_default.ini";

/// The INIs in [`OwnValues::user_folder`], the weakest first `[documented]`:
/// <https://geckwiki.com/index.php?title=GetNumericINISetting&oldid=25844> for New Vegas. That
/// Fallout 3 reads the third one too is a `[hypothesis]`.
pub const INIS: [&str; 3] = ["Fallout.ini", "FalloutPrefs.ini", "FalloutCustom.ini"];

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

    /// Whether this plugin is the main file of the game or of one of its DLC.
    fn has(self, plugin: &str) -> bool {
        let own = self.own();
        std::iter::once(&own.main_file)
            .chain(own.dlc)
            .any(|file| file.eq_ignore_ascii_case(plugin))
    }
}

/// A date, with the month from 1 to 12.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Day {
    /// The year.
    pub year: u16,
    /// The month. January is 1; the globals of the game count from 0.
    pub month: u8,
    /// The day of the month, from 1.
    pub day: u8,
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
    /// The day on which the clock of a new game starts.
    pub first_day: Day,
}

/// Everything that can be played. A plan with other games is refused.
///
/// The clock of New Vegas counts from 13 October 2281, and with Tale of Two Wastelands from 17 August
/// 2277 `[documented]`: <https://geckwiki.com/index.php?title=GetGameDaysPassed&oldid=40378>. That the
/// one of Fallout 3 starts on that day too is a `[hypothesis]`. The player leaves the shelter in 2277
/// (claim C9 of `specs/fallout3/end-of-main-quest.md`), but the game begins with scenes of the years
/// before, and no page says what the calendar shows there (claim C11). The request
/// `fallout3-end-and-add-ons` reads it in every scene. The owner has not decided the two of 2277 yet.
pub const PLAYED: [Played; 3] = [
    Played {
        games: &[Game::NewVegas],
        name: "Fallout: New Vegas",
        known_by: None,
        first_day: Day {
            year: 2281,
            month: 10,
            day: 13,
        },
    },
    Played {
        games: &[Game::Fallout3],
        name: "Fallout 3",
        known_by: None,
        first_day: Day {
            year: 2277,
            month: 8,
            day: 17,
        },
    },
    Played {
        games: &[Game::NewVegas, Game::Fallout3],
        name: "Tale of Two Wastelands",
        known_by: Some("TaleOfTwoWastelands.esm"),
        first_day: Day {
            year: 2277,
            month: 8,
            day: 17,
        },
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

    /// What is played with these plugins in the order of the game, such as those in the head of a save.
    /// Nothing when none of them is the main file of a game, as in a made-up world.
    ///
    /// The first main file says which game runs, because every load order starts with it.
    #[must_use]
    pub fn by_plugins(plugins: &[String]) -> Option<&'static Self> {
        let main_of = |file: &String| {
            let mut games = Game::ALL.into_iter();
            games.find(|game| game.own().main_file.eq_ignore_ascii_case(file))
        };
        let runs = plugins.iter().find_map(main_of)?;
        Some(Self::with(runs, plugins))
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

    /// The game that this plugin came with. A plugin of a mod counts to the game that runs.
    ///
    /// It says for a place of the world in which of the two games it lies: ask it for the plugin that
    /// first had the worldspace.
    #[must_use]
    pub fn game_of(&self, plugin: &str) -> Game {
        let mut games = self.games.iter().copied();
        games
            .find(|game| game.has(plugin))
            .unwrap_or_else(|| self.runs())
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

    #[test]
    fn the_plugins_of_a_save_alone_say_what_was_played() {
        let played = |plugins: &[&str]| {
            let played = Played::by_plugins(&names(plugins));
            played.map(|played| played.name)
        };
        let new_vegas = Some("Fallout: New Vegas");
        assert_eq!(played(&["falloutnv.ESM", "DeadMoney.esm"]), new_vegas);
        assert_eq!(
            played(&["FalloutNV.esm", "Fallout3.esm", "Lamps.esp"]),
            new_vegas
        );
        assert_eq!(played(&["Fallout3.esm", "Zeta.esm"]), Some("Fallout 3"));
        let both = ["FalloutNV.esm", "Fallout3.esm", "TaleOfTwoWastelands.esm"];
        assert_eq!(played(&both), Some("Tale of Two Wastelands"));
        for none in [&[][..], &["Base.esm", "Zeta.esm"]] {
            assert_eq!(played(none), None);
        }
    }

    #[test]
    fn a_plugin_belongs_to_the_game_that_brought_it() {
        let [new_vegas, fallout3, both] = &PLAYED;
        let place = |played: &Played, plugin| played.game_of(plugin).own().sky_place;
        assert_eq!(place(both, "FalloutNV.esm"), "las-vegas");
        assert_eq!(place(both, "fallout3.ESM"), "washington");
        assert_eq!(place(both, "PointLookout.esm"), "washington");
        assert_eq!(place(both, "Lamps.esp"), "las-vegas");
        assert_eq!(place(fallout3, "Lamps.esp"), "washington");
        // Nothing of Fallout 3 is played here, whatever a plugin is called.
        assert_eq!(place(new_vegas, "Fallout3.esm"), "las-vegas");
    }
}
