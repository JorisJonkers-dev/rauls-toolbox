// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: loot-rs/loot-rs
//! Unit tests of `records`: the record ids of synthetic plugins. The tests of the overlap between plugins are
//! `loot-core/tests/records_overlap.rs`.

use super::*;
use std::io::Cursor;

fn read(
    bytes: Vec<u8>,
    own: &str,
    masters: &[&str],
    names: &mut NameIds,
    budget: &mut usize,
) -> Result<PluginRecords, RecordsError> {
    let length = bytes.len() as u64;
    let masters: Vec<String> = masters.iter().map(ToString::to_string).collect();
    read_records_from(Cursor::new(bytes), length, own, &masters, names, budget)
}

fn records(bytes: Vec<u8>, own: &str, masters: &[&str]) -> PluginRecords {
    read(
        bytes,
        own,
        masters,
        &mut NameIds::default(),
        &mut MAX_RECORDS_TOTAL.clone(),
    )
    .expect("reads")
}

#[test]
fn a_plugin_with_only_a_header_has_no_records() {
    let bytes = synthetic_records(0, &[], &[]);
    assert_eq!(records(bytes, "a.esp", &[]), PluginRecords::default());
}

#[test]
fn records_are_counted_in_every_group_and_those_of_a_master_are_overridden() {
    let bytes = synthetic_records(
        0,
        &["Base.esm", "Second.esm"],
        &[
            (
                *b"NPC_",
                &[(0x0000_0001, 0), (0x0100_0002, 7), (0x0200_0003, 0)],
            ),
            (*b"WEAP", &[(0x0000_0001, 4), (0, 0)]),
        ],
    );
    let result = records(bytes, "Mod.esp", &["Base.esm", "Second.esm"]);
    // Form id 0 is no record; index 2 is past the two masters, so the plugin's own.
    assert_eq!(result.keys.len(), 4);
    assert_eq!(result.overridden, 3);
    assert!(result.keys.windows(2).all(|pair| pair[0] <= pair[1]));
}

#[test]
fn names_are_compared_without_regard_to_case() {
    let mut names = NameIds::default();
    assert_eq!(names.id("Base.ESM"), names.id("base.esm"));
    assert_ne!(names.id("a.esp"), names.id("b.esp"));
}

#[test]
fn a_file_that_is_not_a_plugin_or_is_cut_off_is_an_error() {
    let mut names = NameIds::default();
    let mut budget = 100;
    let mut run = |bytes: Vec<u8>| read(bytes, "a.esp", &[], &mut names, &mut budget);
    assert!(matches!(run(Vec::new()), Err(RecordsError::Header(_))));
    assert!(matches!(
        run(b"NOPE".repeat(6)),
        Err(RecordsError::Header(_))
    ));
    assert!(matches!(
        run(b"NOPE".to_vec()),
        Err(RecordsError::Truncated)
    ));
    let good = synthetic_records(0, &[], &[(*b"NPC_", &[(0x0000_0800, 16)])]);
    // Cut in the middle of the header record, of a record header and of a record's data.
    for cut in [30, good.len() - 20, good.len() - 5] {
        assert!(
            matches!(run(good[..cut].to_vec()), Err(RecordsError::Truncated)),
            "cut at {cut}"
        );
    }
    // A record that announces far more data than the file holds is refused without reading it.
    let mut huge = good.clone();
    let record = huge.len() - 24 - 16;
    huge[record + 4..record + 8].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(matches!(run(huge), Err(RecordsError::Truncated)));
}

#[test]
fn a_file_that_is_no_plugin_is_refused_without_its_bytes() {
    let mut names = NameIds::default();
    let mut budget = 100;
    let mut text = |bytes: Vec<u8>| {
        read(bytes, "a.esp", &[], &mut names, &mut budget)
            .unwrap_err()
            .to_string()
    };
    assert_eq!(
        text(b"SECRET MADE-UP WORDS HERE".to_vec()),
        "not a plugin that can be read: the file does not start with a plugin header record"
    );
    // A header over the limit is not called cut off here either.
    let mut large = synthetic_records(0, &[], &[]);
    large[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
    let error = text(large);
    assert!(error.contains("larger than 4194304 bytes"), "{error}");
}

#[test]
fn the_limits_on_records_are_errors() {
    let bytes = synthetic_records(0, &[], &[(*b"NPC_", &[(0x800, 0), (0x801, 0), (0x802, 0)])]);
    let mut names = NameIds::default();
    let mut budget = 2;
    assert!(matches!(
        read(bytes.clone(), "a.esp", &[], &mut names, &mut budget),
        Err(RecordsError::TooMany)
    ));
    let mut budget = 3;
    assert!(read(bytes, "a.esp", &[], &mut names, &mut budget).is_ok());
    assert_eq!(budget, 0);
}

#[test]
fn errors_read_as_sentences() {
    for error in [
        RecordsError::Io(io::Error::other("denied")),
        RecordsError::Header("x".into()),
        RecordsError::Truncated,
        RecordsError::TooMany,
    ] {
        assert_ne!(error.to_string(), "");
    }
}
