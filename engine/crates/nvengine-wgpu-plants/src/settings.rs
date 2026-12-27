// SPDX-License-Identifier: GPL-3.0-only

//! What the player can choose.

use bevy::app::App;
use nvengine_looks::{Line, add_line};
use nvengine_settings::{SettingDef, SettingKey, SettingValue, Settings, declare};

/// The setting for how far grass is seen, in metres. `nvengine-places` lets it grow so far.
pub const GRASS_DISTANCE: SettingKey<i64> = SettingKey::new("graphics.grass-distance");
/// The setting for how dense grass grows, in percent of what the files say. `nvengine-places` lets it grow by it.
pub const GRASS_DENSITY: SettingKey<i64> = SettingKey::new("graphics.grass-density");
/// The setting for how fine leaves and blades are drawn.
pub const FOLIAGE_QUALITY: SettingKey<String> = SettingKey::new("graphics.foliage-quality");

/// A tree takes so many seconds for one swing. Its record has a speed, whose unit nobody has written down.
pub const TREE_PERIOD: f32 = 5.0;

/// How fine leaves and blades are drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Foliage {
    /// Light falls on them.
    Low,
    /// It comes through them too, and between them it is darker at the ground.
    High,
}

impl Foliage {
    /// Each with its word in the settings, from the cheapest on.
    const WORDS: [(&'static str, Self); 2] = [("low", Self::Low), ("high", Self::High)];

    /// The one that counts now.
    pub fn chosen(settings: &Settings) -> Self {
        let chosen = settings.value(FOLIAGE_QUALITY.name());
        let known = Self::WORDS
            .iter()
            .find(|(word, _)| matches!(chosen, Some(SettingValue::Text(chosen)) if chosen == word));
        known.map_or(Self::Low, |(_, foliage)| *foliage)
    }

    /// How much light comes through a leaf.
    pub fn through(self) -> f32 {
        match self {
            Self::Low => 0.0,
            Self::High => 1.0,
        }
    }

    /// How dark grass is at the ground, from 0 to 1.
    pub fn dark(self) -> f32 {
        match self {
            Self::Low => 0.0,
            Self::High => 0.65,
        }
    }
}

/// How far grass is seen now, in metres.
pub fn distance(settings: &Settings) -> f32 {
    let metres = settings.get(GRASS_DISTANCE).clamp(0, 1000);
    #[expect(clippy::cast_precision_loss, reason = "it is at most 1000")]
    let metres = metres as f32;
    metres
}

/// Declares the settings, and says what they are in the two looks.
pub fn add(app: &mut App) {
    let words = Foliage::WORDS.map(|(word, _)| word);
    let [low, high] = words;
    declare(
        app,
        [
            SettingDef::number(
                GRASS_DISTANCE,
                "Grass distance",
                "How far away grass is seen, in metres. It gets thinner towards that. With 0 there is no grass.",
                0..=300,
                50,
            ),
            SettingDef::number(
                GRASS_DENSITY,
                "Grass density",
                "How much grass grows, in percent of what the files of the game say. With 0 there is no grass.",
                0..=200,
                100,
            ),
            SettingDef::choice(
                FOLIAGE_QUALITY,
                "Foliage quality",
                "How fine grass and leaves are drawn. With `high`, the light of the sun comes through them, and grass is darker at \
                 the ground.",
                &words,
                low,
            ),
        ],
    );
    let distance = Line::of(GRASS_DISTANCE);
    add_line(
        app,
        distance
            .original([30, 50, 70, 90])
            .beautiful([45, 70, 100, 180]),
    );
    let density = Line::of(GRASS_DENSITY);
    add_line(
        app,
        density
            .original([50, 100, 100, 100])
            .beautiful([60, 100, 100, 160]),
    );
    add_line(
        app,
        Line::of(FOLIAGE_QUALITY).beautiful([low, high, high, high]),
    );
}

#[cfg(test)]
mod tests {
    use nvengine_looks::{LOOK, Look, Looks, LooksPlugins, QUALITY, Quality};

    use super::*;

    fn text(word: &str) -> SettingValue {
        SettingValue::Text(word.to_owned())
    }

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(LooksPlugins);
        add(&mut app);
        app
    }

    #[test]
    fn the_lines_of_the_looks_have_only_values_of_the_settings() {
        let app = app();
        let faults = app.world().resource::<Looks>().table();
        let faults = faults.faults(app.world().resource::<Settings>());
        let told = faults.iter().map(ToString::to_string);
        // The looks have a line for a setting of the world too, and there is no world here.
        let told: Vec<_> = told
            .filter(|fault| fault.contains("grass") || fault.contains("foliage"))
            .collect();
        assert_eq!(told, Vec::<String>::new());
    }

    #[test]
    fn every_preset_has_grass_and_a_higher_one_never_less() {
        let mut app = app();
        let mut chosen = |look: Look, quality: Quality| {
            let mut settings = app.world_mut().resource_mut::<Settings>();
            settings.set(LOOK.name(), text(look.name())).unwrap();
            settings.set(QUALITY.name(), text(quality.name())).unwrap();
            app.update();
            let settings = app.world().resource::<Settings>();
            let numbers = [GRASS_DISTANCE, GRASS_DENSITY].map(|key| settings.get(key));
            (numbers, Foliage::chosen(settings))
        };
        for look in [Look::Original, Look::Beautiful] {
            let steps = Quality::ALL.map(|quality| chosen(look, quality));
            let numbers = steps.map(|(numbers, _)| numbers);
            assert!(numbers.is_sorted_by(|one, next| one[0] < next[0] && one[1] <= next[1]));
            assert!(numbers[0].iter().all(|number| *number > 0));
            // The light through the leaves is an addition, and the original look has none.
            let is_high = steps.map(|(_, foliage)| foliage == Foliage::High);
            let expected = look == Look::Beautiful;
            assert_eq!(is_high, [false, expected, expected, expected]);
        }
        // In the original look no preset has more grass than the files say.
        assert_eq!(chosen(Look::Original, Quality::VeryHigh).0[1], 100);
    }
}
