// SPDX-License-Identifier: GPL-3.0-only

//! Joshua trees and the yucca of the Mojave: leaves like bayonets in tufts at the end of every branch, and below them the dead
//! ones of the years before.
//!
//! Most Joshua trees are below 40 feet high, grow half an inch to three inches a year, and get their first branch when they
//! are about 8 feet high and have flowered
//! ([Joshua Trees](https://www.nps.gov/jotr/learn/nature/jtrees.htm), National Park Service, read 27 December 2026). How long
//! their leaves are here is a choice.

use std::f32::consts::TAU;

use super::cactus::{OLD, YOUNG, straw};
use super::shape::{Dice, Point, Seen, leaf, lit, mix, off, plus, stem, unit};
use crate::kit::{Material, Part, Solid, State, Surface};
use crate::map::noise::smooth;

/// Bark that the sun has bleached: the surface that the other kits have for dead trees.
pub(super) const fn bark() -> Surface {
    Surface {
        wear: 0.75,
        ..Surface::new(Material::PoleWood, State::Broken)
    }
    .colour([128, 114, 98])
}

const GREEN: [f32; 3] = [0.56, 0.72, 0.56];
const DRY: [f32; 3] = [0.86, 0.80, 0.74];
const GREY: [f32; 3] = [0.58, 0.56, 0.58];

/// How a tuft of leaves is.
struct Tuft {
    count: u8,
    long: f32,
    wide: f32,
    green: [f32; 3],
}

/// Adds a tuft at the end of a branch: upright in its middle, and hanging where it is oldest.
fn tuft(part: &mut Part, at: Point, way: Point, tuft: &Tuft, dice: &mut Dice) {
    for n in 0..tuft.count {
        let t = (f32::from(n) + dice.part()) / f32::from(tuft.count);
        let angle = 0.12 + 1.75 * t + dice.about(0.10);
        let out = off(way, angle, f32::from(n) * 2.4 + dice.about(0.15));
        // Those that hang are pulled down.
        let out = unit(plus(
            out,
            [0.0, 1.0, 0.0],
            0.12 - 0.30 * smooth(t, 0.6, 1.0),
        ));
        let foot = plus(plus(at, way, 0.03 - 0.10 * t), out, 0.02);
        let tip = plus(
            foot,
            out,
            tuft.long * dice.between(0.78, 1.08) * (0.72 + 0.28 * (2.0 * t).min(1.0)),
        );
        let old = smooth(t, 0.72, 1.0);
        let green = mix(tuft.green, DRY, old);
        let light = dice.between(0.82, 1.08);
        let faces = unit(plus(plus(out, way, 0.7), [0.0, 1.0, 0.0], 0.5));
        leaf(
            part,
            [foot, tip],
            tuft.wide,
            faces,
            [lit(green, 0.62 * light), lit(green, light)],
        );
    }
}

/// Adds what is left of the leaves of the years before: they lie along the branch and point back.
fn shag(part: &mut Part, path: &[(Point, f32)], tuft: &Tuft, dice: &mut Dice) {
    for two in path.windows(2) {
        let [(from, wide), (to, _)] = [two[0], two[1]];
        let way = [0, 1, 2].map(|n| to[n] - from[n]);
        let long = super::shape::long(way);
        let way = unit(way);
        let mut at = 0.0;
        while at < long {
            at += 0.0135;
            let out = off(way, 2.35 + dice.about(0.28), dice.between(0.0, TAU));
            let foot = plus(plus(from, way, at), out, wide * 0.5);
            let tip = plus(foot, out, tuft.long * dice.between(0.55, 0.95));
            let light = dice.between(0.55, 0.92);
            leaf(
                part,
                [foot, tip],
                tuft.wide,
                unit(plus(out, [0.0, 1.0, 0.0], 0.5)),
                [lit(DRY, 0.7 * light), lit(DRY, light)],
            );
        }
    }
}

/// From afar a tuft is a few broad leaves.
fn far_tuft(part: &mut Part, at: Point, way: Point, tuft: &Tuft, count: u8) {
    for n in 0..count {
        let t = (f32::from(n) + 0.5) / f32::from(count);
        let out = off(way, 0.2 + 1.7 * t, f32::from(n) * 2.4);
        let tip = plus(at, out, tuft.long);
        let green = mix(tuft.green, DRY, smooth(t, 0.7, 1.0));
        leaf(
            part,
            [at, tip],
            tuft.wide * 38.0 / f32::from(count),
            unit(plus(out, [0.0, 1.0, 0.0], 0.6)),
            [lit(green, 0.55), lit(green, 0.85)],
        );
    }
}

