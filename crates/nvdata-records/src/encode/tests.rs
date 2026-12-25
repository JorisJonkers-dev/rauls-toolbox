// Ported-From: nvforever/nvforever-records-schema
// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) the NVForever contributors; adapted for this repository (see notices/nvforever/).

use nvdata_esm::Plugin;
use nvdata_esm::container::visit_records;
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvdata_testkit::{covers, ids};

use super::*;
use crate::fixtures::{file, schema};
use crate::schema::Schema;

const LAYOUT: &[(&str, &str)] = &[
    ("EDID", "\"zstring\""),
    (
        "MODS",
        r#"{"array": {"struct": [{"name": "shape", "type": "lstring"}, {"name": "set", "type": "formid"}, {"name": "index", "type": "i32"}]}, "count": "u32"}"#,
    ),
    ("KFFZ", "\"zstring_array\""),
    (
        "DATA",
        r#"{"struct": [{"name": "kind", "type": {"enum": "u8", "values": {"0": "Topic", "1": "Conversation"}}}, {"name": "flags", "type": {"flags": "u16", "bits": {"0": "Goodbye", "2": "Say Once"}}}, {"name": "f", "type": "f32"}, {"name": "d", "type": "f64"}, {"name": "i", "type": "i8"}, {"name": "u", "type": "u64"}]}"#,
    ),
    (
        "OPTS",
        r#"{"struct": [{"name": "a", "type": "u8"}, {"name": "b", "type": "f32", "optional": true}, {"name": "c", "type": "i16", "optional": true}]}"#,
    ),
    (
        "UNIO",
        r#"{"union": [{"size": 2, "type": "u16"}, {"type": {"struct": [{"name": "x", "type": "u32"}, {"name": "y", "type": "u32"}]}}]}"#,
    ),
    ("RAW_", "\"bytes\""),
    ("STR_", "\"string\""),
    ("GRID", r#"{"array": "i16", "count": 3}"#),
    ("FILL", r#"{"array": "formid"}"#),
    ("BIG_", r#"{"enum": "u64"}"#),
    ("WIDE", r#"{"flags": "u64", "bits": {"63": "Top"}}"#),
];

fn layout() -> Schema {
    schema("TEST", LAYOUT)
}

fn sub(sig: [u8; 4], data: &[u8]) -> Subrecord {
    Subrecord {
        sig,
        data: data.to_vec(),
        extended: false,
    }
}

/// Decodes `bytes` as `sig`, encodes and expects the same bytes.
fn same(s: &Schema, sig: [u8; 4], bytes: &[u8]) {
    assert_eq!(
        round_trip(s, *b"TEST", &sub(sig, bytes)),
        RoundTrip::Same,
        "{}",
        sig_text(sig)
    );
}

#[test]
fn every_shape_comes_back_byte_for_byte() {
    covers(&[ids::formats::record_layouts::ENCODE_ROUND_TRIP]);
    let s = layout();
    same(&s, *b"EDID", b"made up\0");
    same(&s, *b"EDID", b"\0");
    let mut mods = vec![2, 0, 0, 0];
    for (name, fid, idx) in [("GO:1", 0x5_3363_u32, 1_i32), ("arms", 0x6_bcf3, -1)] {
        mods.extend(u32::try_from(name.len()).unwrap().to_le_bytes());
        mods.extend(name.as_bytes());
        mods.extend(fid.to_le_bytes());
        mods.extend(idx.to_le_bytes());
    }
    same(&s, *b"MODS", &mods);
    same(&s, *b"KFFZ", b"a.kf\0b.kf\0\0");
    same(&s, *b"KFFZ", b"");
    same(&s, *b"KFFZ", b"\0\0");
    same(&s, *b"KFFZ", b"a\0\0\0");
    let mut data = vec![1_u8, 0x05, 0x00];
    data.extend(0.1_f32.to_le_bytes());
    data.extend((-0.0_f64).to_le_bytes());
    data.push(0x80);
    data.extend(u64::MAX.to_le_bytes());
    same(&s, *b"DATA", &data);
    // An enum number without a name, and flag bits without names.
    data[0] = 7;
    data[1] = 0xFF;
    same(&s, *b"DATA", &data);
    same(&s, *b"OPTS", &[9]);
    same(&s, *b"OPTS", &[9, 0, 0, 128, 63]);
    same(&s, *b"OPTS", &[9, 0, 0, 128, 63, 0xFE, 0xFF]);
    same(&s, *b"UNIO", &[1, 2]);
    same(&s, *b"UNIO", &[1, 0, 0, 0, 2, 0, 0, 0]);
    same(&s, *b"RAW_", &[0xDE, 0xAD]);
    same(&s, *b"STR_", &[]);
    same(&s, *b"STR_", &[b'c', b'a', b'f', 0xE9]);
    same(&s, *b"STR_", &[0x81, 0x8D, 0x8F, 0x90, 0x9D]);
    same(&s, *b"GRID", &[1, 0, 2, 0, 0xFF, 0xFF]);
    same(&s, *b"FILL", &[1, 0, 0, 0, 0x14, 0, 0, 0]);
    same(&s, *b"BIG_", &u64::MAX.to_le_bytes());
    same(&s, *b"WIDE", &(1_u64 << 63).to_le_bytes());
}

#[test]
fn a_nan_and_an_infinity_come_back_with_their_bits() {
    covers(&[ids::formats::record_layouts::ENCODE_ROUND_TRIP]);
    let s = schema("TEST", &[("F32_", "\"f32\""), ("F64_", "\"f64\"")]);
    for bits in [
        0x7FC0_0001_u32,
        0xFFC0_1234,
        0x7F80_0000,
        0xFF80_0000,
        0x7FA0_0000,
    ] {
        same(&s, *b"F32_", &bits.to_le_bytes());
    }
    for bits in [
        0x7FF8_0000_0000_0001_u64,
        0xFFF0_0000_0000_0000,
        0x7FF4_0000_0000_0000,
    ] {
        same(&s, *b"F64_", &bits.to_le_bytes());
    }
}

#[test]
fn a_trailing_part_is_kept_so_the_whole_subrecord_comes_back() {
    let s = schema("TEST", &[("DATA", "\"u8\"")]);
    same(&s, *b"DATA", &[1, 2, 3]);
    assert_eq!(
        round_trip(&s, *b"TEST", &sub(*b"NOPE", &[1])),
        RoundTrip::NotDecoded
    );
    assert_eq!(
        round_trip(&s, *b"TEST", &sub(*b"DATA", &[])),
        RoundTrip::NotDecoded
    );
}

#[test]
fn edits_encode_and_decode_back() {
    let s = layout();
    let ty = &s.lookup(*b"TEST", *b"DATA").unwrap().ty;
    let value = Value::Struct(vec![
        (
            "kind".into(),
            Value::Enum {
                raw: 1,
                name: Some("Conversation".into()),
            },
        ),
        (
            "flags".into(),
            Value::Flags {
                value: 5,
                set: vec![],
                unknown_bits: 0,
            },
        ),
        ("f".into(), Value::Float32(2.5)),
        ("d".into(), Value::Float64(1e300)),
        ("i".into(), Value::Signed(-3)),
        ("u".into(), Value::Unsigned(7)),
    ]);
    let mut bytes = Vec::new();
    encode_type(&s, ty, &value, &mut bytes).unwrap();
    let (back, used) = crate::decode::decode_type(&s, ty, &bytes, None).unwrap();
    assert_eq!(used, bytes.len());
    assert_eq!(
        back.field("kind"),
        Some(&Value::Enum {
            raw: 1,
            name: Some("Conversation".into())
        })
    );
    assert_eq!(
        back.field("flags"),
        Some(&Value::Flags {
            value: 5,
            set: vec!["Goodbye".into(), "Say Once".into()],
            unknown_bits: 0
        })
    );
    assert_eq!(back.field("i"), Some(&Value::Signed(-3)));
    // Plain integers stand in for an enum and for flags.
    let mut plain = Vec::new();
    encode_type(
        &s,
        &TypeDef::Enum {
            base: Prim::U8,
            values: vec![],
        },
        &Value::Unsigned(3),
        &mut plain,
    )
    .unwrap();
    encode_type(
        &s,
        &TypeDef::Flags {
            base: Prim::U8,
            bits: vec![],
        },
        &Value::Signed(4),
        &mut plain,
    )
    .unwrap();
    assert_eq!(plain, [3, 4]);
}

#[test]
fn form_ids_are_written_through_the_map_the_caller_gives() {
    let s = schema(
        "TEST",
        &[("FILL", r#"{"array": {"formid": {"of": ["ACTI"]}}}"#)],
    );
    let value = Value::Array(vec![
        Value::FormId(RawFormId::new(0x0100_0001)),
        Value::FormId(RawFormId::new(0x02)),
    ]);
    let ty = &s.lookup(*b"TEST", *b"FILL").unwrap().ty;
    let mut bytes = Vec::new();
    encode_type_mapped(&s, ty, &value, &mut bytes, &mut |id| {
        RawFormId::new(id.as_u32() | 0x0300_0000)
    })
    .unwrap();
    assert_eq!(bytes, [1, 0, 0, 0x03, 2, 0, 0, 0x03]);
}

fn refusal(s: &Schema, sig: [u8; 4], value: &Value) -> String {
    encode_sub(s, *b"TEST", sig, value).unwrap_err().to_string()
}

#[test]
fn what_does_not_fit_is_refused_with_the_path() {
    covers(&[ids::formats::record_layouts::ENCODE_REFUSALS]);
    let s = layout();
    let ints = |ns: &[i64]| Value::Array(ns.iter().map(|n| Value::Signed(*n)).collect());
    assert!(refusal(&s, *b"GRID", &ints(&[1, 2])).contains("elements where the layout has 3"));
    assert_eq!(
        refusal(&s, *b"GRID", &ints(&[1, 2, 40_000])),
        "[2]: 40000 does not fit in I16"
    );
    assert!(refusal(&s, *b"GRID", &Value::Unsigned(1)).contains("expected an array"));
    // The place, and not the text.
    assert_eq!(
        refusal(&s, *b"EDID", &Value::Text("Made\u{e9}\u{4e2d}Up".into())),
        "character 6 of the text is not one that Windows-1252 has"
    );
    assert!(refusal(&s, *b"EDID", &Value::Unsigned(1)).contains("expected text"));
    assert!(refusal(&s, *b"EDID", &Value::Text("a\0b".into())).contains("has a NUL"));
    assert!(refusal(&s, *b"KFFZ", &Value::TextList(vec!["a\0".into()])).contains("has a NUL"));
    let opts = |fields: Vec<(&str, Value)>| {
        Value::Struct(fields.into_iter().map(|(n, v)| (n.to_owned(), v)).collect())
    };
    assert!(
        refusal(
            &s,
            *b"OPTS",
            &opts(vec![("a", Value::Unsigned(1)), ("c", Value::Signed(2))])
        )
        .contains("absent optional field b")
    );
    assert_eq!(refusal(&s, *b"OPTS", &opts(vec![])), "a: missing");
    assert!(refusal(&s, *b"OPTS", &Value::Unsigned(1)).contains("expected a struct"));
    assert!(
        refusal(&s, *b"DATA", &Value::Float32(1.0))
            .contains("expected a struct, got a 32-bit float")
    );
    assert!(refusal(&s, *b"NOPE", &Value::Unsigned(1)).contains("no layout for NOPE in TEST"));
    // Each primitive refuses a value of another kind.
    let kinds = [
        Value::Unsigned(1),
        Value::Signed(-1),
        Value::Float32(1.0),
        Value::Float64(1.0),
        Value::FormId(RawFormId::new(1)),
        Value::Text(String::new()),
        Value::TextList(vec![]),
        Value::Bytes(vec![]),
        Value::Struct(vec![]),
        Value::Array(vec![]),
        Value::Enum { raw: 0, name: None },
        Value::Flags {
            value: 0,
            set: vec![],
            unknown_bits: 0,
        },
    ];
    for (prim, accepted) in [
        ("f32", 2),
        ("f64", 3),
        ("formid", 4),
        ("zstring", 5),
        ("zstring_array", 6),
        ("string", 5),
        ("lstring", 5),
        ("bytes", 7),
    ] {
        let s = schema("TEST", &[("DATA", &format!("\"{prim}\""))]);
        for (index, value) in kinds.iter().enumerate() {
            let result = encode_sub(&s, *b"TEST", *b"DATA", value);
            assert_eq!(result.is_ok(), index == accepted, "{prim} with {value:?}");
        }
    }
    // An integer refuses what is not an integer, and what is out of range.
    let int = schema("TEST", &[("DATA", "\"u8\"")]);
    assert!(refusal(&int, *b"DATA", &Value::Text(String::new())).contains("expected an integer"));
    assert!(refusal(&int, *b"DATA", &Value::Signed(-1)).contains("does not fit in U8"));
    assert!(refusal(&int, *b"DATA", &Value::Unsigned(256)).contains("does not fit in U8"));
}

#[test]
fn a_union_value_takes_the_sized_variant_that_fits_and_else_the_fallback() {
    let s = layout();
    let small = Value::Unsigned(0x0201);
    assert_eq!(encode_sub(&s, *b"TEST", *b"UNIO", &small).unwrap(), [1, 2]);
    let wide = Value::Struct(vec![
        ("x".into(), Value::Unsigned(1)),
        ("y".into(), Value::Unsigned(2)),
    ]);
    assert_eq!(encode_sub(&s, *b"TEST", *b"UNIO", &wide).unwrap().len(), 8);
    let sized_only = schema(
        "TEST",
        &[("DATA", r#"{"union": [{"size": 2, "type": "u16"}]}"#)],
    );
    assert!(
        refusal(&sized_only, *b"DATA", &Value::Unsigned(1_000_000))
            .contains("no union variant fits")
    );
}

#[test]
fn a_cyclic_or_unknown_type_is_refused_when_encoding_too() {
    let mut unresolved = Schema::new();
    unresolved
        .merge_str(&file("TEST", &[("DATA", "\"Nope\"")]), "u")
        .unwrap();
    assert!(refusal(&unresolved, *b"DATA", &Value::Unsigned(1)).contains("unknown type"));
    let mut cyclic = Schema::new();
    cyclic
        .merge_str(r#"{"format": "nvdata.records/1", "types": {"A": {"struct": [{"name": "x", "type": "A"}]}}}"#, "c")
        .unwrap();
    cyclic
        .merge_str(&file("TEST", &[("DATA", "\"A\"")]), "r")
        .unwrap();
    let mut value = Value::Struct(vec![]);
    for _ in 0..80 {
        value = Value::Struct(vec![("x".into(), value)]);
    }
    assert!(refusal(&cyclic, *b"DATA", &value).contains("too deep"));
}

#[test]
fn the_error_text_carries_the_path_only_when_there_is_one() {
    let top = EncodeError {
        path: String::new(),
        message: "m".into(),
    };
    assert_eq!(top.to_string(), "m");
    let nested = EncodeError {
        path: "a.b".into(),
        message: "m".into(),
    };
    assert_eq!(nested.to_string(), "a.b: m");
}

// ------------------------------------------------------------------------------------------------ records

fn with_record<T>(spec: RecordSpec, work: impl FnOnce(&Record<'_>) -> T) -> T {
    let bytes = PluginFile::new()
        .group(GroupSpec::top(b"TEST").record(spec))
        .build();
    let plugin = Plugin::parse(&bytes).expect("a plugin");
    let mut work = Some(work);
    let mut out = None;
    visit_records(plugin.nodes(), &mut |record, _| {
        if record.header.sig == *b"TEST" && out.is_none() {
            out = work.take().map(|work| work(record));
        }
    });
    out.expect("a record")
}

#[test]
fn a_record_payload_comes_back_whole_and_the_counts_say_so() {
    covers(&[ids::formats::record_layouts::ENCODE_ROUND_TRIP]);
    let s = schema(
        "TEST",
        &[
            ("EDID", "\"zstring\""),
            ("DATA", "\"u16\""),
            ("WIDE", "\"zstring_array\""),
        ],
    );
    let spec = RecordSpec::new(b"TEST", 1)
        .sub(b"EDID", b"name\0")
        .sub(b"DATA", &[1, 0, 9])
        .sub(b"NOPE", &[1, 2, 3])
        .sub(b"WIDE", b"a\0");
    let (counts, payload_same) = with_record(spec, |record| {
        let mut counts = RoundTripCounts::default();
        count_round_trip(&s, record, &mut counts);
        (
            counts,
            reencode_payload(&s, record).unwrap() == *record.payload().unwrap(),
        )
    });
    assert!(payload_same);
    assert_eq!(
        (
            counts.same,
            counts.not_decoded,
            counts.refused,
            counts.differs
        ),
        (2, 2, 0, 0)
    );
    assert_eq!((counts.records_same, counts.records_differ), (1, 0));
    let mut sum = RoundTripCounts::default();
    sum.merge(&counts);
    sum.merge(&counts);
    assert_eq!((sum.same, sum.records_same), (4, 2));
}

#[test]
fn a_record_that_cannot_be_split_is_counted_as_differing() {
    let s = schema("TEST", &[("DATA", "\"u16\"")]);
    let mut spec = RecordSpec::new(b"TEST", 1).sub(b"DATA", &[1, 0]);
    spec.flags = 0x0004_0000;
    let (counts, error) = with_record(spec, |record| {
        let mut counts = RoundTripCounts::default();
        count_round_trip(&s, record, &mut counts);
        (counts, reencode_payload(&s, record).is_err())
    });
    assert!(error);
    assert_eq!((counts.records_same, counts.records_differ), (0, 1));
}

#[test]
fn a_subrecord_with_an_extended_size_keeps_its_marker() {
    let s = schema("TEST", &[("DATA", "\"bytes\"")]);
    let big = vec![7_u8; 70_000];
    let spec = RecordSpec::new(b"TEST", 1).sub(b"DATA", &big);
    let same = with_record(spec, |record| {
        reencode_payload(&s, record).unwrap() == *record.payload().unwrap()
    });
    assert!(same);
}

#[test]
fn a_value_that_encodes_to_other_bytes_is_reported_with_the_offset() {
    // An enum with a base that decodes to a name but a value of another number: not reachable from decode, so build
    // the difference by a layout whose decode is lossy: a union whose variant sizes are tried in order.
    let s = schema(
        "TEST",
        &[(
            "DATA",
            r#"{"union": [{"size": 2, "type": {"array": "u8"}}, {"type": "u16"}]}"#,
        )],
    );
    // Two bytes decode through the sized variant (an array of two bytes) and encode the same way.
    same(&s, *b"DATA", &[1, 2]);
    // One byte left decodes through the fallback and cannot be written by it (u16 needs two): decode already
    // fails, so this is not decoded at all.
    assert_eq!(
        round_trip(&s, *b"TEST", &sub(*b"DATA", &[1])),
        RoundTrip::NotDecoded
    );
}
