// SPDX-License-Identifier: GPL-3.0-only
//
// What the far land looks like: its picture in the light of the sun, behind the fog of the place.

import bevy_pbr::render::mesh_view_bindings::{lights, view};
import bevy_render::maths::PI;
import nvengine_wgpu_far::look::{Corner, Passed, colour_of, faces, leave_out, passed, values_of};
import nvengine_wgpu_seam::{
    light::{BY_NUMBERS, number_of, on_white, with_sun}, numbers::by_power, place::{Pixel, ViewValues, in_place},
};

@vertex
fn vertex(corner: Corner) -> Passed {
    return passed(corner, corner.instance);
}

@fragment
fn fragment(in: Passed) -> @location(0) vec4<f32> {
    let values = values_of(in.instance);
    let colour = colour_of(in, view.mip_bias);
    let normal = faces(in, view.mip_bias);
    leave_out(in, colour.a);
    let power = by_power(colour.rgb);
    let pixel = Pixel(power * of_suns(normal, values) * view.exposure, power, in.place, 0.0);
    return vec4(in_place(pixel, view.world_position, values), 1.0);
}

/// The light of the sun or of the moon on a white surface that faces there. It is that of `light.wesl` of the seam for
/// something without gloss. No lamp reaches as far as this, and no shadow is drawn there.
fn of_suns(normal: vec3<f32>, values: ViewValues) -> vec3<f32> {
    var white = vec3(0.0);
    if values.wind.z == BY_NUMBERS {
        white = number_of(values.around.rgb);
    }
    for (var id = 0u; id < lights.n_directional_lights; id++) {
        let sun = &lights.directional_lights[id];
        let reaches = saturate(dot(normal, (*sun).direction_to_light.xyz));
        white = with_sun(white, (*sun).color.rgb / PI, reaches, values);
    }
    return on_white(white, vec3(0.0), values);
}
