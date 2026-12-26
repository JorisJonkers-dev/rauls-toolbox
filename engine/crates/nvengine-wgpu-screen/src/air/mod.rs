// SPDX-License-Identifier: GPL-3.0-only

//! Light that is seen in the air: god rays around the sun, and beams in dust and fog.
//!
//! - **God rays** are a pass of ours over the finished picture (`rays.rs`). They need the depths and nothing else, so they cost
//!   little, and they are only there while the sun or the moon is in the picture or close beside it.
//! - **Volumetric lighting** asks the shadows of the sun in a grid of cells in front of the camera, wherever there is a [`FogBox`]
//!   (`fog.rs`). So a beam ends where the shadow of a wall begins, also when the sun is behind the camera.
//!
//! Both need the real sky. The plain one has no sun that could be seen, and its light throws no shadows.

mod fog;
mod rays;

use bevy::app::App;
use nvengine_looks::{Line, add_line};
use nvengine_settings::{SettingDef, SettingKey, SettingValue, Settings, declare};
use nvengine_wgpu_seam::CameraNeeds;

pub use fog::{Fineness, FogBox};

use crate::Effect;

/// How strong the god rays are, from 0 to 100.
pub const GOD_RAYS: SettingKey<i64> = SettingKey::new("graphics.god-rays");

/// Whether light is seen in dust and fog, and how finely: one of the words of [`FINENESS`].
pub const VOLUMETRIC_LIGHTING: SettingKey<String> = SettingKey::new("graphics.volumetric-lighting");

/// The words of the setting, each with its grid. The times and the errors of these are those that the example `light_in_fog` says.
const FINENESS: [(&str, Option<Fineness>); 3] = [
    ("off", None),
    ("high", Some(Fineness::Grid([320, 180, 64]))),
    ("ultra", Some(Fineness::Grid([384, 216, 96]))),
];

/// The switch of the real sky. It is that of `nvengine-sky`, of which this crate knows nothing but the scene.
const REAL_SKY: &str = "sky.real";

/// The settings, their lines for the looks, and the two effects.
pub fn register(app: &mut App) -> Vec<Effect> {
    declare(
        app,
        [
            SettingDef::number(
                GOD_RAYS,
                "God rays",
                "How strong the rays are that stand around a low sun or moon where a hill, a roof or a tree is in front of it. They need the real sky. 0 switches them off.",
                0..=100,
                0,
            ),
            SettingDef::choice(
                VOLUMETRIC_LIGHTING,
                "Volumetric lighting",
                "Beams of light in dust and fog, such as those through a door. They need the real sky, because without its shadows nothing says where a beam ends. Ultra is finer than high.",
                &FINENESS.map(|(word, _)| word),
                FINENESS[0].0,
            ),
        ]
        .map(SettingDef::graphics_addition),
    );
    add_line(app, Line::of(GOD_RAYS).beautiful([60; 4]));
    let [off, high, ultra] = FINENESS.map(|(word, _)| word);
    let line = Line::of(VOLUMETRIC_LIGHTING).beautiful([off, off, high, ultra]);
    add_line(app, line);
    rays::add(app);
    fog::add(app);
    vec![
        Effect {
            switch: GOD_RAYS.name(),
            passes: |settings| (strength(settings) > 0.0).then_some(&[rays::PASS]),
            needs: CameraNeeds {
                depths: true,
                ..CameraNeeds::default()
            },
        },
        Effect {
            switch: VOLUMETRIC_LIGHTING.name(),
            passes: |settings| fineness(settings).is_some().then_some(&[fog::PASS]),
            needs: CameraNeeds::default(),
        },
    ]
}

/// How strong the god rays are, from 0 to 1. Under the plain sky they are off.
fn strength(settings: &Settings) -> f32 {
    let percent = u8::try_from(settings.get(GOD_RAYS)).unwrap_or(0);
    if has_real_sky(settings) {
        f32::from(percent) / 100.0
    } else {
        0.0
    }
}

/// How finely light is seen in fog, or nothing when it is not. Under the plain sky it is not.
fn fineness(settings: &Settings) -> Option<Fineness> {
    let word = settings.get(VOLUMETRIC_LIGHTING);
    let (_, fineness) = FINENESS.into_iter().find(|(name, _)| *name == word)?;
    fineness.filter(|_| has_real_sky(settings))
}

/// Whether the player has the real sky on. A program without that setting has no other one to choose.
fn has_real_sky(settings: &Settings) -> bool {
    settings.value(REAL_SKY) != Some(&SettingValue::Bool(false))
}

#[cfg(test)]
mod tests;
