// SPDX-License-Identifier: GPL-3.0-only

//! Ground floors, 6 modules wide and 4 high: shops with their windows and doors, the back of a house, and the stone front of
//! a house that wants to be more.

use super::look;
use super::sign::{flat, reads};
use super::upper::{Style, weathered};
use super::wall::{CELL, Hole, Masonry, THICK, Way, end, field, fine, floor, frame, slab};
use super::window::{Dress, Kind, boarded, opening, pane, rooms, run, window};
use crate::form::{Build, Flat, Tint, WHITE, bar, boxed, count, face, grey, places, solid};
use crate::kit::{MODULE, Material, Name, Part, Piece, State, Surface};
use crate::letters::text;

/// How high a ground floor is.
pub(super) const HIGH: f32 = 4.0 * MODULE;
/// How far behind the windows of a shop its door is.
pub(super) const BACK: f32 = 1.35;
/// How wide a piece of it is.
pub(super) const WIDE: f32 = 6.0 * MODULE;
const WAY: Way = Way::Straight;

/// A shop.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Shop {
    pub(super) style: Style,
    /// The colour of its front.
    pub(super) front: Tint,
    /// What is over the door.
    pub(super) says: Option<&'static str>,
    pub(super) awning: Option<Tint>,
    /// The door is a piece of its own, because one goes in there.
    pub(super) opens: bool,
}

/// Dirt at the foot of a wall.
fn splashed(b: &mut Build, u: Flat, d: f32) {
    let shift = b.dice.from(0.0, 3.0);
    let high = b.by([0.5, 0.8, 1.0, 1.0]);
    b.on(
        Surface::new(Material::FootDirt, State::Worn),
        WHITE,
        |part| {
            let first = part.uv.len();
            field(part, WAY, u, [0.0, high], d - 0.008, false);
            let surface = part.surface;
            for (number, uv) in part.uv[first..].iter_mut().enumerate() {
                let across = if matches!(number % 4, 1 | 2) {
                    u[1]
                } else {
                    u[0]
                };
                *uv = surface.uv(
                    across + shift,
                    if number % 4 < 2 { 1.0 } else { 1.0 - high },
                );
            }
        },
    );
}

