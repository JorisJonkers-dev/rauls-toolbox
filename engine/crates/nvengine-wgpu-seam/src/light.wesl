// SPDX-License-Identifier: GPL-3.0-only
//
// The light of the sun and of the lamps on a surface. A material imports it as `nvengine_wgpu_seam::light`, fills the
// `PbrInput` of Bevy with what it knows of the pixel, and gives the answer of `lit` to `in_place`.
//
// Bevy's are: which lamps reach a pixel, the shadows, the cone of a spot, the light of the sun, and the gloss. Ours are the
// light of a lamp, because it gets less by the curve of `falloff.wesl` and can be below 0, how the lights of a place of the games are
// added, and that no light is left out.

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
import nvengine_wgpu_seam::{
    clouds::{Under, from_above}, falloff::lamp_falloff, numbers::{POWER, by_power}, own_light::hue_in,
    place::{Pixel, ViewValues}, walls::comes_through,
};

/// The pixel with the light of the sun and of every lamp that reaches it, and with the part of the light around that it
/// gives back. The colour of the surface has to be a power already: `numbers.wesl`. That of its glow is as a texture gives it.
fn lit(surface: PbrInput, values: ViewValues) -> Pixel {
    return lit_with(surface, values, LOOKS);
}

/// In so many spots around a pixel it is looked for the sun under clouds: `clouds.wesl`.
const LOOKS: u32 = 12u;

/// The same with another number of them.
fn lit_with(surface: PbrInput, values: ViewValues, looks: u32) -> Pixel {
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
    let lamps = of_lamps(surface, &input, view_z, has_shadows, values);
    let suns = of_suns(surface, &input, view_z, has_shadows, values);
    var white = on_white(suns.white, lamps.white, values);
    if any(values.above.rgb > vec3(0.0)) {
        let under = Under(surface.world_position.xyz, surface.world_normal, view_z, has_shadows, looks);
        white += values.above.rgb * from_above(under, surface.N) * surface.diffuse_occlusion;
    }
    let light = white * input.diffuse_color + suns.back + lamps.back;

    // A rough surface gives back the light around by its colour. A glossy one mirrors it too, as Bevy's own material does.
    let mirrored = calculate_F0(colour, material.metallic, material.reflectance);
    let gives_back = input.diffuse_color
        + EnvBRDFApprox(mirrored, input.F_ab) * saturate(dot(mirrored, vec3(16.5)));

    var shines = light * view.exposure;
    let glows = material.emissive.rgb * mix(1.0, view.exposure, material.emissive.a);
    if any(glows > vec3(0.0)) {
        shines += by_power(glows);
    }
    let hue = hue_of_lamps(lamps.white, white, values);
    return Pixel(shines, gives_back * surface.diffuse_occlusion, surface.world_position.xyz, hue);
}

/// What lights do at a place.
struct Falls {
    /// What falls on a white surface without gloss. It is light, or a sum of numbers: `on_white`.
    white: vec3<f32>,
    /// What this surface gives back beside that by its gloss. It is light everywhere.
    back: vec3<f32>,
}

/// The numbers of `Sunlight` in `view.rs`.
const OF_BEVY: f32 = 0.0;
const BY_NUMBERS: f32 = 1.0;

/// How a number of a file becomes light.
const TO_LIGHT: f32 = POWER;

/// The number for which a white surface shows this light.
fn number_of(light: vec3<f32>) -> vec3<f32> {
    return pow(light * view.exposure, vec3(1.0 / TO_LIGHT));
}

/// The light on a white surface that comes on top of the light around. In a place of the games the numbers of all of it are added, and
/// not the light. That is claim C36 of `specs/weather/weather-climate-and-day.md` outside, and claim C33 of
/// `specs/light/rooms-and-lamps.md` in a room and for lamps. Both are a `[hypothesis]`.
///
/// So `lamps` is a sum of numbers there. `suns` is one with `BY_NUMBERS`, which has the light around in it, and light with `AS_LIGHT`.
fn on_white(suns: vec3<f32>, lamps: vec3<f32>, values: ViewValues) -> vec3<f32> {
    let rule = values.wind.z;
    if rule == OF_BEVY || (rule != BY_NUMBERS && all(lamps == vec3(0.0))) {
        return suns + lamps;
    }
    let around = values.around.rgb;
    var number = suns;
    if rule != BY_NUMBERS {
        number = number_of(around + suns);
    }
    number += lamps;
    if all(number == number_of(around)) {
        return vec3(0.0);
    }
    return pow(max(number, vec3(0.0)), vec3(TO_LIGHT)) / view.exposure - around;
}

