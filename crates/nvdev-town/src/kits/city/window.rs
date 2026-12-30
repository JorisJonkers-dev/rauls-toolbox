// SPDX-License-Identifier: GPL-3.0-only

//! Windows with their depth: the hole in the wall, a sill of stone, a frame, panes that are whole, broken or gone, and
//! behind them cloth or a dark room.

use super::look;
use super::wall::{CELL, Hole, THICK, Way, end, field, floor, frame, slab};
use crate::form::{Build, Flat, Tint, WHITE, count, face, fade, places, quad};
use crate::kit::{Material, State, Surface};

/// What a window is like.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Kind {
    /// Two sashes of wood, one above the other.
    Sash,
    /// Steel with so many panes to the right and up.
    Steel([usize; 2]),
    /// Two leaves of steel below a narrow light.
    Leaves,
}

/// What a wall gives its windows.
#[derive(Debug, Clone, Copy)]
pub(super) struct Dress {
    pub(super) wall: Surface,
    pub(super) kind: Kind,
    /// The colour of the frame.
    pub(super) paint: Tint,
    /// Whether there are a sill and a lintel of stone.
    pub(super) sill: bool,
    pub(super) lintel: bool,
}

/// How far the frame is behind the outside of the wall.
const BACK: f32 = 0.13;

/// A window in its hole.
pub(super) fn window(b: &mut Build, way: Way, hole: &Hole, dress: &Dress) {
    let [u, y] = hole.metres();
    opening(b, way, u, y, dress.wall);
    if dress.sill {
        b.on(look::stone(), WHITE, |part| {
            slab(
                part,
                way,
                [u[0] - 0.07, u[1] + 0.07],
                [y[0] - 0.10, y[0] + 0.015],
                [-0.065, BACK],
            );
        });
        // Water ran down from both of its ends.
        if b.gone([0.3, 0.6, 0.8, 0.9]) {
            let long = b.dice.from(0.5, 1.3);
            let shift = b.dice.from(0.0, 2.0);
            run(b, way, u, [y[0] - 0.10, long], shift);
        }
    }
    if dress.lintel {
        b.on(look::stone(), [236, 232, 226], |part| {
            let high = CELL[1] * 0.92;
            slab(
                part,
                way,
                [u[0] - 0.13, u[1] + 0.13],
                [y[1], y[1] + high],
                [-0.02, 0.02],
            );
            floor(part, way, u, y[1], [-0.02, BACK], false);
        });
    }
    if b.gone([0.0, 0.02, 0.10, 0.45]) {
        if b.dice.chance(0.6) {
            let us = [
                [u[0] - 0.3, 0.0],
                [u[0], 1.0],
                [u[1], 1.0],
                [u[1] + 0.3, 0.0],
            ];
            soot(b, way, &us, [y[1] - 0.05, 1.7], -0.03);
        }
        return;
    }
    if b.gone([0.0, 0.07, 0.16, 0.12]) {
        boarded(b, way, u, y, 0.03);
        return;
    }
    match dress.kind {
        Kind::Sash => sashes(b, way, u, y, dress.paint),
        Kind::Steel(panes) => steel(b, way, u, y, panes, dress.paint),
        Kind::Leaves => leaves(b, way, u, y, dress.paint),
    }
    behind(b, way, u, y);
}

/// The sides of a hole in a wall.
pub(super) fn opening(b: &mut Build, way: Way, u: Flat, y: Flat, surface: Surface) {
    b.on(surface, [214, 208, 202], |part| {
        end(part, way, u[0], y, [0.0, THICK], true);
        end(part, way, u[1], y, [0.0, THICK], false);
        floor(part, way, u, y[1], [0.0, THICK], false);
        floor(part, way, u, y[0], [0.0, THICK], true);
    });
}