/// A front with two show windows, a door in the depth between them, small panes above and a band for the name.
pub(super) fn shop(name: Name, shop: &Shop, seed: u32) -> Piece {
    let state = name.state;
    let mut b = Build::new(&name.piece, state);
    let wall = shop.style.wall(state);
    let enamel = look::enamel(state);
    let front = shop.front;
    let [left, right] = [0.42, WIDE - 0.42];
    // The piers of the house on both sides, with a foot of stone.
    b.on(wall, WHITE, |part| {
        for u in [[0.0, left], [right, WIDE]] {
            field(part, WAY, u, [0.0, HIGH], 0.0, false);
        }
        end(part, WAY, left, [0.0, 3.5], [0.0, 1.5], true);
        end(part, WAY, right, [0.0, 3.5], [0.0, 1.5], false);
        field(part, WAY, [left, right], [4.62, HIGH], 0.0, false);
    });
    b.on(look::stone(), WHITE, |part| {
        for u in [[0.0, left + 0.03], [right - 0.03, WIDE]] {
            fine(part, WAY, u, [0.0, 0.62], [-0.05, 0.1], 0.015);
        }
    });
    // The band for the name, with a ledge above and below it.
    let gone = b.gone([0.0, 0.0, 0.12, 0.4]);
    b.on(
        if gone { look::boards() } else { enamel },
        if gone { [170, 164, 156] } else { front },
        |part| {
            for pair in places(left, right, 4).collect::<Vec<_>>().windows(2) {
                field(part, WAY, [pair[0], pair[1]], [3.62, 4.54], 0.05, false);
            }
        },
    );
    b.on(look::steel(), WHITE, |part| {
        slab(part, WAY, [left, right], [4.54, 4.64], [-0.10, 0.06]);
        slab(part, WAY, [left, right], [3.52, 3.62], [-0.06, 0.06]);
        floor(part, WAY, [left, right], 3.52, [0.0, 1.5], false);
    });
    if let Some(says) = shop.says.filter(|_| !gone) {
        let mut letters = text(says, 0.52, 0.22);
        let most = right - left - 0.5;
        if letters.wide > most {
            letters = text(says, 0.52 * most / letters.wide, 0.22);
        }
        let lit: Tint = if front[0] > 180 && front[1] > 160 {
            look::RED
        } else {
            look::CREAM
        };
        flat(
            &mut b,
            &letters,
            &reads([WIDE / 2.0, 3.83, 0.045]),
            [0.075, 0.035],
            (enamel, lit),
        );
    }
    // The door lies back between the two windows, whose sides lead to it.
    let [a, z] = [WIDE / 2.0 - 0.95, WIDE / 2.0 + 0.95];
    let back = BACK;
    let [low, head] = [0.52, 2.72];
    b.on(enamel, front, |part| {
        for u in [[left, a], [z, right]] {
            fine(part, WAY, u, [0.0, low], [0.03, 0.12], 0.01);
        }
        end(part, WAY, a, [0.0, low], [0.03, back], true);
        end(part, WAY, z, [0.0, low], [0.03, back], false);
    });
    b.on(look::steel(), WHITE, |part| {
        for u in [[left, a], [z, right]] {
            frame(part, WAY, u, [low, head], [0.06, 0.12], 0.05);
        }
        slab(part, WAY, [left, right], [head, head + 0.09], [0.0, 0.1]);
        for u in [a, z] {
            fine(
                part,
                WAY,
                [u - 0.03, u + 0.03],
                [low, head],
                [0.03, 0.10],
                0.01,
            );
        }
    });
    let shut = b.gone([0.0, 0.12, 0.35, 0.3]);
    for (n, u) in [[left + 0.05, a - 0.04], [z + 0.04, right - 0.05]]
        .into_iter()
        .enumerate()
    {
        if shut || b.gone([0.0, 0.05, 0.2, 0.25]) {
            boarded(&mut b, WAY, u, [low, head], 0.05);
        } else {
            pane(&mut b, WAY, u, [low + 0.05, head - 0.05], 0.09);
        }
        // The side of the window at the door.
        let at = if n == 0 { a } else { z };
        if !b.gone([0.05, 0.2, 0.7, 0.95]) {
            b.on(look::glass(), WHITE, |part| {
                end(part, WAY, at, [low, head], [0.1, back], n == 0);
            });
        }
        shown(&mut b, u, low, n);
    }
    // The panes above.
    for pair in places(left, right, 7).collect::<Vec<_>>().windows(2) {
        let u = [pair[0], pair[1]];
        b.on(look::steel(), WHITE, |part| {
            frame(part, WAY, u, [head + 0.09, 3.52], [0.06, 0.10], 0.028);
        });
        pane(
            &mut b,
            WAY,
            [u[0] + 0.028, u[1] - 0.028],
            [head + 0.12, 3.49],
            0.08,
        );
    }
    let (half, over) = if shop.opens {
        (LEAVES / 2.0, 2.55)
    } else {
        (0.5, 2.2)
    };
    let way = [WIDE / 2.0 - half, WIDE / 2.0 + half];
    if !shop.opens {
        door(&mut b, way, [0.02, over], BACK, front);
    }
    b.on(look::plaster(), [120, 112, 100], |part| {
        for u in [[a, way[0]], [way[1], z]] {
            field(part, WAY, u, [0.0, 3.5], BACK, false);
        }
        field(part, WAY, [a, z], [over, 3.5], BACK, false);
    });
    b.on(look::slabs(state), [200, 196, 188], |part| {
        floor(part, WAY, [left, right], 0.015, [0.0, back], true);
    });
    rooms(&mut b, WAY, &[left, right], [0.02, 3.5], 5.6, b_open(state));
    splashed(&mut b, [0.0, left], -0.05);
    splashed(&mut b, [right, WIDE], -0.05);
    splashed(&mut b, [left, a], 0.03);
    splashed(&mut b, [z, right], 0.03);
    if let Some(colour) = shop.awning {
        awning(&mut b, [left + 0.1, right - 0.1], 3.5, colour);
    }
    weathered(&mut b, 6.0, seed);
    let far = {
        let mut one = Part::new(wall);
        field(&mut one, WAY, [0.0, WIDE], [3.6, HIGH], 0.0, false);
        let mut dark = Part::new(enamel);
        field(&mut dark, WAY, [0.0, WIDE], [0.0, 3.6], 0.02, false);
        dark.tint = vec![[70, 66, 60, 255]; dark.at.len()];
        vec![one, dark]
    };
    let piece = Piece {
        far,
        solid: vec![
            solid([0.0; 3], [a, HIGH, back]),
            solid([z, 0.0, 0.0], [WIDE, HIGH, back]),
            solid([a, 0.0, back], [z, HIGH, back + 0.1]),
        ],
        ..Piece::new(name)
    };
    b.into_piece(piece)
}

