// SPDX-License-Identifier: GPL-3.0-only

//! What an engine prints for `describe --json`.
//!
//! The engine owns its settings: it says which settings exist, of what kind, and with which
//! default. A launcher shows them and sends back only the values the player changed, as
//! overrides in the launch plan.

use std::collections::BTreeSet;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::document::{ReadError, read};
use crate::protocol::{SCHEMA_VERSION, Verb};

/// The value of one setting.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum SettingValue {
    /// On or off.
    Bool(bool),
    /// A whole number.
    Integer(i64),
    /// Text, or the name of a choice.
    Text(String),
}

/// What kind of value a setting takes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SettingKind {
    /// On or off.
    Bool,
    /// A whole number from `min` to `max`, both included.
    Integer {
        /// The smallest value.
        min: i64,
        /// The largest value.
        max: i64,
    },
    /// One of a fixed list of names.
    Choice {
        /// The names, in the order to show them.
        options: Vec<String>,
    },
    /// Free text.
    Text,
}

impl SettingKind {
    /// Whether `value` is a value of this kind.
    #[must_use]
    pub fn accepts(&self, value: &SettingValue) -> bool {
        match (self, value) {
            (Self::Bool, SettingValue::Bool(_)) | (Self::Text, SettingValue::Text(_)) => true,
            (Self::Integer { min, max }, SettingValue::Integer(number)) => {
                (*min..=*max).contains(number)
            }
            (Self::Choice { options }, SettingValue::Text(name)) => options.contains(name),
            _ => false,
        }
    }
}

/// One setting of the engine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Setting {
    /// The stable key, such as `render.shadows`. Overrides in a launch plan use it.
    pub key: String,
    /// A short name to show a player.
    pub label: String,
    /// What kind of value the setting takes.
    #[serde(flatten)]
    pub kind: SettingKind,
    /// The value used without an override.
    pub default: SettingValue,
}

/// How much the engine takes at most. A limit that is left out is a limit that the engine does not have, so an engine
/// with a fixed limit has to say so.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Limits {
    /// The most plugins in one load order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plugins: Option<u32>,
}

impl Limits {
    /// Whether the engine has no fixed limit at all.
    #[must_use]
    pub fn is_none(&self) -> bool {
        *self == Self::default()
    }
}

/// What an engine says about itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Description {
    /// The schema version of this document.
    pub schema_version: u32,
    /// The name of the engine.
    pub engine: String,
    /// The version of the engine.
    pub engine_version: String,
    /// The verbs the engine implements.
    pub verbs: Vec<Verb>,
    /// Stable names of optional things the engine can do, such as `plan.native`.
    pub capabilities: BTreeSet<String>,
    /// The settings of the engine, in the order to show them.
    pub settings: Vec<Setting>,
    /// The fixed limits of the engine. Left out by an engine that has none.
    #[serde(default, skip_serializing_if = "Limits::is_none")]
    pub limits: Limits,
}

/// Something wrong inside a description or between a description and overrides.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingProblem {
    /// Two settings have the same key.
    DuplicateKey(String),
    /// A setting's default is not a value of its own kind.
    BadDefault(String),
    /// An override names a key the engine does not have.
    UnknownKey(String),
    /// An override's value is not a value of the setting's kind.
    BadValue(String),
}

