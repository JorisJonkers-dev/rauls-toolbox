// SPDX-License-Identifier: GPL-3.0-only
//! The run over the assets, on a made-up package and game copy, without the install around it.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::Mutex;

use ttwright_api::api::CancelToken;
use ttwright_api::app::Journal;
use ttwright_api::media::{AssetJob, AssetMedia};
use ttwright_api::services::{
    BsaHandler, LocationResolver, ManifestLoader, MpiStore, ProcessingStats,
};
use ttwright_core::models::InstallConfig;
use ttwright_testkit::{Fixture, LOOSE, Manifest, PATCH_TARGET, archive, loc, mpi_package, vcdiff};

use crate::Media;

/// What a run left: its numbers and its journal.
struct Ran {
    stats: ProcessingStats,
    journal: Arc<Journal>,
    progress: Vec<(usize, usize, String)>,
}

#[derive(Default)]
struct How {
    dry_run: bool,
    cancelled: bool,
}

/// Do every asset of the package in `f`, as the install does after its checks.
fn run(f: &Fixture, how: &How) -> Ran {
    let store = MpiStore::load(&f.mpi).unwrap();
    let manifest = ManifestLoader::load_from_bytes(store.get_manifest().unwrap()).unwrap();
    let assets = ManifestLoader::parse_assets(&manifest).unwrap();
    let locations = ManifestLoader::get_locations(&manifest, 0).unwrap();
    std::fs::create_dir_all(&f.dest).unwrap();
    let config = InstallConfig {
        fallout3_root: f.fallout3.display().to_string(),
        destination_path: f.dest.display().to_string(),
        ..InstallConfig::default()
    };
    let cancel = CancelToken::new();
    if how.cancelled {
        cancel.cancel();
    }
    let journal = Arc::new(Journal::in_memory());
    let processor = Media
        .start(AssetJob {
            resolver: LocationResolver::new(locations.clone(), config),
            mpi_dir: PathBuf::from("no-such-folder"),
            work_dir: f.dest.clone(),
            locations: &locations,
            bsa_targets: &ManifestLoader::get_bsa_target_locations(&manifest).unwrap(),
            dry_run: how.dry_run,
            cancel,
            journal: Arc::clone(&journal),
            mpi_store: Some(store),
            mpi_index: None,
        })
        .unwrap();
    let progress = Mutex::new(Vec::new());
    let stats = processor
        .process_assets(&assets, &|done, of, message| {
            progress
                .lock()
                .unwrap()
                .push((done, of, message.to_owned()));
        })
        .unwrap();
    Ran {
        stats,
        journal,
        progress: progress.into_inner().unwrap(),
    }
}

/// A manifest with the locations of the fixture and no assets.
fn manifest() -> Manifest {
    let mut m = Manifest::new("Synthetic", "1.0");
    m.location("FO3 Data", 0, "%FO3DATA%");
    m.location("Synthetic.bsa", 1, "%FO3DATA%\\Synthetic.bsa");
    m.location("Destination", 0, "%DESTINATION%");
    m.archive_target("Out.bsa", "%DESTINATION%\\Out.bsa");
    m
}

/// The names in the destination, without the files that a run works with.
fn written(f: &Fixture) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(&f.dest)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

fn in_out_archive(f: &Fixture, path: &str) -> Vec<u8> {
    let bytes = std::fs::read(f.dest.join("Out.bsa")).unwrap();
    BsaHandler::extract_from_bytes(&bytes, path).unwrap()
}

#[test]
fn every_kind_of_asset_is_made_and_the_journal_says_what_is_done() {
    let f = Fixture::new("run-all");
    let ran = run(&f, &How::default());
    assert_eq!(ran.stats.errors, Vec::<String>::new());
    assert_eq!((ran.stats.success, ran.stats.failed), (6, 0));
    assert_eq!((ran.stats.bsa_success, ran.stats.bsa_failed), (1, 0));
    assert!(!ran.stats.cancelled);
    assert_eq!(std::fs::read(f.dest.join("loose.txt")).unwrap(), LOOSE);
    assert_eq!(
        std::fs::read(f.dest.join("meshes/a.nif")).unwrap(),
        b"synthetic mesh"
    );
    assert_eq!(
        std::fs::read(f.dest.join("patched.bin")).unwrap(),
        PATCH_TARGET
    );
    assert_eq!(in_out_archive(&f, "textures/in-archive.txt"), LOOSE);
    // The five loose files are done one by one; the file in the archive only as part of the archive.
    let done: Vec<bool> = (0..6).map(|i| ran.journal.asset_done(i)).collect();
    assert_eq!(done, [true, true, true, true, true, false]);
    assert!(
        ran.journal
            .archive_done(i32::try_from(loc::DEST_ARCHIVE).unwrap())
    );
    assert!(
        ran.progress
            .iter()
            .all(|(done, of, _)| done <= of && *of == 6)
    );
}

