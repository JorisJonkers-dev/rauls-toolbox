// SPDX-License-Identifier: GPL-3.0-only

use std::collections::BTreeMap;

use nvdata_resolve::FormId;
use nvdata_script::ir::{Arm, Block, Expr, Program, Stmt, Token};
use nvdata_script::{Catalogue, decode, parse_group, table, unit::RefSlot, unit::VarType};
use nvdata_testkit::script_blob::arg;
use nvsim_core::Origin;
use nvsim_testkit::script::{
    Arg, Entry, Ins, Line, On, Part, Script, Var, count, global, num, op, set, set_global, var,
};

use super::*;
use crate::capabilities::{MessageShown, WITH_A_TRAIT};
use crate::{CallError, FunctionTable, Recording, Value, form_at};

/// The rows that the scripts of these tests call.
const ROWS: &str = r#"
origin = "example"

[[function]]
name = "MadeUpTwice"
opcode = 0xFF40
returns = "int"
source = "synthetic"
summary = "Doubles a whole number."
built = true
params = [{ name = "n", type = "int" }]

[[function]]
name = "MadeUpSelf"
opcode = 0xFF41
returns = "form"
source = "synthetic"
summary = "Gives the reference that it is called on, or none when it is told so."
built = true
params = [{ name = "none", type = "int", optional = true }]

[[function]]
name = "MadeUpRing"
opcode = 0xFF42
returns = "nothing"
source = "synthetic"
summary = "Plays a sound at the reference that it is called on, and fails for a loudness of 0."
built = true
needs = ["sound"]
params = [{ name = "sound", type = "form" }, { name = "loudness", type = "float" }]

[[function]]
name = "MadeUpLater"
opcode = 0xFF43
returns = "nothing"
source = "synthetic"
summary = "Has no body yet."

[[function]]
name = "MadeUpShout"
opcode = 0xFF44
returns = "nothing"
source = "synthetic"
summary = "Shows a message with its values."
built = true
needs = ["ui"]
params = [
    { name = "message", type = "form" },
    { name = "value", type = "float", optional = true, encoding = "in_trailer" },
]
trailer = ["format_vars", "int32"]
"#;

const TWICE: u16 = 0xFF40;
const SELF: u16 = 0xFF41;
const RING: u16 = 0xFF42;
const LATER: u16 = 0xFF43;
const SHOUT: u16 = 0xFF44;

fn functions() -> FunctionTable {
    let group = parse_group("example", ROWS).unwrap();
    let mut table = FunctionTable::new(Catalogue::from_groups(vec![group]), &WITH_A_TRAIT);
    table.register("MadeUpTwice", |_, args| {
        Ok(Value::Int(args[0].as_int().unwrap_or_default() * 2))
    });
    table.register("MadeUpSelf", |ctx, args| {
        let reference = ctx.reference()?;
        Ok(Value::Form(args.is_empty().then_some(reference)))
    });
    table.register("MadeUpRing", |ctx, args| {
        let (Value::Form(Some(sound)), Value::Float(loudness)) = (&args[0], &args[1]) else {
            return Err(CallError::Failed("there is no sound".to_owned()));
        };
        let at = ctx.reference()?;
        ctx.sound()?.play(*sound, Some(at));
        if *loudness == 0.0 {
            return Err(CallError::Failed("nobody hears it".to_owned()));
        }
        Ok(Value::Nothing)
    });
    table.register("MadeUpShout", |ctx, args| {
        let message = form_at(args, 0, "message")?;
        ctx.ui()?.show_message(&[], message, &args[1..]);
        Ok(Value::Nothing)
    });
    assert_eq!(table.problems(), []);
    table
}

fn id(local: u32) -> FormId {
    FormId::from_parts(0, local).unwrap()
}

/// The reference that the scripts here run on.
const OWN: u32 = 0x10;
/// Another reference, whose script has the variable 1.
const OTHER: u32 = 0x11;
/// A global with a fraction, and one for whole numbers.
const FLOAT: u32 = 0x20;
const WHOLE: u32 = 0x21;