/// How far light comes in.
const fn b_open(state: State) -> f32 {
    match state {
        State::Kept | State::Worn => 0.0,
        State::Broken => 0.2,
        State::Ruined => 0.5,
    }
}

/// What still lies in a show window: a floor of boards, steps, and what nobody took.
fn shown(b: &mut Build, u: Flat, low: f32, side: usize) {
    b.on(look::boards(), [150, 138, 122], |part| {
        floor(part, WAY, u, low, [0.1, 1.3], true);
    });
    b.on(look::plaster(), [96, 90, 80], |part| {
        field(part, WAY, u, [low, low + 1.1], 1.3, false);
    });
    for n in 0..2 {
        if b.gone([0.1, 0.35, 0.6, 0.8]) {
            continue;
        }
        let x = u[0] + (u[1] - u[0]) * (0.25 + 0.45 * count(n)) + 0.1 * count(side);
        let [wide, high] = [b.dice.from(0.18, 0.3), b.dice.from(0.18, 0.55)];
        b.on(look::boards(), [120, 104, 86], |part| {
            part.block([x, low + high / 2.0, 0.75], [wide, high / 2.0, 0.22], 0.01);
        });
    }
}

/// A door of glass in a frame, or what is left of it.
pub(super) fn door(b: &mut Build, u: Flat, y: Flat, d: f32, paint: Tint) {
    let ajar = b.gone([0.1, 0.3, 0.6, 0.8]);
    let metal = look::enamel(b.state);
    b.on(metal, grey(0.62), |part| {
        frame(part, WAY, u, y, [d - 0.02, d + 0.08], 0.06);
    });
    if b.gone([0.0, 0.0, 0.12, 0.45]) {
        return;
    }
    let turn = if ajar { b.dice.from(0.3, 1.2) } else { 0.0 };
    b.put([u[0] + 0.06, 0.0, d + 0.03], [0.0, -turn, 0.0], |b| {
        let leaf = [0.0, u[1] - u[0] - 0.12];
        b.on(metal, paint, |part| {
            frame(part, WAY, leaf, [y[0], y[1] - 0.06], [0.0, 0.04], 0.11);
            slab(part, WAY, leaf, [y[0] + 0.02, y[0] + 0.34], [0.004, 0.04]);
        });
        pane(
            b,
            WAY,
            [0.11, leaf[1] - 0.11],
            [y[0] + 0.34, y[1] - 0.17],
            0.02,
        );
        b.on(look::steel(), WHITE, |part| {
            part.tube(
                &[
                    ([leaf[1] - 0.06, 0.92, -0.05], 0.014),
                    ([leaf[1] - 0.06, 1.22, -0.05], 0.014),
                ],
                5,
            );
        });
    });
}

