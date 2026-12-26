// SPDX-License-Identifier: GPL-3.0-only
//! The calls that look at LOD and at a load order without generating: the plan, the height picture, the probe, the
//! verification of a folder and the bands of several reports. Worlds and files are made up here.

use std::path::{Path, PathBuf};

use lodwright_api::heightmap::{HeightmapRequest, heightmap};
use lodwright_api::landmarks::{read_landmarks, read_report};
use lodwright_api::load::read_load_order;
use lodwright_api::probe::{Kind, probe};
use lodwright_api::terrain_plan::{PlanRequest, plan, text};
use lodwright_api::verify::{VerifyRequest, bands, bands_text, is_clean, verify};
use lodwright_api::{
    CancelToken, GenerateOutcome, GenerateRequest, NoProgress, check_output, generate,
};
use lodwright_contract::Request;
use lodwright_testkit::land::{Heights, hills_with_pits};
use lodwright_testkit::world::{SyntheticWorld, world_plugin};
use lodwright_testkit::{covers, ids};

/// A fresh folder with one plugin that holds the world `Island`.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("lodwright-inspect-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("data")).unwrap();
    let world = SyntheticWorld::new(0xB00, "Island")
        .cell(0, 0, Heights::flat(16.0))
        .cell(1, 0, Heights::flat(64.0));
    std::fs::write(
        dir.join("data/Island.esm"),
        world_plugin(&[], &world, false),
    )
    .unwrap();
    dir
}

fn plugins() -> Vec<String> {
    vec!["Island.esm".to_owned()]
}

/// Generates terrain LOD of the world of `dir` into `dir/<out>`.
fn generated(dir: &Path, out: &str) -> PathBuf {
    let folder = dir.join(out);
    let mut request = Request::new(
        dir.join("data").to_str().unwrap(),
        &["Island.esm"],
        folder.to_str().unwrap(),
    );
    request.objects.enabled = false;
    request.trees.enabled = false;
    request.terrain.land_textures = false;
    generate(
        &GenerateRequest::new(request),
        &mut NoProgress,
        &CancelToken::new(),
    )
    .unwrap();
    folder
}

#[test]
fn a_plan_lists_the_blocks_only_when_asked_and_names_an_unknown_world() {
    let dir = scratch("plan");
    let request = PlanRequest {
        data: dir.join("data"),
        plugins: plugins(),
        threads: Some(2),
        ..PlanRequest::default()
    };
    let without = plan(&request).unwrap();
    assert_eq!(without.worlds.len(), 1);
    assert_eq!(without.worlds[0].name, "Island");
    assert_eq!(without.worlds[0].cells, 2);
    assert_eq!(without.worlds[0].blocks, None);
    assert_eq!(without.estimate.as_ref().unwrap().threads, 2);
    assert!(!text(&without).contains("  block L"));
    let listed = plan(&PlanRequest {
        blocks: true,
        world: Some("ISLAND".to_owned()),
        ..request.clone()
    })
    .unwrap();
    let planned: u64 = listed.worlds[0].levels.iter().map(|l| l.blocks).sum();
    assert_eq!(
        text(&listed).matches("  block L").count() as u64,
        planned,
        "one line for each block"
    );
    assert_ne!(listed.arguments_digest, without.arguments_digest);
    let error = plan(&PlanRequest {
        world: Some("Nowhere".to_owned()),
        ..request
    })
    .unwrap_err();
    assert_eq!(error.code, "world_not_found");
    assert!(error.summary.contains("found: Island"), "{error}");
}

