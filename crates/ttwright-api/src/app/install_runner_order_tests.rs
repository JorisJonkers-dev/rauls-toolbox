// SPDX-License-Identifier: GPL-3.0-only
//! The order in which the install runner hands assets to the media work, what it checks before the first asset,
//! and what a stopped install leaves behind. The media work is a fake that records what it is given, so no file
//! of the package is written and no timing is involved.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

use anyhow::Result;
use ttwright_contract::{ErrorCode, Event, Phase, RedirectedFile};
use ttwright_core::models::Asset;
use ttwright_testkit::{Fixture, Manifest};

use super::{InstallOutcome, InstallRequest, run_install};
use crate::app::{InstallEvent, JOURNAL_FILE, unfinished_install};
use crate::media::{AssetJob, AssetMedia, AssetRun, AudioRefusal};
use crate::services::ProcessingStats;

const GAME: usize = 0;
const DEST: usize = 2;
const ARCHIVE: usize = 3;

#[derive(Default)]
struct Seen {
    started: bool,
    /// The manifest indices of each call of `process_assets`.
    calls: Vec<Vec<usize>>,
    /// Whether the journal was on disk when each call began.
    journal_on_disk: Vec<bool>,
    /// Assets that fail when they are processed.
    fail: BTreeSet<usize>,
    /// Report the run as cancelled after this call.
    cancel: bool,
}

#[derive(Clone, Default)]
struct Recorder(Arc<Mutex<Seen>>);

impl Recorder {
    fn seen<T>(&self, f: impl FnOnce(&mut Seen) -> T) -> T {
        f(&mut self.0.lock().unwrap())
    }
}

struct Run {
    seen: Arc<Mutex<Seen>>,
    journal: Arc<crate::app::Journal>,
    destination: std::path::PathBuf,
}

impl AssetRun for Run {
    fn archive_locations(&self) -> Vec<i32> {
        vec![ARCHIVE as i32]
    }

    fn redirected_assets(&self, _assets: &[Asset]) -> Vec<RedirectedFile> {
        Vec::new()
    }

    fn process_assets(
        &self,
        assets: &[Asset],
        progress: &(dyn Fn(usize, usize, &str) + Send + Sync),
    ) -> Result<ProcessingStats> {
        let mut seen = self.seen.lock().unwrap();
        seen.calls.push(assets.iter().map(|a| a.index).collect());
        seen.journal_on_disk
            .push(self.destination.join(JOURNAL_FILE).is_file());
        let mut stats = ProcessingStats::default();
        for (at, asset) in assets.iter().enumerate() {
            if seen.fail.contains(&asset.index) {
                stats.failed += 1;
                stats.errors.push(format!("asset {} failed", asset.index));
            } else {
                stats.success += 1;
                self.journal.record_asset(asset.index);
            }
            progress(at + 1, assets.len(), "x");
        }
        stats.cancelled = seen.cancel;
        Ok(stats)
    }
}

impl AssetMedia for Recorder {
    fn start(&self, job: AssetJob<'_>) -> Result<Box<dyn AssetRun>> {
        self.seen(|s| s.started = true);
        Ok(Box::new(Run {
            seen: self.0.clone(),
            journal: job.journal,
            destination: job.work_dir,
        }))
    }

    fn check_audio(&self, _: &str, _: Option<&str>) -> Result<(), AudioRefusal> {
        Ok(())
    }
}

/// A package whose assets are the ones `assets` adds, over the four locations of the fixture.
fn manifest(assets: impl FnOnce(&mut Manifest)) -> Manifest {
    let mut m = Manifest::new("Tale of Two Wastelands", "3.4.0");
    m.variable(
        "FO3ROOT",
        4,
        Some("HKLM\\Software\\Synthetic\\Installed Path"),
    );
    m.location("FO3 Data", 0, "%FO3DATA%");
    m.location("Synthetic.bsa", 1, "%FO3DATA%\\Synthetic.bsa");
    m.location("Destination", 0, "%DESTINATION%");
    m.archive_target("Out.bsa", "%DESTINATION%\\Out.bsa");
    assets(&mut m);
    m
}

/// The reader listed first, the file it reads made by a new file listed after it, and a copy of its own.
fn reader_first(m: &mut Manifest) {
    m.asset(0, "", DEST, DEST, "new.txt", Some("early.txt"))
        .asset(1, "", DEST, DEST, "new.txt", None)
        .asset(0, "", GAME, DEST, "loose.txt", None);
}

fn request(fixture: &Fixture) -> InstallRequest {
    InstallRequest {
        mpi_path: fixture.mpi.clone(),
        fallout3_path: Some(fixture.fallout3.clone()),
        destination_path: fixture.dest.clone(),
        ..InstallRequest::default()
    }
}