/// How much of the hue of all light on a white surface is that of `lamps`. `white` is what `on_white` made of them.
fn hue_of_lamps(lamps: vec3<f32>, white: vec3<f32>, values: ViewValues) -> f32 {
    if values.wind.w < 2.0 || all(lamps == vec3(0.0)) {
        return 0.0;
    }
    var number = max(lamps, vec3(0.0));
    if values.wind.z == OF_BEVY {
        number = number_of(number);
    }
    return hue_in(number, number_of(max(values.around.rgb + white, vec3(0.0))));
}

/// The light of the sun, or of the moon, or the light from one side of a room. With `BY_NUMBERS` what falls on white has the number
/// of the light around in it.
fn of_suns(
    surface: PbrInput, input: ptr<function, LightingInput>, view_z: f32, has_shadows: bool, values: ViewValues,
) -> Falls {
    var falls = Falls(vec3(0.0), vec3(0.0));
    if values.wind.z == BY_NUMBERS {
        falls.white = number_of(values.around.rgb);
    }
    for (var id = 0u; id < lights.n_directional_lights; id++) {
        var share = 1.0;
        if has_shadows && (lights.directional_lights[id].flags & DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) != 0u {
            share = fetch_directional_shadow(
                id, surface.world_position, surface.world_normal, view_z, surface.frag_coord.xy,
            ) * surface.directional_shadow_factor;
        }
        if values.wind.z == OF_BEVY {
            falls.back += directional_light(id, input, true) * share;
        } else {
            add_of_a_file(id, input, share, values, &falls);
        }
    }
    return falls;
}

/// Adds the light of the sun in a weather of the game, or that from one side of a room. What a surface gives back of it follows from
/// the angle between the two alone, as with a lamp, and not from its gloss: that is light on top. `share` is what no shadow takes.
fn add_of_a_file(
    id: u32, input: ptr<function, LightingInput>, share: f32, values: ViewValues, falls: ptr<function, Falls>,
) {
    let sun = &lights.directional_lights[id];
    var angles = derive_lighting_input((*input).layers[LAYER_BASE].N, (*input).V, (*sun).direction_to_light.xyz);
    let reaches = share * angles.NdotL;
    if reaches <= 0.0 {
        return;
    }
    // What a white surface gives back that faces the sun.
    let full = (*sun).color.rgb / PI;
    let light = full * reaches;
    // While it rains the sun is behind the clouds, and nothing wet mirrors it.
    let is_seen = 1.0 - values.weather.x;
    (*falls).back += light * specular(input, &angles, (*input).layers[LAYER_BASE].roughness, 1.0) * PI * is_seen;
    (*falls).white = with_sun((*falls).white, full, reaches, values);
}

/// What falls on a white surface with one more sun, as `Falls` has it. `full` is what one gives back that faces this sun, and `reaches`
/// is how much of it arrives.
fn with_sun(before: vec3<f32>, full: vec3<f32>, reaches: f32, values: ViewValues) -> vec3<f32> {
    if values.wind.z != BY_NUMBERS {
        return before + full * reaches;
    }
    let around = values.around.rgb;
    return mix(before, number_of(around + full) + (before - number_of(around)), reaches);
}

/// The light of every lamp and spot whose cluster has this pixel. In a place of the games what falls on white is the sum of their
/// numbers.
fn of_lamps(
    surface: PbrInput, input: ptr<function, LightingInput>, view_z: f32, has_shadows: bool, values: ViewValues,
) -> Falls {
    let cluster = view_fragment_cluster_index(surface.frag_coord.xy, view_z, surface.is_orthographic);
    let ranges = unpack_clusterable_object_index_ranges(cluster);
    var falls = Falls(vec3(0.0), vec3(0.0));
    for (var at = ranges.first_point_light_index_offset; at < ranges.first_rect_light_index_offset; at++) {
        let id = get_clusterable_object_id(at);
        let is_spot = at >= ranges.first_spot_light_index_offset;
        let one = of_lamp(id, is_spot, input, values.wind.z);
        // Most lamps of a cluster do not reach the pixel, and a shadow costs the most.
        if all(one.white == vec3(0.0)) {
            continue;
        }
        var share = 1.0;
        if has_shadows && (clustered_lights.data[id].flags & POINT_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) != 0u {
            if is_spot {
                share = fetch_spot_shadow(
                    id, surface.world_position, surface.world_normal, clustered_lights.data[id].shadow_map_near_z,
                    surface.frag_coord.xy,
                );
            } else {
                share = fetch_point_shadow(id, surface.world_position, surface.world_normal, surface.frag_coord.xy);
            }
        } else if has_shadows {
            let lamp = &clustered_lights.data[id];
            share = comes_through(
                (*lamp).shadow_depth_bias, (*lamp).position_radius.xyz, (*lamp).range, surface.world_position.xyz,
                surface.world_normal,
            );
            if share <= 0.0 {
                continue;
            }
        }
        falls.white += one.white * share;
        falls.back += one.back * share;
    }
    return falls;
}

