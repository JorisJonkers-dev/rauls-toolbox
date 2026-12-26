// SPDX-License-Identifier: GPL-3.0-only

//! Programs that are refused before anything of them runs.

use nvengine_codemod::{Budget, Limit, Over, Trap};

use crate::frame;
use crate::guest::{self, BUDGET, HEAP, body, hook, load};

/// Why a program is not loaded.
fn refused(program: &[u8]) -> String {
    match load(program, BUDGET).result.map(drop) {
        Err(Trap::Failed(why)) => why,
        other => panic!("{other:?}"),
    }
}

fn component(text: &str) -> Vec<u8> {
    wat::parse_str(text).unwrap_or_else(|error| panic!("{error}"))
}

#[test]
fn what_is_no_component_is_refused() {
    let none = "it is no WebAssembly component";
    assert_eq!(refused(b""), none);
    assert_eq!(refused(b"(component)"), none);
    assert_eq!(
        refused(&component("(module)")),
        "it is a WebAssembly module, and a mod is a WebAssembly component"
    );
    assert_eq!(
        refused(&component("(component)")),
        "it has no `nvengine:code-mod/guest@0.5.0`, so it is no mod"
    );
    let whole = hook("(unreachable)", "");
    let mut half = whole.clone();
    half.truncate(whole.len() / 2);
    let half = refused(&half);
    assert!(half.starts_with("it is damaged"), "{half}");
}

#[test]
fn a_program_that_wants_something_else_is_refused_with_the_name_of_it() {
    let more = r#"(import "wasi:filesystem/types@0.2.0" (instance))
        (import "secrets" (func (result string)))"#;
    let text = frame::text(1, HEAP, &body("(unreachable)", ""));
    let text = text.replacen("(component", &format!("(component {more}"), 1);
    assert_eq!(
        refused(&component(&text)),
        "it wants `wasi:filesystem/types@0.2.0`, `secrets`, and a mod gets nothing but \
         `nvengine:code-mod/host@0.5.0`"
    );
}

#[test]
fn a_program_that_runs_before_it_is_called_is_refused() {
    let start = "(func $first) (start $first)";
    assert_eq!(
        refused(&hook("(unreachable)", start)),
        "it has code that runs when it is loaded, and a mod only runs when the engine calls it"
    );
}

/// Threads and the instructions whose result depends on the processor are off, and so is everything
/// that no mod needs.
#[test]
fn a_program_with_instructions_that_no_mod_gets_is_refused() {
    for part in [
        "(func (drop (v128.const i32x4 0 0 0 0)))",
        "(func (param v128) (drop (f32x4.relaxed_min (local.get 0) (local.get 0))))",
        "(memory $second 1 1 shared)",
        "(func (drop (i32.atomic.load (i32.const 0))))",
        "(func $f (return_call $f))",
        "(func (param externref))",
        "(type $s (struct (field i32))) (func (drop (struct.new $s (i32.const 1))))",
        "(func (param i31ref))",
        "(tag $t) (func (throw $t))",
    ] {
        let why = refused(&hook("(unreachable)", part));
        let start = "it is damaged, or needs what no mod gets here: ";
        assert!(why.starts_with(start), "{part}: {why}");
    }
}

