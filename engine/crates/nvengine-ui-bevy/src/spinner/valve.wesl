// SPDX-License-Identifier: GPL-3.0-only
//
// A radio valve that warms up: a bulb of thin glass with silver in its top, dark plates around a wire that glows, two discs of mica,
// and a base of brown resin.
//
// `more[0]`: how hot the wire is, and how bright the glass around it, from 0 to 1.

import package::spinner::shapes::{Sample, Spin, TAU, BRASS, CHROME, box, fbm, glow, inside, line, noise, over, paint, ramp, room};

/// The outline of the glass: a tube with a round top that gets narrow at the base.
fn bulb(p: vec2<f32>) -> f32 {
    let wide = 0.40 - 0.075 * ramp(-0.28, -0.52, p.y);
    let y = p.y - 0.42;
    if (y > 0.0) {
        return (length(vec2(p.x / wide, y / 0.46)) - 1.0) * 0.40;
    }
    return max(abs(p.x) - wide, -0.56 - p.y);
}

fn valve(s: Sample, spin: Spin) -> vec4<f32> {
    let way = 0.5 + 0.5 * sin(spin.state.w * TAU);
    let hot = spin.more[0].x;
    let bright = spin.more[0].y;
    let p = s.p;
    let eye = vec3(0.0, 0.0, 1.0);
    let ember = mix(vec3(1.0, 0.27, 0.045), spin.accent.rgb, 0.20);

    // Its light around it, on the air and on what is behind.
    let away = length((p - vec2(0.0, 0.05)) * vec2(1.0, 0.72));
    var all = glow(ember, bright * (0.55 * exp(-away * 4.6) + 0.10 * exp(-away * 1.9)) * ramp(1.0, 0.45, length(p / vec2(0.72, 1.0))));

    let d = bulb(p);
    if (d < s.px) {
        // The bulb is a round body: how much it turns away from the eye.
        let x = clamp(p.x / 0.40, -1.0, 1.0);
        let y = clamp((p.y - 0.42) / 0.46, 0.0, 1.0);
        let n = normalize(vec3(x, y, sqrt(max(1.0 - x * x - y * y, 0.02))));
        var inner = vec4(vec3(0.010, 0.008, 0.007) + ember * bright * 0.075, 0.62);

        // The wires that hold everything, from the base to the top.
        let posts = min(abs(abs(p.x) - 0.235) - 0.011, abs(abs(p.x) - 0.075) - 0.008);
        let post = max(posts, max(p.y - 0.50, -0.56 - p.y));
        inner = over(paint(CHROME * (0.18 + 0.5 * way * step(p.x, 0.0)) + ember * bright * 0.28, inside(post, s.px)), inner);
        // The plates: a dark box with ribs, and a slit in which the wire is seen.
        let plate = box(p - vec2(0.0, 0.02), vec2(0.205, 0.335), 0.03);
        let rib = abs(fract(p.y * 8.0) - 0.5);
        let bent = 1.0 - pow(abs(p.x) / 0.215, 2.0);
        var steel = vec3(0.070, 0.066, 0.064) * (0.35 + 1.0 * bent) * (0.78 + 0.45 * ramp(0.30, 0.46, rib));
        steel += vec3(0.30, 0.28, 0.26) * exp(-(p.x + 0.115) * (p.x + 0.115) / 0.0006) * (0.35 + 0.6 * way);
        let slit = box(p - vec2(0.0, 0.02), vec2(0.060, 0.270), 0.055);
        steel += ember * bright * 0.95 * exp(-max(slit, 0.0) * 17.0);
        inner = over(paint(steel, inside(plate, s.px)), inner);
        // Behind it the grid, with a thread of light for each of its turns.
        let turns = abs(fract(p.y * 23.0) - 0.5) / 23.0;
        let wire = min(abs(p.x - 0.018 * sin(p.y * 9.0)) - 0.011, 1.0);
        var fire = ember * bright * (0.55 + 1.6 * exp(-abs(p.x) / 0.030));
        fire = mix(fire, fire * 0.28, inside(turns - 0.0050, s.px));
        fire += mix(vec3(0.15, 0.03, 0.01), vec3(4.6, 2.5, 1.0), hot) * inside(wire, s.px) * max(hot, 0.12);
        inner = over(paint(fire, inside(slit, s.px)), inner);
        // Discs of mica above and below the plates.
        let disc = min(box(p - vec2(0.0, 0.385), vec2(0.300, 0.0165), 0.012), box(p - vec2(0.0, -0.345), vec2(0.300, 0.0165), 0.012));
        inner = over(paint(vec3(0.42, 0.37, 0.29) * (0.35 + 0.5 * bent) + ember * bright * 0.60, 0.9 * inside(disc, s.px)), inner);
        // The ring that made the silver, and the silver itself.
        let ring = abs(length((p - vec2(0.0, 0.55)) * vec2(1.0, 2.6)) - 0.105) - 0.014;
        inner = over(paint(CHROME * 0.45, inside(ring, s.px)), inner);
        let ragged = 0.50 + 0.030 * noise(vec2(p.x * 9.0, 2.0)) + 0.20 * x * x;
        let silver = ramp(ragged - 0.05, ragged + 0.10, p.y);
        let mirror = CHROME * room(reflect(-eye, normalize(n * vec3(1.35, 1.2, 1.0))), way) * 0.62 + vec3(0.035) + ember * bright * 0.16 * ramp(0.75, 0.45, p.y);
        inner = over(paint(mirror, silver * 0.96), inner);

        // Glass: its edge is dark and then bright, and two long lamps are in it.
        let edge = pow(1.0 - n.z, 2.2);
        inner = over(paint(vec3(0.028, 0.026, 0.026), 0.55 * edge), inner);
        var shine = vec3(0.95, 0.92, 0.85) * exp(-(x + 0.68 - 0.10 * way) * (x + 0.68 - 0.10 * way) / 0.0050) * ramp(-0.55, -0.30, p.y) * (0.45 + 0.35 * way);
        shine += vec3(0.60, 0.62, 0.68) * exp(-(x - 0.80) * (x - 0.80) / 0.0016) * ramp(-0.55, -0.25, p.y) * 0.45;
        shine *= ramp(0.80, 0.45, p.y);
        shine += vec3(1.0) * exp(-dot(p - vec2(-0.155, 0.70), p - vec2(-0.155, 0.70)) / 0.0011) * 0.8;
        inner += vec4(shine, 0.55 * brightest(shine));
        inner += vec4(ember * bright * 0.22 * ramp(0.035, 0.0, abs(d + 0.012)), 0.0);
        all = over(inner * inside(d, s.px), all);
    }

    // The base: resin with a ring, a print, and the pins below it.
    let pins = max(abs(fract(p.x / 0.115 + 0.5) - 0.5) * 0.115 - 0.021, max(abs(p.x) - 0.28, max(p.y + 0.82, -0.97 - p.y)));
    let tooth = (fract(p.x / 0.115 + 0.5) - 0.5) * 0.115 / 0.021;
    all = over(paint(BRASS * (0.12 + 1.0 * exp(-(tooth + 0.3) * (tooth + 0.3) / 0.10)), inside(pins, s.px)), all);
    let base = min(box(p - vec2(0.0, -0.665), vec2(0.360, 0.165), 0.035), box(p - vec2(0.0, -0.805), vec2(0.315, 0.040), 0.015));
    let bx = clamp(p.x / 0.36, -1.0, 1.0);
    var resin = vec3(0.060, 0.026, 0.014) * (0.30 + 1.0 * (1.0 - bx * bx)) * (0.85 + 0.3 * fbm(p * 6.0));
    resin += vec3(0.62, 0.54, 0.46) * (exp(-(bx + 0.62 - 0.12 * way) * (bx + 0.62 - 0.12 * way) / 0.0075) * 0.42 + exp(-(bx - 0.80) * (bx - 0.80) / 0.003) * 0.16);
    resin = mix(resin, BRASS * (0.14 + 0.9 * exp(-(bx + 0.55) * (bx + 0.55) / 0.02) + 0.25 * (1.0 - bx * bx)), inside(abs(p.y + 0.535) - 0.022, s.px));
    let print = min(max(abs(p.y + 0.645) - 0.013, abs(p.x - 0.02) - 0.13), max(abs(p.y + 0.70) - 0.009, abs(p.x - 0.02) - 0.085));
    resin = mix(resin, spin.accent.rgb * 0.55, 0.75 * inside(print, s.px));
    resin += ember * bright * 0.30 * ramp(-0.62, -0.50, p.y);
    return over(paint(resin, inside(base, s.px)), all);
}

fn brightest(colour: vec3<f32>) -> f32 {
    return max(colour.r, max(colour.g, colour.b));
}
