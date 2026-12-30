// SPDX-License-Identifier: GPL-3.0-only
//
// The ground: a texture over the whole quarter, and up to eight on it, each mixed with what is below it by its opacity at
// that place. A texture has colours, and it can have directions with a gloss. The names are those of `Cover` in `ground.rs`.
//
// A quarter whose textures have no directions is drawn without `DIRECTIONS`. Then nothing here knows of them.
//
// The light, the shadows and the fog are those of `surface.wesl`. With `PREPASS_PIPELINE` this draws the picture of the normals
// instead, so the ground faces there where it does in the light.
//
// With `BINDLESS` the textures of every quarter are in one list, and a quarter has the places of its own in it. So all of the
// ground is drawn at once.

@if(PREPASS_PIPELINE)
import bevy_pbr::prepass::io::{FragmentOutput, VertexOutput};
@if(BINDLESS)
import bevy_pbr::render::mesh_bindings::mesh;
@if(BINDLESS)
import bevy_render::bindless::{bindless_samplers_filtering, bindless_textures_2d_array};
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
@if(BINDLESS && !PREPASS_PIPELINE)
import nvengine_wgpu_seam::walls::of_material;
@if(PREPASS_PIPELINE)
import nvengine_wgpu_seam::normals::stored::to_picture;
@if(MOTION_VECTOR_PREPASS)
import nvengine_wgpu_seam::movement::corners::moved;

/// For the first texture and the eight on it: 1 if it has directions, 1 if they have a gloss, and the exponent of the shine.
/// `layers` has the layer of each texture on its page (`pages.rs`), by its number in `Cover` counted from 100. `strength` is 1 when
/// the ground may shine at all, and 0 when it is as dull as in the game.
struct Shines {
    each: array<vec4<f32>, 9>,
    layers: array<vec4<u32>, 7>,
    strength: f32,
}

@if(BINDLESS) {
/// Where the textures, the samplers and the values of a quarter are in the lists. Each stands here at its number in `Cover`, counted
/// from `FIRST`.
const FIRST: u32 = 58u;
@group(constants::MATERIAL_BIND_GROUP) @binding(127) var<storage> numbers: array<array<u32, 68>>;
@group(constants::MATERIAL_BIND_GROUP) @binding(128) var<storage> all_shines: array<Shines>;
@group(constants::MATERIAL_BIND_GROUP) @binding(129) var<storage> all_values: binding_array<ViewValues>;
@if(!PREPASS_PIPELINE)
@group(constants::MATERIAL_BIND_GROUP) @binding(130) var<storage> all_roofs: binding_array<Roofs>;
}
@else {
/// It is the one with which every texture of the ground is read.
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var tiles: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var base: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var layer_0: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var layer_1: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var layer_2: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(105) var layer_3: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(106) var layer_4: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(107) var layer_5: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(108) var layer_6: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(109) var layer_7: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(110) var opacity_0: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(111) var points: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(112) var opacity_4: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(114) var<storage> values: ViewValues;
@group(constants::MATERIAL_BIND_GROUP) @binding(115) var<uniform> shines: Shines;
@group(constants::MATERIAL_BIND_GROUP) @binding(116) var base_way: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(117) var way_0: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(118) var way_1: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(119) var way_2: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(120) var way_3: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(121) var way_4: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(122) var way_5: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(123) var way_6: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(124) var way_7: texture_2d_array<f32>;
@if(!PREPASS_PIPELINE)
@group(constants::MATERIAL_BIND_GROUP) @binding(125) var<storage> roofs: Roofs;
}

