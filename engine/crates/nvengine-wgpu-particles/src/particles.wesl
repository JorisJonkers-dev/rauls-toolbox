// SPDX-License-Identifier: GPL-3.0-only
//
// A square for each particle, which faces the camera that looks at it: also the one that looks for a mirror. The numbers are
// those of `batch.rs`, and the names behind `@if` those of `material.rs`.

import bevy_core_pipeline::tonemapping::tone_mapping;
import bevy_pbr::render::{mesh_functions::get_tag, mesh_view_bindings::view};
@if(LIT)
import bevy_pbr::render::{mesh_types::MESH_FLAGS_SHADOW_RECEIVER_BIT, pbr_types::pbr_input_new};
@if(LIT)
import nvengine_wgpu_seam::{light::lit_with, numbers::by_power, place::before_fog};
@if(!SHINES)
import nvengine_wgpu_seam::mixture::mixture::mixed;
import nvengine_wgpu_seam::place::{ViewValues, added_behind_fog, behind_fog, multiplied_behind_fog};
@if(SHINES)
import nvengine_wgpu_seam::own_light::added;
@if(SOFT)
import nvengine_wgpu_seam::mixture::soft::soft;

/// A large puff of smoke gets thinner over so many metres, and a small one over half its width. Much smoke lies close to a wall or to
/// the ground, and has to be seen there.
@if(SOFT)
const SOFT_AT_MOST: f32 = 0.5;

/// One particle, in the world.
struct Particle {
    /// Its middle, and how far its sides are from it.
    place: vec4<f32>,
    /// Its colour as the file has it, and its alpha.
    colour: vec4<f32>,
    /// The left and the upper edge of its picture in the texture, its width and its height.
    picture: vec4<f32>,
    /// From its middle to the end of its trail, and how far it is turned about the line of sight.
    trail: vec4<f32>,
}

/// The particles of one system: the number of the first one, and how many there are.
struct Group {
    first: u32,
    count: u32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<storage, read> values: ViewValues;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var<storage, read> particles: array<Particle>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var<storage, read> groups: array<Group>;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var picture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var picture_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(5) var<uniform> cut: f32;

/// A corner of a square. The mesh has no places: it says which corner of which particle this is.
struct Corner {
    @builtin(instance_index) instance: u32,
    @location(0) place: vec3<f32>,
    @location(1) number: vec2<f32>,
}

struct Seen {
    @builtin(position) position: vec4<f32>,
    @location(0) place: vec3<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) @interpolate(flat) colour: vec4<f32>,
    /// How far its sides are from its middle.
    @location(3) @interpolate(flat) size: f32,
}

/// `[hypothesis]`: they are stored like the colours of a texture, as those of a corner of a model are.
fn linear(colour: vec3<f32>) -> vec3<f32> {
    let bright = pow((colour + 0.055) / 1.055, vec3(2.4));
    return select(bright, colour / 12.92, colour <= vec3(0.04045));
}

@vertex
fn vertex(corner: Corner) -> Seen {
    let group = groups[get_tag(corner.instance)];
    let number = u32(corner.number.y);
    var out: Seen;
    // More corners than particles: the rest of them have no size and are nowhere.
    out.position = vec4(0.0, 0.0, -1.0, 1.0);
    if number >= group.count {
        return out;
    }
    let one = particles[group.first + number];
    let which = u32(corner.number.x);
    // From the left to the right, and from the top to the bottom, as in the texture.
    let part = vec2(f32(which & 1u), f32(which >> 1u));
    let aside = part.x * 2.0 - 1.0;
    let up = 1.0 - part.y * 2.0;

    let size = one.place.w;
    var middle = one.place.xyz;
    var across = view.world_from_view[0].xyz;
    var along = view.world_from_view[1].xyz;
    let length_of_trail = length(one.trail.xyz);
    if length_of_trail > 0.0 {
        // The upper end is the particle, and the lower one the end of its trail.
        let way = -one.trail.xyz / length_of_trail;
        let to_eye = view.world_position - middle;
        let side = cross(way, to_eye);
        across = side / max(length(side), 1e-6);
        along = way * (1.0 + 0.5 * length_of_trail / size);
        middle += one.trail.xyz * 0.5;
    } else {
        let turn = vec2(cos(one.trail.w), sin(one.trail.w));
        let before = across;
        across = across * turn.x + along * turn.y;
        along = along * turn.x - before * turn.y;
    }
    let place = middle + (across * aside + along * up) * size;
    out.place = place;
    out.position = view.clip_from_world * vec4(place, 1.0);
    out.uv = one.picture.xy + part * one.picture.zw;
    out.colour = vec4(linear(one.colour.rgb), one.colour.a);
    out.size = size;
    return out;
}

/// The colour as it goes into the picture.
fn shown(colour: vec3<f32>) -> vec3<f32> {
    @if(TONEMAP_IN_SHADER)
    return tone_mapping(vec4(colour, 1.0), view.color_grading).rgb;
    @else
    return colour;
}

/// A particle with its light. A square has no side that is turned away, and what it stands for has: so light from everywhere above
/// falls on it as on something round, and nothing changes when the camera goes around it.
@if(LIT)
fn with_light(colour: vec3<f32>, in: Seen) -> vec3<f32> {
    var surface = pbr_input_new();
    surface.material.base_color = vec4(by_power(colour), 1.0);
    surface.material.perceptual_roughness = 1.0;
    surface.material.reflectance = vec3(0.0);
    surface.material.metallic = 0.0;
    surface.frag_coord = in.position;
    surface.world_position = vec4(in.place, 1.0);
    surface.V = normalize(view.world_position - in.place);
    surface.N = normalize(surface.V + vec3(0.0, 1.0, 0.0));
    surface.world_normal = surface.N;
    surface.flags = MESH_FLAGS_SHADOW_RECEIVER_BIT;
    // Many of them lie over each other, and smoke has no edge on which one sees where a shadow ends.
    return before_fog(lit_with(surface, values, 3u), values);
}

@fragment
fn fragment(in: Seen) -> @location(0) vec4<f32> {
    let texel = textureSample(picture, picture_sampler, in.uv);
    let colour = texel.rgb * in.colour.rgb;
    var alpha = saturate(texel.a * in.colour.a);
    if alpha < cut {
        discard;
    }
    @if(SOFT)
    alpha *= soft(in.position, min(in.size, SOFT_AT_MOST), values);
    let camera = view.world_position;
    var seen = colour;
    @if(LIT)
    seen = with_light(colour, in);
    // What is behind has its fog already. So a particle that is added to it or multiplied with it brings none.
    @if(ADDS)
    seen = added_behind_fog(seen, in.place, camera, values);
    @elif(MULTIPLIES)
    seen = multiplied_behind_fog(seen, in.place, camera, values);
    @else
    seen = behind_fog(seen, in.place, camera, values);
    @if(SHINES && BY_ALPHA)
    return added(shown(seen), alpha, values);
    @if(SHINES && !BY_ALPHA)
    return added(shown(seen), 1.0, values);
    @if(!SHINES)
    return vec4(mixed(shown(seen)), alpha);
}