/// A few maps in the place of a game.
struct Fake {
    types: Vec<VarType>,
    variables: BTreeMap<(FormId, u32), Held>,
    globals: BTreeMap<FormId, f32>,
    functions: FunctionTable,
    asked: Recording,
}

impl Fake {
    fn new(types: &[VarType]) -> Self {
        let own = (1..).zip(types).map(|(index, _)| (id(OWN), index));
        let all = own.chain([(id(OTHER), 1)]);
        Self {
            types: types.to_vec(),
            variables: all.map(|key| (key, Held::NOTHING)).collect(),
            globals: [(id(FLOAT), 0.5), (id(WHOLE), 7.0)].into(),
            functions: functions(),
            asked: Recording::new(Origin::Script(id(OWN))),
        }
    }

    fn own(&self, index: u32) -> Held {
        self.variables[&(id(OWN), index)]
    }
}

impl Host for Fake {
    fn variable(&self, of: Option<FormId>, index: u32) -> Result<Held, Why> {
        let held = self.variables.get(&(of.unwrap_or(id(OWN)), index));
        held.copied().ok_or(Why::NoVariable { of, index })
    }

    fn set_variable(&mut self, of: Option<FormId>, index: u32, value: Held) -> Result<(), Why> {
        self.variable(of, index)?;
        let at = index as usize - 1;
        let ty = of.map_or_else(|| self.types[at], |_| VarType::Integer);
        let value = rules::stored(ty, value)?;
        self.variables.insert((of.unwrap_or(id(OWN)), index), value);
        Ok(())
    }

    fn global(&self, global: FormId) -> Result<f32, Why> {
        let held = self.globals.get(&global);
        held.copied().ok_or(Why::NoGlobal(global))
    }

    fn set_global(&mut self, global: FormId, number: f64) -> Result<(), Why> {
        self.global(global)?;
        let number = rules::stored_in_global(global == id(WHOLE), number)?;
        self.globals.insert(global, number);
        Ok(())
    }

    fn is_there(&self, form: FormId) -> bool {
        [OWN, OTHER].map(id).contains(&form)
    }

    fn functions(&self) -> &FunctionTable {
        &self.functions
    }

    fn call(
        &mut self,
        on: Option<FormId>,
        opcode: u32,
        args: &[Value],
    ) -> Result<Value, CallError> {
        let mut ctx = self.asked.ctx().on(on.unwrap_or(id(OWN)));
        self.functions.call_opcode(&mut ctx, opcode, args)
    }
}

const EVENT: u16 = 3;

fn references(script: &Script) -> Vec<RefSlot<FormId>> {
    let entries = script.entries().iter();
    entries
        .map(|entry| match entry {
            // Such an id counts to a plugin that is not there.
            Entry::Form(id @ 0x0100_0000..) => RefSlot::Unmapped(*id),
            Entry::Form(local) => RefSlot::Form(id(*local)),
            Entry::Variable(index) => RefSlot::Local(*index),
        })
        .collect()
}

fn plan(bytes: &[u8]) -> Plan {
    let decoded = decode::decode(bytes, &table::FunctionTable::empty()).unwrap();
    Plan::new(decoded.program)
}

fn run_with(script: &Script, host: &mut Fake, limits: Limits) -> Ran {
    run(
        &plan(&script.bytes()),
        &references(script),
        EVENT,
        limits,
        host,
    )
}

/// A script with the int `a`, the float `x` and the reference `r`, and what it leaves behind.
fn ran(lines: impl IntoIterator<Item = Line>) -> (Fake, Option<Stop>) {
    let script = Script::new().int("a").float("x").float("r");
    let types = [VarType::Integer, VarType::FloatOrRef, VarType::FloatOrRef];
    let mut host = Fake::new(&types);
    let ran = run_with(&script.block(EVENT, lines), &mut host, Limits::DEFAULT);
    (host, ran.stop)
}

