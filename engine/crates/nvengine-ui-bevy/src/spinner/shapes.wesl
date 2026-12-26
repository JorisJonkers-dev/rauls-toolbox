// SPDX-License-Identifier: GPL-3.0-only
//
// What the drawings of the spinners share: noise, shapes by their distance, digits, light on metal and wood, and the tones
// of the look.

const PI: f32 = 3.14159265;
const TAU: f32 = 6.28318531;

/// What is known about a spinner now. The names are those of `Spin` in `mod.rs`.
struct Spin {
    /// What moves, as the head of each drawing says. The first four are always: how far it is turned, how fast it turns, how
    /// much is loaded, and how far its light is on its way.
    state: vec4<f32>,
    more: array<vec4<f32>, 2>,
    /// The five tones of the look, from the darkest to the lightest.
    tones: array<vec4<f32>, 5>,
    /// The accent of the look. The last number says how far all colours go over into the tones.
    accent: vec4<f32>,
}

/// From 0 at the first number to 1 at the second, softly at both ends. The first can be the larger one: what WGSL has for this says
/// nothing of that on every system.
fn ramp(none: f32, all: f32, x: f32) -> f32 {
    let t = saturate((x - none) / (all - none));
    return t * t * (3.0 - 2.0 * t);
}

/// A sample of one pixel: where it is, how large the pixel is, and at which part of the time of the picture, from -0.5 to 0.5.
struct Sample {
    p: vec2<f32>,
    px: f32,
    when: f32,
}

fn hash1(n: f32) -> f32 {
    return fract(sin(n * 127.1) * 43758.547);
}

fn hash2(p: vec2<f32>) -> f32 {
    let q = fract(p * vec2(0.1031, 0.1030));
    let r = q + dot(q, q.yx + 33.33);
    return fract((r.x + r.y) * r.x * 7.13 + r.y);
}

fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = p - i;
    let u = f * f * (3.0 - 2.0 * f);
    let a = mix(hash2(i), hash2(i + vec2(1.0, 0.0)), u.x);
    let b = mix(hash2(i + vec2(0.0, 1.0)), hash2(i + vec2(1.0, 1.0)), u.x);
    return mix(a, b, u.y);
}

fn fbm(p: vec2<f32>) -> f32 {
    var sum = 0.0;
    var q = p;
    var part = 0.5;
    for (var i = 0; i < 4; i++) {
        sum += part * noise(q);
        q = mat2x2(1.6, 1.2, -1.2, 1.6) * q + 11.3;
        part *= 0.5;
    }
    return sum;
}

fn turned(p: vec2<f32>, by: f32) -> vec2<f32> {
    let c = cos(by);
    let s = sin(by);
    return vec2(c * p.x + s * p.y, c * p.y - s * p.x);
}

/// How much of a pixel is inside of a shape, by the distance to its edge.
fn inside(d: f32, px: f32) -> f32 {
    return saturate(0.5 - d / px);
}

/// This over that, both with their colours multiplied by how solid they are.
fn over(above: vec4<f32>, below: vec4<f32>) -> vec4<f32> {
    return above + below * (1.0 - above.a);
}

fn paint(colour: vec3<f32>, solid: f32) -> vec4<f32> {
    return vec4(colour * solid, solid);
}

/// Light alone, which covers nothing.
fn glow(colour: vec3<f32>, strength: f32) -> vec4<f32> {
    return vec4(colour * strength, 0.0);
}

fn box(p: vec2<f32>, half: vec2<f32>, round: f32) -> f32 {
    let q = abs(p) - half + round;
    return length(max(q, vec2(0.0))) + min(max(q.x, q.y), 0.0) - round;
}

fn line(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let along = b - a;
    let h = saturate(dot(p - a, along) / dot(along, along));
    return length(p - a - along * h);
}

/// Part of a circle from its top to both sides, as far as this angle.
fn arc(p: vec2<f32>, r: f32, half: f32) -> f32 {
    let q = vec2(abs(p.x), p.y);
    let end = vec2(sin(half), cos(half));
    if (end.y * q.x > end.x * q.y) {
        return length(q - end * r);
    }
    return abs(length(q) - r);
}

