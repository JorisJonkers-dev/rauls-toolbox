// SPDX-License-Identifier: GPL-3.0-only

//! The cactuses of the Mojave: barrel cactus, teddy-bear cholla, prickly pear and beavertail, each young, grown and old, and one
//! of each that died.
//!
//! A barrel cactus gets up to nine feet high and leans to the south, where the sun is
//! ([Oasis of Mara](https://www.nps.gov/jotr/planyourvisit/oasis-of-mara.htm), National Park Service, read 27 December 2026).
//! The ribs, the joints of a cholla and the pads are of the sizes that a person sees there; a page of the government with their
//! numbers was not found, so they are choices.

use std::f32::consts::{FRAC_PI_2, TAU};

use super::shape::{
    Dice, Point, Seen, cross, dot, leaf, less, lit, mix, number, off, plus, ribbed, stem, tone,
    unit, upright,
};
use crate::kit::{Material, Part, Solid, State, Surface, sine_and_cosine};
use crate::map::noise::smooth;

/// The skin of a cactus, light, so that a tint can make it any green.
const fn skin() -> Surface {
    Surface {
        wear: 0.25,
        ..Surface::new(Material::Leather, State::Kept)
    }
    .colour([196, 200, 160])
}

/// Where its picture has no seam, across it: from here, and so wide.
pub(super) const SMOOTH: [f32; 2] = [0.05, 0.40];

/// Spines, and all that is dry and thin: the surface that the other kits have for straw.
pub(super) const fn straw() -> Surface {
    Surface {
        wear: 0.4,
        ..Surface::new(Material::Canvas, State::Worn)
    }
    .colour([176, 152, 104])
}

/// So many rows make the round top of a barrel cactus.
const DOME: u8 = 4;

/// How old it is, by the last letters of its name.
pub(super) const YOUNG: u8 = 1;
pub(super) const OLD: u8 = 3;

