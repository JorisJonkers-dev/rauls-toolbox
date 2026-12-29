// SPDX-License-Identifier: GPL-3.0-only

use std::fmt::Write as _;

use nvdata_testkit::script_blob::{Ins, arg, assemble, random_script, tok};
use proptest::prelude::*;

use super::fit::{calls, fit, steps};
use super::words::Text;
use super::*;
use crate::catalogue::Catalogue;
use crate::decode::decode;
use crate::ir::{Arg, Call, Expr, Token, VarRef, VarSlot};
use crate::names::Names;
use crate::row::parse_group;
use crate::table::FunctionTable;
use crate::unit::{VarDecl, VarType};

mod count;
mod places;

const FAMILIES: &str = r#"
[[family]]
id = "first"
title = "What comes first"
wiki = []

[[family]]
id = "second"
title = "What comes second"
wiki = []
"#;

const GAME_FILE: &str = r#"
origin = "vanilla"
title = "The game"
pages = "https://docs.example.org/"
functions = [
    { name = "MadeUpAsk", family = "second" },
    { name = "MadeUpGive", family = "first" },
    { name = "MadeUpMove", family = "first" },
    { name = "GetDistance", family = "first" },
]
"#;

const EXTENDER_FILE: &str = r#"
origin = "xnvse"
title = "The extender"
pages = "https://docs.example.org/"
functions = [
    { name = "Let", family = "second" },
    { name = "Eval", family = "second" },
    { name = "MadeUpFirst", family = "second" },
    { name = "MadeUpSize", family = "second" },
    { name = "MadeUpHandler", family = "second" },
]
"#;

const ROWS: &str = r#"origin = "vanilla"

[[function]]
name = "MadeUpAsk"
alias = "mua"
returns = "int"
source = "https://docs.example.org/MadeUpAsk"
summary = "Asks."
built = true

[[function]]
name = "MadeUpMove"
returns = "int"
source = "https://docs.example.org/MadeUpMove"
summary = "Moves."
"#;

/// Rows that say how the arguments stand in the bytes.
const ROWS_WITH_NUMBERS: &str = r#"origin = "vanilla"

[[function]]
name = "MadeUpAsk"
opcode = 0x1001
opcode_source = "https://docs.example.org/numbers"
returns = "int"
source = "https://docs.example.org/MadeUpAsk"
summary = "Asks."
params = [
    { name = "what", type = "text", encoding = "enum:coins" },
    { name = "number", type = "int" },
]

[[function]]
name = "MadeUpGive"
opcode = 0x1002
opcode_source = "https://docs.example.org/numbers"
returns = "nothing"
source = "https://docs.example.org/MadeUpGive"
summary = "Shows a message."
params = [{ name = "message", type = "form" }]
trailer = ["format_vars", "int32"]
"#;

const ASK: u16 = 0x1001;
const GIVE: u16 = 0x1002;
const MOVE: u16 = 0x1003;
const LET: u16 = 0x1401;
const EVAL: u16 = 0x1402;
const FIRST: u16 = 0x1403;
const SIZE: u16 = 0x1404;
const HANDLER: u16 = 0x1405;

/// A row that names the event of a block.
const ROWS_WITH_A_BLOCK: &str = r#"origin = "vanilla"

[[block]]
code = 0
name = "GameMode"
source = "https://docs.example.org/blocks"
"#;

/// Rows that name two events, one of them by a second name as well.
const ROWS_WITH_A_BLOCK_WITH_ANOTHER_NAME: &str = r#"origin = "vanilla"

[[block]]
code = 0x0F
name = "OnPackageStart"
params = true
source = "https://docs.example.org/blocks"

[[block]]
code = 0x10
name = "OnPackageDone"
alias = "OnPackageEnd"
params = true
source = "https://docs.example.org/blocks"
"#;