@if(!PREPASS_PIPELINE)
/// How much of the sky is open over a pixel: `roofs.wesl`.
fn open_above(material: u32, place: vec3<f32>) -> f32 {
    @if(BINDLESS) {
        let number = numbers[material][125u - FIRST];
        let near = around(place.xz, all_roofs[number].square);
        let n = near.points;
        let tops = vec4(
            all_roofs[number].heights[n.x],
            all_roofs[number].heights[n.y],
            all_roofs[number].heights[n.z],
            all_roofs[number].heights[n.w],
        );
        return open_sky(near, tops, place.y + ABOVE);
    }
    @else {
        let near = around(place.xz, roofs.square);
        let n = near.points;
        let tops = vec4(
            roofs.heights[n.x],
            roofs.heights[n.y],
            roofs.heights[n.z],
            roofs.heights[n.w],
        );
        return open_sky(near, tops, place.y + ABOVE);
    }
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

/// The numbers of the first texture, with its colours and with its directions. Those of the layers follow each.
const COLOURS: u32 = 101u;
const WAYS: u32 = 116u;

/// Which material this pixel has.
fn material_of(in: VertexOutput) -> u32 {
    @if(BINDLESS)
    return mesh[in.instance_index].material_and_lightmap_bind_group_slot & 0xffffu;
    @else
    return 0u;
}

/// The layer of a texture on its page, by its number.
fn layer_of(material: u32, number: u32) -> u32 {
    let at = number - 100u;
    @if(BINDLESS)
    return all_shines[numbers[material][115u - FIRST]].layers[at / 4u][at % 4u];
    @else
    return shines.layers[at / 4u][at % 4u];
}

@if(BINDLESS) {
/// A texture of the ground, by its number.
fn read(material: u32, number: u32, place: Place) -> vec4<f32> {
    let texture = numbers[material][number - FIRST];
    let tiles = numbers[material][100u - FIRST];
    return textureSampleGrad(bindless_textures_2d_array[texture], bindless_samplers_filtering[tiles], place.uv, layer_of(material, number), place.across, place.down);
}

/// The colours of the first texture, which is everywhere.
fn first_colours(material: u32, uv: vec2<f32>) -> vec3<f32> {
    let texture = numbers[material][101u - FIRST];
    let tiles = numbers[material][100u - FIRST];
    return textureSample(bindless_textures_2d_array[texture], bindless_samplers_filtering[tiles], uv, layer_of(material, COLOURS)).rgb;
}

/// How much each layer covers there: the first four, or the last four.
fn opacities(material: u32, number: u32, at: vec2<f32>) -> vec4<f32> {
    let texture = numbers[material][number - FIRST];
    let points = numbers[material][111u - FIRST];
    return textureSampleLevel(bindless_textures_2d_array[texture], bindless_samplers_filtering[points], at, layer_of(material, number), 0.0);
}

fn shine_of(material: u32, layer: u32) -> vec4<f32> {
    return all_shines[numbers[material][115u - FIRST]].each[layer];
}

fn strength_of(material: u32) -> f32 {
    return all_shines[numbers[material][115u - FIRST]].strength;
}
}
@else {
fn read(material: u32, number: u32, place: Place) -> vec4<f32> {
    let uv = place.uv;
    let across = place.across;
    let down = place.down;
    let layer = layer_of(material, number);
    switch number {
        case 102u: { return textureSampleGrad(layer_0, tiles, uv, layer, across, down); }
        case 103u: { return textureSampleGrad(layer_1, tiles, uv, layer, across, down); }
        case 104u: { return textureSampleGrad(layer_2, tiles, uv, layer, across, down); }
        case 105u: { return textureSampleGrad(layer_3, tiles, uv, layer, across, down); }
        case 106u: { return textureSampleGrad(layer_4, tiles, uv, layer, across, down); }
        case 107u: { return textureSampleGrad(layer_5, tiles, uv, layer, across, down); }
        case 108u: { return textureSampleGrad(layer_6, tiles, uv, layer, across, down); }
        case 109u: { return textureSampleGrad(layer_7, tiles, uv, layer, across, down); }
        case 116u: { return textureSampleGrad(base_way, tiles, uv, layer, across, down); }
        case 117u: { return textureSampleGrad(way_0, tiles, uv, layer, across, down); }
        case 118u: { return textureSampleGrad(way_1, tiles, uv, layer, across, down); }
        case 119u: { return textureSampleGrad(way_2, tiles, uv, layer, across, down); }
        case 120u: { return textureSampleGrad(way_3, tiles, uv, layer, across, down); }
        case 121u: { return textureSampleGrad(way_4, tiles, uv, layer, across, down); }
        case 122u: { return textureSampleGrad(way_5, tiles, uv, layer, across, down); }
        case 123u: { return textureSampleGrad(way_6, tiles, uv, layer, across, down); }
        default: { return textureSampleGrad(way_7, tiles, uv, layer, across, down); }
    }
}

fn first_colours(material: u32, uv: vec2<f32>) -> vec3<f32> {
    return textureSample(base, tiles, uv, layer_of(material, COLOURS)).rgb;
}

fn opacities(material: u32, number: u32, at: vec2<f32>) -> vec4<f32> {
    if number == 110u {
        return textureSampleLevel(opacity_0, points, at, layer_of(material, number), 0.0);
    }
    return textureSampleLevel(opacity_4, points, at, layer_of(material, number), 0.0);
}

fn shine_of(material: u32, layer: u32) -> vec4<f32> {
    return shines.each[layer];
}

fn strength_of(material: u32) -> f32 {
    return shines.strength;
}
}

/// Lays the colours of a layer on what is there. One that covers nothing here is not read.
fn on(below: vec3<f32>, material: u32, layer: u32, opacity: f32, place: Place) -> vec3<f32> {
    if opacity <= 0.0 {
        return below;
    }
    return mix(below, read(material, COLOURS + layer, place).rgb, opacity);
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
fn shape(material: u32, layer: u32, place: Place) -> Shape {
    let shine = shine_of(material, layer);
    if shine.x == 0.0 {
        return Shape(vec3(0.0, 0.0, 1.0), 0.0, 1.0);
    }
    let stored = read(material, WAYS + layer, place);
    let strength = shine.y * strength_of(material);
    return Shape(way_of(stored.rgb), stored.a * strength, mix(1.0, roughness_of(shine.z), strength));
}

/// Lays the shape of a texture on what is there, as [`on`] does it with its colour.
fn shape_on(below: Shape, material: u32, layer: u32, opacity: f32, place: Place) -> Shape {
    if opacity <= 0.0 {
        return below;
    }
    let above = shape(material, layer, place);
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
fn mixed_shape(material: u32, place: Place, first: vec4<f32>, last: vec4<f32>) -> Shape {
    var mixed = shape(material, 0u, place);
    mixed = shape_on(mixed, material, 1u, first.r, place);
    mixed = shape_on(mixed, material, 2u, first.g, place);
    mixed = shape_on(mixed, material, 3u, first.b, place);
    mixed = shape_on(mixed, material, 4u, first.a, place);
    mixed = shape_on(mixed, material, 5u, last.r, place);
    mixed = shape_on(mixed, material, 6u, last.g, place);
    mixed = shape_on(mixed, material, 7u, last.b, place);
    return shape_on(mixed, material, 8u, last.a, place);
}

@if(PREPASS_PIPELINE)
@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    let place = Place(in.uv, dpdx(in.uv), dpdy(in.uv));
    let at = among_points(in.uv);
    let material = material_of(in);
    let first = opacities(material, 110u, at);
    let last = opacities(material, 112u, at);

    var out: FragmentOutput;
    out.normal = to_picture(in_world(mixed_shape(material, place, first, last).way, normalize(in.world_normal)));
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
    let material = material_of(in);
    let first = opacities(material, 110u, at);
    let last = opacities(material, 112u, at);

    var colour = first_colours(material, in.uv);
    colour = on(colour, material, 1u, first.r, place);
    colour = on(colour, material, 2u, first.g, place);
    colour = on(colour, material, 3u, first.b, place);
    colour = on(colour, material, 4u, first.a, place);
    colour = on(colour, material, 5u, last.r, place);
    colour = on(colour, material, 6u, last.g, place);
    colour = on(colour, material, 7u, last.b, place);
    colour = on(colour, material, 8u, last.a, place);
    // The colour of the points is there already, as a power.
    pbr_input.material.base_color = vec4(pbr_input.material.base_color.rgb * by_power(colour), 1.0);

    @if(DIRECTIONS) {
        let mixed = mixed_shape(material, place, first, last);
        pbr_input.N = in_world(mixed.way, pbr_input.N);
        pbr_input.material.reflectance = vec3(reflectance_of(mixed.gloss));
        pbr_input.material.perceptual_roughness = mixed.roughness;
    }

    @if(BINDLESS)
    let now = all_values[numbers[material][114u - FIRST]];
    @else
    let now = values;
    @if(BINDLESS)
    of_material = numbers[material][58u - FIRST];
    var water = 0.0;
    if now.weather.x > 0.0 {
        water = wetted(&pbr_input, now.weather.x * open_above(material, in.world_position.xyz));
    }

    var out: FragmentOutput;
    let pixel = mirrors_the_sky(lit(pbr_input, now), pbr_input, water, now);
    let seen = in_place(pixel, view.world_position, now);
    out.color = main_pass_post_lighting_processing(
        pbr_input,
        vec4(seen, 1.0 - mark_of_lamps(pixel, view.world_position, now)),
    );
    return out;
}
