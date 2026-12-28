// SPDX-License-Identifier: GPL-3.0-only

//! The cars of tomorrow, which nobody got: one with tall fins under a bubble of glass, one with wings and a machine under its hood
//! that nobody can explain, and one that floated over the road on two fans until it no longer did.
//!
//! A car looks to the north with its middle at 0, 0.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use super::gear::{button, eye, round_wheel};
use super::hull::{Dent, behind, dented, framed, laid, painted, rounded};
use super::look;
use crate::form::{
    Build, Flat, Point, Tint, UP, WHITE, between, cloud, count, crate_of, face, places, plus, solid,
};
use crate::kit::{Frame, Name, Part, Piece, Socket, State, sine_and_cosine};
use crate::tools::{Edge, Tools, outside, part, star, turn};
use crate::write::Turn;

/// One place along a body: how far to the south, half of its width, the height of its foot, of its widest line and of its top.
type Station = [f32; 5];

/// A body that goes softly through its stations.
#[derive(Debug, Clone, Copy)]
struct Shape {
    stations: &'static [Station],
    /// How much of a box its upper half is, from 0 to 1.
    full: f32,
}

impl Shape {
    /// The numbers of the body so far along it, from 0 to 1.
    fn station(&self, along: f32) -> Station {
        let last = self.stations.len() - 1;
        let place = along.clamp(0.0, 1.0) * count(last);
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a small count"
        )]
        let n = (place as usize).min(last - 1);
        let t = place - count(n);
        let four = [n.saturating_sub(1), n, n + 1, (n + 2).min(last)].map(|n| self.stations[n]);
        [0, 1, 2, 3, 4].map(|k| {
            let [a, b, c, d] = four.map(|station| station[k]);
            // The slope of each end is held, so that nothing swings past what is drawn.
            let slope = |a: f32, b: f32, c: f32| {
                if (b - a) * (c - b) <= 0.0 {
                    0.0
                } else {
                    (c - a) * 0.5
                }
            };
            let [from, to] = [slope(a, b, c), slope(b, c, d)];
            let [t2, t3] = [t * t, t * t * t];
            b * (2.0 * t3 - 3.0 * t2 + 1.0)
                + from * (t3 - 2.0 * t2 + t)
                + c * (3.0 * t2 - 2.0 * t3)
                + to * (t3 - t2)
        })
    }

    /// A point of the body: so far along it, and from 0 at the foot of its east side over the top to 1 at that of its west side.
    fn at(&self, along: f32, around: f32) -> Point {
        let [z, wide, foot, middle, top] = self.station(along);
        let side = if around < 0.5 { 1.0 } else { -1.0 };
        let up = 1.0 - (2.0 * around - 1.0).abs();
        let [x, y] = if up < 0.3 {
            let t = up / 0.3;
            // Below its widest line it goes in again.
            [
                wide * (0.90 + 0.10 * (t * (2.0 - t))),
                between(foot, middle, t),
            ]
        } else {
            let [sine, cosine] = sine_and_cosine((up - 0.3) / 0.7 * FRAC_PI_2);
            let flat = |n: f32| between(n, n.max(0.0).sqrt(), self.full);
            [
                wide * flat(cosine),
                middle + (top - middle) * between(sine, flat(sine), 0.5),
            ]
        };
        [side * x, y, z]
    }

    fn sheet(&self, part: &mut Part, cells: [usize; 2]) {
        part.sheet(cells, |along, around| self.at(along, around));
    }

    /// Where the top is at a place, between two stations.
    fn along_of(&self, z: f32) -> f32 {
        let mut low = 0.0;
        let mut high = 1.0;
        for _ in 0..20 {
            let middle = f32::midpoint(low, high);
            if self.station(middle)[0] < z {
                low = middle;
            } else {
                high = middle;
            }
        }
        low
    }

    /// The height of the top in the middle at a place.
    fn top(&self, z: f32) -> f32 {
        self.station(self.along_of(z))[4]
    }

    /// The point of the east side at a height in parts, as in `at`, for a place.
    fn side(&self, z: f32, around: f32) -> Point {
        self.at(self.along_of(z), around)
    }
}

/// Everything of the cars, in a state.
pub(super) fn pieces(state: State) -> Vec<Piece> {
    vec![
        comet(state),
        arrow(state),
        glider(state),
        tail_light(state),
        engine_light(state),
    ]
}

fn upright() -> Turn {
    turn(0.0, 0.0, 0.0)
}

/// What a lathe makes looks to the south after this turn.
fn astern() -> Turn {
    turn(FRAC_PI_2, 0.0, 0.0)
}

fn oval([x, z]: Flat, [wide, long]: Flat, at: Point) -> f32 {
    if at[1] < 0.5 {
        return 1.0;
    }
    let [a, b] = [(at[0] - x) / wide, (at[2] - z) / long];
    ((a * a + b * b).sqrt() - 1.0) * wide
}

/// The holes of the wheels: at these places, so high and so wide.
fn arches(places: &[f32], wide: f32) -> impl Fn(Point) -> f32 {
    move |[x, y, z]: Point| {
        if x.abs() < 0.3 {
            return 1.0;
        }
        let far = |at: &f32| ((z - at) * (z - at) + (y - 0.32) * (y - 0.32)).sqrt() - wide;
        places.iter().map(far).fold(1.0, f32::min)
    }
}

