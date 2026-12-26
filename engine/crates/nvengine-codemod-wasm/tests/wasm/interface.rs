// SPDX-License-Identifier: GPL-3.0-only

//! The runtime and `mod.wit` say the same, for the version of today and for the one before.

use nvdata_resolve::FormId;
use nvengine_codemod::{
    BadValue, Changed, Delivery, FunctionId, HookId, Interface, RowChange, RowKind, RuntimeKind,
    Trap,
};
use nvengine_codemod_wasm::{InterpreterLimits, WasmRuntime};
use nvsim_core::Tick;
use nvsim_script::Value;
use wit_component::{ComponentEncoder, StringEncoding, dummy_module, embed_component_metadata};
use wit_parser::{LiftLowerAbi, ManglingAndAbi, Resolve};

use crate::engine::known;
use crate::frame;
use crate::guest::{
    BUDGET, HEAP, Loaded, Row, body, call, hook, int, load, load_for, loaded, manifest,
};

/// `mod.wit` as it was in version 0.4.
const OLD_WIT: &str = include_str!("mod-0.4.txt");

/// A component that wants everything that `mod.wit` offers, and has everything that it asks for.
fn everything(wit: &str, runs_at_once: bool) -> Vec<u8> {
    program(&[wit], "code-mod", runs_at_once)
}

/// The component for the world with this name in the last of these files. Each of its functions only
/// gives up. It is made by the tool that all compilers use for this.
fn program(files: &[&str], world: &str, runs_at_once: bool) -> Vec<u8> {
    let mut wits = Resolve::default();
    let packages = files.iter().map(|wit| wits.push_str("made up.wit", wit));
    let package = packages.last().unwrap().unwrap();
    let world = wits.select_world(&[package], Some(world)).unwrap();
    let mut module = dummy_module(&wits, world, ManglingAndAbi::Legacy(LiftLowerAbi::Sync));
    if !runs_at_once {
        // The tool makes start code of a function with this name.
        let name = b"_initialize";
        let at = module.windows(name.len()).position(|bytes| bytes == name);
        module[at.unwrap()] = b'x';
    }
    embed_component_metadata(&mut module, &wits, world, StringEncoding::UTF8).unwrap();
    let encoder = ComponentEncoder::default().module(&module).unwrap();
    encoder.validate(true).encode().unwrap()
}

/// Wasmtime compares every type of both sides, with all names.
#[test]
fn a_program_built_from_the_interface_itself_loads_and_its_functions_are_reached() {
    for (interface, wit) in [
        (Interface::V0_4, OLD_WIT),
        (Interface::V0_5, nvengine_modsdk::WIT),
    ] {
        let program = everything(wit, false);
        reach(load_for(interface, &program, BUDGET).result.unwrap());
    }
}

/// The same for the functions that only an interpreter has, in `interpreter.wit`.
#[test]
fn an_interpreter_built_from_the_interface_itself_is_taken_and_reached() {
    let world = "world interpreter { include nvengine:code-mod/code-mod@0.5.0; export picture; }";
    let wit = format!("{}{world}", include_str!("../../wit/interpreter.wit"));
    let built = |wit: &str, runs_at_once| {
        let files = [nvengine_modsdk::WIT, wit];
        let program = program(&files, "interpreter", runs_at_once);
        let known = known(&program, InterpreterLimits::LARGEST);
        let mut runtime = WasmRuntime::knowing(vec![known]).unwrap();
        let brought = runtime.bring(&program);
        brought.map(|()| runtime).map_err(|why| why.to_string())
    };
    let mut manifest = manifest(Interface::V0_5);
    manifest.runtime = RuntimeKind::Luau;
    let runtime = built(&wit, false).unwrap();
    let made = runtime.picture(&manifest, &[], BUDGET.memory_bytes);
    assert_eq!(made, Err(gave_up()));

    let other = wit.replace("take: func() -> list<u8>", "take: func() -> list<u16>");
    assert_ne!(other, wit);
    let why = built(&other, false).err().unwrap();
    let start = "the interpreter was not taken: its function `take` is not that of \
                 `nvengine:interpreter/picture@0.1.0`: ";
    assert!(why.starts_with(start), "{why}");
    let start = "the interpreter was not taken: it has code that runs when it is loaded";
    let why = built(&wit, true).err().unwrap();
    assert!(why.starts_with(start), "{why}");
}

