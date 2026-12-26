// SPDX-License-Identifier: GPL-3.0-only
//! What can be wrong with a file of a face.

use std::fmt;

/// Why a file could not be read or written. Every place counts bytes from the start of the file.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum FaceError {
    /// The file does not start with the eight letters of its kind.
    BadMagic {
        /// The letters that were expected.
        expected: &'static str,
    },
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
    /// There are more of a thing than this reader takes.
    TooMany {
        /// What is counted.
        what: &'static str,
        /// How many the file says.
        count: u32,
        /// The limit.
        limit: usize,
    },
    /// A number names something that is not there.
    NotThere {
        /// What is named.
        what: &'static str,
        /// Its number in the file.
        number: u32,
        /// Where that number stands.
        at: usize,
        /// How many there are.
        of: usize,
    },
    /// A number is none, or is above [`LARGEST`](crate::LARGEST).
    BadNumber {
        /// What the number is for.
        what: &'static str,
        /// Where it stands.
        at: usize,
    },
    /// Two parts of the file disagree on how many there are of a thing.
    Disagree {
        /// What is counted.
        what: &'static str,
        /// How many one part says.
        one: usize,
        /// How many the other says.
        other: usize,
        /// Where the second one stands.
        at: usize,
    },
    /// The values to be written do not fit together, or do not fit their fields.
    CannotWrite(&'static str),
}

/// The answer of a reader or a writer of this crate.
pub type Result<T> = std::result::Result<T, FaceError>;

impl fmt::Display for FaceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadMagic { expected } => {
                write!(f, "the file does not start with {expected}")
            }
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
            Self::TooMany { what, count, limit } => {
                write!(
                    f,
                    "the file has {count} {what}, more than the limit of {limit}"
                )
            }
            Self::NotThere {
                what,
                number,
                at,
                of,
            } => write!(
                f,
                "offset {at} names {what} number {number}, but there are {of}"
            ),
            Self::BadNumber { what, at } => {
                write!(f, "{what} at offset {at} is no number, or far too large")
            }
            Self::Disagree {
                what,
                one,
                other,
                at,
            } => write!(
                f,
                "the file starts with {one} {what}, but {other} are used up to offset {at}"
            ),
            Self::CannotWrite(why) => write!(f, "cannot be written: {why}"),
        }
    }
}

impl std::error::Error for FaceError {}
