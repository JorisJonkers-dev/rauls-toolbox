// SPDX-License-Identifier: GPL-3.0-only

//! What the values are called in the game that is played, and which of them it has.

use nvsim_core::{HashState, StateHash};

use crate::{ActorValue, NoSuchValue};

/// What the values are called. Nearly every number means the same in both games. For the few that do not, whoever starts
/// a game says the name, and with it how many values the game has. By default the names are those of [`ActorValue`].
///
/// A text for a person takes the name from here. What is stored, worked out and sent are the numbers alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ValueNames {
    count: u8,
    own: &'static [(u8, &'static str)],
}

impl Default for ValueNames {
    fn default() -> Self {
        Self {
            count: ActorValue::DAMAGE_THRESHOLD.code() + 1,
            own: &[],
        }
    }
}

impl ValueNames {
    /// The names of a game with this many values, at most [`ActorValue::COUNT`], in which these numbers have a name of
    /// their own.
    #[must_use]
    pub fn new(count: u8, own: &'static [(u8, &'static str)]) -> Self {
        let all = Self::default().count;
        let count = count.min(all);
        Self { count, own }
    }

    /// The name of a value.
    #[must_use]
    pub fn name(self, value: ActorValue) -> &'static str {
        let mut own = self.own.iter();
        let own = own.find(|(code, _)| *code == value.code());
        own.map_or_else(|| value.name(), |(_, name)| *name)
    }

    /// The value with this number, when the game has it.
    ///
    /// # Errors
    ///
    /// Returns [`NoSuchValue`] when it does not.
    pub fn value(self, code: impl Into<i64>) -> Result<ActorValue, NoSuchValue> {
        let code = code.into();
        let count = i64::from(self.count);
        let value = ActorValue::new(code).ok().filter(|_| code < count);
        value.ok_or(NoSuchValue {
            code,
            last: count - 1,
        })
    }
}

impl HashState for ValueNames {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.count);
        hash.len(self.own.len());
        for (code, name) in self.own {
            hash.put(code);
            hash.put(*name);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OLDER: &[(u8, &str)] = &[(41, "Slings"), (72, "Ignore Rain")];

    #[test]
    fn a_game_has_names_of_its_own_for_some_values_and_the_others_keep_theirs() {
        let (usual, older) = (ValueNames::default(), ValueNames::new(73, OLDER));
        for value in ActorValue::all() {
            assert_eq!(usual.name(value), value.to_string());
            let own = OLDER.iter().find(|(code, _)| *code == value.code());
            let expected = own.map_or_else(|| usual.name(value), |(_, name)| name);
            assert_eq!(older.name(value), expected);
        }
    }

    #[test]
    fn a_game_has_only_so_many_values() {
        let (usual, older) = (ValueNames::default(), ValueNames::new(73, OLDER));
        assert_eq!(older.value(72), Ok(ActorValue::IGNORE_CRIPPLED_LIMBS));
        assert_eq!(usual.value(73), Ok(ActorValue::DEHYDRATION));
        for (names, last) in [(usual, 76), (older, 72), (ValueNames::new(200, &[]), 76)] {
            for code in [-1, last + 1, i64::MAX] {
                assert_eq!(names.value(code), Err(NoSuchValue { code, last }));
            }
        }
        let refused = older.value(73).unwrap_err().to_string();
        assert_eq!(refused, "there is no actor value 73: they go from 0 to 72");
    }
}