/// A barrel cactus: a column with ribs, and on each rib a row of spines that are red and bent.
pub(super) fn barrel(age: u8, state: State, dice: &mut Dice) -> Seen {
    let mut all = Seen::default();
    let dead = state == State::Ruined;
    let [high, wide]: [f32; 2] = match age {
        YOUNG => [0.30, 0.13],
        OLD => [1.75, 0.21],
        _ => [0.85, 0.19],
    };
    let high = if dead { 0.62 * high } else { high };
    let ribs = if age == YOUNG { 14 } else { 21_u8 };
    // South is +Z, and what is taller leans more.
    let lean = if dead { 0.55 } else { 0.05 + 0.13 * high };
    let rows = match age {
        YOUNG => 7,
        OLD => 11,
        _ => 9_u8,
    };
    // The round top is as high as the column is wide, and has rows of its own.
    let body_rows = rows - DOME;
    let shoulder = 1.0 - (0.85 * wide / high).min(0.6);
    let path: Vec<(Point, f32)> = (0..=rows)
        .map(|n| {
            // Thin at the foot, and widest above its middle.
            let (t, top) = if n <= body_rows {
                (shoulder * f32::from(n) / f32::from(body_rows), 1.0)
            } else {
                let turn = f32::from(n - body_rows) / f32::from(DOME) * 0.93 * FRAC_PI_2;
                let [sine, cosine] = sine_and_cosine(turn);
                (shoulder + (1.0 - shoulder) * sine, cosine)
            };
            let body = (0.74 + 0.30 * t.min(0.6) / 0.6) * top;
            let sunk = if dead { 0.80 + dice.about(0.12) } else { 1.0 };
            let bend = lean * high * t * t;
            (
                [dice.about(0.01), high * t - 0.04, bend],
                wide * body * sunk,
            )
        })
        .collect();
    let [rib, valley] = if dead {
        [[0.62, 0.52, 0.42], [0.30, 0.24, 0.20]]
    } else {
        [[0.62, 0.68, 0.42], [0.26, 0.36, 0.20]]
    };
    ribbed(
        all.near(Part::new(skin())),
        &path,
        ribs,
        if dead { 0.34 } else { 0.20 },
        [rib, valley],
    );
    let spines = all.near(Part::new(straw()));
    let apart = if age == YOUNG { 0.035 } else { 0.052 };
    for one in 0..ribs {
        let turn = f32::from(one) / f32::from(ribs) * TAU;
        let mut up = 0.02 + dice.between(0.0, apart);
        while up < high - 0.01 {
            let (middle, radius, axis) = on(&path, up);
            let [side, other] = upright(axis);
            let [sine, cosine] = sine_and_cosine(turn);
            let out = plus(side.map(|n| n * cosine), other, sine);
            let foot = plus(middle, out, radius * 0.99);
            // On its top they stand up.
            let out = unit(plus(out, axis, 1.6 * smooth(up / high, shoulder, 1.0)));
            up += apart;
            if dead && dice.is(0.6) {
                continue;
            }
            // Three around, and one that is long and bent.
            let red = dice.part();
            let colour = if dead {
                [0.62, 0.60, 0.62]
            } else {
                [0.98, 0.62 + 0.26 * red, 0.50 + 0.30 * red]
            };
            for n in 0..4_u8 {
                let angle = if n == 0 { 0.35 } else { 1.05 };
                let far = if n == 0 { 0.062 } else { 0.046 } * dice.between(0.8, 1.2);
                let way = off(out, angle, f32::from(n) * TAU / 3.0 + 0.5);
                let tip = plus(foot, way, if age == YOUNG { 0.75 * far } else { far });
                leaf(spines, [foot, tip], 0.006, out, [lit(colour, 0.8), colour]);
            }
        }
    }
    // Wool on its top, where it grows.
    if !dead {
        let top = path[path.len() - 1].0;
        for n in 0..14_u8 {
            let way = off(
                [0.0, 1.0, 0.2],
                0.25 + 0.05 * f32::from(n),
                f32::from(n) * 2.4,
            );
            leaf(
                spines,
                [plus(top, [0.0, 1.0, 0.0], -0.015), plus(top, way, 0.055)],
                0.012,
                way,
                [[0.98, 0.80, 0.62], [1.0, 0.72, 0.56]],
            );
        }
    }
    let mut far = Part::new(skin());
    let colours = [lit(mix(rib, valley, 0.35), 0.9), mix(rib, valley, 0.1)];
    let short: Vec<_> = path.iter().step_by(2).copied().collect();
    stem(&mut far, &short, 7, colours);
    if age == OLD {
        all.far.push(far);
    }
    all.solid.push(Solid::Box {
        centre: [0.0, 0.5 * high, 0.3 * lean * high],
        half: [0.8 * wide, 0.5 * high, 0.8 * wide],
        yaw: 0.0,
    });
    all
}

/// The place on a path that goes up at this height, its radius, and where the path goes there.
fn on(path: &[(Point, f32)], up: f32) -> (Point, f32, Point) {
    let above = path.iter().position(|(at, _)| at[1] > up);
    let n = above.unwrap_or(path.len() - 1).max(1);
    let [low, high] = [path[n - 1], path[n]];
    let rest = ((up - low.0[1]) / (high.0[1] - low.0[1])).clamp(0.0, 1.0);
    let axis = unit(less(high.0, low.0));
    (
        mix(low.0, high.0, rest),
        low.1 + (high.1 - low.1) * rest,
        axis,
    )
}

/// A joint of a cholla while it grows.
struct Joint {
    from: Point,
    way: Point,
    level: u8,
}

