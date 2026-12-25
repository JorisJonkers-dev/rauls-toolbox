// SPDX-License-Identifier: GPL-3.0-only

//! What two versions of a contract file can differ in, and whether the version rule (D42,
//! `docs/design/contracts.md`) allows it within one version.

/// One rule of the version rule, as a difference breaks or keeps it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rule {
    NewOptionalField,
    /// Allowed by the rule, but the schema says that a reader refuses a field it does not know.
    NewFieldInClosedObject,
    NewInOpenList,
    NewItem,
    FieldGone,
    NewRequiredField,
    /// Something that the other side of the mod interface has to have now.
    NewDemand,
    NowRequired,
    NowOptional,
    AnotherType,
    AnotherUnit,
    AnotherDefault,
    ValueAdded,
    ValueGone,
    Gone,
    Reordered,
    /// What the reason says cannot be compared, so it counts as a change that needs a version.
    CannotCompare(String),
}

impl Rule {
    /// Whether the change needs a new version.
    pub fn breaks(&self) -> bool {
        !matches!(
            self,
            Self::NewOptionalField
                | Self::NewFieldInClosedObject
                | Self::NewInOpenList
                | Self::NewItem
        )
    }

    /// The rule in words.
    pub fn text(&self) -> String {
        let text = match self {
            Self::NewOptionalField => "a new optional field",
            Self::NewFieldInClosedObject => {
                "a new optional field, but the schema says that unknown fields are refused here"
            }
            Self::NewInOpenList => "a new entry of an open list",
            Self::NewItem => "something new",
            Self::FieldGone => "a field is gone or has another name",
            Self::NewRequiredField => "a new field that is required",
            Self::NewDemand => "a new function that a mod built before does not have",
            Self::NowRequired => "an optional field is required now",
            Self::NowOptional => "a required field is optional now",
            Self::AnotherType => "another type or limit",
            Self::AnotherUnit => "a unit that the text stated is not stated any more",
            Self::AnotherDefault => "another default, so another meaning",
            Self::ValueAdded => "a value more in a list that readers must understand completely",
            Self::ValueGone => "a value of a list is gone",
            Self::Gone => "it is gone or has another name",
            Self::Reordered => "another order",
            Self::CannotCompare(reason) => return format!("this cannot be compared ({reason})"),
        };
        text.to_owned()
    }
}

/// One difference: where it is (a JSON pointer, empty for the whole file) and its rule.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Difference {
    pub place: String,
    pub rule: Rule,
}

impl Difference {
    pub fn new(place: impl Into<String>, rule: Rule) -> Self {
        Self {
            place: place.into(),
            rule,
        }
    }
}

/// One part of a JSON pointer, escaped.
pub fn escape(part: &str) -> String {
    part.replace('~', "~0").replace('/', "~1")
}
