// SPDX-License-Identifier: GPL-3.0-only

use std::collections::BTreeSet;

use super::*;

const OLD: &str = "
// a comment
package a:b@0.3.0;

interface types {
    variant value { nothing, int(s64) }
    type form = u64;
    record kept { name: string, about: option<u32> }
}

interface host {
    use types.{form};
    log: func(line: string) -> result<_, string>;
}

interface guest {
    on-hook: func(hook: u32);
}

world mod {
    import host;
    export guest;
}
";

fn read(text: &str) -> Package {
    Package::read(text).expect("readable")
}

fn after(from: &str, to: &str) -> Vec<(String, Rule)> {
    assert!(OLD.contains(from), "{from}");
    compare(&read(OLD), &read(&OLD.replace(from, to)), &BTreeSet::new())
        .into_iter()
        .map(|d| (d.place, d.rule))
        .collect()
}

fn one(place: &str, rule: Rule) -> Vec<(String, Rule)> {
    vec![(place.to_owned(), rule)]
}

#[test]
fn comments_and_spacing_are_no_difference() {
    assert_eq!(after("// a comment", "/// Another."), []);
    assert_eq!(after("result<_, string>", "result<_,string>"), []);
}

#[test]
fn something_new_is_allowed() {
    assert!(!Rule::NewItem.breaks());
    assert_eq!(
        after("log: func", "say: func();\n    log: func"),
        one("/host/say", Rule::NewItem)
    );
    assert_eq!(
        after("world mod", "interface more { x: func(); }\nworld mod"),
        one("/more", Rule::NewItem)
    );
    assert_eq!(
        after("import host;", "import host;\n    import types;"),
        one("/mod/import/types", Rule::NewItem)
    );
}

#[test]
fn something_gone_renamed_or_of_another_type_needs_a_version() {
    assert_eq!(
        after("log: func(line: string) -> result<_, string>;", ""),
        one("/host/log", Rule::Gone)
    );
    assert_eq!(
        after("type form = u64", "type form = u32"),
        one("/types/form", Rule::AnotherType)
    );
    assert_eq!(
        after("(line: string)", "(text: string)"),
        one("/host/log", Rule::AnotherType)
    );
    assert_eq!(
        after("int(s64)", "int(s32)"),
        one("/types/value/int", Rule::AnotherType)
    );
    let renamed = after("name: string,", "title: string,");
    assert!(renamed.contains(&("/types/kept/name".into(), Rule::Gone)));
    assert_eq!(
        after(
            "name: string, about: option<u32>",
            "about: option<u32>, name: string"
        ),
        one("/types/kept", Rule::Reordered)
    );
}

#[test]
fn what_a_mod_built_before_does_not_have_needs_a_version() {
    assert_eq!(
        after("int(s64) }", "int(s64), flag(bool) }"),
        one("/types/value/flag", Rule::ValueAdded)
    );
    assert_eq!(
        after("option<u32> }", "option<u32>, more: bool }"),
        one("/types/kept/more", Rule::NewRequiredField)
    );
    assert_eq!(
        after("on-hook: func", "migrate: func();\n    on-hook: func"),
        one("/guest/migrate", Rule::NewDemand)
    );
}

#[test]
fn the_reader_refuses_what_it_does_not_know() {
    for text in [
        OLD.replace("type form = u64;", "enum colour { red }"),
        OLD.replace("type form = u64;", "resource file;"),
        OLD.replace("result<_, string>", "stream<u8>"),
        OLD.replace("import host;", "include other;"),
        format!("{OLD}\n/* block */"),
    ] {
        assert!(Package::read(&text).is_err(), "{text}");
    }
}

#[test]
fn a_new_version_is_a_new_major_or_before_one_a_new_minor() {
    let at = |version: &str| read(&OLD.replace("0.3.0", version));
    assert!(at("0.4.0").is_new_version_of(&at("0.3.0")));
    assert!(at("1.0.0").is_new_version_of(&at("0.3.0")));
    assert!(!at("0.3.1").is_new_version_of(&at("0.3.0")));
    assert!(!at("1.1.0").is_new_version_of(&at("1.0.0")));
    assert!(at("2.0.0").is_new_version_of(&at("1.0.0")));
}
