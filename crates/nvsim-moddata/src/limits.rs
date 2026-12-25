// SPDX-License-Identifier: GPL-3.0-only

//! How much a mod can keep.

use crate::data::Used;
use crate::problem::DataProblem;

/// The most bytes of the name of a value.
pub const MOST_NAME: usize = 64;

/// The most names that a mod can declare.
pub const MOST_NAMES: usize = 256;

/// The most bytes of one text. It is what crosses the border of a mod in one value.
pub const MOST_TEXT: usize = 64 * 1024;

/// The most bytes of the text that says where a mod came from, and of the version of a mod.
pub const MOST_SOURCE: usize = 200;

/// How much one mod can keep. Whoever runs the mods chooses it, the same for every machine of a session, and it is part
/// of the state: a command that goes over it is refused on every machine alike.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DataLimits {
    /// How many values: one for the game counts once, and one for each form counts for every form that has it.
    pub values: u32,
    /// How many bytes: those of every name and of every value. A number has 8.
    pub bytes: u64,
}

impl DataLimits {
    /// The limits when nobody states others. They are guesses, and nothing depends on the numbers.
    pub const DEFAULT: Self = Self {
        // A few values for every form that a player meets in a long game.
        values: 16 * 1024,
        // A hundred mods that fill theirs up still make a save of a tenth of what a save can hold.
        bytes: 1024 * 1024,
    };

    /// What nobody can go over, whatever is stated. A save with more of one mod is damaged.
    pub const MOST: Self = Self {
        values: 256 * 1024,
        bytes: 64 * 1024 * 1024,
    };

    /// The smaller one of each.
    #[must_use]
    pub(crate) fn min(self, other: Self) -> Self {
        Self {
            values: self.values.min(other.values),
            bytes: self.bytes.min(other.bytes),
        }
    }

    /// Refuses more than this.
    pub(crate) const fn hold(self, used: Used) -> Result<(), DataProblem> {
        if used.values > self.values {
            Err(DataProblem::TooMany(self.values))
        } else if used.bytes > self.bytes {
            Err(DataProblem::TooLarge(self.bytes))
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mod_keeps_16384_values_when_nobody_states_another_limit() {
        let held = |values| DataLimits::DEFAULT.hold(Used { values, bytes: 0 });
        assert_eq!(held(16_384), Ok(()));
        assert_eq!(held(16_385), Err(DataProblem::TooMany(16_384)));
    }
}
