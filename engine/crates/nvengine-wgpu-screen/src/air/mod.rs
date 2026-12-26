// SPDX-License-Identifier: GPL-3.0-only

//! Light that is seen in the air: god rays around the sun.
//!
//! - **God rays** are a pass of ours over the finished picture (`rays.rs`). They need the depths and nothing else, so they cost
//!   little, and they are only there while the sun or the moon is in the picture or close beside it.
//!
//! They need the real sky. The plain one has no sun that could be seen.

mod rays;

use bevy::app::App;
use nvengine_looks::{Line, add_line};
use nvengine_settings::{SettingDef, SettingKey, SettingValue, Settings, declare};
use nvengine_wgpu_seam::CameraNeeds;

use crate::Effect;

/// How strong the god rays are, from 0 to 100.
pub const GOD_RAYS: SettingKey<i64> = SettingKey::new("graphics.god-rays");

/// The switch of the real sky. It is that of `nvengine-sky`, of which this crate knows nothing but the scene.
const REAL_SKY: &str = "sky.real";

/// The setting, its line for the looks, and the effect.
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
        ]
        .map(SettingDef::graphics_addition),
    );
    add_line(app, Line::of(GOD_RAYS).beautiful([60; 4]));
    rays::add(app);
    vec![Effect {
        switch: GOD_RAYS.name(),
        passes: |settings| (strength(settings) > 0.0).then_some(&[rays::PASS]),
        needs: CameraNeeds {
            depths: true,
            ..CameraNeeds::default()
        },
    }]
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

/// Whether the player has the real sky on. A program without that setting has no other one to choose.
fn has_real_sky(settings: &Settings) -> bool {
    settings.value(REAL_SKY) != Some(&SettingValue::Bool(false))
}

#[cfg(test)]
mod tests;
