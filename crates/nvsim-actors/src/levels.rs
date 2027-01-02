// SPDX-License-Identifier: GPL-3.0-only

//! The level of a character and the experience that raises it.
//!
//! What is known of them, with the claims C1 to C5, is in `specs/actors/levels.md`.

use nvsim_core::{HashState, StateHash};

/// The rules of the levels that are not the same in every game. This crate knows no game and reads no setting: whoever
/// starts a game makes them once and hands them in with
/// [`hand_in_levels`](crate::stores::rules::hand_in_levels). By default nothing is known.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LevelRules {
    /// How much experience the step from the first level to the second needs, when it is known. It is the setting
    /// [`LevelRules::BASE`].
    pub(crate) base: Option<u64>,
    /// How much larger each following step is than the one before it, when it is known. It is the setting
    /// [`LevelRules::BUMP`].
    pub(crate) bump: Option<u64>,
    /// The highest level a character can reach, when it is known. It is the setting [`LevelRules::HIGHEST`].
    pub(crate) highest: Option<u32>,
}

impl LevelRules {
    /// The setting that [`LevelRules::base`] is.
    pub const BASE: &str = "iXPBase";
    /// The setting that [`LevelRules::bump`] is.
    pub const BUMP: &str = "iXPBumpBase";
    /// The setting that [`LevelRules::highest`] is.
    pub const HIGHEST: &str = "iMaxCharacterLevel";

    /// The settings that these rules follow from. All of them are whole numbers.
    pub fn settings() -> impl Iterator<Item = &'static str> {
        [Self::BASE, Self::BUMP, Self::HIGHEST].into_iter()
    }

    /// The rules with the number of each of [`LevelRules::settings`]. A setting whose number nobody knows stays
    /// unknown, and then no step and no highest level is known.
    #[must_use]
    pub fn new(number: impl Fn(&str) -> Option<i32>) -> Self {
        Self {
            base: number(Self::BASE).and_then(Self::base),
            bump: number(Self::BUMP).and_then(Self::bump),
            highest: number(Self::HIGHEST).and_then(Self::highest),
        }
    }

    /// What a number of [`LevelRules::BASE`] stands for. A number below 1 is none: no page says what the original does
    /// with one, and a step that costs nothing would take levels for ever.
    #[must_use]
    pub fn base(number: i32) -> Option<u64> {
        u64::try_from(number).ok().filter(|base| *base >= 1)
    }

    /// What a number of [`LevelRules::BUMP`] stands for. A number below 0 is none: no page says what the original does
    /// with one. A bump of 0 is a flat curve, and every step costs the base; only a step that costs nothing, a base of
    /// 0, would take levels for ever.
    #[must_use]
    pub fn bump(number: i32) -> Option<u64> {
        u64::try_from(number).ok()
    }

    /// What a number of [`LevelRules::HIGHEST`] stands for. A number below 1 is none: no page says what the original
    /// does with one.
    #[must_use]
    pub fn highest(number: i32) -> Option<u32> {
        u32::try_from(number).ok().filter(|highest| *highest >= 1)
    }

    /// How much experience raises a character from `level` to the next, when it is known.
    ///
    /// This is claim C2 of `specs/actors/levels.md`, a `[hypothesis]`: the setting [`LevelRules::BASE`] plus
    /// [`LevelRules::BUMP`] for each level already reached beyond the first. The request `level-experience-curve`
    /// decides it. When one of the two settings is not known, no step is known. A known step is at least 1, so taking
    /// levels always stops.
    #[must_use]
    pub fn needed(&self, level: u32) -> Option<u64> {
        let reached = u64::from(level.saturating_sub(1));
        self.base?.checked_add(self.bump?.checked_mul(reached)?)
    }
}

impl HashState for LevelRules {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.base);
        hash.put(&self.bump);
        hash.put(&self.highest);
    }
}

/// The level of a character and the experience it has counted towards the next.
///
/// A character that is as new has no entry in [`LEVELS`](crate::stores::levels::LEVELS); this is what one starts from.
/// That a new character begins at level 1 with no experience is claim C3 of `specs/actors/levels.md`, a `[hypothesis]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Progress {
    /// The level. It is 1 or more.
    pub level: u32,
    /// The experience that is counted towards the next level.
    pub experience: u64,
}

impl Default for Progress {
    fn default() -> Self {
        Self {
            level: 1,
            experience: 0,
        }
    }
}

impl HashState for Progress {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.level);
        hash.put(&self.experience);
    }
}

/// The made-up table of the tests: 100 for the first step, each step 50 more, and level 4 the highest.
#[cfg(test)]
pub(crate) fn made_up_rules() -> LevelRules {
    LevelRules::new(|name| match name {
        LevelRules::BASE => Some(100),
        LevelRules::BUMP => Some(50),
        LevelRules::HIGHEST => Some(4),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_curve_of_the_made_up_table() {
        let rules = made_up_rules();
        assert_eq!(rules.needed(1), Some(100));
        assert_eq!(rules.needed(2), Some(150));
        assert_eq!(rules.needed(3), Some(200));
        assert_eq!(rules.needed(4), Some(250));
    }

    #[test]
    fn a_setting_that_is_not_known_makes_no_rule() {
        let rules = LevelRules::new(|_| None);
        assert_eq!(rules.needed(1), None);
        assert_eq!(rules, LevelRules::default());
        for number in [-1, i32::MIN] {
            assert_eq!(LevelRules::base(number), None);
            assert_eq!(LevelRules::bump(number), None);
            assert_eq!(LevelRules::highest(number), None);
        }
        // A base of 0 is none: a step that costs nothing would take levels for ever.
        assert_eq!(LevelRules::base(0), None);
        // A bump of 0 is a flat curve, and allowed.
        assert_eq!(LevelRules::bump(0), Some(0));
        assert_eq!(LevelRules::base(1), Some(1));
        assert_eq!(LevelRules::bump(1), Some(1));
        assert_eq!(LevelRules::highest(1), Some(1));
        // The biggest numbers of a setting still give a step, and nothing overflows.
        let rules = LevelRules::new(|name| match name {
            LevelRules::BASE | LevelRules::BUMP => Some(i32::MAX),
            _ => None,
        });
        assert!(rules.needed(u32::MAX).is_some());
        // A number below 0 makes no rule, and then no step is known.
        let rules = LevelRules::new(|name| match name {
            LevelRules::BASE => Some(-1),
            LevelRules::BUMP => Some(50),
            _ => None,
        });
        assert_eq!(rules.needed(1), None);
        // A bump of 0 with a base of 1 gives a flat curve: every step costs 1.
        let rules = LevelRules::new(|name| match name {
            LevelRules::BASE => Some(1),
            LevelRules::BUMP => Some(0),
            _ => None,
        });
        assert_eq!(rules.needed(1), Some(1));
        assert_eq!(rules.needed(100), Some(1));
    }

    #[test]
    fn the_settings_are_named_once() {
        let mut names: Vec<_> = LevelRules::settings().collect();
        let all = names.len();
        names.sort_unstable();
        names.dedup();
        assert_eq!((names.len(), all), (3, 3));
    }
}
