// SPDX-License-Identifier: GPL-3.0-only

//! What one call into a mod may cost.

use serde::Deserialize;

/// The limits of one call into a mod. The units are the runtime's own, counted the same way
/// on every machine, so that a mod behaves the same for every player.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Budget {
    /// The most steps of work in one call.
    pub fuel: u64,
    /// The most memory the mod may hold, in bytes.
    pub memory_bytes: u64,
}

impl Budget {
    /// The limits a mod gets when the host's policy states none.
    pub const DEFAULT: Self = Self {
        fuel: 1_000_000,
        memory_bytes: 16 * 1024 * 1024,
    };

    /// The smaller of two budgets, limit by limit. A mod never gets more than the policy
    /// allows, whatever its manifest asks for.
    #[must_use]
    pub fn min(self, other: Self) -> Self {
        Self {
            fuel: self.fuel.min(other.fuel),
            memory_bytes: self.memory_bytes.min(other.memory_bytes),
        }
    }
}

/// What a call did cost.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Usage {
    /// The steps of work used.
    pub fuel: u64,
    /// The most memory held during the call, in bytes.
    pub memory_bytes: u64,
}

impl Usage {
    /// Whether the usage stays inside a budget.
    #[must_use]
    pub fn within(self, budget: Budget) -> bool {
        self.fuel <= budget.fuel && self.memory_bytes <= budget.memory_bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_smaller_limit_wins_limit_by_limit() {
        let asked = Budget {
            fuel: 10,
            memory_bytes: 900,
        };
        let allowed = Budget {
            fuel: 50,
            memory_bytes: 100,
        };
        assert_eq!(
            asked.min(allowed),
            Budget {
                fuel: 10,
                memory_bytes: 100
            }
        );
    }

    #[test]
    fn usage_at_the_limit_is_inside_and_one_over_is_not() {
        let budget = Budget {
            fuel: 10,
            memory_bytes: 100,
        };
        assert!(
            Usage {
                fuel: 10,
                memory_bytes: 100
            }
            .within(budget)
        );
        assert!(
            !Usage {
                fuel: 11,
                memory_bytes: 100
            }
            .within(budget)
        );
        assert!(
            !Usage {
                fuel: 10,
                memory_bytes: 101
            }
            .within(budget)
        );
    }
}
