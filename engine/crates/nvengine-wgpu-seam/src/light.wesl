// SPDX-License-Identifier: GPL-3.0-only
//
// The light of the sun and of the lamps on a surface. A material imports it as `nvengine_wgpu_seam::light`, fills the
// `PbrInput` of Bevy with what it knows of the pixel, and gives the answer of `lit` to `in_place`.
//
// Bevy's are: which lamps reach a pixel, the shadows, the cone of a spot, the light of the sun, and the gloss. Ours are the
// light of a lamp, because it gets less by the curve of `falloff.wesl` and can be below 0, and that no light is left out.

import bevy_pbr::render::{
    clustered_forward::{
        get_clusterable_object_id, unpack_clusterable_object_index_ranges, view_fragment_cluster_index,
    },
    mesh_types::MESH_FLAGS_SHADOW_RECEIVER_BIT,
    mesh_view_bindings::{clustered_lights, lights, view},
    mesh_view_types::{
        DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT, POINT_LIGHT_FLAGS_SHADOWS_ENABLED_BIT,
        POINT_LIGHT_FLAGS_SPOT_LIGHT_Y_NEGATIVE,
    },
    pbr_functions::{calculate_F0, calculate_F0_dielectric, calculate_diffuse_color},
    pbr_lighting::{
        EnvBRDFApprox, F_AB, LAYER_BASE, LightingInput, derive_lighting_input, directional_light,
        perceptualRoughnessToRoughness, specular,
    },
    pbr_types::PbrInput,
    shadows::{fetch_directional_shadow, fetch_point_shadow, fetch_spot_shadow},
    view_transformations::position_world_to_view,
};
import bevy_render::maths::PI;
import nvengine_wgpu_seam::{falloff::lamp_falloff, numbers::{POWER, by_power}, place::{Pixel, ViewValues}};

/// The pixel with the light of the sun and of every lamp that reaches it, and with the part of the light around that it
/// gives back. The colour of the surface has to be a power already: `numbers.wesl`. That of its glow is as a texture gives it.
fn lit(surface: PbrInput, values: ViewValues) -> Pixel {
    let material = surface.material;
    let colour = material.base_color.rgb;
    let facing = max(dot(surface.N, surface.V), 0.0001);

    var input: LightingInput;
    input.layers[LAYER_BASE].NdotV = facing;
    input.layers[LAYER_BASE].N = surface.N;
    input.layers[LAYER_BASE].R = reflect(-surface.V, surface.N);
    input.layers[LAYER_BASE].perceptual_roughness = material.perceptual_roughness;
    input.layers[LAYER_BASE].roughness = perceptualRoughnessToRoughness(material.perceptual_roughness);
    input.P = surface.world_position.xyz;
    input.V = surface.V;
    input.diffuse_color = calculate_diffuse_color(colour, material.metallic, 0.0, 0.0);
    input.metallic = material.metallic;
    input.F0_dielectric = calculate_F0_dielectric(material.reflectance);
    input.F0_metallic = colour;
    input.F_ab = F_AB(material.perceptual_roughness, facing);

    let view_z = position_world_to_view(surface.world_position.xyz).z;
    let has_shadows = (surface.flags & MESH_FLAGS_SHADOW_RECEIVER_BIT) != 0u;
    // The lamps come first. The other way round the software driver of Mesa (llvmpipe) crashes in a surface with holes.
    let lamps = of_lamps(surface, &input, view_z, has_shadows);
    let light = lamps + of_suns(surface, &input, view_z, has_shadows, values);

    // A rough surface gives back the light around by its colour. A glossy one mirrors it too, as Bevy's own material does.
    let mirrored = calculate_F0(colour, material.metallic, material.reflectance);
    let gives_back = input.diffuse_color
        + EnvBRDFApprox(mirrored, input.F_ab) * saturate(dot(mirrored, vec3(16.5)));

    var shines = light * view.exposure;
    let glows = material.emissive.rgb * mix(1.0, view.exposure, material.emissive.a);
    if any(glows > vec3(0.0)) {
        shines += by_power(glows);
    }
    return Pixel(shines, gives_back * surface.diffuse_occlusion, surface.world_position.xyz);
}

/// The light of the sun, or of the moon, or the light from one side of a room.
fn of_suns(
    surface: PbrInput, input: ptr<function, LightingInput>, view_z: f32, has_shadows: bool, values: ViewValues,
) -> vec3<f32> {
    var light = vec3(0.0);
    for (var id = 0u; id < lights.n_directional_lights; id++) {
        var share = 1.0;
        if has_shadows && (lights.directional_lights[id].flags & DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) != 0u {
            share = fetch_directional_shadow(
                id, surface.world_position, surface.world_normal, view_z, surface.frag_coord.xy,
            ) * surface.directional_shadow_factor;
        }
        if values.wind.z == OF_BEVY {
            light += directional_light(id, input, true) * share;
        } else {
            light += of_weather(id, input, share, values);
        }
    }
    return light;
}

/// The numbers of `Sunlight` in `view.rs`.
const OF_BEVY: f32 = 0.0;
const BY_NUMBERS: f32 = 1.0;

