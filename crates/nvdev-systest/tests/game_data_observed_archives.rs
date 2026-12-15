// SPDX-License-Identifier: GPL-3.0-only
//! Test level T3: observations of the archive layout in the player's own archives, read as data (rung 2 of the
//! source ladder, `docs/research-method.md`). Each test serves one observation request under `specs/observations/`
//! and keeps its verdict: a count that would refute the claim fails the lane.
//!
//! The directory of every archive is read here by plain counting of the bytes the pages describe, not with a reader
//! of the repository, so that the readers are checked against what is measured and not against themselves. The
//! name hash is the one function of `nvdata-bsa` ([`nvdata_bsa::lod_writer::name_hash`]), called, not read. Only
//! counts, header numbers and error kinds are printed; no name, path or byte of content leaves the process.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::sync::OnceLock;

use nvdata_bsa::lod_writer::name_hash;
use nvdata_inflate::{InflateError, Trailer, zlib_decompress_ex};
#[path = "observed_counting/mod.rs"]
mod counting;

use counting::{bump, le32, read_directory, read_exact};
use nvdata_testkit::game_data::{self, Findings, Found, Roots, Source, guarded, par_map};

/// Floor: the fewest archives of the game root the lane must read. New Vegas has 21.
const FLOOR_ARCHIVES: usize = 10;
/// A file larger than this is counted and not inflated.
const INFLATE_CAP: u64 = 1 << 30;

fn archives(roots: &Roots) -> &'static Found {
    static FOUND: OnceLock<Found> = OnceLock::new();
    FOUND.get_or_init(|| roots.found(&["bsa"]))
}

fn open(source: &Source) -> Option<(File, u64)> {
    let file = File::open(&source.path).ok()?;
    let length = file.metadata().ok()?.len();
    Some((file, length))
}

// ---------------------------------------------------------------------------------------------------------------
// Question 4, the layout: versions, flags, record sizes, byte order.
// ---------------------------------------------------------------------------------------------------------------

