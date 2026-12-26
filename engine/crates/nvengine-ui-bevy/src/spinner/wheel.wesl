// SPDX-License-Identifier: GPL-3.0-only
//
// A roulette wheel at a slant: a bowl of polished wood, eight brass studs, a rotor with 37 pockets that turns, a brass spindle
// with four arms, and a ball of ivory.
//
// `state`: how far the rotor is turned (radians), how fast (radians for the time of one picture), how much is loaded, the light.
// `more[0]`: the ball: its angle (radians), how fast it is, how far it is from the middle, and how high.
//
// It is one body whose height is known at each distance from the middle, so a ray comes down to it in short steps.

import package::spinner::shapes::{Sample, Spin, TAU, BRASS, inside, number, over, paint, ramp, room, turned, wood};

/// How far the camera looks down, as a sine and a cosine.
const DOWN: f32 = 0.60;
const ALONG: f32 = 0.80;
/// How large the wheel is in the picture.
const SIZE: f32 = 0.62;
const POCKETS: f32 = 37.0;

const RIM: f32 = 1.98;
const TRACK: f32 = 1.70;
const ROTOR: f32 = 1.36;
const NUMBERS: f32 = 1.06;
const POCKET: f32 = 0.80;
const CONE: f32 = 0.78;

/// The height of the wheel at a distance from its middle.
fn height(r: f32) -> f32 {
    // The rim is round, and its track is a hollow.
    if (r > 1.80) {
        let x = (r - 1.90) / 0.10;
        return 0.115 + 0.06 * (1.0 - x * x) - 0.01 * (x + 1.0);
    }
    if (r > ROTOR + 0.02) {
        let x = (r - ROTOR) / (1.80 - ROTOR);
        return mix(-0.16, 0.115, x * x * (1.6 - 0.6 * x));
    }
    if (r > NUMBERS) {
        return mix(-0.19, -0.155, (r - NUMBERS) / (ROTOR - NUMBERS));
    }
    if (r > POCKET) {
        let x = (r - POCKET) / (NUMBERS - POCKET);
        return -0.19 - 0.10 * ramp(0.0, 0.18, x) * ramp(1.0, 0.82, x);
    }
    // The cone, with a step for its brass ring.
    let x = r / CONE;
    return mix(0.06, -0.185, pow(x, 0.75)) + 0.012 * ramp(0.66, 0.62, r);
}

/// How far the outside of the bowl is from the middle at this height. It goes in below the rim like that of a dish.
fn outline(y: f32) -> f32 {
    let low = saturate((0.10 - y) / 0.54);
    return RIM - 0.46 * low * low * low - 0.04 * low;
}

fn bowl(q: vec3<f32>) -> f32 {
    let r = length(q.xz);
    return max((q.y - height(r)) * 0.78, max(r - outline(q.y), -0.44 - q.y) * 0.75);
}

fn rod(q: vec3<f32>, a: vec3<f32>, b: vec3<f32>, wide: f32) -> f32 {
    let along = b - a;
    let h = saturate(dot(q - a, along) / dot(along, along));
    return length(q - a - along * h) - wide;
}

/// The spindle in the middle, with its arms.
fn spindle(q: vec3<f32>, turn: f32) -> f32 {
    let r = length(q.xz);
    // A column that gets thinner, a plate, and a knob.
    var d = max(r - mix(0.17, 0.075, ramp(0.0, 0.42, q.y)), q.y - 0.62);
    d = min(d, length(vec2(max(r - 0.12, 0.0), q.y - 0.34)) - 0.035);
    d = min(d, length(q - vec3(0.0, 0.68, 0.0)) - 0.10);
    var a = turned(q.xz, turn);
    // Four arms are one, seen from four sides.
    if (abs(a.x) < abs(a.y)) { a = vec2(a.y, a.x); }
    let arm = vec3(abs(a.x), q.y, a.y);
    d = min(d, rod(arm, vec3(0.06, 0.34, 0.0), vec3(0.42, 0.40, 0.0), 0.030));
    d = min(d, length(arm - vec3(0.46, 0.41, 0.0)) - 0.066);
    return d;
}

/// The studs on the slope: long diamonds, one along the slope and the next across it.
fn stud(r: f32, angle: f32) -> f32 {
    let eighth = TAU / 8.0;
    let which = round(angle / eighth);
    let off = (angle - which * eighth) * r;
    let lies = (i32(which) & 1) == 0;
    let p = vec2(r - 1.60, off);
    let half = select(vec2(0.045, 0.130), vec2(0.130, 0.045), lies);
    let q = abs(p) / half;
    return (q.x + q.y - 1.0) * min(half.x, half.y);
}

/// From 1 to 10 and from 19 to 28 the odd ones are red, and between those the even ones.
fn is_red(n: i32) -> bool {
    let odd = (n & 1) == 1;
    return odd == (n <= 10 || (n >= 19 && n <= 28));
}