/// Cloth on a frame over the windows of a shop. It sags, and pieces of it are gone.
fn awning(b: &mut Build, u: Flat, y: f32, colour: Tint) {
    let steps = 10;
    let out = 1.5;
    let drop = 0.95;
    let iron = look::rust();
    let xs: Vec<f32> = places(u[0], u[1], steps).collect();
    b.on(iron, WHITE, |part| {
        for x in [u[0], f32::midpoint(u[0], u[1]), u[1]] {
            part.tube(
                &[
                    ([x, y, 0.0], 0.014),
                    ([x, y - drop, -out], 0.014),
                    ([x, y - drop, 0.0], 0.014),
                ],
                4,
            );
        }
        part.tube(
            &[
                ([u[0], y - drop, -out], 0.016),
                ([u[1], y - drop, -out], 0.016),
            ],
            4,
        );
    });
    for (n, pair) in xs.windows(2).enumerate() {
        if b.gone([0.0, 0.08, 0.45, 0.85]) {
            continue;
        }
        let sag = |x: f32| {
            let t = (x - u[0]) / (u[1] - u[0]);
            0.09 * (1.0 - (4.0 * t - (4.0 * t).floor() - 0.5).abs() * 2.0)
        };
        let striped = if n % 2 == 0 { colour } else { look::CREAM };
        let torn = if b.gone([0.0, 0.1, 0.4, 0.6]) {
            b.dice.from(0.2, 0.7)
        } else {
            0.0
        };
        b.on(look::cloth(), striped, |part| {
            let at = |x: f32, t: f32| {
                [
                    x,
                    y - drop * t - sag(x) * 4.0 * t * (1.0 - t) - 0.01,
                    -out * t,
                ]
            };
            let last = 1.0 - torn;
            for (t0, t1) in [(0.0, last * 0.5), (last * 0.5, last)] {
                let four = [
                    at(pair[0], t0),
                    at(pair[1], t0),
                    at(pair[1], t1),
                    at(pair[0], t1),
                ];
                face(part, &four, [0.0, 1.0, -0.6]);
            }
            if torn == 0.0 {
                let four = [
                    [pair[0], y - drop, -out],
                    [pair[1], y - drop, -out],
                    [pair[1], y - drop - 0.24, -out - 0.02],
                    [pair[0], y - drop - 0.24, -out - 0.02],
                ];
                face(part, &four, [0.0, 0.0, -1.0]);
            }
        });
    }
}

/// The back of a house: a wall with small windows, an iron door and pipes.
pub(super) fn rear(name: Name, style: Style, seed: u32) -> Piece {
    let state = name.state;
    let mut b = Build::new(&name.piece, state);
    let mut wall = Masonry::new(WAY, [36, 16]);
    wall.take(|at| (crate::form::cloud([at[0], at[1], 5.0], 1.7, seed) - b_least(state)) * 7.0);
    let mut windows = Vec::new();
    for u in [[4, 9], [26, 31]] {
        let hole = Hole { u, y: [7, 12] };
        if wall.open(&hole) {
            windows.push(hole);
        }
    }
    let way_out = Hole {
        u: [15, 21],
        y: [0, 8],
    };
    let has_door = seed.is_multiple_of(2) && wall.open(&way_out);
    let surface = style.wall(state);
    wall.draw(&mut b, surface, (look::brick(state), [170, 160, 150]));
    for hole in &windows {
        window(
            &mut b,
            WAY,
            hole,
            &Dress {
                wall: surface,
                kind: Kind::Steel([3, 3]),
                paint: look::DARK,
                sill: true,
                lintel: false,
            },
        );
        let [u, _] = hole.metres();
        b.on(look::rust(), WHITE, |part| {
            for x in places(u[0], u[1], 6) {
                part.tube(
                    &[
                        ([x, 7.0 * CELL[1], -0.03], 0.011),
                        ([x, 12.0 * CELL[1], -0.03], 0.011),
                    ],
                    4,
                );
            }
        });
    }
    if has_door {
        let [u, y] = way_out.metres();
        opening(&mut b, WAY, u, y, surface);
        b.on(look::enamel(State::Broken), [122, 128, 122], |part| {
            field(part, WAY, u, y, 0.16, false);
            for at in [0.5, 1.4] {
                slab(part, WAY, u, [at, at + 0.06], [0.12, 0.16]);
            }
        });
        b.on(look::concrete(), WHITE, |part| {
            fine(
                part,
                WAY,
                [u[0] - 0.2, u[1] + 0.2],
                [-0.1, 0.12],
                [-0.6, 0.1],
                0.02,
            );
        });
    }
    rooms(
        &mut b,
        WAY,
        &[0.0, WIDE],
        [0.05, HIGH - 0.3],
        2.6,
        b_open(state),
    );
    // A pipe that brings the rain from the roof ends here.
    b.on(look::rust(), WHITE, |part| {
        part.tube(
            &[
                ([WIDE - 0.5, HIGH, -0.09], 0.055),
                ([WIDE - 0.5, 0.35, -0.09], 0.055),
                ([WIDE - 0.5, 0.2, -0.26], 0.055),
            ],
            6,
        );
    });
    let shift = b.dice.from(0.0, 2.0);
    run(&mut b, WAY, [WIDE - 1.2, WIDE - 0.2], [2.4, 1.9], shift);
    splashed(&mut b, [0.0, WIDE], 0.0);
    weathered(&mut b, 9.0, seed);
    let mut far = Part::new(surface);
    field(&mut far, WAY, [0.0, WIDE], [0.0, HIGH], 0.0, false);
    far.tint = vec![[200, 194, 184, 255]; far.at.len()];
    let piece = Piece {
        far: vec![far],
        solid: vec![solid([0.0; 3], [WIDE, HIGH, THICK])],
        ..Piece::new(name)
    };
    b.into_piece(piece)
}

