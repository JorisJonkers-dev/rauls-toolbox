// SPDX-License-Identifier: GPL-3.0-only

//! Rock: boulders of granite in piles with what broke off them, and slabs of a hard bed that stand out of the ground.
//!
//! Granite breaks along joints into blocks, and the weather makes their edges round while they are still in the ground:
//! [Geologic Formations](https://www.nps.gov/jotr/learn/nature/geologicformations.htm), National Park Service, read
//! 27 December 2026. How large the blocks are is a choice.

use std::f32::consts::TAU;

use super::shape::{Dice, Point, Seen, Stone, lit, paint, shade, stone, tidy};
use crate::kit::{Material, Part, Solid, State, Surface, sine_and_cosine};
use crate::map::noise::{noise, smooth};
use crate::write::Turn;

/// Rock in one mass, with a coarse grain.
pub(super) const fn granite() -> Surface {
    Surface {
        wear: 0.1,
        ..Surface::new(Material::Rock, State::Kept)
    }
    .colour([192, 158, 126])
}

/// Rock that lies in beds.
pub(super) const fn beds() -> Surface {
    Surface {
        wear: 0.8,
        ..Surface::new(Material::Rock, State::Ruined)
    }
    .colour([190, 138, 98])
    .seed(3)
}

/// The points around a stone, for what one bumps into.
pub(super) fn hull(part: &Part, first: usize) -> Solid {
    let points = &part.at[first..];
    // Its outermost points in some directions are enough.
    let mut all: Vec<Point> = Vec::new();
    for n in 0..18_u8 {
        let up = 1.0 - 2.0 * (f32::from(n) + 0.5) / 18.0;
        let flat = (1.0 - up * up).sqrt();
        let [sine, cosine] = sine_and_cosine(f32::from(n) * 2.4);
        let way = [cosine * flat, up, sine * flat];
        let far = |at: &Point| at[0] * way[0] + at[1] * way[1] + at[2] * way[2];
        let last = points.iter().max_by(|a, b| far(a).total_cmp(&far(b)));
        if let Some(at) = last.filter(|at| !all.contains(at)) {
            all.push(*at);
        }
    }
    Solid::Hull(all)
}

/// The light on a stone: dark at its foot and below it, and with the dust of the ground on it there.
fn aged(part: &mut Part, first: usize, seed: u32) {
    paint(part, first, |at, normal| {
        let own = 0.88 + 0.12 * noise([at[0] * 1.1 + at[1], at[2] * 1.1], seed);
        let below = 0.80 + 0.20 * smooth(normal[1], -0.8, 0.3);
        let dust = 1.0 - smooth(at[1], 0.0, 0.35);
        lit(
            [1.0, 1.0 - 0.02 * dust, 1.0 - 0.06 * dust],
            own * below * shade(at[1], 0.35),
        )
    });
}

/// A stone to add: half of its sides, where its middle is, and how finely it is cut near by.
struct Lies {
    half: Point,
    middle: Point,
    turn: Point,
    cells: u8,
}

/// Adds stones to both models of a piece. The small ones are not seen from afar.
fn pile(all: &mut Seen, stones: &[Lies], surface: Surface, sharp: u8, dice: &mut Dice) {
    let mut near = Part::new(surface);
    let mut far = Part::new(surface);
    for lies in stones {
        let form = Stone::new(lies.half, sharp, 0.16, dice);
        let turn = Turn::new(lies.turn);
        let first = near.at.len();
        stone(&mut near, &form, lies.middle, &turn, lies.cells, -0.5);
        aged(&mut near, first, 5);
        if lies.half[0].max(lies.half[2]) > 0.45 {
            all.solid.push(hull(&near, first));
            let first = far.at.len();
            let cells = if lies.half[0] > 0.9 { 3 } else { 2 };
            stone(&mut far, &form, lies.middle, &turn, cells, -0.3);
            aged(&mut far, first, 5);
        }
    }
    tidy(&mut near);
    all.near.push(near);
    if !far.triangles.is_empty() {
        tidy(&mut far);
        all.far.push(far);
    }
}

/// One boulder that lies alone, with a few pieces that came off it.
pub(super) fn boulder(state: State, dice: &mut Dice) -> Seen {
    let mut all = Seen::default();
    let size = if state == State::Kept { 1.35 } else { 0.8 };
    let half = [
        size * dice.between(0.9, 1.25),
        size * dice.between(0.62, 0.85),
        size * dice.between(0.75, 1.0),
    ];
    let mut stones = vec![Lies {
        half,
        middle: [0.0, half[1] * 0.60, 0.0],
        turn: [dice.about(0.2), dice.about(3.0), dice.about(0.2)],
        cells: 11,
    }];
    around(&mut stones, 9, half[0] * 0.9, 2.4 * size, dice);
    pile(&mut all, &stones, granite(), 3, dice);
    all
}

