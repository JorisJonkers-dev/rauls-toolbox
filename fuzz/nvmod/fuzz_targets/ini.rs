// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-fuzz
#![no_main]
use libfuzzer_sys::fuzz_target;
use nvdata_ini::{Ini, qt_string};
use nvmod_mo2::ModMeta;
fuzz_target!(|text: &str| {
    let ini = Ini::parse(text);
    let _ = ini.get_string("General", "gamePath");
    let _ = qt_string(text);
    let _ = ModMeta::parse(text);
});
