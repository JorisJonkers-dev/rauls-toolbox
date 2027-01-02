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
use nvplay_contract::game::{PLAYED, Played};
use serde::Serialize;
use std::fmt;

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

    /// What of the script extender is beside the program of the game. `is_there` says it of the file with a name.
    pub fn extender_files(&self, is_there: impl Fn(&str) -> bool) -> ExtenderFiles {
        match (
            is_there(self.extender.loader),
            is_there(self.extender.library),
        ) {
            (false, _) => ExtenderFiles::NoLoader,
            (true, false) => ExtenderFiles::LoaderAlone,
            (true, true) => ExtenderFiles::Whole,
        }
    }

    /// Whether a library with these exports is a plugin of the script extender.
    pub fn is_extender_plugin<'a>(&self, exports: impl IntoIterator<Item = &'a str>) -> bool {
        exports
            .into_iter()
            .any(|name| self.extender.exports.contains(&name))
    }
}

/// The game that the main file or DLC `file` came with. None for the plugin of a Mod.
#[must_use]
pub fn of_master(file: &str) -> Option<Game> {
    let has = |game: &Game| {
        values(*game)
            .masters()
            .any(|own| own.eq_ignore_ascii_case(file))
    };
    Game::ALL.into_iter().find(has)
}

/// What of its script extender a copy of a game has beside its program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtenderFiles {
    /// No loader.
    NoLoader,
    /// The loader without the library that it is there to load, so the game would have no extender.
    LoaderAlone,
    /// The loader and its library.
    Whole,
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

/// What in a Mod says of which game it is.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Content {
    /// The folders at its top.
    folders: Vec<String>,
    /// The plugins at its top, each with its masters.
    plugins: Vec<(String, Vec<String>)>,
    /// The game that its `meta.ini` names.
    named: Option<Game>,
}

impl Content {
    /// The content that has these paths, as they are in a `Data` folder, with `/` between the parts. A folder that is named
    /// for itself ends with one. `masters_of` gives the masters of a plugin at the top, and `named` is the name of the game
    /// in the `meta.ini`.
    pub fn new<S: AsRef<str>>(
        paths: impl IntoIterator<Item = S>,
        mut masters_of: impl FnMut(&str) -> Vec<String>,
        named: Option<&str>,
    ) -> Self {
        let mut content = Self {
            named: named.and_then(of_organizer),
            ..Self::default()
        };
        for path in paths {
            let path = path.as_ref();
            if let Some((folder, _)) = path.split_once('/') {
                if !content.has_folder(folder) {
                    content.folders.push(folder.to_owned());
                }
            } else if is_plugin(path) {
                content.plugins.push((path.to_owned(), masters_of(path)));
            }
        }
        content
    }

    fn has_folder(&self, name: &str) -> bool {
        self.folders.iter().any(|f| f.eq_ignore_ascii_case(name))
    }
}

fn is_plugin(name: &str) -> bool {
    let ending = name.rsplit_once('.').map_or("", |(_, ending)| ending);
    ["esp", "esm"]
        .iter()
        .any(|e| ending.eq_ignore_ascii_case(e))
}

/// One thing that says that a Mod is of a game.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "sign")]
pub enum Sign {
    /// The folder of the script extender of that game is at its top, without the one of the own game.
    Extender {
        /// The folder, as the Mod spells it.
        folder: String,
    },
    /// A plugin has a main file or a DLC of that game as a master.
    Master {
        /// The plugin.
        plugin: String,
        /// The first of those masters.
        master: String,
    },
    /// The `meta.ini` names that game.
    Named,
}

/// A Mod that is of the other game, or has a part that is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OtherGame {
    /// The game that it is of.
    pub game: Game,
    /// The game that it was looked at for.
    pub own: Game,
    /// What says so.
    pub signs: Vec<Sign>,
    /// Whether nothing in it is for the own game.
    pub whole: bool,
}

/// Whether `master` came with `game`, or with both games in one when that runs in `game`.
fn comes_with(game: Game, master: &str) -> bool {
    let both = PLAYED.iter().filter(|played| played.runs() == game);
    values(game)
        .masters()
        .chain(both.filter_map(|played| played.known_by))
        .any(|file| file.eq_ignore_ascii_case(master))
}

