// SPDX-License-Identifier: GPL-3.0-only
//! What the steps of a run hold in memory at once, counted before they start.
//!
//! The counts follow what the steps allocate: the pictures they decode, the pages they fill and what encoding a page
//! takes. They read the header of a texture and never decode it, so finding out takes far less than the step. A count is
//! an upper bound of what a step asks for; what the allocator keeps on top is the caller's margin.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::mem::size_of;

use lodwright_core::footprint;
use lodwright_core::objects::Instance;
use lodwright_core::raster::{BlockGrid, CELL_INTERVALS};
use lodwright_core::terrain::TerrainSettings;
use lodwright_core::texture::TextureResolver;
use lodwright_core::unseen::Span;
use lodwright_core::worldspace::Worldspace;
use nvdata_dds::Image;

use crate::assets::Assets;
use crate::atlas::{Atlas, pack_pages};
use crate::lodmodel::Part;

/// What a step holds at once, in bytes: a part that is there for any number of threads, and a part for each thread.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Need {
    /// Held once.
    pub fixed: u64,
    /// Held by each thread.
    pub per_thread: u64,
}

/// The needs of the parts of a step, which come one after another: the largest counts.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Needs(Vec<Need>);

impl Needs {
    /// A step of one part.
    #[must_use]
    pub fn of(fixed: u64, per_thread: u64) -> Self {
        Self(vec![Need { fixed, per_thread }])
    }

    /// This step, then another part.
    #[must_use]
    pub fn then(mut self, fixed: u64, per_thread: u64) -> Self {
        self.0.push(Need { fixed, per_thread });
        self
    }

    /// The same step while `bytes` more are held.
    #[must_use]
    pub fn beside(mut self, bytes: u64) -> Self {
        for need in &mut self.0 {
            need.fixed += bytes;
        }
        self
    }

    /// Bytes held at once with `threads` threads.
    #[must_use]
    pub fn at(&self, threads: usize) -> u64 {
        let threads = threads.max(1) as u64;
        let with = |n: &Need| n.fixed.saturating_add(n.per_thread.saturating_mul(threads));
        self.0.iter().map(with).max().unwrap_or(0)
    }

    /// The most that one thread holds.
    #[must_use]
    pub fn per_thread(&self) -> u64 {
        self.0.iter().map(|n| n.per_thread).max().unwrap_or(0)
    }
}

/// Bytes of the pixels of a picture.
fn pixels(width: u32, height: u32) -> u64 {
    u64::from(width) * u64::from(height) * 4
}

/// What making a picture smaller takes while it goes: `nvdata_dds::resize` keeps the narrowed rows as four floats a pixel.
fn resizing(new_width: u32, height: u32) -> u64 {
    pixels(new_width, height) * size_of::<f32>() as u64
}

/// What encoding a picture with its smaller levels takes beside the picture: a copy of it, and then either the rows of
/// the first smaller level, or every level and three times the file.
fn encoding(width: u32, height: u32) -> u64 {
    let page = pixels(width, height);
    let half = pixels((width / 2).max(1), (height / 2).max(1));
    page + (resizing((width / 2).max(1), height) + half).max(page * 4 / 3)
}

/// The width and height that the header of a texture file states; `None` when it is none that can be decoded.
pub(crate) fn picture_size(file: &[u8]) -> Option<(u32, u32)> {
    // source: dds-header-layout
    let at = |n: usize| Some(u32::from_le_bytes(*file.get(n..)?.first_chunk::<4>()?));
    let (height, width) = (at(12)?, at(16)?);
    nvdata_dds::check_dimensions(width, height).ok()?;
    file.starts_with(b"DDS ").then_some((width, height))
}

/// A texture that a step reads: the size of its file, and of its picture.
#[derive(Debug, Clone, Copy)]
struct Texture {
    file: u64,
    width: u32,
    height: u32,
}

impl Texture {
    /// `None` when there is no such file, or it is no texture: then a small flat picture takes its place.
    fn look(assets: &dyn Assets, path: &str) -> Option<Self> {
        let bytes = assets.read(path)?;
        let (width, height) = picture_size(&bytes)?;
        Some(Self {
            file: bytes.len() as u64,
            width,
            height,
        })
    }

    /// Read (the packed copy beside the file, at most) and decoded.
    fn reading(self) -> u64 {
        2 * self.file + pixels(self.width, self.height)
    }

