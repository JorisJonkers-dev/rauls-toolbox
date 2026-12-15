// SPDX-License-Identifier: GPL-3.0-only
//! The Tale of Two Wastelands installer on a synthetic world: two fake installs (Fallout 3-like and New
//! Vegas-like), a package that uses every supported operation, and damaged packages.
//!
//! Joins: `nvdev-synth` (the installs and the package), `ttwright-api` (game checks, package reading, the install),
//! `ttwright-media` (the audio encode) and the archive reader of `ttwright-api`. What no lower level could show:
//! that a package written against the two installs as they lie on disk installs file by file into a destination and
//! that each damaged package fails with its documented code before it writes what it should not.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use nvdata_testkit::TempDir;
use nvdev_synth::ttw::{Damage, Expect, Package, package};
use nvdev_synth::write::write_install;
use nvdev_synth::{Game, Size, Spec, World, build};
use ttwright_api::api::verify_destination;
use ttwright_api::app::{
    CancelToken, InstallEvent, InstallOutcome, InstallRequest, JOURNAL_FILE, run_install,
};
use ttwright_api::services::{BsaHandler, GameKind, validate_game_path};
use ttwright_contract::ErrorCode;
use ttwright_media::Media;

struct Setup {
    _dir: TempDir,
    fo3: PathBuf,
    fnv: PathBuf,
    mpi: PathBuf,
    dest: PathBuf,
    package: Package,
}

fn setup(damage: Damage) -> Setup {
    let dir = TempDir::new("ttw-synth");
    let fo3_world: World = build(Spec::new(Game::Fallout3, Size::Tiny, 21));
    let fnv_world: World = build(Spec::new(Game::NewVegas, Size::Tiny, 22));
    let fo3 = dir.path().join("Fallout 3");
    let fnv = dir.path().join("Fallout New Vegas");
    write_install(&fo3_world, &fo3).unwrap();
    write_install(&fnv_world, &fnv).unwrap();
    let package = package(&fo3_world, &fnv_world, damage);
    let mpi = dir.path().join("package/Synthetic.mpi");
    std::fs::create_dir_all(mpi.parent().unwrap()).unwrap();
    std::fs::write(&mpi, &package.mpi).unwrap();
    let dest = dir.path().join("out");
    Setup {
        _dir: dir,
        fo3,
        fnv,
        mpi,
        dest,
        package,
    }
}

fn request(s: &Setup) -> InstallRequest {
    InstallRequest {
        mpi_path: s.mpi.clone(),
        fallout3_path: Some(s.fo3.clone()),
        falloutnv_path: Some(s.fnv.clone()),
        destination_path: s.dest.clone(),
        ..InstallRequest::default()
    }
}

fn install(request: InstallRequest) -> InstallOutcome {
    let events = Mutex::new(0_usize);
    run_install(request, &Media, |_: InstallEvent| {
        *events.lock().unwrap() += 1;
    })
}

