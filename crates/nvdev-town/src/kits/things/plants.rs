// SPDX-License-Identifier: GPL-3.0-only

//! What grew here and is dry now: trees without a leaf, bushes, weeds and grass, and those that the wind rolls along.

use std::f32::consts::TAU;

use super::looks::{Things, old};
use super::rubble::{solid, tone};
use super::yard::Maker;
use crate::kit::{Material, Part, Solid, State, Surface, sine_and_cosine};
use crate::map::noise::noise;
use crate::tools::{Dice, Point, cross, mix, part, plus, real, unit};

use State::{Broken, Ruined, Worn};

/// What there is, and the states in which it is made.
#[rustfmt::skip]
pub(super) const PLANTS: &[(&str, Maker, &[State])] = &[
    ("tree_dead_1", tree, &[Worn, Broken, Ruined]), ("tree_dead_2", tree, &[Worn, Broken]),
    ("bush_dry_1", bush, &[Worn, Broken]), ("bush_dry_2", bush, &[Worn, Broken]),
    ("tumbleweed", tumbleweed, &[Worn]),
    ("weed_1", weed, &[Worn, Broken]), ("weed_2", weed, &[Worn, Broken]),
    ("grass_dry", grass, &[Worn, Broken]),
];

/// Bark that the sun has bleached. Its lines run along a trunk.
const fn bark() -> Surface {
    old(Material::PoleWood, 0.75).colour([128, 114, 98])
}

/// Dry stems and blades. Cloth is seen from both sides, and its threads look like those of a dry leaf.
const fn straw() -> Surface {
    old(Material::Canvas, 0.4).colour([176, 152, 104])
}

/// How a part of a tree grows: how many come out of it, how long each is beside it, and how many corners it has.
struct Grows {
    children: usize,
    long: f32,
    sides: u32,
    steps: usize,
    /// How far they bend away from the one that carries them.
    away: f32,
}

const TREE: [Grows; 5] = [
    Grows {
        children: 6,
        long: 1.0,
        sides: 8,
        steps: 7,
        away: 0.0,
    },
    Grows {
        children: 4,
        long: 0.74,
        sides: 6,
        steps: 5,
        away: 0.75,
    },
    Grows {
        children: 4,
        long: 0.56,
        sides: 4,
        steps: 4,
        away: 0.80,
    },
    Grows {
        children: 2,
        long: 0.52,
        sides: 3,
        steps: 3,
        away: 0.85,
    },
    Grows {
        children: 0,
        long: 0.55,
        sides: 3,
        steps: 1,
        away: 0.8,
    },
];

/// A bough while the tree grows.
#[derive(Clone, Copy)]
struct Bough {
    from: Point,
    way: Point,
    long: f32,
    wide: f32,
    level: usize,
}

/// A tree that died: a trunk that leans, boughs that bend up to where the light was, and twigs. In a worse state boughs broke
/// off, and of the worst one the trunk is left.
fn tree(state: State, dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let mut wood = part(bark());
    let mut far = part(bark());
    let long = dice.between(3.4, 4.3) * if state == Ruined { 0.62 } else { 1.0 };
    let wide = dice.between(0.13, 0.17);
    let trunk = Bough {
        from: [0.0, -0.05, 0.0],
        way: unit([dice.about(0.12), 1.0, dice.about(0.12)]),
        long,
        wide,
        level: 0,
    };
    roots(&mut wood, wide, dice);
    let loss = match state {
        Broken => 0.38,
        Ruined => 0.75,
        _ => 0.08,
    };
    grow(&mut wood, &mut far, trunk, loss, dice);
    wood.tint.resize(wood.at.len(), [255; 4]);
    let seed = u32::try_from(dice.one_of(90)).unwrap_or(0);
    for (tint, at) in wood.tint.iter_mut().zip(&wood.at) {
        // Bark fell off in places, and there the wood is silver.
        let bare =
            ((noise([at[0] * 3.0 + at[2] * 2.0, at[1] * 1.3], seed) - 0.5) * 5.0).clamp(0.0, 1.0);
        let light = 0.66 + 0.34 * bare;
        *tint = solid([
            light,
            light * (0.95 + 0.05 * bare),
            light * (0.88 + 0.12 * bare),
        ]);
    }
    all.parts.push(wood);
    all.far.push(far);
    all.solid = Some(vec![Solid::Box {
        centre: [0.0, 1.2, 0.0],
        half: [wide * 1.1, 1.2, wide * 1.1],
        yaw: 0.0,
    }]);
    all
}

