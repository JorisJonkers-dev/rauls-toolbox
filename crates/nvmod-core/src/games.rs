// SPDX-License-Identifier: GPL-3.0-only

//! What the mod manager has to know of each game, in one table.
//!
//! [`Game`], its name and the names of its own files (the program, the main file, the DLC, the
//! folder of the player) are in the tables of `nvplay-contract`, which the engine reads too. The
//! rows here take them from there and add what only the mod manager needs: numbers and names in the
//! stores, the script extender and the public list of rules for sorting. Code that names a file, a folder or a number of one game reads it from
//! [`Game::own`] or from [`values`]. A test of `raul-jobs` fails for a name that is written
//! somewhere else, and its list says what belongs to one game alone and why.
//!
//! Both in one, which is Tale of Two Wastelands, is no row: it runs in New Vegas, and an Instance
//! for it is one of New Vegas.
//!
//! What both games have in common is not here either: the names of the INIs, `Fallout_default.ini`,
//! the ending of a save and the names of the plugin lists.
//!
//! Sources, read on 2026-12-26:
//!
//! | Fact | Source |
//! | --- | --- |
//! | The folder of the plugin lists | `[documented]` <https://loot.readthedocs.io/en/0.18.6/app/usage/initialisation.html> |
//! | The numbers on Steam | `[documented]` <https://steamdb.info/app/22380>, <https://steamdb.info/app/22370>, <https://steamdb.info/app/22300> |
//! | The numbers on GOG | `[documented]` <https://gogdb.org/product/1454587428>, <https://gogdb.org/product/1454315831> |
//! | The names on Nexus Mods | `[documented]` the addresses of the games, <https://www.nexusmods.com/newvegas> and <https://www.nexusmods.com/fallout3> |
//! | FOSE: its loader, and the versions of the game that it knows | `[documented]` <https://fose.silverlock.org> |
//! | The folder `FOSE/Plugins`, `Fallout3_backup.exe` | `[documented]` <https://thebestoftimes.moddinglinked.com/fo3.html> |
//! | `fose_1_7.dll` | `[documented]` <https://forums.nexusmods.com/topic/236272-fose-error> |
//! | The lists of rules | `[documented]` <https://github.com/loot/falloutnv>, <https://github.com/loot/fallout3> |
//! | What Mod Organizer calls Fallout 3, `.fose` beside a save, what a plugin of FOSE exports | `[hypothesis]`, observation request `specs/observations/fallout3-files-of-a-setup.md` |

pub use nvplay_contract::game::Game;
use nvplay_contract::game::PLAYED;

/// The script extender of a game: a program of its own that starts the game and lets libraries add to it.
#[derive(Debug, PartialEq, Eq)]
pub struct Extender {
    /// Its name.
    pub name: &'static str,
    /// The word before "plugin" for what it loads.
    pub plugins: &'static str,
    /// The program that starts the game with it, beside the program of the game.
    pub loader: &'static str,
    /// Its library beside the program of the game. The file version of it is the version of the extender.
    pub library: &'static str,
    /// The library that loads it when the program of the game asks for that library itself.
    pub steam_loader: Option<&'static str>,
    /// The folder in `Data` that is its own, in lower case. Its plugins are in `plugins` below it.
    pub folder: &'static str,
    /// The ending of the file that it writes beside a save, without the dot.
    pub save_ending: &'static str,
    /// What a library exports to be loaded by it. One of them is enough.
    pub exports: &'static [&'static str],
    /// The patcher after which the program of the game starts the extender by itself, without the loader. It leaves
    /// [`GameValues::backup_program`] beside the program.
    pub patched_by: Option<&'static str>,
}

/// What the mod manager has to know of one game.
#[derive(Debug, PartialEq, Eq)]
pub struct GameValues {
    /// The game.
    pub game: Game,
    /// Its name in a message, when it is played alone.
    pub name: &'static str,
    /// Its main file, which every Load order of it starts with.
    pub main_file: &'static str,
    /// The copy of the program that the common patcher leaves beside the patched one.
    pub backup_program: &'static str,
    /// The version of the program that the script extender is made for.
    pub version: [u16; 4],
    /// The name of the folder of the player's own files: in `Documents/My Games` for the INIs and the saves, in
    /// `AppData/Local` for the plugin lists.
    pub user_folder: &'static str,
    /// The numbers of the game on Steam. The first one counts when a copy does not say which it is.
    pub steam: &'static [u32],
    /// The number of the game on GOG.
    pub gog: &'static str,
    /// The name of the game in an address of Nexus Mods, which a `meta.ini` has too.
    pub nexus: &'static str,
    /// What Mod Organizer 2 may call the game, in lower case and without spaces.
    pub organizer: &'static [&'static str],
    /// The name under which Raul pins the public list of rules for sorting.
    pub masterlist: &'static str,
    /// The script extender.
    pub extender: Extender,
}

