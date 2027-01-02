// SPDX-License-Identifier: GPL-3.0-only

//! A porch: a floor of narrow boards on piers, posts, a rail with bars, and a low roof of corrugated steel.
//!
//! Its front edge is at Z 0 and the wall of the house at [`DEEP`]. Y 0 is the ground.

use super::timber::{Board, Dice, End, Heap, Point, STUD, facing, mix, plus, quad, unit};
use super::{FLOOR, Paint, bare_wood, seldom, zinc};
use crate::kit::{MODULE, Material, Part, Solid, State, Surface};
use crate::map::noise::{noise, smooth};

/// How deep it is: 6 feet.
pub(super) const DEEP: f32 = 1.5 * MODULE;
/// Its floor is a step below that of the house.
pub(super) const TOP: f32 = FLOOR - 0.065;
/// Where its roof lies on the beam at the front, and where it meets the wall.
const EDGE: f32 = 2.66;
const WALL: f32 = 3.02;

const FRONT: Point = [0.0, 0.0, -1.0];
const UP: Point = [0.0, 1.0, 0.0];

/// How many boards of a porch are gone, stand up, and have broken.
const fn harm(state: State) -> [f32; 3] {
    match state {
        State::Kept => [0.0, 0.03, 0.0],
        State::Worn => [0.025, 0.10, 0.03],
        State::Broken => [0.14, 0.20, 0.10],
        State::Ruined => [0.40, 0.25, 0.20],
    }
}

/// One or two modules of the floor, with the board along its front and a skirt of boards below. `sides` says at which end it
/// is closed: that at X 0 and the other one.
pub(super) fn floor(
    heap: &mut Heap,
    dice: &mut Dice,
    paint: &Paint,
    state: State,
    modules: u8,
    sides: [bool; 2],
) {
    let width = f32::from(modules) * MODULE;
    let [gone, warped, broke] = harm(state);
    let grey = Surface::new(Material::PaintedBoards, worse(state))
        .colour([128, 124, 114])
        .seed(3);
    let count = 13 * modules;
    let each = width / f32::from(count);
    for n in 0..count {
        let x = each * (f32::from(n) + 0.5);
        // People went from the steps to the door, and there the boards are worn.
        if dice.hits(gone) {
            continue;
        }
        let up = if dice.hits(warped) {
            dice.of(0.004, 0.022)
        } else {
            dice.of(0.0, 0.003)
        };
        let over = -0.030 + dice.off(0.006);
        let ends = [
            if dice.hits(broke) {
                End::Broken
            } else {
                End::Sawn
            },
            End::Hidden,
        ];
        Board::new(
            [x, TOP - 0.022, over],
            [x, TOP - 0.022 + up * 0.3, DEEP + 0.01],
            UP,
            each - 0.005,
            0.022,
        )
        .ends(ends)
        .bent([0.0, up, 0.0])
        .light(dice.of(0.78, 1.0))
        .add(heap.on(grey), dice);
    }
    // Beams below, for whoever looks through a gap, and the dark earth.
    let bare = bare_wood(state);
    for z in [0.08, DEEP / 2.0, DEEP - 0.06] {
        Board::new(
            [0.0, TOP - 0.10, z + 0.019],
            [width, TOP - 0.10, z + 0.019],
            FRONT,
            0.14,
            0.038,
        )
        .beam()
        .ends([End::Hidden; 2])
        .light(0.35)
        .add(heap.on(bare), dice);
    }
    let earth = heap.on(Surface::new(Material::DryEarth, State::Worn));
    facing(
        earth,
        [
            [0.0, 0.012, 0.03],
            [width, 0.012, 0.03],
            [width, 0.012, DEEP],
            [0.0, 0.012, DEEP],
        ],
        UP,
        0.22,
    );
    skirt(heap, dice, paint, state, [0.0, 0.0], [width, 0.0]);
    if sides[0] {
        skirt(heap, dice, paint, state, [0.0, DEEP], [0.0, 0.0]);
    }
    if sides[1] {
        skirt(heap, dice, paint, state, [width, 0.0], [width, DEEP]);
    }
    let points = [
        [0.0, -0.2, 0.0],
        [width, -0.2, 0.0],
        [0.0, -0.2, DEEP],
        [width, -0.2, DEEP],
        [0.0, TOP, 0.0],
        [width, TOP, 0.0],
        [0.0, TOP, DEEP],
        [width, TOP, DEEP],
    ];
    heap.solid.push(Solid::Hull(points.to_vec()));
    under_a_roof(heap);
}

