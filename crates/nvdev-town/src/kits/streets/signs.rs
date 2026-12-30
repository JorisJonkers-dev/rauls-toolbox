// SPDX-License-Identifier: GPL-3.0-only

//! Signs on their posts: stop, speed, names of streets. The worse their state, the more they lean, are folded over and are
//! shot through.

use super::letters::{strokes, width};
use super::net::{
    Dice, Flat, Look, Net, Point, Strip, apart, parts, scatter, shade, steps, tuft, wave,
};
use super::road::sand;
use super::section::INCH;
use super::side::earth;
use crate::kit::{
    Frame, Material, Name, Part, Piece, Socket, Solid, State, Surface, sine_and_cosine,
};
use crate::map::noise::smooth;
use crate::write::Turn;

/// Every text of the kit: names of streets from the plan, and words for the traffic.
#[cfg(test)]
pub(super) const TEXTS: [&str; 7] = ["STOP", "SPEED", "LIMIT", "35", NAMES[0], NAMES[1], NAMES[2]];
/// The names of the streets on their signs.
pub(super) const NAMES: [&str; 3] = ["ALDER ST", "SECOND ST", "COUNTY ROAD 7"];

const RED: [f32; 3] = [0.80, 0.20, 0.16];
const WHITE: [f32; 3] = [1.0, 0.985, 0.95];
const BLACK: [f32; 3] = [0.10, 0.10, 0.11];
const GREEN: [f32; 3] = [0.17, 0.33, 0.25];

/// Steel with white paint. The other colours of a sign are tints of it, so all signs have one picture.
const fn paint(state: State) -> Surface {
    let state = match state {
        State::Kept | State::Worn => State::Worn,
        State::Broken | State::Ruined => State::Broken,
    };
    Surface::new(Material::PaintedMetal, state).colour([224, 221, 209])
}

/// Steel with zinc on it.
pub(super) const fn zinc() -> Surface {
    Surface::new(Material::Galvanised, State::Broken)
}

/// Something painted on a plate: a line with its width.
struct Mark {
    way: Vec<Flat>,
    half: f32,
    colour: [f32; 3],
}

/// A thin plate that stands upright. A place on it counts from its middle to the right and down, seen from its front.
struct Plate<'a> {
    outline: Vec<Flat>,
    /// Half of its width and of its height.
    half: Flat,
    /// How far it is bent to the front at a place.
    bend: &'a dyn Fn(Flat) -> f32,
    /// Where somebody shot at it.
    shots: Vec<Flat>,
    seed: u32,
}

impl Plate<'_> {
    /// Adds one side of it with what is painted there. It looks along -Z, and the back along +Z.
    fn face(&self, part: &mut Part, back: bool, field: [f32; 3], marks: &[Mark]) {
        let side = if back { -1.0 } else { 1.0 };
        let mut dice = Dice::new(self.seed);
        let mut points = self.outline.clone();
        let count = self.half.map(|half| steps(half / 0.055).max(2));
        let grid = scatter(self.half.map(|n| -n), self.half, count, &mut dice);
        let inside = |at: &Flat| within(&self.outline, *at, 0.02);
        points.extend(grid.into_iter().filter(inside));
        let shots: Vec<Flat> = self.shots.iter().map(|at| [at[0] * side, at[1]]).collect();
        let near = |at: Flat| {
            let far = shots.iter().map(|shot| apart(*shot, at));
            far.fold(9.0_f32, f32::min)
        };
        points.retain(|at| near(*at) > 0.022);
        for shot in &shots {
            for (count, far) in [(7_u8, 0.0065), (8, 0.018)] {
                points.extend((0..count).map(|n| {
                    let angle = f32::from(n) / f32::from(count) * std::f32::consts::TAU;
                    let [sine, cosine] = sine_and_cosine(angle);
                    [shot[0] + cosine * far, shot[1] + sine * far]
                }));
            }
        }
        let height = |at: Flat| {
            // A shot pushes the steel to the back.
            let dent = 0.007 * (1.0 - smooth(near(at), 0.004, 0.018));
            side * ((self.bend)([at[0] * side, at[1]]) - dent)
        };
        let hole = |at: Flat| near(at) < 0.0045;
        let outline: Vec<Flat> = self
            .outline
            .iter()
            .map(|at| [at[0] * side, at[1]])
            .collect();
        let net = Net::over(&points, height, |at| {
            !hole(at) && within(&outline, at, -0.001)
        });
        let first = part.at.len();
        let uv = |at: Flat| [0.31 + at[0] * side, 0.47 + at[1]];
        let look = |at: Point| {
            let at = [at[0], at[2]];
            let rust = 1.0 - smooth(near(at), 0.006, 0.02);
            let colour = [0, 1, 2].map(|n| field[n] * (1.0 - rust * [0.55, 0.72, 0.80][n]));
            Look {
                uv: uv(at),
                tint: shade(colour, 0.95 + 0.05 * wave(at, 0.2, self.seed), 1.0),
            }
        };
        net.draw(part, look, |_| true, |_| None);
        for mark in marks {
            let strip = Strip {
                way: &mark.way,
                half: &|_| mark.half,
                soft: 0.0,
                above: 0.0012,
                tint: shade(mark.colour, 1.0, 1.0),
            };
            strip.draw(part, |at| net.height(at), uv);
        }
        // From lying on the ground to standing upright.
        for at in &mut part.at[first..] {
            *at = stand(*at, side);
        }
        for normal in &mut part.normals[first..] {
            *normal = stand(*normal, side);
        }
    }
}

