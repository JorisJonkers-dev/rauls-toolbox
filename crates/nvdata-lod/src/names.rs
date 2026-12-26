// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-lod
//! The names of the files of far land: folder and file, relative to the data folder, with forward slashes. The functions give
//! the name of a file, and [`parse`] says which file a name means.
//!
//! Names are lower case throughout, as in the game's own archives, so a case-sensitive file system needs no
//! guessing. The strings written inside a NIF keep the world's editor-id case ([`nif_texture_paths`]).
//!
//! Derived from the rows `game-lod-terrain-layout` and `game-lod-object-layout` of the provenance records.

use crate::Error;

/// How many cells a block of far land can have along a side, the finest first.
pub const LEVELS: [u32; 4] = [4, 8, 16, 32];
/// The same for a block of far things.
pub const THINGS_LEVEL: u32 = 4;
/// The same for a list of far trees.
pub const TREES_LEVEL: u32 = 8;

/// A terrain LOD block: its level (cells per block edge) and the cell coordinates of its south-west cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct BlockId {
    /// Cells per block edge: 4, 8, 16 or 32 in practice.
    pub level: u32,
    /// Cell x of the south-west cell, a multiple of `level`.
    pub x: i32,
    /// Cell y of the south-west cell, a multiple of `level`.
    pub y: i32,
}

/// Check that `name` is usable as one path component: not empty, letters, digits, `_`, `-`, `.` and space only,
/// no leading dot.
///
/// # Errors
/// [`Error::WorldName`] otherwise.
pub fn check_world_name(name: &str) -> Result<(), Error> {
    let ok = !name.is_empty()
        && !name.starts_with('.')
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | ' '));
    if ok {
        Ok(())
    } else {
        Err(Error::WorldName(name.to_owned()))
    }
}

// source: game-lod-terrain-layout
fn stem(world: &str, id: BlockId) -> String {
    format!("{world}.level{}.x{}.y{}", id.level, id.x, id.y).to_ascii_lowercase()
}

// source: game-lod-terrain-layout
/// Path of the terrain mesh of `id`.
///
/// # Errors
/// [`Error::WorldName`] when `world` is not a usable name.
pub fn mesh_path(world: &str, id: BlockId) -> Result<String, Error> {
    check_world_name(world)?;
    Ok(format!(
        "meshes/landscape/lod/{}/{}.nif",
        world.to_ascii_lowercase(),
        stem(world, id)
    ))
}

// source: game-lod-terrain-layout
fn texture_name(world: &str, id: BlockId) -> String {
    format!("{world}.n.level{}.x{}.y{}", id.level, id.x, id.y).to_ascii_lowercase()
}

// source: game-lod-terrain-layout
/// Path of the diffuse texture of `id`.
///
/// # Errors
/// [`Error::WorldName`] when `world` is not a usable name.
pub fn diffuse_path(world: &str, id: BlockId) -> Result<String, Error> {
    check_world_name(world)?;
    Ok(format!(
        "textures/landscape/lod/{}/diffuse/{}.dds",
        world.to_ascii_lowercase(),
        texture_name(world, id)
    ))
}

// source: game-lod-terrain-layout
/// Path of the normal map of `id`.
///
/// # Errors
/// [`Error::WorldName`] when `world` is not a usable name.
pub fn normal_path(world: &str, id: BlockId) -> Result<String, Error> {
    check_world_name(world)?;
    Ok(format!(
        "textures/landscape/lod/{}/normals/{}.dds",
        world.to_ascii_lowercase(),
        texture_name(world, id)
    ))
}

// source: game-lod-terrain-block-nif
/// The two texture paths a terrain block NIF carries, diffuse then normal, as the game's own files write them:
/// backslashes, a `Data` prefix and the world's editor-id case.
///
/// # Errors
/// [`Error::WorldName`] when `world` is not a usable name.
pub fn nif_texture_paths(world: &str, id: BlockId) -> Result<[String; 2], Error> {
    check_world_name(world)?;
    let name = format!("{world}.n.Level{}.X{}.Y{}.dds", id.level, id.x, id.y);
    Ok([
        format!("Data\\Textures\\Landscape\\LOD\\{world}\\Diffuse\\{name}"),
        format!("Data\\Textures\\Landscape\\LOD\\{world}\\Normals\\{name}"),
    ])
}

