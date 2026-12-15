// Ported-From: nvforever/nvforever-script-decode
// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) the NVForever contributors; adapted for this repository (see notices/nvforever/).
//
// The shapes of the unit tests of NVForever 0.9.2 (crates/fnv-script/tests/decode.rs, nesting_limits.rs) built on the
// synthetic table of the testkit, with the cases of every branch and every limit added here.

use nvdata_testkit::script_blob::{Ins, arg, assemble, expr, synthetic as s, tok};
use nvdata_testkit::{covers, ids};

use super::*;
use crate::catalogue::Catalogue;
use crate::ir::{Arg, Arm, Block, Marker, Op, RefIndex, Stmt, Token, VarLetter, VarRef, VarSlot};
use crate::row::parse_group;

fn table() -> FunctionTable {
    let group = parse_group("test", s::GROUP_TOML).expect("the synthetic group reads");
    FunctionTable::from_catalogue(&Catalogue::from_groups(vec![group])).expect("a table")
}

fn run(bytes: &[u8]) -> Decoded {
    decode(bytes, &table()).expect("within the limits")
}

fn local(index: u16, letter: VarLetter) -> VarRef {
    VarRef {
        on: None,
        var: VarSlot::Local { index, letter },
    }
}

fn call_stmt(opcode: u16, args: Vec<Arg>) -> Stmt {
    Stmt::Call {
        call: Call {
            on: None,
            opcode,
            has_params: true,
            args,
        },
    }
}

fn kinds(report: &Report) -> Vec<IssueKind> {
    report.issues.iter().map(|issue| issue.kind).collect()
}

fn num(text: &str) -> Token {
    Token::Num {
        value: text.parse().expect("a number"),
        text: text.to_owned(),
    }
}

// ----------------------------------------------------------------------------------------------- statements

#[test]
fn an_empty_script_decodes_to_an_empty_program() {
    covers(&[ids::formats::script_bytecode::DECODE_STATEMENTS_AND_BLOCKS]);
    let decoded = run(&[]);
    assert_eq!(decoded.program, Program::default());
    assert_eq!(decoded.report, Report::default());
}

#[test]
fn a_script_name_and_a_block_with_a_return_decode_in_order() {
    covers(&[ids::formats::script_bytecode::DECODE_STATEMENTS_AND_BLOCKS]);
    let bytes = assemble(&[
        Ins::ScriptName,
        Ins::Begin(s::EVENT_PLAIN, None),
        Ins::Return,
        Ins::End,
    ]);
    let decoded = run(&bytes);
    assert!(decoded.program.script_name);
    assert_eq!(
        decoded.program.blocks,
        [Block {
            event: s::EVENT_PLAIN,
            params: None,
            body: vec![Stmt::Return],
        }]
    );
    assert_eq!(decoded.program.top, []);
    assert_eq!(decoded.report.statements, 4);
    assert_eq!(decoded.report.issues, []);
    assert_eq!(decoded.report.raw_total(), 0);
}

#[test]
fn a_second_or_a_late_script_name_is_kept_as_a_raw_statement() {
    let late = run(&assemble(&[Ins::Return, Ins::ScriptName]));
    assert!(!late.program.script_name);
    assert_eq!(
        late.program.top,
        [
            Stmt::Return,
            Stmt::Raw {
                opcode: op::SCRIPT_NAME,
                body: vec![]
            }
        ]
    );
    let twice = run(&assemble(&[Ins::ScriptName, Ins::ScriptName]));
    assert!(twice.program.script_name);
    assert_eq!(kinds(&twice.report), [IssueKind::MisplacedScriptName]);
    assert_eq!(twice.report.raw_statements, 1);
    assert_eq!(kinds(&late.report), [IssueKind::MisplacedScriptName]);
}

#[test]
fn statements_outside_blocks_are_the_top_of_the_program() {
    let decoded = run(&assemble(&[Ins::Return, Ins::Return]));
    assert_eq!(decoded.program.top, [Stmt::Return, Stmt::Return]);
    assert_eq!(decoded.program.blocks, []);
    assert_eq!(decoded.report.issues, []);
}

#[test]
fn a_block_after_top_statements_notes_how_many_came_before() {
    let decoded = run(&assemble(&[
        Ins::Return,
        Ins::Begin(s::EVENT_PLAIN, None),
        Ins::End,
    ]));
    assert_eq!(
        decoded.report.issues,
        [Issue {
            kind: IssueKind::StatementsOutsideBlocks,
            statement: 1,
            value: 1
        }]
    );
}

#[test]
fn the_parameters_of_a_begin_are_tagged_values() {
    covers(&[ids::formats::script_bytecode::DECODE_STATEMENTS_AND_BLOCKS]);
    let bytes = assemble(&[
        Ins::Begin(
            s::EVENT_WITH_PARAMS,
            Some(arg::block(&[arg::int(7), arg::reference(2)])),
        ),
        Ins::End,
    ]);
    let decoded = run(&bytes);
    assert_eq!(
        decoded.program.blocks[0].params,
        Some(vec![Arg::Int(7), Arg::Ref(RefIndex(2))])
    );
    assert_eq!(decoded.report.issues, []);
}

#[test]
fn a_begin_too_short_for_its_event_and_length_is_a_raw_statement() {
    let bytes = assemble(&[Ins::Raw(op::BEGIN, vec![1, 0, 0])]);
    let decoded = run(&bytes);
    assert_eq!(
        decoded.program.top,
        [Stmt::Raw {
            opcode: op::BEGIN,
            body: vec![1, 0, 0]
        }]
    );
    assert_eq!(kinds(&decoded.report), [IssueKind::RawStatement]);
    assert_eq!(decoded.report.issues[0].value, u32::from(op::BEGIN));
}

#[test]
fn a_stored_block_length_that_is_not_the_bytes_to_its_end_is_noted() {
    let bytes = assemble(&[
        Ins::BeginLen(s::EVENT_PLAIN, 99, None),
        Ins::Return,
        Ins::End,
    ]);
    let decoded = run(&bytes);
    assert_eq!(
        decoded.report.issues,
        [Issue {
            kind: IssueKind::BlockLengthMismatch,
            statement: 2,
            value: 99
        }]
    );
    assert_eq!(decoded.program.blocks[0].body, [Stmt::Return]);
}

