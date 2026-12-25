// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-cli
//! Two generated folders compared: the heights of the land, the overlap of the far water, and that a report holds no
//! content of a file. The worlds are made up here.

use std::path::{Path, PathBuf};

use lodwright_api::verify::{VerifyRequest, is_clean, text, verify};
use lodwright_api::{CancelToken, GenerateRequest, NoProgress, generate};
use lodwright_contract::{Request, VerifyDoc};
use lodwright_testkit::land::Heights;
use lodwright_testkit::world::{SyntheticWorld, world_plugin};
use lodwright_testkit::{covers, ids};

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("lodwright-compare-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

/// The terrain LOD of `world`, with or without its water, in a folder of its own.
fn generated(name: &str, world: &SyntheticWorld, water: bool) -> PathBuf {
    let (data, out) = (temp(&format!("{name}-data")), temp(name));
    std::fs::create_dir_all(&data).unwrap();
    std::fs::write(data.join("World.esm"), world_plugin(&[], world, false)).unwrap();
    let mut request = Request::new(
        data.to_str().unwrap(),
        &["World.esm"],
        out.to_str().unwrap(),
    );
    request.objects.enabled = false;
    request.trees.enabled = false;
    request.terrain.water = water;
    let job = GenerateRequest::new(request);
    generate(&job, &mut NoProgress, &CancelToken::new()).unwrap();
    out
}

/// An island of two cells, its ground raised by `lift` units.
fn island(name: &str, lift: f32) -> PathBuf {
    let world = SyntheticWorld::new(0xB00, "Island")
        .cell(2, 2, Heights::flat(16.0 + lift))
        .cell(3, 2, Heights::flat(24.0 + lift));
    generated(name, &world, true)
}

fn compared(folder: &Path, reference: &Path, more: VerifyRequest) -> VerifyDoc {
    verify(&VerifyRequest {
        folder: folder.to_path_buf(),
        reference: Some(reference.to_path_buf()),
        ..more
    })
    .unwrap()
}

#[test]
fn land_that_is_higher_is_measured_and_is_a_difference_over_the_tolerance() {
    covers(&[ids::verify::folder::TERRAIN_HEIGHT_DIFFERENCE]);
    let (base, raised) = (island("height-base", 0.0), island("height-raised", 64.0));
    let tolerance = |height_tolerance| VerifyRequest {
        height_tolerance,
        ..VerifyRequest::default()
    };
    let doc = compared(&raised, &base, tolerance(None));
    assert!(is_clean(&doc), "without a tolerance it only measures");
    let land = doc.terrain.unwrap();
    assert_eq!(
        (land.max, land.mean, land.tolerance),
        (Some(64.0), Some(64.0), 1.0)
    );
    assert_eq!(land.over_tolerance, land.blocks);
    assert_eq!(land.per_level[0].level, 4);
    let doc = compared(&raised, &base, tolerance(Some(10.0)));
    assert!(!is_clean(&doc));
    let said = text(&doc);
    assert!(
        said.contains("terrain height differs by up to 64.000 units"),
        "{said}"
    );
    assert!(is_clean(&compared(&raised, &base, tolerance(Some(64.0)))));
}

#[test]
fn water_that_only_one_folder_has_is_a_difference_under_the_limit() {
    covers(&[ids::verify::folder::WATER_IOU]);
    let lake = SyntheticWorld::new(0xC00, "Lake")
        .cell(0, 0, Heights::flat(-64.0))
        .cell_water(0, 0, true, Some(0.0));
    let wet = generated("wet", &lake, true);
    let same = generated("wet-too", &lake, true);
    let dry = generated("dry", &lake, false);
    let limit = || VerifyRequest {
        water_iou: Some(0.95),
        ..VerifyRequest::default()
    };
    assert!(is_clean(&compared(&wet, &same, limit())));
    let doc = compared(&wet, &dry, limit());
    assert!(!is_clean(&doc));
    let said = text(&doc);
    assert!(said.contains("water IoU 0.000 is under 0.95"), "{said}");
}

#[test]
fn no_content_of_a_file_reaches_a_report() {
    const MARKER: &str = "MARKER-7f3a-never-in-a-report";
    covers(&[ids::verify::folder::REPORTS_HOLD_NO_GAME_DATA]);
    let (mine, theirs) = (island("marker", 0.0), island("marker-reference", 0.0));
    let world = Path::new("landscape").join("lod").join("island");
    // The marker takes the place of files that a check reads and refuses.
    for file in [
        mine.join("meshes")
            .join(&world)
            .join("island.level4.x2.y2.nif"),
        mine.join("lodsettings").join("island.dlodsettings"),
    ] {
        assert!(file.is_file(), "{}", file.display());
        std::fs::write(file, MARKER.repeat(2)).unwrap();
    }
    std::fs::write(theirs.join("extra.txt"), MARKER).unwrap();
    let doc = compared(&mine, &theirs, VerifyRequest::default());
    assert!(!is_clean(&doc) && doc.errors.len() == 2, "{:?}", doc.errors);
    let json = serde_json::to_string(&doc).unwrap();
    assert!(!text(&doc).contains(MARKER) && !json.contains(MARKER));
}
