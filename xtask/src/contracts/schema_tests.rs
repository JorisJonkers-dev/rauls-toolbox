// SPDX-License-Identifier: GPL-3.0-only

use std::collections::BTreeSet;

use serde_json::{Value, json};

use super::*;

fn object(properties: &Value, required: &[&str]) -> Value {
    json!({"type": "object", "properties": properties, "required": required})
}

fn differences(old: &Value, new: &Value) -> Vec<(String, Rule)> {
    with_open(old, new, &[])
}

fn with_open(old: &Value, new: &Value, open: &[&str]) -> Vec<(String, Rule)> {
    let open: BTreeSet<String> = open.iter().map(|&place| place.to_owned()).collect();
    compare(old, new, &open)
        .into_iter()
        .map(|d| (d.place, d.rule))
        .collect()
}

fn one(place: &str, rule: Rule) -> Vec<(String, Rule)> {
    vec![(place.to_owned(), rule)]
}

fn word() -> Value {
    json!({"type": "string"})
}

#[test]
fn a_new_optional_field_is_allowed() {
    let old = object(&json!({"a": word()}), &["a"]);
    let new = object(&json!({"a": word(), "b": word()}), &["a"]);
    assert_eq!(
        differences(&old, &new),
        one("/properties/b", Rule::NewOptionalField)
    );
    assert!(!Rule::NewOptionalField.breaks());
}

#[test]
fn a_field_that_is_gone_or_renamed_needs_a_version() {
    let old = object(&json!({"a": word()}), &[]);
    let new = object(&json!({"b": word()}), &[]);
    let found = differences(&old, &new);
    assert!(found.contains(&("/properties/a".into(), Rule::FieldGone)));
    assert!(Rule::FieldGone.breaks());
}

#[test]
fn a_required_field_cannot_come_or_change_within_a_version() {
    let old = object(&json!({"a": word()}), &[]);
    let new = object(&json!({"a": word(), "b": word()}), &["b"]);
    assert_eq!(
        differences(&old, &new),
        one("/properties/b", Rule::NewRequiredField)
    );
    let needed = object(&json!({"a": word()}), &["a"]);
    assert_eq!(
        differences(&old, &needed),
        one("/properties/a", Rule::NowRequired)
    );
    assert_eq!(
        differences(&needed, &old),
        one("/properties/a", Rule::NowOptional)
    );
}

#[test]
fn another_type_or_limit_needs_a_version() {
    let of = |a: Value| object(&json!({ "a": a }), &[]);
    let at = one("/properties/a", Rule::AnotherType);
    for new in [
        json!({"type": "integer"}),
        json!({"type": ["string", "null"]}),
        json!({"type": "string", "format": "uuid"}),
        json!({"type": "string", "pattern": "^a"}),
        json!({}),
        json!({"type": "string", "enum": ["x"]}),
    ] {
        let found = differences(&of(word()), &of(new.clone()));
        assert_eq!(found, at, "{new}");
    }
    let list = |items: Value| of(json!({"type": "array", "items": items}));
    assert_eq!(
        differences(&list(word()), &list(json!({"type": "integer"}))),
        one("/properties/a/items", Rule::AnotherType)
    );
    let map = |values: Value| of(json!({"type": "object", "additionalProperties": values}));
    assert_eq!(
        differences(&map(word()), &map(json!({"type": "number"}))),
        one("/properties/a/additionalProperties", Rule::AnotherType)
    );
    assert_eq!(
        differences(&map(json!(true)), &of(json!({"type": "object"}))),
        []
    );
}

#[test]
fn the_same_promise_written_another_way_is_no_difference() {
    let old = json!({
        "type": "object",
        "properties": {
            "a": {"type": ["string", "null"]},
            "b": {"type": "string", "enum": ["x", "y"]},
            "c": {"$ref": "#/$defs/C"}
        },
        "$defs": {"C": {"type": "string"}}
    });
    let new = json!({
        "title": "new", "description": "Another text.",
        "allOf": [{"type": "object"}],
        "properties": {
            "a": {"anyOf": [{"type": "string"}, {"type": "null"}]},
            "b": {"oneOf": [
                {"description": "The first.", "type": "string", "const": "x"},
                {"type": "string", "const": "y"}
            ]},
            "c": {"description": "Renamed.", "$ref": "#/$defs/D"}
        },
        "$defs": {"D": {"type": "string"}}
    });
    assert_eq!(differences(&old, &new), []);
}

#[test]
fn a_change_behind_a_ref_is_found_where_it_is() {
    let of = |word: Value| {
        json!({
            "type": "object",
            "properties": {"a": {"$ref": "#/$defs/A"}, "b": {"$ref": "#/$defs/A"}},
            "$defs": {"A": object(&json!({"deep": word}), &[])}
        })
    };
    assert_eq!(
        differences(&of(word()), &of(json!({"type": "boolean"}))),
        one("/$defs/A/properties/deep", Rule::AnotherType)
    );
}

#[test]
fn a_value_more_in_a_list_needs_a_version_unless_the_list_is_open() {
    let of = |values: &[&str]| {
        json!({
            "type": "object",
            "properties": {"a": {"anyOf": [{"$ref": "#/$defs/A"}, {"type": "null"}]}},
            "$defs": {"A": {"type": "string", "enum": values}}
        })
    };
    let (old, new) = (of(&["x"]), of(&["x", "y"]));
    assert_eq!(
        differences(&old, &new),
        one("/$defs/A/enum/1", Rule::ValueAdded)
    );
    assert_eq!(
        with_open(&old, &new, &["/$defs/A"]),
        one("/$defs/A/enum/1", Rule::NewInOpenList)
    );
    assert_eq!(
        with_open(&new, &old, &["/$defs/A"]),
        one("/$defs/A/enum/1", Rule::ValueGone)
    );
}

