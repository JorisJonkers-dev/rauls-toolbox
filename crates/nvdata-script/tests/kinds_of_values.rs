// SPDX-License-Identifier: GPL-3.0-only

//! The kinds of values that the script extender's language has, in made-up rows, and what a wrong one says.

use nvdata_script::{Function, Rest, ValueType, parse_group};

/// Three made-up functions. Together they use every kind that came with the language of the script extender.
const ROWS: &str = r#"origin = "made-up"

[[function]]
name = "MadeUpGather"
returns = "map"
source = "https://docs.example.org/MadeUpGather"
summary = "Gathers something of a list."
params = [
    { name = "from", type = "list" },
    { name = "into", type = "array" },
    { name = "named", type = "text_map", optional = true },
    { name = "at", type = "key", optional = true },
    { name = "between", type = "keys", optional = true },
    { name = "chosenBy", type = "function", optional = true },
]
rest = { name = "extra", type = "pair", most = 16 }

[[function]]
name = "MadeUpWrite"
returns = "text"
source = "https://docs.example.org/MadeUpWrite"
summary = "Writes a text with values in it into a variable."
params = [
    { name = "message", type = "format" },
    { name = "target", type = "text_var" },
    { name = "place", type = "int", optional = true },
]

[[function]]
name = "MadeUpTry"
returns = "any"
source = "https://docs.example.org/MadeUpTry"
summary = "Tries an expression, and gives something else when it fails."
params = [
    { name = "tried", type = "expression" },
    { name = "otherwise", type = "any" },
]
"#;

fn rows() -> Vec<Function> {
    parse_group("made_up", ROWS).expect("a group").functions
}

fn kinds(function: &Function) -> Vec<ValueType> {
    function.params.iter().map(|param| param.ty).collect()
}

/// What the reader says about [`ROWS`] with one part replaced.
fn refused(from: &str, to: &str) -> String {
    assert!(ROWS.contains(from), "{from}");
    let error = parse_group("made_up", &ROWS.replacen(from, to, 1)).expect_err(to);
    error.to_string()
}

#[test]
fn a_row_says_every_kind_of_value() {
    use ValueType::{
        Any, Array, Expression, Format, Function, Int, Key, Keys, List, Map, Pair, Text, TextMap,
        TextVar,
    };
    let rows = rows();
    assert_eq!(rows[0].returns, Map);
    assert_eq!(kinds(&rows[0]), [List, Array, TextMap, Key, Keys, Function]);
    let rest = rows[0].rest.as_ref();
    let extra = Rest {
        name: "extra".to_owned(),
        ty: Pair,
        most: 16,
    };
    assert_eq!(rest, Some(&extra));
    assert_eq!(rows[1].returns, Text);
    assert_eq!(kinds(&rows[1]), [Format, TextVar, Int]);
    assert_eq!(rows[2].returns, Any);
    assert_eq!(kinds(&rows[2]), [Expression, Any]);
    // What may follow the parameters never has to.
    assert_eq!(rows[0].required_params(), 2);
    assert_eq!(rows[1].rest, None);
}

#[test]
fn every_kind_reads_back_from_its_word() {
    for kind in ValueType::ALL {
        assert_eq!(ValueType::parse(kind.name()), Some(*kind));
        assert_eq!(kind.to_string(), kind.name());
    }
    // The words are exact, and none of them is the word of an extender or of a script.
    for word in [
        "",
        "List",
        "string",
        "string_var",
        "array_var",
        "list of int",
    ] {
        assert_eq!(ValueType::parse(word), None, "{word}");
    }
}

#[test]
fn a_word_that_is_no_kind_names_the_file_the_line_and_the_words_that_are() {
    let error = refused("type = \"text_map\"", "type = \"string_map\"");
    assert!(
        error.starts_with("catalogue/made_up.toml: line 11: `string_map` is no kind of value: "),
        "{error}"
    );
    for kind in ValueType::ALL {
        assert!(error.contains(kind.name()), "{error}");
    }
}

#[test]
fn a_kind_that_only_an_argument_has_cannot_be_returned() {
    for (kind, instead) in [
        ("keys", "list"),
        ("pair", "map"),
        ("text_var", "text"),
        ("format", "text"),
        ("function", "form"),
        ("expression", "any"),
    ] {
        let error = refused("returns = \"any\"", &format!("returns = \"{kind}\""));
        assert_eq!(
            error,
            format!(
                "catalogue/made_up.toml: line 31: `{kind}` is a kind of parameter, and no function \
                 returns it: use `{instead}`"
            )
        );
    }
    for kind in ValueType::ALL {
        let text = ROWS.replace("returns = \"any\"", &format!("returns = \"{kind}\""));
        let read = parse_group("made_up", &text).is_ok();
        assert_eq!(read, kind.returned_as().is_none(), "{kind}");
        // What the message says to write instead can be written there.
        let instead = kind.returned_as().and_then(ValueType::returned_as);
        assert_eq!(instead, None, "{kind}");
    }
}

#[test]
fn what_follows_the_parameters_has_a_kind_and_a_number() {
    for (from, to, said) in [
        ("most = 16", "most = 0", "`most` is at least 1"),
        ("most = 16", "most = -1", "-1"),
        ("most = 16", "most = \"many\"", "expected usize"),
        (", most = 16", "", "missing field `most`"),
        (
            "\"pair\"",
            "\"format\"",
            "`format` cannot be given again and again",
        ),
        (
            "\"pair\"",
            "\"nothing\"",
            "`nothing` cannot be given again and again",
        ),
        ("\"pair\"", "\"pairs\"", "`pairs` is no kind of value"),
        (
            "most = 16",
            "most = 16, optional = true",
            "unknown field `optional`",
        ),
    ] {
        let error = refused(from, to);
        assert!(
            error.starts_with("catalogue/made_up.toml: line 16: "),
            "{error}"
        );
        assert!(error.contains(said), "{error}");
    }
}