#[allow(clippy::too_many_lines)] // one flat list of the measurements of one question
fn layout_facts(source: &Source) -> Findings {
    let mut findings = Findings::new();
    guarded(&mut findings, "observed_archives", source, |findings| {
        findings.checked(source.root);
        if source.is_empty() {
            // A file of no bytes is a stub, not an archive; the lane counts it and reads nothing from it.
            findings.count(
                &format!("{}.archive.file_of_no_bytes", source.root.label()),
                1,
            );
            return;
        }
        let w = source.root.label();
        let Some((mut file, length)) = open(source) else {
            findings.fail("observed_archives.io", source, "");
            return;
        };
        let Some(dir) = read_directory(&mut file, length) else {
            findings.count(&format!("{w}.archive.directory_not_read_by_counting"), 1);
            return;
        };
        let h = &dir.header;
        findings.count(&format!("{w}.archive.read"), 1);
        findings.count(&format!("{w}.archive.version.{}", h.version), 1);
        findings.count(
            &format!(
                "{w}.archive.folder_records_start_at_36.{}",
                h.folders_at == 36
            ),
            1,
        );
        findings.count(&format!("{w}.archive.flags.value.{:#x}", h.flags), 1);
        for bit in 0..16 {
            if h.flags & (1 << bit) != 0 {
                findings.count(&format!("{w}.archive.flag_bit_set.{:#x}", 1_u32 << bit), 1);
            }
        }
        findings.count(
            &format!("{w}.archive.file_type_flags.value.{:#x}", h.file_flags),
            1,
        );
        findings.count(
            &format!("{w}.archive.header_padding_is_zero.{}", h.padding == 0),
            1,
        );
        // The record sizes: every block lies where the folder record says only if the folder records are 16
        // bytes and the file records 16 bytes each.
        let in_place = dir
            .folders
            .iter()
            .filter(|f| f.block_where_record_says)
            .count() as u64;
        findings.count(&format!("{w}.folders.block_where_record_says"), in_place);
        findings.count(
            &format!("{w}.folders.block_not_where_record_says"),
            dir.folders.len() as u64 - in_place,
        );
        let files: u64 = dir.folders.iter().map(|f| f.records.len() as u64).sum();
        findings.count(&format!("{w}.files"), files);
        findings.count(&format!("{w}.folders"), dir.folders.len() as u64);
        findings.count(
            &format!(
                "{w}.archive.file_count_in_header_equals_records.{}",
                files == u64::from(h.files)
            ),
            1,
        );
        findings.count(
            &format!(
                "{w}.archive.folder_count_in_header_equals_records.{}",
                dir.folders.len() == dir.folder_records.len()
                    && dir.folders.len() == h.folders as usize
            ),
            1,
        );
        findings.count(
            &format!(
                "{w}.archive.folder_names_length_counts_terminators_and_not_length_bytes.{}",
                dir.folder_name_bytes == u64::from(h.folder_names_len)
            ),
            1,
        );
        findings.count(&format!("{w}.archive.with_no_files.{}", files == 0), 1);
        if files == 0 {
            // An archive with no file has no names and no data to measure.
            return;
        }
        findings.count(
            &format!(
                "{w}.archive.names_found_equal_the_file_count.{}",
                dir.names.len() as u64 == files
            ),
            1,
        );
        findings.count(
            &format!(
                "{w}.archive.file_name_block_has_padding_zero_bytes.{}",
                dir.padding_zero_bytes > 0
            ),
            1,
        );
        findings.count(
            &format!(
                "{w}.archive.file_names_block_ends_with_a_zero.{}",
                dir.names_block_ends_with_zero
            ),
            1,
        );
        findings.count(
            &format!(
                "{w}.archive.folder_names_length_header_compared_to_counted.{}",
                u64::from(h.folder_names_len).cmp(&dir.folder_name_bytes) as i8
            ),
            1,
        );
        findings.count(
            &format!(
                "{w}.archive.lowest_file_offset_compared_to_end_of_names_block.{}",
                dir.first_data.map_or(2, |d| d.cmp(&dir.names_end) as i8)
            ),
            1,
        );
        let with_terminators: u64 = dir.names.iter().map(|n| n.len() as u64 + 1).sum();
        findings.count(
            &format!(
                "{w}.archive.file_names_length_equals_names_with_terminators.{}",
                with_terminators == u64::from(h.file_names_len)
            ),
            1,
        );
        findings.count(
            &format!(
                "{w}.archive.file_names_length_at_least_names_with_terminators.{}",
                with_terminators <= u64::from(h.file_names_len)
            ),
            1,
        );
        findings.count(
            &format!(
                "{w}.archive.names_block_ends_where_the_first_file_data_starts.{}",
                dir.names_block_ends_where_data_starts
            ),
            1,
        );
        // Byte order: the same header read high byte first. A sensible read has counts that fit the file.
        let head = read_header_bytes(&mut file);
        let swapped = |at: usize| u64::from(le32(&head, at).swap_bytes());
        let be_fits = 36 + swapped(16) * 16 <= length && swapped(20) * 16 <= length;
        findings.count(
            &format!("{w}.archive.counts_read_high_byte_first_fit_the_file.{be_fits}"),
            1,
        );
        // Data lies inside the file; the two top bits of the size field.
        let (mut outside, mut bit30, mut bit31) = (0_u64, 0_u64, 0_u64);
        for folder in &dir.folders {
            for r in &folder.records {
                let size = u64::from(r.size_field & 0x3FFF_FFFF);
                if u64::from(r.offset) + size > dir.length {
                    outside += 1;
                }
                bit30 += u64::from(r.size_field & 0x4000_0000 != 0);
                bit31 += u64::from(r.size_field & 0x8000_0000 != 0);
            }
        }
        findings.count(&format!("{w}.files.data_outside_the_archive"), outside);
        findings.count(&format!("{w}.files.size_bit_0x40000000_set"), bit30);
        findings.count(&format!("{w}.files.size_bit_0x80000000_set"), bit31);
    });
    findings
}

fn read_header_bytes(file: &mut File) -> Vec<u8> {
    let mut raw = vec![0_u8; 36];
    let _ = file.seek(SeekFrom::Start(0));
    let _ = file.read_exact(&mut raw);
    raw
}