/// The distance to the middle of the stroke of a digit that is 2 high and about 1.1 wide.
fn digit(p: vec2<f32>, which: i32) -> f32 {
    let w = 0.46;
    switch (which) {
        case 0: { return abs(box(p, vec2(w, 0.86), w)); }
        case 1: {
            return min(line(p, vec2(0.08, -0.86), vec2(0.08, 0.86)), line(p, vec2(0.08, 0.86), vec2(-0.26, 0.56)));
        }
        case 2: {
            let top = arc(turned(p - vec2(0.0, 0.42), -0.35), 0.45, 1.7);
            return min(top, min(line(p, vec2(0.41, 0.24), vec2(-0.46, -0.86)), line(p, vec2(-0.46, -0.86), vec2(0.47, -0.86))));
        }
        case 3: {
            let up = arc(turned(p - vec2(-0.03, 0.45), -1.25), 0.41, 2.1);
            return min(up, arc(turned(p - vec2(-0.03, -0.41), -1.87), 0.45, 2.15));
        }
        case 4: {
            return min(line(p, vec2(0.18, -0.86), vec2(0.18, 0.86)),
                min(line(p, vec2(0.18, 0.86), vec2(-0.5, -0.36)), line(p, vec2(-0.5, -0.36), vec2(0.5, -0.36))));
        }
        case 5: {
            let bow = arc(turned(p - vec2(-0.05, -0.34), -1.65), 0.52, 2.2);
            return min(bow, min(line(p, vec2(-0.38, 0.86), vec2(0.42, 0.86)), line(p, vec2(-0.36, 0.86), vec2(-0.38, 0.08))));
        }
        case 6: {
            return min(abs(box(p - vec2(0.0, -0.38), vec2(w, 0.48), w)), line(p, vec2(-0.43, -0.22), vec2(0.2, 0.86)));
        }
        case 7: { return min(line(p, vec2(-0.46, 0.86), vec2(0.46, 0.86)), line(p, vec2(0.46, 0.86), vec2(-0.12, -0.86))); }
        case 8: {
            return min(abs(box(p - vec2(0.0, 0.45), vec2(0.39, 0.41), 0.39)),
                abs(box(p - vec2(0.0, -0.4), vec2(w, 0.46), w)));
        }
        default: {
            return min(abs(box(p - vec2(0.0, 0.38), vec2(w, 0.48), w)), line(p, vec2(0.43, 0.22), vec2(-0.2, -0.86)));
        }
    }
}

/// The distance to the strokes of a number with one or two digits, each 2 high.
fn number(p: vec2<f32>, which: i32) -> f32 {
    if (which < 10) {
        return digit(p, which);
    }
    return min(digit(p + vec2(0.66, 0.0), which / 10), digit(p - vec2(0.66, 0.0), which % 10));
}

/// The room around a thing: dark below, a dim ceiling, a large lamp to the left, and a small one to the right. `way` moves the
/// large one, so that a shine passes over what is polished.
fn room(d: vec3<f32>, way: f32) -> vec3<f32> {
    let up = saturate(0.5 + 0.5 * d.y);
    var light = mix(vec3(0.035, 0.025, 0.02), vec3(0.34, 0.31, 0.28), up * up);
    let lamp = normalize(vec3(-0.75 + 1.1 * way, 0.8, 0.45));
    light += vec3(3.4, 3.0, 2.5) * ramp(0.88, 0.975, dot(d, lamp));
    light += vec3(0.7, 0.75, 0.85) * ramp(0.90, 0.99, dot(d, normalize(vec3(0.85, 0.35, 0.2))));
    return light;
}

const BRASS: vec3<f32> = vec3(0.83, 0.53, 0.20);
const CHROME: vec3<f32> = vec3(0.72, 0.72, 0.70);

/// Wood with its grain along x.
fn wood(p: vec2<f32>, dark: vec3<f32>, light: vec3<f32>) -> vec3<f32> {
    let rings = fbm(vec2(p.x * 1.6, p.y * 9.0));
    let fibre = noise(vec2(p.x * 9.0, p.y * 70.0));
    return mix(dark, light, saturate(0.15 + 1.1 * rings + 0.25 * (fibre - 0.5)));
}

fn brightness(colour: vec3<f32>) -> f32 {
    return dot(colour, vec3(0.2126, 0.7152, 0.0722));
}

/// The tone that a light has in the look.
fn toned(light: f32, spin: Spin) -> vec3<f32> {
    // The tones are at the light that an eye sees and not at that of a lamp.
    let l = pow(saturate(light), 0.4545);
    if (l < 0.30) { return mix(spin.tones[0].rgb, spin.tones[1].rgb, l / 0.30); }
    if (l < 0.58) { return mix(spin.tones[1].rgb, spin.tones[2].rgb, (l - 0.30) / 0.28); }
    if (l < 0.82) { return mix(spin.tones[2].rgb, spin.tones[3].rgb, (l - 0.58) / 0.24); }
    return mix(spin.tones[3].rgb, spin.tones[4].rgb, (l - 0.82) / 0.18);
}

/// Bright light goes over into white softly, as on a film.
fn filmed(colour: vec3<f32>) -> vec3<f32> {
    let x = max(colour, vec3(0.0));
    return saturate((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14));
}