/// The tub in which one sits: its wall down from the edge of the hole, its floor, and seats.
fn tub(
    b: &mut Build,
    [x, z]: Flat,
    [wide, long]: Flat,
    [high, low]: Flat,
    rows: &[f32],
    tint: Tint,
) {
    let rim = |far: f32, y: f32| -> Vec<Point> {
        places(0.0, TAU, 18)
            .map(|angle| {
                let [sine, cosine] = sine_and_cosine(angle);
                [x + wide * far * cosine, y, z + long * far * sine]
            })
            .collect()
    };
    let burnt = b.is(State::Ruined);
    let [surface, floor] = if burnt {
        [look::rust(); 2]
    } else {
        [look::enamel(b.state), look::cloth()]
    };
    b.on(surface, look::DARK, |part| {
        part.net(
            &[rim(0.93, low), rim(1.0, low + 0.08), rim(1.02, high)],
            0.4,
        );
    });
    b.on(floor, [92, 84, 78], |part| {
        let mut ground = rim(0.96, low + 0.01);
        ground.pop();
        face(part, &ground, UP);
    });
    for z in rows {
        super::gear::seat(b, [x, low - 0.08, *z], wide * 1.55, [0.12, 0.0, 0.0], tint);
    }
}

/// A dome of glass with its foot at this place. `gone` is how much of it is out.
fn bubble(b: &mut Build, middle: Point, half: Point, gone: f32) {
    let shape = |around: f32, up: f32| -> Point {
        let [sine, cosine] = sine_and_cosine(around);
        let [rise, flat] = sine_and_cosine(up);
        plus(
            middle,
            [
                half[0] * flat * cosine,
                half[1] * rise,
                half[2] * flat * sine,
            ],
            1.0,
        )
    };
    let mut glass = part(look::glass(b.state));
    glass.sheet([20, 7], |a, c| shape(a * TAU, c * FRAC_PI_2 * 0.99));
    if gone > 0.0 {
        let teeth: Vec<f32> = (0..17).map(|_| b.dice.from(0.45, 1.0)).collect();
        let side = b.dice.from(-0.3, 0.3);
        glass = glass
            .cut(
                |at| {
                    // A hole that is seen from above and before.
                    let [x, _, z] = plus(at, middle, -1.0);
                    star([x / half[0] - side, z / half[2] + 0.35], &teeth, gone) * half[0]
                },
                0.0,
            )
            .0;
    }
    if !glass.triangles.is_empty() {
        glass.backs(0, 0.006);
        laid(b, &glass, look::glass(b.state), WHITE);
    }
    b.on(look::steel(), WHITE, |part| {
        let ring: Vec<(Point, f32)> = places(0.0, TAU, 20)
            .map(|angle| (shape(angle, 0.0), 0.024))
            .collect();
        part.tube(&ring, 4);
        // One bow over the middle, on which it opened.
        if gone < 0.9 {
            let bow: Vec<(Point, f32)> = places(0.0, PI, 10)
                .map(|up| {
                    let at = shape(0.0, up);
                    (plus(at, plus(at, middle, -1.0), 0.012), 0.013)
                })
                .collect();
            part.tube(&bow, 4);
        }
    });
}

/// A line of steel along both sides of a body, at a height in parts, from one place to another.
fn spear(b: &mut Build, shape: &Shape, [from, to]: Flat, [first, last]: Flat, wide: f32) {
    b.on(look::steel(), WHITE, |part| {
        for west in [false, true] {
            let steps = 12;
            let line: Vec<(Point, f32)> = places(0.0, 1.0, steps)
                .map(|t| {
                    let around = between(first, last, t);
                    let [x, y, z] = shape.side(between(from, to, t), around);
                    let thin = (4.0 * t * (1.0 - t)).min(1.0).sqrt().max(0.15);
                    ([if west { -x } else { x }, y, z], wide * thin)
                })
                .collect();
            part.tube(&line, 4);
        }
    });
}

/// A fin on both sides: an outline to the south and up, so far from the middle, leaning out.
fn fins(b: &mut Build, outline: &[Flat], [out, high]: Flat, lean: f32, tint: Tint) {
    for (n, side) in [-1.0_f32, 1.0].into_iter().enumerate() {
        let mut fin = part(look::enamel(b.state));
        fin.slab(outline, 0.075, 0.022);
        fin.moved(0, [0.0375, 0.0, 0.0], &turn(0.0, -FRAC_PI_2, 0.0));
        let to = [side * out, high, 0.0];
        fin.moved(0, to, &turn(0.0, 0.0, -side * lean));
        painted(b, fin, tint, 221 + u32::try_from(n).unwrap_or(0) * 7);
    }
}

fn wheels(b: &mut Build, places: Flat, wide: f32) {
    for (n, (x, z)) in [
        (-wide, places[0]),
        (wide, places[0]),
        (-wide, places[1]),
        (wide, places[1]),
    ]
    .into_iter()
    .enumerate()
    {
        if n == 1 && b.is(State::Ruined) {
            continue;
        }
        let flat = b.gone([0.0, 0.8, 0.9, 1.0]);
        let size = 0.66;
        let high = if flat {
            super::gear::FLAT
        } else {
            super::gear::TYRE
        } * size;
        round_wheel(b, [x, high, z], x < 0.0, flat, size);
    }
}

/// Those of the edges that go around this outline as seen from above.
fn edges_of(edges: &[Edge], outline: &[Flat]) -> Vec<Edge> {
    let near = |edge: &&Edge| {
        let [x, y, z] = edge[0].0;
        y > 0.5 && outside(outline, [x, z]).abs() < 0.03
    };
    edges.iter().filter(near).copied().collect()
}

/// A lid or a door that was cut out of a body: it is moved about the place of its hinge.
fn swung(mut lid: Part, hinge: Point, by: &Turn) -> Part {
    lid.moved(0, hinge.map(|n| -n), &upright());
    lid.moved(0, hinge, by);
    lid
}

