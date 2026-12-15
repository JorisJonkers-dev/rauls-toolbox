// Ported-From: nvforever/nvforever-esm-container
// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) the NVForever contributors; adapted for this repository (see notices/nvforever/).
//
// Tests brought from NVForever 0.9.2 (crates/fnv-esm/tests/synthetic.rs: the round trip, the rejection of a file that
// is not a plugin and the malformed-input properties), adapted: there is no schema here, the plugins come from the
// testkit generator, and the rewrite test runs over many seeds.

//! Whole generated plugins through the container reader: read, inspect, write, compare.

use nvdata_esm::container::{
    ContainerError, Limits, Node, Subrecord, parse_nodes, parse_subrecords, visit_records,
    write_subrecords,
};
use nvdata_esm::{Encoding, Plugin, Rules, read_header_with};
use nvdata_inflate::Trailer;
use nvdata_resolve::RawFormId;
use nvdata_testkit::plugin_file::{Body, GroupSpec, PluginFile, RecordSpec, generated};
use nvdata_testkit::{covers, ids};
use proptest::prelude::*;
use proptest::sample::Index;

#[test]
fn a_generated_plugin_is_written_back_to_the_bytes_it_was_read_from() {
    covers(&[
        ids::formats::plugin_container::REWRITE_BYTE_EXACT,
        ids::formats::plugin_container::RECORDS_AND_GROUPS_WALKED,
    ]);
    for seed in 1..=300 {
        let bytes = generated(seed, 1 + u32::try_from(seed % 7).unwrap());
        let plugin = Plugin::parse(&bytes).unwrap_or_else(|e| panic!("seed {seed}: {e}"));
        assert_eq!(plugin.to_bytes().unwrap(), bytes, "seed {seed}");
    }
}

#[test]
fn what_the_generator_counted_is_what_the_reader_finds() {
    covers(&[ids::formats::plugin_container::RECORDS_AND_GROUPS_WALKED]);
    let file = PluginFile::new()
        .group(
            GroupSpec::top(b"GLOB")
                .record(RecordSpec::new(b"GLOB", 0x0100_0801).sub(b"EDID", b"A\0"))
                .record(RecordSpec::new(b"GLOB", 0x0100_0802)),
        )
        .group(
            GroupSpec::top(b"CELL").group(
                GroupSpec::new(6, 0x0100_0900_u32.to_le_bytes()).group(
                    GroupSpec::new(9, 0x0100_0900_u32.to_le_bytes())
                        .record(RecordSpec::new(b"REFR", 0x0000_0A01)),
                ),
            ),
        );
    let bytes = file.build();
    let plugin = Plugin::parse(&bytes).unwrap();
    let counts = plugin.counts();
    assert_eq!((counts.records, counts.groups), (1 + 3, 4));
    // The header's own count is every record and group but the header record.
    let header = plugin.header(Rules::STRICT).unwrap();
    assert_eq!(header.record_count, Some(file.counted()));
    assert_eq!(
        counts.records + counts.groups - 1,
        usize::try_from(file.counted()).unwrap()
    );

    let mut ids_seen = Vec::new();
    visit_records(plugin.nodes(), &mut |record, groups| {
        ids_seen.push((record.header.form_id, groups.len()));
    });
    assert_eq!(
        ids_seen,
        [
            (RawFormId::new(0), 0),
            (RawFormId::new(0x0100_0801), 1),
            (RawFormId::new(0x0100_0802), 1),
            (RawFormId::new(0x0000_0A01), 3),
        ]
    );
    // The form id of a record is the file's own: its top byte counts in the masters of the file.
    assert_eq!(ids_seen[1].0.master_index(), 1);
    assert_eq!(ids_seen[1].0.local().get(), 0x801);
}

#[test]
fn the_header_comes_from_the_one_header_reader_and_the_extras_from_the_record() {
    covers(&[ids::formats::plugin_container::HEADER_EXTRAS]);
    let bytes = PluginFile::new()
        .master_flag(true)
        .master("MadeUpBase.esm")
        .master("MadeUpPatch.esp")
        .overrides(0x0100_0801)
        .overrides(0x0000_0A01)
        .build();
    let plugin = Plugin::parse(&bytes).unwrap();
    let header = plugin.header(Rules::STRICT).unwrap();
    assert_eq!(header, read_header_with(&bytes, Rules::STRICT).unwrap());
    assert!(header.is_master());
    assert_eq!(
        header.master_names(Encoding::Utf8Lossy),
        ["MadeUpBase.esm", "MadeUpPatch.esp"]
    );
    let extras = plugin.header_extras().unwrap();
    assert_eq!(extras.next_object_id, Some(0x800));
    assert_eq!(
        extras.overridden,
        [RawFormId::new(0x0100_0801), RawFormId::new(0x0000_0A01)]
    );
    assert_eq!(extras.master_data, [Some(0), Some(0)]);
    assert_eq!(extras.other, Vec::<[u8; 4]>::new());
}

