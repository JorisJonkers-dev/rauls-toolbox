// SPDX-License-Identifier: GPL-3.0-only

//! That an instance of an interpreter costs the same where its data is copied and where it is shared.

use std::num::NonZeroU64;

use super::*;
use crate::interpreter::InterpreterLimits;
use crate::state::Held;

#[path = "../../tests/interpreted/frame.rs"]
mod frame;

/// It keeps what it reads behind the data in its memory.
const MODULE: &str = r#"
    (func (export "read") (param $files i32) (param i32) (result i32)
      (memory.copy (i32.const 40000)
        (i32.load offset=8 (local.get $files)) (i32.load offset=12 (local.get $files)))
      (i32.store (i32.const 1024) (i32.const 1))
      (i32.store8 (i32.const 64) (i32.const 0))
      (i32.const 64))
    (func (export "on-events") (param i64 i32 i32 i32 i32 i32 i32 i32 i32))
    (func (export "on-hook") (param i32 i32 i64 i32) (result i32) (unreachable))
    (func (export "call-function") (param i32 i32 i32) (result i32) (unreachable))
    (func (export "migrate") (param i32 i32 i32) (result i32) (unreachable))"#;

fn brought(config: &Config) -> Brought {
    let frame = include_str!("../../tests/host/frame.wat");
    // The module that has the memory has the data too: only then can Wasmtime share it.
    let data = format!("1)\n (data (i32.const 1024) \"{}\"", "x".repeat(20_000));
    let text = frame.replace("{pages}", &data).replace("{heap}", "50000");
    let text = text.replace("{body}", MODULE);
    let program = wat::parse_str(frame::interpreter(&text)).unwrap();
    let known = Interpreter {
        runtime: RuntimeKind::Luau,
        digest: Sha256::of(&program),
        limits: InterpreterLimits::LARGEST,
    };
    let sandbox = Sandbox::new(config).unwrap();
    sandbox.interpreter(known, &program).unwrap()
}

/// What Wasmtime itself counts for a new instance.
fn counted(brought: &Brought) -> u64 {
    let state = State {
        numbers: None,
        budget: Budget {
            steps: 0,
            memory_bytes: 0,
            commands: 0,
            calls: 0,
        },
        instructions: NonZeroU64::MIN,
        held: Held {
            most: 65_536,
            ..Held::default()
        },
    };
    let (store, _) = brought.compiled.instantiate(state).unwrap();
    u64::MAX - store.get_fuel().unwrap()
}

#[test]
fn an_instance_costs_the_same_where_its_data_is_shared_and_where_it_is_copied() {
    let shared = brought(&config_of_interpreters());
    let mut config = config_of_interpreters();
    config.memory_init_cow(false);
    let copied = brought(&config);
    let files = [SourceFile {
        name: "made_up.luau",
        bytes: b"a made-up mod",
    }];
    let made = |brought: &Brought| brought.picture(&files, 65_536).unwrap();
    let (picture, _, ready) = made(&shared);
    assert_eq!(made(&copied), made(&shared));
    assert!(ready > 20_000 / 8 && !picture.pieces.is_empty());

    // The count of Wasmtime itself is another one on each side, so it cannot be used.
    let data = shared.compiled.placed.data;
    assert!(counted(&copied) >= data);
    if cfg!(target_os = "linux") {
        assert!(counted(&shared) < data);
    }
}
