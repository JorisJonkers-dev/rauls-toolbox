// SPDX-License-Identifier: GPL-3.0-only

//! Rows that several extenders have, the version that brought a function, and functions with several names.

use nvdata_script::{Catalogue, Function, Origin, Problem, parse_group};

/// Two made-up functions: one that two extenders have, and one that says nothing about it.
const ROWS: &str = r#"origin = "made-up"

[[function]]
name = "MadeUpEach"
alias = ["mue", "MadeUpForEach"]
origins = [
    "older-made-up",
    { id = "made-up", since = "6.1.6" },
]
returns = "nothing"
source = "https://docs.example.org/MadeUpEach"
summary = "Does something for each entry."

[[function]]
name = "MadeUpOnce"
alias = "muo"
returns = "nothing"
source = "https://docs.example.org/MadeUpOnce"
summary = "Does something once."
"#;

fn origin(id: &str, since: Option<&str>) -> Origin {
    Origin {
        id: id.to_owned(),
        since: since.map(str::to_owned),
    }
}

fn rows(text: &str) -> Vec<Function> {
    parse_group("made_up", text).expect("a group").functions
}

/// What the reader says about [`ROWS`] with one part replaced.
fn refused(from: &str, to: &str) -> String {
    assert!(ROWS.contains(from), "{from}");
    let error = parse_group("made_up", &ROWS.replacen(from, to, 1)).expect_err(to);
    error.to_string()
}

#[test]
fn a_row_names_every_origin_and_the_version_of_each() {
    let rows = rows(ROWS);
    assert_eq!(
        rows[0].origins,
        [
            origin("older-made-up", None),
            origin("made-up", Some("6.1.6")),
        ]
    );
    // The origin of the file stays the one that the source is about.
    assert_eq!(rows[0].origin, "made-up");
    // A row that says nothing has the origin of its file.
    assert_eq!(rows[1].origins, [origin("made-up", None)]);
    let written: Vec<String> = rows[0].origins.iter().map(ToString::to_string).collect();
    assert_eq!(written, ["older-made-up", "made-up since 6.1.6"]);
    // The lines on which the two begin.
    assert_eq!((rows[0].line, rows[1].line), (3, 14));
}

#[test]
fn a_version_is_written_as_a_page_names_it() {
    for version in ["4", "56.61", "6.4.9", "1.0 beta 9"] {
        let text = ROWS.replace("6.1.6", version);
        let read = rows(&text).remove(0).origins.remove(1);
        assert_eq!(read.since.as_deref(), Some(version));
    }
    for version in [
        "",
        "v6",
        "6.",
        ".6",
        "6..1",
        "6.x",
        "6.1b",
        "1.0 beta",
        "1.0 beta ",
        "beta 9",
        " 6",
        "6 beta 1 beta 2",
    ] {
        let error = refused("6.1.6", version);
        assert!(
            error.starts_with("catalogue/made_up.toml: line 8: "),
            "{error}"
        );
        assert!(error.contains("a version between quotes"), "{error}");
    }
    // As a number, 6.10 would be 6.1.
    let number = refused("\"6.1.6\"", "6.10");
    assert!(
        number.starts_with("catalogue/made_up.toml: line 8: "),
        "{number}"
    );
    assert!(
        number.contains("a version between quotes, such as \"6.1.6\""),
        "{number}"
    );
}