fn install(
    request: InstallRequest,
    media: &Recorder,
    progress: &Mutex<Vec<(u64, u64)>>,
) -> InstallOutcome {
    run_install(request, media, |event: InstallEvent| {
        if let InstallEvent::Event(Event::Progress {
            phase: Phase::Assets,
            done,
            of,
            ..
        }) = event
        {
            progress.lock().unwrap().push((done, of));
        }
    })
}

fn run_with(
    label: &str,
    assets: impl FnOnce(&mut Manifest),
    configure: impl FnOnce(&mut InstallRequest),
) -> (Fixture, Recorder, InstallOutcome, Vec<(u64, u64)>) {
    let fixture = Fixture::with_manifest(label, &manifest(assets));
    let media = Recorder::default();
    let progress = Mutex::new(Vec::new());
    let mut req = request(&fixture);
    configure(&mut req);
    let outcome = install(req, &media, &progress);
    let progress = progress.into_inner().unwrap();
    (fixture, media, outcome, progress)
}

fn code(outcome: &InstallOutcome) -> ErrorCode {
    outcome.error.as_ref().expect("the install fails").code
}

#[test]
fn a_reader_listed_before_its_writer_runs_after_it() {
    let (_f, media, outcome, _) = run_with("order-reader", reader_first, |_| {});
    assert!(outcome.error.is_none(), "{:?}", outcome.error);
    // #0 reads what #1 makes; #2 is independent and runs together with #1
    assert_eq!(media.seen(|s| s.calls.clone()), vec![vec![1, 2], vec![0]]);
    assert_eq!(outcome.report.assets.done, 3);
}

#[test]
fn assets_that_share_nothing_are_handed_over_in_one_call_as_before() {
    let (_f, media, outcome, _) = run_with(
        "order-independent",
        |m| {
            m.asset(0, "", GAME, DEST, "loose.txt", None)
                .asset(1, "", DEST, DEST, "new.txt", None)
                .asset(0, "", GAME, ARCHIVE, "loose.txt", Some("in\\archive.txt"));
        },
        |_| {},
    );
    assert!(outcome.error.is_none(), "{:?}", outcome.error);
    assert_eq!(media.seen(|s| s.calls.clone()), vec![vec![0, 1, 2]]);
}

#[test]
fn the_assets_of_an_archive_go_with_the_last_wave() {
    let (_f, media, outcome, _) = run_with(
        "order-archive",
        |m| {
            m.asset(0, "", DEST, DEST, "new.txt", Some("early.txt"))
                .asset(0, "", GAME, ARCHIVE, "loose.txt", Some("in\\archive.txt"))
                .asset(1, "", DEST, DEST, "new.txt", None);
        },
        |_| {},
    );
    assert!(outcome.error.is_none(), "{:?}", outcome.error);
    assert_eq!(media.seen(|s| s.calls.clone()), vec![vec![2], vec![0, 1]]);
}

#[test]
fn progress_counts_on_across_the_waves() {
    let (_f, _media, outcome, progress) = run_with("order-progress", reader_first, |_| {});
    assert!(outcome.error.is_none());
    assert_eq!(progress, vec![(1, 3), (2, 3), (3, 3)]);
}

#[test]
fn assets_that_need_each_others_files_in_a_circle_stop_the_install_before_it_starts() {
    let (f, media, outcome, _) = run_with(
        "order-cycle",
        |m| {
            m.asset(0, "", DEST, DEST, "a.txt", Some("b.txt")).asset(
                0,
                "",
                DEST,
                DEST,
                "b.txt",
                Some("a.txt"),
            );
        },
        |_| {},
    );
    assert_eq!(code(&outcome), ErrorCode::AssetCycle);
    let message = &outcome.error.unwrap().message;
    assert!(message.contains("#0 -> #1 -> #0"), "{message}");
    assert!(!media.seen(|s| s.started));
    assert_eq!(unfinished_install(&f.dest).unwrap(), None);
}

#[test]
fn a_source_file_that_is_not_there_stops_the_install_before_anything_is_written() {
    for dry_run in [false, true] {
        let (f, media, outcome, _) = run_with(
            "order-missing",
            |m| {
                m.asset(0, "", GAME, DEST, "loose.txt", None).asset(
                    0,
                    "",
                    GAME,
                    DEST,
                    "absent\\one.dds",
                    None,
                );
            },
            |r| r.dry_run = dry_run,
        );
        assert_eq!(code(&outcome), ErrorCode::AssetFailed, "dry run {dry_run}");
        let error = outcome.error.unwrap();
        assert!(error.message.contains("nothing was written"), "{error}");
        assert!(error.message.contains("absent"), "{error}");
        assert!(!media.seen(|s| s.started), "dry run {dry_run}");
        assert_eq!(outcome.report.assets.done, 0);
        assert!(!f.dest.join("loose.txt").exists());
        assert_eq!(unfinished_install(&f.dest).unwrap(), None);
    }
}