/// What an expression gives when it is stored in the float `x`.
fn value(parts: impl IntoIterator<Item = Part>) -> Result<Held, Why> {
    let (host, stop) = ran([set("x", parts)]);
    stop.map_or(Ok(host.own(2)), |stop| Err(stop.why))
}

/// What `left` and `right` give with an operator.
fn both(left: &'static str, sign: &'static str, right: &'static str) -> Result<Held, Why> {
    value([num(left), num(right), op(sign)])
}

/// What an expression with this result gives.
#[allow(clippy::unnecessary_wraps)]
const fn number(number: f64) -> Result<Held, Why> {
    Ok(Held::Number(number))
}

#[test]
fn a_script_counts_in_a_variable_and_reads_and_sets_a_global() {
    let (host, stop) = ran([
        count("a"),
        count("a"),
        set_global(
            FLOAT,
            [global(FLOAT), var("a"), op("*"), num("0.25"), op("+")],
        ),
        set_global(WHOLE, [global(WHOLE), num("2"), op("/")]),
        Line::Set(
            Var::Of(On::Form(OTHER), 1),
            vec![var("a"), num("40"), op("+")],
        ),
        set("x", [Part::Var(Var::Of(On::Form(OTHER), 1))]),
    ]);
    assert_eq!(stop, None);
    assert_eq!(host.own(1), Held::Number(2.0));
    assert_eq!(host.globals[&id(FLOAT)].to_bits(), 1.25_f32.to_bits());
    // A global for whole numbers rounds down.
    assert_eq!(host.globals[&id(WHOLE)].to_bits(), 3.0_f32.to_bits());
    assert_eq!(host.own(2), Held::Number(42.0));
}

#[test]
fn the_first_arm_whose_condition_holds_runs_and_no_other_one() {
    let arms = |a: &'static str| {
        let test = |number| vec![var("a"), num(number), op(">=")];
        let (host, stop) = ran([
            set("a", [num(a)]),
            Line::If(test("30")),
            set("x", [num("3")]),
            Line::ElseIf(test("20")),
            // One in an arm, which ends for itself.
            Line::If(vec![var("a"), num("25"), op("==")]),
            set("x", [num("2.5")]),
            Line::Else,
            set("x", [num("2")]),
            Line::EndIf,
            Line::ElseIf(test("10")),
            set("x", [num("1")]),
            Line::Else,
            set("x", [num("9")]),
            Line::EndIf,
            set("r", [var("x"), num("100"), op("+")]),
        ]);
        assert_eq!(stop, None);
        let Held::Number(behind) = host.own(3) else {
            panic!("it is a number")
        };
        behind
    };
    let found = ["35", "25", "21", "10", "0"].map(arms);
    assert_eq!(found, [103.0, 102.5, 102.0, 101.0, 109.0]);
}

#[test]
fn a_function_is_called_as_a_statement_and_in_an_expression() {
    let (host, stop) = ran([
        // The argument is a whole number for this function, so 21.9 is handed over as 21.
        set("x", [num("21.9")]),
        set(
            "a",
            [
                Part::Call(On::Own, TWICE, vec![Arg::Var(Var::Own("x"))]),
                num("1"),
                op("+"),
            ],
        ),
        set("r", [Part::Call(On::Form(OTHER), SELF, vec![])]),
        Line::Call(On::Held("r"), RING, vec![Arg::Ref(On::Own), Arg::Int(1)]),
        Line::Call(On::Own, RING, vec![Arg::Ref(On::Held("r")), Arg::Int(1)]),
    ]);
    assert_eq!(host.own(1), Held::Number(43.0));
    assert_eq!(host.own(3), Held::Form(id(OTHER)));
    // The entry 0 of the list is none, and what was done before that stays done.
    let place = 5;
    assert_eq!(
        stop,
        Some(Stop {
            place,
            why: Why::NoEntry(0)
        })
    );

    let (host, stop) = ran([
        set("r", [Part::Call(On::Form(OTHER), SELF, vec![])]),
        Line::Call(
            On::Held("r"),
            RING,
            vec![Arg::Ref(On::Form(FLOAT)), Arg::Float(0.5)],
        ),
        Line::Call(On::Own, RING, vec![Arg::Ref(On::Held("r")), Arg::Int(1)]),
        set("r", [Part::Call(On::Own, SELF, vec![Arg::Int(1)])]),
    ]);
    assert_eq!(stop, None);
    let played: Vec<_> = host
        .asked
        .sound
        .sounds
        .iter()
        .map(|it| (it.sound, it.at))
        .collect();
    // A function that names no reference is called on the one that the script runs on.
    assert_eq!(
        played,
        [(id(FLOAT), Some(id(OTHER))), (id(OTHER), Some(id(OWN)))]
    );
    assert_eq!(host.own(3), Held::NOTHING);
}

