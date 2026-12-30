// SPDX-License-Identifier: GPL-3.0-only

//! The eye: bright things glow, the picture follows the light, what is brighter than white keeps its colour, slow changes of
//! colour have no steps, and the player has four colour settings of their own.
//!
//! Bevy has the glow ([`Bloom`](bevy::post_process::bloom::Bloom)), the eye that adapts
//! ([`AutoExposure`](bevy::post_process::auto_exposure::AutoExposure)) and the colours
//! ([`ColorGrading`](bevy::render::view::ColorGrading)). The tones and the last step are ours, in `passes.rs`. Every curve of
//! Bevy makes a picture darker or greyer that was made for a screen. Its `DebandDither` hides half as much in the dark, and
//! it changes colours that a screen can show already. Both were measured with the ramps and cards of `drawn.rs`.
//!
//! All numbers are in `values.rs` and at the top of the two shaders.

mod camera;
mod passes;
mod values;

use bevy::app::{App, Update};
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::post_process::auto_exposure::AutoExposurePlugin;
use bevy::post_process::bloom::BloomPlugin;
use nvengine_looks::{Line, add_line};
use nvengine_settings::{SettingDef, SettingKey, Settings, declare};
use nvengine_wgpu_seam::{CameraNeeds, PartSystems};

use crate::Effect;

pub use camera::AdaptsAtOnce;

/// How bright things glow: not at all, as the place says, or finer.
pub const BLOOM: SettingKey<String> = SettingKey::new("graphics.bloom");
/// How strong the finer glow is.
pub const BLOOM_STRENGTH: SettingKey<i64> = SettingKey::new("graphics.bloom-strength");
/// Whether the eye adapts to dark and bright places.
pub const AUTO_EXPOSURE: SettingKey<bool> = SettingKey::new("graphics.auto-exposure");
/// What becomes of colours that are brighter than a screen can show.
pub const TONE_MAPPING: SettingKey<String> = SettingKey::new("graphics.tone-mapping");
/// Whether slow changes of colour are without steps.
pub const DITHERING: SettingKey<bool> = SettingKey::new("graphics.dithering");
/// How bright the whole picture is.
pub const BRIGHTNESS: SettingKey<i64> = SettingKey::new("graphics.brightness");
/// How far bright and dark are apart.
pub const CONTRAST: SettingKey<i64> = SettingKey::new("graphics.contrast");
/// How strong the colours are.
pub const SATURATION: SettingKey<i64> = SettingKey::new("graphics.saturation");
/// How warm or cold the colours are.
pub const COLOUR_TEMPERATURE: SettingKey<i64> = SettingKey::new("graphics.colour-temperature");

const OFF: &str = "off";
const ORIGINAL: &str = "original";
const ENHANCED: &str = "enhanced";
const FILMIC: &str = "filmic";

/// See [`Effect::passes`].
type Passes = fn(&Settings) -> Option<&'static [&'static str]>;

/// Every effect here works with colours that are brighter than white, and finer than a screen shows them.
const NEEDS: CameraNeeds = CameraNeeds {
    depths: false,
    brighter_than_white: true,
    normals: false,
    movement: false,
};

/// Adds the settings, what the looks make of them, and what draws them.
pub fn register(app: &mut App) -> Vec<Effect> {
    if !app.is_plugin_added::<BloomPlugin>() {
        app.add_plugins(BloomPlugin);
    }
    if !app.is_plugin_added::<AutoExposurePlugin>() {
        app.add_plugins(AutoExposurePlugin);
    }
    passes::add(app);
    camera::add_to_the_renderer(app);
    settings(app);
    app.add_systems(
        Update,
        (camera::equip, camera::set_speed)
            .chain()
            .in_set(PartSystems),
    );
    effects()
}

/// What each setting switches.
fn effects() -> Vec<Effect> {
    let mut effects = vec![
        Effect {
            switch: BLOOM.name(),
            passes: |settings| match settings.get(BLOOM).as_str() {
                OFF => None,
                ENHANCED if settings.get(BLOOM_STRENGTH) == 0 => None,
                _ => Some(&["bloom"]),
            },
            needs: NEEDS,
        },
        Effect {
            switch: AUTO_EXPOSURE.name(),
            passes: |settings| {
                let on = settings.get(AUTO_EXPOSURE);
                // What the eye measured is put on by the same step as the colours.
                let passes = if first(settings).is_some() {
                    &["auto_exposure"] as &[_]
                } else {
                    &["auto_exposure", BEVYS]
                };
                on.then_some(passes)
            },
            needs: NEEDS,
        },
        Effect {
            switch: TONE_MAPPING.name(),
            passes: |settings| (settings.get(TONE_MAPPING) == FILMIC).then_some(&[passes::FILM]),
            needs: NEEDS,
        },
        Effect {
            switch: DITHERING.name(),
            passes: |settings| settings.get(DITHERING).then_some(&[passes::DITHER]),
            needs: NEEDS,
        },
    ];
    effects.extend(colours());
    effects
}

/// Bevy's step for the exposure and the colours, by the name under which it is timed.
const BEVYS: &str = "tonemapping";

