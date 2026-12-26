// SPDX-License-Identifier: GPL-3.0-only

//! The real runtime for the tests of `nvengine-codemod`.
//!
//! The programs of those tests are text. Each is made into a component with the same lines: one line
//! is a loop of so many steps, and then does what the line says. `nvengine-codemod` has the list of
//! the lines, next to its made-up runtime.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use nvengine_codemod::{
    Budget, Interface, MOST_TEXT_BYTES, Manifest, ModInstance, ModRuntime, Names, Ran,
};
use nvengine_codemod_wasm::WasmRuntime;

use crate::frame::{self, parse};
use crate::layout::{
    ARGS, GIVEN, HEAP, HELPERS, INPUT, LAST, LONG, NEW, PAGE, PAGES, PAGES_PER_BYTE, REPLY, RESULT,
    TEXTS, TURN, placed,
};
use crate::made_up::Units;
use crate::watched::REMEMBERS;

pub const UNITS: Units = Units {
    step: 100_000,
    spare_steps: 50_000,
    byte: PAGES_PER_BYTE as u64 * PAGE,
    spare_bytes: PAGES as u64 * PAGE,
};

/// This runtime always stops a mod.
pub const LAX: &[bool] = &[false];

const AT_START: &str = "the mod failed: it has code that runs when it is loaded, and a mod only runs \
                        when the engine calls it";

/// What `[load]` does, and why the mod is not loaded then. The first two are code that runs at once,
/// and the last one is the memory that the program starts with.
pub const LOAD_FAULTS: [(&str, &str); 3] = [
    ("fail", AT_START),
    ("work 1", AT_START),
    (
        "hold 101",
        "the mod went over its budget: it held more than 100 bytes of memory",
    ),
];

pub const UNREADABLE: &str = "it is no WebAssembly component";

/// A program cannot say why it fails. It would write that to the log.
pub fn failed(_: &str) -> String {
    "the program gave up, as it does after a panic (`unreachable`)".to_owned()
}

pub fn runtime(_: bool) -> Box<dyn ModRuntime> {
    Box::new(Compiled(WasmRuntime::new().unwrap()))
}

/// Makes the text into a component, and gives that to the real runtime.
struct Compiled(WasmRuntime);

impl ModRuntime for Compiled {
    fn load(
        &mut self,
        manifest: &Manifest,
        program: &[u8],
        names: &Names<'_>,
        budget: Budget,
    ) -> Ran<Box<dyn ModInstance>> {
        let made = std::str::from_utf8(program);
        // A manifest for the version before gets a program of that time.
        let old = Interface::of(manifest) == Some(Interface::V0_4);
        let made = made.map(|text| compile(manifest.id.as_str(), text, old));
        let program = made.unwrap_or_else(|_| program.to_vec());
        self.0.load(manifest, &program, names, budget)
    }
}

/// The bytes as a string of the text format.
fn quoted(bytes: &[u8]) -> String {
    let bytes = bytes.iter().map(|byte| format!("\\{byte:02x}"));
    format!("\"{}\"", bytes.collect::<String>())
}

/// The text of a component while it is made.
#[derive(Default)]
struct Code {
    /// The texts that stand in the program, one after the other.
    texts: Vec<u8>,
}

impl Code {
    /// A text of the program, as its place and its length.
    fn text(&mut self, text: &str) -> String {
        let at = TEXTS + u32::try_from(self.texts.len()).unwrap();
        self.texts.extend(text.as_bytes());
        assert!(TEXTS as usize + self.texts.len() < ARGS as usize);
        format!("(i32.const {at}) (i32.const {})", text.len())
    }

