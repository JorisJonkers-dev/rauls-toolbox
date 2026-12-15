// SPDX-License-Identifier: GPL-3.0-only
//! Test level T3: every archive reader of the kernel on the player's own archives (`docs/testing.md`, "The
//! game-data lane").
//!
//! Joins no other crate; it is here and not in `nvdev-systest` because every reader it runs is in this crate.
//! The tests read every `.bsa` under the roots of `NVENGINE_GAME_DATA`, `NVENGINE_GAME_DATA_FO3` and
//! `NVENGINE_GAME_DATA_MODS` and say only counts, error kinds, sizes and times; the names of a failing file of a
//! mod are in the private report only. A new reader of archives joins by adding one function to
//! `directory_checks` that records its verdict, and a name in the list of readers in the summary.

use std::fs::File;
use std::io::{BufReader, Read, Seek};
use std::sync::OnceLock;
use std::time::Instant;

use nvdata_bsa::installer_archive::get_bsa_file_sizes;
use nvdata_bsa::lod_error::Error as LodError;
use nvdata_bsa::lod_path::normalise;
use nvdata_bsa::lod_reader::Archive;
use nvdata_bsa::sorter_index::{ArchiveError, PathIds, read_archive_from};
use nvdata_bsa::{BsaError, Directory, read_file};
use nvdata_testkit::game_data::{
    self, Findings, Found, Roots, Source, guarded, is_empty_file, note_caps, par_map,
};

/// Floor: the fewest archives of the game root the lane must read. New Vegas has 21.
const FLOOR_ARCHIVES: usize = 10;
/// The most entries extracted from one archive that has more than [`SMALL_ARCHIVE_ENTRIES`] entries.
const SAMPLE_ENTRIES_PER_ARCHIVE: usize = 128;
/// An archive with at most this many entries has every entry extracted.
const SMALL_ARCHIVE_ENTRIES: usize = 64;
/// The most bytes one extracted entry may have.
const EXTRACT_CAP: u64 = 512 * 1024 * 1024;
/// The most entry paths handed to the reader that works from a path (the one that reads the whole file).
const PATHS_FOR_PATH_READER: usize = 16;
/// An archive larger than this is not given to the reader that loads the whole file (it holds all of it in memory).
const WHOLE_FILE_READER_MAX_BYTES: u64 = 256 * 1024 * 1024;
/// The archive flag that puts the path of each file in front of its data.
const FLAG_EMBED_NAMES: u32 = 0x100;

fn archives(roots: &Roots) -> &'static Found {
    static FOUND: OnceLock<Found> = OnceLock::new();
    FOUND.get_or_init(|| roots.found(&["bsa"]))
}

fn bsa_error(error: &BsaError) -> (&'static str, String) {
    match error {
        BsaError::Io(_) => ("io", String::new()),
        BsaError::NotBsa => ("not_bsa", String::new()),
        BsaError::UnsupportedVersion(version) => {
            ("unsupported_version", format!("version {version}"))
        }
        BsaError::Corrupt(why) => ("corrupt", why.clone()),
    }
}

fn lod_error(error: &LodError) -> (&'static str, String) {
    match error {
        LodError::NotAnArchive => ("not_an_archive", String::new()),
        LodError::UnsupportedVersion(version) => {
            ("unsupported_version", format!("version {version}"))
        }
        LodError::Unsupported(what) => ("unsupported", (*what).to_owned()),
        LodError::Truncated { what } => ("truncated", (*what).to_owned()),
        LodError::Malformed(why) => ("malformed", (*why).to_owned()),
        LodError::TooLarge { claimed, cap } => ("too_large", format!("{claimed} > {cap}")),
        LodError::Decompress => ("decompress", String::new()),
        LodError::Io(kind) => ("io", format!("{kind}")),
    }
}

fn sorter_error(error: &ArchiveError) -> (&'static str, String) {
    match error {
        ArchiveError::Io(_) => ("io", String::new()),
        ArchiveError::Unsupported(_) => ("unsupported", String::new()),
        ArchiveError::Malformed(why) => ("malformed", (*why).to_owned()),
        ArchiveError::TooMuch => ("too_much", String::new()),
        _ => ("other", String::new()),
    }
}

/// The directory of one archive with every reader, and the agreement between them.
fn directory_checks(source: &Source) -> Findings {
    let mut findings = Findings::new();
    guarded(&mut findings, "bsa.directory", source, |findings| {
        directory_inner(findings, source);
    });
    findings
}

