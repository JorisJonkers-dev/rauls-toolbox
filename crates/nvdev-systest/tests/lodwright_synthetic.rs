// SPDX-License-Identifier: GPL-3.0-only
//! LOD generation on a synthetic world: plan, generate, verify.
//!
//! Joins: `nvdev-synth` (a fake install with a worldspace, objects, trees and mods), `lodwright-api` (the run),
//! `lodwright-contract` (the manifest) and the kernel readers of `nvdata-nif` and `nvdata-dds`. What no lower level
//! could show: that a whole install, as written to a folder (plugins in load order with masters, overrides,
//! loose assets), gives terrain, object and tree LOD for exactly the blocks the world's content calls for, that
//! the meshes and textures read back, that the objects lie inside the block they are in, and that a mod which moves
//! or disables one reference changes only the files of its block. Unit tests of each piece are in the crates.

#![allow(
    clippy::case_sensitive_file_extension_comparisons,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::items_after_statements,
    clippy::too_many_lines,
    clippy::needless_range_loop,
    clippy::similar_names,
    clippy::float_cmp
)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use lodwright_api::{CancelToken, GenerateOutcome, GenerateRequest, NoProgress, generate};
use lodwright_contract::{MANIFEST_FILE, Manifest, Request, ResultDoc};
use nvdata_testkit::TempDir;
use nvdev_synth::builder::{HIGH_PRIORITY_LOD, VISIBLE_WHEN_DISTANT};
use nvdev_synth::model::{
    AbsId, CellModel, Edits, INITIALLY_DISABLED, Kind, PluginModel, RefModel, World, WorldModel,
};
use nvdev_synth::write::write_install;
use nvdev_synth::{Game, Size, Spec, build};

const WORLD: &str = "synthlandnv";

struct Run {
    _game: TempDir,
    out: TempDir,
    data: std::path::PathBuf,
}

fn install(world: &World) -> Run {
    let game = TempDir::new("lod-game");
    write_install(world, game.path()).unwrap();
    let data = game.path().join("Data");
    Run {
        _game: game,
        out: TempDir::new("lod-out"),
        data,
    }
}

fn run(run: &Run, plugins: &[String]) -> ResultDoc {
    let names: Vec<&str> = plugins.iter().map(String::as_str).collect();
    let out = run.out.path().join("lod");
    let request = Request::new(run.data.to_str().unwrap(), &names, out.to_str().unwrap());
    match generate(
        &GenerateRequest::new(request),
        &mut NoProgress,
        &CancelToken::new(),
    ) {
        Ok(GenerateOutcome::Done { result }) => *result,
        other => panic!("{other:?}"),
    }
}

fn out_dir(run: &Run) -> std::path::PathBuf {
    run.out.path().join("lod")
}

fn manifest(run: &Run) -> Manifest {
    serde_json::from_slice(&std::fs::read(out_dir(run).join(MANIFEST_FILE)).unwrap()).unwrap()
}

/// The digest of every file of the manifest, by path.
fn digests(run: &Run) -> BTreeMap<String, String> {
    manifest(run)
        .files
        .into_iter()
        .map(|f| (f.path, f.digest))
        .collect()
}

/// A reference as it stands after every plugin's overrides, with its cell.
struct Standing {
    pos: [f32; 3],
    flags: u32,
    base: AbsId,
    cell: (i32, i32),
}

/// The references of the main world after overrides, deletions included, and the winning flags of each base.
fn standing(world: &World, upto: usize) -> (Vec<Standing>, BTreeMap<AbsId, (Kind, u32)>) {
    let main = world.main_world().id;
    let mut refs: BTreeMap<AbsId, Standing> = BTreeMap::new();
    let mut bases: BTreeMap<AbsId, (Kind, u32)> = BTreeMap::new();
    for p in world.install.plugins.iter().take(upto) {
        for b in &p.bases {
            bases.insert(b.id, (b.kind, b.flags));
        }
        for w in p.worlds.iter().filter(|w| w.id == main) {
            for c in &w.cells {
                for r in &c.refs {
                    if r.flags & nvdev_synth::model::DELETED != 0 {
                        refs.remove(&r.id);
                    } else {
                        refs.insert(
                            r.id,
                            Standing {
                                pos: r.pos,
                                flags: r.flags,
                                base: r.base,
                                cell: (c.x, c.y),
                            },
                        );
                    }
                }
            }
        }
    }
    (refs.into_values().collect(), bases)
}

