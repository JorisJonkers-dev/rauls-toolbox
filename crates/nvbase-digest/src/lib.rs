// SPDX-License-Identifier: GPL-3.0-only

//! SHA-256 for the whole repository: one digest type, one hex form.
//!
//! A thin layer over the audited `sha2` crate: the checksum that decides whether a downloaded
//! binary is installed is not something to implement by hand. The crate takes bytes and
//! readers; it opens no files.

#![forbid(unsafe_code)]

use std::fmt;
use std::io::{self, Read};
use std::str::FromStr;

use serde::de::{self, Deserialize, Deserializer};
use serde::{Serialize, Serializer};
use sha2::Digest as _;

/// The size of a digest in bytes.
pub const LEN: usize = 32;

/// How many bytes [`Sha256::of_reader`] reads at a time.
const BLOCK: usize = 64 * 1024;

/// A SHA-256 digest.
///
/// Written ([`fmt::Display`], serde) as 64 lower-case hex digits; read ([`FromStr`], serde)
/// from 64 hex digits of either case.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Sha256([u8; LEN]);

impl Sha256 {
    /// The digest of `bytes`.
    #[must_use]
    pub fn of(bytes: &[u8]) -> Self {
        Self(sha2::Sha256::digest(bytes).into())
    }

    /// The length and the digest of everything `reader` gives, read a block at a time.
    ///
    /// # Errors
    ///
    /// Returns the first error the reader gives.
    pub fn of_reader(mut reader: impl Read) -> io::Result<(u64, Self)> {
        let mut hasher = Sha256Hasher::new();
        let mut buffer = vec![0_u8; BLOCK];
        let mut length = 0_u64;
        loop {
            let read = match reader.read(&mut buffer) {
                Ok(0) => break,
                Ok(read) => read,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(error),
            };
            hasher.update(&buffer[..read]);
            length += read as u64;
        }
        Ok((length, hasher.finish()))
    }

    /// The digest as 64 lower-case hex digits.
    #[must_use]
    pub fn to_hex(&self) -> String {
        self.to_string()
    }

    /// The 32 bytes of the digest.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8; LEN] {
        &self.0
    }
}

/// The digest whose bytes [`Sha256::as_bytes`] gave, for a file that stores the bytes and not the text.
impl From<[u8; LEN]> for Sha256 {
    fn from(bytes: [u8; LEN]) -> Self {
        Self(bytes)
    }
}

impl fmt::Display for Sha256 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for byte in self.0 {
            write!(f, "{byte:02x}")?;
        }
        Ok(())
    }
}

impl fmt::Debug for Sha256 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Sha256({self})")
    }
}

/// Why a text is not a SHA-256 digest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    /// The text is not 64 characters long.
    Length(usize),
    /// The text has a character that is not a hex digit.
    NotHex,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Length(length) => {
                write!(f, "a SHA-256 is 64 hex digits, not {length} characters")
            }
            Self::NotHex => f.write_str("a SHA-256 has only hex digits"),
        }
    }
}

impl std::error::Error for ParseError {}

impl FromStr for Sha256 {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Self, ParseError> {
        let bytes = text.as_bytes();
        if bytes.len() != LEN * 2 {
            return Err(ParseError::Length(text.chars().count()));
        }
        let mut digest = [0_u8; LEN];
        let (pairs, _) = bytes.as_chunks::<2>();
        for (byte, [high, low]) in digest.iter_mut().zip(pairs) {
            *byte = (nibble(*high)? << 4) | nibble(*low)?;
        }
        Ok(Self(digest))
    }
}

fn nibble(digit: u8) -> Result<u8, ParseError> {
    match digit {
        b'0'..=b'9' => Ok(digit - b'0'),
        b'a'..=b'f' => Ok(digit - b'a' + 10),
        b'A'..=b'F' => Ok(digit - b'A' + 10),
        _ => Err(ParseError::NotHex),
    }
}

impl Serialize for Sha256 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Sha256 {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        text.parse().map_err(de::Error::custom)
    }
}

/// A SHA-256 that takes its bytes a piece at a time.
#[derive(Debug, Clone, Default)]
pub struct Sha256Hasher(sha2::Sha256);

impl Sha256Hasher {
    /// A hasher that has seen no bytes.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds bytes.
    pub fn update(&mut self, bytes: &[u8]) {
        self.0.update(bytes);
    }

