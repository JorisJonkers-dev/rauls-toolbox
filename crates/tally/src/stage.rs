// SPDX-License-Identifier: GPL-3.0-only
//! The four stages a reader sees, and the totals rule: a total is every feature, without those not needed and those
//! retired. Each feature is in exactly one stage, so the four counts add up to the total.

use crate::catalogue::Reach;
use crate::state::{ItemState, State};
use serde::Serialize;

/// How far a feature is, in a reader's words.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    NotBuilt,
    Built,
    Tested,
    /// Proven on Linux, Windows and macOS.
    Proven,
}

impl Stage {
    /// From the least to the most done.
    pub const ALL: [Stage; 4] = [Stage::NotBuilt, Stage::Built, Stage::Tested, Stage::Proven];

    /// The name a reader sees beside the colour or the number of the stage.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Stage::NotBuilt => "Still to build",
            Stage::Built => "Built",
            Stage::Tested => "Tested",
            Stage::Proven => "Proven",
        }
    }

    /// The stage inside a sentence, complete for somebody who sees no legend.
    #[must_use]
    pub fn words(self) -> &'static str {
        match self {
            Stage::NotBuilt => "still to build",
            Stage::Built => "built",
            Stage::Tested => "tested",
            Stage::Proven => "proven on Linux, Windows and macOS",
        }
    }

    /// The stage of a feature; nothing for one that is not needed or retired, which is in no total.
    ///
    /// A feature that needs the game to be proven is Tested when a test tags it and Built otherwise, never Proven. One
    /// that only the old programs have is still to build, whatever its tests say.
    #[must_use]
    pub fn of(s: &ItemState, reach: Reach) -> Option<Stage> {
        if only_in_old_programs(s, reach) {
            return Some(Stage::NotBuilt);
        }
        match s.state {
            State::Missing | State::Deferred => Some(Stage::NotBuilt),
            State::Implemented => Some(Stage::Built),
            State::Gated if s.tests.is_empty() => Some(Stage::Built),
            State::Tagged | State::Passing | State::Gated => Some(Stage::Tested),
            State::Covered => Some(Stage::Proven),
            State::NotApplicable | State::Retired => None,
        }
    }
}

/// True for a feature that is built, but not in the program a reader uses. A feature that works nowhere is none, also
/// when its group is about the old programs.
#[must_use]
pub fn only_in_old_programs(s: &ItemState, reach: Reach) -> bool {
    reach == Reach::OldPrograms && s.state.implemented()
}

/// How many features are in each stage, how many are usable, and the two footnotes of a bar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct StageCounts {
    /// Every feature: the sum of the four stages.
    pub total: usize,
    pub not_built: usize,
    pub built: usize,
    pub tested: usize,
    pub proven: usize,
    /// Built or further: the "n" of "n of m", where m is the total.
    pub usable: usize,
    /// Of `not_built`: features that work another way, also in the old programs only.
    pub works_another_way: usize,
    /// Of `built` and `tested`: features that need the game to be proven.
    pub needs_game: usize,
}

impl StageCounts {
    /// How many features are in this stage.
    #[must_use]
    pub fn of(&self, stage: Stage) -> usize {
        match stage {
            Stage::NotBuilt => self.not_built,
            Stage::Built => self.built,
            Stage::Tested => self.tested,
            Stage::Proven => self.proven,
        }
    }

    /// How much of the total is built or further, in percent. It is rounded down, so 100 is all of it. Nothing without a
    /// feature.
    #[must_use]
    pub fn percent(&self) -> Option<usize> {
        (self.usable * 100).checked_div(self.total)
    }

    /// Counts one feature.
    pub fn add(&mut self, stage: Stage, works_another_way: bool, needs_game: bool) {
        self.total += 1;
        match stage {
            Stage::NotBuilt => self.not_built += 1,
            Stage::Built => self.built += 1,
            Stage::Tested => self.tested += 1,
            Stage::Proven => self.proven += 1,
        }
        self.usable += usize::from(stage != Stage::NotBuilt);
        self.works_another_way += usize::from(works_another_way);
        self.needs_game += usize::from(needs_game);
    }

