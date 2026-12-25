// Ported-From: loot-rs/loot-rs
// SPDX-License-Identifier: MIT
//
//! Unit tests of the header walk: what the load-order sorter reads ([`Rules::TOLERANT`]), the limits, and the two
//! structural faults under each of the rules.

use super::*;
use crate::synthetic::{synthetic_plugin, synthetic_plugin_bytes};
use crate::{Encoding, HeaderError, PluginHeader};

fn parse_header(bytes: &[u8]) -> Result<PluginHeader, HeaderError> {
    parse(bytes, Rules::TOLERANT)
}

fn names(header: &PluginHeader) -> Vec<String> {
    header.master_names(Encoding::Windows1252)
}

#[test]
fn reads_masters_flags_and_text() {
    let bytes = synthetic_plugin(FLAG_ESM, &["FalloutNV.esm", "Fallout3.esm"], Some("hello"));
    let header = parse_header(&bytes).expect("parses");
    assert!(header.is_master());
    assert!(!header.is_light());
    assert_eq!(names(&header), ["FalloutNV.esm", "Fallout3.esm"]);
    assert_eq!(
        header.author_text(Encoding::Windows1252).as_deref(),
        Some("tester")
    );
    assert_eq!(
        header.description_text(Encoding::Windows1252).as_deref(),
        Some("hello")
    );
    assert_eq!(header.form_version, 15);
    assert!((header.version.expect("version") - 1.34).abs() < 1e-6);
    assert_eq!(header.record_count, Some(0));
}

#[test]
fn esp_without_masters() {
    let header = parse_header(&synthetic_plugin(0, &[], None)).expect("parses");
    assert!(!header.is_master());
    assert_eq!(names(&header), Vec::<String>::new());
}

#[test]
fn light_flag_is_read() {
    let header = parse_header(&synthetic_plugin(FLAG_ESM | FLAG_ESL, &[], None)).expect("ok");
    assert!(header.is_light());
}

#[test]
fn rejects_bad_input() {
    assert_eq!(parse_header(&[0; 10]), Err(HeaderError::NotAPlugin));
    let mut bytes = synthetic_plugin(0, &[], None);
    bytes[0..4].copy_from_slice(b"GRUP");
    assert_eq!(parse_header(&bytes), Err(HeaderError::NotAPlugin));
    let bytes = synthetic_plugin(0, &["A.esm"], None);
    assert_eq!(
        parse_header(&bytes[..bytes.len() - 3]),
        Err(HeaderError::Truncated)
    );
}

#[test]
fn xxxx_extends_the_next_subrecord() {
    // A description of 70000 bytes announced through XXXX must not hide later masters.
    let long = vec![b'a'; 70_000];
    let mut data = Vec::new();
    data.extend_from_slice(b"XXXX");
    data.extend_from_slice(&4u16.to_le_bytes());
    data.extend_from_slice(&70_001u32.to_le_bytes());
    data.extend_from_slice(b"SNAM");
    data.extend_from_slice(&0u16.to_le_bytes());
    data.extend_from_slice(&long);
    data.push(0);
    data.extend_from_slice(b"MAST");
    data.extend_from_slice(&6u16.to_le_bytes());
    data.extend_from_slice(b"A.esm\0");
    let mut bytes = Vec::new();
    bytes.extend_from_slice(b"TES4");
    bytes.extend_from_slice(&u32::try_from(data.len()).expect("fits").to_le_bytes());
    bytes.extend_from_slice(&[0; 16]);
    bytes.extend_from_slice(&data);
    let header = parse_header(&bytes).expect("parses");
    assert_eq!(
        header.description.as_ref().expect("description").len(),
        70_000
    );
    assert_eq!(names(&header), ["A.esm"]);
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
    // Fewer than 24 bytes are a plugin that is cut short when they start like one, and not a plugin otherwise.
    assert_eq!(header_data_size(&[]), Err(HeaderError::NotAPlugin));
    assert_eq!(
        header_data_size(&header_bytes(1)[..23]),
        Err(HeaderError::Truncated)
    );
    let mut foreign = header_bytes(1);
    foreign[..4].copy_from_slice(b"TES3");
    assert_eq!(header_data_size(&foreign), Err(HeaderError::NotAPlugin));
    let limit = u32::try_from(MAX_HEADER_DATA).expect("fits");
    assert_eq!(header_data_size(&header_bytes(limit)), Ok(MAX_HEADER_DATA));
    for size in [limit + 1, u32::MAX] {
        assert_eq!(
            header_data_size(&header_bytes(size)),
            Err(HeaderError::TooLarge)
        );
    }
}

