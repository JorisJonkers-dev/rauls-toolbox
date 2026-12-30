// SPDX-License-Identifier: GPL-3.0-only
//
// Where a plant stands, how it moves, and how much of it is drawn from afar. It does not know what stands there: every shape
// with its foot in the middle of the ground will do.

import bevy_pbr::render::{mesh_functions::get_tag, mesh_view_bindings::view};
import nvengine_wgpu_plants::wind::{Wind, bend, flutter, hills, sway, wind_at};
import nvengine_wgpu_seam::place::ViewValues;

/// One plant. The order is that of `Stand` in `stand.rs`.
struct Stand {
    /// Where its foot is.
    place: vec3<f32>,
    /// How many times as wide and as high it is as its shape.
    size: u32,
    /// How it is turned.
    rotation: vec2<u32>,
    /// By what its colours are multiplied.
    colour: u32,
    /// Its rank in its patch, and a number of its own.
    own: u32,
}

/// What all plants of a kind have in common. The order is that of `Numbers` in `material.rs`.
struct Kind {
    /// How high the shape is, where the plants are in their swing now and in the frame before, and how far the tip leans in a wind
    /// of full strength, in radians.
    swing: vec4<f32>,
    /// How far they are seen, how far their leaves move, how round the crown is, and how much of the light on a leaf is that on
    /// the whole crown.
    form: vec4<f32>,
    /// Below which alpha nothing is drawn, how much light comes through a leaf, how dark it is at the foot, and by what
    /// the colours of the picture are multiplied.
    look: vec4<f32>,
    /// The part of the picture that the shape shows: its left and upper side, and its right and lower side.
    edges: vec4<f32>,
}

/// What all plants have in common in a frame.
struct Moment {
    now: Wind,
    before: Wind,
    /// Where the plants are seen from. While shadows are drawn, the view is that of the sun, and the plants must not change for it.
    eye: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<storage, read> values: ViewValues;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var<storage, read> moment: Moment;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var<storage, read> kind: Kind;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var<storage, read> stands: array<Stand>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var picture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(5) var points: sampler;

/// A corner of a shape.
struct Corner {
    @builtin(instance_index) instance: u32,
    @location(0) place: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) colour: vec4<f32>,
    /// Which plant of its patch it belongs to.
    @location(4) number: u32,
}

/// The same corner where a plant stands.
struct Standing {
    place: vec3<f32>,
    /// What the picture has here.
    uv: vec2<f32>,
    /// Where the leaf faces.
    normal: vec3<f32>,
    /// Where the whole crown faces here.
    crown: vec3<f32>,
    colour: vec3<f32>,
    /// How high it is on the plant, from 0 to 1.
    high: f32,
    /// How far the crown reaches to the sides, in metres. Grass has none.
    crown_reach: f32,
    /// How much is left of a flat picture that turns its edge to the eye, from 0 to 1. It is 1 for everything else.
    left: f32,
}

/// `LARGEST` and `BRIGHTEST` of `stand.rs`.
const LARGEST: f32 = 128.0;
const BRIGHTEST: f32 = 2.0;
/// `FULL`, `SOFT` and `WIDEST` of `thin.rs`.
const FULL: f32 = 0.2;
const SOFT: f32 = 0.15;
const WIDEST: f32 = 1.8;
/// How far the leaves reach in and out at the side where a picture is cut, how many clumps of them are side by side in it, and how many
/// twigs in a clump.
const RAGGED: f32 = 0.6;
const CLUMPS: f32 = 9.0;
const TWIGS: f32 = 3.0;

/// The corner in this frame.
///
/// The number of the instance is given by itself: with Direct3D 12 the compiler of the shaders adds the first number of a draw only
/// where the entry point reads it, and a function that takes the whole corner has the number of another thing (naga 30.0.2).
fn standing(corner: Corner, instance: u32) -> Standing {
    return at_moment(corner, instance, moment.now, kind.swing.y);
}

/// Where the corner was in the frame before.
fn stood(corner: Corner, instance: u32) -> vec3<f32> {
    return at_moment(corner, instance, moment.before, kind.swing.z).place;
}