// source: game-lod-object-layout
/// Path of an object LOD block mesh: level 4, at south-west cell (`x`, `y`); `high` selects the high-priority file.
///
/// # Errors
/// [`Error::WorldName`] when `world` is not a usable name.
pub fn object_mesh_path(world: &str, x: i32, y: i32, high: bool) -> Result<String, Error> {
    check_world_name(world)?;
    let level = if high { "level4.high" } else { "level4" };
    Ok(format!(
        "meshes/landscape/lod/{}/blocks/{}.{level}.x{x}.y{y}.nif",
        world.to_ascii_lowercase(),
        world.to_ascii_lowercase()
    ))
}

// source: game-lod-object-layout
/// Paths of the object atlas and its normal atlas.
///
/// # Errors
/// [`Error::WorldName`] when `world` is not a usable name.
pub fn atlas_paths(world: &str) -> Result<[String; 2], Error> {
    atlas_page_paths(world, 0)
}

// source: oracle-object-atlas-pages
/// The atlas name of page `page`: `buildings` for the first, `buildings01`, `buildings02` and so on after it.
fn atlas_name(page: usize) -> String {
    if page == 0 {
        "buildings".to_owned()
    } else {
        format!("buildings{page:02}")
    }
}

/// Paths of atlas page `page` and its normal atlas (page 0 is [`atlas_paths`]).
///
/// # Errors
/// [`Error::WorldName`] when `world` is not a usable name.
pub fn atlas_page_paths(world: &str, page: usize) -> Result<[String; 2], Error> {
    check_world_name(world)?;
    let w = world.to_ascii_lowercase();
    let name = atlas_name(page);
    Ok([
        format!("textures/landscape/lod/{w}/blocks/{w}.{name}.dds"),
        format!("textures/landscape/lod/{w}/blocks/{w}.{name}_n.dds"),
    ])
}

/// The light point texture of the far light points of `world` (`objects.far_lights`): the file path in the output
/// and the path the blocks name. Own design: the game ships no such file. The name in the block has no `Data\`
/// prefix, lower case with `\`, as the game's own glow effects name their textures in an unlit property: tried in
/// the engine, the prefixed name drew nothing.
///
/// # Errors
/// [`Error::WorldName`] when `world` is not a usable name.
pub fn far_lights_texture_paths(world: &str) -> Result<[String; 2], Error> {
    check_world_name(world)?;
    let w = world.to_ascii_lowercase();
    Ok([
        format!("textures/landscape/lod/{w}/blocks/{w}{FAR_LIGHTS}"),
        format!("textures\\landscape\\lod\\{w}\\blocks\\{w}{FAR_LIGHTS}"),
    ])
}

/// What the name of the picture of far lights ends with.
const FAR_LIGHTS: &str = ".farlights.dds";

/// Whether a picture that a block names is that of far lights, of whichever worldspace.
#[must_use]
pub fn is_of_far_lights(picture: &str) -> bool {
    let from = picture.len().checked_sub(FAR_LIGHTS.len());
    let end = from.and_then(|from| picture.get(from..));
    end.is_some_and(|end| end.eq_ignore_ascii_case(FAR_LIGHTS))
}

/// Path of the glow atlas of atlas page `page`: the same layout as the page's atlas, written only when far glow is on
/// and a texture on the page has a glow map.
///
/// # Errors
/// [`Error::WorldName`] when `world` is not a usable name.
pub fn atlas_page_glow_path(world: &str, page: usize) -> Result<String, Error> {
    check_world_name(world)?;
    let w = world.to_ascii_lowercase();
    Ok(format!(
        "textures/landscape/lod/{w}/blocks/{w}.{}_g.dds",
        atlas_name(page)
    ))
}

/// The glow atlas path an object block NIF carries in its texture set's glow slot for atlas page `page`, written like
/// [`nif_atlas_page_paths`].
///
/// # Errors
/// [`Error::WorldName`] when `world` is not a usable name.
pub fn nif_atlas_page_glow_path(world: &str, page: usize) -> Result<String, Error> {
    let [diffuse, _] = nif_atlas_page_paths(world, page)?;
    Ok(format!("{}_g.dds", diffuse.trim_end_matches(".dds")))
}

// source: game-lod-object-block-nif
/// The two paths an object block NIF carries for the atlas and the normal atlas, as the game's own files write
/// them.
///
/// # Errors
/// [`Error::WorldName`] when `world` is not a usable name.
pub fn nif_atlas_paths(world: &str) -> Result<[String; 2], Error> {
    nif_atlas_page_paths(world, 0)
}