#[test]
fn a_plan_takes_the_land_away_that_a_run_takes_away() {
    covers(&[ids::objects::selection::TERRAIN_CELL_RULES]);
    let dir = scratch("plan-land");
    // a plugin that makes the land of the island rough and adds a cell to it
    let patch = SyntheticWorld::new(0xB00, "Island")
        .cell(1, 0, hills_with_pits(1, 0))
        .cell(9, 0, Heights::flat(8.0));
    std::fs::write(
        dir.join("data/Patch.esp"),
        world_plugin(&["Island.esm"], &patch, false),
    )
    .unwrap();
    let names = |all: &[&str]| -> Vec<String> { all.iter().map(|n| (*n).to_owned()).collect() };
    let asked = |exclude: &[&str], only: &[&str]| PlanRequest {
        data: dir.join("data"),
        plugins: names(&["Island.esm", "Patch.esp"]),
        threads: Some(1),
        exclude_land: names(exclude),
        only_land: names(only),
        ..PlanRequest::default()
    };
    let all = plan(&asked(&[], &[])).unwrap();
    let without = plan(&asked(&["PATCH.esp"], &[])).unwrap();
    assert_eq!(
        plan(&asked(&[], &["Island.esm"])).unwrap().worlds,
        without.worlds
    );
    assert_ne!(all.arguments_digest, without.arguments_digest);
    let size = |p: &lodwright_contract::Plan| p.estimate.as_ref().unwrap().output_bytes;
    assert!(size(&without) < size(&all));

    let mut request = Request::new(
        dir.join("data").to_str().unwrap(),
        &["Island.esm", "Patch.esp"],
        dir.join("lod").to_str().unwrap(),
    );
    request.objects.enabled = false;
    request.trees.enabled = false;
    request.terrain.land_textures = false;
    request.terrain.exclude_plugins = names(&["Patch.esp"]);
    let run = generate(
        &GenerateRequest::new(request),
        &mut NoProgress,
        &CancelToken::new(),
    );
    let GenerateOutcome::Done { result } = run.unwrap() else {
        panic!("nobody cancelled");
    };
    let planned: u64 = without.worlds[0].levels.iter().map(|l| l.blocks).sum();
    assert_eq!(result.blocks.unwrap().generated, planned);

    let gone = plan(&asked(&["Gone.esp"], &[])).unwrap_err();
    assert_eq!(gone.code, "request_invalid");
    assert!(gone.line().contains("Gone.esp"), "{}", gone.line());
}

#[test]
fn a_height_picture_is_written_outside_a_working_tree_only() {
    let dir = scratch("heights");
    let request = HeightmapRequest {
        data: dir.join("data"),
        plugins: plugins(),
        world: None,
        level: 4,
        out: dir.join("h.pgm"),
        allow_in_repo: false,
    };
    let done = heightmap(&request).unwrap();
    assert!(done.low < done.high, "{done:?}");
    let bytes = std::fs::read(&request.out).unwrap();
    let head = format!("P5\n{} {}\n65535\n", done.width, done.height);
    assert!(bytes.starts_with(head.as_bytes()));
    assert_eq!(bytes.len(), head.len() + 2 * done.width * done.height);
    std::fs::create_dir_all(dir.join("taken/h.pgm")).unwrap();
    let taken = HeightmapRequest {
        out: dir.join("taken/h.pgm"),
        ..request.clone()
    };
    assert_eq!(heightmap(&taken).unwrap_err().code, "output_failed");
    assert_eq!(
        std::fs::read_dir(dir.join("taken")).unwrap().count(),
        1,
        "a write that fails leaves nothing behind"
    );
    std::fs::create_dir_all(dir.join("work/.git")).unwrap();
    let inside = HeightmapRequest {
        out: dir.join("work/h.pgm"),
        ..request
    };
    assert_eq!(heightmap(&inside).unwrap_err().code, "output_in_repo");
    assert!(!inside.out.exists());
    let allowed = HeightmapRequest {
        allow_in_repo: true,
        ..inside
    };
    assert!(heightmap(&allowed).is_ok());
}

#[test]
fn land_that_is_flat_everywhere_is_the_middle_of_the_scale() {
    let dir = scratch("flat");
    let world = SyntheticWorld::new(0xB00, "Island").cell(0, 0, Heights::flat(16.0));
    std::fs::write(
        dir.join("data/Island.esm"),
        world_plugin(&[], &world, false),
    )
    .unwrap();
    let request = HeightmapRequest {
        data: dir.join("data"),
        plugins: plugins(),
        world: None,
        level: 4,
        out: dir.join("h.pgm"),
        allow_in_repo: false,
    };
    let done = heightmap(&request).unwrap();
    assert!(done.high <= done.low, "{done:?}");
    let bytes = std::fs::read(&request.out).unwrap();
    let samples = &bytes[bytes.len() - 2 * done.width * done.height..];
    let levels: std::collections::BTreeSet<u16> = samples
        .as_chunks::<2>()
        .0
        .iter()
        .map(|two| u16::from_be_bytes(*two))
        .collect();
    // 0 is where no cell is.
    assert_eq!(levels.into_iter().collect::<Vec<_>>(), [0, 32768]);
}

