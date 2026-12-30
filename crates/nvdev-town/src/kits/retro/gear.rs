// SPDX-License-Identifier: GPL-3.0-only

//! What is below, before and in a coach or a bus: wheels, lamps, seats, the place of the driver and the frame.

use std::f32::consts::{FRAC_PI_2, PI};

use super::look;
use crate::form::{
    Build, Flat, Plane, Point, Tint, UP, WHITE, band, bar, boxed, channel, count, crate_of, grey,
    plus,
};
use crate::kit::{Kind, Name, Part, Piece, State, sine_and_cosine};
use crate::letters::Stroke;
use crate::tools::{Tools, star, turn};

/// The way from the box of cells on the last bench to the lamp above the aisle.
const LAMP: Point = [0.44, 1.40, -0.72];

/// The radius of a tyre of 10.00 by 20 inches, and how high its axle is when it has no air.
pub(super) const TYRE: f32 = 0.52;
pub(super) const FLAT: f32 = 0.43;

/// A wheel on an axle along X with its outside to the east, or to the west when it is turned.
pub(super) fn wheel(b: &mut Build, at: Point, west: bool, flat: bool) {
    round_wheel(b, at, west, flat, 1.0);
}

/// The same in another size: a car has one of two thirds.
pub(super) fn round_wheel(b: &mut Build, at: Point, west: bool, flat: bool, size: f32) {
    let burnt = b.is(State::Ruined);
    let turned = [0.0, if west { PI } else { 0.0 }, 0.0];
    let on_the_axle = turn(0.0, 0.0, -FRAC_PI_2);
    // The small one has fewer sides.
    let sides = if size < 1.0 {
        [17, 16, 8]
    } else {
        [18, 16, 12]
    };
    // Where the tyre burnt away the rim stands on the ground.
    let down = if burnt { (FLAT - 0.305) * size } else { 0.0 };
    b.put([at[0], at[1] - down, at[2]], turned, |b| {
        if !burnt {
            b.on(look::rubber(), WHITE, |part| {
                let first = part.at.len();
                let start = part.triangles.len();
                let half = [
                    [0.30, 0.095],
                    [0.36, 0.135],
                    [0.46, 0.138],
                    [0.505, 0.11],
                    [0.52, 0.05],
                ];
                let half = half.map(|at| at.map(|n| n * size));
                // Nobody looks at the back of a small one: two of its rings are enough there.
                let inner = half.iter().map(|[wide, out]| [*wide, -out]);
                let mut profile: Vec<[f32; 2]> = if size < 1.0 {
                    inner.skip(1).step_by(2).collect()
                } else {
                    inner.collect()
                };
                profile.extend(half.iter().rev());
                part.lathe([0.0; 3], &on_the_axle, &profile, sides[0]);
                if flat {
                    for at in &mut part.at[first..] {
                        let near = ((-FLAT * size - at[1] + 0.09) / 0.09).clamp(0.0, 1.0);
                        at[0] *= 1.0 + 0.28 * near;
                        at[1] = at[1].max(-FLAT * size);
                    }
                    part.soften(start, 0.55);
                }
            });
        }
        let rim = if burnt { look::rust() } else { look::steel() };
        b.on(rim, WHITE, |part| {
            // A plate like a moon with a step, and behind it the drum.
            let plate = [
                [0.305, 0.075],
                [0.305, 0.10],
                [0.285, 0.108],
                [0.25, 0.085],
                [0.20, 0.10],
                [0.10, 0.125],
                [0.0, 0.13],
            ];
            part.lathe(
                [0.0; 3],
                &on_the_axle,
                &plate.map(|at| at.map(|n| n * size)),
                sides[1],
            );
        });
        b.on(look::rust(), [150, 146, 142], |part| {
            part.lathe(
                [0.0; 3],
                &on_the_axle,
                &[[0.0, -0.12], [0.30, -0.10], [0.30, 0.08]].map(|at| at.map(|n: f32| n * size)),
                sides[2],
            );
        });
    });
}

