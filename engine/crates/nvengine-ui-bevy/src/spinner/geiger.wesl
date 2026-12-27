// SPDX-License-Identifier: GPL-3.0-only
//
// The meter of a Geiger counter: a scale on old paper behind glass, a needle that trembles, and a lamp for each click. The needle
// goes up as more of a place is loaded.
//
// `more[0]`: where the needle is, from 0 to 1, how fast it moves, and how bright the lamp is.

import package::spinner::shapes::{Sample, Spin, TAU, BRASS, CHROME, box, digit, fbm, hash1, inside, line, noise, over, paint, ramp, room, turned};

const PIVOT: vec2<f32> = vec2(0.0, -0.60);

/// The angle of a place on the scale, from straight up and with the clock.
fn angle(share: f32) -> f32 {
    return mix(-0.86, 0.86, share);
}

fn screw(p: vec2<f32>, tilt: f32, way: f32, px: f32) -> vec4<f32> {
    let r = length(p) / 0.052;
    let q = turned(p, tilt);
    let n = normalize(vec3(p / 0.052 * 0.7, 0.8));
    var colour = CHROME * room(reflect(vec3(0.0, 0.0, -1.0), n), way) * 0.6 + 0.02;
    colour = mix(colour, vec3(0.012), inside(abs(q.y) - 0.009, px));
    return paint(colour, inside(length(p) - 0.052, px));
}