#[test]
fn game_data_observed_archive_headers_and_records_match_the_layout_of_version_104() {
    let name = "game_data_observed_archive_headers_and_records_match_the_layout_of_version_104";
    let Some(roots) = game_data::start(name) else {
        return;
    };
    let found = archives(&roots);
    let mut findings = Findings::new();
    for part in par_map(&found.files, layout_facts) {
        findings.merge(part);
    }
    if let Some(any) = found.files.first() {
        // The verdict covers the game's own folders. The mods root is counted and shown, not judged: it holds
        // whatever a player put there, and archives of any maker.
        for kind in ["game", "fo3"] {
            let read = findings.counted(&format!("{kind}.archive.read"));
            let wrong = [
                format!("{kind}.archive.folder_records_start_at_36.false"),
                format!("{kind}.folders.block_not_where_record_says"),
                format!("{kind}.archive.file_count_in_header_equals_records.false"),
                format!("{kind}.archive.folder_count_in_header_equals_records.false"),
                format!(
                    "{kind}.archive.folder_names_length_counts_terminators_and_not_length_bytes.false"
                ),
                format!("{kind}.archive.names_found_equal_the_file_count.false"),
                format!("{kind}.archive.file_names_length_at_least_names_with_terminators.false"),
                format!("{kind}.archive.file_names_block_ends_with_a_zero.false"),
                format!("{kind}.archive.names_block_ends_where_the_first_file_data_starts.false"),
                format!("{kind}.files.data_outside_the_archive"),
                format!("{kind}.archive.flag_bit_set.0x40"),
                format!("{kind}.archive.counts_read_high_byte_first_fit_the_file.true"),
            ];
            for key in wrong {
                let n = findings.counted(&key);
                if read > 0 && n != 0 {
                    findings.fail("observed.refuted.archive_layout", any, format!("{key} {n}"));
                }
            }
            let version_104 = findings.counted(&format!("{kind}.archive.version.104"));
            if version_104 != read {
                findings.fail("observed.refuted.archive_version_104", any, kind);
            }
        }
    }
    findings.finish(name, &roots, FLOOR_ARCHIVES);
}

// ---------------------------------------------------------------------------------------------------------------
// Questions 4 and 6: which flag makes files compressed, and whether they inflate to their stated size.
// ---------------------------------------------------------------------------------------------------------------

fn error_kind(error: &InflateError) -> &'static str {
    match error {
        InflateError::Truncated => "truncated",
        InflateError::Io(_) => "io",
        InflateError::BadZlibHeader => "bad_zlib_header",
        InflateError::PresetDictionary => "preset_dictionary",
        InflateError::Corrupt(_) => "corrupt",
        InflateError::ChecksumMismatch { .. } => "checksum_mismatch",
        InflateError::SizeMismatch { .. } => "size_mismatch",
        InflateError::OutputLimit => "output_limit",
        _ => "other",
    }
}

