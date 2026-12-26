// SPDX-License-Identifier: GPL-3.0-only

//! What a kind of water is for the graphics card.

use bevy::asset::RenderAssetUsages;
use bevy::render::storage::ShaderBuffer;
use nvengine_render::place::{WaterFog, WaterLook};

/// The numbers of `Water` in `water.wesl`, in the same order.
fn numbers(look: &WaterLook) -> [[f32; 4]; 5] {
    let WaterLook {
        shallow,
        deep,
        mirror,
        opacity,
        mirrored,
        mirrored_from_side,
        sun,
        fog_above,
        fog_below,
        ..
    } = look;
    let fog = |fog: &WaterFog, more| [fog.near, fog.far, fog.amount, more];
    [
        shallow.extend(*opacity).into(),
        deep.extend(*sun).into(),
        mirror.extend(*mirrored).into(),
        fog(fog_above, *mirrored_from_side),
        fog(fog_below, 0.0),
    ]
}

/// The same as a buffer that a shader reads.
pub fn buffer(look: &WaterLook) -> ShaderBuffer {
    ShaderBuffer::new(numbers(look).to_vec(), RenderAssetUsages::default())
}