#[test]
fn a_probe_reads_numbers_and_never_names_the_path_it_refuses() {
    let dir = scratch("probe");
    let file = dir.join("some.dlodsettings");
    std::fs::write(&file, [1, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0, 4, 0, 0, 0]).unwrap();
    let report = probe(Kind::Settings, &file, false).unwrap();
    assert!(report.to_text().starts_with("size_bytes: 16\n"));
    for (kind, path) in [(Kind::Nif, file.clone()), (Kind::Dds, dir.join("none.dds"))] {
        let error = probe(kind, &path, false).unwrap_err();
        assert_eq!(error.code, "probe_failed");
        assert!(!error.summary.contains("inspect"), "{error}");
    }
    std::fs::create_dir_all(dir.join(".git")).unwrap();
    let error = probe(Kind::Settings, &file, false).unwrap_err();
    assert_eq!(error.code, "file_in_repo");
    assert!(probe(Kind::Settings, &file, true).is_ok());
    assert_eq!(Kind::parse("dtl"), Some(Kind::Dtl));
    assert_eq!(Kind::parse("png"), None);
}

#[test]
fn a_generated_folder_is_clean_and_a_damaged_file_in_it_is_an_error_of_the_folder() {
    let dir = scratch("verify");
    let folder = generated(&dir, "out");
    let same = generated(&dir, "same");
    let request = VerifyRequest {
        folder: folder.clone(),
        reference: Some(same),
        height_tolerance: Some(0.0),
        ..VerifyRequest::default()
    };
    let doc = verify(&request).unwrap();
    assert!(is_clean(&doc), "{:?} {:?}", doc.errors, doc.differences);
    assert!(doc.terrain_blocks > 0);
    assert_eq!(doc.terrain.unwrap().over_tolerance, 0);
    let mut meshes = Vec::new();
    find(&folder, "nif", &mut meshes);
    let bytes = std::fs::read(&meshes[0]).unwrap();
    std::fs::write(&meshes[0], &bytes[..bytes.len() / 2]).unwrap();
    let doc = verify(&VerifyRequest {
        folder,
        ..VerifyRequest::default()
    })
    .unwrap();
    assert!(!is_clean(&doc));
    assert_eq!(doc.errors.len(), 1, "{:?}", doc.errors);
}

/// Every file below `dir` with the extension `extension`.
fn find(dir: &Path, extension: &str, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            find(&path, extension, found);
        } else if path.extension().is_some_and(|e| e == extension) {
            found.push(path);
        }
    }
    found.sort();
}

#[test]
fn a_verification_refuses_before_it_reads_a_file() {
    covers(&[ids::verify::folder::REFUSES_GIT_WORKING_TREES]);
    let dir = scratch("refusals");
    let folder = dir.join("made");
    std::fs::create_dir_all(&folder).unwrap();
    let plain = VerifyRequest {
        folder: folder.clone(),
        ..VerifyRequest::default()
    };
    let code = |request: VerifyRequest| verify(&request).unwrap_err().code;
    for lonely in [
        VerifyRequest {
            water_iou: Some(0.5),
            ..plain.clone()
        },
        VerifyRequest {
            height_tolerance: Some(1.0),
            ..plain.clone()
        },
        VerifyRequest {
            known_differences: Some(dir.join("list")),
            ..plain.clone()
        },
    ] {
        assert_eq!(code(lonely), "arguments_invalid");
    }
    let compared = VerifyRequest {
        reference: Some(folder),
        ..plain.clone()
    };
    for wrong in [
        VerifyRequest {
            water_iou: Some(1.01),
            ..compared.clone()
        },
        VerifyRequest {
            height_tolerance: Some(-0.1),
            ..compared.clone()
        },
        VerifyRequest {
            height_tolerance: Some(f64::NAN),
            ..compared.clone()
        },
    ] {
        assert_eq!(code(wrong), "arguments_invalid");
    }
    let list = VerifyRequest {
        known_differences: Some(dir.join("list")),
        ..compared.clone()
    };
    assert_eq!(code(list.clone()), "known_differences_invalid");
    std::fs::write(dir.join("list"), "only a path\n").unwrap();
    assert_eq!(code(list), "known_differences_invalid");
    let missing = VerifyRequest {
        reference: Some(dir.join("none")),
        ..compared.clone()
    };
    let error = verify(&missing).unwrap_err();
    assert_eq!(error.code, "folder_unreadable");
    assert!(error.summary.starts_with("the reference "), "{error}");
    std::fs::create_dir_all(dir.join(".git")).unwrap();
    assert_eq!(code(plain.clone()), "folder_in_repo");
    let allowed = VerifyRequest {
        allow_in_repo: true,
        ..plain
    };
    assert!(verify(&allowed).is_ok());
}