/// The observation `script-message-values`: a program has the values with a count in front, and a number behind them. The
/// body gets the values only, and more of them than its row names.
#[test]
fn a_message_hands_its_values_to_the_body_one_by_one() {
    let shout = |values: &[Vec<u8>]| {
        let mut bytes = arg::block(&[arg::reference(1)]);
        bytes.extend(u16::try_from(values.len()).unwrap().to_le_bytes());
        bytes.extend(values.concat());
        bytes.extend(7_i32.to_le_bytes());
        Line::Raw(Ins::Call(None, SHOUT, Some(bytes)))
    };
    let lines = [
        set("a", [num("3")]),
        shout(&[]),
        shout(&[arg::local('s', 1), arg::global(2), arg::local('s', 1)]),
    ];
    let script = Script::new().int("a").block(EVENT, lines);
    let rows = Catalogue::from_groups(vec![parse_group("example", ROWS).unwrap()]);
    let table = table::FunctionTable::from_catalogue(&rows).unwrap();
    let decoded = decode::decode(&script.bytes(), &table).unwrap();
    assert_eq!(decoded.report.issues, []);
    let mut host = Fake::new(&[VarType::Integer]);
    let forms = [OWN, FLOAT].map(|form| RefSlot::Form(id(form)));
    let plan = Plan::new(decoded.program);
    let ran = run(&plan, &forms, EVENT, Limits::DEFAULT, &mut host);
    assert_eq!(ran.stop, None);
    let shown = |args: &[f64]| MessageShown {
        to: vec![],
        message: id(OWN),
        args: args.iter().copied().map(Value::Float).collect(),
    };
    assert_eq!(
        host.asked.ui.messages,
        [shown(&[]), shown(&[3.0, 0.5, 3.0])]
    );
}

#[test]
fn a_return_ends_the_run_and_blocks_of_other_events_do_not_run() {
    let script = Script::new()
        .int("a")
        .block(9, [set("a", [num("50")])])
        .block(EVENT, [count("a")])
        .block(
            EVENT,
            [
                count("a"),
                Line::If(vec![num("1")]),
                Line::Return,
                Line::EndIf,
                count("a"),
            ],
        )
        .block(EVENT, [count("a")]);
    let mut host = Fake::new(&[VarType::Integer]);
    let ran = run_with(&script, &mut host, Limits::DEFAULT);
    assert_eq!(ran.stop, None);
    assert_eq!(host.own(1), Held::Number(2.0));
    let plan = plan(&script.bytes());
    assert_eq!([3, 9, 4].map(|event| plan.has(event)), [true, true, false]);
}

#[test]
fn comparisons_and_logic_give_one_or_nothing() {
    let (yes, no) = (number(1.0), number(0.0));
    for (sign, less, same, more) in [
        ("==", &no, &yes, &no),
        ("!=", &yes, &no, &yes),
        ("<", &yes, &no, &no),
        ("<=", &yes, &yes, &no),
        (">", &no, &no, &yes),
        (">=", &no, &yes, &yes),
    ] {
        let found = [
            both("1.5", sign, "2"),
            both("2", sign, "2"),
            both("3", sign, "2"),
        ];
        assert_eq!(found, [less.clone(), same.clone(), more.clone()], "{sign}");
    }
    let all = [("0", "0"), ("0", "7"), ("0.5", "0"), ("2", "3")];
    let and = all.map(|(left, right)| both(left, "&&", right));
    assert_eq!(and, [no.clone(), no.clone(), no.clone(), yes.clone()]);
    let or = all.map(|(left, right)| both(left, "||", right));
    assert_eq!(or, [no, yes.clone(), yes.clone(), yes]);
}