#[test]
fn a_begin_inside_a_block_closes_the_first_block() {
    let bytes = assemble(&[
        Ins::Begin(1, None),
        Ins::Return,
        Ins::Begin(2, None),
        Ins::End,
    ]);
    let decoded = run(&bytes);
    assert_eq!(decoded.program.blocks.len(), 2);
    assert_eq!(decoded.program.blocks[0].event, 1);
    assert_eq!(decoded.program.blocks[0].body, [Stmt::Return]);
    assert_eq!(decoded.program.blocks[1].event, 2);
    assert_eq!(kinds(&decoded.report), [IssueKind::BeginInsideBlock]);
}

#[test]
fn an_if_open_at_a_begin_is_closed_into_the_top() {
    let bytes = assemble(&[
        Ins::If(vec![tok::num("1")]),
        Ins::Return,
        Ins::Begin(1, None),
        Ins::End,
    ]);
    let decoded = run(&bytes);
    assert_eq!(decoded.program.top.len(), 1);
    assert!(matches!(&decoded.program.top[0], Stmt::If { .. }));
    assert!(kinds(&decoded.report).contains(&IssueKind::IfOpenAtBegin));
    assert!(kinds(&decoded.report).contains(&IssueKind::StatementsOutsideBlocks));
}

#[test]
fn an_end_with_no_begin_is_a_raw_statement_in_place() {
    let decoded = run(&assemble(&[Ins::Return, Ins::End]));
    assert_eq!(
        decoded.program.top,
        [
            Stmt::Return,
            Stmt::Raw {
                opcode: op::END,
                body: vec![]
            }
        ]
    );
    assert_eq!(kinds(&decoded.report), [IssueKind::EndWithoutBegin]);
    assert_eq!(decoded.report.raw_statements, 1);
}

#[test]
fn a_block_with_no_end_and_an_open_if_are_closed_at_the_end_of_the_script() {
    let bytes = assemble(&[
        Ins::Begin(1, None),
        Ins::If(vec![tok::num("1")]),
        Ins::Return,
    ]);
    let decoded = run(&bytes);
    assert_eq!(decoded.program.blocks.len(), 1);
    assert!(matches!(
        &decoded.program.blocks[0].body[..],
        [Stmt::If { .. }]
    ));
    assert_eq!(kinds(&decoded.report), [IssueKind::UnterminatedBlock]);
}

#[test]
fn an_if_open_at_an_end_is_closed_into_its_block() {
    let bytes = assemble(&[Ins::Begin(1, None), Ins::If(vec![tok::num("1")]), Ins::End]);
    let decoded = run(&bytes);
    assert!(matches!(
        &decoded.program.blocks[0].body[..],
        [Stmt::If { .. }]
    ));
    assert!(kinds(&decoded.report).contains(&IssueKind::IfOpenAtEnd));
}

#[test]
fn an_if_with_no_endif_at_the_end_of_a_script_with_no_block_is_noted() {
    let decoded = run(&assemble(&[Ins::If(vec![tok::num("1")]), Ins::Return]));
    assert!(matches!(&decoded.program.top[..], [Stmt::If { .. }]));
    assert_eq!(kinds(&decoded.report), [IssueKind::UnterminatedIf]);
}

// -------------------------------------------------------------------------------------------------- if chains

#[test]
fn an_if_chain_is_rebuilt_with_its_arms_and_else_and_the_skip_counts_agree() {
    covers(&[ids::formats::script_bytecode::DECODE_STATEMENTS_AND_BLOCKS]);
    let bytes = assemble(&[
        Ins::If(vec![tok::num("1")]),
        Ins::Return,
        Ins::ElseIf(vec![tok::num("2")]),
        Ins::Return,
        Ins::Return,
        Ins::Else,
        Ins::Call(None, s::PLAIN, None),
        Ins::EndIf,
    ]);
    let decoded = run(&bytes);
    assert_eq!(decoded.report.issues, []);
    assert_eq!(decoded.program.top.len(), 1);
    let Stmt::If { arms, otherwise } = &decoded.program.top[0] else {
        panic!("an if statement");
    };
    assert_eq!(arms.len(), 2);
    assert_eq!(arms[0].body, [Stmt::Return]);
    assert_eq!(arms[1].body, [Stmt::Return, Stmt::Return]);
    assert_eq!(arms[1].cond, Expr(vec![num("2")]));
    assert_eq!(
        otherwise,
        &Some(vec![Stmt::Call {
            call: Call {
                on: None,
                opcode: s::PLAIN,
                has_params: false,
                args: vec![]
            }
        }])
    );
}

#[test]
fn nested_ifs_count_every_inner_statement_in_the_outer_skip() {
    let bytes = assemble(&[
        Ins::If(vec![tok::num("1")]),
        Ins::If(vec![tok::num("2")]),
        Ins::Return,
        Ins::EndIf,
        Ins::Else,
        Ins::Return,
        Ins::EndIf,
    ]);
    let decoded = run(&bytes);
    assert_eq!(decoded.report.issues, []);
    let Stmt::If { arms, otherwise } = &decoded.program.top[0] else {
        panic!("an if statement");
    };
    assert!(matches!(&arms[0].body[..], [Stmt::If { .. }]));
    assert_eq!(otherwise, &Some(vec![Stmt::Return]));
}

#[test]
fn a_skip_count_that_is_not_the_distance_to_the_next_marker_is_noted_with_the_stored_value() {
    let bytes = assemble(&[Ins::IfSkip(9, vec![tok::num("1")]), Ins::Return, Ins::EndIf]);
    let decoded = run(&bytes);
    assert_eq!(
        decoded.report.issues,
        [Issue {
            kind: IssueKind::SkipMismatch,
            statement: 0,
            value: 9
        }]
    );
    let bytes = assemble(&[
        Ins::If(vec![tok::num("1")]),
        Ins::ElseSkip(5),
        Ins::Return,
        Ins::EndIf,
    ]);
    let decoded = run(&bytes);
    assert_eq!(kinds(&decoded.report), [IssueKind::SkipMismatch]);
    assert_eq!(decoded.report.issues[0].statement, 1);
}

