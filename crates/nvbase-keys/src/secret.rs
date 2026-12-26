// SPDX-License-Identifier: GPL-3.0-only

//! The key itself, and why a key could not be read or stored.

use std::fmt;

/// The most characters of a key. A session of a store has some hundred, and the Credential Manager of Windows takes 1280.
const MAX_LEN: usize = 1280;

/// A key. It has no `Display`, its `Debug` hides it, and it is compared and stored only through
/// [`Secret::expose`], so a stray `{:?}` or `{}` cannot leak it.
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(String);

impl Secret {
    /// A key from `text` (surrounding white space is trimmed).
    ///
    /// # Errors
    /// [`KeyError::Invalid`] when it is empty, too long, or holds a character that is not printable ASCII, or a
    /// quote or backslash: such a character cannot be part of a key and could break the header it is sent in.
    pub fn new(text: &str) -> Result<Secret, KeyError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(KeyError::Invalid("the key is empty".into()));
        }
        if text.len() > MAX_LEN {
            return Err(KeyError::Invalid("the key is too long".into()));
        }
        if !text
            .bytes()
            .all(|b| b.is_ascii_graphic() && !matches!(b, b'"' | b'\'' | b'\\'))
        {
            return Err(KeyError::Invalid(
                "the key holds a character a Nexus key does not (a space, quote, backslash or non-ASCII character)"
                    .into(),
            ));
        }
        Ok(Secret(text.to_owned()))
    }

    /// The key itself. Use it only to hand it to the transport or a store.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret([redacted])")
    }
}

/// Why the key could not be read or stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyError {
    /// The store cannot be used here (no Secret Service running, a locked keychain, a file that cannot be written).
    Unavailable(String),
    /// The key text is not a usable key.
    Invalid(String),
}

impl fmt::Display for KeyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            KeyError::Unavailable(why) | KeyError::Invalid(why) => f.write_str(why),
        }
    }
}

impl std::error::Error for KeyError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_secret_never_prints_itself() {
        let s = Secret::new("abc123==").unwrap();
        assert_eq!(format!("{s:?}"), "Secret([redacted])");
    }

    #[test]
    fn text_that_cannot_be_a_key_is_refused_with_a_reason() {
        for bad in ["", "  ", "a b", "a\"b", "a'b", "a\\b", "a\nb", "k\u{e9}y"] {
            assert!(
                matches!(Secret::new(bad), Err(KeyError::Invalid(_))),
                "{bad:?}"
            );
        }
        assert_eq!(Secret::new("").unwrap_err().to_string(), "the key is empty");
        assert_eq!(
            Secret::new(&"x".repeat(1281)).unwrap_err().to_string(),
            "the key is too long"
        );
        assert!(
            Secret::new("a b")
                .unwrap_err()
                .to_string()
                .contains("a character")
        );
    }

    #[test]
    fn a_key_at_the_length_limit_is_taken_and_surrounding_space_is_trimmed() {
        assert!(Secret::new(&"x".repeat(1280)).is_ok());
        assert_eq!(
            Secret::new("  key-1_2+3/4=\n").unwrap().expose(),
            "key-1_2+3/4="
        );
    }

    #[test]
    fn both_error_kinds_display_their_reason() {
        assert_eq!(KeyError::Unavailable("locked".into()).to_string(), "locked");
        assert_eq!(KeyError::Invalid("bad".into()).to_string(), "bad");
        let boxed: Box<dyn std::error::Error> = Box::new(KeyError::Invalid("x".into()));
        assert_eq!(boxed.to_string(), "x");
    }

    mod properties {
        use super::*;
        use proptest::prelude::*;

        proptest! {
            #[test]
            fn an_accepted_key_is_safe_in_a_header(text in "\\PC{0,40}") {
                if let Ok(secret) = Secret::new(&text) {
                    let key = secret.expose();
                    prop_assert!(!key.is_empty() && key.len() <= MAX_LEN);
                    prop_assert!(key.bytes().all(|b| b.is_ascii_graphic() && !matches!(b, b'"' | b'\'' | b'\\')));
                    prop_assert_eq!(Secret::new(key).unwrap(), secret);
                }
            }
        }
    }
}
