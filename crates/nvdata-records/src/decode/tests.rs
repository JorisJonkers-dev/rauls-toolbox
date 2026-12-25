// Ported-From: nvforever/nvforever-records-schema
// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) the NVForever contributors; adapted for this repository (see notices/nvforever/).

use nvdata_esm::Plugin;
use nvdata_esm::container::visit_records;
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvdata_testkit::{covers, ids};

use super::*;
use crate::fixtures::schema;
use crate::schema::Schema;

const PRIMS: &[(&str, &str)] = &[
    ("U8__", "\"u8\""),
    ("U16_", "\"u16\""),
    ("U32_", "\"u32\""),
    ("U64_", "\"u64\""),
    ("I8__", "\"i8\""),
    ("I16_", "\"i16\""),
    ("I32_", "\"i32\""),
    ("I64_", "\"i64\""),
    ("F32_", "\"f32\""),
    ("F64_", "\"f64\""),
    ("FORM", "\"formid\""),
    ("ZSTR", "\"zstring\""),
    ("ZARR", "\"zstring_array\""),
    ("STR_", "\"string\""),
    ("LSTR", "\"lstring\""),
    ("RAW_", "\"bytes\""),
];

fn prims() -> Schema {
    schema("TEST", PRIMS)
}

fn one(schema: &Schema, sig: [u8; 4], data: &[u8]) -> DecodedSub {
    let sub = Subrecord {
        sig,
        data: data.to_vec(),
        extended: false,
    };
    decode_sub(schema, *b"TEST", &sub, None)
}

fn value(schema: &Schema, sig: [u8; 4], data: &[u8]) -> Value {
    let decoded = one(schema, sig, data);
    assert_eq!(decoded.status, SubStatus::Ok, "{:?}", decoded.error);
    decoded.value.expect("a value")
}

fn error(schema: &Schema, sig: [u8; 4], data: &[u8]) -> DecodeError {
    let decoded = one(schema, sig, data);
    assert_eq!(decoded.status, SubStatus::Error);
    decoded.error.expect("an error")
}

#[test]
fn every_primitive_reads_little_endian() {
    covers(&[ids::formats::record_layouts::DECODE_PRIMITIVES]);
    let s = prims();
    assert_eq!(value(&s, *b"U8__", &[200]), Value::Unsigned(200));
    assert_eq!(value(&s, *b"U16_", &[1, 2]), Value::Unsigned(0x0201));
    assert_eq!(
        value(&s, *b"U32_", &[1, 2, 3, 4]),
        Value::Unsigned(0x0403_0201)
    );
    assert_eq!(
        value(&s, *b"U64_", &u64::MAX.to_le_bytes()),
        Value::Unsigned(u64::MAX)
    );
    assert_eq!(value(&s, *b"I8__", &[0xFF]), Value::Signed(-1));
    assert_eq!(
        value(&s, *b"I16_", &(-2_i16).to_le_bytes()),
        Value::Signed(-2)
    );
    assert_eq!(
        value(&s, *b"I32_", &i32::MIN.to_le_bytes()),
        Value::Signed(i64::from(i32::MIN))
    );
    assert_eq!(
        value(&s, *b"I64_", &i64::MIN.to_le_bytes()),
        Value::Signed(i64::MIN)
    );
    assert_eq!(
        value(&s, *b"F32_", &2.5_f32.to_le_bytes()),
        Value::Float32(2.5)
    );
    assert_eq!(
        value(&s, *b"F64_", &(-0.125_f64).to_le_bytes()),
        Value::Float64(-0.125)
    );
    assert_eq!(
        value(&s, *b"FORM", &0x0100_0ABC_u32.to_le_bytes()),
        Value::FormId(RawFormId::new(0x0100_0ABC))
    );
    assert_eq!(value(&s, *b"RAW_", &[9, 8]), Value::Bytes(vec![9, 8]));
    assert_eq!(
        value(&s, *b"STR_", b"caf\xe9"),
        Value::Text("caf\u{e9}".into())
    );
    assert_eq!(value(&s, *b"STR_", b""), Value::Text(String::new()));
    assert_eq!(
        value(&s, *b"LSTR", &[2, 0, 0, 0, b'h', b'i']),
        Value::Text("hi".into())
    );
}