/// The two paths an object block NIF carries for atlas page `page` (page 0 is [`nif_atlas_paths`]).
///
/// # Errors
/// [`Error::WorldName`] when `world` is not a usable name.
pub fn nif_atlas_page_paths(world: &str, page: usize) -> Result<[String; 2], Error> {
    check_world_name(world)?;
    let name = atlas_name(page);
    let name = format!("B{}", &name[1..]);
    let base = format!("Data\\Textures\\Landscape\\LOD\\{world}\\Blocks\\{world}.{name}");
    Ok([format!("{base}.dds"), format!("{base}_n.dds")])
}

// source: xedit-tree-lod-files, game-tree-lod-dtl
/// Path of a tree LOD block: level 8, at south-west cell (`x`, `y`).
///
/// # Errors
/// [`Error::WorldName`] when `world` is not a usable name.
pub fn tree_block_path(world: &str, x: i32, y: i32) -> Result<String, Error> {
    check_world_name(world)?;
    let w = world.to_ascii_lowercase();
    Ok(format!(
        "meshes/landscape/lod/{w}/trees/{w}.level8.x{x}.y{y}.dtl"
    ))
}

// source: xedit-tree-lod-files, game-tree-lod-lst
/// Path of the tree type list of a world.
///
/// # Errors
/// [`Error::WorldName`] when `world` is not a usable name.
pub fn tree_list_path(world: &str) -> Result<String, Error> {
    check_world_name(world)?;
    Ok(format!(
        "meshes/landscape/lod/{}/trees/treetypes.lst",
        world.to_ascii_lowercase()
    ))
}

// source: xedit-tree-lod-files
/// Path of the tree billboard atlas: the swamp atlas for worlds whose name starts with `DLC4`, the dead-tree
/// atlas for the others.
#[must_use]
pub fn tree_atlas_path(world: &str) -> &'static str {
    if world
        .get(..4)
        .is_some_and(|p| p.eq_ignore_ascii_case("DLC4"))
    {
        "textures/landscape/trees/treeswamplod.dds"
    } else {
        "textures/landscape/trees/treedeadlod.dds"
    }
}

// source: game-dlodsettings-layout
/// Path of the per-world LOD settings file.
///
/// # Errors
/// [`Error::WorldName`] when `world` is not a usable name.
pub fn settings_path(world: &str) -> Result<String, Error> {
    check_world_name(world)?;
    Ok(format!(
        "lodsettings/{}.dlodsettings",
        world.to_ascii_lowercase()
    ))
}

/// A file of far land of some worldspace, by what is in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum FarFile {
    /// The settings of the worldspace.
    Settings,
    /// The model of a block of land.
    Land(BlockId),
    /// The picture with the colours of a block of land.
    Colours(BlockId),
    /// The picture with the directions of a block of land.
    Normals(BlockId),
    /// The model of a block of far things, whose level is [`THINGS_LEVEL`].
    Things(BlockId),
    /// The same with those things only that are marked to be seen from very far.
    HighThings(BlockId),
    /// The list of far trees of a block, whose level is [`TREES_LEVEL`].
    Trees(BlockId),
    /// The list of the kinds of far trees.
    TreeKinds,
}

impl FarFile {
    /// The path of the file of the worldspace `world`.
    ///
    /// # Errors
    /// [`Error::WorldName`] when `world` is not a usable name.
    pub fn path(self, world: &str) -> Result<String, Error> {
        match self {
            Self::Settings => settings_path(world),
            Self::Land(id) => mesh_path(world, id),
            Self::Colours(id) => diffuse_path(world, id),
            Self::Normals(id) => normal_path(world, id),
            Self::Things(id) => object_mesh_path(world, id.x, id.y, false),
            Self::HighThings(id) => object_mesh_path(world, id.x, id.y, true),
            Self::Trees(id) => tree_block_path(world, id.x, id.y),
            Self::TreeKinds => tree_list_path(world),
        }
    }
}

/// Which file of far land `path` names, and of which worldspace. The path is lower case with forward slashes, as the
/// functions of this module give it, and so is the name of the worldspace. Nothing for every other file, also for one that
/// only looks alike: with another level, or with a number in another spelling.
#[must_use]
pub fn parse(path: &str) -> Option<(&str, FarFile)> {
    let (world, file) = split(path)?;
    let named = file.path(world).is_ok_and(|own| own == path);
    named.then_some((world, file))
}