#[test]
fn an_elseif_or_else_after_the_else_stays_in_the_else_body_as_a_marker() {
    let bytes = assemble(&[
        Ins::If(vec![tok::num("1")]),
        Ins::Else,
        Ins::ElseIf(vec![tok::num("2")]),
        Ins::Else,
        Ins::EndIf,
    ]);
    let decoded = run(&bytes);
    let Stmt::If { otherwise, .. } = &decoded.program.top[0] else {
        panic!("an if statement");
    };
    let otherwise = otherwise.as_ref().expect("an else body");
    assert!(matches!(
        &otherwise[0],
        Stmt::Unmatched {
            marker: Marker::ElseIf,
            cond: Some(_),
            ..
        }
    ));
    assert!(matches!(
        &otherwise[1],
        Stmt::Unmatched {
            marker: Marker::Else,
            cond: None,
            ..
        }
    ));
    assert_eq!(
        kinds(&decoded.report),
        [IssueKind::ChainAfterElse, IssueKind::ChainAfterElse]
    );
}

#[test]
fn markers_with_no_if_open_are_kept_in_place_and_noted() {
    let bytes = assemble(&[Ins::ElseIf(vec![tok::num("1")]), Ins::Else, Ins::EndIf]);
    let decoded = run(&bytes);
    assert_eq!(decoded.program.top.len(), 3);
    assert!(matches!(
        &decoded.program.top[0],
        Stmt::Unmatched {
            marker: Marker::ElseIf,
            ..
        }
    ));
    assert!(matches!(
        &decoded.program.top[1],
        Stmt::Unmatched {
            marker: Marker::Else,
            skip: Some(0),
            ..
        }
    ));
    assert!(matches!(
        &decoded.program.top[2],
        Stmt::Unmatched {
            marker: Marker::EndIf,
            skip: None,
            cond: None
        }
    ));
    assert_eq!(
        kinds(&decoded.report),
        [
            IssueKind::UnmatchedElseIf,
            IssueKind::UnmatchedElse,
            IssueKind::UnmatchedEndIf
        ]
    );
}

#[test]
fn an_else_with_a_body_of_the_wrong_size_is_a_raw_statement() {
    let decoded = run(&assemble(&[Ins::Raw(op::ELSE, vec![0])]));
    assert_eq!(kinds(&decoded.report), [IssueKind::RawStatement]);
}

#[test]
fn walk_visits_every_statement_in_compiled_order() {
    let bytes = assemble(&[
        Ins::Return,
        Ins::Begin(1, None),
        Ins::If(vec![tok::num("1")]),
        Ins::Call(None, s::PLAIN, None),
        Ins::Else,
        Ins::Return,
        Ins::EndIf,
        Ins::End,
    ]);
    let decoded = run(&bytes);
    let mut seen = Vec::new();
    decoded.program.walk(&mut |stmt| {
        seen.push(match stmt {
            Stmt::Return => "return",
            Stmt::Call { .. } => "call",
            Stmt::If { .. } => "if",
            _ => "other",
        });
    });
    assert_eq!(seen, ["return", "if", "call", "return"]);
}

// ---------------------------------------------------------------------------------------------------------- set

#[test]
fn a_set_decodes_for_a_local_a_global_and_a_remote_target() {
    let bytes = assemble(&[
        Ins::Set(arg::local('s', 1), vec![tok::num("3")]),
        Ins::Set(arg::global(2), vec![tok::num("4")]),
        Ins::Set(arg::remote(1, 'f', 3), vec![tok::num("5")]),
    ]);
    let decoded = run(&bytes);
    assert_eq!(decoded.report.issues, []);
    let targets: Vec<VarRef> = decoded
        .program
        .top
        .iter()
        .map(|stmt| match stmt {
            Stmt::Set { target, .. } => *target,
            other => panic!("not a set: {other:?}"),
        })
        .collect();
    assert_eq!(
        targets,
        [
            local(1, VarLetter::Short),
            VarRef {
                on: None,
                var: VarSlot::Global {
                    global: RefIndex(2)
                }
            },
            VarRef {
                on: Some(RefIndex(1)),
                var: VarSlot::Local {
                    index: 3,
                    letter: VarLetter::Float
                }
            },
        ]
    );
}

#[test]
fn a_set_with_a_reference_prefix_is_a_set_and_any_other_prefixed_statement_is_raw() {
    let mut set = vec![0x1C, 0, 1, 0];
    let body = {
        let mut body = arg::local('s', 0);
        let e = expr(&[tok::num("1")]);
        body.extend_from_slice(&u16::try_from(e.len()).unwrap().to_le_bytes());
        body.extend_from_slice(&e);
        body
    };
    set.extend_from_slice(&op::SET.to_le_bytes());
    set.extend_from_slice(&u16::try_from(body.len()).unwrap().to_le_bytes());
    set.extend_from_slice(&body);
    let decoded = run(&set);
    assert!(matches!(&decoded.program.top[..], [Stmt::Set { .. }]));
    assert_eq!(decoded.report.issues, []);

    let mut prefixed = vec![0x1C, 0, 1, 0];
    prefixed.extend_from_slice(&[op::RETURN.to_le_bytes()[0], 0, 0, 0]);
    let decoded = run(&prefixed);
    assert_eq!(kinds(&decoded.report), [IssueKind::RawStatement]);
}

