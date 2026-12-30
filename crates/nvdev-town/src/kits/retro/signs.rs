// SPDX-License-Identifier: GPL-3.0-only

//! What was written over the street of tomorrow: a comet and an atom of glass tubes of which about half still burn, three posters,
//! and a board as wide as a house front that shows the city as it was to be.
//!
//! Everything looks to the north. What hangs on a wall has its back at Z 0.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use super::gear::spikes;
use super::hull::{painted, pane as square, rounded};
use super::look;
use crate::form::{
    Build, Flat, OUT, Plane, Point, Tint, UP, WHITE, bar, boxed, count, crate_of, fill, places,
    plus, solid,
};
use crate::kit::{Kind, Name, Piece, State, sine_and_cosine};
use crate::letters::{Stroke, curve, plate, ring, text, tray};
use crate::tools::{Tools, part, turn};

/// Everything that said something, in a state.
pub(super) fn pieces(state: State) -> Vec<Piece> {
    vec![
        neon_comet(state),
        neon_atom(state),
        poster("poster_1_rocket", state, rocket),
        poster("poster_1_atom", state, atom),
        poster("poster_1_glass", state, glass_eye),
        stand(state),
        board(state),
    ]
}

/// The plane of what one reads who stands to the north and looks to the south.
fn sheet(from: Point) -> Plane {
    Plane {
        from,
        right: [-1.0, 0.0, 0.0],
        on: UP,
        up: OUT,
    }
}

/// A line of a glass tube on a plane: it burns, or it is grey and empty, or its glass is gone and a stand is left.
fn tube(
    b: &mut Build,
    plane: &Plane,
    points: &[Flat],
    front: f32,
    wide: f32,
    colour: [u8; 3],
    burns: bool,
) {
    let lit = burns && b.state < State::Broken;
    if !lit && b.gone([0.0, 0.0, 0.35, 0.8]) {
        let foot = plane.point(points[0], 0.0);
        b.on(look::steel(), WHITE, |part| {
            part.tube(&[(foot, 0.012), (plus(foot, plane.up, front), 0.006)], 5);
        });
        return;
    }
    let (surface, tint) = if lit {
        (look::glow(colour), WHITE)
    } else {
        (look::enamel(b.state), [186, 176, 168])
    };
    b.on(surface, tint, |part| {
        let line: Vec<(Point, f32)> = points
            .iter()
            .map(|at| (plane.point(*at, front), wide))
            .collect();
        part.tube(&line, 5);
    });
}

/// Words as open trays with a tube in each letter. `dead` says which letters no longer burn while the sign does.
fn trays(
    b: &mut Build,
    plane: &Plane,
    (says, high): (&str, f32),
    wide: f32,
    tint: Tint,
    colour: [u8; 3],
    dead: &[usize],
) {
    let word = text(says, high, 0.26);
    let front = wide * 0.75;
    for stroke in &word.strokes {
        b.on(look::enamel(b.state), tint, |part| {
            stroke.solid(part, plane, &tray(wide, front));
        });
        if stroke.points.len() < 2 {
            continue;
        }
        let mut points = stroke.points.clone();
        if stroke.closed {
            points.push(points[0]);
        }
        tube(
            b,
            plane,
            &points,
            front * 0.7,
            wide * 0.10,
            colour,
            !dead.contains(&stroke.letter),
        );
    }
}

