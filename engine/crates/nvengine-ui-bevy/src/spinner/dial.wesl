// SPDX-License-Identifier: GPL-3.0-only
//
// The dial of a telephone: a plate with ten numbers, and a wheel of steel with ten holes above it that somebody turns to the
// stop and lets go.
//
// `more[0]`: how far the wheel is turned with the clock (radians), and how fast.

import package::spinner::shapes::{Sample, Spin, TAU, CHROME, box, digit, fbm, inside, line, noise, over, paint, ramp, room, turned};

const RIM: f32 = 0.93;
const WHEEL: f32 = 0.80;
const HOLES: f32 = 0.615;
const HOLE: f32 = 0.128;
const STEP: f32 = TAU / 12.0;

/// The distance to the hole that is next, on a wheel that is turned back.
fn hole(q: vec2<f32>) -> f32 {
    // From the 1 at two o'clock against the clock to the 0 at five.
    let which = clamp(round(atan2_from(q) / STEP), 1.0, 10.0);
    return length(q - HOLES * vec2(cos(which * STEP), sin(which * STEP))) - HOLE;
}

/// The angle against the clock, from 15 degrees below the right to almost all the way around.
fn atan2_from(q: vec2<f32>) -> f32 {
    let a = atan2(q.y, q.x);
    return select(a, a + TAU, a < -0.26);
}

fn dial(s: Sample, spin: Spin) -> vec4<f32> {
    let way = 0.5 + 0.5 * sin(spin.state.w * TAU);
    let wound = spin.more[0].x + spin.more[0].y * s.when;
    let p = s.p;
    let r = length(p);
    let out = p / max(r, 1e-4);
    let eye = vec3(0.0, 0.0, 1.0);
    let a = atan2(p.y, p.x);
    var all = paint(vec3(0.0), 0.60 * ramp(1.02, 0.88, length(p - vec2(0.03, -0.06))));
    if (r > RIM + s.px) { return all; }

    // The base: black resin with a round edge.
    let bend = ramp(RIM - 0.115, RIM, r) - 0.55 * ramp(WHEEL + 0.045, WHEEL - 0.02, r);
    var n = normalize(vec3(out * bend * 1.5, 1.0));
    var colour = vec3(0.017, 0.015, 0.015) + room(reflect(-eye, n), way) * (0.055 + 0.30 * pow(1.0 - n.z, 2.0));

    // The plate with the numbers.
    let ring = max(r - 0.775, 0.44 - r);
    var plate = vec3(0.70, 0.63, 0.49) * (0.86 + 0.18 * fbm(p * 5.0));
    let which = clamp(round(atan2_from(p) / STEP), 1.0, 10.0);
    let at = p - HOLES * vec2(cos(which * STEP), sin(which * STEP));
    let d = digit(at / 0.066, i32(which) % 10) * 0.066 - 0.0135;
    plate = mix(plate, vec3(0.022, 0.018, 0.016), inside(d, s.px));
    let red = abs(length(at) - 0.108) - 0.006;
    plate = mix(plate, spin.accent.rgb * vec3(0.55, 0.42, 0.35), inside(red, s.px));
    colour = mix(colour, plate * 0.80, inside(ring, s.px));

    // The wheel, brushed around, with ten holes whose edges are bent down.
    let q = turned(p, -wound);
    let holes = hole(q);
    let shade = hole(turned(p - vec2(0.022, -0.034), -wound));
    colour *= mix(0.30, 1.0, ramp(0.012, -0.050, shade));
    let steel_here = max(r - WHEEL, -holes);
    let brushed = noise(vec2(a * 2.5, r * 150.0)) - 0.5;
    let wedge = pow(abs(cos(a - 2.15 - 0.45 * (way - 0.5))), 16.0) + 0.45 * pow(abs(cos(a - 0.55)), 26.0);
    var steel = CHROME * (0.15 + 0.85 * wedge * (0.9 + 0.4 * brushed) + 0.06 * brushed) * (0.88 + 0.2 * fbm(q * 5.0));
    // The bent edges: at the rim outward, and at a hole inward.
    let edge = ramp(0.034, 0.0, WHEEL - r);
    let which_q = clamp(round(atan2_from(q) / STEP), 1.0, 10.0);
    let to_hole = normalize(turned(q - HOLES * vec2(cos(which_q * STEP), sin(which_q * STEP)), wound) + vec2(1e-5, 0.0));
    let lip = ramp(0.030, 0.0, holes) * step(0.0, holes);
    n = normalize(vec3(out * edge * 1.3 - to_hole * lip * 1.3, 1.0));
    let bent = CHROME * room(reflect(-eye, n), way) * 0.75;
    steel = mix(steel, bent, max(edge, lip) * 0.85);
    colour = mix(colour, steel, inside(steel_here, s.px));

    // The cap in the middle with a card under a clear window.
    let cap = r - 0.355;
    colour *= 1.0 - 0.50 * ramp(0.045, 0.0, cap) * step(0.0, cap);
    n = normalize(vec3(out * ramp(0.25, 0.355, r) * 1.2, 1.0));
    let ringed = CHROME * room(reflect(-eye, n), way) * 0.8;
    var card = vec3(0.74, 0.67, 0.53) * (0.88 + 0.15 * fbm(q * 7.0));
    let head = max(abs(q.y - 0.125) - 0.050, r - 0.265);
    card = mix(card, spin.accent.rgb * vec3(0.55, 0.45, 0.38), inside(head, s.px));
    let words = min(max(abs(q.y - 0.0) - 0.012, abs(q.x) - 0.17), max(abs(q.y + 0.075) - 0.012, abs(q.x) - 0.12));
    card = mix(card, vec3(0.05, 0.04, 0.035), 0.8 * inside(words, s.px));
    let gleam = dot(p, normalize(vec2(1.0, 0.8))) - mix(-0.30, 0.22, way);
    card += vec3(0.30) * ramp(0.07, 0.05, abs(gleam)) * 0.35;
    card *= 1.0 - 0.45 * ramp(0.215, 0.27, r);
    colour = mix(colour, mix(ringed, card, inside(r - 0.268, s.px)), inside(cap, s.px));

    // The stop is fixed to the base and lies above the wheel.
    let stop_at = -STEP;
    let along = vec2(cos(stop_at), sin(stop_at));
    let bow = line(p, along * 0.90, along * 0.66 + vec2(-0.015, -0.020));
    let under = line(p - vec2(0.020, -0.035), along * 0.90, along * 0.66 + vec2(-0.015, -0.020)) - 0.032;
    colour *= 1.0 - 0.5 * ramp(0.03, -0.01, under);
    let across = dot(p, vec2(-along.y, along.x)) / 0.034;
    let bar = CHROME * (0.22 + 1.5 * exp(-(across - 0.35) * (across - 0.35) / 0.07) + 0.3 * way * exp(-(across + 0.5) * (across + 0.5) / 0.04));
    colour = mix(colour, bar, inside(bow - 0.034, s.px));
    return over(paint(colour, inside(r - RIM, s.px)), all);
}
