// SPDX-License-Identifier: GPL-3.0-only

//! The list of what a support bundle holds.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::SCHEMA_VERSION;
use crate::document::{ReadError, read};

/// What kind of file a bundle entry is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum EntryKind {
    /// A log file.
    Log,
    /// A report document of this contract.
    Report,
    /// A settings or configuration file.
    Settings,
    /// Anything else.
    Other,
}

/// One file in a bundle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct BundleEntry {
    /// The path of the file inside the bundle, relative to its root.
    pub path: String,
    /// What kind of file it is.
    pub kind: EntryKind,
    /// The SHA-256 digest of the file's bytes, as 64 lower-case hex digits.
    #[schemars(regex(pattern = r"^[0-9a-f]{64}$"))]
    pub sha256: String,
}

/// The manifest of a support bundle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct BundleManifest {
    /// The schema version of this document.
    pub schema_version: u32,
    /// The identifier of the bundle.
    pub bundle_id: String,
    /// When the bundle was made, as text written by the producer (RFC 3339 is advised).
    pub created: String,
    /// The files in the bundle.
    pub entries: Vec<BundleEntry>,
}

impl BundleManifest {
    /// A manifest with this crate's schema version and no entries.
    #[must_use]
    pub fn new(bundle_id: &str, created: &str) -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            bundle_id: bundle_id.to_owned(),
            created: created.to_owned(),
            entries: Vec::new(),
        }
    }

    /// Reads a manifest from JSON text.
    ///
    /// # Errors
    ///
    /// Returns [`ReadError`] when the version is not accepted or the document is malformed.
    pub fn from_json(json: &str) -> Result<Self, ReadError> {
        read(json)
    }

    /// The manifest as JSON text.
    ///
    /// # Panics
    ///
    /// Never: the document is made of strings and integers.
    #[must_use]
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("a manifest always serialises")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_manifest_reads_back_from_its_text() {
        let mut manifest = BundleManifest::new("b1", "2026-01-01T00:00:00Z");
        manifest.entries.push(BundleEntry {
            path: "logs/run.log".to_owned(),
            kind: EntryKind::Log,
            sha256: "0".repeat(64),
        });
        assert_eq!(BundleManifest::from_json(&manifest.to_json()), Ok(manifest));
    }
}
