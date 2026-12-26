// SPDX-License-Identifier: GPL-3.0-only

//! Programs for the sandbox, made from text.

use std::fmt::Write as _;

use crate::frame;

/// The memory that a program begins with, and where the engine puts what it hands over.
const PAGES: u32 = 2;
const HEAP: u32 = 64 * 1024;

// Where things are in the memory before that. A value takes 16 bytes, and the first one stays nothing.
const REPLY: u32 = 64;
const ARGS: u32 = 1024;
const KEPT: u32 = 8 * 1024;
const TEXTS: u32 = 32 * 1024;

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
    frame::parse(&text(FOR_EVER, "", ""))
}

/// A mod that wants a clock of the computer.
pub fn with_a_clock() -> Vec<u8> {
    let clock = r#"(component
  (import "wasi:clocks/monotonic-clock@0.2.0" (instance (export "now" (func (result u64)))))"#;
    frame::parse(&text("", "", "").replacen("(component", clock, 1))
}

const FOR_EVER: &str = "(loop $again (br $again))";

/// What a program hands to a function.
#[derive(Clone)]
pub enum Arg {
    Text(&'static str),
    Int(i64),
    Float(f64),
    /// What the function gave that was called as this one, counted from 0.
    Came(u32),
}

/// What a function of a program does.
#[derive(Clone)]
pub enum Does {
    /// It calls a function of the engine by its name. When that is refused the program gives up, as one does after a
    /// panic.
    Calls(&'static str, Vec<Arg>),
    /// It calls one and goes on whatever the answer is.
    Tries(&'static str, Vec<Arg>),
    /// It writes a line into the log.
    Says(&'static str),
    /// It goes on without an end.
    NeverEnds,
}

/// Puts the texts of a program behind each other.
#[derive(Default)]
struct Texts(String);

impl Texts {
    fn put(&mut self, text: &str) -> (u32, usize) {
        let at = TEXTS + u32::try_from(self.0.len()).unwrap();
        assert!(
            text.bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b" :.-_`".contains(&byte))
        );
        self.0.push_str(text);
        (at, text.len())
    }

    fn arg(&mut self, at: u32, arg: &Arg) -> String {
        let store = |case: u8, bits: u64| {
            format!(
                "(i32.store8 (i32.const {at}) (i32.const {case}))\n\
                 (i64.store (i32.const {}) (i64.const {}))\n",
                at + 8,
                bits.cast_signed()
            )
        };
        match arg {
            Arg::Int(int) => store(1, int.cast_unsigned()),
            Arg::Float(float) => store(2, float.to_bits()),
            Arg::Text(text) => {
                let (at, bytes) = self.put(text);
                store(3, u64::from(at) | ((bytes as u64) << 32))
            }
            Arg::Came(nth) => format!(
                "(call $copy (i32.const {at}) (i32.const {}))\n",
                KEPT + nth * 16
            ),
        }
    }
}

/// A program with these functions, each by the name of its row.
pub fn that_calls(functions: &[(&str, Vec<Does>)]) -> Vec<u8> {
    let mut texts = Texts::default();
    let mut code = String::new();
    for (name, lines) in functions {
        let (at, bytes) = texts.put(name);
        let _ = writeln!(
            code,
            "(if (i32.eq (call $number (i32.const {at}) (i32.const {bytes})) (local.get 0)) (then"
        );
        let mut kept = (KEPT..).step_by(16);
        for line in lines {
            match line {
                Does::NeverEnds => code.push_str(FOR_EVER),
                Does::Says(line) => {
                    let (at, bytes) = texts.put(line);
                    let _ = writeln!(
                        code,
                        "(call $log (i32.const {at}) (i32.const {bytes}) (i32.const {REPLY}))"
                    );
                }
                Does::Calls(name, args) | Does::Tries(name, args) => {
                    let gives_up = u32::from(matches!(line, Does::Calls(..)));
                    for (arg, at) in args.iter().zip((ARGS..).step_by(16)) {
                        code.push_str(&texts.arg(at, arg));
                    }
                    let (at, bytes) = texts.put(name);
                    let _ = writeln!(
                        code,
                        "(call $row (i32.const {at}) (i32.const {bytes}) (i32.const {}) (i32.const {}) (i32.const {gives_up}))",
                        args.len(),
                        kept.next().unwrap()
                    );
                }
            }
        }
        code.push_str("))\n");
    }
    // The number of a function comes as an option, and what it gave as a result with a reply in it.
    let more = format!(
        r#"
(func $copy (param $to i32) (param $from i32)
  (i64.store (local.get $to) (i64.load (local.get $from)))
  (i64.store offset=8 (local.get $to) (i64.load offset=8 (local.get $from))))
(func $number (param i32 i32) (result i32)
  (call $function-number (local.get 0) (local.get 1) (i32.const {REPLY}))
  (if (i32.eqz (i32.load8_u (i32.const {REPLY}))) (then (return (i32.const -1))))
  (i32.load offset=4 (i32.const {REPLY})))
(func $row (param $name i32) (param $bytes i32) (param $args i32) (param $to i32)
  (param $gives-up i32)
  (call $call (call $number (local.get $name) (local.get $bytes))
    (i32.const {ARGS}) (local.get $args) (i32.const {REPLY}))
  (if (i32.load8_u (i32.const {REPLY})) (then
    (if (local.get $gives-up) (then (unreachable))) (return)))
  (call $copy (local.get $to) (i32.add (i32.const {REPLY}) (i32.const 16))))
(data (i32.const {TEXTS}) "{}")"#,
        texts.0
    );
    frame::parse(&text("", &code, &more))
}