#[test]
fn a_set_with_a_bad_target_a_short_length_or_a_wrong_expression_length_is_raw() {
    // An unknown target tag.
    let bad_target = assemble(&[Ins::Raw(op::SET, vec![b'q', 0, 0, 0, 0])]);
    // A target and no expression length.
    let short = assemble(&[Ins::Raw(op::SET, arg::local('s', 0))]);
    // An expression length that is not what follows.
    let mut mismatch = arg::local('s', 0);
    mismatch.extend_from_slice(&9_u16.to_le_bytes());
    mismatch.extend_from_slice(&expr(&[tok::num("1")]));
    let mismatch = assemble(&[Ins::Raw(op::SET, mismatch)]);
    // A global target after a remote prefix is not a variable of another script.
    let remote_global = assemble(&[Ins::Raw(op::SET, vec![b'r', 1, 0, b'G', 1, 0, 0, 0])]);
    for bytes in [bad_target, short, mismatch, remote_global] {
        let decoded = run(&bytes);
        assert!(
            matches!(&decoded.program.top[..], [Stmt::Raw { opcode: 0x15, .. }]),
            "{:?}",
            decoded.program.top
        );
        assert_eq!(decoded.report.raw_statements, 1);
    }
}

#[test]
fn an_if_with_a_short_header_or_a_wrong_expression_length_is_raw() {
    let short = assemble(&[Ins::Raw(op::IF, vec![0, 0])]);
    let mut wrong = vec![0, 0];
    wrong.extend_from_slice(&7_u16.to_le_bytes());
    wrong.extend_from_slice(&expr(&[tok::num("1")]));
    let wrong = assemble(&[Ins::Raw(op::ELSEIF, wrong)]);
    for bytes in [short, wrong] {
        assert_eq!(kinds(&run(&bytes).report), [IssueKind::RawStatement]);
    }
}

#[test]
fn an_unknown_statement_opcode_below_the_functions_is_raw_with_its_body() {
    let decoded = run(&assemble(&[Ins::Raw(0x0777, vec![1, 2, 3])]));
    assert_eq!(
        decoded.program.top,
        [Stmt::Raw {
            opcode: 0x0777,
            body: vec![1, 2, 3]
        }]
    );
    assert_eq!(decoded.report.issues[0].value, 0x0777);
}

// ----------------------------------------------------------------------------------------------- truncation

#[test]
fn a_truncated_tail_becomes_one_raw_statement_holding_the_rest() {
    covers(&[ids::formats::script_bytecode::DECODE_STATEMENTS_AND_BLOCKS]);
    let mut bytes = assemble(&[Ins::Return]);
    let tail = [0x40, 0x10, 9, 0, 1, 2];
    bytes.extend_from_slice(&tail);
    let decoded = run(&bytes);
    assert_eq!(
        decoded.program.top,
        [
            Stmt::Return,
            Stmt::Raw {
                opcode: op::TRUNCATED,
                body: tail.to_vec()
            }
        ]
    );
    assert_eq!(decoded.report.statements, 2);
    assert_eq!(kinds(&decoded.report), [IssueKind::RawStatement]);
}

#[test]
fn a_header_cut_after_one_to_three_bytes_and_a_prefix_with_no_statement_are_truncated_tails() {
    for bytes in [
        vec![1_u8],
        vec![1, 2],
        vec![1, 2, 3],
        vec![0x1C, 0, 1, 0],
        vec![0x1C, 0, 1, 0, 0x10, 0x10],
    ] {
        let decoded = run(&bytes);
        assert_eq!(decoded.program.top.len(), 1, "{bytes:?}");
        assert!(matches!(
            &decoded.program.top[0],
            Stmt::Raw {
                opcode: op::TRUNCATED,
                ..
            }
        ));
    }
}

#[test]
fn a_body_longer_than_the_bytes_left_is_a_truncated_tail_including_the_prefix() {
    let bytes = vec![0x1C, 0, 1, 0, 0x16, 0x10, 5, 0, 1];
    let decoded = run(&bytes);
    assert_eq!(
        decoded.program.top,
        [Stmt::Raw {
            opcode: op::TRUNCATED,
            body: bytes
        }]
    );
}

// ----------------------------------------------------------------------------------------------- expressions

fn set_of(tokens: &[Vec<u8>]) -> Decoded {
    run(&assemble(&[Ins::Set(arg::local('s', 0), tokens.to_vec())]))
}

fn tokens_of(decoded: &Decoded) -> Vec<Token> {
    match &decoded.program.top[0] {
        Stmt::Set { expr, .. } => expr.0.clone(),
        other => panic!("not a set: {other:?}"),
    }
}

#[test]
fn an_expression_reads_numbers_operators_variables_references_and_calls() {
    covers(&[ids::formats::script_bytecode::DECODE_EXPRESSIONS]);
    let decoded = set_of(&[
        tok::num("19.50"),
        tok::num(".5"),
        tok::op("+"),
        tok::local('f', 2),
        tok::global(3),
        tok::remote(1, 's', 4),
        tok::reference(2),
        tok::call(Some(2), s::PLAIN, &[]),
        tok::op("~"),
    ]);
    assert_eq!(decoded.report.issues, []);
    assert_eq!(
        tokens_of(&decoded),
        vec![
            num("19.50"),
            num(".5"),
            Token::Op { op: Op::Add },
            Token::Var {
                var: local(2, VarLetter::Float)
            },
            Token::Var {
                var: VarRef {
                    on: None,
                    var: VarSlot::Global {
                        global: RefIndex(3)
                    }
                }
            },
            Token::Var {
                var: VarRef {
                    on: Some(RefIndex(1)),
                    var: VarSlot::Local {
                        index: 4,
                        letter: VarLetter::Short
                    }
                }
            },
            Token::Ref { r: RefIndex(2) },
            Token::Call {
                call: Call {
                    on: Some(RefIndex(2)),
                    opcode: s::PLAIN,
                    has_params: false,
                    args: vec![]
                }
            },
            Token::Op { op: Op::Neg },
        ]
    );
    assert_eq!(decoded.report.calls, 1);
}

#[test]
fn every_operator_reads_and_writes_its_symbol() {
    for symbol in [
        "==", "!=", "<", "<=", ">", ">=", "&&", "||", "+", "-", "*", "/", "%", "~",
    ] {
        let op = Op::parse(symbol).expect(symbol);
        assert_eq!(op.symbol(), symbol);
        assert_eq!(op.arity(), if symbol == "~" { 1 } else { 2 });
        let decoded = set_of(&[tok::num("1"), tok::op(symbol)]);
        assert_eq!(tokens_of(&decoded)[1], Token::Op { op });
    }
    assert_eq!(Op::parse("=>"), None);
}

