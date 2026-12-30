// SPDX-License-Identifier: GPL-3.0-only

//! The colours and the bumps of the place, made by code.

use bevy::image::Image;
use nvengine_assets::TextureKind;

use super::paint::{Tone, between, directions, noise, plates, rough, stones, texture, times};
use super::{far, fire, plants};

const LIME: Tone = [0.86, 0.84, 0.77];
const TEAL: Tone = [0.17, 0.42, 0.42];
const TILE: Tone = [0.66, 0.33, 0.22];

/// Textures with their names.
pub type Textures = Vec<(&'static str, TextureKind, Image)>;

/// Every texture.
pub fn all() -> Textures {
    let mut all = textures_of_houses();
    all.extend(textures_of_ground());
    all.extend(textures_with_holes());
    all.extend(plants::pictures());
    all.extend(fire::pictures());
    all.push((far::COLOURS, TextureKind::Colour, far::picture()));
    all
}

fn solid([r, g, b]: Tone) -> [f32; 4] {
    [r, g, b, 1.0]
}

/// Walls, roofs, wood and iron. The glaze of the tiles and the paint of the wood shine where neither moss nor wear is on them.
fn textures_of_houses() -> Textures {
    let wall = |at: [f32; 2]| {
        let stain = rough(at, 3, 11);
        let bare = ((rough(at, 5, 12) - 0.62) * 14.0).clamp(0.0, 1.0);
        let lime = times(
            between(LIME, [0.62, 0.57, 0.47], (stain - 0.45) * 1.5),
            0.94 + 0.12 * rough(at, 40, 13),
        );
        let (joint, own) = stones(at, [8, 24], true, 14);
        let brick = times(
            [0.55, 0.36, 0.28],
            (0.72 + 0.4 * own) * (0.55 + 0.45 * (joint * 5.0).min(1.0)),
        );
        solid(between(lime, brick, bare))
    };
    let boards = |tone: Tone, seed: u32| {
        move |at: [f32; 2]| {
            let (joint, own) = stones([at[1], at[0]], [1, 8], false, seed);
            let grain = rough([at[0] * 6.0 % 1.0, at[1]], 6, seed + 1);
            let worn = ((rough(at, 6, seed + 2) - 0.55) * 7.0).clamp(0.0, 1.0);
            let painted = times(tone, 0.8 + 0.3 * own + 0.25 * (grain - 0.5));
            let wood = times([0.52, 0.45, 0.36], 0.75 + 0.5 * grain);
            solid(times(
                between(painted, wood, worn),
                0.3 + 0.7 * (joint * 9.0).min(1.0),
            ))
        }
    };
    let tiles = |at: [f32; 2]| {
        let (joint, own) = stones(at, [12, 12], true, 31);
        let round = 0.7 + 0.35 * ((at[0] * 12.0 * std::f32::consts::TAU).cos() * 0.5 + 0.5);
        let moss = ((rough(at, 4, 32) - 0.6) * 6.0).clamp(0.0, 0.7);
        let tile = times(
            TILE,
            (0.75 + 0.45 * own) * round * (0.4 + 0.6 * (joint * 4.0).min(1.0)),
        );
        solid(between(tile, [0.36, 0.38, 0.22], moss))
    };
    let grey = |tone: Tone, seed: u32| {
        move |at: [f32; 2]| solid(times(tone, 0.72 + 0.55 * rough(at, 12, seed)))
    };
    let tiles_high = |at: [f32; 2]| {
        let (joint, _) = stones(at, [12, 12], true, 31);
        let round = (at[0] * 12.0 * std::f32::consts::TAU).cos() * 0.5 + 0.5;
        round * 0.8 + (joint * 4.0).min(1.0) * 0.5 + 0.1 * rough(at, 30, 33)
    };
    let glaze = |at: [f32; 2]| 1.0 - ((rough(at, 4, 32) - 0.55) * 6.0).clamp(0.0, 1.0);
    let paint_high = |at: [f32; 2]| {
        let (joint, _) = stones([at[1], at[0]], [1, 8], false, 21);
        (joint * 9.0).min(1.0) + 0.2 * rough([at[0] * 6.0 % 1.0, at[1]], 6, 22)
    };
    let paint = |at: [f32; 2]| 0.6 * (1.0 - ((rough(at, 6, 23) - 0.55) * 7.0).clamp(0.0, 1.0));
    let ways = [
        ("tiles-way", directions(tiles_high, 5.0, glaze)),
        ("teal-way", directions(paint_high, 3.0, paint)),
    ];
    let all = [
        ("wall", texture(true, wall)),
        ("teal", texture(true, boards(TEAL, 21))),
        ("boards", texture(true, boards([0.50, 0.42, 0.33], 25))),
        ("tiles", texture(true, tiles)),
        ("wood", texture(true, grey([0.36, 0.29, 0.22], 81))),
        ("dry-wood", texture(true, grey([0.62, 0.56, 0.49], 84))),
        ("iron", texture(true, grey([0.24, 0.26, 0.27], 82))),
        ("pane", texture(true, grey([0.12, 0.16, 0.18], 83))),
        ("glass", texture(true, |_| [1.0, 0.86, 0.60, 1.0])),
    ];
    let all = all.map(|(name, image)| (name, TextureKind::Colour, image));
    let ways = ways.map(|(name, image)| (name, TextureKind::Values, image));
    all.into_iter().chain(ways).collect()
}

/// The ground and the road, each with its directions.
fn textures_of_ground() -> Textures {
    let setts_high = |at: [f32; 2]| {
        let (joint, own) = stones(at, [10, 16], true, 41);
        (joint * 3.2).min(1.0).sqrt() * (0.8 + 0.2 * own) + 0.12 * rough(at, 30, 42)
    };
    let setts = move |at: [f32; 2]| {
        let (joint, own) = stones(at, [10, 16], true, 41);
        let stone = between([0.47, 0.46, 0.45], [0.60, 0.54, 0.47], own);
        let stone = times(stone, 0.75 + 0.35 * rough(at, 24, 43));
        solid(between([0.27, 0.25, 0.20], stone, (joint * 5.0).min(1.0)))
    };
    // Sand in small waves of the wind, with a few stones.
    let sand_high = |at: [f32; 2]| {
        let bent =
            at[1] * 7.0 + 2.6 * rough(at, 2, 51) + 0.35 * (at[0] * std::f32::consts::TAU).sin();
        let calm = (rough(at, 2, 57) * 1.6 - 0.4).clamp(0.0, 1.0);
        0.5 + 0.5 * calm * (bent * std::f32::consts::TAU).sin() + 0.7 * rough(at, 40, 52)
    };
    let sand = move |at: [f32; 2]| {
        let (stone, own) = plates(at, 26, 55);
        let is_stone = if own > 0.93 {
            (stone * 5.0 - 0.6).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let grain = 0.80 + 0.26 * rough(at, 60, 54) + 0.10 * sand_high(at);
        let ground = times(
            between([0.66, 0.53, 0.38], [0.80, 0.68, 0.50], rough(at, 5, 53)),
            grain,
        );
        solid(between(
            ground,
            times([0.52, 0.45, 0.38], 0.7 + 0.5 * rough(at, 30, 56)),
            is_stone,
        ))
    };
    let cracked_high =
        |at: [f32; 2]| (plates(at, 6, 65).0 * 9.0).min(1.0) + 0.12 * rough(at, 24, 66);
    let cracked = |at: [f32; 2]| {
        let (edge, own) = plates(at, 6, 65);
        let plate = times(
            [0.80, 0.73, 0.61],
            0.82 + 0.16 * own + 0.16 * rough(at, 20, 67),
        );
        solid(between([0.36, 0.28, 0.20], plate, edge * 11.0))
    };
    let rock_high = |at: [f32; 2]| rough(at, 6, 91) + 0.8 * (plates(at, 5, 92).0 * 4.0).min(1.0);
    let rock = |at: [f32; 2]| {
        let (edge, own) = plates(at, 5, 92);
        let stone = between(
            [0.58, 0.40, 0.29],
            [0.74, 0.55, 0.40],
            0.5 * own + 0.5 * rough(at, 8, 93),
        );
        solid(times(
            stone,
            (0.62 + 0.4 * (edge * 5.0).min(1.0)) * (0.8 + 0.4 * rough(at, 40, 94)),
        ))
    };
    let earth_high = |at: [f32; 2]| rough(at, 9, 61) + 0.3 * rough(at, 44, 62);
    let earth = |at: [f32; 2]| {
        let pebble = ((rough(at, 40, 63) - 0.6) * 9.0).clamp(0.0, 1.0);
        let ground = times([0.62, 0.49, 0.35], 0.7 + 0.6 * rough(at, 7, 64));
        solid(between(ground, [0.76, 0.69, 0.58], pebble))
    };
    let (colour, values) = (TextureKind::Colour, TextureKind::Values);
    let shine = |at: [f32; 2]| 0.25 + 0.75 * rough(at, 20, 44);
    vec![
        ("setts", colour, texture(true, setts)),
        ("setts-way", values, directions(setts_high, 14.0, shine)),
        ("sand", colour, texture(true, sand)),
        ("sand-way", values, directions(sand_high, 2.0, |_| 0.0)),
        ("cracked", colour, texture(true, cracked)),
        (
            "cracked-way",
            values,
            directions(cracked_high, 7.0, |_| 0.0),
        ),
        ("rock", colour, texture(true, rock)),
        ("rock-way", values, directions(rock_high, 9.0, |_| 0.0)),
        ("earth", colour, texture(true, earth)),
        ("earth-way", values, directions(earth_high, 9.0, |_| 0.0)),
    ]
}

/// A fence of wire and a dry bush: one sees through where the alpha is low.
fn textures_with_holes() -> Textures {
    // A mesh of thin wire: seen where the alpha is high.
    let mesh = |[u, v]: [f32; 2]| {
        let on = |t: f32| 1.0 - ((t * 10.0).fract() - 0.5).abs() * 2.0;
        let line = |t: f32| (on(t.rem_euclid(1.0)) - 0.82).max(0.0) / 0.18;
        [0.55, 0.57, 0.56, line(u + v).max(line(u - v)).sqrt()]
    };
    // A dry bush: twigs that go apart from the middle of the lower side, thinner to the outside.
    let scrub = |[u, v]: [f32; 2]| {
        let (x, y) = ((u - 0.5) * 2.0, 1.0 - v);
        let (far, turn) = (x.hypot(y), (y + 0.04).atan2(x) / std::f32::consts::PI);
        let twig = noise(
            [
                turn.clamp(0.0, 1.0),
                far * 0.12 + 0.3 * rough([u, v], 5, 73),
            ],
            42,
            71,
        );
        let ragged = far + 0.35 * (rough([u, v], 9, 72) - 0.5);
        let is_there = twig > 0.42 + 0.30 * ragged && ragged < 0.95;
        let light = 0.55 + 0.45 * far + 0.5 * (twig - 0.5);
        let [r, g, b] = times(
            between([0.44, 0.40, 0.27], [0.74, 0.66, 0.43], rough([u, v], 7, 74)),
            light,
        );
        [r, g, b, if is_there { 1.0 } else { 0.0 }]
    };
    let all = [
        ("mesh", texture(true, mesh)),
        ("scrub", texture(true, scrub)),
    ];
    all.map(|(name, image)| (name, TextureKind::Colour, image))
        .into()
}