/// How a number of a file becomes light.
const TO_LIGHT: f32 = POWER;

/// The light of the sun in a weather of the game. What a surface gives back of it follows from the angle between the two alone,
/// as with a lamp, and not from its gloss: that is light on top. `share` is what no shadow takes.
fn of_weather(id: u32, input: ptr<function, LightingInput>, share: f32, values: ViewValues) -> vec3<f32> {
    let sun = &lights.directional_lights[id];
    var angles = derive_lighting_input((*input).layers[LAYER_BASE].N, (*input).V, (*sun).direction_to_light.xyz);
    let reaches = share * angles.NdotL;
    if reaches <= 0.0 {
        return vec3(0.0);
    }
    // What a white surface gives back that faces the sun.
    let full = (*sun).color.rgb / PI;
    var light = full * reaches;
    let gloss = light * specular(input, &angles, (*input).layers[LAYER_BASE].roughness, 1.0) * PI;
    if values.wind.z == BY_NUMBERS {
        light = by_numbers(full, values.around.rgb, reaches);
    }
    return light * (*input).diffuse_color + gloss;
}

/// What the sun adds to the light around on a white surface when the numbers of both are added, and not the light: claim C36
/// of `specs/weather/weather-climate-and-day.md`, a `[hypothesis]`. `full` is the light of the sun on one that faces it, and
/// `reaches` how much of it there is here, from 0 to 1.
fn by_numbers(full: vec3<f32>, around: vec3<f32>, reaches: f32) -> vec3<f32> {
    let white = view.exposure;
    let shade = pow(around * white, vec3(1.0 / TO_LIGHT));
    let in_the_sun = pow((around + full) * white, vec3(1.0 / TO_LIGHT));
    return max(pow(mix(shade, in_the_sun, reaches), vec3(TO_LIGHT)) / white - around, vec3(0.0));
}

/// The light of every lamp and spot whose cluster has this pixel.
fn of_lamps(surface: PbrInput, input: ptr<function, LightingInput>, view_z: f32, has_shadows: bool) -> vec3<f32> {
    let cluster = view_fragment_cluster_index(surface.frag_coord.xy, view_z, surface.is_orthographic);
    let ranges = unpack_clusterable_object_index_ranges(cluster);
    var light = vec3(0.0);
    for (var at = ranges.first_point_light_index_offset; at < ranges.first_rect_light_index_offset; at++) {
        let id = get_clusterable_object_id(at);
        let is_spot = at >= ranges.first_spot_light_index_offset;
        var one = of_lamp(id, is_spot, input);
        // Most lamps of a cluster do not reach the pixel, and a shadow costs the most.
        if all(one == vec3(0.0)) {
            continue;
        }
        if has_shadows && (clustered_lights.data[id].flags & POINT_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) != 0u {
            if is_spot {
                one *= fetch_spot_shadow(
                    id, surface.world_position, surface.world_normal, clustered_lights.data[id].shadow_map_near_z,
                    surface.frag_coord.xy,
                );
            } else {
                one *= fetch_point_shadow(id, surface.world_position, surface.world_normal, surface.frag_coord.xy);
            }
        }
        light += one;
    }
    return light;
}

/// The light of one lamp without a shadow. A white surface that faces a lamp close by gives back what the lamp gives.
fn of_lamp(id: u32, is_spot: bool, input: ptr<function, LightingInput>) -> vec3<f32> {
    let lamp = &clustered_lights.data[id];
    let way = (*lamp).position_radius.xyz - (*input).P;
    let away = length(way);
    // Bevy has no exponent, so the backend hands it over in the place of the size of the lamp.
    var share = lamp_falloff(away, (*lamp).range, (*lamp).position_radius.w);
    let to_lamp = way / max(away, 1e-6);
    if is_spot {
        share *= in_cone(id, to_lamp);
    }
    if share <= 0.0 {
        return vec3(0.0);
    }
    var angles = derive_lighting_input((*input).layers[LAYER_BASE].N, (*input).V, to_lamp);
    let gloss = specular(input, &angles, (*input).layers[LAYER_BASE].roughness, 1.0) * PI;
    return (*lamp).color_inverse_square_range.rgb * share * angles.NdotL * ((*input).diffuse_color + gloss);
}

/// How much of the light of a spot goes this way, from 0 outside of its cone to 1 within. The numbers are made by Bevy from
/// the two angles that the backend gives it.
fn in_cone(id: u32, to_lamp: vec3<f32>) -> f32 {
    let spot = &clustered_lights.data[id];
    let level = (*spot).light_custom_data.xy;
    let up = sqrt(max(0.0, 1.0 - dot(level, level)));
    let is_down = ((*spot).flags & POINT_LIGHT_FLAGS_SPOT_LIGHT_Y_NEGATIVE) != 0u;
    let direction = vec3(level.x, select(up, -up, is_down), level.y);
    let inside = saturate(dot(direction, -to_lamp) * (*spot).light_custom_data.z + (*spot).light_custom_data.w);
    return inside * inside;
}