/// What looked up looks to the front, or to the back.
fn stand([x, y, z]: Point, side: f32) -> Point {
    [-x * side, -z, -y * side]
}

/// Whether a place is within an outline without hollows, and so far from its edge.
fn within(outline: &[Flat], at: Flat, far: f32) -> bool {
    let count = outline.len();
    let inside = |sign: f32| {
        (0..count).all(|n| {
            let [a, b] = [outline[n], outline[(n + 1) % count]];
            let cross = (b[0] - a[0]) * (at[1] - a[1]) - (b[1] - a[1]) * (at[0] - a[0]);
            sign * cross / apart(a, b).max(1e-6) >= far
        })
    };
    inside(1.0) || inside(-1.0)
}

/// A line around an outline, so far within it.
fn border(outline: &[Flat], within: f32, half: f32, colour: [f32; 3]) -> Vec<Mark> {
    let shrink = |at: &Flat| {
        let far = apart(*at, [0.0; 2]);
        at.map(|n| n * (1.0 - within / far))
    };
    let inner: Vec<Flat> = outline.iter().map(shrink).collect();
    (0..inner.len())
        .map(|n| {
            let [a, b] = [inner[n], inner[(n + 1) % inner.len()]];
            let long = apart(a, b);
            // A little longer, so that the corners are closed.
            let more = [0, 1].map(|n| (b[n] - a[n]) / long * half * 0.6);
            let [a, b] = [
                [a[0] - more[0], a[1] - more[1]],
                [b[0] + more[0], b[1] + more[1]],
            ];
            let on = |part: f32| [0, 1].map(|n| a[n] + (b[n] - a[n]) * part);
            Mark {
                way: parts(5).map(on).collect(),
                half,
                colour,
            }
        })
        .collect()
}

/// A line of text with its foot so far below the middle of the plate.
fn text(words: &str, high: f32, foot: f32, colour: [f32; 3]) -> Vec<Mark> {
    let mark = |way: Vec<Flat>| Mark {
        way: way.iter().map(|at| [at[0], foot - at[1]]).collect(),
        half: 0.075 * high,
        colour,
    };
    strokes(words, high).into_iter().map(mark).collect()
}

/// The corners of a plate with so many sides, or of a rectangle with round corners.
fn eight(half: f32) -> Vec<Flat> {
    // The flat sides are at half of its width.
    let far = half / 0.923_88;
    (0..8_u8)
        .map(|n| {
            let [sine, cosine] =
                sine_and_cosine((f32::from(n) + 0.5) * std::f32::consts::FRAC_PI_4);
            [cosine * far, sine * far]
        })
        .collect()
}

fn rectangle(half: Flat, round: f32) -> Vec<Flat> {
    let corner = |x: f32, z: f32, turn: f32| {
        [0.0, 0.5, 1.0].map(|part| {
            let [sine, cosine] = sine_and_cosine((turn + part) * std::f32::consts::FRAC_PI_2);
            [
                x * (half[0] - round) + cosine * round,
                z * (half[1] - round) + sine * round,
            ]
        })
    };
    [
        corner(1.0, 1.0, 0.0),
        corner(-1.0, 1.0, 1.0),
        corner(-1.0, -1.0, 2.0),
        corner(1.0, -1.0, 3.0),
    ]
    .concat()
}

