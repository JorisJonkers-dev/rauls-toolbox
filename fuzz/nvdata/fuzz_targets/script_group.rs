// SPDX-License-Identifier: GPL-3.0-only
#![no_main]
use libfuzzer_sys::fuzz_target;

// The first byte is the length of the group name (at most 15 bytes) that follows it; the rest is the file's text.
fuzz_target!(|data: &[u8]| {
    let Some((&length, rest)) = data.split_first() else {
        return;
    };
    let (name, text) = rest.split_at(usize::from(length % 16).min(rest.len()));
    let (name, text) = (String::from_utf8_lossy(name), String::from_utf8_lossy(text));
    // A refusal is fine. A group that is read says whose it is on every row, and on which line the row begins.
    if let Ok(group) = nvdata_script::parse_group(&name, &text) {
        assert_eq!(group.name, name);
        let mut before = 0;
        for function in &group.functions {
            assert!(function.group == name && function.origin == group.origin);
            assert!(function.origins.iter().any(|one| one.id == group.origin));
            assert!((before..=text.lines().count()).contains(&function.line));
            before = function.line;
        }
    }
});