fn split(path: &str) -> Option<(&str, FarFile)> {
    if let Some(name) = path.strip_prefix("lodsettings/") {
        return Some((name.strip_suffix(".dlodsettings")?, FarFile::Settings));
    }
    if let Some(rest) = path.strip_prefix("textures/landscape/lod/") {
        let (world, rest) = rest.split_once('/')?;
        let (folder, name) = rest.split_once('/')?;
        let id = block(name.strip_suffix(".dds")?, world, ".n")?;
        return match folder {
            "diffuse" => Some((world, FarFile::Colours(id))),
            "normals" => Some((world, FarFile::Normals(id))),
            _ => None,
        };
    }
    let (world, rest) = path
        .strip_prefix("meshes/landscape/lod/")?
        .split_once('/')?;
    let file = if rest == "trees/treetypes.lst" {
        FarFile::TreeKinds
    } else if let Some(name) = rest.strip_prefix("trees/") {
        FarFile::Trees(block(name.strip_suffix(".dtl")?, world, "")?)
    } else if let Some(name) = rest.strip_prefix("blocks/") {
        let name = name.strip_suffix(".nif")?;
        // The word stands between the level and the place, and the name of a worldspace may have it too.
        match name.strip_prefix(world)?.strip_prefix(".level4.high") {
            Some(place) => FarFile::HighThings(at(THINGS_LEVEL, place)?),
            None => FarFile::Things(block(name, world, "")?),
        }
    } else {
        FarFile::Land(block(rest.strip_suffix(".nif")?, world, "")?)
    };
    Some((world, file))
}

/// The block in a name of a file without its ending: the world, `infix`, the level and the place.
fn block(name: &str, world: &str, infix: &str) -> Option<BlockId> {
    let rest = name.strip_prefix(world)?.strip_prefix(infix)?;
    let rest = rest.strip_prefix(".level")?;
    let (level, place) = rest.split_at(rest.find('.')?);
    let level = level.parse().ok()?;
    LEVELS.contains(&level).then(|| at(level, place))?
}

/// The block of a level at the place at the end of a name, such as `.x-4.y8`.
fn at(level: u32, place: &str) -> Option<BlockId> {
    let (x, y) = place.strip_prefix(".x")?.split_once(".y")?;
    Some(BlockId {
        level,
        x: x.parse().ok()?,
        y: y.parse().ok()?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(level: u32, x: i32, y: i32) -> BlockId {
        BlockId { level, x, y }
    }

    #[test]
    fn every_name_says_which_file_it_is() {
        let mut files = vec![FarFile::Settings, FarFile::TreeKinds];
        for (x, y) in [(0, 0), (-64, 32), (-5, 3), (i32::MIN, i32::MAX)] {
            for level in LEVELS {
                let id = at(level, x, y);
                files.extend([
                    FarFile::Land(id),
                    FarFile::Colours(id),
                    FarFile::Normals(id),
                ]);
            }
            files.extend([
                FarFile::Things(at(4, x, y)),
                FarFile::HighThings(at(4, x, y)),
                FarFile::Trees(at(8, x, y)),
            ]);
        }
        // The names of worldspaces may have what stands between the parts of a file name.
        for world in ["mojave", "a.level4.x1.y2", "a.high.b", "a b", "n"] {
            for file in &files {
                let path = file.path(world).unwrap();
                assert_eq!(parse(&path), Some((world, *file)), "{path}");
            }
        }
    }

    #[test]
    fn what_only_looks_alike_is_no_file_of_far_land() {
        for path in [
            "",
            "lodsettings/.dlodsettings",
            "lodsettings/a/b.dlodsettings",
            "lodsettings/w.dlodsettings.bak",
            "meshes/landscape/lod/w/other.level4.x0.y0.nif",
            "meshes/landscape/lod/w/w.level2.x0.y0.nif",
            "meshes/landscape/lod/w/w.level04.x0.y0.nif",
            "meshes/landscape/lod/w/w.level4.x+1.y0.nif",
            "meshes/landscape/lod/w/w.level4.x-0.y0.nif",
            "meshes/landscape/lod/w/w.level4.x0.y99999999999.nif",
            "meshes/landscape/lod/w/w.level4.high.x0.y0.nif",
            "meshes/landscape/lod/w/blocks/w.level8.x0.y0.nif",
            "meshes/landscape/lod/w/blocks/w.high.level4.x0.y0.nif",
            "meshes/landscape/lod/w/trees/w.level4.x0.y0.dtl",
            "meshes/landscape/lod/w.level4.x0.y0.nif",
            "textures/landscape/lod/w/diffuse/w.level4.x0.y0.dds",
            "textures/landscape/lod/w/blocks/w.n.level4.x0.y0.dds",
            "Meshes/Landscape/LOD/w/w.level4.x0.y0.nif",
        ] {
            assert_eq!(parse(path), None, "{path}");
        }
    }
}