    /// Puts a value of the tests at this place.
    fn value(&mut self, at: u32, word: &str) -> String {
        let store = |case: u8, bits: u64| {
            let bits = bits.cast_signed();
            let payload = at + 8;
            format!(
                "(i32.store8 (i32.const {at}) (i32.const {case}))\n\
                 (i64.store (i32.const {payload}) (i64.const {bits}))\n"
            )
        };
        match word {
            "input" => format!("(call $copy (i32.const {at}) (i32.const {INPUT}))\n"),
            "last" => format!("(call $copy (i32.const {at}) (i32.const {LAST}))\n"),
            "nothing" => store(0, 0),
            word if word.starts_with('@') => store(4, word[1..].parse().unwrap()),
            "nan" => store(2, f64::NAN.to_bits()),
            "long" => {
                let bytes = MOST_TEXT_BYTES as u64 + 1;
                store(3, u64::from(LONG) | (bytes << 32))
            }
            word => match (word.parse::<i64>(), word.parse::<f64>()) {
                (Ok(int), _) => store(1, int.cast_unsigned()),
                (_, Ok(float)) => store(2, float.to_bits()),
                _ => {
                    let at = TEXTS as usize + self.texts.len();
                    self.text(word);
                    store(3, at as u64 | ((word.len() as u64) << 32))
                }
            },
        }
    }

    /// One line of the program.
    fn line(&mut self, line: &str) -> String {
        let (verb, rest) = line.split_once(' ').unwrap_or((line, ""));
        let work = match verb {
            "work" => rest.parse().unwrap(),
            _ => 0,
        };
        let turns = (1 + work) * UNITS.step.div_ceil(TURN);
        let does = match verb {
            "work" => String::new(),
            "hold" => {
                let pages = rest.parse::<u32>().unwrap() * PAGES_PER_BYTE;
                format!("(drop (memory.grow (i32.const {pages})))\n")
            }
            "fail" => "(unreachable)\n".to_owned(),
            "give" => self.value(RESULT, rest),
            "log" => format!("(call $log {} (i32.const {REPLY}))\n", self.text(rest)),
            // What a result holds comes behind its first eight bytes, or its first four.
            "named" => format!(
                "(call $form-named {} (i32.const {REPLY}))\n\
                 (if (i32.eqz (i32.load8_u (i32.const {REPLY}))) (then\n\
                 (i32.store8 (i32.const {LAST}) (i32.const 4))\n\
                 (i64.store (i32.const {}) (i64.load (i32.const {})))))\n",
                match rest {
                    "last" => format!(
                        "(i32.load (i32.const {})) (i32.load (i32.const {}))",
                        LAST + 8,
                        LAST + 12
                    ),
                    name => self.text(name),
                },
                LAST + 8,
                REPLY + 8,
            ),
            "name" => format!(
                "{}(call $form-name (i64.load (i32.const {})) (i32.const {REPLY}))\n\
                 (if (i32.eqz (i32.load8_u (i32.const {REPLY}))) (then\n\
                 (i32.store8 (i32.const {LAST}) (i32.const 3))\n\
                 (i64.store (i32.const {}) (i64.load align=4 (i32.const {})))))\n",
                self.value(ARGS, rest),
                ARGS + 8,
                LAST + 8,
                REPLY + 4,
            ),
            "remember" => {
                let line = self.text(&format!("{REMEMBERS}0"));
                format!("(call $remember {line})\n")
            }
            "call" => {
                let mut words = rest.split(' ');
                let name = words.next().unwrap();
                let number = match name.strip_prefix('#') {
                    Some(number) => format!("(i32.const {number})"),
                    None => format!("(call $number {})", self.text(name)),
                };
                let args: Vec<_> = words
                    .zip((ARGS..).step_by(16))
                    .map(|(word, at)| self.value(at, word))
                    .collect();
                let count = args.len();
                format!(
                    "{}(call $call-row {number} (i32.const {count}))\n",
                    args.concat()
                )
            }
            "take" => {
                let (from, to) = rest.split_once(' ').unwrap();
                let (from, to) = (self.text(from), self.text(to));
                format!("(call $take (local.get 1) (local.get 2) {from} {to})\n")
            }
            "add" => {
                let [about, name, value] = *rest.split(' ').collect::<Vec<_>>() else {
                    panic!("`{line}` is no line of a program");
                };
                let about = about.parse::<u32>().ok();
                let name = self.text(name);
                let value = self.value(ARGS, value);
                let (named, about) = (u32::from(about.is_some()), about.unwrap_or(0));
                format!(
                    "{value}(call $give-new {name} (i32.const {named}) (i32.const {about}) \
                     (i32.const {ARGS}))\n"
                )
            }
            verb => panic!("there is no step `{verb}` here"),
        };
        format!("(call $take-time (i64.const {turns}))\n{does}")
    }

