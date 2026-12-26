// SPDX-License-Identifier: GPL-3.0-only

//! What sort of form a parameter takes, and what a function is called on.

use std::fmt;

use serde::Deserialize;
use serde::de::{MapAccess, Visitor, value::MapAccessDeserializer, value::StrDeserializer};

/// The sort of a form that a function wants.
///
/// The set is provisional: a kind is added together with the first row whose page needs it. Those that can be in the
/// world come first, up to [`FormKind::Armour`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum FormKind {
    /// A thing that is placed in the world, or that somebody holds.
    Reference,
    /// Somebody who is placed in the world.
    Actor,
    /// The player.
    Player,
    /// A reference that holds things: a container, or somebody.
    Container,
    /// A door.
    Door,
    /// A thing that can be held.
    Item,
    /// A weapon.
    Weapon,
    /// A piece of armour.
    Armour,
    /// The base form of a person.
    Npc,
    /// A lamp.
    Light,
    /// A cell.
    Cell,
    /// A worldspace.
    Worldspace,
    /// A region of a worldspace.
    Region,
    /// A weather.
    Weather,
    /// A climate.
    Climate,
    /// A template from which cells take their light.
    LightingTemplate,
    /// A modifier of the image space.
    ImageSpaceModifier,
    /// A global variable.
    Global,
    /// A quest.
    Quest,
    /// A message that a plugin has.
    Message,
    /// A type of music.
    MusicType,
    /// A perk.
    Perk,
    /// A list of forms.
    FormList,
}

impl FormKind {
    /// Every kind, in the order the README lists them.
    pub const ALL: &'static [Self] = &[
        Self::Reference,
        Self::Actor,
        Self::Player,
        Self::Container,
        Self::Door,
        Self::Item,
        Self::Weapon,
        Self::Armour,
        Self::Npc,
        Self::Light,
        Self::Cell,
        Self::Worldspace,
        Self::Region,
        Self::Weather,
        Self::Climate,
        Self::LightingTemplate,
        Self::ImageSpaceModifier,
        Self::Global,
        Self::Quest,
        Self::Message,
        Self::MusicType,
        Self::Perk,
        Self::FormList,
    ];

    /// The word a row writes for the kind.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Reference => "reference",
            Self::Actor => "actor",
            Self::Player => "player",
            Self::Container => "container",
            Self::Door => "door",
            Self::Item => "item",
            Self::Weapon => "weapon",
            Self::Armour => "armour",
            Self::Npc => "npc",
            Self::Light => "light",
            Self::Cell => "cell",
            Self::Worldspace => "worldspace",
            Self::Region => "region",
            Self::Weather => "weather",
            Self::Climate => "climate",
            Self::LightingTemplate => "lighting_template",
            Self::ImageSpaceModifier => "image_space_modifier",
            Self::Global => "global",
            Self::Quest => "quest",
            Self::Message => "message",
            Self::MusicType => "music_type",
            Self::Perk => "perk",
            Self::FormList => "form_list",
        }
    }

    /// What the kind is, for readers.
    #[must_use]
    pub fn about(self) -> &'static str {
        match self {
            Self::Reference => "a thing that is placed in the world, or that somebody holds",
            Self::Actor => "somebody in the world",
            Self::Player => "the player",
            Self::Container => "something in the world that holds things: a container, or somebody",
            Self::Door => "a door",
            Self::Item => "a thing that can be held",
            Self::Weapon => "a weapon",
            Self::Armour => "a piece of armour",
            Self::Npc => "the base form of a person",
            Self::Light => "a lamp",
            Self::Cell => "a cell",
            Self::Worldspace => "a worldspace",
            Self::Region => "a region of a worldspace",
            Self::Weather => "a weather",
            Self::Climate => "a climate",
            Self::LightingTemplate => "a template from which cells take their light",
            Self::ImageSpaceModifier => "a modifier of the image space",
            Self::Global => "a global variable",
            Self::Quest => "a quest",
            Self::Message => "a message of a plugin",
            Self::MusicType => "a type of music",
            Self::Perk => "a perk",
            Self::FormList => "a list of forms",
        }
    }

    /// Whether a function can be called on it: only on what can be in the world.
    #[must_use]
    pub fn is_called_on(self) -> bool {
        self <= Self::Armour
    }

    /// Reads a kind as a row writes it.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|kind| kind.name() == text)
    }

    /// The words of the kinds that fit, for an error.
    fn words(fits: impl Fn(Self) -> bool) -> String {
        let kinds = Self::ALL.iter().filter(|kind| fits(**kind));
        let words: Vec<&str> = kinds.map(|kind| kind.name()).collect();
        words.join(", ")
    }
}

impl fmt::Display for FormKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl<'de> Deserialize<'de> for FormKind {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Self::parse(&text).ok_or_else(|| {
            serde::de::Error::custom(format!(
                "`{text}` is no kind of form: use one of {}",
                Self::words(|_| true)
            ))
        })
    }
}

/// What a function is called on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct On {
    /// The kind of the reference.
    pub kind: FormKind,
    /// The parameter that a call can give instead: `GetRadius` answers for the reference that it is called on, or for
    /// the lamp that it is given.
    pub or: Option<String>,
}

/// Refuses a kind on which nothing is called.
fn called_on<E: serde::de::Error>(kind: FormKind) -> Result<FormKind, E> {
    if kind.is_called_on() {
        return Ok(kind);
    }
    Err(E::custom(format!(
        "no function is called on `{kind}`, which is never in the world: use one of {}",
        FormKind::words(FormKind::is_called_on)
    )))
}

/// As a row writes it: the kind alone, or a table with the kind and the parameter that can stand for it.
impl<'de> Deserialize<'de> for On {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Written {
            kind: FormKind,
            or: Option<String>,
        }
        struct Either;
        impl<'de> Visitor<'de> for Either {
            type Value = On;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(
                    "a kind of form, such as \"actor\" or { kind = \"actor\", or = \"who\" }",
                )
            }

            fn visit_str<E: serde::de::Error>(self, text: &str) -> Result<On, E> {
                let kind = called_on(FormKind::deserialize(StrDeserializer::new(text))?)?;
                Ok(On { kind, or: None })
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<On, A::Error> {
                let Written { kind, or } = Written::deserialize(MapAccessDeserializer::new(map))?;
                let kind = called_on(kind)?;
                Ok(On { kind, or })
            }
        }
        deserializer.deserialize_any(Either)
    }
}