/// The next worse state: feet and rain are harder on a floor than on a wall.
const fn worse(state: State) -> State {
    match state {
        State::Kept => State::Worn,
        State::Worn => State::Broken,
        _ => State::Ruined,
    }
}

/// The board along an edge, and upright boards with gaps below it. It goes from one place on the ground to another, and looks to
/// the left of that way.
fn skirt(
    heap: &mut Heap,
    dice: &mut Dice,
    paint: &Paint,
    state: State,
    from: [f32; 2],
    to: [f32; 2],
) {
    let way = [to[0] - from[0], to[1] - from[1]];
    let long = (way[0] * way[0] + way[1] * way[1]).sqrt();
    let along = [way[0] / long, 0.0, way[1] / long];
    // To the left, seen from above: from the west to the east that is the north.
    let out = [along[2], 0.0, -along[0]];
    let at = |s: f32, y: f32, off: f32| plus(plus([from[0], y, from[1]], along, s), out, off);
    let trim = heap.on(paint.trim(state));
    Board::new(
        at(-0.012, TOP - 0.105, 0.0),
        at(long + 0.012, TOP - 0.105, 0.0),
        out,
        0.150,
        0.022,
    )
    .add(trim, dice);
    let [gone, warped, broke] = harm(state);
    let bare = bare_wood(state);
    let mut s = 0.05;
    while s < long - 0.03 {
        if !dice.hits(gone * 1.4) {
            let lean = if dice.hits(warped) {
                dice.off(0.035)
            } else {
                dice.off(0.004)
            };
            let ends = [
                if dice.hits(broke * 1.5) {
                    End::Broken
                } else {
                    End::Sawn
                },
                End::Hidden,
            ];
            Board::new(
                at(s + lean, -0.06, -0.020),
                at(s, TOP - 0.10, -0.020),
                out,
                0.086,
                0.016,
            )
            .ends(ends)
            .light(dice.of(0.62, 0.9))
            .add(heap.on(bare), dice);
        }
        s += 0.104;
    }
}

/// Shade below a roof, and dust where nobody steps.
fn under_a_roof(heap: &mut Heap) {
    heap.soiled(|[x, y, z], normal| {
        let back = smooth(z, 0.2, DEEP) * 0.22;
        let dust = if normal[1] > 0.5 {
            smooth(noise([x * 1.7, z * 1.3 + 4.0], 71), 0.45, 0.8) * 0.5
        } else {
            0.0
        };
        let low = smooth(0.25 - y, 0.0, 0.25) * 0.4;
        let light = 1.0 - back;
        [
            light * mix(1.0, 0.86, low),
            light * mix(1.0, 0.92, dust) * mix(1.0, 0.76, low),
            light * mix(1.0, 0.76, dust) * mix(1.0, 0.63, low),
        ]
    });
}