/// The sign of a bar: a comet that flies past its name.
fn neon_comet(state: State) -> Piece {
    let name = "neon_comet_4";
    let mut b = Build::new(name, state);
    let outline = rounded(
        &[
            [-2.2, 0.30],
            [-1.5, 0.0],
            [1.95, 0.0],
            [2.25, 0.35],
            [1.9, 1.15],
            [-1.35, 1.55],
            [-2.05, 1.30],
        ],
        0.28,
    );
    let mut back = part(look::enamel(state));
    back.slab(
        &outline.iter().map(|[x, y]| [-x, *y]).collect::<Vec<_>>(),
        0.14,
        0.02,
    );
    back.moved(0, [0.0, 0.0, -0.16], &turn(0.0, 0.0, 0.0));
    painted(&mut b, back, look::BLUE, 301);
    let plane = sheet([0.0, 0.0, -0.162]);
    b.on(look::steel(), WHITE, |part| {
        let rim = Stroke {
            points: outline.clone(),
            closed: true,
            letter: 0,
        };
        rim.solid(part, &plane, &plate(0.05, 0.035, 0.01));
        for x in [-1.5, 0.0, 1.5] {
            for y in [0.25, 1.05] {
                crate_of(part, [x - 0.04, y, -0.03], [x + 0.04, y + 0.08, 0.0], 0.0);
            }
        }
    });
    // The head of the comet is on the left for whoever reads, and three tails go over the words.
    let head = [-1.62, 0.92];
    b.on(look::enamel(State::Kept), look::CREAM, |part| {
        let star: Vec<Point> = spikes(head, [0.40, 0.16], 7)
            .iter()
            .map(|at| plane.point(*at, 0.012))
            .collect();
        fill(part, &star, OUT);
    });
    let mut star = spikes(head, [0.33, 0.13], 7);
    star.push(star[0]);
    tube(&mut b, &plane, &star, 0.05, 0.010, look::ROSE, true);
    for (n, burns) in [(0, true), (1, false), (2, true)] {
        let k = count(n);
        let line = curve(
            &[
                [-1.28 + k * 0.05, 1.10 - k * 0.12],
                [-0.5, 1.22 - k * 0.09],
                [0.6, 1.10 - k * 0.07],
                [1.75 - k * 0.3, 0.88 - k * 0.045],
            ],
            6,
        );
        tube(&mut b, &plane, &line, 0.045, 0.009, look::SEA, burns);
    }
    let words = Plane {
        from: plus(plane.from, [-0.32, 0.20, 0.0], 1.0),
        ..plane
    };
    trays(
        &mut b,
        &words,
        ("COMET ROOM", 0.42),
        0.085,
        look::RED,
        look::WARM,
        &[2, 6, 7],
    );
    b.dirt_of_the_open();
    let mut far = Build::new("far", state);
    let (surface, tint) = if state < State::Broken {
        (look::glow(look::WARM), WHITE)
    } else {
        (look::enamel(state), look::CREAM)
    };
    far.on(look::enamel(state), look::BLUE, |part| {
        crate_of(part, [-2.1, 0.05, -0.16], [2.1, 1.35, 0.0], 0.0);
    });
    far.on(surface, tint, |part| {
        crate_of(part, [-1.7, 0.33, -0.19], [1.2, 0.42, -0.16], 0.0);
    });
    b.into_piece(Piece {
        kind: look::lamp(state, look::ROSE, 7.0),
        far: far.into_parts(),
        ..Piece::new(Name::new("retro", name, state))
    })
}

