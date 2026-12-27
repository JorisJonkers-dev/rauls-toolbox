// SPDX-License-Identifier: GPL-3.0-only
//! Fuzz harness for the compiler of script texts.
//!
//! The first byte of the input is the kind of the script, the rest is its text in any code page.

#![no_main]

use std::sync::LazyLock;

use libfuzzer_sys::fuzz_target;
use nvdata_script::ir::{Arg, Call, Expr, RefIndex, Stmt, Token, VarLetter, VarRef, VarSlot};
use nvdata_script::unit::ScriptKind;
use nvdata_script::{Catalogue, Names};
use nvdata_script_compile::{Compiled, Compiler, Forms, Named, OwnNumbers, Remote, Shape, What};

static CATALOGUE: LazyLock<Catalogue> =
    LazyLock::new(|| Catalogue::builtin().expect("the catalogue"));
static NAMES: LazyLock<Names> = LazyLock::new(|| Names::builtin().expect("the names"));
static NUMBERS: LazyLock<OwnNumbers> = LazyLock::new(|| OwnNumbers::new(&CATALOGUE));
thread_local! {
    static COMPILER: Compiler<'static, u32> =
        Compiler::new(&CATALOGUE, &World, &*NUMBERS).with_names(&NAMES);
}

/// Three made-up forms. The script of `Errand` has one variable.
struct World;

impl Forms<u32> for World {
    fn form(&self, name: &str) -> Option<Named<u32>> {
        match name.to_ascii_lowercase().as_str() {
            "player" => Some(Named::Form(1)),
            "errand" => Some(Named::Form(2)),
            "days" => Some(Named::Global(3)),
            _ => None,
        }
    }

    fn variable(&self, form: u32, name: &str) -> Option<Remote> {
        (form == 2 && name.eq_ignore_ascii_case("step")).then_some(Remote {
            index: 7,
            letter: VarLetter::Short,
        })
    }
}

fuzz_target!(|bytes: &[u8]| {
    let Some((kind, text)) = bytes.split_first() else {
        return;
    };
    let shape = match kind % 4 {
        0 => Shape::Script(ScriptKind::Object),
        1 => Shape::Script(ScriptKind::Quest),
        2 => Shape::Script(ScriptKind::Effect),
        _ => Shape::Result,
    };
    let text = nvdata_text::decode(text);
    match COMPILER.with(|compiler| compiler.compile(&text, shape)) {
        Ok(compiled) => check(&compiled),
        Err(problems) => {
            assert!(!problems.is_empty());
            assert!(problems.is_sorted_by_key(|problem| problem.place));
            let lines = text.split(['\n', '\r']).count();
            for problem in &problems {
                assert!((1..=lines).contains(&(problem.place.line as usize)));
                assert!(problem.what != What::Extended || problems.len() == 1);
                assert!(!problem.to_string().is_empty());
            }
        }
    }
});

/// Checks that a program names only what stands beside it.
fn check(compiled: &Compiled<u32>) {
    let program = &compiled.program;
    for block in &program.blocks {
        args(compiled, block.params.as_deref().unwrap_or_default());
        statements(compiled, &block.body);
    }
    statements(compiled, &program.top);
}

fn statements(compiled: &Compiled<u32>, body: &[Stmt]) {
    for statement in body {
        match statement {
            Stmt::Set { target, expr } => {
                variable(compiled, target);
                value(compiled, expr);
            }
            Stmt::If { arms, otherwise } => {
                for arm in arms {
                    value(compiled, &arm.cond);
                    statements(compiled, &arm.body);
                }
                statements(compiled, otherwise.as_deref().unwrap_or_default());
            }
            Stmt::Return => {}
            Stmt::Call { call } => function(compiled, call),
            other => panic!("{other:?}"),
        }
    }
}

/// Checks that an expression leaves one value.
fn value(compiled: &Compiled<u32>, expr: &Expr) {
    let mut values = 0_usize;
    for token in &expr.0 {
        match token {
            Token::Op { op } => {
                values = values
                    .checked_sub(op.arity())
                    .expect("a value for the operator");
            }
            Token::Var { var } => variable(compiled, var),
            Token::Ref { r } => entry(compiled, *r),
            Token::Call { call } => function(compiled, call),
            Token::Num { value, .. } => assert!(value.is_finite()),
            Token::Raw { .. } => panic!("no text makes this"),
        }
        values += 1;
    }
    assert_eq!(values, 1);
}

fn function(compiled: &Compiled<u32>, call: &Call) {
    if let Some(on) = call.on {
        entry(compiled, on);
    }
    args(compiled, &call.args);
}

fn args(compiled: &Compiled<u32>, all: &[Arg]) {
    for arg in all {
        match arg {
            Arg::Ref(at) => entry(compiled, *at),
            Arg::Var(var) => variable(compiled, var),
            _ => {}
        }
    }
}

fn variable(compiled: &Compiled<u32>, var: &VarRef) {
    match (var.on, var.var) {
        (Some(on), _) => entry(compiled, on),
        (None, VarSlot::Global { global }) => entry(compiled, global),
        (None, VarSlot::Local { index, .. }) => {
            assert!((1..=compiled.variables.len()).contains(&index.into()));
        }
    }
}

fn entry(compiled: &Compiled<u32>, at: RefIndex) {
    assert!((1..=compiled.refs.len()).contains(&at.0.into()));
}
