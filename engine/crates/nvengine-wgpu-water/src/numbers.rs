// SPDX-License-Identifier: GPL-3.0-only

//! What a kind of water is for the graphics card.

use std::time::Duration;

use bevy::asset::RenderAssetUsages;
use bevy::render::storage::ShaderBuffer;
use nvengine_render::place::{WaterFog, WaterLook};

use crate::waves;

/// The numbers of `Water` in `water.wesl`, in the same order.
fn numbers(look: &WaterLook, time: Duration) -> Vec<[f32; 4]> {
    let WaterLook {
        shallow,
        deep,
        mirror,
        image,
        opacity,
        mirrored,
        mirrored_from_side,
        sun,
        fog_above,
        fog_below,
        waves,
        ..
    } = look;
    let fog = |fog: &WaterFog, more| [fog.near, fog.far, fog.amount, more];
    let colours = [
        shallow.extend(*opacity).into(),
        deep.extend(*sun).into(),
        mirror.extend(*mirrored).into(),
        fog(fog_above, *mirrored_from_side),
        fog(fog_below, *image),
    ];
    let waves = waves.iter().flat_map(|wave| waves::numbers(wave, time));
    colours.into_iter().chain(waves).collect()
}

/// The same as a buffer that a shader reads.
pub fn buffer(look: &WaterLook, time: Duration) -> ShaderBuffer {
    ShaderBuffer::new(numbers(look, time), RenderAssetUsages::default())
}
