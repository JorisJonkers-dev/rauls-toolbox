// SPDX-License-Identifier: GPL-3.0-only

//! Windows and doors: frames, sashes, panes that are whole or not, curtains behind them and boards over them.

use super::timber::{
    Board, Dice, End, Heap, Point, facing, mix, one_board, plane, planed, plus, quad, unit,
};
use super::walls::{Hole, Siding, streaks};
use super::{Paint, bare_wood, brass, rust, seldom};
use crate::kit::{MODULE, Material, Part, STOREY, State, Surface};

const FRONT: Point = [0.0, 0.0, -1.0];
const UP: Point = [0.0, 1.0, 0.0];
const DOWN: Point = [0.0, -1.0, 0.0];

/// The window in the middle of a piece of two modules: 2 feet 8 by 4 feet 6, with its head as high as that of a door.
pub(super) const WINDOW: Hole = Hole {
    x: [MODULE - 0.4064, MODULE + 0.4064],
    y: [0.6604, 2.032],
};
/// The door in the middle of a piece of one module: 3 feet by 6 feet 8.
pub(super) const DOOR: Hole = Hole {
    x: [0.1524, 1.0668],
    y: [0.0, 2.032],
};

/// What is in a window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(super) enum Glass {
    /// Every pane, with dirt on it and a curtain behind.
    Whole,
    /// A pane or two are broken.
    Cracked,
    /// Only shards in the frame.
    Out,
    /// Somebody nailed boards over it.
    Boarded,
}

impl Glass {
    pub(super) const fn word(self) -> &'static str {
        match self {
            Self::Whole => "whole",
            Self::Cracked => "cracked",
            Self::Out => "out",
            Self::Boarded => "boarded",
        }
    }
}

/// A piece of wall with a window.
pub(super) fn wall(heap: &mut Heap, dice: &mut Dice, paint: &Paint, state: State, glass: Glass) {
    let width = 2.0 * MODULE;
    Siding {
        surface: paint.body(state),
        width,
        height: STOREY,
        holes: &[WINDOW],
        edges: None,
        state,
    }
    .add(heap, dice);
    window(heap, dice, paint, state, WINDOW, glass);
    let [low, _] = WINDOW.y;
    let below = [WINDOW.x[0] - 0.12, WINDOW.x[1] + 0.12];
    streaks(
        heap,
        Material::WaterRuns,
        below,
        [low - 0.62, low - 0.10],
        0.0165,
        1.0,
    );
    heap.holds([0.0, 0.0, 0.0], [width, STOREY, 0.12]);
}

/// A window in an opening, with all that carpenters put around it.
pub(super) fn window(
    heap: &mut Heap,
    dice: &mut Dice,
    paint: &Paint,
    state: State,
    hole: Hole,
    glass: Glass,
) {
    let [left, right] = hole.x;
    let [low, high] = hole.y;
    behind(heap, dice, hole, glass);
    let trim = heap.on(paint.trim(state));
    let hidden = [End::Hidden; 2];
    // The sides of the opening.
    for (x, looks) in [(left, 1.0), (right, -1.0)] {
        let at = [
            [x, low, -0.02],
            [x, low, 0.11],
            [x, high, 0.11],
            [x, high, -0.02],
        ];
        planed(trim, at, [looks, 0.0, 0.0], 0.55);
    }
    planed(
        trim,
        [
            [left, high, -0.02],
            [left, high, 0.11],
            [right, high, 0.11],
            [right, high, -0.02],
        ],
        DOWN,
        0.45,
    );
    // The casing, a cap over it that keeps the rain off, and the sill with its apron.
    let loose = if state >= State::Broken { 0.02 } else { 0.0025 };
    for x in [left - 0.052, right + 0.052] {
        let slip = dice.off(loose);
        Board::new(
            [x + slip, low - 0.01, 0.0],
            [x - slip, high + 0.002, 0.0],
            FRONT,
            0.105,
            0.027,
        )
        .ends(hidden)
        .light(dice.of(0.93, 1.0))
        .add(trim, dice);
    }
    let [out_left, out_right] = [left - 0.118, right + 0.118];
    Board::new(
        [out_left, high + 0.066, 0.0],
        [out_right, high + 0.066 + dice.off(loose), 0.0],
        FRONT,
        0.128,
        0.031,
    )
    .add(trim, dice);
    Board::new(
        [out_left - 0.018, high + 0.134, -0.026],
        [out_right + 0.018, high + 0.134, -0.026],
        unit([0.0, 1.0, -0.18]),
        0.056,
        0.016,
    )
    .beam()
    .add(trim, dice);
    Board::new(
        [out_left - 0.02, low - 0.030, -0.018],
        [out_right + 0.02, low - 0.030 + dice.off(loose), -0.018],
        unit([0.0, 1.0, -0.20]),
        0.128,
        0.036,
    )
    .beam()
    .light(0.96)
    .add(trim, dice);
    Board::new(
        [out_left + 0.02, low - 0.078, 0.0],
        [out_right - 0.02, low - 0.078, 0.0],
        FRONT,
        0.088,
        0.021,
    )
    .light(0.9)
    .add(trim, dice);

    // Two sashes, the upper one further out.
    let half = f32::midpoint(low, high);
    let stuck = if state >= State::Worn && dice.hits(0.35) {
        dice.of(0.03, 0.16)
    } else {
        0.0
    };
    sash(
        heap,
        dice,
        paint,
        state,
        [left, right],
        [half - 0.018, high],
        0.028,
        glass,
        0,
    );
    sash(
        heap,
        dice,
        paint,
        state,
        [left, right],
        [low + stuck, half + 0.018 + stuck],
        0.066,
        glass,
        1,
    );
    if glass == Glass::Boarded {
        boards(heap, dice, state, hole);
    }
}

