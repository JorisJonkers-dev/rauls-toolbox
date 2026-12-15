// SPDX-License-Identifier: GPL-3.0-only

//! Schema version checks for contracts.
//!
//! A contract carries an integer `schema_version`. A reader built for version `N` accepts `N`
//! and `N - 1` and refuses anything else, so a producer can move one step ahead of its readers
//! and no further.

#![forbid(unsafe_code)]

use std::fmt;

/// What a reader does with a document of a given schema version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compatibility {
    /// The document has the version the reader was built for.
    Current,
    /// The document is one version older; the reader still accepts it.
    Previous,
}

/// A document's schema version is one the reader does not accept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unsupported {
    /// The version the document carries.
    pub found: u32,
    /// The version the reader was built for.
    pub supported: u32,
}

impl fmt::Display for Unsupported {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "schema version {} is not supported; this reader accepts {} and the version before it",
            self.found, self.supported
        )
    }
}

impl std::error::Error for Unsupported {}

/// Decides whether a reader built for `supported` accepts a document of version `found`.
///
/// # Errors
///
/// Returns [`Unsupported`] when `found` is newer than `supported` or more than one version
/// older.
pub fn check(found: u32, supported: u32) -> Result<Compatibility, Unsupported> {
    if found == supported {
        Ok(Compatibility::Current)
    } else if found.checked_add(1) == Some(supported) {
        Ok(Compatibility::Previous)
    } else {
        Err(Unsupported { found, supported })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_current_and_previous_and_refuses_the_rest() {
        assert_eq!(check(3, 3), Ok(Compatibility::Current));
        assert_eq!(check(2, 3), Ok(Compatibility::Previous));
        assert_eq!(
            check(4, 3),
            Err(Unsupported {
                found: 4,
                supported: 3
            })
        );
        assert_eq!(
            check(1, 3),
            Err(Unsupported {
                found: 1,
                supported: 3
            })
        );
        assert_eq!(
            check(u32::MAX, 0),
            Err(Unsupported {
                found: u32::MAX,
                supported: 0
            })
        );
    }
}
