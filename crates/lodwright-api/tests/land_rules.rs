// SPDX-License-Identifier: GPL-3.0-only
//! `terrain.exclude_plugins` and `terrain.only_plugins`: which plugins' land the far land shows.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use lodwright_api::{CancelToken, Error, GenerateOutcome, GenerateRequest, NoProgress, generate};
use lodwright_contract::{Request, ResultDoc, WARNINGS_FILE, sha256_digest};
use lodwright_testkit::land::Heights;
use lodwright_testkit::world::{SyntheticWorld, world_plugin};
use lodwright_testkit::{covers, ids};

const ISLAND: u32 = 0xB00;

/// A data folder with a world two level 4 blocks wide, a plugin that raises the land of its western cell and floods it,
/// and a plugin that raises the eastern one and has a world of its own.
fn data(name: &str) -> (PathBuf, PathBuf) {
    let top = std::env::temp_dir().join(format!("lodwright-land-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&top);
    let data = top.join("data");
    std::fs::create_dir_all(&data).unwrap();
    let put = |file: &str, plugin: Vec<u8>| std::fs::write(data.join(file), plugin).unwrap();
    let island = SyntheticWorld::new(ISLAND, "Island")
        .named()
        .land_data(0.0, 0.0)
        .cell(0, 0, Heights::flat(16.0))
        .cell(5, 0, Heights::flat(24.0));
    put("Island.esm", world_plugin(&[], &island, false));
    let hill = SyntheticWorld::new(ISLAND, "Island")
        .named()
        .land_data(0.0, 0.0)
        .cell(0, 0, Heights::flat(800.0))
        .cell_water(0, 0, true, Some(900.0));
    put("Hill.esp", world_plugin(&["Island.esm"], &hill, false));
    let ridge = SyntheticWorld::new(ISLAND, "Island")
        .named()
        .land_data(0.0, 0.0)
        .cell(5, 0, Heights::flat(640.0));
    put("Ridge.esp", world_plugin(&["Island.esm"], &ridge, false));
    let reef = SyntheticWorld::new(0x0100_0C00, "Reef").cell(0, 0, Heights::flat(8.0));
    put("Reef.esp", world_plugin(&["Island.esm"], &reef, false));
    (data, top.join("out"))
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|n| (*n).to_owned()).collect()
}

/// A run for the terrain of `plugins` with the rules `exclude` and `only`.
fn run(
    (data, out): &(PathBuf, PathBuf),
    plugins: &[&str],
    exclude: &[&str],
    only: &[&str],
) -> Result<ResultDoc, Error> {
    let mut request = Request::new(data.to_str().unwrap(), plugins, out.to_str().unwrap());
    request.objects.enabled = false;
    request.trees.enabled = false;
    request.terrain.land_textures = false;
    request.limits.threads = Some(1);
    request.terrain.exclude_plugins = names(exclude);
    request.terrain.only_plugins = names(only);
    let job = GenerateRequest::new(request);
    match generate(&job, &mut NoProgress, &CancelToken::new())? {
        GenerateOutcome::Done { result } => Ok(*result),
        GenerateOutcome::Cancelled => panic!("cancelled"),
    }
}

/// The digest of every LOD file of `out`.
fn written(out: &Path) -> BTreeMap<String, String> {
    fn walk(dir: &Path, name: &str, into: &mut BTreeMap<String, String>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let name = format!("{name}/{}", path.file_name().unwrap().to_str().unwrap());
            if path.is_dir() {
                walk(&path, &name, into);
            } else if !name.ends_with(WARNINGS_FILE) && !name.ends_with("manifest.json") {
                into.insert(name, sha256_digest(&std::fs::read(path).unwrap()));
            }
        }
    }
    let mut files = BTreeMap::new();
    walk(out, "", &mut files);
    files
}

#[test]
fn land_that_does_not_count_leaves_the_land_of_the_plugins_before_it() {
    covers(&[ids::objects::selection::TERRAIN_CELL_RULES]);
    let place = data("before");
    let all = ["Island.esm", "Hill.esp", "Ridge.esp"];
    let files = |plugins: &[&str], exclude: &[&str], only: &[&str]| {
        run(&place, plugins, exclude, only).unwrap();
        written(&place.1)
    };
    let plain = files(&["Island.esm"], &[], &[]);
    let hill = files(&["Island.esm", "Hill.esp"], &[], &[]);
    let both = files(&all, &[], &[]);
    assert!(plain != hill && hill != both && plain != both);
    assert_eq!(files(&all, &["ridge.ESP"], &[]), hill);
    assert_eq!(files(&all, &["Hill.esp", "Ridge.esp"], &[]), plain);
    assert_eq!(files(&all, &[], &["Island.esm"]), plain);
    assert_eq!(
        files(&all, &["Ridge.esp"], &["Island.esm", "Ridge.esp"]),
        plain
    );
    std::fs::remove_dir_all(place.0.parent().unwrap()).unwrap();
}

#[test]
fn a_changed_rule_builds_only_the_blocks_whose_land_it_changes() {
    covers(&[
        ids::objects::selection::TERRAIN_CELL_RULES,
        ids::generate::run::TERRAIN_BLOCKS_KEPT,
    ]);
    let place = data("blocks");
    let all = ["Island.esm", "Hill.esp", "Ridge.esp"];
    run(&place, &all, &[], &[]).unwrap();
    let second = run(&place, &all, &["Ridge.esp"], &[]).unwrap();
    assert_eq!(second.code, "generated");
    let blocks = second.blocks.unwrap();
    // of the two blocks of level 4 the western one stands; the one block of each level above has both cells
    assert_eq!((blocks.up_to_date, blocks.generated), (1, 4));
    let third = run(&place, &all, &["Ridge.esp"], &[]).unwrap();
    assert_eq!(third.code, "up_to_date");
    std::fs::remove_dir_all(place.0.parent().unwrap()).unwrap();
}

#[test]
fn a_world_whose_land_does_not_count_gets_no_far_land() {
    covers(&[ids::objects::selection::TERRAIN_CELL_RULES]);
    let place = data("own-world");
    let far_land = |exclude: &[&str], world: &str| {
        run(&place, &["Island.esm", "Reef.esp"], exclude, &[]).unwrap();
        written(&place.1).keys().any(|file| file.contains(world))
    };
    assert!(far_land(&[], "/reef/"));
    assert!(!far_land(&["Reef.esp"], "/reef/"));
    assert!(far_land(&["Reef.esp"], "/island/"));
    std::fs::remove_dir_all(place.0.parent().unwrap()).unwrap();
}

#[test]
fn a_rule_for_a_plugin_outside_the_load_order_is_refused_before_anything_is_written() {
    covers(&[ids::objects::selection::TERRAIN_CELL_RULES]);
    let place = data("unknown");
    for (exclude, only) in [
        (["Hill.esp"].as_slice(), [].as_slice()),
        (&[], &["Hill.esp"]),
    ] {
        let refused = run(&place, &["Island.esm"], exclude, only).unwrap_err();
        assert_eq!(refused.code, "request_invalid");
        assert!(refused.detail.unwrap().contains("Hill.esp"));
    }
    assert!(!place.1.exists());
    std::fs::remove_dir_all(place.0.parent().unwrap()).unwrap();
}