/// The sign of a cleaner's: an atom on a leaning mast, with three paths of light around its heart.
fn neon_atom(state: State) -> Piece {
    let name = "neon_atom_2";
    let mut b = Build::new(name, state);
    b.on(look::concrete(), WHITE, |part| {
        crate_of(part, [-0.72, -0.1, -0.35], [0.72, 0.18, 0.35], 0.03);
    });
    // Two legs like the wings of a boomerang carry it.
    for (n, side) in [-1.0_f32, 1.0].into_iter().enumerate() {
        let mut leg = part(look::enamel(state));
        leg.slab(
            &[
                [0.30 * side, 0.12],
                [0.60 * side, 0.12],
                [0.30 * side, 2.2],
                [0.10 * side, 3.9],
                [0.02 * side, 3.9],
                [0.12 * side, 2.2],
            ],
            0.16,
            0.02,
        );
        leg.moved(0, [0.0, 0.0, -0.08], &turn(0.0, 0.0, 0.0));
        painted(
            &mut b,
            leg,
            look::CORAL,
            311 + u32::try_from(n).unwrap_or(0),
        );
    }
    let heart = [0.0, 4.75, 0.0];
    let tilt = b.by([0.0, 0.03, 0.12, 0.30]);
    let mut ball = part(look::enamel(state));
    ball.lathe(
        heart,
        &turn(0.0, 0.0, 0.0),
        &places(-FRAC_PI_2, FRAC_PI_2, 8)
            .map(|up| {
                let [sine, cosine] = sine_and_cosine(up);
                [0.23 * cosine.max(0.0), 0.23 * sine]
            })
            .collect::<Vec<Flat>>(),
        18,
    );
    painted(&mut b, ball, look::RED, 317);
    for (n, colour) in [look::SEA, look::ROSE, look::WARM].into_iter().enumerate() {
        let [sine, cosine] = sine_and_cosine(count(n) * PI / 3.0 + 0.35 + tilt);
        let path = |angle: f32, wide: f32| -> Point {
            let [s, c] = sine_and_cosine(angle);
            let [x, y] = [1.02 * wide * c, 0.34 * wide * s];
            plus(
                heart,
                [x * cosine - y * sine, x * sine + y * cosine, 0.10 * s],
                1.0,
            )
        };
        b.on(look::steel(), WHITE, |part| {
            let line: Vec<(Point, f32)> = places(0.0, TAU, 30)
                .map(|angle| (path(angle, 1.0), 0.020))
                .collect();
            part.tube(&line, 4);
            part.tube(&[(path(0.0, 1.0), 0.012), (path(PI, 1.0), 0.012)], 5);
        });
        // The tube lies before and behind the steel, and one of the three is out.
        let burns = state < State::Broken && !(n == 1 && b.is(State::Worn));
        let (surface, tint) = if burns {
            (look::glow(colour), WHITE)
        } else {
            (look::enamel(state), [186, 176, 168])
        };
        if burns || !b.gone([0.0, 0.0, 0.4, 0.9]) {
            b.on(surface, tint, |part| {
                for side in [-1.0_f32, 1.0] {
                    let line: Vec<(Point, f32)> = places(0.08, TAU - 0.08, 30)
                        .map(|angle| (plus(path(angle, 1.0), OUT, side * 0.040), 0.012))
                        .collect();
                    part.tube(&line, 4);
                }
            });
        }
        let at = path(count(n) * 1.7 + 0.6, 1.0);
        b.on(look::enamel(state), look::CREAM, |part| {
            part.lathe(
                at,
                &turn(0.0, 0.0, 0.0),
                &[
                    [0.0, -0.085],
                    [0.06, -0.06],
                    [0.085, 0.0],
                    [0.06, 0.06],
                    [0.0, 0.085],
                ],
                9,
            );
        });
    }
    // The plate with the name, which one can read from both sides.
    let mut plate_of = part(look::enamel(state));
    let outline = rounded(
        &[[-0.98, 2.72], [0.90, 2.62], [1.02, 3.44], [-0.88, 3.52]],
        0.12,
    );
    plate_of.slab(&outline, 0.20, 0.02);
    plate_of.moved(0, [0.0, 0.0, -0.10], &turn(0.0, 0.0, 0.0));
    painted(&mut b, plate_of, look::TEAL, 319);
    for side in [-1.0_f32, 1.0] {
        let at = |y: f32| Plane {
            from: [0.0, y, side * 0.102],
            right: [side, 0.0, 0.0],
            on: UP,
            up: [0.0, 0.0, side],
        };
        trays(
            &mut b,
            &at(3.12),
            ("NOVA", 0.29),
            0.06,
            look::CREAM,
            look::ROSE,
            if side < 0.0 { &[2] } else { &[0, 3] },
        );
        trays(
            &mut b,
            &at(2.79),
            ("CLEANERS", 0.19),
            0.04,
            look::CREAM,
            look::WARM,
            if side < 0.0 { &[1, 5, 6] } else { &[2, 3, 7] },
        );
    }
    b.dirt_of_the_open();
    let mut far = Build::new("far", state);
    far.on(look::enamel(state), look::CORAL, |part| {
        part.tube(&[([0.0; 3], 0.20), ([0.0, 3.9, 0.0], 0.08)], 4);
        part.lathe(
            heart,
            &turn(0.0, 0.0, 0.0),
            &[[0.0, -0.23], [0.23, 0.0], [0.0, 0.23]],
            7,
        );
    });
    far.on(look::enamel(state), look::TEAL, |part| {
        crate_of(part, [-0.95, 2.68, -0.10], [0.95, 3.46, 0.10], 0.0);
    });
    let (surface, tint) = if state < State::Broken {
        (look::glow(look::SEA), WHITE)
    } else {
        (look::enamel(state), look::CREAM)
    };
    far.on(surface, tint, |part| {
        for n in 0..3 {
            let [sine, cosine] = sine_and_cosine(count(n) * PI / 3.0 + 0.35);
            let line: Vec<(Point, f32)> = places(0.0, TAU, 10)
                .map(|angle| {
                    let [s, c] = sine_and_cosine(angle);
                    (
                        plus(
                            heart,
                            [
                                1.02 * c * cosine - 0.34 * s * sine,
                                1.02 * c * sine + 0.34 * s * cosine,
                                0.0,
                            ],
                            1.0,
                        ),
                        0.022,
                    )
                })
                .collect();
            part.tube(&line, 3);
        }
    });
    b.into_piece(Piece {
        kind: look::lamp(state, look::SEA, 8.0),
        far: far.into_parts(),
        solid: vec![
            solid([-0.72, 0.0, -0.35], [0.72, 0.18, 0.35]),
            solid([-0.55, 0.18, -0.1], [0.55, 3.9, 0.1]),
        ],
        ..Piece::new(Name::new("retro", name, state))
    })
}

