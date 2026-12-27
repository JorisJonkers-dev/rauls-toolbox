// SPDX-License-Identifier: GPL-3.0-only

//! What a compiler has to be told: the forms that a script names, and the numbers that stand in a program.

use std::collections::{BTreeSet, HashMap};
use std::ops::RangeInclusive;

use nvdata_script::ir::VarLetter;
use nvdata_script::{Catalogue, Function, SYNTHETIC_OPCODES_FROM};

use crate::blocks::BLOCKS;

/// What a name of a form stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Named<F> {
    /// A form.
    Form(F),
    /// A global variable, which is a form with a value.
    Global(F),
}

/// A variable of the script of a form, as that script declares it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Remote {
    /// Its number in that script.
    pub index: u16,
    /// Its letter: [`VarLetter::Short`] for an integer, [`VarLetter::Float`] for the others.
    pub letter: VarLetter,
}

/// The forms of the load order, as a script names them. `F` is the id of a form.
///
/// Every name is compared without regard to case. The word `player` is a name like any other here: it always means the
/// player (language-expressions-and-calls C20), so it always has an answer.
pub trait Forms<F> {
    /// The form with this editor id.
    fn form(&self, name: &str) -> Option<Named<F>>;

    /// A variable of the script of a form.
    fn variable(&self, form: F, name: &str) -> Option<Remote>;

    /// The number of a word in a list such as the actor values. `kind` is the list, as the row of the function names it.
    fn code(&self, _kind: &str, _word: &str) -> Option<u16> {
        None
    }

    /// The editor id that is nearly this name, for the message that there is no form with it.
    fn near(&self, _name: &str) -> Option<String> {
        None
    }
}

/// No forms.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoForms;

impl<F> Forms<F> for NoForms {
    fn form(&self, _name: &str) -> Option<Named<F>> {
        None
    }

    fn variable(&self, _form: F, _name: &str) -> Option<Remote> {
        None
    }
}

/// The numbers of functions and block types that the catalogue does not have.
///
/// A program names both by a number. The number of a row always comes first; this is asked for the others, such as the
/// functions of an extender, whose numbers no page states.
pub trait Numbers {
    /// The number of a function whose row has no opcode.
    fn function(&self, row: &Function) -> Option<u16>;

    /// The number of a documented block type that has no row. The name is the documented one.
    fn block(&self, name: &str) -> Option<u16>;
}

/// No numbers: a script that needs one has a mistake, and it is not known.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoNumbers;

impl Numbers for NoNumbers {
    fn function(&self, _row: &Function) -> Option<u16> {
        None
    }

    fn block(&self, _name: &str) -> Option<u16> {
        None
    }
}

/// The numbers that [`OwnNumbers`] gives.
///
/// The page of the opcode ranges gives everything up to 0x435C to the game, the extender or a plugin, with gaps, and
/// nothing above it to anybody: `[documented]`, <https://geckwiki.com/index.php?title=NVSE_Opcode_Base>, saved
/// 2026-11-21. The range begins well above it, because plugins still get new ones, and ends where the made-up rows of
/// `nvdata-script` begin.
pub const OWN_NUMBERS: RangeInclusive<u16> = 0x8000..=0xFEFF;

const _: () = assert!((*OWN_NUMBERS.end() as u32) < SYNTHETIC_OPCODES_FROM);

/// Numbers of our own for every function whose row has none, and for every documented block type.
///
/// They are the same each time for the same catalogue, and others as soon as it has another row. So they are for one
/// run of a program: **never write one to a file**. They say nothing about the game: the original has other numbers for
/// the same functions, and a compiled script of a plugin never has these.
#[derive(Debug, Clone, Default)]
pub struct OwnNumbers {
    /// By the name of the row in small letters.
    functions: HashMap<String, u16>,
    /// In the order of the list of block types.
    blocks: Vec<u16>,
}

impl OwnNumbers {
    /// Numbers for the rows of a catalogue. A row beyond the range gets none.
    #[must_use]
    pub fn new(catalogue: &Catalogue) -> Self {
        let taken: BTreeSet<u32> = catalogue.functions().filter_map(|row| row.opcode).collect();
        let free = OWN_NUMBERS.filter(|&number| !taken.contains(&u32::from(number)));
        let rows = catalogue.functions().filter(|row| row.opcode.is_none());
        let names = rows.map(|row| row.name.to_ascii_lowercase());
        let taken: BTreeSet<u16> = catalogue.blocks().map(|row| row.code).collect();
        let free_for_blocks = OWN_NUMBERS.filter(|number| !taken.contains(number));
        Self {
            functions: names.zip(free).collect(),
            blocks: free_for_blocks.take(BLOCKS.len()).collect(),
        }
    }
}

impl Numbers for OwnNumbers {
    fn function(&self, row: &Function) -> Option<u16> {
        self.functions.get(&row.name.to_ascii_lowercase()).copied()
    }

    fn block(&self, name: &str) -> Option<u16> {
        let at = BLOCKS.iter().position(|block| block.name == name)?;
        self.blocks.get(at).copied()
    }
}

#[cfg(test)]
mod tests;
