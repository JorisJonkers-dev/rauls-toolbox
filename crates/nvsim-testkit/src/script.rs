// SPDX-License-Identifier: GPL-3.0-only

//! Compiled scripts from code, so that no test holds the bytes of a script of the game.
//!
//! [`Script`] is a script with its variables. A [`Line`] is a statement and a [`Part`] a part of an expression, in the
//! order of the compiled form: `count + 1` is `[var("count"), num("1"), op("+")]`. Names of variables and ids of forms
//! become the numbers of the compiled form when the script is made.
//!
//! Nothing here has a type of an `nvsim` crate, so the unit tests of those crates can use it too.

use nvdata_testkit::plugin_file::RecordSpec;
pub use nvdata_testkit::script_blob::Ins;
use nvdata_testkit::script_blob::{arg, assemble, local_variable, script_header, tok};

/// The name of a variable.
type Name = &'static str;

/// What a call or a variable is asked of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum On {
    /// The script itself, which names nothing.
    Own,
    /// The form with this id, as the plugin file counts it.
    Form(u32),
    /// The form that this variable holds.
    Held(Name),
}

/// A variable that a script reads or sets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Var {
    /// One of the script itself.
    Own(Name),
    /// One of the script of a reference, by its number there. [`Script`] counts from 1.
    Of(On, u16),
    /// The global with this id.
    Global(u32),
    /// One of the script itself, by a number that need not be there.
    Number(u16),
}

/// A part of an expression.
#[derive(Debug, Clone, PartialEq)]
pub enum Part {
    /// A number as text.
    Num(&'static str),
    /// An operator as text, such as `+` and `&&`. A minus with one side is `~`.
    Op(&'static str),
    /// What a variable holds.
    Var(Var),
    /// A form.
    Ref(On),
    /// The result of a function.
    Call(On, u16, Vec<Arg>),
    /// These bytes, as they are.
    Bytes(Vec<u8>),
}

/// An argument.
#[derive(Debug, Clone, PartialEq)]
pub enum Arg {
    /// A whole number.
    Int(i32),
    /// A number with a fraction.
    Float(f64),
    /// What a variable holds.
    Var(Var),
    /// A form.
    Ref(On),
}

/// A statement.
#[derive(Debug, Clone)]
pub enum Line {
    /// Stores the result of an expression in a variable.
    Set(Var, Vec<Part>),
    /// The start of an `if`.
    If(Vec<Part>),
    /// Another arm of it.
    ElseIf(Vec<Part>),
    /// The last arm of it.
    Else,
    /// Its end.
    EndIf,
    /// The end of the run.
    Return,
    /// The call of a function.
    Call(On, u16, Vec<Arg>),
    /// This statement, as it is.
    Raw(Ins),
}

/// An object that has this script. It can be placed.
#[must_use]
pub fn scripted(form_id: u32, script: u32) -> RecordSpec {
    RecordSpec::new(b"WEAP", form_id).sub(b"SCRI", &script.to_le_bytes())
}

/// A global with this number. The kind is the letter of the record: `f` for a float, `s` and `l` for whole numbers.
#[must_use]
pub fn a_global(form_id: u32, kind: u8, number: f32) -> RecordSpec {
    RecordSpec::new(b"GLOB", form_id)
        .sub(b"FNAM", &[kind])
        .sub(b"FLTV", &number.to_le_bytes())
}

/// The same global, marked as constant.
#[must_use]
pub fn constant(mut global: RecordSpec) -> RecordSpec {
    global.flags |= 1 << 6;
    global
}

/// A number, as text.
#[must_use]
pub const fn num(text: &'static str) -> Part {
    Part::Num(text)
}

/// An operator.
#[must_use]
pub const fn op(text: &'static str) -> Part {
    Part::Op(text)
}

/// What a variable of the script itself holds.
#[must_use]
pub const fn var(name: Name) -> Part {
    Part::Var(Var::Own(name))
}

/// What a global holds.
#[must_use]
pub const fn global(id: u32) -> Part {
    Part::Var(Var::Global(id))
}

/// Stores the result of an expression in a variable of the script itself.
#[must_use]
pub fn set(name: Name, value: impl IntoIterator<Item = Part>) -> Line {
    Line::Set(Var::Own(name), value.into_iter().collect())
}

/// Stores the result of an expression in a global.
#[must_use]
pub fn set_global(id: u32, value: impl IntoIterator<Item = Part>) -> Line {
    Line::Set(Var::Global(id), value.into_iter().collect())
}

/// Adds 1 to a variable of the script itself.
#[must_use]
pub fn count(name: Name) -> Line {
    set(name, [var(name), num("1"), op("+")])
}

/// An entry of the list of references.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Entry {
    /// A form, by its id as the plugin file counts it.
    Form(u32),
    /// The variable with this number.
    Variable(u32),
}

/// A script with its variables and its blocks.
#[derive(Debug, Clone, Default)]
pub struct Script {
    /// Every variable with its letter in the compiled form, `s` for a whole number and `f` for another one.
    variables: Vec<(Name, char)>,
    entries: Vec<Entry>,
    statements: Vec<Ins>,
}

impl Script {
    /// A script without a variable and without a block.
    #[must_use]
    pub fn new() -> Self {
        Self {
            statements: vec![Ins::ScriptName],
            ..Self::default()
        }
    }