/// Small stones around something, the smaller the farther away.
fn around(stones: &mut Vec<Lies>, count: u8, from: f32, to: f32, dice: &mut Dice) {
    for _ in 0..count {
        let far = dice.part() * dice.part();
        let away = from + (to - from) * far;
        let [sine, cosine] = sine_and_cosine(dice.between(0.0, TAU));
        let size = dice.between(0.05, 0.24) * (1.15 - 0.8 * far);
        let half = [
            size * dice.between(0.9, 1.4),
            size * dice.between(0.6, 0.9),
            size * dice.between(0.7, 1.1),
        ];
        stones.push(Lies {
            half,
            middle: [
                cosine * away,
                half[1] * dice.between(0.1, 0.55),
                sine * away,
            ],
            turn: [dice.about(0.4), dice.about(3.0), dice.about(0.4)],
            cells: if size > 0.14 { 3 } else { 2 },
        });
    }
}

/// A pile: blocks that stood on each other, of which the upper ones slid.
pub(super) fn heap(_state: State, dice: &mut Dice) -> Seen {
    let mut all = Seen::default();
    let mut stones = Vec::new();
    let mut turn = dice.between(0.0, TAU);
    let count = 5_u8;
    for n in 0..count {
        turn += TAU / f32::from(count) + dice.about(0.35);
        let [sine, cosine] = sine_and_cosine(turn);
        let away = dice.between(1.1, 2.3);
        let size = dice.between(0.85, 1.75);
        let half = [
            size * dice.between(0.95, 1.3),
            size * dice.between(0.65, 0.95),
            size * dice.between(0.75, 1.0),
        ];
        stones.push(Lies {
            half,
            middle: [
                cosine * away,
                half[1] * dice.between(0.45, 0.75),
                sine * away,
            ],
            turn: [dice.about(0.25), dice.about(3.0), dice.about(0.25)],
            cells: if n < 3 { 9 } else { 8 },
        });
    }
    // Two lie on the others.
    for high in [1.8, 2.3] {
        let size = dice.between(0.8, 1.35);
        stones.push(Lies {
            half: [size * 1.2, size * 0.78, size * 0.9],
            middle: [dice.about(0.5), high, dice.about(0.5)],
            turn: [dice.about(0.35), dice.about(3.0), dice.about(0.35)],
            cells: 8,
        });
    }
    around(&mut stones, 16, 2.2, 4.4, dice);
    pile(&mut all, &stones, granite(), 3, dice);
    all
}

/// Small stones that grow by themselves, as grass does: a few of them in a patch of about a square metre, which the
/// engine sows on the scrub and on the gravel below the cliffs. They are cut coarsely, so that the piece stays small.
pub(super) fn sown_stones(dice: &mut Dice) -> Seen {
    let mut all = Seen::default();
    let mut stones = Vec::new();
    for n in 0..4_u8 {
        let [sine, cosine] = sine_and_cosine(f32::from(n) * 2.4 + dice.about(0.5));
        let away = 0.10 + 0.22 * dice.part();
        let size = dice.between(0.07, 0.16);
        let half = [
            size * dice.between(0.9, 1.4),
            size * dice.between(0.6, 0.9),
            size * dice.between(0.7, 1.1),
        ];
        stones.push(Lies {
            half,
            middle: [cosine * away, half[1] * 0.4, sine * away],
            turn: [dice.about(0.4), dice.about(3.0), dice.about(0.4)],
            cells: 2,
        });
    }
    pile(&mut all, &stones, granite(), 3, dice);
    all
}

/// A hard bed that stands out of the ground: slabs that lie level, broken across, with the soft ground washed out below.
pub(super) fn ledge(state: State, dice: &mut Dice) -> Seen {
    let mut all = Seen::default();
    let mut stones = Vec::new();
    let courses: &[f32] = if state == State::Kept {
        &[0.08, 0.50, 0.86]
    } else {
        &[0.10, 0.46]
    };
    for (n, high) in (0_u8..).zip(courses) {
        let back = 0.55 * f32::from(n);
        let mut x = -3.4 + 0.7 * f32::from(n) + dice.about(0.3);
        while x < 3.1 - 0.6 * f32::from(n) {
            let wide = dice.between(0.55, 1.25);
            let deep = dice.between(0.9, 1.35);
            stones.push(Lies {
                half: [wide * 1.04, dice.between(0.19, 0.25), deep],
                middle: [x + wide, high + dice.about(0.03), back + dice.about(0.16)],
                turn: [dice.about(0.035), dice.about(0.10), dice.about(0.03)],
                cells: 5,
            });
            x += 2.0 * wide;
        }
    }
    // What broke off lies before it.
    for _ in 0..7_u8 {
        let size = dice.between(0.14, 0.42);
        stones.push(Lies {
            half: [size * 1.4, size * 0.5, size],
            middle: [dice.about(3.0), size * 0.22, -dice.between(1.1, 2.7)],
            turn: [dice.about(0.35), dice.about(3.0), dice.about(0.3)],
            cells: 4,
        });
    }
    pile(&mut all, &stones, beds(), 5, dice);
    all
}