fn at_moment(corner: Corner, instance: u32, wind: Wind, turn: f32) -> Standing {
    let stand = stands[get_tag(instance) + corner.number];
    let own = unpack2x16unorm(stand.own);

    // How much is left of the grass this far away. The plants that are too many get smaller until they are gone, and the others a
    // little wider, so nobody sees where it gets thinner or where it ends.
    let left = left_at(distance(stand.place.xz, moment.eye.xz));
    let whole = smoothstep(0.0, 1.0, (left * (1.0 + SOFT) - own.x) / SOFT);
    let wider = min(inverseSqrt(max(left, 0.001)), WIDEST);
    let size = unpack2x16unorm(stand.size) * LARGEST * whole;
    let scale = vec3(size.x * wider, size.y, size.x * wider);

    let rotation = normalize(vec4(unpack2x16unorm(stand.rotation.x), unpack2x16unorm(stand.rotation.y)) * 2.0 - 1.0);
    let push = wind_at(stand.place.xz, wind);
    let lean = sway(push, turn, own.y) * kind.swing.w;
    let back = vec4(-rotation.xyz, rotation.w);
    var at = corner.place * scale;
    var uv = corner.uv;
    var left_of_it = 1.0;
    if kind.form.z > 0.0 {
        // A flat picture that is seen from its edge is a line that nobody would take for a tree. So it is cut from both sides until it is
        // gone. What is left is the middle of the same tree that the other one, which crosses it, shows from the front then. That goes by
        // the view that is drawn: the sun has its own, and there both pictures stay, because a shadow with one more line in it is no fault.
        let to_eye = view.world_position.xz - stand.place.xz;
        let front = turned(rotation, corner.normal).xz;
        let seen = abs(dot(front, to_eye)) / max(length(to_eye), 0.001);
        let is_of_sun = view.clip_from_view[3][3] == 1.0;
        left_of_it = select(smoothstep(0.5, 0.7, seen), 1.0, is_of_sun);
        // `leaf` cuts it along its leaves. Here goes only what no leaf reaches.
        let reached = min(left_of_it * (1.0 + RAGGED), 1.0);
        at = vec3(at.x * reached, at.y, at.z * reached);
        uv.x = mix((kind.edges.x + kind.edges.z) * 0.5, uv.x, reached);
    }
    // A card has many blades side by side, and each of them bends from a root of its own. So the card is not turned as a board is.
    let bent = bend(
        vec3(0.0, at.y, 0.0), corner.normal, kind.swing.x * scale.y, turned(back, vec3(lean.x, 0.0, lean.y)).xz,
    );

    let up = turned(rotation, vec3(0.0, 1.0, 0.0));
    let high = saturate(corner.place.y / max(kind.swing.x, 0.0001));
    let shake = flutter(stand.place + at, wind.time.x, own.y) * length(push) * kind.form.y * high * whole;
    let place = stand.place + turned(rotation, bent.place + vec3(at.x, 0.0, at.z)) + shake;
    let middle = stand.place + up * kind.swing.x * scale.y * 0.4;
    let out = (place - middle) / max(length(place - middle), 0.0001);

    let tint = unpack4x8unorm(stand.colour).rgb;
    return Standing(
        place,
        uv,
        turned(rotation, bent.normal),
        normalize(mix(up, out, kind.form.z) + up * 0.001),
        corner.colour.rgb * tint * tint * BRIGHTEST,
        high,
        kind.form.z * size.x * 0.5,
        left_of_it,
    );
}

/// How much of the grass is left so far away, from 1 to 0.
fn left_at(away: f32) -> f32 {
    let far = saturate((away / max(kind.form.x, 0.001) - FULL) / (1.0 - FULL));
    return (1.0 - far) * (1.0 - far);
}

fn turned(by: vec4<f32>, way: vec3<f32>) -> vec3<f32> {
    let twice = 2.0 * cross(by.xyz, way);
    return way + by.w * twice + cross(by.xyz, twice);
}

/// A pixel of a leaf.
struct Leaf {
    colour: vec3<f32>,
    /// The samples of the pixel in which it is, one bit for each.
    samples: u32,
}

