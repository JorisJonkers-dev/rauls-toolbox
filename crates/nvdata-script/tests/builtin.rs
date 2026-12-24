// SPDX-License-Identifier: GPL-3.0-only

//! The catalogue that ships in the crate is valid. This is the test a new row must pass.

use nvdata_script::{Capability, Catalogue, Effect, Source};

#[test]
fn every_group_file_reads_and_the_catalogue_breaks_no_rule() {
    let catalogue = Catalogue::builtin().expect("every group file reads");
    let problems = catalogue.problems();
    assert!(
        problems.is_empty(),
        "{}",
        problems
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n")
    );
}

#[test]
fn every_row_has_a_summary() {
    let catalogue = Catalogue::builtin().expect("every group file reads");
    for function in catalogue.functions() {
        assert!(
            !function.summary.trim().is_empty(),
            "{} has no summary",
            function.name
        );
    }
}

#[test]
fn the_example_group_is_synthetic_and_found_without_a_list() {
    let catalogue = Catalogue::builtin().expect("every group file reads");
    let example = catalogue
        .groups()
        .iter()
        .find(|group| group.name == "example")
        .expect("catalogue/example.toml is found by the build");
    assert_eq!(example.origin, "example");
    assert!(
        example
            .functions
            .iter()
            .all(|function| function.source == Source::Synthetic)
    );
    assert!(catalogue.by_name("exampleadd").is_some());
}

#[test]
fn the_example_rows_show_what_a_body_needs_and_whether_it_writes() {
    let catalogue = Catalogue::builtin().expect("every group file reads");
    let add = catalogue.by_name("ExampleAdd").expect("the row");
    assert_eq!((add.needs.as_slice(), add.effect), (&[][..], Effect::Reads));
    let beep = catalogue.by_name("ExampleClientBeep").expect("the row");
    assert_eq!(
        (beep.needs.as_slice(), beep.effect),
        (&[Capability::Sound][..], Effect::Both)
    );
}