/// The numbers in the order in which they stand on a wheel with one zero.
fn number_at(pocket: i32) -> i32 {
    let order = array<i32, 37>(0, 32, 15, 19, 4, 21, 2, 25, 17, 34, 6, 27, 13, 36, 11, 30, 8, 23, 10, 5, 24, 16, 33, 1, 20,
        14, 31, 9, 22, 18, 29, 7, 28, 12, 35, 3, 26);
    return order[pocket];
}

fn cloth(n: i32) -> vec3<f32> {
    if (n == 0) { return vec3(0.015, 0.20, 0.07); }
    if (is_red(n)) { return vec3(0.50, 0.020, 0.012); }
    return vec3(0.012, 0.011, 0.012);
}

struct Stuff {
    colour: vec3<f32>,
    /// How much of the room it mirrors when it is seen from above, and whether that has its colour.
    mirrors: f32,
    is_metal: f32,
}

fn stuff_at(q: vec3<f32>, r: f32, angle: f32, turn: f32, px: f32) -> Stuff {
    if (r > ROTOR) {
        let across = vec2(angle * 1.4, r * 0.8);
        if (r > 1.79 || q.y < height(r) - 0.035) {
            return Stuff(wood(across * vec2(1.0, 1.6), vec3(0.022, 0.005, 0.0025), vec3(0.135, 0.032, 0.009)), 0.09, 0.0);
        }
        // Where the ball runs the wood is lighter, and a line of brass is on each side.
        let slope = wood(across + 7.0, vec3(0.030, 0.007, 0.0025), vec3(0.185, 0.050, 0.013));
        let ring = max(inside(abs(r - 1.785) - 0.012, px), inside(abs(r - ROTOR - 0.03) - 0.022, px));
        let brass = max(ring, inside(stud(r, angle), px));
        return Stuff(mix(slope, BRASS, brass), mix(0.055, 0.85, brass), brass);
    }
    let own = angle - turn;
    let part = own / TAU * POCKETS;
    let pocket = i32(floor(part + 0.5));
    let n = number_at(((pocket % 37) + 37) % 37);
    let off = (part - round(part)) * TAU / POCKETS * r;
    let edge = (0.5 - abs(part - round(part))) * TAU / POCKETS * r;
    if (r > NUMBERS) {
        let letters = number(vec2(off, r - 0.5 * (ROTOR + NUMBERS)) / 0.076, n) * 0.076 - 0.015;
        var colour = mix(cloth(n), vec3(0.80, 0.74, 0.62), inside(letters, px));
        let brass = max(inside(edge - 0.006, px), inside(r - NUMBERS - 0.014, px));
        colour = mix(colour, BRASS, brass);
        return Stuff(colour, mix(0.07, 0.8, brass), brass);
    }
    if (r > POCKET) {
        let brass = max(inside(edge - 0.011, px), max(inside(r - POCKET - 0.014, px), inside(NUMBERS - 0.012 - r, px)));
        // It is dark at the ground of a pocket, and beside its walls.
        let deep = ramp(0.0, 0.05, edge) * 0.7 + 0.3;
        return Stuff(mix(cloth(n) * deep, BRASS * 0.9, brass), mix(0.02, 0.75, brass), brass);
    }
    let ring = inside(abs(r - 0.64) - 0.022, px);
    let grain = turned(vec2(r * cos(angle), r * sin(angle)), turn);
    // The cone is made of eight pieces of wood, light and dark.
    let piece = own / TAU * 8.0;
    let dark = f32(i32(floor(piece)) & 1);
    let line = inside((0.5 - abs(fract(piece) - 0.5)) * TAU / 8.0 * r - 0.007, px);
    let wide = mix(vec3(0.29, 0.105, 0.032), vec3(0.085, 0.022, 0.008), dark);
    let some = wood(vec2(grain.x, grain.y) * 1.4 + dark * 5.0, wide * 0.55, wide * 1.25);
    let brass = max(ring, 0.7 * line);
    return Stuff(mix(some, BRASS, brass), mix(0.10, 0.85, brass), brass);
}

fn lit(colour: vec3<f32>, n: vec3<f32>, to_eye: vec3<f32>, stuff: Stuff, dark: f32, way: f32) -> vec3<f32> {
    let lamp = normalize(vec3(-0.55, 0.85, 0.50));
    let direct = max(dot(n, lamp), 0.0);
    let bounce = 0.30 + 0.18 * n.y;
    let own = colour * (vec3(2.0, 1.8, 1.5) * direct + bounce) * dark;
    let edge = pow(1.0 - saturate(dot(n, to_eye)), 5.0);
    let mirrored = room(reflect(-to_eye, n), way) * mix(0.45, 1.0, dark);
    let share = saturate(stuff.mirrors + (1.0 - stuff.mirrors) * edge * 0.6);
    return mix(own, mirrored * mix(vec3(1.0), colour * 1.25, stuff.is_metal), share);
}

