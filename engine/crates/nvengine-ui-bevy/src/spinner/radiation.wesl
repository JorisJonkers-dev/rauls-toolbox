// SPDX-License-Identifier: GPL-3.0-only
//
// The public warning sign for radiation, as a disc of worn enamel that turns, with light behind it and an atom around it.
// The sign has the shape of ISO 361: with a middle of 1, its blades go from 1.5 to 5, and each is a sixth of the way around.
//
// `more[0]`: how far the electrons are on their way (radians), how fast, and how strong the light behind the disc is.

import package::spinner::shapes::{Sample, Spin, TAU, box, fbm, glow, hash2, inside, noise, over, paint, ramp, room, turned};

const DISC: f32 = 0.60;
const ONE: f32 = 0.088;

/// The distance to the sign. One blade points down.
fn trefoil(p: vec2<f32>) -> f32 {
    let r = length(p);
    let middle = r - ONE;
    let third = TAU / 3.0;
    let a = atan2(p.x, -p.y);
    let off = a - round(a / third) * third;
    // The straight sides of a blade go through the middle of the sign.
    let q = r * vec2(cos(off), abs(sin(off)));
    let half = TAU / 12.0;
    let side = q.y * cos(half) - q.x * sin(half);
    return min(middle, max(side, max(1.5 * ONE - r, r - 5.0 * ONE)));
}

/// One electron with the light that it leaves behind on its way, and whether it is before the disc.
fn electron(p: vec2<f32>, at: f32, tilt: f32, px: f32) -> vec2<f32> {
    let q = turned(p, tilt);
    let half = vec2(0.86, 0.26);
    // The way that this point is next to, and how far it is from there.
    let a = atan2(q.y / half.y, q.x / half.x);
    let on = half * vec2(cos(a), sin(a));
    let along = normalize(half * vec2(-sin(a), cos(a)));
    let d = abs(dot(q - on, vec2(along.y, -along.x)));
    let behind = fract((at - a) / TAU);
    let tail = exp(-3.4 * behind);
    let wide = 0.0065 + 0.007 * tail;
    var light = (0.16 + 1.1 * tail) * inside(d - wide, max(px, 0.006));
    light += 0.30 * tail * exp(-d * d / 0.0016);
    let here = half * vec2(cos(at), sin(at));
    let e = length(q - here);
    light += 3.0 * inside(e - 0.040, px) + 1.1 * exp(-e * e / 0.0075);
    // Its glow ends before the box does.
    light *= ramp(1.0, 0.90, max(abs(p.x), abs(p.y)));
    return vec2(light, sin(a));
}