/// The colour of the picture, or nothing where it has a hole.
///
/// In a smaller copy of the picture thin blades have less alpha, and with one cut for all of them grass would be bald from afar. So the
/// alpha counts for more the smaller the copy is.
///
/// Near the player a point of the picture is larger than a pixel. Then `rounded` says where the leaf ends.
///
/// The smaller copies are also why the picture is not read right up to its edges. Beyond them it goes on from the other side, or with
/// another tree, and then the roots of the blades would be seen above their tips.
///
/// A picture that is cut from its sides ends there in clumps of leaves (`is_left`).
///
/// MSAA alone makes no edge smooth that is cut out of a picture, because the card asks once for each pixel. So the alpha says in how many
/// of the samples the leaf is. Both shaders of a plant ask here, so what stands before the others is the same in both.
fn leaf(uv: vec2<f32>, left: f32) -> Leaf {
    let size = vec2<f32>(textureDimensions(picture));
    let right = dpdx(uv);
    let down = dpdy(uv);
    let step = max(length(right * size), length(down * size));
    let copy = max(log2(max(step, 0.0001)), 0.0);
    let half = min(exp2(copy) / size, (kind.edges.zw - kind.edges.xy) * 0.5);
    let inside = clamp(uv, kind.edges.xy + half, kind.edges.zw - half);
    let colour = textureSampleGrad(picture, points, inside, right, down);
    var alpha = colour.a * (1.0 + copy * 0.25);
    let near = 1.0 - smoothstep(0.5, 1.0, step);
    if kind.form.z > 0.0 && near > 0.0 {
        alpha = mix(alpha, rounded(inside, size), near);
    }
    if left < 1.0 {
        alpha = min(alpha, kind.look.x + is_left(uv, left, step / size.x));
    }
    var samples = 0xffffffffu;
    @if(SEVERAL_SAMPLES) {
        // The edge is one pixel wide, however large a point of the picture is.
        samples = samples_of(saturate((alpha - kind.look.x) / max(fwidth(alpha), 0.0001) + 0.5));
    }
    @else {
        if alpha < kind.look.x {
            samples = 0u;
        }
    }
    if samples == 0u {
        discard;
    }
    return Leaf(colour.rgb, samples);
}

/// Whether this point is left of a picture that is cut from both sides: below 0 it is gone.
///
/// A straight cut runs down through the whole crown, and close to a tree everybody sees it. So each clump goes at a moment of its own,
/// the outer ones first, and each twig of it too: clumps alone are now and then level with the ones above and below them. `step` is how
/// much of the picture a pixel has. What is no larger than that all goes at the same moment, or it would flicker.
fn is_left(uv: vec2<f32>, left: f32, step: f32) -> f32 {
    let part = kind.edges.zw - kind.edges.xy;
    let from_middle = abs((uv.x - kind.edges.x) / part.x * 2.0 - 1.0);
    // The clumps are as high as they are wide.
    let size = part.x / CLUMPS;
    let high = f32(textureDimensions(picture).y) / f32(textureDimensions(picture).x);
    let at = (uv - kind.edges.xy) * vec2(1.0, high) / size;
    let seen = saturate(size / (vec2(1.0, TWIGS) * max(step, 0.00001)) - 1.0);
    let own = mix(vec2(0.5), vec2(hills(at, 64), hills(at * TWIGS + 17.3, 64)), seen);
    return left * (1.0 + RAGGED) - (own.x + own.y) * 0.5 * RAGGED - from_middle;
}

/// The alpha of the largest copy, along a curve.
///
/// The card joins four points along straight lines, so the outline of a crown near the player has a stair at each point of its picture. A
/// curve through sixteen points has none. Four samples between the points give all sixteen, each with its weight. A leaf that is only one
/// point large has 0.44 left in its middle, so the alpha counts for a little more here, and it stays.
///
/// Grass stays as it is: its blades are one or two points wide, and the curve would take from them.
fn rounded(uv: vec2<f32>, size: vec2<f32>) -> f32 {
    let at = uv * size - 0.5;
    let first = floor(at);
    let part = at - first;
    let rest = 1.0 - part;
    let low = rest * rest * rest / 6.0;
    let high = part * part * part / 6.0;
    let left = low + (4.0 - 6.0 * part * part + 3.0 * part * part * part) / 6.0;
    let right = 1.0 - left;
    let before = (first - 0.5 + (left - low) / left) / size;
    let behind = (first + 1.5 + high / right) / size;
    let upper = left.x * alpha_at(before) + right.x * alpha_at(vec2(behind.x, before.y));
    let lower = left.x * alpha_at(vec2(before.x, behind.y)) + right.x * alpha_at(behind);
    return (left.y * upper + right.y * lower) * 1.25;
}

fn alpha_at(uv: vec2<f32>) -> f32 {
    let half = 0.5 / vec2<f32>(textureDimensions(picture));
    return textureSampleLevel(picture, points, clamp(uv, kind.edges.xy + half, kind.edges.zw - half), 0.0).a;
}

/// So large a part of the samples of a pixel, whether it has 2, 4 or 8.
@if(SEVERAL_SAMPLES)
fn samples_of(share: f32) -> u32 {
    // The first two are half of all apart from each other, the first four a quarter, and so on.
    let order = array(0.0, 4.0, 2.0, 6.0, 1.0, 5.0, 3.0, 7.0);
    var samples = 0u;
    for (var n = 0u; n < 8u; n++) {
        if share * 8.0 > order[n] + 0.5 {
            samples |= 1u << n;
        }
    }
    return samples;
}