impl OtherGame {
    /// Whether the Mod with this `content` is of another game than `own`, or has a part that is. None for a Mod that has
    /// nothing of another game. Install and the Doctor ask nothing else.
    ///
    /// `active` are the active plugins of the Profile. With Tale of Two Wastelands among them, or in the Mod itself, the
    /// files of Fallout 3 are there, and only its script extender is not.
    #[must_use]
    pub fn find(content: &Content, own: Game, active: &[String]) -> Option<Self> {
        let names = content.plugins.iter().map(|(plugin, _)| plugin);
        let there: Vec<String> = active.iter().chain(names).cloned().collect();
        let played = Played::with(own, &there);
        let mut others = Game::ALL.into_iter().filter(|game| *game != own);
        others.find_map(|game| Self::of(content, own, game, played.games.contains(&game)))
    }

    /// What has both games, when the files that the Mod lacks would be there with it: Tale of Two Wastelands, for a plugin
    /// of Fallout 3. A script extender never is.
    #[must_use]
    pub fn in_both(&self) -> Option<&'static str> {
        let of_files = |sign: &Sign| !matches!(sign, Sign::Extender { .. });
        let both = Played::of(&[self.own, self.game])?;
        self.signs.iter().any(of_files).then_some(both.name)
    }

    /// The same for one other `game`. `both` says that the Profile has that one too.
    fn of(content: &Content, own: Game, game: Game, both: bool) -> Option<Self> {
        let folder = values(game).extender.folder;
        let own_extender = content.has_folder(values(own).extender.folder);
        let mut signs = Vec::new();
        if !own_extender
            && let Some(found) = content
                .folders
                .iter()
                .find(|f| f.eq_ignore_ascii_case(folder))
        {
            signs.push(Sign::Extender {
                folder: found.clone(),
            });
        }
        if !both {
            signs.extend(content.plugins.iter().filter_map(|(plugin, masters)| {
                let master = masters.iter().find(|master| comes_with(game, master))?;
                Some(Sign::Master {
                    plugin: plugin.clone(),
                    master: master.clone(),
                })
            }));
            if content.named == Some(game) {
                signs.push(Sign::Named);
            }
        }
        if signs.is_empty() {
            return None;
        }
        // A plugin that needs both games is for the one in which both can be played.
        let can_have_both = Played::of(&[own, game]).is_some();
        let is_for_own = |masters: &[String]| {
            masters.iter().any(|master| comes_with(own, master))
                && (can_have_both || !masters.iter().any(|master| comes_with(game, master)))
        };
        let own_part = if both {
            // Everything but the extender is of use.
            !content.plugins.is_empty()
                || content
                    .folders
                    .iter()
                    .any(|f| !f.eq_ignore_ascii_case(folder))
        } else {
            content
                .plugins
                .iter()
                .any(|(_, masters)| is_for_own(masters))
        };
        Some(Self {
            game,
            own,
            signs,
            whole: !(own_part || own_extender || content.named == Some(own)),
        })
    }
}

/// How many plugins a sentence names.
const NAMED: usize = 3;

