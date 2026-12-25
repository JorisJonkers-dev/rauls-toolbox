// SPDX-License-Identifier: GPL-3.0-only

//! Why something cannot be kept.

use std::fmt;

use nvdata_resolve::FormId;

use crate::limits::{MOST_NAME, MOST_NAMES, MOST_SOURCE, MOST_TEXT};
use crate::schema::Kind;

/// Why data was not kept, changed or found. As text it is fit to be shown, whatever a mod wrote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DataProblem {
    /// A schema has the version 0.
    NoVersion,
    /// This cannot be the name of a value.
    BadName(String),
    /// A schema has a name twice.
    Twice(String),
    /// A schema has more than [`MOST_NAMES`].
    TooManyNames,
    /// The text that says where a mod came from, or its version, is longer than [`MOST_SOURCE`].
    BadSource,
    /// Whoever asks is no code mod, and nobody else has data here.
    NoMod,
    /// Whoever asks to remove the data of a mod is a mod itself, or a guest in a session.
    NotForYou,
    /// Nothing is kept for the mod. It has to declare its data first.
    NoData,
    /// The mod declared no such name.
    Undeclared(String),
    /// The value is of another kind than the mod declared.
    WrongKind {
        /// The name.
        name: String,
        /// What it declared.
        declared: Kind,
        /// What it gave.
        given: Kind,
    },
    /// There is a value for each form, and no form was named.
    NeedsForm(String),
    /// There is one value for the game, and a form was named.
    TakesNoForm(String),
    /// There is no such form.
    NoForm(FormId),
    /// The value is not a number. Two machines can disagree on what follows from it.
    NotANumber,
    /// The text is longer than [`MOST_TEXT`].
    TextTooLong,
    /// The mod would keep more values than it may.
    TooMany(u32),
    /// The mod would keep more bytes than it may.
    TooLarge(u64),
    /// The data has another schema than the mod.
    OtherSchema {
        /// The version of the data.
        kept: u32,
        /// The version of the mod.
        now: u32,
    },
    /// The data has the version of the mod and other names, so the author forgot to raise it.
    SameVersion(u32),
    /// The data is of a mod with the same id from somewhere else, and nobody agreed that this one gets it.
    OtherSource {
        /// Where the mod came from that has the data.
        kept: String,
        /// Where this one came from.
        now: String,
    },
    /// The data is not the one that the change was made for.
    ChangedSince,
    /// New data is about a form that the old data has nothing about.
    NotFromThere,
}

impl fmt::Display for DataProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoVersion => f.write_str("the version of the data counts from 1"),
            Self::BadName(name) => write!(
                f,
                "{} is not a name for data: it has 1 to {MOST_NAME} lower case letters, digits and `_`, and starts \
                 with a letter",
                quoted(name)
            ),
            Self::Twice(name) => write!(f, "the data {} is there twice", quoted(name)),
            Self::TooManyNames => write!(f, "a mod can declare {MOST_NAMES} names, and no more"),
            Self::BadSource => write!(
                f,
                "where a mod came from, and its version, are texts of at most {MOST_SOURCE} bytes"
            ),
            Self::NoMod => f.write_str("only a code mod has data of its own"),
            Self::NotForYou => f.write_str(
                "only the player can remove the data of a mod, and in a session only the host",
            ),
            Self::NoData => f.write_str("the mod has no data in this game"),
            Self::Undeclared(name) => {
                write!(f, "the mod declared no data with the name {}", quoted(name))
            }
            Self::WrongKind {
                name,
                declared,
                given,
            } => write!(f, "{} is {declared}, and not {given}", quoted(name)),
            Self::NeedsForm(name) => write!(
                f,
                "{} is kept for each form, and no form was named",
                quoted(name)
            ),
            Self::TakesNoForm(name) => write!(
                f,
                "{} is one value for the game, and a form was named",
                quoted(name)
            ),
            Self::NoForm(form) => write!(f, "there is no form with the id {form}"),
            Self::NotANumber => f.write_str("the value is not a number (NaN)"),
            Self::TextTooLong => write!(f, "a text has at most {MOST_TEXT} bytes"),
            Self::TooMany(most) => write!(f, "the mod can keep {most} values, and no more"),
            Self::TooLarge(most) => write!(f, "the mod can keep {most} bytes, and no more"),
            Self::OtherSchema { kept, now } => write!(
                f,
                "the data in the game has version {kept}, and the mod has version {now}"
            ),
            Self::SameVersion(version) => write!(
                f,
                "the data in the game has version {version} like that of the mod, and other names: the author of the \
                 mod has to raise the version with every change"
            ),
            Self::OtherSource { kept, now } => write!(
                f,
                "the data in the game is of a mod from {}, and this one with the same id is from {}",
                quoted(kept),
                quoted(now)
            ),
            Self::ChangedSince => {
                f.write_str("the data is not the one any more that this was made for")
            }
            Self::NotFromThere => {
                f.write_str("the new data is about a form that the old data has nothing about")
            }
        }
    }
}

impl std::error::Error for DataProblem {}

/// A text of a mod in quotes, on one line and cut after [`MOST_SOURCE`] characters.
pub(crate) fn quoted(text: &str) -> String {
    let end = text.char_indices().nth(MOST_SOURCE);
    let start = end.map_or(text, |(end, _)| &text[..end]);
    format!("`{}`", start.escape_default())
}
