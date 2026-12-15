// Ported-From: nvforever/nvforever-script-decode
// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) the NVForever contributors; adapted for this repository (see notices/nvforever/).
//
// The shape of the canonical-text tests of NVForever 0.9.2 (crates/fnv-script/tests/decode.rs) on the synthetic table.

use nvdata_testkit::script_blob::{Ins, arg, assemble, synthetic as s, tok};
use nvdata_testkit::{covers, ids};

use super::*;
use crate::catalogue::Catalogue;
use crate::decode::decode;
use crate::row::parse_group;
use crate::unit::{Header, ScriptKind, UnitOwner, VarDecl, VarType};

fn table() -> FunctionTable {
    let group = parse_group("test", s::GROUP_TOML).expect("a group");
    FunctionTable::from_catalogue(&Catalogue::from_groups(vec![group])).expect("a table")
}

fn unit(variables: Vec<VarDecl>, refs: Vec<RefSlot<u32>>) -> ScriptUnit<u32> {
    ScriptUnit {
        owner: UnitOwner::Script { form: 1 },
        kind: ScriptKind::Object,
        header: Header::default(),
        variables,
        refs,
        has_compiled: true,
        bytes: vec![],
        source: None,
    }
}

fn var(index: u32, name: &str) -> VarDecl {
    VarDecl {
        index,
        name: name.into(),
        ty: VarType::Integer,
    }
}

fn text(unit: &ScriptUnit<u32>, bytes: &[u8], names: &dyn Names<u32>) -> Vec<String> {
    let table = table();
    let decoded = decode(bytes, &table).expect("decodes");
    decompile(unit, &decoded.program, &table, names)
}

#[test]
fn a_script_prints_one_line_per_statement_in_compiled_order() {
    covers(&[ids::formats::script_bytecode::CANONICAL_TEXT]);
    let unit = unit(
        vec![var(1, "Counter")],
        vec![RefSlot::Form(0xAB), RefSlot::Local(1)],
    );
    let bytes = assemble(&[
        Ins::ScriptName,
        Ins::Begin(s::EVENT_PLAIN, None),
        Ins::Set(
            arg::local('s', 1),
            vec![tok::local('s', 1), tok::num("1"), tok::op("+")],
        ),
        Ins::If(vec![tok::reference(1), tok::num("0.5"), tok::op(">")]),
        Ins::Call(Some(1), s::PLAIN, None),
        Ins::ElseIf(vec![tok::call(None, s::PLAIN, &arg::block(&[arg::int(4)]))]),
        Ins::Return,
        Ins::Else,
        Ins::Call(
            None,
            s::AXIS_THEN_VALUE,
            Some(arg::block(&[arg::axis('Z'), arg::float(2.0)])),
        ),
        Ins::EndIf,
        Ins::End,
    ]);
    assert_eq!(
        text(&unit, &bytes, &NoNames),
        [
            "scriptname",
            "begin testblock",
            "set counter to counter 1 +",
            "if 0x000000AB 0.5 >",
            "0x000000AB.testplain",
            "elseif testplain(4)",
            "return",
            "else",
            "testaxis z 2",
            "endif",
            "end",
        ]
    );
}

#[test]
fn unknown_functions_enums_events_and_raw_pieces_print_by_their_numbers_and_bytes() {
    let unit = unit(vec![], vec![]);
    let bytes = assemble(&[
        Ins::Raw(0x0777, vec![0xAB, 0x01]),
        Ins::Raw(0x0778, vec![]),
        Ins::Call(None, s::UNLISTED, Some(arg::block(&[arg::int(1)]))),
        Ins::Call(
            None,
            s::CODE_THEN_VALUE,
            Some(arg::block(&[arg::code(300)])),
        ),
        Ins::Begin(77, None),
        Ins::End,
    ]);
    assert_eq!(
        text(&unit, &bytes, &NoNames),
        [
            "?0x0777 ab01",
            "?0x0778",
            "#0xff77 1",
            "testcode #300",
            "begin #77",
            "end",
        ]
    );
}

#[test]
fn begin_parameters_strings_and_messages_print_as_words() {
    let unit = unit(vec![], vec![RefSlot::Form(1)]);
    let mut message = arg::block(&[arg::string("Hello World")]);
    message.extend(arg::block_with_count(1, &[arg::int(3)]));
    message.extend(arg::bare_int(0));
    let mut with_time = arg::block(&[arg::string("snake_case")]);
    with_time.extend(arg::block_with_count(0, &[]));
    with_time.extend(arg::bare_int(6));
    let bytes = assemble(&[
        Ins::Begin(
            s::EVENT_WITH_PARAMS,
            Some(arg::block(&[arg::reference(1), arg::float(2.5)])),
        ),
        Ins::Call(None, s::MESSAGE, Some(message)),
        Ins::Call(None, s::MESSAGE, Some(with_time)),
        Ins::End,
    ]);
    assert_eq!(
        text(&unit, &bytes, &NoNames),
        [
            "begin testblockwithparams 0x00000001 2.5",
            "testmessage \"hello world\" 3",
            "testmessage snake_case 6",
            "end",
        ]
    );
}

