// SPDX-License-Identifier: GPL-3.0-only
//
// The ground: a texture over the whole quarter, and up to eight on it, each mixed with what is below it by its opacity at
// that place. A texture has colours, and it can have directions with a gloss. The names are those of `Cover` in `ground.rs`.
//
// A quarter whose textures have no directions is drawn without `DIRECTIONS`. Then nothing here knows of them.
//
// The light, the shadows and the fog are those of `surface.wesl`. With `PREPASS_PIPELINE` this draws the picture of the normals
// instead, so the ground faces there where it does in the light.

@if(PREPASS_PIPELINE)
import bevy_pbr::prepass::io::{FragmentOutput, VertexOutput};
@if(!PREPASS_PIPELINE)
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::view,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::main_pass_post_lighting_processing,
};
import nvengine_wgpu_seam::{
    gloss::{reflectance_of, roughness_of}, light::lit, numbers::by_power, own_light::mark_of_lamps,
    place::{ViewValues, in_place}, roofs::{Roofs, around, open_sky}, surface::bumps::way_of,
    wet::{ABOVE, mirrors_the_sky, wetted},
};
@if(PREPASS_PIPELINE)
import nvengine_wgpu_seam::normals::stored::to_picture;
@if(MOTION_VECTOR_PREPASS)
import nvengine_wgpu_seam::movement::corners::moved;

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
@group(constants::MATERIAL_BIND_GROUP) @binding(115) var<uniform> shines: Shines;
@group(constants::MATERIAL_BIND_GROUP) @binding(116) var base_way: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(117) var way_0: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(118) var way_1: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(119) var way_2: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(120) var way_3: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(121) var way_4: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(122) var way_5: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(123) var way_6: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(124) var way_7: texture_2d<f32>;
@if(!PREPASS_PIPELINE)
@group(constants::MATERIAL_BIND_GROUP) @binding(125) var<storage> roofs: Roofs;

/// For the first texture and the eight on it: 1 if it has directions, 1 if they have a gloss, and the exponent of the shine.
/// `strength` is 1 when the ground may shine at all, and 0 when it is as dull as in the game.
struct Shines {
    each: array<vec4<f32>, 9>,
    strength: f32,
}

@if(!PREPASS_PIPELINE)
/// How much of the sky is open over a pixel: `roofs.wesl`.
fn open_above(place: vec3<f32>) -> f32 {
    let near = around(place.xz, roofs.square);
    let n = near.points;
    let tops = vec4(roofs.heights[n.x], roofs.heights[n.y], roofs.heights[n.z], roofs.heights[n.w]);
    return open_sky(near, tops, place.y + ABOVE);
}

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

/// Where a spot faces and how it shines. The direction is seen from the ground: red, green and blue of a file.
struct Shape {
    way: vec3<f32>,
    gloss: f32,
    roughness: f32,
}

/// The shape of a texture. One without directions is as flat and as dull as the ground without textures.
///
/// The gloss is the alpha of the directions: claim C17 of `specs/nif/surfaces.md`, `[documented]`.
fn shape(number: u32, ways: texture_2d<f32>, place: Place) -> Shape {
    let shine = shines.each[number];
    if shine.x == 0.0 {
        return Shape(vec3(0.0, 0.0, 1.0), 0.0, 1.0);
    }
    let read = textureSampleGrad(ways, tiles, place.uv, place.across, place.down);
    let strength = shine.y * shines.strength;
    return Shape(way_of(read.rgb), read.a * strength, mix(1.0, roughness_of(shine.z), strength));
}

/// Lays the shape of a texture on what is there, as [`on`] does it with its colour.
fn shape_on(below: Shape, number: u32, ways: texture_2d<f32>, opacity: f32, place: Place) -> Shape {
    if opacity <= 0.0 {
        return below;
    }
    let above = shape(number, ways, place);
    return Shape(
        mix(below.way, above.way, opacity),
        mix(below.gloss, above.gloss, opacity),
        mix(below.roughness, above.roughness, opacity),
    );
}

/// The direction of a spot in the world, where the ground faces `up`.
///
/// The first number of a place in the texture grows to the east and the second one to the south. What of a texture goes with
/// which of them is `way_of`.
fn in_world(way: vec3<f32>, up: vec3<f32>) -> vec3<f32> {
    // East along the ground. On a wall that faces east or west that is down or up.
    let along = vec3(1.0, 0.0, 0.0) - up * up.x;
    let east = normalize(select(along, vec3(0.0, -up.x, 0.0), abs(up.x) > 0.9999));
    let south = cross(east, up);
    // No spot faces into the ground, whatever a damaged file says or two textures that are mixed.
    return normalize(way.x * east + way.y * south + max(way.z, 0.01) * up);
}

/// Where the points of the quarter are in the textures of the opacities.
fn among_points(uv: vec2<f32>) -> vec2<f32> {
    // The first row of points is the southmost, and the middle of a pixel is where its point is.
    let point = vec2(uv.x, TIMES - uv.y) / TIMES;
    return (point * (SIDE - 1.0) + 0.5) / SIDE;
}

/// The shape of all textures on each other. The opacities are those of the first four and of the last four on the quarter.
fn mixed_shape(place: Place, first: vec4<f32>, last: vec4<f32>) -> Shape {
    var mixed = shape(0u, base_way, place);
    mixed = shape_on(mixed, 1u, way_0, first.r, place);
    mixed = shape_on(mixed, 2u, way_1, first.g, place);
    mixed = shape_on(mixed, 3u, way_2, first.b, place);
    mixed = shape_on(mixed, 4u, way_3, first.a, place);
    mixed = shape_on(mixed, 5u, way_4, last.r, place);
    mixed = shape_on(mixed, 6u, way_5, last.g, place);
    mixed = shape_on(mixed, 7u, way_6, last.b, place);
    return shape_on(mixed, 8u, way_7, last.a, place);
}

@if(PREPASS_PIPELINE)
@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    let place = Place(in.uv, dpdx(in.uv), dpdy(in.uv));
    let at = among_points(in.uv);
    let first = textureSampleLevel(opacity_0, points, at, 0.0);
    let last = textureSampleLevel(opacity_4, points, at, 0.0);

    var out: FragmentOutput;
    out.normal = to_picture(in_world(mixed_shape(place, first, last).way, normalize(in.world_normal)));
    @if(MOTION_VECTOR_PREPASS)
    out.motion_vector = moved(in.world_position.xyz, in.previous_world_position.xyz);
    return out;
}

@if(!PREPASS_PIPELINE)
@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);

    let place = Place(in.uv, dpdx(in.uv), dpdy(in.uv));
    let at = among_points(in.uv);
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
    // The colour of the points is there already, as a power.
    pbr_input.material.base_color = vec4(pbr_input.material.base_color.rgb * by_power(colour), 1.0);

    @if(DIRECTIONS) {
        let mixed = mixed_shape(place, first, last);
        pbr_input.N = in_world(mixed.way, pbr_input.N);
        pbr_input.material.reflectance = vec3(reflectance_of(mixed.gloss));
        pbr_input.material.perceptual_roughness = mixed.roughness;
    }

    var water = 0.0;
    if values.weather.x > 0.0 {
        water = wetted(&pbr_input, values.weather.x * open_above(in.world_position.xyz));
    }

    var out: FragmentOutput;
    let pixel = mirrors_the_sky(lit(pbr_input, values), pbr_input, water, values);
    let seen = in_place(pixel, view.world_position, values);
    out.color = main_pass_post_lighting_processing(pbr_input, vec4(seen, 1.0 - mark_of_lamps(pixel, view.world_position, values)));
    return out;
}