const COMET: Shape = Shape {
    full: 0.45,
    stations: &[
        [-2.62, 0.20, 0.50, 0.58, 0.66],
        [-2.58, 0.46, 0.40, 0.57, 0.72],
        [-2.42, 0.72, 0.33, 0.58, 0.79],
        [-2.05, 0.88, 0.27, 0.60, 0.86],
        [-1.45, 0.95, 0.24, 0.62, 0.92],
        [-0.70, 0.98, 0.23, 0.64, 0.97],
        [0.20, 0.985, 0.23, 0.66, 1.00],
        [1.10, 0.97, 0.25, 0.67, 1.00],
        [1.85, 0.92, 0.29, 0.67, 0.96],
        [2.40, 0.82, 0.37, 0.65, 0.88],
        [2.66, 0.66, 0.45, 0.63, 0.80],
        [2.70, 0.30, 0.52, 0.63, 0.74],
    ],
};

/// The one with the tall fins.
fn comet(state: State) -> Piece {
    let name = "car_comet_5";
    let mut b = Build::new(name, state);
    let shape = COMET;
    let [seat, size] = [[0.0, 0.22], [0.66, 1.14]];
    let hole = |at: Point| oval(seat, size, at);
    let wheel_at = [-1.68, 1.62];
    let mut body = part(look::enamel(state));
    shape.sheet(&mut body, [36, 20]);
    // The rear wheels are behind the steel.
    let arch = arches(&wheel_at[..1], 0.40);
    let (body, _) = body.cut(|at| hole(at).min(arch(at)), 0.04);
    // Cream below a line that falls to the tail, and coral above it.
    let line = |[_, y, z]: Point| y - (0.60 - 0.05 * z);
    let upper = body.cut(line, 0.0).0;
    let lower = body.cut(|at| -line(at), 0.0).0;
    painted(&mut b, upper, look::CORAL, 231);
    painted(&mut b, lower, look::CREAM, 233);
    let mut coarse = part(look::rust());
    shape.sheet(&mut coarse, [14, 8]);
    let coarse = coarse.cut(|at| hole(at).min(arch(at)), 0.0).0;
    laid(&mut b, &behind(&coarse, 0.03), look::rust(), [96, 88, 82]);
    under(&mut b, &shape);
    tub(
        &mut b,
        seat,
        size,
        [shape.top(0.2) - 0.01, 0.30],
        &[-0.10, 0.82],
        look::TEAL,
    );
    helm(&mut b, [-0.28, 0.86, -0.66]);
    let gone = b.by([0.0, 0.32, 0.75, 1.3]);
    bubble(&mut b, [0.0, 0.945, 0.22], [0.70, 0.56, 1.18], gone);
    fins(
        &mut b,
        &[
            [0.55, 0.0],
            [1.30, 0.13],
            [2.10, 0.42],
            [2.78, 0.74],
            [2.98, 0.73],
            [2.90, 0.42],
            [2.72, 0.0],
        ],
        [0.74, 0.80],
        0.16,
        look::CORAL,
    );
    spear(&mut b, &shape, [-2.45, 2.55], [0.19, 0.16], 0.018);
    spear(&mut b, &shape, [-0.2, 2.5], [0.115, 0.10], 0.013);
    for side in [-1.0_f32, 1.0] {
        eye(&mut b, [side * 0.57, 0.62, -2.56], -side * 0.36, 0.115);
        for y in [1.17, 1.30, 1.43] {
            let out = 0.74 + (y - 0.80) * 0.16;
            button(
                &mut b,
                [side * out, y, 2.86 + (y - 1.17) * 0.22],
                [0.0, PI, 0.0],
                0.036,
                look::RED,
            );
        }
        // Three slots like gills behind the front wheel.
        b.on(look::steel(), WHITE, |part| {
            for n in 0..3 {
                let z = -1.05 + count(n) * 0.13;
                let [low, up] = [shape.side(z, 0.10), shape.side(z, 0.145)]
                    .map(|[x, y, z]| [side * (x + 0.004), y, z]);
                part.tube(&[(low, 0.014), (up, 0.014)], 5);
            }
        });
    }
    b.on(look::steel(), WHITE, |part| {
        // The nose is a cone in a ring, and bumpers like wings begin there.
        part.lathe(
            [0.0, 0.585, -2.60],
            &turn(-FRAC_PI_2, 0.0, 0.0),
            &[
                [0.26, -0.03],
                [0.25, 0.03],
                [0.17, 0.04],
                [0.13, 0.03],
                [0.11, 0.10],
                [0.05, 0.24],
                [0.0, 0.30],
            ],
            20,
        );
        for side in [-1.0_f32, 1.0] {
            let path = [
                [0.22, 0.44, -2.66],
                [0.55, 0.40, -2.62],
                [0.86, 0.42, -2.34],
                [0.99, 0.45, -1.98],
            ]
            .map(|[x, y, z]| [side * x, y, z]);
            let line = crate::tools::curve(&path, 5);
            let all = count(line.len() - 1);
            let line: Vec<(Point, f32)> = line
                .iter()
                .enumerate()
                .map(|(n, at)| (*at, between(0.045, 0.012, count(n) / all)))
                .collect();
            part.tube(&line, 6);
            let path = [[0.30, 0.46, 2.76], [0.66, 0.43, 2.72], [0.92, 0.45, 2.36]]
                .map(|[x, y, z]| [side * x, y, z]);
            part.tube(
                &crate::tools::curve(&path, 5)
                    .iter()
                    .map(|at| (*at, 0.032))
                    .collect::<Vec<_>>(),
                5,
            );
        }
    });
    nozzle(&mut b, [0.0, 0.63, 2.68], 0.215);
    wheels(&mut b, wheel_at, 0.80);
    // The plates over the rear wheels end above the ground, and the wheels are seen below them.
    dented(&mut b, dents(state));
    b.dirt_of_the_open();
    finish(
        b,
        name,
        &shape,
        look::CORAL,
        vec![
            solid([-0.95, 0.22, -2.6], [0.95, 0.95, 2.75]),
            solid([-0.62, 0.95, -0.8], [0.62, 1.45, 1.25]),
        ],
        vec![Socket {
            name: "lamp",
            at: Frame::at(0.0, 0.63, 2.74),
        }],
    )
}