/// Roots that go out of the foot of the trunk into the ground.
fn roots(wood: &mut Part, wide: f32, dice: &mut Dice) {
    for n in 0..6_u8 {
        let [sine, cosine] = sine_and_cosine(f32::from(n) * TAU / 6.0 + dice.about(0.35));
        let out = |far: f32, up: f32| [cosine * far, up, sine * far];
        let far = wide * dice.between(2.2, 4.0);
        let path = [
            (out(wide * 0.2, 0.42), wide * 0.42),
            (out(wide * 0.75, 0.15), wide * 0.46),
            (out(wide * 1.5, 0.02), wide * 0.36),
            (out(far, -0.06), wide * 0.12),
        ];
        wood.tube(&path, 5);
    }
}

/// Adds a bough with all that comes out of it. From afar only the thick ones are seen.
fn grow(wood: &mut Part, far: &mut Part, bough: Bough, loss: f32, dice: &mut Dice) {
    let rule = &TREE[bough.level];
    // It is a line that bends by chance and always a little to the light.
    let mut path = vec![(bough.from, bough.wide)];
    let mut way = bough.way;
    let snapped = bough.level > 0 && bough.level < 4 && dice.is(loss);
    let part_of = if snapped {
        dice.between(0.2, 0.55)
    } else {
        1.0
    };
    let step = bough.long * part_of / real(rule.steps);
    let bend = [0.10, 0.24, 0.32, 0.36, 0.4][bough.level];
    for n in 1..=rule.steps {
        way = unit([
            way[0] + dice.about(bend),
            way[1] + dice.about(bend) + 0.07,
            way[2] + dice.about(bend),
        ]);
        let along = real(n) / real(rule.steps) * part_of;
        let last = n == rule.steps && !snapped && bough.level > 1;
        let wide = if last {
            0.0
        } else {
            bough.wide * (1.0 - 0.68 * along)
        };
        path.push((plus(path[n - 1].0, way, step), wide));
    }
    wood.tube(&path, rule.sides);
    if bough.level < 3 {
        let short: Vec<(Point, f32)> = path.iter().step_by(2).chain(path.last()).copied().collect();
        far.tube(&short, 3);
    }
    if snapped {
        return;
    }
    let mut around = dice.between(0.0, TAU);
    for n in 0..rule.children {
        // They come out of the upper part, each on another side.
        let at = [0.42, 0.30, 0.25, 0.3, 0.0][bough.level];
        let place = at + (1.0 - at) * (real(n) + dice.between(0.3, 1.0)) / real(rule.children);
        let along = (place * real(rule.steps)).min(real(rule.steps) - 0.01);
        let (first, rest) = whole(along);
        let from = mix(path[first].0, path[first + 1].0, rest);
        let wide = path[first].1 + (path[first + 1].1 - path[first].1) * rest;
        let axis = unit(plus(path[first + 1].0, path[first].0, -1.0));
        around += 2.4 + dice.about(0.5);
        let [sine, cosine] = sine_and_cosine(around);
        let side = unit(cross(
            axis,
            if axis[1].abs() > 0.8 {
                [1.0, 0.0, 0.0]
            } else {
                [0.0, 1.0, 0.0]
            },
        ));
        let other = cross(axis, side);
        let out = plus([0, 1, 2].map(|k| side[k] * cosine), other, sine);
        let next = &TREE[bough.level + 1];
        let away = next.away * dice.between(0.75, 1.25);
        let child = Bough {
            from: plus(from, axis, -wide * 0.3),
            way: unit(plus(axis, out, away)),
            long: bough.long * next.long * dice.between(0.65, 1.1) * (1.15 - 0.45 * place),
            wide: (wide * dice.between(0.55, 0.78)).max(0.004),
            level: bough.level + 1,
        };
        grow(wood, far, child, loss, dice);
    }
}

/// The whole steps in a number, and the rest.
fn whole(along: f32) -> (usize, f32) {
    let mut first = 0;
    while real(first + 1) <= along {
        first += 1;
    }
    (first, along - real(first))
}

