// SPDX-License-Identifier: GPL-3.0-only

use nvdiag_contract::log::{Level, LogRecord};
use nvdiag_testkit::{covers, ids};
use proptest::prelude::*;
use serde_json::json;

use super::{Expr, Literal, LogQuery, NumberKey, Op, Path, TextKey};

fn record() -> LogRecord {
    let mut record = LogRecord::new(
        "2026-12-23T14:02:11.482Z",
        Level::Warn,
        "nvengine_codemod::host",
        "hook over budget",
    );
    record.seq = Some(1042);
    record.common.tick = Some(88_120);
    record.common.mod_id = Some("better-doors".to_owned());
    record.spans = vec!["run".to_owned(), "deliver".to_owned()];
    record.fields.insert("spent_us".to_owned(), json!(412));
    record.fields.insert("ratio".to_owned(), json!(1.5));
    record
        .fields
        .insert("hook".to_owned(), json!("weapon_damage"));
    record.fields.insert("late".to_owned(), json!(true));
    record.fields.insert("list".to_owned(), json!([1]));
    record.fields.insert("cpu/ms".to_owned(), json!(1));
    record
        .fields
        .insert("big".to_owned(), json!(9_007_199_254_740_993_u64));
    record
}

fn matches(query: &str) -> bool {
    LogQuery::parse(query)
        .unwrap_or_else(|error| panic!("{query}: {error}"))
        .matches(&record())
}

#[test]
fn a_record_matches_what_is_true_of_it() {
    covers(&[ids::log::query::MATCHES]);
    for query in [
        "level >= warn",
        "level = WARN",
        "level in info..error",
        r#"mod = "better-doors""#,
        "mod = better-doors",
        "fields.spent_us > 300",
        "fields.spent_us = 412.0",
        "fields.ratio < 2",
        "fields.late = true",
        "fields.hook = weapon_damage",
        r#"fields.hook ~ "^weapon""#,
        "fields.big = 9007199254740993",
        "fields.big != 9007199254740992",
        "fields.big > 9007199254740992.0",
        "fields.big < 9007199254740994.0",
        "fields.big < 18446744073709551616",
        "fields.big > -1e300",
        "fields.ratio > 1",
        "tick < 88120.5",
        "not tick <= 88119.5",
        "fields.\"cpu/ms\" = 1",
        "has ts",
        "target: nvengine_codemod",
        "target: nvengine_codemod::host",
        "tick in 88000..88200",
        "tick in 88120..88120",
        r#"msg ~ "budget""#,
        r#"msg ~ "\bover\b""#,
        "has tick and not has peer",
        "has fields.list",
        "spans = deliver",
        "spans ~ del",
        "ts > 2026-12-23T14:02:11Z",
        "ts in 2026-12-23T15:02:11+01:00..2026-12-23T15:02:12+01:00",
        "NOT (level = error OR level = info) AND has mod",
    ] {
        assert!(matches(query), "{query}");
    }
}

#[test]
fn a_record_does_not_match_what_is_false_of_it() {
    for query in [
        "level > warn",
        "target: nvengine_code",
        "target: host",
        "tick in 88121..90000",
        "msg ~ Budget",
        "has peer",
        "fields.spent_us = \"412\"",
        "fields.hook > 3",
        "fields.list = 1",
        "fields.list != 1",
        "fields.spent_us != \"412\"",
        "spans in e..f",
    ] {
        assert!(!matches(query), "{query}");
    }
}

#[test]
fn comparing_a_key_that_is_missing_is_false_for_every_operator() {
    for op in ["=", "!=", "<", "<=", ">", ">="] {
        assert!(!matches(&format!("peer {op} a")), "{op}");
        assert!(!matches(&format!("fields.none {op} 1")), "{op}");
    }
    assert!(!matches("exit_code in 0..9"));
    assert!(matches("not peer = a"));
}

#[test]
fn a_key_is_read_by_name_and_gives_its_value_as_text() {
    let text = |key: &str| Path::parse(key).unwrap().text(&record());
    for (key, value) in [
        ("level", "warn"),
        ("ts", "2026-12-23T14:02:11.482Z"),
        (" tick ", "88120"),
        ("mod", "better-doors"),
        ("spans", "run/deliver"),
        ("fields.ratio", "1.5"),
        ("fields.late", "true"),
        ("fields.list", "[1]"),
        ("fields.\"cpu/ms\"", "1"),
    ] {
        assert_eq!(text(key).as_deref(), Some(value), "{key}");
    }
    assert_eq!(text("peer"), None);
    for key in super::KEYS {
        assert!(Path::parse(key).is_ok(), "{key}");
    }
    for bad in ["", "colour", "mod msg", "mod = a"] {
        assert!(Path::parse(bad).is_err(), "{bad}");
    }
}

#[test]
fn and_binds_tighter_than_or() {
    let level = |level| Box::new(Expr::Compare(Path::Level, Op::Equal, Literal::Level(level)));
    let tick = Box::new(Expr::Has(Path::Number(NumberKey::Tick)));
    let query = LogQuery::parse("level = info or level = warn and has tick").unwrap();
    assert_eq!(
        query.expr(),
        &Expr::Or(
            level(Level::Info),
            Box::new(Expr::And(level(Level::Warn), tick.clone()))
        )
    );
    let query = LogQuery::parse("(level = info or level = warn) and has tick").unwrap();
    assert_eq!(
        query.expr(),
        &Expr::And(
            Box::new(Expr::Or(level(Level::Info), level(Level::Warn))),
            tick
        )
    );
}

