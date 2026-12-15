// SPDX-License-Identifier: GPL-3.0-only
#![no_main]
use libfuzzer_sys::fuzz_target;
use nvdata_esm::Plugin;
use nvdata_esm::container::{Limits, visit_records};

/// Limits low enough that a bomb costs little here.
const LIMITS: Limits = Limits {
    max_depth: 16,
    max_nodes: 100_000,
    max_decompressed_record: 1 << 20,
};

// The first byte picks the mode: an odd byte puts the plugin signature in front of the rest, so that the input
// reaches the walk and no seed has to start with a game file signature (the guard refuses those).
fuzz_target!(|data: &[u8]| {
    let Some((&pick, rest)) = data.split_first() else {
        return;
    };
    let mut bytes = Vec::new();
    if pick % 2 == 1 {
        bytes.extend_from_slice(b"TES4");
    }
    bytes.extend_from_slice(rest);
    let Ok(plugin) = Plugin::parse_with(&bytes, &LIMITS) else {
        return;
    };
    // What reads writes back to the same bytes.
    assert_eq!(plugin.to_bytes().as_deref(), Ok(&bytes[..]));
    let _ = plugin.header(nvdata_esm::Rules::TOLERANT);
    let _ = plugin.header_extras();
    let _ = plugin.counts();
    visit_records(plugin.nodes(), &mut |record, _| {
        match record.payload_limited(LIMITS.max_decompressed_record) {
            Ok((payload, _)) => {
                assert!(payload.len() <= LIMITS.max_decompressed_record.max(record.raw.len()));
                let _ = record.subrecords();
            }
            Err(error) => {
                let _ = error.to_string();
            }
        }
    });
});