/// The origin of the block of `cell` at `level_cells` cells per block, on the grid anchored at the world's lowest cell.
fn block_of(anchor: (i32, i32), cell: (i32, i32), level_cells: i32) -> (i32, i32) {
    (
        anchor.0 + (cell.0 - anchor.0).div_euclid(level_cells) * level_cells,
        anchor.1 + (cell.1 - anchor.1).div_euclid(level_cells) * level_cells,
    )
}

fn anchor(world: &World) -> (i32, i32) {
    let cells = &world.main_world().cells;
    (
        cells.iter().map(|c| c.x).min().unwrap(),
        cells.iter().map(|c| c.y).min().unwrap(),
    )
}

fn terrain_path(x: i32, y: i32) -> String {
    format!("meshes/landscape/lod/{WORLD}/{WORLD}.level4.x{x}.y{y}.nif")
}

fn object_path(x: i32, y: i32, high: bool) -> String {
    let h = if high { "high." } else { "" };
    format!("meshes/landscape/lod/{WORLD}/blocks/{WORLD}.level4.{h}x{x}.y{y}.nif")
}

fn tree_path(x: i32, y: i32) -> String {
    format!("meshes/landscape/lod/{WORLD}/trees/{WORLD}.level8.x{x}.y{y}.dtl")
}

struct Expected {
    terrain: BTreeSet<(i32, i32)>,
    objects: BTreeSet<(i32, i32)>,
    high: BTreeSet<(i32, i32)>,
    trees: BTreeSet<(i32, i32)>,
}

fn expected(world: &World, upto: usize) -> Expected {
    let a = anchor(world);
    let (refs, bases) = standing(world, upto);
    let mut e = Expected {
        terrain: world
            .main_world()
            .cells
            .iter()
            .map(|c| block_of(a, (c.x, c.y), 4))
            .collect(),
        objects: BTreeSet::new(),
        high: BTreeSet::new(),
        trees: BTreeSet::new(),
    };
    for r in refs.iter().filter(|r| r.flags & INITIALLY_DISABLED == 0) {
        let (kind, flags) = bases[&r.base];
        if kind == Kind::Tree {
            e.trees.insert(block_of(a, r.cell, 8));
        } else if flags & VISIBLE_WHEN_DISTANT != 0 && matches!(kind, Kind::StaticLod | Kind::Large)
        {
            e.objects.insert(block_of(a, r.cell, 4));
            if flags & HIGH_PRIORITY_LOD != 0 {
                e.high.insert(block_of(a, r.cell, 4));
            }
        }
    }
    e
}

fn read_files(dir: &Path) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    fn walk(root: &Path, dir: &Path, out: &mut BTreeSet<String>) {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(root, &p, out);
            } else {
                out.insert(
                    p.strip_prefix(root)
                        .unwrap()
                        .to_string_lossy()
                        .replace('\\', "/"),
                );
            }
        }
    }
    walk(dir, dir, &mut out);
    out
}

#[test]
fn terrain_object_and_tree_lod_exist_for_every_block_the_world_calls_for() {
    let world = build(Spec::new(Game::NewVegas, Size::Small, 1));
    let r = install(&world);
    let result = run(&r, &world.load_order());
    assert_eq!(result.code, "generated", "{result:?}");
    let files = read_files(&out_dir(&r));
    let want = expected(&world, world.install.plugins.len());
    assert!(want.terrain.len() >= 4 && !want.objects.is_empty() && !want.trees.is_empty());
    for (x, y) in &want.terrain {
        assert!(files.contains(&terrain_path(*x, *y)), "terrain {x},{y}");
        for kind in ["diffuse", "normals"] {
            let tex =
                format!("textures/landscape/lod/{WORLD}/{kind}/{WORLD}.n.level4.x{x}.y{y}.dds");
            assert!(files.contains(&tex), "{tex}");
        }
    }
    for (x, y) in &want.objects {
        assert!(
            files.contains(&object_path(*x, *y, false)),
            "objects {x},{y}"
        );
    }
    for (x, y) in &want.high {
        assert!(files.contains(&object_path(*x, *y, true)), "high {x},{y}");
    }
    for (x, y) in &want.trees {
        assert!(files.contains(&tree_path(*x, *y)), "trees {x},{y}");
    }
    // and no block of a kind the world has nothing for
    let object_files = files
        .iter()
        .filter(|f| f.contains("/blocks/") && !f.contains(".high.") && f.ends_with(".nif"))
        .count();
    assert_eq!(object_files, want.objects.len());
    let tree_files = files.iter().filter(|f| f.ends_with(".dtl")).count();
    assert_eq!(tree_files, want.trees.len());
}

