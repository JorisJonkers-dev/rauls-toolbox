// SPDX-License-Identifier: GPL-3.0-only

//! The picture of a mod beside an interpreter of the engine: what is refused, what a new instance
//! costs, and that mods share the interpreter and nothing else.

use std::sync::Arc;

use nvbase_digest::Sha256;
use nvengine_codemod::{
    Budget, HookId, Interface, Limit, Manifest, ModRuntime, Names, Over, Ran, RuntimeKind, Trap,
};
use nvengine_codemod_wasm::{InterpreterLimits, MadePicture, SourceFile, WasmRuntime};
use nvsim_script::Value;

use crate::engine::with;
use crate::frame::{old_text, parse, text};
use crate::guest::{BUDGET, HEAP, Loaded, Row, call, int, manifest};
use crate::interpreter::interpreter;
use crate::interpreters::{language, module};

const LARGEST: InterpreterLimits = InterpreterLimits::LARGEST;

/// It counts its calls, and gives that number and a thousand for the first byte of the mod. A text makes
/// it fail after it has counted.
const COUNTS: &str = "
    (i32.store (i32.const 3000) (i32.add (i32.load (i32.const 3000)) (i32.const 1)))
    (if (i32.eq (local.get $case) (i32.const 3)) (then (unreachable)))";

const COUNTED: &str = "(i64.extend_i32_u (i32.add (i32.load (i32.const 3000))
    (i32.mul (i32.load8_u (i32.const 2056)) (i32.const 1000))))";

/// The one that counts.
fn counter() -> Arc<[u8]> {
    language(&format!("{COUNTS} {}", int(COUNTED)), "", "")
}

fn of(interface: Interface) -> Manifest {
    let mut manifest = manifest(interface);
    manifest.runtime = RuntimeKind::Luau;
    manifest
}

fn picture(runtime: &WasmRuntime, program: &[u8]) -> Result<MadePicture, Trap> {
    let files = [SourceFile {
        name: "made_up.luau",
        bytes: program,
    }];
    runtime.picture(&of(Interface::V0_5), &files, BUDGET.memory_bytes)
}

fn open_with(runtime: &mut WasmRuntime, picture: &[u8], budget: Budget) -> Ran<Loaded> {
    runtime.load(&of(Interface::V0_5), picture, &Names::default(), budget)
}

/// The mod with this text, beside its interpreter.
fn open(runtime: &mut WasmRuntime, program: &[u8]) -> Loaded {
    let made = picture(runtime, program).unwrap();
    open_with(runtime, &made.bytes, BUDGET).result.unwrap()
}

fn refused(runtime: &mut WasmRuntime, picture: &[u8]) -> String {
    match open_with(runtime, picture, BUDGET).result.map(drop) {
        Err(Trap::Failed(why)) => why,
        other => panic!("{other:?}"),
    }
}

fn give_up() -> Trap {
    Trap::Failed("the program gave up, as it does after a panic (`unreachable`)".to_owned())
}

#[test]
fn two_mods_share_an_interpreter_and_see_nothing_of_each_other() {
    let mut runtime = with(&[(counter(), LARGEST)]);
    let mut one = open(&mut runtime, b"A");
    let mut other = open(&mut runtime, b"B");
    // The mods go on without the runtime, and without the text.
    drop(runtime);
    let gives = |program: &mut Loaded| call(program, &Value::Nothing).result;
    for _ in 0..20 {
        assert_eq!(gives(&mut one), Ok(Value::Int(65_001)));
        assert_eq!(gives(&mut one), Ok(Value::Int(65_002)));
        assert_eq!(gives(&mut other), Ok(Value::Int(66_001)));
        let text = Value::Text("fails".into());
        assert_eq!(call(&mut one, &text).result, Err(give_up()));
        // Only the one that failed starts again.
        assert_eq!(gives(&mut one), Ok(Value::Int(65_001)));
        assert_eq!(gives(&mut other), Ok(Value::Int(66_002)));
        one.clear();
        other.clear();
    }
}