fn known_with(rows: &str, game: Game) -> Known {
    let files = [("vanilla", GAME_FILE), ("xnvse", EXTENDER_FILE)];
    let names = Names::from_files(FAMILIES, &files).expect("the files read");
    let group = parse_group("made_up", rows).expect("a group");
    let catalogue = Catalogue::from_groups(vec![group]);
    Known::new(&names, &catalogue, game).expect("a table")
}

fn known() -> Known {
    known_with(ROWS, Game::NewVegas)
}

/// Arguments that the decoder cannot read, in a form of this test: the numbers of the calls inside, and a text.
fn extended(numbers: &[u16], text: &str) -> Vec<u8> {
    let mut bytes = vec![0xFF, 0xFF, u8::try_from(numbers.len()).unwrap()];
    bytes.extend(numbers.iter().flat_map(|number| number.to_le_bytes()));
    bytes.extend(text.as_bytes());
    bytes
}

fn inside(bytes: &[u8]) -> Vec<u16> {
    let Some((head, rest)) = bytes.split_first_chunk::<3>() else {
        return Vec::new();
    };
    let numbers = rest.as_chunks::<2>().0.iter().take(usize::from(head[2]));
    numbers.map(|two| u16::from_le_bytes(*two)).collect()
}

fn variables(names: &[&str]) -> Vec<VarDecl> {
    let names = names.iter().zip(1..);
    names
        .map(|(name, index)| VarDecl {
            index,
            name: (*name).to_owned(),
            ty: VarType::Integer,
        })
        .collect()
}

/// What a mod with these scripts calls. Each has the variables `count` and `who`.
fn calls_of(scripts: &[(&str, &[Ins])]) -> Calls {
    calls_by(&known(), scripts)
}

fn calls_by(known: &Known, scripts: &[(&str, &[Ins])]) -> Calls {
    let mut calls = Calls::default();
    let variables = variables(&["count", "who"]);
    for (text, ins) in scripts {
        let script = Script {
            bytes: &assemble(ins),
            text: Some(text),
            variables: &variables,
        };
        calls.script(&script, known, inside);
    }
    calls
}

const PLAIN: &str = "scn ScriptOfTheOwner
short count ; MadeUpMove stands in a comment
ref who

Begin GameMode
  if ( count == 0 && player.MadeUpAsk 3 >= -1.5 )
    who.MadeUpGive CoinOfTheOwner 5
    set count to count + mua who
  elseif MadeUpAsk 1
    return
  else
    MadeUpGive CoinOfTheOwner, -2
  endif
End
";

fn plain() -> Vec<Ins> {
    let coins = |on, number| {
        let args = arg::block(&[arg::reference(3), arg::int(number)]);
        Ins::Call(on, GIVE, Some(args))
    };
    let ask = |on, what| tok::call(on, ASK, &arg::block(&[what]));
    vec![
        Ins::ScriptName,
        Ins::Begin(0, None),
        Ins::If(vec![
            tok::local('s', 1),
            tok::num("0"),
            tok::op("=="),
            ask(Some(1), arg::int(3)),
            tok::num("1.5"),
            tok::op("~"),
            tok::op(">="),
            tok::op("&&"),
        ]),
        coins(Some(2), 5),
        Ins::Set(
            arg::local('s', 1),
            vec![
                tok::local('s', 1),
                ask(None, arg::reference(2)),
                tok::op("+"),
            ],
        ),
        Ins::ElseIf(vec![ask(None, arg::int(1))]),
        Ins::Return,
        Ins::Else,
        coins(None, -2),
        Ins::EndIf,
        Ins::End,
    ]
}

const EXTENDED: &str = "scn ScriptOfTheOwner
array_var list
Begin GameMode
  let list := MadeUpFirst (MadeUpSize list) \"a;b\" ; MadeUpMove
  if eval (MadeUpSize list) > 3 /* MadeUpMove
  MadeUpMove */
  endif
  list[0] = MadeUpFirst 1
End
";

