// SPDX-License-Identifier: GPL-3.0-only
//! What is there of the Mods and tools that change the picture, the menus or the script extender: names and places
//! alone. No file of a Mod is opened but its `meta.ini`, and nothing is started. [`crate::our_engine`] judges it.

use nvdata_vfs::Vfs;
use nvmod_catalog::EngineMods;
use nvmod_core::games::{GameValues, of_organizer, values};
use nvmod_instance::find_ci;
use nvmod_mo2::metaini::MetaIni;
use std::path::{Path, PathBuf};

/// Where something was found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Place {
    /// In the copy of the game.
    Game,
    /// In the Mod with this name.
    Mod(String),
    /// In Overwrite.
    Overwrite,
}

/// An enabled Mod.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SeenMod {
    /// The name of its folder.
    pub(crate) name: String,
    /// The name of the game in an address of Nexus Mods, and the number of the Mod there.
    pub(crate) number: Option<(&'static str, u64)>,
}

/// A file of the data folder that wins.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SeenFile {
    /// Where it comes from.
    pub(crate) place: Place,
    /// Its path in the data folder, with `/`, as it is spelled there.
    pub(crate) path: String,
}

/// What was seen for one Profile.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Seen {
    /// The names of the files beside the program of the game.
    pub(crate) beside: Vec<String>,
    /// Whether the program of the game may use more memory than it did when it was sold.
    pub(crate) more_memory: bool,
    /// The enabled Mods, the strongest first.
    pub(crate) mods: Vec<SeenMod>,
    /// The files that win and that are worth a look.
    pub(crate) files: Vec<SeenFile>,
}

/// Whether the file at `path` of the data folder is worth a look.
pub(crate) fn is_wanted(path: &str, game: &GameValues, table: &EngineMods) -> bool {
    game.is_of_extender(path) || table.sign_of(path).is_some() || table.by_file(path).is_some()
}

/// The names of the files at the top of `folder`, in their order.
fn names_in(folder: &Path) -> Vec<String> {
    let entries = std::fs::read_dir(folder).into_iter().flatten().flatten();
    let mut names: Vec<String> = entries
        .filter(|entry| !entry.path().is_dir())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// The number on Nexus Mods that the `meta.ini` in `folder` says, with the game it is of: the one that the file names, or
/// `own` when it names none. None for a game that is neither.
fn number_of(folder: &Path, own: &GameValues) -> Option<(&'static str, u64)> {
    let path = find_ci(folder, "meta.ini")?;
    let bytes = nvdata_vfs::limited::read_limited(&path).ok()?;
    let fields = MetaIni::parse(&bytes).fields();
    let named = fields.game_name.filter(|name| !name.trim().is_empty());
    let game = named.map_or(Some(own.game), |name| of_organizer(&name))?;
    let number = fields.modid.filter(|number| *number != 0)?;
    Some((values(game).nexus, number))
}

/// Looks at the copy of the game in `base`, at `mods`, each with its name and its folder, and at `view`, the merged view
/// of the Profile. Without one, only what is beside the program and the Mods themselves are known.
pub(crate) fn look(
    base: &Path,
    more_memory: bool,
    mods: impl IntoIterator<Item = (String, PathBuf)>,
    view: Option<&Vfs>,
    game: &GameValues,
    table: &EngineMods,
) -> Seen {
    let place = |source: &str| match source {
        nvmod_deploy::BASE_SOURCE => Place::Game,
        nvmod_deploy::OVERWRITE_SOURCE => Place::Overwrite,
        name => Place::Mod(name.to_owned()),
    };
    Seen {
        beside: names_in(base),
        more_memory,
        mods: mods
            .into_iter()
            .map(|(name, folder)| SeenMod {
                number: number_of(&folder, game),
                name,
            })
            .collect(),
        files: view
            .into_iter()
            .flat_map(Vfs::winners)
            .filter(|(path, _)| is_wanted(path.as_str(), game, table))
            .map(|(_, winner)| SeenFile {
                place: place(&winner.source),
                path: winner.spelling.clone(),
            })
            .collect(),
    }
}