#[test]
fn a_token_no_reading_explains_keeps_the_rest_of_the_expression_raw() {
    covers(&[ids::formats::script_bytecode::DECODE_EXPRESSIONS]);
    // `1.2.3` is no number; the rest, with its leading space, is kept.
    let decoded = set_of(&[tok::num("1"), tok::num("1.2.3"), tok::op("+")]);
    let tokens = tokens_of(&decoded);
    assert_eq!(tokens[0], num("1"));
    assert_eq!(
        tokens[1],
        Token::Raw {
            bytes: b" 1.2.3 +".to_vec()
        }
    );
    assert_eq!(tokens.len(), 2);
    assert_eq!(decoded.report.raw_tokens, 1);
    assert_eq!(kinds(&decoded.report), [IssueKind::RawToken]);
}

#[test]
fn a_token_without_its_space_a_cut_variable_and_a_bad_prefix_are_raw() {
    let cases: Vec<Vec<u8>> = vec![
        b"1".to_vec(),                      // no space before the token
        b" s\x01".to_vec(),                 // a variable cut after one byte
        b" r\x01\x00".to_vec(),             // a reference prefix and nothing after it
        b" r\x01\x00G\x01\x00".to_vec(),    // a global behind a prefix
        b" r\x01\x00Z\x01\x00".to_vec(),    // a reference value behind a prefix
        b" r\x01\x001".to_vec(),            // a number behind a prefix
        b" X\x01".to_vec(),                 // a call cut in its header
        b" X\x00\x10\x09\x00\x01".to_vec(), // a call whose block is cut
        b" \xff".to_vec(),                  // not text
        b" ".to_vec(),                      // a space and nothing
        b" f".to_vec(),                     // a letter with no index
    ];
    for bytes in cases {
        let mut body = arg::local('s', 0);
        body.extend_from_slice(&u16::try_from(bytes.len()).unwrap().to_le_bytes());
        body.extend_from_slice(&bytes);
        let decoded = run(&assemble(&[Ins::Raw(op::SET, body)]));
        assert_eq!(decoded.report.raw_tokens, 1, "{bytes:?}");
        let Stmt::Set { expr, .. } = &decoded.program.top[0] else {
            panic!("a set for {bytes:?}");
        };
        assert!(
            matches!(expr.0.last(), Some(Token::Raw { bytes: raw }) if *raw == bytes),
            "{bytes:?}: {expr:?}"
        );
    }
}

#[test]
fn a_very_long_digit_string_is_a_number_and_does_not_fail() {
    let digits = "9".repeat(400);
    let decoded = set_of(&[tok::num(&digits)]);
    assert!(matches!(&tokens_of(&decoded)[0], Token::Num { value, .. } if value.is_infinite()));
}

#[test]
fn a_condition_expression_is_read_in_an_if() {
    let bytes = assemble(&[
        Ins::If(vec![tok::local('s', 0), tok::num("1"), tok::op("==")]),
        Ins::EndIf,
    ]);
    let decoded = run(&bytes);
    let Stmt::If { arms, .. } = &decoded.program.top[0] else {
        panic!("an if");
    };
    assert_eq!(
        arms[0],
        Arm {
            cond: Expr(vec![
                Token::Var {
                    var: local(0, VarLetter::Short)
                },
                num("1"),
                Token::Op { op: Op::Eq }
            ]),
            body: vec![]
        }
    );
}

// ------------------------------------------------------------------------------------------- parameters

fn call_of(opcode: u16, block: Option<Vec<u8>>) -> (Decoded, Call) {
    let decoded = run(&assemble(&[Ins::Call(None, opcode, block)]));
    let Stmt::Call { call } = decoded.program.top[0].clone() else {
        panic!("a call");
    };
    (decoded, call)
}

#[test]
fn a_call_with_no_block_has_no_parameters_and_one_with_a_zero_count_has_a_block() {
    covers(&[ids::formats::script_bytecode::DECODE_PARAMETERS]);
    let (decoded, call) = call_of(s::PLAIN, None);
    assert!(!call.has_params);
    assert_eq!(call.args, []);
    assert_eq!(decoded.report.issues, []);
    let (_, call) = call_of(s::PLAIN, Some(arg::block(&[])));
    assert!(call.has_params);
    assert_eq!(call.args, []);
}

#[test]
fn tagged_values_read_every_kind_of_argument() {
    covers(&[ids::formats::script_bytecode::DECODE_PARAMETERS]);
    let block = arg::block(&[
        arg::int(-5),
        arg::float(2.5),
        arg::reference(3),
        arg::global(4),
        arg::local('s', 1),
        arg::local('f', 2),
        arg::remote(1, 'f', 6),
    ]);
    let (decoded, call) = call_of(s::PLAIN, Some(block));
    assert_eq!(decoded.report.issues, []);
    assert_eq!(
        call.args,
        vec![
            Arg::Int(-5),
            Arg::Float(2.5),
            Arg::Ref(RefIndex(3)),
            Arg::Var(VarRef {
                on: None,
                var: VarSlot::Global {
                    global: RefIndex(4)
                }
            }),
            Arg::Var(local(1, VarLetter::Short)),
            Arg::Var(local(2, VarLetter::Float)),
            Arg::Var(VarRef {
                on: Some(RefIndex(1)),
                var: VarSlot::Local {
                    index: 6,
                    letter: VarLetter::Float
                }
            }),
        ]
    );
}