#[test]
fn numbers_are_calculated_in_single_precision_and_stored_as_they_are() {
    assert_eq!(both("7", "/", "2"), number(3.5));
    assert_eq!(both("7", "-", "9"), number(-2.0));
    assert_eq!(value([num("3"), op("~")]), number(-3.0));
    // The next number of single precision after 16777216 is two further on. One that is only stored is exact.
    assert_eq!(both("16777216", "+", "1"), number(16_777_216.0));
    assert_eq!(both("16777216", "==", "16777217"), number(1.0));
    assert_eq!(value([num("16777217")]), number(16_777_217.0));
    // The remainder is one of whole numbers and has the sign of the left side.
    assert_eq!(both("17.9", "%", "5.2"), number(2.0));
    assert_eq!(value([num("7"), op("~"), num("5"), op("%")]), number(-2.0));
    for (sign, right) in [("/", "0"), ("%", "0.5"), ("*", "99999999999999999999")] {
        let left = "99999999999999999999";
        assert_eq!(both(left, sign, right), Err(Why::NotANumber), "{sign}");
    }
}

#[test]
fn a_whole_number_is_rounded_down_when_it_is_stored() {
    let kept = |text| {
        let (host, _) = ran([set("a", [num(text)])]);
        host.own(1)
    };
    assert_eq!(kept("4.9"), Held::Number(4.0));
    assert_eq!(
        kept("9007199254740991"),
        Held::Number(9_007_199_254_740_991.0)
    );
    let rounded = [-0.5, -3.0, -3.1, 0.0, 1e300, -1e300].map(rules::whole);
    assert_eq!(rounded, [-1.0, -3.0, -4.0, 0.0, 1e300, -1e300]);
    // The first number that does not fit 64 bits, on both sides.
    let largest = 9_223_372_036_854_775_808.0;
    let taken = [-3.1, -largest, largest, 1e20, -1e20].map(rules::integer);
    let no = Err(Why::NotANumber);
    assert_eq!(taken, [Ok(-4), Ok(i64::MIN), no.clone(), no.clone(), no]);
    let zero = rules::stored(VarType::Integer, Held::Number(-0.0)).unwrap();
    assert!(matches!(zero, Held::Number(zero) if zero.is_sign_positive()));
    let narrow = rules::stored_in_global(false, 2_000_000_064.0);
    assert_eq!(narrow, Ok(2_000_000_000.0));
    assert_eq!(rules::stored_in_global(false, 1e39), Err(Why::NotANumber));
}

#[test]
fn a_form_is_equal_to_itself_and_true_and_no_number() {
    let form = |local| Part::Ref(On::Form(local));
    assert_eq!(value([form(OTHER), form(OTHER), op("==")]), number(1.0));
    assert_eq!(value([form(OTHER), form(OWN), op("==")]), number(0.0));
    assert_eq!(value([form(OTHER), form(OWN), op("!=")]), number(1.0));
    // A variable is compared with 0 to see whether it holds nothing.
    assert_eq!(value([var("r"), num("0"), op("==")]), number(1.0));
    assert_eq!(value([form(OWN), num("0"), op("==")]), number(0.0));
    assert_eq!(value([form(OWN), form(OWN), op("&&")]), number(1.0));
    for sign in ["+", "%", "<"] {
        let wrong = value([form(OWN), num("1"), op(sign)]);
        assert_eq!(wrong, Err(Why::NoNumber(id(OWN))), "{sign}");
    }
}

