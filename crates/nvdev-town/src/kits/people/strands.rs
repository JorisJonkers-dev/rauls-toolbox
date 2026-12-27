// SPDX-License-Identifier: GPL-3.0-only

//! The picture of hair: single hairs in light grey, which the colour of a person is multiplied with. Its upper half goes on on
//! the other side and lies close on the skull. The lower half has eight strips for the cards, from dense to a few hairs,
//! and every strip runs from the root at its top to thin tips at its bottom.

use super::maths::{Chance, mix, noise, smooth, unit};
use super::sheet::{Painted, byte, image};
use crate::kit::sine_and_cosine;

/// How many strips there are for the cards.
pub const STRIPS: u8 = 8;

/// How the hairs of a sheet run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Runs {
    /// Straight, with a little wave.
    Straight,
    /// In small curls.
    Curled,
}

/// One pixel while the hairs are laid on it.
#[derive(Clone, Copy, Default)]
struct Laid {
    light: f32,
    solid: f32,
    /// How the hair is bent there, from -1 at its left edge to 1 at its right one.
    round: f32,
}

struct Canvas {
    size: usize,
    pixels: Vec<Laid>,
}

/// A hair: a way down the picture.
struct Hair {
    /// Where it begins, to the right and down, from 0 to 1.
    root: [f32; 2],
    /// How far down it goes.
    long: f32,
    /// Half as wide as it is at the root.
    wide: f32,
    light: f32,
    wave: f32,
    seed: f32,
    /// The least and the most that it goes to the right; outside it comes in from the other side.
    within: [f32; 2],
    /// Whether its tip is thin.
    ends: bool,
}

#[allow(clippy::cast_precision_loss, reason = "a picture has few pixels")]
fn number(n: usize) -> f32 {
    n as f32
}

impl Canvas {
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "held within the picture"
    )]
    fn lay(&mut self, hair: &Hair, runs: Runs) {
        let size = number(self.size);
        let from = (hair.root[1] * size).max(0.0) as usize;
        let to = ((hair.root[1] + hair.long) * size).min(size) as usize;
        for row in from..to {
            let share = (number(row) / size - hair.root[1]) / hair.long;
            let down = share * hair.long;
            let slow = noise([hair.seed, down * 7.0, 0.5], 401);
            let quick = noise([hair.seed, down * 26.0, 7.5], 402);
            let bend = match runs {
                Runs::Straight => slow + 0.12 * quick,
                Runs::Curled => 0.8 * slow + 0.9 * quick,
            } * hair.wave
                * smooth(0.0, 0.25, share);
            let middle = (hair.root[0] + bend) * size;
            let thin = if hair.ends {
                mix(1.0, 0.25, smooth(0.45, 1.0, share))
            } else {
                1.0
            };
            let wide = (hair.wide * thin * size).max(0.42);
            // Darker at the root, where others lie above it; lighter towards the tip.
            let light = hair.light * mix(0.82, 1.0, smooth(0.0, 0.30, share));
            let reach = wide + 1.0;
            let mut column = (middle - reach).floor();
            while column <= middle + reach {
                let away = (column + 0.5 - middle) / wide;
                let much = smooth(1.0 + 0.7 / wide, 1.0 - 0.7 / wide, away.abs());
                let place = column / size;
                let [left, right] = hair.within;
                column += 1.0;
                let place = if left <= 0.0 && right >= 1.0 {
                    place.rem_euclid(1.0)
                } else if place < left || place >= right {
                    continue;
                } else {
                    place
                };
                let pixel = ((place * size) as usize).min(self.size - 1);
                let one = &mut self.pixels[row * self.size + pixel];
                let edge = 1.0 - 0.35 * away * away;
                one.light = mix(one.light, light * edge.clamp(0.5, 1.0), much);
                one.round = mix(one.round, away.clamp(-1.0, 1.0), much);
                one.solid = one.solid.max(much);
            }
        }
    }
}

/// Paints the sheet.
pub fn sheet(size: usize, runs: Runs) -> Painted {
    let mut canvas = Canvas {
        size,
        pixels: vec![Laid::default(); size * size],
    };
    let mut chance = Chance::new(400 + u32::from(runs == Runs::Curled));
    // As many hairs as a sheet of 1024 has room for; a smaller one shows fewer.
    let part = number(size) / 1024.0;
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a few thousand hairs"
    )]
    let count = |hairs: f32| (hairs * part).max(8.0) as usize;
    // Below the hairs that one can tell apart there are others, in the shade.
    for row in 0..size * 9 / 20 {
        for one in &mut canvas.pixels[row * size..][..size] {
            (one.light, one.solid) = (0.50, 0.92);
        }
    }
    if runs == Runs::Curled {
        curls(&mut canvas, &mut chance, count(2600.0));
    }
    // Close on the skull: from edge to edge, darker below and lighter above.
    let all = if runs == Runs::Curled {
        0
    } else {
        count(1500.0)
    };
    for hair in 0..all {
        let above = number(hair) / number(all);
        let begins = chance.between(-0.30, 0.34);
        canvas.lay(
            &Hair {
                root: [chance.any(), begins],
                long: (chance.between(0.24, 0.52)).min(0.498 - begins),
                wide: chance.between(0.0008, 0.0017),
                light: mix(0.55, 0.98, above) * chance.between(0.80, 1.10),
                wave: chance.between(0.004, 0.012),
                seed: chance.between(0.0, 90.0),
                within: [0.0, 1.0],
                ends: true,
            },
            runs,
        );
    }
    for strip in 0..STRIPS {
        strip_of(&mut canvas, strip, runs, &mut chance, &count);
    }
    finish(&canvas, if runs == Runs::Curled { 34 } else { 104 })
}

