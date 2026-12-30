// SPDX-License-Identifier: GPL-3.0-only

//! The folder of an original game, with folders of mods over it, as the launch plan that Raul would make for it.
//!
//! Which files belong to a game is in the table of `nvplay-contract`, and everything else is what lies in the folder. The folder
//! is only read.

use std::collections::BTreeSet;
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};

use nvdata_esm::{Encoding, Rules, read_header_from};
use nvdata_ini::Ini;
use nvplay_contract::game::{DEFAULT_INI, Game, Played};
use nvplay_contract::plan::LaunchPlan;

/// The launch plan of a game and of the mods over it, of which the last one wins.
pub fn plan_of(folder: &Path, mods: &[PathBuf], home: &Path) -> Result<LaunchPlan, String> {
    let absolute = |path: &Path| std::path::absolute(path).map_err(|error| error.to_string());
    let (game, data) = data_of(&absolute(folder)?)?;
    let mods: Vec<_> = mods
        .iter()
        .map(|path| absolute(path))
        .collect::<Result<_, _>>()?;
    let folders = || std::iter::once(&data).chain(&mods);

    let mut plugins = Vec::new();
    for folder in folders() {
        let found = files_in(folder, &["esm", "esp"])?;
        let found = in_order(game, found);
        plugins.extend(
            found
                .into_iter()
                .filter(|name| !has(&plugins, name))
                .collect::<Vec<_>>(),
        );
    }
    // A plugin that everything can build on comes before one that builds on others, also when a mod brings it.
    plugins.sort_by_key(|name| !ends_with(name, ".esm"));
    // The file of the last folder is the one that is read.
    let found: Vec<_> = folders().rev().cloned().collect();
    let plugins = after_their_masters(plugins, |name| {
        let mut files = found.iter().filter_map(|folder| masters_of(folder, name));
        files.next().unwrap_or_default()
    });

    // The menus have their fonts and their colours from it too.
    let ini = data.parent().map(|folder| folder.join(DEFAULT_INI));
    let ini = ini.filter(|ini| ini.is_file());
    let listed = ini.as_deref().map(listed);
    let mut found = Vec::new();
    for folder in folders() {
        found.extend(
            files_in(folder, &["bsa"])?
                .into_iter()
                .map(|name| folder.join(name)),
        );
    }
    let archives = archives(found, &listed.unwrap_or_default(), &plugins);

    let games = Played::with(game, &plugins).games.to_vec();
    let folders = folders().cloned().collect();
    let plan = plan(folders, archives, plugins, home);
    let inis = ini.iter().map(|ini| ini.to_string_lossy().into_owned());
    let inis = inis.collect();
    Ok(LaunchPlan {
        games,
        inis,
        ..plan
    }
    .sealed())
}

/// The launch plan of these folders. The archives come before the loose files, as in a game, and are here in the order in which
/// it loads them. Of two with the same file the one that is loaded first wins, and a plan has the weakest first.
pub fn plan(
    folders: Vec<PathBuf>,
    archives: Vec<PathBuf>,
    plugins: Vec<String>,
    home: &Path,
) -> LaunchPlan {
    let text = |path: PathBuf| path.to_string_lossy().into_owned();
    let plan = LaunchPlan {
        data_folders: folders.into_iter().map(text).collect(),
        archives: archives.into_iter().rev().map(text).collect(),
        plugins,
        saves_folder: text(home.join("saves")),
        overwrite_folder: text(home.join("overwrite")),
        ..LaunchPlan::default()
    };
    plan.sealed()
}

