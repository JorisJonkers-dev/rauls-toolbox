// SPDX-License-Identifier: GPL-3.0-only
//
// The surface of a water.

import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::{lights, view, view_transmission_sampler, view_transmission_texture};
import bevy_pbr::render::mesh_view_types::DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT;
import bevy_pbr::render::shadows::fetch_directional_shadow;
import bevy_pbr::render::view_transformations::{position_ndc_to_world, uv_to_ndc};
import bevy_pbr::prepass::utils::prepass_depth;
import nvengine_wgpu_seam::light::{OF_BEVY, TO_LIGHT};
import nvengine_wgpu_seam::mixture::mixture::mixed;
import nvengine_wgpu_seam::numbers::{by_power, shown};
import nvengine_wgpu_seam::place::{ViewValues, added_behind_fog, behind_fog};
import nvengine_wgpu_water::sky::{Sky, colour_of_sky};
import nvengine_wgpu_water::water::{CLEAR, DEEPEST, PI, Ruffle, Water, around_in_water, depth_of, hides, light_on_level, ruffle};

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
    /// How much it counts: 0 when there is none, and 1 when it is all there.
    share: f32,
    /// In so many places a pixel looks into it at most.
    looks: f32,
    /// In so many steps the light is followed down to the ground.
    steps: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(5) var<storage, read> mirror: Mirror;
@group(constants::MATERIAL_BIND_GROUP) @binding(6) var mirror_image: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(7) var mirror_sampler: sampler;

/// What is mirrored is so far away, in metres. For flat water it makes no difference. In waves it is right for what is that far, and
/// what is closer is bent too much.
const FAR: f32 = 40.0;
/// The same for what stands before the sun. What is closer throws a shadow, and what is that far away does not.
const FAR_BEFORE_SUN: f32 = 400.0;
/// How much of the way is made slower in water than in air.
const DENSE: f32 = 1.33;
/// So many times the middle slope of the small waves the looks of a pixel go to both sides.
const SPREAD: f32 = 1.6;
/// The mirror image comes in over so many metres of water, because it would have an edge at the shore otherwise.
const EDGE: f32 = 0.04;
/// What is over the water, and not more than this over the light in it, belongs to the shore, in metres. A long step goes far under
/// the shore, so its length is added.
const BANK: f32 = 0.3;

/// What is below the surface in one pixel.
struct Ground {
    /// How deep it lies, in metres.
    deep: f32,
    /// Through how much water the light comes from there.
    way: f32,
    /// Where it is in the picture.
    pixel: vec2<f32>,
}

/// Where a place is in the picture or beside it, and its depth there.
fn on_picture(place: vec3<f32>) -> vec3<f32> {
    let clip = view.clip_from_world * vec4(place, 1.0);
    let part = vec2(clip.x, -clip.y) / clip.w * 0.5 + 0.5;
    return vec3(view.main_pass_viewport.xy + part * view.main_pass_viewport.zw, clip.z / clip.w);
}

/// The nearest pixel to a place on the picture or beside it.
fn inside(pixel: vec2<f32>) -> vec2<f32> {
    let first = view.main_pass_viewport.xy;
    return clamp(pixel, first + 0.5, first + view.main_pass_viewport.zw - 0.5);
}

@if(DEPTH_PREPASS)
/// The place that is seen in a pixel, when there is anything.
fn seen_at(pixel: vec2<f32>, depth: f32) -> vec3<f32> {
    let part = (pixel - view.main_pass_viewport.xy) / view.main_pass_viewport.zw;
    return position_ndc_to_world(vec3(uv_to_ndc(part), depth));
}

@if(DEPTH_PREPASS)
/// Whether the light would come from below the ground here. What stands far before the water is no ground: somebody who looks over a
/// lake does not make it shallow. The dry beach is.
fn is_below_ground(light: vec3<f32>, height: f32, step: f32) -> bool {
    let at = on_picture(light);
    let pixel = inside(at.xy);
    let depth = prepass_depth(vec4(pixel, at.z, 1.0), 0u);
    if depth <= at.z {
        return false;
    }
    let ground = seen_at(pixel, depth);
    return ground.y < height || ground.y - light.y < BANK + 2.0 * step;
}

@if(DEPTH_PREPASS)
/// Whether what is seen in a pixel lies below this height.
fn is_lower(pixel: vec2<f32>, height: f32) -> bool {
    let depth = prepass_depth(vec4(pixel, 0.0, 1.0), 0u);
    return depth > 0.0 && seen_at(pixel, depth).y < height;
}

