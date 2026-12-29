// SPDX-License-Identifier: GPL-3.0-only

//! Script text becomes a program: the plain language of the scripts of Fallout 3 and New Vegas.
//!
//! [`Compiler::compile`] gives the same [`Program`] that the decoder of `nvdata-script` gives for a compiled script,
//! so what runs or shows one takes the other. What a program does not hold stands beside it in [`Compiled`]: the name
//! of the script, its variables and its reference list.
//!
//! What the language accepts comes from public pages. The specs under `specs/script/` have the claims, and each rule
//! here names its claim. Where no page says what the original does, the script has a [`Problem`] with the words "not
//! known" ([`NotKnown`]). A [`Note`] beside the program says where an author can expect another order of two operators
//! than the game has ([`Order`]). The README has the list.
//!
//! The language of the script extender is not compiled yet. A script that uses it has one problem that says so.
//!
//! The crate reads nothing itself. The caller has the text, and tells through [`Forms`] and [`Numbers`] what the names
//! in it mean.

#![forbid(unsafe_code)]

mod blocks;
mod call;
mod known;
mod near;
mod outline;
mod problem;
mod scope;
mod value;
pub mod words;

use std::collections::HashMap;
use std::hash::Hash;

use nvdata_script::ir::{Arm, Block, Expr, Program, Stmt};
use nvdata_script::unit::{Header, RefSlot, ScriptKind, ScriptUnit, UnitOwner, VarDecl};
use nvdata_script::{BlockEvent, Catalogue, Function, Names};

pub use known::{Forms, Named, NoForms, NoNumbers, Numbers, OWN_NUMBERS, OwnNumbers, Remote};
pub use problem::{NotKnown, Note, Order, Problem, What};

use blocks::BLOCKS;
use outline::{Outline, Phrase, Statement};
use problem::Found;
use scope::{Cursor, Scope, wrong};
use words::Place;

/// The longest script text, in bytes. The limit is ours: no page gives one for a script of a plugin. A file of the
/// script runner has at most 16,384 (jip-script-runner), so this leaves room.
pub const MAX_TEXT: usize = 1 << 20;

/// What kind of script a text is. The text does not say it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    /// A script with a name, variables and blocks, of this type.
    Script(ScriptKind),
    /// The lines of a result script, such as that of a quest stage: statements only.
    Result,
}

/// A compiled script.
#[derive(Debug, Clone, PartialEq)]
pub struct Compiled<F> {
    /// The name that the script gives itself. A result script has none.
    pub name: Option<String>,
    /// Its variables, in the order in which it declares them.
    pub variables: Vec<VarDecl>,
    /// The forms and `ref` variables that the program names by their place in this list, from 1.
    pub refs: Vec<RefSlot<F>>,
    /// The program.
    pub program: Program,
    /// Where an author can expect another order of two operators, in the order of the text.
    pub notes: Vec<Note>,
}

impl<F: Copy> Compiled<F> {
    /// The script as a unit of a record, without compiled bytes: what the readers of a program look names up in.
    #[must_use]
    pub fn unit(&self, owner: UnitOwner<F>, kind: ScriptKind) -> ScriptUnit<F> {
        let count = |length: usize| u32::try_from(length).unwrap_or(u32::MAX);
        ScriptUnit {
            owner,
            kind,
            header: Header {
                ref_count: count(self.refs.len()),
                variable_count: count(self.variables.len()),
                ..Header::default()
            },
            variables: self.variables.clone(),
            refs: self.refs.clone(),
            has_compiled: false,
            bytes: Vec::new(),
            source: None,
        }
    }
}

/// Compiles script texts. `F` is the id of a form.
pub struct Compiler<'a, F> {
    /// The rows by every name, in small letters.
    rows: HashMap<String, &'a Function>,
    /// The rows of block types by name, in small letters.
    blocks: HashMap<String, &'a BlockEvent>,
    /// The documented functions by name, in small letters, each as its page writes it.
    listed: HashMap<String, &'a str>,
    forms: &'a dyn Forms<F>,
    numbers: &'a dyn Numbers,
}

impl<'a, F: Copy + Eq + Hash> Compiler<'a, F> {
    /// A compiler that knows the functions of a catalogue.
    #[must_use]
    pub fn new(
        catalogue: &'a Catalogue,
        forms: &'a dyn Forms<F>,
        numbers: &'a dyn Numbers,
    ) -> Self {
        let mut rows = HashMap::new();
        for row in catalogue.functions() {
            for name in row.names() {
                rows.entry(name.to_ascii_lowercase()).or_insert(row);
            }
        }
        let mut blocks = HashMap::new();
        for row in catalogue.blocks() {
            blocks.entry(row.name.to_ascii_lowercase()).or_insert(row);
        }
        Self {
            rows,
            blocks,
            listed: HashMap::new(),
            forms,
            numbers,
        }
    }

    /// Adds the names of every documented function. A script that calls one without a row is then told that the
    /// function exists, and a misspelled name finds more names that are near it.
    #[must_use]
    pub fn with_names(mut self, names: &'a Names) -> Self {
        let names = names.functions.iter().map(|function| &function.name[..]);
        self.listed = names
            .map(|name| (name.to_ascii_lowercase(), name))
            .collect();
        self
    }