#[test]
fn the_meshes_and_textures_read_back_and_the_objects_lie_inside_their_block() {
    let world = build(Spec::new(Game::NewVegas, Size::Small, 2));
    let r = install(&world);
    run(&r, &world.load_order());
    let out = out_dir(&r);
    for f in manifest(&r).files {
        let bytes = std::fs::read(out.join(&f.path)).unwrap();
        if f.path.ends_with(".nif") {
            nvdata_nif::NifFile::read(&bytes).unwrap_or_else(|e| panic!("{}: {e}", f.path));
        } else if f.path.ends_with(".dds") {
            nvdata_dds::read_header(&bytes).unwrap_or_else(|e| panic!("{}: {e}", f.path));
        }
    }
    let a = anchor(&world);
    let (refs, bases) = standing(&world, world.install.plugins.len());
    let mut checked = 0;
    for (bx, by) in &expected(&world, world.install.plugins.len()).objects {
        let nif = nvdata_nif::NifFile::read(
            &std::fs::read(out.join(object_path(*bx, *by, false))).unwrap(),
        )
        .unwrap();
        let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
        for block in &nif.blocks {
            if let nvdata_nif::Body::TriShapeData(d) = &block.body {
                for v in d.geometry.vertices.as_ref().unwrap() {
                    for i in 0..2 {
                        lo[i] = lo[i].min(v[i]);
                        hi[i] = hi[i].max(v[i]);
                    }
                }
            }
        }
        for r in refs.iter().filter(|r| {
            let (kind, flags) = bases[&r.base];
            r.flags & INITIALLY_DISABLED == 0
                && flags & VISIBLE_WHEN_DISTANT != 0
                && matches!(kind, Kind::StaticLod | Kind::Large)
                && block_of(a, r.cell, 4) == (*bx, *by)
        }) {
            // the vertices of a block file are relative to the block's south-west corner
            let local = [
                r.pos[0] - *bx as f32 * 4096.0,
                r.pos[1] - *by as f32 * 4096.0,
            ];
            assert!(
                (lo[0]..=hi[0]).contains(&local[0]) && (lo[1]..=hi[1]).contains(&local[1]),
                "a reference at {local:?} (block-relative) is outside its block's mesh bounds {lo:?} {hi:?}"
            );
            checked += 1;
        }
    }
    assert!(checked > 20, "{checked}");
}

#[test]
fn a_second_run_with_nothing_changed_is_up_to_date() {
    let world = build(Spec::new(Game::Fallout3, Size::Small, 3));
    let r = install(&world);
    assert_eq!(run(&r, &world.load_order()).code, "generated");
    let before = digests(&r);
    assert_eq!(run(&r, &world.load_order()).code, "up_to_date");
    assert_eq!(digests(&r), before);
}

/// A mod plugin after the world's plugins, whose only edit is `edit` to the first suitable object reference.
fn with_mod(world: &World, edit: impl Fn(&mut RefModel)) -> (World, (i32, i32)) {
    let mut world = world.clone();
    let (refs, bases) = standing(&world, world.install.plugins.len());
    let target = refs
        .iter()
        .find(|r| {
            r.flags & INITIALLY_DISABLED == 0
                && bases[&r.base].1 & VISIBLE_WHEN_DISTANT != 0
                && bases[&r.base].0 == Kind::StaticLod
        })
        .expect("a static object stands");
    let cell = target.cell;
    let main = world.main_world().clone();
    let (cell_model, original) = main
        .cells
        .iter()
        .find_map(|c| {
            c.refs
                .iter()
                .find(|r| r.base == target.base && r.pos == target.pos)
                .map(|r| (c.clone(), r.clone()))
        })
        .expect("the reference is in the base");
    let mut edited = original;
    edit(&mut edited);
    let index = world.install.plugins.len();
    world.install.plugins.push(PluginModel {
        name: "SynthEdit.esp".to_owned(),
        index,
        master_flag: false,
        masters: (0..index).collect(),
        land_textures: Vec::new(),
        bases: Vec::new(),
        worlds: vec![WorldModel {
            id: main.id,
            name: main.name,
            defines: false,
            heights: main.heights,
            cells: vec![CellModel {
                id: cell_model.id,
                x: cell_model.x,
                y: cell_model.y,
                heights: None,
                water: false,
                textures: None,
                refs: vec![edited],
            }],
        }],
        interiors: Vec::new(),
        edits: Edits::default(),
    });
    (world, cell)
}

