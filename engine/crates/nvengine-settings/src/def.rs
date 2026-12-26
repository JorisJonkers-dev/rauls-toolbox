// SPDX-License-Identifier: GPL-3.0-only

//! One setting.

use std::fmt;
use std::marker::PhantomData;
use std::ops::RangeInclusive;

use nvplay_contract::describe::{Setting, SettingKind, SettingValue};
use serde::{Deserialize, Serialize};

/// The name of a setting together with the type of its value. The crate that uses the setting has it
/// as a constant, such as `loop.most-ticks-per-frame`, and reads the value with it.
///
/// A name is two or more words with dots between them, each of lower case letters, digits and `-`.
pub struct SettingKey<T> {
    name: &'static str,
    value: PhantomData<fn() -> T>,
}

impl<T> SettingKey<T> {
    /// The setting with this name. [`SettingDefs::add`](crate::SettingDefs::add) checks the name.
    #[must_use]
    pub const fn new(name: &'static str) -> Self {
        Self {
            name,
            value: PhantomData,
        }
    }

    /// The name.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.name
    }
}

impl<T> Clone for SettingKey<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for SettingKey<T> {}

impl<T> fmt::Debug for SettingKey<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "SettingKey({})", self.name)
    }
}

/// A type that the value of a setting has in the code.
pub trait SettingType: Sized {
    /// The value as this type, when it is one.
    fn of(value: &SettingValue) -> Option<Self>;

    /// This as the value of a setting.
    fn value(self) -> SettingValue;
}

impl SettingType for bool {
    fn of(value: &SettingValue) -> Option<Self> {
        match value {
            SettingValue::Bool(on) => Some(*on),
            _ => None,
        }
    }

    fn value(self) -> SettingValue {
        SettingValue::Bool(self)
    }
}

impl SettingType for i64 {
    fn of(value: &SettingValue) -> Option<Self> {
        match value {
            SettingValue::Integer(number) => Some(*number),
            _ => None,
        }
    }

    fn value(self) -> SettingValue {
        SettingValue::Integer(self)
    }
}

/// A text, or the name of a choice.
impl SettingType for String {
    fn of(value: &SettingValue) -> Option<Self> {
        match value {
            SettingValue::Text(text) => Some(text.clone()),
            _ => None,
        }
    }

    fn value(self) -> SettingValue {
        SettingValue::Text(self)
    }
}

/// When a new value of a setting counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TakesEffect {
    /// At once.
    AtOnce,
    /// From the next load of a game.
    NextLoad,
    /// From the next start of the engine.
    NextStart,
}

impl fmt::Display for TakesEffect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::AtOnce => "counts at once",
            Self::NextLoad => "counts from the next load of a game",
            Self::NextStart => "counts from the next start of the engine",
        })
    }
}

/// Whose setting it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Owner {
    /// The player's, for every game on this machine.
    Player,
    /// Of the game that is saved, because it changes what the simulation does. Every save has its
    /// own value, and in a session everybody plays with that of the session.
    Game,
}

/// Says what is wrong with a text, if anything.
pub type TextCheck = fn(&str) -> Result<(), String>;

/// A setting, as the crate that uses it declares it.
///
/// It has the setting as a launcher knows it ([`Setting`]) and what only the engine says about it.
/// Without anything else said, a setting belongs to the player and a new value counts at once.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettingDef {
    /// Its name, what it is called, its values and its default.
    #[serde(flatten)]
    pub setting: Setting,
    /// What it does, in plain words for the player.
    pub about: String,
    /// When a new value counts.
    pub takes_effect: TakesEffect,
    /// Whose it is.
    pub owner: Owner,
    /// Whether it adds something to the picture that the player has to ask for, so it starts off.
    pub graphics_addition: bool,
    /// What a text has to be, when not every text will do.
    #[serde(skip)]
    pub check: Option<TextCheck>,
}

impl SettingDef {
    fn new(name: &str, label: &str, about: &str, kind: SettingKind, default: SettingValue) -> Self {
        Self {
            setting: Setting {
                key: name.to_owned(),
                label: label.to_owned(),
                kind,
                default,
            },
            about: about.to_owned(),
            takes_effect: TakesEffect::AtOnce,
            owner: Owner::Player,
            graphics_addition: false,
            check: None,
        }
    }

    /// A setting that is on or off.
    #[must_use]
    pub fn switch(key: SettingKey<bool>, label: &str, about: &str, default: bool) -> Self {
        let default = SettingValue::Bool(default);
        Self::new(key.name, label, about, SettingKind::Bool, default)
    }

    /// A whole number in a range.
    #[must_use]
    pub fn number(
        key: SettingKey<i64>,
        label: &str,
        about: &str,
        range: RangeInclusive<i64>,
        default: i64,
    ) -> Self {
        let (min, max) = range.into_inner();
        let kind = SettingKind::Integer { min, max };
        let default = SettingValue::Integer(default);
        Self::new(key.name, label, about, kind, default)
    }

    /// One of these words.
    #[must_use]
    pub fn choice(
        key: SettingKey<String>,
        label: &str,
        about: &str,
        options: &[&str],
        default: &str,
    ) -> Self {
        let options = options.iter().map(|&option| option.to_owned()).collect();
        let kind = SettingKind::Choice { options };
        let default = SettingValue::Text(default.to_owned());
        Self::new(key.name, label, about, kind, default)
    }

    /// A text that `check` has nothing against. The name can come from outside the code, as that of
    /// the key for an action of a mod does.
    #[must_use]
    pub fn text(name: &str, label: &str, about: &str, default: &str, check: TextCheck) -> Self {
        let default = SettingValue::Text(default.to_owned());
        let def = Self::new(name, label, about, SettingKind::Text, default);
        Self {
            check: Some(check),
            ..def
        }
    }

    /// The setting, of which a new value counts later.
    #[must_use]
    pub fn takes_effect(self, takes_effect: TakesEffect) -> Self {
        Self {
            takes_effect,
            ..self
        }
    }

    /// The setting, as one of the game that is saved.
    #[must_use]
    pub fn of_the_game(self) -> Self {
        let owner = Owner::Game;
        Self { owner, ..self }
    }

    /// The setting, as an addition to the picture. Its default has to be off: `false`, `off`, or 0 for a strength.
    #[must_use]
    pub fn graphics_addition(self) -> Self {
        Self {
            graphics_addition: true,
            ..self
        }
    }

    /// Its name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.setting.key
    }

    /// Looks whether a value is one of this setting.
    ///
    /// # Errors
    ///
    /// Says what the setting takes instead.
    pub fn accepts(&self, value: &SettingValue) -> Result<(), String> {
        if !self.setting.kind.accepts(value) {
            return Err(match &self.setting.kind {
                SettingKind::Bool => "it is `true` or `false`".to_owned(),
                SettingKind::Integer { min, max } => {
                    format!("it is a whole number from {min} to {max}")
                }
                SettingKind::Choice { options } => format!("it is one of {}", options.join(", ")),
                SettingKind::Text => "it is a text".to_owned(),
            });
        }
        match (self.check, value) {
            (Some(check), SettingValue::Text(text)) => check(text),
            _ => Ok(()),
        }
    }
}