#[allow(clippy::too_many_lines)] // one flat list of the measurements of two questions
fn compression_facts(source: &Source) -> Findings {
    let mut findings = Findings::new();
    guarded(&mut findings, "observed_archives", source, |findings| {
        findings.checked(source.root);
        if source.is_empty() {
            return;
        }
        let w = source.root.label();
        let Some((mut file, length)) = open(source) else {
            findings.fail("observed_archives.io", source, "");
            return;
        };
        let Some(dir) = read_directory(&mut file, length) else {
            return;
        };
        let default_compressed = dir.header.flags & 0x4 != 0;
        let embed = dir.header.flags & 0x100 != 0;
        let mut table: BTreeMap<String, u64> = BTreeMap::new();
        let mut file_index = 0_usize;
        for folder in &dir.folders {
            for r in &folder.records {
                let own_name = dir.names.get(file_index).cloned().unwrap_or_default();
                file_index += 1;
                let size = u64::from(r.size_field & 0x3FFF_FFFF);
                let toggle = r.size_field & 0x4000_0000 != 0;
                if size > INFLATE_CAP || u64::from(r.offset) + size > length {
                    bump(&mut table, "skipped_too_large_or_outside");
                    continue;
                }
                if file.seek(SeekFrom::Start(u64::from(r.offset))).is_err() {
                    bump(&mut table, "skipped_seek");
                    continue;
                }
                let Some(data) = usize::try_from(size)
                    .ok()
                    .and_then(|n| read_exact(&mut file, n))
                else {
                    bump(&mut table, "skipped_read");
                    continue;
                };
                let mut body: &[u8] = &data;
                if embed {
                    // The data starts with the full path: a length byte and the characters, no terminator.
                    let n = usize::from(data.first().copied().unwrap_or(0));
                    let path = data.get(1..=n).unwrap_or(&[]);
                    let expect = if folder.name.is_empty() {
                        own_name.clone()
                    } else {
                        format!("{}\\{own_name}", folder.name)
                    };
                    let same = String::from_utf8_lossy(path)
                        .to_lowercase()
                        .replace('/', "\\")
                        == expect;
                    bump(
                        &mut table,
                        format!("embedded_path_equals_folder_and_name.{same}"),
                    );
                    body = data.get(1 + n..).unwrap_or(&[]);
                }
                // Does the body read as a four-byte inflated size and a zlib stream that inflates to exactly it?
                let mut inflates = false;
                let flag = u8::from(default_compressed);
                if body.len() >= 6 {
                    let stated = le32(body, 0) as usize;
                    match zlib_decompress_ex(&body[4..], Some(stated)) {
                        Ok((_, trailer)) => {
                            inflates = true;
                            bump(&mut table, "inflated_to_stated_length");
                            bump(
                                &mut table,
                                format!("zlib_first_two_bytes.{:02x}{:02x}", body[4], body[5]),
                            );
                            let kind = match trailer {
                                Trailer::Verified => "adler_present_and_correct",
                                Trailer::Missing => "adler_missing",
                                Trailer::Mismatch { .. } => "adler_present_and_wrong",
                                Trailer::Extra { .. } => "adler_correct_and_extra_bytes_follow",
                                _ => "other",
                            };
                            bump(&mut table, format!("trailer.{kind}"));
                        }
                        Err(error) => bump(
                            &mut table,
                            format!(
                                "not_a_stream_of_stated_length.{}.archive_flag_0x4_{flag}",
                                error_kind(&error)
                            ),
                        ),
                    }
                } else {
                    if flag == 1 && body.len() == 4 {
                        // A compressed file of no bytes: the four-byte inflated size alone.
                        bump(
                            &mut table,
                            format!(
                                "compressed_entry_of_4_bytes.inflated_size_is_zero.{}",
                                le32(body, 0) == 0
                            ),
                        );
                    }
                    bump(
                        &mut table,
                        format!(
                            "body_shorter_than_6_bytes.archive_flag_0x4_{flag}.stored_size_is_{}",
                            size.min(6)
                        ),
                    );
                }
                // The four readings of which files are stored compressed.
                let readings = [
                    ("archive_flag_xor_size_bit", default_compressed != toggle),
                    ("size_bit_alone", toggle),
                    ("archive_flag_alone", default_compressed),
                    ("inverse_of_flag_xor_size_bit", default_compressed == toggle),
                ];
                for (reading, predicted) in readings {
                    bump(
                        &mut table,
                        format!(
                            "reading.{reading}.{}",
                            if predicted == inflates {
                                "agrees"
                            } else {
                                "disagrees"
                            }
                        ),
                    );
                }
                bump(
                    &mut table,
                    format!(
                        "cross.archive_flag_0x4_{}.size_bit_0x40000000_{}.inflates_{}",
                        u8::from(default_compressed),
                        u8::from(toggle),
                        u8::from(inflates)
                    ),
                );
            }
        }
        for (key, n) in table {
            findings.count(&format!("{w}.files.{key}"), n);
        }
    });
    findings
}

#[test]
fn game_data_observed_archive_compression_follows_the_archive_flag_and_the_size_bit() {
    let name = "game_data_observed_archive_compression_follows_the_archive_flag_and_the_size_bit";
    let Some(roots) = game_data::start(name) else {
        return;
    };
    let found = archives(&roots);
    let mut findings = Findings::new();
    for part in par_map(&found.files, compression_facts) {
        findings.merge(part);
    }
    if let Some(any) = found.files.first() {
        for kind in ["game", "fo3"] {
            let key =
                |reading: &str, verdict: &str| format!("{kind}.files.reading.{reading}.{verdict}");
            let wrong = findings.counted(&key("archive_flag_xor_size_bit", "disagrees"));
            let right = findings.counted(&key("archive_flag_xor_size_bit", "agrees"));
            // At least 9999 files in 10000 are as the archive flag says; the exceptions are counted above.
            if right * 10_000 < (right + wrong) * 9_999 {
                findings.fail(
                    "observed.refuted.compression_reading",
                    any,
                    format!("{kind} {wrong}"),
                );
            }
            // Where the archive flag is clear no file inflates as a stream of its stated length.
            let clear_but_inflates = findings.counted(&format!(
                "{kind}.files.cross.archive_flag_0x4_0.size_bit_0x40000000_0.inflates_1"
            ));
            if clear_but_inflates != 0 {
                findings.fail("observed.refuted.uncompressed_archive_inflates", any, kind);
            }
            // The readings that ignore the archive flag, or reverse it, are beaten by the stated one.
            for other in ["size_bit_alone", "inverse_of_flag_xor_size_bit"] {
                if findings.counted(&key(other, "agrees")) >= right {
                    findings.fail(
                        "observed.refuted.compression_reading_is_best",
                        any,
                        format!("{kind} {other}"),
                    );
                }
            }
        }
    }
    findings.finish(name, &roots, FLOOR_ARCHIVES);
}