/// A few bytes can ask for more work than anybody waits for.
#[test]
fn a_program_that_is_too_much_to_compile_is_refused_at_once() {
    let mut large = component("(component)");
    large.resize(32 * 1024 * 1024 + 1, 0);
    assert_eq!(refused(&large), "it has more than 33554432 bytes");
    let more = |parts: &str| refused(&hook("(unreachable)", parts));
    assert_eq!(
        more(&"(func)".repeat(20_001)),
        "it has more than 20000 functions"
    );
    let long = format!("(func {})", "(drop (i32.const 1))".repeat(80_000));
    assert_eq!(
        more(&long.repeat(18)),
        "it has more than 4194304 bytes of code"
    );
    let data = "(data (i32.const 0) \"\")".repeat(3_000);
    let elements = "(elem (i32.const 0) func)".repeat(1_001);
    assert_eq!(
        more(&format!("(table 0 funcref) {data} {elements}")),
        "it has more than 4000 pieces of data"
    );
    let branches = "it has functions with too many branches to compile";
    let bad = |times| format!("(func {})", "(if (i32.const 1) (then))".repeat(times));
    assert_eq!(more(&bad(4_100)), branches);
    assert_eq!(more(&bad(4_000).repeat(11)), branches);
    let wide = format!(
        "(func (block (br_table {}(i32.const 0))))",
        "0 ".repeat(60_000)
    );
    let wide = wide.replace("(br_table", &format!("{} (br_table", "nop ".repeat(1_000)));
    assert_eq!(more(&wide), branches);
    let instances = "(core instance (instantiate $m))".repeat(17);
    assert_eq!(
        refused(&component(&format!(
            "(component (core module $m) {instances})"
        ))),
        "it has more than 16 instances of its parts"
    );
    let deep = "its components stand too deep inside each other";
    assert_eq!(
        refused(&component("(component (component (component)))")),
        deep
    );
    // Each component has the one inside it twice.
    let mut doubled = "(component $c)".to_owned();
    for _ in 0..30 {
        let twice = "(instance (instantiate $c))".repeat(2);
        doubled = format!("(component $c {doubled} {twice})");
    }
    assert_eq!(refused(&component(&doubled)), deep);
}

/// What Wasmtime puts into place for a new instance takes time in every tick, so it costs steps. The
/// module with the globals is there ten times.
#[test]
fn a_program_with_much_to_put_into_place_pays_for_it() {
    let most = 20_000;
    let budget = Budget {
        steps: most,
        ..BUDGET
    };
    let globals = |count, budget| {
        let globals = "(global i32 (i32.const 0))".repeat(count);
        let instances = "(core instance (instantiate $more))".repeat(10);
        let more = format!("(component (core module $more {globals}) {instances}");
        let text = frame::text(1, HEAP, &body("(unreachable)", ""));
        load(&component(&text.replacen("(component", &more, 1)), budget)
    };
    let (few, many) = (globals(100, budget), globals(1_100, BUDGET));
    assert!(few.result.is_ok() && many.result.is_ok());
    assert_eq!(many.cost.steps - few.cost.steps, 12 * 1_000);
    let limit = Limit::Steps;
    let too_many = globals(1_100, budget).result.map(drop);
    assert_eq!(too_many, Err(Trap::OverBudget(Over { limit, most })));
}

/// Wasmtime copies a text from one component to another without a step for it, so a program made of
/// two could take any time it wants.
#[test]
fn a_program_with_a_second_component_that_does_something_is_refused() {
    let inner = r#"(component $inner
        (core module $m (memory (export "m") 1) (func (export "f") (param i32 i32))
          (func (export "r") (param i32 i32 i32 i32) (result i32) (i32.const 0)))
        (core instance $i (instantiate $m))
        (func (export "f") (param "text" string) (canon lift (core func $i "f")
          (memory $i "m") (realloc (core func $i "r")))))"#;
    assert_eq!(
        refused(&component(&format!("(component {inner})"))),
        "it is made of several components with code, and a mod is one"
    );
}

#[test]
fn a_program_that_starts_with_too_much_memory_is_not_loaded() {
    let memory = |text: &[u8]| match load(text, BUDGET).result.map(drop) {
        Err(Trap::OverBudget(over)) => (over.limit, over.most),
        other => panic!("{other:?}"),
    };
    let most = (Limit::Memory, BUDGET.memory_bytes);
    let pages = |pages| guest::component(pages, HEAP, &body("(unreachable)", ""));
    assert_eq!(memory(&pages(257)), most);
    assert!(load(&pages(256), BUDGET).result.is_ok());
    // Tables count too, and so does everything together.
    let table = "(table 2200000 funcref)";
    assert_eq!(memory(&hook("(unreachable)", table)), most);
    let tables = "(table 700000 funcref)".repeat(3);
    assert_eq!(memory(&hook("(unreachable)", &tables)), most);
}