/// A lamp that looks to the north from here: its bowl of steel, its ring and its glass, or what is left of that.
pub(super) fn eye(b: &mut Build, at: Point, yaw: f32, size: f32) {
    let ahead = turn(-FRAC_PI_2, 0.0, 0.0);
    let gone = b.gone([0.0, 0.15, 0.7, 1.0]);
    b.put(at, [0.0, yaw, 0.0], |b| {
        b.on(look::steel(), WHITE, |part| {
            let ring = [
                [1.16, -1.1],
                [1.20, 0.0],
                [1.16, 0.18],
                [1.04, 0.24],
                [0.94, 0.12],
                [0.92, 0.0],
                [0.75, -0.3],
                [0.45, -0.55],
                [0.0, -0.66],
            ];
            part.lathe([0.0; 3], &ahead, &ring.map(|at| at.map(|n| n * size)), 16);
        });
        let teeth: Vec<f32> = (0..9).map(|_| b.dice.from(0.4, 1.0)).collect();
        b.on(look::glass(b.state), [236, 240, 230], |part| {
            let mut glass = crate::tools::part(part.surface);
            let bowl = [[0.95, 0.06], [0.72, 0.22], [0.4, 0.31], [0.0, 0.34]];
            glass.lathe([0.0; 3], &ahead, &bowl.map(|at| at.map(|n| n * size)), 14);
            if gone {
                glass = glass
                    .cut(|[x, y, _]| star([x, y], &teeth, size * 1.05), 0.0)
                    .0;
            }
            part.append(&glass);
        });
    });
}

/// A small lamp of coloured glass on a foot of steel, along the way it looks.
pub(super) fn button(b: &mut Build, at: Point, turned: Point, size: f32, tint: Tint) {
    if b.gone([0.0, 0.05, 0.3, 0.8]) {
        return;
    }
    let ahead = turn(-FRAC_PI_2, 0.0, 0.0);
    b.put(at, turned, |b| {
        b.on(look::steel(), WHITE, |part| {
            let foot = [[1.25, -0.5], [1.25, 0.1], [1.0, 0.25]];
            part.lathe([0.0; 3], &ahead, &foot.map(|at| at.map(|n| n * size)), 12);
        });
        b.on(look::enamel(State::Kept), tint, |part| {
            let cone = [[1.0, 0.2], [0.85, 0.8], [0.45, 1.5], [0.0, 1.8]];
            part.lathe([0.0; 3], &ahead, &cone.map(|at| at.map(|n| n * size)), 12);
        });
    });
}

/// A seat for two with its front to the north: cushions on a frame of steel tubes. A fire leaves the frame.
pub(super) fn seat(b: &mut Build, at: Point, wide: f32, lean: Point, tint: Tint) {
    let burnt = b.is(State::Ruined);
    let torn = b.gone([0.0, 0.08, 0.3, 1.0]);
    let light = b.dice.from(0.78, 1.0);
    let x = wide / 2.0;
    b.put(at, lean, |b| {
        b.on(
            look::steel(),
            if burnt { [120, 84, 62] } else { WHITE },
            |part| {
                for side in [-x + 0.03, x - 0.03] {
                    part.tube(
                        &[
                            [side, 0.0, -0.18],
                            [side, 0.30, -0.22],
                            [side, 0.33, 0.16],
                            [side, 0.96, 0.33],
                            [side, 1.0, 0.31],
                        ]
                        .map(|at| (at, 0.016)),
                        5,
                    );
                    part.tube(
                        &[[side, 0.32, 0.12], [side, 0.0, 0.2]].map(|at| (at, 0.016)),
                        5,
                    );
                }
                part.tube(
                    &[[0.03 - x, 1.0, 0.31], [x - 0.03, 1.0, 0.31]].map(|at| (at, 0.018)),
                    6,
                );
            },
        );
        if burnt {
            return;
        }
        let cloth = tint.map(|n| shade(n, light));
        b.on(look::cloth(), cloth, |part| {
            for side in [-1.0, 1.0] {
                let middle = side * x / 2.0;
                let half = x / 2.0 - 0.012;
                part.block([middle, 0.40, -0.03], [half, 0.07, 0.23], 0.035);
                if !(torn && side > 0.0) {
                    let tilt = turn(0.25, 0.0, 0.0);
                    part.block_turned([middle, 0.72, 0.21], [half, 0.27, 0.05], 0.035, &tilt);
                }
            }
        });
        if torn {
            // The stuffing lies where the back was.
            b.on(look::cloth(), [236, 222, 190], |part| {
                part.block([x / 2.0, 0.49, 0.08], [x / 3.0, 0.03, 0.09], 0.02);
            });
        }
    });
}

fn shade(byte: u8, light: f32) -> u8 {
    grey(f32::from(byte) / 255.0 * light)[0]
}