#[test]
fn a_target_path_that_climbs_out_of_the_destination_stops_the_install_before_it_starts() {
    let (f, media, outcome, _) = run_with(
        "order-traversal",
        |m| {
            m.asset(0, "", GAME, DEST, "loose.txt", None).asset(
                1,
                "",
                DEST,
                DEST,
                "new.txt",
                Some("..\\..\\escaped.txt"),
            );
        },
        |_| {},
    );
    assert_eq!(code(&outcome), ErrorCode::AssetFailed);
    assert!(outcome.error.unwrap().message.contains("climbs out"));
    assert!(!media.seen(|s| s.started));
    assert_eq!(unfinished_install(&f.dest).unwrap(), None);
}

#[test]
fn a_package_that_lacks_a_file_it_names_is_found_before_the_first_write() {
    let (_f, media, outcome, _) = run_with(
        "order-package-file",
        |m| {
            m.asset(1, "", DEST, DEST, "not-in-the-package.txt", None);
        },
        |_| {},
    );
    assert_eq!(code(&outcome), ErrorCode::AssetFailed);
    assert!(
        outcome
            .error
            .unwrap()
            .message
            .contains("the package has no file")
    );
    assert!(!media.seen(|s| s.started));
}

#[test]
fn the_journal_is_on_disk_when_the_first_asset_is_handed_over_and_not_in_a_dry_run() {
    let (_f, media, outcome, _) = run_with("order-marker", reader_first, |_| {});
    assert!(outcome.error.is_none());
    assert_eq!(media.seen(|s| s.journal_on_disk.clone()), vec![true, true]);
    let (_f, media, outcome, _) = run_with("order-marker-dry", reader_first, |r| r.dry_run = true);
    assert!(outcome.error.is_none());
    assert_eq!(
        media.seen(|s| s.journal_on_disk.clone()),
        vec![false, false]
    );
}

#[test]
fn a_failed_asset_stops_the_later_waves_and_leaves_a_journal_that_says_so() {
    let fixture = Fixture::with_manifest("order-failed", &manifest(reader_first));
    let media = Recorder::default();
    media.seen(|s| s.fail.insert(1));
    let progress = Mutex::new(Vec::new());
    let outcome = install(request(&fixture), &media, &progress);
    assert_eq!(code(&outcome), ErrorCode::AssetFailed);
    // the wave of #1 and #2 ran; #0 waited for #1 and did not run
    assert_eq!(media.seen(|s| s.calls.clone()), vec![vec![1, 2]]);
    assert_eq!(
        (outcome.report.assets.done, outcome.report.assets.failed),
        (1, 1)
    );
    let left = unfinished_install(&fixture.dest)
        .unwrap()
        .expect("a journal");
    assert_eq!(left.assets_done, 1);
    let stop = left.stopped.expect("it says how it stopped");
    assert_eq!(stop.code, "asset_failed");

    // the fault is gone: the same command with --resume finishes the package
    media.seen(|s| {
        s.fail.clear();
        s.calls.clear();
    });
    let mut again = request(&fixture);
    again.resume = true;
    let outcome = install(again, &media, &progress);
    assert!(outcome.error.is_none(), "{:?}", outcome.error);
    assert!(outcome.report.resumed);
    assert_eq!(outcome.report.assets.resumed, 1);
    assert_eq!(media.seen(|s| s.calls.clone()), vec![vec![1], vec![0]]);
    assert_eq!(unfinished_install(&fixture.dest).unwrap(), None);
}

#[test]
fn a_cancelled_install_says_so_in_its_journal() {
    let fixture = Fixture::with_manifest("order-cancelled", &manifest(reader_first));
    let media = Recorder::default();
    media.seen(|s| s.cancel = true);
    let outcome = install(request(&fixture), &media, &Mutex::new(Vec::new()));
    assert_eq!(code(&outcome), ErrorCode::Cancelled);
    assert_eq!(media.seen(|s| s.calls.clone()), vec![vec![1, 2]]);
    let stop = unfinished_install(&fixture.dest)
        .unwrap()
        .and_then(|left| left.stopped)
        .expect("a stop");
    assert_eq!(stop.code, "cancelled");
}

#[test]
fn a_failed_check_leaves_no_journal() {
    // the manifest's own checks run before the asset check; a failure there writes nothing either
    let fixture = Fixture::with_manifest("order-check", &manifest(reader_first));
    let media = Recorder::default();
    let mut req = request(&fixture);
    // a Fallout 3 copy that is not one: the install stops before any asset
    req.fallout3_path = Some(fixture.dest.join("not-a-game"));
    let outcome = install(req, &media, &Mutex::new(Vec::new()));
    assert!(outcome.error.is_some());
    assert!(!media.seen(|s| s.started));
    assert_eq!(unfinished_install(&fixture.dest).unwrap(), None);
}