// ---------------------------------------------------------------------------------------------------------------
// Question 5: the name hash against the stored hashes, and the order of the records.
// ---------------------------------------------------------------------------------------------------------------

fn hash_facts(source: &Source) -> Findings {
    let mut findings = Findings::new();
    guarded(&mut findings, "observed_archives", source, |findings| {
        findings.checked(source.root);
        if source.is_empty() {
            return;
        }
        let w = source.root.label();
        let Some((mut file, length)) = open(source) else {
            findings.fail("observed_archives.io", source, "");
            return;
        };
        let Some(dir) = read_directory(&mut file, length) else {
            return;
        };
        let mut names = dir.names.iter();
        let mut folder_pairs_out_of_order = 0_u64;
        let mut folder_pairs_equal = 0_u64;
        for pair in dir.folder_records.windows(2) {
            folder_pairs_out_of_order += u64::from(pair[1].hash < pair[0].hash);
            folder_pairs_equal += u64::from(pair[1].hash == pair[0].hash);
        }
        let (mut folder_equal, mut folder_unequal) = (0_u64, 0_u64);
        let (mut file_equal, mut file_unequal) = (0_u64, 0_u64);
        let (mut file_pairs_out_of_order, mut file_pairs_equal) = (0_u64, 0_u64);
        for (record, folder) in dir.folder_records.iter().zip(&dir.folders) {
            // The folder is hashed as its whole path, lower case, backslashes, no separator at either end.
            let path = folder.name.trim_matches('\\');
            if name_hash(path, false) == record.hash {
                folder_equal += 1;
            } else {
                folder_unequal += 1;
            }
            for pair in folder.records.windows(2) {
                file_pairs_out_of_order += u64::from(pair[1].hash < pair[0].hash);
                file_pairs_equal += u64::from(pair[1].hash == pair[0].hash);
            }
            for r in &folder.records {
                let Some(name) = names.next() else {
                    continue;
                };
                if name_hash(name, true) == r.hash {
                    file_equal += 1;
                } else {
                    file_unequal += 1;
                }
            }
        }
        findings.count(
            &format!("{w}.folders.stored_hash_equals_computed"),
            folder_equal,
        );
        findings.count(
            &format!("{w}.folders.stored_hash_differs_from_computed"),
            folder_unequal,
        );
        findings.count(
            &format!("{w}.files.stored_hash_equals_computed"),
            file_equal,
        );
        findings.count(
            &format!("{w}.files.stored_hash_differs_from_computed"),
            file_unequal,
        );
        findings.count(
            &format!("{w}.folders.neighbours_out_of_order"),
            folder_pairs_out_of_order,
        );
        findings.count(
            &format!("{w}.folders.neighbours_with_equal_hash"),
            folder_pairs_equal,
        );
        findings.count(
            &format!("{w}.files.neighbours_out_of_order_within_a_folder"),
            file_pairs_out_of_order,
        );
        findings.count(
            &format!("{w}.files.neighbours_with_equal_hash_within_a_folder"),
            file_pairs_equal,
        );
    });
    findings
}

#[test]
fn game_data_observed_archive_name_hashes_equal_the_stored_hashes_and_records_are_sorted() {
    let name =
        "game_data_observed_archive_name_hashes_equal_the_stored_hashes_and_records_are_sorted";
    let Some(roots) = game_data::start(name) else {
        return;
    };
    let found = archives(&roots);
    let mut findings = Findings::new();
    for part in par_map(&found.files, hash_facts) {
        findings.merge(part);
    }
    if let Some(any) = found.files.first() {
        for kind in ["game", "fo3", "mods"] {
            for key in [
                format!("{kind}.folders.stored_hash_differs_from_computed"),
                format!("{kind}.files.stored_hash_differs_from_computed"),
                format!("{kind}.folders.neighbours_out_of_order"),
                format!("{kind}.files.neighbours_out_of_order_within_a_folder"),
            ] {
                let n = findings.counted(&key);
                if n != 0 {
                    findings.fail(
                        "observed.refuted.archive_hash_or_order",
                        any,
                        format!("{key} {n}"),
                    );
                }
            }
        }
    }
    findings.finish(name, &roots, FLOOR_ARCHIVES);
}