/// A bush of the desert: stems from one root that fork, and the small grey leaves that are left on some.
fn bush(state: State, dice: &mut Dice) -> Things {
    let mut all = Things {
        solid: Some(Vec::new()),
        ..Things::default()
    };
    let size = dice.between(0.5, 0.8);
    let green = state == Worn;
    let mut tips = Vec::new();
    let stems = all.of(old(Material::PoleWood, 0.75).colour([134, 116, 92]));
    for n in 0..20_u8 {
        let [sine, cosine] = sine_and_cosine(f32::from(n) * 2.4 + dice.about(0.4));
        let out = dice.between(0.15, 1.0);
        let up = (1.15 - 0.55 * out) * dice.between(0.75, 1.1);
        let point = |t: f32, dice: &mut Dice| {
            let wave = 0.06 * t;
            [
                (cosine * out * t + dice.about(wave)) * size,
                (up * t * (1.25 - 0.25 * t)) * size - 0.02,
                (sine * out * t + dice.about(wave)) * size,
            ]
        };
        let [knee, tip] = [point(0.5, dice), point(1.0, dice)];
        stems.tube(
            &[
                ([cosine * 0.03, -0.02, sine * 0.03], 0.011 * size * 1.6),
                (knee, 0.007 * size * 1.6),
                (tip, 0.0),
            ],
            3,
        );
        for _ in 0..4_u8 {
            let from = mix(knee, tip, dice.between(0.0, 0.75));
            let way = [
                cosine * out + dice.about(0.7),
                up * 0.7 + dice.about(0.4),
                sine * out + dice.about(0.7),
            ];
            let end = plus(from, unit(way), size * dice.between(0.14, 0.34));
            stems.tube(&[(from, 0.0036 * size * 1.6), (end, 0.0)], 3);
            tips.push((from, end));
        }
    }
    let leaves = all.of(old(Material::Canvas, 0.4).colour([146, 142, 104]));
    for (from, end) in tips {
        let count = if green { 3_u8 } else { 1 };
        for _ in 0..count {
            let at = mix(from, end, dice.between(0.2, 1.05));
            let long = size * dice.between(0.018, 0.045);
            let way = [dice.about(1.0), dice.between(0.1, 1.0), dice.about(1.0)];
            blade(
                leaves,
                at,
                plus(at, unit(way), long),
                long * 0.28,
                dice.between(0.55, 1.0),
            );
        }
    }
    all
}

/// A flat leaf from its foot to its tip, seen from both sides.
fn blade(part: &mut Part, foot: Point, tip: Point, wide: f32, light: f32) {
    let way = plus(tip, foot, -1.0);
    let side = unit(cross(
        way,
        if way[1].abs() > 1e-3 {
            [way[2], 0.0, -way[0] + 1e-4]
        } else {
            [0.0, 1.0, 0.0]
        },
    ));
    let middle = mix(foot, tip, 0.45);
    let first = part.at.len();
    part.flat(&[
        foot,
        plus(middle, side, wide),
        tip,
        plus(middle, side, -wide),
    ]);
    // It takes the light as the bush does, and not as a mirror that points anywhere.
    for normal in &mut part.normals[first..] {
        *normal = unit([
            way[0] * 0.6,
            0.8 * (way[0] * way[0] + way[1] * way[1] + way[2] * way[2]).sqrt(),
            way[2] * 0.6,
        ]);
    }
    tone(part, first, [light, light, light * 0.94]);
}

/// A bush that tore off its root and rolled until something held it: a ball of thin stems that bend inwards.
fn tumbleweed(_state: State, dice: &mut Dice) -> Things {
    let mut all = Things {
        solid: Some(Vec::new()),
        ..Things::default()
    };
    let stems = all.of(old(Material::PoleWood, 0.75).colour([158, 134, 98]));
    let size = 0.34;
    for n in 0..46_u8 {
        // Points all around a ball, a little flat below.
        let up = 1.0 - 2.0 * (f32::from(n) + 0.5) / 46.0;
        let flat = (1.0 - up * up).max(0.0).sqrt();
        let [sine, cosine] = sine_and_cosine(f32::from(n) * 2.4);
        let out = [flat * cosine, up, flat * sine];
        // The stems bend along the ball.
        let side = unit(cross(
            out,
            [dice.about(1.0), dice.about(1.0), dice.about(1.0) + 0.01],
        ));
        let end = |far: f32, bend: f32| {
            let at = plus(out.map(|k| k * far), side, bend);
            [at[0] * size, (at[1] * 0.88 + 0.80) * size, at[2] * size]
        };
        let far = dice.between(0.85, 1.1);
        let path = [
            (end(0.06, 0.0), 0.0045),
            (end(0.50 * far, 0.10), 0.0034),
            (end(0.83 * far, 0.32), 0.0026),
            (end(0.86 * far, 0.66), 0.0018),
            (end(0.62 * far, 0.95), 0.0),
        ];
        stems.tube(&path, 3);
        for _ in 0..3_u8 {
            let from = mix(path[1].0, path[2].0, dice.part());
            let way = unit([
                out[0] + dice.about(1.1),
                out[1] + dice.about(1.1),
                out[2] + dice.about(1.1),
            ]);
            stems.tube(
                &[
                    (from, 0.0018),
                    (plus(from, way, size * dice.between(0.2, 0.42)), 0.0),
                ],
                3,
            );
        }
    }
    for at in &mut all.parts[0].at {
        at[1] = at[1].max(0.004);
    }
    all
}