#[test]
fn a_nan_keeps_its_bits() {
    let s = prims();
    let nan = f32::from_bits(0x7FC0_1234);
    let Value::Float32(read) = value(&s, *b"F32_", &nan.to_le_bytes()) else {
        panic!("a float");
    };
    assert_eq!(read.to_bits(), 0x7FC0_1234);
}

#[test]
fn short_data_is_an_error_with_the_numbers() {
    covers(&[ids::formats::record_layouts::DECODE_ERRORS]);
    let s = prims();
    for (sig, need) in [
        (b"U16_", 2),
        (b"U32_", 4),
        (b"U64_", 8),
        (b"F64_", 8),
        (b"FORM", 4),
        (b"LSTR", 4),
    ] {
        let e = error(&s, *sig, &[1]);
        assert_eq!(
            e.fault,
            Fault::Short {
                needed: need,
                left: 1
            },
            "{sig:?}"
        );
        assert_eq!(e.kind(), "short");
        assert_eq!(e.to_string(), format!("needs {need} bytes, 1 left"));
    }
    let e = error(&s, *b"LSTR", &[9, 0, 0, 0, b'a']);
    assert_eq!(e.fault, Fault::Short { needed: 9, left: 1 });
    // A length that does not fit in usize on this platform is a short read, not a panic.
    let e = error(&s, *b"LSTR", &[0xFF, 0xFF, 0xFF, 0xFF]);
    assert_eq!(e.kind(), "short");
}

#[test]
fn a_zero_terminated_string_ends_at_its_nul_or_is_an_error() {
    covers(&[ids::formats::record_layouts::DECODE_ERRORS]);
    let s = prims();
    assert_eq!(value(&s, *b"ZSTR", b"name\0"), Value::Text("name".into()));
    assert_eq!(value(&s, *b"ZSTR", b"\0"), Value::Text(String::new()));
    assert_eq!(
        error(&s, *b"ZSTR", b"name").fault,
        Fault::ZStringNotTerminated
    );
    assert_eq!(error(&s, *b"ZSTR", b"").fault, Fault::ZStringNotTerminated);
    // The string ends at its first NUL; what follows is trailing.
    let decoded = one(&s, *b"ZSTR", b"a\0b\0");
    assert_eq!(decoded.status, SubStatus::Trailing);
    assert_eq!(decoded.value, Some(Value::Text("a".into())));
    assert_eq!(decoded.trailing, b"b\0");
}

#[test]
fn a_list_of_strings_is_closed_by_a_second_nul() {
    let s = prims();
    assert_eq!(value(&s, *b"ZARR", b""), Value::TextList(vec![]));
    assert_eq!(
        value(&s, *b"ZARR", b"a\0b\0\0"),
        Value::TextList(vec!["a".into(), "b".into()])
    );
    assert_eq!(
        value(&s, *b"ZARR", b"\0\0"),
        Value::TextList(vec![String::new()])
    );
    assert_eq!(
        value(&s, *b"ZARR", b"a\0\0\0"),
        Value::TextList(vec!["a".into(), String::new()])
    );
    assert_eq!(
        error(&s, *b"ZARR", b"a\0").fault,
        Fault::ZStringArrayNotClosed
    );
    assert_eq!(
        error(&s, *b"ZARR", b"a").fault,
        Fault::ZStringArrayNotClosed
    );
    assert_eq!(
        error(&s, *b"ZARR", b"\0").fault,
        Fault::ZStringArrayNotClosed
    );
}

fn layout(ty: &str) -> Schema {
    schema("TEST", &[("DATA", ty)])
}

#[test]
fn a_struct_reads_its_fields_in_order_and_names_the_field_that_fails() {
    covers(&[ids::formats::record_layouts::DECODE_STRUCTURES]);
    let s = layout(
        r#"{"struct": [{"name": "a", "type": "u8"}, {"name": "inner", "type": {"struct": [{"name": "b", "type": "u32"}]}}]}"#,
    );
    let v = value(&s, *b"DATA", &[1, 2, 0, 0, 0]);
    assert_eq!(v.field("a"), Some(&Value::Unsigned(1)));
    assert_eq!(
        v.field("inner").and_then(|i| i.field("b")),
        Some(&Value::Unsigned(2))
    );
    assert_eq!(v.field("missing"), None);
    assert_eq!(Value::Unsigned(1).field("a"), None);
    let e = error(&s, *b"DATA", &[1, 2, 0]);
    assert_eq!(e.path, "inner.b");
    assert_eq!(e.to_string(), "inner.b: needs 4 bytes, 2 left");
}

