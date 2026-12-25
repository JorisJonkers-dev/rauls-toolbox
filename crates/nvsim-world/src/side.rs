// SPDX-License-Identifier: GPL-3.0-only

//! [`Side`]: how large the square of cells around a player is.

use std::fmt;

use nvsim_core::{HashState, StateHash};

/// How many cells long the side of the square of cells around a player is. It is an odd number, because the cell of the
/// player is in the middle, and at least 3, so that a player who is just beyond the border of that cell is still in the
/// square.
///
/// It is a part of the state: a save has it, and all machines of a session have the same.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Side(u8);

impl Side {
    /// The smallest.
    pub const LEAST: u8 = 3;
    /// The largest. The cost grows with the square of it.
    pub const MOST: u8 = 15;
    /// What a new game has: five by five cells. How many the game has is open, so it is a `[hypothesis]` (B3 of
    /// `docs/design/first-playable.md`).
    pub const DEFAULT: Self = Self(5);

    /// A side of so many cells.
    ///
    /// # Errors
    ///
    /// Returns [`NotASide`] when the number is even, below [`Side::LEAST`] or above [`Side::MOST`].
    pub fn new(cells: u8) -> Result<Self, NotASide> {
        let fits = cells % 2 == 1 && (Self::LEAST..=Self::MOST).contains(&cells);
        fits.then_some(Self(cells)).ok_or(NotASide(cells))
    }

    /// How many cells long it is.
    #[must_use]
    pub const fn cells(self) -> u8 {
        self.0
    }

    /// How many cells there are on each side of the one in the middle.
    pub(crate) const fn reach(self) -> u8 {
        self.0 / 2
    }
}

impl Default for Side {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl HashState for Side {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.0);
    }
}

/// A number that is no [`Side`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotASide(pub u8);

impl fmt::Display for NotASide {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "a square of {0} by {0} cells cannot be: its side has to be an odd number from {1} to {2}",
            self.0,
            Side::LEAST,
            Side::MOST
        )
    }
}

impl std::error::Error for NotASide {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_side_is_an_odd_number_from_3_to_15() {
        let sides: Vec<_> = (0..=u8::MAX).filter_map(|n| Side::new(n).ok()).collect();
        assert_eq!(sides, [3, 5, 7, 9, 11, 13, 15].map(Side));
        assert_eq!(sides.iter().map(|side| side.reach()).sum::<u8>(), 28);
        assert_eq!(Side::default(), Side::new(5).unwrap());
        assert_eq!(
            Side::new(4).unwrap_err().to_string(),
            "a square of 4 by 4 cells cannot be: its side has to be an odd number from 3 to 15"
        );
    }
}