#[test]
fn a_bad_expression_token_a_missing_reference_and_a_raw_argument_print_their_marks() {
    let unit = unit(vec![], vec![]);
    let bytes = assemble(&[
        Ins::Set(
            arg::local('f', 4),
            vec![tok::reference(9), tok::num("1.2.3")],
        ),
        Ins::Call(
            None,
            s::AXIS_THEN_VALUE,
            Some(arg::block(&[arg::axis('Q'), arg::float(1.0)])),
        ),
    ]);
    let lines = text(&unit, &bytes, &NoNames);
    assert_eq!(lines[0], "set f4 to #r9 ?20312e322e33");
    assert!(lines[1].starts_with("testaxis ?"), "{}", lines[1]);
}

struct Lookup;

impl Names<u32> for Lookup {
    fn remote_var(&self, _unit: &ScriptUnit<u32>, form: u32, index: u16) -> Option<String> {
        (form == 0xAB && index == 2).then(|| "Stage".to_owned())
    }
}

#[test]
fn another_scripts_variable_prints_by_its_name_when_the_lookup_has_it_and_by_letter_and_index_when_not()
 {
    covers(&[ids::formats::script_bytecode::CANONICAL_TEXT]);
    let unit = unit(
        vec![],
        vec![
            RefSlot::Form(0xAB),
            RefSlot::Local(5),
            RefSlot::Unmapped(0x77),
        ],
    );
    let bytes = assemble(&[
        Ins::Set(arg::remote(1, 's', 2), vec![tok::remote(1, 's', 3)]),
        Ins::Set(arg::remote(2, 'f', 1), vec![tok::remote(3, 's', 1)]),
        Ins::Set(arg::global(1), vec![tok::global(3)]),
    ]);
    assert_eq!(
        text(&unit, &bytes, &Lookup),
        [
            "set 0x000000AB.stage to 0x000000AB.s3",
            "set v5.f1 to ?0x00000077.s1",
            "set 0x000000AB to ?0x00000077",
        ]
    );
    assert_eq!(
        text(&unit, &bytes, &NoNames)[0],
        "set 0x000000AB.s2 to 0x000000AB.s3"
    );
}

#[test]
fn stray_markers_and_unmatched_pieces_print_as_themselves() {
    let unit = unit(vec![], vec![]);
    let bytes = assemble(&[
        Ins::ElseIf(vec![tok::num("1")]),
        Ins::Else,
        Ins::EndIf,
        Ins::ElseIf(vec![]),
    ]);
    assert_eq!(
        text(&unit, &bytes, &NoNames),
        ["elseif 1", "else", "endif", "elseif"]
    );
}

#[test]
fn numbers_print_as_the_shortest_decimal_without_an_exponent() {
    assert_eq!(number(3.0), "3");
    assert_eq!(number(-3.0), "-3");
    assert_eq!(number(0.5), "0.5");
    assert_eq!(number(19.5), "19.5");
    assert_eq!(number(1e15), "1000000000000000");
    assert_eq!(number(f64::INFINITY), "inf");
    assert_eq!(number(f64::NAN), "NaN");
    assert_eq!(number(-0.0), "0");
}

#[test]
fn a_word_is_lower_case_and_quoted_unless_it_is_letters_digits_and_underscores() {
    assert_eq!(word("Plain_Word1"), "plain_word1");
    assert_eq!(word("with space"), "\"with space\"");
    assert_eq!(word(""), "\"\"");
    assert_eq!(word("caf\u{e9}"), "\"caf\u{e9}\"");
}

#[test]
fn a_form_id_of_a_wider_type_prints_with_as_many_digits_as_it_has() {
    let unit = ScriptUnit {
        owner: UnitOwner::Script { form: 1_u64 },
        kind: ScriptKind::Object,
        header: Header::default(),
        variables: vec![],
        refs: vec![RefSlot::Form(0x10_0000_00AB_u64)],
        has_compiled: true,
        bytes: vec![],
        source: None,
    };
    let table = table();
    let bytes = assemble(&[Ins::Call(Some(1), s::PLAIN, None)]);
    let decoded = decode(&bytes, &table).expect("decodes");
    let lines = decompile(&unit, &decoded.program, &table, &NoNames);
    assert_eq!(lines, ["0x10000000AB.testplain"]);
}
