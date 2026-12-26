// SPDX-License-Identifier: GPL-3.0-only
//
// A tape on its reel, seen from the front: a flange of brushed aluminium with three windows, the brown tape behind it, and the
// tape that runs off to the right. The more of a place is loaded, the more tape is on the reel.
//
// `state`: how far it is turned (radians), how fast, how much is loaded, the light.

import package::spinner::shapes::{Sample, Spin, TAU, CHROME, box, fbm, hash1, hash2, inside, line, noise, over, paint, ramp, room, turned};

const FLANGE: f32 = 0.86;

/// The windows between the arms, each a piece of a ring with round corners.
fn window(q: vec2<f32>) -> f32 {
    let third = TAU / 3.0;
    let a = atan2(q.y, q.x);
    let off = abs(a - round(a / third) * third);
    let r = length(q);
    let side = (TAU / 6.0 - off) * r - 0.075;
    // What is outside of a window has a distance above 0.
    let d = vec2(0.0 - side, max(r - 0.73, 0.34 - r)) + 0.055;
    return length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - 0.055;
}

fn tape(s: Sample, spin: Spin) -> vec4<f32> {
    let way = 0.5 + 0.5 * sin(spin.state.w * TAU);
    let turn = -(spin.state.x + spin.state.y * s.when);
    let p = s.p;
    let r = length(p);
    let q = turned(p, turn);
    let a = atan2(p.y, p.x);
    let pack = mix(0.42, 0.70, spin.state.z);
    let eye = vec3(0.0, 0.0, 1.0);

    // The shadow on the deck.
    var all = paint(vec3(0.0), 0.60 * ramp(0.95, 0.80, length(p - vec2(0.03, -0.06))));
    // The tape leaves the reel where it is wound, to a guide in the corner.
    let guide = vec2(0.86, -0.84);
    let away = normalize(guide);
    let ends = acos(clamp(pack / length(guide), -1.0, 1.0));
    let starts = turned(away * pack, ends);
    let band = line(p, starts, guide) - 0.012;
    all = over(paint(vec3(0.16, 0.070, 0.036) * (0.8 + 0.8 * way), inside(band, s.px)), all);
    let post = length(p - guide) - 0.075;
    let bent = normalize(vec3((p - guide) / 0.075, 0.75));
    all = over(paint(CHROME * room(reflect(-eye, bent), way) * 0.8, inside(post, s.px)), all);

    if (r > FLANGE + s.px) { return all; }
    // Behind the windows: the other flange, dark, and the tape, whose windings shine like a cone.
    let sheen = pow(0.5 + 0.5 * cos(2.0 * a - 1.9 + 0.8 * way), 7.0);
    let winding = noise(vec2(r * 130.0, 1.0)) * 0.5 + hash1(floor(r * 46.0)) * 0.5;
    var brown = vec3(0.105, 0.043, 0.021) * (0.55 + 0.75 * winding) + vec3(0.42, 0.22, 0.13) * sheen * (0.5 + 0.6 * winding);
    // Older tape has another brown.
    brown = mix(brown, brown * vec3(1.25, 0.95, 0.8), step(0.55, r / max(pack, 0.01)));
    var back = vec3(0.045, 0.043, 0.041) + CHROME * 0.20 * sheen;
    back = mix(back, brown, inside(r - pack, s.px));
    back *= 1.0 - 0.6 * ramp(0.05, 0.0, r - pack) * step(pack, r);

    // The flange. Its brushing goes around, so light makes two wedges on it.
    let brushed = noise(vec2(a * 3.0, r * 160.0)) - 0.5;
    let wedge = pow(abs(cos(a - 0.95 + 0.5 * (way - 0.5))), 14.0) + 0.55 * pow(abs(cos(a + 0.75)), 22.0);
    var metal = CHROME * (0.17 + 0.95 * wedge * (0.85 + 0.5 * brushed) + 0.07 * brushed);
    metal *= 0.86 + 0.24 * fbm(q * 4.0);
    let w = window(q);
    // Its edges are bent, and catch the light above and below.
    let bright = dot(p / max(r, 1e-4), normalize(vec2(-0.6, 0.8)));
    metal += CHROME * (0.9 * max(bright, 0.0)) * ramp(0.030, 0.0, abs(r - FLANGE + 0.018));
    metal *= 1.0 - 0.55 * ramp(0.022, 0.0, w) * step(0.0, w);
    // The windows throw a shadow on the tape.
    let shade = window(turned(p - vec2(0.030, -0.040), turn));
    back *= mix(0.35, 1.0, ramp(0.02, -0.05, shade));
    var colour = mix(metal, back, inside(w, s.px));

    // The label on the hub, in the accent of the look, with the ring of a lock and three teeth.
    let hub = r - 0.27;
    let printed = spin.accent.rgb * vec3(0.60, 0.55, 0.50) * (0.85 + 0.2 * fbm(q * 9.0));
    var label = mix(printed, vec3(0.030, 0.026, 0.022), inside(abs(r - 0.245) - 0.006, s.px));
    let words = max(abs(abs(q.y) - 0.185) - 0.010, abs(q.x) - 0.085);
    label = mix(label, vec3(0.030, 0.026, 0.022), inside(words, s.px) * 0.85);
    colour = mix(colour, label * (0.55 + 0.9 * wedge + 0.25 * bright), inside(hub, s.px));
    let cap = r - 0.135;
    let bulge = normalize(vec3(p / 0.135 * 0.75, 0.85));
    colour = mix(colour, CHROME * room(reflect(-eye, bulge), way) * 0.85 + 0.02, inside(cap, s.px));
    let third = TAU / 3.0;
    let b = atan2(q.y, q.x);
    let tooth = turned(q, round(b / third) * third);
    colour = mix(colour, vec3(0.012), inside(box(tooth - vec2(0.115, 0.0), vec2(0.045, 0.020), 0.010), s.px));
    colour = mix(colour, vec3(0.010), inside(r - 0.035, s.px));
    colour *= 1.0 - 0.35 * ramp(0.03, 0.0, abs(hub - 0.012)) * step(0.0, hub);
    return over(paint(colour, inside(r - FLANGE, s.px)), all);
}
