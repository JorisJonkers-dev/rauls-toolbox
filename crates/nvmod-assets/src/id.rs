// SPDX-License-Identifier: GPL-3.0-only

//! The names the crate passes around: groups, mods and kinds of file and of use.

use std::fmt;

use serde::{Deserialize, Serialize};

/// The longest group id or use kind, in characters.
pub const MAX_NAME: usize = 64;

/// Why a text is not a group id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NameRefused {
    /// The text is empty.
    Empty,
    /// The text is longer than [`MAX_NAME`].
    TooLong,
    /// The text has a character outside `a-z`, `0-9`, `-` and `_`.
    BadCharacter(char),
}

impl fmt::Display for NameRefused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("the name is empty"),
            Self::TooLong => write!(f, "the name is longer than {MAX_NAME} characters"),
            Self::BadCharacter(c) => write!(
                f,
                "the name has `{c}`; only a-z, 0-9, `-` and `_` are allowed"
            ),
        }
    }
}

impl std::error::Error for NameRefused {}

/// The identifier of an asset group: a short slug such as `roads`. It never changes when the
/// group's title does, so picks and mod lists name groups by it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct GroupId(String);

/// The group every file belongs to when no rule places it.
pub const OTHER: &str = "other";

impl GroupId {
    /// Checks and wraps a slug.
    ///
    /// # Errors
    ///
    /// [`NameRefused`] when it is empty, too long or has a character outside `a-z0-9-_`.
    pub fn new(text: &str) -> Result<Self, NameRefused> {
        check_slug(text)?;
        Ok(Self(text.to_owned()))
    }

    /// The group `other`.
    #[must_use]
    pub fn other() -> Self {
        Self(OTHER.to_owned())
    }

    /// Whether this is the group `other`.
    #[must_use]
    pub fn is_other(&self) -> bool {
        self.0 == OTHER
    }

    /// The slug.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

pub(crate) fn check_slug(text: &str) -> Result<(), NameRefused> {
    if text.is_empty() {
        return Err(NameRefused::Empty);
    }
    if text.chars().count() > MAX_NAME {
        return Err(NameRefused::TooLong);
    }
    match text
        .chars()
        .find(|c| !(c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '-' || *c == '_'))
    {
        Some(c) => Err(NameRefused::BadCharacter(c)),
        None => Ok(()),
    }
}

impl TryFrom<String> for GroupId {
    type Error = NameRefused;
    fn try_from(text: String) -> Result<Self, Self::Error> {
        check_slug(&text)?;
        Ok(Self(text))
    }
}

impl From<GroupId> for String {
    fn from(id: GroupId) -> Self {
        id.0
    }
}

impl fmt::Display for GroupId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The identity of a mod inside one Profile: the id the mod list gives it. Never empty.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct ModId(String);

/// A mod id is empty.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EmptyModId;

impl fmt::Display for EmptyModId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a mod id is empty")
    }
}

impl std::error::Error for EmptyModId {}

impl ModId {
    /// Wraps a mod id.
    ///
    /// # Errors
    ///
    /// [`EmptyModId`] when the text is empty.
    pub fn new(text: &str) -> Result<Self, EmptyModId> {
        if text.is_empty() {
            Err(EmptyModId)
        } else {
            Ok(Self(text.to_owned()))
        }
    }

    /// The id as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for ModId {
    type Error = EmptyModId;
    fn try_from(text: String) -> Result<Self, Self::Error> {
        if text.is_empty() {
            Err(EmptyModId)
        } else {
            Ok(Self(text))
        }
    }
}

impl From<ModId> for String {
    fn from(id: ModId) -> Self {
        id.0
    }
}

impl fmt::Display for ModId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A mod as a mod list names it: its id and, when the list records one, its version. A rule of a
/// mod list names a group and this, never a file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModIdentity {
    /// The mod's id in the list.
    pub id: ModId,
    /// The version the list records.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

/// What kind of file a path is, by its extension, as far as the first version goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FileKind {
    /// A texture.
    Texture,
    /// A mesh.
    Mesh,
    /// Anything else: not in the first version, never picked.
    Other,
}

/// The kind of record or mesh that refers to a file, as the rule set names it (`weapon`, `tree`).
/// The names are data in the rule set; this crate gives them no meaning.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct UseKind(String);

impl UseKind {
    /// Checks and wraps a kind name (the same alphabet as a group id).
    ///
    /// # Errors
    ///
    /// [`NameRefused`] as for [`GroupId::new`].
    pub fn new(text: &str) -> Result<Self, NameRefused> {
        check_slug(text)?;
        Ok(Self(text.to_owned()))
    }

    /// The name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for UseKind {
    type Error = NameRefused;
    fn try_from(text: String) -> Result<Self, Self::Error> {
        check_slug(&text)?;
        Ok(Self(text))
    }
}

impl From<UseKind> for String {
    fn from(kind: UseKind) -> Self {
        kind.0
    }
}

impl fmt::Display for UseKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slug_is_lower_case_digits_dash_and_underscore() {
        assert!(GroupId::new("roads").is_ok());
        assert!(GroupId::new("a-b_c9").is_ok());
        assert_eq!(GroupId::new(""), Err(NameRefused::Empty));
        assert_eq!(GroupId::new("Roads"), Err(NameRefused::BadCharacter('R')));
        assert_eq!(GroupId::new("a b"), Err(NameRefused::BadCharacter(' ')));
        assert_eq!(GroupId::new(&"a".repeat(65)), Err(NameRefused::TooLong));
        assert!(GroupId::new(&"a".repeat(64)).is_ok());
    }

    #[test]
    fn other_is_the_group_other_and_nothing_else_is() {
        assert!(GroupId::other().is_other());
        assert!(!GroupId::new("roads").unwrap().is_other());
        assert_eq!(GroupId::other().to_string(), "other");
    }

    #[test]
    fn ids_round_trip_through_text_and_refuse_bad_text() {
        let json = serde_json::to_string(&GroupId::new("rocks").unwrap()).unwrap();
        assert_eq!(json, "\"rocks\"");
        assert!(serde_json::from_str::<GroupId>("\"Bad Name\"").is_err());
        assert!(serde_json::from_str::<ModId>("\"\"").is_err());
        assert_eq!(
            serde_json::from_str::<ModId>("\"some-mod\"")
                .unwrap()
                .as_str(),
            "some-mod"
        );
        assert!(serde_json::from_str::<UseKind>("\"A\"").is_err());
        assert_eq!(UseKind::new("tree").unwrap().to_string(), "tree");
    }

    #[test]
    fn a_mod_id_is_never_empty() {
        assert_eq!(ModId::new(""), Err(EmptyModId));
        assert_eq!(ModId::new("m").unwrap().to_string(), "m");
        assert_eq!(EmptyModId.to_string(), "a mod id is empty");
    }

    #[test]
    fn a_mod_identity_refuses_unknown_keys() {
        let ok: ModIdentity = serde_json::from_str(r#"{"id":"m","version":"1.2"}"#).unwrap();
        assert_eq!(ok.version.as_deref(), Some("1.2"));
        assert!(serde_json::from_str::<ModIdentity>(r#"{"id":"m","file":"x"}"#).is_err());
    }

    #[test]
    fn refusals_read_as_sentences() {
        assert!(NameRefused::BadCharacter('X').to_string().contains('X'));
        assert!(NameRefused::TooLong.to_string().contains("64"));
        assert!(NameRefused::Empty.to_string().contains("empty"));
    }
}