    /// Read, decoded, copied once and made smaller.
    fn narrowing(self, new_width: u32) -> u64 {
        self.reading() + pixels(self.width, self.height) + resizing(new_width, self.height)
    }
}

/// The land textures of `world`, reduced: `LandTiles::load_with_threads`, and after it the texture `default`, as the ini of
/// the game names it.
#[must_use]
pub fn land_tiles_needs(
    world: &Worldspace,
    resolver: &TextureResolver,
    default: &str,
    assets: &dyn Assets,
) -> Needs {
    let ids = crate::diffuse::textures_of(world);
    let path = |p: &str| format!("textures/{}", p.replace('\\', "/"));
    let largest = ids
        .iter()
        .flat_map(|id| [resolver.diffuse_path(*id), resolver.normal_path(*id)])
        .flatten()
        .map(path)
        .chain(crate::diffuse::default_texture_paths(default))
        .filter_map(|p| Texture::look(assets, &p))
        .map(|t| t.narrowing(crate::diffuse::TILE))
        .max();
    // the tiles are kept twice: lit, and as they were
    let tiles =
        (ids.len() + 1) as u64 * 2 * (pixels(crate::diffuse::TILE, crate::diffuse::TILE) + 256);
    Needs::of(tiles, largest.unwrap_or(0))
}

/// What the planner of a block mesh holds for each vertex that it may use: the points and the triangles, with those that
/// it has replaced. Measured on rough land that uses every vertex: about 460 bytes, with the mesh and its file.
const PLANNER_PER_VERTEX: u64 = 640;
/// What a worker holds beside its samples, its mesh and its textures: a tile that the game ships, read to compare with or
/// to patch (room for 1024 by 1024 pixels), and small things.
const WORKER_BASE: u64 = 6 * 1024 * 1024;

/// The terrain blocks of `world`: `generate_terrain`.
#[must_use]
pub fn terrain_needs(world: &Worldspace, settings: &TerrainSettings) -> Needs {
    let Some(bounds) = world.bounds() else {
        return Needs::default();
    };
    let sample = size_of::<f32>() as u64;
    let across = |cells: u64| cells * CELL_INTERVALS as u64 + 1;
    let extent = world.lod_extent();
    let filled = extent.map_or(0, |e| u64::from(e.width) * u64::from(e.width));
    // flat land fills the extent, and each level's heights are laid out over whole blocks
    let raster = |level: u32| {
        let Ok(grid) = BlockGrid::anchored(level, world.grid_anchor()) else {
            return 0;
        };
        let (mut low, mut high) = ((bounds.min_x, bounds.min_y), (bounds.max_x, bounds.max_y));
        if let Some(e) = extent {
            low = (low.0.min(e.south_west.0), low.1.min(e.south_west.1));
            high = (high.0.max(e.north_east.0), high.1.max(e.north_east.1));
        }
        let side =
            |first: i32, last: i32| across(u64::from(last.abs_diff(first) + 1) * u64::from(level));
        side(grid.block_of_x(low.0), grid.block_of_x(high.0))
            * side(grid.block_of_y(low.1), grid.block_of_y(high.1))
            * sample
    };
    let highest = extent.map_or(u32::MAX, |e| e.highest_level);
    let written = || settings.levels.iter().filter(|l| l.level <= highest);
    let raster = written().map(|l| raster(l.level)).max();
    // two copies of the world: without its outlying cells, and with flat land in the cells that have none
    let fixed = 2 * footprint::world(world) + filled * footprint::flat_cell() + raster.unwrap_or(0);
    let worker = written().map(|l| {
        let block = across(u64::from(l.level)).pow(2) * sample;
        let planner = l.max_vertices.min(usize::from(u16::MAX)) as u64 * PLANNER_PER_VERTEX;
        let texture = |s: u32| pixels(s, s) + encoding(s, s);
        2 * block
            + planner
                .max(texture(l.diffuse_size))
                .max(texture(l.normal_size))
            + WORKER_BASE
    });
    Needs::of(fixed, worker.max().unwrap_or(0))
}

/// What the search for unseen land holds beside [`terrain_needs`]: the tiles of `world`, and those of the blocks of one
/// level until they are added.
#[must_use]
pub fn unseen_needs(world: &Worldspace) -> u64 {
    let Some(b) = world.bounds() else {
        return 0;
    };
    let width = world.lod_extent().map_or(0, |e| u64::from(e.width));
    // a block of the highest level can reach beyond the land
    let across = |low: i32, high: i32| u64::from(high.abs_diff(low) + 1).max(width) + 32;
    let tiles = across(b.min_x, b.max_x) * across(b.min_y, b.max_y) * 16;
    // a tile has its lowest point, an eye and a mark for water, and in each of four levels a highest point and an answer
    tiles * (9 + 4 * 5 + size_of::<Span>() as u64)
}