fn wheel(s: Sample, spin: Spin) -> vec4<f32> {
    let way = 0.5 + 0.5 * sin(spin.state.w * TAU);
    let turn = spin.state.x + spin.state.y * s.when;
    let ball = spin.more[0];
    let ball_turn = ball.x + ball.y * s.when;
    let px = s.px / SIZE;
    let p = (s.p - vec2(0.0, 0.08)) / SIZE;
    // Along the way of the light into the eye.
    let to_eye = vec3(0.0, DOWN, ALONG);
    let up = vec3(0.0, ALONG, -DOWN);
    let on = vec3(p.x, 0.0, 0.0) + up * p.y;

    // The shadow on whatever the wheel stands on, soft and to the right.
    let shade = length((p - vec2(0.05, -0.30)) / vec2(2.12, 1.32));
    var below = paint(vec3(0.0), 0.62 * ramp(1.06, 0.72, shade));

    var t = (0.82 - on.y) / to_eye.y;
    // Only the middle is that high.
    if (length((on + to_eye * t).xz) > 1.35) { t = min(t, (0.20 - on.y) / to_eye.y); }
    let last = (-0.46 - on.y) / to_eye.y;
    var hits = 0;
    for (var i = 0; i < 44; i++) {
        let q = on + to_eye * t;
        let b = bowl(q);
        let m = spindle(q, turn);
        let d = min(b, m);
        if (d < 0.004) {
            hits = select(1, 2, m < b);
            break;
        }
        t -= d;
        if (t < last) { break; }
    }

    // The ball is before what lies behind it.
    let c = vec3(ball.z * cos(ball_turn), ball.w + 0.062, ball.z * sin(ball_turn));
    let to_ball = p - vec2(c.x, dot(c, up));
    let ball_d = length(to_ball) - 0.062;
    let ball_t = dot(c, to_eye);

    var colour = vec3(0.0);
    if (hits > 0) {
        let q = on + to_eye * t;
        let r = length(q.xz);
        let out = q.xz / max(r, 1e-4);
        var n: vec3<f32>;
        var stuff: Stuff;
        var dark = 1.0;
        if (hits == 1) {
            let e = 0.006;
            if (q.y < height(min(r, 1.97)) - 0.04 && r > 1.40) {
                let low = saturate((0.10 - q.y) / 0.54);
                n = normalize(vec3(out.x, -0.08 - 2.5 * low * low, out.y));
            } else {
                let slope = (height(r + e) - height(r - e)) / (2.0 * e);
                n = normalize(vec3(-slope * out.x, 1.0, -slope * out.y));
            }
            stuff = stuff_at(q, r, atan2(q.z, q.x), turn, px);
            // The rim keeps some light from the pockets, and the spindle from the cone.
            dark = mix(1.0, 0.72, ramp(1.75, 1.40, r) * ramp(0.55, 0.90, r));
            // The rotor lies deeper than the bowl, and its edge is dark.
            dark *= 1.0 - 0.55 * exp(-abs(r - ROTOR) / 0.035);
            dark *= mix(0.55, 1.0, ramp(0.10, 0.36, r));
            // The rim's own shadow falls on the slope at the side of the lamp.
            dark *= 1.0 - 0.45 * ramp(1.50, 1.76, r) * ramp(1.80, 1.76, r) * saturate(dot(out, vec2(-0.7, 0.5)) + 0.2);
            // That of the ball.
            let at = q - c;
            dark *= 1.0 - 0.75 * ramp(0.13, 0.03, length(at.xz + vec2(-0.03, 0.03) * (1.0 + 8.0 * max(ball.w - q.y, 0.0))));
        } else {
            let e = vec2(0.004, 0.0);
            let here = spindle(q, turn);
            n = normalize(vec3(spindle(q + e.xyy, turn), spindle(q + e.yxy, turn), spindle(q + e.yyx, turn)) - here);
            stuff = Stuff(BRASS, 0.88, 1.0);
        }
        colour = lit(stuff.colour, n, to_eye, stuff, dark, way);
    }
    var all = below;
    if (hits > 0) {
        all = vec4(colour, 1.0);
    }
    if (ball_t > t - 0.02 && ball_d < s.px) {
        let q = to_ball / 0.062;
        let front = sqrt(max(1.0 - dot(q, q), 0.0));
        let n = normalize(vec3(q.x, 0.0, 0.0) + up * q.y + to_eye * front);
        let ivory = Stuff(vec3(0.86, 0.80, 0.68), 0.07, 0.0);
        all = over(paint(lit(ivory.colour, n, to_eye, ivory, 1.0, way), inside(ball_d, px)), all);
    }
    return all;
}