const HIGH: f32 = 1.40;
const WIDE: f32 = 0.94;

/// How the paper hangs: a corner comes off, and the picture goes with it.
fn hangs(state: State, seed: f32) -> impl Fn(Flat) -> f32 {
    let much = [0.0, 0.10, 0.30, 0.55][state as usize];
    move |[x, y]: Flat| {
        // From the upper corner on one side.
        let far = ((HIGH - y) + (WIDE / 2.0 - x * seed)) * 0.8;
        let off = (much * 1.6 - far).max(0.0);
        off * off * 1.3 + 0.004
    }
}

/// A picture of flat colours on paper: each has an outline, so far in front of the one below it.
struct Paper<'a> {
    b: &'a mut Build,
    lifts: &'a dyn Fn(Flat) -> f32,
}

impl Paper<'_> {
    /// Cuts an outline into small faces, so that it can hang.
    fn flat(&mut self, outline: &[Flat], layer: usize, tint: Tint) {
        let mut flat = part(look::paper());
        let points: Vec<Point> = outline.iter().map(|[x, y]| [-x, *y, 0.0]).collect();
        fill(&mut flat, &points, OUT);
        let front = count(layer) * 0.0028;
        let lifts = self.lifts;
        for at in &mut flat.at {
            at[2] = -lifts([-at[0], at[1]]) - front;
        }
        flat.shaded(|at, _| {
            let old = 0.80 + 0.22 * crate::form::cloud(at, 0.35, 71);
            [old, old * 0.985, old * 0.95]
        });
        self.b.on(look::paper(), tint, |part| part.append(&flat));
    }

    fn words(&mut self, says: &str, [y, high]: Flat, layer: usize, thick: f32, tint: Tint) {
        let word = text(says, high, 0.22);
        let front = count(layer) * 0.0028 + 0.004;
        let plane = sheet([0.0, y, -front]);
        self.b.on(look::paper(), tint, |part| {
            for stroke in &word.strokes {
                super::gear::inked(part, &plane, stroke, thick, 0.0012);
            }
        });
    }

    fn disc(&mut self, middle: Flat, wide: f32, layer: usize, tint: Tint) {
        self.flat(&ring(middle, [wide; 2], 22), layer, tint);
    }
}

fn poster(name: &str, state: State, picture: fn(&mut Paper)) -> Piece {
    let mut b = Build::new(name, state);
    let lifts = hangs(state, if name.ends_with("atom") { -1.0 } else { 1.0 });
    // The paper itself in small faces, seen from both sides.
    b.on(look::paper(), WHITE, |part| {
        let first = part.triangles.len();
        part.sheet([8, 10], |a, c| {
            let [x, y] = [(a - 0.5) * WIDE, HIGH * c];
            // To the right for whoever reads is to the west.
            [-x, y, -lifts([x, y])]
        });
        part.backs(first, 0.0015);
    });
    picture(&mut Paper {
        b: &mut b,
        lifts: &lifts,
    });
    b.weather(|[x, y, _], _| {
        // Rain ran down it.
        let run = crate::form::cloud([x * 3.0, y * 0.4, 1.0], 0.3, 73);
        [0.86 + 0.16 * run, 0.84 + 0.17 * run, 0.80 + 0.18 * run]
    });
    b.into_piece(Piece::new(Name::new("retro", name, state)))
}

