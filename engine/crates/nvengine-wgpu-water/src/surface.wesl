// SPDX-License-Identifier: GPL-3.0-only
//
// The surface of a water.

import bevy_pbr::render::{forward_io::VertexOutput, mesh_view_bindings::{lights, view}};
import bevy_pbr::prepass::utils::prepass_depth;
import nvengine_wgpu_seam::place::{Pixel, ViewValues, in_place};
import nvengine_wgpu_water::sky::{Sky, colour_of_sky};
import nvengine_wgpu_water::water::{DEEPEST, PI, Ruffle, Water, around_in_water, depth_of, hides, light_on_level, ruffle};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<storage, read> values: ViewValues;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var<storage, read> water: Water;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var<storage, read> sky: Sky;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var noise: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var noise_sampler: sampler;

/// The mirror image, seen from below the water.
struct Mirror {
    picture_from_world: mat4x4<f32>,
    /// How high the water is that has it.
    height: f32,
    /// 1 when there is one, and 0 otherwise.
    is_there: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(5) var<storage, read> mirror: Mirror;
@group(constants::MATERIAL_BIND_GROUP) @binding(6) var mirror_image: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(7) var mirror_sampler: sampler;

/// What is mirrored is so far away, in metres. For flat water it makes no difference. In waves it is right for what is that far, and
/// what is closer is bent too much.
const FAR: f32 = 40.0;
/// How much of the way is made slower in water than in air.
const DENSE: f32 = 1.33;
/// The mirror image comes in over so many metres of water, because it would have an edge at the shore otherwise.
const EDGE: f32 = 0.04;

/// How deep the ground is below the surface in the direction in which the pixel looks.
fn depth_below(place: vec3<f32>, position: vec4<f32>) -> f32 {
    @if(DEPTH_PREPASS) {
        let ground = prepass_depth(position, 0u);
        if ground > 0.0 {
            // The depth in the picture is one over the distance, so the two give how much longer the way to the ground is.
            let longer = position.z / ground - 1.0;
            return clamp((view.world_position.y - place.y) * longer, 0.0, DEEPEST);
        }
    }
    return DEEPEST;
}

/// A colour of the surface as it is seen from the camera.
fn from_here(colour: vec3<f32>, place: vec3<f32>) -> vec3<f32> {
    return in_place(Pixel(colour, vec3(0.0), place), view.world_position, values);
}

/// How much of the light that comes from this side is mirrored.
fn share_of_mirror(across: f32) -> f32 {
    return clamp(water.mirror.a + water.above.w * pow(1.0 - across, 5.0), 0.0, 1.0);
}

/// What the sun and the moon add: on each of the many small slopes one sees them where the slope fits.
fn glitter(normal: vec3<f32>, to_eye: vec3<f32>, unseen: f32) -> vec3<f32> {
    // The narrower the light, the smoother is the water between the waves that are seen.
    let rough = unseen + 2.0 / (water.deep.a + 2.0);
    var sum = vec3(0.0);
    for (var i = 0u; i < lights.n_directional_lights; i++) {
        let one = &lights.directional_lights[i];
        let to_light = (*one).direction_to_light;
        let up = dot(normal, to_light);
        if up <= 0.0 {
            continue;
        }
        let half_way = normalize(to_light + to_eye);
        let fits = max(dot(normal, half_way), 1.0e-3);
        let square = fits * fits;
        // How many of the slopes lie so, when they are spread as those of water are.
        let slopes = exp((square - 1.0) / (square * rough)) / (PI * rough * square * square);
        let from_side = max(up, max(dot(normal, to_eye), 0.0));
        let share = share_of_mirror(max(dot(half_way, to_eye), 0.0));
        sum += (*one).color.rgb * (slopes * share * up / (4.0 * from_side));
    }
    return sum * view.exposure;
}

/// What is seen in one direction from a place on the water: the mirror image, or the sky where there is none.
fn seen_in(place: vec3<f32>, to: vec3<f32>) -> vec3<f32> {
    let sky = from_here(colour_of_sky(sky, to), place);
    if mirror.is_there == 0.0 || abs(place.y - mirror.height) > 0.01 {
        return sky;
    }
    let at = mirror.picture_from_world * vec4(place + to * FAR, 1.0);
    let on_picture = vec2(at.x, -at.y) / max(at.w, 1.0e-3) * 0.5 + 0.5;
    // Past the sides of the picture there is the sky again, and it comes in slowly.
    let inside = min(on_picture, 1.0 - on_picture);
    let share = smoothstep(0.0, 0.02, min(inside.x, inside.y));
    // It has the fog of the whole way in it already.
    let things = textureSampleLevel(mirror_image, mirror_sampler, on_picture, 0.0).rgb;
    return mix(sky, things, share);
}

/// The surface seen from in the water. Straight up one sees through it. Farther to the side than 49 degrees it mirrors all light, and
/// there it shows the water below it.
fn from_below(place: vec3<f32>, to_eye: vec3<f32>, surface: Ruffle) -> vec4<f32> {
    let normal = normalize(vec3(surface.slope.x, -1.0, surface.slope.y));
    let across = clamp(dot(normal, to_eye), 0.0, 1.0);
    // How far to the side the light goes in the air, as a square of its sine. Past 1 it does not come out.
    let aslant = DENSE * DENSE * (1.0 - across * across);
    let in_air = sqrt(max(1.0 - aslant, 0.0));
    let share = share_of_mirror(in_air);
    let mirrored = select(share, 1.0, aslant >= 1.0);
    let colour = around_in_water(water, reflect(-to_eye, normal), values.around.rgb);
    return vec4(colour * mirrored, mirrored);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let place = in.world_position.xyz;
    let right = dpdx(place.xz);
    let down = dpdy(place.xz);
    let to_eye = normalize(view.world_position - place);
    let deep = depth_below(place, in.position);
    // Light goes steeper through water than through the air.
    let aslant = (1.0 - to_eye.y * to_eye.y) / (DENSE * DENSE);
    let way = deep / sqrt(1.0 - aslant);
    let hidden = hides(water.shallow.a, water.above, way);
    let colour = mix(water.shallow.rgb, water.deep.rgb, depth_of(water.above, way));
    let lit = from_here(colour * light_on_level(values.around.rgb), place);

    if to_eye.y < 0.0 {
        return from_below(place, to_eye, ruffle(water, noise, noise_sampler, place.xz, right, down));
    }
    let surface = ruffle(water, noise, noise_sampler, place.xz, right, down);
    let normal = normalize(vec3(-surface.slope.x, 1.0, -surface.slope.y));
    // From far away one looks at the sides of waves that turn to the eye, and not along the water.
    let across = max(dot(normal, to_eye), 0.0);
    let share = share_of_mirror(min(sqrt(across * across + 0.5 * surface.unseen), 1.0));
    let at_shore = 1.0 - exp(-deep / EDGE);
    let mirrored = share * at_shore;
    var to_sky = reflect(-to_eye, normal);
    // What a wave throws down comes up again from the next one.
    to_sky.y = abs(to_sky.y);
    let above = seen_in(place, to_sky) * water.mirror.rgb;
    let sparks = from_here(glitter(normal, to_eye, surface.unseen), place) - from_here(vec3(0.0), place);

    let seen = above * mirrored + sparks * at_shore + lit * hidden * (1.0 - mirrored);
    return vec4(seen, 1.0 - (1.0 - mirrored) * (1.0 - hidden));
}
