// SPDX-License-Identifier: GPL-3.0-only
//
// A pane over the whole picture that shows the normals or the movement as colours. The numbers are those of `Pane` in `pane.rs`.

@if(NORMAL_PREPASS)
import bevy_pbr::render::mesh_view_bindings::normal_prepass_texture;
@if(MOTION_VECTOR_PREPASS)
import bevy_pbr::prepass::utils::prepass_motion_vector;
@if(NORMAL_PREPASS)
import nvengine_wgpu_seam::normals::stored::from_picture;

/// How far the movement goes that is as bright as it gets, or 0 for the normals. The others are free.
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> reach: vec4<f32>;

@vertex
fn vertex(@location(0) corner: vec3<f32>) -> @builtin(position) vec4<f32> {
    @if(TRIAL_MIDDLE)
    return vec4(corner.xy, 0.5, 1.0);
    @else
    return vec4(corner.xy, 1.0, 1.0);
}

/// The colour that a screen shows with these numbers from 0 to 1.
fn as_shown(numbers: vec3<f32>) -> vec4<f32> {
    let low = numbers / 12.92;
    let high = pow((numbers + 0.055) / 1.055, vec3(2.4));
    return vec4(select(high, low, numbers <= vec3(0.04045)), 1.0);
}

/// It is drawn for each sample of a pixel, so a pixel has the middle of what its samples have.
@fragment
fn fragment(@builtin(position) at: vec4<f32>, @if(!TRIAL_NO_INDEX) @builtin(sample_index) number: u32) -> @location(0) vec4<f32> {
    @if(TRIAL_NO_INDEX)
    let number = 0u;
    @if(TRIAL_PLAIN) {
        if reach.w > -1.0 {
            return vec4(0.2, 0.4, 0.6, 1.0);
        }
    }
    @if(MOTION_VECTOR_PREPASS) {
        if reach.x > 0.0 {
            let movement = prepass_motion_vector(at, number) / reach.x;
            return as_shown(vec3(saturate(movement * 0.5 + 0.5), 0.0));
        }
    }
    @if(NORMAL_PREPASS) {
        if reach.x == 0.0 {
            @if(MULTISAMPLED)
            let stored = textureLoad(normal_prepass_texture, vec2<i32>(at.xy), i32(number));
            @else
            let stored = textureLoad(normal_prepass_texture, vec2<i32>(at.xy), 0);
            return as_shown(from_picture(stored) * 0.5 + 0.5);
        }
    }
    // The camera does not have it yet.
    return vec4(0.0, 0.0, 0.0, 1.0);
}