/// The needle of a rocket with three fins, upright on a foot.
fn needle([x, y]: Flat, size: f32) -> [Vec<Flat>; 2] {
    let at = |[a, c]: Flat| [x + a * size, y + c * size];
    let half = [
        [0.0, 1.0],
        [0.05, 0.86],
        [0.10, 0.62],
        [0.115, 0.40],
        [0.095, 0.18],
        [0.06, 0.10],
    ];
    let other = half.iter().rev().take(5).map(|[a, c]| [-a, *c]);
    let body = half.iter().copied().chain(other).map(at).collect();
    let fins = [
        [0.0, 0.34],
        [0.10, 0.30],
        [0.24, 0.02],
        [0.23, -0.06],
        [0.09, 0.10],
        [0.0, 0.12],
        [-0.09, 0.10],
        [-0.23, -0.06],
        [-0.24, 0.02],
        [-0.10, 0.30],
    ];
    [body, fins.map(at).to_vec()]
}

/// A board on two feet for two posters beside each other. Its back is bare.
fn stand(state: State) -> Piece {
    let name = "poster_stand_2";
    let mut b = Build::new(name, state);
    b.on(look::steel(), WHITE, |part| {
        for x in [-1.14_f32, 1.14] {
            part.tube(&[([x, 0.0, 0.02], 0.024), ([x, 2.16, 0.02], 0.024)], 8);
            part.tube(&[([x, 0.02, -0.34], 0.018), ([x, 0.05, 0.38], 0.018)], 6);
            part.lathe(
                [x, 2.18, 0.02],
                &turn(0.0, 0.0, 0.0),
                &[[0.0, -0.045], [0.045, 0.0], [0.0, 0.045]],
                10,
            );
        }
        for y in [0.55, 2.09] {
            part.tube(&[([-1.14, y, 0.02], 0.018), ([1.14, y, 0.02], 0.018)], 6);
        }
    });
    let mut sheet = part(look::enamel(state));
    crate_of(&mut sheet, [-1.11, 0.57, 0.0], [1.11, 2.07, 0.04], 0.0);
    painted(&mut b, sheet, look::TEAL, 361);
    let lean = b.by([0.0, 0.0, 0.05, 0.14]);
    b.bend(|[_, y, _]| [lean * y * 0.4, 0.0, lean * y]);
    b.dirt_of_the_open();
    b.into_piece(Piece {
        solid: vec![solid([-1.15, 0.0, -0.05], [1.15, 2.1, 0.08])],
        ..Piece::new(Name::new("retro", name, state))
    })
}

const NIGHT: Tint = [44, 62, 88];
const GOLD: Tint = [230, 164, 72];

/// A rocket before a moon, and the day on which all of it was to be.
fn rocket(p: &mut Paper) {
    let field = square([-0.43, 0.26], [0.43, 1.34], 0.02);
    p.flat(&field, 1, NIGHT);
    p.disc([0.10, 0.92], 0.30, 2, GOLD);
    for (n, [x, y]) in [
        [-0.33, 1.24],
        [-0.24, 0.98],
        [0.35, 1.26],
        [-0.36, 0.62],
        [0.33, 0.52],
        [-0.12, 1.27],
    ]
    .into_iter()
    .enumerate()
    {
        let size = 0.022 + 0.012 * count(n % 3);
        p.flat(&spikes([x, y], [size, size * 0.25], 4), 2, look::CREAM);
    }
    let [body, fins] = needle([-0.06, 0.42], 0.80);
    p.flat(&fins, 3, look::CORAL);
    p.flat(&body, 4, look::CREAM);
    p.disc([-0.06, 0.94], 0.035, 5, look::TEAL);
    p.disc([-0.06, 0.82], 0.028, 5, look::TEAL);
    p.flat(
        &[
            [-0.43, 0.26],
            [0.43, 0.26],
            [0.43, 0.36],
            [0.16, 0.44],
            [-0.02, 0.38],
            [-0.24, 0.45],
            [-0.43, 0.38],
        ],
        5,
        look::TEAL,
    );
    p.words("TOMORROW", [0.09, 0.11], 1, 0.020, look::RED);
}