#[test]
fn quotes_and_escapes_give_the_text() {
    let query = LogQuery::parse(r#"op = "say \"a\\b\" \d""#).unwrap();
    assert_eq!(
        query.expr(),
        &Expr::Compare(
            Path::Text(TextKey::Op),
            Op::Equal,
            Literal::Text(r#"say "a\b" \d"#.to_owned())
        )
    );
}

#[test]
fn a_bad_query_is_refused_at_the_place_where_it_goes_wrong() {
    covers(&[ids::log::query::REFUSED_WITH_POSITION]);
    for (query, at, problem) in [
        ("", 0, "expected a key"),
        ("level", 5, "expected `=`"),
        ("level >= loud", 9, "`loud` is not trace"),
        ("colour = red", 0, "`colour` is not a key"),
        ("fields. = 1", 0, "`fields.` is not a key"),
        ("tick = soon", 7, "`soon` is not a number"),
        ("tick in 1", 9, "expected `..`"),
        ("fields.a in 1..b", 15, "different types"),
        ("fields.a in 1..   b", 18, "different types"),
        ("ts > yesterday", 5, "is not a time"),
        ("mod: a", 3, "works on `target` only"),
        ("tick ~ 1", 7, "works on texts only"),
        ("msg ~ \"(\"", 6, "the pattern is not valid"),
        ("msg = \"a", 6, "no closing"),
        ("(has mod", 8, "`)`"),
        ("has mod has tick", 8, "`and`, `or` or the end"),
        ("has mod and", 11, "expected a key"),
        ("mod = ", 6, "expected a value"),
        ("mod = é and é", 13, "`é` is not a key"),
        ("target: \"\"", 8, "the name of a module"),
        ("msg ~ \"\"", 6, "expected a pattern"),
    ] {
        let error = LogQuery::parse(query).unwrap_err();
        assert_eq!(error.at, at, "{query}: {error}");
        assert!(error.problem.contains(problem), "{query}: {error}");
        assert_eq!(error.column, query[..at].chars().count() + 1);
    }
    let error = LogQuery::parse("mod = é and é").unwrap_err();
    assert!(error.to_string().starts_with("at position 13: `é` "));
}

#[test]
fn a_query_of_hostile_size_is_refused() {
    covers(&[ids::log::query::BOUNDED]);
    let deep = format!("{}has mod{}", "(".repeat(100_000), ")".repeat(100_000));
    assert!(LogQuery::parse(&deep).is_err());
    let nots = format!("{}has mod", "not ".repeat(100_000));
    assert!(LogQuery::parse(&nots).is_err());
    let long = vec!["has mod"; 100_000].join(" and ");
    assert!(LogQuery::parse(&long).is_err());
    let pattern = r#"msg ~ "(a{1000}){1000}""#;
    let error = LogQuery::parse(pattern).unwrap_err();
    assert!(error.problem.contains("size limit"), "{error}");
}

#[test]
fn the_limits_are_where_they_should_be() {
    let nested = |n: usize| format!("{}has mod{}", "(".repeat(n), ")".repeat(n));
    assert!(LogQuery::parse(&nested(63)).is_ok());
    assert!(LogQuery::parse(&nested(64)).is_err());
    // `n` tests and the `n - 1` words between them.
    let flat = |n: usize| vec!["has mod"; n].join(" and ");
    assert!(LogQuery::parse(&flat(256)).is_ok());
    assert!(LogQuery::parse(&flat(257)).is_err());
}

proptest! {
    #[test]
    fn no_text_makes_the_parser_panic(text in ".{0,80}") {
        if let Err(error) = LogQuery::parse(&text) {
            prop_assert!(text.is_char_boundary(error.at));
        }
    }

    #[test]
    fn words_of_the_language_in_any_order_never_panic(
        words in prop::collection::vec(
            prop::sample::select(vec![
                "level", "tick", "fields.a", "msg", "target", ":", "~", "=", "<=", "in", "..",
                "and", "or", "not", "has", "(", ")", "1", "warn", "\"", "\\", "-", "é",
            ]),
            0..12,
        ),
        glue in prop::sample::select(vec!["", " "]),
    ) {
        let text = words.join(glue);
        match LogQuery::parse(&text) {
            Ok(query) => {
                let _ = query.matches(&record());
            }
            Err(error) => prop_assert!(text.is_char_boundary(error.at)),
        }
    }

    #[test]
    fn a_query_and_its_opposite_never_both_hold(tick in any::<u64>(), limit in any::<u64>()) {
        let mut record = record();
        record.common.tick = Some(tick);
        let query = |text: String| LogQuery::parse(&text).unwrap().matches(&record);
        prop_assert_eq!(query(format!("tick < {limit}")), tick < limit);
        prop_assert_eq!(
            query(format!("tick < {limit}")),
            !query(format!("not tick < {limit}"))
        );
    }
}