/// One sentence without its point: what the Mod is of, and why.
impl fmt::Display for OtherGame {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (game, own) = (values(self.game), values(self.own));
        if self.whole {
            write!(f, "the mod is of {} and not of {}: ", game.name, own.name)?;
        } else {
            write!(f, "a part of the mod is of {}: ", game.name)?;
        }
        let mut reasons = Vec::new();
        let mut needs = Vec::new();
        for sign in &self.signs {
            match sign {
                Sign::Extender { folder } => {
                    reasons.push(format!(
                        "its folder `{folder}` is the one of {}",
                        game.extender.name
                    ));
                }
                Sign::Master { plugin, master } => {
                    needs.push(format!("`{plugin}` needs `{master}`"));
                }
                Sign::Named => {}
            }
        }
        let more = needs.len().saturating_sub(NAMED);
        needs.truncate(NAMED);
        reasons.append(&mut needs);
        if more > 0 {
            let verb = if more == 1 { "needs" } else { "need" };
            reasons.push(format!(
                "{} {verb} a file of it",
                crate::plural(more, "more plugin")
            ));
        }
        if self.signs.contains(&Sign::Named) {
            reasons.push(format!("its meta.ini names {}", game.name));
        }
        f.write_str(&reasons.join(", "))
    }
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

    #[test]
    fn a_master_says_which_game_it_came_with() {
        assert_eq!(of_master("THEPITT.esm"), Some(Game::Fallout3));
        assert_eq!(of_master("DeadMoney.esm"), Some(Game::NewVegas));
        assert_eq!(of_master("TaleOfTwoWastelands.esm"), None);
    }

    /// The content of a Mod with these paths. A plugin has the masters that stand behind it here.
    fn content(paths: &[&str], masters: &[(&str, &[&str])], named: Option<&str>) -> Content {
        let of = |plugin: &str| {
            let found = masters.iter().find(|(name, _)| *name == plugin);
            found.map_or_else(Vec::new, |(_, list)| {
                list.iter().map(ToString::to_string).collect()
            })
        };
        Content::new(paths, of, named)
    }

    fn active(names: &[&str]) -> Vec<String> {
        names.iter().map(ToString::to_string).collect()
    }

    /// What says that the content is of the other game, and whether all of it is.
    fn found(content: &Content, own: Game, plugins: &[&str]) -> Option<(Vec<Sign>, bool)> {
        OtherGame::find(content, own, &active(plugins)).map(|other| {
            assert_ne!(other.game, own);
            assert_eq!(other.own, own);
            (other.signs, other.whole)
        })
    }

    const TTW: &[&str] = &["FalloutNV.esm", "Fallout3.esm", "TALEOFTWOWASTELANDS.esm"];

    #[test]
    fn each_sign_alone_makes_a_mod_one_of_the_other_game_in_both_directions() {
        let folder = |folder: &str| Sign::Extender {
            folder: folder.to_owned(),
        };
        let needs = |master: &str| Sign::Master {
            plugin: "Lamps.esp".to_owned(),
            master: master.to_owned(),
        };
        // (own game, extender folder, a master, what a meta.ini calls it) of the other game, in the letter cases of Windows.
        for (own, extender, main, dlc, named) in [
            (
                Game::NewVegas,
                "FOSE",
                "FALLOUT3.ESM",
                "zeta.esm",
                "Fallout 3",
            ),
            (
                Game::Fallout3,
                "nvse",
                "falloutnv.esm",
                "DEADMONEY.ESM",
                "newvegas",
            ),
        ] {
            let library = format!("{extender}/plugins/a.dll");
            let paths = [library.as_str(), "textures/a.dds"];
            assert_eq!(
                found(&content(&paths, &[], None), own, &[]),
                Some((vec![folder(extender)], true))
            );
            for master in [main, dlc] {
                let lamps = content(
                    &["Lamps.esp", "meshes/a.nif"],
                    &[("Lamps.esp", &["Other.esm", master])],
                    None,
                );
                assert_eq!(found(&lamps, own, &[]), Some((vec![needs(master)], true)));
            }
            let meta = content(&["textures/a.dds", "meta.ini"], &[], Some(named));
            assert_eq!(found(&meta, own, &[]), Some((vec![Sign::Named], true)));
        }
    }

    #[test]
    fn a_mod_of_the_own_game_or_of_none_has_no_sign_of_another() {
        for (own, extender, main, named) in [
            (Game::NewVegas, "nvse", "FalloutNV.esm", "FalloutNV"),
            (Game::NewVegas, "NVSE", "tribalpack.esm", "TTW"),
            (Game::Fallout3, "Fose", "Anchorage.esm", "fallout3"),
        ] {
            let library = format!("{extender}/plugins/a.dll");
            let paths = [library.as_str(), "A.esp"];
            let mine = content(&paths, &[("A.esp", &[main])], Some(named));
            assert_eq!(found(&mine, own, &[]), None);
            let neither = content(
                &[
                    "textures/fose/a.dds",
                    "textures/nvse/a.dds",
                    "B.esm",
                    "Fallout3.txt",
                ],
                &[("B.esm", &["C.esm"])],
                Some("Skyrim"),
            );
            assert_eq!(found(&neither, own, &[]), None);
        }
    }

    #[test]
    fn a_mod_with_a_part_for_each_game_is_not_wholly_of_the_other() {
        // The folder of the own extender beside it takes that of the other for nothing at all.
        let both = content(&["nvse/plugins/a.dll", "fose/plugins/a.dll"], &[], None);
        assert_eq!(found(&both, Game::NewVegas, &[]), None);
        assert_eq!(found(&both, Game::Fallout3, &[]), None);
        let masters: &[(&str, &[&str])] = &[
            ("One.esp", &["FalloutNV.esm"]),
            ("Two.esp", &["Fallout3.esm"]),
        ];
        let two = content(&["One.esp", "Two.esp"], masters, None);
        for own in Game::ALL {
            let (signs, whole) = found(&two, own, &[]).unwrap();
            assert_eq!((signs.len(), whole), (1, false), "{own:?}");
        }
        // The folder says one game and the meta.ini the other.
        let odd = content(&["fose/plugins/a.dll"], &[], Some("newvegas"));
        assert!(!found(&odd, Game::NewVegas, &[]).unwrap().1);
    }

    #[test]
    fn a_plugin_that_needs_both_games_can_only_be_for_new_vegas() {
        for masters in [
            &["FalloutNV.esm", "Fallout3.esm"][..],
            &["Fallout3.esm", "TaleOfTwoWastelands.esm"],
        ] {
            let both = content(&["A.esp"], &[("A.esp", masters)], None);
            assert!(!found(&both, Game::NewVegas, &[]).unwrap().1);
            assert!(found(&both, Game::Fallout3, &[]).unwrap().1);
            assert_eq!(found(&both, Game::NewVegas, TTW), None);
        }
    }

    #[test]
    fn with_tale_of_two_wastelands_only_the_extender_of_fallout_3_is_of_the_other_game() {
        let masters: &[(&str, &[&str])] = &[("Lamps.esp", &["Fallout3.esm", "Zeta.esm"])];
        let lamps = content(&["Lamps.esp", "textures/a.dds"], masters, Some("Fallout 3"));
        assert_eq!(found(&lamps, Game::NewVegas, TTW), None);
        assert!(found(&lamps, Game::NewVegas, &["Fallout3.esm"]).is_some());
        let library = content(&["Fose/plugins/a.dll", "readme.txt"], &[], Some("fallout3"));
        let (signs, whole) = found(&library, Game::NewVegas, TTW).unwrap();
        assert_eq!((signs.len(), whole), (1, true));
        // The rest of such a Mod is of use there.
        let paths = ["fose/plugins/a.dll", "textures/a.dds"];
        assert!(
            !found(&content(&paths, &[], None), Game::NewVegas, TTW)
                .unwrap()
                .1
        );
        // The Mod that brings it is no Mod of Fallout 3, also in a Profile that has nothing yet.
        let names = ["Fallout3.esm", "Zeta.esm", "TaleOfTwoWastelands.esm"];
        let masters: &[(&str, &[&str])] = &[
            ("Zeta.esm", &["Fallout3.esm"]),
            (
                "TaleOfTwoWastelands.esm",
                &["FalloutNV.esm", "Fallout3.esm"],
            ),
        ];
        assert_eq!(
            found(&content(&names, masters, None), Game::NewVegas, &[]),
            None
        );
    }

    #[test]
    fn the_sentence_names_each_sign_and_no_long_list_of_plugins() {
        let names = ["fose/a.dll", "A.esp", "B.esp", "C.esp", "D.esp", "E.esp"];
        let main: &[&str] = &["Fallout3.esm"];
        let masters: Vec<(&str, &[&str])> = names[1..].iter().map(|name| (*name, main)).collect();
        let whole = content(&names, &masters, Some("fallout3"));
        let whole = OtherGame::find(&whole, Game::NewVegas, &[]).unwrap();
        assert_eq!(
            whole.to_string(),
            "the mod is of Fallout 3 and not of Fallout: New Vegas: its folder `fose` is the one of FOSE, \
             `A.esp` needs `Fallout3.esm`, `B.esp` needs `Fallout3.esm`, `C.esp` needs `Fallout3.esm`, \
             2 more plugins need a file of it, its meta.ini names Fallout 3"
        );
        let part = content(
            &["A.esp", "B.esp"],
            &[("A.esp", &["FalloutNV.esm"]), ("B.esp", main)],
            None,
        );
        let part = OtherGame::find(&part, Game::Fallout3, &[]).unwrap();
        assert_eq!(
            part.to_string(),
            "a part of the mod is of Fallout: New Vegas: `A.esp` needs `FalloutNV.esm`"
        );
        assert_eq!(
            serde_json::to_value(&part).unwrap(),
            serde_json::json!({
                "game": "new-vegas", "own": "fallout3", "whole": false,
                "signs": [{ "sign": "master", "plugin": "A.esp", "master": "FalloutNV.esm" }],
            })
        );
    }

    #[test]
    fn a_loader_is_a_whole_extender_only_beside_its_library() {
        for game in Game::ALL.map(values) {
            let own = &game.extender;
            let of = |files: &[&str]| game.extender_files(|name| files.contains(&name));
            assert_eq!(of(&[]), ExtenderFiles::NoLoader);
            assert_eq!(of(&[own.library]), ExtenderFiles::NoLoader);
            assert_eq!(of(&[own.loader]), ExtenderFiles::LoaderAlone);
            assert_eq!(of(&[own.loader, own.library]), ExtenderFiles::Whole);
        }
    }
}
