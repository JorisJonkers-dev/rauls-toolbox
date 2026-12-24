// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: tally/tally
//! The state of each item, from what the catalogue declares, the tests that tag it and the test results.

use crate::catalogue::{Catalogue, Declared, Item};
use crate::results::{Index, PLATFORMS, Results};
use crate::scan::{Site, TestRef};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

/// The states tally reports, from least to most done. `Gated`, `NotApplicable`, `Deferred` and `Retired` are
/// outside that line: gated items are implemented but can never be covered by CI; deferred items are not built and
/// stay in the total; the other two leave it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Hash)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Missing,
    Implemented,
    Tagged,
    Passing,
    Covered,
    Gated,
    #[serde(rename = "n/a")]
    NotApplicable,
    Deferred,
    Retired,
}

impl State {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            State::Missing => "missing",
            State::Implemented => "implemented",
            State::Tagged => "tagged",
            State::Passing => "passing",
            State::Covered => "covered",
            State::Gated => "gated",
            State::NotApplicable => "n/a",
            State::Deferred => "deferred",
            State::Retired => "retired",
        }
    }

    /// Counted in the denominator.
    #[must_use]
    pub fn counted(self) -> bool {
        !matches!(self, State::NotApplicable | State::Retired)
    }

    /// Implemented in any way (gated included).
    #[must_use]
    pub fn implemented(self) -> bool {
        matches!(
            self,
            State::Implemented | State::Tagged | State::Passing | State::Covered | State::Gated
        )
    }
}

/// The computed state of one item.
#[derive(Clone, Debug)]
pub struct ItemState {
    pub id: String,
    pub state: State,
    /// The tests that tag it (ignored tests left out).
    pub tests: Vec<TestRef>,
    /// Per OS: true when a tagged test passed there and none failed.
    pub platforms: BTreeMap<String, bool>,
}

/// The tests that tag each id (ignored tests and calls outside tests left out).
#[must_use]
pub fn tags(sites: &[Site]) -> BTreeMap<String, BTreeSet<TestRef>> {
    let mut map: BTreeMap<String, BTreeSet<TestRef>> = BTreeMap::new();
    for s in sites.iter().filter(|s| s.is_test && !s.ignored) {
        let Some(t) = &s.test else { continue };
        for id in &s.ids {
            map.entry(id.clone()).or_default().insert(t.clone());
        }
    }
    map
}

/// The outcome of one test on one OS (see [`Index::outcome`]).
pub type OutcomeOf<'a> = &'a dyn Fn(&TestRef, &str) -> Option<bool>;

/// The state of one item.
#[must_use]
pub fn of(item: &Item, tests: &BTreeSet<TestRef>, results: Option<OutcomeOf<'_>>) -> ItemState {
    let mut platforms = BTreeMap::new();
    let state = if item.retired.is_some() {
        State::Retired
    } else {
        match item.declared {
            Declared::NotApplicable => State::NotApplicable,
            Declared::Deferred => State::Deferred,
            Declared::Missing => State::Missing,
            Declared::Partial | Declared::Implemented => {
                if item.gated.is_some() {
                    State::Gated
                } else if tests.is_empty() {
                    State::Implemented
                } else {
                    if let Some(outcome) = results {
                        for os in PLATFORMS {
                            let outcomes: Vec<Option<bool>> =
                                tests.iter().map(|t| outcome(t, os)).collect();
                            let pass =
                                outcomes.contains(&Some(true)) && !outcomes.contains(&Some(false));
                            platforms.insert(os.to_string(), pass);
                        }
                    }
                    if !platforms.is_empty() && platforms.values().all(|p| *p) {
                        State::Covered
                    } else if platforms.values().any(|p| *p) {
                        State::Passing
                    } else {
                        State::Tagged
                    }
                }
            }
        }
    };
    ItemState {
        id: item.id.clone(),
        state,
        tests: tests.iter().cloned().collect(),
        platforms,
    }
}

