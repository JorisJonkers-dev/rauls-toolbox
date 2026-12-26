// SPDX-License-Identifier: GPL-3.0-only

//! The real runtime for the tests of `nvengine-codemod`, with mods that are no programs.
//!
//! `lines.wat` is an interpreter, and the text of a test is a mod for it: the lines become two files,
//! the interpreter reads them, and the runtime gets the picture. So all that the suite says of a
//! program holds for a text beside its interpreter too, with the same numbers.

use std::collections::BTreeMap;
use std::num::NonZeroU64;
use std::sync::{Arc, LazyLock};

use nvengine_codemod::{
    Budget, Interface, MOST_TEXT_BYTES, Manifest, ModInstance, ModRuntime, Names, Ran, RuntimeKind,
};
use nvengine_codemod_wasm::{InterpreterLimits, SourceFile, WasmRuntime};

use crate::engine::with;
use crate::frame::{old_text, parse, text};
use crate::interpreter::interpreter;
use crate::layout::{
    ARGS, HEAP, HELPERS, INPUT, LAST, LONG, NEW, PAGE, PAGES, PAGES_PER_BYTE, RESULT, TEXTS, TURN,
    placed,
};
use crate::made_up::Units;
use crate::watched::REMEMBERS;

/// So many instructions of the interpreter are one step of a mod.
const INSTRUCTIONS: u64 = 4;

/// The work of one line is as large as for a compiled program.
pub const UNITS: Units = Units {
    step: 100_000 / INSTRUCTIONS,
    spare_steps: 50_000 / INSTRUCTIONS,
    byte: PAGES_PER_BYTE as u64 * PAGE,
    spare_bytes: 0,
};

pub const LAX: &[bool] = &[false];

/// What `[load]` does while the mod is read, and why it is not loaded then.
pub const LOAD_FAULTS: [(&str, &str); 3] = [
    (
        "refuse no\u{7} luck",
        "the mod failed: it cannot be read: no\u{FFFD} luck",
    ),
    (
        "call CountOf 1",
        "the mod failed: it calls the engine while it is read, and there is no game then",
    ),
    (
        "hold 101",
        "the mod went over its budget: it held more than 100 bytes of memory",
    ),
];

pub const UNREADABLE: &str = "it is no picture of a mod. One is made from the text of the mod when \
                              the mod is installed";

pub fn failed(_: &str) -> String {
    "the program gave up, as it does after a panic (`unreachable`)".to_owned()
}

/// Behind what a migration gives, and before the empty memory for the longest text.
const LINES: u32 = 40 * 1024;

const LIMITS: InterpreterLimits = InterpreterLimits {
    // What it holds before a mod asks for anything.
    memory_bytes: PAGES as u64 * PAGE,
    instructions_per_step: NonZeroU64::new(INSTRUCTIONS).unwrap(),
    ..InterpreterLimits::LARGEST
};

/// The interpreter for the interface of today, and the one for the version before, which has no
/// functions for the name of a form.
static INTERPRETERS: LazyLock<[(Arc<[u8]>, InterpreterLimits); 2]> = LazyLock::new(|| {
    let lines = include_str!("lines.wat").replace("{LINES}", &LINES.to_string());
    let body = placed(&format!("{HELPERS}{lines}"));
    let no_names = "(func $form-named (param i32 i32 i32) (unreachable))\n\
                    (func $form-name (param i64 i32) (unreachable))\n";
    let old = format!("{no_names}{body}");
    let make = |text: &str| (parse(&interpreter(text)).into(), LIMITS);
    [
        make(&text(PAGES, HEAP, &body)),
        make(&old_text(PAGES, HEAP, &old)),
    ]
});

pub fn runtime(_: bool) -> Box<dyn ModRuntime> {
    Box::new(Interpreted(with(&*INTERPRETERS)))
}

/// Lets the interpreter read the text, and gives the picture to the real runtime.
struct Interpreted(WasmRuntime);

impl ModRuntime for Interpreted {
    fn load(
        &mut self,
        manifest: &Manifest,
        program: &[u8],
        names: &Names<'_>,
        budget: Budget,
    ) -> Ran<Box<dyn ModInstance>> {
        assert!(Interface::of(manifest).is_some());
        let mut manifest = manifest.clone();
        manifest.runtime = RuntimeKind::Luau;
        let Ok(text) = std::str::from_utf8(program) else {
            return self.0.load(&manifest, program, names, budget);
        };
        let [lines, texts] = write(manifest.id.as_str(), text);
        let file = |name, bytes| SourceFile { name, bytes };
        let files = [file("lines", &lines), file("texts", &texts)];
        match self.0.picture(&manifest, &files, budget.memory_bytes) {
            Ok(made) => self.0.load(&manifest, &made.bytes, names, budget),
            Err(trap) => Ran {
                cost: nvengine_codemod::Cost::default(),
                result: Err(trap),
            },
        }
    }
}

/// The bytes of one line.
const LINE: usize = 40;

/// The files of a mod while they are written.
#[derive(Default)]
struct Writer {
    lines: Vec<u8>,
    texts: Vec<u8>,
}

