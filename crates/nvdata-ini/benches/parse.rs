// SPDX-License-Identifier: GPL-3.0-only
//! Hand-run benchmark of the INI reader: `cargo bench -p nvdata-ini --bench parse`.
//!
//! Generated files of growing length, once with every line in its own section and once with all keys in one. The
//! time for a line stays about the same when the file grows. Not run in CI (docs/testing.md).

use nvdata_ini::Ini;
use std::fmt::Write as _;
use std::time::Instant;

fn main() {
    for count in [10_000_u32, 40_000, 160_000] {
        let mut sections = String::new();
        let mut keys = String::from("[Section]\n");
        for n in 0..count {
            let _ = writeln!(sections, "[S{n}]");
            let _ = writeln!(keys, "key{n}=value");
        }
        for (kind, text) in [("sections", sections), ("keys", keys)] {
            let start = Instant::now();
            let ini = Ini::parse(&text);
            let ms = start.elapsed().as_secs_f64() * 1e3;
            assert!(ini.has_section("S0") || ini.has_section("Section"));
            println!("{count:7} {kind:8}: {ms:9.1} ms ({} bytes)", text.len());
        }
    }
}
