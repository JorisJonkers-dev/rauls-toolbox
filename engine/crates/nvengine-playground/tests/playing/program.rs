// SPDX-License-Identifier: GPL-3.0-only

//! Programs for the sandbox, made from text.

use crate::frame;

/// The memory that a program begins with, and where the engine puts what it hands over.
const PAGES: u32 = 2;
const HEAP: u32 = 64 * 1024;

/// What a mod has that does nothing.
const HOOK: &str =
    r#"(func (export "on-hook") (param i32 i32 i64 i32) (result i32) (i32.const 0))"#;
const MIGRATE: &str = r#"(func (export "migrate") (param i32 i32 i32) (result i32) (i32.const 0))"#;

/// The text of a program with this code for the news of a tick and for its functions.
fn text(on_events: &str, call_function: &str, more: &str) -> String {
    let body = format!(
        r#"{more}
(func (export "on-events") (param i64 i32 i32 i32 i32 i32 i32 i32 i32) {on_events})
(func (export "call-function") (param i32 i32 i32) (result i32) {call_function} (i32.const 0))
{HOOK} {MIGRATE}"#
    );
    frame::text(PAGES, HEAP, &body)
}

/// A mod that never ends when it is told something.
pub fn busy() -> Vec<u8> {
    frame::parse(&text("(loop $again (br $again))", "", ""))
}

/// A mod that wants a clock of the computer.
pub fn with_a_clock() -> Vec<u8> {
    let clock = r#"(component
  (import "wasi:clocks/monotonic-clock@0.2.0" (instance (export "now" (func (result u64)))))"#;
    frame::parse(&text("", "", "").replacen("(component", clock, 1))
}
