// SPDX-License-Identifier: GPL-3.0-only
//! Test level T3, joining `nvdata-bsa`, `nvdata-nif` and `nvdata-dds` (`docs/testing.md`, "The game-data lane").
//!
//! No lower level can show this: it needs real meshes and textures taken out of real archives. For each archive
//! under the roots a bounded, evenly spread sample of its meshes and of its textures is extracted and parsed, and
//! the verdicts are counted. The failing "file" is the archive; the path of an entry inside it is game content and
//! is never printed. A new reader of an asset format joins by adding one `Kind` row.

use std::fs::File;
use std::io::BufReader;
use std::sync::OnceLock;
use std::time::Instant;

use nvdata_bsa::lod_reader::{Archive, Entry};
use nvdata_dds::DdsError;
use nvdata_nif::{NifError, NifFile};
use nvdata_testkit::game_data::{self, Findings, Found, Roots, Source, guarded, par_map};

/// Floor: the fewest archives of the game root that must have been searched.
const FLOOR_ARCHIVES: usize = 10;
/// The most meshes parsed from one archive, and the most textures; an even spread over the archive's entries.
const SAMPLE_PER_KIND_PER_ARCHIVE: usize = 60;
/// The most bytes one extracted asset may have.
const EXTRACT_CAP: u64 = 256 * 1024 * 1024;

fn archives(roots: &Roots) -> &'static Found {
    static FOUND: OnceLock<Found> = OnceLock::new();
    FOUND.get_or_init(|| roots.found(&["bsa"]))
}

fn nif_error(error: &NifError) -> (&'static str, String) {
    match error {
        NifError::Truncated { at, needed } => {
            ("truncated", format!("at {at}, {needed} bytes wanted"))
        }
        NifError::BadMagic => ("bad_magic", String::new()),
        NifError::UnsupportedVersion(version) => {
            ("unsupported_version", format!("{version:#010x}"))
        }
        NifError::UnsupportedEndian(marker) => ("unsupported_endian", format!("{marker}")),
        NifError::BadCount { what, count, .. } => ("bad_count", format!("{what} {count}")),
        NifError::TooManyBlocks { count, .. } => ("too_many_blocks", format!("{count}")),
        NifError::BadBlockType { block, index, .. } => {
            ("bad_block_type", format!("block {block}, index {index}"))
        }
        NifError::BlockSizeMismatch {
            block,
            declared,
            used,
            ..
        } => (
            "block_size_mismatch",
            format!("block {block}, declared {declared}, used {used}"),
        ),
        NifError::BlocksOverrun { block, .. } => ("blocks_overrun", format!("block {block}")),
        NifError::InBlock { block, error, .. } => {
            let (kind, detail) = nif_error(error);
            (kind, format!("block {block}, {detail}"))
        }
        NifError::TrailingBytes(count) => ("trailing_bytes", format!("{count} bytes")),
        NifError::NamedTwice { what, block } => ("named_twice", format!("block {block}, {what}")),
        NifError::Inconsistent(what) => ("inconsistent", (*what).to_owned()),
    }
}

fn dds_error(error: &DdsError) -> (&'static str, String) {
    match error {
        DdsError::Truncated {
            part,
            needed,
            found,
            ..
        } => (
            "truncated",
            format!("{part}: {needed} bytes wanted, {found} there"),
        ),
        DdsError::BadHeader { at, .. } => ("bad_header", format!("at {at}")),
        DdsError::Dx10Header => ("dx10_header", String::new()),
        DdsError::UnsupportedDxgiFormat(format) => ("unsupported_dxgi_format", format!("{format}")),
        DdsError::UnsupportedFormat(four_cc) => {
            ("unsupported_format", format!("four cc {four_cc:?}"))
        }
        DdsError::BadDimensions { width, height } => {
            ("bad_dimensions", format!("{width}x{height}"))
        }
        DdsError::BadMipCount { count, .. } => ("bad_mip_count", format!("{count}")),
        _ => ("other", String::new()),
    }
}

/// The entries of one kind to parse: an even spread, at most [`SAMPLE_PER_KIND_PER_ARCHIVE`].
fn sample<'a>(archive: &'a Archive, extension: &str) -> Vec<&'a Entry> {
    let all: Vec<&Entry> = archive
        .entries()
        .iter()
        .filter(|entry| entry.path().ends_with(extension))
        .collect();
    let step = (all.len() / SAMPLE_PER_KIND_PER_ARCHIVE).max(1);
    all.into_iter()
        .step_by(step)
        .take(SAMPLE_PER_KIND_PER_ARCHIVE)
        .collect()
}

fn asset_checks(source: &Source) -> Findings {
    let mut findings = Findings::new();
    guarded(&mut findings, "assets", source, |findings| {
        findings.checked(source.root);
        if source.is_empty() {
            findings.count("skipped.assets.empty_archive_file", 1);
            return;
        }
        let Ok(file) = File::open(&source.path) else {
            findings.fail("assets.archive.io", source, "");
            return;
        };
        let mut reader = BufReader::new(file);
        let Ok(archive) = Archive::open(&mut reader) else {
            findings.count("skipped.assets.directory_not_read", 1);
            return;
        };
        let started = Instant::now();
        for entry in sample(&archive, ".nif") {
            let Ok(data) = archive.extract(&mut reader, entry, EXTRACT_CAP) else {
                findings.count("skipped.assets.not_extracted", 1);
                continue;
            };
            if data.is_empty() {
                // An entry of no bytes is a placeholder, not a mesh: no reader of meshes can read it.
                findings.count("nif.skipped.empty_entry", 1);
                continue;
            }
            match NifFile::read(&data) {
                Ok(_) => findings.count("nif.read.ok", 1),
                Err(error) => {
                    let (kind, detail) = nif_error(&error);
                    // Does the same file read when what follows the footer is ignored, as the game does?
                    let ignoring = NifFile::read_ignoring_trailing_bytes(&data).is_ok();
                    findings.count(
                        &format!("nif.read.err.{kind}.reads_when_tail_ignored.{ignoring}"),
                        1,
                    );
                    findings.fail(&format!("nif.read.{kind}"), source, detail);
                }
            }
        }
        findings.time("assets.nif", source, started.elapsed(), 0);
        let started = Instant::now();
        for entry in sample(&archive, ".dds") {
            let Ok(data) = archive.extract(&mut reader, entry, EXTRACT_CAP) else {
                findings.count("skipped.assets.not_extracted", 1);
                continue;
            };
            if data.is_empty() {
                // An entry of no bytes is a placeholder, not a texture: no reader of textures can read it.
                findings.count("dds.skipped.empty_entry", 1);
                continue;
            }
            match nvdata_dds::read_header(&data) {
                Ok(_) => findings.count("dds.read_header.ok", 1),
                Err(error) => {
                    let (kind, detail) = dds_error(&error);
                    findings.fail(&format!("dds.read_header.{kind}"), source, detail);
                }
            }
        }
        findings.time("assets.dds", source, started.elapsed(), 0);
    });
    findings
}

#[test]
fn game_data_meshes_and_textures_in_archives_parse_with_the_asset_readers() {
    let name = "game_data_meshes_and_textures_in_archives_parse_with_the_asset_readers";
    let Some(roots) = game_data::start(name) else {
        return;
    };
    let found = archives(&roots);
    let mut findings = Findings::new();
    for part in par_map(&found.files, asset_checks) {
        findings.merge(part);
    }
    findings.finish(name, &roots, FLOOR_ARCHIVES);
}