#[test]
fn a_wrong_origin_names_the_file_the_line_and_what_to_write() {
    for (from, to, line, said) in [
        (
            "\"older-made-up\"",
            "\"older made up\"",
            7,
            "an origin, such as \"xnvse\"",
        ),
        (
            "\"older-made-up\"",
            "\"\"",
            7,
            "an origin, such as \"xnvse\"",
        ),
        ("\"older-made-up\"", "4", 7, "an origin, such as \"xnvse\""),
        ("id = \"made-up\", ", "", 8, "missing field `id`"),
        (
            "id = \"made-up\"",
            "id = \"made up\"",
            8,
            "the id of an origin, such as \"xnvse\"",
        ),
        ("since =", "from =", 8, "unknown field `from`"),
        (
            "\"older-made-up\"",
            "\"made-up\"",
            6,
            "names `made-up` twice: keep one of them",
        ),
    ] {
        let error = refused(from, to);
        let place = format!("catalogue/made_up.toml: line {line}: ");
        assert!(error.starts_with(&place), "{to}: {error}");
        assert!(error.contains(said), "{to}: {error}");
    }
    let row = |origins: &str| {
        let text = ROWS.replace("alias = \"muo\"", origins);
        parse_group("made_up", &text)
            .expect_err(origins)
            .to_string()
    };
    assert_eq!(
        row("origins = []"),
        "catalogue/made_up.toml: line 16: `origins` names no origin: name one, or leave it out for the origin of \
         the file"
    );
    assert_eq!(
        row("origins = [\"another\"]"),
        "catalogue/made_up.toml: line 14: `MadeUpOnce` names its origins, and `made-up`, the origin of this file, is \
         not among them: add it, or move the row to a file of one of its origins"
    );
}

#[test]
fn a_function_is_called_by_each_of_its_names() {
    let catalogue = Catalogue::from_groups(vec![parse_group("made_up", ROWS).expect("a group")]);
    assert_eq!(catalogue.problems(), []);
    for name in ["madeupeach", "MUE", "MadeUpForEach"] {
        let row = catalogue.by_name(name).expect(name);
        assert_eq!(row.name, "MadeUpEach");
    }
    let row = catalogue.by_name("muo").expect("the other name");
    assert_eq!(row.names().collect::<Vec<_>>(), ["MadeUpOnce", "muo"]);
    for (from, to) in [
        ("\"muo\"", "5"),
        ("\"muo\"", "[5]"),
        ("\"muo\"", "{ a = 1 }"),
    ] {
        let error = refused(from, to);
        assert!(
            error.starts_with("catalogue/made_up.toml: line 16: "),
            "{error}"
        );
        assert!(error.contains("expected a "), "{error}");
    }
}

#[test]
fn a_name_belongs_to_one_row() {
    let problems = |text: &str| {
        let other = "origin = \"other\"\n\n[[function]]\nname = \"MadeUpForEach\"\nreturns = \"int\"\n\
                     source = \"https://docs.example.org/Other\"\nsummary = \"Another one.\"\n";
        let groups = [("made_up", text), ("other", other)];
        let groups = groups.map(|(name, text)| parse_group(name, text).expect("a group"));
        let problems = Catalogue::from_groups(groups.into()).problems();
        problems.iter().map(Problem::to_string).collect::<Vec<_>>()
    };
    let taken = |name: &str, places: &str| {
        format!(
            "the name `{name}` is in more than one row ({places}): leave it with one of them. When they are one \
             function, write one row with several `origins`"
        )
    };
    // The second of its other names is the name of a row in another file.
    let both = "catalogue/made_up.toml: line 3, catalogue/other.toml: line 3";
    assert_eq!(problems(ROWS), [taken("madeupforeach", both)]);
    // Two rows with one other name, and one row that has a name twice.
    let text = ROWS.replace("MadeUpForEach", "MUO");
    let two = "catalogue/made_up.toml: line 3, catalogue/made_up.toml: line 14";
    assert_eq!(problems(&text), [taken("muo", two)]);
    let text = ROWS.replace("MadeUpForEach", "MUE");
    assert_eq!(
        problems(&text),
        ["catalogue/made_up.toml: line 3: the row has the name `mue` twice: leave it out once"]
    );
    let text = ROWS.replace("MadeUpForEach", "Made-Up");
    assert_eq!(
        problems(&text),
        ["catalogue/made_up.toml: line 3: `Made-Up` is not a name: use letters, digits and `_`"]
    );
}