fn directory_inner(findings: &mut Findings, source: &Source) {
    findings.checked(source.root);
    if is_empty_file(findings, "bsa", source) {
        return;
    }
    let bytes = source.len();

    let started = Instant::now();
    let directory = read_file(&source.path);
    findings.time("directory.read_file", source, started.elapsed(), bytes);
    let directory = match directory {
        Ok(directory) => Some(directory),
        Err(error) => {
            let (kind, detail) = bsa_error(&error);
            findings.fail(&format!("bsa.read_file.{kind}"), source, detail);
            None
        }
    };

    let started = Instant::now();
    let archive = File::open(&source.path)
        .map_err(|_| LodError::Io(std::io::ErrorKind::Other))
        .and_then(|file| Archive::open(&mut BufReader::new(file)));
    findings.time("directory.lod_reader", source, started.elapsed(), bytes);
    let archive = match archive {
        Ok(archive) => Some(archive),
        Err(error) => {
            let (kind, detail) = lod_error(&error);
            findings.fail(&format!("bsa.lod_reader.{kind}"), source, detail);
            None
        }
    };

    let started = Instant::now();
    let mut keys = Vec::new();
    let mut budget = 4_000_000_usize;
    let sorter = File::open(&source.path)
        .map_err(ArchiveError::Io)
        .and_then(|file| {
            read_archive_from(
                BufReader::new(file),
                bytes,
                &PathIds::default(),
                &mut keys,
                &mut budget,
            )
        });
    findings.time("directory.sorter_index", source, started.elapsed(), bytes);
    let sorter = match sorter {
        Ok(()) => Some(keys.len()),
        Err(error) => {
            let (kind, detail) = sorter_error(&error);
            findings.fail(&format!("bsa.sorter_index.{kind}"), source, detail);
            None
        }
    };

    if let (Some(directory), Some(archive)) = (&directory, &archive) {
        compare_directory_and_index(findings, source, directory, archive);
    }
    if let (Some(count), Some(archive)) = (sorter, &archive) {
        if count == archive.entries().len() {
            findings.count("agree.entry_count.sorter_index", 1);
        } else {
            findings.fail(
                "disagree.entry_count.sorter_index",
                source,
                format!("{count} against {}", archive.entries().len()),
            );
        }
    }
    if let Some(directory) = &directory {
        path_reader(findings, source, directory, bytes);
    }
}

fn compare_directory_and_index(
    findings: &mut Findings,
    source: &Source,
    directory: &Directory,
    archive: &Archive,
) {
    if directory.files.len() != archive.entries().len() {
        findings.fail(
            "disagree.entry_count.read_file_lod_reader",
            source,
            format!(
                "{} against {}",
                directory.files.len(),
                archive.entries().len()
            ),
        );
        return;
    }
    findings.count("agree.entry_count.read_file_lod_reader", 1);
    let mut left: Vec<(String, u32, bool)> = directory
        .files
        .iter()
        .map(|entry| (normalise(&entry.path), entry.size, entry.compressed))
        .collect();
    let mut right: Vec<(String, u32, bool)> = archive
        .entries()
        .iter()
        .map(|entry| {
            (
                normalise(entry.path()),
                entry.stored_size(),
                entry.is_compressed(),
            )
        })
        .collect();
    left.sort();
    right.sort();
    let paths_agree = left
        .iter()
        .map(|row| &row.0)
        .eq(right.iter().map(|row| &row.0));
    if !paths_agree {
        findings.fail("disagree.paths.read_file_lod_reader", source, "");
    } else if left == right {
        findings.count("agree.paths_sizes_flags.read_file_lod_reader", 1);
    } else {
        findings.fail("disagree.sizes_or_flags.read_file_lod_reader", source, "");
    }
}

