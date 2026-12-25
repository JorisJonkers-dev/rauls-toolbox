// SPDX-License-Identifier: GPL-3.0-only
//! What can be wrong with the file of a tree.

use std::fmt;

/// Why a file could not be read or written. Every place counts bytes from the start of the file.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum TreeError {
    /// The file does not start like the only version that is described.
    BadMagic,
    /// The file ends too early.
    Truncated {
        /// Where the reading of these bytes started.
        at: usize,
        /// How many were wanted there.
        needed: usize,
    },
    /// There cannot be so many of a thing in the bytes that are left.
    BadCount {
        /// What is counted.
        what: &'static str,
        /// How many the file says.
        count: u32,
        /// Where they should start.
        at: usize,
        /// The most that fit in the bytes from there.
        room: usize,
    },
    /// The file has more sections than [`MAX_SECTIONS`](crate::MAX_SECTIONS).
    TooManySections {
        /// Where the first one stands that is too many.
        at: usize,
    },
    /// More blocks are in each other than [`MAX_DEPTH`](crate::MAX_DEPTH).
    TooDeep {
        /// Where the innermost one starts.
        at: usize,
    },
    /// A section with a number that is not described. How long it is cannot be known, so the reading ends there.
    UnknownSection {
        /// Its number.
        number: u32,
        /// Where it starts.
        at: usize,
        /// The section in front of it.
        after: u32,
    },
    /// The end of a block that is not the innermost open one.
    WrongEnd {
        /// The number of the end.
        number: u32,
        /// Where it stands.
        at: usize,
        /// The innermost open block, if there is one.
        open: Option<u32>,
    },
    /// The file ends inside a block.
    NotClosed {
        /// The number of the block.
        number: u32,
        /// Where it starts.
        at: usize,
    },
    /// A section that every tree has is not there.
    Missing {
        /// Its number.
        number: u32,
        /// The block that it should be in, 0 for none.
        block: u32,
        /// Where that block starts.
        at: usize,
    },
    /// There are more or fewer of a section than the file says.
    Disagree {
        /// The number of the section that says how many.
        number: u32,
        /// How many it says.
        said: i32,
        /// How many there are.
        found: usize,
        /// Where it stands.
        at: usize,
    },
    /// A section holds another kind of value than it should, or has others inside and is no block. Only sections that were
    /// made in code can.
    WrongKind {
        /// Its number.
        number: u32,
        /// Where it stands.
        at: usize,
    },
    /// A number is none, or is above [`LARGEST`](crate::LARGEST).
    BadNumber {
        /// The section that it is in.
        number: u32,
        /// Where that section starts.
        at: usize,
    },
    /// The text of a curve cannot be read.
    BadCurve {
        /// The section that it is in.
        number: u32,
        /// Where in the file the reading stopped.
        at: usize,
        /// What should be there.
        expected: &'static str,
    },
}

/// The answer of a reader of this crate.
pub type Result<T> = std::result::Result<T, TreeError>;

impl fmt::Display for TreeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadMagic => f.write_str(
                "the file does not start with section 1000 and the text __IdvSpt_02_, the only version read",
            ),
            Self::Truncated { at, needed } => write!(
                f,
                "{needed} more bytes should follow at offset {at}, but the file ends before that"
            ),
            Self::BadCount {
                what,
                count,
                at,
                room,
            } => write!(
                f,
                "{count} {what} should follow at offset {at}, but there is room for {room} at most"
            ),
            Self::TooManySections { at } => write!(
                f,
                "the file has more than {} sections, the limit, at offset {at}",
                crate::MAX_SECTIONS
            ),
            Self::TooDeep { at } => write!(
                f,
                "the block at offset {at} is inside of {} others, the limit",
                crate::MAX_DEPTH
            ),
            Self::UnknownSection { number, at, after } => write!(
                f,
                "section {number} at offset {at}, after section {after}, is not known, so nothing behind it can be read"
            ),
            Self::WrongEnd { number, at, open } => {
                write!(f, "section {number} at offset {at} ends a block, but ")?;
                match open {
                    Some(open) => write!(f, "block {open} is open"),
                    None => f.write_str("none is open"),
                }
            }
            Self::NotClosed { number, at } => {
                write!(f, "block {number} at offset {at} has no end")
            }
            Self::Missing { number, block, at } => write!(
                f,
                "section {number} is missing in block {block} at offset {at}"
            ),
            Self::Disagree {
                number,
                said,
                found,
                at,
            } => write!(
                f,
                "section {number} at offset {at} says that there are {said}, but there are {found}"
            ),
            Self::WrongKind { number, at } => write!(
                f,
                "section {number} at offset {at} holds another kind of value than it should"
            ),
            Self::BadNumber { number, at } => write!(
                f,
                "section {number} at offset {at} has a number that is none, or far too large"
            ),
            Self::BadCurve {
                number,
                at,
                expected,
            } => write!(
                f,
                "the curve of section {number} should have {expected} at offset {at}"
            ),
        }
    }
}

impl std::error::Error for TreeError {}