fn gave_up() -> Trap {
    Trap::Failed("the program gave up, as it does after a panic (`unreachable`)".to_owned())
}

/// Calls each function of a program that only gives up.
fn reach(mut program: Loaded) {
    let gave_up = gave_up();
    let host = &mut Row(|_, _| Value::Nothing);
    let news = Delivery {
        tick: Tick(1),
        answers: Vec::new(),
        events: Vec::new(),
        changes: Vec::new(),
        missing: false,
        more: false,
    };
    let told = program.on_events(&news, host, BUDGET);
    assert_eq!(told.result, Err(gave_up.clone()));
    let input = Value::Text("a text".into());
    let changed = program.on_hook(HookId(1), &input, host, BUDGET);
    assert_eq!(changed.result, Err(gave_up.clone()));
    let called = program.call_function(FunctionId(1), &[input], host, BUDGET);
    assert_eq!(called.result, Err(gave_up.clone()));
    let migrated = program.migrate(1, &[], host, BUDGET);
    assert_eq!(migrated.result, Err(gave_up));
}

/// Why this program is not loaded with a manifest for this version.
fn why_not(interface: Interface, program: &[u8]) -> String {
    match load_for(interface, program, BUDGET).result.map(drop) {
        Err(Trap::Failed(why)) => why,
        other => panic!("{other:?}"),
    }
}

/// The manifest is what the host and the player go by, so the program has to be what it says.
#[test]
fn a_program_for_another_version_than_its_manifest_says_is_refused() {
    let (old, new) = (
        everything(OLD_WIT, false),
        everything(nvengine_modsdk::WIT, false),
    );
    assert_eq!(
        why_not(Interface::V0_5, &old),
        "it was built for version 0.4.0 of `nvengine:code-mod`, and its manifest says 0.5.0"
    );
    assert_eq!(
        why_not(Interface::V0_4, &new),
        "it was built for version 0.5.0 of `nvengine:code-mod`, and its manifest says 0.4.0"
    );
}

#[test]
fn a_program_for_another_interface_is_refused_by_name() {
    let refused = |old: &str, new: &str| {
        let wit = nvengine_modsdk::WIT;
        assert!(wit.contains(old));
        let program = everything(&wit.replace(old, new), false);
        why_not(Interface::V0_5, &program)
    };
    let version = refused("code-mod@0.5.0;", "code-mod@0.9.1;");
    assert_eq!(
        version,
        "it wants `nvengine:code-mod/types@0.9.1`, `nvengine:code-mod/host@0.9.1`, and a mod gets nothing \
         but `nvengine:code-mod/host@0.5.0`"
    );
    let row = refused(
        "log: func(line: string)",
        "log: func(line: string, loud: bool)",
    );
    assert!(
        row.starts_with("it was built for another interface than `nvengine:code-mod`: "),
        "{row}"
    );
    let function = refused("on-hook: func(hook: number,", "on-hook: func(hook: u64,");
    assert!(
        function.starts_with("its function `on-hook` is not that of `nvengine:code-mod`: "),
        "{function}"
    );
}

/// The function that a compiler puts behind an exported one, to clean up after its result was read.
#[test]
fn the_function_that_cleans_up_runs_and_counts() {
    let count = "(global $cleaned (mut i64) (i64.const 0))";
    let clean = "(func (export \"clean\") (param i32) (local $turns i32)
        (global.set $cleaned (i64.add (global.get $cleaned) (i64.const 1)))
        (local.set $turns (i32.const 1000))
        (loop $turn (br_if $turn (local.tee $turns (i32.sub (local.get $turns) (i32.const 1))))))";
    let does = int("(global.get $cleaned)");
    let with = |after: &str| {
        let text = frame::text(1, HEAP, &body(&does, &format!("{count}{clean}")));
        let lift = "(core func $program \"on-hook\") (memory $m) (realloc $realloc)";
        assert_eq!(text.matches(lift).count(), 1);
        let text = text.replace(lift, &format!("{lift} {after}"));
        let mut program = loaded(&wat::parse_str(&text).unwrap());
        (0..3)
            .map(|_| call(&mut program, &Value::Nothing))
            .collect::<Vec<_>>()
    };
    let without = with("");
    let cleaned = with("(post-return (core func $program \"clean\"))");
    for (turn, (without, cleaned)) in (0_i64..).zip(without.iter().zip(&cleaned)) {
        assert_eq!(without.result, Ok(Value::Int(0)));
        assert_eq!(cleaned.result, Ok(Value::Int(turn)));
        assert!(cleaned.cost.steps > without.cost.steps + 1000);
    }
}