#[test]
fn an_archive_with_a_file_that_failed_is_not_written_and_is_not_done() {
    // One file of the archive is copied, the other is made by a patch that is damaged.
    let mut m = manifest();
    m.asset(
        0,
        "",
        loc::GAME_DATA,
        loc::DEST_ARCHIVE,
        "loose.txt",
        Some("text\\loose.txt"),
    );
    m.asset(
        2,
        "",
        loc::GAME_DATA,
        loc::DEST_ARCHIVE,
        "patchme.bin",
        Some("text\\made.bin"),
    );
    let f = Fixture::with_manifest("run-incomplete", &m);
    std::fs::write(
        &f.mpi,
        mpi_package(&m.build(), &[("text/made.bin.xd3", b"damaged")]),
    )
    .unwrap();
    let ran = run(&f, &How::default());
    assert_eq!((ran.stats.success, ran.stats.failed), (1, 1));
    // An archive that the journal calls done is skipped by a resumed install, with all its files.
    assert!(
        !ran.journal
            .archive_done(i32::try_from(loc::DEST_ARCHIVE).unwrap())
    );
    assert_eq!((ran.stats.bsa_success, ran.stats.bsa_failed), (0, 1));
    assert_eq!(written(&f), Vec::<String>::new());
    assert!(
        ran.stats
            .errors
            .iter()
            .any(|e| e == "Out.bsa was not written: 1 of its 2 files failed"),
        "{:?}",
        ran.stats.errors
    );
    // With a whole package the same run makes the whole archive.
    let patch = vcdiff(ttwright_testkit::PATCH_SOURCE, PATCH_TARGET);
    std::fs::write(
        &f.mpi,
        mpi_package(&m.build(), &[("text/made.bin.xd3", &patch)]),
    )
    .unwrap();
    let ran = run(&f, &How::default());
    assert_eq!((ran.stats.failed, ran.stats.bsa_success), (0, 1));
    assert_eq!(in_out_archive(&f, "text/loose.txt"), LOOSE);
    assert_eq!(in_out_archive(&f, "text/made.bin"), PATCH_TARGET);
}

#[test]
fn a_file_that_the_archive_of_the_game_does_not_hold_is_a_failure() {
    let mut m = manifest();
    m.asset(0, "", loc::GAME_ARCHIVE, loc::DEST, "meshes\\a.nif", None);
    m.asset(
        0,
        "",
        loc::GAME_ARCHIVE,
        loc::DEST,
        "meshes\\none.nif",
        None,
    );
    let f = Fixture::with_manifest("run-not-in-archive", &m);
    let ran = run(&f, &How::default());
    assert_eq!((ran.stats.success, ran.stats.failed), (1, 1));
    let [error] = ran.stats.errors.as_slice() else {
        panic!("{:?}", ran.stats.errors);
    };
    assert!(error.contains("meshes\\none.nif"), "{error}");
    assert!(error.contains("Synthetic.bsa"), "{error}");
}

#[test]
fn a_new_file_comes_from_the_package_whatever_its_source_location_is() {
    let mut m = manifest();
    m.asset(1, "", loc::GAME_ARCHIVE, loc::DEST, "new.txt", None);
    let f = Fixture::with_manifest("run-new", &m);
    let ran = run(&f, &How::default());
    assert_eq!(
        (ran.stats.success, ran.stats.failed),
        (1, 0),
        "{:?}",
        ran.stats.errors
    );
    assert_eq!(
        std::fs::read(f.dest.join("new.txt")).unwrap(),
        b"new synthetic file"
    );
}

#[test]
fn an_archive_of_the_game_that_cannot_be_opened_fails_its_files_and_says_why() {
    let mut m = manifest();
    m.asset(0, "", loc::GAME_ARCHIVE, loc::DEST, "meshes\\a.nif", None);
    m.asset(0, "", loc::GAME_ARCHIVE, loc::DEST, "meshes\\b.nif", None);
    m.asset(0, "", loc::GAME_DATA, loc::DEST, "loose.txt", None);
    let f = Fixture::with_manifest("run-damaged-game", &m);
    let whole = archive(&[("meshes\\a.nif", b"synthetic mesh")]);
    // The size of the file in the table, after the header, the folder, its name and the hash of the file: compressed,
    // and one byte long. That is less than the unpacked length in front of the data, and `ba2` alone panics on it.
    let mut too_small = whole.clone();
    too_small[68..72].copy_from_slice(&(1_u32 | 1 << 30).to_le_bytes());
    for damaged in [&whole[..60], &too_small] {
        std::fs::write(f.fallout3.join("Data/Synthetic.bsa"), damaged).unwrap();
        let ran = run(&f, &How::default());
        assert_eq!((ran.stats.success, ran.stats.failed), (1, 2));
        let [error] = ran.stats.errors.as_slice() else {
            panic!("{:?}", ran.stats.errors);
        };
        assert!(error.contains("Synthetic.bsa"), "{error}");
    }
}

#[test]
fn a_dry_run_reads_everything_and_writes_nothing() {
    let f = Fixture::new("run-dry");
    let ran = run(
        &f,
        &How {
            dry_run: true,
            ..How::default()
        },
    );
    assert_eq!(
        (ran.stats.success, ran.stats.failed),
        (6, 0),
        "{:?}",
        ran.stats.errors
    );
    assert_eq!((ran.stats.bsa_success, ran.stats.bsa_failed), (0, 0));
    assert_eq!(written(&f), Vec::<String>::new());
}

#[test]
fn a_cancelled_run_does_no_asset_and_writes_no_archive() {
    let f = Fixture::new("run-cancelled");
    let ran = run(
        &f,
        &How {
            cancelled: true,
            ..How::default()
        },
    );
    assert!(ran.stats.cancelled);
    assert_eq!((ran.stats.success, ran.stats.failed), (0, 0));
    assert_eq!((ran.stats.bsa_success, ran.stats.bsa_failed), (0, 0));
    assert_eq!(written(&f), Vec::<String>::new());
}
