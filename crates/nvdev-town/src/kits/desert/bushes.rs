// SPDX-License-Identifier: GPL-3.0-only

//! Creosote bush, burrobush, grass, and bushes that the wind rolled against something. Those whose names begin with `sown` grow by
//! themselves where the ground is right for them.
//!
//! Creosote gets up to 12 feet high, more often half of that, and has many slender stems from one root and small leaves:
//! [Mojave Desert Plant Guide, Creosote](https://www.blm.gov/sites/default/files/docs/2025-02/Mojave-Desert-Plant-Guide-Creosote.pdf).
//! Burrobush is a low round bush of 4 to 16 inches that is up to a metre wide:
//! [the same, White Bursage](https://www.blm.gov/sites/default/files/docs/2025-02/Mojave-Desert-Plant-Guide-White-Bursage.pdf).
//! Both are works of the Bureau of Land Management, read 27 December 2026.

use std::f32::consts::TAU;

use super::cactus::{OLD, YOUNG, straw};
use super::shape::{
    Dice, Point, Seen, blade, cross, leaf, less, lit, long, mix, number, off, plus, stem, tone,
    unit,
};
use crate::kit::{Part, State, sine_and_cosine};

/// Creosote: a vase of thin dark stems that fork, with leaves at their ends only.
pub(super) fn creosote(age: u8, state: State, dice: &mut Dice) -> Seen {
    let mut all = Seen::default();
    let dead = state == State::Ruined;
    let (high, stems) = match age {
        YOUNG => (0.65, 12_u8),
        OLD => (2.3, 30),
        _ => (1.35, 22),
    };
    let mut wood = Part::new(straw());
    let mut green = Part::new(straw());
    let mut far = Part::new(straw());
    let dark = if dead {
        [[0.80; 3], [0.95; 3]]
    } else {
        [[0.42, 0.38, 0.34], [0.62, 0.52, 0.42]]
    };
    for n in 0..stems {
        let around = f32::from(n) * 2.4 + dice.about(0.3);
        let [sine, cosine] = sine_and_cosine(around);
        let out = 0.12 + 0.62 * (f32::from(n) / f32::from(stems)).sqrt() + dice.about(0.08);
        let up = high * dice.between(0.72, 1.05) * (1.12 - 0.42 * out);
        let far_out = high * 0.92 * out;
        let bend = |t: f32, dice: &mut Dice| {
            let wave = 0.045 * high * t;
            [
                cosine * far_out * t * (0.65 + 0.35 * t) + dice.about(wave),
                up * t - 0.03,
                sine * far_out * t * (0.65 + 0.35 * t) + dice.about(wave),
            ]
        };
        let root = [cosine * 0.05 * high, -0.05, sine * 0.05 * high];
        let [knee, neck, tip] = [bend(0.38, dice), bend(0.72, dice), bend(1.0, dice)];
        let wide = 0.0075 * high.max(0.8);
        stem(
            &mut wood,
            &[
                (root, wide * 1.1),
                (knee, 0.8 * wide),
                (neck, 0.5 * wide),
                (tip, 0.0),
            ],
            4,
            dark,
        );
        stem(
            &mut far,
            &[(root, 1.6 * wide), (tip, 0.4 * wide)],
            3,
            [[0.30, 0.28, 0.26], [0.36, 0.35, 0.28]],
        );
        let twigs = if age == YOUNG { 4 } else { 7_u8 };
        for twig in 0..twigs {
            let t = 0.42 + 0.58 * f32::from(twig) / f32::from(twigs);
            let from = if t < 0.72 {
                mix(knee, neck, (t - 0.38).max(0.0) / 0.34)
            } else {
                mix(neck, tip, (t - 0.72) / 0.28)
            };
            let way = off(
                unit([cosine * out, 1.0, sine * out]),
                dice.between(0.35, 0.95),
                dice.between(0.0, TAU),
            );
            let end = plus(from, way, high * dice.between(0.13, 0.26));
            stem(
                &mut wood,
                &[(from, 0.42 * wide), (end, 0.0)],
                3,
                [dark[1]; 2],
            );
            if dead {
                continue;
            }
            // Small leaves in pairs, close together near the end. They shine a little yellow.
            for _ in 0..10_u8 {
                let at = mix(from, end, dice.between(0.15, 1.04));
                let way = unit(plus(way, dice.way(), 1.1));
                let size = dice.between(0.034, 0.056);
                let light = dice.between(0.72, 1.12);
                blade(
                    &mut green,
                    [at, plus(at, way, size)],
                    0.52 * size,
                    crown(at, high),
                    lit([0.66, 0.78, 0.42], light),
                );
            }
            let light = dice.between(0.55, 0.85);
            blade(
                &mut far,
                [mix(from, end, 0.2), plus(end, way, 0.05)],
                0.11 * high,
                crown(end, high),
                lit([0.62, 0.74, 0.42], light),
            );
        }
    }
    wood.append(&green);
    all.near.push(wood);
    if age == OLD {
        all.far.push(far);
    }
    all
}