    fn part(&mut self, lines: &[&str]) -> String {
        lines.iter().map(|line| self.line(line)).collect()
    }
}

/// The component with the parts of this text, for the mod with this id. An `old` one is built for the
/// interface 0.4.
pub fn compile(id: &str, text: &str, old: bool) -> Vec<u8> {
    let mut parts: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let mut part = "events";
    for line in text.lines() {
        let name = line.strip_prefix('[');
        match name.and_then(|line| line.strip_suffix(']')) {
            Some(name) => part = name,
            None => parts.entry(part).or_default().push(line),
        }
    }
    let mut code = Code::default();
    let mut pages = PAGES;
    let mut start = String::new();
    for line in parts.remove("load").unwrap_or_default() {
        match line.strip_prefix("hold ") {
            Some(bytes) => pages += bytes.parse::<u32>().unwrap() * PAGES_PER_BYTE,
            None => start = format!("(func $load {}) (start $load)", code.line(line)),
        }
    }
    let mut take = |part| {
        let lines: Vec<_> = parts.remove(part).unwrap_or_default();
        code.part(&lines)
    };
    let (events, hook, migrate) = (take("events"), take("hook"), take("migrate"));
    let mut functions = String::new();
    for (name, lines) in &parts {
        let number = code.text(&format!("{id}:{name}"));
        let does = code.part(lines);
        let _ = writeln!(
            functions,
            "(if (i32.eq (call $number {number}) (local.get 0)) (then {does}))"
        );
    }
    let nothing_yet = format!(
        "(i32.store8 (i32.const {RESULT}) (i32.const 0)) (i32.store8 (i32.const {LAST}) (i32.const 0))"
    );
    let helpers = placed(HELPERS);
    let texts = quoted(&code.texts);
    let (payload, count) = (INPUT + 8, GIVEN + 4);
    let body = format!(
        r#"{helpers}{start}
(data (i32.const {TEXTS}) {texts})
(func (export "on-events") (param i64 i32 i32 i32 i32 i32 i32 i32 i32)
  {nothing_yet} {events})
(func (export "on-hook") (param i32 i32 i64 i32) (result i32)
  {nothing_yet}
  (i32.store8 (i32.const {INPUT}) (local.get 1))
  (i64.store (i32.const {payload})
    (i64.or (local.get 2) (i64.shl (i64.extend_i32_u (local.get 3)) (i64.const 32))))
  {hook} (i32.const {RESULT}))
(func (export "call-function") (param i32 i32 i32) (result i32)
  {nothing_yet}
  (i32.store8 (i32.const {INPUT}) (i32.const 0))
  (if (local.get 2) (then (call $copy (i32.const {INPUT}) (local.get 1))))
  {functions} (i32.const {RESULT}))
(func (export "migrate") (param i32 i32 i32) (result i32)
  {nothing_yet} (global.set $new (i32.const 0)) {migrate}
  (i32.store (i32.const {GIVEN}) (i32.const {NEW}))
  (i32.store (i32.const {count}) (global.get $new))
  (i32.const {GIVEN}))"#
    );
    let frame = if old { frame::old_text } else { frame::text };
    parse(&frame(pages, HEAP, &body))
}
