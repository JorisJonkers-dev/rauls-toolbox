// SPDX-License-Identifier: GPL-3.0-only
//
// The three reels of a slot machine behind their windows, in a frame of chrome. They turn, and stop one after the other.
//
// `more[0]`: which picture is in the middle of each reel, and how far it is on the way to the next one. `more[1]`: how fast each
// one goes. The pictures: a seven, cherries, a bell, a lemon, a horseshoe and a star.

import package::spinner::shapes::{Sample, Spin, TAU, CHROME, arc, box, fbm, inside, line, noise, over, paint, ramp, room, turned};

const INK: vec3<f32> = vec3(0.020, 0.014, 0.012);

/// A shape with its colour and a dark line around it, printed on the paper of the reel.
fn printed(on: vec3<f32>, d: f32, colour: vec3<f32>, px: f32) -> vec3<f32> {
    return mix(mix(on, INK, inside(d - 0.028, px)), colour, inside(d, px));
}

fn seven(p: vec2<f32>) -> f32 {
    let bar = box(p - vec2(0.0, 0.27), vec2(0.25, 0.075), 0.01);
    // The leg gets wider downward and bends.
    let bend = p.x - mix(0.17, -0.12, ramp(0.30, -0.36, p.y)) - 0.03 * sin((p.y + 0.36) * 4.7);
    let leg = max(abs(bend) - mix(0.105, 0.065, saturate((p.y + 0.36) * 1.5)), max(p.y - 0.30, -0.36 - p.y));
    let hook = box(p - vec2(-0.205, 0.185), vec2(0.045, 0.080), 0.01);
    return min(min(bar, leg), hook);
}

fn leaf(p: vec2<f32>) -> f32 {
    return max(length(p - vec2(0.0, 0.115)), length(p + vec2(0.0, 0.115))) - 0.175;
}

fn star(p: vec2<f32>) -> f32 {
    let a = atan2(p.x, p.y);
    let fifth = TAU / 5.0;
    let off = abs(a - round(a / fifth) * fifth);
    let q = length(p) * vec2(sin(off), cos(off));
    // The side of a point goes from its tip to the notch.
    let tip = vec2(0.0, 0.36);
    let notch = 0.155 * vec2(sin(fifth * 0.5), cos(fifth * 0.5));
    let along = normalize(notch - tip);
    return dot(q - tip, vec2(-along.y, along.x));
}

/// One picture, from -0.5 to 0.5 in both directions.
fn picture(p: vec2<f32>, which: i32, on: vec3<f32>, spin: Spin, px: f32) -> vec3<f32> {
    let gloss = 0.75 + 0.6 * ramp(-0.35, 0.40, p.y - 0.4 * p.x);
    let red = vec3(0.56, 0.022, 0.014) * gloss;
    let gold = vec3(0.80, 0.44, 0.060) * gloss;
    let green = vec3(0.045, 0.20, 0.050) * gloss;
    var c = on;
    switch (which) {
        case 0: { return printed(c, seven(p), red, px); }
        case 1: {
            let stems = min(line(p, vec2(-0.15, -0.10), vec2(0.07, 0.33)), line(p, vec2(0.17, -0.14), vec2(0.07, 0.33))) - 0.018;
            c = mix(c, green * 0.8, inside(stems, px));
            c = printed(c, leaf(turned(p - vec2(0.20, 0.265), 1.25)), green, px);
            c = printed(c, length(p - vec2(-0.165, -0.17)) - 0.155, red, px);
            c = printed(c, length(p - vec2(0.175, -0.21)) - 0.155, red, px);
            let shine = min(length(p - vec2(-0.215, -0.11)), length(p - vec2(0.125, -0.15))) - 0.030;
            return mix(c, vec3(0.95, 0.80, 0.70), inside(shine, px));
        }
        case 2: {
            let wide = mix(0.30, 0.125, ramp(-0.24, 0.12, p.y));
            let body = max(abs(p.x) - wide, max(-0.22 - p.y, p.y - 0.13));
            let dome = length(p - vec2(0.0, 0.125)) - 0.155;
            c = printed(c, length(p - vec2(0.0, -0.27)) - 0.065, gold * 0.7, px);
            c = printed(c, length(p - vec2(0.0, 0.315)) - 0.045, gold, px);
            c = printed(c, min(min(body, dome), box(p - vec2(0.0, -0.215), vec2(0.325, 0.038), 0.03)), gold, px);
            return mix(c, vec3(1.0, 0.86, 0.55), 0.8 * inside(line(p, vec2(-0.13, -0.10), vec2(-0.075, 0.14)) - 0.020, px));
        }
        case 3: {
            let q = turned(p, 0.5);
            let body = max(length(q - vec2(0.0, 0.14)), length(q + vec2(0.0, 0.14))) - 0.345;
            let ends = length(vec2(abs(q.x) - 0.30, q.y)) - 0.055;
            c = printed(c, min(body, ends), vec3(0.83, 0.60, 0.045) * gloss, px);
            c = printed(c, leaf(turned(p - vec2(-0.16, 0.285), 1.9)) + 0.012, green, px);
            return mix(c, vec3(1.0, 0.93, 0.60), 0.75 * inside(line(q, vec2(-0.13, 0.085), vec2(0.05, 0.115)) - 0.020, px));
        }
        case 4: {
            let bow = arc(p - vec2(0.0, 0.04), 0.215, 2.45) - 0.080;
            c = printed(c, bow, vec3(0.115, 0.150, 0.190) * gloss * 1.4, px);
            let feet = box(vec2(abs(p.x) - 0.155, p.y + 0.165), vec2(0.075, 0.045), 0.02);
            c = printed(c, feet, vec3(0.115, 0.150, 0.190) * gloss * 1.4, px);
            let a = atan2(p.x, p.y - 0.04);
            let nail = clamp(round(a / 0.62), -3.0, 3.0) * 0.62;
            let at = p - vec2(0.0, 0.04) - 0.215 * vec2(sin(nail), cos(nail));
            return mix(c, vec3(0.75, 0.72, 0.66), inside(length(at) - 0.021, px));
        }
        default: {
            let d = star(p + vec2(0.0, 0.02));
            c = printed(c, d, gold, px);
            // Half of each point is in the shade.
            let a = atan2(p.x, p.y + 0.02);
            let half = step(0.0, sin(a * 5.0));
            return mix(c, gold * 0.55, half * inside(d + 0.012, px));
        }
    }
}