/// The heart of matter, which washed shirts.
fn atom(p: &mut Paper) {
    p.flat(&square([-0.43, 0.40], [0.43, 1.34], 0.02), 1, look::CORAL);
    p.flat(&spikes([0.0, 0.87], [0.41, 0.24], 12), 2, look::CREAM);
    for (n, tint) in [look::TEAL, NIGHT, look::RED].into_iter().enumerate() {
        let [sine, cosine] = sine_and_cosine(count(n) * PI / 3.0 + 0.3);
        let path = |wide: f32| -> Vec<Flat> {
            ring([0.0; 2], [0.36 * wide, 0.12 * wide], 26)
                .iter()
                .map(|[x, y]| [x * cosine - y * sine, 0.87 + x * sine + y * cosine])
                .collect()
        };
        let [outer, inner] = [path(1.03), path(0.95)];
        for k in 0..26 {
            let next = (k + 1) % 26;
            p.flat(&[outer[k], outer[next], inner[next], inner[k]], 3 + n, tint);
        }
    }
    p.disc([0.0, 0.87], 0.075, 6, look::RED);
    p.words("NOVA", [0.225, 0.13], 1, 0.026, NIGHT);
    p.words("CLEANERS", [0.075, 0.09], 1, 0.016, NIGHT);
}

/// An eye in a round pane that says hello.
fn glass_eye(p: &mut Paper) {
    p.flat(&square([-0.43, 0.06], [0.43, 0.98], 0.02), 1, look::TEAL);
    p.disc([0.0, 0.53], 0.37, 2, look::CREAM);
    p.disc([0.0, 0.53], 0.31, 3, NIGHT);
    let lid = |side: f32| {
        places(0.0, PI, 14).map(move |angle| {
            let [sine, cosine] = sine_and_cosine(angle);
            [0.26 * cosine * side, 0.53 + 0.14 * sine * side]
        })
    };
    let eye: Vec<Flat> = lid(1.0).chain(lid(-1.0).skip(1).take(13)).collect();
    p.flat(&eye, 4, look::CREAM);
    p.disc([0.0, 0.53], 0.105, 5, GOLD);
    p.disc([0.0, 0.53], 0.048, 6, NIGHT);
    p.disc([0.03, 0.57], 0.018, 7, look::CREAM);
    p.words("HELLO", [1.19, 0.13], 1, 0.026, look::RED);
    p.words("GLASS", [1.02, 0.12], 1, 0.024, look::RED);
}

