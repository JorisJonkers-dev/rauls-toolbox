// SPDX-License-Identifier: GPL-3.0-only

//! The far land of a game: how many blocks each worldspace has, how many of them are read, and what they take in memory.
//!
//! The name of a worldspace is a word of the game, so the report has numbers for them, the one with the most blocks first.

use std::collections::BTreeSet;

use nvdata_lod::block::{BlockError, FarBlock, PartKind};
use nvdata_lod::files::{FarFiles, WorldFiles};
use nvdata_lod::names::{BlockId, FarFile, diffuse_path, normal_path, tree_atlas_path};
use nvdata_lod::settings::LodSettings;
use nvdata_lod::trees::parse_block;
use nvdata_resolve::FormId;
use nvdata_testkit::game_data::{RootKind, Table, par_map};
use nvdata_vfs::VPath;
use nvengine_assets::AssetSource;
use nvsim_core::Forms;
use nvsim_scenery::far::far_world;

use super::convert::Refused;
use super::{FAR_ROWS, Part, REFUSED_ROWS, START_ROWS};

/// What the worldspaces are called. Those after the last one count as one.
const WORLDS: [&str; 20] = [
    "01", "02", "03", "04", "05", "06", "07", "08", "09", "10", "11", "12", "13", "14", "15", "16",
    "17", "18", "19", "20",
];
const OTHERS: &str = "all others";
/// Several mods can have blocks for one worldspace, so theirs are not told apart.
const OF_MODS: &str = "any";

const ALL: [PartKind; 4] = [
    PartKind::Land,
    PartKind::Water,
    PartKind::Things,
    PartKind::Lights,
];

/// A block that is read: what it takes without its pictures, and those.
type Read = (u64, Vec<String>);

/// How many worldspaces have far land, of their own or of another one.
pub fn worldspaces(
    part: &Part,
    all: impl Iterator<Item = FormId>,
    forms: Forms<'_>,
    table: &mut Table,
) {
    let files = FarFiles::among(part.source.paths().map(VPath::as_str));
    let mut is = |what| table.add(part.root, [START_ROWS, what, "", ""], "number", 1);
    for id in all {
        is("worldspaces");
        let far = far_world(forms, id);
        if far.as_ref().is_some_and(|far| far.id != id) {
            is("worldspaces that show the far land of another one");
        }
        let files = far.and_then(|far| files.of(&far.name));
        if files.is_none_or(WorldFiles::is_empty) {
            is("worldspaces without a file of far land, which `raul lod generate` can make");
        }
    }
}

/// Reads every block of far land.
pub fn blocks(part: &Part, table: &mut Table) {
    let files = FarFiles::among(part.source.paths().map(VPath::as_str));
    let mut worlds: Vec<(&str, WorldFiles)> = files
        .iter()
        .filter(|(_, files)| !files.is_empty())
        .map(|(name, files)| (name, files.clone()))
        .collect();
    let number = |files: &WorldFiles| {
        files.land.len() + files.things.len() + files.high_things.len() + files.trees.len()
    };
    worlds.sort_by_key(|(_, files)| std::cmp::Reverse(number(files)));
    for (at, (name, files)) in worlds.into_iter().enumerate() {
        let world = match part.root {
            RootKind::Mods => OF_MODS,
            _ => WORLDS.get(at).copied().unwrap_or(OTHERS),
        };
        world_of(part, world, name, files, table);
    }
}

