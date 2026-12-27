// SPDX-License-Identifier: GPL-3.0-only
//
// What things and people look like: the surface of Bevy's own material, in the light of the lamps and the sun and behind
// the fog of the place. The numbers are those of `InPlace` in `surface.rs`.

import bevy_pbr::render::{
    forward_io::{FragmentOutput, VertexOutput},
    mesh_bindings::mesh,
    mesh_view_bindings::view,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, main_pass_post_lighting_processing, winding_corrected_front_facing},
    pbr_types::{PbrInput, StandardMaterial, STANDARD_MATERIAL_FLAGS_DOUBLE_SIDED_BIT, STANDARD_MATERIAL_FLAGS_UNLIT_BIT},
};
import nvengine_wgpu_seam::{
    gloss::{reflectance_by_colour, roughness_of}, light::lit, place::{Pixel, ViewValues, in_place},
    surface::bumps::{along_corners, along_pixels, in_world, way_of},
};
@if(BINDLESS && (BUMPS || CUT_AND_MIXED || FADES))
import bevy_pbr::render::pbr_bindings::material_indices;
@if(BINDLESS && (CUT_AND_MIXED || FADES))
import bevy_pbr::render::pbr_bindings::material_array;
@if(!BINDLESS && (CUT_AND_MIXED || FADES))
import bevy_pbr::render::pbr_bindings::material;
@if(!BINDLESS && BUMPS)
import bevy_pbr::render::pbr_bindings::{normal_map_sampler, normal_map_texture};
@if(BINDLESS && (BUMPS || SHADED))
import bevy_render::bindless::{bindless_samplers_filtering, bindless_textures_2d};

/// What is known of the textures of a material.
struct Found {
    has_gloss: u32,
}