/// Adds a stalk of grass that leans out: dark at its foot and like straw at its tip.
fn stalk(part: &mut Part, at: Point, high: f32, spread: f32, dice: &mut Dice) {
    let [sine, cosine] = sine_and_cosine(dice.between(0.0, TAU));
    let (long, lean) = (
        high * dice.between(0.5, 1.0),
        spread * dice.between(0.2, 1.0),
    );
    let turned = dice.about(0.9);
    let aside = [turned * cosine - sine, cosine + turned * sine];
    let wide = dice.between(0.0013, 0.0027) * (1.0 + high);
    let out = |far: f32, up: f32| [at[0] + cosine * far, at[1] + up, at[2] + sine * far];
    let knee = out(long * lean * 0.38, long * 0.62);
    // Some have broken over.
    let fallen = dice.is(0.22);
    let tip = if fallen {
        out(long * (lean + 0.35), long * 0.4)
    } else {
        out(long * lean, long * (1.0 - 0.4 * lean))
    };
    let foot = out(0.0, -0.012);
    let first = part.at.len();
    let normal = unit([cosine * 0.5, 0.9, sine * 0.5]);
    let old = dice.part();
    let light = dice.between(0.8, 1.05);
    for (middle, half, up) in [(foot, 1.0, 0.0), (knee, 0.8, 0.6), (tip, 0.0, 1.0)] {
        for side in if half > 0.0 { &[-1.0, 1.0][..] } else { &[0.0] } {
            part.at.push([
                middle[0] + aside[0] * wide * half * side,
                middle[1],
                middle[2] + aside[1] * wide * half * side,
            ]);
            part.normals.push(normal);
            part.uv
                .push([0.13 + 0.05 * side + at[0], 0.3 + 0.4 * up + at[2]]);
            let dark = (0.52 + 0.46 * up) * light;
            part.tint.push(solid([
                dark,
                dark * (0.94 - 0.06 * old),
                dark * (0.86 - 0.18 * old),
            ]));
        }
    }
    let n = u32::try_from(first).unwrap_or(0);
    part.triangles
        .extend([[n, n + 1, n + 3], [n, n + 3, n + 2], [n + 2, n + 3, n + 4]]);
}

/// A weed: a tuft of stalks, some with what is left of a flower.
fn weed(state: State, dice: &mut Dice) -> Things {
    let mut all = Things {
        solid: Some(Vec::new()),
        ..Things::default()
    };
    let high = if state == Worn {
        dice.between(0.30, 0.46)
    } else {
        dice.between(0.16, 0.26)
    };
    let dry = all.of(straw());
    for _ in 0..34_u8 {
        let at = [dice.about(0.05), 0.0, dice.about(0.05)];
        stalk(dry, at, high, 0.95, dice);
    }
    for _ in 0..6_u8 {
        let [sine, cosine] = sine_and_cosine(dice.between(0.0, TAU));
        let far = high * dice.between(0.1, 0.5);
        let top = [cosine * far, high * dice.between(0.95, 1.3), sine * far];
        let from = [cosine * 0.02, -0.01, sine * 0.02];
        dry.tube(
            &[
                (from, 0.0022),
                (mix(from, top, 0.8), 0.0014),
                (mix(from, top, 0.86), 0.0042),
                (mix(from, top, 0.94), 0.0034),
                (top, 0.0),
            ],
            3,
        );
    }
    // The stalks with a flower are like straw everywhere.
    dry.tint.resize(dry.at.len(), [235, 218, 186, 255]);
    all
}

/// Grass that stands as it dried, in tufts of a patch.
fn grass(state: State, dice: &mut Dice) -> Things {
    let mut all = Things {
        solid: Some(Vec::new()),
        ..Things::default()
    };
    let dry = all.of(straw());
    let tufts = if state == Worn { 9 } else { 6_u8 };
    for _ in 0..tufts {
        let middle = [dice.about(0.55), dice.about(0.4)];
        let high = dice.between(0.10, 0.24);
        for _ in 0..11_u8 {
            let at = [
                middle[0] + dice.about(0.05),
                0.0,
                middle[1] + dice.about(0.05),
            ];
            stalk(dry, at, high, 1.1, dice);
        }
    }
    all
}