/// What the object step has found when its textures come: the models, the keys of their textures, and which other
/// textures belong to a key.
pub(crate) struct Found<'a> {
    pub(crate) models: BTreeMap<&'a str, &'a [Part]>,
    pub(crate) instances: &'a [&'a Instance],
    pub(crate) keys: &'a BTreeSet<String>,
    pub(crate) own_images: &'a BTreeMap<String, Image>,
    /// The atlases of the shipped blocks that shapes were cut from, decoded.
    pub(crate) cut_from: u64,
    /// The texture file of a key; `None` when it has none.
    pub(crate) file_of: &'a dyn Fn(&str) -> Option<String>,
    pub(crate) normal_of: &'a HashMap<String, String>,
    pub(crate) glow_of: &'a HashMap<String, (String, bool)>,
    pub(crate) largest: (u32, u32),
    pub(crate) anchor: (i32, i32),
}

/// Bytes of a vertex of a block: position, normal, tangent, bitangent and texture coordinates.
const BLOCK_VERTEX: u64 = 56;
/// Copies of a block's geometry while it is written: the merged shapes, grown by doubling, the blocks of the file, and
/// its bytes.
const BLOCK_COPIES: u64 = 4;

fn geometry(parts: &[Part]) -> (u64, u64) {
    let sum = |f: fn(&Part) -> usize| parts.iter().map(f).sum::<usize>() as u64;
    (sum(|p| p.vertices.len()), sum(|p| p.triangles.len()))
}

/// The objects of a world: `generate_objects` from its textures on.
pub(crate) fn of_objects(found: &Found<'_>, assets: &dyn Assets) -> Needs {
    let block = |parts: &[Part]| {
        let (vertices, triangles) = geometry(parts);
        vertices * BLOCK_VERTEX + triangles * 6
    };
    let models: u64 = found.models.values().map(|p| 2 * block(p) + 512).sum();
    let own: u64 = found
        .own_images
        .values()
        .map(|i| i.rgba().len() as u64)
        .sum();
    let mut files: HashMap<String, Option<Texture>> = HashMap::new();
    let mut look = |path: &str| {
        let entry = files.entry(path.to_owned());
        *entry.or_insert_with(|| Texture::look(assets, path))
    };
    let mut sizes = Vec::with_capacity(found.keys.len());
    let (mut images, mut reading) = (0, 0);
    for key in found.keys {
        let (width, height) = if let Some(own) = found.own_images.get(key) {
            (own.width(), own.height())
        } else if let Some(t) = (found.file_of)(key).and_then(|path| look(&path)) {
            reading = reading.max(2 * t.file);
            (t.width, t.height)
        } else {
            (8, 8)
        };
        images += pixels(width, height);
        sizes.push((key.clone(), width, height));
    }
    let held = models + own + images;
    let mut needs = Needs::of(models + own + found.cut_from, 0).then(held, reading);
    let native: HashMap<&str, (u32, u32)> = sizes
        .iter()
        .map(|(k, w, h)| (k.as_str(), (*w, *h)))
        .collect();
    for page in pack_pages(&sizes, found.largest) {
        for (fixed, per_thread) in of_page(&page, &native, found, &mut look) {
            needs = needs.then(held + fixed, per_thread);
        }
    }
    // the largest block, as far as its models say: its lights and its water are little beside it
    let mut blocks: HashMap<(i32, i32), u64> = HashMap::new();
    let of_model: HashMap<&str, u64> = found.models.iter().map(|(k, p)| (*k, block(p))).collect();
    for i in found.instances {
        let (x, y) = crate::objects::cell_of(i);
        let (ax, ay) = found.anchor;
        let at = (
            (x - ax).div_euclid(crate::objects::BLOCK_CELLS),
            (y - ay).div_euclid(crate::objects::BLOCK_CELLS),
        );
        let path = crate::objects::lod_model_path(&i.model);
        *blocks.entry(at).or_default() += of_model.get(path.as_str()).copied().unwrap_or(0);
    }
    let block = blocks.into_values().max().unwrap_or(0);
    needs.then(held + block * BLOCK_COPIES, 0)
}