fn changed(
    before: &BTreeMap<String, String>,
    after: &BTreeMap<String, String>,
) -> BTreeSet<String> {
    before
        .keys()
        .chain(after.keys())
        .filter(|k| before.get(*k) != after.get(*k))
        .cloned()
        .collect()
}

fn edit_changes_only(edit: fn(&mut RefModel), what: &str) {
    let base_world = build(Spec::new(Game::NewVegas, Size::Small, 7));
    let plain: Vec<String> = base_world.load_order();
    let (world, cell) = with_mod(&base_world, edit);
    let r = install(&world);
    assert_eq!(run(&r, &plain).code, "generated");
    let before = digests(&r);
    let result = run(&r, &world.load_order());
    assert_eq!(result.code, "generated", "{what}: {result:?}");
    let after = digests(&r);
    let block = block_of(anchor(&world), cell, 4);
    let diff = changed(&before, &after);
    assert!(!diff.is_empty(), "{what}: the edit changed nothing");
    let allowed: BTreeSet<String> = [
        object_path(block.0, block.1, false),
        object_path(block.0, block.1, true),
    ]
    .into();
    assert!(
        diff.is_subset(&allowed),
        "{what}: files changed outside the block {block:?}: {:?}",
        diff.difference(&allowed).collect::<Vec<_>>()
    );
    assert!(
        diff.contains(&object_path(block.0, block.1, false)),
        "{what}"
    );
}

#[test]
fn a_moved_reference_in_a_mod_changes_only_the_files_of_its_block() {
    edit_changes_only(|r| r.pos[0] += 96.0, "moved");
}

#[test]
fn a_disabled_reference_in_a_mod_changes_only_the_files_of_its_block() {
    edit_changes_only(|r| r.flags |= INITIALLY_DISABLED, "disabled");
}

#[test]
fn a_deleted_reference_in_a_mod_changes_only_the_files_of_its_block() {
    edit_changes_only(|r| r.flags |= nvdev_synth::model::DELETED, "deleted");
}

#[test]
fn a_plugin_that_changes_no_terrain_keeps_every_terrain_block_up_to_date() {
    let base_world = build(Spec::new(Game::NewVegas, Size::Small, 8));
    let plain = base_world.load_order();
    let (world, _) = with_mod(&base_world, |r| r.pos[0] += 96.0);
    let r = install(&world);
    run(&r, &plain);
    let result = run(&r, &world.load_order());
    let blocks = result.blocks.expect("terrain blocks are counted");
    assert_eq!(blocks.generated, 0, "{blocks:?}");
    assert_eq!(
        blocks.up_to_date,
        expected(&world, world.install.plugins.len()).terrain.len() as u64
    );
}

#[test]
fn the_nine_cell_world_runs_within_a_generous_time_and_memory_bound() {
    let world = build(Spec::new(Game::NewVegas, Size::Tiny, 1));
    assert_eq!(world.main_cells(), 9);
    let r = install(&world);
    lodwright_api::reset_peak_memory();
    let start = std::time::Instant::now();
    let result = run(&r, &world.load_order());
    let took = start.elapsed();
    assert_eq!(result.code, "generated");
    // Recorded on the machine of the run: seconds and peak resident MiB (the peak is reported on Linux only).
    let peak = lodwright_api::peak_memory_mib();
    eprintln!("synthetic 9 cells: {took:?}, peak {peak:?} MiB");
    assert!(took.as_secs() < 30, "{took:?}");
    if let Some(mib) = peak {
        assert!(mib < 1024, "{mib} MiB");
    }
}

#[test]
fn a_large_world_generates_every_block() {
    if !nvdev_synth::large_enabled("a_large_world_generates_every_block") {
        return;
    }
    let world = build(Spec::new(Game::NewVegas, Size::Large, 1));
    let r = install(&world);
    let start = std::time::Instant::now();
    let result = run(&r, &world.load_order());
    eprintln!(
        "synthetic large: {} cells, {:?}, peak {:?} MiB",
        world.main_cells(),
        start.elapsed(),
        lodwright_api::peak_memory_mib()
    );
    assert_eq!(result.code, "generated");
    let files = read_files(&out_dir(&r));
    for (x, y) in &expected(&world, world.install.plugins.len()).terrain {
        assert!(files.contains(&terrain_path(*x, *y)));
    }
}