fn files_under(dir: &Path) -> BTreeSet<String> {
    fn walk(root: &Path, dir: &Path, out: &mut BTreeSet<String>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for e in entries.flatten() {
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
    let mut out = BTreeSet::new();
    walk(dir, dir, &mut out);
    out
}

/// The files of the destination that are the install's own: not the journal or the extracted manifest.
fn installed(dest: &Path) -> BTreeSet<String> {
    files_under(dest)
        .into_iter()
        .filter(|f| f != JOURNAL_FILE && !f.starts_with(".mpi_package"))
        .collect()
}

fn code(outcome: &InstallOutcome) -> ErrorCode {
    outcome
        .error
        .as_ref()
        .expect("the install should fail")
        .code
}

#[test]
fn both_synthetic_installs_pass_the_game_checks() {
    let s = setup(Damage::None);
    assert!(validate_game_path(GameKind::Fallout3, &s.fo3));
    assert!(validate_game_path(GameKind::FalloutNewVegas, &s.fnv));
    assert!(!validate_game_path(GameKind::Fallout3, &s.fnv));
    assert!(!validate_game_path(GameKind::FalloutNewVegas, &s.fo3));
}

#[test]
fn a_whole_package_installs_file_by_file_as_the_package_describes() {
    let s = setup(Damage::None);
    let outcome = install(request(&s));
    assert!(outcome.error.is_none(), "{:?}", outcome.error);
    let r = &outcome.report;
    assert!(r.checks_passed && r.package_supported);
    assert_eq!(
        (r.assets.total, r.assets.done, r.assets.failed),
        (s.package.assets as u64, s.package.assets as u64, 0)
    );
    let mut want: BTreeSet<String> = s.package.files.keys().cloned().collect();
    want.insert("Out.bsa".to_owned());
    assert_eq!(
        installed(&s.dest),
        want,
        "exactly the files the package describes"
    );
    for (path, expect) in &s.package.files {
        let bytes = std::fs::read(s.dest.join(path)).unwrap();
        match expect {
            Expect::Exact(exact) => assert_eq!(&bytes, exact, "{path}"),
            Expect::Ogg => assert!(bytes.starts_with(b"OggS"), "{path}"),
        }
    }
    let archive = std::fs::read(s.dest.join("Out.bsa")).unwrap();
    for (path, bytes) in &s.package.archived {
        assert_eq!(
            &BsaHandler::extract_from_bytes(&archive, path).unwrap(),
            bytes
        );
    }
    assert!(!s.dest.join(JOURNAL_FILE).exists());
}

#[test]
fn the_installs_are_byte_for_byte_the_same_before_and_after() {
    let s = setup(Damage::None);
    let snapshot = |p: &Path| -> Vec<(String, Vec<u8>)> {
        files_under(p)
            .into_iter()
            .map(|f| (f.clone(), std::fs::read(p.join(&f)).unwrap()))
            .collect()
    };
    let (a, b) = (snapshot(&s.fo3), snapshot(&s.fnv));
    assert!(install(request(&s)).error.is_none());
    assert_eq!((snapshot(&s.fo3), snapshot(&s.fnv)), (a, b));
}

#[test]
fn a_dry_run_writes_nothing_and_finds_the_package_whole() {
    let s = setup(Damage::None);
    let outcome = install(InstallRequest {
        dry_run: true,
        ..request(&s)
    });
    assert!(outcome.error.is_none(), "{:?}", outcome.error);
    assert!(installed(&s.dest).is_empty());
}

#[test]
fn a_second_install_into_the_finished_destination_is_refused_or_identical() {
    let s = setup(Damage::None);
    assert!(install(request(&s)).error.is_none());
    let before = installed(&s.dest);
    let again = install(request(&s));
    // whatever it answers, the finished files stay as they are
    assert!(again.error.is_none(), "{:?}", again.error);
    assert_eq!(installed(&s.dest), before);
}

fn expect_refused(damage: Damage, want: ErrorCode, what: &str) -> Setup {
    let s = setup(damage);
    let outcome = install(request(&s));
    assert_eq!(code(&outcome), want, "{what}: {:?}", outcome.error);
    s
}

#[test]
fn a_wrong_checksum_stops_the_install_with_check_failed_and_writes_no_file() {
    let s = expect_refused(Damage::WrongChecksum, ErrorCode::CheckFailed, "checksum");
    assert!(installed(&s.dest).is_empty(), "{:?}", installed(&s.dest));
}

#[test]
fn a_package_without_a_manifest_is_refused_as_one() {
    let s = expect_refused(
        Damage::MissingManifest,
        ErrorCode::ManifestMissing,
        "manifest",
    );
    assert!(installed(&s.dest).is_empty());
}

#[test]
fn bytes_that_are_not_an_archive_are_not_a_package() {
    let s = setup(Damage::NotAnArchive);
    let outcome = install(request(&s));
    assert!(
        matches!(
            code(&outcome),
            ErrorCode::NotAPackage | ErrorCode::MpiInvalid
        ),
        "{:?}",
        outcome.error
    );
    assert!(installed(&s.dest).is_empty());
}

#[test]
fn an_unsupported_operation_is_named_and_nothing_is_installed() {
    let s = setup(Damage::UnsupportedOperation);
    let outcome = install(request(&s));
    assert_eq!(code(&outcome), ErrorCode::UnsupportedFeature);
    assert_eq!(
        outcome.error.unwrap().feature.as_deref(),
        Some("asset_op:3")
    );
    assert!(installed(&s.dest).is_empty());
}

#[test]
fn a_missing_source_file_is_found_before_the_first_write_and_leaves_nothing_behind() {
    // Found by this synthetic world: the install used to write every other asset, fail on this one at the end and
    // keep a journal. The pre-flight now names the asset before anything is written.
    let s = setup(Damage::MissingSourceFile);
    let outcome = install(request(&s));
    assert_eq!(code(&outcome), ErrorCode::AssetFailed);
    let message = outcome.error.unwrap().message;
    assert!(message.contains("nothing was written"), "{message}");
    assert!(message.contains("absent.dds"), "{message}");
    assert_eq!(outcome.report.assets.done, 0);
    assert!(installed(&s.dest).is_empty(), "{:?}", installed(&s.dest));
    assert!(!s.dest.join(JOURNAL_FILE).exists());
    assert!(verify_destination(&s.dest).error.is_none());
}

#[test]
fn a_dry_run_runs_the_pre_flight_too() {
    let s = setup(Damage::MissingSourceFile);
    let outcome = install(InstallRequest {
        dry_run: true,
        ..request(&s)
    });
    assert_eq!(code(&outcome), ErrorCode::AssetFailed);
    assert!(outcome.error.unwrap().message.contains("absent.dds"));
    assert!(installed(&s.dest).is_empty());
}

#[test]
fn a_target_path_that_climbs_out_of_the_destination_is_refused_before_anything_is_written() {
    let s = setup(Damage::PathTraversal);
    let outcome = install(request(&s));
    assert_eq!(code(&outcome), ErrorCode::AssetFailed);
    assert!(outcome.error.unwrap().message.contains("climbs out"));
    assert!(installed(&s.dest).is_empty(), "{:?}", installed(&s.dest));
    assert!(!s.dest.join(JOURNAL_FILE).exists());
    let escaped = s.dest.parent().unwrap().join("escaped.txt");
    let escaped_up = s
        .dest
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("escaped.txt");
    assert!(!escaped.exists() && !escaped_up.exists());
}

#[test]
fn an_asset_that_needs_a_file_a_later_asset_makes_installs_every_time() {
    // Found by this synthetic world: assets ran in parallel with no order, so a package whose first asset copies
    // a file that a later asset makes passed or failed by chance. The assets that depend on each other now run in
    // order; the same package must pass fifty times in a row.
    let s = setup(Damage::OutOfOrder);
    for run in 0..50 {
        let _ = std::fs::remove_dir_all(&s.dest);
        let outcome = install(request(&s));
        assert!(outcome.error.is_none(), "run {run}: {:?}", outcome.error);
        let made = std::fs::read(s.dest.join("renamed.txt")).unwrap();
        assert_eq!(
            std::fs::read(s.dest.join("early.txt")).unwrap(),
            made,
            "run {run}"
        );
        assert_eq!(
            installed(&s.dest).len(),
            s.package.files.len() + 2,
            "run {run}"
        );
    }
}

#[test]
fn a_dry_run_of_the_out_of_order_package_finds_it_whole() {
    let s = setup(Damage::OutOfOrder);
    let outcome = install(InstallRequest {
        dry_run: true,
        ..request(&s)
    });
    assert!(outcome.error.is_none(), "{:?}", outcome.error);
    assert!(installed(&s.dest).is_empty());
}

#[test]
fn a_cancelled_install_resumes_from_its_journal_and_finishes_the_package() {
    use ttwright_contract::Event;
    let s = setup(Damage::None);
    let cancel = CancelToken::new();
    let mut req = request(&s);
    req.cancel = cancel.clone();
    let outcome = run_install(req, &Media, |e: InstallEvent| {
        if let InstallEvent::Event(Event::Progress { message, .. }) = &e
            && message.contains("directory assets")
        {
            cancel.cancel();
        }
    });
    assert_eq!(code(&outcome), ErrorCode::Cancelled);
    assert!(s.dest.join(JOURNAL_FILE).is_file(), "the journal is kept");
    assert!(!s.dest.join("Out.bsa").exists(), "no partial archive");
    // the part that is written is marked as part: verify fails with its own code and says how to go on
    let check = verify_destination(&s.dest);
    let error = check.error.expect("an unfinished install is not verified");
    assert_eq!(error.code, ErrorCode::InstallIncomplete);
    assert!(error.message.contains("--resume"), "{}", error.message);
    let mut req = request(&s);
    req.resume = true;
    let outcome = install(req);
    assert!(outcome.error.is_none(), "{:?}", outcome.error);
    assert!(outcome.report.resumed);
    assert!(verify_destination(&s.dest).error.is_none());
    for path in s.package.files.keys() {
        assert!(s.dest.join(path).is_file(), "{path}");
    }
    assert!(!s.dest.join(JOURNAL_FILE).exists());
}
