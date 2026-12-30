// SPDX-License-Identifier: GPL-3.0-only
//
// Where a corner of the far land is and what is known of a pixel, for the picture and for what is drawn before it. The numbers are
// those of `FarMaterial` in `material.rs`.

import bevy_pbr::render::{
    mesh_bindings::mesh,
    mesh_functions::{get_world_from_local, mesh_position_local_to_world},
    view_transformations::position_world_to_clip,
};
import nvengine_wgpu_seam::{place::ViewValues, surface::bumps::{along_corners, along_pixels, in_world, way_of}};
@if(BINDLESS)
import bevy_render::bindless::{bindless_samplers_filtering, bindless_textures_2d};

/// Where the near ground is drawn: `Map` in `near.rs`.
struct NearGround {
    /// The corner in the north-west, east and south.
    corner: vec2<f32>,
    /// How many fields one metre has.
    fields: f32,
    free: f32,
    /// The rows from the north, each with a bit for a field from the west.
    rows: array<array<u32, 3>, 96>,
}

@if(BINDLESS) {
/// Where the values of a material are in the list.
struct Numbers {
    values: u32,
    colours: u32,
    colours_sampler: u32,
    directions: u32,
    near: u32,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<storage> numbers: array<Numbers>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var<storage> all_values: binding_array<ViewValues>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var<storage> all_near: binding_array<NearGround>;
}
@else {
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<storage> the_values: ViewValues;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var the_colours: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var the_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var the_directions: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var<storage> the_near: NearGround;
}

/// A corner of a mesh.
struct Corner {
    @builtin(instance_index) instance: u32,
    @location(0) place: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    /// The cell of its block to which it belongs.
    @if(CELLS)
    @location(3) cell: u32,
    @if(TANGENTS)
    @location(4) tangent: vec4<f32>,
}

/// What a pixel gets of the corners around it.
struct Passed {
    @invariant @builtin(position) position: vec4<f32>,
    @location(0) place: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) @interpolate(flat) instance: u32,
    @if(TANGENTS)
    @location(4) tangent: vec4<f32>,
}

/// A block stands where its file says and is never turned, so its directions are those of the world.
///
/// The number of the instance is given by itself: with Direct3D 12 the compiler of the shaders adds the first number of a draw only
/// where the entry point reads it, and a function that takes the whole corner has the number of another thing (naga 30.0.2).
fn passed(corner: Corner, instance: u32) -> Passed {
    let place = mesh_position_local_to_world(get_world_from_local(instance), vec4(corner.place, 1.0));
    var out: Passed;
    out.position = position_world_to_clip(place.xyz);
    out.place = place.xyz;
    out.normal = corner.normal;
    out.uv = corner.uv;
    out.instance = instance;
    @if(TANGENTS)
    out.tangent = corner.tangent;
    // What stands in a near cell is drawn by others. All corners of its triangles are at one point, so nothing is left of it.
    @if(CELLS)
    if ((mesh[instance].tag >> corner.cell) & 1u) != 0u {
        out.position = vec4(2.0, 2.0, 2.0, 1.0);
    }
    return out;
}

@if(BINDLESS)
fn numbers_of(instance: u32) -> Numbers {
    return numbers[mesh[instance].material_and_lightmap_bind_group_slot & 0xffffu];
}

/// The values of the view.
fn values_of(instance: u32) -> ViewValues {
    @if(BINDLESS)
    return all_values[numbers_of(instance).values];
    @else
    return the_values;
}

/// The colour of the picture there, and its alpha.
fn colour_of(in: Passed, bias: f32) -> vec4<f32> {
    @if(BINDLESS) {
        let one = numbers_of(in.instance);
        return textureSampleBias(bindless_textures_2d[one.colours], bindless_samplers_filtering[one.colours_sampler], in.uv, bias);
    }
    @else
    return textureSampleBias(the_colours, the_sampler, in.uv, bias);
}

/// What the picture of the directions stores there.
@if(DIRECTIONS)
fn stored_way(in: Passed, bias: f32) -> vec3<f32> {
    @if(BINDLESS) {
        let one = numbers_of(in.instance);
        return textureSampleBias(bindless_textures_2d[one.directions], bindless_samplers_filtering[one.colours_sampler], in.uv, bias).rgb;
    }
    @else
    return textureSampleBias(the_directions, the_sampler, in.uv, bias).rgb;
}

/// Where a pixel faces in the world. It has to be asked for before a pixel is left out, because its neighbours are needed.
fn faces(in: Passed, bias: f32) -> vec3<f32> {
    // Red is the east, green is the north and blue is up, in the world and not on the slope: `[observed]` in the pictures of
    // both games, beside the slopes of their land.
    @if(DIRECTIONS && LAND) {
        let way = way_of(stored_way(in, bias));
        return normalize(vec3(way.x, max(way.z, 0.01), -way.y));
    }
    @if(DIRECTIONS && !LAND) {
        @if(TANGENTS)
        let along = along_corners(in.normal, in.tangent);
        @else
        let along = along_pixels(in.normal, in.place, in.uv);
        return in_world(way_of(stored_way(in, bias)), along, in.normal);
    }
    @if(!DIRECTIONS)
    return normalize(in.normal);
}

/// Whether the near ground is drawn there.
@if(CUT)
fn is_near(in: Passed) -> bool {
    @if(BINDLESS)
    let near = &all_near[numbers_of(in.instance).near];
    @else
    let near = &the_near;
    let field = (in.place.xz - (*near).corner) * (*near).fields;
    if any(field < vec2(0.0)) || any(field >= vec2(96.0)) {
        return false;
    }
    let at = vec2<u32>(field);
    return (((*near).rows[at.y][at.x / 32u] >> (at.x % 32u)) & 1u) != 0u;
}

/// Leaves a pixel out that nobody sees: where the picture has a hole, and what lies in the near cells.
fn leave_out(in: Passed, alpha: f32) {
    @if(HOLES)
    if alpha < f32((mesh[in.instance].tag >> 16u) & 0xffu) / 255.0 {
        discard;
    }
    @if(CUT) {
        if is_near(in) {
            discard;
        }
    }
}
