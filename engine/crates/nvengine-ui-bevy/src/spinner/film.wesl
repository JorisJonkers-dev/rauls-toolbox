// SPDX-License-Identifier: GPL-3.0-only
//
// The numbers before an old film: a picture on its strip, with a hand that wipes around once in a second, two rings, a cross, dust,
// scratches, and the lamp of the projector that flickers.
//
// `more[0]`: the number, how much of its second is over, how far the picture shakes in the gate, and which picture it is.

import package::spinner::shapes::{Sample, Spin, TAU, box, digit, fbm, hash1, hash2, inside, line, noise, over, paint, ramp};

fn film(s: Sample, spin: Spin) -> vec4<f32> {
    let which = spin.more[0].x;
    let gone = spin.more[0].y;
    let shakes = spin.more[0].z;
    let picture = spin.more[0].w;
    let p = s.p;
    let strip = box(p, vec2(1.21, 0.90), 0.035);
    var all = paint(vec3(0.0), 0.60 * ramp(0.12, -0.02, box(p - vec2(0.025, -0.045), vec2(1.21, 0.90), 0.06)));
    if (strip > s.px) { return all; }
    // The strip: nearly black, with a gleam that runs along it, and holes at both sides.
    let way = spin.state.w;
    let gleam = p.x * 0.35 + p.y - mix(-2.0, 2.0, way);
    var base = vec3(0.030, 0.019, 0.013) + vec3(0.13, 0.095, 0.065) * exp(-gleam * gleam / 0.05);
    base *= 0.9 + 0.3 * fbm(p * vec2(4.0, 1.5));
    let hole = vec2(abs(p.x) - 1.085, (fract((p.y + 0.012 * shakes) / 0.30 + 0.5) - 0.5) * 0.30);
    let punched = box(hole, vec2(0.062, 0.078), 0.026);
    base += vec3(0.20, 0.15, 0.11) * ramp(0.020, 0.0, punched) * step(0.0, punched);
    let through = inside(punched, s.px);

    // The picture shakes a little, all of it.
    let q = p - vec2(0.010 * shakes, 0.018 * (hash1(picture + 3.0) - 0.5));
    let frame = box(q, vec2(0.93, 0.80), 0.10);
    let lamp = 0.94 + 0.10 * hash1(picture) + 0.04 * shakes;
    let r = length(q);
    var grey = 0.50 + 0.10 * fbm(q * 2.0 + picture);
    // Where the hand was it is darker. It begins above and goes with the clock.
    let a = fract(atan2(q.x, q.y) / TAU);
    let wiped = step(a, gone);
    let edge = abs((a - gone) * TAU * r);
    grey *= mix(1.0, 0.50, wiped);
    let ink = 0.030;
    grey = mix(grey, ink, inside(edge - 0.010, s.px) * step(abs(a - gone), 0.25));
    grey = mix(grey, ink, inside(min(abs(q.x), abs(q.y)) - 0.0075, s.px) * 0.85);
    // White rings with the hand below them.
    let rings = min(abs(r - 0.66), abs(r - 0.555)) - 0.016;
    grey = mix(grey, 0.96, inside(rings, s.px));
    // The number, with soft edges, because light runs in the film.
    let d = digit((q - vec2(0.0, 0.0)) / 0.385, i32(which)) * 0.385 - 0.066;
    grey = mix(grey, 0.02 + 0.10 * ramp(0.0, -0.05, d) * 0.0, ramp(0.010 + s.px * 0.5, -0.004 - s.px * 0.5, d));
    grey += 0.05 * ramp(0.05, 0.0, d) * step(0.0, d);

    // Dust and hairs are other ones on each picture, and scratches stay for a while.
    let grain = hash2(floor(q / 0.013) + picture * 17.0) - 0.5;
    grey += 0.075 * grain;
    for (var i = 0; i < 4; i++) {
        let n = picture * 4.0 + f32(i);
        let at = vec2(hash1(n) * 1.8 - 0.9, hash1(n + 0.37) * 1.5 - 0.75);
        let size = 0.006 + 0.018 * hash1(n + 0.71) * hash1(n + 0.71);
        let speck = length((q - at) * vec2(1.0, 0.6 + hash1(n + 0.11))) - size;
        grey = mix(grey, select(0.02, 1.0, hash1(n + 0.53) > 0.45), inside(speck, s.px) * 0.85);
    }
    let long = floor(picture / 9.0);
    let scratch = abs(q.x - (hash1(long) * 1.6 - 0.8) - 0.012 * sin(q.y * 3.0 + picture)) - 0.0035;
    grey = mix(grey, 0.95, inside(scratch, s.px) * 0.55 * step(0.35, noise(vec2(q.y * 5.0, picture))));
    // The lamp is brightest in the middle.
    grey *= lamp * mix(1.12, 0.48, ramp(0.25, 1.22, length(q * vec2(0.92, 1.0))));
    let warm = mix(vec3(1.0, 0.90, 0.74), spin.accent.rgb, 0.16);
    let shown = warm * grey * 0.92;
    var colour = mix(base, shown, ramp(0.006 + 0.5 * s.px, -0.012 - 0.5 * s.px, frame));
    // Light from the picture gets into the strip around it.
    colour += warm * 0.10 * lamp * exp(-max(frame, 0.0) * 22.0) * step(0.0, frame);
    let solid = inside(strip, s.px) * (1.0 - 0.80 * through);
    return over(paint(colour * (1.0 - through), solid), all);
}
