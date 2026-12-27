// SPDX-License-Identifier: GPL-3.0-only

//! A program becomes text, and the text becomes the same program again.

use nvdata_script::Catalogue;
use nvdata_script::decompile::number;
use nvdata_script::ir::{
    Arg, Arm, Block, Call, Expr, Op, Program, RefIndex, Stmt, Token, VarLetter, VarRef, VarSlot,
};
use proptest::prelude::*;

use super::made_up::*;

/// The names of the variables, by their number, and those of the entries of the reference list.
const VARIABLES: [&str; 3] = ["iTurns", "fForce", "rThing"];
const REFS: [&str; 4] = ["Lever", "Errand", "rThing", "Days"];
const ERRANDS: [&str; 2] = ["Step", "Helper"];

fn entry(at: u16) -> RefIndex {
    RefIndex(at)
}

fn variable(index: u16) -> VarRef {
    let letter = if index == 1 {
        VarLetter::Short
    } else {
        VarLetter::Float
    };
    VarRef {
        on: None,
        var: VarSlot::Local { index, letter },
    }
}

/// A variable of the script of `Errand`.
fn remote(index: u16) -> VarRef {
    VarRef {
        on: Some(entry(2)),
        ..variable(index)
    }
}

fn global() -> VarRef {
    VarRef {
        on: None,
        var: VarSlot::Global { global: entry(4) },
    }
}

fn call(on: Option<u16>, opcode: u16, args: Vec<Arg>) -> Call {
    Call {
        on: on.map(RefIndex),
        opcode,
        has_params: opcode != RING,
        args,
    }
}

// ---- The writer of a text. ----

struct Writer(Catalogue);

impl Writer {
    fn var(var: VarRef) -> String {
        match (var.on, var.var) {
            (None, VarSlot::Local { index, .. }) => VARIABLES[usize::from(index) - 1].to_owned(),
            (_, VarSlot::Global { global }) => Self::slot(global),
            (Some(on), VarSlot::Local { index, .. }) => {
                format!("{}.{}", Self::slot(on), ERRANDS[usize::from(index) - 1])
            }
        }
    }

    fn slot(at: RefIndex) -> String {
        REFS[usize::from(at.0) - 1].to_owned()
    }

    fn arg(arg: &Arg) -> String {
        match arg {
            // The text has the number of a message only when it is another than 0.
            Arg::Int32(0) => String::new(),
            Arg::Int(value) | Arg::Int32(value) => value.to_string(),
            Arg::Float(value) => number(*value),
            Arg::Ref(at) => Self::slot(*at),
            Arg::Var(var) => Self::var(*var),
            Arg::Enum(77) => "juggling".to_owned(),
            Arg::Axis(letter) => letter.to_string(),
            Arg::String(text) => format!("\"{text}\""),
            Arg::FormatVars(values) => {
                let values: Vec<String> = values.iter().map(Self::arg).collect();
                values.join(" ")
            }
            Arg::Enum(_) | Arg::Raw(_) => panic!("{arg:?}"),
        }
    }

    fn call(&self, call: &Call) -> String {
        let row = self.0.by_opcode(call.opcode.into()).expect("a row");
        let on = call.on.map(|on| format!("{}.", Self::slot(on)));
        // The comma says that a minus sign belongs to the parameter.
        let args = call.args.iter().map(|arg| {
            let arg = Self::arg(arg);
            let comma = if arg.starts_with('-') { "," } else { "" };
            format!("{comma} {arg}")
        });
        let args: String = args.collect();
        format!("{}{}{args}", on.unwrap_or_default(), row.name)
    }

    /// The rank of an operator, as this test understands it.
    fn rank(op: Op) -> usize {
        let ranks = ["&&", "||", "== != < <= > >=", "+ -", "* / %"];
        let of = |ops: &&str| ops.split(' ').any(|one| one == op.symbol());
        ranks.iter().position(of).expect("an operator")
    }

    /// An expression with as few brackets as it can have.
    fn expr(&self, expr: &Expr) -> String {
        const VALUE: usize = 9;
        let mut stack: Vec<(String, usize)> = Vec::new();
        for token in &expr.0 {
            let text = match token {
                Token::Num { text, .. } => text.clone(),
                Token::Var { var } => Self::var(*var),
                Token::Ref { r } => Self::slot(*r),
                Token::Call { call } => self.call(call),
                Token::Op { op: Op::Neg } => format!("-{}", stack.pop().expect("a number").0),
                Token::Op { op } => {
                    let rank = Self::rank(*op);
                    let (right, right_rank) = stack.pop().expect("a right side");
                    let (left, left_rank) = stack.pop().expect("a left side");
                    let is_comparison = rank == Self::rank(Op::Eq);
                    let within = |text: String, brackets: bool| {
                        if brackets { format!("({text})") } else { text }
                    };
                    let left = within(left, left_rank < rank + usize::from(is_comparison));
                    let right = within(right, right_rank <= rank);
                    stack.push((format!("{left} {} {right}", op.symbol()), rank));
                    continue;
                }
                Token::Raw { .. } => panic!("no text"),
            };
            stack.push((text, VALUE));
        }
        assert_eq!(stack.len(), 1);
        stack.remove(0).0
    }

