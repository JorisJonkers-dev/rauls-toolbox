// SPDX-License-Identifier: GPL-3.0-only

//! The pictures on the particles and on what lies around the fire. All of them are made here.

use bevy::math::{FloatExt, Vec2};
use nvdata_testkit::dds::{Layout, masked_file};

/// Each with its path.
pub fn all() -> Vec<(String, Vec<u8>)> {
    [
        ("flames", four(256, flame)),
        ("smoke", four(256, puff)),
        ("spark", square(32, |at, _| glow(at, 1.2))),
        ("dust", square(32, |at, _| glow(at, 2.0))),
        ("bark", square(128, bark)),
        ("ash", square(128, ash)),
    ]
    .map(|(name, bytes)| (format!("textures/made/{name}.dds"), bytes))
    .into()
}

/// The colour and the alpha of a place from 0 to 1, from the upper left. The number is that of one of several pictures.
type Rule = fn(Vec2, u32) -> [f32; 4];

fn square(pixels: u32, rule: Rule) -> Vec<u8> {
    file(pixels, 1, rule)
}

/// Two by two pictures beside each other.
fn four(pixels: u32, rule: Rule) -> Vec<u8> {
    file(pixels, 2, rule)
}

#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a texture is small, and a colour is a number from 0 to 255"
)]
fn file(pixels: u32, pictures: u32, rule: Rule) -> Vec<u8> {
    let levels = pixels.ilog2() - 1;
    masked_file(pixels, pixels, levels, &Layout::ARGB8888, |level, x, y| {
        let one = (pixels >> level) / pictures;
        let at = Vec2::new((x % one) as f32, (y % one) as f32) + 0.5;
        let number = y / one * pictures + x / one;
        let [red, green, blue, alpha] =
            rule(at / one as f32, number).map(|part| (part.clamp(0.0, 1.0) * 255.0).round() as u32);
        alpha << 24 | red << 16 | green << 8 | blue
    })
}

/// A number from 0 to 1 for a corner of the net on which noise is made.
fn chance(x: f32, y: f32, seed: u32) -> f32 {
    let number = x * 127.1 + y * 311.7 + f32::from(seed.to_le_bytes()[0]) * 74.7;
    (number.sin() * 43_758.547).rem_euclid(1.0)
}

fn noise(at: Vec2, seed: u32) -> f32 {
    let (corner, part) = (at.floor(), at - at.floor());
    let part = part * part * (3.0 - 2.0 * part);
    let near = |x: f32, y: f32| chance(corner.x + x, corner.y + y, seed);
    let above = near(0.0, 0.0).lerp(near(1.0, 0.0), part.x);
    above.lerp(near(0.0, 1.0).lerp(near(1.0, 1.0), part.x), part.y)
}

/// Coarse and fine noise together, from 0 to 1.
fn cloud(at: Vec2, seed: u32) -> f32 {
    let parts = [(1.0, 0.5), (2.1, 0.27), (4.3, 0.15), (8.7, 0.08)];
    parts
        .iter()
        .map(|(fine, strong)| noise(at * *fine, seed) * strong)
        .sum()
}

/// 0 below the first number, 1 above the second one, and no corner on the way.
fn smooth(from: f32, to: f32, at: f32) -> f32 {
    let part = ((at - from) / (to - from)).clamp(0.0, 1.0);
    part * part * (3.0 - 2.0 * part)
}

/// How far it is from the sides of the picture, so that no square is seen.
fn inside(at: Vec2) -> f32 {
    let away = (at - 0.5).abs() * 2.0;
    smooth(1.0, 0.78, away.x) * smooth(1.0, 0.86, away.y)
}

/// A tongue of fire with a hollow foot and loose tips.
fn flame(at: Vec2, number: u32) -> [f32; 4] {
    let up = 1.0 - at.y;
    let sway = noise(Vec2::new(at.x * 1.5, at.y * 2.6), 10 + number) - 0.5;
    let small = noise(Vec2::new(at.x * 5.0, at.y * 5.5), 20 + number) - 0.5;
    let x = (at.x - 0.5) * 2.0 + (sway * 1.1 + small * 0.4) * (0.25 + up);
    let wide = 0.62 * (up * 3.4).min(1.0).sqrt() * (1.0 - up).powf(0.75);
    let body = smooth(1.0, 0.1, x.abs() / wide.max(0.01));
    let threads = cloud(Vec2::new(at.x * 7.0 + sway * 3.0, at.y * 3.2), 30 + number);
    let torn = smooth(0.18 + 0.3 * up, 0.62 + 0.2 * up, threads);
    let light = body * (0.25 + 0.95 * torn) * inside(at);
    [1.0, 1.0, 1.0, light]
}

/// A puff of smoke: thin at its edge, with folds that have a light and a dark side.
fn puff(at: Vec2, number: u32) -> [f32; 4] {
    let middle = (at - 0.5) * 2.0;
    let folds = cloud(at * 3.1, 40 + number);
    let fine = cloud(at * 7.0 + folds * 1.7, 50 + number);
    let away = middle.length() + (folds - 0.5) * 1.1;
    let thick = smooth(1.0, 0.05, away) * (0.35 + 0.9 * fine) * inside(at);
    // What is above a fold is in its light.
    let over = cloud((at - Vec2::new(0.02, 0.05)) * 3.1, 40 + number);
    let light = 0.78 + (folds - over) * 1.6 + (fine - 0.5) * 0.25;
    [light, light, light, thick]
}

/// A small light that has no edge.
fn glow(at: Vec2, sharp: f32) -> [f32; 4] {
    let away = ((at - 0.5) * 2.0).length();
    [1.0, 1.0, 1.0, (1.0 - away).clamp(0.0, 1.0).powf(sharp)]
}

fn bark(at: Vec2, _: u32) -> [f32; 4] {
    let lines = cloud(Vec2::new(at.x * 14.0, at.y * 2.5), 60);
    let burnt = smooth(0.35, 0.75, cloud(at * 3.0, 61));
    let light = (0.35 + 0.8 * lines) * (0.35 + 0.65 * burnt);
    [0.42 * light, 0.31 * light, 0.22 * light, 1.0]
}

fn ash(at: Vec2, _: u32) -> [f32; 4] {
    let light = 0.45 + 0.75 * cloud(at * 6.0, 70);
    [0.40 * light, 0.38 * light, 0.36 * light, 1.0]
}
