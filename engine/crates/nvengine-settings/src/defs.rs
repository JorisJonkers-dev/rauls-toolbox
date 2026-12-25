// SPDX-License-Identifier: GPL-3.0-only

//! All settings.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::fmt;

use nvbase_schema::{Contract, ReadPolicy};
use nvplay_contract::describe::SettingValue;
use serde::{Deserialize, Serialize};

use crate::SettingDef;

/// Every setting that was declared, in the order of the names. So the order does not depend on which
/// crate declared first.
#[derive(Debug, Clone, Default)]
pub struct SettingDefs(BTreeMap<String, SettingDef>);

/// Why a setting cannot be declared. Every one is a fault in the code, or in the manifest of a mod.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotDeclared {
    /// Two settings have one name.
    Twice {
        /// The name.
        name: String,
        /// What the two are called.
        labels: [String; 2],
    },
    /// The name is none.
    Name(String),
    /// It is not said what the setting is called or what it does.
    Unexplained(String),
    /// The default is no value of the setting.
    Default {
        /// The name.
        name: String,
        /// What the setting takes.
        reason: String,
    },
    /// An addition to the picture does not start off.
    StartsOn(String),
}

impl fmt::Display for NotDeclared {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Twice { name, labels } => {
                let [first, second] = labels;
                write!(
                    f,
                    "two settings are called `{name}`: \"{first}\" and \"{second}\""
                )
            }
            Self::Name(name) => write!(
                f,
                "`{name}` is no name of a setting: it needs two or more words with dots between \
                 them, each of lower case letters, digits and `-`"
            ),
            Self::Unexplained(name) => {
                write!(f, "the setting `{name}` does not say what it is and does")
            }
            Self::Default { name, reason } => {
                write!(
                    f,
                    "the default of the setting `{name}` does not fit: {reason}"
                )
            }
            Self::StartsOn(name) => write!(
                f,
                "the setting `{name}` adds something to the picture, so its default has to be off"
            ),
        }
    }
}

impl std::error::Error for NotDeclared {}

impl SettingDefs {
    /// Adds a setting.
    ///
    /// # Errors
    ///
    /// Returns [`NotDeclared`] when there is one with this name already, or something is wrong with
    /// it. Then nothing is added.
    pub fn add(&mut self, def: SettingDef) -> Result<(), NotDeclared> {
        let name = def.name().to_owned();
        if !is_name(&name) {
            return Err(NotDeclared::Name(name));
        }
        if def.setting.label.trim().is_empty() || def.about.trim().is_empty() {
            return Err(NotDeclared::Unexplained(name));
        }
        if let Err(reason) = def.accepts(&def.setting.default) {
            return Err(NotDeclared::Default { name, reason });
        }
        if def.graphics_addition && !is_off(&def.setting.default) {
            return Err(NotDeclared::StartsOn(name));
        }
        match self.0.entry(name) {
            Entry::Vacant(place) => {
                place.insert(def);
                Ok(())
            }
            Entry::Occupied(there) => Err(NotDeclared::Twice {
                name: there.key().clone(),
                labels: [there.get().setting.label.clone(), def.setting.label],
            }),
        }
    }

    /// The setting with this name.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&SettingDef> {
        self.0.get(name)
    }

    /// Every setting, in the order of the names.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = &SettingDef> {
        self.0.values()
    }

    /// All settings for a program that shows them: the settings page, the console, Raul.
    #[must_use]
    pub fn document(&self) -> SettingsDocument {
        SettingsDocument {
            schema_version: SettingsDocument::CURRENT,
            settings: self.iter().cloned().collect(),
        }
    }
}

/// Every setting of the engine, for a program that shows them. It says nothing about what a player
/// chose.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettingsDocument {
    /// The version of this document.
    pub schema_version: u32,
    /// The settings, in the order of their names.
    pub settings: Vec<SettingDef>,
}

impl Contract for SettingsDocument {
    const NAME: &'static str = "the settings of the engine";
    const CURRENT: u32 = 1;
    const POLICY: ReadPolicy = ReadPolicy::CurrentAndPrevious;
}

fn is_name(name: &str) -> bool {
    let good = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-';
    let is_word = |word: &str| !word.is_empty() && word.bytes().all(good);
    name.contains('.') && name.split('.').all(is_word)
}