/// The values of each game, in the order of [`Game::ALL`].
const VALUES: [GameValues; 2] = [
    GameValues {
        game: Game::NewVegas,
        name: PLAYED[Game::NewVegas as usize].name,
        main_file: Game::NewVegas.own().main_file,
        backup_program: "FalloutNV_backup.exe",
        version: [1, 4, 0, 525],
        user_folder: Game::NewVegas.own().user_folder,
        steam: &[22380],
        gog: "1454587428",
        nexus: "newvegas",
        organizer: &["newvegas", "falloutnv", "falloutnewvegas", "ttw"],
        masterlist: "loot-masterlist-falloutnv",
        extender: Extender {
            name: "xNVSE",
            plugins: "NVSE",
            loader: "nvse_loader.exe",
            library: "nvse_1_4.dll",
            steam_loader: Some("nvse_steam_loader.dll"),
            folder: "nvse",
            save_ending: "nvse",
            exports: &["NVSEPlugin_Query", "NVSEPlugin_Load", "NVSEPlugin_Version"],
            // Raul starts New Vegas through the loader whenever it is there, and says nothing of a patched program.
            patched_by: None,
        },
    },
    GameValues {
        game: Game::Fallout3,
        name: PLAYED[Game::Fallout3 as usize].name,
        main_file: Game::Fallout3.own().main_file,
        backup_program: "Fallout3_backup.exe",
        version: [1, 7, 0, 3],
        user_folder: Game::Fallout3.own().user_folder,
        // The Game of the Year Edition, which has the DLC, and the game alone.
        steam: &[22370, 22300],
        gog: "1454315831",
        nexus: "fallout3",
        organizer: &["fallout3"],
        masterlist: "loot-masterlist-fallout3",
        extender: Extender {
            name: "FOSE",
            plugins: "FOSE",
            loader: "fose_loader.exe",
            library: "fose_1_7.dll",
            steam_loader: None,
            folder: "fose",
            save_ending: "fose",
            exports: &["FOSEPlugin_Query", "FOSEPlugin_Load"],
            patched_by: Some("Fallout Anniversary Patcher"),
        },
    },
];

/// For `#[serde(skip_serializing_if)]`. JSON names the game only when it is not New Vegas, so that a file and an answer
/// about New Vegas stay as they were before Raul knew a second game.
#[allow(clippy::trivially_copy_pass_by_ref)] // serde passes a reference
#[must_use]
pub fn is_new_vegas(game: &Game) -> bool {
    *game == Game::NewVegas
}

/// The game of a file that names none: every file from before Raul knew a second game is one of New Vegas.
#[must_use]
pub const fn new_vegas() -> Game {
    Game::NewVegas
}

/// What the mod manager has to know of `game`.
#[must_use]
pub const fn values(game: Game) -> &'static GameValues {
    &VALUES[game as usize]
}

impl GameValues {
    /// The file name of its program.
    #[must_use]
    pub const fn program(&self) -> &'static str {
        self.game.own().executable
    }

    /// The masters of the game in the order in which it loads them: the main file, then the DLC as they came out.
    pub fn masters(&self) -> impl Iterator<Item = &'static str> + use<> {
        std::iter::once(self.main_file).chain(self.game.dlc().iter().copied())
    }

    /// What the game loads before every other plugin, for the sorter: its main file.
    #[must_use]
    pub const fn early_loaders(&'static self) -> &'static [&'static str] {
        std::slice::from_ref(&self.main_file)
    }

    /// Whether `path` in a `Data` folder is below the folder of the script extender.
    #[must_use]
    pub fn is_of_extender(&self, path: &str) -> bool {
        path.split(['/', '\\'])
            .next()
            .is_some_and(|folder| folder.eq_ignore_ascii_case(self.extender.folder))
    }

    /// Whether a library with these exports is a plugin of the script extender.
    pub fn is_extender_plugin<'a>(&self, exports: impl IntoIterator<Item = &'a str>) -> bool {
        exports
            .into_iter()
            .any(|name| self.extender.exports.contains(&name))
    }
}