/// A frame with a bar across its middle and two panes.
#[allow(
    clippy::too_many_arguments,
    reason = "a sash is made in one place, twice"
)]
pub(super) fn sash(
    heap: &mut Heap,
    dice: &mut Dice,
    paint: &Paint,
    state: State,
    [left, right]: [f32; 2],
    [low, high]: [f32; 2],
    z: f32,
    glass: Glass,
    number: u32,
) {
    let trim = heap.on(paint.trim(state));
    let hidden = [End::Hidden; 2];
    let back = z + 0.034;
    for x in [left + 0.024, right - 0.024] {
        Board::new([x, low, back], [x, high, back], FRONT, 0.047, 0.034)
            .ends(hidden)
            .beam()
            .light(0.93)
            .add(trim, dice);
    }
    let foot = if number == 1 { 0.074 } else { 0.036 };
    let [inner_low, inner_high] = [low + foot, high - 0.040];
    for (y, wide) in [(low + foot / 2.0, foot), (high - 0.020, 0.040)] {
        Board::new(
            [left + 0.046, y, back],
            [right - 0.046, y, back],
            FRONT,
            wide,
            0.034,
        )
        .ends(hidden)
        .beam()
        .light(0.95)
        .add(trim, dice);
    }
    let bar = f32::midpoint(inner_low, inner_high);
    Board::new(
        [left + 0.046, bar, back - 0.004],
        [right - 0.046, bar, back - 0.004],
        FRONT,
        0.022,
        0.026,
    )
    .ends(hidden)
    .beam()
    .add(trim, dice);
    let panes = [[inner_low, bar - 0.010], [bar + 0.010, inner_high]];
    for pane in panes {
        let hole = Hole {
            x: [left + 0.046, right - 0.046],
            y: pane,
        };
        let broken = match glass {
            Glass::Whole => false,
            Glass::Cracked => dice.hits(0.45),
            Glass::Out => dice.hits(0.88),
            Glass::Boarded => dice.hits(0.6),
        };
        let part = heap.on(Surface::new(Material::Glass, seldom(state)).seed(2));
        if broken {
            shards(part, dice, hole, z + 0.018);
        } else {
            let [[a, b], [c, d]] = [hole.x, hole.y];
            let z = z + 0.018;
            let at = [[b, c, z], [a, c, z], [a, d, z], [b, d, z]];
            // A pane has the whole picture, with the dirt in its corners.
            quad(
                part,
                at,
                [FRONT; 4],
                [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
                [1.0; 4],
            );
        }
    }
}

/// What the frame still holds of a pane: teeth of glass from its edge.
fn shards(part: &mut Part, dice: &mut Dice, hole: Hole, z: f32) {
    let [[left, right], [low, high]] = [hole.x, hole.y];
    let middle = [
        mix(left, right, dice.of(0.35, 0.65)),
        mix(low, high, dice.of(0.45, 0.75)),
    ];
    let corners = [[right, low], [left, low], [left, high], [right, high]];
    let mut round = Vec::new();
    for (number, corner) in corners.iter().enumerate() {
        let next = corners[(number + 1) % 4];
        for step in 0..3_u8 {
            let part = (f32::from(step) + if step == 0 { 0.0 } else { dice.off(0.25) }) / 3.0;
            round.push([mix(corner[0], next[0], part), mix(corner[1], next[1], part)]);
        }
    }
    let uv = |[x, y]: [f32; 2]| [(right - x) / (right - left), (high - y) / (high - low)];
    for (number, at) in round.iter().enumerate() {
        let next = round[(number + 1) % round.len()];
        // More of it stays at the foot.
        let deep = if f32::midpoint(at[1], next[1]) < mix(low, high, 0.3) {
            0.75
        } else {
            0.45
        };
        if dice.hits(0.25) {
            continue;
        }
        let along = dice.of(0.2, 0.8);
        let edge = [mix(at[0], next[0], along), mix(at[1], next[1], along)];
        let reach = dice.of(0.12, deep);
        let tip = [
            mix(edge[0], middle[0], reach),
            mix(edge[1], middle[1], reach),
        ];
        let first = u32::try_from(part.at.len()).expect("a part has few points");
        for point in [*at, next, tip] {
            part.tint.resize(part.at.len(), [255; 4]);
            part.at.push([point[0], point[1], z]);
            part.normals.push(FRONT);
            part.uv.push(uv(point));
            part.tint.push([255; 4]);
        }
        part.triangles.push([first, first + 1, first + 2]);
    }
}

/// A dark room behind a window, and what is left of the curtains.
fn behind(heap: &mut Heap, dice: &mut Dice, hole: Hole, glass: Glass) {
    let [[left, right], [low, high]] = [hole.x, hole.y];
    let [left, right, low, high] = [left - 0.25, right + 0.25, low - 0.2, high + 0.15];
    let [near, deep] = [0.112, 0.75];
    let room = heap.on(bare_wood(State::Worn));
    plane(
        room,
        [
            [right, low, deep],
            [left, low, deep],
            [left, high, deep],
            [right, high, deep],
        ],
        0.05,
    );
    for (x, looks) in [(left, 1.0), (right, -1.0)] {
        let at = [
            [x, low, near],
            [x, low, deep],
            [x, high, deep],
            [x, high, near],
        ];
        facing(room, at, [looks, 0.0, 0.0], 0.07);
    }
    facing(
        room,
        [
            [left, low, near],
            [right, low, near],
            [right, low, deep],
            [left, low, deep],
        ],
        UP,
        0.09,
    );
    facing(
        room,
        [
            [left, high, deep],
            [right, high, deep],
            [right, high, near],
            [left, high, near],
        ],
        DOWN,
        0.04,
    );

    if glass == Glass::Boarded {
        return;
    }
    let colours = [
        [176, 158, 122],
        [148, 120, 98],
        [128, 142, 128],
        [170, 128, 112],
    ];
    let colour = colours[dice.one(4) as usize];
    let cloth = heap.on(Surface::new(Material::Cotton, State::Broken).colour(colour));
    let [inner_left, inner_right] = [hole.x[0] - 0.06, hole.x[1] + 0.06];
    let wide = inner_right - inner_left;
    for side in 0..2_u8 {
        if glass == Glass::Out && dice.hits(0.4) {
            continue;
        }
        let covers = dice.of(0.22, 0.46) * wide;
        let (from, sign) = if side == 0 {
            (inner_left, 1.0)
        } else {
            (inner_right, -1.0)
        };
        let foot = if dice.hits(0.3) {
            low + dice.of(0.3, 0.8)
        } else {
            low + 0.12
        };
        curtain(cloth, dice, from, sign * covers, [foot, high - 0.12]);
    }
}

/// A curtain in folds from a rod, from `x` so far to one side. Its foot is torn.
fn curtain(part: &mut Part, dice: &mut Dice, x: f32, wide: f32, [low, high]: [f32; 2]) {
    const FOLDS: u8 = 12;
    let mut line = Vec::new();
    for step in 0..=FOLDS {
        let part = f32::from(step) / f32::from(FOLDS);
        let deep = if step % 2 == 0 {
            0.0
        } else {
            dice.of(0.030, 0.055)
        };
        line.push((x + wide * part, 0.150 + deep, low + dice.of(0.0, 0.10)));
    }
    for pair in line.windows(2) {
        let [(a, a_deep, a_low), (b, b_deep, b_low)] = [pair[0], pair[1]];
        // Seen from the street.
        let mut at = [
            [b, b_low, b_deep],
            [a, a_low, a_deep],
            [a, high, a_deep],
            [b, high, b_deep],
        ];
        if wide < 0.0 {
            at = [at[1], at[0], at[3], at[2]];
        }
        // A fold that lies further back is darker.
        let light = |deep: f32| mix(0.62, 0.36, (deep - 0.150) / 0.055);
        let from = part.at.len();
        plane(part, at, 1.0);
        for number in from..part.at.len() {
            part.tint[number] = super::timber::grey(light(part.at[number][2]));
        }
    }
}

/// Boards that somebody nailed over a window in a hurry.
pub(super) fn boards(heap: &mut Heap, dice: &mut Dice, state: State, hole: Hole) {
    let [[left, right], [low, high]] = [hole.x, hole.y];
    let mut y = low + 0.02;
    let mut layer = 0.0;
    while y < high - 0.02 {
        let wide = [0.140, 0.184, 0.140, 0.235][dice.one(4) as usize];
        let lean = dice.off(0.055);
        let middle = y + wide / 2.0;
        let [a, b] = [left - dice.of(0.05, 0.16), right + dice.of(0.05, 0.16)];
        let ends = [0, 1].map(|_| {
            if dice.hits(0.25) {
                End::Broken
            } else {
                End::Sawn
            }
        });
        if !dice.hits(0.10) {
            let bare = heap.on(bare_wood(state));
            let out = -0.031 - layer;
            let from = [a, middle - lean, out];
            let to = [b, middle + lean, out];
            Board::new(from, to, FRONT, wide, 0.021)
                .ends(ends)
                .light(dice.of(0.72, 1.0))
                .add(bare, dice);
            nails(heap, dice, from, to, wide, out - 0.0215);
        }
        // Some lie on the one below.
        layer = if dice.hits(0.3) { 0.021 } else { 0.0 };
        y += wide
            + if layer > 0.0 {
                -0.03
            } else {
                dice.of(0.004, 0.075)
            };
    }
}

/// Two nails at each end of a board.
fn nails(heap: &mut Heap, dice: &mut Dice, from: Point, to: Point, wide: f32, z: f32) {
    let rust = heap.on(rust(State::Broken));
    for (end, sign) in [(from, 1.0), (to, -1.0)] {
        for up in [-0.3, 0.3] {
            let x = end[0] + sign * dice.of(0.05, 0.12);
            let y = end[1] + up * wide;
            let half = 0.005;
            plane(
                rust,
                [
                    [x + half, y - half, z],
                    [x - half, y - half, z],
                    [x - half, y + half, z],
                    [x + half, y + half, z],
                ],
                0.55,
            );
        }
    }
}

/// A piece of wall with the frame of a door. The leaf is a piece of its own at the socket `door`.
pub(super) fn doorway(heap: &mut Heap, dice: &mut Dice, paint: &Paint, state: State) {
    Siding {
        surface: paint.body(state),
        width: MODULE,
        height: STOREY,
        holes: &[DOOR],
        edges: None,
        state,
    }
    .add(heap, dice);
    let [[left, right], [_, high]] = [DOOR.x, DOOR.y];
    let trim = heap.on(paint.trim(state));
    for (x, looks) in [(left, 1.0), (right, -1.0)] {
        let at = [
            [x, 0.0, -0.02],
            [x, 0.0, 0.13],
            [x, high, 0.13],
            [x, high, -0.02],
        ];
        planed(trim, at, [looks, 0.0, 0.0], 0.6);
        // The strip that the leaf shuts against.
        Board::new(
            [x + looks * 0.006, 0.0, 0.050],
            [x + looks * 0.006, high, 0.050],
            [looks, 0.0, 0.0],
            0.03,
            0.010,
        )
        .ends([End::Hidden; 2])
        .light(0.6)
        .add(trim, dice);
    }
    planed(
        trim,
        [
            [left, high, -0.02],
            [left, high, 0.13],
            [right, high, 0.13],
            [right, high, -0.02],
        ],
        DOWN,
        0.45,
    );
    for x in [left - 0.052, right + 0.052] {
        Board::new([x, 0.0, 0.0], [x, high + 0.002, 0.0], FRONT, 0.105, 0.027)
            .light(dice.of(0.93, 1.0))
            .add(trim, dice);
    }
    Board::new(
        [left - 0.118, high + 0.070, 0.0],
        [right + 0.118, high + 0.070, 0.0],
        FRONT,
        0.136,
        0.031,
    )
    .add(trim, dice);
    Board::new(
        [left - 0.136, high + 0.142, -0.026],
        [right + 0.136, high + 0.142, -0.026],
        unit([0.0, 1.0, -0.18]),
        0.056,
        0.016,
    )
    .beam()
    .add(trim, dice);
    // The threshold, hollow in the middle where everybody stepped.
    let bare = heap.on(bare_wood(state));
    Board::new(
        [left - 0.05, -0.004, 0.030],
        [right + 0.05, -0.004, 0.030],
        [0.0, 1.0, 0.0],
        0.20,
        0.026,
    )
    .bent([0.0, -0.006, 0.0])
    .add(bare, dice);
    // Behind the leaf it is dark.
    let dark = heap.on(bare_wood(State::Worn));
    let deep = 0.9;
    plane(
        dark,
        [
            [right + 0.3, 0.0, deep],
            [left - 0.3, 0.0, deep],
            [left - 0.3, high, deep],
            [right + 0.3, high, deep],
        ],
        0.05,
    );
    facing(
        dark,
        [
            [left - 0.3, 0.0, 0.13],
            [right + 0.3, 0.0, 0.13],
            [right + 0.3, 0.0, deep],
            [left - 0.3, 0.0, deep],
        ],
        UP,
        0.10,
    );
    facing(
        dark,
        [
            [left - 0.3, high, deep],
            [right + 0.3, high, deep],
            [right + 0.3, high, 0.13],
            [left - 0.3, high, 0.13],
        ],
        DOWN,
        0.04,
    );
    for (x, looks) in [(left - 0.3, 1.0), (right + 0.3, -1.0)] {
        let at = [
            [x, 0.0, 0.13],
            [x, 0.0, deep],
            [x, high, deep],
            [x, high, 0.13],
        ];
        facing(dark, at, [looks, 0.0, 0.0], 0.07);
    }
    heap.holds([0.0, 0.0, 0.0], [left, STOREY, 0.12]);
    heap.holds([right, 0.0, 0.0], [MODULE, STOREY, 0.12]);
    heap.holds([left, high, 0.0], [right, STOREY, 0.12]);
}

/// Where the hinges of a leaf are on the piece with the doorway.
pub(super) const HINGE: [f32; 3] = [DOOR.x[0] + 0.003, 0.004, 0.056];
/// The width of a leaf, and its height.
pub(super) const LEAF: [f32; 2] = [0.9084, 2.016];

/// The leaf of an outer door: three panes above, two panels below, a knob and a slot for letters. Its hinges are at X 0.
/// One that does not open has planks nailed across it.
pub(super) fn leaf(heap: &mut Heap, dice: &mut Dice, paint: &Paint, state: State, opens: bool) {
    const THICK: f32 = 0.044;
    let [wide, high] = LEAF;
    let door = heap.on(paint.door(state));
    let hidden = [End::Hidden; 2];
    let mut beam = |from: [f32; 2], to: [f32; 2], across: f32, light: f32, dice: &mut Dice| {
        Board::new(
            [from[0], from[1], THICK],
            [to[0], to[1], THICK],
            FRONT,
            across,
            THICK,
        )
        .ends(hidden)
        .beam()
        .light(light)
        .add(door, dice);
    };
    let side = 0.112;
    for x in [side / 2.0, wide - side / 2.0] {
        beam([x, 0.0], [x, high], side, 1.0, dice);
    }
    let [a, b] = [side, wide - side];
    for (y, across) in [(0.12, 0.24), (0.94, 0.17), (high - 0.06, 0.12)] {
        beam([a, y], [b, y], across, 0.97, dice);
    }
    beam([wide / 2.0, 0.24], [wide / 2.0, 0.855], 0.10, 0.98, dice);
    for y in [1.317, 1.609] {
        beam([a, y], [b, y], 0.030, 0.98, dice);
    }
    for x in [[a, wide / 2.0 - 0.05], [wide / 2.0 + 0.05, b]] {
        panel(
            heap.on(paint.door(state)),
            Hole {
                x,
                y: [0.24, 0.855],
            },
            THICK,
        );
    }
    for y in [[1.025, 1.302], [1.332, 1.594], [1.624, high - 0.12]] {
        let hole = Hole { x: [a, b], y };
        let glass = heap.on(Surface::new(Material::Glass, seldom(state)).seed(2));
        if state >= State::Worn && dice.hits(0.3) {
            shards(glass, dice, hole, THICK / 2.0);
        } else {
            let z = THICK / 2.0;
            let at = [[b, y[0], z], [a, y[0], z], [a, y[1], z], [b, y[1], z]];
            quad(
                glass,
                at,
                [FRONT; 4],
                [[0.0, 0.5], [1.0, 0.5], [1.0, 0.0], [0.0, 0.0]],
                [1.0; 4],
            );
        }
    }
    knob(heap, [wide - 0.066, 0.93, 0.0], state);
    // The slot for letters, with its flap.
    let brass = heap.on(brass(state));
    brass.block([wide / 2.0, 0.955, -0.002], [0.135, 0.034, 0.004], 0.002);
    brass.block([wide / 2.0, 0.952, -0.008], [0.110, 0.017, 0.003], 0.002);
    heap.holds([0.0, 0.0, 0.0], [wide, high, THICK]);
    if opens {
        return;
    }
    for y in [0.62, 1.22, 1.74] {
        let lean = dice.off(0.10);
        let [from, to] = [[-0.12, y - lean, -0.088], [wide + 0.12, y + lean, -0.088]];
        let planks = heap.on(bare_wood(state));
        Board::new(from, to, FRONT, 0.15, 0.022)
            .beam()
            .light(dice.of(0.75, 1.0))
            .add(planks, dice);
        nails(heap, dice, from, to, 0.15, -0.1105);
    }
}

/// A panel in a door: its middle stands a little forward and its edges slope back.
fn panel(part: &mut Part, hole: Hole, thick: f32) {
    let first = part.at.len();
    let [[a, b], [c, d]] = [hole.x, hole.y];
    let [deep, near, slope] = [0.017, 0.006, 0.042];
    let outer = [[b, c, deep], [a, c, deep], [a, d, deep], [b, d, deep]];
    let inner = [
        [b - slope, c + slope, near],
        [a + slope, c + slope, near],
        [a + slope, d - slope, near],
        [b - slope, d - slope, near],
    ];
    plane(part, inner, 1.0);
    for n in 0..4 {
        let next = (n + 1) % 4;
        plane(part, [outer[n], outer[next], inner[next], inner[n]], 0.85);
    }
    // The back is flat.
    let [p, q, r, s] = outer.map(|[x, y, _]| [x, y, thick - 0.012]);
    plane(part, [q, p, s, r], 0.95);
    one_board(part, first);
}

/// A door knob with its plate, turned on a lathe.
fn knob(heap: &mut Heap, at: Point, state: State) {
    let brass = heap.on(brass(state));
    let out = |z: f32| plus(at, FRONT, z);
    let path = [
        (0.0, 0.031),
        (0.004, 0.031),
        (0.008, 0.024),
        (0.010, 0.011),
        (0.034, 0.010),
        (0.040, 0.022),
        (0.052, 0.028),
        (0.064, 0.024),
        (0.070, 0.010),
        (0.071, 0.0),
    ];
    let path = path.map(|(z, radius)| (out(z), radius));
    brass.tube(&path, 14);
}
