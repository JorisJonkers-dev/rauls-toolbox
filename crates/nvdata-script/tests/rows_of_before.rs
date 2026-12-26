// SPDX-License-Identifier: GPL-3.0-only

//! A row that uses nothing new means what it meant before a row could say more.
//!
//! The reader below is the one of that time. It is kept here so that the catalogue can be read both ways: every row
//! that the reader of before takes has to give the same with the reader of today.

use nvdata_script::{Capability, Catalogue, Effect, Encoding, Function, Param, Source, ValueType};
use serde::Deserialize;

/// The kinds of values of before.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum KindOfBefore {
    Int,
    Float,
    Text,
    Form,
    ModIndex,
    Nothing,
}

impl KindOfBefore {
    fn today(self) -> ValueType {
        match self {
            Self::Int => ValueType::Int,
            Self::Float => ValueType::Float,
            Self::Text => ValueType::Text,
            Self::Form => ValueType::Form,
            Self::ModIndex => ValueType::ModIndex,
            Self::Nothing => ValueType::Nothing,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ParamOfBefore {
    name: String,
    #[serde(rename = "type")]
    ty: KindOfBefore,
    #[serde(default)]
    optional: bool,
}

/// A row of before, with every key but the two about compiled bytes, which no row of the catalogue has.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RowOfBefore {
    name: String,
    alias: Option<String>,
    opcode: Option<u32>,
    opcode_source: Option<String>,
    #[serde(default)]
    params: Vec<ParamOfBefore>,
    returns: KindOfBefore,
    source: String,
    summary: String,
    #[serde(default)]
    needs: Vec<String>,
    effect: Option<String>,
    #[serde(default)]
    built: bool,
}

/// What the row of before says, in the model of today.
fn in_the_model(row: RowOfBefore, origin: &str, group: &str, line: usize) -> Function {
    let source = |text: &str| Source::parse(text).expect("a source");
    let params = row.params.into_iter().map(|param| Param {
        name: param.name,
        ty: param.ty.today(),
        kind: None,
        optional: param.optional,
        encoding: Encoding::Value,
    });
    let needs = row.needs.iter().map(|word| Capability::parse(word));
    let effect = row.effect.as_deref().map(Effect::parse);
    Function {
        alias: row.alias.into_iter().collect(),
        opcode: row.opcode,
        opcode_source: row.opcode_source.as_deref().map(source),
        params: params.collect(),
        needs: needs.collect::<Option<_>>().expect("capabilities"),
        effect: effect.map_or(Effect::Unsorted, |effect| effect.expect("an effect")),
        built: row.built,
        group: group.to_owned(),
        line,
        ..Function::new(
            origin,
            row.name,
            row.returns.today(),
            source(&row.source),
            row.summary,
        )
    }
}

#[test]
fn every_row_of_before_gives_the_same_model() {
    let catalogue = Catalogue::builtin().expect("every group file reads");
    let mut same = 0;
    for group in catalogue.groups() {
        let path = format!(
            "{}/catalogue/{}.toml",
            env!("CARGO_MANIFEST_DIR"),
            group.name
        );
        let text = std::fs::read_to_string(&path).expect("the group file");
        let file: toml::Table = toml::from_str(&text).expect("a file of the format");
        let written = file.get("function").and_then(toml::Value::as_array);
        let written = written.map_or(&[][..], Vec::as_slice);
        assert_eq!(written.len(), group.functions.len(), "{}", group.name);
        for (written, today) in written.iter().zip(&group.functions) {
            let line = text.lines().nth(today.line - 1);
            assert_eq!(line.map(str::trim), Some("[[function]]"), "{today:?}");
            // A row that uses what is new was no row before.
            if let Ok(row) = written.clone().try_into::<RowOfBefore>() {
                let before = in_the_model(row, &group.origin, &group.name, today.line);
                assert_eq!(&before, today);
                same += 1;
            }
        }
    }
    assert_ne!(same, 0);
}
