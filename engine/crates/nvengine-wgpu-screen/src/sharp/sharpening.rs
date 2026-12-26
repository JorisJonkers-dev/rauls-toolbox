// SPDX-License-Identifier: GPL-3.0-only

//! A picture that was smoothed or scaled up is made crisp again, with the contrast adaptive sharpening of Bevy. It does less where
//! the difference to the pixels around is large already.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use bevy::anti_alias::contrast_adaptive_sharpening::{CasPlugin, ContrastAdaptiveSharpening};
use bevy::app::{App, Update};
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Query, Res};
use nvengine_looks::{Line, add_line};
use nvengine_settings::{SettingDef, SettingKey, Settings, declare};
use nvengine_wgpu_seam::{CameraNeeds, PartSystems, SceneCamera};

use crate::Effect;

/// How strong it is, in percent.
const SHARPENING: SettingKey<i64> = SettingKey::new("graphics.sharpening");

pub fn add(app: &mut App) -> Effect {
    let about = "Makes the picture crisp again after anti-aliasing or a lower render scale. Too much of it puts light lines \
                 around things.";
    let def = SettingDef::number(SHARPENING, "Sharpening", about, 0..=100, 0);
    declare(app, [def.graphics_addition()]);
    add_line(app, Line::of(SHARPENING).beautiful([30; 4]));
    if !app.is_plugin_added::<CasPlugin>() {
        app.add_plugins(CasPlugin);
    }
    app.add_systems(Update, sharpen.in_set(PartSystems));
    Effect {
        switch: SHARPENING.name(),
        passes: |settings| {
            let is_on = settings.get(SHARPENING) > 0;
            is_on.then_some(&["contrast_adaptive_sharpening"])
        },
        needs: CameraNeeds::default(),
    }
}

type Cameras<'w, 's> =
    Query<'w, 's, (Entity, Option<&'static ContrastAdaptiveSharpening>), With<SceneCamera>>;

fn sharpen(mut commands: Commands<'_, '_>, cameras: Cameras<'_, '_>, settings: Res<'_, Settings>) {
    let percent = u8::try_from(settings.get(SHARPENING)).unwrap_or(0);
    let strength = f32::from(percent) / 100.0;
    for (camera, now) in &cameras {
        let now = now.map_or(0.0, |now| now.sharpening_strength);
        if now.to_bits() == strength.to_bits() {
            continue;
        }
        let mut camera = commands.entity(camera);
        if percent == 0 {
            camera.remove::<ContrastAdaptiveSharpening>();
        } else {
            camera.insert(ContrastAdaptiveSharpening {
                enabled: true,
                sharpening_strength: strength,
                denoise: false,
            });
        }
    }
}