#[test]
fn the_bands_of_several_reports_have_their_range_and_another_file_is_refused() {
    let dir = scratch("bands");
    let folder = generated(&dir, "out");
    let doc = verify(&VerifyRequest {
        folder,
        ..VerifyRequest::default()
    })
    .unwrap();
    let files = ["one.json", "two.json"].map(|name| dir.join(name));
    for file in &files {
        std::fs::write(file, serde_json::to_string(&doc).unwrap()).unwrap();
    }
    let found = bands(&files).unwrap();
    assert_eq!(found.runs, 2);
    assert!(found.bands.iter().all(|band| band.min <= band.max));
    assert!(bands_text(&found).starts_with("2 runs\n"));
    assert_eq!(bands(&[]).unwrap_err().code, "no_reports");
    std::fs::write(&files[1], "{}").unwrap();
    let error = bands(&files).unwrap_err();
    assert_eq!(error.code, "report_invalid");
    assert!(error.summary.contains("two.json"), "{error}");
}

#[test]
fn a_load_order_file_that_is_missing_is_an_error() {
    let dir = scratch("order");
    let file = dir.join("plugins.txt");
    std::fs::write(&file, "*Island.esm\n# note\n").unwrap();
    assert_eq!(read_load_order(&file).unwrap(), plugins());
    let error = read_load_order(&dir.join("none")).unwrap_err();
    assert_eq!(error.code, "load_order_unreadable");
    assert!(error.detail.is_some());
}

#[test]
fn an_output_folder_is_judged_without_a_run_as_a_run_judges_it() {
    let dir = scratch("check-output");
    let job = |out: &Path| {
        GenerateRequest::new(Request::new(
            dir.join("data").to_str().unwrap(),
            &["Island.esm"],
            out.to_str().unwrap(),
        ))
    };
    let code = |job: &GenerateRequest| check_output(job).map_err(|e| e.code);
    assert_eq!(code(&job(&dir.join("new"))), Ok(()));
    assert!(!dir.join("new").exists(), "it made the folder");
    assert_eq!(code(&job(&dir.join("data/lod"))), Err("output_in_data"));
    let mut full = job(&dir.join("full"));
    std::fs::create_dir_all(dir.join("full")).unwrap();
    std::fs::write(dir.join("full/other.txt"), b"x").unwrap();
    assert_eq!(code(&full), Err("output_not_empty"));
    full.overwrite = true;
    assert_eq!(code(&full), Ok(()));
    std::fs::create_dir_all(dir.join("tree/.git")).unwrap();
    let mut tree = job(&dir.join("tree/lod"));
    assert_eq!(code(&tree), Err("output_in_repo"));
    tree.allow_in_repo = true;
    assert_eq!(code(&tree), Ok(()));
    assert_eq!(
        code(&job(&generated(&dir, "out"))),
        Ok(()),
        "LOD that is there is built again"
    );
}

#[test]
fn a_landmark_file_that_is_missing_or_wrong_is_told_apart() {
    let dir = scratch("landmark-files");
    let missing = dir.join("none.tsv");
    let wrong = dir.join("wrong.tsv");
    std::fs::write(&wrong, "only one field\n").unwrap();
    let list = |file: &Path| read_landmarks(file).map(|l| l.len()).map_err(|e| e.code);
    let report = |file: &Path| read_report(file).map(|_| ()).map_err(|e| e.code);
    assert_eq!(list(&missing), Err("landmarks_unreadable"));
    assert_eq!(list(&wrong), Err("landmarks_invalid"));
    assert_eq!(report(&missing), Err("report_unreadable"));
    assert_eq!(report(&wrong), Err("report_invalid"));
}