#[test]
fn the_encodings_of_the_table_decide_how_axis_code_and_string_parameters_read() {
    covers(&[ids::formats::script_bytecode::DECODE_PARAMETERS]);
    let (_, call) = call_of(
        s::AXIS_THEN_VALUE,
        Some(arg::block(&[arg::axis('Y'), arg::float(1.5)])),
    );
    assert_eq!(call.args, [Arg::Axis('Y'), Arg::Float(1.5)]);
    let (_, call) = call_of(
        s::CODE_THEN_VALUE,
        Some(arg::block(&[arg::code(300), arg::int(1)])),
    );
    assert_eq!(call.args, [Arg::Enum(300), Arg::Int(1)]);
    // The second parameter is optional in the row, and absent from the count.
    let (decoded, call) = call_of(s::CODE_THEN_VALUE, Some(arg::block(&[arg::code(7)])));
    assert_eq!(call.args, [Arg::Enum(7)]);
    assert_eq!(decoded.report.issues, []);
    // Windows-1252: 0xE9 is a letter, not an invalid UTF-8 byte.
    let (_, call) = call_of(
        s::STRING_THEN_VALUE,
        Some(arg::block(&[vec![2, 0, b'a', 0xE9], arg::int(0)])),
    );
    assert_eq!(call.args, [Arg::String("a\u{e9}".into()), Arg::Int(0)]);
}

#[test]
fn an_axis_other_than_x_y_or_z_falls_back_to_a_raw_tail() {
    let (decoded, call) = call_of(
        s::AXIS_THEN_VALUE,
        Some(arg::block(&[arg::axis('Q'), arg::float(1.5)])),
    );
    assert_eq!(call.args.len(), 1);
    assert!(matches!(&call.args[0], Arg::Raw(bytes) if bytes[0] == b'Q'));
    assert_eq!(decoded.report.raw_args, 1);
    assert_eq!(kinds(&decoded.report), [IssueKind::RawParams]);
    assert_eq!(decoded.report.issues[0].value, 2);
}

#[test]
fn a_string_longer_than_its_bytes_falls_back_to_a_raw_tail() {
    let (decoded, call) = call_of(
        s::STRING_THEN_VALUE,
        Some(arg::block(&[vec![9, 0, b'a'], arg::int(0)])),
    );
    assert!(matches!(&call.args[..], [Arg::Raw(_)]));
    assert_eq!(decoded.report.raw_args, 1);
}

#[test]
fn a_message_reads_its_format_variables_and_its_bare_integer() {
    covers(&[ids::formats::script_bytecode::DECODE_PARAMETERS]);
    let mut block = arg::block(&[arg::string("m")]);
    block.extend(arg::block_with_count(
        2,
        &[arg::local('s', 1), arg::remote(1, 's', 2)],
    ));
    block.extend(arg::bare_int(9));
    let (decoded, call) = call_of(s::MESSAGE, Some(block));
    assert_eq!(decoded.report.issues, []);
    assert_eq!(
        call.args,
        vec![
            Arg::String("m".into()),
            Arg::FormatVars(vec![
                Arg::Var(local(1, VarLetter::Short)),
                Arg::Var(VarRef {
                    on: Some(RefIndex(1)),
                    var: VarSlot::Local {
                        index: 2,
                        letter: VarLetter::Short
                    }
                })
            ]),
            Arg::Int32(9),
        ]
    );
}

#[test]
fn a_message_with_a_bare_reference_among_its_variables_reads_it_as_a_reference() {
    let mut block = arg::block(&[arg::string("m")]);
    block.extend(arg::block_with_count(1, &[arg::reference(2)]));
    block.extend(arg::bare_int(0));
    let (decoded, call) = call_of(s::MESSAGE, Some(block));
    assert_eq!(decoded.report.issues, []);
    assert_eq!(call.args[1], Arg::FormatVars(vec![Arg::Ref(RefIndex(2))]));
}

#[test]
fn a_message_whose_trailer_is_cut_falls_back_to_a_raw_tail() {
    // The format variable count is there, the integer is not; and a count with too few values.
    let mut cut_int = arg::block(&[arg::string("m")]);
    cut_int.extend(arg::block_with_count(0, &[]));
    let mut cut_vars = arg::block(&[arg::string("m")]);
    cut_vars.extend(arg::block_with_count(3, &[arg::int(1)]));
    let mut no_count = arg::block(&[arg::string("m")]);
    no_count.push(0);
    for block in [cut_int, cut_vars, no_count] {
        let (decoded, _) = call_of(s::MESSAGE, Some(block));
        assert_eq!(decoded.report.raw_args, 1);
        assert_eq!(kinds(&decoded.report), [IssueKind::RawParams]);
    }
}

#[test]
fn a_huge_format_variable_count_costs_nothing_beyond_the_bytes() {
    let mut block = arg::block(&[arg::string("m")]);
    block.extend_from_slice(&65_535_u16.to_le_bytes());
    let (decoded, call) = call_of(s::MESSAGE, Some(block));
    assert_eq!(decoded.report.raw_args, 1);
    assert!(matches!(call.args.last(), Some(Arg::Raw(_))));
}

#[test]
fn an_ambiguous_reference_and_letter_reads_as_one_remote_variable_when_the_count_says_so() {
    covers(&[ids::formats::script_bytecode::DECODE_PARAMETERS]);
    // `r 1 s 2`: one remote variable (count 1), or a reference and a local (count 2).
    let one = arg::block_with_count(1, &[arg::remote(1, 's', 2)]);
    let (_, call) = call_of(s::PLAIN, Some(one));
    assert_eq!(
        call.args,
        [Arg::Var(VarRef {
            on: Some(RefIndex(1)),
            var: VarSlot::Local {
                index: 2,
                letter: VarLetter::Short
            }
        })]
    );
    let two = arg::block_with_count(2, &[arg::remote(1, 's', 2)]);
    let (decoded, call) = call_of(s::PLAIN, Some(two));
    assert_eq!(
        call.args,
        [Arg::Ref(RefIndex(1)), Arg::Var(local(2, VarLetter::Short))]
    );
    assert_eq!(decoded.report.issues, []);
}

#[test]
fn many_ambiguous_spots_that_never_come_out_exact_are_cheap_and_fall_back_raw() {
    covers(&[ids::formats::script_bytecode::DECODE_LIMITS]);
    // 100 spots, a count that no reading satisfies (at most 200 parameters can be read): the memory of failed states keeps the search from
    // trying every combination.
    let parts: Vec<Vec<u8>> = (0..100).map(|_| arg::remote(1, 's', 2)).collect();
    let block = arg::block_with_count(250, &parts);
    let (decoded, _) = call_of(s::PLAIN, Some(block));
    assert_eq!(decoded.report.raw_args, 1);
}