/// The place of the driver: a seat on a post, a wheel that lies nearly flat, levers, and a board with round dials.
pub(super) fn driver(b: &mut Build, at: Point, seat: Tint) {
    let burnt = b.is(State::Ruined);
    b.put(at, [0.0; 3], |b| {
        b.on(look::enamel(b.state), look::DARK, |part| {
            part.tube(&[([0.0, 0.0, 0.1], 0.05), ([0.0, 0.36, 0.1], 0.04)], 8);
            part.tube(&[([0.0, 0.0, -0.75], 0.03), ([0.0, 0.76, -0.52], 0.022)], 6);
            let ring = (0..=16).map(|n| {
                let [sine, cosine] = crate::kit::sine_and_cosine(count(n % 16) * PI / 8.0);
                let tilt = turn(0.35, 0.0, 0.0).of([0.25 * sine, 0.0, 0.25 * cosine]);
                (plus([0.0, 0.77, -0.52], tilt, 1.0), 0.014)
            });
            part.tube(&ring.collect::<Vec<_>>(), 6);
            for angle in [0.4, 2.5, 4.6] {
                let [sine, cosine] = crate::kit::sine_and_cosine(angle);
                let end = turn(0.35, 0.0, 0.0).of([0.25 * sine, 0.0, 0.25 * cosine]);
                let hub = [0.0, 0.75, -0.52];
                part.tube(
                    &[(hub, 0.012), (plus([0.0, 0.77, -0.52], end, 1.0), 0.009)],
                    4,
                );
            }
            part.tube(
                &[([0.38, 0.0, -0.35], 0.012), ([0.40, 0.55, -0.42], 0.010)],
                5,
            );
        });
        b.on(look::enamel(b.state), look::RED, |part| {
            part.lathe(
                [0.40, 0.55, -0.42],
                &turn(0.0, 0.0, 0.0),
                &[[0.0, -0.03], [0.032, 0.0], [0.0, 0.032]],
                8,
            );
        });
        if !burnt {
            b.on(look::cloth(), seat, |part| {
                part.block([0.0, 0.42, 0.08], [0.24, 0.06, 0.22], 0.03);
                part.block_turned(
                    [0.0, 0.76, 0.32],
                    [0.23, 0.26, 0.045],
                    0.03,
                    &turn(0.2, 0.0, 0.0),
                );
            });
        }
    });
}

