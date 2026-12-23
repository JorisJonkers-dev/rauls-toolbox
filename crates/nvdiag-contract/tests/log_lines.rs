// SPDX-License-Identifier: GPL-3.0-only

//! Lines of a run log: both versions are read, and what a program writes is read back equal.

use nvdiag_contract::log::{
    CommonKeys, LOG_SCHEMA_VERSION, LateMark, Level, LineError, LogHeader, LogLine, LogRecord,
    RESERVED_KEYS,
};
use nvdiag_testkit::{covers, ids};
use proptest::prelude::*;
use serde_json::{Map, Value, json};

/// Whether an error is the expected one.
type Expected = fn(&LineError) -> bool;

fn header() -> LogHeader {
    LogHeader {
        log_schema: LOG_SCHEMA_VERSION,
        run_id: "20260101T000000Z-7".to_owned(),
        program: "nvengine".to_owned(),
        version: "0.1.0".to_owned(),
        ts: "2026-01-01T00:00:00.000Z".to_owned(),
        os: "linux".to_owned(),
        arch: "x86_64".to_owned(),
        gpu: None,
        segment: 0,
    }
}

#[test]
fn a_line_of_version_one_is_read() {
    covers(&[ids::log::record::OLD_VERSION_READ]);
    let line = r#"{"kind":"header","log_schema":1,"run_id":"r","ts":"t","nvmod_version":"0.3.0","os":"linux","arch":"x86_64","note":"not a contract: keys may change with log_schema"}"#;
    let LogLine::Header(old) = LogLine::parse(line).unwrap() else {
        panic!("not a header");
    };
    assert_eq!(old.log_schema, LOG_SCHEMA_VERSION);
    assert_eq!(old.program, "nvmod");
    assert_eq!(old.version, "0.3.0");
    let read = LogLine::Header(old);
    assert_eq!(LogLine::parse(&read.to_json()), Ok(read));

    let line = r#"{"ts":"t","level":"info","run_id":"r","op":"mods list","msg":"done mods=3"}"#;
    let LogLine::Record(old) = LogLine::parse(line).unwrap() else {
        panic!("not a record");
    };
    assert_eq!(old.seq, None);
    assert_eq!(old.common.op.as_deref(), Some("mods list"));
    assert_eq!(old.msg, "done mods=3");
}

#[test]
fn a_key_from_a_later_addition_is_ignored() {
    let line = r#"{"ts":"t","level":"warn","target":"a","msg":"m","colour":"red"}"#;
    assert_eq!(
        LogLine::parse(line).unwrap(),
        LogLine::Record(Box::new(LogRecord::new("t", Level::Warn, "a", "m")))
    );
}

#[test]
fn a_line_that_is_not_a_record_says_why() {
    covers(&[ids::log::record::BAD_LINE_REPORTED]);
    let whole = LogLine::Header(header()).to_json();
    let mut newer = header();
    newer.log_schema = LOG_SCHEMA_VERSION + 1;
    let newer = LogLine::Header(newer).to_json();
    let cases: [(&str, Expected); 8] = [
        ("", |e| matches!(e, LineError::NotAnObject(_))),
        ("[1]", |e| matches!(e, LineError::NotAnObject(_))),
        (&whole[..whole.len() - 4], |e| {
            matches!(e, LineError::NotAnObject(_))
        }),
        (&newer, |e| matches!(e, LineError::Version(_))),
        (r#"{"kind":"header"}"#, |e| matches!(e, LineError::Shape(_))),
        (r#"{"kind":"poem"}"#, |e| {
            *e == LineError::UnknownKind("poem".to_owned())
        }),
        (r#"{"ts":"t","level":"loud","msg":"m"}"#, |e| {
            matches!(e, LineError::Shape(_))
        }),
        (r#"{"ts":"t","level":"info"}"#, |e| {
            matches!(e, LineError::Shape(_))
        }),
    ];
    for (line, expected) in cases {
        let error = LogLine::parse(line).unwrap_err();
        assert!(expected(&error), "{line}: {error:?}");
        assert_ne!(error.to_string(), "");
    }
}

