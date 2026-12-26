// SPDX-License-Identifier: GPL-3.0-only
//! Test level T3: observations of texture files and of the settings files of distant terrain, in the player's own
//! archives and folders, read as data (rung 2 of the source ladder, `docs/research-method.md`). Each test serves one
//! observation request under `specs/observations/` and keeps its verdict.
//!
//! The header of every texture entry of every archive is read here by counting the bytes the pages describe, and
//! the reader of `nvdata-dds` (both headers, every layout, every mip level decoded) is run next to it, so the two can be
//! compared, and its refusals are counted by error kind. Only counts, header numbers and four-letter format tags are
//! printed; no path and no byte of content leaves the process.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::BufReader;
use std::sync::OnceLock;

use nvdata_bsa::lod_reader::Archive;
#[path = "observed_counting/mod.rs"]
mod counting;

use counting::{bump, header_facts, settings_classes};
use nvdata_testkit::game_data::{self, Findings, Found, Roots, Source, guarded, par_map};

/// Floor: the fewest archives of the game root the lane must read. New Vegas has 21.
const FLOOR_ARCHIVES: usize = 10;
/// The most bytes one extracted entry may have.
const EXTRACT_CAP: u64 = 256 * 1024 * 1024;

fn archives(roots: &Roots) -> &'static Found {
    static FOUND: OnceLock<Found> = OnceLock::new();
    FOUND.get_or_init(|| roots.found(&["bsa"]))
}

/// The kind of a refusal of the texture reader: a fixed word per variant, never the text of the error (it may carry
/// numbers of the file). A variant the match does not name counts as `other`.
fn refusal_kind(error: &nvdata_dds::DdsError) -> &'static str {
    use nvdata_dds::DdsError;
    match error {
        DdsError::Truncated { .. } => "truncated",
        DdsError::BadHeader { .. } => "bad_header",
        DdsError::UnsupportedDxgiFormat(_) => "unsupported_dxgi_format",
        DdsError::UnsupportedFormat(_) => "unsupported_format",
        DdsError::UnsupportedShape(_) => "unsupported_shape",
        DdsError::UnsupportedPixelLayout { .. } => "unsupported_pixel_layout",
        DdsError::BadMipCount { .. } => "bad_mip_count",
        DdsError::BadDimensions { .. } => "bad_dimensions",
        _ => "other",
    }
}

fn texture_facts(source: &Source) -> Findings {
    let mut findings = Findings::new();
    guarded(&mut findings, "observed_textures", source, |findings| {
        findings.checked(source.root);
        if source.is_empty() {
            return;
        }
        let w = source.root.label();
        let Ok(file) = File::open(&source.path) else {
            findings.fail("observed_textures.io", source, "");
            return;
        };
        let mut reader = BufReader::new(file);
        let Ok(archive) = Archive::open(&mut reader) else {
            return;
        };
        let mut table = BTreeMap::new();
        for entry in archive.entries() {
            if !entry.path().to_ascii_lowercase().ends_with(".dds") {
                continue;
            }
            let Ok(data) = archive.extract(&mut reader, entry, EXTRACT_CAP) else {
                bump(&mut table, "entry_not_extracted");
                continue;
            };
            if data.is_empty() {
                bump(&mut table, "entry_of_no_bytes");
                continue;
            }
            let interface = entry
                .path()
                .strip_prefix("textures\\")
                .is_some_and(|rest| rest.starts_with("interface\\"));
            header_facts(&data, interface, &mut table);
            match nvdata_dds::Texture::read(&data) {
                Ok(texture) => {
                    let header = texture.header();
                    bump(&mut table, "reader_of_nvdata_dds.reads_the_header");
                    let layout = match header.layout {
                        nvdata_dds::Layout::Block(_) => "block_compressed",
                        nvdata_dds::Layout::Masked(masks) => match masks.bits {
                            8 => "uncompressed_8_bit",
                            16 => "uncompressed_16_bit",
                            24 => "uncompressed_24_bit",
                            _ => "uncompressed_32_bit",
                        },
                    };
                    bump(&mut table, format!("reader_of_nvdata_dds.reads.{layout}"));
                    // every level of what it read must decode, whatever the layout
                    let sides = if texture.sides() == nvdata_dds::Sides::Six {
                        6
                    } else {
                        1
                    };
                    let levels = |side| texture.decode(side).map(|levels| levels.len());
                    let all: Result<Vec<usize>, _> = (0..sides).map(levels).collect();
                    match all {
                        Ok(all) if all.iter().all(|one| *one == header.mip_count as usize) => {}
                        Ok(_) => bump(&mut table, "reader_of_nvdata_dds.decodes_wrong_level_count"),
                        Err(_) => {
                            bump(&mut table, "reader_of_nvdata_dds.reads_but_does_not_decode");
                        }
                    }
                }
                Err(error) => bump(
                    &mut table,
                    format!("reader_of_nvdata_dds.refuses.{}", refusal_kind(&error)),
                ),
            }
        }
        for (key, n) in table {
            findings.count(&format!("{w}.dds.{key}"), n);
        }
    });
    findings
}

