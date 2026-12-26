// SPDX-License-Identifier: GPL-3.0-only

use super::*;
use crate::row::parse_group;

const FAMILIES: &str = r#"
[[family]]
id = "first"
title = "What comes first"
wiki = ["Made-up Functions"]

[[family]]
id = "second"
title = "What comes second"
wiki = []
"#;

const GAME_FILE: &str = r#"
origin = "vanilla"
title = "The game"
pages = "https://docs.example.org/"
seen_on = "https://docs.example.org/all"
functions = [
    { name = "MadeUpAsk", family = "second" },
    { name = "MadeUpTell", family = "first", page = "MadeUpTell_(Function)" },
]
"#;

const EXTENDER_FILE: &str = r#"
origin = "made-up"
title = "The made-up extender"
pages = "https://docs.example.org/"
functions = [
    { name = "MadeUpZero", family = "first" },
    { name = "madeUpCount", family = "first", also = ["older"] },
    { name = "MadeUpFar", family = "second", page = "https://other.example.org/far" },
]
"#;

const OLDER_FILE: &str = r#"
origin = "older"
title = "The older extender"
pages = "https://docs.example.org/"
"#;

const ROWS: &str = r#"origin = "made-up"

[[function]]
name = "MadeUpCount"
alias = "muc"
returns = "int"
source = "https://docs.example.org/MadeUpCount"
summary = "Counts."
built = true

[[function]]
name = "MadeUpZero"
returns = "int"
source = "https://docs.example.org/MadeUpZero"
summary = "Gives nothing."
"#;

fn list(files: &[(&str, &str)]) -> Names {
    Names::from_files(FAMILIES, files).expect("the files read")
}

fn all() -> Names {
    list(&[
        ("made_up", EXTENDER_FILE),
        ("older", OLDER_FILE),
        ("vanilla", GAME_FILE),
    ])
}

fn rows(text: &str) -> Catalogue {
    Catalogue::from_groups(vec![parse_group("made_up", text).expect("a group")])
}

#[test]
fn a_page_is_the_one_with_the_name_unless_the_line_or_the_file_says_another() {
    let names = all();
    let page = |name: &str| names.get(name).expect("on the list").page.clone();
    let own = |address: &str| Page::Own(address.to_owned());
    assert_eq!(
        page("MADEUPCOUNT"),
        own("https://docs.example.org/madeUpCount")
    );
    assert_eq!(page("MadeUpFar"), own("https://other.example.org/far"));
    assert_eq!(
        page("MadeUpTell"),
        own("https://docs.example.org/MadeUpTell_(Function)")
    );
    let seen_on = "https://docs.example.org/all".to_owned();
    assert_eq!(page("MadeUpAsk"), Page::Wanted { seen_on });
}

#[test]
fn how_far_a_function_is_comes_from_the_rows_alone() {
    let rows = rows(ROWS);
    assert_eq!(state("madeUpCount", &rows), State::Body);
    assert_eq!(state("MadeUpZero", &rows), State::Row);
    assert_eq!(state("MadeUpFar", &rows), State::NoRow);
}

#[test]
fn a_made_up_row_builds_no_function_of_the_list() {
    let text = ROWS.replace("\"https://docs.example.org/MadeUpCount\"", "\"synthetic\"");
    assert_eq!(state("MadeUpCount", &rows(&text)), State::NoRow);
}

#[test]
fn a_valid_list_has_no_problem() {
    assert_eq!(all().problems(&rows(ROWS)), Vec::<String>::new());
}

/// The only problem of the list when one text in one of its files is another.
fn problem(file: &str, from: &str, to: &str) -> String {
    let changed = |text: &str| {
        if text == file {
            assert!(text.contains(from), "{from}");
            text.replacen(from, to, 1)
        } else {
            text.to_owned()
        }
    };
    let (extender, older, game) = (
        changed(EXTENDER_FILE),
        changed(OLDER_FILE),
        changed(GAME_FILE),
    );
    let names = list(&[
        ("made_up", &extender),
        ("older", &older),
        ("vanilla", &game),
    ]);
    let problems = names.problems(&rows(&changed(ROWS)));
    assert_eq!(problems.len(), 1, "{problems:?}");
    problems.into_iter().next().unwrap_or_default()
}

