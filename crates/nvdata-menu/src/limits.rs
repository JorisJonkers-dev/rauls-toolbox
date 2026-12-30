// SPDX-License-Identifier: GPL-3.0-only

//! How much a menu file may ask for. The numbers are aims of this engine and say nothing about the original games.

/// The limits of one menu with all the files that it puts in. Each is checked before anything is kept.
///
/// Whatever a caller sets, no more is taken than 256 MiB together, 256 elements and 64 files in each other, and 10,000
/// files: whoever walks a document goes down into it by recursion, and places are counted in few bits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Limits {
    /// Bytes of one file.
    pub file_bytes: usize,
    /// Bytes of all files of the menu together, those that were read and left out counted too.
    pub all_bytes: usize,
    /// Elements of the menu with all its files. The first screen of New Vegas has 38,000 with the two mods for menus that most
    /// players have, and twice as many are let through. Beyond that a file or a list of pieces is broken or a trap: it would hold
    /// up the frame in which it is read and take memory for tiles that nobody can look at.
    pub elements: usize,
    /// How deep elements may lie in each other, counted through the files.
    pub depth: usize,
    /// How many files the menu may put in, those that were left out counted too. A file counts each time that it is put in:
    /// the menus of the games put the same few small files, a line or a frame, in more than a hundred places.
    pub files: usize,
    /// How deep files may lie in each other.
    pub nested: usize,
    /// How many notes are kept; further ones are only counted.
    pub notes: usize,
}

impl Limits {
    /// These limits, each no higher than what a document can hold.
    pub(crate) fn held(&self) -> Self {
        Self {
            all_bytes: self.all_bytes.min(256 << 20),
            depth: self.depth.min(256),
            files: self.files.min(10_000),
            nested: self.nested.min(64),
            ..self.clone()
        }
    }
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            file_bytes: 2 << 20,
            all_bytes: 16 << 20,
            elements: 80_000,
            depth: 64,
            files: 1_000,
            nested: 8,
            notes: 100,
        }
    }
}