/// Dirty water that ran down a wall from this height.
pub(super) fn run(b: &mut Build, way: Way, u: Flat, [from, long]: Flat, shift: f32) {
    b.on(
        Surface::new(Material::WaterRuns, State::Worn),
        WHITE,
        |part| {
            let first = part.uv.len();
            field(part, way, u, [from - long, from], -0.006, false);
            let surface = part.surface;
            for number in first..part.uv.len() {
                // The picture is 2 metres high and ends clean below, so a longer run is a stretched one.
                let y = if (number - first) % 4 < 2 { 1.96 } else { 0.0 };
                let across = if matches!((number - first) % 4, 1 | 2) {
                    u[1]
                } else {
                    u[0]
                };
                part.uv[number] = surface.uv(across + shift, y);
            }
        },
    );
}

/// The black that a fire left on a wall: thick where a window ends, and nothing far above. `us` are places along the wall, each
/// with how thick it is there.
pub(super) fn soot(b: &mut Build, way: Way, us: &[Flat], [from, high]: Flat, d: f32) {
    let ys = [
        [from - 0.5, 0.0],
        [from, 0.9],
        [from + 0.35 * high, 0.55],
        [from + high, 0.0],
    ];
    b.film(look::sand(), |part| {
        for u in us.windows(2) {
            for y in ys.windows(2) {
                field(part, way, [u[0][0], u[1][0]], [y[0][0], y[1][0]], d, false);
                fade(
                    part,
                    [
                        u[0][1] * y[0][1],
                        u[1][1] * y[0][1],
                        u[1][1] * y[1][1],
                        u[0][1] * y[1][1],
                    ],
                );
                let first = part.at.len() - 4;
                for tint in &mut part.tint[first..] {
                    *tint = [22, 19, 17, tint[3]];
                }
            }
        }
    });
}

fn sashes(b: &mut Build, way: Way, u: Flat, y: Flat, paint: Tint) {
    let wood = look::enamel(b.state);
    let half = f32::midpoint(y[0], y[1]);
    // One of them was left open, or it fell down.
    let open = if b.gone([0.12, 0.2, 0.3, 0.3]) {
        b.dice.from(0.1, 0.5) * (y[1] - half)
    } else {
        0.0
    };
    b.on(wood, paint, |part| {
        frame(part, way, u, y, [BACK, BACK + 0.06], 0.065);
        frame(
            part,
            way,
            [u[0] + 0.065, u[1] - 0.065],
            [half - 0.03, y[1] - 0.065],
            [BACK + 0.03, BACK + 0.06],
            0.05,
        );
        frame(
            part,
            way,
            [u[0] + 0.065, u[1] - 0.065],
            [y[0] + 0.065 + open, half + 0.03 + open],
            [BACK + 0.06, BACK + 0.09],
            0.05,
        );
    });
    let glass = [u[0] + 0.115, u[1] - 0.115];
    pane(b, way, glass, [half + 0.02, y[1] - 0.115], BACK + 0.045);
    pane(
        b,
        way,
        glass,
        [y[0] + 0.115 + open, half - 0.02 + open],
        BACK + 0.075,
    );
}

