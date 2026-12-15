// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-service
//! The System page's parts sources: the refusal of a build that cannot change the parts yet, and the demo source that
//! answers from the demo's data and records what was asked of it.

use raul_testkit as _;

use raul_ui_service::parts::{Channel, FakeParts, Parts, UNAVAILABLE, Unavailable, demo_report};

#[test]
fn a_build_without_the_parts_refuses_every_read_and_every_change_in_plain_words() {
    let parts = Unavailable;
    assert_eq!(parts.read().unwrap_err(), UNAVAILABLE);
    assert_eq!(parts.update_engine("0.25.0").unwrap_err(), UNAVAILABLE);
    assert_eq!(parts.use_build("0.24.0").unwrap_err(), UNAVAILABLE);
    assert_eq!(parts.remove_build("0.23.0").unwrap_err(), UNAVAILABLE);
    assert_eq!(parts.update_loot().unwrap_err(), UNAVAILABLE);
}

#[test]
fn the_refusal_says_nothing_changed() {
    assert!(UNAVAILABLE.contains("Nothing changed"));
}

#[test]
fn the_demo_source_reads_the_demo_report() {
    let parts = FakeParts::demo();
    let report = parts.read().unwrap();
    assert_eq!(report, demo_report());
    assert_eq!(report.engine.version, "0.24.0");
    assert_eq!(report.engine.update_to.as_deref(), Some("0.25.0"));
    assert!(!report.engine.dev_build);
    assert_eq!(report.builds, ["0.24.0", "0.23.0"]);
    assert_eq!(report.channel, Channel::Stable);
    assert_eq!(report.loot.updated_days_ago, Some(2));
    assert_eq!(report.notes.len(), 2);
    assert!(report.notes[0].with_update);
    assert!(report.notes[1].installed);
}

#[test]
fn a_source_that_fails_reads_with_its_own_error() {
    let parts = FakeParts::new(Err("the engine is missing".into()));
    assert_eq!(parts.read().unwrap_err(), "the engine is missing");
}

#[test]
fn the_source_starts_with_no_calls_recorded() {
    assert_eq!(FakeParts::demo().calls(), Vec::<String>::new());
}

#[test]
fn every_change_is_recorded_and_succeeds() {
    let parts = FakeParts::demo();
    assert!(parts.update_engine("0.25.0").is_ok());
    assert!(parts.use_build("0.24.0").is_ok());
    assert!(parts.remove_build("0.23.0").is_ok());
    assert!(parts.update_loot().is_ok());
    assert_eq!(
        parts.calls(),
        [
            "update-engine 0.25.0",
            "use-build 0.24.0",
            "remove-build 0.23.0",
            "update-loot",
        ]
    );
}
