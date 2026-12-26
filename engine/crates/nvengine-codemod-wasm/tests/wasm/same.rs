// SPDX-License-Identifier: GPL-3.0-only

//! Every machine gives the same results and the same costs. The numbers stand here so that one on
//! which they are others fails.

use nvengine_codemod::{Cost, Interface};
use nvsim_script::Value;

use crate::frame::{old_text, parse, text};
use crate::guest::{BUDGET, HEAP, body, call, hook, int, load_for, loaded};

fn bits(expression: &str) -> i64 {
    let program = hook(&int(expression), "");
    match call(&mut loaded(&program), &Value::Float(0.0)).result {
        Ok(Value::Int(bits)) => bits,
        other => panic!("{other:?}"),
    }
}

/// A processor of one kind gives another NaN than one of another kind, and a program can look at it.
#[test]
fn there_is_one_nan() {
    let zero = "(f64.reinterpret_i64 (local.get $payload))";
    let narrow = format!("(f32.demote_f64 {zero})");
    let nan = f64::NAN.to_bits().cast_signed();
    for made in [
        format!("(f64.div {zero} {zero})"),
        format!("(f64.sqrt (f64.sub {zero} (f64.const 1)))"),
        format!("(f64.sub (f64.div (f64.const 1) {zero}) (f64.div (f64.const 1) {zero}))"),
        format!("(f64.add {zero} (f64.const -nan:0x8000000000123))"),
        format!("(f64.min {zero} (f64.const -nan))"),
        "(f64.max (f64.const nan:0x8000000000123) (f64.const -nan))".to_owned(),
        format!("(f64.promote_f32 (f32.div {narrow} {narrow}))"),
    ] {
        assert_eq!(
            bits(&format!("(i64.reinterpret_f64 {made})")),
            nan,
            "{made}"
        );
    }
    let narrow = format!("(i64.extend_i32_u (i32.reinterpret_f32 (f32.div {narrow} {narrow})))");
    assert_eq!(bits(&narrow), i64::from(f32::NAN.to_bits()));
}

#[test]
fn a_call_costs_the_same_everywhere() {
    let does = format!(
        "(local $left i32)
         (local.set $left (i32.const 1000))
         (loop $turn
           (i64.store (i32.const 128) (i64.add (i64.load (i32.const 128)) (i64.const 3)))
           (br_if $turn (local.tee $left (i32.sub (local.get $left) (i32.const 1)))))
         (call $function-number (i32.const 1024) (i32.const 5) (i32.const 64))
         (drop (memory.grow (i32.const 2)))
         {}",
        int("(i64.load (i32.const 128))")
    );
    // A compiler puts the data next to the memory. Wasmtime can map that instead of copying it, on
    // some systems, and does not count it then.
    let data = "x".repeat(16_000);
    let data = format!("(data (i32.const 1024) \"Count\") (data (i32.const 32768) \"{data}\")");
    let memory = "(global $next";
    let cost = |steps, pages: u64| Cost {
        steps,
        memory_bytes: pages * 65_536,
    };
    let body = body(&does, "");
    // Two more functions of the host make an instance for the new version cost a little more. What a
    // mod of the version before costs stays as it was.
    for (interface, text, first) in [
        (Interface::V0_4, old_text(1, HEAP, &body), 23_455),
        (Interface::V0_5, text(1, HEAP, &body), 23_467),
    ] {
        assert_eq!(text.matches(memory).count(), 1);
        let program = parse(&text.replace(memory, &format!("{data} {memory}")));
        let mut program = load_for(interface, &program, BUDGET).result.unwrap();
        let mut run = || {
            let ran = call(&mut program, &Value::Text("eight by".into()));
            (ran.result.unwrap(), ran.cost)
        };
        assert_eq!(run(), (Value::Int(3000), cost(first, 3)));
        // The instance is there, and the counter in its memory too.
        assert_eq!(run(), (Value::Int(6000), cost(11_098, 5)));
        program.clear();
        let mut run = || call(&mut program, &Value::Text("eight by".into())).cost;
        assert_eq!(run(), cost(first, 3));
    }
}