const fn b_least(state: State) -> f32 {
    match state {
        State::Kept => 9.0,
        State::Worn => 0.86,
        State::Broken => 0.74,
        State::Ruined => 0.66,
    }
}

/// What is in the middle opening of a [`grand`] front.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Middle {
    /// The same as in the others.
    Panes,
    /// Two doors that nobody can open.
    Doors,
    /// Nothing: [`leaves`] stand there.
    Way,
}

/// How wide the two leaves of a door are together.
pub(super) const LEAVES: f32 = 2.0 * MODULE - 1.02;

/// The two leaves of a door through which one goes.
pub(super) fn leaves(name: Name, paint: Tint) -> Piece {
    let mut b = Build::new(&name.piece, name.state);
    let half = LEAVES / 2.0;
    door(&mut b, [0.0, half], [0.02, 2.55], 0.02, paint);
    door(&mut b, [half, LEAVES], [0.02, 2.55], 0.02, paint);
    let solid = vec![solid([0.0; 3], [LEAVES, 2.55, 0.08])];
    let kind = crate::kit::Kind::Door;
    b.into_piece(Piece {
        kind,
        solid,
        ..Piece::new(name)
    })
}

/// A front of stone with three tall openings between piers: the lower floor of the tower and of the hotel. In the middle one
/// can be doors. Without `room` there is no dark room behind it, because one sees it from its own.
pub(super) fn grand(name: Name, middle_is: Middle, paint: Tint, room: bool) -> Piece {
    let state = name.state;
    let mut b = Build::new(&name.piece, state);
    let stone = look::stone();
    let pitch = 2.0 * MODULE;
    for n in 0..=3 {
        let x = count(n) * pitch;
        let u = [(x - 0.46).max(0.0), (x + 0.46).min(WIDE)];
        for (y, d) in [
            ([0.0, 0.7], -0.12),
            ([0.7, 1.9], -0.05),
            ([1.9, 3.1], -0.05),
            ([3.1, HIGH - 0.45], -0.05),
        ] {
            b.on(stone, WHITE, |part| {
                fine(part, WAY, u, [y[0] + 0.006, y[1] - 0.006], [d, 0.55], 0.018);
            });
        }
    }
    b.on(stone, WHITE, |part| {
        for pair in places(0.0, WIDE, 4).collect::<Vec<_>>().windows(2) {
            slab(
                part,
                WAY,
                [pair[0], pair[1]],
                [HIGH - 0.45, HIGH - 0.12],
                [-0.12, 0.6],
            );
            slab(
                part,
                WAY,
                [pair[0], pair[1]],
                [HIGH - 0.12, HIGH],
                [-0.24, 0.6],
            );
        }
    });
    for n in 0..3 {
        let u = [count(n) * pitch + 0.46, count(n + 1) * pitch - 0.46];
        let is_door = middle_is != Middle::Panes && n == 1;
        b.on(look::enamel(state), paint, |part| {
            frame(part, WAY, u, [0.0, HIGH - 0.45], [0.34, 0.44], 0.07);
            slab(part, WAY, u, [2.55, 2.78], [0.30, 0.44]);
            for x in places(u[0], u[1], 4).skip(1).take(3) {
                slab(
                    part,
                    WAY,
                    [x - 0.02, x + 0.02],
                    [2.78, HIGH - 0.5],
                    [0.35, 0.42],
                );
            }
            if !is_door {
                fine(part, WAY, u, [0.0, 0.62], [0.30, 0.44], 0.012);
            }
        });
        for pair in places(u[0] + 0.03, u[1] - 0.03, 4)
            .collect::<Vec<_>>()
            .windows(2)
        {
            pane(&mut b, WAY, [pair[0], pair[1]], [2.78, HIGH - 0.52], 0.40);
        }
        if is_door && middle_is != Middle::Doors {
            continue;
        }
        if is_door {
            let middle = f32::midpoint(u[0], u[1]);
            door(&mut b, [u[0] + 0.05, middle], [0.02, 2.55], 0.38, paint);
            door(&mut b, [middle, u[1] - 0.05], [0.02, 2.55], 0.38, paint);
        } else if b.gone([0.0, 0.1, 0.3, 0.2]) {
            boarded(&mut b, WAY, u, [0.62, 2.55], 0.34);
        } else {
            pane(&mut b, WAY, [u[0] + 0.07, u[1] - 0.07], [0.62, 2.55], 0.40);
        }
    }
    if room {
        let y = [0.02, HIGH - 0.4];
        rooms(&mut b, WAY, &[0.0, WIDE], y, 5.2, b_open(state));
    }
    splashed(&mut b, [0.0, 0.46], -0.12);
    splashed(&mut b, [WIDE - 0.46, WIDE], -0.12);
    weathered(&mut b, 7.0, 25);
    let mut far = Part::new(stone);
    field(&mut far, WAY, [0.0, WIDE], [0.0, HIGH], 0.0, false);
    far.tint = vec![[150, 144, 134, 255]; far.at.len()];
    let piece = Piece {
        far: vec![far],
        solid: vec![solid([0.0; 3], [WIDE, HIGH, 0.6])],
        ..Piece::new(name)
    };
    b.into_piece(piece)
}