/// A branch while the tree grows.
struct Branch {
    from: Point,
    way: Point,
    long: f32,
    wide: f32,
    level: u8,
}

/// A Joshua tree: a pole with a tuft while it is young. Later every branch forks where it flowered, and bends up.
pub(super) fn joshua(age: u8, state: State, dice: &mut Dice) -> Seen {
    let mut all = Seen::default();
    let dead = state == State::Ruined;
    let (trunk, wide, levels) = match age {
        YOUNG => (1.15, 0.075, 0),
        OLD => (2.2, 0.21, 4),
        _ => (1.9, 0.13, 2_u8),
    };
    let leaves = Tuft {
        count: if age == OLD { 58 } else { 84 },
        long: if age == YOUNG { 0.38 } else { 0.35 },
        wide: 0.027,
        green: GREEN,
    };
    let mut wood = Part::new(bark());
    let mut green = Part::new(straw());
    let mut far_wood = Part::new(straw());
    let mut far_green = Part::new(straw());
    let brown = if dead {
        [[0.92; 3], [1.0; 3]]
    } else {
        [[0.66, 0.58, 0.52], [0.78, 0.70, 0.62]]
    };
    let mut grows = vec![Branch {
        from: [0.0, -0.1, 0.0],
        way: unit([dice.about(0.10), 1.0, dice.about(0.10)]),
        long: trunk,
        wide,
        level: 0,
    }];
    let mut next = 0;
    while next < grows.len() {
        let Branch {
            from,
            way,
            long,
            wide,
            level,
        } = grows[next];
        next += 1;
        let broken = dead && level > 0 && dice.is(0.38);
        let long = if broken { 0.45 * long } else { long };
        // It bends up to the light.
        let mut path = vec![(from, wide * if level == 0 { 1.25 } else { 1.0 })];
        let mut at = from;
        let mut goes = way;
        for step in 1..=4_u8 {
            goes = unit(plus(
                plus(goes, [0.0, 1.0, 0.0], if level == 0 { 0.05 } else { 0.20 }),
                dice.way(),
                0.10,
            ));
            at = plus(at, goes, long / 4.0);
            path.push((at, wide * (1.0 - 0.07 * f32::from(step))));
        }
        let sides = [10, 8, 6, 6, 5][usize::from(level)];
        stem(&mut wood, &path, sides, brown);
        let short: Vec<_> = path
            .iter()
            .step_by(if level < 2 { 2 } else { 4 })
            .copied()
            .collect();
        stem(&mut far_wood, &short, if level == 0 { 4 } else { 3 }, brown);
        let ends = level >= levels || broken;
        if ends {
            if !dead {
                // The youngest branches keep all of their dead leaves.
                shag(&mut green, &path[1..], &leaves, dice);
                tuft(&mut green, at, goes, &leaves, dice);
                far_tuft(
                    &mut far_green,
                    at,
                    goes,
                    &leaves,
                    if age == OLD { 3 } else { 9 },
                );
                stem(
                    &mut far_green,
                    &[(path[2].0, 1.9 * wide), (at, 2.1 * wide)],
                    3,
                    [lit(DRY, 0.62), lit(DRY, 0.75)],
                );
            }
            continue;
        }
        let children = 2 + u8::from(dice.is(0.42)) + u8::from(level == 0 && dice.is(0.5));
        let around = dice.between(0.0, TAU);
        for child in 0..children {
            let turn = around + f32::from(child) * TAU / f32::from(children) + dice.about(0.35);
            let out = off(goes, dice.between(0.62, 1.0), turn);
            // Some end sooner, so no two sides are alike.
            let sooner = u8::from(level > 0 && dice.is(0.30));
            grows.push(Branch {
                from: plus(at, goes, -0.4 * wide),
                way: out,
                long: dice.between(0.50, 0.95) * if level == 0 { 1.15 } else { 0.92 },
                wide: (wide * dice.between(0.62, 0.74)).max(0.045),
                level: (level + 1 + sooner).min(levels),
            });
        }
    }
    all.near.push(wood);
    if !green.at.is_empty() {
        all.near.push(green);
    }
    far_wood.append(&far_green);
    all.far.push(far_wood);
    all.solid.push(Solid::Box {
        centre: [0.0, 0.5 * trunk, 0.0],
        half: [wide, 0.5 * trunk, wide],
        yaw: 0.0,
    });
    all
}