/// The state of every item, in catalogue order.
#[must_use]
pub fn all(cat: &Catalogue, sites: &[Site], results: Option<&Results>) -> Vec<ItemState> {
    let tags = tags(sites);
    let empty = BTreeSet::new();
    let index = results.map(Index::new);
    let packages = std::cell::RefCell::new(BTreeMap::new());
    let outcome = |t: &TestRef, os: &str| {
        let index = index.as_ref()?;
        let (package, file) = packages
            .borrow_mut()
            .entry(t.file.clone())
            .or_insert_with(|| cat.package_for(&t.file))
            .clone();
        index.outcome(&package, &file, &t.function, os)
    };
    let outcome: Option<OutcomeOf<'_>> = results.map(|_| &outcome as OutcomeOf<'_>);
    cat.items()
        .map(|i| of(i, tags.get(&i.id).unwrap_or(&empty), outcome))
        .collect()
}

/// Counts of a set of items.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, serde::Deserialize)]
pub struct Counts {
    /// Items in the denominator: every one that is not n/a or retired, so `implemented`, `missing` and `deferred`
    /// add up to it.
    pub total: usize,
    pub missing: usize,
    /// Implemented in any way, gated included.
    pub implemented: usize,
    /// Tagged by at least one test (tagged, passing or covered).
    pub tagged: usize,
    /// Passed somewhere (passing or covered).
    pub passing: usize,
    /// Passed on Linux, Windows and macOS.
    pub covered: usize,
    pub gated: usize,
    pub not_applicable: usize,
    /// Not built, and put off on purpose; in the total, apart from `missing`.
    pub deferred: usize,
    /// Missing items that work another way (evidence `works`); they stay in `missing` too.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub works: usize,
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_zero(n: &usize) -> bool {
    *n == 0
}

impl Counts {
    /// Items that are not built: missing or deferred.
    #[must_use]
    pub fn not_built(&self) -> usize {
        self.missing + self.deferred
    }