/// A cholla: a dark trunk with arms of short joints, each in a coat of pale spines. Joints that fell off lie below it.
pub(super) fn cholla(age: u8, state: State, dice: &mut Dice) -> Seen {
    let mut all = Seen::default();
    let dead = state == State::Ruined;
    let [high, most] = match age {
        YOUNG => [0.16, 7.0],
        OLD => [0.80, 92.0],
        _ => [0.42, 40.0],
    };
    let mut body = Part::new(skin());
    let mut spines = Part::new(straw());
    let mut far = Part::new(straw());
    let dark = if dead {
        [[0.50, 0.44, 0.38], [0.58, 0.52, 0.46]]
    } else {
        [[0.26, 0.20, 0.15], [0.42, 0.34, 0.24]]
    };
    let top = [dice.about(0.08) * high, high, dice.about(0.08) * high];
    let wide = 0.03 + 0.035 * high;
    let trunk = [
        ([0.0, -0.05, 0.0], wide * 1.2),
        (mix([0.0; 3], top, 0.5), wide),
        (top, wide * 0.8),
    ];
    stem(&mut body, &trunk, 7, dark);
    stem(&mut far, &trunk, 4, dark);
    let mut grows: Vec<Joint> = Vec::new();
    let arms = if age == YOUNG { 3 } else { 9_u8 };
    for n in 0..arms {
        let up = 0.40 + 0.60 * f32::from(n) / f32::from(arms);
        let way = off(
            [0.0, 1.0, 0.0],
            1.25 - 0.95 * up,
            f32::from(n) * 2.4 + dice.about(0.4),
        );
        grows.push(Joint {
            from: mix([0.0; 3], top, up),
            way,
            level: 0,
        });
    }
    let mut count = 0.0;
    let mut next = 0;
    while next < grows.len() && count < most {
        let Joint { from, way, level } = grows[next];
        next += 1;
        count += 1.0;
        let size = dice.between(0.095, 0.17) * if level == 0 { 1.15 } else { 1.0 };
        let round = dice.between(0.021, 0.028);
        let end = plus(from, way, size);
        joint(&mut body, &mut spines, [from, end], round, dead, dice);
        // From afar the coat of spines is the joint.
        let light = [0.88, 0.86, 0.72];
        let wide = round + 0.018;
        if !dead && next % 5 < 2 {
            stem(
                &mut far,
                &[(from, 1.2 * wide), (plus(end, way, 0.3 * size), 0.9 * wide)],
                3,
                [lit(light, 0.72), light],
            );
        }
        let children = if level == 0 {
            2
        } else {
            1 + u8::from(dice.is(0.55))
        };
        for _ in 0..children {
            let bend = off(way, dice.between(0.35, 0.95), dice.between(0.0, TAU));
            grows.push(Joint {
                from: plus(end, way, -0.012),
                way: unit(plus(bend, [0.0, 1.0, 0.0], 0.42)),
                level: level + 1,
            });
        }
    }
    // What fell off.
    let fallen = if age == YOUNG { 0 } else { 9_u8 };
    for _ in 0..fallen {
        let [sine, cosine] = sine_and_cosine(dice.between(0.0, TAU));
        let away = dice.between(0.15, 0.4 + 0.7 * high);
        let from = [cosine * away, 0.03, sine * away];
        let way = unit([dice.about(1.0), dice.about(0.1), dice.about(1.0)]);
        let end = plus(from, way, dice.between(0.05, 0.10));
        joint(
            &mut body,
            &mut spines,
            [from, end],
            0.02,
            dice.is(0.5),
            dice,
        );
    }
    all.near.extend([body, spines]);
    if age == OLD {
        all.far.push(far);
    }
    all.solid.push(Solid::Box {
        centre: [0.0, 0.5 * high, 0.0],
        half: [0.12, 0.5 * high, 0.12],
        yaw: 0.0,
    });
    all
}

fn joint(
    body: &mut Part,
    spines: &mut Part,
    [from, end]: [Point; 2],
    round: f32,
    dead: bool,
    dice: &mut Dice,
) {
    let way = unit(less(end, from));
    let green = if dead {
        [0.52, 0.44, 0.36]
    } else {
        [0.58, 0.62, 0.36]
    };
    let path = [
        (from, 0.55 * round),
        (mix(from, end, 0.4), round),
        (mix(from, end, 0.85), 0.9 * round),
        (end, 0.0),
    ];
    stem(body, &path, 5, [lit(green, 0.8), green]);
    if dead {
        return;
    }
    for n in 0..22_u8 {
        let t = (f32::from(n) + dice.part()) / 22.0;
        let out = off(way, FRAC_PI_2 - 0.75 * t, f32::from(n) * 2.4);
        let foot = plus(mix(from, end, 0.05 + 0.92 * t), out, 0.7 * round);
        let lean = off(out, dice.between(0.1, 0.5), dice.between(0.0, TAU));
        let tip = plus(foot, lean, dice.between(0.024, 0.036));
        leaf(
            spines,
            [foot, tip],
            0.0075,
            out,
            [[0.80, 0.80, 0.62], [1.0, 1.0, 0.92]],
        );
    }
}

