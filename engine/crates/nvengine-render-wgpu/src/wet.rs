// SPDX-License-Identifier: GPL-3.0-only

//! What rain makes wet, and the roofs under which it does not.
//!
//! The shaders of the ground and of things do the rest: `nvengine_wgpu_seam::wet`.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use bevy::app::{App, Update};
use bevy::ecs::change_detection::DetectChangesMut;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Res, ResMut};
use nvengine_looks::{Line, add_line};
use nvengine_settings::{SettingDef, SettingKey, Settings, declare};
use nvengine_wgpu_seam::{PartSystems, RoofValues, ViewValues};

use crate::backend::{Inbox, WgpuBackend};
use crate::light;
use crate::sky::RAIN_AND_SNOW;

/// Whether the rain makes the ground wet.
pub const WET_SURFACES: SettingKey<bool> = SettingKey::new("graphics.wet-surfaces");

/// Where the news of a frame are.
#[derive(Resource)]
// state: presentation
struct Rain(Inbox);

/// Adds the setting and the system that says how wet the ground is.
pub fn add(app: &mut App, backend: &WgpuBackend) {
    declare(app, [def()]);
    add_line(app, Line::of(WET_SURFACES).beautiful([true; 4]));
    app.insert_resource(Rain(backend.inbox()))
        .add_systems(Update, tell.after(light::share).before(PartSystems));
}

fn def() -> SettingDef {
    let about = "Rain makes the ground and things darker, and they shine, with water in the hollows. They get wet and dry \
                 slowly, and under a roof they stay dry. The original game has nothing like it.";
    SettingDef::switch(WET_SURFACES, "Wet ground", about, false).graphics_addition()
}

/// Says how wet the ground is, and which roofs there are as long as somebody asks for them.
fn tell(
    rain: Res<'_, Rain>,
    settings: Res<'_, Settings>,
    mut values: ResMut<'_, ViewValues>,
    mut roofs: ResMut<'_, RoofValues>,
) {
    let wets = settings.get(WET_SURFACES) && !values.is_a_room;
    let is_asked = wets || settings.get(RAIN_AND_SNOW);
    let (wet, now) = rain.0.with(|news| {
        let falls = news.falls.as_ref().filter(|_| is_asked);
        falls.map_or((0.0, None), |falls| (falls.wet, falls.roofs.clone()))
    });
    if wets && wet > 0.0 {
        values.wet = wet;
    }
    roofs.set_if_neq(RoofValues(now));
}