#[test]
fn there_is_no_limit_on_the_number_of_masters() {
    covers(&[ids::formats::plugin_container::HEADER_EXTRAS]);
    let mut file = PluginFile::new();
    for number in 0..600 {
        file = file.master(&format!("MadeUp{number}.esm"));
    }
    let bytes = file
        .group(GroupSpec::top(b"GLOB").record(RecordSpec::new(b"GLOB", 0x0000_0801)))
        .build();
    let plugin = Plugin::parse(&bytes).unwrap();
    assert_eq!(plugin.header(Rules::STRICT).unwrap().masters.len(), 600);
    assert_eq!(plugin.header_extras().unwrap().master_data.len(), 600);
    assert_eq!(plugin.to_bytes().unwrap(), bytes);
}

#[test]
fn every_compressed_body_reads_to_the_same_subrecords_and_says_how_its_trailer_was() {
    covers(&[ids::formats::plugin_container::COMPRESSED_RECORD_BODY]);
    let make = |body| {
        PluginFile::new()
            .group(
                GroupSpec::top(b"MISC").record(
                    RecordSpec::new(b"MISC", 0x0000_0801)
                        .sub(b"EDID", b"MadeUpItem\0")
                        .sub(b"DATA", &[5; 300])
                        .body(body),
                ),
            )
            .build()
    };
    let expected = parse_subrecords(
        &Plugin::parse(&make(Body::Plain)).unwrap().nodes()[1..]
            .iter()
            .find_map(|node| match node {
                Node::Group(group) => match &group.children[0] {
                    Node::Record(record) => Some(record.raw.to_vec()),
                    Node::Group(_) => None,
                },
                Node::Record(_) => None,
            })
            .unwrap(),
    )
    .unwrap();
    for (body, trailer) in [
        (Body::Plain, Trailer::Verified),
        (Body::Zlib, Trailer::Verified),
        (Body::ZlibNoTrailer, Trailer::Missing),
    ] {
        let bytes = make(body);
        let plugin = Plugin::parse(&bytes).unwrap();
        let mut seen = 0;
        visit_records(plugin.nodes(), &mut |record, _| {
            if &record.header.sig == b"MISC" {
                seen += 1;
                assert_eq!(record.is_compressed(), body != Body::Plain);
                assert_eq!(record.payload_checked().unwrap().1, trailer, "{body:?}");
                assert_eq!(record.subrecords().unwrap(), expected, "{body:?}");
            }
        });
        assert_eq!(seen, 1);
        // The record is written back as it was stored, compressed bytes and all.
        assert_eq!(plugin.to_bytes().unwrap(), bytes, "{body:?}");
    }
    // A wrong checksum is reported with both values, and still reads: the size is right.
    let bytes = make(Body::ZlibWrongTrailer);
    let plugin = Plugin::parse(&bytes).unwrap();
    visit_records(plugin.nodes(), &mut |record, _| {
        if &record.header.sig == b"MISC" {
            assert!(matches!(
                record.payload_checked().unwrap().1,
                Trailer::Mismatch { .. }
            ));
            assert_eq!(record.subrecords().unwrap(), expected);
        }
    });
}

#[test]
fn a_file_that_is_not_a_plugin_is_refused() {
    covers(&[ids::formats::plugin_container::CONTAINER_HOSTILE_INPUT_BOUNDED]);
    assert!(Plugin::parse(b"not a plugin file at all, nope....").is_err());
    assert_eq!(Plugin::parse(b""), Err(ContainerError::NotAPlugin));
    // A group first, instead of the header record.
    let mut group = b"GRUP".to_vec();
    group.extend_from_slice(&24_u32.to_le_bytes());
    group.extend_from_slice(&[0; 16]);
    assert_eq!(Plugin::parse(&group), Err(ContainerError::NotAPlugin));
}

#[test]
fn every_cut_of_a_plugin_is_an_error_or_a_plugin_that_writes_back_to_the_cut() {
    covers(&[
        ids::formats::plugin_container::CONTAINER_HOSTILE_INPUT_BOUNDED,
        ids::formats::plugin_container::REWRITE_BYTE_EXACT,
    ]);
    let bytes = generated(11, 4);
    let mut readable = 0;
    for cut in 0..bytes.len() {
        match Plugin::parse(&bytes[..cut]) {
            Ok(plugin) => {
                // A cut between two records is a smaller plugin.
                readable += 1;
                assert_eq!(plugin.to_bytes().unwrap(), &bytes[..cut], "cut {cut}");
            }
            Err(error) => {
                let _ = error.to_string();
            }
        }
    }
    assert!(readable < bytes.len() / 2, "most cuts are inside a record");
}