fn dents(state: State) -> &'static [Dent] {
    match state {
        State::Kept => &[],
        State::Worn => &[([0.95, 0.6, -0.4], 0.5, [-0.05, 0.0, 0.0])],
        State::Broken => &[
            ([-0.8, 0.7, -2.2], 0.9, [0.16, -0.05, 0.16]),
            ([0.95, 0.7, 1.4], 0.7, [-0.10, 0.0, 0.0]),
        ],
        State::Ruined => &[
            ([0.2, 1.0, -1.7], 1.3, [0.0, -0.20, 0.0]),
            ([-0.9, 0.7, 0.4], 0.9, [0.15, -0.04, 0.0]),
        ],
    }
}

/// What closes a body below.
fn under(b: &mut Build, shape: &Shape) {
    b.on(look::rust(), [84, 78, 74], |part| {
        part.sheet([14, 1], |along, across| {
            let [z, wide, foot, ..] = shape.station(along);
            [(2.0 * across - 1.0) * wide * 0.90, foot + 0.02, z]
        });
    });
}

/// Half of a wheel on a post, and a board with three round dials.
fn helm(b: &mut Build, at: Point) {
    b.on(look::steel(), WHITE, |part| {
        let ring: Vec<(Point, f32)> = places(0.0, PI, 8)
            .map(|angle| {
                let [sine, cosine] = sine_and_cosine(angle);
                (
                    plus(
                        at,
                        [0.15 * cosine, 0.09 * sine - 0.05, 0.16 - 0.05 * sine],
                        1.0,
                    ),
                    0.011,
                )
            })
            .collect();
        part.tube(&ring, 4);
        part.tube(
            &[
                (plus(at, [0.0, -0.08, -0.12], 1.0), 0.02),
                (plus(at, [0.0, -0.05, 0.16], 1.0), 0.016),
            ],
            6,
        );
        part.tube(
            &[
                (plus(at, [-0.15, -0.05, 0.16], 1.0), 0.012),
                (plus(at, [0.15, -0.05, 0.16], 1.0), 0.012),
            ],
            6,
        );
    });
    b.on(look::enamel(State::Kept), look::CREAM, |part| {
        for x in [0.20_f32, 0.32, 0.44] {
            part.lathe(
                plus(at, [x, 0.0, -0.10], 1.0),
                &astern(),
                &[[0.05, 0.0], [0.045, 0.02], [0.0, 0.02]],
                9,
            );
        }
    });
}

/// The end of a rocket: rings, one in another, and deep in them the place of the light.
fn nozzle(b: &mut Build, at: Point, size: f32) {
    b.on(look::steel(), WHITE, |part| {
        let bell = [
            [1.10, -0.55],
            [1.02, 0.10],
            [1.16, 0.62],
            [1.05, 0.66],
            [0.86, 0.12],
            [0.80, 0.02],
            [0.0, 0.0],
        ];
        part.lathe(at, &astern(), &bell.map(|at| at.map(|n| n * size)), 16);
        let ring: Vec<(Point, f32)> = places(0.0, TAU, 14)
            .map(|angle| {
                let [sine, cosine] = sine_and_cosine(angle);
                (
                    plus(
                        at,
                        [size * 0.5 * cosine, size * 0.5 * sine, size * 0.34],
                        1.0,
                    ),
                    size * 0.05,
                )
            })
            .collect();
        part.tube(&ring, 4);
        for n in 0..3 {
            let [sine, cosine] = sine_and_cosine(count(n) * TAU / 3.0 + 0.4);
            part.tube(
                &[([0.0, 0.0], 0.34), ([0.9 * cosine, 0.9 * sine], 0.30)].map(
                    |([x, y], z): (Flat, f32)| {
                        (plus(at, [size * x, size * y, size * z], 1.0), size * 0.035)
                    },
                ),
                4,
            );
        }
    });
}

/// The disc of light in the nozzle.
fn tail_light(state: State) -> Piece {
    let mut b = Build::new("car_tail_light", state);
    let (surface, tint) = lit(state, look::ROSE);
    b.on(surface, tint, |part| {
        part.lathe(
            [0.0; 3],
            &astern(),
            &[
                [0.165, 0.0],
                [0.15, 0.015],
                [0.09, 0.012],
                [0.085, 0.004],
                [0.0, 0.02],
            ],
            14,
        );
    });
    b.into_piece(Piece {
        kind: look::lamp(state, look::ROSE, 5.5),
        ..Piece::new(Name::new("retro", "car_tail_light", state))
    })
}

fn lit(state: State, colour: [u8; 3]) -> (crate::kit::Surface, Tint) {
    if state < State::Broken {
        (look::glow(colour), WHITE)
    } else {
        (look::enamel(state), [186, 176, 168])
    }
}

fn finish(
    b: Build,
    name: &str,
    shape: &Shape,
    tint: Tint,
    solid: Vec<crate::kit::Solid>,
    sockets: Vec<Socket>,
) -> Piece {
    let state = b.state;
    let mut far = Build::new("far", state);
    far.on(look::enamel(state), tint, |part| shape.sheet(part, [9, 8]));
    b.into_piece(Piece {
        far: far.into_parts(),
        solid,
        sockets,
        ..Piece::new(Name::new("retro", name, state))
    })
}

const ARROW: Shape = Shape {
    full: 0.62,
    stations: &[
        [-2.50, 0.62, 0.34, 0.50, 0.68],
        [-2.44, 0.68, 0.31, 0.52, 0.74],
        [-2.10, 0.82, 0.26, 0.56, 0.84],
        [-1.40, 0.95, 0.23, 0.60, 0.92],
        [-0.60, 1.00, 0.22, 0.62, 0.94],
        [0.30, 0.94, 0.22, 0.62, 0.93],
        [1.10, 0.96, 0.24, 0.63, 0.92],
        [1.80, 1.02, 0.28, 0.64, 0.86],
        [2.35, 1.00, 0.36, 0.62, 0.76],
        [2.62, 0.92, 0.42, 0.58, 0.68],
    ],
};

