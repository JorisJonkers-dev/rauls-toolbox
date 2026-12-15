// SPDX-License-Identifier: GPL-3.0-only
#![allow(clippy::case_sensitive_file_extension_comparisons)]
//! Each writer's output read back by the kernel reader equals the model, for both game flavours; and the same seed
//! writes the same bytes.

use std::path::{Path, PathBuf};

use lodwright_core::plugin::{ReadOptions, read_with};
use nvdata_esm::{Encoding, read_header};
use nvdata_testkit::TempDir;
use nvdev_synth::write::write_install;
use nvdev_synth::{Game, Size, Spec, World, build};

fn walk(dir: &Path, into: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            walk(&p, into);
        } else {
            into.push(p);
        }
    }
}

fn written(spec: Spec) -> (World, TempDir) {
    let world = build(spec);
    let dir = TempDir::new("synth-rt");
    write_install(&world, dir.path()).unwrap();
    (world, dir)
}

const BOTH: [Game; 2] = [Game::NewVegas, Game::Fallout3];

#[test]
fn the_executable_reads_back_with_the_version_the_tools_accept() {
    for game in BOTH {
        let (world, dir) = written(Spec::new(game, Size::Tiny, 1));
        let report = nvdata_pe::inspect_file(&dir.path().join(game.exe_name())).unwrap();
        assert_eq!(report.file_version.unwrap().0, world.install.exe_version);
        assert!(report.is_x86_32bit());
    }
    assert_eq!(Game::NewVegas.exe_version(), [1, 4, 0, 525]);
}

#[test]
fn every_plugin_header_reads_back_with_its_masters_and_master_flag() {
    for game in BOTH {
        let (world, dir) = written(Spec::new(game, Size::Small, 2));
        for p in &world.install.plugins {
            let bytes = std::fs::read(dir.path().join("Data").join(&p.name)).unwrap();
            let header = read_header(&bytes).unwrap();
            assert_eq!(header.is_master(), p.master_flag, "{}", p.name);
            let names: Vec<String> = p
                .masters
                .iter()
                .map(|m| world.install.plugins[*m].name.clone())
                .collect();
            assert_eq!(
                header.master_names(Encoding::Utf8Lossy),
                names,
                "{}",
                p.name
            );
        }
    }
}

#[test]
fn the_terrain_and_references_of_every_plugin_read_back_as_described() {
    let (world, dir) = written(Spec::new(Game::NewVegas, Size::Small, 5));
    let mut checked_cells = 0;
    for p in &world.install.plugins {
        let bytes = std::fs::read(dir.path().join("Data").join(&p.name)).unwrap();
        let read = read_with(
            &bytes,
            ReadOptions {
                land_layers: true,
                objects: true,
            },
        )
        .unwrap();
        assert_eq!(read.masters.len(), p.masters.len());
        assert_eq!(read.objects.len(), p.bases.len(), "{}", p.name);
        assert_eq!(read.land_textures.len(), p.land_textures.len());
        for w in &p.worlds {
            let got = read
                .worlds
                .iter()
                .find(|g| g.form_id & 0xFF_FFFF == w.id.low)
                .expect("the world is read");
            let with_land: Vec<_> = w.cells.iter().filter(|c| c.heights.is_some()).collect();
            assert_eq!(got.cells.len(), with_land.len());
            assert_eq!(got.cell_coords.len(), w.cells.len());
            for (cell, model) in got.cells.iter().zip(&with_land) {
                assert_eq!((cell.x, cell.y), (model.x, model.y));
                assert_eq!(cell.has_water, model.water);
                let want = model.heights.as_ref().unwrap();
                assert_eq!(cell.heights.as_slice(), want.0.as_slice());
                assert!(cell.layers.is_some());
                checked_cells += 1;
            }
            let refs: usize = w.cells.iter().map(|c| c.refs.len()).sum();
            let deleted = w
                .cells
                .iter()
                .flat_map(|c| &c.refs)
                .filter(|r| r.flags & 0x20 != 0)
                .count();
            assert_eq!(got.refs.len() + got.deleted_refs.len(), refs);
            assert_eq!(got.deleted_refs.len(), deleted);
            for r in w
                .cells
                .iter()
                .flat_map(|c| &c.refs)
                .filter(|r| r.flags & 0x20 == 0)
            {
                let found = got
                    .refs
                    .iter()
                    .find(|x| x.form_id & 0xFF_FFFF == r.id.low)
                    .unwrap();
                assert_eq!(found.placement.pos, r.pos);
                assert_eq!(found.placement.rot, r.rot);
                assert!((found.placement.scale - r.scale).abs() < f32::EPSILON);
                assert_eq!(found.flags, r.flags);
            }
        }
    }
    assert_eq!(checked_cells, world.main_cells());
}

#[test]
fn every_archive_lists_what_the_model_says_it_holds() {
    for game in BOTH {
        let (world, dir) = written(Spec::new(game, Size::Small, 3));
        for a in &world.install.archives {
            let bytes = std::fs::read(dir.path().join("Data").join(&a.name)).unwrap();
            let directory = nvdata_bsa::read_bytes(&bytes).unwrap();
            let mut want: Vec<String> = a
                .files
                .iter()
                .map(|(p, _)| p.to_ascii_lowercase())
                .collect();
            let mut got: Vec<String> = directory.files.iter().map(|e| e.path.clone()).collect();
            want.sort();
            got.sort();
            assert_eq!(got, want, "{}", a.name);
        }
    }
}

#[test]
fn every_loose_texture_and_mesh_reads_back() {
    let (world, dir) = written(Spec::new(Game::Fallout3, Size::Small, 6));
    let (mut textures, mut meshes) = (0, 0);
    for (path, _) in &world.install.loose {
        let bytes = std::fs::read(dir.path().join("Data").join(path)).unwrap();
        if path.ends_with(".dds") {
            nvdata_dds::read_header(&bytes).unwrap();
            textures += 1;
        } else if path.ends_with(".nif") {
            nvdata_nif::NifFile::read(&bytes).unwrap();
            meshes += 1;
        }
    }
    assert!(
        textures > 4 && meshes > 4,
        "{textures} textures, {meshes} meshes"
    );
}

#[test]
fn the_same_seed_writes_the_same_bytes_and_another_seed_does_not() {
    let hash = |spec: Spec| {
        let (_, dir) = written(spec);
        let mut files = Vec::new();
        walk(dir.path(), &mut files);
        files.sort();
        files
            .iter()
            .map(|f| {
                let rel = f.strip_prefix(dir.path()).unwrap().to_owned();
                (rel, std::fs::read(f).unwrap())
            })
            .collect::<Vec<_>>()
    };
    let a = hash(Spec::new(Game::NewVegas, Size::Tiny, 11));
    assert_eq!(a, hash(Spec::new(Game::NewVegas, Size::Tiny, 11)));
    assert_ne!(a, hash(Spec::new(Game::NewVegas, Size::Tiny, 12)));
}

mod properties {
    use proptest::prelude::*;

    use super::*;

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(8))]
        #[test]
        fn any_seed_builds_a_world_whose_plugins_all_read(seed in any::<u64>()) {
            let (world, dir) = written(Spec::new(Game::NewVegas, Size::Tiny, seed));
            for p in &world.install.plugins {
                let bytes = std::fs::read(dir.path().join("Data").join(&p.name)).unwrap();
                let options = ReadOptions { land_layers: true, objects: true };
                prop_assert!(read_with(&bytes, options).is_ok());
            }
        }
    }
}
