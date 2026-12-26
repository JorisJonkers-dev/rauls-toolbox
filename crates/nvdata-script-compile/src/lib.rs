// SPDX-License-Identifier: GPL-3.0-only

//! Script text becomes a program: the plain language of the scripts of Fallout 3 and New Vegas.
//!
//! [`Compiler::compile`] gives the same [`Program`] that the decoder of `nvdata-script` gives for a compiled script,
//! so what runs or shows one takes the other. What a program does not hold stands beside it in [`Compiled`]: the name
//! of the script, its variables and its reference list.
//!
//! What the language accepts comes from public pages. The specs under `specs/script/` have the claims, and each rule
//! here names its claim. Where no page says what the original does, the script has a [`Problem`] with the words "not
//! known" ([`NotKnown`]), and in two cases a [`Note`] beside the program ([`Guess`]). The README has the list.
//!
//! The language of the script extender is not compiled yet. A script that uses it has one problem that says so.
//!
//! The crate reads nothing itself. The caller has the text, and tells through [`Forms`] and [`Numbers`] what the names
//! in it mean.

#![forbid(unsafe_code)]
#![allow(
    dead_code,
    reason = "the parts that use these words come with the next commits"
)]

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

use nvdata_script::unit::ScriptKind;
use nvdata_script::{BlockEvent, Catalogue, Function, Names};

pub use known::{Forms, Named, NoForms, NoNumbers, Numbers, OWN_NUMBERS, OwnNumbers, Remote};
pub use problem::{Guess, NotKnown, Note, Problem, What};

use blocks::BLOCKS;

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