#[test]
fn a_block_too_short_for_its_count_is_one_raw_argument() {
    let (decoded, call) = call_of(s::PLAIN, Some(vec![1]));
    assert_eq!(call.args, [Arg::Raw(vec![1])]);
    assert!(call.has_params);
    assert_eq!(
        decoded.report.issues,
        [Issue {
            kind: IssueKind::RawParams,
            statement: 0,
            value: 0
        }]
    );
}

#[test]
fn a_count_with_bytes_left_over_or_missing_reads_greedily_then_raw() {
    // Count 1, two values: the first reads, the rest is raw.
    let block = arg::block_with_count(1, &[arg::int(1), arg::int(2)]);
    let (decoded, call) = call_of(s::PLAIN, Some(block));
    assert_eq!(call.args.len(), 2);
    assert_eq!(call.args[0], Arg::Int(1));
    assert!(matches!(&call.args[1], Arg::Raw(bytes) if bytes.len() == 5));
    assert_eq!(decoded.report.issues[0].value, 1);
    // Count 3, one value: the value reads and the raw tail is empty.
    let block = arg::block_with_count(3, &[arg::int(1)]);
    let (_, call) = call_of(s::PLAIN, Some(block));
    assert_eq!(call.args, [Arg::Int(1), Arg::Raw(vec![])]);
}

#[test]
fn an_opcode_the_table_does_not_hold_is_noted_and_its_tagged_parameters_still_decode() {
    covers(&[ids::formats::script_bytecode::DECODE_PARAMETERS]);
    let (decoded, call) = call_of(s::UNLISTED, Some(arg::block(&[arg::int(4)])));
    assert_eq!(call.args, [Arg::Int(4)]);
    assert_eq!(
        decoded.report.issues,
        [Issue {
            kind: IssueKind::UnknownOpcode,
            statement: 0,
            value: u32::from(s::UNLISTED)
        }]
    );
    assert_eq!(decoded.report.calls, 1);
}

#[test]
fn an_empty_table_decodes_every_call_with_tagged_values_and_counts_the_opcodes() {
    let bytes = assemble(&[
        Ins::Call(None, s::PLAIN, Some(arg::block(&[arg::int(1)]))),
        Ins::Call(
            Some(1),
            s::AXIS_THEN_VALUE,
            Some(arg::block(&[arg::axis('X'), arg::float(1.0)])),
        ),
    ]);
    let decoded = decode(&bytes, &FunctionTable::empty()).expect("decodes");
    assert_eq!(decoded.report.count(IssueKind::UnknownOpcode), 2);
    // The axis letter is no tagged value: that call is kept raw.
    assert_eq!(decoded.report.raw_args, 1);
}

#[test]
fn a_call_with_a_reference_prefix_runs_on_that_reference() {
    let decoded = run(&assemble(&[Ins::Call(Some(3), s::PLAIN, None)]));
    let Stmt::Call { call } = &decoded.program.top[0] else {
        panic!("a call");
    };
    assert_eq!(call.on, Some(RefIndex(3)));
    assert_eq!(decoded.report.statements, 1);
}

// -------------------------------------------------------------------------------------------------- limits

#[test]
fn a_script_longer_than_the_limit_is_refused_and_one_at_the_limit_is_not() {
    covers(&[ids::formats::script_bytecode::DECODE_LIMITS]);
    let bytes = assemble(&[Ins::Return, Ins::Return]);
    let limits = Limits {
        max_bytes: bytes.len(),
        ..Limits::DEFAULT
    };
    assert!(decode_with(&bytes, &table(), &limits).is_ok());
    let tight = Limits {
        max_bytes: bytes.len() - 1,
        ..Limits::DEFAULT
    };
    let error = decode_with(&bytes, &table(), &tight).expect_err("too long");
    assert_eq!(
        error,
        DecodeError::TooLong {
            len: bytes.len(),
            limit: bytes.len() - 1
        }
    );
    assert!(error.to_string().contains("limit"));
    assert_eq!(Limits::default(), Limits::DEFAULT);
    assert_eq!(Limits::DEFAULT.max_nesting, 128);
}

fn nested(depth: usize) -> Vec<u8> {
    let mut list = Vec::new();
    for _ in 0..depth {
        list.push(Ins::If(vec![tok::num("1")]));
    }
    list.push(Ins::Return);
    for _ in 0..depth {
        list.push(Ins::EndIf);
    }
    assemble(&list)
}

fn depth_of(stmts: &[Stmt]) -> usize {
    match stmts.first() {
        Some(Stmt::If { arms, .. }) => 1 + depth_of(&arms[0].body),
        _ => 0,
    }
}

#[test]
fn nesting_at_the_limit_decodes_in_full() {
    covers(&[ids::formats::script_bytecode::DECODE_LIMITS]);
    let limits = Limits {
        max_nesting: 8,
        ..Limits::DEFAULT
    };
    let decoded = decode_with(&nested(8), &table(), &limits).expect("decodes");
    assert_eq!(depth_of(&decoded.program.top), 8);
    assert_eq!(decoded.report.issues, []);
}

#[test]
fn nesting_past_the_limit_leaves_the_inner_blocks_out_as_one_raw_statement() {
    covers(&[ids::formats::script_bytecode::DECODE_LIMITS]);
    let limits = Limits {
        max_nesting: 8,
        ..Limits::DEFAULT
    };
    let decoded = decode_with(&nested(9), &table(), &limits).expect("decodes");
    assert_eq!(depth_of(&decoded.program.top), 8);
    assert_eq!(
        decoded.report.issues,
        [Issue {
            kind: IssueKind::NestedTooDeep,
            statement: 8,
            value: 8
        }]
    );
    assert_eq!(decoded.report.raw_statements, 1);
    // Eight levels hold the raw statement the ninth became.
    let mut stmts = &decoded.program.top;
    for _ in 0..8 {
        let Stmt::If { arms, .. } = &stmts[0] else {
            panic!("an if");
        };
        stmts = &arms[0].body;
    }
    assert_eq!(
        stmts,
        &[Stmt::Raw {
            opcode: op::IF,
            body: vec![]
        }]
    );
}