    /// Compiles a text. `nvdata_text::decode` makes one from the bytes of a file.
    ///
    /// # Errors
    ///
    /// Returns every mistake, in the order of the text. In one line only the first is told when nothing behind it can
    /// be read without it.
    pub fn compile(&self, text: &str, shape: Shape) -> Result<Compiled<F>, Vec<Problem>> {
        if text.len() > MAX_TEXT {
            let start = Place { line: 1, column: 1 };
            return Err(vec![Problem::new(start, "", What::TextTooLong)]);
        }
        let mut found = Found::default();
        let lines = words::lines(text, &mut found);
        let outline = outline::read(lines, shape, &mut found);
        let mut scope = Scope::new(self, found);
        for (kind, name) in &outline.variables {
            scope.declare(*kind, name, outline.name.as_ref());
        }
        let program = scope.program(&outline, shape);
        if !scope.found.is_empty() {
            return Err(scope.found.finish());
        }
        let (variables, refs, mut notes) = scope.into_lists();
        notes.sort_by_key(|note| note.place);
        Ok(Compiled {
            name: outline.name.map(|name| name.text.to_owned()),
            variables,
            refs,
            program,
            notes,
        })
    }

    /// The row that a name calls.
    fn row(&self, name: &str) -> Option<&'a Function> {
        self.rows.get(&name.to_ascii_lowercase()).copied()
    }

    /// The row of a block type.
    fn block(&self, name: &str) -> Option<&'a BlockEvent> {
        self.blocks.get(&name.to_ascii_lowercase()).copied()
    }

    /// Whether a page documents a function of this name.
    fn is_listed(&self, name: &str) -> bool {
        self.listed.contains_key(&name.to_ascii_lowercase())
    }

    /// The names of the functions that a script can call, for a near name.
    fn function_names(&self) -> impl Iterator<Item = &str> {
        let rows = self.rows.values().flat_map(|row| row.names());
        rows.chain(self.listed.values().copied())
    }

    fn near_block(&self, name: &str) -> Option<String> {
        let rows = self.blocks.values().map(|row| &row.name[..]);
        near::near(name, BLOCKS.iter().map(|block| block.name).chain(rows))
    }
}

impl<'a, F: Copy + Eq + Hash> Scope<'_, 'a, F> {
    /// The program of a script. Where a line has a problem, something stands in its place: such a program is never
    /// returned to a caller.
    fn program(&mut self, outline: &Outline<'a>, shape: Shape) -> Program {
        // `[observed]`: the list of forms begins with those that a statement calls something on. What else the script
        // names follows in the order of the text (the observation `script-reference-list-order`).
        self.enter_callers(&outline.outside);
        for section in &outline.sections {
            self.enter_callers(&section.body);
        }
        let top = self.statements(&outline.outside);
        let kind = match shape {
            Shape::Script(kind) => kind,
            Shape::Result => ScriptKind::Object,
        };
        let mut blocks = Vec::new();
        for section in &outline.sections {
            let (event, params) = self
                .line(&section.head, |scope, _| scope.head(&section.head, kind))
                .unwrap_or_default();
            blocks.push(Block {
                event,
                params,
                body: self.statements(&section.body),
            });
        }
        Program {
            script_name: outline.name.is_some(),
            blocks,
            top,
        }
    }

    /// `If`s stand inside each other, so this calls itself for each of them. What a line needs is in a function of its own,
    /// and its room on the stack is not taken once for each `If` around it.
    fn statements(&mut self, statements: &[Statement<'a>]) -> Vec<Stmt> {
        let mut out = Vec::with_capacity(statements.len());
        for statement in statements {
            if let Statement::If { arms, otherwise } = statement {
                let mut read = Vec::with_capacity(arms.len());
                for arm in arms {
                    let cond = self.condition(&arm.condition);
                    let body = self.statements(&arm.body);
                    read.push(Arm { cond, body });
                }
                let otherwise = otherwise.as_ref().map(|body| self.statements(body));
                out.push(Stmt::If {
                    arms: read,
                    otherwise,
                });
            } else {
                self.of_one_line(statement, &mut out);
            }
        }
        out
    }

    /// A statement that has no others in it.
    #[inline(never)]
    fn of_one_line(&mut self, statement: &Statement<'a>, out: &mut Vec<Stmt>) {
        out.extend(match statement {
            // It holds others.
            Statement::If { .. } => None,
            Statement::Return => Some(Stmt::Return),
            Statement::Call(phrase) => self
                .line(phrase, Self::statement)
                .map(|call| Stmt::Call { call }),
            Statement::Set(phrase) => self.line(phrase, |scope, cursor| {
                let target = scope.target(cursor)?;
                match cursor.next() {
                    Some(word) if word.is("To") => {}
                    Some(word) => return Err(wrong(&word, What::Expected("`To`"))),
                    None => return Err(cursor.expected("`To`")),
                }
                let expr = scope.value(cursor)?;
                Ok(Stmt::Set { target, expr })
            }),
        });
    }

    #[inline(never)]
    fn condition(&mut self, phrase: &Phrase<'a>) -> Expr {
        self.line(phrase, Self::value).unwrap_or_default()
    }

    /// Reads one line and keeps its problem.
    fn line<T>(
        &mut self,
        phrase: &Phrase<'a>,
        read: impl FnOnce(&mut Self, &mut Cursor<'_, 'a>) -> Result<T, Problem>,
    ) -> Option<T> {
        if !phrase.sound {
            return None;
        }
        let mut cursor = Cursor::new(&phrase.words, phrase.end);
        match read(self, &mut cursor) {
            Ok(done) => Some(done),
            Err(problem) => {
                self.found.add(problem);
                None
            }
        }
    }
}

#[cfg(test)]
mod tests;