fn steel(b: &mut Build, way: Way, u: Flat, y: Flat, [across, up]: [usize; 2], paint: Tint) {
    let metal = look::enamel(b.state);
    let us: Vec<f32> = places(u[0] + 0.03, u[1] - 0.03, across).collect();
    let ys: Vec<f32> = places(y[0] + 0.03, y[1] - 0.03, up).collect();
    b.on(metal, paint, |part| {
        frame(part, way, u, y, [BACK, BACK + 0.05], 0.045);
        for at in &us[1..across] {
            field(
                part,
                way,
                [at - 0.018, at + 0.018],
                [y[0] + 0.045, y[1] - 0.045],
                BACK + 0.008,
                false,
            );
            end(part, way, at - 0.018, y, [BACK + 0.008, BACK + 0.05], false);
            end(part, way, at + 0.018, y, [BACK + 0.008, BACK + 0.05], true);
        }
        for at in &ys[1..up] {
            field(
                part,
                way,
                [u[0] + 0.045, u[1] - 0.045],
                [at - 0.014, at + 0.014],
                BACK + 0.012,
                false,
            );
            floor(part, way, u, at - 0.014, [BACK + 0.012, BACK + 0.05], false);
        }
    });
    // Panes beside each other are one while they are whole, so that few triangles make much glass.
    for pair in ys.windows(2) {
        let mut from = us[0];
        for n in 0..across {
            let broken = b.gone([0.03, 0.12, 0.42, 0.8]);
            if broken || n + 1 == across {
                let whole = if broken { us[n] } else { us[n + 1] };
                if whole > from {
                    glazed(b, way, [from, whole], [pair[0], pair[1]], BACK + 0.03);
                }
                if broken && b.gone([0.5; 4]) {
                    shards(b, way, [us[n], us[n + 1]], [pair[0], pair[1]], BACK + 0.03);
                }
                from = us[n + 1];
            }
        }
    }
}

fn leaves(b: &mut Build, way: Way, u: Flat, y: Flat, paint: Tint) {
    let metal = look::enamel(b.state);
    let middle = f32::midpoint(u[0], u[1]);
    let head = y[1] - 0.42;
    b.on(metal, paint, |part| {
        frame(part, way, u, y, [BACK, BACK + 0.05], 0.05);
        field(
            part,
            way,
            [middle - 0.035, middle + 0.035],
            [y[0] + 0.05, y[1] - 0.05],
            BACK,
            false,
        );
        field(
            part,
            way,
            [u[0] + 0.05, u[1] - 0.05],
            [head - 0.03, head + 0.03],
            BACK - 0.004,
            false,
        );
        floor(
            part,
            way,
            u,
            head - 0.03,
            [BACK - 0.004, BACK + 0.05],
            false,
        );
    });
    for [a, c] in [[u[0] + 0.05, middle - 0.035], [middle + 0.035, u[1] - 0.05]] {
        pane(b, way, [a, c], [head + 0.03, y[1] - 0.05], BACK + 0.03);
        if b.gone([0.06, 0.12, 0.2, 0.3]) {
            // A leaf that stands open looks out of the wall.
            let deep = [BACK - (c - a) * 0.8, BACK];
            let at = if a < middle - 0.1 { a } else { c };
            let turned = if a < middle - 0.1 { 0.35 } else { -0.35 } * (c - a);
            let corners = [
                [at, y[0] + 0.05],
                [at + turned, y[0] + 0.05],
                [at + turned, head - 0.03],
                [at, head - 0.03],
            ];
            let depth = [deep[1], deep[0], deep[0], deep[1]];
            let four = [0, 1, 2, 3].map(|n: usize| way.at(corners[n], depth[n]));
            b.on(look::glass(), WHITE, |part| {
                quad(
                    part,
                    four,
                    [way.out(at); 4],
                    [[0.0, 1.0], [0.6, 1.0], [0.6, 0.0], [0.0, 0.0]],
                );
            });
            b.on(metal, paint, |part| {
                for [p, q] in [[0, 1], [3, 2], [1, 2]] {
                    part.tube(&[(four[p], 0.018), (four[q], 0.018)], 4);
                }
            });
        } else {
            pane(b, way, [a, c], [y[0] + 0.05, head - 0.03], BACK + 0.03);
        }
    }
}

/// One pane, as far gone as its wall.
pub(super) fn pane(b: &mut Build, way: Way, u: Flat, y: Flat, d: f32) {
    if b.gone([0.04, 0.16, 0.55, 0.9]) {
        if b.gone([0.8; 4]) {
            shards(b, way, u, y, d);
        }
    } else {
        glazed(b, way, u, y, d);
    }
}

