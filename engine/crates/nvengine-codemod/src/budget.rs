// SPDX-License-Identifier: GPL-3.0-only

//! What a mod may cost.
//!
//! Steps, memory, commands and calls are counted apart, because one number cannot stand for all of
//! them. None of them is a time, so the same call costs the same on every machine.

use std::fmt;

use nvsim_moddata::DataLimits;
use serde::Deserialize;

/// The most that something may cost: one call into a mod, or all of them in one tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Budget {
    /// Steps of work, in the unit of the runtime. A runtime counts them the same way on every
    /// machine, and charges a built-in function by what it gives.
    pub steps: u64,
    /// The memory that the mod holds at one time, in bytes.
    pub memory_bytes: u64,
    /// Calls that write.
    pub commands: u32,
    /// Calls to the host: of the function table, those that write included, and for the log.
    pub calls: u32,
}

/// What the host gives to every mod. Whoever starts it can choose others; on every machine of a
/// session they have to be the same.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// The most that one call into a mod may cost.
    pub call: Budget,
    /// The most that all calls of a mod in one tick may cost, so that many small ones cannot add up
    /// to a slow frame. A call only starts when all the steps and calls to the host that it may use
    /// are left; otherwise the mod is not called again before the next tick. So no call fails
    /// because of those before it. A command beyond its limit is dropped, and the mod is told.
    pub tick: Budget,
    /// The most that a mod may cost while it brings its data to a new schema. That is once in a
    /// game and before its first tick, so no frame waits for it, and the manifest cannot ask for
    /// less. It can send nothing. Whoever lets a mod keep more in [`Limits::data`] raises this too: a
    /// mod that cannot bring all of its data over does not run.
    pub migrate: Budget,
    /// How many functions of mods can stand inside each other in one call.
    pub nesting: usize,
    /// The most events and changed rows in one delivery. The rest waits for the next one.
    pub delivery: usize,
    /// The most lines in the run log about one mod in one tick. A failure that counts always gets
    /// in.
    pub lines: u32,
    /// So many failures disable the mod for the session ...
    pub failures: usize,
    /// ... when they come within so many ticks.
    pub failures_within: u64,
    /// The most that a mod can keep. It is part of the state of the game, so the simulation refuses
    /// what goes over it.
    pub data: DataLimits,
}

impl Limits {
    /// The limits when whoever starts the host states no others. The steps were measured with the
    /// runtime for WebAssembly. The other numbers are first guesses, and nothing depends on them.
    pub const DEFAULT: Self = Self {
        call: Budget {
            // Between 0.2 and 5 milliseconds, by what the program does.
            steps: 1_000_000,
            memory_bytes: 16 * 1024 * 1024,
            commands: 64,
            calls: 4096,
        },
        // Four full calls. A mod that needs more in every tick is too slow for a game.
        tick: Budget {
            steps: 4_000_000,
            // The memory lasts for the tick, so the limit is that of a call.
            memory_bytes: 16 * 1024 * 1024,
            commands: 256,
            calls: 16 * 1024,
        },
        // Half a second at most, for as much as a mod can keep.
        migrate: Budget {
            steps: 100_000_000,
            memory_bytes: 64 * 1024 * 1024,
            commands: 0,
            calls: 16 * 1024,
        },
        // A mod, a library, and two that the library is made of.
        nesting: 3,
        // More than one tick of a quiet game brings, and few enough to look at all of them.
        delivery: 256,
        // Enough to follow what a mod does, and a second of it still fits on a few screens.
        lines: 16,
        // Within ten seconds of play at the usual rate: one bad moment passes, and a mod that fails
        // over and over is gone before it is a nuisance.
        failures: 5,
        failures_within: 600,
        data: DataLimits::DEFAULT,
    };
}

/// The limits that a manifest asks for, for one call. What it does not name is left to the host.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AskedBudget {
    /// The most steps of work in one call.
    pub steps: Option<u64>,
    /// The most memory the mod may hold, in bytes.
    pub memory_bytes: Option<u64>,
    /// The most calls that write.
    pub commands: Option<u32>,
    /// The most calls to the host.
    pub calls: Option<u32>,
}

impl AskedBudget {
    /// The budget of the mod: what it asks for, and never more than `most`.
    #[must_use]
    pub fn within(self, most: Budget) -> Budget {
        fn or<T: Ord>(asked: Option<T>, most: T) -> T {
            match asked {
                Some(asked) => asked.min(most),
                None => most,
            }
        }
        Budget {
            steps: or(self.steps, most.steps),
            memory_bytes: or(self.memory_bytes, most.memory_bytes),
            commands: or(self.commands, most.commands),
            calls: or(self.calls, most.calls),
        }
    }
}

/// What a program did cost, as its runtime reports it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Cost {
    /// The steps of work used.
    pub steps: u64,
    /// The most memory held during the call, in bytes.
    pub memory_bytes: u64,
}

impl Cost {
    /// The first limit of the budget that the program went over. A runtime stops it there.
    #[must_use]
    pub fn over(self, budget: Budget) -> Option<Over> {
        let usage = Usage {
            cost: self,
            ..Usage::default()
        };
        usage.over(budget)
    }
}

