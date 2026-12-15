// SPDX-License-Identifier: GPL-3.0-only

//! The digest used by the contract: SHA-256 (docs/adr/0030).
//!
//! A written digest names its algorithm: `sha256:<64 lowercase hex digits>`. A reader refuses a
//! digest whose algorithm it does not know; it never treats it as a match.

use nvbase_digest::Sha256Hasher;

/// The name of the algorithm, as it appears before the colon in a written digest.
pub const ALGORITHM: &str = "sha256";

/// A running SHA-256 digest.
#[derive(Debug, Clone, Default)]
pub struct Digest(Sha256Hasher);

impl Digest {
    /// A digest of no bytes.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds bytes.
    pub fn write(&mut self, bytes: &[u8]) {
        self.0.update(bytes);
    }

    /// Adds one field: its length first, then its bytes.
    ///
    /// The length keeps `("ab", "c")` and `("a", "bc")` apart.
    pub fn write_field(&mut self, field: &str) {
        self.write(&(field.len() as u64).to_le_bytes());
        self.write(field.as_bytes());
    }

    /// Adds a list of fields: its length first, then each field.
    pub fn write_list<'a>(&mut self, fields: impl ExactSizeIterator<Item = &'a str>) {
        self.write(&(fields.len() as u64).to_le_bytes());
        for field in fields {
            self.write_field(field);
        }
    }

    /// The digest as text: the algorithm name, a colon, and 64 lowercase hex digits.
    #[must_use]
    pub fn text(self) -> String {
        format!("{ALGORITHM}:{}", self.0.finish())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_the_published_test_values() {
        // Values from the SHA-256 standard (FIPS 180-4 examples).
        assert_eq!(
            Digest::new().text(),
            "sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        let mut digest = Digest::new();
        digest.write(b"abc");
        assert_eq!(
            digest.text(),
            "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn fields_are_kept_apart_by_their_length() {
        let mut left = Digest::new();
        left.write_field("ab");
        left.write_field("c");
        let mut right = Digest::new();
        right.write_field("a");
        right.write_field("bc");
        assert_ne!(left.text(), right.text());
    }
}
