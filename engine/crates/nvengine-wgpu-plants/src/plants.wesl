// SPDX-License-Identifier: GPL-3.0-only
//
// What a plant looks like: the light of the sun and of the lamps on it, and the light that comes through its leaves.

import bevy_pbr::render::{
    mesh_bindings::mesh,
    mesh_types::MESH_FLAGS_SHADOW_RECEIVER_BIT,
    mesh_view_bindings::{lights, view},
    mesh_view_types::DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT,
    pbr_functions::{calculate_view, main_pass_post_lighting_processing},
    pbr_lighting::{LAYER_BASE, LightingInput},
    pbr_types::{PbrInput, pbr_input_new},
    shadow_sampling::sample_shadow_map_hardware,
    shadows::{get_cascade_index, world_to_directional_light_local},
    view_transformations::{position_world_to_clip, position_world_to_view},
};
import bevy_render::maths::PI;
// The shade in the corners, which Bevy's passes work out from the depths and the normals. A plant writes both, so it has it as
// the ground does; what is blended writes no depth and has none.
@if(SCREEN_SPACE_AMBIENT_OCCLUSION)
import bevy_pbr::render::mesh_view_bindings::screen_space_ambient_occlusion_texture;
@if(SCREEN_SPACE_AMBIENT_OCCLUSION)
import bevy_pbr::ssao::utils::ssao_multibounce;
import nvengine_wgpu_plants::stand::{Corner, kind, leaf, standing, values};
import nvengine_wgpu_seam::{
    light::{OfLamps, of_lamps_alone}, numbers::{POWER, by_power}, own_light::{brightest, mark_of_lamps}, place::{Pixel, in_place},
};

struct Passed {
    @invariant @builtin(position) position: vec4<f32>,
    @location(0) place: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) crown: vec3<f32>,
    @location(3) uv: vec2<f32>,
    @location(4) colour: vec4<f32>,
    @location(5) crown_reach: f32,
    @location(6) @interpolate(flat) instance: u32,
    @location(7) left: f32,
}

@vertex
fn vertex(corner: Corner) -> Passed {
    let at = standing(corner, corner.instance);
    var out: Passed;
    out.position = position_world_to_clip(at.place);
    out.place = at.place;
    out.normal = at.normal;
    out.crown = at.crown;
    out.uv = at.uv;
    out.colour = vec4(at.colour, at.high);
    out.crown_reach = at.crown_reach;
    out.instance = corner.instance;
    out.left = at.left;
    return out;
}

struct Drawn {
    @location(0) colour: vec4<f32>,
    @if(SEVERAL_SAMPLES)
    @builtin(sample_mask) samples: u32,
}

@fragment
fn fragment(in: Passed) -> Drawn {
    let here = leaf(in.uv, in.left);
    let colour = by_power(min(here.colour * in.colour.rgb * kind.look.w, vec3(1.0)));

    var surface = pbr_input_new();
    surface.frag_coord = in.position;
    surface.world_position = vec4(in.place, 1.0);
    surface.V = calculate_view(surface.world_position, false);
    // A leaf is seen from both sides.
    let facing = normalize(in.normal);
    let side = facing * select(-1.0, 1.0, dot(facing, surface.V) >= 0.0);
    surface.world_normal = normalize(in.crown);
    surface.N = normalize(mix(side, surface.world_normal, kind.form.w));
    surface.flags = mesh[in.instance].flags;
    surface.material.base_color = vec4(colour, 1.0);
    // The shade in the corners, as the ground has it: of what a surface gives back, only the light around is darkened, never
    // the light of a lamp. The curve is Bevy's own, so that a plant and the ground agree on how dark a corner is.
    @if(SCREEN_SPACE_AMBIENT_OCCLUSION) {
        let at = vec2<i32>(in.position.xy - view.viewport.xy);
        let found = textureLoad(screen_space_ambient_occlusion_texture, at, 0i).r;
        surface.diffuse_occlusion = ssao_multibounce(found, colour);
    }

    let view_z = position_world_to_view(in.place).z;
    // The lamps come first, as in `lit`: the other way round Mesa's software driver crashes in a surface with holes.
    let lamps = of_lamps_on(surface, view_z);
    let sun = of_sun(surface, view_z, in.crown_reach);
    let light = lamps.light + sun;
    var hue = lamps.hue;
    if hue > 0.0 {
        // Of the sun the lamps know nothing.
        let others = lamps.light + colour * values.around.rgb * surface.diffuse_occlusion;
        hue *= pow(brightest(others) / max(brightest(others + sun), 1e-6), 1.0 / POWER);
    }
    // Little light comes down to the foot between the others.
    let open = mix(1.0 - kind.look.z, 1.0, smoothstep(0.0, 0.8, in.colour.a));
    let pixel = Pixel(
        light * view.exposure * open,
        colour * open * surface.diffuse_occlusion,
        in.place,
        hue,
    );

    var out: Drawn;
    @if(SEVERAL_SAMPLES)
    out.samples = here.samples;
    let seen = vec4(in_place(pixel, view.world_position, values), 1.0 - mark_of_lamps(pixel, view.world_position, values));
    out.colour = main_pass_post_lighting_processing(surface, seen);
    return out;
}