/// The names of the files in a folder that end like this: first all with the first ending, and those in their order.
pub fn files_in(folder: &Path, endings: &[&str]) -> Result<Vec<String>, String> {
    let mut found = Vec::new();
    let entries =
        std::fs::read_dir(folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    for entry in entries {
        let name = entry.map_err(|error| error.to_string())?.file_name();
        let name = name.to_string_lossy().into_owned();
        let ending = Path::new(&name).extension();
        let ending = ending.map(|ending| ending.to_string_lossy().to_lowercase());
        let place = endings
            .iter()
            .position(|one| Some(*one) == ending.as_deref());
        if let Some(place) = place {
            found.push((place, name));
        }
    }
    found.sort();
    Ok(found.into_iter().map(|(_, name)| name).collect())
}

fn has(names: &[String], name: &str) -> bool {
    names.iter().any(|one| one.eq_ignore_ascii_case(name))
}

fn ends_with(name: &str, end: &str) -> bool {
    name.to_lowercase().ends_with(end)
}

/// The game in this folder, and its data folder: the folder itself, or the one in it that has the main file.
fn data_of(folder: &Path) -> Result<(Game, PathBuf), String> {
    let mut folders = vec![folder.to_owned()];
    let inner = std::fs::read_dir(folder)
        .map_err(|error| format!("{}: {error}", folder.display()))?
        .filter_map(Result::ok);
    folders.extend(inner.map(|entry| entry.path()).filter(|path| {
        path.file_name()
            .is_some_and(|name| name.eq_ignore_ascii_case("data"))
    }));
    for data in folders {
        let names = files_in(&data, &["esm"]).unwrap_or_default();
        let game = Game::ALL
            .into_iter()
            .find(|game| has(&names, game.own().main_file));
        if let Some(game) = game {
            return Ok((game, data));
        }
    }
    Err(format!("there is no game in {}", folder.display()))
}

/// The plugins of a folder: the main file of the game, its add-ons as the table has them, and the others by their names.
fn in_order(game: Game, mut names: Vec<String>) -> Vec<String> {
    let own = game.own();
    let known: Vec<_> = std::iter::once(&own.main_file).chain(own.dlc).collect();
    names.sort_by_key(|name| {
        let place = known.iter().position(|one| one.eq_ignore_ascii_case(name));
        place.unwrap_or(usize::MAX)
    });
    names
}

/// What this plugin of the folder builds on, by its header. Nothing when there is no such file, and nothing in one that cannot
/// be read, which the engine says when it starts.
fn masters_of(folder: &Path, name: &str) -> Option<Vec<String>> {
    let names = files_in(folder, &["esm", "esp"]).ok()?;
    let name = names.iter().find(|one| one.eq_ignore_ascii_case(name))?;
    let header = || -> io::Result<_> {
        let file = File::open(folder.join(name))?;
        let length = file.metadata()?.len();
        read_header_from(file, length, Rules::STRICT)
    };
    let masters = header().map(|header| header.master_names(Encoding::Windows1252));
    Some(masters.unwrap_or_default())
}

/// Each plugin after those that it builds on, and otherwise in this order.
fn after_their_masters(names: Vec<String>, masters: impl Fn(&str) -> Vec<String>) -> Vec<String> {
    let mut left: Vec<_> = names
        .into_iter()
        .map(|name| (masters(&name), name))
        .collect();
    let mut ordered = Vec::with_capacity(left.len());
    while !left.is_empty() {
        let waits = |of: &[String]| left.iter().any(|(_, name)| has(of, name));
        // In a circle everybody waits. Then the first one goes, and the engine says what is wrong with it.
        let next = left.iter().position(|(masters, _)| !waits(masters));
        ordered.push(left.remove(next.unwrap_or(0)).1);
    }
    ordered
}

/// The archives that the settings of a game name, in their order. Without the file there are none.
fn listed(ini: &Path) -> Vec<String> {
    let text = std::fs::read(ini).unwrap_or_default();
    let ini = Ini::parse(&String::from_utf8_lossy(&text));
    let list = ini.get_first("Archive", "SArchiveList").unwrap_or_default();
    let names = list.split(',').map(|name| name.trim().to_owned());
    names.filter(|name| !name.is_empty()).collect()
}

/// The archives in the order in which the game loads them, which `nvdata_precedence::ArchiveTier` has: those in the list of the
/// settings, those that belong to no plugin, and then those that are named like a plugin, in the order of the plugins.
///
/// An archive of a mod that belongs to no plugin is loaded by no game, but its folder was named to be seen, so it counts.
fn archives(found: Vec<PathBuf>, listed: &[String], plugins: &[String]) -> Vec<PathBuf> {
    let name = |path: &Path| {
        let name = path.file_name().unwrap_or_default();
        name.to_string_lossy().to_lowercase()
    };
    let place = |path: &PathBuf| {
        let name = name(path);
        if let Some(place) = listed
            .iter()
            .position(|one| one.eq_ignore_ascii_case(&name))
        {
            return (0, place);
        }
        let of = |plugin: &String| {
            let stem = plugin.to_lowercase();
            let stem = stem.rsplit_once('.').map_or("", |(stem, _)| stem);
            name.starts_with(stem)
        };
        plugins
            .iter()
            .position(of)
            .map_or((1, 0), |place| (2, place))
    };
    // Of two archives with one name, that of the last folder is there.
    let mut seen = BTreeSet::new();
    let mut found: Vec<_> = found
        .into_iter()
        .rev()
        .filter(|path| seen.insert(name(path)))
        .collect();
    found.sort_by_key(|path| (place(path), name(path)));
    found
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::TempDir;
    use nvdata_testkit::plugin_file::PluginFile;

    use super::*;

    #[test]
    fn a_game_and_its_mods_become_a_plan_in_the_order_of_the_game() {
        for game in Game::ALL {
            let home = TempDir::new("town-walk-game");
            let own = game.own();
            let (data, mods) = (home.path().join("data"), home.path().join("mod"));
            for folder in [&data, &mods] {
                std::fs::create_dir(folder).unwrap();
            }
            let write = |folder: &Path, name: &str| std::fs::write(folder.join(name), "").unwrap();
            let [first, .., last] = own.dlc else {
                panic!("the table has the add-ons");
            };
            let of_last = last.replace(".esm", " - Main.bsa");
            for name in [
                "Above.esp",
                last,
                own.main_file,
                first,
                "Zz.bsa",
                &of_last,
                "Words.bsa",
                "Things.bsa",
            ] {
                write(&data, name);
            }
            for name in ["Mod.esp", "Mod.bsa", "Below.esm", "above.esp"] {
                write(&mods, name);
            }
            let ini = "[Archive]\nSArchiveList=Things.bsa, Words.bsa\n";
            std::fs::write(home.path().join(DEFAULT_INI), ini).unwrap();

            for folder in [home.path(), &data] {
                let plan = plan_of(folder, std::slice::from_ref(&mods), home.path()).unwrap();
                assert_eq!(plan.played().unwrap().runs(), game);
                let plugins = [
                    own.main_file,
                    first,
                    last,
                    "Below.esm",
                    "Above.esp",
                    "Mod.esp",
                ];
                assert_eq!(plan.plugins, plugins);
                let archives = plan.archives.iter().map(|path| Path::new(path).file_name());
                let archives: Vec<_> = archives.map(|name| name.unwrap().to_owned()).collect();
                // The game loads them from the end of this, and what is loaded first wins.
                let expected = ["Mod.bsa", &of_last, "Zz.bsa", "Words.bsa", "Things.bsa"];
                assert_eq!(archives, expected);
                assert_eq!(plan.data_folders.len(), 2);
            }
            assert!(plan_of(&mods, &[], home.path()).is_err());
        }
    }

    #[test]
    fn a_plugin_comes_after_those_that_it_builds_on() {
        let home = TempDir::new("town-walk-masters");
        let (data, mods) = (home.path().join("data"), home.path().join("mod"));
        let main = Game::ALL[0].own().main_file;
        let write = |folder: &Path, name: &str, masters: &[&str]| {
            std::fs::create_dir_all(folder).unwrap();
            let file = masters
                .iter()
                .fold(PluginFile::new(), |file, name| file.master(name));
            std::fs::write(folder.join(name), file.build()).unwrap();
        };
        write(&data, main, &[]);
        write(&data, "Late.esm", &[main]);
        write(&mods, "Above.esm", &[main, "late.esm", "Below.esm"]);
        write(&mods, "Below.esm", &[main]);
        write(&mods, "Late.esm", &[main, "Under.esm"]);
        write(&mods, "Under.esm", &["Nowhere.esm"]);
        let plan = plan_of(home.path(), &[mods], home.path()).unwrap();
        let expected = [main, "Below.esm", "Under.esm", "Late.esm", "Above.esm"];
        assert_eq!(plan.plugins, expected);

        let circle = |name: &str| vec![if name == "a" { "b" } else { "a" }.to_owned()];
        let names = ["a", "b", "c"].map(str::to_owned).to_vec();
        assert_eq!(after_their_masters(names, circle), ["a", "b", "c"]);
    }
}
