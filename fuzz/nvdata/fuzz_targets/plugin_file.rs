// SPDX-License-Identifier: GPL-3.0-only
#![no_main]
use libfuzzer_sys::fuzz_target;
use nvdata_esm::Plugin;
use nvdata_esm::container::{Limits, visit_records};
use nvdata_esm::script_units::{ReadIssues, visit_units};
use nvdata_esm::scripts::{ScanLimits, command_calls, visit_compiled_scripts};

/// Limits low enough that a bomb costs little here.
const LIMITS: Limits = Limits {
    max_depth: 16,
    max_nodes: 100_000,
    max_decompressed_record: 1 << 20,
};

/// The same for the scripts, low enough that a seed reaches each of them.
const SCRIPT_LIMITS: ScanLimits = ScanLimits {
    scripts: 8,
    script_bytes: 4096,
    inflated: 1 << 16,
    inflated_total: 1 << 18,
};

/// The two readers of scripts give no more than their limits, and say when they left something out.
fn scripts(bytes: &[u8]) {
    let (mut count, mut kept) = (0, 0);
    let report = visit_compiled_scripts(bytes, &SCRIPT_LIMITS, |script| {
        count += 1;
        kept += script.len();
        let _ = command_calls(script);
    });
    assert_eq!(report.scripts, count);
    assert!(count <= SCRIPT_LIMITS.scripts && kept <= SCRIPT_LIMITS.script_bytes);
    assert_eq!(report.first_unread.is_some(), report.unread_records > 0);
    for fault in [report.first_unread, report.ended_early].into_iter().flatten() {
        assert!(fault.at < bytes.len());
        let _ = fault.to_string();
    }
}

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
    // The scan of the scripts takes any bytes, also those the container refuses.
    scripts(&bytes);
    let Ok(plugin) = Plugin::parse_with(&bytes, &LIMITS) else {
        return;
    };
    // What reads writes back to the same bytes.
    assert_eq!(plugin.to_bytes().as_deref(), Ok(&bytes[..]));
    let _ = plugin.header(nvdata_esm::Rules::TOLERANT);
    let _ = plugin.header_extras();
    let _ = plugin.counts();
    let (mut units, mut issues) = (0, ReadIssues::default());
    visit_units(plugin.nodes(), &SCRIPT_LIMITS, &mut issues, |unit| {
        units += 1;
        assert!(unit.bytes.len() <= SCRIPT_LIMITS.script_bytes);
    });
    assert!(units <= SCRIPT_LIMITS.scripts);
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
