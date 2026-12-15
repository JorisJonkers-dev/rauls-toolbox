// SPDX-License-Identifier: GPL-3.0-only
#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    let text = nvdata_text::decode(bytes);
    let without_mark = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    match std::str::from_utf8(without_mark) {
        // Valid UTF-8 passes through unchanged, apart from the byte order mark.
        Ok(valid) => assert_eq!(text, valid),
        // Anything else is read as Windows-1252: one character per byte, and writing it back gives the bytes.
        Err(_) => {
            assert_eq!(text.chars().count(), without_mark.len());
            assert_eq!(
                nvdata_text::encode_windows_1252(&text).as_deref(),
                Some(without_mark)
            );
        }
    }
});