/// Where the hood of the arrow opens, from its nose to its hinge.
const HOOD: [Flat; 2] = [[-0.52, -2.20], [0.52, -0.98]];

/// The one with the wings. Its hood stands open, and what is below it is no engine that anybody knows.
fn arrow(state: State) -> Piece {
    let name = "car_arrow_5";
    let mut b = Build::new(name, state);
    let shape = ARROW;
    let seats: [Flat; 2] = [[-0.42, 0.26], [0.42, 0.26]];
    let size = [0.35, 0.62];
    let hood = rounded(
        &[
            HOOD[0],
            [HOOD[1][0], HOOD[0][1]],
            HOOD[1],
            [HOOD[0][0], HOOD[1][1]],
        ],
        0.16,
    );
    let lid = |[x, y, z]: Point| if y < 0.5 { 1.0 } else { outside(&hood, [x, z]) };
    let hole = |at: Point| {
        seats
            .iter()
            .map(|seat| oval(*seat, size, at))
            .fold(1.0, f32::min)
    };
    let wheel_at = [-1.62, 1.55];
    let arch = arches(&wheel_at, 0.40);
    let mut all = part(look::enamel(state));
    shape.sheet(&mut all, [38, 22]);
    let (body, edges) = all.cut(|at| hole(at).min(arch(at)).min(lid(at)), 0.04);
    painted(&mut b, body, look::TEAL, 241);
    framed(&mut b, &edges_of(&edges, &hood), 0.016);
    // The hood itself, on its hinge at the pane, or somewhere else.
    let open = b.by([0.0, 0.95, 0.72, 0.0]);
    if !b.is(State::Ruined) {
        let mut panel = all.cut(|at| -lid(at) - 0.004, 0.0).0;
        panel.backs(0, 0.02);
        let hinge = [0.0, shape.top(HOOD[1][1]), HOOD[1][1]];
        let lean = if b.is(State::Broken) { 0.12 } else { 0.0 };
        let panel = swung(panel, hinge, &turn(open, 0.0, lean));
        painted(&mut b, panel, look::TEAL, 243);
        if open > 0.0 {
            b.on(look::steel(), WHITE, |part| {
                let [sine, cosine] = sine_and_cosine(open);
                let end = plus(hinge, [0.40, 0.8 * sine, -0.8 * cosine], 1.0);
                part.tube(&[([0.46, 0.80, -1.75], 0.010), (end, 0.010)], 5);
            });
        }
    }
    let mut coarse = part(look::rust());
    shape.sheet(&mut coarse, [14, 10]);
    let coarse = coarse.cut(|at| hole(at).min(arch(at)).min(lid(at)), 0.0).0;
    laid(&mut b, &behind(&coarse, 0.03), look::rust(), [96, 88, 82]);
    under(&mut b, &shape);
    engine(&mut b, [0.0, 0.62, -1.58]);
    for (n, seat) in seats.into_iter().enumerate() {
        tub(
            &mut b,
            seat,
            size,
            [shape.top(0.26) - 0.03, 0.30],
            &[0.42],
            look::CORAL,
        );
        let gone = b.by([0.0, [0.0, 0.5][n], [1.3, 0.6][n], 1.3]);
        bubble(&mut b, [seat[0], 0.89, seat[1]], [0.38, 0.42, 0.66], gone);
    }
    helm(&mut b, [-0.42, 0.80, -0.22]);
    // Wings that lie rather than stand, each with a pod of light at its end.
    fins(
        &mut b,
        &[
            [0.70, 0.0],
            [1.60, 0.12],
            [2.55, 0.50],
            [2.95, 0.60],
            [3.02, 0.46],
            [2.62, 0.0],
        ],
        [0.78, 0.76],
        0.95,
        look::TEAL,
    );
    for side in [-1.0_f32, 1.0] {
        let end = [side * (0.78 + 0.52 * 0.82), 0.76 + 0.52 * 0.58, 2.62];
        let mut pod = part(look::enamel(state));
        pod.lathe(
            end,
            &astern(),
            &[
                [0.0, -0.72],
                [0.035, -0.55],
                [0.075, -0.2],
                [0.09, 0.15],
                [0.085, 0.36],
                [0.06, 0.37],
            ],
            10,
        );
        painted(&mut b, pod, look::CREAM, 247);
        button(
            &mut b,
            plus(end, [0.0, 0.0, 0.34], 1.0),
            [0.0, PI, 0.0],
            0.062,
            look::RED,
        );
        eye(&mut b, [side * 0.74, 0.66, -2.28], -side * 0.30, 0.088);
        b.on(look::steel(), WHITE, |part| {
            let blade = [
                [0.30, 0.40, -2.62],
                [0.70, 0.37, -2.56],
                [0.98, 0.40, -2.16],
                [1.04, 0.44, -1.96],
            ]
            .map(|[x, y, z]| [side * x, y, z]);
            part.tube(
                &crate::tools::curve(&blade, 5)
                    .iter()
                    .map(|at| (*at, 0.036))
                    .collect::<Vec<_>>(),
                5,
            );
        });
    }
    spear(&mut b, &shape, [-2.3, 2.5], [0.15, 0.15], 0.020);
    spear(&mut b, &shape, [-2.1, 1.3], [0.20, 0.17], 0.012);
    b.on(look::enamel(State::Kept), look::BLACK, |part| {
        for (z, out) in [(-2.44, -1.0_f32), (2.56, 1.0)] {
            let along = shape.along_of(z);
            let [_, _, foot, ..] = shape.station(along);
            let mut line: Vec<Point> = places(0.0, 1.0, 20)
                .map(|around| shape.at(along, around))
                .map(|[x, y, z]| [x * 0.97, foot + (y - foot) * 0.97, z])
                .collect();
            if out > 0.0 {
                line.reverse();
            }
            face(part, &line, [0.0, 0.0, out]);
        }
    });
    b.on(look::steel(), WHITE, |part| {
        // The mouth: a ring, and a bar with a star in it.
        for (z, wide) in [(-2.50, 0.032), (2.62, 0.024)] {
            let along = shape.along_of(z);
            let mut line: Vec<(Point, f32)> = places(0.0, 1.0, 18)
                .map(|around| (shape.at(along, around), wide))
                .collect();
            line.push(line[0]);
            part.tube(&line, 4);
        }
        for y in [0.44_f32, 0.52, 0.60] {
            let half = 0.60 - (y - 0.50).abs() * 0.8;
            part.tube(&[([-half, y, -2.47], 0.010), ([half, y, -2.47], 0.010)], 5);
        }
        let star: Vec<Point> = super::gear::spikes([0.0, 0.52], [0.15, 0.04], 4)
            .iter()
            .map(|[x, y]| [-*x, *y, -2.50])
            .collect();
        crate::form::fill(part, &star, crate::form::OUT);
        // The tail is one long grid.
        for n in 0..13 {
            let x = -0.72 + count(n) * 0.12;
            part.tube(&[([x, 0.45, 2.60], 0.009), ([x, 0.62, 2.60], 0.009)], 4);
        }
    });
    wheels(&mut b, wheel_at, 0.82);
    dented(
        &mut b,
        match state {
            State::Kept | State::Worn => &[],
            State::Broken => &[([1.0, 0.6, 0.2], 0.9, [-0.14, -0.03, 0.0])],
            State::Ruined => &[([-0.2, 0.9, 1.4], 1.4, [0.0, -0.2, 0.0])],
        },
    );
    b.dirt_of_the_open();
    finish(
        b,
        name,
        &shape,
        look::TEAL,
        vec![
            solid([-1.0, 0.22, -2.5], [1.0, 0.9, 2.7]),
            solid([-0.75, 0.9, -0.35], [0.75, 1.28, 0.85]),
        ],
        vec![Socket {
            name: "lamp",
            at: Frame::at(0.0, 0.62, -1.58),
        }],
    )
}

