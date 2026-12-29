// Ported-From: nvforever/nvforever-script-decode
// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) the NVForever contributors; adapted for this repository (see notices/nvforever/).

//! The function table the decoder and the decompiler look functions up in: opcode to row, name to opcode, and the
//! names of block events.
//!
//! The table is built from the catalogue of this crate ([`Catalogue`]), which is data: one file per function group.
//! `NVForever` loads its table from two JSON files it generated from the pages of a wiki and from its own reading of
//! shipped bytecode. Here only the shape and the loader are taken. The rows come from what this repository's
//! catalogue holds, each with a public source (`row.rs`), so a table with no real rows decodes every call with
//! tagged values and counts the opcodes it does not know.
//!
//! A row without an opcode is not in this table: compiled bytes cannot name it. Most rows from documentation are
//! such rows, because the pages that document a function rarely state its number.

use std::collections::{BTreeMap, HashMap};
use std::fmt;

use crate::catalogue::Catalogue;
use crate::row::{BlockEvent, Encoding, Function, Trailer};

/// A catalogue that cannot be made into a table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TableError {
    /// A row has an opcode that does not fit the 16 bits of a compiled statement.
    OpcodeTooWide {
        /// The row's name.
        name: String,
        /// The opcode.
        opcode: u32,
    },
    /// Two rows have one opcode.
    DuplicateOpcode {
        /// The opcode.
        opcode: u16,
    },
    /// Two block events have one code.
    DuplicateBlock {
        /// The event code.
        code: u16,
    },
}

impl fmt::Display for TableError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OpcodeTooWide { name, opcode } => {
                write!(f, "`{name}`: opcode {opcode:#x} does not fit 16 bits")
            }
            Self::DuplicateOpcode { opcode } => write!(f, "opcode {opcode:#06x} is in two rows"),
            Self::DuplicateBlock { code } => write!(f, "block event {code:#06x} is in two rows"),
        }
    }
}

impl std::error::Error for TableError {}

/// The function table.
#[derive(Debug, Clone, Default)]
pub struct FunctionTable {
    functions: BTreeMap<u16, Function>,
    blocks: BTreeMap<u16, BlockEvent>,
    by_name: HashMap<String, u16>,
}

impl FunctionTable {
    /// A table with no rows: every call decodes with tagged values.
    #[must_use]
    pub fn empty() -> Self {
        Self::default()
    }

    /// The table of every row and block event of a catalogue.
    ///
    /// # Errors
    ///
    /// Returns a [`TableError`] when a row's opcode is wider than 16 bits, or two rows or two block events share a
    /// number.
    pub fn from_catalogue(catalogue: &Catalogue) -> Result<Self, TableError> {
        let mut table = Self::default();
        for function in catalogue.functions() {
            let Some(wide) = function.opcode else {
                continue;
            };
            let opcode = u16::try_from(wide).map_err(|_| TableError::OpcodeTooWide {
                name: function.name.clone(),
                opcode: wide,
            })?;
            if table.functions.insert(opcode, function.clone()).is_some() {
                return Err(TableError::DuplicateOpcode { opcode });
            }
            for name in std::iter::once(&function.name).chain(&function.alias) {
                table
                    .by_name
                    .entry(name.to_ascii_lowercase())
                    .or_insert(opcode);
            }
        }
        for event in catalogue.blocks() {
            if table.blocks.insert(event.code, event.clone()).is_some() {
                return Err(TableError::DuplicateBlock { code: event.code });
            }
        }
        Ok(table)
    }

    /// The number of rows that have an opcode.
    #[must_use]
    pub fn len(&self) -> usize {
        self.functions.len()
    }

    /// Whether the table has no rows.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.functions.is_empty()
    }

    /// The row of an opcode.
    #[must_use]
    pub fn get(&self, opcode: u16) -> Option<&Function> {
        self.functions.get(&opcode)
    }

    /// The opcode of a function by its name or its alias, compared without regard to case. A row without an opcode
    /// has none.
    #[must_use]
    pub fn by_name(&self, name: &str) -> Option<u16> {
        self.by_name.get(&name.to_ascii_lowercase()).copied()
    }

    /// The encoding of parameter `position` (counted from 0) of `opcode`. An unknown opcode, and a position past the
    /// row's list, are tagged values.
    #[must_use]
    pub fn param_encoding(&self, opcode: u16, position: usize) -> Encoding {
        self.get(opcode)
            .and_then(|function| function.params.get(position))
            .map_or_else(Encoding::default, |param| param.encoding.clone())
    }

    /// What follows the parameters of `opcode`.
    #[must_use]
    pub fn trailer(&self, opcode: u16) -> &[Trailer] {
        self.get(opcode).map_or(&[], |function| &function.trailer)
    }

    /// The name of a block event.
    #[must_use]
    pub fn block_name(&self, code: u16) -> Option<&str> {
        self.blocks.get(&code).map(|event| event.name.as_str())
    }

    /// The row of a block event, with every name scripts may use for it.
    #[must_use]
    pub fn block_event(&self, code: u16) -> Option<&BlockEvent> {
        self.blocks.get(&code)
    }

    /// Whether the `Begin` statement of an event carries a parameter block.
    #[must_use]
    pub fn block_has_params(&self, code: u16) -> bool {
        self.blocks.get(&code).is_some_and(|event| event.params)
    }
}

#[cfg(test)]
mod tests;