/// A post from the floor to the beam: a foot, a shaft whose edges are cut off, a head, and two braces.
pub(super) fn post(heap: &mut Heap, dice: &mut Dice, paint: &Paint, state: State) {
    let trim = heap.on(paint.trim(state));
    let high = EDGE - 0.20;
    let lean = match state {
        State::Kept => 0.0,
        State::Worn => dice.off(0.010),
        State::Broken | State::Ruined => dice.off(0.035),
    };
    let z = 0.115;
    let mut four = |from: Point, to: Point, wide: f32, light: f32| {
        // Its back is half of its thickness behind its middle.
        let shift = [0.0, 0.0, wide / 2.0];
        Board::new(
            plus(from, shift, 1.0),
            plus(to, shift, 1.0),
            FRONT,
            wide,
            wide,
        )
        .beam()
        .ends([End::Hidden; 2])
        .light(light)
        .add(trim, dice);
    };
    four([0.0, TOP, z], [lean, high, z], 0.092, 1.0);
    four([0.0, TOP, z], [lean * 0.06, TOP + 0.17, z], 0.132, 0.9);
    four([lean * 0.94, high - 0.13, z], [lean, high, z], 0.120, 0.9);
    let mut small = |y: f32, half: f32, tall: f32| {
        let at = [lean * (y - TOP) / (high - TOP), y, z];
        let corners = [[-half, -half], [half, -half], [half, half], [-half, half]];
        for n in 0..4 {
            let [a, b] = [corners[n], corners[(n + 1) % 4]];
            let looks = unit([a[0] + b[0], 0.0, a[1] + b[1]]);
            let from = plus(at, [a[0], 0.0, a[1]], 1.0);
            let to = plus(at, [b[0], 0.0, b[1]], 1.0);
            facing(
                trim,
                [from, to, plus(to, UP, tall), plus(from, UP, tall)],
                looks,
                0.95,
            );
        }
        let top = corners.map(|[x, z]| plus(at, [x, tall, z], 1.0));
        facing(trim, top, UP, 0.9);
        facing(
            trim,
            top.map(|at| plus(at, UP, -tall)),
            [0.0, -1.0, 0.0],
            0.5,
        );
    };
    small(TOP + 0.17, 0.076, 0.022);
    small(high - 0.152, 0.070, 0.022);
    if state != State::Ruined {
        for side in [-1.0_f32, 1.0] {
            if dice.hits(harm(state)[0] * 3.0) {
                continue;
            }
            let from = [lean + side * 0.04, high - 0.42, z + 0.02];
            let to = [lean + side * 0.40, high - 0.02, z + 0.02];
            Board::new(from, to, FRONT, 0.075, 0.040)
                .beam()
                .ends([End::Hidden; 2])
                .light(0.92)
                .add(trim, dice);
        }
    }
    heap.holds([-0.06, TOP, z - 0.06], [0.06, high, z + 0.06]);
}

/// The rail between two posts that are so far from each other. Bars are missing, and a loose one leans on the next.
pub(super) fn rail(heap: &mut Heap, dice: &mut Dice, paint: &Paint, state: State, modules: f32) {
    let [left, right] = [0.05, modules * MODULE - 0.05];
    let z = 0.115;
    let [gone, warped, broke] = harm(state);
    let trim = heap.on(paint.trim(state));
    let drop = if state >= State::Broken {
        dice.of(0.02, 0.12)
    } else {
        dice.off(0.008)
    };
    let hidden = [End::Hidden; 2];
    let [low, high] = [TOP + 0.11, TOP + 0.84];
    Board::new(
        [left, high, z],
        [right, high - drop, z],
        unit([0.0, 1.0, -0.06]),
        0.098,
        0.036,
    )
    .beam()
    .ends(hidden)
    .add(trim, dice);
    Board::new(
        [left, high - 0.050, z + 0.02],
        [right, high - 0.050 - drop, z + 0.02],
        FRONT,
        0.062,
        0.036,
    )
    .beam()
    .ends(hidden)
    .light(0.9)
    .add(trim, dice);
    Board::new(
        [left, low, z + 0.02],
        [right, low, z + 0.02],
        FRONT,
        0.070,
        0.036,
    )
    .beam()
    .ends(hidden)
    .light(0.95)
    .add(trim, dice);
    let mut x = left + 0.075;
    while x < right - 0.03 {
        if !dice.hits(gone * 2.6) {
            let lean = if dice.hits(warped * 0.6) {
                dice.off(0.07)
            } else {
                dice.off(0.002)
            };
            let part = (x - left) / (right - left);
            let ends = [
                End::Hidden,
                if dice.hits(broke) {
                    End::Broken
                } else {
                    End::Hidden
                },
            ];
            let top = if ends[1] == End::Broken {
                dice.of(0.2, 0.55)
            } else {
                high - 0.07 - low - drop * part
            };
            Board::new(
                [x, low + 0.03, z + 0.016],
                [x + lean, low + 0.03 + top, z + 0.016],
                FRONT,
                0.032,
                0.032,
            )
            .beam()
            .ends(ends)
            .light(dice.of(0.85, 1.0))
            .add(trim, dice);
        }
        x += 0.112;
    }
    heap.holds([left, TOP, z - 0.04], [right, high, z + 0.04]);
}