/// The game that Mod Organizer 2 calls `name`. None for a game that is neither.
#[must_use]
pub fn of_organizer(name: &str) -> Option<Game> {
    let word: String = name
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect();
    Game::ALL
        .into_iter()
        .find(|game| values(*game).organizer.contains(&word.as_str()))
}

/// The game that a Load order is of: the one whose main file it has. One that has both is of Tale of Two Wastelands, so of
/// New Vegas. None for one that has neither.
#[must_use]
pub fn of_load_order<S: AsRef<str>>(names: &[S]) -> Option<Game> {
    let has = |file: &str| names.iter().any(|n| n.as_ref().eq_ignore_ascii_case(file));
    Game::ALL
        .into_iter()
        .find(|game| has(values(*game).main_file))
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvplay_contract::game::Played;

    #[test]
    fn each_game_has_its_own_row_and_shares_nothing_with_the_other() {
        for game in Game::ALL {
            assert_eq!(values(game).game, game);
            assert_eq!(values(game).name, Played::with(game, &[]).name);
        }
        let [one, other] = Game::ALL.map(values);
        assert_eq!(one.name, "Fallout: New Vegas");
        assert_eq!(other.name, "Fallout 3");
        let words = |of: &'static GameValues| {
            let extender = &of.extender;
            let mut words = vec![
                of.program(),
                of.main_file,
                of.backup_program,
                of.user_folder,
                of.gog,
                of.nexus,
                of.masterlist,
                extender.name,
                extender.plugins,
                extender.loader,
                extender.library,
                extender.folder,
                extender.save_ending,
            ];
            words.extend(of.masters());
            words.extend(of.organizer);
            words.extend(extender.exports);
            words
        };
        for word in words(one) {
            let twice = words(other)
                .iter()
                .any(|own| own.eq_ignore_ascii_case(word));
            assert!(!twice, "{word} is in both rows");
        }
        assert!(one.steam.iter().all(|app| !other.steam.contains(app)));
    }

    #[test]
    fn the_masters_start_with_the_main_file_and_go_on_as_they_came_out() {
        let of = |game| values(game).masters().collect::<Vec<_>>();
        assert_eq!(
            of(Game::NewVegas),
            [
                "FalloutNV.esm",
                "DeadMoney.esm",
                "HonestHearts.esm",
                "OldWorldBlues.esm",
                "LonesomeRoad.esm",
                "GunRunnersArsenal.esm",
                "CaravanPack.esm",
                "ClassicPack.esm",
                "MercenaryPack.esm",
                "TribalPack.esm",
            ]
        );
        assert_eq!(
            of(Game::Fallout3),
            [
                "Fallout3.esm",
                "Anchorage.esm",
                "ThePitt.esm",
                "BrokenSteel.esm",
                "PointLookout.esm",
                "Zeta.esm",
            ]
        );
    }

    #[test]
    fn the_names_of_mod_organizer_lead_to_their_game() {
        for (name, game) in [
            ("New Vegas", Some(Game::NewVegas)),
            ("FalloutNV", Some(Game::NewVegas)),
            ("Fallout New Vegas", Some(Game::NewVegas)),
            ("TTW", Some(Game::NewVegas)),
            ("Fallout 3", Some(Game::Fallout3)),
            ("Skyrim Special Edition", None),
            ("Fallout 4", None),
            ("", None),
        ] {
            assert_eq!(of_organizer(name), game, "{name}");
        }
    }

    #[test]
    fn the_files_of_a_script_extender_are_told_from_those_of_the_other() {
        let [nv, f3] = Game::ALL.map(values);
        assert!(
            nv.is_of_extender("NVSE/Plugins/a.dll") && !f3.is_of_extender("NVSE/Plugins/a.dll")
        );
        assert!(f3.is_of_extender("fose\\plugins\\a.dll") && !nv.is_of_extender("fose/plugins/a"));
        assert!(!f3.is_of_extender("textures/fose/a.dds"));
        assert!(f3.is_extender_plugin(["DllMain", "FOSEPlugin_Load"]));
        assert!(!f3.is_extender_plugin(["DllMain", "NVSEPlugin_Load"]));
    }

    #[test]
    fn a_load_order_is_of_the_game_whose_main_file_it_has_and_both_are_new_vegas() {
        let of = of_load_order::<&str>;
        assert_eq!(of(&["A.esp", "fallout3.ESM"]), Some(Game::Fallout3));
        assert_eq!(of(&["FalloutNV.esm"]), Some(Game::NewVegas));
        assert_eq!(of(&["Fallout3.esm", "FalloutNV.esm"]), Some(Game::NewVegas));
        assert_eq!(of(&["A.esp"]), None);
    }
}