#[test]
fn every_key_of_a_full_record_is_reserved() {
    let mut record = LogRecord::new("t", Level::Info, "a", "m");
    record.seq = Some(1);
    record.run_id = Some("r".to_owned());
    record.spans = vec!["s".to_owned()];
    record.fields.insert("a".to_owned(), json!(1));
    record.repeated = Some(2);
    record.common = CommonKeys {
        session: Some("s".to_owned()),
        tick: Some(1),
        mod_id: Some("m".to_owned()),
        form: Some("f".to_owned()),
        peer: Some("p".to_owned()),
        op: Some("o".to_owned()),
        step: Some("s".to_owned()),
        tool: Some("t".to_owned()),
        tool_version: Some("1".to_owned()),
        exit_code: Some(0),
        duration_ms: Some(1),
    };
    let written: Map<String, Value> =
        serde_json::from_str(&LogLine::Record(Box::new(record)).to_json()).unwrap();
    let mut keys: Vec<&str> = written.keys().map(String::as_str).collect();
    keys.push("kind");
    keys.sort_unstable();
    let mut reserved = RESERVED_KEYS.to_vec();
    reserved.sort_unstable();
    assert_eq!(keys, reserved);
}

#[test]
fn levels_are_ordered_by_how_serious_they_are() {
    assert!(Level::ALL.is_sorted());
    for level in Level::ALL {
        assert_eq!(level.as_str().parse(), Ok(level));
        assert_eq!(level.as_str().to_uppercase().parse(), Ok(level));
    }
    assert!("loud".parse::<Level>().is_err());
}

#[test]
fn a_record_counts_what_it_stands_for() {
    let mut record = LogRecord::new("t", Level::Info, "a", "m");
    assert_eq!(record.count(), 1);
    record.repeated = Some(40);
    assert_eq!(record.count(), 40);
}

fn value() -> impl Strategy<Value = Value> {
    prop_oneof![
        any::<bool>().prop_map(Value::from),
        any::<i64>().prop_map(Value::from),
        any::<u64>().prop_map(Value::from),
        (-1.0e12..1.0e12_f64).prop_map(Value::from),
        ".{0,12}".prop_map(Value::from),
    ]
}

prop_compose! {
    fn record()(
        texts in (".{0,20}", "[a-z_:]{0,12}", ".{0,20}"),
        level in prop::sample::select(Level::ALL.to_vec()),
        seq in any::<Option<u64>>(),
        run_id in prop::option::of(".{0,8}"),
        common in (
            prop::collection::vec(prop::option::of(".{0,8}"), 8),
            any::<(Option<u64>, Option<i64>, Option<u64>)>(),
        ),
        spans in prop::collection::vec(".{0,6}", 0..4),
        fields in prop::collection::btree_map(".{0,8}", value(), 0..5),
        repeated in any::<Option<u64>>(),
    ) -> LogRecord {
        let mut record = LogRecord::new(&texts.0, level, &texts.1, &texts.2);
        record.seq = seq;
        record.run_id = run_id;
        let mut texts = common.0.into_iter().map(Option::unwrap_or_default).map(Some);
        let mut next = || texts.next().flatten().filter(|text| !text.is_empty());
        record.common = CommonKeys {
            session: next(),
            tick: common.1.0,
            mod_id: next(),
            form: next(),
            peer: next(),
            op: next(),
            step: next(),
            tool: next(),
            tool_version: next(),
            exit_code: common.1.1,
            duration_ms: common.1.2,
        };
        record.spans = spans;
        record.fields = fields.into_iter().collect();
        record.repeated = repeated;
        record
    }
}

proptest! {
    #[test]
    fn a_record_is_read_back_as_it_was_written(record in record()) {
        covers(&[ids::log::record::ROUND_TRIP]);
        let line = LogLine::Record(Box::new(record));
        let text = line.to_json();
        prop_assert!(!text.contains('\n'));
        prop_assert_eq!(LogLine::parse(&text), Ok(line));
    }

    #[test]
    fn a_header_and_a_late_mark_are_read_back(
        texts in (".{0,8}", ".{0,8}"),
        gpu in prop::option::of(".{0,8}"),
        numbers in any::<(u32, u32)>(),
    ) {
        let mut header = header();
        header.run_id = texts.0;
        header.program = texts.1;
        header.gpu = gpu;
        header.segment = numbers.0;
        for line in [LogLine::Header(header), LogLine::Late(LateMark { records: numbers.1 })] {
            prop_assert_eq!(LogLine::parse(&line.to_json()), Ok(line));
        }
    }

    #[test]
    fn no_text_makes_the_reader_panic(text in ".{0,60}") {
        let _ = LogLine::parse(&text);
    }
}