    fn statements(&self, statements: &[Stmt], out: &mut Vec<String>) {
        for statement in statements {
            match statement {
                Stmt::Set { target, expr } => {
                    out.push(format!("set {} to {}", Self::var(*target), self.expr(expr)));
                }
                Stmt::Return => out.push("return".to_owned()),
                Stmt::Call { call } => out.push(self.call(call)),
                Stmt::If { arms, otherwise } => {
                    for (at, arm) in arms.iter().enumerate() {
                        let word = if at == 0 { "if" } else { "elseif" };
                        out.push(format!("{word} {}", self.expr(&arm.cond)));
                        self.statements(&arm.body, out);
                    }
                    if let Some(otherwise) = otherwise {
                        out.push("else".to_owned());
                        self.statements(otherwise, out);
                    }
                    out.push("endif".to_owned());
                }
                other => panic!("{other:?}"),
            }
        }
    }

    fn program(&self, program: &Program) -> String {
        let mut out = ["scn Lamp", "int iTurns", "float fForce", "ref rThing"]
            .map(str::to_owned)
            .to_vec();
        for block in &program.blocks {
            let name = if block.event == TICK {
                "MadeUpTick"
            } else {
                "MadeUpMeet"
            };
            let mut head = format!("begin {name}");
            for param in block.params.iter().flatten() {
                head.push(' ');
                head.push_str(&Self::arg(param));
            }
            out.push(head);
            self.statements(&block.body, &mut out);
            out.push("end".to_owned());
        }
        out.join("\n")
    }
}

// ---- Programs. ----

/// A number as a script writes it.
fn digits() -> impl Strategy<Value = String> {
    prop_oneof!["[0-9]{1,4}", "\\.[0-9]{1,3}", "[0-9]{1,3}\\.[0-9]{1,3}"]
}

fn any_variable() -> impl Strategy<Value = VarRef> {
    let local = (1_u16..=3).prop_map(variable);
    prop_oneof![local, (1_u16..=2).prop_map(remote), Just(global())]
}

/// A variable that holds a number, as a parameter.
fn number_variable() -> impl Strategy<Value = Arg> {
    let local = (1_u16..=2).prop_map(variable);
    prop_oneof![local, (1_u16..=2).prop_map(remote), Just(global())].prop_map(Arg::Var)
}

fn whole() -> impl Strategy<Value = Arg> {
    let fraction = (-99_i32..99).prop_map(|value| Arg::Float(f64::from(value) + 0.25));
    prop_oneof![any::<i32>().prop_map(Arg::Int), fraction, number_variable()]
}

fn float() -> impl Strategy<Value = Arg> {
    let value = (-999_i32..999).prop_map(|value| Arg::Float(f64::from(value) / 8.0));
    prop_oneof![value, number_variable()]
}

fn form() -> impl Strategy<Value = Arg> {
    let entries = (1_u16..=4).prop_map(|at| Arg::Ref(entry(at)));
    prop_oneof![4 => entries, 1 => Just(Arg::Var(remote(2)))]
}

fn axis() -> impl Strategy<Value = Arg> {
    prop::sample::select(vec!['X', 'Y', 'Z']).prop_map(Arg::Axis)
}

/// What a call runs on: nothing, a form or the `ref` variable.
fn on() -> impl Strategy<Value = Option<u16>> {
    prop::sample::select(vec![None, Some(1), Some(2), Some(3)])
}

/// A call that returns a value.
fn value_call() -> impl Strategy<Value = Call> {
    let args = prop_oneof![
        Just((RING, vec![])),
        (form(), prop::option::of(whole()))
            .prop_map(|(item, count)| (WEIGH, [Some(item), count].into_iter().flatten().collect())),
        axis().prop_map(|axis| (BEARING, vec![axis])),
        Just((SKILL, vec![Arg::Enum(77)])),
        whole().prop_map(|value| (ECHO, vec![value])),
    ];
    // `Echo` behind a point is a variable of `Errand` too.
    (on(), args).prop_map(|(on, (opcode, args))| call(on.filter(|_| opcode != ECHO), opcode, args))
}

