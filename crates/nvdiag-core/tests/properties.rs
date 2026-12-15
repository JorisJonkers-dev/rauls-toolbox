// SPDX-License-Identifier: GPL-3.0-only

//! Property tests of the verdict rules.

use nvdiag_contract::benchmark::{BenchmarkReport, Sample};
use nvdiag_contract::bundle::{BundleEntry, BundleManifest, EntryKind};
use nvdiag_contract::stability::{Outcome, StabilityReport};
use nvdiag_core::benchmark::{Budget, Verdict, compare};
use nvdiag_core::bundle::{Problem, check};
use nvdiag_core::stability::{Classification, Limits, classify};
use proptest::prelude::*;

fn single(value: f64) -> BenchmarkReport {
    let mut report = BenchmarkReport::new("r", "s", "e", "1");
    report.samples.push(Sample {
        metric: "t".to_owned(),
        unit: "ms".to_owned(),
        value,
        started: String::new(),
        duration_ms: 1,
    });
    report
}

fn manifest(paths: Vec<String>) -> BundleManifest {
    let mut manifest = BundleManifest::new("b", "now");
    manifest.entries = paths
        .into_iter()
        .map(|path| BundleEntry {
            path,
            kind: EntryKind::Other,
            sha256: "0".repeat(64),
        })
        .collect();
    manifest
}

proptest! {
    #[test]
    fn a_report_never_regresses_against_itself(value in -1.0e9..1.0e9_f64, limit in 0.0..10.0_f64) {
        let report = single(value);
        for budget in [
            Budget::new().lower_is_better("t", limit),
            Budget::new().higher_is_better("t", limit),
        ] {
            let verdicts = compare(&report, &report, &budget);
            prop_assert_eq!(verdicts[0].verdict, Verdict::Within);
        }
    }

    #[test]
    fn a_slowdown_inside_the_limit_is_within_and_one_beyond_it_regressed(
        base in 1.0..1.0e6_f64,
        limit in 0.01..2.0_f64,
    ) {
        let budget = Budget::new().lower_is_better("t", limit);
        let inside = compare(&single(base), &single(base * (1.0 + limit * 0.9)), &budget);
        prop_assert_eq!(inside[0].verdict, Verdict::Within);
        let beyond = compare(&single(base), &single(base * (1.0 + limit * 1.1)), &budget);
        prop_assert_eq!(beyond[0].verdict, Verdict::Regressed);
    }

    #[test]
    fn a_faster_candidate_never_regresses_a_lower_is_better_metric(
        base in 0.0..1.0e6_f64,
        drop in 0.0..1.0e6_f64,
        limit in 0.0..2.0_f64,
    ) {
        let budget = Budget::new().lower_is_better("t", limit);
        let verdicts = compare(&single(base), &single(base - drop), &budget);
        prop_assert_ne!(verdicts[0].verdict, Verdict::Regressed);
    }

    #[test]
    fn only_a_clean_exit_with_few_errors_passes(
        outcome in prop_oneof![Just(Outcome::CleanExit), Just(Outcome::Crash), Just(Outcome::Hang)],
        warnings in any::<u32>(),
        errors in any::<u32>(),
        max_errors in any::<u32>(),
    ) {
        let mut report = StabilityReport::new("r", "s", 1, outcome);
        report.warnings = warnings;
        report.errors = errors;
        let limits = Limits { max_warnings: u32::MAX, max_errors };
        let passes = classify(&report, &limits) == Classification::Pass;
        prop_assert_eq!(passes, outcome == Outcome::CleanExit && errors <= max_errors);
    }

    #[test]
    fn distinct_relative_paths_are_safe(
        paths in prop::collection::btree_set("[a-z0-9_.-]{1,8}(/[a-z0-9_.-]{1,8}){0,3}", 0..8)
            .prop_filter("a segment of dots", |set| {
                set.iter().all(|p| p.split('/').all(|s| s != ".."))
            }),
    ) {
        prop_assert!(check(&manifest(paths.into_iter().collect())).is_empty());
    }

    #[test]
    fn a_leading_slash_is_always_found(path in "[a-z0-9_.-]{1,8}(/[a-z0-9_.-]{1,8}){0,3}") {
        let absolute = format!("/{path}");
        prop_assert!(check(&manifest(vec![absolute.clone()])).contains(&Problem::AbsolutePath(absolute)));
    }

    #[test]
    fn a_parent_segment_anywhere_is_found(
        before in prop::collection::vec("[a-z]{1,4}", 0..3),
        after in prop::collection::vec("[a-z]{1,4}", 0..3),
    ) {
        let mut segments = before;
        segments.push("..".to_owned());
        segments.extend(after);
        let path = segments.join("/");
        prop_assert!(check(&manifest(vec![path.clone()])).contains(&Problem::ParentSegment(path)));
    }

    #[test]
    fn repeating_a_path_is_a_duplicate(path in "[a-z0-9_]{1,8}(/[a-z0-9_]{1,8}){0,2}") {
        let problems = check(&manifest(vec![path.clone(), path.clone()]));
        prop_assert_eq!(problems, vec![Problem::DuplicatePath(path)]);
    }
}
