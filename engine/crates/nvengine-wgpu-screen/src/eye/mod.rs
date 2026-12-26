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
use nvengine_looks::{Line, add_line};
use nvengine_settings::{SettingDef, SettingKey, declare};
use nvengine_wgpu_seam::{CameraNeeds, PartSystems};

use crate::Effect;

/// Whether the eye adapts to dark and bright places.
pub const AUTO_EXPOSURE: SettingKey<bool> = SettingKey::new("graphics.auto-exposure");
/// What becomes of colours that are brighter than a screen can show.
pub const TONE_MAPPING: SettingKey<String> = SettingKey::new("graphics.tone-mapping");

const ORIGINAL: &str = "original";
const FILMIC: &str = "filmic";

/// Every effect here works with colours that are brighter than white, and finer than a screen shows them.
const NEEDS: CameraNeeds = CameraNeeds {
    depths: false,
    brighter_than_white: true,
};

/// Adds the settings, what the looks make of them, and what draws them.
pub fn register(app: &mut App) -> Vec<Effect> {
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
    ]
}

/// Bevy's step for the exposure and the colours, by the name under which it is timed.
const BEVYS: &str = "tonemapping";

/// Declares the settings, each with its line for the looks where it has one.
fn settings(app: &mut App) {
    declare(
        app,
        [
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
        ],
    );
    add_line(app, Line::of(AUTO_EXPOSURE).beautiful([true; 4]));
    add_line(app, Line::of(TONE_MAPPING).beautiful([FILMIC; 4]));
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
