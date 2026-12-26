// SPDX-License-Identifier: GPL-3.0-only

//! Text that nobody else may read.

use std::fmt;

/// Something that a player typed, or that belongs to the account: a name, a password, a code, an account number. It can
/// hold any character, and it never shows itself.
#[derive(Clone, PartialEq, Eq)]
pub struct Private(String);

impl Private {
    /// `text` without the end of its line.
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        let mut text = text.into();
        text.truncate(text.trim_end_matches(['\r', '\n']).len());
        Self(text)
    }

    /// The text itself, for the store it is meant for.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }

    /// The text without the spaces around it. A password may start or end with one, so this is not for a password.
    #[must_use]
    pub fn trimmed(&self) -> &str {
        self.0.trim()
    }
}

impl fmt::Debug for Private {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Private([redacted])")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_keeps_every_character_but_the_end_of_the_line_and_shows_none() {
        let typed = Private::new(" p\u{e4}ss word \r\n");
        assert_eq!(typed.expose(), " p\u{e4}ss word ");
        assert_eq!(typed.trimmed(), "p\u{e4}ss word");
        assert_eq!(format!("{typed:?}"), "Private([redacted])");
    }
}