#[test]
fn a_picture_that_does_not_fit_is_refused_by_name() {
    let (counts, other) = (counter(), language(&int("(i64.const 1)"), "", ""));
    let mut runtime = with(&[(counts.clone(), LARGEST)]);
    let made = picture(&runtime, b"A").unwrap().bytes;
    let mut another = with(&[(other, LARGEST)]);
    let of_another = "its picture is of an interpreter that is not here. Make it again from the text \
                      of the mod";
    assert_eq!(refused(&mut another, &made), of_another);

    let none = "it is no picture of a mod. One is made from the text of the mod when the mod is \
                installed";
    for program in [&b"return 1"[..], b"", &counts] {
        assert_eq!(refused(&mut runtime, program), none);
    }
    let damaged = "its picture is damaged. Make it again from the text of the mod";
    let mut changed = made.clone();
    changed[60] ^= 1;
    assert_eq!(refused(&mut runtime, &changed), damaged);
    assert_eq!(refused(&mut runtime, &made[..made.len() - 1]), damaged);

    let small = InterpreterLimits {
        picture_bytes: made.len() - 1,
        ..LARGEST
    };
    let large = format!("its picture has more than {} bytes", made.len() - 1);
    let mut small = with(&[(counts, small)]);
    assert_eq!(refused(&mut small, &made), large);
    // One is not even made then.
    assert_eq!(picture(&small, b"A"), Err(Trap::Failed(large)));
    let none =
        "there is no interpreter for its language and its version of `nvengine:code-mod` here";
    let nobody = WasmRuntime::new().unwrap();
    assert_eq!(picture(&nobody, b"A"), Err(Trap::Failed(none.to_owned())));
}

/// What a stranger can do: write a picture by hand, with the right digests.
#[test]
fn a_picture_that_asks_for_too_much_is_stopped() {
    let program = counter();
    let mut runtime = with(&[(program.clone(), LARGEST)]);
    let mut by_hand = |pages: u32, pieces: u32| {
        let mut bytes = b"nvpict\0\x01".to_vec();
        bytes.extend(Sha256::of(&program).as_bytes());
        bytes.extend(pages.to_le_bytes());
        bytes.extend(pieces.to_le_bytes());
        for piece in 0..pieces {
            bytes.extend((piece * 2).to_le_bytes());
            bytes.extend(1_u32.to_le_bytes());
            bytes.push(7);
        }
        let digest = Sha256::of(&bytes);
        bytes.extend(digest.as_bytes());
        open_with(&mut runtime, &bytes, BUDGET).result.map(drop)
    };
    assert_eq!(by_hand(1, 100), Ok(()));
    let most = BUDGET.memory_bytes;
    let limit = Limit::Memory;
    let too_large = Err(Trap::OverBudget(Over { limit, most }));
    assert_eq!(by_hand(65_536, 1), too_large);
}

#[test]
fn a_mod_beside_an_interpreter_is_stopped_at_the_same_limits() {
    let forever = "(loop $forever (br $forever))";
    let grows = "(loop $more (drop (memory.grow (i32.const 1))) (br $more))";
    let steps = Over {
        limit: Limit::Steps,
        most: BUDGET.steps,
    };
    let memory = Over {
        limit: Limit::Memory,
        most: BUDGET.memory_bytes,
    };
    let limits = InterpreterLimits {
        memory_bytes: 65_536,
        ..LARGEST
    };
    for (does, over) in [(forever, steps), (grows, memory)] {
        let does = format!("{does} (i32.const 512)");
        let mut runtime = with(&[(language(&does, "", ""), limits)]);
        let ran = call(&mut open(&mut runtime, b"A"), &Value::Nothing);
        assert_eq!(ran.result, Err(Trap::OverBudget(over)));
        let used = match over.limit {
            Limit::Steps => ran.cost.steps,
            _ => ran.cost.memory_bytes,
        };
        assert_eq!(used, over.most);
    }
}

/// What is thrown stays until the instance is gone, and counts as memory of the mod.
#[test]
fn what_an_interpreter_throws_counts_as_memory() {
    let throws = |times: u32| {
        format!(
            "(local $left i32) (local.set $left (i32.const {times}))
             (loop $again
               (block $caught (result i64)
                 (try_table (catch $error $caught) (throw $error (i64.const 7)))
                 (unreachable))
               (drop)
               (br_if $again (local.tee $left (i32.sub (local.get $left) (i32.const 1)))))
             {}",
            int("(i64.const 7)")
        )
    };
    let tag = "(tag $error (param i64))";
    let budget = Budget {
        memory_bytes: 1024 * 1024,
        ..BUDGET
    };
    let limits = InterpreterLimits {
        memory_bytes: 65_536,
        ..LARGEST
    };
    let run = |times| {
        let mut runtime = with(&[(language(&throws(times), "", tag), limits)]);
        let made = picture(&runtime, b"A").unwrap().bytes;
        let mut opened = open_with(&mut runtime, &made, budget).result.unwrap();
        let mut row = Row(|_, _| Value::Nothing);
        let ran = opened.on_hook(HookId(0), &Value::Nothing, &mut row, budget);
        ran.result
    };
    assert_eq!(run(100), Ok(Value::Int(7)));
    let limit = Limit::Memory;
    let over = Over {
        limit,
        most: budget.memory_bytes,
    };
    assert_eq!(run(100_000), Err(Trap::OverBudget(over)));
}