/// How the pads of a kind are.
struct Pads {
    long: [f32; 2],
    colour: [f32; 3],
    spines: u8,
}

/// A prickly pear: flat joints that grow out of each other's upper edge, with long pale spines.
pub(super) fn pear(age: u8, state: State, dice: &mut Dice) -> Seen {
    let pads = Pads {
        long: [0.17, 0.25],
        colour: [0.68, 0.82, 0.52],
        spines: 12,
    };
    clump(&pads, age, state, dice)
}

/// A beavertail: low, its pads blue-grey and without spines. They are as large as a hand: [Joshua Tree
/// brochure](https://www.nps.gov/jotr/planyourvisit/brochures.htm), National Park Service.
pub(super) fn beavertail(age: u8, state: State, dice: &mut Dice) -> Seen {
    let pads = Pads {
        long: [0.10, 0.17],
        colour: [0.74, 0.86, 0.80],
        spines: 0,
    };
    clump(&pads, age, state, dice)
}

struct Pad {
    foot: Point,
    way: Point,
    faces: Point,
    long: f32,
    level: u8,
}

fn clump(kind: &Pads, age: u8, state: State, dice: &mut Dice) -> Seen {
    let mut all = Seen::default();
    let dead = state == State::Ruined;
    let (feet, most, levels) = match age {
        YOUNG => (2_u8, 4, 1),
        OLD => (13, 46, 3),
        _ => (6, 17, 2_u8),
    };
    let reach = 0.062 * f32::from(feet) * kind.long[1] / 0.25;
    let mut pads: Vec<Pad> = Vec::new();
    for n in 0..feet {
        let around = f32::from(n) * 2.4 + dice.about(0.3);
        let [sine, cosine] = sine_and_cosine(around);
        let away = reach * (f32::from(n) / f32::from(feet)).sqrt();
        // Those outside lean out.
        let out = [cosine, 0.0, sine];
        let up = unit(plus(
            [dice.about(0.3), 1.0, dice.about(0.3)],
            out,
            0.75 * away / reach,
        ));
        let turn = dice.between(0.0, TAU);
        let [a, b] = sine_and_cosine(turn);
        pads.push(Pad {
            foot: [cosine * away, -0.015, sine * away],
            way: up,
            faces: unit(cross(up, [b, 0.0, a])),
            long: dice.between(kind.long[0], kind.long[1]),
            level: 0,
        });
    }
    let mut body = Part::new(skin());
    let mut spines = Part::new(straw());
    let mut n = 0;
    while n < pads.len() {
        let Pad {
            foot,
            way,
            faces,
            long: size,
            level,
        } = pads[n];
        n += 1;
        let wide = size * dice.between(0.38, 0.46);
        let light = dice.between(0.86, 1.06);
        let old = 1.0 - 0.10 * f32::from(levels.saturating_sub(level));
        let colour = if dead {
            lit([0.66, 0.56, 0.42], light)
        } else {
            lit(kind.colour, light * old)
        };
        let limp = if dead { 0.5 } else { 1.0 };
        let thick = 0.012 * size / 0.2 + 0.006;
        pad(
            &mut body,
            [foot, way, faces],
            [size * limp, wide, thick],
            16,
            colour,
        );
        let side = cross(way, faces);
        for spot in 0..kind.spines {
            let front = if spot % 2 == 0 { 1.0 } else { -1.0 };
            let [x, y] = [dice.about(0.8), dice.between(0.25, 0.98)];
            let foot = plus(plus(foot, side, x * wide * 0.8), way, y * size * limp);
            let foot = plus(foot, faces, front * thick * 0.9);
            for _ in 0..2_u8 {
                let out = off(
                    faces.map(|n| n * front),
                    dice.between(0.2, 0.9),
                    dice.between(0.0, TAU),
                );
                let tip = plus(foot, out, dice.between(0.022, 0.045));
                leaf(
                    &mut spines,
                    [foot, tip],
                    0.0045,
                    out,
                    [[0.9, 0.86, 0.7], [1.0; 3]],
                );
            }
        }
        if level < levels && pads.len() < most && !dead {
            let children = 1 + u8::from(dice.is(0.7)) + u8::from(dice.is(0.25));
            for child in 0..children {
                let aside =
                    (f32::from(child) - 0.5 * f32::from(children - 1)) * 0.62 + dice.about(0.12);
                let from = plus(
                    plus(foot, way, size * (0.97 - 0.18 * aside.abs())),
                    side,
                    aside * wide * 1.1,
                );
                let grows = unit(plus(plus(way, side, 0.8 * aside), [0.0, 1.0, 0.0], 0.25));
                let twist = unit(plus(faces, side, dice.about(0.8)));
                // At a right angle to where it grows.
                let twist = unit(plus(twist, grows, -dot(twist, grows)));
                pads.push(Pad {
                    foot: from,
                    way: grows,
                    faces: twist,
                    long: dice.between(kind.long[0], kind.long[1]) * 0.92,
                    level: level + 1,
                });
            }
        }
    }
    let high = body.at.iter().map(|at| at[1]).fold(0.0, f32::max);
    all.near.push(body);
    if !spines.at.is_empty() {
        all.near.push(spines);
    }
    if age != YOUNG {
        all.solid.push(Solid::Box {
            centre: [0.0, 0.4 * high, 0.0],
            half: [0.7 * reach, 0.4 * high, 0.7 * reach],
            yaw: 0.0,
        });
    }
    all
}