#[test]
fn game_data_observed_textures_use_the_dds_header_and_the_formats_the_page_names() {
    let name = "game_data_observed_textures_use_the_dds_header_and_the_formats_the_page_names";
    let Some(roots) = game_data::start(name) else {
        return;
    };
    let found = archives(&roots);
    let mut findings = Findings::new();
    for part in par_map(&found.files, texture_facts) {
        findings.merge(part);
    }
    if let Some(any) = found.files.first() {
        for kind in ["game", "fo3"] {
            for key in [
                format!("{kind}.dds.not_a_dds_header"),
                format!("{kind}.dds.header_size_field.0"),
                format!("{kind}.dds.reader_of_nvdata_dds.reads_but_does_not_decode"),
                format!("{kind}.dds.reader_of_nvdata_dds.decodes_wrong_level_count"),
            ] {
                let n = findings.counted(&key);
                if n != 0 {
                    findings.fail("observed.refuted.dds_header", any, format!("{key} {n}"));
                }
            }
            if findings.counted(&format!("{kind}.dds.textures")) == 0 {
                findings.fail("observed.no_textures_found", any, kind);
            }
        }
    }
    findings.finish(name, &roots, FLOOR_ARCHIVES);
}

// ---------------------------------------------------------------------------------------------------------------
// Settings files of distant terrain: what exists, by extension and size.
// ---------------------------------------------------------------------------------------------------------------

fn lod_facts(source: &Source) -> Findings {
    let mut findings = Findings::new();
    guarded(&mut findings, "observed_lod_settings", source, |findings| {
        findings.checked(source.root);
        if source.is_empty() {
            return;
        }
        let w = source.root.label();
        let Ok(file) = File::open(&source.path) else {
            findings.fail("observed_lod_settings.io", source, "");
            return;
        };
        let mut reader = BufReader::new(file);
        let Ok(archive) = Archive::open(&mut reader) else {
            return;
        };
        let mut table = BTreeMap::new();
        for entry in archive.entries() {
            let path = entry.path();
            let extension = path.rsplit_once('.').map_or("", |(_, e)| e);
            bump(&mut table, format!("entries.extension.{extension}"));
            let in_settings_folder = path
                .split(['\\', '/'])
                .any(|part| part.eq_ignore_ascii_case("lodsettings"));
            if in_settings_folder {
                bump(
                    &mut table,
                    format!("entries_in_a_folder_named_lodsettings.extension.{extension}"),
                );
            }
            if extension == "dlodsettings"
                && let Ok(data) = archive.extract(&mut reader, entry, EXTRACT_CAP)
            {
                bump(&mut table, format!("dlodsettings.length.{}", data.len()));
                settings_classes(&data, &mut table);
            }
            if extension == "lod" {
                bump(&mut table, "entries_with_extension_lod");
                if let Ok(data) = archive.extract(&mut reader, entry, EXTRACT_CAP) {
                    bump(
                        &mut table,
                        format!("entries_with_extension_lod.length.{}", data.len()),
                    );
                }
            }
        }
        for (key, n) in table {
            findings.count(&format!("{w}.{key}"), n);
        }
    });
    findings
}

#[test]
fn game_data_observed_distant_terrain_settings_are_not_files_of_the_skyrim_layout() {
    let name = "game_data_observed_distant_terrain_settings_are_not_files_of_the_skyrim_layout";
    let Some(roots) = game_data::start(name) else {
        return;
    };
    let found = archives(&roots);
    let mut findings = Findings::new();
    for part in par_map(&found.files, lod_facts) {
        findings.merge(part);
    }
    // Loose files of every root with the extension lod, and files of the settings folder, by extension.
    let loose = roots.found(&["lod"]);
    for (root, count) in loose.per_root() {
        findings.count(
            &format!("{}.loose_files_with_extension_lod", root.label()),
            count as u64,
        );
    }
    if let Some(any) = found.files.first() {
        for kind in ["game", "fo3"] {
            let lod = findings.counted(&format!("{kind}.entries_with_extension_lod"));
            let loose_lod = findings.counted(&format!("{kind}.loose_files_with_extension_lod"));
            let sixteen = findings.counted(&format!("{kind}.dlodsettings.length.16"));
            let settings = findings.counted(&format!(
                "{kind}.entries_in_a_folder_named_lodsettings.extension.dlodsettings"
            ));
            let of_24 = findings.counted(&format!("{kind}.dlodsettings.length.24"));
            if lod + loose_lod + sixteen != 0 || settings == 0 || of_24 != settings {
                findings.fail(
                    "observed.refuted.settings_files_differ_from_the_other_games_layout",
                    any,
                    format!("{kind} {lod} {loose_lod} {sixteen} {settings} {of_24}"),
                );
            }
        }
    }
    findings.finish(name, &roots, FLOOR_ARCHIVES);
}
