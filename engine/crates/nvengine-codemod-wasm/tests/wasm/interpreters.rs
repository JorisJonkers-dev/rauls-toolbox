// SPDX-License-Identifier: GPL-3.0-only

//! An interpreter of the engine: what is taken as one, and that no mod gets its limits.

use std::sync::Arc;

use nvbase_digest::Sha256;
use nvengine_codemod::Trap;
use nvengine_codemod_wasm::{CompileLimits, InterpreterLimits, WasmRuntime};

use crate::engine::{known, with};
use crate::frame::{parse, text};
use crate::guest::{BUDGET, HEAP, body, hook, load};
use crate::interpreter::interpreter;

const LARGEST: InterpreterLimits = InterpreterLimits::LARGEST;

/// The module of an interpreter. It keeps the program of a mod behind 2056, and `reads` is what else it
/// does while it reads one.
pub fn module(does: &str, reads: &str, more: &str) -> String {
    let read = format!(
        r#"{more} (func (export "read") (param $files i32) (param $count i32) (result i32)
          (memory.copy (i32.const 2056)
            (i32.load offset=8 (local.get $files)) (i32.load offset=12 (local.get $files)))
          (i32.store8 (i32.const 1000) (i32.const 0))
          {reads} (i32.const 1000))"#
    );
    body(does, &read)
}

pub fn language(does: &str, reads: &str, more: &str) -> Arc<[u8]> {
    parse(&interpreter(&text(1, HEAP, &module(does, reads, more)))).into()
}

#[test]
fn an_interpreter_that_the_engine_does_not_know_is_not_taken() {
    let program = language("(unreachable)", "", "");
    let mut runtime = WasmRuntime::new().unwrap();
    let why = runtime.bring(&program).unwrap_err().to_string();
    let digest = Sha256::of(&program);
    assert_eq!(
        why,
        format!("the interpreter was not taken: the engine knows none with the digest {digest}")
    );
    // A changed one is another one.
    let mut runtime = WasmRuntime::knowing(vec![known(&program, LARGEST)]).unwrap();
    let mut changed = program.to_vec();
    *changed.last_mut().unwrap() ^= 1;
    assert!(runtime.bring(&changed).is_err());
    assert_eq!(runtime.bring(&program), Ok(()));
    assert_eq!(runtime.bring(&program), Ok(()));
    // A mod is none, also when it is on the list.
    let mod_of_its_own = hook("(unreachable)", "");
    let mut runtime = WasmRuntime::knowing(vec![known(&mod_of_its_own, LARGEST)]).unwrap();
    let why = runtime.bring(&mod_of_its_own).unwrap_err().to_string();
    assert_eq!(
        why,
        "the interpreter was not taken: it has no `nvengine:interpreter/picture@0.1.0`"
    );
}

/// The interpreters of some languages raise errors with them.
#[test]
fn exceptions_are_there_for_an_interpreter_alone() {
    let throws = "(tag $error) (func (throw $error))";
    with(&[(language("(unreachable)", "", throws), LARGEST)]);
    let why = load(&hook("(unreachable)", throws), BUDGET)
        .result
        .map(drop);
    let Err(Trap::Failed(why)) = why else {
        panic!("{why:?}");
    };
    assert!(why.starts_with("it is damaged, or needs what no mod gets here: "));
}

#[test]
fn a_program_of_a_mod_has_the_limits_it_had() {
    let before = CompileLimits {
        bytes: 32 * 1024 * 1024,
        functions: 20_000,
        code_bytes: 4 * 1024 * 1024,
        work_at_once: 50_000_000,
        work: 500_000_000,
        data: 4_000,
        instances: 16,
    };
    assert_eq!(CompileLimits::MOD, before);
    // What only an interpreter can have: more pieces of data, as one example of them.
    let data = "(data (i32.const 0) \"\")".repeat(4_000);
    let more = format!("{data} (data (i32.const 0) \"\")");
    let why = load(&hook("(unreachable)", &more), BUDGET).result.map(drop);
    let words = "it has more than 4000 pieces of data";
    assert_eq!(why, Err(Trap::Failed(words.to_owned())));
    with(&[(language("(unreachable)", "", &more), LARGEST)]);
}