fn events(kinds: &[(&str, Value)]) -> Value {
    let variants: Vec<Value> = kinds
        .iter()
        .map(|(kind, field)| {
            object(
                &json!({"event": {"type": "string", "const": kind}, "of": field}),
                &["event"],
            )
        })
        .collect();
    json!({"oneOf": variants})
}

#[test]
fn a_new_kind_of_event_is_allowed_and_a_field_of_one_is_compared() {
    let old = events(&[("a", word())]);
    let new = events(&[("b", word()), ("a", word())]);
    assert_eq!(
        with_open(&old, &new, &[""]),
        one("/oneOf/0", Rule::NewInOpenList)
    );
    assert_eq!(differences(&old, &new), one("/oneOf/0", Rule::ValueAdded));
    assert_eq!(
        with_open(&new, &old, &[""]),
        one("/oneOf/0", Rule::ValueGone)
    );
    let changed = events(&[("b", word()), ("a", json!({"type": "integer"}))]);
    assert_eq!(
        with_open(&new, &changed, &[""]),
        one("/oneOf/1/properties/of", Rule::AnotherType)
    );
}

#[test]
fn an_open_list_opens_no_list_inside_its_entries() {
    let of = |values: &[&str]| events(&[("a", json!({"type": "string", "enum": values}))]);
    assert_eq!(
        with_open(&of(&["x"]), &of(&["x", "y"]), &[""]),
        one("/oneOf/0/properties/of/enum/1", Rule::ValueAdded)
    );
}

#[test]
fn a_unit_that_the_text_stated_and_does_not_state_any_more_needs_a_version() {
    let of = |text: &str| object(&json!({"a": {"type": "integer", "description": text}}), &[]);
    let found = differences(
        &of("How long, in milliseconds."),
        &of("How long, in seconds."),
    );
    assert_eq!(found, one("/properties/a", Rule::AnotherUnit));
    for (old, new) in [
        ("How long.", "How long, in seconds."),
        ("Size in bytes.", "The size, in bytes; at most 4 MiB."),
        ("The first one.", "The second one."),
    ] {
        assert_eq!(differences(&of(old), &of(new)), [], "{old} / {new}");
    }
}

#[test]
fn another_default_needs_a_version_but_a_default_that_gains_a_field_does_not() {
    let of = |default: Value| object(&json!({"a": {"default": default}}), &[]);
    assert_eq!(
        differences(&of(json!(1)), &of(json!(2))),
        one("/properties/a", Rule::AnotherDefault)
    );
    assert_eq!(
        differences(&of(json!({"x": 1})), &of(json!({"x": 1, "y": 2}))),
        []
    );
}

#[test]
fn a_closed_object_is_judged_by_the_rule_and_said() {
    let closed = |properties: Value| json!({"type": "object", "additionalProperties": false, "properties": properties});
    assert_eq!(
        differences(
            &closed(json!({"a": word()})),
            &closed(json!({"a": word(), "b": word()}))
        ),
        one("/properties/b", Rule::NewFieldInClosedObject)
    );
    assert!(!Rule::NewFieldInClosedObject.breaks());
    let open = object(&json!({"a": word()}), &[]);
    assert_eq!(
        differences(&open, &closed(json!({"a": word()}))),
        one("", Rule::AnotherType)
    );
}

#[test]
fn a_schema_that_holds_itself_ends() {
    let of = |leaf: Value| {
        json!({
            "$ref": "#/$defs/Node",
            "$defs": {"Node": object(&json!({
                "next": {"anyOf": [{"$ref": "#/$defs/Node"}, {"type": "null"}]},
                "leaf": leaf
            }), &[])}
        })
    };
    assert_eq!(
        differences(&of(word()), &of(json!({"type": "integer"}))),
        one("/$defs/Node/properties/leaf", Rule::AnotherType)
    );
}

#[test]
fn what_cannot_be_compared_needs_a_version() {
    let cannot = |old: Value, new: Value| {
        let found = differences(&old, &new);
        assert!(
            found
                .iter()
                .any(|(_, rule)| matches!(rule, Rule::CannotCompare(_)) && rule.breaks()),
            "{old} / {new}: {found:?}"
        );
    };
    // A `$ref` that leads out of the file, and a schema that is its own alternative.
    cannot(word(), json!({"$ref": "other.json#/a"}));
    cannot(word(), json!({"anyOf": [{"$ref": "#"}, {"type": "null"}]}));
    // A keyword that is not read.
    cannot(
        json!({"type": "object"}),
        json!({"type": "object", "minProperties": 1}),
    );
    // Its schemas are not followed, so a change behind them would not be seen.
    let pattern = |kind: &str| {
        json!({
            "type": "object",
            "patternProperties": {"^a": {"$ref": "#/$defs/A"}},
            "$defs": {"A": {"type": kind}}
        })
    };
    cannot(pattern("string"), pattern("integer"));
    // Alternatives that nothing tells apart.
    let either = |name: &str| {
        json!({"anyOf": [
            object(&json!({"a": word()}), &[]),
            object(&json!({ name: word() }), &[])
        ]})
    };
    cannot(either("b"), either("c"));
    // Nothing at the root.
    cannot(json!({"$defs": {"A": word()}}), json!({"$defs": {}}));
}