    pub fn add(&mut self, s: State) {
        match s {
            State::NotApplicable => self.not_applicable += 1,
            State::Deferred => {
                self.total += 1;
                self.deferred += 1;
            }
            State::Retired => {}
            _ => {
                self.total += 1;
                if s == State::Missing {
                    self.missing += 1;
                }
                if s.implemented() {
                    self.implemented += 1;
                }
                if matches!(s, State::Tagged | State::Passing | State::Covered) {
                    self.tagged += 1;
                }
                if matches!(s, State::Passing | State::Covered) {
                    self.passing += 1;
                }
                if s == State::Covered {
                    self.covered += 1;
                }
                if s == State::Gated {
                    self.gated += 1;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::GroupFile;
    use crate::own::{covers, ids};

    fn item(lines: &str) -> Item {
        let text = format!(
            "[group]\nid = \"a.b\"\ntitle = \"B\"\norigin = \"ours\"\n\n[[item]]\nid = \"c\"\n{lines}\n"
        );
        let file: GroupFile = toml::from_str(&text).unwrap();
        Item::declared(&file.group, &file.item[0], "b.toml")
    }

    fn test(function: &str) -> TestRef {
        TestRef {
            file: "tests/a.rs".into(),
            function: function.into(),
        }
    }

    const YES: Option<bool> = Some(true);
    const NO: Option<bool> = Some(false);

    /// The state of an implemented item with the tests `a` and `b`, whose outcomes per system are given in the order
    /// of [`PLATFORMS`].
    fn with(a: [Option<bool>; 3], b: [Option<bool>; 3]) -> ItemState {
        let tests = [test("a"), test("b")].into_iter().collect();
        let outcome = |t: &TestRef, os: &str| {
            let n = PLATFORMS.iter().position(|p| *p == os).unwrap();
            if t.function == "a" { a[n] } else { b[n] }
        };
        of(&item("status = \"implemented\""), &tests, Some(&outcome))
    }

    #[test]
    fn a_feature_is_covered_only_when_it_passed_on_every_system() {
        covers(&[ids::progress::model::STAGES]);
        for (a, b, want) in [
            ([YES, YES, YES], [None, None, None], State::Covered),
            // One test each is enough on a system.
            ([YES, YES, None], [None, None, YES], State::Covered),
            ([YES, None, None], [None, None, None], State::Passing),
            // One test that fails takes its system away, also when another one passed there.
            ([YES, YES, YES], [None, NO, None], State::Passing),
            ([YES, YES, YES], [NO, NO, NO], State::Tagged),
            ([None, None, None], [None, None, None], State::Tagged),
        ] {
            assert_eq!(with(a, b).state, want, "{a:?} {b:?}");
        }
        let s = with([YES, YES, None], [None, NO, None]);
        let passed: Vec<bool> = PLATFORMS.iter().map(|os| s.platforms[*os]).collect();
        assert_eq!(passed, [true, false, false]);
    }

    #[test]
    fn what_the_catalogue_says_outweighs_the_tests() {
        covers(&[ids::progress::model::STAGES]);
        let tests: BTreeSet<TestRef> = [test("a")].into_iter().collect();
        let passed = |_: &TestRef, _: &str| Some(true);
        for (lines, want) in [
            ("", State::Missing),
            ("status = \"deferred\"", State::Deferred),
            ("status = \"n/a\"", State::NotApplicable),
            ("status = \"partial\"", State::Covered),
            (
                "status = \"implemented\"\ngated = \"the game\"",
                State::Gated,
            ),
            (
                "status = \"implemented\"\nretired = \"gone\"",
                State::Retired,
            ),
        ] {
            let s = of(&item(lines), &tests, Some(&passed));
            assert_eq!(s.state, want, "{lines}");
        }
        let none = BTreeSet::new();
        let s = of(&item("status = \"implemented\""), &none, Some(&passed));
        assert_eq!(s.state, State::Implemented);
        let s = of(&item("status = \"implemented\""), &tests, None);
        assert_eq!((s.state, s.platforms.len()), (State::Tagged, 0));
    }

    #[test]
    fn the_counts_add_up_to_the_total() {
        covers(&[ids::report::format::JSON]);
        let mut c = Counts::default();
        for s in [
            State::Missing,
            State::Implemented,
            State::Tagged,
            State::Passing,
            State::Covered,
            State::Gated,
            State::NotApplicable,
            State::Deferred,
            State::Retired,
        ] {
            assert_eq!(s.counted(), {
                let mut one = Counts::default();
                one.add(s);
                one.total == 1
            });
            c.add(s);
        }
        let want = Counts {
            total: 7,
            missing: 1,
            implemented: 5,
            tagged: 3,
            passing: 2,
            covered: 1,
            gated: 1,
            not_applicable: 1,
            deferred: 1,
            works: 0,
        };
        assert_eq!(c, want);
        assert_eq!(c.implemented + c.not_built(), c.total);
    }

    #[test]
    fn a_tag_counts_only_in_a_test_that_runs() {
        covers(&[ids::check::tags::IGNORED]);
        let site = |function: Option<&str>, is_test: bool, ignored: bool| Site {
            file: "tests/a.rs".into(),
            line: 1,
            test: function.map(test),
            is_test,
            ignored,
            ids: vec!["a.b.c".into()],
            bad: Vec::new(),
            table: false,
            data: false,
            map: false,
        };
        let sites = [
            site(Some("runs"), true, false),
            site(Some("ignored"), true, true),
            site(Some("helper"), false, false),
            site(None, true, false),
        ];
        let want: BTreeSet<TestRef> = [test("runs")].into_iter().collect();
        assert_eq!(tags(&sites), BTreeMap::from([("a.b.c".to_string(), want)]));
    }
}
