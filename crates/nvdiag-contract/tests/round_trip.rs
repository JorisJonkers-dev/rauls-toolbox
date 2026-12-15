// SPDX-License-Identifier: GPL-3.0-only

//! Property tests: documents survive a trip through their text form.

use nvdiag_contract::benchmark::{BenchmarkReport, Sample};
use nvdiag_contract::bundle::{BundleEntry, BundleManifest, EntryKind};
use nvdiag_contract::stability::{Outcome, StabilityReport};
use proptest::prelude::*;

fn sample() -> impl Strategy<Value = Sample> {
    (
        ".{0,12}",
        ".{0,6}",
        -1.0e12..1.0e12_f64,
        ".{0,20}",
        any::<u64>(),
    )
        .prop_map(|(metric, unit, value, started, duration_ms)| Sample {
            metric,
            unit,
            value,
            started,
            duration_ms,
        })
}

fn outcome() -> impl Strategy<Value = Outcome> {
    prop_oneof![
        Just(Outcome::CleanExit),
        Just(Outcome::Crash),
        Just(Outcome::Hang)
    ]
}

fn kind() -> impl Strategy<Value = EntryKind> {
    prop_oneof![
        Just(EntryKind::Log),
        Just(EntryKind::Report),
        Just(EntryKind::Settings),
        Just(EntryKind::Other)
    ]
}

proptest! {
    #[test]
    fn a_benchmark_report_round_trips(
        ids in (".{0,8}", ".{0,8}", ".{0,8}", ".{0,8}"),
        samples in prop::collection::vec(sample(), 0..5),
    ) {
        let mut report = BenchmarkReport::new(&ids.0, &ids.1, &ids.2, &ids.3);
        report.samples = samples;
        prop_assert_eq!(BenchmarkReport::from_json(&report.to_json()), Ok(report));
    }

    #[test]
    fn a_stability_report_round_trips(
        ids in (".{0,8}", ".{0,8}"),
        duration in any::<u64>(),
        outcome in outcome(),
        counts in (any::<u32>(), any::<u32>()),
        summary in prop::option::of(".{0,30}"),
    ) {
        let mut report = StabilityReport::new(&ids.0, &ids.1, duration, outcome);
        report.warnings = counts.0;
        report.errors = counts.1;
        report.crash_summary = summary;
        prop_assert_eq!(StabilityReport::from_json(&report.to_json()), Ok(report));
    }

    #[test]
    fn a_bundle_manifest_round_trips(
        ids in (".{0,8}", ".{0,20}"),
        entries in prop::collection::vec((".{0,20}", kind(), "[0-9a-f]{64}"), 0..5),
    ) {
        let mut manifest = BundleManifest::new(&ids.0, &ids.1);
        manifest.entries = entries
            .into_iter()
            .map(|(path, kind, sha256)| BundleEntry { path, kind, sha256 })
            .collect();
        prop_assert_eq!(BundleManifest::from_json(&manifest.to_json()), Ok(manifest));
    }
}