/// One or two modules of the roof: a beam, rafters, and sheets of corrugated steel with real waves.
pub(super) fn roof(heap: &mut Heap, dice: &mut Dice, paint: &Paint, state: State, modules: u8) {
    let width = f32::from(modules) * MODULE;
    let trim = heap.on(paint.trim(state));
    let hidden = [End::Hidden; 2];
    let down = if state >= State::Broken { 0.045 } else { 0.012 };
    Board::new(
        [0.0, EDGE - 0.115, 0.160],
        [width, EDGE - 0.115, 0.160],
        FRONT,
        0.17,
        0.090,
    )
    .beam()
    .ends(hidden)
    .bent([0.0, -down, 0.0])
    .add(trim, dice);
    let slope = (WALL - EDGE) / DEEP;
    let over = -0.26;
    let high = |z: f32| EDGE + slope * z;
    let mut x = STUD * 0.75;
    while x < width {
        Board::new(
            [x - 0.019, high(over) - 0.035, over + 0.05],
            [x - 0.019, high(DEEP) - 0.035, DEEP],
            [1.0, 0.0, 0.0],
            0.088,
            0.038,
        )
        .beam()
        .ends([End::Sawn, End::Hidden])
        .light(dice.of(0.6, 0.8))
        .add(trim, dice);
        x += 1.5 * STUD;
    }
    // Sheets of two feet, that lie over each other.
    let steel = Surface::new(Material::CorrugatedMetal, seldom(worse(state)));
    let away = unit([0.0, 1.0, -slope]);
    let sheet = MODULE / 2.0;
    for number in 0..2 * modules {
        if state >= State::Broken && dice.hits(0.2) {
            continue;
        }
        let left = sheet * f32::from(number);
        let slip = [dice.off(0.03), dice.off(0.012)];
        let lift = if dice.hits(harm(state)[1]) {
            dice.of(0.02, 0.09)
        } else {
            0.0
        };
        let twist = dice.off(0.004);
        let part = heap.on(steel);
        let pitch = 0.0677;
        let waves = 9_u8;
        let steps = waves * 4;
        let wave = |n: u8| -> [f32; 2] {
            // The height of a wave and its slope, at a quarter of it.
            match n % 4 {
                0 => [0.0, 1.0],
                1 => [1.0, 0.0],
                2 => [0.0, -1.0],
                _ => [-1.0, 0.0],
            }
        };
        for n in 0..steps {
            let place = |n: u8, z: f32| -> (Point, Point) {
                let [up, leans] = wave(n);
                let x = left - 0.02 + pitch * f32::from(n) / 4.0;
                let across = f32::from(n) / f32::from(steps);
                let front = smooth(z, 0.9, over);
                let out = 0.022
                    + 0.0085 * up
                    + 0.004 * f32::from(number % 2)
                    + front * lift * (0.4 + 0.6 * across)
                    + twist * across;
                let at = plus([x, high(z), z], away, out);
                (at, unit(plus(away, [1.0, 0.0, 0.0], -leans * 0.62)))
            };
            let [front, back] = [over + slip[0], DEEP + 0.01];
            let middle = f32::midpoint(front, back);
            for [near, far] in [[front, middle], [middle, back]] {
                let four = [
                    place(n + 1, near),
                    place(n, near),
                    place(n, far),
                    place(n + 1, far),
                ];
                let uv = |(at, _): (Point, Point)| {
                    [
                        -at[0] / 2.4384,
                        (0.3 + f32::from(number) * 0.31) - at[2] / 2.4384,
                    ]
                };
                quad(
                    part,
                    four.map(|one| one.0),
                    four.map(|one| one.1),
                    four.map(uv),
                    [1.0, 1.0, 1.0, 1.0],
                );
                let four = [four[1], four[0], four[3], four[2]];
                quad(
                    part,
                    four.map(|one| plus(one.0, away, -0.0015)),
                    four.map(|one| one.1.map(|n| -n)),
                    four.map(uv),
                    [0.42; 4],
                );
            }
        }
    }
    // The strip that closes the gap at the wall.
    let zinc = heap.on(zinc(state));
    let lap = [
        [width, high(DEEP) + 0.028, DEEP - 0.09],
        [0.0, high(DEEP) + 0.028, DEEP - 0.09],
        [0.0, high(DEEP) + 0.10, DEEP - 0.017],
        [width, high(DEEP) + 0.10, DEEP - 0.017],
    ];
    facing(zinc, lap, unit([0.0, 1.0, -1.0]), 0.9);
    let hull = [0.0, width].into_iter().flat_map(|x| {
        [
            [x, high(over), over],
            [x, high(DEEP), DEEP],
            [x, high(over) - 0.05, over],
            [x, high(DEEP) - 0.05, DEEP],
        ]
    });
    heap.solid.push(Solid::Hull(hull.collect()));
}