#[test]
fn lying_sizes_are_refused_at_every_header_position() {
    covers(&[ids::formats::plugin_container::CONTAINER_HOSTILE_INPUT_BOUNDED]);
    let bytes = generated(5, 3);
    let mut at = 0;
    // Walk the top-level records and groups, and put a huge size into each header in turn.
    while at + 24 <= bytes.len() {
        let size = usize::try_from(u32::from_le_bytes(
            bytes[at + 4..at + 8].try_into().unwrap(),
        ))
        .unwrap();
        let mut lying = bytes.clone();
        lying[at + 4..at + 8].copy_from_slice(&u32::MAX.to_le_bytes());
        match Plugin::parse(&lying) {
            Ok(plugin) => assert_eq!(plugin.to_bytes().unwrap(), lying),
            Err(error) => {
                assert!(
                    matches!(
                        error,
                        ContainerError::SizeOverrun { .. } | ContainerError::TrailingBytes { .. }
                    ),
                    "{error}"
                );
            }
        }
        at += if &bytes[at..at + 4] == b"GRUP" {
            size
        } else {
            24 + size
        };
    }
}

#[test]
fn a_limit_of_one_node_leaves_only_a_header_only_plugin() {
    covers(&[ids::formats::plugin_container::CONTAINER_LIMITS]);
    let bytes = generated(2, 3);
    let one = Limits {
        max_nodes: 1,
        ..Limits::DEFAULT
    };
    assert_eq!(
        Plugin::parse_with(&bytes, &one),
        Err(ContainerError::TooManyNodes { limit: 1 })
    );
    let header_only = PluginFile::new().build();
    assert!(Plugin::parse_with(&header_only, &one).is_ok());
    assert_eq!(parse_nodes(&header_only, &one).unwrap().len(), 1);
}

type Parts = Vec<([u8; 4], Vec<u8>, bool)>;

fn subrecord_parts() -> impl Strategy<Value = Parts> {
    prop::collection::vec(
        (
            any::<[u8; 4]>(),
            prop::collection::vec(any::<u8>(), 0..80),
            any::<bool>(),
        ),
        0..8,
    )
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// Whatever bytes parse are written back to the same bytes; whatever does not is an error, not a panic.
    #[test]
    fn arbitrary_bytes_parse_to_something_that_writes_back_or_are_refused(
        data in prop::collection::vec(any::<u8>(), 0..600),
    ) {
        covers(&[ids::formats::plugin_container::CONTAINER_HOSTILE_INPUT_BOUNDED]);
        if let Ok(nodes) = parse_nodes(&data, &Limits::DEFAULT) {
            let mut out = Vec::new();
            nvdata_esm::container::write_nodes(&nodes, &mut out).unwrap();
            prop_assert_eq!(out, data);
        }
    }

    /// A damaged generated plugin parses to something that writes back to the damaged bytes, or is refused; and
    /// asking for its records and subrecords never panics.
    #[test]
    fn damaged_plugins_are_refused_or_written_back_as_they_are(
        seed in 1_u64..1000,
        edits in prop::collection::vec((any::<Index>(), any::<u8>()), 1..6),
        cut in prop::option::of(any::<Index>()),
    ) {
        covers(&[
            ids::formats::plugin_container::CONTAINER_HOSTILE_INPUT_BOUNDED,
            ids::formats::plugin_container::REWRITE_BYTE_EXACT,
        ]);
        let mut bytes = generated(seed, 4);
        for (index, byte) in &edits {
            let at = index.index(bytes.len());
            bytes[at] = *byte;
        }
        if let Some(cut) = cut {
            bytes.truncate(cut.index(bytes.len() + 1));
        }
        if let Ok(plugin) = Plugin::parse(&bytes) {
            prop_assert_eq!(plugin.to_bytes().unwrap(), bytes.clone());
            let _ = plugin.header(Rules::TOLERANT);
            let _ = plugin.header_extras();
            visit_records(plugin.nodes(), &mut |record, _| {
                let _ = record.payload_checked();
                let _ = record.subrecords();
            });
        }
    }

    #[test]
    fn subrecords_round_trip(subs in subrecord_parts()) {
        covers(&[ids::formats::plugin_container::SUBRECORDS_WITH_SIZE_MARKER]);
        // A signature of `XXXX` is the marker itself and cannot be a subrecord.
        let subs: Vec<Subrecord> = subs
            .into_iter()
            .filter(|(sig, _, _)| sig != b"XXXX")
            .map(|(sig, data, extended)| Subrecord { sig, data, extended })
            .collect();
        let bytes = write_subrecords(&subs).unwrap();
        let back = parse_subrecords(&bytes).unwrap();
        prop_assert_eq!(&back, &subs);
        prop_assert_eq!(write_subrecords(&back).unwrap(), bytes);
    }

    #[test]
    fn a_generated_plugin_of_any_seed_and_size_rewrites_byte_exact(seed in any::<u64>(), groups in 0_u32..12) {
        covers(&[ids::formats::plugin_container::REWRITE_BYTE_EXACT]);
        let bytes = generated(seed, groups);
        let plugin = Plugin::parse(&bytes).unwrap();
        prop_assert_eq!(plugin.to_bytes().unwrap(), bytes);
    }
}
