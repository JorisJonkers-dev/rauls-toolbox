// SPDX-License-Identifier: GPL-3.0-only

//! The eye: what becomes of the light of the picture before it is on a screen.
//!
//! All numbers are at the top of `values.rs` and of the shaders.

mod camera;
mod passes;
mod values;

use bevy::app::{App, Update};
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::post_process::auto_exposure::AutoExposurePlugin;
use bevy::post_process::bloom::BloomPlugin;
use nvengine_looks::{Line, add_line};
use nvengine_settings::{SettingDef, SettingKey, declare};
use nvengine_wgpu_seam::{CameraNeeds, PartSystems};

use crate::Effect;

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

const OFF: &str = "off";
const ORIGINAL: &str = "original";
const ENHANCED: &str = "enhanced";
const FILMIC: &str = "filmic";

/// Every effect here works with colours that are brighter than white, and finer than a screen shows them.
const NEEDS: CameraNeeds = CameraNeeds {
    depths: false,
    brighter_than_white: true,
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
    settings(app);
    app.add_systems(Update, camera::equip.in_set(PartSystems));
    effects()
}

/// What each setting switches.
fn effects() -> Vec<Effect> {
    vec![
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
                settings
                    .get(AUTO_EXPOSURE)
                    .then_some(&["auto_exposure", BEVYS])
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
    ]
}

/// Bevy's step for the exposure and the colours, by the name under which it is timed.
const BEVYS: &str = "tonemapping";

/// Declares the settings, each with its line for the looks where it has one.
fn settings(app: &mut App) {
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
        ],
    );
    add_line(app, Line::of(BLOOM).beautiful([ENHANCED; 4]));
    add_line(app, Line::of(AUTO_EXPOSURE).beautiful([true; 4]));
    add_line(app, Line::of(TONE_MAPPING).beautiful([FILMIC; 4]));
    add_line(app, Line::of(DITHERING).beautiful([true; 4]));
}

#[cfg(test)]
mod tests {
    use nvengine_settings::Settings;

    use super::*;

    /// The tones are no addition, because their first word is a way to do it and not `off`. So it is looked at here.
    #[test]
    fn a_new_player_has_the_tones_of_the_original() {
        let mut app = App::new();
        settings(&mut app);
        let settings = app.world().resource::<Settings>();
        assert_eq!(settings.get(TONE_MAPPING), ORIGINAL);
    }
}