/// Small rings over each other, for tight curls that lie close on the skull. The picture is drawn out there as much across
/// as the skull takes less of it.
fn curls(canvas: &mut Canvas, chance: &mut Chance, all: usize) {
    let size = canvas.size;
    for ring in 0..all {
        let light = mix(0.45, 1.0, number(ring) / number(all)) * chance.between(0.8, 1.1);
        let middle = [chance.any(), chance.between(0.0, 0.46)];
        let radius = chance.between(0.0105, 0.0190);
        let [starts, long] = [chance.between(0.0, 6.0), chance.between(2.8, 5.6)];
        for step in 0_u8..90 {
            let [sine, cosine] = sine_and_cosine(starts + long * f32::from(step) / 90.0);
            let [x, y] = [
                middle[0] + radius * cosine,
                middle[1] + radius * 0.27 * sine,
            ];
            for across in [-1.0_f32, 0.0, 1.0] {
                let x = (x + across * 0.6 / number(size)).rem_euclid(1.0);
                if !(0.0..0.485).contains(&y) {
                    continue;
                }
                #[allow(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "held within the picture"
                )]
                let [column, row] = [x, y].map(|n| ((n * number(size)) as usize).min(size - 1));
                let one = &mut canvas.pixels[row * size + column];
                *one = Laid {
                    light: light * (1.0 - 0.18 * across.abs()),
                    solid: 1.0,
                    round: across * 0.7,
                };
            }
        }
    }
}

/// The left edge of a strip, and how wide each is.
pub fn strip(number: u8) -> [f32; 2] {
    let wide = 1.0 / f32::from(STRIPS);
    [f32::from(number) * wide, wide]
}

fn strip_of(
    canvas: &mut Canvas,
    number_of: u8,
    runs: Runs,
    chance: &mut Chance,
    count: &impl Fn(f32) -> usize,
) {
    let [left, wide] = strip(number_of);
    // The last two are for brows and beards: a few hairs that stand apart.
    let few = number_of >= STRIPS - 2;
    let dense = [150.0, 125.0, 105.0, 88.0, 70.0, 46.0, 20.0, 12.0][usize::from(number_of)];
    let all = count(dense);
    for hair in 0..all {
        let above = number(hair) / number(all);
        // More in the middle than at the edges, so that a card has no edge.
        let side = (chance.any() + chance.any() + chance.any() * 0.6) / 2.6;
        let inner = 0.012;
        let begins = 0.503 + chance.between(0.0, 0.07);
        let long = chance.between(if few { 0.62 } else { 0.66 }, 1.0) * (0.997 - begins);
        // Hairs at the edges are shorter.
        let long = long * mix(1.0, 0.80, smooth(0.25, 0.5, (side - 0.5).abs()));
        canvas.lay(
            &Hair {
                root: [left + inner + side * (wide - 2.0 * inner), begins],
                long,
                wide: chance.between(0.0009, 0.0018) * if few { 1.25 } else { 1.0 },
                light: mix(0.64, 1.0, above) * chance.between(0.80, 1.08),
                wave: chance.between(0.002, 0.011),
                seed: chance.between(0.0, 90.0),
                within: [left, left + wide],
                ends: true,
            },
            runs,
        );
    }
}

/// `gloss` is how smooth the hair is: rings turn everywhere, so a curled head has no bright spot.
fn finish(canvas: &Canvas, gloss: u8) -> Painted {
    let size = canvas.size;
    // Where no hair is, the colour is that of the hairs beside it, so that no edge is dark.
    let mut light: Vec<Option<f32>> = canvas
        .pixels
        .iter()
        .map(|one| (one.solid > 0.02).then_some(one.light))
        .collect();
    for row in 0..size {
        let line = &mut light[row * size..][..size];
        for way in [0, 1] {
            let mut last = None;
            for step in 0..size {
                let column = if way == 0 { step } else { size - 1 - step };
                last = line[column].or(last);
                line[column] = last;
            }
        }
    }
    let colour: Vec<[u8; 4]> = canvas
        .pixels
        .iter()
        .zip(&light)
        .map(|(one, light)| {
            let grey = byte(light.unwrap_or(0.75));
            [grey, grey, grey, byte(one.solid)]
        })
        .collect();
    let bumps: Vec<[u8; 4]> = canvas
        .pixels
        .iter()
        .map(|one| {
            let [x, y, z] = unit([one.round * 0.55, 0.0, 1.0]).map(|n| byte(n * 0.5 + 0.5));
            [x, y, z, gloss]
        })
        .collect();
    Painted {
        colour: image(size, &colour),
        bumps: image(size, &bumps),
    }
}
