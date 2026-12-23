// SPDX-License-Identifier: GPL-3.0-only
//! Fuzz harness for the query language of run logs. The input is a query, a line break and a line of a log.
//! Properties: neither parser panics, a refusal points at the start of a character, and asking the same query
//! twice gives the same answer.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nvdiag_contract::log::LogLine;
use nvdiag_core::query::LogQuery;

fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    let (query, line) = text.split_once('\n').unwrap_or((text, ""));
    match LogQuery::parse(query) {
        Ok(query) => {
            if let Ok(LogLine::Record(record)) = LogLine::parse(line) {
                assert_eq!(query.matches(&record), query.matches(&record));
            }
        }
        Err(error) => assert!(query.is_char_boundary(error.at)),
    }
});
