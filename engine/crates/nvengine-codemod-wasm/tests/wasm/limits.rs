// SPDX-License-Identifier: GPL-3.0-only

//! Programs that try to get around their limits. Each ends with a plain reason, and the next call
//! of the same program works.

use nvdata_resolve::FormId;
use nvengine_codemod::{
    BadValue, Budget, FunctionId, HookId, HostCalls, Limit, Over, Refused, Reply, Trap,
};
use nvsim_script::Value;

use crate::frame::component;
use crate::guest::{BUDGET, HEAP, Loaded, Row, body, call, hook, int, load, loaded, trap};

const STEPS: Trap = over(Limit::Steps, BUDGET.steps);
const MEMORY: Trap = over(Limit::Memory, BUDGET.memory_bytes);

const fn over(limit: Limit, most: u64) -> Trap {
    Trap::OverBudget(Over { limit, most })
}

const ENDLESS: &str = "(func $down (call $down) (call $down))";

fn too_deep() -> Trap {
    Trap::Failed("its functions call each other too deep".to_owned())
}

#[test]
fn a_program_that_never_ends_is_stopped_and_can_be_called_again() {
    let does = "(if (i64.eqz (local.get $payload)) (then (loop $on (br $on))))";
    let mut program = loaded(&hook(&format!("{does} {}", int("(i64.const 7)")), ""));
    let input = |int| Value::Int(int);
    for _ in 0..3 {
        let stopped = call(&mut program, &input(0));
        assert_eq!(stopped.result, Err(STEPS));
        assert_eq!(stopped.cost.steps, BUDGET.steps);
        program.clear();
        assert_eq!(call(&mut program, &input(1)).result, Ok(Value::Int(7)));
    }
}

#[test]
fn a_program_without_a_step_left_for_its_start_is_stopped() {
    let mut program = loaded(&hook(&int("(i64.const 7)"), ""));
    program.clear();
    let budget = Budget {
        steps: 5000,
        ..BUDGET
    };
    let ran = program.on_hook(
        HookId(0),
        &Value::Nothing,
        &mut Row(|_, _| Value::Nothing),
        budget,
    );
    assert_eq!(ran.result, Err(over(Limit::Steps, 5000)));
    assert_eq!(ran.cost.steps, 5000);
}

/// One instruction that fills or copies much is as many steps as it does.
#[test]
fn work_on_much_memory_at_once_counts_by_the_byte() {
    for work in [
        "(memory.fill (i32.const 0) (i32.const 0) (i32.const 9000))",
        "(memory.copy (i32.const 0) (i32.const 1) (i32.const 9000))",
        "(table.fill $t (i32.const 0) (ref.null func) (i32.const 9000))",
        "(table.copy $t $t (i32.const 0) (i32.const 1) (i32.const 9000))",
        "(table.init $t $e (i32.const 0) (i32.const 0) (i32.const 9000))",
        "(memory.init $d (i32.const 0) (i32.const 0) (i32.const 9000))",
    ] {
        let parts = format!(
            "(table $t 9001 funcref) (data $d \"{}\") (elem $e func {})",
            "0".repeat(9_000),
            "$f ".repeat(9_000)
        );
        let program = hook(
            &format!("{work} {}", int("(i64.const 0)")),
            &format!("(func $f) {parts}"),
        );
        let ran = call(&mut loaded(&program), &Value::Nothing);
        assert_eq!(ran.result, Ok(Value::Int(0)), "{work}");
        assert!(ran.cost.steps > 9_000, "{work}: {:?}", ran.cost);
    }
}

#[test]
fn a_program_that_takes_ever_more_memory_is_stopped() {
    let memory = "(loop $on (drop (memory.grow (i32.const 1))) (br $on)) (unreachable)";
    assert_eq!(trap(memory, ""), MEMORY);
    let at_once = "(drop (memory.grow (i32.const 65535))) (unreachable)";
    assert_eq!(trap(at_once, ""), MEMORY);
    let table =
        "(loop $on (drop (table.grow $t (ref.null func) (i32.const 1000))) (br $on)) (unreachable)";
    assert_eq!(trap(table, "(table $t 2000000 funcref)"), MEMORY);
    // What the program itself says is the most is no limit of ours.
    let own = "(i64.extend_i32_s (table.grow $t (ref.null func) (i32.const 2)))";
    let program = hook(&int(own), "(table $t 0 1 funcref)");
    let ran = call(&mut loaded(&program), &Value::Nothing);
    assert_eq!(ran.result, Ok(Value::Int(-1)));
}

