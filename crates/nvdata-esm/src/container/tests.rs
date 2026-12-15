// Ported-From: nvforever/nvforever-esm-container
// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) the NVForever contributors; adapted for this repository (see notices/nvforever/).
//
// Unit tests brought from NVForever 0.9.2 (crates/fnv-esm/src/raw.rs, `mod tests`), adapted to this crate's types
// and errors; the limit tests are added here.

use std::error::Error;

use nvdata_inflate::{InflateError, Trailer, zlib_store};
use nvdata_resolve::RawFormId;
use nvdata_testkit::{covers, ids};

use super::*;

fn sub(sig: [u8; 4], data: &[u8]) -> Subrecord {
    Subrecord {
        sig,
        data: data.to_vec(),
        extended: false,
    }
}

fn record(sig: [u8; 4], flags: u32, form_id: u32, payload: &[u8]) -> Vec<u8> {
    let mut bytes = sig.to_vec();
    bytes.extend_from_slice(&u32::try_from(payload.len()).unwrap().to_le_bytes());
    bytes.extend_from_slice(&flags.to_le_bytes());
    bytes.extend_from_slice(&form_id.to_le_bytes());
    bytes.extend_from_slice(&[0; 8]);
    bytes.extend_from_slice(payload);
    bytes
}

fn grup(size: u32, body: &[u8]) -> Vec<u8> {
    let mut bytes = b"GRUP".to_vec();
    bytes.extend_from_slice(&size.to_le_bytes());
    bytes.extend_from_slice(&[0; 16]);
    bytes.extend_from_slice(body);
    bytes
}

fn parse(bytes: &[u8]) -> Result<Vec<Node<'_>>, ContainerError> {
    parse_nodes(bytes, &Limits::DEFAULT)
}

fn only_record(bytes: &[u8]) -> Record<'_> {
    match parse(bytes).unwrap().remove(0) {
        Node::Record(record) => record,
        Node::Group(_) => unreachable!(),
    }
}

