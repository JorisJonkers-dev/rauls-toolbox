// SPDX-License-Identifier: GPL-3.0-only
//
// The colours of the ground: a texture over the whole quarter, and up to eight on it, each mixed with
// what is below it by its opacity at that place. The names are those of `Cover` in `ground.rs`.
//
// The light, the shadows and the fog are those of `surface.wesl`.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::view,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::main_pass_post_lighting_processing,
};
import nvengine_wgpu_seam::{light::lit, place::{ViewValues, in_place}};

/// It is the one with which every texture of the ground is read.
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var tiles: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var base: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var layer_0: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var layer_1: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var layer_2: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(105) var layer_3: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(106) var layer_4: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(107) var layer_5: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(108) var layer_6: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(109) var layer_7: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(110) var opacity_0: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(111) var points: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(112) var opacity_4: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(114) var<storage> values: ViewValues;

/// How often a texture is there along a side, and the points along it.
const TIMES: f32 = 8.0;
const SIDE: f32 = 17.0;

/// Where a texture is read, and how much that place changes from one pixel to the next. The second is
/// worked out before anything is decided for a pixel, because its neighbours are needed for it.
struct Place {
    uv: vec2<f32>,
    across: vec2<f32>,
    down: vec2<f32>,
}

/// Lays a texture on what is there. One that covers nothing here is not read.
fn on(below: vec3<f32>, layer: texture_2d<f32>, opacity: f32, place: Place) -> vec3<f32> {
    if opacity <= 0.0 {
        return below;
    }
    let colour = textureSampleGrad(layer, tiles, place.uv, place.across, place.down).rgb;
    return mix(below, colour, opacity);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);

    let place = Place(in.uv, dpdx(in.uv), dpdy(in.uv));
    // The first row of points is the southmost, and the middle of a pixel is where its point is.
    let point = vec2(in.uv.x, TIMES - in.uv.y) / TIMES;
    let at = (point * (SIDE - 1.0) + 0.5) / SIDE;
    let first = textureSampleLevel(opacity_0, points, at, 0.0);
    let last = textureSampleLevel(opacity_4, points, at, 0.0);

    var colour = textureSample(base, tiles, in.uv).rgb;
    colour = on(colour, layer_0, first.r, place);
    colour = on(colour, layer_1, first.g, place);
    colour = on(colour, layer_2, first.b, place);
    colour = on(colour, layer_3, first.a, place);
    colour = on(colour, layer_4, last.r, place);
    colour = on(colour, layer_5, last.g, place);
    colour = on(colour, layer_6, last.b, place);
    colour = on(colour, layer_7, last.a, place);
    // The colour of the points is there already.
    pbr_input.material.base_color = vec4(pbr_input.material.base_color.rgb * colour, 1.0);

    var out: FragmentOutput;
    let seen = in_place(lit(pbr_input), view.world_position, values);
    out.color = main_pass_post_lighting_processing(pbr_input, vec4(seen, 1.0));
    return out;
}
