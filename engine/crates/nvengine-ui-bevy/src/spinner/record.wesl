// SPDX-License-Identifier: GPL-3.0-only
//
// A record on its turntable, at a slant: black grooves that shine in two wedges, a label in the accent of the look, and an arm
// that goes inward as more of a place is loaded.
//
// `state`: how far it is turned (radians), how fast, how much is loaded, the light.

import package::spinner::shapes::{Sample, Spin, TAU, BRASS, CHROME, box, fbm, hash1, inside, line, noise, over, paint, ramp, room, turned};

/// How high a circle is in the picture when it is 1 wide.
const DOWN: f32 = 0.62;
const DISC: f32 = 1.13;

/// Where a point of the turntable is in the picture: `up` is how high it is above the record.
fn seen(at: vec2<f32>, up: f32) -> vec2<f32> {
    return vec2(at.x - 0.13, at.y * DOWN + up * 0.785 + 0.05);
}

/// How a rod shines that lies in the picture: like a pipe, light at its upper side.
fn pipe(d: f32, across: f32, wide: f32, colour: vec3<f32>, way: f32) -> vec3<f32> {
    let n = clamp(across / wide, -1.0, 1.0);
    let light = 0.16 + 1.5 * exp(-(n - 0.40) * (n - 0.40) / 0.045) + 0.35 * max(n, 0.0) + 0.25 * way * exp(-(n + 0.5) * (n + 0.5) / 0.03);
    return colour * light;
}