#[test]
fn a_header_over_the_limit_is_not_called_cut_off() {
    let limit = u32::try_from(MAX_HEADER_DATA).expect("fits");
    // Every way to read a header, for a file that ends after its first 24 bytes: at the limit it is cut off.
    let errors = |bytes: &[u8]| {
        let read = read_header_from(bytes, 1 << 40, Rules::TOLERANT).unwrap_err();
        [
            parse(bytes, Rules::STRICT).unwrap_err(),
            *read
                .get_ref()
                .and_then(|e| e.downcast_ref::<HeaderError>())
                .expect("a header error"),
        ]
    };
    assert_eq!(errors(&header_bytes(limit)), [HeaderError::Truncated; 2]);
    assert_eq!(errors(&header_bytes(limit + 1)), [HeaderError::TooLarge; 2]);
    assert_eq!(
        HeaderError::TooLarge.to_string(),
        "the header record says that it is larger than 4194304 bytes, the most that is read"
    );
}

#[test]
fn strings_stop_at_the_first_zero_and_keep_their_bytes() {
    assert_eq!(until_zero(b"abc\0def"), b"abc");
    assert_eq!(until_zero(b"no terminator"), b"no terminator");
    assert_eq!(until_zero(b""), b"");
    assert_eq!(
        until_zero(&[b'c', b'a', b'f', 0xE9]),
        [b'c', b'a', b'f', 0xE9]
    );
}

#[test]
fn texts_are_windows_1252_when_asked_for() {
    let bytes = synthetic_plugin_bytes(0, &[], Some(&[b'c', b'a', b'f', 0xE9, 0x80, 0x93]));
    let header = parse_header(&bytes).expect("parses");
    assert_eq!(
        header.description_text(Encoding::Windows1252).as_deref(),
        Some("caf\u{e9}\u{20ac}\u{201c}")
    );
}

fn with_subrecords(subrecords: &[u8]) -> Vec<u8> {
    let mut bytes = header_bytes(u32::try_from(subrecords.len()).expect("fits"));
    bytes.extend_from_slice(subrecords);
    bytes
}

fn subrecord(kind: [u8; 4], declared: u16, payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::from(kind);
    out.extend_from_slice(&declared.to_le_bytes());
    out.extend_from_slice(payload);
    out
}

#[test]
fn a_subrecord_running_past_the_data_ends_the_walk_and_keeps_what_was_read() {
    let mut data = subrecord(*b"MAST", 6, b"A.esm\0");
    data.extend(subrecord(*b"MAST", 200, b"B.esm\0"));
    let header = parse_header(&with_subrecords(&data)).expect("parses");
    assert_eq!(names(&header), ["A.esm"]);
}

#[test]
fn trailing_bytes_that_are_not_a_subrecord_are_ignored() {
    let mut data = subrecord(*b"MAST", 6, b"A.esm\0");
    data.extend_from_slice(&[1, 2, 3]);
    let header = parse_header(&with_subrecords(&data)).expect("parses");
    assert_eq!(names(&header), ["A.esm"]);
}

#[test]
fn an_xxxx_that_announces_more_than_remains_stops_the_walk() {
    let mut data = subrecord(*b"XXXX", 4, &u32::MAX.to_le_bytes());
    data.extend(subrecord(*b"MAST", 0, b""));
    let header = parse_header(&with_subrecords(&data)).expect("parses");
    assert_eq!(names(&header), Vec::<String>::new());
}

#[test]
fn hedr_and_unknown_subrecords() {
    let mut hedr = Vec::new();
    hedr.extend_from_slice(&1.5f32.to_le_bytes());
    hedr.extend_from_slice(&7u32.to_le_bytes());
    let mut data = subrecord(*b"HEDR", 8, &hedr);
    data.extend(subrecord(*b"ZZZZ", 3, b"abc"));
    data.extend(subrecord(*b"HEDR", 2, &[1, 2]));
    let header = parse_header(&with_subrecords(&data)).expect("parses");
    assert_eq!(header.version, None, "a later short HEDR replaces it");
    assert_eq!(header.record_count, None);
    let header = parse_header(&with_subrecords(&subrecord(*b"HEDR", 8, &hedr))).expect("parses");
    assert_eq!(header.version, Some(1.5));
    assert_eq!(header.record_count, Some(7));
}

#[test]
fn flags_and_form_version_come_from_the_record_header() {
    let mut bytes = with_subrecords(&[]);
    bytes[8..12].copy_from_slice(&(FLAG_ESM | FLAG_LOCALIZED).to_le_bytes());
    bytes[20..22].copy_from_slice(&15u16.to_le_bytes());
    let header = parse_header(&bytes).expect("parses");
    assert_eq!(header.flags, FLAG_ESM | FLAG_LOCALIZED);
    assert_eq!(header.form_version, 15);
    assert!(header.is_master());
    assert!(!header.is_light());
}

#[test]
fn synthetic_plugins_with_a_description_round_trip() {
    let bytes = synthetic_plugin(0, &["A.esm", "B.esm"], Some("Version: 1.2"));
    let header = parse_header(&bytes).expect("parses");
    assert_eq!(
        header.description_text(Encoding::Windows1252).as_deref(),
        Some("Version: 1.2")
    );
    assert_eq!(names(&header), ["A.esm", "B.esm"]);
}

