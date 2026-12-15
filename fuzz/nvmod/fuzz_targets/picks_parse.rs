// SPDX-License-Identifier: GPL-3.0-only
#![no_main]
use libfuzzer_sys::fuzz_target;
fuzz_target!(|text: &str| {
    let _ = serde_json::from_str::<nvmod_assets::Picks>(text);
    let _ = serde_json::from_str::<Vec<nvmod_assets::PickRule>>(text);
});