/// What calls did cost, with what the host counts itself.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Usage {
    /// The work and the memory of the mod, and of the mods whose functions it called.
    pub cost: Cost,
    /// The calls that wrote.
    pub commands: u32,
    /// The calls to the host.
    pub calls: u32,
}

impl Usage {
    /// The first limit of the budget that this goes over.
    #[must_use]
    pub fn over(self, budget: Budget) -> Option<Over> {
        let limits = [
            (Limit::Steps, self.cost.steps, budget.steps),
            (Limit::Memory, self.cost.memory_bytes, budget.memory_bytes),
            (
                Limit::Commands,
                self.commands.into(),
                budget.commands.into(),
            ),
            (Limit::Calls, self.calls.into(), budget.calls.into()),
        ];
        let mut limits = limits.into_iter();
        let (limit, _, most) = limits.find(|(_, used, most)| used > most)?;
        Some(Over { limit, most })
    }

    /// This and another call after it. The memory is that of the one that held more.
    #[must_use]
    pub(crate) fn and(self, next: Self) -> Self {
        Self {
            cost: Cost {
                steps: self.cost.steps.saturating_add(next.cost.steps),
                memory_bytes: self.cost.memory_bytes.max(next.cost.memory_bytes),
            },
            commands: self.commands.saturating_add(next.commands),
            calls: self.calls.saturating_add(next.calls),
        }
    }
}

/// What a mod can use too much of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Limit {
    /// Steps of work.
    Steps,
    /// Bytes of memory.
    Memory,
    /// Calls that write.
    Commands,
    /// Calls to the host.
    Calls,
}

/// A limit that a call went over.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Over {
    /// Which one.
    pub limit: Limit,
    /// How much was left for this call.
    pub most: u64,
}

impl fmt::Display for Over {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { limit, most } = self;
        match limit {
            Limit::Steps => write!(f, "it did more than {most} steps of work"),
            Limit::Memory => write!(f, "it held more than {most} bytes of memory"),
            Limit::Commands => write!(f, "it sent more than {most} commands"),
            Limit::Calls => write!(f, "it called the host more than {most} times"),
        }
    }
}

impl Budget {
    /// The smaller one of each limit.
    #[must_use]
    pub(crate) fn min(self, other: Self) -> Self {
        Self {
            steps: self.steps.min(other.steps),
            memory_bytes: self.memory_bytes.min(other.memory_bytes),
            commands: self.commands.min(other.commands),
            calls: self.calls.min(other.calls),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BUDGET: Budget = Budget {
        steps: 10,
        memory_bytes: 100,
        commands: 2,
        calls: 4,
    };

    fn usage(steps: u64, memory_bytes: u64, commands: u32, calls: u32) -> Usage {
        Usage {
            cost: Cost {
                steps,
                memory_bytes,
            },
            commands,
            calls,
        }
    }

    #[test]
    fn a_mod_gets_what_it_asks_for_and_never_more_than_the_host_gives() {
        let asked = AskedBudget {
            steps: Some(5),
            memory_bytes: Some(900),
            commands: None,
            calls: Some(3),
        };
        let given = Budget {
            steps: 5,
            calls: 3,
            ..BUDGET
        };
        assert_eq!(asked.within(BUDGET), given);
        assert_eq!(AskedBudget::default().within(BUDGET), BUDGET);
    }

    #[test]
    fn every_limit_counts_for_itself_and_is_only_reached_when_it_is_passed() {
        assert_eq!(usage(10, 100, 2, 4).over(BUDGET), None);
        for (usage, words) in [
            (usage(11, 0, 0, 0), "it did more than 10 steps of work"),
            (usage(0, 101, 0, 0), "it held more than 100 bytes of memory"),
            (usage(0, 0, 3, 0), "it sent more than 2 commands"),
            (usage(0, 0, 0, 5), "it called the host more than 4 times"),
        ] {
            assert_eq!(usage.over(BUDGET).unwrap().to_string(), words);
        }
        let cost = usage(11, 0, 0, 0).cost;
        assert_eq!(cost.over(BUDGET).unwrap().limit, Limit::Steps);
    }

    #[test]
    fn calls_add_up_and_hold_the_memory_of_the_largest() {
        let spent = usage(10, 90, 2, 1).and(usage(5, 40, 1, 2));
        assert_eq!(spent, usage(15, 90, 3, 3));
        let much = usage(u64::MAX, 0, u32::MAX, u32::MAX);
        assert_eq!(much.and(much), much);
        let other = Budget {
            steps: 90,
            memory_bytes: 9,
            commands: 9,
            calls: 1,
        };
        let least = Budget {
            memory_bytes: 9,
            calls: 1,
            ..BUDGET
        };
        assert_eq!((BUDGET.min(other), other.min(BUDGET)), (least, least));
    }

    #[test]
    fn the_limits_of_a_tick_are_not_below_those_of_one_call() {
        let Limits { call, tick, .. } = Limits::DEFAULT;
        assert!(call.steps <= tick.steps && call.memory_bytes <= tick.memory_bytes);
        assert!(call.commands <= tick.commands && call.calls <= tick.calls);
    }
}