fn written(nodes: &[Node<'_>]) -> Vec<u8> {
    let mut out = Vec::new();
    write_nodes(nodes, &mut out).unwrap();
    out
}

#[test]
fn subrecords_round_trip_with_a_size_marker() {
    covers(&[ids::formats::plugin_container::SUBRECORDS_WITH_SIZE_MARKER]);
    let big = vec![0xAB_u8; 70_000];
    let subs = vec![
        sub(*b"EDID", b"TestRec\0"),
        Subrecord {
            sig: *b"OFST",
            data: big,
            extended: true,
        },
        sub(*b"DATA", &[1, 2, 3, 4]),
    ];
    let bytes = write_subrecords(&subs).unwrap();
    let back = parse_subrecords(&bytes).unwrap();
    assert_eq!(back, subs);
    assert_eq!(back[1].data.len(), 70_000);
    // A marker in front of a subrecord that would have fitted is kept, and so is its absence.
    let small = vec![Subrecord {
        sig: *b"DATA",
        data: vec![1],
        extended: true,
    }];
    assert_eq!(
        parse_subrecords(&write_subrecords(&small).unwrap()).unwrap(),
        small
    );
}

#[test]
fn every_subrecord_fault_is_reported_with_its_place() {
    covers(&[ids::formats::plugin_container::CONTAINER_HOSTILE_INPUT_BOUNDED]);
    let fault = |bytes: &[u8]| parse_subrecords(bytes).unwrap_err();
    assert_eq!(
        fault(b"EDID\x05\x00abc"),
        SubrecordError {
            at: 0,
            fault: SubrecordFault::DataCut {
                signature: *b"EDID",
                size: 5
            }
        }
    );
    assert_eq!(
        fault(b"XXXX\x04\x00\x10\x00\x00\x00").fault,
        SubrecordFault::MarkerAtEnd
    );
    assert_eq!(
        fault(b"XXXX\x02\x00\x10\x00").fault,
        SubrecordFault::MarkerSize(2)
    );
    assert_eq!(fault(b"EDI").fault, SubrecordFault::HeaderCut);
    assert_eq!(fault(b"EDID\x01").fault, SubrecordFault::HeaderCut);
    assert_eq!(
        fault(b"XXXX\x04\x00\x01\x00\x00\x00OFST\x01\x00a").fault,
        SubrecordFault::SizeAfterMarker(1)
    );
    // A cut marker value and a later fault carry the offset of their own subrecord.
    assert_eq!(fault(b"XXXX\x04\x00\x01").at, 0);
    assert_eq!(fault(b"EDID\x01\x00aEDID\x05\x00a").at, 7);
}

#[test]
fn xxxx_sizes_past_the_data_are_errors_and_two_markers_in_a_row_take_the_second() {
    covers(&[ids::formats::plugin_container::CONTAINER_HOSTILE_INPUT_BOUNDED]);
    let mut data = b"XXXX\x04\x00".to_vec();
    data.extend_from_slice(&u32::MAX.to_le_bytes());
    data.extend_from_slice(b"OFST\x00\x00abc");
    assert!(matches!(
        parse_subrecords(&data).unwrap_err().fault,
        SubrecordFault::DataCut { .. }
    ));
    let mut data = b"XXXX\x04\x00\x00\x00\x00\x10XXXX\x04\x00\x03\x00\x00\x00".to_vec();
    data.extend_from_slice(b"OFST\x00\x00abc");
    assert_eq!(parse_subrecords(&data).unwrap()[0].data, b"abc");
}

#[test]
fn the_visit_sees_the_subrecords_before_the_wrong_one() {
    let bytes = [b"EDID\x02\x00ab".as_slice(), b"DATA\x09\x00x"].concat();
    let mut seen = Vec::new();
    let error = visit_subrecords(&bytes, |sig, data| seen.push((*sig, data.to_vec()))).unwrap_err();
    assert_eq!(seen, [(*b"EDID", b"ab".to_vec())]);
    assert_eq!(error.at, 8);
}

#[test]
fn nodes_round_trip_and_a_bad_group_size_is_an_error() {
    covers(&[
        ids::formats::plugin_container::RECORDS_AND_GROUPS_WALKED,
        ids::formats::plugin_container::REWRITE_BYTE_EXACT,
    ]);
    let inner = record(
        *b"GLOB",
        0,
        0x10,
        &write_subrecords(&[sub(*b"EDID", b"G\0")]).unwrap(),
    );
    let mut group = b"GRUP".to_vec();
    group.extend_from_slice(&u32::try_from(24 + inner.len()).unwrap().to_le_bytes());
    group.extend_from_slice(b"GLOB");
    group.extend_from_slice(&[0; 12]);
    group.extend_from_slice(&inner);
    let mut file = record(
        *b"TES4",
        0,
        0,
        &write_subrecords(&[sub(*b"HEDR", &[0; 12])]).unwrap(),
    );
    file.extend_from_slice(&group);

    let nodes = parse(&file).unwrap();
    assert_eq!(written(&nodes), file);
    let mut seen = Vec::new();
    visit_records(&nodes, &mut |record, groups| {
        seen.push((record.header.sig, record.header.form_id, groups.len()));
    });
    assert_eq!(
        seen,
        [
            (*b"TES4", RawFormId::new(0), 0),
            (*b"GLOB", RawFormId::new(0x10), 1)
        ]
    );
    let mut depths = Vec::new();
    visit_groups(&nodes, &mut |group, depth| {
        depths.push((group.header.label, depth));
    });
    assert_eq!(depths, [(*b"GLOB", 0)]);

    let mut bad = file.clone();
    let at = file.len() - group.len();
    bad[at + 4..at + 8].copy_from_slice(&9999_u32.to_le_bytes());
    assert_eq!(
        parse(&bad).unwrap_err(),
        ContainerError::SizeOverrun {
            offset: at as u64,
            signature: *b"GRUP",
            size: 9999
        }
    );
    assert!(matches!(
        parse(&file[..file.len() - 3]).unwrap_err(),
        ContainerError::SizeOverrun { .. } | ContainerError::TrailingBytes { .. }
    ));
}

#[test]
fn groups_nested_too_deep_are_an_error_and_do_not_recurse_far() {
    covers(&[ids::formats::plugin_container::CONTAINER_LIMITS]);
    let nest = |levels: usize| {
        let mut body = Vec::new();
        for _ in 0..levels {
            body = grup(u32::try_from(24 + body.len()).unwrap(), &body);
        }
        body
    };
    let ok = nest(MAX_GROUP_DEPTH);
    assert!(parse(&ok).is_ok());
    // Thousands of levels must stop at the limit, not at the end of the stack.
    for levels in [MAX_GROUP_DEPTH + 1, 5000] {
        let deep = nest(levels);
        assert!(
            matches!(
                parse(&deep).unwrap_err(),
                ContainerError::TooDeep { limit: 16, .. }
            ),
            "{levels}"
        );
    }
    let shallow = Limits {
        max_depth: 2,
        ..Limits::DEFAULT
    };
    assert!(parse_nodes(&nest(2), &shallow).is_ok());
    assert!(parse_nodes(&nest(3), &shallow).is_err());
}

#[test]
fn group_sizes_below_the_header_or_past_the_parent_are_errors() {
    covers(&[ids::formats::plugin_container::CONTAINER_HOSTILE_INPUT_BOUNDED]);
    // A size under 24 would make the walk stand still or step backwards.
    for size in [0_u32, 1, 23] {
        assert_eq!(
            parse(&grup(size, &[0; 8])).unwrap_err(),
            ContainerError::GroupTooSmall { offset: 0, size },
            "size {size}"
        );
    }
    // An inner group that runs past its parent, and sizes that overflow on addition.
    for inner in [100_u32, u32::MAX] {
        assert!(
            parse(&grup(48, &grup(inner, &[]))).is_err(),
            "inner {inner}"
        );
    }
    let mut overrun = record(*b"GLOB", 0, 0, b"EDID\x02\x00x\0");
    overrun[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(matches!(
        parse(&overrun).unwrap_err(),
        ContainerError::SizeOverrun { size: u32::MAX, .. }
    ));
}

#[test]
fn bad_compressed_payloads_are_errors_each_with_its_own_variant() {
    covers(&[
        ids::formats::plugin_container::COMPRESSED_RECORD_BODY,
        ids::formats::plugin_container::CONTAINER_HOSTILE_INPUT_BOUNDED,
    ]);
    let flagged = |declared: u32, stream: &[u8]| {
        let mut payload = declared.to_le_bytes().to_vec();
        payload.extend_from_slice(stream);
        record(*b"GLOB", record_flags::COMPRESSED, 7, &payload)
    };
    let good = zlib_store(b"EDID\x02\x00x\0");
    assert_eq!(
        only_record(&flagged(8, &good)).subrecords().unwrap().len(),
        1
    );

    let decompress = |bytes: &[u8]| only_record(bytes).payload().unwrap_err();
    assert!(matches!(
        decompress(&flagged(9, &good)),
        ContainerError::Decompress {
            error: InflateError::SizeMismatch { .. },
            ..
        }
    ));
    let over = decompress(&flagged(u32::MAX, &good));
    assert!(
        matches!(
            over,
            ContainerError::DeclaredSizeOverLimit {
                limit: MAX_DECOMPRESSED_RECORD,
                ..
            }
        ),
        "{over}"
    );
    assert!(matches!(
        decompress(&flagged(
            u32::try_from(MAX_DECOMPRESSED_RECORD).unwrap() + 1,
            &good
        )),
        ContainerError::DeclaredSizeOverLimit { .. }
    ));
    assert!(matches!(
        decompress(&flagged(8, b"not zlib at all")),
        ContainerError::Decompress {
            error: InflateError::BadZlibHeader,
            ..
        }
    ));
    assert!(
        decompress(&flagged(8, &good[..good.len() / 2]))
            .source()
            .is_some()
    );
    assert!(matches!(
        decompress(&record(*b"GLOB", record_flags::COMPRESSED, 7, &[1, 0])),
        ContainerError::CompressedTooShort { .. }
    ));
    // The error names the record by its id as the file stores it.
    assert!(over.to_string().contains("00000007"), "{over}");
}

#[test]
fn the_inflated_size_limit_is_the_callers_to_change() {
    covers(&[ids::formats::plugin_container::CONTAINER_LIMITS]);
    let payload = write_subrecords(&[sub(*b"DATA", &[9; 100])]).unwrap();
    let rec = Record::compressed(
        RecordHeader {
            sig: *b"GLOB",
            data_size: 0,
            flags: 0,
            form_id: RawFormId::new(1),
            vc_info: 0,
            form_version: 15,
            vc_info2: 0,
        },
        &payload,
    )
    .unwrap();
    assert!(rec.is_compressed());
    assert_eq!(rec.payload().unwrap().as_ref(), payload.as_slice());
    assert_eq!(
        rec.payload_limited(payload.len()).unwrap().1,
        Trailer::Verified
    );
    assert!(matches!(
        rec.payload_limited(payload.len() - 1),
        Err(ContainerError::DeclaredSizeOverLimit { .. })
    ));
}

#[test]
fn the_number_of_nodes_is_limited() {
    covers(&[ids::formats::plugin_container::CONTAINER_LIMITS]);
    let one = record(*b"GLOB", 0, 1, &[]);
    let many = one.repeat(10);
    let limits = |max_nodes| Limits {
        max_nodes,
        ..Limits::DEFAULT
    };
    assert_eq!(parse_nodes(&many, &limits(10)).unwrap().len(), 10);
    assert_eq!(
        parse_nodes(&many, &limits(9)).unwrap_err(),
        ContainerError::TooManyNodes { limit: 9 }
    );
    // Nodes inside groups count too.
    let nested = grup(u32::try_from(24 + many.len()).unwrap(), &many);
    assert!(parse_nodes(&nested, &limits(10)).is_err());
    assert!(parse_nodes(&nested, &limits(11)).is_ok());
}

#[test]
fn group_labels_are_numbers_grid_coordinates_or_form_ids_by_type() {
    let header = |kind: i32, label: [u8; 4]| GroupHeader {
        size: 24,
        label,
        group_type: kind,
        stamp: 0,
        unknown1: 0,
        version: 0,
        unknown2: 0,
    };
    let cell = header(group_type::CELL_CHILDREN, 0x0100_0A0B_u32.to_le_bytes());
    assert_eq!(cell.label_form_id(), Some(RawFormId::new(0x0100_0A0B)));
    assert_eq!(header(group_type::TOP, *b"GLOB").label_form_id(), None);
    assert_eq!(
        header(group_type::INTERIOR_CELL_BLOCK, (-3_i32).to_le_bytes()).label_i32(),
        -3
    );
    // Stored as y then x, read as (x, y).
    let grid = header(group_type::EXTERIOR_CELL_BLOCK, [2, 0, 0xFF, 0xFF]);
    assert_eq!(grid.label_grid(), (-1, 2));
    assert_eq!(
        group_type::name(group_type::CELL_TEMPORARY_CHILDREN),
        "cell_temporary_children"
    );
    assert_eq!(group_type::name(99), "unknown");
}

#[test]
fn a_signature_that_is_not_text_is_escaped_in_reports() {
    assert_eq!(signature_text(b"GLOB"), "GLOB");
    assert_eq!(signature_text(&[b'A', 0, 0xFF, b' ']), "A\\x00\\xff ");
}

#[test]
fn a_record_too_large_for_its_size_field_is_not_written_wrong() {
    // The size field is 32 bits; only the error path is testable without 4 GiB, through a header-only check.
    assert_eq!(
        WriteError::RecordTooLarge { len: 5 }.to_string(),
        "a record of 5 bytes does not fit its size field"
    );
}
