// SPDX-License-Identifier: GPL-3.0-only
//! What this crate writes for a made-up world is what `nvdata-lod` reads, by which the engine finds the far land.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    reason = "a cell has a small number"
)]

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use lodwright_core::land::CellHeights;
use lodwright_core::objects::Instance;
use lodwright_core::plugin::{DeclaredBounds, Placement};
use lodwright_core::terrain::TerrainSettings;
use lodwright_core::trees::{TreeBase, TreeRef};
use lodwright_core::worldspace::Worldspace;
use lodwright_gen::{
    Assets, FileRecord, Options, Surfaces, generate_objects_with_progress, generate_terrain,
    generate_trees,
};
use nvdata_dds::{EncodeOptions, Filter, Format, Image, Quality, encode};
use nvdata_lod::block::{FarBlock, PartKind};
use nvdata_lod::files::{FarFiles, WorldFiles};
use nvdata_lod::kinds::TreeKinds;
use nvdata_lod::names::{BlockId, FarFile, LEVELS, parse, tree_atlas_path};
use nvdata_lod::settings::LodSettings;
use nvdata_lod::trees::parse_block;
use nvdata_nif::model::{Model, ModelPart};

const WORLD: &str = "Mojave";
const CELL: f32 = 4096.0;
/// The south-west cell. Neither number is a multiple of 4.
const CORNER: (i32, i32) = (-5, 3);

struct Memory(HashMap<String, Vec<u8>>);

impl Assets for Memory {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        let path = path.to_ascii_lowercase().replace('\\', "/");
        self.0.get(&path).cloned()
    }
}

fn picture(size: u32, format: Format) -> Vec<u8> {
    let pixels = [90, 120, 60, 255].repeat((size * size) as usize);
    let options = EncodeOptions {
        format,
        mips: false,
        filter: Filter::Box,
        quality: Quality::Fast,
    };
    encode(&Image::new(size, size, pixels).unwrap(), &options).unwrap()
}

/// The files that the maker of far things and of far trees takes.
fn sources() -> Memory {
    let wall = ModelPart {
        positions: vec![[0.0; 3], [100.0, 0.0, 0.0], [0.0, 100.0, 0.0]],
        normals: Some(vec![[0.0, 0.0, 1.0]; 3]),
        uv: Some(vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]]),
        triangles: vec![[0, 1, 2]],
        textures: vec!["textures\\a\\wall.dds".to_owned()],
        ..ModelPart::default()
    };
    let wall = Model {
        parts: vec![wall],
        left_out: Vec::new(),
    };
    let wall = wall.to_file().unwrap().write().unwrap();
    let billboard = "textures/terrain/lodgen/a.esm/oak_00000100.dds";
    let files = [
        ("meshes/a/wall_lod.nif", wall),
        ("textures/a/wall.dds", picture(128, Format::Bc1)),
        (billboard, picture(64, Format::Bc3)),
    ];
    Memory(files.map(|(path, bytes)| (path.to_owned(), bytes)).into())
}

/// The middle of a cell.
fn middle(cell: (i32, i32)) -> [f32; 3] {
    [cell.0, cell.1, 0].map(|n| (n as f32 + 0.5) * CELL)
}

fn thing(cell: (i32, i32), reference: u32, high_priority: bool) -> Instance {
    Instance {
        base: 1,
        signature: *b"STAT",
        model: "a\\Wall.nif".to_owned(),
        placement: Placement {
            pos: middle(cell),
            rot: [0.0; 3],
            scale: 1.0,
        },
        high_priority,
        has_tree_lod: false,
        reference,
        reference_plugin: 0,
        base_plugin: 0,
        flagged_by: 0,
        part: false,
        cell: None,
    }
}

/// Writes the far land of a world of 10 by 9 cells, with water in the first one, and gives the names of the files.
fn written(out: &Path) -> Vec<FileRecord> {
    let (west, south) = CORNER;
    let cells = (west..west + 10).flat_map(|x| (south..south + 9).map(move |y| (x, y)));
    let height = |(x, y): (i32, i32)| CellHeights::flat(100.0 + 8.0 * (x * y).abs() as f32);
    let mut world = Worldspace::from_cells(1, WORLD, cells.map(|cell| (cell, height(cell))));
    // Its record says that it has 100 by 100 cells, so it gets every level.
    let min = [west, south].map(|cell| cell as f32 * CELL);
    let max = min.map(|corner| corner + 99.0 * CELL);
    world = world.with_declared_bounds(DeclaredBounds { min, max });
    world.set_cell_water(west, south, true, Some(1_000.0));
    let settings = TerrainSettings::default();
    let mut files = generate_terrain(&world, &settings, out, &Options::default())
        .unwrap()
        .files;
    let things = [
        thing((-5, 3), 1, false),
        thing((-2, 6), 2, true),
        thing((3, 9), 3, false),
    ];
    let surfaces = Surfaces {
        grid_anchor: CORNER,
        ..Surfaces::default()
    };
    let assets = sources();
    let report =
        generate_objects_with_progress(WORLD, &things, &assets, out, surfaces, &mut |_, _| {});
    files.extend(report.unwrap().files);
    let oak = TreeBase {
        form_id: 0x100,
        signature: *b"TREE",
        model: "oak.spt".to_owned(),
        bounds: Some([-100, -100, 0, 100, 100, 300]),
        plugin: 0,
    };
    let trees = [(-5, 3), (2, 10), (3, 3)].map(|cell| TreeRef {
        base: 0x100,
        pos: middle(cell),
        scale: 1.5,
        reference: 0x200 + cell.0.unsigned_abs(),
        hidden: false,
        fallen: false,
    });
    let plugins = ["A.esm".to_owned()];
    let report = generate_trees(WORLD, CORNER, &[oak], &trees, &plugins, &assets, out);
    files.extend(report.unwrap().files);
    files
}