impl Description {
    /// A description with this crate's schema version, every verb, and nothing else.
    #[must_use]
    pub fn new(engine: &str, engine_version: &str) -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            engine: engine.to_owned(),
            engine_version: engine_version.to_owned(),
            verbs: Verb::ALL.to_vec(),
            capabilities: BTreeSet::new(),
            settings: Vec::new(),
            limits: Limits::default(),
        }
    }

    /// Reads a description from JSON text.
    ///
    /// # Errors
    ///
    /// Returns [`ReadError`] when the version is not accepted or the document is malformed.
    pub fn from_json(json: &str) -> Result<Self, ReadError> {
        read(json)
    }

    /// The description as JSON text.
    ///
    /// # Panics
    ///
    /// Never: the document is made of strings, integers and booleans.
    #[must_use]
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("a description always serialises")
    }

    /// The setting with this key.
    #[must_use]
    pub fn setting(&self, key: &str) -> Option<&Setting> {
        self.settings.iter().find(|setting| setting.key == key)
    }

    /// Problems inside the description itself: duplicate keys and defaults of the wrong kind.
    #[must_use]
    pub fn problems(&self) -> Vec<SettingProblem> {
        let mut seen = BTreeSet::new();
        let mut problems = Vec::new();
        for setting in &self.settings {
            if !seen.insert(setting.key.as_str()) {
                problems.push(SettingProblem::DuplicateKey(setting.key.clone()));
            }
            if !setting.kind.accepts(&setting.default) {
                problems.push(SettingProblem::BadDefault(setting.key.clone()));
            }
        }
        problems
    }

    /// Problems of overrides against this description: unknown keys and values of the wrong
    /// kind.
    pub fn check_overrides<'a>(
        &self,
        overrides: impl IntoIterator<Item = (&'a String, &'a SettingValue)>,
    ) -> Vec<SettingProblem> {
        overrides
            .into_iter()
            .filter_map(|(key, value)| match self.setting(key) {
                None => Some(SettingProblem::UnknownKey(key.clone())),
                Some(setting) if !setting.kind.accepts(value) => {
                    Some(SettingProblem::BadValue(key.clone()))
                }
                Some(_) => None,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    fn description() -> Description {
        let mut description = Description::new("made-up-engine", "0.0.0");
        description.capabilities.insert("plan.native".to_owned());
        description.settings = vec![
            Setting {
                key: "render.shadows".to_owned(),
                label: "Shadows".to_owned(),
                kind: SettingKind::Choice {
                    options: vec!["off".to_owned(), "low".to_owned(), "high".to_owned()],
                },
                default: SettingValue::Text("low".to_owned()),
            },
            Setting {
                key: "render.fov".to_owned(),
                label: "Field of view".to_owned(),
                kind: SettingKind::Integer { min: 60, max: 120 },
                default: SettingValue::Integer(75),
            },
            Setting {
                key: "audio.subtitles".to_owned(),
                label: "Subtitles".to_owned(),
                kind: SettingKind::Bool,
                default: SettingValue::Bool(true),
            },
        ];
        description
    }

    #[test]
    fn a_description_round_trips_through_json() {
        let description = description();
        assert_eq!(description.problems(), Vec::new());
        assert_eq!(
            Description::from_json(&description.to_json()),
            Ok(description)
        );
    }

    #[test]
    fn an_engine_says_its_plugin_limit_and_one_without_a_limit_says_nothing() {
        let mut limited = description();
        limited.limits.plugins = Some(100);
        let json: serde_json::Value = serde_json::from_str(&limited.to_json()).unwrap();
        assert_eq!(json["limits"], serde_json::json!({"plugins": 100}));
        assert_eq!(Description::from_json(&limited.to_json()), Ok(limited));
        // The document of an engine without a limit is the one it was before the field came, and it still reads.
        let none = description().to_json();
        assert!(!none.contains("limits"), "{none}");
        assert_eq!(
            Description::from_json(&none).unwrap().limits,
            Limits::default()
        );
    }

    #[test]
    fn a_setting_is_one_flat_json_object() {
        let json = serde_json::to_value(&description().settings[1]).unwrap();
        assert_eq!(
            json,
            serde_json::json!({
                "key": "render.fov", "label": "Field of view",
                "kind": "integer", "min": 60, "max": 120, "default": 75
            })
        );
    }

    #[test]
    fn a_kind_accepts_only_its_own_values() {
        let fov = SettingKind::Integer { min: 60, max: 120 };
        assert!(fov.accepts(&SettingValue::Integer(60)));
        assert!(fov.accepts(&SettingValue::Integer(120)));
        assert!(!fov.accepts(&SettingValue::Integer(121)));
        assert!(!fov.accepts(&SettingValue::Text("75".to_owned())));
        let choice = SettingKind::Choice {
            options: vec!["off".to_owned()],
        };
        assert!(choice.accepts(&SettingValue::Text("off".to_owned())));
        assert!(!choice.accepts(&SettingValue::Text("ultra".to_owned())));
        assert!(!SettingKind::Bool.accepts(&SettingValue::Integer(1)));
    }

    #[test]
    fn duplicate_keys_and_bad_defaults_are_reported() {
        let mut description = description();
        let mut copy = description.settings[2].clone();
        copy.default = SettingValue::Integer(1);
        description.settings.push(copy);
        assert_eq!(
            description.problems(),
            vec![
                SettingProblem::DuplicateKey("audio.subtitles".to_owned()),
                SettingProblem::BadDefault("audio.subtitles".to_owned()),
            ]
        );
    }

    #[test]
    fn overrides_are_checked_against_the_settings() {
        let overrides = BTreeMap::from([
            ("audio.subtitles".to_owned(), SettingValue::Bool(false)),
            ("render.fov".to_owned(), SettingValue::Integer(500)),
            ("render.rays".to_owned(), SettingValue::Bool(true)),
        ]);
        assert_eq!(
            description().check_overrides(&overrides),
            vec![
                SettingProblem::BadValue("render.fov".to_owned()),
                SettingProblem::UnknownKey("render.rays".to_owned()),
            ]
        );
    }

    #[test]
    fn a_description_of_a_newer_version_is_refused() {
        let mut description = description();
        description.schema_version = SCHEMA_VERSION + 1;
        assert!(matches!(
            Description::from_json(&description.to_json()),
            Err(ReadError::Version(_))
        ));
    }
}