@if(DEPTH_PREPASS)
/// A place in the picture where nothing but what lies in the water is seen: this one, the middle of its pixel or, when neither will
/// do, the other one. A colour between four pixels has a part of each, and one of them may show somebody before the water.
fn in_water(at: vec2<f32>, other: vec2<f32>, height: f32) -> vec2<f32> {
    let first = floor(at - 0.5) + 0.5;
    let above = is_lower(first, height) && is_lower(first + vec2(1.0, 0.0), height);
    if above && is_lower(first + vec2(0.0, 1.0), height) && is_lower(first + 1.0, height) {
        return at;
    }
    let nearest = floor(at) + 0.5;
    return select(other, nearest, is_lower(nearest, height));
}

/// The end of the way on the picture from one pixel to another. It gets shorter near the side of the picture, because past that there
/// is nothing: it never goes more than half as far as there is room.
fn within(start: vec2<f32>, to: vec2<f32>) -> vec2<f32> {
    let way = to - start;
    let first = view.main_pass_viewport.xy;
    let room = 0.5 * select(start - first, first + view.main_pass_viewport.zw - start, way > vec2(0.0));
    let part = way / max(room, vec2(0.5));
    let square = part * part;
    return start + way / sqrt(sqrt(1.0 + square * square));
}

/// Follows the light that comes out of the surface back to the ground. The direction is the one in which it is seen in the water.
fn ground_below(place: vec3<f32>, position: vec4<f32>, to: vec3<f32>) -> Ground {
    // After so many metres the water hides what it can.
    let longest = max(water.above.y, 4.0 * CLEAR);
    var found = Ground(longest * -to.y, longest, position.xy);
    @if(DEPTH_PREPASS) {
        var over = 0.0;
        var under = 0.0;
        for (var i = 1.0; i <= mirror.steps && under == 0.0; i += 1.0) {
            let part = i / mirror.steps;
            let way = longest * part * part;
            if is_below_ground(place + to * way, place.y, way - over) {
                under = way;
            } else {
                over = way;
            }
        }
        if under == 0.0 {
            let end = on_picture(place + to * longest);
            let straight = prepass_depth(position, 0u);
            if straight > 0.0 && prepass_depth(vec4(inside(end.xy), end.z, 1.0), 0u) > end.z {
                // Something before the water is in the way. So it is taken to be as deep as where one looks to.
                let deep = min(place.y - seen_at(position.xy, straight).y, found.deep);
                return Ground(deep, deep / -to.y, position.xy);
            }
            return found;
        }
        // The ground is between the two. Each time the half is taken in which it is.
        for (var i = 0; i < 5; i++) {
            let half_way = 0.5 * (over + under);
            if is_below_ground(place + to * half_way, place.y, under - over) {
                under = half_way;
            } else {
                over = half_way;
            }
        }
        let way = 0.5 * (over + under);
        let at = within(position.xy, on_picture(place + to * way).xy);
        found = Ground(way * -to.y, way, in_water(at, position.xy, place.y));
    }
    return found;
}

/// A colour of the surface as it is seen from the camera.
fn from_here(colour: vec3<f32>, place: vec3<f32>) -> vec3<f32> {
    return behind_fog(colour, place, view.world_position, values);
}

/// How much of the light that comes from this side is mirrored.
fn share_of_mirror(across: f32) -> f32 {
    return clamp(water.mirror.a + water.above.w * pow(1.0 - across, 5.0), 0.0, 1.0);
}

/// How much of the light of the moon its path on the water has, and how bright it is at most, as a part of the disc of the moon. A wave
/// that mirrors the moon is never brighter than the moon. But a night of the game has far more light than the disc that is drawn would
/// give, because nobody could play in the dark otherwise, and with all of that light the path would be white.
const MOONLIGHT: f32 = 0.03;
const PATH_OF_MOON: f32 = 0.5;

/// What is left of the light of the moon in the path on the water.
fn below_the_moon(light: vec3<f32>) -> vec3<f32> {
    let weak = light * MOONLIGHT;
    let most = PATH_OF_MOON * sky.moon_glow.w;
    return weak * most / max(most + max(weak.r, max(weak.g, weak.b)), 1.0e-6);
}

/// What the mirror image has in one place.
struct Shown {
    colour: vec3<f32>,
    /// 1 where a thing is seen, and 0 where the sky is.
    things: f32,
    /// How much the image counts here: 0 where there is none. Past its sides there is the sky again, and it comes in slowly.
    share: f32,
}