/// Where a script with this one line stops, and why.
fn stops(line: Line) -> Why {
    let (host, stop) = ran([count("a"), line, count("a")]);
    let stop = stop.expect("it cannot go on");
    // The name of the script, the start of the block and the first line come before it.
    assert_eq!(stop.place, 3, "{:?}", stop.why);
    assert_eq!(host.own(1), Held::Number(1.0), "what was done stays done");
    stop.why
}

#[test]
fn a_script_that_cannot_go_on_stops_and_says_why() {
    let call = |on, opcode| Line::Call(on, opcode, vec![]);
    let of = |on, index| set("x", [Part::Var(Var::Of(on, index))]);
    let no_variable = |of, index| Why::NoVariable { of, index };
    let nothing = Why::HoldsNothing;
    assert_eq!(stops(call(On::Held("r"), SELF)), nothing);
    assert_eq!(stops(of(On::Held("r"), 1)), nothing);
    assert_eq!(stops(call(On::Held("a"), SELF)), Why::NotAForm);
    assert_eq!(
        stops(call(On::Form(0x99), SELF)),
        Why::NoForm(Some(id(0x99)))
    );
    assert_eq!(stops(call(On::Form(0x0100_0010), SELF)), Why::NoForm(None));
    assert_eq!(
        stops(of(On::Form(OTHER), 2)),
        no_variable(Some(id(OTHER)), 2)
    );
    let own = Line::Set(Var::Number(8), vec![num("1")]);
    assert_eq!(stops(own), no_variable(None, 8));
    assert_eq!(stops(set("x", [global(OWN)])), Why::NoGlobal(id(OWN)));
    assert_eq!(stops(set_global(OWN, [num("1")])), Why::NoGlobal(id(OWN)));
    let own = |parts: &mut dyn FnMut(Part) -> Line| parts(Part::Ref(On::Form(OWN)));
    assert_eq!(
        stops(own(&mut |own| set_global(FLOAT, [own]))),
        Why::NoNumber(id(OWN))
    );
    assert_eq!(
        stops(own(&mut |own| set("a", [own]))),
        Why::NoNumber(id(OWN))
    );

    let unknown = CallError::UnknownFunction("0xff4f".to_owned());
    assert_eq!(stops(call(On::Own, 0xFF4F)), unknown.into());
    let no_body = CallError::NoBody("MadeUpLater".to_owned());
    assert_eq!(stops(call(On::Own, LATER)), no_body.into());
    assert!(matches!(
        stops(call(On::Own, RING)),
        Why::Call(CallError::ArgumentCount { found: 0, .. })
    ));
    let wrong = Line::Call(On::Own, TWICE, vec![Arg::Ref(On::Form(OWN))]);
    assert!(matches!(
        stops(wrong),
        Why::Call(CallError::ArgumentType { .. })
    ));
    let too_large = vec![Arg::Float(1e20)];
    assert_eq!(
        stops(Line::Call(On::Own, TWICE, too_large)),
        Why::NotANumber
    );
    let ring = |loudness| vec![Arg::Ref(On::Form(OWN)), Arg::Float(loudness)];
    let failed = CallError::Failed("nobody hears it".to_owned());
    assert_eq!(stops(Line::Call(On::Own, RING, ring(0.0))), failed.into());
    let no_result = set("x", [Part::Call(On::Own, RING, ring(1.0))]);
    assert_eq!(stops(no_result), Why::NoResult("MadeUpRing".to_owned()));
}

