// SPDX-License-Identifier: GPL-3.0-only

//! A text of a plugin for the player.

use nvdata_records::Value;
use nvsim_core::{FormError, FormRecord};

/// A text that a menu shows. It comes from the files of the player when the game starts and is never state: no event, no
/// row and no save has one, only whose text it is.
///
/// A mod can make a text as long as it likes, so what is longer than [`Text::LONGEST`] is cut.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Text {
    text: Box<str>,
    is_cut: bool,
}

impl Text {
    /// The most bytes that are kept. A choice of this engine: no page names a limit of the original.
    pub const LONGEST: usize = 4096;

    /// The text, cut when it is too long.
    #[must_use]
    pub fn new(text: &str) -> Self {
        let end = text.floor_char_boundary(Self::LONGEST);
        Self {
            text: text[..end].into(),
            is_cut: end < text.len(),
        }
    }

    /// The text that a subrecord holds.
    ///
    /// # Errors
    ///
    /// Returns [`FormError::Value`] when it is no text.
    pub fn read(name: [u8; 4], value: &Value) -> Result<Self, FormError> {
        let Value::Text(text) = value else {
            return Err(FormError::Value {
                subrecord: name,
                reason: "holds no text where the form reads one".to_owned(),
            });
        };
        Ok(Self::new(text))
    }

    /// The text of the first subrecord with this name. A record without one, or with an empty one, has none.
    ///
    /// # Errors
    ///
    /// As [`FormRecord::value`] and [`Text::read`].
    pub fn of(record: &FormRecord<'_>, name: [u8; 4]) -> Result<Option<Self>, FormError> {
        let value = record.value(name)?;
        let text = value.map(|value| Self::read(name, &value)).transpose()?;
        Ok(text.filter(|text| !text.text.is_empty()))
    }

    /// What it says.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// Whether the plugin has more of it.
    #[must_use]
    pub const fn is_cut(&self) -> bool {
        self.is_cut
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_that_is_too_long_is_cut_between_two_letters() {
        let fits = "a".repeat(Text::LONGEST);
        assert_eq!(Text::new(&fits).as_str(), fits);
        assert!(!Text::new(&fits).is_cut());
        // The last letter takes two bytes, and one of them would fit.
        let text = Text::new(&format!("{}é", &fits[1..]));
        assert_eq!(text.as_str(), &fits[1..]);
        assert!(text.is_cut());
    }
}
