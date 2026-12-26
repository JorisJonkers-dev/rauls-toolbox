// SPDX-License-Identifier: GPL-3.0-only

//! The program of a text is the one that the decoder gives for the bytes of the same script.

use nvdata_script::decode::decode;
use nvdata_script::decompile::{NoNames, decompile};
use nvdata_script::ir::{Program, Stmt};
use nvdata_script::table::FunctionTable;
use nvdata_script::unit::{RefSlot, ScriptKind, UnitOwner, VarDecl, VarType};
use nvdata_script::{Catalogue, ValueType};
use nvdata_testkit::script_blob::{Ins, arg, assemble, tok};

use super::made_up::*;
use crate::{Compiler, NoNumbers, Numbers, OwnNumbers, Shape, What};

/// What the decoder reads from the bytes. It can explain all of them.
fn decoded(script: &[Ins]) -> Program {
    let table = FunctionTable::from_catalogue(&catalogue()).expect("a table");
    let decoded = decode(&assemble(script), &table).expect("a program");
    assert_eq!(decoded.report.issues, []);
    decoded.program
}

/// A call of a function with parameters.
fn call(on: Option<u16>, opcode: u16, parts: &[Vec<u8>]) -> Ins {
    Ins::Call(on, opcode, Some(arg::block(parts)))
}

const EVERY_STATEMENT: &str = "
        ScriptName Lamp

        int iTurns
        float fForce
        ref rThing

        Begin MadeUpTick
            set iTurns to iTurns + 1
            set fForce to 0.5 * ( iTurns - 2 ) ; half of the rest
            set rThing to Lever
            set Errand.Step to 3
            set Days to Days + 1
            if iTurns > 10 && Ring == 0
                Ring
                rThing.Push 2
                Lever.Push fForce
            elseif rThing
                return
            else
                Say \"Too few\", 3
                Turn z -90
                Place rThing
                Place Door 1 -2.5
            endif
        End

        Begin MadeUpMeet player
            if Weigh Lever 2 >= Errand.Helper
                Weigh Door
            endif
        End";

#[test]
fn a_script_with_every_statement() {
    let compiled = sound(EVERY_STATEMENT);
    let bytes = [
        Ins::ScriptName,
        Ins::Begin(TICK, None),
        Ins::Set(
            arg::local('s', 1),
            vec![tok::local('s', 1), tok::num("1"), tok::op("+")],
        ),
        Ins::Set(
            arg::local('f', 2),
            vec![
                tok::num("0.5"),
                tok::local('s', 1),
                tok::num("2"),
                tok::op("-"),
                tok::op("*"),
            ],
        ),
        Ins::Set(arg::local('f', 3), vec![tok::reference(1)]),
        Ins::Set(arg::remote(2, 's', 1), vec![tok::num("3")]),
        Ins::Set(
            arg::global(3),
            vec![tok::global(3), tok::num("1"), tok::op("+")],
        ),
        Ins::If(vec![
            tok::local('s', 1),
            tok::num("10"),
            tok::op(">"),
            tok::call(None, RING, &[]),
            tok::num("0"),
            tok::op("=="),
            tok::op("&&"),
        ]),
        Ins::Call(None, RING, None),
        call(Some(4), PUSH, &[arg::float(2.0)]),
        call(Some(1), PUSH, &[arg::local('f', 2)]),
        Ins::ElseIf(vec![tok::local('f', 3)]),
        Ins::Return,
        Ins::Else,
        call(None, SAY, &[arg::string("Too few"), arg::int(3)]),
        call(None, TURN, &[arg::axis('Z'), arg::float(-90.0)]),
        call(None, PLACE, &[arg::reference(4)]),
        call(
            None,
            PLACE,
            &[arg::reference(5), arg::float(1.0), arg::float(-2.5)],
        ),
        Ins::EndIf,
        Ins::End,
        Ins::Begin(MEET, Some(arg::block(&[arg::reference(6)]))),
        Ins::If(vec![
            tok::call(None, WEIGH, &arg::block(&[arg::reference(1), arg::int(2)])),
            tok::remote(2, 'f', 2),
            tok::op(">="),
        ]),
        call(None, WEIGH, &[arg::reference(5)]),
        Ins::EndIf,
        Ins::End,
    ];
    assert_eq!(compiled.program, decoded(&bytes));
    assert_eq!(compiled.name.as_deref(), Some("Lamp"));
    let variable = |index, name: &str, ty| VarDecl {
        index,
        name: name.to_owned(),
        ty,
    };
    assert_eq!(
        compiled.variables,
        [
            variable(1, "iTurns", VarType::Integer),
            variable(2, "fForce", VarType::FloatOrRef),
            variable(3, "rThing", VarType::FloatOrRef),
        ]
    );
    assert_eq!(
        compiled.refs,
        [
            RefSlot::Form(LEVER),
            RefSlot::Form(ERRAND),
            RefSlot::Form(DAYS),
            RefSlot::Local(3),
            RefSlot::Form(DOOR),
            RefSlot::Form(0x14),
        ]
    );
    assert_eq!(compiled.notes, []);
}

#[test]
fn a_result_script() {
    let text = "if Days > 3\nLever.Push 1\nendif\nReturn";
    let compiled = compile_as(text, Shape::Result).expect("a program");
    let bytes = [
        Ins::If(vec![tok::global(1), tok::num("3"), tok::op(">")]),
        call(Some(2), PUSH, &[arg::float(1.0)]),
        Ins::EndIf,
        Ins::Return,
    ];
    assert_eq!(compiled.program, decoded(&bytes));
    assert_eq!(compiled.name, None);
}

