// SPDX-License-Identifier: GPL-3.0-only

//! The catalogue that ships in the crate is valid. This is the test a new row must pass.

use std::path::Path;

use nvdata_script::names::progress;
use nvdata_script::{
    Capability, Catalogue, Effect, Names, Source, counts, every_function, overview,
};
use nvdata_testkit::golden::assert_golden;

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

#[test]
fn the_overview_page_is_up_to_date() {
    // `FUNCTIONS.md` is what a reader opens to see which functions exist and which have a body. It is written
    // from the rows, so a changed row with an unchanged page fails here. So it is with the list of every documented
    // function, and with the counts from which the site draws its bars.
    let catalogue = Catalogue::builtin().expect("every group file reads");
    let names = Names::builtin().expect("every list of names reads");
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"));
    assert_golden(&folder.join("FUNCTIONS.md"), &overview(&catalogue));
    assert_golden(
        &folder.join("EVERY-FUNCTION.md"),
        &every_function(&names, &catalogue),
    );
    assert_golden(&folder.join("progress.toml"), &progress(&names, &catalogue));
}

#[test]
fn the_rows_of_the_game_and_the_extenders_name_their_evidence() {
    let catalogue = Catalogue::builtin().expect("every group file reads");
    let real: Vec<_> = catalogue
        .functions()
        .filter(|function| function.source != Source::Synthetic)
        .collect();
    assert!(real.len() >= 150, "{} rows", real.len());
    let pages = [
        "https://geckwiki.com/",
        "https://tes5edit.github.io/fopdoc/",
        "https://www.nexusmods.com/newvegas/mods/",
    ];
    let counted = Source::Observation("game-function-numbers".to_owned());
    for function in &real {
        // A page has the name. It states no opcode: those of the game are counted in its scripts.
        assert!(
            matches!(&function.source, Source::Documented(address) if pages.iter().any(|page| address.starts_with(page))),
            "{}: {}",
            function.name,
            function.source
        );
        assert_eq!(
            function.opcode_source,
            function.opcode.map(|_| counted.clone()),
            "{}",
            function.name
        );
        assert!(function.opcode.is_none() || function.origin == "vanilla");
        assert_ne!(function.origin, "example", "{}", function.name);
    }
    let numbers = real.iter().filter(|function| function.opcode.is_some());
    assert_eq!(numbers.count(), 270);
    let counts = counts(&catalogue);
    // Whether a row that says it is built has a body, the table that binds the bodies checks (`BindProblem`).
    let built = counts.iter().filter(|(_, count)| count.built > 0);
    let built: Vec<_> = built.map(|(origin, _)| origin.as_str()).collect();
    // The first functions of extenders with a body are those about the light and the weather.
    let with_a_body = ["climate-control", "jip-ln", "johnnyguitar", "showoff"];
    assert_eq!(built, [&with_a_body[..], &["vanilla"]].concat());
    let origins: Vec<&str> = counts.keys().map(String::as_str).collect();
    assert_eq!(origins, [&with_a_body[..], &["vanilla", "xnvse"]].concat());
}

#[test]
fn only_a_row_that_cannot_be_sorted_yet_lacks_an_effect() {
    // Every row of the first set was sorted, except two whose effect waits for a decision
    // (specs/script/function-rows.md). A row that is known from calls only says nothing about it.
    let catalogue = Catalogue::builtin().expect("every group file reads");
    let unsorted: Vec<&str> = catalogue
        .functions()
        .filter(|function| function.effect == Effect::Unsorted)
        .filter(|function| !function.group.starts_with("vanilla_called_"))
        .map(|function| function.name.as_str())
        .collect();
    assert_eq!(unsorted, ["ExitGame", "Rand"]);
}