/// The side of the porch roof, closed with boards.
pub(super) fn cheek(heap: &mut Heap, dice: &mut Dice, paint: &Paint, state: State, right: bool) {
    let trim = heap.on(paint.trim(state));
    let slope = (WALL - EDGE) / DEEP;
    let (side, x) = if right { (1.0, 0.0) } else { (-1.0, 0.0) };
    let looks = [side, 0.0, 0.0];
    Board::new(
        [x, EDGE - 0.115, 0.07],
        [x, EDGE - 0.115, DEEP],
        looks,
        0.17,
        0.045,
    )
    .beam()
    .ends([End::Hidden; 2])
    .add(trim, dice);
    let high = |z: f32| EDGE + slope * z;
    Board::new(
        [x + side * 0.02, high(-0.27) - 0.028, -0.27],
        [x + side * 0.02, high(DEEP) - 0.028, DEEP],
        looks,
        0.115,
        0.022,
    )
    .beam()
    .add(trim, dice);
    // Boards fill the narrow triangle between the two.
    let body = heap.on(paint.body(state));
    let points = [
        [x, EDGE - 0.04, 0.10],
        [x, EDGE - 0.04, DEEP],
        [x, high(DEEP) - 0.03, DEEP],
        [x, high(0.10) - 0.03, 0.10],
    ];
    facing(body, points, looks, 0.8);
    facing(body, points, looks.map(|n: f32| -n), 0.4);
}

/// The roof from afar.
pub(super) fn far(state: State, modules: u8) -> Vec<Part> {
    let mut heap = Heap::default();
    let width = f32::from(modules) * MODULE;
    let steel = heap.on(Surface::new(
        Material::CorrugatedMetal,
        seldom(worse(state)),
    ));
    let at = [
        [width, EDGE, 0.0],
        [0.0, EDGE, 0.0],
        [0.0, WALL, DEEP],
        [width, WALL, DEEP],
    ];
    facing(steel, at, UP, 0.95);
    facing(
        steel,
        at.map(|at| plus(at, UP, -0.12)),
        [0.0, -1.0, 0.0],
        0.4,
    );
    heap.parts
}