fn extended_calls() -> Vec<Ins> {
    vec![
        Ins::ScriptName,
        Ins::Begin(0, None),
        Ins::Call(None, LET, Some(extended(&[FIRST, SIZE], "a;b"))),
        Ins::If(vec![tok::call(None, EVAL, &extended(&[SIZE], ""))]),
        Ins::EndIf,
        Ins::Call(None, LET, Some(extended(&[FIRST], ""))),
        Ins::End,
    ]
}

#[test]
fn a_text_that_was_changed_after_it_was_compiled_pairs_nothing() {
    use Misfit::{Arguments, Expression, SecondLanguage, Statements};
    let changes = [
        ("== 0", "== 1", Expression),
        ("&&", "||", Expression),
        ("-1.5 )", "-1.5 && who )", Expression),
        ("count == 0", "who == 0", Expression),
        ("player.MadeUpAsk", "MadeUpAsk", Expression),
        ("set count to", "set who to", Expression),
        ("count + mua who", "mua who + count", Expression),
        ("CoinOfTheOwner 5", "CoinOfTheOwner 6", Arguments),
        ("CoinOfTheOwner 5", "CoinOfTheOwner", Arguments),
        ("who.MadeUpGive", "MadeUpGive", Statements),
        ("    return\n", "", Statements),
        ("  endif\n", "  MadeUpMove\n  endif\n", Statements),
        ("scn ScriptOfTheOwner\n", "", Statements),
        (
            "scn ScriptOfTheOwner\n",
            "name ScriptOfTheOwner;\n",
            SecondLanguage,
        ),
    ];
    for (from, to, why) in changes {
        assert_eq!(PLAIN.matches(from).count(), 1, "{from}");
        let text = PLAIN.replace(from, to);
        let calls = calls_of(&[(&text, &plain())]);
        assert_eq!(calls.scripts.misfits, [(why, 1)].into(), "{from} -> {to}");
        assert_eq!((calls.scripts.fitting, calls.pairs.len()), (0, 0));
        // The calls count still, by their numbers.
        assert_eq!(calls.numbers, [(ASK, 3), (GIVE, 2)].into());
    }
    let calls = calls_of(&[(PLAIN, &plain())]);
    assert_eq!(calls.scripts.fitting, 1);
    let pair = |name: &str, number| (name.to_owned(), number);
    let pairs = [(pair("madeupask", ASK), 3), (pair("madeupgive", GIVE), 2)];
    assert_eq!(calls.pairs, pairs.into());
}

#[test]
fn a_text_in_quotes_that_the_bytes_do_not_have_is_a_changed_text() {
    let whole = calls_of(&[(EXTENDED, &extended_calls())]);
    assert_eq!(whole.scripts.fitting, 1);
    let text = EXTENDED.replace("a;b", "a;c");
    let calls = calls_of(&[(&text, &extended_calls())]);
    assert_eq!(calls.scripts.misfits, [(Misfit::Arguments, 1)].into());
}

#[test]
fn what_the_compiler_of_the_game_leaves_out_is_no_change() {
    let changes = [
        ("Begin GameMode", "=== ===\nBegin GameMode"),
        ("Begin GameMode", ": MadeUpMove :\nBegin GameMode"),
        ("    MadeUpGive Coin", "    .MadeUpGive Coin"),
        ("CoinOfTheOwner, -2", "\"CoinOfTheOwner\" -2"),
    ];
    for (from, to) in changes {
        assert_eq!(PLAIN.matches(from).count(), 1, "{from}");
        let calls = calls_of(&[(&PLAIN.replace(from, to), &plain())]);
        assert_eq!(calls.scripts.fitting, 1, "{from} -> {to}");
        assert_eq!(calls.pairs, calls_of(&[(PLAIN, &plain())]).pairs);
    }
    // With a reference in the bytes, the dot had something before it.
    let calls = calls_of(&[(&PLAIN.replace("who.MadeUp", ".MadeUp"), &plain())]);
    assert_eq!(calls.scripts.misfits, [(Misfit::Statements, 1)].into());
}