/// Adds a flat joint: narrow at its foot, widest above its middle, and thickest in its middle.
fn pad(
    part: &mut Part,
    [foot, way, faces]: [Point; 3],
    [size, wide, thick]: [f32; 3],
    corners: u8,
    colour: [f32; 3],
) {
    let side = cross(way, faces);
    let around = |n: u8, in_part: f32| {
        let [sine, cosine] = sine_and_cosine(f32::from(n) / f32::from(corners) * TAU);
        // The widest place is at 60 parts of 100 of its length.
        let up = 0.5 - 0.5 * cosine;
        let fuller = 0.80 + 0.40 * up;
        [sine * fuller * in_part, 0.55 + (up - 0.55) * in_part]
    };
    for front in [1.0, -1.0] {
        let first = number(part.at.len());
        let mut add = |[x, y]: [f32; 2], out: f32, edge: f32| {
            let at = plus(plus(foot, side, x * wide), way, y * size);
            part.at.push(plus(at, faces, front * out * thick));
            let tilt = plus(
                faces.map(|n| n * front),
                unit(plus(side.map(|n| n * x), way, y - 0.55)),
                1.3 * edge,
            );
            part.normals.push(unit(tilt));
            part.uv.push([
                SMOOTH[0] + SMOOTH[1] * (0.5 + 0.4 * x),
                -2.4 * y * size + foot[2],
            ]);
            part.tint
                .push(tone(lit(colour, 0.80 + 0.20 * y + 0.06 * edge)));
        };
        add([0.0, 0.55], 1.0, 0.0);
        for n in 0..corners {
            add(around(n, 0.66), 0.82, 0.25);
        }
        for n in 0..corners {
            add(around(n, 1.0), 0.0, 1.0);
        }
        let ring = |ring: u8, n: u8| {
            first + 1 + u32::from(ring) * u32::from(corners) + u32::from(n % corners)
        };
        for n in 0..corners {
            let mut three = vec![[first, ring(0, n), ring(0, n + 1)]];
            three.push([ring(0, n), ring(1, n), ring(1, n + 1)]);
            three.push([ring(0, n), ring(1, n + 1), ring(0, n + 1)]);
            // Seen from the front it goes round against the clock, so from the back it has to turn.
            let turns = front < 0.0;
            part.triangles.extend(
                three
                    .into_iter()
                    .map(|[a, b, c]| if turns { [a, c, b] } else { [a, b, c] }),
            );
        }
    }
}