/// The parts of filling one page of an atlas and writing it, beside the pictures that it is filled from.
fn of_page(
    page: &Atlas,
    native: &HashMap<&str, (u32, u32)>,
    found: &Found<'_>,
    look: &mut dyn FnMut(&str) -> Option<Texture>,
) -> Vec<(u64, u64)> {
    let canvas = pixels(page.width, page.height);
    let half_canvas = pixels((page.width / 2).max(4), (page.height / 2).max(4));
    let (mut resized, mut narrowing) = (0, 0);
    let (mut normals, mut reads_normal) = (0, 0);
    let (mut glows, mut reads_glow) = (0, 0);
    for (key, r) in &page.rects {
        let half = ((r.w / 2).max(1), (r.h / 2).max(1));
        if let Some(&(w, h)) = native.get(key.as_str())
            && (w, h) != (r.w, r.h)
        {
            resized += pixels(r.w, r.h);
            narrowing = narrowing.max(resizing(r.w, h));
        }
        if let Some(t) = found.normal_of.get(key).and_then(|n| look(n)) {
            normals += pixels(half.0, half.1);
            reads_normal = reads_normal.max(t.narrowing(half.0));
        }
        if let Some(t) = found.glow_of.get(key).and_then(|(g, _)| look(g)) {
            glows += pixels(half.0, half.1);
            reads_glow = reads_glow.max(t.narrowing(half.0));
        }
    }
    let filled = resized + canvas + half_canvas + normals;
    let glow = filled + glows + half_canvas;
    vec![
        (resized, narrowing),
        (filled, reads_normal),
        (filled + encoding(page.width, page.height), 0),
        (filled + glows, reads_glow),
        (
            glow + encoding((page.width / 2).max(4), (page.height / 2).max(4)),
            0,
        ),
    ]
}

/// The trees of a world: `count` references, billboards of `sizes` (each base's own picture) in an atlas of `atlas`.
pub(crate) fn of_trees(
    count: usize,
    sizes: &[(u32, u32)],
    largest_file: u64,
    atlas: (u32, u32),
) -> Needs {
    const TREE: u64 = 256;
    let images: u64 = sizes.iter().map(|(w, h)| pixels(*w, *h)).sum();
    let held = images + count as u64 * TREE;
    Needs::of(held, 2 * largest_file).then(
        held + pixels(atlas.0, atlas.1) + encoding(atlas.0, atlas.1),
        0,
    )
}

#[cfg(test)]
mod tests {
    use super::{
        Found, Needs, encoding, geometry, land_tiles_needs, of_objects, picture_size, pixels,
        terrain_needs, unseen_needs,
    };
    use crate::lodmodel::Part;
    use lodwright_core::land::CellHeights;
    use lodwright_core::terrain::TerrainSettings;
    use lodwright_core::texture::TextureResolver;
    use lodwright_core::unseen::Span;
    use lodwright_core::worldspace::Worldspace;
    use std::collections::{BTreeMap, BTreeSet, HashMap};
    use std::mem::size_of;

    #[test]
    fn the_search_for_unseen_land_needs_room_for_every_tile_and_two_cells_round_the_land() {
        let world = |cells: &[(i32, i32)]| {
            let flat = cells.iter().map(|at| (*at, CellHeights::flat(0.0)));
            unseen_needs(&Worldspace::from_cells(1, "Flat", flat))
        };
        // Cells (0,0) to (9,1): across x is 10 + 32 = 42, across y is 2 + 32 = 34.
        // Each of the 42 * 34 * 16 tiles holds 9 + 4 * 5 values and a Span.
        let span = size_of::<Span>() as u64;
        assert_eq!(world(&[(0, 0), (9, 1)]), 42 * 34 * 16 * (9 + 4 * 5 + span));
        assert_eq!(world(&[]), 0);
    }

    #[test]
    fn terrain_needs_hold_the_worker_base_beside_the_samples_and_the_mesh() {
        let world = Worldspace::from_cells(1, "W", [((0, 0), CellHeights::flat(0.0))]);
        let needs = terrain_needs(&world, &TerrainSettings::default());
        // A single flat cell: the per-thread need is a few megabytes at most, and
        // the worker base (6 MiB) is part of it, not subtracted from it.
        assert!(needs.per_thread() >= super::WORKER_BASE);
        assert!(needs.per_thread() < 1024 * 1024 * 1024);
    }