/// A switch that is off, or a choice that says so.
fn is_off(value: &SettingValue) -> bool {
    match value {
        SettingValue::Bool(on) => !on,
        SettingValue::Text(text) => text == "off",
        SettingValue::Integer(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use nvplay_contract::describe::SettingKind;
    use toml::Table;

    use super::*;
    use crate::{Owner, SettingKey, TakesEffect};

    const LAMPS: SettingKey<bool> = SettingKey::new("test.lamps");
    const PACE: SettingKey<i64> = SettingKey::new("test.pace");
    const MIST: SettingKey<String> = SettingKey::new("test.mist");

    fn pace() -> SettingDef {
        SettingDef::number(PACE, "Pace", "How fast it goes.", 1..=9, 4)
    }

    fn mist(default: &str) -> SettingDef {
        let options = ["off", "thin", "thick"];
        SettingDef::choice(MIST, "Mist", "Mist over water.", &options, default).graphics_addition()
    }

    fn even(text: &str) -> Result<(), String> {
        let is_even = text.len().is_multiple_of(2);
        is_even
            .then_some(())
            .ok_or_else(|| "it has an even number of letters".to_owned())
    }

    #[test]
    fn a_setting_says_by_itself_what_most_settings_are() {
        let def = SettingDef::switch(LAMPS, "Lamps", "Whether lamps burn.", true);
        assert_eq!(
            (def.takes_effect, def.owner),
            (TakesEffect::AtOnce, Owner::Player)
        );
        assert!(!def.graphics_addition);
        let def = def.takes_effect(TakesEffect::NextLoad).of_the_game();
        assert_eq!(
            (def.takes_effect, def.owner),
            (TakesEffect::NextLoad, Owner::Game)
        );
    }

    #[test]
    fn a_setting_takes_the_values_of_its_kind_and_says_what_those_are() {
        let lamps = SettingDef::switch(LAMPS, "Lamps", "Whether lamps burn.", true);
        let name = SettingDef::text("test.name", "Name", "A name.", "anna", even);
        let (on, seven, ten) = (
            SettingValue::Bool(true),
            SettingValue::Integer(7),
            SettingValue::Integer(10),
        );
        let text = |text: &str| SettingValue::Text(text.to_owned());
        for (def, value, want) in [
            (&lamps, &on, Ok(())),
            (&lamps, &seven, Err("it is `true` or `false`")),
            (&pace(), &seven, Ok(())),
            (&pace(), &ten, Err("it is a whole number from 1 to 9")),
            (&mist("off"), &text("thin"), Ok(())),
            (
                &mist("off"),
                &text("Thin"),
                Err("it is one of off, thin, thick"),
            ),
            (&name, &text("otto"), Ok(())),
            (&name, &text("eva"), Err("it has an even number of letters")),
            (&name, &on, Err("it is a text")),
        ] {
            let said = def.accepts(value);
            assert_eq!(
                said,
                want.map_err(str::to_owned),
                "{} {value:?}",
                def.name()
            );
        }
    }

    #[test]
    fn two_settings_with_one_name_are_refused_with_both() {
        let mut defs = SettingDefs::default();
        defs.add(pace()).unwrap();
        let mut second = pace();
        second.setting.label = "Speed".to_owned();
        let refused = defs.add(second).unwrap_err();
        let told = "two settings are called `test.pace`: \"Pace\" and \"Speed\"";
        assert_eq!(refused.to_string(), told);
        assert_eq!(defs.get("test.pace").unwrap().setting.label, "Pace");
    }

    #[test]
    fn a_declaration_with_a_fault_is_refused() {
        let named = |name: &str| SettingDef::text(name, "Name", "A name.", "", even);
        let mut out_of_range = pace();
        out_of_range.setting.default = SettingValue::Integer(10);
        let mut without_words = pace();
        without_words.about = " ".to_owned();
        let lamps = SettingDef::switch(LAMPS, "Lamps", "More lamps.", true);
        for (def, part) in [
            (named("name"), "`name` is no name of a setting"),
            (named("test."), "is no name of a setting"),
            (named("test.Name"), "is no name of a setting"),
            (named("test.a name"), "is no name of a setting"),
            (
                out_of_range,
                "does not fit: it is a whole number from 1 to 9",
            ),
            (without_words, "does not say what it is and does"),
            (mist("thin"), "its default has to be off"),
            (lamps.graphics_addition(), "its default has to be off"),
        ] {
            let mut defs = SettingDefs::default();
            let refused = defs.add(def).unwrap_err().to_string();
            assert!(refused.contains(part), "{refused}");
            assert_eq!(defs.iter().len(), 0);
        }
    }

    #[test]
    fn the_document_has_everything_about_every_setting_in_the_order_of_the_names() {
        let mut defs = SettingDefs::default();
        let pace = pace().takes_effect(TakesEffect::NextLoad).of_the_game();
        for def in [pace, mist("off")] {
            defs.add(def).unwrap();
        }
        let text = toml::to_string(&defs.document()).unwrap();
        let want: Table = r#"
            schema_version = 1
            [[settings]]
            key = "test.mist"
            label = "Mist"
            kind = "choice"
            options = ["off", "thin", "thick"]
            default = "off"
            about = "Mist over water."
            takes_effect = "at_once"
            owner = "player"
            graphics_addition = true
            [[settings]]
            key = "test.pace"
            label = "Pace"
            kind = "integer"
            min = 1
            max = 9
            default = 4
            about = "How fast it goes."
            takes_effect = "next_load"
            owner = "game"
            graphics_addition = false
        "#
        .parse()
        .unwrap();
        assert_eq!(text.parse::<Table>().unwrap(), want);

        let again: SettingsDocument = toml::from_str(&text).unwrap();
        assert_eq!(SettingsDocument::accept(again.schema_version), Ok(0));
        assert_eq!(
            again.settings[1].setting,
            defs.get("test.pace").unwrap().setting
        );
        let options = ["off", "thin", "thick"].map(str::to_owned).to_vec();
        assert_eq!(
            again.settings[0].setting.kind,
            SettingKind::Choice { options }
        );
    }
}