/// A machine that nobody can explain: a cage of three rings that stand in each other, six flasks with wire around their necks,
/// two horns that lead nowhere, and a dial with one word less than it needs.
fn engine(b: &mut Build, at: Point) {
    let brass: Tint = [222, 176, 96];
    b.on(look::enamel(b.state), look::DARK, |part| {
        crate_of(
            part,
            plus(at, [-0.50, -0.36, -0.58], 1.0),
            plus(at, [0.50, -0.24, 0.56], 1.0),
            0.02,
        );
    });
    b.on(look::steel(), brass, |part| {
        for (n, lean) in [
            turn(0.0, 0.0, 0.0),
            turn(FRAC_PI_2, 0.0, 0.3),
            turn(0.4, 0.0, FRAC_PI_2),
        ]
        .iter()
        .enumerate()
        {
            let wide = 0.24 - count(n) * 0.022;
            let ring: Vec<(Point, f32)> = places(0.0, TAU, 16)
                .map(|angle| {
                    let [sine, cosine] = sine_and_cosine(angle);
                    (
                        plus(at, lean.of([wide * cosine, 0.0, wide * sine]), 1.0),
                        0.013,
                    )
                })
                .collect();
            part.tube(&ring, 4);
        }
        part.lathe(
            plus(at, UP, -0.26),
            &upright(),
            &[[0.16, 0.0], [0.14, 0.02], [0.05, 0.04], [0.04, 0.10]],
            10,
        );
        for side in [-1.0_f32, 1.0] {
            // Horns.
            let line = crate::tools::curve(
                &[
                    [0.20, -0.18, 0.30],
                    [0.30, -0.02, 0.38],
                    [0.40, 0.10, 0.30],
                    [0.42, 0.17, 0.12],
                ]
                .map(|[x, y, z]| plus(at, [side * x, y, z], 1.0)),
                5,
            );
            let all = count(line.len() - 1);
            let line: Vec<(Point, f32)> = line
                .iter()
                .enumerate()
                .map(|(n, at)| {
                    (
                        *at,
                        between(0.016, 0.062, (count(n) / all) * (count(n) / all)),
                    )
                })
                .collect();
            part.tube(&line, 6);
        }
    });
    b.on(look::steel(), WHITE, |part| {
        for n in 0..6 {
            let side = if n % 2 == 0 { -1.0 } else { 1.0 };
            let foot = plus(at, [side * 0.36, -0.24, -0.46 + count(n / 2) * 0.21], 1.0);
            part.lathe(
                foot,
                &upright(),
                &[[0.055, 0.0], [0.05, 0.03], [0.03, 0.035]],
                10,
            );
            // A wire goes three times around each neck.
            let coil: Vec<(Point, f32)> = places(0.0, 3.0 * TAU, 15)
                .map(|angle| {
                    let [sine, cosine] = sine_and_cosine(angle);
                    (
                        plus(
                            foot,
                            [0.026 * cosine, 0.17 + angle * 0.0037, 0.026 * sine],
                            1.0,
                        ),
                        0.0045,
                    )
                })
                .collect();
            part.tube(&coil, 3);
            let top = plus(foot, UP, 0.25);
            let path = crate::tools::curve(
                &[
                    top,
                    plus(top, [-side * 0.06, 0.05, 0.0], 1.0),
                    plus(at, [side * 0.17, 0.12, -0.02 + count(n / 2) * 0.02], 1.0),
                ],
                4,
            );
            crate::tools::pipe(part, &path, 0.006, 4);
        }
    });
    b.on(look::glass(b.state), [170, 226, 210], |part| {
        for n in 0..6 {
            let side = if n % 2 == 0 { -1.0 } else { 1.0 };
            let foot = plus(at, [side * 0.36, -0.205, -0.46 + count(n / 2) * 0.21], 1.0);
            part.lathe(
                foot,
                &upright(),
                &[
                    [0.0, 0.0],
                    [0.05, 0.01],
                    [0.058, 0.06],
                    [0.045, 0.105],
                    [0.022, 0.13],
                    [0.02, 0.20],
                    [0.0, 0.205],
                ],
                9,
            );
        }
    });
    b.on(look::enamel(State::Kept), look::CREAM, |part| {
        part.lathe(
            plus(at, [0.0, -0.10, 0.50], 1.0),
            &turn(-0.6, 0.0, 0.0),
            &[[0.10, 0.0], [0.095, 0.02], [0.0, 0.02]],
            12,
        );
    });
    b.on(look::enamel(State::Kept), look::RED, |part| {
        part.block_turned(
            plus(at, [0.02, -0.076, 0.49], 1.0),
            [0.004, 0.002, 0.04],
            0.0,
            &turn(-0.6, 0.5, 0.0),
        );
    });
}