/// The reader that works from a path (it loads the whole file): it opens, and finds a sample of paths.
fn path_reader(findings: &mut Findings, source: &Source, directory: &Directory, bytes: u64) {
    if bytes > WHOLE_FILE_READER_MAX_BYTES {
        findings.count("skipped.path_reader.larger_than_bound", 1);
        return;
    }
    let step = (directory.files.len() / PATHS_FOR_PATH_READER).max(1);
    let wanted: Vec<&str> = directory
        .files
        .iter()
        .step_by(step)
        .take(PATHS_FOR_PATH_READER)
        .map(|entry| entry.path.as_str())
        .collect();
    let started = Instant::now();
    let sizes = get_bsa_file_sizes(&source.path, &wanted);
    findings.time("directory.path_reader", source, started.elapsed(), bytes);
    match sizes {
        Err(_) => findings.fail("bsa.path_reader.error", source, ""),
        Ok(sizes) => {
            if sizes.len() == wanted.len() {
                findings.count("agree.found.path_reader", 1);
            } else {
                findings.fail(
                    "disagree.found.path_reader",
                    source,
                    format!("{} of {}", sizes.len(), wanted.len()),
                );
            }
            // An uncompressed file's size is its stored size; a compressed one is an estimate (documented).
            let stored_differs = directory.files.iter().any(|entry| {
                !entry.compressed
                    && directory.flags & FLAG_EMBED_NAMES == 0
                    && sizes
                        .get(&entry.path)
                        .is_some_and(|size| u32::try_from(*size).ok() != Some(entry.size))
            });
            if stored_differs {
                findings.fail("disagree.uncompressed_size.path_reader", source, "");
            }
        }
    }
}

#[test]
fn game_data_archive_directories_read_with_every_reader_and_the_readers_agree() {
    let Some(roots) = game_data::start(
        "game_data_archive_directories_read_with_every_reader_and_the_readers_agree",
    ) else {
        return;
    };
    let found = archives(&roots);
    let mut findings = Findings::new();
    for part in par_map(&found.files, directory_checks) {
        findings.merge(part);
    }
    if let Some(any) = found.files.first() {
        note_caps(&mut findings, found, any);
    }
    findings.finish(
        "game_data_archive_directories_read_with_every_reader_and_the_readers_agree",
        &roots,
        FLOOR_ARCHIVES,
    );
}

/// The entries to extract: all of a small archive, an even spread of a large one.
fn sample(count: usize) -> Vec<usize> {
    if count <= SMALL_ARCHIVE_ENTRIES {
        return (0..count).collect();
    }
    let step = count / SAMPLE_ENTRIES_PER_ARCHIVE;
    (0..count)
        .step_by(step.max(1))
        .take(SAMPLE_ENTRIES_PER_ARCHIVE)
        .collect()
}

fn extract_checks(source: &Source) -> Findings {
    let mut findings = Findings::new();
    guarded(&mut findings, "bsa.extract", source, |findings| {
        extract_inner(findings, source);
    });
    findings
}

fn extract_inner(findings: &mut Findings, source: &Source) {
    findings.checked(source.root);
    if source.is_empty() {
        // The directory test counts a file of no bytes.
        findings.count("skipped.extract.empty_file", 1);
        return;
    }
    let Ok(file) = File::open(&source.path) else {
        findings.fail("bsa.extract.io", source, "cannot open");
        return;
    };
    let mut reader = BufReader::new(file);
    let Ok(archive) = Archive::open(&mut reader) else {
        // The directory test counts this; there is nothing to extract.
        findings.count("skipped.extract.directory_not_read", 1);
        return;
    };
    let embedded = read_file(&source.path).is_ok_and(|d| d.flags & FLAG_EMBED_NAMES != 0);
    extract_sample(findings, source, &archive, &mut reader, embedded);
}

fn extract_sample<R: Read + Seek>(
    findings: &mut Findings,
    source: &Source,
    archive: &Archive,
    reader: &mut R,
    embedded: bool,
) {
    let started = Instant::now();
    let mut largest = 0_u64;
    for at in sample(archive.entries().len()) {
        let entry = &archive.entries()[at];
        match archive.extract(reader, entry, EXTRACT_CAP) {
            Ok(data) => {
                largest = largest.max(data.len() as u64);
                findings.count("extract.entries", 1);
                if !entry.is_compressed()
                    && !embedded
                    && data.len() as u64 != u64::from(entry.stored_size())
                {
                    findings.fail(
                        "bsa.extract.stored_size_differs",
                        source,
                        "uncompressed entry",
                    );
                }
            }
            Err(error) => {
                let (kind, detail) = lod_error(&error);
                findings.fail(&format!("bsa.extract.{kind}"), source, detail);
            }
        }
    }
    findings.time("extract.sample", source, started.elapsed(), largest);
}

#[test]
fn game_data_archive_entries_extract_to_their_recorded_size() {
    let Some(roots) = game_data::start("game_data_archive_entries_extract_to_their_recorded_size")
    else {
        return;
    };
    let found = archives(&roots);
    let mut findings = Findings::new();
    for part in par_map(&found.files, extract_checks) {
        findings.merge(part);
    }
    findings.finish(
        "game_data_archive_entries_extract_to_their_recorded_size",
        &roots,
        FLOOR_ARCHIVES,
    );
}