    #[test]
    fn geometry_sums_the_vertices_and_triangles_of_the_parts() {
        let part = |vertices: usize, triangles: usize| Part {
            vertices: vec![[0.0; 3]; vertices],
            offset: [0.0; 3],
            normals: None,
            tangents: None,
            uv: Vec::new(),
            triangles: vec![[0; 3]; triangles],
            diffuse: None,
            normal_map: None,
            glow_map: None,
            alpha: false,
            unlit: false,
        };
        let parts = [part(3, 1), part(5, 2)];
        assert_eq!(geometry(&parts), (8, 3));
        assert_eq!(geometry(&[]), (0, 0));
    }

    /// One file, and no other.
    struct One(String, Vec<u8>);

    impl crate::Assets for One {
        fn read(&self, path: &str) -> Option<Vec<u8>> {
            (path == self.0).then(|| self.1.clone())
        }
    }

    #[test]
    fn of_objects_reads_each_texture_file_twice_and_adds_the_pages_to_the_held_bytes() {
        let picture = lodwright_testkit::dds::Pixels::Bc1Transparent;
        let file = lodwright_testkit::dds::build_file(64, 64, 1, &picture);
        let size = file.len() as u64;
        let keys = BTreeSet::from(["a".to_owned()]);
        let file_of = |key: &str| (key == "a").then(|| "textures/a.dds".to_owned());
        let found = Found {
            models: BTreeMap::new(),
            instances: &[],
            keys: &keys,
            own_images: &BTreeMap::new(),
            cut_from: 0,
            file_of: &file_of,
            normal_of: &HashMap::new(),
            glow_of: &HashMap::new(),
            largest: (64, 64),
            anchor: (0, 0),
        };
        let assets = One("textures/a.dds".to_owned(), file);
        let needs = of_objects(&found, &assets);
        // The one key has its file read twice (the packed copy beside it).
        assert_eq!(needs.per_thread(), 2 * size);
        // The pages are added to what is held, not multiplied by it: the held
        // bytes of a 64 by 64 picture are 16 KiB, and a page adds a similar
        // amount, so the total stays well under a megabyte.
        let at = needs.at(1);
        assert!(at > 16 * 1024 && at < 1024 * 1024, "{at}");
    }

    #[test]
    fn the_parts_of_a_step_come_one_after_another_and_threads_add_up() {
        let needs = Needs::of(100, 10).then(20, 40).beside(5);
        assert_eq!([1, 2, 8].map(|t| needs.at(t)), [115, 125, 345]);
        assert_eq!((needs.at(0), needs.per_thread()), (115, 40));
        assert_eq!(Needs::default().at(4), 0);
    }

    #[test]
    fn encoding_a_page_takes_the_page_and_the_floats_of_its_first_smaller_level() {
        // a copy, half the width at the full height as four floats a pixel, and the level itself
        assert_eq!(encoding(64, 64), pixels(64, 64) * 13 / 4);
        assert!(encoding(1, 1) >= pixels(1, 1));
    }

    #[test]
    fn the_default_land_texture_counts_also_when_the_land_names_no_other() {
        let picture = lodwright_testkit::dds::Pixels::Bc1Transparent;
        let mut big = lodwright_testkit::dds::build_file(4, 4, 1, &picture);
        // the header of a picture of 2,048 by 2,048
        big[12..20].copy_from_slice(&[0, 8, 0, 0, 0, 8, 0, 0]);
        let world = Worldspace::from_cells(1, "Flat", [((0, 0), CellHeights::flat(0.0))]);
        let resolver = TextureResolver::from_load_order(&[]).unwrap();
        let least = |file: &str| {
            let one = One(file.to_owned(), big.clone());
            land_tiles_needs(&world, &resolver, "sand.dds", &one).at(1)
        };
        let none = least("textures/landscape/rock.dds");
        for file in [
            "textures/landscape/sand.dds",
            "textures/landscape/sand_n.dds",
        ] {
            assert!(least(file) > none + pixels(2048, 2048), "{file}");
        }
    }

    #[test]
    fn the_size_of_a_picture_comes_from_its_header_alone() {
        let file = lodwright_testkit::dds::build_file(
            64,
            32,
            1,
            &lodwright_testkit::dds::Pixels::Bc1Transparent,
        );
        assert_eq!(picture_size(&file[..64]), Some((64, 32)));
        assert_eq!(picture_size(&file[..14]), None);
        assert_eq!(
            picture_size(b"no texture, but long enough to hold a size"),
            None
        );
    }
}
