// SPDX-License-Identifier: GPL-3.0-only
//
// What the wind does to a thing that stands or hangs in it. The same rule in plain Rust is in `wind.rs`, and its tests hold for both.
//
// This file needs nothing else of the crate, so grass, trees, flags, cloth, signs and hanging lamps can all use it:
//
//     let push = wind_at(place.xz, wind);                      how strong it blows there, and where to
//     let lean = sway(push, turn, own);                        how far a thing leans that swings by itself
//     let bent = bend(at, normal, height, lean * soft);        a thing that is held at one end, as a stem or a pole is
//     place += flutter(place, wind.time.x, own) * push_length; the small and quick movement of leaves and of cloth
//
// Without wind each of them moves nothing.

/// The wind at one moment. The order is that of `Wind::numbers` in `wind.rs`.
struct Wind {
    /// Where it blows to, east and south. It is as long as the wind is strong, from 0 to 1.
    push: vec2<f32>,
    /// How far the gusts have come by now, east and south, in metres. It starts again at `ROUND`.
    way: vec2<f32>,
    /// The seconds, which start again too. The other three are free.
    time: vec4<f32>,
}

/// A point of a thing that was bent.
struct Bent {
    place: vec3<f32>,
    normal: vec3<f32>,
}

/// A whole turn.
const TURN: f32 = 6.283185307179586;
/// The sides of the squares of the large gusts and of the small ones, in metres.
const LARGE: f32 = 16.0;
const SMALL: f32 = 4.0;
/// After so many squares the gusts repeat, which is after 4096 metres for both.
const LARGE_REPEAT: i32 = 256;
const SMALL_REPEAT: i32 = 1024;
/// How much of the wind blows between two gusts.
const BETWEEN: f32 = 0.3;

/// How strong it blows at a place on the ground, and where to. The gusts run over the land with the wind, so what stands side by side
/// moves together.
fn wind_at(place: vec2<f32>, wind: Wind) -> vec2<f32> {
    return wind.push * mix(BETWEEN, 1.0, gust(place, wind.way));
}

/// The gust at a place, from 0 between two of them to 1 in the middle of one.
fn gust(place: vec2<f32>, way: vec2<f32>) -> f32 {
    let large = hills((place - way) / LARGE, LARGE_REPEAT);
    // Small ones are slower, so one never sees a pattern that is only pushed along.
    let small = hills((place - way * 0.5) / SMALL, SMALL_REPEAT);
    return smoothstep(0.25, 0.75, large * 0.7 + small * 0.3);
}

/// Soft hills from 0 to 1 with one height for each corner of a square.
fn hills(at: vec2<f32>, repeat: i32) -> f32 {
    let corner = floor(at);
    let within = at - corner;
    let share = within * within * (3.0 - 2.0 * within);
    let first = vec2<i32>(corner);
    let north = mix(chance(first, repeat), chance(first + vec2(1, 0), repeat), share.x);
    let south = mix(chance(first + vec2(0, 1), repeat), chance(first + vec2(1, 1), repeat), share.x);
    return mix(north, south, share.y);
}

/// A number from 0 to 1 that belongs to a corner.
fn chance(corner: vec2<i32>, repeat: i32) -> f32 {
    let at = vec2<u32>(corner & vec2(repeat - 1));
    var mixed = (at.x + at.y * u32(repeat) + 1u) * 0x9e3779b9u;
    mixed = (mixed ^ (mixed >> 15u)) * 0x9e3779b9u;
    mixed = (mixed ^ (mixed >> 13u)) * 0x9e3779b9u;
    return f32(mixed >> 16u) / 65535.0;
}

/// How far a thing leans that swings while it is pushed. `turn` is where it is in its swing, from 0 to 1, and `own` moves it on a
/// little, so that two things side by side are not the same.
fn sway(push: vec2<f32>, turn: f32, own: f32) -> vec2<f32> {
    let along = sin((turn + own) * TURN);
    let across = sin((turn * 2.0 + own * 3.0) * TURN);
    return push * (0.7 + 0.3 * along) + vec2(-push.y, push.x) * 0.15 * across;
}

/// A point of a thing that stands on its foot and bends like an arc. `at` is seen from the foot, with y along the thing, which is
/// `height` long. `lean` is how far its tip is turned, to x and to z, in radians. Its middle line keeps its length.
fn bend(at: vec3<f32>, normal: vec3<f32>, height: f32, lean: vec2<f32>) -> Bent {
    let whole = length(lean);
    // What is below the foot is in the ground.
    let up = max(at.y, 0.0);
    if whole < 0.0001 || height <= 0.0 {
        return Bent(at, normal);
    }
    let way = lean / whole;
    let angle = whole * up / height;
    let radius = height / whole;
    let turned = vec2(cos(angle), sin(angle));
    // The part of the point beside the middle line turns with it, and only along the way of the wind.
    let along = dot(at.xz, way);
    let beside = at.xz - way * along;
    // The same as 1 - cos(angle), which has no digits left for a small angle.
    let half = sin(angle * 0.5);
    let out = radius * 2.0 * half * half + along * turned.x;
    let high = radius * turned.y - along * turned.y + min(at.y, 0.0);
    let leaning = dot(normal.xz, way);
    let level = leaning * turned.x + normal.y * turned.y;
    let side = normal.xz - way * leaning + way * level;
    return Bent(
        vec3(beside.x + way.x * out, high, beside.y + way.y * out),
        vec3(side.x, normal.y * turned.x - leaning * turned.y, side.y),
    );
}

/// Where the quick movement of leaves takes a point, for a wind of full strength and with a reach of 1. Points that are close to
/// each other move together.
fn flutter(place: vec3<f32>, time: f32, own: f32) -> vec3<f32> {
    let at = vec3(
        dot(place, vec3(1.7, 2.3, 0.9)) + time * 2.25,
        dot(place, vec3(-1.1, 1.9, 2.1)) + time * 2.875,
        dot(place, vec3(2.5, -0.7, 1.3)) + time * 3.625,
    );
    return sin((at + own) * TURN) * vec3(0.5, 0.3, 0.5);
}