fn folder() -> PathBuf {
    let out = std::env::temp_dir().join(format!("lodwright-far-land-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    out
}

#[test]
fn every_file_that_is_written_is_found_and_read() {
    let out = folder();
    let files = written(&out);
    let paths: Vec<&str> = files.iter().map(|file| file.path.as_str()).collect();
    let read = |file: FarFile| std::fs::read(out.join(file.path(WORLD).unwrap())).unwrap();

    // Every file is one that the names know, but for the pictures that all blocks share.
    let unknown: BTreeSet<&str> = paths
        .iter()
        .filter(|p| parse(p).is_none())
        .copied()
        .collect();
    let shared = [
        "textures/landscape/lod/mojave/blocks/mojave.buildings.dds",
        "textures/landscape/lod/mojave/blocks/mojave.buildings_n.dds",
        tree_atlas_path(WORLD),
    ];
    assert_eq!(unknown, shared.into());

    let all = FarFiles::among(paths);
    let mut world: WorldFiles = all.of(WORLD).unwrap().clone();
    let settings = LodSettings::parse(&read(FarFile::Settings)).unwrap();
    assert_eq!(settings.south_west, (-5, 3));
    // The blocks say the same as the settings.
    let corner = world.corner(Some(&settings));
    assert_eq!((corner, world.corner(None)), ([-5, 3], [-5, 3]));
    assert_eq!(world.take_strays(corner), []);

    // Each level covers every cell of the world once, and its blocks are where their names say.
    assert_eq!((&world.colours, &world.normals), (&world.land, &world.land));
    let levels: BTreeSet<u32> = world.land.iter().map(|id| id.level).collect();
    assert_eq!(levels, LEVELS.into());
    for level in LEVELS {
        for cell in [[-5, 3], [4, 11], [0, 7]] {
            assert!(world.land.contains(&BlockId::around(cell, level, corner)));
        }
    }
    let mut wet = 0;
    for id in &world.land {
        let block = FarBlock::land(&read(FarFile::Land(*id)), *id).unwrap();
        let kinds: Vec<_> = block.parts.iter().map(|part| part.kind).collect();
        assert_eq!(kinds[0], PartKind::Land);
        assert!(kinds[1..].iter().all(|kind| *kind == PartKind::Water));
        wet += usize::from(kinds.len() > 1);
        let pictures = &block.parts[0].pictures;
        assert!(pictures.iter().all(Option::is_some), "{pictures:?}");
    }
    assert_eq!(wet, LEVELS.len(), "one block of each level has the water");

    // A thing is in one block, and one with high priority also in the block of those.
    let blocks = [(-5, 3), (3, 7)].map(|(x, y)| BlockId { level: 4, x, y });
    assert_eq!(
        (&world.things, &world.high_things),
        (&blocks.into(), &[blocks[0]].into())
    );
    let count = |file| {
        let block = FarBlock::things(&read(file)).unwrap();
        assert_eq!(block.left_out, []);
        block.parts.iter().map(|part| part.triangles).sum::<usize>()
    };
    let counts = [
        FarFile::Things(blocks[0]),
        FarFile::Things(blocks[1]),
        FarFile::HighThings(blocks[0]),
    ];
    assert_eq!(counts.map(count), [2, 1, 1]);

    // Every tree is in the block of its cell, with the size of its kind and its own.
    let kinds = TreeKinds::read(&read(FarFile::TreeKinds)).unwrap();
    assert_eq!(kinds.len(), 1);
    let mut trees = 0;
    for id in &world.trees {
        let found = kinds.trees(&parse_block(&read(FarFile::Trees(*id))).unwrap());
        assert_eq!(found.left_out, 0);
        for tree in &found.trees {
            let cell = [tree.pos[0], tree.pos[1]].map(|n| (n / CELL).floor() as i32);
            assert_eq!(BlockId::around(cell, 8, corner), *id);
            assert!(tree.height > 0.0);
        }
        trees += found.trees.len();
    }
    assert_eq!((trees, world.trees.len()), (3, 2));
    let _ = std::fs::remove_dir_all(&out);
}