    /// The same with a variable for whole numbers. Its number is one more than there were.
    #[must_use]
    pub fn int(mut self, name: Name) -> Self {
        self.variables.push((name, 's'));
        self
    }

    /// The same with a variable for a number with a fraction, or for a reference. The compiled form has one type for
    /// both.
    #[must_use]
    pub fn float(mut self, name: Name) -> Self {
        self.variables.push((name, 'f'));
        self
    }

    /// The same with a block for this event.
    ///
    /// # Panics
    ///
    /// Panics when a line names a variable that the script does not have yet.
    #[must_use]
    pub fn block(mut self, event: u16, lines: impl IntoIterator<Item = Line>) -> Self {
        self.statements.push(Ins::Begin(event, None));
        self.push(lines);
        self.statements.push(Ins::End);
        self
    }

    /// The same as a result script, such as a stage of a quest or a line of dialogue has: these lines in no block, and
    /// nothing else.
    ///
    /// # Panics
    ///
    /// Panics like [`Script::block`].
    #[must_use]
    pub fn result(mut self, lines: impl IntoIterator<Item = Line>) -> Self {
        self.statements.clear();
        self.push(lines);
        self
    }

    fn push(&mut self, lines: impl IntoIterator<Item = Line>) {
        for line in lines {
            let statement = match line {
                Line::Set(to, value) => Ins::Set(self.var(to), self.parts(&value)),
                Line::If(condition) => Ins::If(self.parts(&condition)),
                Line::ElseIf(condition) => Ins::ElseIf(self.parts(&condition)),
                Line::Else => Ins::Else,
                Line::EndIf => Ins::EndIf,
                Line::Return => Ins::Return,
                Line::Call(on, opcode, args) => {
                    let on = self.on(on);
                    Ins::Call(on, opcode, Some(self.args(&args)))
                }
                Line::Raw(statement) => statement,
            };
            self.statements.push(statement);
        }
    }

    /// The compiled bytes.
    #[must_use]
    pub fn bytes(&self) -> Vec<u8> {
        assemble(&self.statements)
    }

    /// The list of references, in its order.
    #[must_use]
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// The record of this script.
    #[must_use]
    pub fn record(&self, form_id: u32) -> RecordSpec {
        self.record_with(form_id, Some(&self.bytes()))
    }

    /// The record with other bytes in the place of the compiled ones, or without any.
    ///
    /// # Panics
    ///
    /// Panics when there are more bytes, variables or references than a record can count.
    #[must_use]
    pub fn record_with(&self, form_id: u32, bytes: Option<&[u8]>) -> RecordSpec {
        self.add_with(RecordSpec::new(b"SCPT", form_id), bytes)
    }