#[test]
fn optional_fields_may_be_absent_but_only_at_the_end() {
    let s = layout(
        r#"{"struct": [{"name": "a", "type": "u8"}, {"name": "b", "type": "u16", "optional": true}, {"name": "c", "type": "u8", "optional": true}]}"#,
    );
    assert_eq!(
        value(&s, *b"DATA", &[1]),
        Value::Struct(vec![("a".into(), Value::Unsigned(1))])
    );
    assert_eq!(
        value(&s, *b"DATA", &[1, 2, 0]).field("b"),
        Some(&Value::Unsigned(2))
    );
    assert_eq!(
        value(&s, *b"DATA", &[1, 2, 0, 3]).field("c"),
        Some(&Value::Unsigned(3))
    );
    // A field that starts and is cut is an error, not an absent field.
    assert_eq!(error(&s, *b"DATA", &[1, 2]).path, "b");
}

#[test]
fn arrays_fill_the_rest_have_a_fixed_count_or_a_prefix() {
    covers(&[ids::formats::record_layouts::DECODE_STRUCTURES]);
    let rest = layout(r#"{"array": "u16"}"#);
    assert_eq!(value(&rest, *b"DATA", &[]), Value::Array(vec![]));
    assert_eq!(
        value(&rest, *b"DATA", &[1, 0, 2, 0]),
        Value::Array(vec![Value::Unsigned(1), Value::Unsigned(2)])
    );
    let e = error(&rest, *b"DATA", &[1, 0, 2]);
    assert_eq!(e.path, "[1]");
    let fixed = layout(r#"{"array": "i16", "count": 3}"#);
    assert_eq!(
        value(&fixed, *b"DATA", &[1, 0, 2, 0, 0xFF, 0xFF]),
        Value::Array(vec![Value::Signed(1), Value::Signed(2), Value::Signed(-1)])
    );
    assert_eq!(error(&fixed, *b"DATA", &[1, 0]).path, "[1]");
    let prefix = layout(r#"{"array": "u8", "count": "u16"}"#);
    assert_eq!(
        value(&prefix, *b"DATA", &[2, 0, 7, 8]),
        Value::Array(vec![Value::Unsigned(7), Value::Unsigned(8)])
    );
    assert_eq!(value(&prefix, *b"DATA", &[0, 0]), Value::Array(vec![]));
}

#[test]
fn a_count_past_the_data_is_an_error_and_never_a_long_loop() {
    covers(&[ids::formats::record_layouts::DECODE_LIMITS]);
    let s = layout(r#"{"array": "u8", "count": "u32"}"#);
    let e = error(&s, *b"DATA", &[0xFF, 0xFF, 0xFF, 0x7F, 1, 2]);
    assert_eq!(
        e.fault,
        Fault::CountPastData {
            count: 0x7FFF_FFFF,
            left: 2
        }
    );
    assert_eq!(e.kind(), "count_past_data");
    assert!(e.to_string().contains("2 bytes left"));
    // A negative count from a signed prefix is the same error.
    let signed = layout(r#"{"array": "u8", "count": "i8"}"#);
    assert_eq!(
        error(&signed, *b"DATA", &[0xFF, 1]).fault,
        Fault::CountPastData { count: -1, left: 1 }
    );
    // The count must leave a byte for every element: 3 elements of one byte, 2 bytes left.
    assert_eq!(
        error(
            &layout(r#"{"array": "u8", "count": "u8"}"#),
            *b"DATA",
            &[3, 1, 2]
        )
        .kind(),
        "count_past_data"
    );
}

#[test]
fn an_element_that_takes_no_bytes_is_refused() {
    covers(&[ids::formats::record_layouts::DECODE_LIMITS]);
    for ty in [
        r#"{"array": {"struct": []}, "count": 5}"#,
        r#"{"array": {"struct": []}}"#,
        r#"{"array": {"array": "u8", "count": 0}, "count": 3}"#,
    ] {
        let s = layout(ty);
        let e = error(&s, *b"DATA", &[1, 2, 3]);
        assert_eq!(e.fault, Fault::EmptyElement, "{ty}");
    }
    // An empty rest-array of empty elements has nothing to loop over.
    assert_eq!(
        value(&layout(r#"{"array": {"struct": []}}"#), *b"DATA", &[]),
        Value::Array(vec![])
    );
}

#[test]
fn enums_give_the_name_and_keep_the_number_that_has_none() {
    covers(&[ids::formats::record_layouts::DECODE_STRUCTURES]);
    let s = layout(r#"{"enum": "i16", "values": {"-1": "None", "2": "Two"}}"#);
    assert_eq!(
        value(&s, *b"DATA", &2_i16.to_le_bytes()),
        Value::Enum {
            raw: 2,
            name: Some("Two".into())
        }
    );
    assert_eq!(
        value(&s, *b"DATA", &(-1_i16).to_le_bytes()),
        Value::Enum {
            raw: -1,
            name: Some("None".into())
        }
    );
    assert_eq!(
        value(&s, *b"DATA", &7_i16.to_le_bytes()),
        Value::Enum { raw: 7, name: None }
    );
    let big = layout(r#"{"enum": "u64"}"#);
    assert_eq!(
        value(&big, *b"DATA", &u64::MAX.to_le_bytes()),
        Value::Enum {
            raw: -1,
            name: None
        }
    );
}

#[test]
fn flags_name_the_set_bits_and_report_the_others() {
    covers(&[ids::formats::record_layouts::DECODE_STRUCTURES]);
    let s = layout(r#"{"flags": "u16", "bits": {"0": "A", "2": "C"}}"#);
    assert_eq!(
        value(&s, *b"DATA", &[0b101, 0]),
        Value::Flags {
            value: 5,
            set: vec!["A".into(), "C".into()],
            unknown_bits: 0
        }
    );
    assert_eq!(
        value(&s, *b"DATA", &[0b1010, 0x80]),
        Value::Flags {
            value: 0x800A,
            set: vec![],
            unknown_bits: 0x800A
        }
    );
    let signed = layout(r#"{"flags": "i8", "bits": {"7": "Top"}}"#);
    assert_eq!(
        value(&signed, *b"DATA", &[0x80]),
        Value::Flags {
            value: 0x80,
            set: vec!["Top".into()],
            unknown_bits: 0
        }
    );
    let wide = layout(r#"{"flags": "u64", "bits": {"63": "Top"}}"#);
    assert_eq!(
        value(&wide, *b"DATA", &(1_u64 << 63).to_le_bytes()),
        Value::Flags {
            value: 1 << 63,
            set: vec!["Top".into()],
            unknown_bits: 0
        }
    );
}

#[test]
fn a_union_picks_the_variant_by_the_bytes_left() {
    covers(&[ids::formats::record_layouts::DECODE_STRUCTURES]);
    let s = layout(
        r#"{"union": [{"size": 2, "type": "u16"}, {"size": 4, "type": "u32"}, {"type": {"struct": [{"name": "x", "type": "u8"}]}}]}"#,
    );
    assert_eq!(value(&s, *b"DATA", &[1, 0]), Value::Unsigned(1));
    assert_eq!(value(&s, *b"DATA", &[1, 0, 0, 0]), Value::Unsigned(1));
    // The fallback reads what it needs and the rest is trailing.
    let decoded = one(&s, *b"DATA", &[5, 6, 7]);
    assert_eq!(decoded.status, SubStatus::Trailing);
    assert_eq!(decoded.trailing, [6, 7]);
    let sized_only = layout(r#"{"union": [{"size": 2, "type": "u16"}]}"#);
    assert_eq!(
        error(&sized_only, *b"DATA", &[1]).fault,
        Fault::NoUnionVariant { left: 1 }
    );
    assert!(
        error(&sized_only, *b"DATA", &[1])
            .to_string()
            .contains("no union variant for 1 bytes")
    );
}

#[test]
fn a_form_reference_reads_as_a_form_id_and_reports_it_to_the_collector() {
    let s = layout(
        r#"{"array": {"struct": [{"name": "who", "type": {"formid": {"of": ["NPC_"]}}}, {"name": "n", "type": "u8"}]}}"#,
    );
    let mut seen = Vec::new();
    let mut collect = |id: RawFormId| seen.push(id);
    let sub = Subrecord {
        sig: *b"DATA",
        data: vec![1, 0, 0, 0, 9, 2, 0, 0, 0, 8],
        extended: false,
    };
    let decoded = decode_sub(&s, *b"TEST", &sub, Some(&mut collect));
    assert_eq!(decoded.status, SubStatus::Ok);
    assert_eq!(seen, [RawFormId::new(1), RawFormId::new(2)]);
    let mut listed = Vec::new();
    decoded.value.unwrap().form_ids(&mut listed);
    assert_eq!(listed, seen);
}

#[test]
fn an_unknown_signature_is_unknown_and_trailing_bytes_are_kept() {
    covers(&[ids::formats::record_layouts::DECODE_COVERAGE]);
    let s = prims();
    let unknown = one(&s, *b"NOPE", &[1, 2]);
    assert_eq!(unknown.status, SubStatus::Unknown);
    assert!(unknown.value.is_none() && unknown.name.is_none());
    let trailing = one(&s, *b"U8__", &[1, 2, 3]);
    assert_eq!(trailing.status, SubStatus::Trailing);
    assert_eq!(trailing.value, Some(Value::Unsigned(1)));
    assert_eq!(trailing.trailing, [2, 3]);
    assert_eq!(trailing.name.as_deref(), Some("Made up"));
    let opaque = one(&s, *b"RAW_", &[1]);
    assert!(opaque.opaque);
    assert!(!one(&s, *b"U8__", &[1]).opaque);
    for status in [
        SubStatus::Ok,
        SubStatus::Unknown,
        SubStatus::Trailing,
        SubStatus::Error,
    ] {
        assert_ne!(status.name(), "");
    }
}

#[test]
fn an_unresolved_name_and_a_cyclic_layout_are_errors_and_never_a_stack_overflow() {
    covers(&[ids::formats::record_layouts::DECODE_LIMITS]);
    let mut unresolved = Schema::new();
    unresolved
        .merge_str(&crate::fixtures::file("TEST", &[("DATA", "\"Nope\"")]), "x")
        .unwrap();
    let e = error(&unresolved, *b"DATA", &[1]);
    assert_eq!(e.fault, Fault::UnresolvedType("Nope".into()));
    assert!(e.to_string().contains("unknown type"));
    // A cycle that nobody validated: the depth limit stops the recursion.
    let mut cyclic = Schema::new();
    cyclic
        .merge_str(r#"{"format": "nvdata.records/1", "types": {"A": {"struct": [{"name": "x", "type": "A"}]}}}"#, "c")
        .unwrap();
    cyclic
        .merge_str(&crate::fixtures::file("TEST", &[("DATA", "\"A\"")]), "r")
        .unwrap();
    let e = error(&cyclic, *b"DATA", &[1, 2, 3]);
    assert_eq!(e.fault, Fault::TooDeep);
    assert!(e.path.starts_with("x.x.x"));
    // An array of arrays nested far deeper than the limit.
    let mut text = String::from("\"u8\"");
    for _ in 0..80 {
        text = format!(r#"{{"array": {text}}}"#);
    }
    let mut deep = Schema::new();
    deep.merge_str(&crate::fixtures::file("TEST", &[("DATA", &text)]), "d")
        .unwrap();
    assert_eq!(error(&deep, *b"DATA", &[1]).fault, Fault::TooDeep);
}

#[test]
fn every_fault_has_a_kind_and_a_text() {
    let faults = [
        Fault::Short { needed: 1, left: 0 },
        Fault::UnresolvedType("x".into()),
        Fault::NoUnionVariant { left: 0 },
        Fault::CountPastData { count: 1, left: 0 },
        Fault::EmptyElement,
        Fault::ZStringNotTerminated,
        Fault::ZStringArrayNotClosed,
        Fault::NotInteger,
        Fault::TooDeep,
        Fault::TooManyValues { limit: 1 },
        Fault::TooManyRecordValues { limit: 1 },
    ];
    let mut kinds = std::collections::BTreeSet::new();
    for fault in faults {
        let e = DecodeError {
            path: "a".into(),
            fault,
        };
        assert!(e.to_string().starts_with("a: "));
        kinds.insert(e.kind());
    }
    assert_eq!(kinds.len(), 11);
}

#[test]
fn a_long_list_is_refused_at_the_limit() {
    covers(&[ids::formats::record_layouts::DECODE_ERRORS]);
    let s = layout(r#"{"array": "u8"}"#);
    // The list is a value too.
    let Value::Array(items) = value(&s, *b"DATA", &vec![7; MAX_VALUES - 1]) else {
        panic!("a list");
    };
    assert_eq!(items.len(), MAX_VALUES - 1);
    let refused = error(&s, *b"DATA", &vec![7; MAX_VALUES]);
    assert_eq!(refused.fault, Fault::TooManyValues { limit: MAX_VALUES });
    assert_eq!(refused.path, "[1048575]");
    assert_eq!(
        refused.to_string(),
        "[1048575]: the subrecord holds more than 1048576 values"
    );
    // A count in front of the list does not help, and the field that holds it is named.
    let s = layout(
        r#"{"struct": [{"name": "Made up", "type": {"array": {"struct": [{"name": "a", "type": "u8"}]}, "count": "u32"}}]}"#,
    );
    let mut data = 600_000_u32.to_le_bytes().to_vec();
    data.resize(4 + 600_000, 0);
    assert_eq!(error(&s, *b"DATA", &data).path, "Made up[524287]");
}

#[test]
fn the_limit_is_on_values_and_not_on_bytes() {
    covers(&[ids::formats::record_layouts::DECODE_ERRORS]);
    let s = prims();
    let long = vec![b'x'; 4 * MAX_VALUES];
    assert_eq!(value(&s, *b"RAW_", &long), Value::Bytes(long.clone()));
    assert!(matches!(value(&s, *b"STR_", &long), Value::Text(t) if t.len() == long.len()));
    // 4 MiB of numbers of 8 bytes are half as many values as the limit.
    let s = layout(r#"{"array": "f64"}"#);
    assert!(
        matches!(value(&s, *b"DATA", &vec![0; 4 << 20]), Value::Array(a) if a.len() == 1 << 19)
    );

    // A string of a list, and the name of a set flag, are values, however short.
    let s = prims();
    let mut strings = vec![0; MAX_VALUES];
    assert!(
        matches!(value(&s, *b"ZARR", &strings), Value::TextList(l) if l.len() == MAX_VALUES - 1)
    );
    strings.push(0);
    assert_eq!(error(&s, *b"ZARR", &strings).kind(), "too_many_values");
    let s = layout(
        r#"{"array": {"flags": "u8", "bits": {"0": "a", "1": "b", "2": "c", "3": "d", "4": "e", "5": "f"}}}"#,
    );
    let flags = |byte| one(&s, *b"DATA", &vec![byte; 200_000]).status;
    assert_eq!(flags(0), SubStatus::Ok);
    assert_eq!(flags(0x3F), SubStatus::Error);
}

#[test]
fn the_subrecords_of_a_record_share_a_limit() {
    covers(&[ids::formats::record_layouts::DECODE_ERRORS]);
    let s = layout(r#"{"array": "u8"}"#);
    let list = vec![1; MAX_VALUES - 1];
    let record = |lists: usize| {
        let record = (0..lists).fold(RecordSpec::new(b"TEST", 1), |r, _| r.sub(b"DATA", &list));
        records_of(&s, record.sub(b"DATA", &[1]).sub(b"DATA", &[1]))
            .pop()
            .expect("a record")
    };
    let statuses =
        |record: &DecodedRecord| record.subs.iter().map(|s| s.status).collect::<Vec<_>>();
    assert_eq!(statuses(&record(1)), [SubStatus::Ok; 3]);
    // Two of the longest lists use it up: what follows is refused, and says that it is the record.
    let full = record(2);
    assert_eq!(
        statuses(&full),
        [
            SubStatus::Ok,
            SubStatus::Ok,
            SubStatus::Error,
            SubStatus::Error
        ]
    );
    assert_eq!(
        full.subs[2].error.as_ref().unwrap().to_string(),
        "the record holds more than 2097152 values"
    );
    // One that is refused for itself keeps no values and takes nothing from the others.
    let mut long = RecordSpec::new(b"TEST", 1).sub(b"DATA", &vec![1; MAX_VALUES]);
    for _ in 0..2 {
        long = long.sub(b"DATA", &list);
    }
    let decoded = records_of(&s, long).pop().expect("a record");
    assert_eq!(
        statuses(&decoded),
        [SubStatus::Error, SubStatus::Ok, SubStatus::Ok]
    );
}

#[test]
fn a_non_integer_enum_base_in_an_unvalidated_schema_is_an_error() {
    let ty = TypeDef::Enum {
        base: Prim::F32,
        values: vec![],
    };
    let e = decode_type(&Schema::new(), &ty, &[0; 4], None).unwrap_err();
    assert_eq!(e.fault, Fault::NotInteger);
    let flags = TypeDef::Flags {
        base: Prim::ZString,
        bits: vec![],
    };
    assert_eq!(
        decode_type(&Schema::new(), &flags, &[0; 4], None)
            .unwrap_err()
            .fault,
        Fault::NotInteger
    );
    let array = TypeDef::Array {
        elem: Box::new(TypeDef::Prim(Prim::U8)),
        count: Count::Prefix(Prim::F32),
    };
    assert_eq!(
        decode_type(&Schema::new(), &array, &[0; 4], None)
            .unwrap_err()
            .fault,
        Fault::NotInteger
    );
}

// ------------------------------------------------------------------------------------------------ records

fn records_of(schema: &Schema, record: RecordSpec) -> Vec<DecodedRecord> {
    let bytes = PluginFile::new()
        .group(GroupSpec::top(b"TEST").record(record))
        .build();
    let plugin = Plugin::parse(&bytes).expect("a plugin");
    let mut out = Vec::new();
    visit_records(plugin.nodes(), &mut |record, _| {
        if record.header.sig == *b"TEST" {
            out.push(decode_record(schema, record, None));
        }
    });
    out
}

fn flagged() -> Schema {
    let mut schema = Schema::new();
    let text = format!(
        r#"{{"format": "nvdata.records/1", "record": "TEST", "name": "T", "header_flags": {{"bits": {{"10": "Quest Item"}}, "confidence": "documented", {}}},
          "subrecords": {{"DATA": {}}}}}"#,
        crate::fixtures::ORIGIN,
        crate::fixtures::sub("\"u16\"")
    );
    schema.merge_str(&text, "t").unwrap();
    schema
}

#[test]
fn a_record_decodes_to_its_subrecords_with_the_header_flag_names() {
    covers(&[ids::formats::record_layouts::DECODE_COVERAGE]);
    let mut spec = RecordSpec::new(b"TEST", 0x0100_0005)
        .sub(b"DATA", &[1, 0])
        .sub(b"MORE", &[2]);
    spec.flags = 0x400;
    let records = records_of(&flagged(), spec);
    let record = &records[0];
    assert_eq!(record.sig, *b"TEST");
    assert_eq!(record.form_id, RawFormId::new(0x0100_0005));
    assert_eq!(record.flags, 0x400);
    assert_eq!(record.flag_names, ["Quest Item"]);
    assert_eq!(record.subs.len(), 2);
    assert_eq!(record.subs[0].status, SubStatus::Ok);
    assert_eq!(record.subs[1].status, SubStatus::Unknown);
    assert_eq!(record.outcome(), RecordOutcome::Partial);
    assert!(record.unreadable.is_none());
}

#[test]
fn the_outcome_of_a_record_is_the_worst_of_its_subrecords() {
    let s = flagged();
    let ok = records_of(&s, RecordSpec::new(b"TEST", 1).sub(b"DATA", &[1, 0]));
    assert_eq!(ok[0].outcome(), RecordOutcome::Ok);
    let trailing = records_of(&s, RecordSpec::new(b"TEST", 1).sub(b"DATA", &[1, 0, 9]));
    assert_eq!(trailing[0].outcome(), RecordOutcome::Partial);
    let failed = records_of(
        &s,
        RecordSpec::new(b"TEST", 1)
            .sub(b"DATA", &[1])
            .sub(b"MORE", &[1]),
    );
    assert_eq!(failed[0].outcome(), RecordOutcome::Failed);
    let mut broken = RecordSpec::new(b"TEST", 1).sub(b"DATA", &[1, 0]);
    broken.flags = 0x0004_0000;
    let unreadable = records_of(&s, broken);
    assert_eq!(unreadable[0].outcome(), RecordOutcome::Failed);
    assert!(unreadable[0].unreadable.is_some());
    assert_eq!(unreadable[0].subs, []);
}

#[test]
fn coverage_counts_records_and_subrecords_and_states_them() {
    covers(&[ids::formats::record_layouts::DECODE_COVERAGE]);
    let s = flagged();
    let mut coverage = Coverage::default();
    for spec in [
        RecordSpec::new(b"TEST", 1).sub(b"DATA", &[1, 0]),
        RecordSpec::new(b"TEST", 2)
            .sub(b"DATA", &[1, 0, 9])
            .sub(b"MORE", &[1]),
        RecordSpec::new(b"TEST", 3).sub(b"DATA", &[1]),
    ] {
        for record in records_of(&s, spec) {
            coverage.add(&record);
        }
    }
    let tally = coverage.by_record[b"TEST"];
    assert_eq!(
        (tally.total, tally.ok, tally.partial, tally.failed),
        (3, 1, 1, 1)
    );
    let data = coverage.by_sub[&(*b"TEST", *b"DATA")];
    assert_eq!(
        (data.total, data.ok, data.trailing, data.error),
        (3, 1, 1, 1)
    );
    assert_eq!(coverage.by_sub[&(*b"TEST", *b"MORE")].unknown, 1);
    assert_eq!(coverage.totals(), (4, 1, 1, 1, 1));
    assert_eq!(coverage.errors["short"], 1);
    assert_eq!(coverage.trailing_fields(), [(*b"TEST", *b"DATA", 1)]);
    let statement = coverage.statement();
    assert!(
        statement.contains("TEST records=3 ok=1 partial=1 failed=1"),
        "{statement}"
    );
    assert!(
        statement.contains("subrecords=4 ok=1 unknown=1 trailing=1 error=1"),
        "{statement}"
    );
    let mut twice = Coverage::default();
    twice.merge(&coverage);
    twice.merge(&coverage);
    assert_eq!(twice.totals(), (8, 2, 2, 2, 2));
    assert_eq!(twice.by_record[b"TEST"].total, 6);
    assert_eq!(twice.errors["short"], 2);
}

#[test]
fn add_record_decodes_from_the_container_record() {
    let s = flagged();
    let bytes = PluginFile::new()
        .group(GroupSpec::top(b"TEST").record(RecordSpec::new(b"TEST", 1).sub(b"DATA", &[1, 0])))
        .build();
    let plugin = Plugin::parse(&bytes).unwrap();
    let mut coverage = Coverage::default();
    let mut outcomes = Vec::new();
    visit_records(plugin.nodes(), &mut |record, _| {
        if record.header.sig == *b"TEST" {
            outcomes.push(coverage.add_record(&s, record));
        }
    });
    assert_eq!(outcomes, [RecordOutcome::Ok]);
    let mut broken = RecordSpec::new(b"TEST", 2).sub(b"DATA", &[1, 0]);
    broken.flags = 0x0004_0000;
    for record in records_of(&s, broken) {
        coverage.add(&record);
    }
    assert_eq!(coverage.errors["record_unreadable"], 1);
}

#[test]
fn a_zero_terminated_string_inside_a_struct_leaves_the_next_field_its_bytes() {
    covers(&[ids::formats::record_layouts::DECODE_STRUCTURES]);
    let s = layout(
        r#"{"struct": [{"name": "a", "type": "u8"}, {"name": "path", "type": "zstring"}, {"name": "b", "type": "u8"}]}"#,
    );
    let v = value(&s, *b"DATA", &[1, b'm', b'x', 0, 9]);
    assert_eq!(v.field("path"), Some(&Value::Text("mx".into())));
    assert_eq!(v.field("b"), Some(&Value::Unsigned(9)));
    assert_eq!(error(&s, *b"DATA", &[1, b'm']).path, "path");
    assert_eq!(error(&s, *b"DATA", &[1, b'm', 0]).path, "b");
}