/// What the mirror image shows in one direction from a place on the water, when that is so far away. The size is that of the image to
/// look into: 0 is the whole one, and each after it is half as large.
fn in_image(place: vec3<f32>, to: vec3<f32>, far: f32, size: f32) -> Shown {
    if mirror.share == 0.0 || abs(place.y - mirror.height) > 0.01 {
        return Shown(vec3(0.0), 0.0, 0.0);
    }
    let at = mirror.picture_from_world * vec4(place + to * far, 1.0);
    let on_picture = vec2(at.x, -at.y) / max(at.w, 1.0e-3) * 0.5 + 0.5;
    let inside = min(on_picture, 1.0 - on_picture);
    let share = mirror.share * smoothstep(0.0, 0.02, min(inside.x, inside.y));
    let shown = textureSampleLevel(mirror_image, mirror_sampler, on_picture, size);
    return Shown(shown.rgb, clamp(shown.a, 0.0, 1.0), share);
}

/// What of the light of a sun is seen in a mirror. In a weather of the game the light of the sun is what a surface gets more than it
/// has in the shade, when the numbers of both are added: `light.wesl` of the seam. Before a mirror there is no such sum, so there it
/// has its number alone, and with that it is about half as strong.
fn of_itself(light: vec3<f32>) -> vec3<f32> {
    if values.wind.z == OF_BEVY {
        return light;
    }
    let white = view.exposure;
    let around = values.around.rgb;
    let number = pow((around + light / PI) * white, vec3(1.0 / TO_LIGHT)) - pow(around * white, vec3(1.0 / TO_LIGHT));
    return PI * pow(max(number, vec3(0.0)), vec3(TO_LIGHT)) / white;
}

/// How bright a wave with the sun in it is at most, in whites. With all of the light it would be hundreds of times as bright. Then a
/// wave that turns it aside would be white too, and by day the water under a high sun would be one white field.
const SUN_AT_MOST: f32 = 2.5;

/// What the sun and the moon add: on each of the many small slopes one sees them where the slope fits.
fn glitter(place: vec4<f32>, pixel: vec2<f32>, normal: vec3<f32>, to_eye: vec3<f32>, unseen: f32) -> vec3<f32> {
    // The narrower the light, the smoother is the water between the waves that are seen. The number belongs to the angle between the sun
    // and where the mirror looks. A slope turns that by twice its own angle, so for the slope the number is four times as large.
    let rough = unseen + 2.0 / (4.0 * water.deep.a + 2.0);
    let ahead = (view.view_from_world * place).z;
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
        let slopes = exp((square - 1.0) / (square * rough)) / (square * square);
        let from_side = max(up, max(dot(normal, to_eye), 0.0));
        let share = share_of_mirror(max(dot(half_way, to_eye), 0.0));
        // What a slope mirrors that fits.
        let most = share * up / (4.0 * PI * rough * from_side);
        var light = slopes;
        if ((*one).flags & DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) != 0u {
            light *= fetch_directional_shadow(i, place, vec3(0.0, 1.0, 0.0), ahead, pixel);
        }
        let before = in_image(place.xyz, to_light, FAR_BEFORE_SUN, 0.0);
        light *= 1.0 - before.things * before.share;
        let of_light = of_itself((*one).color.rgb) * most * view.exposure;
        let brightest = max(of_light.r, max(of_light.g, of_light.b));
        let of_sun = of_light * min(1.0, SUN_AT_MOST / max(brightest, 1.0e-6));
        let is_moon = sky.moon.w > 0.0 && dot(to_light, sky.moon.xyz) > dot(to_light, sky.sun.xyz);
        sum += select(of_sun * light, below_the_moon(of_light * light), is_moon);
    }
    return sum;
}

/// What is seen in one direction from a place on the water: the mirror image, or the sky where there is none.
fn seen_in(place: vec3<f32>, to: vec3<f32>, size: f32) -> vec3<f32> {
    // It has the fog of the whole way in it already.
    let image = in_image(place, to, FAR, size);
    if image.share == 1.0 {
        return image.colour;
    }
    let sky = from_here(colour_of_sky(sky, to, values), place);
    return mix(sky, image.colour, image.share);
}