    /// The same record with this script at its end, as one of a quest or of a line of dialogue has it.
    #[must_use]
    pub fn add_to(&self, record: RecordSpec) -> RecordSpec {
        self.add_with(record, Some(&self.bytes()))
    }

    fn add_with(&self, record: RecordSpec, bytes: Option<&[u8]>) -> RecordSpec {
        let size = |len: usize| u32::try_from(len).expect("a small script");
        let header = script_header(
            size(self.entries.len()),
            size(bytes.map_or(0, <[u8]>::len)),
            size(self.variables.len()),
            0,
            1,
        );
        let mut record = record.sub(b"SCHR", &header);
        if let Some(bytes) = bytes {
            record = record.sub(b"SCDA", bytes);
        }
        for (index, (name, letter)) in (1..).zip(&self.variables) {
            record = record
                .sub(b"SLSD", &local_variable(index, u8::from(*letter == 's')))
                .sub(b"SCVR", format!("{name}\0").as_bytes());
        }
        for entry in &self.entries {
            record = match entry {
                Entry::Form(id) => record.sub(b"SCRO", &id.to_le_bytes()),
                Entry::Variable(index) => record.sub(b"SCRV", &index.to_le_bytes()),
            };
        }
        record
    }

    /// The number and the letter of a variable.
    fn own(&self, name: Name) -> (u16, char) {
        let at = self.variables.iter().position(|(other, _)| *other == name);
        let at = at.unwrap_or_else(|| panic!("there is no variable `{name}`"));
        let index = u16::try_from(at + 1).expect("a small script");
        (index, self.variables[at].1)
    }

    /// The number of an entry in the list of references, which gets it when it does not have it.
    fn entry(&mut self, entry: Entry) -> u16 {
        let there = self.entries.iter().position(|other| *other == entry);
        let at = there.unwrap_or_else(|| {
            self.entries.push(entry);
            self.entries.len() - 1
        });
        u16::try_from(at + 1).expect("a small script")
    }

    fn on(&mut self, on: On) -> Option<u16> {
        let entry = match on {
            On::Own => return None,
            On::Form(id) => Entry::Form(id),
            On::Held(name) => Entry::Variable(self.own(name).0.into()),
        };
        Some(self.entry(entry))
    }

    fn var(&mut self, var: Var) -> Vec<u8> {
        match var {
            Var::Own(name) => {
                let (index, letter) = self.own(name);
                arg::local(letter, index)
            }
            Var::Number(index) => arg::local('s', index),
            Var::Global(id) => arg::global(self.entry(Entry::Form(id))),
            Var::Of(on, index) => match self.on(on) {
                Some(entry) => arg::remote(entry, 's', index),
                None => arg::local('s', index),
            },
        }
    }

    fn parts(&mut self, parts: &[Part]) -> Vec<Vec<u8>> {
        let bytes = |part: &Part| match part {
            Part::Num(text) => tok::num(text),
            Part::Op(text) => tok::op(text),
            Part::Var(var) => self.var(*var),
            Part::Ref(on) => tok::reference(self.on(*on).unwrap_or(0)),
            Part::Call(on, opcode, args) => {
                let (on, args) = (self.on(*on), self.args(args));
                tok::call(on, *opcode, &args)
            }
            Part::Bytes(bytes) => bytes.clone(),
        };
        parts.iter().map(bytes).collect()
    }

    fn args(&mut self, args: &[Arg]) -> Vec<u8> {
        let bytes = |each: &Arg| match each {
            Arg::Int(number) => arg::int(*number),
            Arg::Float(number) => arg::float(*number),
            Arg::Var(var) => self.var(*var),
            Arg::Ref(on) => arg::reference(self.on(*on).unwrap_or(0)),
        };
        let parts: Vec<Vec<u8>> = args.iter().map(bytes).collect();
        arg::block(&parts)
    }
}