    /// Adds the counts of another set of features.
    pub fn merge(&mut self, o: &StageCounts) {
        self.total += o.total;
        self.not_built += o.not_built;
        self.built += o.built;
        self.tested += o.tested;
        self.proven += o.proven;
        self.usable += o.usable;
        self.works_another_way += o.works_another_way;
        self.needs_game += o.needs_game;
    }
}

/// Counts of this many features in each stage, for the tests of the pictures and the history.
#[cfg(test)]
pub(crate) fn counts(not_built: usize, built: usize, tested: usize, proven: usize) -> StageCounts {
    let mut c = StageCounts::default();
    for (n, stage) in [not_built, built, tested, proven]
        .into_iter()
        .zip(Stage::ALL)
    {
        for _ in 0..n {
            c.add(stage, false, false);
        }
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::own::{covers, ids};
    use crate::scan::TestRef;
    use std::collections::BTreeMap;

    fn state(state: State, tagged: bool) -> ItemState {
        let tests = if tagged {
            vec![TestRef {
                file: "tests/a.rs".into(),
                function: "a".into(),
            }]
        } else {
            Vec::new()
        };
        ItemState {
            id: "a.b.c".into(),
            state,
            tests,
            platforms: BTreeMap::new(),
        }
    }

    #[test]
    fn every_state_is_in_its_stage() {
        covers(&[ids::progress::model::STAGES]);
        for (s, tagged, stage) in [
            (State::Missing, false, Stage::NotBuilt),
            (State::Deferred, false, Stage::NotBuilt),
            (State::Implemented, false, Stage::Built),
            (State::Tagged, true, Stage::Tested),
            (State::Passing, true, Stage::Tested),
            (State::Covered, true, Stage::Proven),
        ] {
            let got = Stage::of(&state(s, tagged), Reach::ThisProgram);
            assert_eq!(got, Some(stage), "{s:?}");
        }
    }

    #[test]
    fn a_feature_that_needs_the_game_is_built_or_tested_and_never_proven() {
        covers(&[ids::progress::model::NEEDS_GAME]);
        for (tagged, stage) in [(false, Stage::Built), (true, Stage::Tested)] {
            let got = Stage::of(&state(State::Gated, tagged), Reach::ThisProgram);
            assert_eq!(got, Some(stage), "{tagged}");
        }
    }

    #[test]
    fn a_feature_that_is_not_needed_or_retired_has_no_stage() {
        covers(&[ids::progress::model::TOTAL]);
        for s in [State::NotApplicable, State::Retired] {
            for reach in [Reach::ThisProgram, Reach::OldPrograms] {
                assert_eq!(Stage::of(&state(s, false), reach), None, "{s:?} {reach:?}");
            }
        }
    }

    #[test]
    fn the_percentage_is_rounded_down_so_100_is_all() {
        covers(&[ids::progress::model::TOTAL]);
        for (c, percent) in [
            (counts(0, 0, 0, 0), None),
            (counts(999, 0, 0, 1), Some(0)),
            (counts(1, 0, 0, 999), Some(99)),
            (counts(1, 1, 1, 0), Some(66)),
            (counts(0, 1, 1, 1), Some(100)),
        ] {
            assert_eq!(c.percent(), percent, "{c:?}");
        }
    }

    #[test]
    fn the_four_stages_add_up_to_the_total_and_the_footnotes_do_not_add_to_it() {
        covers(&[ids::progress::model::TOTAL]);
        let mut a = StageCounts::default();
        a.add(Stage::NotBuilt, true, false);
        a.add(Stage::Built, false, true);
        let mut b = StageCounts::default();
        b.add(Stage::Tested, false, false);
        b.add(Stage::Proven, false, false);
        b.merge(&a);
        assert_eq!(
            b,
            StageCounts {
                total: 4,
                not_built: 1,
                built: 1,
                tested: 1,
                proven: 1,
                usable: 3,
                works_another_way: 1,
                needs_game: 1,
            }
        );
    }
}