/// The light of the lamps, as every other surface has it, but without any gloss.
fn of_lamps_on(surface: PbrInput, view_z: f32) -> OfLamps {
    var input: LightingInput;
    input.layers[LAYER_BASE].NdotV = max(dot(surface.N, surface.V), 0.0001);
    input.layers[LAYER_BASE].N = surface.N;
    input.layers[LAYER_BASE].R = reflect(-surface.V, surface.N);
    input.layers[LAYER_BASE].perceptual_roughness = 1.0;
    input.layers[LAYER_BASE].roughness = 1.0;
    input.P = surface.world_position.xyz;
    input.V = surface.V;
    input.diffuse_color = surface.material.base_color.rgb;
    // A plant mirrors nothing, so what is mirrored has no share. But the gloss is divided by the sum of these two, and by 0 it is no
    // number, which is drawn as black.
    input.F_ab = vec2(1.0, 0.0);
    let has_shadows = (surface.flags & MESH_FLAGS_SHADOW_RECEIVER_BIT) != 0u;
    return of_lamps_alone(surface, &input, view_z, has_shadows, values);
}

/// The light of the sun on a leaf and through it. Both need the same shadow, so they are worked out together.
fn of_sun(surface: PbrInput, view_z: f32, crown_reach: f32) -> vec3<f32> {
    let colour = surface.material.base_color.rgb;
    let brightest = max(max(colour.r, colour.g), max(colour.b, 0.0001));
    // The green and the yellow of a leaf come through, and the blue stays in it.
    let deep = colour * mix(vec3(1.0), colour / brightest, 0.7);
    let has_shadows = (surface.flags & MESH_FLAGS_SHADOW_RECEIVER_BIT) != 0u;
    // Plants have one look into the map of the sun for the light of clouds too. The shade in the corners darkens it, as it
    // does on the ground.
    let of_clouds = colour * values.above.rgb * (0.5 + 0.5 * surface.N.y) * PI * surface.diffuse_occlusion;
    var sum = vec3(0.0);
    for (var id = 0u; id < lights.n_directional_lights; id++) {
        let sun = &lights.directional_lights[id];
        let to_sun = (*sun).direction_to_light.xyz;
        var light = colour * saturate(dot(surface.N, to_sun));
        if kind.look.y > 0.0 {
            // It is most when one looks against the sun.
            let against = saturate(dot(-surface.V, to_sun));
            light += deep * kind.look.y * (0.12 + 0.5 * against * against + 0.9 * pow(against, 12.0));
        }
        light = light * (*sun).color.rgb + of_clouds;
        if all(light <= vec3(0.0)) {
            continue;
        }
        if has_shadows && ((*sun).flags & DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) != 0u {
            // The two pictures of a tree would throw bands of shadow on each other. So a leaf is in the shadow that lies on the side of
            // the crown where the sun is.
            light *= sunlit(id, surface.world_position.xyz + to_sun * crown_reach * 1.3, surface.world_normal, view_z);
        }
        sum += light;
    }
    // What a surface gives back goes to all sides.
    return sum / PI;
}

/// How much of the sun reaches this place, from 0 to 1.
///
/// Bevy's own function looks into the shadow map in many places to give a shadow a soft edge. Among blades and leaves nobody sees that
/// edge, and it was a quarter of all that grass costs. So this looks once, where the card itself takes the middle of four.
fn sunlit(id: u32, place: vec3<f32>, normal: vec3<f32>, view_z: f32) -> f32 {
    let sun = &lights.directional_lights[id];
    let which = get_cascade_index(id, view_z);
    if which >= (*sun).num_cascades {
        return 1.0;
    }
    // As far off the surface as in Bevy's function, so that nothing throws a shadow on itself.
    let off = (*sun).shadow_normal_bias * (*sun).cascades[which].texel_size * normal
        + (*sun).shadow_depth_bias * (*sun).direction_to_light.xyz;
    let on_map = world_to_directional_light_local(id, which, vec4(place + off, 1.0));
    if on_map.w == 0.0 {
        return 1.0;
    }
    return sample_shadow_map_hardware(on_map.xy, on_map.z, i32((*sun).depth_texture_base_index + which));
}
