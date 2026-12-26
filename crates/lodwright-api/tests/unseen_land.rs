// SPDX-License-Identifier: GPL-3.0-only
//! `terrain.drop_unseen`: whole runs over a made-up world with pits in its land.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use lodwright_api::{CancelToken, GenerateOutcome, GenerateRequest, NoProgress, generate};
use lodwright_contract::{LevelRequest, Request, WARNINGS_FILE};
use lodwright_testkit::land::{Heights, hills_with_pits};
use lodwright_testkit::plugin::{Group, PluginBuilder, Record};
use lodwright_testkit::world::{SyntheticWorld, record_group, world_group, world_plugin};
use lodwright_testkit::{covers, ids};

const CELLS: i32 = 16;
const PITS: u32 = 0xB00;

fn pits(cells: impl Iterator<Item = (i32, i32, Heights)>) -> SyntheticWorld {
    let edge = f32::from(i16::try_from(CELLS).unwrap()) * 4096.0 - 1.0;
    let mut world = SyntheticWorld::new(PITS, "Pits")
        .named()
        .land_data(0.0, 0.0)
        .bounds([0.0, 0.0], [edge, edge]);
    for (x, y, heights) in cells {
        world = world.cell(x, y, heights);
    }
    world
}

/// A data folder with the world, a plugin with a tower in its middle, one that fills the pits with flat land, and one
/// with a child world of low land.
fn data(name: &str) -> PathBuf {
    let top = std::env::temp_dir().join(format!("lodwright-unseen-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&top);
    let data = top.join("data");
    std::fs::create_dir_all(&data).unwrap();
    let put = |file: &str, plugin: Vec<u8>| std::fs::write(data.join(file), plugin).unwrap();
    let all = (0..CELLS * CELLS).map(|i| (i % CELLS, i / CELLS));
    let land = pits(all.clone().map(|(x, y)| (x, y, hills_with_pits(x, y))));
    put("Pits.esm", world_plugin(&[], &land, false));

    let mut place = Vec::new();
    for v in [32_768.0_f32, 32_768.0, 3000.0, 0.0, 0.0, 0.0] {
        place.extend_from_slice(&v.to_le_bytes());
    }
    let bounds = [-100_i16, -100, 0, 100, 100, 30_000];
    let tower = Record::new(*b"STAT", 0x0100_0801)
        .with_subrecord(*b"MODL", b"tower.nif\0".to_vec())
        .with_subrecord(
            *b"OBND",
            bounds.iter().flat_map(|v| v.to_le_bytes()).collect(),
        );
    let placed = Record::new(*b"REFR", 0x0100_0802)
        .with_subrecord(*b"NAME", 0x0100_0801_u32.to_le_bytes().to_vec())
        .with_subrecord(*b"DATA", place);
    let tower = PluginBuilder::new()
        .master("Pits.esm")
        .group(record_group(*b"STAT", vec![tower]))
        .group(world_group(&pits(std::iter::empty()), false))
        .group(Group::new(1, PITS.to_le_bytes()).with(placed))
        .build();
    put("Tower.esp", tower);

    let flat = pits(all.map(|(x, y)| (x, y, Heights::flat(0.0))));
    put("Flat.esp", world_plugin(&["Pits.esm"], &flat, false));

    let town = SyntheticWorld::new(0x0100_0C00, "Town")
        .parent(PITS, 0x02)
        .cell(7, 7, Heights::flat(0.0));
    put("Town.esp", world_plugin(&["Pits.esm"], &town, false));
    data
}

/// The files of a run for the land of `plugins` into an empty folder, without the manifest and the warnings.
fn run(data: &Path, plugins: &[&str], change: impl Fn(&mut Request)) -> BTreeMap<String, Vec<u8>> {
    let files = build(data, plugins, change);
    std::fs::remove_dir_all(data.parent().unwrap().join("out")).unwrap();
    files
}

/// The same into the folder as the run before left it.
fn build(
    data: &Path,
    plugins: &[&str],
    change: impl Fn(&mut Request),
) -> BTreeMap<String, Vec<u8>> {
    let out = data.parent().unwrap().join("out");
    let mut request = Request::new(data.to_str().unwrap(), plugins, out.to_str().unwrap());
    request.worlds = vec!["Pits".to_owned()];
    request.objects.enabled = false;
    request.trees.enabled = false;
    request.terrain.land_textures = false;
    request.limits.threads = Some(4);
    let level = |level| LevelRequest {
        level,
        quality: 10.0,
        max_vertices: 6000,
        diffuse_size: 32,
        normal_size: 32,
        specular_alpha: false,
        skirts: true,
    };
    request.terrain.levels = [4, 8, 16, 32].map(level).to_vec();
    change(&mut request);
    let job = GenerateRequest::new(request);
    match generate(&job, &mut NoProgress, &CancelToken::new()).unwrap() {
        GenerateOutcome::Done { result } => assert_eq!(result.code, "generated"),
        GenerateOutcome::Cancelled => panic!("nobody cancelled"),
    }
    let mut files = BTreeMap::new();
    read(&out, "", &mut files);
    files
}

fn read(dir: &Path, name: &str, into: &mut BTreeMap<String, Vec<u8>>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let name = format!("{name}/{}", path.file_name().unwrap().to_str().unwrap());
        if path.is_dir() {
            read(&path, &name, into);
        } else if !name.ends_with(WARNINGS_FILE) && !name.ends_with("manifest.json") {
            into.insert(name, std::fs::read(path).unwrap());
        }
    }
}

fn unseen(request: &mut Request) {
    request.terrain.drop_unseen = Some(512.0);
}

/// Bytes of the meshes: fewer faces, fewer bytes.
fn meshes(files: &BTreeMap<String, Vec<u8>>) -> usize {
    let nifs = files
        .iter()
        .filter(|(name, _)| name.starts_with("/meshes/"));
    nifs.map(|(_, bytes)| bytes.len()).sum()
}

#[test]
fn faces_that_nobody_sees_go_and_everything_else_stays_as_it_was() {
    covers(&[ids::terrain::mesh::UNSEEN_FACES_HIDDEN]);
    let data = data("less");
    let whole = run(&data, &["Pits.esm"], |_| {});
    let less = run(&data, &["Pits.esm"], unseen);
    assert!(whole.keys().eq(less.keys()));
    let mut cut = 0;
    for (name, bytes) in &whole {
        if bytes != &less[name] {
            assert!(name.starts_with("/meshes/"), "{name}");
            assert!(less[name].len() < bytes.len(), "{name}");
            cut += 1;
        }
    }
    assert!(cut > 4, "{cut} blocks");
    build(&data, &["Pits.esm"], |request| {
        unseen(request);
        for level in &mut request.terrain.levels {
            (level.diffuse_size, level.normal_size) = (256, 256);
        }
    });
    let verified = lodwright_gen::verify_folder(&data.parent().unwrap().join("out"));
    assert!(verified.errors.is_empty(), "{:?}", verified.errors);
    let alone = run(&data, &["Pits.esm"], |request| {
        unseen(request);
        request.limits.threads = Some(1);
    });
    assert!(alone == less, "the number of threads changes the output");
    std::fs::remove_dir_all(data.parent().unwrap()).unwrap();
}

#[test]
fn a_block_that_somebody_sees_from_a_new_place_is_built_again() {
    covers(&[
        ids::terrain::mesh::UNSEEN_FACES_HIDDEN,
        ids::generate::run::TERRAIN_BLOCKS_KEPT,
    ]);
    let data = data("again");
    let fresh = run(&data, &["Pits.esm", "Tower.esp"], unseen);
    let before = build(&data, &["Pits.esm"], unseen);
    assert!(before != fresh, "the tower changes nothing");
    let again = build(&data, &["Pits.esm", "Tower.esp"], unseen);
    assert!(again == fresh, "a kept block hides what the tower sees");
    std::fs::remove_dir_all(data.parent().unwrap()).unwrap();
}

#[test]
fn a_tower_a_child_world_and_the_land_under_the_player_let_him_see_more() {
    covers(&[ids::terrain::mesh::UNSEEN_FACES_HIDDEN]);
    let data = data("more");
    let whole = meshes(&run(&data, &["Pits.esm"], |_| {}));
    let less = meshes(&run(&data, &["Pits.esm"], unseen));
    assert!(less < whole);
    let from_tower = meshes(&run(&data, &["Pits.esm", "Tower.esp"], unseen));
    assert!(from_tower > less, "{from_tower} and {less}");
    let from_town = meshes(&run(&data, &["Pits.esm", "Town.esp"], unseen));
    assert!(from_town > less, "{from_town} and {less}");
    // the far land has its pits, and the land the game loads has none that would hide them
    let over_flat = meshes(&run(&data, &["Pits.esm", "Flat.esp"], |request| {
        unseen(request);
        request.terrain.exclude_plugins = vec!["Flat.esp".to_owned()];
    }));
    assert_eq!(over_flat, whole);
    std::fs::remove_dir_all(data.parent().unwrap()).unwrap();
}
