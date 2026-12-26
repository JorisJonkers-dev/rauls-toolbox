// SPDX-License-Identifier: GPL-3.0-only
//
// The ground: a texture over the whole quarter, and up to eight on it, each mixed with what is below it by its opacity at
// that place. A texture has colours, and it can have directions with a gloss. The names are those of `Cover` in `ground.rs`.
//
// A quarter whose textures have no directions is drawn without `DIRECTIONS`. Then nothing here knows of them.
//
// The light, the shadows and the fog are those of `surface.wesl`.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::view,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::main_pass_post_lighting_processing,
};
import nvengine_wgpu_seam::{gloss::{reflectance_of, roughness_of}, light::lit, place::{ViewValues, in_place}};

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

/// For the first texture and the eight on it: 1 if it has directions, 1 if they have a gloss, and the exponent of the shine.
/// `strength` is 1 when the ground may shine at all, and 0 when it is as dull as in the game.
struct Shines {
    each: array<vec4<f32>, 9>,
    strength: f32,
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
/// The gloss is the alpha of the directions: claim C17 of `specs/nif/surfaces.md`, `[documented]`. That each of red, green and
/// blue goes from -1 at 0 to 1 at 255 is claim C18, a `[hypothesis]`.
fn shape(number: u32, ways: texture_2d<f32>, place: Place) -> Shape {
    let shine = shines.each[number];
    if shine.x == 0.0 {
        return Shape(vec3(0.0, 0.0, 1.0), 0.0, 1.0);
    }
    let read = textureSampleGrad(ways, tiles, place.uv, place.across, place.down);
    let strength = shine.y * shines.strength;
    return Shape(read.rgb * 2.0 - 1.0, read.a * strength, mix(1.0, roughness_of(shine.z), strength));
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
/// Red is to the east, where the first number of a place in the texture grows, green to the south, where the second one grows,
/// and blue is out of the ground. Which way red and green go is claim C18 of `specs/nif/surfaces.md`, a `[hypothesis]`: the
/// request `nif-surface-green` asks for it, and until then a picture of a real place has to show whether bumps are not dents.
fn in_world(way: vec3<f32>, up: vec3<f32>) -> vec3<f32> {
    // East along the ground. On a wall that faces east or west that is down or up.
    let along = vec3(1.0, 0.0, 0.0) - up * up.x;
    let east = normalize(select(along, vec3(0.0, -up.x, 0.0), abs(up.x) > 0.9999));
    let south = cross(east, up);
    // No spot faces into the ground, whatever a damaged file says or two textures that are mixed.
    return normalize(way.x * east + way.y * south + max(way.z, 0.01) * up);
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

    @if(DIRECTIONS) {
        var mixed = shape(0u, base_way, place);
        mixed = shape_on(mixed, 1u, way_0, first.r, place);
        mixed = shape_on(mixed, 2u, way_1, first.g, place);
        mixed = shape_on(mixed, 3u, way_2, first.b, place);
        mixed = shape_on(mixed, 4u, way_3, first.a, place);
        mixed = shape_on(mixed, 5u, way_4, last.r, place);
        mixed = shape_on(mixed, 6u, way_5, last.g, place);
        mixed = shape_on(mixed, 7u, way_6, last.b, place);
        mixed = shape_on(mixed, 8u, way_7, last.a, place);
        pbr_input.N = in_world(mixed.way, pbr_input.N);
        pbr_input.material.reflectance = vec3(reflectance_of(mixed.gloss));
        pbr_input.material.perceptual_roughness = mixed.roughness;
    }

    var out: FragmentOutput;
    let seen = in_place(lit(pbr_input), view.world_position, values);
    out.color = main_pass_post_lighting_processing(pbr_input, vec4(seen, 1.0));
    return out;
}
