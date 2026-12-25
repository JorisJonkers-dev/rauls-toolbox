// SPDX-License-Identifier: GPL-3.0-only
//! Test level T3, joining `ttwright-api` and the game's folders and archives (`docs/testing.md`, "The game-data
//! lane").
//!
//! Two readers of game files in `ttwright-api`. `validate_game_path` must recognise the game folder that holds each
//! data root (New Vegas for the game root, Fallout 3 for the Fallout 3 root). `BsaHandler::extract_from_bytes`, which
//! reads through `ba2`, extracts a sample of files of every archive and must give as many bytes as the reader of
//! `nvdata-bsa` extracts. Only counts and error kinds are printed.

use std::fs::File;
use std::io::BufReader;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use nvdata_bsa::lod_reader::Archive;
use nvdata_testkit::game_data::{
    self, Findings, Found, RootKind, Roots, Source, guarded, note_caps, par_map,
};
use ttwright_api::{BsaHandler, GameKind, validate_game_path};

/// Floor: the fewest archives of the game root the lane must read. New Vegas has 21.
const FLOOR_ARCHIVES: usize = 10;
/// The most entries of an archive extracted by both readers.
const ENTRIES_PER_ARCHIVE: usize = 8;
/// The most bytes one extracted entry may have; larger entries are counted and left out.
const EXTRACT_CAP: u64 = 64 * 1024 * 1024;
/// `ba2` reads a whole archive for one file; archives above this size are counted and left out.
const WHOLE_FILE_READER_MAX_BYTES: u64 = 256 * 1024 * 1024;
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

fn archives(roots: &Roots) -> &'static Found {
    static FOUND: OnceLock<Found> = OnceLock::new();
    FOUND.get_or_init(|| roots.found(&["bsa"]))
}

fn extract_checks(source: &Source) -> Findings {
    let mut findings = Findings::new();
    guarded(&mut findings, "ttwright_extract", source, |findings| {
        extract_inner(findings, source);
    });
    findings
}

fn extract_inner(findings: &mut Findings, source: &Source) {
    findings.checked(source.root);
    if source.is_empty() {
        // The directory test of `nvdata-bsa` holds the expected class for files of no bytes.
        findings.count("skipped.empty_file", 1);
        return;
    }
    let bytes = source.len();
    if bytes > WHOLE_FILE_READER_MAX_BYTES {
        findings.count("skipped.archive_larger_than_whole_file_cap", 1);
        return;
    }
    let Ok(file) = File::open(&source.path) else {
        findings.fail("ttwright_extract.io", source, "");
        return;
    };
    let mut reader = BufReader::new(file);
    let Ok(archive) = Archive::open(&mut reader) else {
        findings.count("skipped.archive_not_read_by_nvdata", 1);
        return;
    };
    let entries = archive.entries().len();
    if entries == 0 {
        return;
    }
    let _turn = ONE_AT_A_TIME
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let step = (entries / ENTRIES_PER_ARCHIVE).max(1);
    let Ok(whole) = std::fs::read(&source.path) else {
        findings.fail("ttwright_extract.io", source, "");
        return;
    };
    for at in (0..entries).step_by(step).take(ENTRIES_PER_ARCHIVE) {
        let entry = &archive.entries()[at];
        let Ok(ours) = archive.extract(&mut reader, entry, EXTRACT_CAP) else {
            findings.count("skipped.entry_not_extracted_by_nvdata", 1);
            continue;
        };
        let started = Instant::now();
        let theirs = BsaHandler::extract_from_bytes(&whole, &entry.path().replace('\\', "/"));
        findings.time(
            "ttwright_extract.extract_from_bytes",
            source,
            started.elapsed(),
            bytes,
        );
        match theirs {
            Ok(data) if data.len() == ours.len() => findings.count("agree.extract.size", 1),
            Ok(_) => findings.fail("disagree.extract.size_differs", source, ""),
            Err(_) => findings.fail("ttwright_extract.extract_from_bytes.error", source, ""),
        }
    }
}

#[test]
fn game_data_game_folders_are_recognised_and_archives_extract_through_the_installer_reader() {
    let name =
        "game_data_game_folders_are_recognised_and_archives_extract_through_the_installer_reader";
    let Some(roots) = game_data::start(name) else {
        return;
    };
    let found = archives(&roots);
    let mut findings = Findings::new();
    if let Some(any) = found.files.first() {
        note_caps(&mut findings, found, any);
    }
    for (kind, folder) in roots.all() {
        let game = match kind {
            RootKind::Game => Some(GameKind::FalloutNewVegas),
            RootKind::Fallout3 => Some(GameKind::Fallout3),
            RootKind::Mods => None,
        };
        let any = Source {
            root: kind,
            path: folder.to_path_buf(),
        };
        if let (Some(game), Some(parent)) = (game, folder.parent()) {
            if validate_game_path(game, parent) {
                findings.count(&format!("game_folder.recognised.{}", kind.label()), 1);
            } else {
                findings.fail("ttwright_game_path.not_recognised", &any, kind.label());
            }
        }
    }
    for part in par_map(&found.files, extract_checks) {
        findings.merge(part);
    }
    findings.finish(name, &roots, FLOOR_ARCHIVES);
}