/// What is in the cage: a ball that still gives light, and nobody knows from what.
fn engine_light(state: State) -> Piece {
    let mut b = Build::new("car_engine_light", state);
    let (surface, tint) = lit(state, look::SEA);
    b.on(surface, tint, |part| {
        let ball: Vec<Flat> = places(-FRAC_PI_2, FRAC_PI_2, 9)
            .map(|up| {
                let [sine, cosine] = sine_and_cosine(up);
                [0.115 * cosine.max(0.0), 0.115 * sine]
            })
            .collect();
        part.lathe([0.0; 3], &upright(), &ball, 16);
    });
    b.into_piece(Piece {
        kind: look::lamp(state, look::SEA, 4.0),
        ..Piece::new(Name::new("retro", "car_engine_light", state))
    })
}

const GLIDER: Shape = Shape {
    full: 0.30,
    stations: &[
        [-2.30, 0.16, 0.20, 0.32, 0.42],
        [-2.22, 0.52, 0.18, 0.33, 0.50],
        [-1.95, 0.84, 0.17, 0.35, 0.60],
        [-1.45, 1.06, 0.16, 0.37, 0.70],
        [-0.70, 1.17, 0.16, 0.38, 0.78],
        [0.20, 1.20, 0.16, 0.38, 0.80],
        [1.00, 1.20, 0.16, 0.38, 0.76],
        [1.70, 1.10, 0.17, 0.37, 0.68],
        [2.15, 0.86, 0.18, 0.35, 0.58],
        [2.36, 0.48, 0.20, 0.33, 0.48],
        [2.42, 0.16, 0.22, 0.32, 0.42],
    ],
};