fn radiation(s: Sample, spin: Spin) -> vec4<f32> {
    let way = 0.5 + 0.5 * sin(spin.state.w * TAU);
    let turn = spin.state.x + spin.state.y * s.when;
    let at = spin.more[0].x + spin.more[0].y * s.when;
    let strength = spin.more[0].z;
    let p = s.p;
    let r = length(p);
    let warm = spin.accent.rgb;

    // The light behind it, which goes out in rays that hardly show.
    let rays = 0.85 + 0.15 * noise(vec2(atan2(p.y, p.x) * 5.0, spin.state.w * 9.0));
    let away = max(r - DISC, 0.0);
    var all = glow(warm, strength * rays * (0.62 * exp(-away * 11.0) + 0.17 * exp(-away * 4.2)) * ramp(1.0, 0.72, r));

    // Its orbits: what of them is behind the disc comes first.
    var before = 0.0;
    var after = 0.0;
    for (var i = 0; i < 3; i++) {
        let e = electron(p, at * (1.0 + 0.09 * f32(i)) + 2.1 * f32(i), TAU / 6.0 * f32(i) + 0.26, s.px);
        if (e.y < 0.0) { before += e.x; } else { after += e.x; }
    }
    let hot = mix(warm, vec3(1.0), 0.45);
    all = over(glow(hot, after), all);

    let d = r - DISC;
    let shade = length(p - vec2(0.02, -0.035)) - DISC;
    all = over(paint(vec3(0.0), 0.55 * ramp(0.06, -0.02, shade)), all);
    if (d < s.px) {
        let q = turned(p, turn);
        // The enamel is a little thicker at some places, and it bulges at the rim.
        let bulge = ramp(DISC - 0.085, DISC, r);
        let e = 0.012;
        let waves = vec2(noise(q * 5.0 + vec2(e, 0.0) * 9.0) - noise(q * 5.0), noise(q * 5.0 + vec2(0.0, e) * 9.0) - noise(q * 5.0));
        let out = p / max(r, 1e-4);
        var n = normalize(vec3(out * (0.95 * bulge * bulge + 0.20 * r) + turned(waves, -turn) * 0.35, 1.0));

        // Where the enamel is gone: at the rim most, around the two holes, and at a few places where something hit it.
        let rough = fbm(q * 7.5 + 3.1);
        let fine = fbm(q * 26.0);
        let holes = min(length(q - vec2(0.0, 0.505)), length(q + vec2(0.0, 0.505)));
        var gone = ramp(DISC - 0.115, DISC + 0.01, r) * 0.46 + ramp(0.125, 0.03, holes) * 0.42;
        gone += 0.34 * ramp(0.17, 0.02, length(q - vec2(-0.31, 0.24))) + 0.30 * ramp(0.13, 0.02, length(q - vec2(0.37, -0.22)));
        gone += 0.9 * (rough - 0.5) + 0.25 * (fine - 0.5);
        let sharp = max(s.px * 1.6, 0.03);
        let bare = ramp(0.42 - sharp, 0.42 + sharp, gone);
        // Around it the white ground of the enamel is seen.
        let ground = ramp(0.34 - sharp, 0.34 + sharp, gone) - bare;

        let sign = trefoil(q);
        let ring = abs(r - 0.525) - 0.011;
        var colour = mix(vec3(0.62, 0.26, 0.010), vec3(0.84, 0.44, 0.016), ramp(-0.65, 0.35, p.y + 0.3 * noise(q * 4.0)));
        // Years of dirt run together in the hollows.
        colour *= 0.80 + 0.32 * fbm(q * 3.3 + 8.0);
        let black = max(inside(sign, s.px), inside(ring, s.px));
        colour = mix(colour, vec3(0.013, 0.012, 0.012), black);
        colour = mix(colour, vec3(0.62, 0.56, 0.44), ground * 0.9);
        let rust = mix(vec3(0.085, 0.028, 0.011), vec3(0.30, 0.105, 0.030), fine);
        colour = mix(colour, rust, bare);
        // Rust runs from there.
        colour = mix(colour, vec3(0.24, 0.085, 0.022), 0.38 * ramp(0.17, 0.36, gone) * (1.0 - bare));
        let hole = inside(holes - 0.030, s.px);
        // A line where it is worn thin from years of hands and sand.
        let scratch = ramp(0.86, 0.95, noise(vec2(dot(q, vec2(0.8, 0.6)) * 3.0, dot(q, vec2(-0.6, 0.8)) * 60.0)));
        colour = mix(colour, colour * 1.5 + 0.03, 0.35 * scratch * (1.0 - bare));

        let lamp = normalize(vec3(-0.5, 0.65, 0.75));
        let gloss = (1.0 - bare) * (1.0 - 0.6 * ground);
        var light = colour * (1.55 * max(dot(n, lamp), 0.0) + 0.24);
        let eye = vec3(0.0, 0.0, 1.0);
        let back = reflect(-eye, n);
        let edge = pow(1.0 - n.z, 3.0);
        light += room(vec3(back.x, back.y * 0.8 + 0.15, back.z), way) * gloss * (0.050 + 0.5 * edge);
        // A broad shine that passes over the whole disc.
        let shine = dot(p, vec2(0.80, -0.60)) - mix(-0.75, 0.75, way);
        light += vec3(0.34, 0.32, 0.27) * gloss * (exp(-shine * shine / 0.012) * 0.55 + exp(-(shine - 0.17) * (shine - 0.17) / 0.0012) * 0.30);
        light *= 1.0 - 0.55 * ramp(-0.035, 0.0, d);
        light = mix(light, vec3(0.006), hole);
        all = over(paint(light, inside(d, s.px)), all);
    }
    return over(glow(hot, before), all);
}
