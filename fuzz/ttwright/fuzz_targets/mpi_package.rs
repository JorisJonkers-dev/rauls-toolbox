// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: ttwright-rs/ttwright-fuzz
//! An MPI package (a TES4 archive) read from arbitrary bytes must fail cleanly, never panic or hang.
#![no_main]

use libfuzzer_sys::fuzz_target;
use ttwright_api::MpiStore;

// The first byte picks the mode: an odd byte puts the archive signature in front of the rest, so that the input
// reaches the file table and no seed has to start with a game file signature (the guard refuses those).
fuzz_target!(|data: &[u8]| {
    let Some((&pick, rest)) = data.split_first() else {
        return;
    };
    let mut bytes = Vec::new();
    if pick % 2 == 1 {
        bytes.extend_from_slice(b"BSA\0");
    }
    bytes.extend_from_slice(rest);
    if let Ok(store) = MpiStore::from_bytes(&bytes) {
        let _ = store.get_manifest();
        let _ = store.file_count();
    }
});