/// Glass that is whole. Its picture lies on it at another place each time.
pub(super) fn glazed(b: &mut Build, way: Way, u: Flat, y: Flat, d: f32) {
    let light = b.dice.from(200.0, 250.0);
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "it is held between 200 and 250"
    )]
    let tint = [light as u8; 3];
    b.patch(look::glass(), tint, |part| field(part, way, u, y, d, false));
}

/// What is left of a pane in its frame.
fn shards(b: &mut Build, way: Way, u: Flat, y: Flat, d: f32) {
    let [wide, high] = [u[1] - u[0], y[1] - y[0]];
    let reach = wide.min(high) * 0.62;
    let mut all = Vec::new();
    for side in 0..4_u8 {
        let mut from = 0.0;
        while from < 1.0 {
            let to = (from + b.dice.from(0.2, 0.5)).min(1.0);
            let tip = [
                b.dice.from(from, to),
                b.dice.roll() * b.dice.roll() * reach + 0.03,
            ];
            let on = |part: f32, deep: f32| match side {
                0 => [u[0] + part * wide, y[0] + deep],
                1 => [u[1] - deep, y[0] + part * high],
                2 => [u[1] - part * wide, y[1] - deep],
                _ => [u[0] + deep, y[1] - part * high],
            };
            if b.dice.chance(0.62) {
                all.push([on(from, 0.0), on(to, 0.0), on(tip[0], tip[1])]);
            }
            from = to;
        }
    }
    b.on(look::glass(), [226, 234, 230], |part| {
        for three in all {
            face(part, &three.map(|at| way.at(at, d)), way.out(three[0][0]));
        }
    });
}

/// Boards that somebody nailed over a hole.
pub(super) fn boarded(b: &mut Build, way: Way, u: Flat, y: Flat, d: f32) {
    let mut at = y[0] + 0.02;
    while at < y[1] - 0.1 {
        let wide = b.dice.from(0.16, 0.26);
        let [lift, tilt] = [d - b.dice.from(0.05, 0.075), b.dice.from(-0.04, 0.04)];
        let ends = [u[0] - b.dice.from(0.0, 0.1), u[1] + b.dice.from(0.0, 0.1)];
        if !b.dice.chance(0.16) {
            let light = b.dice.from(0.6, 1.0);
            let tint = crate::form::grey(light);
            let corners = [
                [ends[0], at - tilt],
                [ends[1], at + tilt],
                [ends[1], at + wide + tilt],
                [ends[0], at + wide - tilt],
            ];
            b.patch(look::boards(), tint, |part| {
                let normal = way.out(f32::midpoint(u[0], u[1]));
                quad(
                    part,
                    corners.map(|at| way.at(at, lift)),
                    [normal; 4],
                    corners.map(|[u, y]| [u, -y]),
                );
                let lower = [corners[0], corners[1]];
                let four = [
                    way.at(lower[0], lift),
                    way.at(lower[1], lift),
                    way.at(lower[1], lift + 0.025),
                    way.at(lower[0], lift + 0.025),
                ];
                face(part, &four, [0.0, -1.0, 0.0]);
            });
        }
        at += wide + b.dice.from(0.01, 0.07);
    }
}