/// Where the crown of a bush faces at a place on it. All leaves there take the light in this way, so it looks like one bush.
fn crown(at: Point, high: f32) -> Point {
    unit([at[0], 0.6 * at[1] + 0.35 * high, at[2]])
}

/// Burrobush: a low round bush of fine twigs, white-grey, with some leaves.
pub(super) fn burrobush(age: u8, state: State, dice: &mut Dice) -> Seen {
    let mut all = Seen::default();
    let dead = state == State::Ruined;
    let (wide, twigs) = match age {
        YOUNG => (0.17, 34_u8),
        OLD => (0.46, 110),
        _ => (0.31, 70),
    };
    let mut wood = Part::new(straw());
    let colour = if dead {
        [0.62, 0.58, 0.56]
    } else {
        [0.80, 0.82, 0.70]
    };
    for n in 0..twigs {
        let t = (f32::from(n) + 0.5) / f32::from(twigs);
        let way = off(
            [0.0, 1.0, 0.0],
            1.42 * t.sqrt(),
            f32::from(n) * 2.4 + dice.about(0.3),
        );
        let root = [way[0] * 0.10 * wide, 0.0, way[2] * 0.10 * wide];
        let size = wide * dice.between(0.82, 1.12);
        let knee = plus(plus(root, way, 0.55 * size), dice.way(), 0.07 * wide);
        let tip = plus(plus(root, way, size), dice.way(), 0.10 * wide);
        let faces = crown(tip, wide);
        let light = dice.between(0.78, 1.10);
        let low = lit([0.60, 0.52, 0.44], 0.55);
        leaf(
            &mut wood,
            [root, tip],
            0.007,
            faces,
            [low, lit(colour, light)],
        );
        for _ in 0..2_u8 {
            let from = mix(root, knee, dice.between(0.55, 1.1));
            let end = plus(
                from,
                unit(plus(way, dice.way(), 0.8)),
                wide * dice.between(0.22, 0.42),
            );
            leaf(
                &mut wood,
                [from, end],
                0.006,
                crown(end, wide),
                [lit(colour, 0.6), lit(colour, light)],
            );
            if !dead {
                let green = lit([0.70, 0.78, 0.60], dice.between(0.75, 1.1));
                let size = dice.between(0.018, 0.034);
                blade(
                    &mut wood,
                    [end, plus(end, unit(plus(way, dice.way(), 1.0)), size)],
                    0.5 * size,
                    crown(end, wide),
                    green,
                );
            }
        }
    }
    all.near.push(wood);
    all
}

/// The same bushes with fewer twigs, for the hundreds that stand by themselves.
pub(super) fn sown_bush(high: f32, wide: f32, colour: [f32; 3], dice: &mut Dice) -> Seen {
    let mut all = Seen::default();
    let mut bush = Part::new(straw());
    let slender = high > 0.8;
    let stems = if slender { 11 } else { 12_u8 };
    let dark = lit([0.52, 0.46, 0.40], 0.62);
    for n in 0..stems {
        let t = (f32::from(n) + 0.5) / f32::from(stems);
        let angle = if slender {
            0.15 + 0.62 * t.sqrt()
        } else {
            1.38 * t.sqrt()
        };
        let way = off([0.0, 1.0, 0.0], angle, f32::from(n) * 2.4 + dice.about(0.4));
        let size = if slender { high } else { wide } * dice.between(0.78, 1.10);
        let root = [way[0] * 0.05, -0.02, way[2] * 0.05];
        let tip = plus(root, way, size);
        let thin = if slender { 0.013 } else { 0.007 };
        leaf(&mut bush, [root, tip], thin, crown(tip, high), [dark; 2]);
        // Two twigs on each, and the leaves stand on them and on the end of the stem.
        for m in 0..3_u8 {
            let from = mix(root, tip, dice.between(0.42, 0.78));
            let goes = unit(plus(way, dice.way(), 0.9));
            let end = plus(from, goes, size * dice.between(0.24, 0.42));
            let [from, end] = if m == 0 { [from, tip] } else { [from, end] };
            if m > 0 {
                leaf(
                    &mut bush,
                    [from, end],
                    0.7 * thin,
                    crown(end, high),
                    [dark; 2],
                );
            }
            for n in 0..5_u8 {
                let at = mix(from, end, 0.25 + 0.17 * f32::from(n) + dice.about(0.06));
                let out = unit(plus(goes, dice.way(), 1.0));
                let long = if slender {
                    dice.between(0.05, 0.085)
                } else {
                    dice.between(0.035, 0.07)
                };
                let light = dice.between(0.70, 1.10) * (0.80 + 0.20 * t);
                leaf(
                    &mut bush,
                    [at, plus(at, out, long)],
                    if slender { 0.46 } else { 0.24 } * long,
                    crown(at, high),
                    [lit(colour, 0.8 * light), lit(colour, light)],
                );
            }
        }
    }
    all.near.push(bush);
    all
}

