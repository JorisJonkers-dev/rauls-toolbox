// SPDX-License-Identifier: GPL-3.0-only

use nvdata_testkit::script_blob::synthetic as s;
use nvdata_testkit::{covers, ids};

use super::*;
use crate::row::{Encoding, Trailer, parse_group};

fn catalogue(text: &str) -> Catalogue {
    Catalogue::from_groups(vec![parse_group("test", text).expect("a group")])
}

fn table() -> FunctionTable {
    FunctionTable::from_catalogue(&catalogue(s::GROUP_TOML)).expect("a table")
}

fn row(name: &str, opcode: u32) -> String {
    format!(
        "[[function]]\nname = \"{name}\"\nopcode = {opcode}\nreturns = \"nothing\"\nsource = \"synthetic\"\nsummary = \"Made up.\"\n"
    )
}

#[test]
fn rows_are_found_by_opcode_and_by_name_without_regard_to_case() {
    covers(&[ids::formats::script_bytecode::FUNCTION_TABLE]);
    let table = table();
    assert_eq!(table.len(), 5);
    assert!(!table.is_empty());
    assert_eq!(
        table.get(s::PLAIN).map(|f| f.name.as_str()),
        Some("TestPlain")
    );
    assert_eq!(table.get(s::UNLISTED), None);
    assert_eq!(table.by_name("testplain"), Some(s::PLAIN));
    assert_eq!(table.by_name("TESTMESSAGE"), Some(s::MESSAGE));
    assert_eq!(table.by_name("Nothing"), None);
}

#[test]
fn an_empty_table_has_no_rows() {
    let table = FunctionTable::empty();
    assert!(table.is_empty());
    assert_eq!(table.len(), 0);
    assert_eq!(table.get(s::PLAIN), None);
}

#[test]
fn parameter_encodings_default_to_tagged_values_for_unknown_opcodes_and_positions() {
    covers(&[ids::formats::script_bytecode::FUNCTION_TABLE]);
    let table = table();
    assert_eq!(table.param_encoding(s::AXIS_THEN_VALUE, 0), Encoding::Axis);
    assert_eq!(table.param_encoding(s::AXIS_THEN_VALUE, 1), Encoding::Value);
    assert_eq!(
        table.param_encoding(s::CODE_THEN_VALUE, 0),
        Encoding::Enum("made_up_kind".into())
    );
    assert_eq!(
        table.param_encoding(s::STRING_THEN_VALUE, 0),
        Encoding::String
    );
    assert_eq!(table.param_encoding(s::AXIS_THEN_VALUE, 9), Encoding::Value);
    assert_eq!(table.param_encoding(s::UNLISTED, 0), Encoding::Value);
}

#[test]
fn trailers_and_block_events_are_looked_up() {
    let table = table();
    assert_eq!(
        table.trailer(s::MESSAGE),
        [Trailer::FormatVars, Trailer::Int32]
    );
    assert_eq!(table.trailer(s::PLAIN), []);
    assert_eq!(table.trailer(s::UNLISTED), []);
    assert_eq!(table.block_name(s::EVENT_PLAIN), Some("TestBlock"));
    assert_eq!(table.block_name(99), None);
    assert!(!table.block_has_params(s::EVENT_PLAIN));
    assert!(table.block_has_params(s::EVENT_WITH_PARAMS));
    assert!(!table.block_has_params(99));
}

#[test]
fn a_block_event_answers_to_its_name_and_its_alias() {
    let text = "origin = \"example\"\n[[block]]\ncode = 7\nname = \"MadeUpBlock\"\nalias = \"MadeUpStage\"\nsource = \"synthetic\"\n";
    let table = FunctionTable::from_catalogue(&catalogue(text)).expect("a table");
    let row = table.block_event(7).expect("the row of 7");
    assert_eq!(
        row.names().collect::<Vec<_>>(),
        ["MadeUpBlock", "MadeUpStage"]
    );
    assert_eq!(table.block_name(7), Some("MadeUpBlock"));
    assert_eq!(table.block_event(99), None);
}