/// The board of the city as it was to be: towers like needles with rings around them, a road in the air, and a rocket that leaves.
/// It is of steel sheets, and some of them are no longer there.
fn board(state: State) -> Piece {
    let name = "board_6_tomorrow";
    let mut b = Build::new(name, state);
    let [half, low, high] = [3.66_f32, 1.70_f32, 4.90_f32];
    b.on(look::steel(), [176, 170, 160], |part| {
        for x in [-2.6_f32, 0.0, 2.6] {
            bar(
                part,
                &boxed(0.14, 0.14, 0.01),
                [x, -0.3, 0.16],
                [x, high - 0.05, 0.16],
                OUT,
            );
            bar(
                part,
                &boxed(0.08, 0.08, 0.0),
                [x, -0.2, 1.75],
                [x, 3.4, 0.22],
                OUT,
            );
        }
        for y in [low + 0.25, f32::midpoint(low, high), high - 0.25] {
            bar(
                part,
                &boxed(0.07, 0.07, 0.0),
                [-half, y, 0.06],
                [half, y, 0.06],
                UP,
            );
        }
    });
    // Six sheets wide and two high. The picture is on each of them.
    let [wide, tall] = [half * 2.0 / 6.0, (high - low) / 2.0];
    let mut gone = Vec::new();
    for n in 0..12 {
        if b.gone([0.0, 0.05, 0.22, 0.5]) && n != 7 {
            gone.push(n);
        }
    }
    let sheet_of = |[x, y]: Flat| {
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a small count"
        )]
        let [a, c] = [
            ((x + half) / wide).clamp(0.0, 5.0) as usize,
            ((y - low) / tall).clamp(0.0, 1.0) as usize,
        ];
        a + c * 6
    };
    for n in 0..12 {
        if gone.contains(&n) {
            continue;
        }
        let [a, c] = [count(n % 6), count(n / 6)];
        let from = [-half + a * wide + 0.006, low + c * tall + 0.006];
        let mut steel = part(look::enamel(state));
        // To the right for whoever reads is to the west.
        crate_of(
            &mut steel,
            [-from[0] - wide + 0.012, from[1], 0.0],
            [-from[0], from[1] + tall - 0.012, 0.018],
            0.004,
        );
        painted(&mut b, steel, NIGHT, 331);
    }
    let mut picture = |outline: &[Flat], layer: usize, tint: Tint, seed: u32| {
        // What was painted over a sheet that is gone is gone too.
        for n in 0..12 {
            if gone.contains(&n) {
                continue;
            }
            let [a, c] = [count(n % 6), count(n / 6)];
            let [from, to] = [
                [-half + a * wide, low + c * tall],
                [-half + (a + 1.0) * wide, low + (c + 1.0) * tall],
            ];
            let inside = clip(outline, from, to);
            if inside.len() < 3 {
                continue;
            }
            let mut paint = part(look::enamel(state));
            let points: Vec<Point> = inside
                .iter()
                .map(|[x, y]| [-x, *y, -0.003 * count(layer)])
                .collect();
            fill(&mut paint, &points, OUT);
            painted(&mut b, paint, tint, seed);
        }
    };
    // The sun goes down behind the towers.
    picture(&ring([1.35, 2.72], [1.05, 1.05], 30), 1, GOLD, 333);
    let ground = [
        [-half + 0.05, low + 0.05],
        [half - 0.05, low + 0.05],
        [half - 0.05, 2.62],
        [2.4, 2.72],
        [0.8, 2.58],
        [-1.0, 2.70],
        [-half + 0.05, 2.55],
    ];
    // Towers as needles with a ring or a plate around them.
    for (n, (x, top, wide, tint)) in [
        (-3.0, 3.55, 0.16, look::TEAL),
        (-2.35, 4.25, 0.20, look::CREAM),
        (-1.75, 3.35, 0.24, look::CORAL),
        (0.35, 3.70, 0.17, look::TEAL),
        (0.95, 4.45, 0.21, look::CREAM),
        (1.62, 3.50, 0.26, look::CORAL),
        (2.35, 4.05, 0.18, look::TEAL),
        (3.05, 3.40, 0.22, look::CREAM),
    ]
    .into_iter()
    .enumerate()
    {
        let layer = 2 + n % 2;
        picture(
            &[
                [x - wide, 2.3],
                [x + wide, 2.3],
                [x + wide * 0.42, top - 0.35],
                [x + 0.012, top],
                [x - 0.012, top],
                [x - wide * 0.42, top - 0.35],
            ],
            layer,
            tint,
            335,
        );
        let y = top - 0.55 - 0.12 * count(n % 3);
        picture(
            &ring([x, y], [wide * 1.9, 0.055], 16),
            layer + 2,
            if n % 2 == 0 { look::CREAM } else { look::RED },
            337,
        );
    }
    picture(&ground, 6, look::TEAL, 339);
    // A road in the air, in one long bow.
    let road = curve(
        &[
            [-half + 0.05, 2.80],
            [-1.8, 3.02],
            [0.0, 2.86],
            [1.7, 3.05],
            [half - 0.05, 2.88],
        ],
        6,
    );
    let outline: Vec<Flat> = road
        .iter()
        .copied()
        .chain(road.iter().rev().map(|[x, y]| [*x, y - 0.075]))
        .collect();
    for pair in 0..road.len() - 1 {
        let last = outline.len() - 1;
        picture(
            &[
                outline[pair],
                outline[pair + 1],
                outline[last - pair - 1],
                outline[last - pair],
            ],
            7,
            look::CREAM,
            341,
        );
    }
    // The rocket goes up on a tail that gets wide.
    picture(
        &[[-0.60, 2.50], [-0.46, 3.62], [-0.34, 3.62], [-0.20, 2.50]],
        5,
        look::CREAM,
        343,
    );
    let [body, fins] = needle([-0.40, 3.58], 1.18);
    picture(&fins, 8, look::RED, 345);
    picture(&body, 9, look::CREAM, 347);
    picture(&ring([-0.40, 4.34], [0.055; 2], 14), 10, look::TEAL, 349);
    for [x, y, size] in [
        [-3.35, 4.55, 0.10],
        [-1.35, 4.60, 0.13],
        [-2.8, 4.65, 0.06],
        [1.75, 4.65, 0.11],
        [2.9, 4.55, 0.08],
        [0.35, 4.55, 0.06],
        [3.4, 4.1, 0.10],
    ] {
        picture(&spikes([x, y], [size, size * 0.22], 4), 2, look::CREAM, 351);
    }
    // One word, letter by letter, on the ground of the picture.
    let word = text("TOMORROW", 0.50, 0.42);
    let plane = sheet([0.0, 1.90, -0.021]);
    for stroke in &word.strokes {
        let Some(at) = stroke.points.first() else {
            continue;
        };
        if gone.contains(&sheet_of([at[0], 1.95])) {
            continue;
        }
        b.on(look::enamel(state), look::CREAM, |part| {
            stroke.solid(part, &plane, &plate(0.11, 0.03, 0.006));
        });
    }
    b.on(look::steel(), WHITE, |part| {
        let rim = Stroke {
            points: square([-half, low], [half, high], 0.05),
            closed: true,
            letter: 0,
        };
        rim.solid(part, &sheet([0.0, 0.0, 0.0]), &plate(0.08, 0.05, 0.012));
        // Four arms with bowls that lit it.
        for x in [-2.7_f32, -0.9, 0.9, 2.7] {
            let end = [x, high + 0.42, -0.95];
            part.tube(
                &[
                    ([x, high - 0.05, 0.0], 0.018),
                    ([x, high + 0.40, -0.35], 0.018),
                    (end, 0.016),
                ],
                6,
            );
            part.lathe(
                plus(end, UP, -0.02),
                &turn(0.35, 0.0, 0.0),
                &[[0.15, -0.12], [0.12, -0.02], [0.05, 0.04], [0.0, 0.045]],
                9,
            );
        }
    });
    b.dirt_of_the_open();
    let mut far = Build::new("far", state);
    far.on(look::enamel(state), NIGHT, |part| {
        crate_of(part, [-half, 2.70, -0.01], [half, high, 0.02], 0.0);
    });
    far.on(look::enamel(state), look::TEAL, |part| {
        crate_of(part, [-half, low, -0.02], [half, 2.70, 0.02], 0.0);
    });
    far.on(look::enamel(state), look::CREAM, |part| {
        for (x, top) in [(-2.35, 4.25), (0.95, 4.45), (3.05, 3.40), (-0.40, 4.70)] {
            let points: [Point; 3] = [
                [-x + 0.2, 2.7, -0.03],
                [-x - 0.2, 2.7, -0.03],
                [-x, top, -0.03],
            ];
            fill(part, &points, OUT);
        }
        crate_of(part, [-1.9, 2.0, -0.04], [1.9, 2.3, -0.02], 0.0);
    });
    far.on(look::steel(), WHITE, |part| {
        for x in [-2.6_f32, 0.0, 2.6] {
            bar(
                part,
                &boxed(0.14, 0.14, 0.0),
                [x, 0.0, 0.16],
                [x, low, 0.16],
                OUT,
            );
        }
    });
    b.into_piece(Piece {
        kind: Kind::Static,
        far: far.into_parts(),
        solid: vec![
            solid([-2.7, 0.0, 0.08], [2.7, low, 0.24]),
            solid([-half, low, -0.03], [half, high, 0.1]),
        ],
        ..Piece::new(Name::new("retro", name, state))
    })
}

/// What of an outline is in a rectangle. It cuts one side after the other, which is right for what has no hollow and good
/// enough for a star.
fn clip(outline: &[Flat], from: Flat, to: Flat) -> Vec<Flat> {
    let mut all = outline.to_vec();
    for (axis, limit, sign) in [
        (0, from[0], 1.0_f32),
        (0, to[0], -1.0),
        (1, from[1], 1.0),
        (1, to[1], -1.0),
    ] {
        let far = |at: &Flat| (at[axis] - limit) * sign;
        let size = all.len();
        let mut kept = Vec::with_capacity(size + 2);
        for n in 0..size {
            let [a, b] = [all[n], all[(n + 1) % size]];
            let [here, next] = [far(&a), far(&b)];
            if here >= 0.0 {
                kept.push(a);
            }
            if (here > 0.0 && next < 0.0) || (here < 0.0 && next > 0.0) {
                let part = here / (here - next);
                kept.push([0, 1].map(|k| a[k] + (b[k] - a[k]) * part));
            }
        }
        all = kept;
    }
    all
}