#[test]
fn a_mod_that_cannot_be_read_says_why() {
    let gives = int("(i64.const 1)");
    let why = |reads: &str, limits| {
        let runtime = with(&[(language(&gives, reads, ""), limits)]);
        picture(&runtime, b"no such word").unwrap_err()
    };
    let refuses = "(i32.store8 (i32.const 1000) (i32.const 1))
        (i32.store (i32.const 1004) (i32.const 2056)) (i32.store (i32.const 1008) (i32.const 12))";
    let words = "it cannot be read: no such word";
    assert_eq!(why(refuses, LARGEST), Trap::Failed(words.to_owned()));
    assert_eq!(why("(unreachable)", LARGEST), give_up());
    // There is no game while a mod is read, so no name has a number yet.
    let no_game = "it calls the engine while it is read, and there is no game then";
    for asks in [
        "(call $function-number (i32.const 2056) (i32.const 5) (i32.const 64))",
        "(call $log (i32.const 2056) (i32.const 5) (i32.const 64))",
        "(call $form-name (i64.const 1) (i32.const 64))",
    ] {
        assert_eq!(why(asks, LARGEST), Trap::Failed(no_game.to_owned()));
    }
    let few = InterpreterLimits {
        read_steps: 100_000,
        ..LARGEST
    };
    let over = Over {
        limit: Limit::Steps,
        most: 100_000,
    };
    assert_eq!(
        why("(loop $forever (br $forever))", few),
        Trap::OverBudget(over)
    );
    // What it holds while it is read counts like in a call.
    let over = Over {
        limit: Limit::Memory,
        most: BUDGET.memory_bytes,
    };
    let grows = "(drop (memory.grow (i32.const 800)))";
    assert_eq!(why(grows, LARGEST), Trap::OverBudget(over));
}

/// A global is not in the memory, so a mod would start as another one than was read.
#[test]
fn an_interpreter_that_does_not_come_back_as_it_was_makes_no_picture() {
    let program = language(&int("(i64.const 1)"), "", "");
    let frame = interpreter(&text(1, HEAP, &module(&int("(i64.const 1)"), "", "")));
    let forgets = frame.replacen(
        "(i32.store (i32.const 240) (i32.const 0))",
        "(i32.store (i32.const 240) (i32.const 0)) (i32.store (i32.const 248) (global.get $next))",
        1,
    );
    assert_ne!(forgets, frame);
    assert!(picture(&with(&[(program, LARGEST)]), b"A").is_ok());
    let runtime = with(&[(parse(&forgets).into(), LARGEST)]);
    assert_eq!(
        picture(&runtime, b"A"),
        Err(Trap::Failed(
            "its interpreter does not come back from a picture as it was".to_owned()
        ))
    );
}

/// An engine keeps the interpreter for the version before as long as it keeps that version.
#[test]
fn a_mod_gets_the_interpreter_for_the_version_of_its_manifest() {
    let gives = |number| module(&int(&format!("(i64.const {number})")), "", "");
    let today = parse(&interpreter(&text(1, HEAP, &gives(5)))).into();
    let before = parse(&interpreter(&old_text(1, HEAP, &gives(4)))).into();
    let mut runtime = with(&[(today, LARGEST), (before, LARGEST)]);
    let files = [SourceFile {
        name: "made_up.luau",
        bytes: b"A",
    }];
    let made = |interface| {
        let made = runtime.picture(&of(interface), &files, BUDGET.memory_bytes);
        (interface, made.unwrap().bytes)
    };
    let pictures = [(4, made(Interface::V0_4)), (5, made(Interface::V0_5))];
    for (number, (interface, picture)) in &pictures {
        let names = Names::default();
        let opened = runtime.load(&of(*interface), picture, &names, BUDGET);
        let gave = call(&mut opened.result.unwrap(), &Value::Nothing).result;
        assert_eq!(gave, Ok(Value::Int(*number)));
    }
    assert_eq!(
        refused(&mut runtime, &pictures[0].1.1),
        "it was built for version 0.4.0 of `nvengine:code-mod`, and its manifest says 0.5.0"
    );
}