fn geiger(s: Sample, spin: Spin) -> vec4<f32> {
    let way = 0.5 + 0.5 * sin(spin.state.w * TAU);
    let needle = spin.more[0].x + spin.more[0].y * s.when;
    let lamp = spin.more[0].z;
    let p = s.p;
    let eye = vec3(0.0, 0.0, 1.0);
    let half = vec2(1.20, 0.91);
    let body = box(p, half, 0.17);
    var all = paint(vec3(0.0), 0.60 * ramp(0.12, -0.03, box(p - vec2(0.03, -0.055), half, 0.19)));
    if (body > s.px) { return all; }

    // The case: painted metal with worn edges.
    let rim = ramp(-0.085, 0.0, body);
    let e = 0.004;
    let slope = vec2(box(p + vec2(e, 0.0), half, 0.17) - body, box(p + vec2(0.0, e), half, 0.17) - body) / e;
    var n = normalize(vec3(slope * rim * 1.3, 1.0));
    let light = 0.28 + 1.05 * max(dot(n, normalize(vec3(-0.45, 0.75, 0.65))), 0.0);
    var painted = vec3(0.135, 0.125, 0.070) * (0.90 + 0.22 * fbm(p * 22.0));
    painted = mix(painted, painted * 0.6, ramp(0.52, 0.70, fbm(p * 3.0 + 4.0)));
    let worn = ramp(0.50, 0.60, fbm(p * 11.0) * 0.55 + 0.42 * rim);
    painted = mix(painted, CHROME * 0.30, worn);
    var colour = painted * light + room(reflect(-eye, n), way) * (0.018 + 0.05 * worn);

    // The window with its brass ring.
    let place = p - vec2(0.0, 0.045);
    let glass = box(place, vec2(1.00, 0.705), 0.12);
    let ring = glass - 0.045;
    let bend = clamp(glass / 0.045, 0.0, 1.0) * 2.0 - 1.0;
    let g = vec2(box(place + vec2(e, 0.0), vec2(1.00, 0.705), 0.12) - glass, box(place + vec2(0.0, e), vec2(1.00, 0.705), 0.12) - glass) / e;
    n = normalize(vec3(g * bend * 1.2, 1.0));
    colour *= 1.0 - 0.5 * ramp(0.05, 0.0, ring) * step(0.0, ring);
    colour = mix(colour, BRASS * room(reflect(-eye, n), way) * 0.75 + BRASS * 0.03, inside(ring, s.px));

    // The paper with its scale.
    let c = p - PIVOT;
    let r = length(c);
    let a = atan2(c.x, c.y);
    let share = (a + 0.86) / 1.72;
    var paper = vec3(0.80, 0.70, 0.50) * (0.84 + 0.22 * fbm(p * 3.5));
    paper *= 1.0 - 0.28 * ramp(0.48, 0.62, fbm(p * 2.2 + 9.0));
    let ink = vec3(0.028, 0.022, 0.018);
    let on = step(-0.004, share) * step(share, 1.004);
    let danger = inside(abs(r - 1.045) - 0.040, s.px) * step(0.72, share) * step(share, 1.0);
    paper = mix(paper, vec3(0.52, 0.040, 0.020), danger);
    paper = mix(paper, ink, inside(abs(r - 0.995) - 0.0075, s.px) * on);
    let small = abs(fract(share * 25.0 + 0.5) - 0.5) / 25.0 * 1.72 * r;
    let large = abs(fract(share * 5.0 + 0.5) - 0.5) / 5.0 * 1.72 * r;
    paper = mix(paper, ink, inside(max(small - 0.0050, abs(r - 1.025) - 0.030), s.px) * on);
    paper = mix(paper, ink, inside(max(large - 0.0095, abs(r - 1.050) - 0.055), s.px) * on);
    let which = clamp(round(share * 5.0), 0.0, 5.0);
    let to = angle(which / 5.0);
    let at = turned(p - PIVOT - 1.185 * vec2(sin(to), cos(to)), -to);
    paper = mix(paper, ink, inside(digit(at / 0.058, i32(which)) * 0.058 - 0.013, s.px));
    // The sign of what is measured, and a line of small print.
    let sign_at = p - vec2(0.0, 0.02);
    let sr = length(sign_at);
    let third = TAU / 3.0;
    let sa = atan2(sign_at.x, -sign_at.y);
    let off = abs(sa - round(sa / third) * third);
    let blade = max(max(0.036 - sr, sr - 0.115), sr * sin(off - TAU / 12.0));
    paper = mix(paper, ink, 0.85 * inside(min(blade, sr - 0.023), s.px));
    paper = mix(paper, ink, 0.6 * inside(max(abs(p.y + 0.165) - 0.010, abs(p.x) - 0.20), s.px));

    // The needle with its shadow on the paper.
    let turn = angle(needle);
    let tip = vec2(sin(turn), cos(turn));
    let drop = vec2(0.035, -0.045);
    let shadow = line(p - drop, PIVOT, PIVOT + tip * 1.03) - 0.010;
    paper *= 1.0 - 0.42 * ramp(0.022, -0.012, shadow);
    // It is dark at the edges of the window.
    paper *= mix(0.42, 1.0, ramp(0.0, -0.16, glass + 0.05 * p.y));
    let along = dot(c, tip);
    let thick = mix(0.021, 0.0055, saturate(along / 1.03));
    let pointer = max(abs(dot(c, vec2(tip.y, -tip.x))) - thick, max(-along - 0.05, along - 1.05));
    let side = step(0.0, dot(c, vec2(tip.y, -tip.x)));
    paper = mix(paper, mix(vec3(0.030, 0.024, 0.022), vec3(0.15, 0.13, 0.12), 1.0 - side), inside(pointer, s.px));
    // The cover over the pivot.
    let cover = length(p - vec2(0.0, -0.80)) - 0.36;
    paper *= 1.0 - 0.45 * ramp(0.05, 0.0, cover) * step(0.0, cover);
    let cn = normalize(vec3((p - vec2(0.0, -0.80)) / 0.36 * 0.8, 0.8));
    paper = mix(paper, vec3(0.030, 0.027, 0.025) + room(reflect(-eye, cn), way) * 0.09, inside(cover, s.px));

    // Glass: a broad slant of light that passes, and a thin one beside it.
    let slant = dot(place, normalize(vec2(1.0, 0.55))) - mix(-1.0, 0.75, way);
    paper += vec3(0.42, 0.40, 0.36) * (0.34 * ramp(0.20, 0.185, abs(slant)) + 0.22 * ramp(0.035, 0.025, abs(slant - 0.29))) * mix(0.45, 1.0, ramp(-0.7, 0.7, p.y));
    colour = mix(colour, paper, inside(glass, s.px));

    // The lamp of the clicks sits in the cover, and its light falls on what is around it.
    let bulb = p - vec2(0.0, -0.655);
    let br = length(bulb);
    let hot = mix(vec3(0.30, 0.030, 0.012), vec3(3.2, 0.95, 0.35), lamp);
    colour = mix(colour, BRASS * (0.35 + 0.8 * step(0.0, bulb.y)), inside(br - 0.068, s.px));
    let shine = exp(-dot(bulb - vec2(-0.016, 0.020), bulb - vec2(-0.016, 0.020)) / 0.00016);
    colour = mix(colour, hot * (0.55 + 0.6 * ramp(0.05, 0.0, br)) + vec3(0.8) * shine, inside(br - 0.050, s.px));
    colour += vec3(1.0, 0.24, 0.08) * lamp * 0.50 * exp(-br * 7.0) * step(0.050, br);

    var top = paint(colour, inside(body, s.px));
    for (var i = 0; i < 4; i++) {
        let corner = vec2(select(-1.0, 1.0, (i & 1) == 1), select(-1.0, 1.0, i > 1)) * vec2(1.105, 0.815);
        top = over(screw(p - corner, hash1(f32(i) + 2.0) * 3.0, way, s.px), top);
    }
    return over(top, all);
}
