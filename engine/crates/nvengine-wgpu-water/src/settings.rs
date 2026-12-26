// SPDX-License-Identifier: GPL-3.0-only

//! What the player can choose.

use bevy::app::App;
use nvengine_looks::{Line, add_line};
use nvengine_settings::{SettingDef, SettingKey, SettingValue, Settings, declare};
use nvengine_wgpu_screen::{Effect, add_folder};
use nvengine_wgpu_seam::CameraNeeds;

use crate::mirror::TIMED;

/// The setting for how fine the water is drawn.
pub const WATER_QUALITY: SettingKey<String> = SettingKey::new("graphics.water-quality");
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

/// How fine the water is drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fineness {
    /// How large the mirror image is beside the picture, along each side.
    pub smaller: f32,
    /// In so many places a pixel looks into the mirror image, because many small waves lie in it.
    pub looks: u16,
    /// In so many steps the light is followed down to the ground.
    pub steps: u16,
    /// Whether what is below the surface is seen where the bent light comes from. That takes a copy of the picture.
    pub bends: bool,
    /// Whether there are shadows in the mirror image. They are worked out once more for it.
    pub shadows: bool,
}

impl Fineness {
    /// Each with its word in the settings, from the cheapest on.
    const WORDS: [(&'static str, Self); 4] = [
        ("low", Self::of(0.375, 1, 4, false, false)),
        ("medium", Self::of(0.5, 4, 6, true, false)),
        ("high", Self::of(0.75, 8, 8, true, true)),
        ("ultra", Self::of(1.0, 12, 12, true, true)),
    ];

    const fn of(smaller: f32, looks: u16, steps: u16, bends: bool, shadows: bool) -> Self {
        Self {
            smaller,
            looks,
            steps,
            bends,
            shadows,
        }
    }

    /// The one that counts now.
    pub fn chosen(settings: &Settings) -> Self {
        word(settings, WATER_QUALITY, &Self::WORDS)
    }
}

/// The setting for how large the scene is drawn beside the window, in percent. It belongs to the effects of the screen, and an engine
/// without them has none.
const RENDER_SCALE: &str = "graphics.render-scale";

/// Whether water bends what lies in it now. It does not while the scene is drawn smaller than the window: Bevy draws what needs a
/// copy of the picture only in the full size.
pub fn bends(settings: &Settings) -> bool {
    let scale = settings.value(RENDER_SCALE);
    let is_smaller = matches!(scale, Some(SettingValue::Integer(percent)) if *percent < 100);
    Fineness::chosen(settings).bends && !is_smaller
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
    let steps = Fineness::WORDS.map(|(word, _)| word);
    let reflections = Reflections::WORDS.map(|(word, _)| word);
    declare(
        app,
        [
            SettingDef::choice(
                WATER_QUALITY,
                "Water quality",
                "How fine lakes and rivers are drawn. From `medium` on, water bends what lies in it. From `high` on, there are \
                 shadows in what it mirrors.",
                &steps,
                steps[0],
            ),
            SettingDef::choice(
                REFLECTIONS,
                "Water reflections",
                "What lakes and rivers mirror. More than the sky means that the place is drawn once more for the water.",
                &reflections,
                reflections[0],
            ),
        ],
    );
    add_line(app, Line::of(WATER_QUALITY).both(steps));
    let [_, land, all] = reflections;
    add_line(app, Line::of(REFLECTIONS).beautiful([land, all, all, all]));
    let effects = vec![
        Effect {
            switch: WATER_QUALITY.name(),
            // The plainest water is drawn together with all other things that one can see through, so it has no time of its own.
            passes: |settings| {
                Some(if bends(settings) {
                    &["main_transmissive_pass_3d"]
                } else {
                    &[]
                })
            },
            needs: CameraNeeds::default(),
        },
        Effect {
            switch: REFLECTIONS.name(),
            passes: |settings| {
                let is_drawn = Reflections::chosen(settings) != Reflections::SkyOnly;
                is_drawn.then_some(&[TIMED])
            },
            needs: CameraNeeds::default(),
        },
    ];
    add_folder(app, "water", effects);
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
    fn the_lines_of_the_looks_have_only_words_of_the_settings() {
        let app = app();
        let faults = app.world().resource::<Looks>().table();
        let faults = faults.faults(app.world().resource::<Settings>());
        let told = faults.iter().map(ToString::to_string);
        // The looks have a line for a setting of the world too, and there is no world here.
        let told: Vec<_> = told.filter(|fault| fault.contains("water")).collect();
        assert_eq!(told, Vec::<String>::new());
    }

    #[test]
    fn the_original_look_mirrors_the_sky_and_the_other_one_more() {
        let mut app = app();
        let mut chosen = |look: Look, quality: Quality| {
            let mut settings = app.world_mut().resource_mut::<Settings>();
            settings.set(LOOK.name(), text(look.name())).unwrap();
            settings.set(QUALITY.name(), text(quality.name())).unwrap();
            app.update();
            let settings = app.world().resource::<Settings>();
            (Fineness::chosen(settings), Reflections::chosen(settings))
        };
        for (step, (_, fineness)) in Quality::ALL.into_iter().zip(Fineness::WORDS) {
            assert_eq!(
                chosen(Look::Original, step),
                (fineness, Reflections::SkyOnly)
            );
            let (same, reflections) = chosen(Look::Beautiful, step);
            assert_eq!(same, fineness);
            assert_ne!(reflections, Reflections::SkyOnly);
        }
    }
}
