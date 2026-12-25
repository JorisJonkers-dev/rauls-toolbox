// SPDX-License-Identifier: GPL-3.0-only

//! What a mod says it keeps.

use std::collections::BTreeMap;
use std::fmt;

use nvsim_core::{HashState, StateHash};

use crate::limits::{MOST_NAME, MOST_NAMES};
use crate::problem::DataProblem;

/// The kind of a value. A value of another kind is never kept under the name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    /// A whole number of 64 bits.
    Int,
    /// A number with a fraction, of 64 bits.
    Float,
    /// A text.
    Text,
}

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Int => "a whole number",
            Self::Float => "a number with a fraction",
            Self::Text => "a text",
        })
    }
}

/// What has a value of its own under a name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Each {
    /// The game: there is one value.
    Game,
    /// Every form that the mod gave one.
    Form,
}

/// What a mod declares under one name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Field {
    /// The kind of value.
    pub kind: Kind,
    /// What has one.
    pub each: Each,
}

/// The data that a mod declares, with a version.
///
/// It exists so that the engine knows what every value is before a mod gives one, and can tell whether the data of a
/// save is the one that this mod knows. Every change of the names, or of what stands behind one, is a new version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Schema {
    version: u32,
    fields: BTreeMap<String, Field>,
}

impl Schema {
    /// A schema of this version, which counts from 1.
    ///
    /// # Errors
    ///
    /// Returns [`DataProblem::NoVersion`] for the version 0, [`DataProblem::BadName`] for a name that is not one to
    /// [`MOST_NAME`] lower case letters, digits and `_` with a letter first, [`DataProblem::Twice`] for a name that is
    /// there twice, and [`DataProblem::TooManyNames`].
    pub fn new(
        version: u32,
        fields: impl IntoIterator<Item = (String, Field)>,
    ) -> Result<Self, DataProblem> {
        if version == 0 {
            return Err(DataProblem::NoVersion);
        }
        let mut named = BTreeMap::new();
        for (name, field) in fields {
            if !is_name(&name) {
                return Err(DataProblem::BadName(name));
            }
            if named.len() == MOST_NAMES {
                return Err(DataProblem::TooManyNames);
            }
            if named.insert(name.clone(), field).is_some() {
                return Err(DataProblem::Twice(name));
            }
        }
        let fields = named;
        Ok(Self { version, fields })
    }

    /// The version.
    #[must_use]
    pub const fn version(&self) -> u32 {
        self.version
    }

    /// The names with what stands behind each, in the order of the names.
    #[must_use]
    pub const fn fields(&self) -> &BTreeMap<String, Field> {
        &self.fields
    }
}

fn is_name(text: &str) -> bool {
    let plain = |byte: u8| matches!(byte, b'a'..=b'z' | b'0'..=b'9' | b'_');
    text.len() <= MOST_NAME
        && text.starts_with(|c: char| c.is_ascii_lowercase())
        && text.bytes().all(plain)
}

impl HashState for Schema {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.version);
        hash.len(self.fields.len());
        for (name, Field { kind, each }) in &self.fields {
            hash.put(name);
            hash.put(&(*kind as u8));
            hash.put(&(*each as u8));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const COUNT: Field = Field {
        kind: Kind::Int,
        each: Each::Game,
    };

    fn named(names: &[&str]) -> Result<Schema, DataProblem> {
        Schema::new(1, names.iter().map(|name| ((*name).to_owned(), COUNT)))
    }

    #[test]
    fn a_name_is_a_plain_word_and_is_there_once() {
        let longest = "x".repeat(MOST_NAME);
        let schema = named(&["visits", "a", "last_2", &longest]).unwrap();
        assert_eq!(schema.version(), 1);
        assert_eq!(schema.fields().len(), 4);
        for bad in [
            "",
            "Visits",
            "2nd",
            "_a",
            "a b",
            "a-b",
            "é",
            &"x".repeat(65),
        ] {
            assert_eq!(named(&[bad]), Err(DataProblem::BadName(bad.to_owned())));
        }
        assert_eq!(named(&["a", "a"]), Err(DataProblem::Twice("a".to_owned())));
        assert_eq!(Schema::new(0, []), Err(DataProblem::NoVersion));
    }

    #[test]
    fn there_is_a_limit_on_the_names() {
        let many = |count: usize| {
            let fields = (0..count).map(|number| (format!("n{number}"), COUNT));
            Schema::new(1, fields)
        };
        assert!(many(MOST_NAMES).is_ok());
        assert_eq!(many(MOST_NAMES + 1), Err(DataProblem::TooManyNames));
    }
}