#[test]
fn a_text_in_quotes_can_be_a_number_of_a_list() {
    let ins = [Ins::Call(
        None,
        ASK,
        Some(arg::block(&[arg::code(7), arg::int(3)])),
    )];
    for (text, fitting) in [
        ("MadeUpAsk \"Coins found\", 3", 1),
        ("MadeUpAsk \"Coins found\" 3", 1),
        ("MadeUpAsk \"Coins found\" 4", 0),
        ("MadeUpAsk \"Coins found\"", 0),
        ("MadeUpAsk \"Coins found\" 3 3", 0),
        ("MadeUpAsk 3 \"Coins found\"", 0),
    ] {
        let calls = calls_of(&[(text, &ins)]);
        assert_eq!(calls.scripts.fitting, fitting, "{text}");
        assert_eq!(calls.pairs.len() as u64, fitting);
    }
}

#[test]
fn a_row_that_says_how_the_arguments_stand_refuses_no_text_that_fits() {
    let known = known_with(ROWS_WITH_NUMBERS, Game::NewVegas);
    let ask = arg::block(&[arg::code(7), arg::int(3)]);
    let message = |last| {
        let values = arg::block(&[arg::local('s', 1)]);
        let parts = [
            arg::block(&[arg::reference(1)]),
            values,
            arg::bare_int(last),
        ];
        parts.concat()
    };
    for (number, bytes, text, fitting, with_more) in [
        (ASK, ask.clone(), "MadeUpAsk Found 3", 1, 0),
        (ASK, ask.clone(), "MadeUpAsk \"Coins found\", 3", 1, 0),
        (ASK, ask, "MadeUpAsk \"Coins found\" 4", 0, 0),
        (GIVE, message(0), "MadeUpGive Coin count", 1, 0),
        (GIVE, message(1), "MadeUpGive Coin count 1", 1, 0),
        (GIVE, message(1), "MadeUpGive Coin, count, 1", 1, 0),
        (GIVE, message(1), "MadeUpGive Coin count 2", 1, 1),
        (GIVE, message(0), "MadeUpGive Coin who", 0, 0),
    ] {
        let calls = calls_by(&known, &[(text, &[Ins::Call(None, number, Some(bytes))])]);
        let scripts = calls.scripts;
        assert_eq!(scripts.fitting, fitting, "{text}");
        assert_eq!(scripts.fitting_with_more, with_more, "{text}");
    }
}

#[test]
fn a_call_with_read_arguments_before_unread_ones_compares_the_read_ones() {
    // A count of 2 with one value and then bytes no reading explains: the value reads, the rest is raw.
    let unread = |tail: &[u8]| arg::block_with_count(2, &[arg::int(5), tail.to_vec()]);
    for (bytes, text, fitting) in [
        (unread(&[0x07, 0x00, 0x99]), "MadeUpAsk 5 whatever", 1),
        (unread(&[0x07, 0x00, 0x99]), "MadeUpAsk 999 whatever", 0),
        (unread(&[0x07, 0x00, 0x99]), "MadeUpAsk 5 \"abc\"", 0),
        (unread(&[0x07, b'a', b'b', b'c']), "MadeUpAsk 5 \"abc\"", 1),
    ] {
        let calls = calls_of(&[(text, &[Ins::Call(None, ASK, Some(bytes))])]);
        assert_eq!(calls.scripts.fitting, fitting, "{text}");
        assert_eq!(calls.pairs.len() as u64, fitting, "{text}");
    }
}

