// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: loot-rs/loot-rs
//! The names and versions of the JSON documents this build writes (`check --json`, `sort --json`), and the one
//! function that writes a string into them.

use std::fmt::Write;

/// The version of the JSON that [`render_json`] and [`render_sort_json`] write, as the integer `schema_version` at
/// the start of each document. It rises when a key is removed, renamed or changes meaning; adding a key does not
/// raise it.
pub const SCHEMA_VERSION: u32 = 1;

/// The `contract` name of the JSON of `check --json` ([`render_json`]).
pub const CHECK_CONTRACT: &str = "loot-check";

/// The `contract` name of the JSON of `sort --json` ([`render_sort_json`]).
pub const SORT_CONTRACT: &str = "loot-sort";

/// Every contract this build emits, with the schema versions it can emit. `loot-rs contracts --json` prints it.
pub const CONTRACTS: &[(&str, &[u32])] = &[
    (CHECK_CONTRACT, &[SCHEMA_VERSION]),
    (SORT_CONTRACT, &[SCHEMA_VERSION]),
];

/// The answer to `loot-rs contracts --json`: `{"contracts":[{"name":..,"versions":[..]}]}`, one line.
#[must_use]
pub fn contracts_json() -> String {
    let mut out = String::from("{\"contracts\":[");
    for (index, (name, versions)) in CONTRACTS.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        out.push_str("{\"name\":");
        json_string(&mut out, name);
        out.push_str(",\"versions\":[");
        let versions: Vec<String> = versions.iter().map(u32::to_string).collect();
        out.push_str(&versions.join(","));
        out.push_str("]}");
    }
    out.push_str("]}\n");
    out
}

/// Write `text` into `out` as a JSON string, quoted and escaped.
pub fn json_string(out: &mut String, text: &str) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if u32::from(c) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
}
