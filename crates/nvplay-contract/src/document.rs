// SPDX-License-Identifier: GPL-3.0-only

//! Reading a versioned JSON document.
//!
//! The schema version is read first, on its own. Only a document of an accepted version is
//! parsed in full, so a newer document is refused with a clear reason instead of a confusing
//! parse error.

use std::fmt;

use nvbase_schema::Unsupported;
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::protocol::check_schema_version;

/// Why a document was not read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadError {
    /// The text is not JSON, or has no integer `schema_version`.
    NoVersion(String),
    /// The document has a schema version this crate does not read.
    Version(Unsupported),
    /// The version is accepted, but the document does not have the shape of that version.
    Shape(String),
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoVersion(detail) => {
                write!(f, "the document has no readable `schema_version`: {detail}")
            }
            Self::Version(unsupported) => unsupported.fmt(f),
            Self::Shape(detail) => write!(f, "the document is malformed: {detail}"),
        }
    }
}

impl std::error::Error for ReadError {}

#[derive(Deserialize)]
struct VersionOnly {
    schema_version: u32,
}

/// Reads a document from JSON text.
///
/// # Errors
///
/// Returns [`ReadError`] when the text has no schema version, when the version is not
/// accepted, or when the rest of the document does not parse.
pub fn read<T: DeserializeOwned>(json: &str) -> Result<T, ReadError> {
    let version: VersionOnly =
        serde_json::from_str(json).map_err(|error| ReadError::NoVersion(error.to_string()))?;
    check_schema_version(version.schema_version).map_err(ReadError::Version)?;
    serde_json::from_str(json).map_err(|error| ReadError::Shape(error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::SCHEMA_VERSION;

    #[derive(Debug, Deserialize, PartialEq)]
    struct Sample {
        schema_version: u32,
        word: String,
    }

    #[test]
    fn the_current_and_the_previous_version_are_read() {
        for version in [SCHEMA_VERSION, SCHEMA_VERSION - 1] {
            let json = format!(r#"{{"schema_version": {version}, "word": "made up"}}"#);
            let sample: Sample = read(&json).unwrap();
            assert_eq!(sample.schema_version, version);
            assert_eq!(sample.word, "made up");
        }
    }

    #[test]
    fn a_newer_version_is_refused_before_its_shape_is_looked_at() {
        let version = SCHEMA_VERSION + 1;
        let json = format!(r#"{{"schema_version": {version}, "shape": "unknown to this reader"}}"#);
        assert_eq!(
            read::<Sample>(&json),
            Err(ReadError::Version(Unsupported {
                found: version,
                supported: SCHEMA_VERSION
            }))
        );
    }

    #[test]
    fn a_missing_version_and_a_wrong_shape_are_told_apart() {
        assert!(matches!(
            read::<Sample>(r#"{"word": "x"}"#),
            Err(ReadError::NoVersion(_))
        ));
        assert!(matches!(
            read::<Sample>("not json"),
            Err(ReadError::NoVersion(_))
        ));
        let json = format!(r#"{{"schema_version": {SCHEMA_VERSION}}}"#);
        assert!(matches!(read::<Sample>(&json), Err(ReadError::Shape(_))));
    }
}