#[test]
fn an_expression_with_its_operators_in_another_order_pairs_nothing() {
    // The bytes are (count + who) - count, in postfix order.
    let ins = [Ins::Set(
        arg::local('s', 1),
        vec![
            tok::local('s', 1),
            tok::local('s', 2),
            tok::op("+"),
            tok::local('s', 1),
            tok::op("-"),
        ],
    )];
    for (text, fitting) in [
        ("set count to count + who - count", 1),
        ("set count to (count + who) - count", 1),
        ("set count to count - who + count", 0),
        ("set count to count - (who + count)", 0),
    ] {
        let calls = calls_of(&[(text, &ins)]);
        assert_eq!(calls.scripts.fitting, fitting, "{text}");
        if fitting == 0 {
            assert_eq!(
                calls.scripts.misfits,
                [(Misfit::Expression, 1)].into(),
                "{text}"
            );
        }
    }
}

#[test]
fn an_or_is_worked_out_before_an_and() {
    // The bytes are (count || who) && count: in the plain language `a || b && c` is `(a || b) && c`
    // (`[observed]`, the observation `script-operator-order`).
    let ins = [Ins::Set(
        arg::local('s', 1),
        vec![
            tok::local('s', 1),
            tok::local('s', 2),
            tok::op("||"),
            tok::local('s', 1),
            tok::op("&&"),
        ],
    )];
    for (text, fitting) in [
        ("set count to count || who && count", 1),
        ("set count to (count || who) && count", 1),
        ("set count to count && who || count", 0),
        ("set count to count || (who && count)", 0),
    ] {
        let calls = calls_of(&[(text, &ins)]);
        assert_eq!(calls.scripts.fitting, fitting, "{text}");
        if fitting == 0 {
            assert_eq!(
                calls.scripts.misfits,
                [(Misfit::Expression, 1)].into(),
                "{text}"
            );
        }
    }
}

#[test]
fn a_begin_with_another_event_than_its_bytes_pairs_nothing() {
    let known = known_with(ROWS_WITH_A_BLOCK, Game::NewVegas);
    for (event, text, fitting) in [
        (0, "Begin GameMode\nEnd", 1),
        (0, "Begin Whatever\nEnd", 0),
        // No row names 7, so the name says nothing against the text.
        (7, "Begin Whatever\nEnd", 1),
    ] {
        let ins = [Ins::Begin(event, None), Ins::End];
        let calls = calls_by(&known, &[(text, &ins)]);
        assert_eq!(calls.scripts.fitting, fitting, "{text}");
        if fitting == 0 {
            assert_eq!(
                calls.scripts.misfits,
                [(Misfit::Statements, 1)].into(),
                "{text}"
            );
        }
    }
}

#[test]
fn a_begin_with_either_name_of_its_event_pairs_and_with_another_events_name_it_does_not() {
    let known = known_with(ROWS_WITH_A_BLOCK_WITH_ANOTHER_NAME, Game::NewVegas);
    for (event, text, fitting) in [
        (0x10, "Begin OnPackageDone\nEnd", 1),
        (0x10, "Begin OnPackageEnd\nEnd", 1),
        (0x10, "Begin ONPACKAGEEND\nEnd", 1),
        (0x10, "Begin OnPackageStart\nEnd", 0),
        (0x0F, "Begin OnPackageEnd\nEnd", 0),
    ] {
        let ins = [Ins::Begin(event, None), Ins::End];
        let calls = calls_by(&known, &[(text, &ins)]);
        assert_eq!(calls.scripts.fitting, fitting, "{text}");
        if fitting == 0 {
            assert_eq!(
                calls.scripts.misfits,
                [(Misfit::Statements, 1)].into(),
                "{text}"
            );
        }
    }
}

/// The text that a script could have been compiled from, with a made-up name for each number.
struct Written(Vec<String>);