#[test]
fn a_program_that_calls_itself_without_end_is_stopped() {
    assert_eq!(trap("(call $down) (unreachable)", ENDLESS), too_deep());
}

/// A program does not get more of the stack than its part. No processor needs less than 16 bytes for
/// a call, and none needs as much as 256 here.
#[test]
fn calls_fit_inside_each_other_only_so_often() {
    let down = "(func $down (param $left i32) (if (local.get $left) (then
        (call $down (i32.sub (local.get $left) (i32.const 1))))))";
    let deep = |calls: u32| {
        let does = format!("(call $down (i32.const {calls})) {}", int("(i64.const 0)"));
        call(&mut loaded(&hook(&does, down)), &Value::Nothing).result
    };
    assert_eq!(deep(500), Ok(Value::Int(0)));
    assert_eq!(deep(8193), Err(too_deep()));
}

/// The thread of the game has one megabyte on Windows, and four mods can stand inside each other. Each
/// here is as deep as it gets when it calls the next one.
#[test]
fn four_mods_inside_each_other_fit_on_a_small_stack() {
    fn nested(programs: &mut [Loaded], failed: &mut Vec<Trap>) -> Value {
        let Some((first, others)) = programs.split_first_mut() else {
            return Value::Int(0);
        };
        let mut row = Row(|_, _| nested(others, failed));
        let ran = first.on_hook(HookId(0), &Value::Nothing, &mut row, BUDGET);
        failed.push(ran.result.unwrap_err());
        Value::Int(1)
    }
    // It calls itself, and the engine once, when three quarters of its stack are gone.
    let deep = "(func $down (param $left i32)
        (if (i32.eqz (local.get $left)) (then
          (call $call (i32.const 0) (i32.const 0) (i32.const 0) (i32.const 64))))
        (call $down (i32.sub (local.get $left) (i32.const 1)))
        (call $down (i32.const -1)))";
    let program = hook("(call $down (i32.const 2000)) (unreachable)", deep);
    let small = std::thread::Builder::new().stack_size(1024 * 1024);
    let thread = small.spawn(move || {
        let mut programs: Vec<_> = (0..4).map(|_| loaded(&program)).collect();
        let mut failed = Vec::new();
        nested(&mut programs, &mut failed);
        failed
    });
    assert_eq!(thread.unwrap().join().unwrap(), vec![too_deep(); 4]);
}

/// A list and a text are a place and a length. The program writes any number it wants there.
#[test]
fn a_length_that_no_memory_holds_makes_the_engine_take_nothing() {
    let call = |place: u32, count: u32| {
        format!(
            "(call $call (i32.const 0) (i32.const {place}) (i32.const {count}) (i32.const 64)) (unreachable)"
        )
    };
    let outside = |trap| match trap {
        Trap::Failed(why) => assert!(why.contains("out of bounds"), "{why}"),
        other => panic!("{other:?}"),
    };
    let signed = |number: u32| number.cast_signed().to_string();
    for count in [u32::MAX, 1 << 28, (1 << 28) + 1, 4097] {
        let words = call(0, 0).replace(
            "(i32.const 0) (i32.const 64)",
            &format!("(i32.const {}) (i32.const 64)", signed(count)),
        );
        outside(trap(&words, ""));
    }
    let line = "(call $log (i32.const 0) (i32.const -1) (i32.const 64)) (unreachable)";
    outside(trap(line, ""));
    // The same for what a function gives back.
    let text = "(i32.store8 (i32.const 0) (i32.const 3)) (i32.store (i32.const 8) (i32.const 0))
        (i32.store (i32.const 12) (i32.const -1)) (i32.const 0)";
    outside(trap(text, ""));
}

/// Everything in the list is the same text, so a little memory stands for a lot.
#[test]
fn a_text_that_is_handed_over_many_times_is_stopped_at_the_limit_of_the_memory() {
    let pages = 4;
    let many = "(local $at i32) (local.set $at (i32.const 16384))
        (loop $value
          (i32.store8 (local.get $at) (i32.const 3))
          (i32.store offset=8 (local.get $at) (i32.const 65536))
          (i32.store offset=12 (local.get $at) (i32.const 131072))
          (br_if $value (i32.lt_u
            (local.tee $at (i32.add (local.get $at) (i32.const 16))) (i32.const 65536))))
        (call $call (i32.const 0) (i32.const 16384) (i32.const 130) (i32.const 64))
        (unreachable)";
    let program = component(pages, HEAP, &body(many, ""));
    let ran = call(&mut loaded(&program), &Value::Nothing);
    assert_eq!(ran.result, Err(MEMORY));
}