fn expr() -> impl Strategy<Value = Expr> {
    let number = |text: String| Token::Num {
        value: text.parse().expect("a number"),
        text,
    };
    let leaf = prop_oneof![
        digits().prop_map(move |text| vec![number(text)]),
        digits().prop_map(move |text| vec![number(text), Token::Op { op: Op::Neg }]),
        any_variable().prop_map(|var| vec![Token::Var { var }]),
        (1_u16..=2).prop_map(|at| vec![Token::Ref { r: entry(at) }]),
        value_call().prop_map(|call| vec![Token::Call { call }]),
    ];
    let ops = "== != < <= > >= && || + - * / %";
    let ops: Vec<Op> = ops.split(' ').filter_map(Op::parse).collect();
    let tree = leaf.prop_recursive(4, 12, 2, move |inner| {
        (inner.clone(), inner, prop::sample::select(ops.clone()))
            .prop_map(|(left, right, op)| [left, right, vec![Token::Op { op }]].concat())
    });
    tree.prop_map(Expr)
}

fn statements() -> impl Strategy<Value = Vec<Stmt>> {
    let target = any_variable();
    let calls =
        prop_oneof![
            value_call(),
            (on(), float()).prop_map(|(on, force)| call(on, PUSH, vec![force])),
            (on(), axis(), float()).prop_map(|(on, axis, angle)| call(on, TURN, vec![axis, angle])),
            ("[A-Za-zé ;,.()=-]{0,20}", prop::option::of(whole())).prop_map(|(text, times)| {
                let args = [Some(Arg::String(text)), times];
                call(None, SAY, args.into_iter().flatten().collect())
            }),
            (prop::collection::vec(number_variable(), 0..4), 0..=i32::MAX).prop_map(
                |(values, last)| {
                    let words = Arg::String("hello".to_owned());
                    call(
                        None,
                        SHOUT,
                        vec![words, Arg::FormatVars(values), Arg::Int32(last)],
                    )
                }
            ),
            (on(), form(), prop::collection::vec(float(), 0..=2))
                .prop_map(|(on, place, more)| call(on, PLACE, [vec![place], more].concat())),
        ];
    let leaf = prop_oneof![
        (target, expr()).prop_map(|(target, expr)| Stmt::Set { target, expr }),
        calls.prop_map(|call| Stmt::Call { call }),
        Just(Stmt::Return),
    ];
    let statement = leaf.prop_recursive(3, 16, 4, |inner| {
        let body = prop::collection::vec(inner, 0..4);
        let arm = (expr(), body.clone()).prop_map(|(cond, body)| Arm { cond, body });
        (prop::collection::vec(arm, 1..3), prop::option::of(body))
            .prop_map(|(arms, otherwise)| Stmt::If { arms, otherwise })
    });
    prop::collection::vec(statement, 0..6)
}

fn block() -> impl Strategy<Value = Block> {
    let param = prop_oneof![
        any::<i32>().prop_map(Arg::Int),
        prop::sample::select(vec![1, 2, 3]).prop_map(|at| Arg::Ref(entry(at))),
        Just(Arg::Var(variable(1))),
    ];
    let head = prop_oneof![
        Just((TICK, None)),
        prop::option::of(param).prop_map(|param| (MEET, Some(param.into_iter().collect()))),
    ];
    (head, statements()).prop_map(|((event, params), body)| Block {
        event,
        params,
        body,
    })
}

/// A program whose first block names every entry of the reference list in its order: first what a statement calls
/// something on, then the rest.
fn program() -> impl Strategy<Value = Program> {
    let zero = || {
        Expr(vec![Token::Num {
            value: 0.0,
            text: "0".to_owned(),
        }])
    };
    let ring = |at| Stmt::Call {
        call: call(Some(at), RING, vec![]),
    };
    let set = move |target| Stmt::Set {
        target,
        expr: zero(),
    };
    let first = Block {
        event: TICK,
        params: None,
        body: vec![ring(1), ring(2), ring(3), set(global())],
    };
    prop::collection::vec(block(), 0..3).prop_map(move |more| Program {
        script_name: true,
        blocks: [vec![first.clone()], more].concat(),
        top: vec![],
    })
}

proptest! {
    #[test]
    fn a_program_and_its_text_are_the_same(program in program()) {
        let text = Writer(catalogue()).program(&program);
        let compiled = compile(&text).map_err(|problems| {
            TestCaseError::fail(format!("{text}\n{}", lines(&problems).join("\n")))
        })?;
        prop_assert_eq!(compiled.program, program, "{}", text);
    }
}