/// What a surface has of the lamps.
struct OfLamps {
    /// The light that it gives back.
    light: vec3<f32>,
    /// `Pixel::hue`.
    hue: f32,
}

/// The lamps alone, on a surface without gloss.
fn of_lamps_alone(
    surface: PbrInput, input: ptr<function, LightingInput>, view_z: f32, has_shadows: bool, values: ViewValues,
) -> OfLamps {
    let lamps = of_lamps(surface, input, view_z, has_shadows, values).white;
    var suns = vec3(0.0);
    if values.wind.z == BY_NUMBERS {
        suns = number_of(values.around.rgb);
    }
    let white = on_white(suns, lamps, values);
    return OfLamps(white * (*input).diffuse_color, hue_of_lamps(lamps, white, values));
}

/// What something small and white gives back of the sun, such as a drop, on top of the light around. The sun lights half of it, from
/// whichever side one looks. No shadow is looked for.
fn on_a_drop(values: ViewValues) -> vec3<f32> {
    var full = vec3(0.0);
    for (var id = 0u; id < lights.n_directional_lights; id++) {
        full += lights.directional_lights[id].color.rgb / PI;
    }
    return half_lit(full, values);
}

/// The same for a flake, which is grey in a shadow. `pixel` is where it is in the picture.
fn on_a_flake(place: vec3<f32>, pixel: vec2<f32>, values: ViewValues) -> vec3<f32> {
    let view_z = position_world_to_view(place).z;
    var full = vec3(0.0);
    for (var id = 0u; id < lights.n_directional_lights; id++) {
        let sun = &lights.directional_lights[id];
        var share = 1.0;
        if ((*sun).flags & DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) != 0u {
            share = fetch_directional_shadow(id, vec4(place, 1.0), (*sun).direction_to_light.xyz, view_z, pixel);
        }
        full += (*sun).color.rgb / PI * share;
    }
    return half_lit(full, values);
}

/// What half of this light adds to the light around.
fn half_lit(full: vec3<f32>, values: ViewValues) -> vec3<f32> {
    let around = values.around.rgb;
    if values.wind.z != BY_NUMBERS {
        return full * 0.5;
    }
    let number = mix(number_of(around), number_of(around + full), 0.5);
    return pow(number, vec3(TO_LIGHT)) / view.exposure - around;
}

/// One lamp without a shadow. A white surface that faces a lamp close by gives back what the lamp gives.
///
/// The curve of a lamp is one of its number in a place of the games, so the light that arrives gets less with the power of it. In the
/// light of the engine itself it is one of the light. With `BY_NUMBERS` the angle takes from the number too, and else from the light.
fn of_lamp(id: u32, is_spot: bool, input: ptr<function, LightingInput>, rule: f32) -> Falls {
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
        return Falls(vec3(0.0), vec3(0.0));
    }
    var angles = derive_lighting_input((*input).layers[LAYER_BASE].N, (*input).V, to_lamp);
    let gives = (*lamp).color_inverse_square_range.rgb;
    let arrives = gives * select(pow(share, TO_LIGHT), share, rule == OF_BEVY) * angles.NdotL;
    var falls = Falls(arrives, arrives * specular(input, &angles, (*input).layers[LAYER_BASE].roughness, 1.0) * PI);
    if rule != OF_BEVY {
        let turned = select(pow(angles.NdotL, 1.0 / TO_LIGHT), angles.NdotL, rule == BY_NUMBERS);
        // A lamp that takes light away has numbers below 0.
        falls.white = sign(gives) * number_of(abs(gives)) * share * turned;
    }
    return falls;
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
