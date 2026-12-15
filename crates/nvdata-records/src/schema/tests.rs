// Ported-From: nvforever/nvforever-records-schema
// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) the NVForever contributors; adapted for this repository (see notices/nvforever/).

use nvdata_testkit::{covers, ids};

use super::*;

use crate::fixtures::{ORIGIN, file, sub};

fn schema_of(text: &str) -> Schema {
    let mut schema = Schema::new();
    schema.merge_str(text, "t").expect("a valid file");
    schema.validate().expect("valid");
    schema
}

fn refused(text: &str) -> String {
    let mut schema = Schema::new();
    match schema.merge_str(text, "t") {
        Err(error) => error.message,
        Ok(()) => schema.validate().expect_err("refused by validate").message,
    }
}

#[test]
fn a_record_file_loads_and_looks_up_by_record_and_subrecord() {
    covers(&[ids::formats::record_layouts::SCHEMA_LOADER]);
    let schema = schema_of(&file("GLOB", &[("FLTV", "\"f32\""), ("MARK", "\"u8\"")]));
    assert_eq!(
        schema.lookup(*b"GLOB", *b"FLTV").map(|d| d.name.as_str()),
        Some("Made up")
    );
    assert!(schema.lookup(*b"WEAP", *b"FLTV").is_none());
    assert_eq!(schema.records[b"GLOB"].name, "Made up");
    assert_eq!(schema.record_types().len(), 1);
    assert_eq!(schema.files, ["t"]);
    let def = schema.lookup(*b"GLOB", *b"FLTV").unwrap();
    assert_eq!(def.confidence, Confidence::Documented);
    assert_eq!(def.origin[0].basis, Basis::Xedit);
    assert_eq!(def.origin[0].source, "synthetic");
}

#[test]
fn common_subrecords_apply_to_every_record_and_a_records_own_wins() {
    let mut schema = Schema::new();
    let common = format!(
        r#"{{"format": "nvdata.records/1", "common": {{"EDID": {}}}}}"#,
        sub("\"zstring\"")
    );
    schema.merge_str(&common, "c").unwrap();
    schema
        .merge_str(&file("GLOB", &[("EDID", "\"bytes\"")]), "g")
        .unwrap();
    assert_eq!(
        schema.lookup(*b"GLOB", *b"EDID").unwrap().ty,
        TypeDef::Prim(Prim::Bytes)
    );
    assert_eq!(
        schema.lookup(*b"WEAP", *b"EDID").unwrap().ty,
        TypeDef::Prim(Prim::ZString)
    );
}

#[test]
fn every_type_expression_reads() {
    covers(&[ids::formats::record_layouts::SCHEMA_LOADER]);
    let types = [
        ("\"u16\"", TypeDef::Prim(Prim::U16)),
        (
            "{\"array\": \"u8\"}",
            TypeDef::Array {
                elem: Box::new(TypeDef::Prim(Prim::U8)),
                count: Count::Rest,
            },
        ),
        (
            "{\"array\": \"u8\", \"count\": 3}",
            TypeDef::Array {
                elem: Box::new(TypeDef::Prim(Prim::U8)),
                count: Count::Fixed(3),
            },
        ),
        (
            "{\"array\": \"u8\", \"count\": \"u32\"}",
            TypeDef::Array {
                elem: Box::new(TypeDef::Prim(Prim::U8)),
                count: Count::Prefix(Prim::U32),
            },
        ),
        (
            "{\"enum\": \"u8\", \"values\": {\"1\": \"B\", \"0\": \"A\"}}",
            TypeDef::Enum {
                base: Prim::U8,
                values: vec![(0, "A".into()), (1, "B".into())],
            },
        ),
        (
            "{\"flags\": \"u16\", \"bits\": {\"2\": \"C\", \"0\": \"A\"}}",
            TypeDef::Flags {
                base: Prim::U16,
                bits: vec![(0, "A".into()), (2, "C".into())],
            },
        ),
        (
            "{\"formid\": {\"of\": [\"ACTI\", \"NPC_\"]}}",
            TypeDef::FormRef(vec![*b"ACTI", *b"NPC_"]),
        ),
    ];
    for (text, expected) in types {
        let schema = schema_of(&file("TEST", &[("DATA", text)]));
        assert_eq!(
            schema.lookup(*b"TEST", *b"DATA").unwrap().ty,
            expected,
            "{text}"
        );
    }
}

