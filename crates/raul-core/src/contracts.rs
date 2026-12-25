// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-core
//! The Toolbox's own Contracts (ADR-0009) that no command prints: the documents it keeps on disk. Each one has a schema
//! in `crates/raul-drivers/contracts/<name>.v<N>.json`, generated from its Rust type; a test keeps the two equal and
//! checks the fixtures in `contracts/fixtures/` against the schema.

/// One Contract the Toolbox produces.
#[derive(Debug, Clone, Copy)]
pub struct Own {
    /// Its name, for example `raul-journal`.
    pub name: &'static str,
    /// The version this build writes.
    pub version: u32,
    /// Its JSON Schema, as the file in `contracts/` holds it.
    pub schema: fn() -> String,
}

impl Own {
    /// The schema's file name, for example `raul-journal.v1.json`.
    #[must_use]
    pub fn file_name(&self) -> String {
        format!("{}.v{}.json", self.name, self.version)
    }
}

/// Every Contract the Toolbox produces.
pub const OWN: &[Own] = &[Own {
    name: crate::journal::CONTRACT,
    version: crate::journal::SCHEMA_VERSION,
    schema: crate::journal::schema,
}];

/// A schema as pretty JSON with a final newline, the form the files in `contracts/` have (see
/// [`raul_drivers::schema_text`]).
pub(crate) fn schema_text(schema: &schemars::Schema) -> String {
    raul_drivers::schema_text(schema)
}