/// What carries a body, as one sees it when the body lies on its side: two rails with bars across and arms that carry the floor,
/// axles on springs, a shaft, the engine in its box, a pipe with its pot, and two tanks. `axles` are the places of the axles and
/// `ends` those of the rails.
pub(super) fn frame(b: &mut Build, high: f32, axles: [f32; 2], ends: [f32; 2]) {
    let along = turn(FRAC_PI_2, 0.0, 0.0);
    let iron: Tint = [236, 214, 188];
    b.on(look::rust(), iron, |part| {
        for x in [-0.42, 0.42] {
            let rail = channel(0.08, 0.22, 0.016);
            bar(part, &rail, [x, high, ends[0]], [x, high, ends[1]], UP);
        }
        let mut z = ends[0] + 0.15;
        while z < ends[1] {
            let across = boxed(0.09, 0.12, 0.0);
            bar(part, &across, [-0.42, high, z], [0.42, high, z], UP);
            for side in [-1.0_f32, 1.0] {
                let [foot, end] = [[side * 0.42, high + 0.02, z], [side * 1.13, high + 0.12, z]];
                bar(part, &boxed(0.05, 0.09, 0.0), foot, end, UP);
            }
            z += 0.93;
        }
        // Two bars that cross between the axles.
        for side in [-1.0_f32, 1.0] {
            let [from, to] = [
                [side * -0.4, high - 0.02, -0.9],
                [side * 0.4, high - 0.02, 0.96],
            ];
            bar(part, &boxed(0.06, 0.05, 0.0), from, to, UP);
        }
        for z in axles {
            part.tube(&[([-0.95, FLAT, z], 0.06), ([0.95, FLAT, z], 0.06)], 8);
            for x in [-0.62, 0.62] {
                // Leaves of the springs, one shorter than the other, in two irons.
                for (n, long) in [0.66, 0.50, 0.36, 0.22].into_iter().enumerate() {
                    let y = FLAT + 0.09 + count(n) * 0.022;
                    part.block([x, y, z], [0.042, 0.009, long], 0.0);
                }
                crate_of(
                    part,
                    [x - 0.06, FLAT - 0.07, z - 0.05],
                    [x + 0.06, FLAT + 0.19, z + 0.05],
                    0.0,
                );
                let drum = turn(0.0, 0.0, FRAC_PI_2);
                let at = [x * 1.24, FLAT, z];
                part.lathe(
                    at,
                    &drum,
                    &[[0.0, -0.06], [0.21, -0.05], [0.21, 0.05], [0.0, 0.06]],
                    12,
                );
            }
        }
        // The bowl of the gears on the rear axle, and the shaft to the engine.
        let ball = [
            [0.0, -0.22],
            [0.12, -0.16],
            [0.21, 0.0],
            [0.12, 0.16],
            [0.0, 0.22],
        ];
        part.lathe([0.0, FLAT, axles[1]], &along, &ball, 12);
        let shaft = [[0.0, FLAT, axles[1]], [0.0, high - 0.04, ends[1] - 1.2]];
        part.tube(&shaft.map(|at| (at, 0.045)), 8);
        // Rods from the place of the driver to the front axle.
        let rod = [
            [-0.62, high - 0.05, ends[0] + 0.4],
            [-0.55, FLAT + 0.02, axles[0] - 0.12],
            [0.62, FLAT + 0.02, axles[0] - 0.12],
        ];
        part.tube(&rod.map(|at| (at, 0.022)), 6);
    });
    b.on(look::steel(), [196, 188, 176], |part| {
        // The engine hangs in the back: a box with ribs, its pan, and a wheel for the belt.
        let [low, back] = [high - 0.30, ends[1] - 0.15];
        crate_of(
            part,
            [-0.36, low, back - 1.1],
            [0.36, high + 0.25, back],
            0.03,
        );
        for n in 0..6 {
            let z = back - 0.98 + count(n) * 0.17;
            crate_of(
                part,
                [-0.40, low + 0.05, z],
                [0.40, high + 0.16, z + 0.035],
                0.0,
            );
        }
        crate_of(
            part,
            [-0.22, low - 0.09, back - 0.95],
            [0.22, low + 0.01, back - 0.25],
            0.03,
        );
        part.lathe(
            [0.0, high - 0.05, back + 0.06],
            &along,
            &[
                [0.0, -0.05],
                [0.16, -0.05],
                [0.13, 0.0],
                [0.16, 0.05],
                [0.0, 0.05],
            ],
            14,
        );
        // Two bottles of air beside a rail.
        for z in [-0.6_f32, 0.25] {
            let bottle = [
                [0.0, -0.36],
                [0.07, -0.33],
                [0.10, -0.26],
                [0.10, 0.26],
                [0.07, 0.33],
                [0.0, 0.36],
            ];
            part.lathe([-0.72, high - 0.02, z], &along, &bottle, 10);
        }
    });
    b.on(look::enamel(b.state), look::TEAL, |part| {
        let tank = [
            [0.0, -0.78],
            [0.19, -0.76],
            [0.23, -0.70],
            [0.23, 0.70],
            [0.19, 0.76],
            [0.0, 0.78],
        ];
        part.lathe([0.78, high - 0.02, -0.2], &along, &tank, 14);
    });
    b.on(look::rust(), [255, 226, 190], |part| {
        for z in [-0.66_f32, 0.26] {
            // The straps of the tank.
            let strap = [[0.236, -0.03], [0.244, -0.03], [0.244, 0.03], [0.236, 0.03]];
            part.lathe([0.78, high - 0.02, z], &along, &strap, 14);
        }
        let pipe = [
            [-0.3, high - 0.18, ends[1] - 0.9],
            [-0.62, high - 0.12, ends[1] - 1.1],
            [-0.66, high - 0.12, axles[1] - 0.8],
            [-0.66, high - 0.12, 0.9],
            [-1.08, high - 0.14, 0.75],
        ];
        part.tube(&pipe.map(|at| (at, 0.038)), 8);
        let pot = [
            [0.0, -0.44],
            [0.09, -0.43],
            [0.125, -0.38],
            [0.125, 0.38],
            [0.09, 0.43],
            [0.0, 0.44],
        ];
        part.lathe([-0.66, high - 0.12, axles[1] - 1.15], &along, &pot, 12);
    });
}

