// SPDX-License-Identifier: GPL-3.0-only

//! What one call into a mod may cost.

use serde::Deserialize;

/// The limits of one call into a mod. The units are the runtime's own, counted the same way
/// on every machine, so that a mod behaves the same for every player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Budget {
    /// The most steps of work in one call.
    pub steps: u64,
    /// The most memory the mod may hold, in bytes.
    pub memory_bytes: u64,
}

impl Budget {
    /// The limits a mod gets when whoever starts the host states no others.
    pub const DEFAULT: Self = Self {
        steps: 1_000_000,
        memory_bytes: 16 * 1024 * 1024,
    };
}

/// What the host gives to every mod. Whoever starts it can choose others; on every machine of a
/// session they have to be the same.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// The most that one call into a mod may cost.
    pub call: Budget,
    /// The most events and changed rows in one delivery. The rest waits for the next one.
    pub delivery: usize,
}

impl Limits {
    /// The limits when whoever starts the host states no others.
    ///
    /// A delivery is a list that a mod goes through once per tick. 256 is more than one tick of a
    /// quiet game brings, and few enough that a mod can look at all of them inside its budget.
    pub const DEFAULT: Self = Self {
        call: Budget::DEFAULT,
        delivery: 256,
    };
}

/// The limits that a manifest asks for. What it does not name is left to the host.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AskedBudget {
    /// The most steps of work in one call.
    pub steps: Option<u64>,
    /// The most memory the mod may hold, in bytes.
    pub memory_bytes: Option<u64>,
}

impl AskedBudget {
    /// The budget of the mod: what it asks for, and never more than `most`.
    #[must_use]
    pub fn within(self, most: Budget) -> Budget {
        let or = |asked: Option<u64>, most: u64| asked.map_or(most, |asked| asked.min(most));
        Budget {
            steps: or(self.steps, most.steps),
            memory_bytes: or(self.memory_bytes, most.memory_bytes),
        }
    }
}

/// What a call did cost.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Usage {
    /// The steps of work used.
    pub steps: u64,
    /// The most memory held during the call, in bytes.
    pub memory_bytes: u64,
}

impl Usage {
    /// Whether the usage stays inside a budget.
    #[must_use]
    pub fn within(self, budget: Budget) -> bool {
        self.steps <= budget.steps && self.memory_bytes <= budget.memory_bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mod_gets_what_it_asks_for_and_never_more_than_the_host_gives() {
        let most = Budget {
            steps: 50,
            memory_bytes: 100,
        };
        let asked = AskedBudget {
            steps: Some(10),
            memory_bytes: Some(900),
        };
        let given = Budget { steps: 10, ..most };
        assert_eq!(asked.within(most), given);
        assert_eq!(AskedBudget::default().within(most), most);
    }

    #[test]
    fn usage_at_the_limit_is_inside_and_one_over_is_not() {
        let budget = Budget {
            steps: 10,
            memory_bytes: 100,
        };
        assert!(
            Usage {
                steps: 10,
                memory_bytes: 100
            }
            .within(budget)
        );
        assert!(
            !Usage {
                steps: 11,
                memory_bytes: 100
            }
            .within(budget)
        );
        assert!(
            !Usage {
                steps: 10,
                memory_bytes: 101
            }
            .within(budget)
        );
    }
}
