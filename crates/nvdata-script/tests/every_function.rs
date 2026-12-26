// SPDX-License-Identifier: GPL-3.0-only

//! The list of every documented function that ships in the crate: it breaks no rule, and it holds every name of the
//! registers under `specs/script/` once, in the family of its page.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use nvdata_script::names::{Page, State, state};
use nvdata_script::{Catalogue, Names, Source};

fn names() -> Names {
    Names::builtin().expect("every list of names reads")
}

fn catalogue() -> Catalogue {
    Catalogue::builtin().expect("every group file reads")
}

/// The names of the registers of one extender, each with the wiki's family that the register files it under.
fn register(origin: &str) -> Vec<(String, String)> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs/script");
    let mut names = Vec::new();
    for file in fs::read_dir(folder).expect("the specs of the scripts") {
        let path = file.expect("a file").path();
        let stem = path.file_stem().and_then(|stem| stem.to_str());
        let part = stem.and_then(|stem| stem.strip_prefix("register-")?.strip_prefix(origin));
        if !part.is_some_and(|part| {
            part.trim_matches(|c: char| c == '-' || c.is_ascii_digit())
                .is_empty()
        }) {
            continue;
        }
        let text = fs::read_to_string(&path).expect("a register");
        for claim in text
            .lines()
            .filter_map(|line| line.strip_prefix("- claim: "))
        {
            let (family, rest) = claim
                .strip_prefix("Filed first under the family \"")
                .and_then(|claim| claim.split_once('"'))
                .unwrap_or_else(|| panic!("{}: another form of claim: {claim}", path.display()));
            // Between two marks of code stands a name, or what is between two names.
            let its = rest.split('`').skip(1).step_by(2);
            names.extend(its.map(|name| (name.to_owned(), family.to_owned())));
        }
    }
    names
}

#[test]
fn the_list_breaks_no_rule_and_holds_every_row() {
    let problems = names().problems(&catalogue());
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn every_name_of_the_registers_is_on_the_list_once_and_in_its_family() {
    let list = names();
    let mut its = BTreeMap::new();
    for family in &list.families {
        for wiki in &family.wiki {
            let other = its.insert(wiki.as_str(), family.id.as_str());
            assert_eq!(other, None, "{wiki} belongs to two families");
        }
    }
    let mut listed: BTreeMap<String, Vec<_>> = BTreeMap::new();
    for function in &list.functions {
        let name = function.name.to_ascii_lowercase();
        listed.entry(name).or_default().push(function);
    }
    // The counts are those that the registers state.
    for (origin, count) in [
        ("xnvse", 600),
        ("jip-ln", 1050),
        ("johnnyguitar", 359),
        ("showoff", 173),
    ] {
        let register = register(origin);
        assert_eq!(register.len(), count, "{origin}");
        for (name, wiki) in register {
            let functions = listed.get(&name.to_ascii_lowercase());
            let functions = functions.unwrap_or_else(|| panic!("{name} is not on the list"));
            let [function] = &functions[..] else {
                panic!("{name} is on the list {} times", functions.len());
            };
            assert!(
                function.origins.iter().any(|one| one == origin),
                "{name} has the origins {:?}, and the register of {origin} names it",
                function.origins
            );
            let family = its.get(wiki.as_str());
            assert_eq!(family, Some(&function.family.as_str()), "{name}: {wiki}");
        }
    }
}

#[test]
fn a_function_without_a_page_of_its_own_is_one_of_the_game_and_is_wanted() {
    // Every function of an extender was taken from its own page. What a condition can name was not.
    let list = names();
    let wanted = list
        .functions
        .iter()
        .filter(|function| matches!(function.page, Page::Wanted { .. }));
    let mut count = 0;
    for function in wanted {
        assert_eq!(function.origins, ["vanilla"], "{}", function.name);
        count += 1;
    }
    assert_ne!(count, 0);
}

#[test]
fn a_function_counts_as_built_only_with_a_body() {
    let (list, catalogue) = (names(), catalogue());
    let with = |wanted| {
        let functions = list.functions.iter();
        functions
            .filter(|function| state(&function.name, &catalogue) == wanted)
            .count()
    };
    let real = |built| {
        let rows = catalogue.functions();
        rows.filter(|row| row.source != Source::Synthetic && row.built == built)
            .count()
    };
    assert_eq!(with(State::Body), real(true));
    assert_eq!(with(State::Row), real(false));
    assert_ne!(with(State::NoRow), 0);
}