/// The colours of the player. One pass does all four.
const COLOURS: [SettingKey<i64>; 4] = [BRIGHTNESS, CONTRAST, SATURATION, COLOUR_TEMPERATURE];

/// The first colour that is not at 0. The time of the pass stands beside it, and beside no other.
fn first(settings: &Settings) -> Option<&'static str> {
    let mut changed = COLOURS.iter().filter(|key| settings.get(**key) != 0);
    changed.next().map(SettingKey::name)
}

fn colours() -> [Effect; 4] {
    const fn effect(switch: &'static str, passes: Passes) -> Effect {
        Effect {
            switch,
            passes,
            needs: NEEDS,
        }
    }
    macro_rules! of {
        ($key:ident) => {
            effect($key.name(), |settings| {
                (first(settings) == Some($key.name())).then_some(&[BEVYS])
            })
        };
    }
    [
        of!(BRIGHTNESS),
        of!(CONTRAST),
        of!(SATURATION),
        of!(COLOUR_TEMPERATURE),
    ]
}

/// Declares the settings, each with its line for the looks where it has one.
fn settings(app: &mut App) {
    let colour = |key, label, about| {
        SettingDef::number(key, label, about, -100..=100, 0).graphics_addition()
    };
    declare(
        app,
        [
            SettingDef::choice(
                BLOOM,
                "Bloom",
                "Bright things such as a lamp, a fire and the low sun glow into the dark around them. Original does it as the \
                 place says and only there. Enhanced is finer and works everywhere.",
                &[OFF, ORIGINAL, ENHANCED],
                OFF,
            )
            .graphics_addition(),
            SettingDef::number(
                BLOOM_STRENGTH,
                "Bloom strength",
                "How strong the glow of Enhanced is.",
                0..=100,
                50,
            ),
            SettingDef::switch(
                AUTO_EXPOSURE,
                "Eye adaptation",
                "After a while in the dark you see more, and in bright light the picture is not dazzling for long.",
                false,
            )
            .graphics_addition(),
            SettingDef::choice(
                TONE_MAPPING,
                "Tone mapping",
                "What is brighter than your screen can show turns white with Original, and keeps its colour with Filmic.",
                &[ORIGINAL, FILMIC],
                ORIGINAL,
            ),
            SettingDef::switch(
                DITHERING,
                "Reduce banding",
                "Night skies, fog and sunsets have no visible steps of colour.",
                false,
            )
            .graphics_addition(),
            colour(BRIGHTNESS, "Brightness", "How bright the whole picture is."),
            colour(CONTRAST, "Contrast", "How far bright and dark are apart."),
            colour(SATURATION, "Saturation", "How strong the colours are. At -100 there are none."),
            colour(
                COLOUR_TEMPERATURE,
                "Colour temperature",
                "Below 0 the picture is colder and bluer, above it is warmer.",
            ),
        ],
    );
    add_line(app, Line::of(BLOOM).beautiful([ENHANCED; 4]));
    add_line(app, Line::of(AUTO_EXPOSURE).beautiful([true; 4]));
    add_line(app, Line::of(TONE_MAPPING).beautiful([FILMIC; 4]));
    add_line(app, Line::of(DITHERING).beautiful([true; 4]));
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use nvengine_settings::SettingValue;

    use super::*;

    /// The time of a pass stands beside one setting only, or it would count twice.
    #[test]
    fn a_pass_belongs_to_one_setting_whatever_is_on() {
        let mut app = App::new();
        settings(&mut app);
        let effects = effects();
        let mut settings = app.world_mut().resource_mut::<Settings>();
        let passes = |settings: &Settings| -> Vec<&str> {
            let all = effects.iter().filter_map(|one| (one.passes)(settings));
            all.flatten().copied().collect()
        };
        assert_eq!(passes(&settings), Vec::<&str>::new());
        let word = |word: &str| SettingValue::Text(word.to_owned());
        for (name, value) in [
            (BLOOM.name(), word(ENHANCED)),
            (AUTO_EXPOSURE.name(), SettingValue::Bool(true)),
            (TONE_MAPPING.name(), word(FILMIC)),
            (DITHERING.name(), SettingValue::Bool(true)),
            (BRIGHTNESS.name(), SettingValue::Integer(-5)),
            (CONTRAST.name(), SettingValue::Integer(-5)),
            (SATURATION.name(), SettingValue::Integer(-5)),
            (COLOUR_TEMPERATURE.name(), SettingValue::Integer(-5)),
        ] {
            settings.set(name, value).unwrap();
            let passes = passes(&settings);
            let each: BTreeSet<_> = passes.iter().collect();
            assert_eq!(each.len(), passes.len(), "{passes:?}");
        }
        assert_eq!(
            passes(&settings),
            [
                "bloom",
                "auto_exposure",
                passes::FILM,
                passes::DITHER,
                BEVYS
            ]
        );
    }

    /// The tones are no addition, because their first word is a way to do it and not `off`. So it is looked at here.
    #[test]
    fn a_new_player_has_the_tones_of_the_original() {
        let mut app = App::new();
        settings(&mut app);
        let settings = app.world().resource::<Settings>();
        assert_eq!(settings.get(TONE_MAPPING), ORIGINAL);
    }
}
