// SPDX-License-Identifier: GPL-3.0-only
//
// The movement of what is behind everything, such as the sky: it is so far away that only the turn of the camera moves it.
//
// The first number of a target is free here, because Bevy's pass has the normals there and keeps what they are.

import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;
import bevy_render::view::View;

/// Those of the last picture. The order is that of `PreviousViewData` of Bevy.
struct LastView {
    view_from_world: mat4x4<f32>,
    clip_from_world: mat4x4<f32>,
    unjittered_clip_from_world: mat4x4<f32>,
    clip_from_view: mat4x4<f32>,
    world_from_clip: mat4x4<f32>,
    view_from_clip: mat4x4<f32>,
}

@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var<uniform> last: LastView;

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(1) vec2<f32> {
    // At the depth of nothing this is no place but a direction.
    let direction = view.world_from_clip * vec4(in.uv.x * 2.0 - 1.0, 1.0 - in.uv.y * 2.0, 0.0, 1.0);
    let here = view.unjittered_clip_from_world * direction;
    let there = last.unjittered_clip_from_world * direction;
    // What was behind the camera is far outside of the last picture.
    return (here.xy / here.w - there.xy / max(there.w, 1.0e-3)) * vec2(0.5, -0.5);
}
