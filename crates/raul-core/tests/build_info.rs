// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-core
//! The release workflow is what makes a build a release build (ADR-0026, decision 6): it must set the variable the
//! program reads when it is compiled, in the job that builds it.

use raul_core::build_info::{RELEASE_VARIABLE, marks_release};
use raul_testkit as _;

#[test]
#[ignore = "this repository's release workflow does not build the Raul app yet, so it does not set the release variable"]
fn the_release_workflow_sets_the_variable_that_marks_a_release_build() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../.github/workflows/release.yml");
    let text = std::fs::read_to_string(&path).unwrap();
    let line = text
        .lines()
        .find(|l| l.trim_start().starts_with(&format!("{RELEASE_VARIABLE}:")))
        .unwrap_or_else(|| panic!("release.yml does not set {RELEASE_VARIABLE}"));
    let value = line.split_once(':').unwrap().1.trim().trim_matches('"');
    assert!(
        marks_release(Some(value)),
        "release.yml sets it to {value:?}"
    );
}

#[test]
fn only_the_release_workflow_sets_it() {
    let workflows =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows");
    for entry in std::fs::read_dir(workflows).unwrap().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name == "release.yml" {
            continue;
        }
        let text = std::fs::read_to_string(entry.path()).unwrap_or_default();
        assert!(
            !text.contains(RELEASE_VARIABLE),
            "{name} must not mark its builds as releases"
        );
    }
}

#[test]
fn the_variable_marks_a_release_only_when_it_means_it() {
    assert!(!marks_release(None));
    assert!(!marks_release(Some("0")));
    assert!(marks_release(Some("1")));
}
