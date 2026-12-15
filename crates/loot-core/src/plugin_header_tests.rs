// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: loot-rs/loot-rs
//! Unit tests of the header as loot reads it: the decoded form and the sentences for a header that is refused. The
//! walk itself is tested in `nvdata-esm`.

use super::*;
use nvdata_esm::synthetic::{synthetic_plugin, synthetic_plugin_bytes};
use nvdata_esm::{FLAG_ESL, MAX_HEADER_DATA};

#[test]
fn reads_masters_flags_and_text_as_windows_1252() {
    let bytes = synthetic_plugin(FLAG_ESM, &["FalloutNV.esm", "Fallout3.esm"], Some("hello"));
    let header = parse_header(&bytes).expect("parses");
    assert!(header.is_master());
    assert!(!header.is_light());
    assert_eq!(header.masters, ["FalloutNV.esm", "Fallout3.esm"]);
    assert_eq!(header.author.as_deref(), Some("tester"));
    assert_eq!(header.description.as_deref(), Some("hello"));
    assert_eq!(header.form_version, 15);
    assert!((header.version.expect("version") - 1.34).abs() < 1e-6);
    assert_eq!(header.record_count, Some(0));
    let latin = synthetic_plugin_bytes(0, &[], Some(&[b'c', b'a', b'f', 0xE9]));
    assert_eq!(
        parse_header(&latin).expect("parses").description.as_deref(),
        Some("caf\u{e9}")
    );
}

#[test]
fn the_light_flag_is_read() {
    let header = parse_header(&synthetic_plugin(FLAG_ESM | FLAG_ESL, &[], None)).expect("ok");
    assert!(header.is_light());
}

#[test]
fn rejects_bad_input() {
    assert_eq!(parse_header(&[0; 10]), Err(PluginError::TooShort));
    let mut bytes = synthetic_plugin(0, &[], None);
    bytes[0..4].copy_from_slice(b"GRUP");
    assert_eq!(parse_header(&bytes), Err(PluginError::BadMagic(*b"GRUP")));
    let bytes = synthetic_plugin(0, &["A.esm"], None);
    assert_eq!(
        parse_header(&bytes[..bytes.len() - 3]),
        Err(PluginError::Truncated)
    );
}

fn header_bytes(size: u32) -> Vec<u8> {
    let mut bytes = Vec::from(*b"TES4");
    bytes.extend_from_slice(&size.to_le_bytes());
    bytes.extend_from_slice(&[0; 16]);
    bytes
}

#[test]
fn header_data_size_reads_the_announced_size() {
    assert_eq!(header_data_size(&header_bytes(0)), Ok(0));
    assert_eq!(header_data_size(&header_bytes(1234)), Ok(1234));
    assert_eq!(header_data_size(&header_bytes(1234)[..24]), Ok(1234));
}

#[test]
fn header_data_size_refuses_short_foreign_and_huge_headers() {
    assert_eq!(header_data_size(&[]), Err(PluginError::TooShort));
    assert_eq!(
        header_data_size(&header_bytes(1)[..23]),
        Err(PluginError::TooShort)
    );
    let mut foreign = header_bytes(1);
    foreign[..4].copy_from_slice(b"TES3");
    assert_eq!(
        header_data_size(&foreign),
        Err(PluginError::BadMagic(*b"TES3"))
    );
    let limit = u32::try_from(MAX_HEADER_DATA).expect("fits");
    assert_eq!(header_data_size(&header_bytes(limit)), Ok(MAX_HEADER_DATA));
    assert_eq!(
        header_data_size(&header_bytes(limit + 1)),
        Err(PluginError::Truncated)
    );
    assert_eq!(
        header_data_size(&header_bytes(u32::MAX)),
        Err(PluginError::Truncated)
    );
}

#[test]
fn errors_read_as_sentences() {
    assert_eq!(
        PluginError::TooShort.to_string(),
        "file is shorter than a record header"
    );
    assert_eq!(
        PluginError::BadMagic(*b"GRUP").to_string(),
        "first record is \"GRUP\", expected \"TES4\""
    );
    assert!(PluginError::Truncated.to_string().contains("truncated"));
}

#[test]
fn a_header_with_no_hedr_and_a_cut_field_are_read_not_refused() {
    // The load-order sorter has always read both: the faults the data crate refuses under its strict rules.
    let mut bytes = synthetic_plugin(0, &["A.esm", "B.esm"], None);
    let at = bytes.windows(4).position(|w| w == b"HEDR").expect("HEDR");
    bytes[at..at + 4].copy_from_slice(b"HEDX");
    let header = parse_header(&bytes).expect("read without HEDR");
    assert_eq!((header.version, header.record_count), (None, None));
    let size = u32::from_le_bytes(bytes[4..8].try_into().expect("four"));
    bytes[4..8].copy_from_slice(&(size - 2).to_le_bytes());
    assert_eq!(
        parse_header(&bytes).expect("cut").masters,
        ["A.esm", "B.esm"]
    );
}

#[test]
fn a_reader_says_what_is_wrong_in_the_same_words() {
    let wrapped = |bytes: &[u8]| {
        let error = read_header_from(bytes, bytes.len() as u64).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        error
            .get_ref()
            .and_then(|inner| inner.downcast_ref::<PluginError>())
            .cloned()
    };
    assert_eq!(wrapped(b"TES4"), Some(PluginError::TooShort));
    assert_eq!(wrapped(&[0; 10]), Some(PluginError::TooShort));
    assert_eq!(wrapped(&[b'G'; 30]), Some(PluginError::BadMagic(*b"GGGG")));
    let bytes = synthetic_plugin(0, &["A.esm"], None);
    assert_eq!(
        wrapped(&bytes[..bytes.len() - 3]),
        Some(PluginError::Truncated)
    );
    assert!(read_header_from(&bytes[..], bytes.len() as u64).is_ok());
}