impl Written {
    fn of(steps: &[super::fit::Step<'_>]) -> Self {
        use super::fit::Step;
        let lines = steps.iter().map(|step| match step {
            Step::ScriptName => "ScriptName Some".to_owned(),
            Step::Begin(..) => "Begin Some".to_owned(),
            Step::End => "End".to_owned(),
            Step::Set(target, expr) => format!("Set {} To {}", variable(*target), infix(expr)),
            Step::If(expr) => format!("If {}", infix(expr)),
            Step::ElseIf(expr) => format!("ElseIf {}", infix(expr)),
            Step::Else => "Else".to_owned(),
            Step::EndIf => "EndIf".to_owned(),
            Step::Return => "Return".to_owned(),
            Step::Call(call) => written(call),
        });
        Self(lines.collect())
    }
}

fn variable(var: VarRef) -> String {
    match (var.on, var.var) {
        (Some(on), VarSlot::Local { index, .. }) => format!("thing{}.v{index}", on.0),
        (_, VarSlot::Local { index, .. }) => format!("v{index}"),
        (_, VarSlot::Global { global }) => format!("global{}", global.0),
    }
}

fn written(call: &Call) -> String {
    let mut text = String::new();
    if let Some(on) = call.on {
        let _ = write!(text, "thing{}.", on.0);
    }
    let _ = write!(text, "Function{:04X}", call.opcode);
    for arg in &call.args {
        let _ = match arg {
            Arg::Int(value) => write!(text, " {value}"),
            Arg::Float(value) => write!(text, " {value}"),
            Arg::Ref(index) => write!(text, " thing{}", index.0),
            Arg::Var(var) => write!(text, " {}", variable(*var)),
            other => panic!("the generator writes no {other:?}"),
        };
    }
    text
}

/// The operators between their values, every pair of them in brackets.
fn infix(expr: &Expr) -> String {
    let mut stack: Vec<String> = Vec::new();
    for token in &expr.0 {
        let text = match token {
            Token::Num { text, .. } => text.clone(),
            Token::Var { var } => variable(*var),
            Token::Ref { r } => format!("thing{}", r.0),
            Token::Call { call } => written(call),
            Token::Op { op } => {
                let (right, left) = (stack.pop().unwrap(), stack.pop().unwrap());
                format!("({left} {} {right})", op.symbol())
            }
            Token::Raw { .. } => panic!("the generator writes whole tokens"),
        };
        stack.push(text);
    }
    stack.pop().unwrap()
}

proptest! {
    #[test]
    fn a_script_and_the_text_that_it_comes_from_always_fit(
        seed in any::<u64>(), blocks in 1_u32..3, statements in 0_u32..20, dropped in any::<prop::sample::Index>()
    ) {
        let bytes = random_script(seed, blocks, statements, &[ASK, GIVE, MOVE, 0x2345]);
        let table = FunctionTable::empty();
        let decoded = decode(&bytes, &table).unwrap();
        let steps = steps(&decoded).expect("a whole script");
        let mut lines = Written::of(&steps).0;
        let variables: Vec<VarDecl> = variables(&["v1", "v2", "v3", "v4"]);
        let text = lines.join("\n");
        let text = Text::read(&text);
        let fitted = fit(&text, &steps, &variables, &table)
            .map_err(|why| TestCaseError::fail(format!("{why:?}")))?;
        prop_assert_eq!(fitted.len(), calls(&steps).len());
        for call in fitted {
            let name = format!("Function{:04X}", call.number);
            prop_assert_eq!(call.name, Some(name.as_str()));
        }
        // Without any one of its lines it does not.
        lines.remove(dropped.index(lines.len()));
        let text = lines.join("\n");
        prop_assert!(fit(&Text::read(&text), &steps, &variables, &table).is_err());
    }

    #[test]
    fn any_text_is_read_without_a_panic(
        text in "[a-z\"();.,=:/* \n0-9é-]{0,200}", bytes in prop::collection::vec(any::<u8>(), 0..60)
    ) {
        let (known, mut calls) = (known(), Calls::default());
        calls.script(&Script { bytes: &bytes, text: Some(&text), variables: &[] }, &known, inside);
        calls.text(&text, &known);
        prop_assert_eq!(calls.scripts.all, 1);
    }
}
