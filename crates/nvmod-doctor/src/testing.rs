// SPDX-License-Identifier: GPL-3.0-only
//! Values for the unit tests: small catalogues, PE reports and capability files, made in memory.

use nvdata_pe::{NvseInfo, PeFormat, PeReport, Version4};
use nvmod_catalog::Catalog;
use nvmod_core::Finding;
use nvmod_tools::{Capabilities, Coverage};

/// A 32-bit x86 DLL that exports an NVSE entry point, with no version and no imports.
pub fn pe() -> PeReport {
    PeReport {
        machine: 0x014c,
        machine_name: "x86".to_owned(),
        format: PeFormat::Pe32,
        is_dll: true,
        large_address_aware: false,
        subsystem: 2,
        timestamp: 0,
        sections: 1,
        file_version: None,
        product_version: None,
        product_version_string: None,
        exports: Vec::new(),
        imports: Vec::new(),
        nvse: NvseInfo {
            is_plugin: true,
            ..NvseInfo::default()
        },
        issues: Vec::new(),
    }
}

/// The version of the program of New Vegas that xNVSE is made for.
pub const SUPPORTED_GAME_VERSION: Version4 = Version4([1, 4, 0, 525]);

pub fn v(a: u16, b: u16, c: u16, d: u16) -> Version4 {
    Version4([a, b, c, d])
}

/// One `[[plugin]]` table of a catalogue file. `extra` is more lines of the table.
pub fn entry(id: &str, dll: &str, extra: &str) -> String {
    format!(
        "[[plugin]]\nid = \"{id}\"\nname = \"{id} mod\"\ndll = \"{dll}\"\nprovenance = {{ source = \"s\", verified_on = \"2026-01-01\", verified = true }}\n{extra}\n"
    )
}

pub fn catalog(entries: &[String]) -> Catalog {
    let text = format!("schema = 1\n{}", entries.concat());
    Catalog::parse(&text).unwrap_or_else(|e| panic!("{e}: {text}"))
}

pub fn caps(extenders: &[(&str, u64, u64)]) -> Capabilities {
    Capabilities {
        schema_version: 1,
        extenders: extenders
            .iter()
            .map(|(id, implemented, total)| Coverage {
                id: (*id).to_owned(),
                name: (*id).to_owned(),
                implemented: *implemented,
                total: *total,
            })
            .collect(),
    }
}

pub fn codes(findings: &[Finding]) -> Vec<&'static str> {
    findings.iter().map(|f| f.code).collect()
}
