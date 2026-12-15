// SPDX-License-Identifier: GPL-3.0-only
#![no_main]
use libfuzzer_sys::fuzz_target;
use nvdata_vfs::limited::{MAX_TEXT_FILE, read_limited_from};
use std::io::Read as _;

// Two readers: the input itself, which is far below the limit and is given back whole; and, when the input starts with
// a zero byte (a sixteen megabyte read is slow, so not every input does it), a reader of a length within three bytes of
// the limit that the second byte picks, which is read or refused on the exact boundary.
fuzz_target!(|data: &[u8]| {
    assert_eq!(read_limited_from(data).unwrap(), data);
    let [0, pick, ..] = *data else {
        return;
    };
    let length = MAX_TEXT_FILE - 3 + u64::from(pick % 7);
    let result = read_limited_from(std::io::repeat(0x5A).take(length));
    if length <= MAX_TEXT_FILE {
        assert_eq!(result.unwrap().len() as u64, length);
    } else {
        assert!(result.is_err());
    }
});