#[test]
fn damaged_bytes_stop_a_script_at_their_place() {
    let raw = |bytes: &[u8]| set("x", [Part::Bytes(bytes.to_vec())]);
    for line in [
        Line::Raw(Ins::Raw(0x77, vec![1, 2, 3])),
        Line::Raw(Ins::ElseIf(vec![])),
        raw(b"?"),
        set("x", []),
        set("x", [num("1"), num("2")]),
        set("x", [num("1"), op("+")]),
        set("x", [op("~")]),
    ] {
        let said = format!("{line:?}");
        assert_eq!(stops(line), Why::Damaged, "{said}");
    }
    // An `endif` too many closes nothing, and the script goes on.
    let (host, stop) = ran([count("a"), Line::EndIf, count("a")]);
    assert_eq!((host.own(1), stop), (Held::Number(2.0), None));
    // A script that is cut off runs up to the cut.
    let script = Script::new()
        .int("a")
        .block(EVENT, [count("a"), count("a")]);
    let bytes = script.bytes();
    let mut host = Fake::new(&[VarType::Integer]);
    let ran = run(
        &plan(&bytes[..bytes.len() - 9]),
        &[],
        EVENT,
        Limits::DEFAULT,
        &mut host,
    );
    assert_eq!(
        ran.stop,
        Some(Stop {
            place: 3,
            why: Why::Damaged
        })
    );
    assert_eq!(host.own(1), Held::Number(1.0));
}

#[test]
fn a_run_ends_at_its_limits() {
    let script = Script::new().int("a").block(EVENT, vec![count("a"); 500]);
    let mut host = Fake::new(&[VarType::Integer]);
    // A line is one step, and so is each of the three parts of its expression.
    let limits = Limits {
        steps: 41,
        depth: 2,
    };
    let ran = run_with(&script, &mut host, limits);
    let why = Why::TooManySteps(41);
    assert_eq!(
        ran,
        Ran {
            steps: 41,
            stop: Some(Stop { place: 12, why })
        }
    );
    assert_eq!(host.own(1), Held::Number(10.0));
    let whole = run_with(&script, &mut host, Limits::DEFAULT);
    assert_eq!(
        whole,
        Ran {
            steps: 2000,
            stop: None
        }
    );

    let deep = set("a", [num("1"), num("1"), num("1"), op("+"), op("+")]);
    let script = Script::new().int("a").block(EVENT, [deep]);
    let ran = run_with(&script, &mut host, limits);
    assert_eq!(ran.stop.unwrap().why, Why::TooDeep(2));
}

#[test]
fn a_program_that_is_nested_too_deep_stops_there() {
    let one = || {
        Expr(vec![Token::Num {
            value: 1.0,
            text: "1".to_owned(),
        }])
    };
    let mut body = vec![Stmt::Return];
    for _ in 0..200 {
        let arms = vec![Arm { cond: one(), body }];
        body = vec![Stmt::If {
            arms,
            otherwise: None,
        }];
    }
    let block = Block {
        event: EVENT,
        params: None,
        body,
    };
    let program = Program {
        blocks: vec![block],
        ..Program::default()
    };
    let plan = Plan::new(program);
    let ran = run(&plan, &[], EVENT, Limits::DEFAULT, &mut Fake::new(&[]));
    assert_eq!(ran.stop.unwrap().why, Why::TooDeep(decode::MAX_NESTING));
}

#[test]
fn a_place_is_the_number_of_the_statement_in_the_whole_script() {
    // The place is that of the decoder, which counts every line.
    let bad = || Line::Set(Var::Number(9), vec![num("1")]);
    let script = Script::new()
        .int("a")
        .block(
            9,
            [
                Line::If(vec![num("1")]),
                count("a"),
                Line::Else,
                count("a"),
                Line::EndIf,
            ],
        )
        .block(
            EVENT,
            [
                Line::If(vec![num("0")]),
                count("a"),
                Line::ElseIf(vec![num("0")]),
                count("a"),
                Line::Else,
                count("a"),
                Line::EndIf,
                bad(),
            ],
        );
    let mut host = Fake::new(&[VarType::Integer]);
    let stop = run_with(&script, &mut host, Limits::DEFAULT).stop;
    assert_eq!(stop.unwrap().place, 16);
    let decoded = decode::decode(&script.bytes(), &table::FunctionTable::empty()).unwrap();
    assert_eq!(
        decoded.report.statements, 18,
        "the last one, and the end of the block behind it"
    );
}