/// What is a thing of its own in a coach: a seat on which one can sit, and the lamp that still has light.
pub(super) fn pieces(state: State) -> Vec<Piece> {
    let name = |piece| Name::new("retro", piece, state);
    let mut chair = Build::new("coach_seat_1", state);
    seat(&mut chair, [0.0; 3], 0.86, [0.0; 3], look::CORAL);
    chair.dirt_of_the_open();
    let mut lamp = Build::new("coach_light", state);
    lamp.on(look::steel(), WHITE, |part| {
        part.lathe(
            [0.0; 3],
            &turn(0.0, 0.0, 0.0),
            &[[0.10, -0.03], [0.125, -0.02], [0.12, 0.02], [0.0, 0.03]],
            12,
        );
    });
    let (surface, tint) = if state < State::Broken {
        (look::glow(look::WARM), WHITE)
    } else {
        (look::enamel(state), [186, 176, 168])
    };
    lamp.on(surface, tint, |part| {
        part.lathe(
            [0.0; 3],
            &turn(0.0, 0.0, 0.0),
            &[[0.0, -0.075], [0.06, -0.065], [0.10, -0.03]],
            12,
        );
    });
    vec![
        chair.into_piece(Piece {
            kind: Kind::Seat,
            solid: vec![crate::form::solid([-0.43, 0.0, -0.25], [0.43, 0.46, 0.3])],
            ..Piece::new(name("coach_seat_1"))
        }),
        lamp.into_piece(Piece {
            kind: look::lamp(state, look::WARM, 5.0),
            ..Piece::new(name("coach_light"))
        }),
        cells(state),
    ]
}

/// A letter that is painted on, or so thin that nobody sees its edges: only its front, so far before the plane.
pub(super) fn inked(part: &mut Part, plane: &Plane, stroke: &Stroke, wide: f32, front: f32) {
    let x = wide / 2.0;
    band(part, plane, &stroke.steps(), &[[x, front], [-x, front]]);
}

/// A star with so many points.
pub(super) fn spikes(middle: Flat, [far, near]: Flat, points: usize) -> Vec<Flat> {
    (0..points * 2)
        .map(|n| {
            let [sine, cosine] = sine_and_cosine(count(n) * PI / count(points));
            let long = if n % 2 == 0 { far } else { near };
            [middle[0] + sine * long, middle[1] + cosine * long]
        })
        .collect()
}

/// Two cells of a car in a box, which somebody brought into the coach, and a wire from there to the lamp. It stands on a seat of
/// the last bench, and `LAMP` is the way from there to the lamp.
fn cells(state: State) -> Piece {
    let mut b = Build::new("coach_cells_1", state);
    b.on(look::enamel(state), [150, 118, 84], |part| {
        crate_of(part, [-0.21, 0.0, -0.13], [0.21, 0.018, 0.13], 0.0);
        for z in [-0.13, 0.115] {
            crate_of(part, [-0.21, 0.018, z], [0.21, 0.12, z + 0.015], 0.0);
        }
        for x in [-0.21, 0.195] {
            crate_of(part, [x, 0.018, -0.115], [x + 0.015, 0.12, 0.115], 0.0);
        }
    });
    b.on(look::rubber(), [214, 208, 200], |part| {
        for x in [-0.185, 0.01] {
            crate_of(part, [x, 0.018, -0.10], [x + 0.175, 0.20, 0.10], 0.008);
            for n in 0..3 {
                let z = -0.055 + count(n) * 0.055;
                let cap = [[0.0, 0.012], [0.014, 0.010], [0.016, 0.0]];
                part.lathe([x + 0.0875, 0.20, z], &turn(0.0, 0.0, 0.0), &cap, 8);
            }
        }
        // The wire goes up behind the rack, along the ceiling, and hangs a little on its way.
        let [x, y, z] = LAMP;
        let wire = [
            [0.15, 0.225, 0.06],
            [0.10, 0.34, 0.16],
            [-0.20, y * 0.45, 0.24],
            [-0.24, y * 0.86, 0.10],
            [x * 0.4, y - 0.09, z * 0.5],
            [x, y + 0.02, z],
        ];
        let wire = crate::tools::curve(&wire, 16);
        part.tube(&wire.iter().map(|at| (*at, 0.006)).collect::<Vec<_>>(), 5);
    });
    b.on(look::steel(), WHITE, |part| {
        for x in [-0.15, -0.03, 0.045, 0.15] {
            crate_of(
                part,
                [x - 0.012, 0.20, 0.048],
                [x + 0.012, 0.23, 0.072],
                0.003,
            );
        }
        crate_of(part, [-0.04, 0.226, 0.054], [0.055, 0.234, 0.066], 0.0);
    });
    let solid = crate::form::solid([-0.21, 0.0, -0.13], [0.21, 0.22, 0.13]);
    b.into_piece(Piece {
        solid: vec![solid],
        ..Piece::new(Name::new("retro", "coach_cells_1", state))
    })
}
