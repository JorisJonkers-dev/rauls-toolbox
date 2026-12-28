// SPDX-License-Identifier: GPL-3.0-only
//
// Light in the air right before the eye: `Beams` of `beams.rs`.
//
// It is a stack of sheets. From within it one would look through all of them at once, and see a veil with straight edges.

import bevy_pbr::render::mesh_view_bindings::view;
import nvengine_wgpu_seam::place::ViewValues;

/// How much is seen of a pixel of such a sheet, from 0 to 1.
fn before_the_eye(position: vec4<f32>, values: ViewValues) -> f32 {
    if values.weather.w == 0.0 {
        return 1.0;
    }
    // A depth is the distance at which the picture begins, divided by that of the pixel.
    return smoothstep(values.weather.z, values.weather.w, view.clip_from_view[3][2] / position.z);
}