#[test]
fn every_broken_rule_is_named() {
    for (file, from, to, said) in [
        // One function in two files, in another case.
        (
            GAME_FILE,
            "MadeUpAsk",
            "MADEUPFAR",
            "`madeupfar` is listed more than once (made-up, vanilla)",
        ),
        // One function under two names.
        (
            GAME_FILE,
            "MadeUpAsk",
            "Muc",
            "`muc` is a second name of `MadeUpCount`",
        ),
        (GAME_FILE, "MadeUpAsk", "Made Up", "`Made Up` is not a name"),
        (
            GAME_FILE,
            "\"second\"",
            "\"third\"",
            "of the family `third`",
        ),
        (
            GAME_FILE,
            "https://docs.example.org/all",
            "a forum",
            "`a forum` is no https address",
        ),
        (
            EXTENDER_FILE,
            "[\"older\"]",
            "[\"newer\"]",
            "the origin `newer`, which has no file",
        ),
        (
            EXTENDER_FILE,
            "[\"older\"]",
            "[\"made-up\"]",
            "the origin `made-up` twice",
        ),
        (
            OLDER_FILE,
            "\"older\"",
            "\"made up\"",
            "the origin `made up` is no id",
        ),
        // A row and the list have to agree.
        (
            EXTENDER_FILE,
            "MadeUpZero",
            "MadeUpOne",
            "`MadeUpZero` has a row and is not on the list",
        ),
        (
            ROWS,
            "returns",
            "origins = [\"made-up\", \"other\"]\nreturns",
            "has the origin `other`, which the list does not name",
        ),
    ] {
        if file == OLDER_FILE {
            // Its functions then have an origin without a file too.
            let names = list(&[("older", &file.replace(from, to))]);
            let problems = names.problems(&Catalogue::default());
            assert!(
                problems.iter().any(|one| one.contains(said)),
                "{problems:?}"
            );
            continue;
        }
        let problem = problem(file, from, to);
        assert!(problem.contains(said), "{said}: {problem}");
    }
}

#[test]
fn a_file_with_an_unknown_key_is_refused_with_its_name() {
    let text = GAME_FILE.replacen("seen_on", "state", 1);
    let error = Names::from_files(FAMILIES, &[("vanilla", &text)]).expect_err("no such key");
    assert!(
        error.to_string().starts_with("names/vanilla.toml: "),
        "{error}"
    );
    let error = Names::from_files("families = 1", &[]).expect_err("no families");
    assert_eq!(error.file, "families.toml");
}

#[test]
fn the_page_has_the_families_in_their_order_and_every_function_once() {
    let page = every_function(&all(), &rows(ROWS));
    // The game first, then the origin with the most functions. A function with two origins counts for both.
    let origins = "| The game | `vanilla` | 2 | 0 | 0 | 1 |\n\
                   | The made-up extender | `made-up` | 3 | 2 | 1 | 0 |\n\
                   | The older extender | `older` | 1 | 1 | 1 | 0 |\n\
                   | **All** | | 5 | 2 | 1 | 1 |\n";
    assert!(page.contains(origins), "{page}");
    let families = "| 1 | What comes first | 3 | 2 | 1 | 0 |\n\
                    | 2 | What comes second | 2 | 0 | 0 | 1 |\n";
    assert!(page.contains(families), "{page}");
    let (_, first) = page
        .split_once("## 1. What comes first\n")
        .expect("the first");
    let (first, second) = first
        .split_once("\n## 2. What comes second\n")
        .expect("the second");
    let lines = |part: &str| part.lines().skip(3).map(str::to_owned).collect::<Vec<_>>();
    assert_eq!(
        lines(first),
        [
            "| [`madeUpCount`](https://docs.example.org/madeUpCount) | made-up, older | body |",
            "| [`MadeUpTell`](https://docs.example.org/MadeUpTell_(Function)) | vanilla | no row |",
            "| [`MadeUpZero`](https://docs.example.org/MadeUpZero) | made-up | row |",
        ]
    );
    assert_eq!(
        lines(second),
        [
            "| `MadeUpAsk`, page wanted, [named here](https://docs.example.org/all) | vanilla | no row |",
            "| [`MadeUpFar`](https://other.example.org/far) | made-up | no row |",
        ]
    );
}

#[test]
fn the_counts_for_the_bars_have_every_origin_in_the_order_of_the_page() {
    let text = progress(&all(), &rows(ROWS));
    let bars: toml::Table = toml::from_str(&text).expect("TOML");
    assert_eq!(bars["total"].as_integer(), Some(5));
    assert_eq!(bars["built"].as_integer(), Some(1));
    let bars = bars["bar"].as_array().expect("the bars");
    let bars: Vec<_> = bars
        .iter()
        .map(|bar| {
            (
                bar["title"].as_str(),
                bar["total"].as_integer(),
                bar["built"].as_integer(),
            )
        })
        .collect();
    assert_eq!(
        bars,
        [
            (Some("The game"), Some(2), Some(0)),
            (Some("The made-up extender"), Some(3), Some(1)),
            (Some("The older extender"), Some(1), Some(1)),
        ]
    );
}