#[test]
fn what_follows_a_skipped_block_decodes_again_after_its_close() {
    let limits = Limits {
        max_nesting: 1,
        ..Limits::DEFAULT
    };
    let bytes = assemble(&[
        Ins::If(vec![tok::num("1")]),
        Ins::If(vec![tok::num("2")]),
        Ins::If(vec![tok::num("3")]),
        Ins::Return,
        Ins::Call(None, s::PLAIN, None),
        Ins::EndIf,
        Ins::EndIf,
        Ins::Return,
        Ins::EndIf,
        Ins::Return,
    ]);
    let decoded = decode_with(&bytes, &table(), &limits).expect("decodes");
    // The outer if holds the raw statement of the second; its inner statements and its closes are gone; the
    // statements after the outer close are at the top.
    assert_eq!(decoded.program.top.len(), 2);
    let Stmt::If { arms, .. } = &decoded.program.top[0] else {
        panic!("an if");
    };
    assert!(matches!(
        &arms[0].body[..],
        [Stmt::Raw { opcode: 0x16, .. }, Stmt::Return]
    ));
    assert_eq!(decoded.program.top[1], Stmt::Return);
}

#[test]
fn a_block_edge_ends_what_was_left_out() {
    let limits = Limits {
        max_nesting: 1,
        ..Limits::DEFAULT
    };
    let bytes = assemble(&[
        Ins::If(vec![tok::num("1")]),
        Ins::If(vec![tok::num("2")]),
        Ins::Return,
        Ins::End,
        Ins::Begin(2, None),
        Ins::Return,
        Ins::End,
    ]);
    let decoded = decode_with(&bytes, &table(), &limits).expect("decodes");
    assert_eq!(decoded.program.blocks.len(), 1);
    assert_eq!(decoded.program.blocks[0].event, 2);
    assert_eq!(decoded.program.blocks[0].body, [Stmt::Return]);
}

#[test]
fn a_deep_nest_of_many_thousand_levels_decodes_without_overflowing_the_stack() {
    covers(&[ids::formats::script_bytecode::DECODE_LIMITS]);
    // Run on the small stack a test thread has: the tree is as deep as the limit and no deeper.
    let decoded = run(&nested(5_000));
    assert_eq!(depth_of(&decoded.program.top), MAX_NESTING);
    assert_eq!(decoded.report.count(IssueKind::NestedTooDeep), 1);
    drop(decoded);
}

#[test]
fn a_call_that_declares_more_parameters_than_the_limit_is_kept_raw() {
    covers(&[ids::formats::script_bytecode::DECODE_LIMITS]);
    let limits = Limits {
        max_params: 2,
        ..Limits::DEFAULT
    };
    let three = arg::block(&[arg::int(1), arg::int(2), arg::int(3)]);
    let bytes = assemble(&[Ins::Call(None, s::PLAIN, Some(three.clone()))]);
    let decoded = decode_with(&bytes, &table(), &limits).expect("decodes");
    let Stmt::Call { call } = &decoded.program.top[0] else {
        panic!("a call");
    };
    assert_eq!(call.args, [Arg::Raw(three)]);
    assert_eq!(
        decoded.report.issues,
        [Issue {
            kind: IssueKind::TooManyParams,
            statement: 0,
            value: 3
        }]
    );
    // Two parameters are at the limit.
    let two = arg::block(&[arg::int(1), arg::int(2)]);
    let bytes = assemble(&[Ins::Call(None, s::PLAIN, Some(two))]);
    assert_eq!(
        decode_with(&bytes, &table(), &limits)
            .expect("decodes")
            .report
            .issues,
        []
    );
}

#[test]
fn a_count_of_sixty_five_thousand_is_over_the_default_limit_and_costs_one_raw_argument() {
    let block = 65_535_u16.to_le_bytes().to_vec();
    let (decoded, call) = call_of(s::PLAIN, Some(block.clone()));
    assert_eq!(call.args, [Arg::Raw(block)]);
    assert_eq!(decoded.report.issues[0].kind, IssueKind::TooManyParams);
    assert_eq!(decoded.report.issues[0].value, 65_535);
}

// ------------------------------------------------------------------------------------------------- reports

#[test]
fn issue_kinds_have_distinct_names_and_the_list_is_complete() {
    covers(&[ids::formats::script_bytecode::DECODE_STATEMENTS_AND_BLOCKS]);
    let mut names: Vec<&str> = IssueKind::ALL.iter().map(|kind| kind.name()).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), IssueKind::ALL.len());
    let mut sorted = IssueKind::ALL;
    sorted.sort();
    assert_eq!(
        sorted,
        IssueKind::ALL,
        "ALL is in the order of the enumeration"
    );
}

#[test]
fn the_report_counts_statements_calls_and_raw_pieces() {
    let bytes = assemble(&[
        Ins::Call(None, s::PLAIN, None),
        Ins::Raw(0x0777, vec![]),
        Ins::Set(
            arg::local('s', 0),
            vec![tok::call(None, s::PLAIN, &[]), tok::num("1.2.3")],
        ),
    ]);
    let decoded = run(&bytes);
    assert_eq!(decoded.report.statements, 3);
    assert_eq!(decoded.report.calls, 2);
    assert_eq!(decoded.report.raw_statements, 1);
    assert_eq!(decoded.report.raw_tokens, 1);
    assert_eq!(decoded.report.raw_total(), 2);
    assert_eq!(decoded.report.count(IssueKind::RawStatement), 1);
}

#[test]
fn call_statements_help_build_expected_trees() {
    // The helper used above agrees with a decode of a two-parameter call.
    let (_, call) = call_of(s::PLAIN, Some(arg::block(&[arg::int(1), arg::int(2)])));
    assert_eq!(
        Stmt::Call { call },
        call_stmt(s::PLAIN, vec![Arg::Int(1), Arg::Int(2)])
    );
}
