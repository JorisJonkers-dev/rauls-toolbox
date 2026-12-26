// SPDX-License-Identifier: GPL-3.0-only

//! The rows that the README shows can be read as they stand there.

use nvdata_script::{Catalogue, Source, ValueType, parse_group};

const README: &str = include_str!("../README.md");

/// The examples of the README, each as a group file of its own.
fn examples() -> Vec<String> {
    let blocks = README.split("```toml\n").skip(1);
    let ends = blocks.filter_map(|block| block.split_once("```"));
    ends.map(|(rows, _)| {
        if rows.starts_with("origin") {
            rows.to_owned()
        } else {
            format!("origin = \"example\"\n\n{rows}")
        }
    })
    .collect()
}

#[test]
fn every_row_of_the_readme_reads_and_breaks_no_rule() {
    let groups: Vec<_> = examples()
        .iter()
        .map(|text| parse_group("readme", text).expect(text))
        .collect();
    let catalogue = Catalogue::from_groups(groups);
    assert_ne!(catalogue.functions().count(), 0);
    assert_eq!(catalogue.problems(), []);
    // They are made up, and they say so.
    assert!(
        catalogue
            .functions()
            .all(|row| row.source == Source::Synthetic)
    );
}

#[test]
fn the_readme_explains_every_kind_of_value() {
    let (_, kinds) = README
        .split_once("### Kinds of values\n")
        .expect("the part");
    let (first_table, _) = kinds
        .split_once("\n\nWhere two words fit")
        .expect("the table");
    let words: Vec<String> = first_table
        .lines()
        .filter_map(|line| line.strip_prefix("| `")?.split_once(" | "))
        .flat_map(|(words, _)| words.trim_end_matches('`').split("`, `"))
        .map(str::to_owned)
        .collect();
    let kinds: Vec<String> = ValueType::ALL.iter().map(ToString::to_string).collect();
    assert_eq!(words, kinds);
}