/// The two files for the parts of this text, for the mod with this id.
fn write(id: &str, text: &str) -> [Vec<u8>; 2] {
    let mut parts: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let mut part = "events";
    for line in text.lines() {
        let name = line.strip_prefix('[');
        match name.and_then(|line| line.strip_suffix(']')) {
            Some(name) => part = name,
            None => parts.entry(part).or_default().push(line),
        }
    }
    let named = ["events", "hook", "", "migrate", "load"];
    let own: Vec<_> = named.iter().map(|part| parts.remove(part)).collect();
    let mut writer = Writer::default();
    let table = named.len() * 4;
    let mut places = Vec::new();
    for (name, lines) in named.iter().zip(own) {
        let at = LINES as usize + table + writer.lines.len();
        places.extend(u32::try_from(at).unwrap().to_le_bytes());
        for line in lines.into_iter().flatten() {
            writer.line(line);
        }
        if name.is_empty() {
            for (function, lines) in &parts {
                writer.function(&format!("{id}:{function}"), lines);
            }
        }
        writer.does(0, [0; 4], 0);
    }
    let lines = [places, writer.lines].concat();
    assert!(LINES as usize + lines.len() <= LONG as usize);
    assert!(TEXTS as usize + writer.texts.len() < ARGS as usize);
    [lines, writer.texts]
}

impl Writer {
    fn does(&mut self, does: u32, numbers: [u32; 4], bits: u64) {
        self.takes(0, does, numbers, bits);
    }

    fn takes(&mut self, turns: u64, does: u32, numbers: [u32; 4], bits: u64) {
        self.lines.extend(turns.to_le_bytes());
        self.lines.extend(does.to_le_bytes());
        for number in numbers.into_iter().chain([0]) {
            self.lines.extend(number.to_le_bytes());
        }
        self.lines.extend(bits.to_le_bytes());
    }

    /// A text of the mod, as its place and its length.
    fn text(&mut self, text: &str) -> [u32; 2] {
        let at = TEXTS as usize + self.texts.len();
        self.texts.extend(text.as_bytes());
        [at, text.len()].map(|number| u32::try_from(number).unwrap())
    }

    /// A function by its name, and its lines behind it.
    fn function(&mut self, name: &str, lines: &[&str]) {
        let [at, bytes] = self.text(name);
        let mut inside = Self {
            lines: Vec::new(),
            texts: std::mem::take(&mut self.texts),
        };
        for line in lines {
            inside.line(line);
        }
        self.texts = inside.texts;
        let count = u32::try_from(inside.lines.len() / LINE).unwrap();
        self.does(15, [at, bytes, count, 0], 0);
        self.lines.extend(inside.lines);
    }

    /// Puts a value of the tests at this place.
    fn value(&mut self, at: u32, word: &str) {
        let (case, bits) = match word {
            "input" => return self.does(5, [at, INPUT, 0, 0], 0),
            "last" => return self.does(5, [at, LAST, 0, 0], 0),
            "nothing" => (0, 0),
            word if word.starts_with('@') => (4, word[1..].parse().unwrap()),
            "nan" => (2, f64::NAN.to_bits()),
            "long" => {
                let bytes = MOST_TEXT_BYTES as u64 + 1;
                (3, u64::from(LONG) | (bytes << 32))
            }
            word => match (word.parse::<i64>(), word.parse::<f64>()) {
                (Ok(int), _) => (1, int.cast_unsigned()),
                (_, Ok(float)) => (2, float.to_bits()),
                _ => {
                    let [at, bytes] = self.text(word).map(u64::from);
                    (3, at | (bytes << 32))
                }
            },
        };
        self.does(4, [at, case, 0, 0], bits);
    }

    /// One line of the text.
    fn line(&mut self, line: &str) {
        let (verb, rest) = line.split_once(' ').unwrap_or((line, ""));
        let work = match verb {
            "work" => rest.parse().unwrap(),
            _ => 0,
        };
        let turns = (1 + work) * (UNITS.step * INSTRUCTIONS).div_ceil(TURN);
        self.takes(turns, 1, [0; 4], 0);
        match verb {
            "work" => {}
            "hold" => {
                let pages = rest.parse::<u32>().unwrap() * PAGES_PER_BYTE;
                self.does(2, [pages, 0, 0, 0], 0);
            }
            "fail" => self.does(3, [0; 4], 0),
            "give" => self.value(RESULT, rest),
            "log" => self.with_text(6, rest),
            // Without a length it is the last text.
            "named" if rest == "last" => self.does(7, [0; 4], 0),
            "named" => self.with_text(7, rest),
            "name" => {
                self.value(ARGS, rest);
                self.does(8, [0; 4], 0);
            }
            "remember" => self.with_text(9, &format!("{REMEMBERS}0")),
            "call" => {
                let mut words = rest.split(' ');
                let name = words.next().unwrap();
                match name.strip_prefix('#') {
                    Some(number) => self.does(11, [number.parse().unwrap(), 0, 0, 0], 0),
                    None => self.with_text(10, name),
                }
                let mut count = 0;
                for (word, at) in words.zip((ARGS..).step_by(16)) {
                    self.value(at, word);
                    count += 1;
                }
                self.does(12, [count, 0, 0, 0], 0);
            }
            "take" => {
                let (from, to) = rest.split_once(' ').unwrap();
                let ([from, from_bytes], [to, to_bytes]) = (self.text(from), self.text(to));
                self.does(13, [from, from_bytes, to, to_bytes], 0);
            }
            "add" => {
                let [about, name, value] = *rest.split(' ').collect::<Vec<_>>() else {
                    panic!("`{line}` is no line of a program");
                };
                let about = about.parse::<u32>().ok();
                let [name, bytes] = self.text(name);
                self.value(ARGS, value);
                let (named, about) = (u32::from(about.is_some()), about.unwrap_or(0));
                self.does(14, [name, bytes, named, about], 0);
            }
            "refuse" => self.with_text(16, rest),
            verb => panic!("there is no step `{verb}` here"),
        }
    }

    fn with_text(&mut self, does: u32, text: &str) {
        let [at, bytes] = self.text(text);
        self.does(does, [at, bytes, 0, 0], 0);
    }
}

// `lines.wat` has the lines between these two.
const _: () = assert!(NEW < LINES && LINES < LONG);