/// How a sign has fared: its lean, how far a corner is folded over, and the shots.
struct Fate {
    lean: [f32; 3],
    fold: f32,
    way: Flat,
    shots: u8,
}

fn fate(state: State, dice: &mut Dice) -> Fate {
    let (lean, fold, shots) = match state {
        State::Kept => (0.012, 0.0, 0),
        State::Worn => (0.05, 0.12, 2),
        State::Broken => (0.12, 0.75, 6),
        State::Ruined => (0.30, 1.1, 9),
    };
    let angle = dice.between(0.35, 1.2);
    let [sine, cosine] = sine_and_cosine(angle);
    let left = if dice.part() < 0.5 { -1.0 } else { 1.0 };
    Fate {
        lean: [
            lean * dice.between(-1.0, 1.0),
            dice.between(-0.6, 0.6) * lean,
            lean * dice.between(0.6, 1.0) * left,
        ],
        fold,
        way: [cosine * left, -sine],
        shots,
    }
}

/// A post of a channel of steel with its foot in a little heap of earth, 0.06 metres wide.
fn channel(steel: &mut Part, high: f32) {
    for (middle, half) in [
        (
            [0.0, high * 0.5 - 0.15, 0.006],
            [0.030, high * 0.5 + 0.15, 0.0025],
        ),
        (
            [-0.030, high * 0.5 - 0.15, 0.018],
            [0.0025, high * 0.5 + 0.15, 0.014],
        ),
        (
            [0.030, high * 0.5 - 0.15, 0.018],
            [0.0025, high * 0.5 + 0.15, 0.014],
        ),
    ] {
        steel.block(middle, half, 0.0012);
    }
}

/// Earth heaped around the foot of something, with a few weeds.
pub(super) fn heap(wide: f32, high: f32, seed: u32) -> [Part; 2] {
    let [mut part, mut weeds] = [earth(), sand()].map(Part::new);
    let mut dice = Dice::new(seed);
    let mut points = vec![[0.0; 2]];
    for (far, count) in [(0.35, 6_u8), (0.7, 9), (1.0, 12)] {
        points.extend((0..count).map(|n| {
            let [sine, cosine] =
                sine_and_cosine(f32::from(n) / f32::from(count) * std::f32::consts::TAU);
            let far = wide * far * dice.between(0.82, 1.12);
            [cosine * far, sine * far]
        }));
    }
    let up = |at: Flat| {
        let part = apart(at, [0.0; 2]) / wide;
        let edge = smooth(part, 0.0, 1.0);
        0.012 + high * (1.0 - edge) + 0.008 * wave(at, 0.09, seed)
    };
    let net = Net::over(&points, up, |_| true);
    let look = |at: Point| Look {
        uv: earth().uv(at[0], at[2]),
        tint: shade(
            [0.95, 0.92, 0.9],
            0.88 + 0.1 * wave([at[0], at[2]], 0.1, seed),
            1.0 - smooth(apart([at[0], at[2]], [0.0; 2]) / wide, 0.55, 0.82),
        ),
    };
    net.draw(&mut part, look, |_| true, |_| None);
    for _ in 0..3 {
        let angle = dice.between(0.0, std::f32::consts::TAU);
        let [sine, cosine] = sine_and_cosine(angle);
        let far = wide * dice.between(0.25, 0.8);
        let on = [cosine * far, sine * far];
        let tall = dice.between(0.08, 0.24);
        tuft(&mut weeds, [on[0], up(on), on[1]], tall, 6, &mut dice);
    }
    [part, weeds]
}

/// The signs that stand in the kit.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Sign {
    /// A post whose sign is gone.
    Bare,
    Stop,
    Speed,
}

/// The lower edge of a sign above the ground: 7 feet in a town and 5 on the county road.
pub(super) const IN_TOWN: f32 = 84.0 * INCH;
pub(super) const ON_ROAD: f32 = 60.0 * INCH;