/// Grass in a tuft, as it dried: last year's stalks, fine and pale, some broken over.
pub(super) fn sown_grass(dice: &mut Dice) -> Seen {
    let mut all = Seen::default();
    let mut dry = Part::new(straw());
    for n in 0..30_u8 {
        let around = f32::from(n) * 2.4 + dice.about(0.5);
        let t = (f32::from(n) + 0.5) / 30.0;
        let way = off([0.0, 1.0, 0.0], 0.08 + 0.85 * t, around);
        let root = [way[0] * 0.05, -0.01, way[2] * 0.05];
        let size = dice.between(0.17, 0.31) * (1.1 - 0.35 * t);
        let knee = plus(root, way, 0.6 * size);
        let droops = unit(plus(way, [way[0], -0.5, way[2]], 0.55));
        let tip = plus(knee, droops, 0.45 * size);
        let faces = unit([way[0], 1.1, way[2]]);
        let light = dice.between(0.80, 1.10);
        let old = dice.part();
        let colour = [1.0, 0.94 - 0.08 * old, 0.86 - 0.24 * old];
        leaf(
            &mut dry,
            [root, tip],
            0.0068,
            faces,
            [lit(colour, 0.5 * light), lit(colour, light)],
        );
        if n % 3 == 0 {
            leaf(
                &mut dry,
                [mix(root, knee, 0.8), plus(tip, [0.0, 0.03, 0.0], 1.0)],
                0.0105,
                faces,
                [lit(colour, 0.7 * light), lit(colour, 1.05 * light)],
            );
        }
    }
    all.near.push(dry);
    all
}

/// Bushes that tore off their roots and rolled until a fence, a wall or a bank held them.
pub(super) fn tumbleweeds(_state: State, dice: &mut Dice) -> Seen {
    let mut all = Seen::default();
    let mut dry = Part::new(straw());
    for (x, y, z, size) in [
        (-0.72, 0.0, 0.05, 0.36),
        (0.05, 0.0, -0.04, 0.42),
        (0.80, 0.0, 0.10, 0.33),
        (-0.30, 0.44, 0.14, 0.30),
        (0.46, 0.0, -0.62, 0.27),
    ] {
        let middle = [x, y + 0.82 * size, z];
        for n in 0..48_u8 {
            let up = 1.0 - 2.0 * (f32::from(n) + 0.5) / 48.0;
            let flat = (1.0 - up * up).max(0.0).sqrt();
            let [sine, cosine] = sine_and_cosine(f32::from(n) * 2.4);
            let out = [flat * cosine, 0.9 * up, flat * sine];
            let side = unit(cross(out, plus(dice.way(), [0.01, 0.0, 0.0], 1.0)));
            let light = dice.between(0.62, 1.0);
            let colour = lit([0.94, 0.84, 0.72], light);
            // The stems come from one root and curl along the ball, so its rim is round.
            let far = dice.between(0.82, 1.05) * size;
            let at = |out_of_it: f32, along: f32| {
                plus(plus(middle, out, out_of_it * far), side, along * far)
            };
            let path = [
                at(0.04, 0.0),
                at(0.52, 0.10),
                at(0.86, 0.34),
                at(0.84, 0.70),
                at(0.55, 0.98),
            ];
            let first = number(dry.at.len());
            let across = unit(cross(less(path[4], path[0]), out));
            for (point, wide) in path.iter().zip([0.004, 0.0035, 0.003, 0.0025, 0.001]) {
                for half in [-wide, wide] {
                    let at = plus(*point, across, half);
                    dry.at.push(at);
                    dry.normals.push(unit(out));
                    dry.uv.push([at[0] + at[1], at[2] + 0.5 * at[1]]);
                    dry.tint.push(tone(colour));
                }
            }
            for low in (0..4).map(|n| first + 2 * n) {
                dry.triangles
                    .extend([[low, low + 1, low + 3], [low, low + 3, low + 2]]);
            }
            for m in 1..=3_usize {
                let from = mix(path[m], path[m + 1], dice.part());
                let way = unit(plus(unit(less(path[m + 1], path[m])), dice.way(), 0.9));
                let end = plus(from, way, dice.between(0.22, 0.42) * size);
                // No twig sticks out far beyond the ball.
                let away = less(end, middle);
                let end = plus(middle, unit(away), long(away).min(1.08 * size));
                leaf(
                    &mut dry,
                    [from, end],
                    0.005,
                    out,
                    [lit(colour, 0.8), colour],
                );
            }
        }
    }
    for at in &mut dry.at {
        at[1] = at[1].max(0.0);
    }
    all.near.push(dry);
    all
}
