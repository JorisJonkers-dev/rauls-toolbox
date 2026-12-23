// SPDX-License-Identifier: GPL-3.0-only
//! Fuzz harness for the reader of one line of a run log. Properties: no line makes it panic, and a line that is
//! read is written as one line that reads back equal.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nvdiag_contract::log::LogLine;

fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    if let Ok(read) = LogLine::parse(text) {
        let written = read.to_json();
        assert!(!written.contains('\n'));
        assert_eq!(LogLine::parse(&written).as_ref(), Ok(&read));
    }
});
