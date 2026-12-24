// SPDX-License-Identifier: GPL-3.0-only

//! The ids that commands and events carry.

use std::fmt;
use std::str::FromStr;
use std::sync::Arc;

/// One step of the simulation, counted from the start of the game that is saved.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Tick(pub u64);

impl Tick {
    /// The tick after this one.
    #[must_use]
    pub const fn next(self) -> Self {
        Self(self.0.saturating_add(1))
    }
}

impl fmt::Display for Tick {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// A machine in a co-op session. The host hands the numbers out, and none is used twice in one session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PeerId(pub u16);

/// A part of the simulation that runs once per tick. The name is fixed in the code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SystemId(pub &'static str);

impl fmt::Display for SystemId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

/// The name of a [`Store`](crate::Store). It is fixed in the code and no two stores of a world share it. Stores are
/// hashed and visited in the order of their names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StoreId(pub &'static str);

impl fmt::Display for StoreId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

/// The id of a mod, as its manifest states it: lower case letters, digits and `-`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ModId(Arc<str>);

impl ModId {
    /// The id as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ModId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A text that is no id of a mod.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotAModId(pub String);

impl fmt::Display for NotAModId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "`{}` is not a mod id: only lower case letters, digits and `-` are allowed",
            self.0
        )
    }
}

impl std::error::Error for NotAModId {}

impl FromStr for ModId {
    type Err = NotAModId;

    fn from_str(text: &str) -> Result<Self, NotAModId> {
        let valid = !text.is_empty()
            && text
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
        if valid {
            Ok(Self(text.into()))
        } else {
            Err(NotAModId(text.to_owned()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mod_id_has_lower_case_letters_digits_and_dashes() {
        assert_eq!(
            "better-doors-2".parse::<ModId>().unwrap().as_str(),
            "better-doors-2"
        );
        for bad in ["", "Doors", "a b", "a/b", "a.b", "é"] {
            assert_eq!(bad.parse::<ModId>(), Err(NotAModId(bad.to_owned())));
        }
    }
}
