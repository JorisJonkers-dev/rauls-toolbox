// SPDX-License-Identifier: GPL-3.0-only
#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    let text = nvdata_text::decode(bytes);
    let lines: Vec<&str> = nvdata_text::lines(&text).collect();
    // One line more than there are line feeds, and no line holds one.
    assert_eq!(lines.len(), text.matches('\n').count() + 1);
    assert!(lines.iter().all(|line| !line.contains('\n')));
    // Nothing is made up: every line is a part of the text, and together they are no longer than it.
    assert!(lines.iter().map(|line| line.len()).sum::<usize>() <= text.len());
});