@if(BINDLESS) {
/// Where the values of a material are in the list.
struct Numbers {
    values: u32,
    shade: u32,
    shade_sampler: u32,
    found: u32,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<storage> numbers: array<Numbers>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var<storage> values: binding_array<ViewValues>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var<storage> all_found: array<Found>;
}
@else {
@group(constants::MATERIAL_BIND_GROUP) @binding(50) var<storage> values: ViewValues;
@group(constants::MATERIAL_BIND_GROUP) @binding(51) var shade: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(52) var shade_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(53) var<uniform> found: Found;
}

@if(SHADED) {
/// How far a pixel of 1 in the picture of a shade goes: `FaceColours::REACH` of `nvengine-assets`.
const REACH: f32 = 0.5;

/// The colour of a skin with that of one person on it. The two are added as a texture stores colours.
fn shaded(colour: vec3f, in: VertexOutput) -> vec3f {
    @if(BINDLESS)
    let one = numbers[mesh[in.instance_index].material_and_lightmap_bind_group_slot & 0xffffu];
    @if(BINDLESS)
    let more = textureSample(bindless_textures_2d[one.shade], bindless_samplers_filtering[one.shade_sampler], in.uv).rgb;
    @else
    let more = textureSample(shade, shade_sampler, in.uv).rgb;
    let stored = pow(colour, vec3(1.0 / 2.2)) + more * REACH;
    return pow(clamp(stored, vec3(0.0), vec3(1.0)), vec3(2.2));
}
}

@if(BUMPS)
/// What the texture of directions stores for this pixel: the directions, and the gloss in the alpha. One without an alpha has no
/// gloss.
fn stored_directions(in: VertexOutput) -> vec4<f32> {
    let stored = read_directions(in);
    @if(BINDLESS)
    let about = all_found[numbers[mesh[in.instance_index].material_and_lightmap_bind_group_slot & 0xffffu].found];
    @else
    let about = found;
    return vec4(stored.rgb, stored.a * f32(about.has_gloss));
}

@if(BUMPS)
fn read_directions(in: VertexOutput) -> vec4<f32> {
    @if(BINDLESS) {
        let one = material_indices[mesh[in.instance_index].material_and_lightmap_bind_group_slot & 0xffffu];
        let ways = bindless_textures_2d[one.normal_map_texture];
        return textureSampleBias(ways, bindless_samplers_filtering[one.normal_map_sampler], in.uv, view.mip_bias);
    }
    @else
    return textureSampleBias(normal_map_texture, normal_map_sampler, in.uv, view.mip_bias);
}

@if(BUMPS)
/// Turns the surface as its texture says. The back of a sheet has a dent where its front has a bump.
fn turn_by_bumps(surface: ptr<function, PbrInput>, stored: vec4<f32>, in: VertexOutput, is_front: bool) {
    let out = in.world_normal;
    @if(VERTEX_TANGENTS)
    let along = along_corners(out, in.world_tangent);
    @else
    let along = along_pixels(out, in.world_position.xyz, in.uv);

    let has_a_back = ((*surface).material.flags & STANDARD_MATERIAL_FLAGS_DOUBLE_SIDED_BIT) != 0u;
    let is_back = has_a_back && !winding_corrected_front_facing((*surface).flags, is_front);
    let side = select(1.0, -1.0, is_back);
    // Bevy turns it to the camera only for a mesh without directions.
    (*surface).world_normal = side * out;
    (*surface).N = side * in_world(way_of(stored.rgb), along, out);
}

@if(BUMPS)
/// Lets the surface shine as its texture says. The colour of the spot of light is in the place of `reflectance`, and its
/// exponent in that of the roughness. The colour is black for a surface that is dull, and then its roughness is one.
///
/// That the colour is multiplied with the gloss is claim C27 of `specs/nif/surfaces.md`, a `[hypothesis]`. As on every real
/// surface, light that comes in flat is mirrored without that colour.
fn polish(surface: ptr<function, PbrInput>, gloss: f32) {
    let spot = (*surface).material.reflectance;
    if any(spot > vec3(0.0)) {
        (*surface).material.reflectance = reflectance_by_colour(spot * gloss);
        (*surface).material.perceptual_roughness = roughness_of((*surface).material.perceptual_roughness);
    }
}

@if(CUT_AND_MIXED || FADES)
/// The numbers of Bevy's material as the backend set them.
fn stored_material(in: VertexOutput) -> StandardMaterial {
    @if(BINDLESS)
    return material_array[material_indices[mesh[in.instance_index].material_and_lightmap_bind_group_slot & 0xffffu].material];
    @else
    return material;
}

@if(FADES)
/// What the alpha is multiplied with at this angle. The colour of the light that goes through a material has the two cosines
/// here, and what the alpha is multiplied with at each of them: claim C8 of `specs/nif/surfaces.md`. The back of a sheet
/// is like its front, a `[hypothesis]`.
fn by_angle(in: VertexOutput) -> f32 {
    let ends = stored_material(in).attenuation_color;
    let to_camera = normalize(view.world_position - in.world_position.xyz);
    let facing = abs(dot(normalize(in.world_normal), to_camera));
    return mix(ends.z, ends.w, saturate((facing - ends.x) / (ends.y - ends.x)));
}

/// The brightest that a glow gets, where 1 is white. The strength in the files of the games goes up to more than 10, and what is
/// brighter than white makes a halo. This is a choice of this engine.
const BRIGHTEST: f32 = 2.0;

/// A glow that is not too bright. It keeps its colour, and what its texture has in the dark stays as bright as its file says.
fn at_most(glow: vec3<f32>) -> vec3<f32> {
    return glow * (BRIGHTEST / max(BRIGHTEST, max(glow.r, max(glow.g, glow.b))));
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var surface = pbr_input_from_standard_material(in, is_front);
    // This comes before a pixel is left out, because its neighbours need it.
    @if(BUMPS) {
        let stored = stored_directions(in);
        turn_by_bumps(&surface, stored, in, is_front);
        polish(&surface, stored.a);
    }
    surface.material.emissive = vec4(at_most(surface.material.emissive.rgb), surface.material.emissive.a);
    let flags = surface.material.flags;
    @if(SHADED)
    surface.material.base_color = vec4(shaded(surface.material.base_color.rgb, in), surface.material.base_color.a);
    @if(FADES)
    surface.material.base_color.a *= by_angle(in);
    @if(CUT_AND_MIXED)
    if surface.material.base_color.a < stored_material(in).thickness {
        discard;
    }
    surface.material.base_color = alpha_discard(flags, surface.material.alpha_cutoff, surface.material.base_color);
    let colour = surface.material.base_color;

    var pixel = Pixel(colour.rgb, vec3(0.0), in.world_position.xyz);
    if (flags & STANDARD_MATERIAL_FLAGS_UNLIT_BIT) == 0u {
        pixel = lit(surface);
    }
    @if(BINDLESS)
    let now = values[numbers[mesh[in.instance_index].material_and_lightmap_bind_group_slot & 0xffffu].values];
    @else
    let now = values;
    var seen = in_place(pixel, view.world_position, now);
    // What is behind has its fog already. So a part that is added to it brings none, and is less itself the more fog there is.
    @if(ADDS)
    seen -= in_place(Pixel(vec3(0.0), vec3(0.0), pixel.place), view.world_position, now);
    @if(MULTIPLIES)
    seen += 1.0 - in_place(Pixel(vec3(1.0), vec3(0.0), pixel.place), view.world_position, now);

    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(surface, vec4(seen, colour.a));
    return out;
}
