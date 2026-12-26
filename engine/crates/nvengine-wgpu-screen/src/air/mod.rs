// SPDX-License-Identifier: GPL-3.0-only

//! Light that is seen in the air: god rays around the sun, and beams in dust and fog.
//!
//! - **God rays** are a pass of ours over the finished picture (`rays.rs`). They need the depths and nothing else, so they cost
//!   little, and they are only there while the sun or the moon is in the picture or close beside it.
//! - **Volumetric lighting** is Bevy's: it goes through a [`FogBox`] step by step and asks the shadows of the sun at each of
//!   them (`fog.rs`). So a beam ends where the shadow of a wall begins, also when the sun is behind the camera.
//!
//! Both need the real sky. The plain one has no sun that could be seen, and its light throws no shadows.

mod fog;
mod rays;

use bevy::app::App;
use nvengine_looks::{Line, add_line};
use nvengine_settings::{SettingDef, SettingKey, SettingValue, Settings, declare};
use nvengine_wgpu_seam::CameraNeeds;

pub use fog::FogBox;

use crate::Effect;

/// How strong the god rays are, from 0 to 100.
pub const GOD_RAYS: SettingKey<i64> = SettingKey::new("graphics.god-rays");

/// Whether light is seen in dust and fog, and how finely: one of the words of [`STEPS`].
pub const VOLUMETRIC_LIGHTING: SettingKey<String> = SettingKey::new("graphics.volumetric-lighting");

/// At how many places on its way through a box of fog the light of a pixel is looked at.
pub const STEPS: [(&str, Option<u32>); 3] =
    [("off", None), ("high", Some(32)), ("ultra", Some(64))];

/// The switch of the real sky. It is that of `nvengine-sky`, of which this crate knows nothing but the scene.
const REAL_SKY: &str = "sky.real";

/// How many percent of the pixels of the window the world is drawn with along each side, as `sharp` has it.
const RENDER_SCALE: &str = "graphics.render-scale";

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
                "Beams of light in dust and fog, such as those through a door. They need the real sky, because without its shadows nothing says where a beam ends, and a render scale of 100 percent. Ultra is finer than high.",
                &STEPS.map(|(word, _)| word),
                STEPS[0].0,
            ),
        ]
        .map(SettingDef::graphics_addition),
    );
    add_line(app, Line::of(GOD_RAYS).beautiful([60; 4]));
    let [off, high, ultra] = STEPS.map(|(word, _)| word);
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
            passes: |settings| steps(settings).is_some().then_some(&[fog::PASS]),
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

/// The steps through fog, or nothing when no light is seen in it. Under the plain sky there is none.
///
/// While the world has fewer pixels than the picture there is none either: Bevy's pass looks for the depths where the picture has
/// them, so its walls would stand in the wrong places.
fn steps(settings: &Settings) -> Option<u32> {
    let word = settings.get(VOLUMETRIC_LIGHTING);
    let (_, steps) = STEPS.into_iter().find(|(name, _)| *name == word)?;
    steps.filter(|_| has_real_sky(settings) && !is_scaled_up(settings))
}

/// Whether the player has the real sky on. A program without that setting has no other one to choose.
fn has_real_sky(settings: &Settings) -> bool {
    settings.value(REAL_SKY) != Some(&SettingValue::Bool(false))
}

/// Whether the world is drawn smaller than the picture. Without that setting it never is.
fn is_scaled_up(settings: &Settings) -> bool {
    matches!(settings.value(RENDER_SCALE), Some(SettingValue::Integer(percent)) if *percent < 100)
}

#[cfg(test)]
mod tests;