/// A sign on its post. The post stands at 0, 0, and the sign looks along -Z.
pub(super) fn sign(name: Name, what: Sign, seed: u32) -> Piece {
    let state = name.state;
    let mut dice = Dice::new(seed);
    let fate = fate(state, &mut dice);
    let (half, low) = match what {
        Sign::Bare | Sign::Stop => ([15.0 * INCH; 2], IN_TOWN),
        Sign::Speed => ([12.0 * INCH, 15.0 * INCH], ON_ROAD),
    };
    let middle = low + half[1];
    let high = if what == Sign::Bare {
        middle - 0.1
    } else {
        middle + half[1] - 0.06
    };
    let mut steel = Part::new(zinc());
    channel(&mut steel, high);
    let mut plate = Part::new(paint(state));
    if what != Sign::Bare {
        let outline = if what == Sign::Stop {
            eight(half[0])
        } else {
            rectangle(half, 1.5 * INCH)
        };
        let bend = |at: Flat| {
            let along = at[0] * fate.way[0] + at[1] * fate.way[1];
            let over = (along - 0.35 * half[0]).max(0.0);
            // The fold is round, and the rest of the plate is not quite flat.
            fate.fold * over * over / (over + 0.05) + 0.006 * fate.fold * wave(at, 0.25, seed)
        };
        let shot = |dice: &mut Dice| [0, 1].map(|n| dice.between(-0.72, 0.72) * half[n]);
        let mut shots: Vec<Flat> = Vec::new();
        for _ in 0..fate.shots {
            let at = shot(&mut dice);
            if shots.iter().all(|other| apart(*other, at) > 0.05) {
                shots.push(at);
            }
        }
        let (field, marks) = if what == Sign::Stop {
            let mut marks = border(&outline, 0.030, 0.010, WHITE);
            marks.extend(text("STOP", 10.0 * INCH, 5.0 * INCH, WHITE));
            (RED, marks)
        } else {
            let mut marks = border(&outline, 0.022, 0.007, BLACK);
            marks.extend(text("SPEED", 4.0 * INCH, -8.0 * INCH, BLACK));
            marks.extend(text("LIMIT", 4.0 * INCH, -2.3 * INCH, BLACK));
            marks.extend(text("35", 10.0 * INCH, 10.8 * INCH, BLACK));
            (WHITE, marks)
        };
        let plate_of = Plate {
            outline,
            half,
            bend: &bend,
            shots,
            seed,
        };
        let mut both = Part::new(paint(state));
        plate_of.face(&mut both, false, field, &marks);
        for at in &mut both.at {
            at[2] -= 0.0015;
        }
        plate_of.face(&mut both, true, [0.62, 0.62, 0.62], &[]);
        both.turn_from(0, [0.0, middle, -0.001], &Turn::new([0.0; 3]));
        plate.append(&both);
        for y in [-0.6, 0.6] {
            let at = [0.0, middle + y * half[1] * 0.8, -0.002];
            steel.tube(&[(at, 0.009), ([at[0], at[1], at[2] - 0.007], 0.007)], 6);
        }
    }
    // What stands leans together, but the earth stays.
    let turn = Turn::new(fate.lean);
    steel.turn_from(0, [0.0; 3], &turn);
    plate.turn_from(0, [0.0; 3], &turn);
    let mut piece = Piece::new(name);
    piece.near = vec![steel, plate];
    piece.near.extend(heap(0.30, 0.05, seed + 3));
    piece.near.retain(|part| !part.triangles.is_empty());
    let top = turn.of([0.0, high, 0.0]);
    let hull = [0.0, 1.0].map(|up: f32| {
        [[-0.04, -0.03], [0.04, -0.03], [0.04, 0.04], [-0.04, 0.04]]
            .map(|[x, z]| [x + up * top[0], up * top[1], z + up * top[2]])
    });
    piece.solid = vec![Solid::Hull(hull.concat())];
    piece
}