/// What a pixel of the surface mirrors, with all the waves that are too small to be seen in it. They are taken in the direction in
/// which one looks, because there they draw the image out.
///
/// `right` and `down` are how much the slope changes to the next pixels, and `pixel` how far apart their directions are. One step can
/// turn the light past a whole house. So the looks of a pixel are spread over all of it, and there are more of them the more of the
/// image lies in it. When even the most do not see all of it, each looks into a smaller image, or the edges there would fall apart
/// into dots.
fn mirrored_in(
    place: vec3<f32>,
    to_eye: vec3<f32>,
    surface: Ruffle,
    right: vec2<f32>,
    down: vec2<f32>,
    pixel: f32,
) -> vec3<f32> {
    let along = to_eye.xz / max(length(to_eye.xz), 1.0e-3);
    let steep = sqrt(0.5 * surface.unseen);
    // How many pixels of the picture are mirrored in this one, to both sides. A slope turns the light by twice as much.
    let sides = 2.0 * vec2(length(right), length(down)) / max(pixel, 1.0e-6);
    let long = max(sides.x, sides.y) + 4.0 * SPREAD * steep / max(pixel, 1.0e-6);
    // One look sees two pixels of the image, because it mixes those around it.
    let looks = clamp(ceil(0.5 * long), 1.0, mirror.looks);
    let one = max(long / looks, min(sides.x, sides.y));
    let smaller = f32(textureDimensions(mirror_image).y) / view.main_pass_viewport.w;
    let size = log2(max(0.5 * one * smaller, 1.0));
    var sum = vec4(0.0);
    for (var i = 0.5; i < looks; i += 1.0) {
        // Slopes of the same number each, when they are spread as those of water are.
        let part = i / looks;
        let more = steep * log(part / (1.0 - part)) / 1.7;
        // The first look is in the middle of the pixel, and these steps never come back to the same place.
        let aside = fract(vec2(0.7549, 0.5698) * (i - 0.5) + 0.5) - 0.5;
        let slope = surface.slope + along * more + right * aside.x + down * aside.y;
        let normal = normalize(vec3(-slope.x, 1.0, -slope.y));
        var to_sky = reflect(-to_eye, normal);
        // What a wave throws down comes up again from the next one.
        to_sky.y = abs(to_sky.y);
        // The more a wave turns to the eye, the more one sees of it.
        let seen = max(dot(normal, to_eye), 1.0e-3);
        sum += vec4(seen_in(place, to_sky, size), 1.0) * seen;
    }
    return sum.rgb / sum.a;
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
    let colour = around_in_water(water, reflect(-to_eye, normal), values.around.rgb + values.above.rgb);
    return vec4(mixed(colour) * mirrored, mirrored);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let place = in.world_position.xyz;
    let right = dpdx(place.xz);
    let down = dpdy(place.xz);
    let to_eye = normalize(view.world_position - place);
    let surface = ruffle(water, noise, noise_sampler, place.xz, right, down);
    let slope_right = dpdx(surface.slope);
    let slope_down = dpdy(surface.slope);
    let pixel = length(dpdx(to_eye));
    if to_eye.y < 0.0 {
        return from_below(place, to_eye, surface);
    }
    let normal = normalize(vec3(-surface.slope.x, 1.0, -surface.slope.y));
    let ground = ground_below(place, in.position, refract(-to_eye, normal, 1.0 / DENSE));
    let hidden = hides(water.shallow.a, water.above, ground.way);
    let colour = mix(water.shallow.rgb, water.deep.rgb, depth_of(water.above, ground.way));
    let light = light_on_level(values.around.rgb + values.above.rgb);
    let lit = from_here(shown(by_power(colour) * light), place);

    // From far away one looks at the sides of waves that turn to the eye, and not along the water.
    let across = max(dot(normal, to_eye), 0.0);
    let share = share_of_mirror(min(sqrt(across * across + 0.5 * surface.unseen), 1.0));
    let at_shore = 1.0 - exp(-ground.deep / EDGE);
    let mirrored = share * at_shore;
    // A record can say that a part of what it mirrors is one colour of its own. The sun belongs to the other part.
    let image = mirrored_in(place, to_eye, surface, slope_right, slope_down, pixel);
    let above = mix(from_here(shown(by_power(water.mirror.rgb) * light), place), image, water.below.w);
    let sparks = glitter(in.world_position, in.position.xy, normal, to_eye, surface.unseen) * water.below.w;
    let sparks_here = added_behind_fog(sparks, place, view.world_position, values);

    let body = above * mirrored + lit * hidden * (1.0 - mirrored);
    let through = (1.0 - mirrored) * (1.0 - hidden);
    @if(BENDS) {
        let part = ground.pixel / vec2<f32>(textureDimensions(view_transmission_texture));
        let behind = textureSampleLevel(view_transmission_texture, view_transmission_sampler, part, 0.0).rgb;
        return vec4(body + sparks_here * at_shore + behind * through, 1.0);
    }
    let hides = 1.0 - through;
    // What the sun and the moon add on the waves hides nothing of what is behind it, so it is not divided by the share that the
    // water hides. It would be lost where the water hides nothing, as it is when a record says that it mirrors all of the light
    // from the side.
    return vec4(mixed(body / max(hides, 1.0e-4)) * hides + mixed(sparks_here * at_shore), hides);
}