/// Cloth behind the glass, or nothing.
fn behind(b: &mut Build, way: Way, u: Flat, y: Flat) {
    let which = b.dice.roll();
    let left = b.by([0.75, 0.55, 0.35, 0.12]);
    if which > left {
        return;
    }
    let tint: Tint = [
        [236, 226, 200],
        [176, 132, 104],
        [150, 164, 146],
        [214, 196, 150],
    ][b.dice.below(4)];
    let d = THICK - 0.06;
    if which < left * 0.55 {
        // A shade that is let down so far.
        let low = y[1] - (y[1] - y[0]) * b.dice.from(0.2, 0.9);
        let tilt = if b.gone([0.0, 0.1, 0.4, 0.6]) {
            b.dice.from(-0.25, 0.25)
        } else {
            0.0
        };
        let corners = [
            [u[0], low - tilt],
            [u[1], low + tilt],
            [u[1], y[1]],
            [u[0], y[1]],
        ];
        b.on(look::cloth(), tint, |part| {
            quad(
                part,
                corners.map(|at| way.at(at, d)),
                [way.out(u[0]); 4],
                corners.map(|[u, y]| [u, -y]),
            );
        });
        return;
    }
    // Two curtains in folds, one of them drawn farther.
    for side in [0, 1] {
        if b.gone([0.0, 0.1, 0.3, 0.5]) {
            continue;
        }
        let wide = (u[1] - u[0]) * b.dice.from(0.16, 0.46);
        let ends = if side == 0 {
            [u[0], u[0] + wide]
        } else {
            [u[1] - wide, u[1]]
        };
        let low = y[0]
            + if b.gone([0.0, 0.1, 0.4, 0.8]) {
                b.dice.from(0.2, 0.9)
            } else {
                0.02
            };
        let folds = 5;
        let us: Vec<f32> = places(ends[0], ends[1], folds).collect();
        b.on(look::cloth(), tint, |part| {
            for (n, pair) in us.windows(2).enumerate() {
                let deep = |n: usize| d + if n.is_multiple_of(2) { 0.0 } else { 0.05 };
                let four = [
                    way.at([pair[0], low], deep(n)),
                    way.at([pair[1], low], deep(n + 1)),
                    way.at([pair[1], y[1]], deep(n + 1)),
                    way.at([pair[0], y[1]], deep(n)),
                ];
                face(part, &four, way.out(pair[0]));
            }
        });
    }
}

/// The rooms behind one floor of a wall, dark as they are by day from outside: what is near the windows has some light. `open`
/// lets more of it in, for a wall with holes.
pub(super) fn rooms(b: &mut Build, way: Way, us: &[f32], [low, high]: Flat, deep: f32, open: f32) {
    let shade = |light: f32| -> Tint {
        [1.0, 0.93, 0.84].map(|warm: f32| {
            let light = (light * warm * 255.0).clamp(0.0, 255.0);
            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "it is held between 0 and 255"
            )]
            let byte = light as u8;
            byte
        })
    };
    let [near, far] = [0.36 + 0.4 * open, 0.05 + 0.26 * open];
    let d = [THICK, deep];
    for pair in us.windows(2) {
        let u = [pair[0], pair[1]];
        let light = b.dice.from(0.7, 1.0);
        b.on(look::plaster(), WHITE, |part| {
            let first = part.at.len();
            field(part, way, u, [low, high], deep, false);
            end(part, way, u[0], [low, high], d, true);
            end(part, way, u[1], [low, high], d, false);
            floor(part, way, u, high, d, false);
            floor(part, way, u, low, d, true);
            part.tint.resize(part.at.len(), [255; 4]);
            for n in first..part.at.len() {
                let at = part.at[n];
                let away = match way {
                    Way::Straight => at[2],
                    Way::Round(radius) => {
                        let [x, z] = [at[0] - radius, at[2] - radius];
                        radius - (x * x + z * z).sqrt()
                    }
                };
                let t = ((away - THICK) / (deep - THICK)).clamp(0.0, 1.0);
                let [r, g, b] = shade((near + (far - near) * t) * light);
                part.tint[n] = [r, g, b, 255];
            }
        });
    }
}

/// The end of a floor of concrete between two rooms, for a wall with holes.
pub(super) fn slab_edge(b: &mut Build, way: Way, u: Flat, y: f32) {
    b.on(look::concrete(), [170, 164, 156], |part| {
        field(part, way, u, [y - 0.26, y], THICK, false);
        floor(part, way, u, y, [THICK, THICK + 0.7], true);
        floor(part, way, u, y - 0.26, [THICK, THICK + 0.7], false);
    });
}

/// So many cells as metres up.
pub(super) fn up(cells: usize) -> f32 {
    count(cells) * CELL[1]
}