/// The names of the two streets of a corner: one goes along X of the piece, and one along Z.
pub(super) fn names(name: Name, along_x: &str, along_z: &str, seed: u32) -> Piece {
    let state = name.state;
    let mut dice = Dice::new(seed);
    let fate = fate(state, &mut dice);
    let mut steel = Part::new(zinc());
    let high = 2.95;
    steel.tube(&[([0.0, -0.3, 0.0], 0.030), ([0.0, high, 0.0], 0.030)], 10);
    steel.tube(
        &[
            ([0.0, high, 0.0], 0.040),
            ([0.0, high + 0.03, 0.0], 0.040),
            ([0.0, high + 0.05, 0.0], 0.020),
            ([0.0, high + 0.055, 0.0], 0.0),
        ],
        10,
    );
    let mut plates = Part::new(paint(state));
    for (words, up, quarter) in [(along_x, high - 0.10, 0.0), (along_z, high - 0.30, 1.0)] {
        let lost = state == State::Ruined && quarter > 0.5;
        let letters = 4.0 * INCH;
        let half = [0.5 * width(words) * letters + 0.09, 3.0 * INCH];
        let bend = |at: Flat| {
            let over = (at[0] * fate.way[0].signum() - 0.4 * half[0]).max(0.0);
            0.6 * fate.fold * over * over / (over + 0.05)
        };
        let shots = (0..fate.shots / 3).map(|_| {
            [
                dice.between(-0.8, 0.8) * half[0],
                dice.between(-0.6, 0.6) * half[1],
            ]
        });
        let plate = Plate {
            outline: rectangle(half, 0.4 * INCH),
            half,
            bend: &bend,
            shots: shots.collect(),
            seed: seed + 7,
        };
        let mut marks = border(&plate.outline, 0.008, 0.0025, WHITE);
        marks.truncate(if state == State::Kept { 12 } else { 0 });
        marks.extend(text(words, letters, 0.5 * letters, WHITE));
        let mut both = Part::new(paint(state));
        plate.face(&mut both, false, GREEN, &marks);
        for at in &mut both.at {
            at[2] -= 0.003;
        }
        plate.face(&mut both, true, GREEN, &marks);
        // They sit on the post beside each other, and one of them has turned over the years.
        let slack = if quarter > 0.5 {
            2.0 * fate.lean[1]
        } else {
            0.0
        };
        let mut turn = [0.0, quarter * std::f32::consts::FRAC_PI_2 + slack, 0.0];
        if lost {
            turn[2] = 1.2;
        }
        let first = 0;
        both.turn_from(first, [0.0, up, 0.0], &Turn::new(turn));
        plates.append(&both);
    }
    let turn = Turn::new(fate.lean.map(|n| 0.7 * n));
    steel.turn_from(0, [0.0; 3], &turn);
    plates.turn_from(0, [0.0; 3], &turn);
    let mut piece = Piece::new(name);
    piece.near = vec![steel, plates];
    piece.near.extend(heap(0.26, 0.04, seed + 3));
    piece.solid = vec![Solid::Box {
        centre: [0.0, 1.4, 0.0],
        half: [0.03, 1.4, 0.03],
        yaw: 0.0,
    }];
    piece.sockets = vec![Socket {
        name: "top",
        at: Frame::at(0.0, high, 0.0),
    }];
    piece
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sign_has_the_size_and_the_height_of_the_manual() {
        for (what, wide, high, low) in [
            (Sign::Stop, 30.0, 30.0, IN_TOWN),
            (Sign::Speed, 24.0, 30.0, ON_ROAD),
        ] {
            let name = Name::new("streets", "sign", State::Kept);
            let piece = sign(name, what, 3);
            assert_eq!(piece.near.iter().find_map(Part::problem), None);
            let ends = |n: usize| {
                let all = piece.near[1].at.iter().map(|at| at[n]);
                [all.clone().fold(9.0, f32::min), all.fold(-9.0, f32::max)]
            };
            let ([left, right], [foot, top]) = (ends(0), ends(1));
            assert!((right - left - wide * INCH).abs() < 0.02, "{left} {right}");
            assert!((top - foot - high * INCH).abs() < 0.02, "{foot} {top}");
            assert!((foot - low).abs() < 0.02);
        }
    }

    #[test]
    fn the_front_of_a_sign_looks_to_who_comes_and_its_back_away() {
        let name = Name::new("streets", "sign", State::Kept);
        let piece = sign(name, Sign::Stop, 3);
        let plate = &piece.near[1];
        let front = plate.normals.iter().filter(|n| n[2] < -0.9).count();
        let back = plate.normals.iter().filter(|n| n[2] > 0.9).count();
        assert!(front > back && back > 20, "{front} {back}");
        // The first letter is on the left of who reads it, which is +X.
        assert_eq!(stand([-1.0, 0.0, 0.0], 1.0), [1.0, 0.0, 0.0]);
    }
}