/// The yucca of the Mojave: one short stem or a few, with long stiff leaves.
pub(super) fn yucca(age: u8, state: State, dice: &mut Dice) -> Seen {
    let mut all = Seen::default();
    let dead = state == State::Ruined;
    let stems: &[(f32, [f32; 2])] = match age {
        YOUNG => &[(0.10, [0.0, 0.0])],
        OLD => &[
            (1.7, [0.0, 0.0]),
            (1.05, [0.34, 0.12]),
            (0.45, [-0.25, 0.30]),
        ],
        _ => &[(0.62, [0.0, 0.0]), (0.22, [0.28, -0.18])],
    };
    let mut wood = Part::new(bark());
    let mut green = Part::new(straw());
    let mut far = Part::new(straw());
    for (high, [x, z]) in stems {
        let leaves = Tuft {
            count: if age == YOUNG { 46 } else { 84 },
            long: if age == YOUNG { 0.42 } else { 0.68 },
            wide: 0.036,
            green: if dead { GREY } else { [0.66, 0.76, 0.48] },
        };
        let top = [
            x * (1.0 + 0.5 * high) + dice.about(0.05),
            *high,
            z * (1.0 + 0.5 * high),
        ];
        let path = [
            ([*x, -0.06, *z], 0.10),
            (mix([*x, 0.0, *z], top, 0.5), 0.085),
            (top, 0.075),
        ];
        let brown = [[0.62, 0.54, 0.48], [0.74, 0.66, 0.58]];
        stem(&mut wood, &path, 7, brown);
        let way = unit(plus([0.0, 1.0, 0.0], [*x, 0.0, *z], 0.6));
        if dead {
            shag(&mut green, &path[1..], &leaves, dice);
        } else {
            if *high > 0.3 {
                shag(&mut green, &path[..], &leaves, dice);
            }
            tuft(&mut green, top, way, &leaves, dice);
        }
        far_tuft(&mut far, top, way, &leaves, 11);
        if *high > 0.3 {
            stem(
                &mut far,
                &[(path[0].0, 0.16), (top, 0.2)],
                4,
                [lit(DRY, 0.5), lit(DRY, 0.7)],
            );
        }
    }
    all.near.extend([wood, green]);
    if age == OLD {
        all.far.push(far);
    }
    all.solid.push(Solid::Box {
        centre: [0.0, 0.35, 0.0],
        half: [0.12, 0.35, 0.12],
        yaw: 0.0,
    });
    all
}

/// A Joshua tree that fell years ago: the trunk with the stumps of two branches, split and grey.
pub(super) fn log(_state: State, dice: &mut Dice) -> Seen {
    let mut all = Seen::default();
    let mut wood = Part::new(bark());
    let long = 2.7;
    let path: Vec<(Point, f32)> = (0..=6_u8)
        .map(|n| {
            let t = f32::from(n) / 6.0;
            let wide = 0.19 - 0.05 * t;
            (
                [(t - 0.5) * long, 0.75 * wide, 0.16 * dice.about(1.0)],
                wide,
            )
        })
        .collect();
    let grey = [[0.90; 3], [1.0, 0.97, 0.93]];
    stem(&mut wood, &path, 10, grey);
    for (n, side) in [(4, 1.0), (5, -1.0)] {
        let from: Point = path[n].0;
        let end = plus(from, unit([0.7, 0.35, side]), dice.between(0.5, 0.8));
        let end = [end[0], end[1].max(0.08), end[2]];
        stem(
            &mut wood,
            &[(from, 0.11), (mix(from, end, 0.6), 0.095), (end, 0.085)],
            7,
            grey,
        );
    }
    let mut far = Part::new(bark());
    let short: Vec<_> = path.iter().step_by(3).copied().collect();
    stem(&mut far, &short, 4, grey);
    all.near.push(wood);
    all.far.push(far);
    all.solid.push(Solid::Box {
        centre: [0.0, 0.15, 0.0],
        half: [0.5 * long, 0.17, 0.2],
        yaw: 0.0,
    });
    all
}