fn without_hedr() -> Vec<u8> {
    let data = subrecord(*b"MAST", 6, b"A.esm\0");
    with_subrecords(&data)
}

#[test]
fn a_header_without_hedr_is_an_error_only_when_the_rules_require_it() {
    let bytes = without_hedr();
    assert_eq!(
        parse(&bytes, Rules::STRICT),
        Err(HeaderError::MissingHeaderField)
    );
    for rules in [Rules::TOLERANT, Rules::LODWRIGHT] {
        let header = parse(&bytes, rules).expect("read without HEDR");
        assert_eq!((header.version, header.record_count), (None, None));
        assert_eq!(names(&header), ["A.esm"]);
    }
}

#[test]
fn a_hedr_shorter_than_eight_bytes_is_missing_under_strict_rules() {
    let mut data = subrecord(*b"HEDR", 4, &1.0f32.to_le_bytes());
    data.extend(subrecord(*b"MAST", 6, b"A.esm\0"));
    let bytes = with_subrecords(&data);
    assert_eq!(
        parse(&bytes, Rules::STRICT),
        Err(HeaderError::MissingHeaderField)
    );
    let header = parse(&bytes, Rules::TOLERANT).expect("read");
    assert_eq!((header.version, header.record_count), (Some(1.0), None));
}

#[test]
fn a_header_size_that_ends_inside_a_field_is_an_error_only_when_the_rules_refuse_it() {
    let mut hedr = Vec::new();
    hedr.extend_from_slice(&1.5f32.to_le_bytes());
    hedr.extend_from_slice(&7u32.to_le_bytes());
    hedr.extend_from_slice(&0u32.to_le_bytes());
    let mut data = subrecord(*b"HEDR", 12, &hedr);
    data.extend(subrecord(*b"MAST", 6, b"A.esm\0"));
    data.extend(subrecord(*b"MAST", 6, b"B.esm\0"));
    // The size says two bytes less than the fields take, so the last field is cut off.
    let mut bytes = with_subrecords(&data);
    let size = u32::from_le_bytes(bytes[4..8].try_into().unwrap());
    bytes[4..8].copy_from_slice(&(size - 2).to_le_bytes());
    for rules in [Rules::STRICT, Rules::LODWRIGHT] {
        assert_eq!(parse(&bytes, rules), Err(HeaderError::Truncated));
    }
    let header = parse(&bytes, Rules::TOLERANT).expect("what was read is kept");
    assert_eq!(names(&header), ["A.esm"]);
}

#[test]
fn bytes_after_the_last_field_that_are_too_few_for_another_are_a_cut_field_under_the_same_rules() {
    let mut data = subrecord(*b"HEDR", 8, &[0; 8]);
    data.extend_from_slice(&[1, 2, 3]);
    let bytes = with_subrecords(&data);
    assert_eq!(parse(&bytes, Rules::STRICT), Err(HeaderError::Truncated));
    assert!(parse(&bytes, Rules::TOLERANT).is_ok());
}

#[test]
fn an_xxxx_size_is_honoured_under_strict_rules_too() {
    let long = vec![b'a'; 70_000];
    let mut data = subrecord(*b"HEDR", 8, &[0; 8]);
    data.extend(subrecord(*b"XXXX", 4, &70_001u32.to_le_bytes()));
    data.extend(subrecord(*b"SNAM", 0, &long));
    data.push(0);
    data.extend(subrecord(*b"MAST", 6, b"A.esm\0"));
    let header = parse(&with_subrecords(&data), Rules::STRICT).expect("parses");
    assert_eq!(
        header.description.as_ref().expect("description").len(),
        70_000
    );
    assert_eq!(names(&header), ["A.esm"]);
}

#[test]
fn a_reader_is_read_only_as_far_as_the_header_goes() {
    let bytes = synthetic_plugin(FLAG_ESM, &["A.esm"], Some("text"));
    let mut padded = bytes.clone();
    padded.extend_from_slice(&[0xAB; 4096]);
    let length = padded.len() as u64;
    let mut reader = std::io::Cursor::new(padded);
    let header = read_header_from(&mut reader, length, Rules::TOLERANT).expect("reads");
    assert_eq!(names(&header), ["A.esm"]);
    assert_eq!(reader.position(), bytes.len() as u64);
}

#[test]
fn a_reader_with_a_size_beyond_its_length_is_refused_before_it_is_read() {
    let bytes = synthetic_plugin(0, &["A.esm"], None);
    let error = read_header_from(&bytes[..], 30, Rules::TOLERANT).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    let inner = error
        .get_ref()
        .and_then(|e| e.downcast_ref::<HeaderError>());
    assert_eq!(inner, Some(&HeaderError::Truncated));
}