/// What a mod is told is of use to it, so it pays for the copy.
#[test]
fn a_program_pays_for_what_it_is_told() {
    let steps = |rows: u64| {
        let row = |number| RowChange {
            kind: RowKind(1),
            form: FormId::from_u64(number).unwrap(),
            change: Changed::Removed,
        };
        let news = Delivery {
            tick: Tick(1),
            answers: Vec::new(),
            events: Vec::new(),
            changes: (0..rows).map(row).collect(),
            missing: false,
            more: false,
        };
        let nobody = &mut Row(|_, _| Value::Nothing);
        let ran = loaded(&hook("(unreachable)", "")).on_events(&news, nobody, BUDGET);
        assert_eq!(ran.result, Ok(()));
        ran.cost.steps
    };
    // Four steps for each row of 32 bytes.
    assert_eq!(steps(100) - steps(50), 200);
}

/// Each kind of value, as an argument of a row, as its reply, and in and out of the program.
#[test]
fn every_kind_of_value_crosses_in_both_directions() {
    let does = "
        (i32.store8 (i32.const 32) (local.get $case))
        (i64.store (i32.const 40) (i64.or (local.get $payload)
          (i64.shl (i64.extend_i32_u (local.get $bytes)) (i64.const 32))))
        (call $call (i32.const 0) (i32.const 32) (i32.const 1) (i32.const 64))
        (i32.const 80)";
    let mut program = loaded(&hook(does, ""));
    for value in [
        Value::Nothing,
        Value::Int(i64::MIN),
        Value::Float(0.1),
        Value::Float(f64::NEG_INFINITY),
        Value::Text(String::new()),
        Value::Text("two words, \u{e9} and \u{1f980}".into()),
        Value::Form(Some(FormId::MAX)),
    ] {
        assert_eq!(call(&mut program, &value).result, Ok(value));
    }
    // No form is nothing.
    let none = call(&mut program, &Value::Form(None)).result;
    assert_eq!(none, Ok(Value::Nothing));
}

/// Code that gives the form with this number.
fn gives_form(number: u64) -> String {
    let number = number.cast_signed();
    format!(
        "(i32.store8 (i32.const 0) (i32.const 4)) (i64.store (i32.const 8) (i64.const {number})) \
         (i32.const 0)"
    )
}

/// No bits that a program hands in can be more than a wrong value.
#[test]
fn a_number_that_no_form_can_have_is_a_bad_value_and_no_panic() {
    let gives = |number| {
        let mut program = loaded(&hook(&gives_form(number), ""));
        call(&mut program, &Value::Nothing).result
    };
    assert_eq!(
        gives(7),
        Ok(Value::Form(Some(FormId::from_u64(7).unwrap())))
    );
    for number in [FormId::MAX.as_u64() + 1, u64::MAX] {
        let bad = BadValue::NoForm(number);
        assert_eq!(gives(number), Err(Trap::BadValue(bad)));
    }
}

/// So do some languages: they make their global values before anything else.
#[test]
fn a_program_with_a_function_that_makes_it_ready_is_refused() {
    let program = everything(nvengine_modsdk::WIT, true);
    let why =
        "it has code that runs when it is loaded, and a mod only runs when the engine calls it";
    let refused = load(&program, BUDGET).result.map(drop);
    assert_eq!(refused, Err(Trap::Failed(why.to_owned())));
}