/// The one that floated. It lies on its belly, its skirt is torn, and one of its fans turns only when the wind blows.
fn glider(state: State) -> Piece {
    let name = "car_glider_5";
    let mut b = Build::new(name, state);
    let shape = GLIDER;
    let fans: [Flat; 2] = [[-0.60, 1.20], [0.60, 1.20]];
    let [seat, size] = [[0.0, -0.55], [0.55, 0.86]];
    let hole = |at: Point| {
        fans.iter()
            .map(|fan| oval(*fan, [0.40; 2], at))
            .fold(oval(seat, size, at), f32::min)
    };
    let mut body = part(look::enamel(state));
    shape.sheet(&mut body, [34, 22]);
    let (body, _) = body.cut(hole, 0.04);
    // Its back half has the colour of the fins.
    let line = |[x, _, z]: Point| 0.62 + x.abs() * 0.35 - z;
    let front = body.cut(line, 0.0).0;
    let back = body.cut(|at| -line(at), 0.0).0;
    painted(&mut b, front, look::CREAM, 251);
    painted(&mut b, back, look::RED, 253);
    tub(
        &mut b,
        seat,
        size,
        [shape.top(-0.5) - 0.02, 0.16],
        &[-0.42],
        look::BLUE,
    );
    helm(&mut b, [-0.24, 0.66, -1.14]);
    let gone = b.by([0.0, 0.42, 0.9, 1.3]);
    bubble(&mut b, [0.0, 0.735, -0.55], [0.59, 0.50, 0.90], gone);
    for (n, [x, z]) in fans.into_iter().enumerate() {
        let high = shape.side(z, 0.40)[1];
        let mut duct = part(look::enamel(state));
        duct.lathe(
            [x, high - 0.04, z],
            &upright(),
            &[
                [0.46, -0.03],
                [0.475, 0.03],
                [0.45, 0.075],
                [0.40, 0.06],
                [0.385, 0.0],
                [0.385, -0.42],
                [0.0, -0.42],
            ],
            18,
        );
        painted(&mut b, duct, look::CREAM, 257);
        let turned = if n == 0 { 0.3 } else { 1.1 };
        let stuck = if n == 1 && b.is(State::Broken) {
            0.35
        } else {
            0.0
        };
        b.put([x, high - 0.10, z], [stuck, turned, 0.0], |b| {
            b.on(look::steel(), WHITE, |part| {
                part.lathe(
                    [0.0; 3],
                    &upright(),
                    &[[0.09, -0.12], [0.09, 0.0], [0.07, 0.05], [0.0, 0.08]],
                    10,
                );
                for n in 0..7 {
                    if n == 2 && stuck > 0.0 {
                        continue;
                    }
                    let [sine, cosine] = sine_and_cosine(count(n) * TAU / 7.0);
                    // A blade: narrow and steep at its foot, wide and flat at its end.
                    let edge = |far: f32, half: f32, rise: f32| -> [Point; 2] {
                        [-1.0_f32, 1.0].map(|side| {
                            [
                                far * cosine - side * half * sine,
                                side * rise,
                                far * sine + side * half * cosine,
                            ]
                        })
                    };
                    let [[a, b], [c, d]] = [edge(0.08, 0.035, 0.045), edge(0.36, 0.085, 0.022)];
                    let first = part.triangles.len();
                    part.net(&[vec![a, c], vec![b, d]], 0.0);
                    part.backs(first, 0.005);
                }
            });
        });
        b.on(look::steel(), WHITE, |part| {
            // A guard of three bars.
            for k in 0..3 {
                let off = (count(k) - 1.0) * 0.2;
                let half = (0.44_f32 * 0.44 - off * off).sqrt();
                part.tube(
                    &[
                        ([x + off, high + 0.03, z - half], 0.009),
                        ([x + off, high + 0.045, z], 0.009),
                        ([x + off, high + 0.03, z + half], 0.009),
                    ],
                    5,
                );
            }
        });
    }
    // The skirt lies in folds around it, and where it is torn one sees into the dark.
    let torn = b.by([0.0, 0.05, 0.17, 0.5]);
    let around_it = |around: f32, out: f32, y: f32| -> Point {
        // Once around the foot: down the east side and back up the west side.
        let along = if around < 0.5 {
            around * 2.0
        } else {
            2.0 - around * 2.0
        };
        let [z, wide, ..] = shape.station(along);
        let side = if around < 0.5 { 1.0 } else { -1.0 };
        let ends = (2.0 * along - 1.0).abs();
        [
            side * (wide * 0.92 + out * (1.0 - ends * ends * ends)),
            y,
            z + if along < 0.5 { -out } else { out } * ends * ends * ends,
        ]
    };
    let mut skirt = part(look::rubber());
    skirt.sheet([48, 4], |around, up| {
        let fold = sine_and_cosine(around * TAU * 15.0)[0];
        let bulge = 4.0 * up * (1.0 - up);
        around_it(around, 0.03 + bulge * (0.13 + 0.035 * fold), up * 0.21)
    });
    let skirt = skirt
        .cut(
            |at| {
                if at[1] > 0.19 {
                    1.0
                } else {
                    cloud([at[0], at[1] * 0.5, at[2]], 0.5, 61) - torn - 0.12
                }
            },
            0.0,
        )
        .0;
    let mut skirt = skirt;
    skirt.backs(0, 0.012);
    laid(&mut b, &skirt, look::rubber(), WHITE);
    b.on(look::rust(), look::BLACK, |part| {
        part.sheet([12, 1], |along, across| {
            let [z, wide, foot, ..] = shape.station(along);
            [(2.0 * across - 1.0) * wide * 0.92, foot + 0.02, z]
        });
        for x in [-0.55_f32, 0.55] {
            crate_of(part, [x - 0.06, 0.0, -1.5], [x + 0.06, 0.19, 1.8], 0.01);
        }
    });
    b.on(look::steel(), WHITE, |part| {
        let band: Vec<(Point, f32)> = places(0.0, 1.0, 40)
            .map(|around| (around_it(around, 0.075, 0.205), 0.022))
            .collect();
        part.tube(&band, 4);
        part.lathe(
            [0.0, 0.335, -2.28],
            &turn(-FRAC_PI_2, 0.0, 0.0),
            &[[0.17, -0.03], [0.15, 0.04], [0.06, 0.10], [0.0, 0.115]],
            10,
        );
    });
    spear(&mut b, &shape, [-2.0, 2.0], [0.17, 0.17], 0.018);
    for side in [-1.0_f32, 1.0] {
        eye(&mut b, [side * 0.52, 0.40, -2.25], -side * 0.42, 0.11);
        button(
            &mut b,
            [side * 0.42, 0.44, 2.34],
            [0.0, PI - side * 0.2, 0.0],
            0.05,
            look::RED,
        );
    }
    // One fin like that of a fish stands between the fans.
    let mut fin = part(look::enamel(state));
    fin.slab(
        &[
            [0.55, 0.0],
            [1.35, 0.20],
            [2.05, 0.72],
            [2.40, 0.86],
            [2.52, 0.74],
            [2.42, 0.30],
            [2.30, -0.16],
            [1.6, -0.06],
        ],
        0.08,
        0.024,
    );
    fin.moved(0, [0.04, 0.68, 0.0], &turn(0.0, -FRAC_PI_2, 0.0));
    painted(&mut b, fin, look::RED, 259);
    nozzle(&mut b, [0.0, 1.27, 2.36], 0.10);
    let lean = [
        b.by([0.0, 0.02, 0.03, 0.04]),
        b.by([0.0, 0.025, -0.05, 0.06]),
    ];
    dented(
        &mut b,
        match state {
            State::Kept | State::Worn => &[],
            State::Broken => &[([-0.6, 0.5, -1.9], 0.8, [0.08, -0.04, 0.14])],
            State::Ruined => &[([0.3, 0.8, 0.2], 1.4, [0.0, -0.18, 0.0])],
        },
    );
    b.bend(|[x, _, z]| [0.0, -lean[0] * z * 0.5 - lean[1] * x * 0.5 - 0.01, 0.0]);
    b.dirt_of_the_open();
    finish(
        b,
        name,
        &shape,
        look::CREAM,
        vec![
            solid([-1.15, 0.0, -1.9], [1.15, 0.72, 2.2]),
            solid([-0.55, 0.72, -1.35], [0.55, 1.18, 0.25]),
            solid([-0.04, 0.72, 1.2], [0.04, 1.5, 2.45]),
        ],
        Vec::new(),
    )
}
