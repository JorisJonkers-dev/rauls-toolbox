// SPDX-License-Identifier: GPL-3.0-only
#![no_main]
use libfuzzer_sys::fuzz_target;
fuzz_target!(|text: &str| {
    // A rule set the loader accepts must also classify without a panic.
    if let Ok(rules) = nvmod_assets::RuleSet::parse(text) {
        let _ = nvmod_assets::classify(
            ["textures/a/b.dds", "Meshes\\X.nif", "../bad", ""],
            &rules,
            &nvmod_assets::UseTable::new(),
        );
    }
});