fn record(s: Sample, spin: Spin) -> vec4<f32> {
    let way = 0.5 + 0.5 * sin(spin.state.w * TAU);
    let turn = -(spin.state.x + spin.state.y * s.when);
    let flat = vec2(s.p.x + 0.13, (s.p.y - 0.05) / DOWN);
    // A pixel is higher on the turntable than in the picture.
    let px = s.px * 1.3;
    let r = length(flat);
    let a = atan2(flat.y, flat.x);

    var all = paint(vec3(0.0), 0.62 * ramp(1.34, 1.02, length((s.p - vec2(-0.10, -0.115)) / vec2(1.0, DOWN))));
    // The platter below the record: its side is seen, with the row of dots that shows how fast it turns.
    let low = vec2(s.p.x + 0.13, (s.p.y + 0.055) / DOWN);
    let rim = 1.175;
    let front = max(length(low) - rim, -(flat.y));
    let side = min(front, length(vec2(s.p.x + 0.13, (s.p.y - 0.01) / DOWN)) - rim);
    let around = atan2(low.x, -low.y) + turn;
    let dots = ramp(0.35, 0.15, abs(fract(around * 90.0 / TAU) - 0.5)) * step(length(vec2(s.p.x + 0.13, (s.p.y - 0.005) / DOWN)), 9.0);
    let bend = low.x / rim;
    var metal = CHROME * (0.10 + 1.1 * exp(-(bend + 0.45) * (bend + 0.45) / 0.03) + 0.45 * exp(-(bend - 0.62) * (bend - 0.62) / 0.02) + 0.10 * (1.0 - bend * bend));
    metal *= mix(1.0, 0.45, dots);
    all = over(paint(metal, inside(side, px)), all);
    // The mat that is seen beside the record.
    let mat = length(vec2(s.p.x + 0.13, (s.p.y - 0.022) / DOWN)) - 1.155;
    all = over(paint(vec3(0.020, 0.018, 0.017), inside(mat, px)), all);

    if (r < DISC + px) {
        let q = turned(flat, turn);
        let own = atan2(q.y, q.x);
        // Between two songs the grooves are further apart, and it is smooth there.
        let songs = min(min(abs(r - 0.62), abs(r - 0.79)), min(abs(r - 0.93), abs(r - 0.50)));
        let smooth_here = max(ramp(0.013, 0.006, songs), ramp(1.075, 1.09, r));
        let groove = 0.5 + 0.5 * noise(vec2(r * 95.0, 0.3)) + 0.35 * (hash1(floor(r * 60.0)) - 0.5);
        let loud = 0.75 + 0.5 * noise(vec2(own * 7.0, r * 16.0));
        let one = pow(abs(cos(a - 2.05 - 0.35 * (way - 0.5))), 26.0);
        let other = pow(abs(cos(a - 0.55)), 60.0);
        var light = (0.62 * one + 0.22 * other) * mix(groove * loud, 0.35, smooth_here);
        var colour = vec3(0.0085, 0.0080, 0.0085) + vec3(0.92, 0.86, 0.80) * light;
        // A record is never quite flat, and its light is a little coloured.
        colour += vec3(0.05, 0.028, 0.016) * pow(abs(cos(a - 2.35)), 12.0) * groove;
        colour *= 1.0 - 0.5 * ramp(1.085, 1.12, r);
        colour += 0.16 * ramp(1.110, 1.120, r) * ramp(1.13, 1.12, r) * (0.4 + 0.6 * step(0.0, flat.y));

        let label = r - 0.365;
        var paper = spin.accent.rgb * vec3(0.62, 0.50, 0.42) * (0.84 + 0.22 * fbm(q * 11.0));
        let ink = vec3(0.022, 0.018, 0.015);
        paper = mix(paper, ink, inside(abs(r - 0.335) - 0.007, px));
        // A band with a star is its own mark, and three lines are words that nobody can read at this size.
        paper = mix(paper, ink, inside(max(abs(q.y - 0.175) - 0.045, r - 0.30), px));
        let star = 5.0;
        let b = atan2(q.x, q.y - 0.175);
        let rs = length(vec2(q.x, q.y - 0.175));
        let sector = abs(fract(b / TAU * star + 0.5) - 0.5) * TAU / star;
        paper = mix(paper, spin.accent.rgb * 0.8, inside(rs * (cos(sector) + 1.38 * sin(sector)) - 0.034, px));
        for (var i = 0; i < 3; i++) {
            let wide = array<f32, 3>(0.17, 0.12, 0.07)[i];
            let words = max(abs(q.y + 0.135 + 0.055 * f32(i)) - 0.011, abs(q.x) - wide);
            paper = mix(paper, ink, inside(words, px) * step(0.35, noise(vec2(q.x * 60.0, f32(i) * 9.0)) + 0.1));
        }
        paper *= 0.72 + 1.1 * one + 0.25 * flat.y;
        colour = mix(colour, paper, inside(label, px));
        colour *= 1.0 - 0.5 * ramp(0.022, 0.0, abs(label));
        all = over(paint(colour, inside(r - DISC, px)), all);
    }
    // The pin in the middle.
    let pin = line(s.p, seen(vec2(0.0), 0.0), seen(vec2(0.0), 0.075)) - 0.024;
    all = over(paint(pipe(pin, -(s.p.x + 0.13) , 0.024, CHROME, way), inside(pin, s.px)), all);

    // The arm. Its shadow first, on the record below it.
    let base = vec2(1.24, 0.86);
    let in_by = mix(1.02, 0.47, spin.state.z);
    // It ends on the grooves in front and to the right.
    let at = in_by * vec2(cos(-0.42), sin(-0.42));
    let bow = base + vec2(0.015, -0.72);
    let needle = seen(at, 0.0);
    let head = seen(at, 0.065);
    let elbow = seen(bow, 0.17);
    let pivot = seen(base, 0.17);
    let drop = vec2(0.030, -0.085);
    let shade = min(line(s.p, needle + drop * 0.3, elbow + drop), line(s.p, elbow + drop, pivot + drop)) - 0.028;
    all = over(paint(vec3(0.0), 0.50 * ramp(0.045, -0.02, shade)), all);
    // It stands on a round plate with a short column.
    let foot = (s.p - seen(base, 0.0)) / vec2(1.0, DOWN);
    all = over(paint(vec3(0.0), 0.5 * ramp(0.24, 0.17, length(foot - vec2(0.02, -0.05)))), all);
    let plate = min(length(foot), length(foot + vec2(0.0, 0.035))) - 0.170;
    let top = length(foot) - 0.158;
    let sweep = pow(abs(cos(atan2(foot.y, foot.x) - 2.2 - 0.5 * (way - 0.5))), 8.0);
    all = over(paint(BRASS * 0.10, inside(plate, px)), all);
    all = over(paint(BRASS * (0.20 + 0.95 * sweep), inside(top, px)), all);
    let column = line(s.p, seen(base, 0.02), seen(base, 0.15)) - 0.060;
    all = over(paint(pipe(column, -(s.p.x - pivot.x), 0.060, BRASS, way), inside(column, s.px)), all);
    let straight = line(s.p, elbow, pivot) - 0.026;
    all = over(paint(pipe(straight, -(s.p.x - mix(elbow.x, pivot.x, saturate((s.p.y - elbow.y) / (pivot.y - elbow.y)))), 0.026, CHROME, way), inside(straight, s.px)), all);
    let along = normalize(head - elbow);
    let across = vec2(-along.y, along.x) * select(-1.0, 1.0, along.x < 0.0) * -1.0;
    let rod = line(s.p, elbow, head) - 0.026;
    all = over(paint(pipe(rod, dot(s.p - elbow, across), 0.026, CHROME, way), inside(rod, s.px)), all);
    // The weight behind the pivot, and the head with its needle.
    let weight = box(s.p - pivot - vec2(0.0, 0.085), vec2(0.060, 0.062), 0.018);
    all = over(paint(pipe(weight, -(s.p.x - pivot.x), 0.060, vec3(0.10, 0.09, 0.085), way), inside(weight, s.px)), all);
    let q = vec2(dot(s.p - head, along), dot(s.p - head, across));
    let shell = box(q - vec2(-0.015, 0.0), vec2(0.105, 0.048), 0.016);
    let black = vec3(0.022, 0.020, 0.020) + vec3(0.42) * exp(-(q.y - 0.022) * (q.y - 0.022) / 0.00012) + 0.05 * way;
    all = over(paint(black, inside(shell, s.px)), all);
    let mark = max(abs(q.x - 0.045) - 0.009, abs(q.y) - 0.046);
    return over(paint(spin.accent.rgb * 0.8, inside(mark, s.px)), all);
}