#[test]
fn the_built_in_catalogue_gives_onpackageend_as_a_name_of_onpackagedone() {
    let catalogue = Catalogue::builtin().expect("the built-in catalogue reads");
    let table = FunctionTable::from_catalogue(&catalogue).expect("a table");
    let row = table.block_event(0x10).expect("the row of 0x10");
    assert_eq!(
        row.names().collect::<Vec<_>>(),
        ["OnPackageDone", "OnPackageEnd"]
    );
}

#[test]
fn the_built_in_catalogue_makes_a_table() {
    let catalogue = Catalogue::builtin().expect("the built-in catalogue reads");
    let table = FunctionTable::from_catalogue(&catalogue).expect("a table");
    // The table holds the rows that compiled bytes can name. Those of an extender have no opcode yet, so
    // the decoder counts their calls as opcodes it does not know.
    let with_opcode = catalogue
        .functions()
        .filter(|function| function.opcode.is_some())
        .count();
    assert_eq!(table.len(), with_opcode);
    assert!(table.len() < catalogue.functions().count());
    assert_eq!(table.by_name("ListGetCount"), None);
}

#[test]
fn an_opcode_wider_than_sixteen_bits_is_refused() {
    let error = FunctionTable::from_catalogue(&catalogue(&format!(
        "origin = \"example\"\n{}",
        row("Wide", 0x1_0000)
    )))
    .expect_err("too wide");
    assert_eq!(
        error,
        TableError::OpcodeTooWide {
            name: "Wide".into(),
            opcode: 0x1_0000
        }
    );
    assert!(error.to_string().contains("16 bits"));
}

#[test]
fn two_rows_with_one_opcode_and_two_events_with_one_code_are_refused() {
    let rows = format!(
        "origin = \"example\"\n{}{}",
        row("One", 0xFF10),
        row("Two", 0xFF10)
    );
    let error = FunctionTable::from_catalogue(&catalogue(&rows)).expect_err("duplicate");
    assert_eq!(error, TableError::DuplicateOpcode { opcode: 0xFF10 });
    assert!(error.to_string().contains("0xff10"));
    let block = "[[block]]\ncode = 1\nname = \"A\"\nsource = \"synthetic\"\n";
    let rows = format!("origin = \"example\"\n{block}{block}");
    let error = FunctionTable::from_catalogue(&catalogue(&rows)).expect_err("duplicate");
    assert_eq!(error, TableError::DuplicateBlock { code: 1 });
    assert!(error.to_string().contains("0x0001"));
}

#[test]
fn the_first_of_two_names_that_differ_only_in_case_keeps_the_name() {
    let rows = format!(
        "origin = \"example\"\n{}{}",
        row("Name", 0xFF10),
        row("NAME", 0xFF11)
    );
    let table = FunctionTable::from_catalogue(&catalogue(&rows)).expect("a table");
    assert_eq!(table.by_name("name"), Some(0xFF10));
    assert_eq!(table.len(), 2);
}

#[test]
fn a_row_without_an_opcode_is_not_in_the_table_and_an_alias_finds_the_opcode() {
    let text = "origin = \"example\"\n[[function]]\nname = \"NoNumber\"\nreturns = \"nothing\"\nsource = \"synthetic\"\nsummary = \"Made up.\"\n".to_owned()
        + &row("Numbered", 0xFF10)
        + "alias = \"nb\"\n";
    let table = FunctionTable::from_catalogue(&catalogue(&text)).expect("a table");
    assert_eq!(table.len(), 1);
    assert_eq!(table.by_name("NoNumber"), None);
    assert_eq!(table.by_name("NB"), Some(0xFF10));
    assert_eq!(table.by_name("numbered"), Some(0xFF10));
    assert_eq!(table.get(0xFF10).map(|f| f.name.as_str()), Some("Numbered"));
}