#[test]
fn numbers_below_zero_calls_on_a_reference_and_words_of_a_list() {
    let text = "scn Lamp\nref rThing\nBegin MadeUpTick\n\
        if rThing.Bearing X * -1 < player.Skill Juggling\nEcho -5\nEcho .5\nendif\nEnd";
    let bytes = [
        Ins::ScriptName,
        Ins::Begin(TICK, None),
        Ins::If(vec![
            tok::call(Some(1), BEARING, &arg::block(&[arg::axis('X')])),
            tok::num("1"),
            tok::op("~"),
            tok::op("*"),
            tok::call(Some(2), SKILL, &arg::block(&[arg::code(77)])),
            tok::op("<"),
        ]),
        call(None, ECHO, &[arg::int(-5)]),
        call(None, ECHO, &[arg::float(0.5)]),
        Ins::EndIf,
        Ins::End,
    ];
    assert_eq!(sound(text).program, decoded(&bytes));
}

#[test]
fn capitals_spaces_commas_comments_and_line_ends_change_nothing() {
    let text = "scn Lamp\nint a\nBegin MadeUpTick\nset a to (a+1)*2\nif a==1&&Days\n\
        player.Place Door 1 2\nelse\nTurn X 5\nendif\nEnd";
    let same = "SCRIPTNAME  Lamp ; a name\r\r\n\tInt A\r\nBEGIN\tmadeuptick\r\n\
        SET A TO ( A + 1 ) * 2 ;\r\nIF(A == 1 && DAYS)\r\nPLAYER.PLACE,DOOR , 1,2\r\n\
        ELSE;\r\nturn x,5\r\nENDIF\r\nEND ; Begin";
    let (one, other) = (sound(text), sound(same));
    assert_eq!(one.program, other.program);
    assert_eq!(one.refs, other.refs);
}

#[test]
fn an_alias_calls_the_same_function() {
    let script = |name: &str| format!("scn Lamp\nBegin MadeUpTick\n{name} Lever\nEnd");
    assert_eq!(
        sound(&script("Weigh")).program,
        sound(&script("WGH")).program
    );
}

#[test]
fn what_shows_a_compiled_script_shows_a_text_too() {
    let compiled = sound(
        "scn Lamp\nint iTurns\nBegin MadeUpTick\nset iTurns to iTurns + 1\nLever.Push 2\nEnd",
    );
    let table = FunctionTable::from_catalogue(&catalogue()).expect("a table");
    let unit = compiled.unit(UnitOwner::Script { form: 1 }, ScriptKind::Object);
    assert_eq!(
        decompile(&unit, &compiled.program, &table, &NoNames),
        [
            "scriptname",
            "begin madeuptick",
            "set iturns to iturns 1 +",
            "0x00000100.push 2",
            "end",
        ]
    );
    assert_eq!((unit.header.ref_count, unit.header.variable_count), (1, 1));
}

#[test]
fn a_block_type_has_the_number_of_its_row_or_of_the_caller() {
    let script = "scn Lamp\nBegin OnAdd player\nUnnumbered\nEnd";
    let program = sound(script).program;
    assert!(crate::OWN_NUMBERS.contains(&program.blocks[0].event));
    let catalogue = catalogue();
    let compiler = Compiler::new(&catalogue, &World, &NoNumbers);
    let shape = Shape::Script(ScriptKind::Object);
    let problems = compiler.compile(script, shape).expect_err("no numbers");
    assert_eq!(
        lines(&problems),
        [
            "line 2, `OnAdd`: not known: the number that stands for this block type in a program",
            "line 3, `Unnumbered`: not known: the number that stands for this function in a program",
        ]
    );
}

/// The real catalogue: every row is called with a parameter of each kind that it states.
#[test]
fn every_row_of_the_catalogue_can_be_called_or_belongs_to_the_extended_language() {
    let catalogue = Catalogue::builtin().expect("the catalogue");
    let numbers = OwnNumbers::new(&catalogue);
    let compiler = Compiler::new(&catalogue, &World, &numbers);
    let mut called = 0;
    for row in catalogue.functions() {
        let mut plain = row.rest.is_none();
        let mut text = row.name.clone();
        for param in &row.params {
            text.push_str(match param.ty {
                ValueType::Int | ValueType::ModIndex => " 3",
                ValueType::Float => ", 2.5",
                ValueType::Form => " Lever",
                ValueType::Text => " \"made up\"",
                _ => {
                    plain = false;
                    " 1"
                }
            });
        }
        let result = compiler.compile(&text, Shape::Result);
        if !plain {
            let problems = result.expect_err(&text);
            assert_eq!(problems.len(), 1, "{text}");
            assert_eq!(problems[0].what, What::Extended, "{text}");
            continue;
        }
        let program = match result {
            Ok(done) => done.program,
            Err(problems) => panic!("{text}: {problems:?}"),
        };
        let [Stmt::Call { call }] = &program.top[..] else {
            panic!("{text}: one call");
        };
        // The rows that show the form of the catalogue have a number, and no real row has one.
        let number = row.opcode.or_else(|| numbers.function(row).map(u32::from));
        assert_eq!(Some(call.opcode.into()), number, "{text}");
        assert_eq!(call.args.len(), row.params.len(), "{text}");
        called += 1;
    }
    assert!(called > 100, "{called}");
}