/// A strut from one point to another.
pub(super) fn strut(
    b: &mut Build,
    surface: (Surface, Tint),
    from: [f32; 3],
    to: [f32; 3],
    [wide, high]: Flat,
) {
    b.on(surface.0, surface.1, |part| {
        bar(part, &boxed(wide, high, 0.0), from, to, [0.0, 1.0, 0.02]);
    });
}

/// The ground floor of a corner that goes round: glass between thin bars from the hip to above the head, and a band for a name.
pub(super) fn round(name: Name, radius: f32, front: Tint, seed: u32) -> Piece {
    let state = name.state;
    let mut b = Build::new(&name.piece, state);
    let way = Way::Round(radius);
    let long = way.long(0.0);
    let enamel = look::enamel(state);
    b.on(enamel, front, |part| {
        field(part, way, [0.0, long], [0.0, 0.6], 0.02, false);
        field(part, way, [0.0, long], [3.1, 4.1], 0.04, false);
    });
    b.on(look::steel(), WHITE, |part| {
        slab(part, way, [0.0, long], [0.6, 0.68], [-0.06, 0.12]);
        slab(part, way, [0.0, long], [3.02, 3.12], [-0.04, 0.12]);
    });
    b.on(look::concrete(), WHITE, |part| {
        slab(part, way, [0.0, long], [4.1, 4.28], [-0.95, 0.1]);
        field(part, way, [0.0, long], [4.28, HIGH], 0.0, false);
    });
    let panes = 9;
    let us: Vec<f32> = places(0.0, long, panes).collect();
    for pair in us.windows(2) {
        let u = [pair[0], pair[1]];
        b.on(look::steel(), WHITE, |part| {
            frame(part, way, u, [0.68, 3.02], [0.05, 0.11], 0.035);
        });
        if b.gone([0.0, 0.08, 0.25, 0.25]) {
            boarded(&mut b, way, u, [0.68, 3.0], 0.03);
        } else {
            pane(
                &mut b,
                way,
                [u[0] + 0.035, u[1] - 0.035],
                [0.72, 2.98],
                0.08,
            );
        }
    }
    rooms(
        &mut b,
        way,
        &[0.0, long],
        [0.02, 3.6],
        radius * 0.7,
        b_open(state),
    );
    weathered(&mut b, 7.0, seed);
    let mut far = Part::new(enamel);
    field(&mut far, way, [0.0, long], [0.0, HIGH], 0.0, false);
    far.tint = vec![[120, 116, 106, 255]; far.at.len()];
    let piece = Piece {
        far: vec![far],
        solid: vec![solid(
            [radius * 0.3, 0.0, radius * 0.3],
            [radius, HIGH, radius],
        )],
        ..Piece::new(name)
    };
    b.into_piece(piece)
}