    /// The digest of everything added.
    #[must_use]
    pub fn finish(self) -> Sha256 {
        Sha256(self.0.finalize().into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    const EMPTY: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
    const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

    #[test]
    fn matches_the_published_test_values() {
        // Values from the SHA-256 standard (FIPS 180-4 examples).
        assert_eq!(Sha256::of(b"").to_hex(), EMPTY);
        assert_eq!(Sha256::of(b"abc").to_hex(), ABC);
    }

    #[test]
    fn a_reader_gives_its_length_and_the_digest_of_its_bytes() {
        let bytes = vec![7_u8; 3 * BLOCK + 5];
        let (length, digest) = Sha256::of_reader(bytes.as_slice()).unwrap();
        assert_eq!(length, bytes.len() as u64);
        assert_eq!(digest, Sha256::of(&bytes));
        assert_eq!(
            Sha256::of_reader(io::empty()).unwrap(),
            (0, Sha256::of(b""))
        );
    }

    #[test]
    fn a_reader_error_is_returned() {
        struct Broken;
        impl Read for Broken {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(io::Error::other("broken"))
            }
        }
        assert!(Sha256::of_reader(Broken).is_err());
    }

    #[test]
    fn the_hasher_agrees_with_one_call_whatever_the_pieces() {
        let mut hasher = Sha256Hasher::new();
        hasher.update(b"a");
        hasher.update(b"");
        hasher.update(b"bc");
        assert_eq!(hasher.finish().to_hex(), ABC);
    }

    #[test]
    fn text_is_64_hex_digits_of_either_case() {
        let digest: Sha256 = ABC.parse().unwrap();
        assert_eq!(digest, Sha256::of(b"abc"));
        assert_eq!(ABC.to_ascii_uppercase().parse::<Sha256>().unwrap(), digest);
        assert_eq!(digest.to_string(), ABC);
        assert_eq!("abc".parse::<Sha256>(), Err(ParseError::Length(3)));
        assert_eq!("g".repeat(64).parse::<Sha256>(), Err(ParseError::NotHex));
        assert_eq!(
            "\u{e9}".repeat(32).parse::<Sha256>(),
            Err(ParseError::NotHex)
        );
    }

    #[test]
    fn serde_writes_a_hex_string_and_reads_it_back() {
        let digest = Sha256::of(b"abc");
        let json = serde_json::to_string(&digest).unwrap();
        assert_eq!(json, format!("\"{ABC}\""));
        assert_eq!(serde_json::from_str::<Sha256>(&json).unwrap(), digest);
        assert!(serde_json::from_str::<Sha256>("\"abc\"").is_err());
        assert!(serde_json::from_str::<Sha256>("5").is_err());
    }

    proptest! {
        #[test]
        fn hex_round_trips(bytes in proptest::collection::vec(any::<u8>(), 0..300)) {
            let digest = Sha256::of(&bytes);
            let text = digest.to_hex();
            prop_assert_eq!(text.len(), 64);
            prop_assert!(text.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
            prop_assert_eq!(text.parse::<Sha256>().unwrap(), digest);
            prop_assert_eq!(Sha256::from(*digest.as_bytes()), digest);
        }

        // The helper every nvmod crate kept for itself: `sha2` and a `{:02x}` fold. The one
        // implementation must give exactly what they gave, for files and bytes alike.
        #[test]
        fn agrees_with_the_hex_the_nvmod_helpers_wrote(
            bytes in proptest::collection::vec(any::<u8>(), 0..300),
        ) {
            use sha2::Digest as _;
            use std::fmt::Write as _;
            let old = sha2::Sha256::digest(&bytes)
                .iter()
                .fold(String::new(), |mut hex, byte| {
                    let _ = write!(hex, "{byte:02x}");
                    hex
                });
            prop_assert_eq!(Sha256::of(&bytes).to_hex(), old.clone());
            prop_assert_eq!(Sha256::of_reader(bytes.as_slice()).unwrap().1.to_hex(), old);
        }

        #[test]
        fn pieces_do_not_change_the_digest(
            bytes in proptest::collection::vec(any::<u8>(), 0..300),
            cut in 0_usize..300,
        ) {
            let cut = cut.min(bytes.len());
            let mut hasher = Sha256Hasher::new();
            hasher.update(&bytes[..cut]);
            hasher.update(&bytes[cut..]);
            prop_assert_eq!(hasher.finish(), Sha256::of(&bytes));
        }
    }
}