#[test]
fn a_struct_has_unique_field_names_and_only_trailing_optional_fields() {
    let ok = schema_of(&file(
        "TEST",
        &[(
            "DATA",
            r#"{"struct": [{"name": "a", "type": "u8"}, {"name": "b", "type": "u8", "optional": true}]}"#,
        )],
    ));
    let TypeDef::Struct(fields) = &ok.lookup(*b"TEST", *b"DATA").unwrap().ty else {
        panic!("a struct");
    };
    assert!(!fields[0].optional && fields[1].optional);
    let twice = file(
        "TEST",
        &[(
            "DATA",
            r#"{"struct": [{"name": "a", "type": "u8"}, {"name": "a", "type": "u8"}]}"#,
        )],
    );
    assert!(refused(&twice).contains("named twice"));
    let middle = file(
        "TEST",
        &[(
            "DATA",
            r#"{"struct": [{"name": "a", "type": "u8", "optional": true}, {"name": "b", "type": "u8"}]}"#,
        )],
    );
    assert!(refused(&middle).contains("at the end"));
    let nameless = file("TEST", &[("DATA", r#"{"struct": [{"type": "u8"}]}"#)]);
    assert!(refused(&nameless).contains("needs a name"));
    let typeless = file("TEST", &[("DATA", r#"{"struct": [{"name": "a"}]}"#)]);
    assert!(refused(&typeless).contains("missing type"));
    assert!(refused(&file("TEST", &[("DATA", r#"{"struct": 3}"#)])).contains("must be an array"));
}

#[test]
fn unions_take_sizes_and_names_and_need_a_variant() {
    let schema = schema_of(&file(
        "TEST",
        &[(
            "DATA",
            r#"{"union": [{"name": "Short", "size": 2, "type": "u16"}, {"type": "u32"}]}"#,
        )],
    ));
    let TypeDef::Union(variants) = &schema.lookup(*b"TEST", *b"DATA").unwrap().ty else {
        panic!("a union");
    };
    assert_eq!(variants[0].size, Some(2));
    assert_eq!(variants[0].name.as_deref(), Some("Short"));
    assert_eq!(variants[1].size, None);
    assert!(
        refused(&file("TEST", &[("DATA", r#"{"union": []}"#)])).contains("at least one variant")
    );
    assert!(
        refused(&file(
            "TEST",
            &[("DATA", r#"{"union": [{"size": "x", "type": "u8"}]}"#)]
        ))
        .contains("bad size")
    );
    assert!(
        refused(&file("TEST", &[("DATA", r#"{"union": [{"size": 1}]}"#)])).contains("missing type")
    );
    assert!(refused(&file("TEST", &[("DATA", r#"{"union": 1}"#)])).contains("must be an array"));
}

#[test]
fn bad_type_expressions_are_refused_with_the_place() {
    let cases = [
        (r#"{"array": "u8", "count": "f32"}"#, "count prefix"),
        (r#"{"array": "u8", "count": -1}"#, "bad count"),
        (r#"{"enum": "f32"}"#, "enum base"),
        (r#"{"enum": "u8", "values": {"x": "A"}}"#, "enum key"),
        (r#"{"flags": "zstring"}"#, "flags base"),
        (r#"{"flags": "u8", "bits": {"64": "A"}}"#, "out of range"),
        (r#"{"flags": "u8", "bits": {"x": "A"}}"#, "bit"),
        (r#"{"formid": {}}"#, "\"of\""),
        (r#"{"formid": {"of": [1]}}"#, "as text"),
        (r#"{"formid": {"of": ["TOOLONG"]}}"#, "4 ASCII"),
        (r#"{"nothing": 1}"#, "unrecognised"),
        ("3", "string or an object"),
    ];
    for (ty, fragment) in cases {
        let message = refused(&file("TEST", &[("DATA", ty)]));
        assert!(message.contains(fragment), "{ty}: {message}");
        assert!(message.contains("TEST.DATA"), "{ty}: {message}");
    }
}

#[test]
fn a_file_must_state_its_format_a_confidence_and_an_origin_the_rules_allow() {
    covers(&[ids::formats::record_layouts::SCHEMA_ORIGINS]);
    let mut schema = Schema::new();
    assert!(
        schema
            .merge_str(r#"{"record": "TEST"}"#, "x")
            .unwrap_err()
            .message
            .contains("format")
    );
    assert!(schema.merge_str("{", "x").is_err());
    let no_origin = r#"{"format": "nvdata.records/1", "record": "TEST", "subrecords": {"DATA": {"type": "u8", "confidence": "documented"}}}"#;
    assert!(refused(no_origin).contains("needs an origin"));
    let empty_origin = no_origin.replace("\"documented\"}", "\"documented\", \"origin\": []}");
    assert!(refused(&empty_origin).contains("needs an origin"));
    let no_confidence = format!(
        r#"{{"format": "nvdata.records/1", "record": "TEST", "subrecords": {{"DATA": {{"type": "u8", {ORIGIN}}}}}}}"#
    );
    assert!(refused(&no_confidence).contains("needs a confidence"));
    let bad_confidence = no_confidence.replace("\"u8\",", "\"u8\", \"confidence\": \"certain\",");
    assert!(refused(&bad_confidence).contains("not documented, observed or hypothesis"));
    // A basis that names anything but a public definition or the player's own files is refused.
    for basis in ["decompilation", "debug_symbols", "program", ""] {
        let bad = file("TEST", &[("DATA", "\"u8\"")]).replace("\"xedit\"", &format!("\"{basis}\""));
        assert!(
            refused(&bad).contains("basis must be xedit, fopdoc or own_reading"),
            "{basis}"
        );
    }
    let no_source = file("TEST", &[("DATA", "\"u8\"")]).replace("\"source\": \"synthetic\", ", "");
    assert!(refused(&no_source).contains("needs a source"));
    for basis in [Basis::Xedit, Basis::Fopdoc, Basis::OwnReading] {
        assert_eq!(Basis::parse(basis.name()), Some(basis));
    }
    for confidence in [
        Confidence::Hypothesis,
        Confidence::Observed,
        Confidence::Documented,
    ] {
        assert_eq!(Confidence::parse(confidence.name()), Some(confidence));
    }
    assert!(
        Confidence::Hypothesis < Confidence::Observed
            && Confidence::Observed < Confidence::Documented
    );
}

#[test]
fn alternatives_keep_the_other_layout_with_its_own_origin() {
    covers(&[ids::formats::record_layouts::SCHEMA_ORIGINS]);
    let text = format!(
        r#"{{"format": "nvdata.records/1", "record": "TEST", "subrecords": {{"DATA": {{"name": "x", "type": "u8", "confidence": "observed", {ORIGIN},
          "alternatives": [{{"name": "y", "type": "u16", "confidence": "observed", {ORIGIN}}}]}}}}}}"#
    );
    let schema = schema_of(&text);
    let def = schema.lookup(*b"TEST", *b"DATA").unwrap();
    assert_eq!(def.alternatives.len(), 1);
    assert_eq!(def.alternatives[0].ty, TypeDef::Prim(Prim::U16));
    assert_eq!(def.alternatives[0].confidence, Confidence::Observed);
    assert!(
        refused(&text.replace("\"alternatives\": [", "\"alternatives\": [1, "))
            .contains("missing type")
    );
    assert!(
        refused(&text.replace("\"alternatives\": [", "\"alternatives\": {} , \"x\": ["))
            .contains("must be a list")
    );
    let bad_inner = text.replace("\"type\": \"u16\"", "\"type\": \"Missing\"");
    let mut s = Schema::new();
    s.merge_str(&bad_inner, "t").unwrap();
    assert!(s.validate().unwrap_err().message.contains("unknown type"));
}

#[test]
fn header_flags_name_bits_and_look_up_by_name_and_value() {
    covers(&[ids::formats::record_layouts::SCHEMA_LOADER]);
    let text = format!(
        r#"{{"format": "nvdata.records/1", "record": "MISC", "name": "Misc",
          "header_flags": {{"bits": {{"10": "Quest Item", "5": "Deleted"}}, "confidence": "documented", {ORIGIN},
             "alternatives": [{{"bits": {{"10": "Quest Item"}}}}]}}, "subrecords": {{}}}}"#
    );
    let schema = schema_of(&text);
    assert_eq!(schema.header_flag(*b"MISC", "quest item"), Some(0x400));
    assert_eq!(schema.header_flag(*b"MISC", "Nope"), None);
    assert_eq!(schema.header_flag(*b"KEYM", "Quest Item"), None);
    let record = &schema.records[b"MISC"];
    assert_eq!(record.header_flag_names(0x420), ["Deleted", "Quest Item"]);
    assert_eq!(record.header_flag_names(0), Vec::<&str>::new());
    assert_eq!(record.header_flags.as_ref().unwrap().alternatives.len(), 1);
    for bad in [
        r#"{"bits": {"32": "X"}}"#,
        r#"{"bits": {"x": "X"}}"#,
        r#"{"bits": {"1": ""}}"#,
        r"{}",
        r#"{"bits": 1}"#,
    ] {
        let t =
            format!(r#"{{"format": "nvdata.records/1", "record": "MISC", "header_flags": {bad}}}"#);
        assert!(Schema::new().merge_str(&t, "x").is_err(), "{bad}");
    }
    assert_eq!(
        RecordDef {
            name: String::new(),
            subrecords: BTreeMap::new(),
            header_flags: None
        }
        .header_flag("x"),
        None
    );
}

#[test]
fn a_repeated_definition_is_refused_and_an_overlay_replaces_a_record_whole() {
    covers(&[ids::formats::record_layouts::SCHEMA_LOADER]);
    let one = file("TEST", &[("DATA", "\"u8\""), ("MORE", "\"u8\"")]);
    let two = file("TEST", &[("DATA", "\"u16\"")]);
    let mut schema = Schema::new();
    schema.merge_str(&one, "a").unwrap();
    assert!(
        schema
            .merge_str(&two, "b")
            .unwrap_err()
            .message
            .contains("defined twice")
    );
    schema.overlay_str(&two, "b").unwrap();
    assert!(
        schema.lookup(*b"TEST", *b"MORE").is_none(),
        "a replacement is whole"
    );
    assert_eq!(
        schema.lookup(*b"TEST", *b"DATA").unwrap().ty,
        TypeDef::Prim(Prim::U16)
    );
    let types = r#"{"format": "nvdata.records/1", "types": {"T": "u8"}}"#;
    assert!(schema.merge_str(types, "t1").is_ok());
    assert!(
        schema
            .merge_str(types, "t2")
            .unwrap_err()
            .message
            .contains("type T defined twice")
    );
    assert!(
        schema.overlay_str(types, "t3").is_err(),
        "types are never replaced"
    );
    let common = format!(
        r#"{{"format": "nvdata.records/1", "common": {{"EDID": {}}}}}"#,
        sub("\"u8\"")
    );
    assert!(schema.merge_str(&common, "c1").is_ok());
    assert!(
        schema
            .merge_str(&common, "c2")
            .unwrap_err()
            .message
            .contains("common subrecord EDID defined twice")
    );
}

#[test]
fn a_repeated_key_in_the_json_is_refused() {
    let text = r#"{"format": "nvdata.records/1", "format": "nvdata.records/1"}"#;
    assert!(
        Schema::new()
            .merge_str(text, "x")
            .unwrap_err()
            .message
            .contains("duplicate key")
    );
    assert!(
        Schema::new()
            .merge_str(r#"{"format": "nvdata.records/1"} x"#, "x")
            .is_err()
    );
}

#[test]
fn signatures_are_four_ascii_bytes() {
    for bad in ["TOO", "TOOLONG", "caf\u{e9}", ""] {
        let text = format!(r#"{{"format": "nvdata.records/1", "record": "{bad}"}}"#);
        assert!(Schema::new().merge_str(&text, "x").is_err(), "{bad:?}");
    }
    let text = r#"{"format": "nvdata.records/1", "record": 5}"#;
    assert!(
        Schema::new()
            .merge_str(text, "x")
            .unwrap_err()
            .message
            .contains("must be text")
    );
    assert_eq!(sig_text(*b"AB\x01D"), "AB?D");
}

#[test]
fn named_types_resolve_and_an_unknown_or_cyclic_one_fails_validation() {
    covers(&[ids::formats::record_layouts::SCHEMA_LOADER]);
    let mut schema = Schema::new();
    schema
        .merge_str(
            r#"{"format": "nvdata.records/1", "types": {"Pair": {"struct": [{"name": "a", "type": "u8"}, {"name": "b", "type": "Inner"}]}, "Inner": "u16"}}"#,
            "t",
        )
        .unwrap();
    schema
        .merge_str(&file("TEST", &[("DATA", "\"Pair\"")]), "r")
        .unwrap();
    schema.validate().unwrap();
    let ty = &schema.lookup(*b"TEST", *b"DATA").unwrap().ty;
    assert!(matches!(schema.resolve(ty), TypeDef::Struct(_)));
    assert_eq!(schema.fixed_size(ty), Some(3));
    let mut cyclic = Schema::new();
    cyclic
        .merge_str(r#"{"format": "nvdata.records/1", "types": {"A": {"struct": [{"name": "x", "type": "A"}]}}}"#, "c")
        .unwrap();
    assert!(cyclic.validate().unwrap_err().message.contains("too deep"));
    let mut unknown = Schema::new();
    unknown
        .merge_str(&file("TEST", &[("DATA", "\"Nope\"")]), "u")
        .unwrap();
    assert!(
        unknown
            .validate()
            .unwrap_err()
            .message
            .contains("unknown type")
    );
    // A common subrecord and a type with an unknown name are found too.
    let mut common = Schema::new();
    common
        .merge_str(
            &format!(
                r#"{{"format": "nvdata.records/1", "common": {{"EDID": {}}}}}"#,
                sub("\"Nope\"")
            ),
            "c",
        )
        .unwrap();
    assert!(
        common
            .validate()
            .unwrap_err()
            .message
            .contains("common.EDID")
    );
    // Resolving an unknown or cyclic name does not loop.
    let unresolved = TypeDef::Named("Nope".into());
    assert_eq!(schema.resolve(&unresolved), &unresolved);
    let cycle = TypeDef::Named("A".into());
    assert!(matches!(cyclic.resolve(&cycle), TypeDef::Struct(_)));
}

#[test]
fn fixed_sizes_follow_the_layout() {
    let schema = schema_of(&file(
        "TEST",
        &[
            (
                "A___",
                r#"{"struct": [{"name": "a", "type": "u8"}, {"name": "b", "type": "f64"}]}"#,
            ),
            (
                "B___",
                r#"{"struct": [{"name": "a", "type": "u8", "optional": true}]}"#,
            ),
            ("C___", r#"{"array": "u16", "count": 4}"#),
            ("D___", r#"{"array": "u16"}"#),
            ("E___", r#"{"enum": "u32"}"#),
            ("F___", r#"{"flags": "i8"}"#),
            ("G___", r#"{"union": [{"type": "u8"}]}"#),
            ("H___", "\"zstring\""),
            ("I___", r#"{"formid": {"of": ["ACTI"]}}"#),
            ("J___", "\"formid\""),
        ],
    ));
    let size = |sig: &[u8; 4]| schema.fixed_size(&schema.lookup(*b"TEST", *sig).unwrap().ty);
    assert_eq!(size(b"A___"), Some(9));
    assert_eq!(size(b"B___"), None);
    assert_eq!(size(b"C___"), Some(8));
    assert_eq!(size(b"D___"), None);
    assert_eq!(size(b"E___"), Some(4));
    assert_eq!(size(b"F___"), Some(1));
    assert_eq!(size(b"G___"), None);
    assert_eq!(size(b"H___"), None);
    assert_eq!(size(b"I___"), Some(4));
    assert_eq!(size(b"J___"), Some(4));
    for prim in [
        "u8",
        "u16",
        "u32",
        "u64",
        "i8",
        "i16",
        "i32",
        "i64",
        "f32",
        "f64",
        "formid",
        "zstring",
        "zstring_array",
        "string",
        "lstring",
        "bytes",
    ] {
        let parsed = Prim::parse(prim).expect(prim);
        let integer = ["u8", "u16", "u32", "u64", "i8", "i16", "i32", "i64"].contains(&prim);
        assert_eq!(parsed.is_integer(), integer, "{prim}");
    }
    assert_eq!(Prim::parse("nope"), None);
}

#[test]
fn the_error_text_names_the_file() {
    let error = Schema::new().merge_str("{}", "layouts/x.json").unwrap_err();
    assert!(
        error
            .to_string()
            .starts_with("schema error in layouts/x.json:")
    );
}
