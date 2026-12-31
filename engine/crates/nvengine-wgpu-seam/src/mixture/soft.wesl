// SPDX-License-Identifier: GPL-3.0-only
//
// How smoke ends where something goes through it.
//
// It is drawn on flat cards and squares. Where one of them goes into the ground or a wall it would end in a straight line. So it gets
// thinner, the nearer that is what hides it. The game has nothing like it, and `ViewValues::soft` says whether the player wants it.

import bevy_pbr::{prepass::utils::prepass_depth, render::mesh_view_bindings::view};
import nvengine_wgpu_seam::place::ViewValues;

/// How much is left of a pixel of smoke, from 0 to 1. It gets thinner from `over` metres before what hides it.
fn soft(position: vec4<f32>, over: f32, values: ViewValues) -> f32 {
    @if(DEPTH_PREPASS) {
        if values.before.w != 0.0 {
            // A depth is the distance at which the picture begins, divided by that of the pixel.
            let near = view.clip_from_view[3][2];
            let behind = near / max(prepass_depth(position, 0u), 1.0e-6);
            return smoothstep(0.0, over, behind - near / position.z);
        }
    }
    return 1.0;
}
