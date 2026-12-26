// SPDX-License-Identifier: GPL-3.0-only

//! What the player can choose.

use bevy::app::App;
use nvengine_looks::{Line, add_line};
use nvengine_settings::{SettingDef, SettingKey, SettingValue, Settings, declare};

/// The setting for what the water mirrors.
pub const REFLECTIONS: SettingKey<String> = SettingKey::new("graphics.water-reflections");

/// What the water mirrors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reflections {
    /// The colours of the sky, and nothing is drawn twice.
    SkyOnly,
    /// All that stands there, without people and creatures.
    LandAndBuildings,
    /// People and creatures too.
    Everything,
}

impl Reflections {
    /// Each with its word in the settings, from the plainest on.
    const WORDS: [(&'static str, Self); 3] = [
        ("sky-only", Self::SkyOnly),
        ("land-and-buildings", Self::LandAndBuildings),
        ("everything", Self::Everything),
    ];

    /// The one that counts now.
    pub fn chosen(settings: &Settings) -> Self {
        word(settings, REFLECTIONS, &Self::WORDS)
    }
}

/// What a word of the settings means. An unknown one is the first.
fn word<T: Copy>(settings: &Settings, key: SettingKey<String>, words: &[(&str, T)]) -> T {
    let chosen = settings.value(key.name());
    let known = words
        .iter()
        .find(|(word, _)| matches!(chosen, Some(SettingValue::Text(chosen)) if chosen == word));
    known.unwrap_or(&words[0]).1
}

/// Declares the settings, and says what they are in the two looks.
pub fn add(app: &mut App) {
    let reflections = Reflections::WORDS.map(|(word, _)| word);
    declare(
        app,
        [SettingDef::choice(
            REFLECTIONS,
            "Water reflections",
            "What lakes and rivers mirror. More than the sky means that the place is drawn once more for the water.",
            &reflections,
            "sky-only",
        )],
    );
    let [_, land, all] = reflections;
    add_line(app, Line::of(REFLECTIONS).beautiful([land, all, all, all]));
}