fn reels(s: Sample, spin: Spin) -> vec4<f32> {
    let way = 0.5 + 0.5 * sin(spin.state.w * TAU);
    let p = s.p;
    let eye = vec3(0.0, 0.0, 1.0);
    let half = vec2(1.32, 0.88);
    let body = box(p, half, 0.17);
    var all = paint(vec3(0.0), 0.60 * ramp(0.12, -0.03, box(p - vec2(0.03, -0.06), half, 0.19)));
    if (body > s.px) { return all; }

    // The frame: enamel in a dark red between two rolls of chrome.
    let e = 0.004;
    let slope = normalize(vec2(box(p + vec2(e, 0.0), half, 0.17) - body, box(p + vec2(0.0, e), half, 0.17) - body) + vec2(1e-6));
    var n = normalize(vec3(slope * clamp(1.0 + body / 0.045, -1.0, 1.0) * 1.3, 1.0));
    var colour = CHROME * room(reflect(-eye, n), way) * 0.8 + 0.015;
    let field = body + 0.092;
    let enamel = vec3(0.24, 0.020, 0.014) * (0.65 + 0.45 * ramp(-0.9, 0.9, p.y)) + room(reflect(-eye, vec3(p.x * 0.25, p.y * 0.40, 0.9)), way) * 0.035;
    colour = mix(colour, enamel, inside(field, s.px));

    // The windows. Each reel has its own time, and so its own blur.
    let which = clamp(round(p.x / 0.80), -1.0, 1.0);
    let q = vec2(p.x - which * 0.80, p.y);
    let window = box(q, vec2(0.345, 0.655), 0.045);
    let frame = window - 0.048;
    let bend = clamp(window / 0.048, 0.0, 1.0) * 2.0 - 1.0;
    let out = normalize(vec2(box(q + vec2(e, 0.0), vec2(0.345, 0.655), 0.045) - window, box(q + vec2(0.0, e), vec2(0.345, 0.655), 0.045) - window) + vec2(1e-6));
    n = normalize(vec3(out * bend * 1.2, 1.0));
    colour *= 1.0 - 0.5 * ramp(0.045, 0.0, frame) * step(0.0, frame);
    colour = mix(colour, CHROME * room(reflect(-eye, n), way) * 0.8 + 0.015, inside(frame, s.px));

    if (window < s.px) {
        let i = i32(which) + 1;
        let at = spin.more[0][i] + spin.more[1][i] * s.when;
        // The paper lies on a drum, so what is above and below goes away from the eye.
        let y = clamp(q.y / 0.80, -0.98, 0.98);
        let around = asin(y);
        let along = around * 0.80 / 0.70 - at;
        let one = floor(along + 0.5);
        // Upward comes the picture before.
        let shown = i32(((-one % 6.0) + 6.0) % 6.0);
        let on = vec2(q.x / 0.70, along - one);
        let front = cos(around);
        var paper = vec3(0.76, 0.68, 0.53) * (0.90 + 0.14 * fbm(vec2(q.x * 3.0, along * 2.0)));
        paper = picture(on * 1.08, shown, paper, spin, s.px / 0.70 / front);
        // Two thin lines are printed along the paper.
        paper = mix(paper, spin.accent.rgb * vec3(0.55, 0.35, 0.25), inside(abs(abs(q.x) - 0.315) - 0.008, s.px));
        paper *= 0.08 + 0.95 * pow(front, 1.7);
        paper *= mix(0.35, 1.0, ramp(0.0, -0.10, window + 0.06 * step(0.0, q.y) * 0.5));
        // Glass before it: a broad light above.
        paper += vec3(0.20, 0.19, 0.17) * ramp(0.30, 0.10, abs(q.y - 0.36 - 0.10 * way + 0.12 * q.x)) * 0.40;
        // The line on which it counts.
        paper = mix(paper, vec3(0.62, 0.050, 0.030), 0.72 * inside(abs(q.y) - 0.0085, s.px) * ramp(0.245, 0.265, abs(q.x)));
        colour = mix(colour, paper, inside(window, s.px));
    }
    // An arrow at each side points to that line.
    let arrow = vec2(1.255 - abs(p.x), abs(p.y));
    let point = max(arrow.x * -1.0 - 0.02, arrow.y * 0.85 + arrow.x * 0.8 - 0.055);
    colour = mix(colour, spin.accent.rgb * (0.7 + 0.5 * way), inside(point, s.px));
    return over(paint(colour, inside(body, s.px)), all);
}
