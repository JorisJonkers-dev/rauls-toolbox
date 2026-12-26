// SPDX-License-Identifier: GPL-3.0-only

//! The rules of the values that are not the same in every game.

use nvsim_core::{HashState, StateHash};

use super::ValueNames;
use super::worked_out::LINES;

/// The rules of the values that are not the same in every game. This crate knows no game and reads no setting: whoever
/// starts a game makes them once and hands them in with
/// [`hand_in`](crate::stores::rules::hand_in). By default nothing is known.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ValueRules {
    names: ValueNames,
    /// For each of [`LINES`] the base and the factor, each when it is known.
    lines: [[Option<f32>; 2]; LINES.len()],
}

impl ValueRules {
    /// The settings that these rules follow from. All of them are numbers with a fraction.
    pub fn settings() -> impl Iterator<Item = &'static str> {
        LINES.into_iter().flat_map(|line| [line.base, line.factor])
    }

    /// The rules with these names, and with the number of each of [`ValueRules::settings`]. A value whose setting has none stays unknown, and
    /// [`NoNumber::NoSetting`](crate::NoNumber::NoSetting) says so when somebody asks for it.
    #[must_use]
    pub fn new(names: ValueNames, number: impl Fn(&str) -> Option<f32>) -> Self {
        Self {
            names,
            lines: LINES.map(|line| [line.base, line.factor].map(&number)),
        }
    }

    /// What the values are called, and which there are.
    #[must_use]
    pub const fn names(&self) -> ValueNames {
        self.names
    }

    /// The base and the factor of the line at this place of [`LINES`].
    pub(crate) const fn line(&self, at: usize) -> [Option<f32>; 2] {
        self.lines[at]
    }
}

impl HashState for ValueRules {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.names);
        for number in self.lines.iter().flatten() {
            hash.put(number);
        }
    }
}