/// The engine copies what crosses, and the program pays for that with steps.
#[test]
fn a_program_pays_for_everything_that_crosses() {
    let steps = |does: &str, input: &Value| {
        let does = format!("{does} {}", int("(i64.const 0)"));
        let ran = call(&mut loaded(&hook(&does, "")), input);
        assert_eq!(ran.result, Ok(Value::Int(0)));
        ran.cost.steps
    };
    let nothing = &Value::Nothing;
    let line = |bytes| {
        let does = format!("(call $log (i32.const 1024) (i32.const {bytes}) (i32.const 64))");
        steps(&does, nothing)
    };
    assert_eq!(line(8000) - line(0), 1000);
    // The engine gives the text back, so it crosses twice. What takes it in the program costs 9.
    let call_with = |bytes| {
        let does = format!(
            "(i32.store8 (i32.const 32) (i32.const 3)) (i32.store (i32.const 40) (i32.const 1024))
             (i32.store (i32.const 44) (i32.const {bytes}))
             (call $call (i32.const 0) (i32.const 32) (i32.const 1) (i32.const 64))"
        );
        steps(&does, nothing)
    };
    assert_eq!(call_with(4800) - call_with(0), 2 * 600);
    let text = |bytes| steps("", &Value::Text("x".repeat(bytes)));
    assert_eq!(text(8000) - text(0), 1000);
}

/// The same for what a function of the mod gets and gives.
#[test]
fn a_program_pays_for_the_arguments_and_the_values_of_its_functions() {
    let steps = |args: &[Value]| {
        let mut program = loaded(&hook("(unreachable)", ""));
        let nobody = &mut Row(|_, _| Value::Nothing);
        let ran = program.call_function(FunctionId(0), args, nobody, BUDGET);
        assert_eq!(ran.result, Ok(Value::Nothing));
        ran.cost.steps
    };
    let more = steps(&vec![Value::Int(1); 100]) - steps(&vec![Value::Int(1); 50]);
    // Two steps for each value of 16 bytes.
    assert_eq!(more, 100);
}

/// The most that a call may use is that of this call, and not that of the first one.
#[test]
fn a_call_has_its_own_budget() {
    type Args = Result<Vec<Value>, BadValue>;
    struct Clock(Vec<u64>);
    impl HostCalls for Clock {
        fn call(&mut self, _: u64, _: FunctionId, _: Args) -> Result<Reply, Refused> {
            unreachable!()
        }
        fn form_named(&mut self, _: u64, _: &str) -> Result<FormId, Refused> {
            unreachable!()
        }
        fn form_name(&mut self, _: u64, _: Result<FormId, BadValue>) -> Result<String, Refused> {
            unreachable!()
        }
        fn log(&mut self, steps: u64, _: &str) -> Result<(), Refused> {
            self.0.push(steps);
            Ok(())
        }
    }
    let line = "(call $log (i32.const 1024) (i32.const 0) (i32.const 64))";
    let does = format!(
        "{line} (drop (memory.grow (i32.const 1))) {}",
        int("(i64.const 0)")
    );
    let mut program = loaded(&hook(&does, ""));
    let mut clock = Clock(Vec::new());
    let mut run = |steps: u64, pages: u64| {
        let budget = Budget {
            steps,
            memory_bytes: pages * 65_536,
            ..BUDGET
        };
        program
            .on_hook(HookId(0), &Value::Nothing, &mut clock, budget)
            .result
    };
    let fine = Ok(Value::Int(0));
    assert_eq!(run(BUDGET.steps, 256), fine);
    assert_eq!(run(1000, 256), fine);
    assert_eq!(run(1000, 3), Err(over(Limit::Memory, 3 * 65_536)));
    let [_, second, third] = clock.0[..] else {
        panic!("{:?}", clock.0);
    };
    assert!(second < 200 && second == third, "{:?}", clock.0);
}

#[test]
fn a_budget_below_what_the_program_holds_stops_it() {
    let program = hook(&int("(i64.const 0)"), "");
    let small = Budget {
        memory_bytes: 1000,
        ..BUDGET
    };
    let refused = load(&program, small).result.map(drop);
    assert_eq!(refused, Err(over(Limit::Memory, 1000)));
}