fn world_of(
    part: &Part,
    world: &'static str,
    name: &str,
    mut files: WorldFiles,
    table: &mut Table,
) {
    let settings = FarFile::Settings.path(name).ok();
    let settings = settings.and_then(|path| part.source.open(&path).ok());
    let settings = settings.and_then(|bytes| LodSettings::parse(&bytes).ok());
    let corner = files.corner(settings.as_ref());
    let kind = |file: &FarFile| match file {
        FarFile::Land(_) => Some("land"),
        FarFile::Things(_) => Some("things"),
        FarFile::HighThings(_) => Some("things for very far"),
        FarFile::Trees(_) => Some("trees"),
        _ => None,
    };
    let refuse = |table: &mut Table, what, why: Refused| {
        table.add(part.root, [FAR_ROWS, world, what, ""], "refused", 1);
        let row = [REFUSED_ROWS, "a block of far land", why, ""];
        table.add(part.root, row, "files", 1);
    };
    for what in files.take_strays(corner).iter().filter_map(kind) {
        refuse(table, what, "it is not on the grid of its worldspace");
    }
    let WorldFiles {
        land,
        things,
        high_things,
        trees,
        ..
    } = files;
    let all = [
        land.into_iter().map(FarFile::Land).collect(),
        things.into_iter().map(FarFile::Things).collect(),
        high_things.into_iter().map(FarFile::HighThings).collect(),
        trees.into_iter().map(FarFile::Trees).collect::<Vec<_>>(),
    ];
    for some in all {
        let Some(what) = some.first().and_then(kind) else {
            continue;
        };
        let row = [FAR_ROWS, world, what, ""];
        let mut pictures = BTreeSet::new();
        for read in par_map(&some, |file| read(&part.source, name, *file)) {
            match read {
                Ok((bytes, named)) => {
                    table.add(part.root, row, "read", 1);
                    table.add(part.root, row, "refused", 0);
                    table.add(part.root, row, "bytes", bytes);
                    let there = |path: &String| part.source.provider(path).is_some();
                    let without = named.is_empty() || !named.iter().all(there);
                    table.add(part.root, row, "without", without.into());
                    pictures.extend(named);
                }
                Err(why) => refuse(table, what, why),
            }
        }
        // A picture is in memory as it is in its file, and once for all blocks that have it.
        let pictures: Vec<String> = pictures.into_iter().collect();
        let sizes = par_map(&pictures, |path| {
            part.source.open(path).map_or(0, |bytes| bytes.len() as u64)
        });
        table.add(part.root, row, "bytes", sizes.into_iter().sum());
    }
}

fn read(source: &AssetSource, name: &str, file: FarFile) -> Result<Read, Refused> {
    let path = file.path(name).map_err(|_| "it is not found again")?;
    let bytes = source.open(&path);
    let bytes = bytes.map_err(|error| super::open_class(&error))?;
    let (block, id) = match file {
        FarFile::Land(id) => (FarBlock::land(&bytes, id), Some(id)),
        FarFile::Trees(_) => {
            let trees = parse_block(&bytes);
            let trees = trees.map_err(|_| "the reader of its format refuses it")?;
            let bytes = trees.len() * nvdata_lod::trees::TREE_LEN;
            return Ok((bytes as u64, vec![tree_atlas_path(name).to_owned()]));
        }
        _ => (FarBlock::things(&bytes), None),
    };
    let block = block.map_err(|error| match error {
        BlockError::Model(_) => "the reader of its format refuses it",
        BlockError::Nothing(_) => "nothing of what it is for is in it",
        BlockError::Elsewhere => "its land is not where its name says",
    })?;
    Ok((block.bytes(&ALL) as u64, pictures(source, name, id, &block)))
}

/// The pictures of a block: those that it names or, when one of them is not there, those that a block of land has by its name.
fn pictures(
    source: &AssetSource,
    name: &str,
    id: Option<BlockId>,
    block: &FarBlock,
) -> Vec<String> {
    let parts = block.parts.iter();
    let parts = parts.filter(|part| matches!(part.kind, PartKind::Land | PartKind::Things));
    let named = parts.flat_map(|part| part.pictures.iter().flatten());
    let named: BTreeSet<String> = named.map(|path| in_the_data_folder(path)).collect();
    if let Some(id) = id
        && named.iter().any(|path| source.provider(path).is_none())
        && let (Ok(colours), Ok(normals)) = (diffuse_path(name, id), normal_path(name, id))
    {
        return vec![colours, normals];
    }
    named.into_iter().collect()
}

/// The path of a picture below the data folder, which blocks of far land name too.
fn in_the_data_folder(path: &str) -> String {
    let path = path.to_ascii_lowercase().replace('\\', "/");
    path.strip_prefix("data/").unwrap_or(&path).to_owned()
}
