// SPDX-License-Identifier: GPL-3.0-only

//! What hangs on a pole: the crossarm with its insulators, the rack for the wires of the houses, and the transformer. The
//! middle of the pole is at 0, 0, and the height 0 is that at which the piece is fastened. The street side is -X.

use super::shape::{
    AQUA, BROWN, CREAM, DULL, GREY, Point, RUSTY, Tint, WHITE, beam, bend, bolt, chance, glaze,
    lathe, metal, over, paint, pipe, plus, rod, shard, turn_about, within, wood,
};
use super::{NAME, STATES};
use crate::kit::{Frame, Name, Part, Piece, Socket, State};

/// Half of the length of an arm of 8 feet, and half of its section of 3.5 by 4.5 inches.
pub(super) const HALF: f32 = 1.219;
const SECTION: [f32; 2] = [0.0445, 0.057];
/// Its upper edges are cut off by 3/8 of an inch: 7 CFR 1728.201.
const EDGE: f32 = 0.0095;
/// How far the middle of the arm is from that of the pole.
const BEFORE: f32 = -0.150;
/// Where the pins are.
pub(super) const PINS: [f32; 4] = [-1.12, -0.44, 0.44, 1.12];
/// How high a wire lies above the middle of the arm, in the groove of the insulator.
const GROOVE: f32 = SECTION[1] + 0.075 + 0.106;
/// The spools of the rack below each other.
pub(super) const SPOOLS: [f32; 3] = [0.20, 0.0, -0.20];
/// How far a wire of the rack and the cable are from the middle of the pole.
const RACK: f32 = -0.232;
const CABLE: f32 = -0.178;

pub(super) fn arm_name(state: State) -> Name {
    Name::new(NAME, "crossarm", state)
}

pub(super) fn rack_name(state: State, two: bool) -> Name {
    Name::new(NAME, if two { "racks" } else { "rack" }, state)
}

pub(super) fn clamp_name(state: State) -> Name {
    Name::new(NAME, "clamp", state)
}

pub(super) fn transformer_name(state: State) -> Name {
    Name::new(NAME, "transformer", state)
}

/// Which pins still have an insulator. Of a broken arm one half is gone.
pub(super) const fn insulators(state: State) -> [bool; 4] {
    match state {
        State::Kept => [true; 4],
        State::Worn => [true, true, false, true],
        State::Broken => [true, true, false, false],
        State::Ruined => [false, false, true, false],
    }
}

/// How far the rack is below a transformer, whose wires go there, and how far that is below the arm.
pub(super) const RACK_BELOW: f32 = 1.05;
pub(super) const CAN_BELOW: f32 = 1.25;

/// Where a wire lies on the arm.
pub(super) fn groove(pin: usize) -> Point {
    [PINS[pin], GROOVE, BEFORE]
}

/// Where a wire lies on the rack.
pub(super) const fn spool(number: usize) -> Point {
    [RACK, SPOOLS[number], 0.0]
}

/// Where the cable is clamped.
pub(super) const fn cable() -> Point {
    [CABLE, 0.0, 0.0]
}

pub(super) fn pieces() -> Vec<Piece> {
    let each = STATES.into_iter();
    each.flat_map(|state| {
        [
            arm(state),
            rack(state, false),
            rack(state, true),
            clamp(state),
            transformer(state),
        ]
    })
    .collect()
}

/// An insulator of porcelain on a pin: two skirts, a neck with the groove, and a head.
fn insulator(part: &mut Part, foot: Point, up: Point, tint: Tint) {
    const OUTLINE: [[f32; 2]; 9] = [
        [0.018, 0.030],
        [0.0, 0.066],
        [0.012, 0.075],
        [0.046, 0.058],
        [0.058, 0.041],
        [0.066, 0.053],
        [0.092, 0.032],
        [0.106, 0.032],
        [0.118, 0.043],
    ];
    let mut outline = OUTLINE.to_vec();
    outline.extend([[0.134, 0.036], [0.139, 0.0]]);
    lathe(part, foot, up, &outline, 8, tint);
}

/// Splinters at the end of a beam that broke. Three times three of them cover the end, so that no clean cut is seen.
fn splinters(part: &mut Part, end: Point, way: f32, seed: u32) {
    for n in 0..9_u8 {
        let which = u32::from(n) * 4;
        let [y, z] = [f32::from(n / 3) - 1.0, f32::from(n % 3) - 1.0];
        let foot = [end[0] - way * 0.12, end[1] + y * 0.038, end[2] + z * 0.029];
        let one = chance(seed, which);
        let long = 0.02 + 0.26 * one * one;
        let bent = [
            within(seed, which + 1, [-0.10, 0.05]),
            within(seed, which + 2, [-0.06, 0.06]),
        ];
        let tip = [
            end[0] + way * long,
            foot[1] + bent[0] * long,
            foot[2] + bent[1] * long,
        ];
        shard(
            part,
            [foot, tip],
            [0.0, 0.0, 1.0],
            0.0165,
            over(WHITE, 0.9 + 0.1 * one),
        );
    }
}

fn arm(state: State) -> Piece {
    let [mut wooden, mut steel, mut glazed] = [wood(state), metal(state), glaze()];
    let seed = 40 + u32::from(state >= State::Broken) * 5;
    let [from, to] = match state {
        State::Kept | State::Worn => [-HALF, HALF],
        State::Broken => [-HALF, 0.26],
        State::Ruined => [-0.31, HALF],
    };
    let light = if state == State::Kept { 1.0 } else { 0.94 };
    let ends = [[from, 0.0, BEFORE], [to, 0.0, BEFORE]];
    beam(&mut wooden, ends, SECTION, EDGE, over(WHITE, light));
    if state == State::Broken {
        splinters(&mut wooden, ends[1], 1.0, seed);
    } else if state == State::Ruined {
        splinters(&mut wooden, ends[0], -1.0, seed);
    }
    let has = insulators(state);
    for (n, x) in PINS.into_iter().enumerate() {
        if !(from + 0.03..=to - 0.03).contains(&x) {
            continue;
        }
        // A pin without its insulator stands crooked.
        let lean = if has[n] { 0.0 } else { 0.035 };
        let foot = [x, SECTION[1], BEFORE];
        lathe(
            &mut steel,
            foot,
            [0.0, 1.0, 0.0],
            &[[0.0, 0.026], [0.012, 0.022], [0.014, 0.010]],
            6,
            RUSTY,
        );
        rod(
            &mut steel,
            &[foot, plus(foot, [lean, 0.15, lean])],
            0.010,
            5,
            RUSTY,
        );
        let below = plus(foot, [0.0, -2.0 * SECTION[1], 0.0]);
        lathe(
            &mut steel,
            below,
            [0.0, -1.0, 0.0],
            &[[0.0, 0.020], [0.018, 0.018], [0.018, 0.0]],
            6,
            RUSTY,
        );
        if has[n] {
            let tint = if state == State::Worn && n == 1 {
                AQUA
            } else {
                BROWN
            };
            insulator(
                &mut glazed,
                plus(foot, [0.0, 0.075, 0.0]),
                [0.0, 1.0, 0.0],
                tint,
            );
        }
    }
    // Two flat braces from the arm down to the pole.
    for side in [-1.0_f32, 1.0] {
        let x = side * 0.66;
        let foot = [side * 0.012, -0.60, BEFORE + SECTION[0] + 0.004];
        let up = if (from..=to).contains(&x) {
            [x, -0.012, foot[2]]
        } else {
            // The brace of the half that is gone hangs down.
            [side * 0.20, -1.25, foot[2] - 0.05]
        };
        beam(&mut steel, [foot, up], [0.003, 0.019], 0.0, RUSTY);
        if up[1] > -0.1 {
            bolt(
                &mut steel,
                [x, -0.012, BEFORE - SECTION[0]],
                [0.0, 0.0, -1.0],
                0.012,
                RUSTY,
            );
        }
    }
    bolt(
        &mut steel,
        [0.0, -0.60, BEFORE + SECTION[0] - 0.002],
        [0.0, 0.0, -1.0],
        0.012,
        RUSTY,
    );
    bolt(
        &mut steel,
        [0.0, 0.0, BEFORE - SECTION[0]],
        [0.0, 0.0, -1.0],
        0.017,
        RUSTY,
    );
    bolt(&mut steel, [0.0, 0.0, 0.094], [0.0, 0.0, 1.0], 0.017, RUSTY);
    let mut far = wood(state);
    far.block(
        [f32::midpoint(from, to), 0.0, BEFORE],
        [(to - from) / 2.0, 0.06, 0.05],
        0.0,
    );
    let mut near = vec![wooden, steel];
    near.extend((!glazed.triangles.is_empty()).then_some(glazed));
    Piece {
        near,
        far: vec![far],
        sockets: sockets(&["wire_0", "wire_1", "wire_2", "wire_3"], groove, has),
        ..Piece::new(arm_name(state))
    }
}

fn sockets<const N: usize>(
    names: &[&'static str; N],
    at: impl Fn(usize) -> Point,
    has: [bool; N],
) -> Vec<Socket> {
    let all = names.iter().enumerate().filter(|(n, _)| has[*n]);
    all.map(|(n, name)| {
        let [x, y, z] = at(n);
        Socket {
            name,
            at: Frame::at(x, y, z),
        }
    })
    .collect()
}

/// A rack on the street side, or one on each side, back to back.
fn rack(state: State, two: bool) -> Piece {
    let [mut steel, mut glazed] = [metal(state), glaze()];
    spools(&mut steel, &mut glazed, state);
    let mut sockets = sockets(&["wire_0", "wire_1", "wire_2"], spool, [true; 3]);
    if two {
        let first = [steel.at.len(), glazed.at.len()];
        spools(&mut steel, &mut glazed, state);
        for (part, first) in [(&mut steel, first[0]), (&mut glazed, first[1])] {
            turn_about(part, first, [0.0; 3], [0.0, std::f32::consts::PI, 0.0]);
        }
        for (name, n) in [("wire_3", 0), ("wire_4", 1), ("wire_5", 2)] {
            let [x, y, z] = spool(n);
            sockets.push(Socket {
                name,
                at: Frame::at(-x, y, z),
            });
        }
    }
    Piece {
        near: vec![steel, glazed],
        sockets,
        ..Piece::new(rack_name(state, two))
    }
}

/// Three spools below each other on a bar, for the wires of the houses.
fn spools(steel: &mut Part, glazed: &mut Part, state: State) {
    let bar = -0.122;
    beam(
        steel,
        [[bar, -0.32, 0.0], [bar, 0.32, 0.0]],
        [0.020, 0.005],
        0.0,
        RUSTY,
    );
    for y in [0.28, -0.28] {
        bolt(steel, [bar - 0.005, y, 0.0], [-1.0, 0.0, 0.0], 0.011, RUSTY);
    }
    for (n, y) in SPOOLS.into_iter().enumerate() {
        let gone = state == State::Ruined && n > 0;
        for edge in [-0.046, 0.046] {
            let droop = if gone { -0.03 } else { 0.0 };
            let ends = [[bar, y + edge, 0.0], [RACK - 0.012, y + edge + droop, 0.0]];
            beam(steel, ends, [0.016, 0.0025], 0.0, RUSTY);
        }
        if gone {
            continue;
        }
        let x = RACK + 0.028;
        rod(
            steel,
            &[[x, y - 0.062, 0.0], [x, y + 0.062, 0.0]],
            0.007,
            4,
            DULL,
        );
        let outline = [
            [0.0, 0.010],
            [0.0, 0.036],
            [0.016, 0.040],
            [0.030, 0.027],
            [0.046, 0.027],
            [0.060, 0.040],
            [0.076, 0.036],
            [0.076, 0.010],
        ];
        lathe(
            glazed,
            [x, y - 0.038, 0.0],
            [0.0, 1.0, 0.0],
            &outline,
            8,
            if n == 2 { GREY } else { BROWN },
        );
    }
}

/// The clamp that holds the cable of the telephones.
fn clamp(state: State) -> Piece {
    let mut steel = metal(state);
    clamped(&mut steel, 0.0);
    Piece {
        near: vec![steel],
        sockets: sockets(&["wire_0"], |_| cable(), [true]),
        ..Piece::new(clamp_name(state))
    }
}

/// Where the middle of the can of a transformer is, its radius, and its tint.
const X: f32 = 0.385;
const R: f32 = 0.205;
const PAINTED: Tint = [182, 188, 186, 255];

/// The same as a part of a pole, at a height.
pub(super) fn clamped(steel: &mut Part, y: f32) {
    let x = CABLE;
    bolt(steel, [-0.112, y, 0.0], [-1.0, 0.0, 0.0], 0.014, RUSTY);
    beam(
        steel,
        [[-0.11, y, 0.0], [x + 0.01, y, 0.0]],
        [0.028, 0.026],
        0.004,
        DULL,
    );
    beam(
        steel,
        [[x, y, -0.07], [x, y, 0.07]],
        [0.012, 0.024],
        0.004,
        DULL,
    );
}

/// The can that makes 120 volts of the voltage of the line. It hangs on the side away from the street, 1.25 metres below the
/// arm, from which its fuse and its wire come.
fn transformer(state: State) -> Piece {
    let [mut can, mut steel, mut glazed] = [paint(CREAM, state), metal(state), glaze()];
    let foot = [X, -0.42, 0.0];
    let up = [0.0, 1.0, 0.0];
    let outline = [
        [0.0, 0.0],
        [0.0, R - 0.015],
        [0.015, R],
        [0.08, R],
        [0.085, R + 0.008],
        [0.115, R + 0.008],
        [0.12, R],
        [0.70, R],
        [0.70, R + 0.016],
        [0.74, R + 0.016],
        [0.745, R - 0.01],
        [0.785, R * 0.62],
        [0.795, 0.0],
    ];
    lathe(&mut can, foot, up, &outline, 16, PAINTED);
    // Fins that cool it, on the side away from the pole.
    for n in 0..7_i8 {
        let turn = f32::from(n) * 0.30 - 0.90;
        let [sine, cosine] = crate::kit::sine_and_cosine(turn);
        let at = |y: f32| [X + cosine * (R + 0.024), y, -sine * (R + 0.024)];
        let mut fin = Part::new(can.surface);
        beam(
            &mut fin,
            [[0.0, -0.24, 0.0], [0.0, 0.18, 0.0]],
            [0.030, 0.006],
            0.0,
            over(PAINTED, 0.9),
        );
        fin.turn_from(0, at(0.0), &crate::write::Turn::new([0.0, turn, 0.0]));
        can.append(&fin);
    }
    // Two brackets on a bar behind it.
    for y in [0.18, -0.22] {
        beam(
            &mut steel,
            [[0.09, y, 0.0], [X - R + 0.01, y, 0.0]],
            [0.035, 0.022],
            0.004,
            RUSTY,
        );
        beam(
            &mut steel,
            [[0.118, y - 0.06, 0.0], [0.118, y + 0.06, 0.0]],
            [0.045, 0.006],
            0.0,
            RUSTY,
        );
    }
    bolt(
        &mut steel,
        [-0.112, 0.18, 0.0],
        [-1.0, 0.0, 0.0],
        0.016,
        RUSTY,
    );
    bolt(
        &mut steel,
        [X + 0.02, 0.30, -R - 0.012],
        [0.0, 0.0, -1.0],
        0.012,
        RUSTY,
    );
    // The high side: two insulators with skirts on the lid, one of them leaning.
    let skirts = |part: &mut Part, foot: Point, way: Point, count: u16, r: f32, tint: Tint| {
        let mut outline = vec![[0.0, r * 0.8]];
        for n in 0..count {
            let y = f32::from(n) * 0.052 + 0.012;
            outline.extend([
                [y, r * 0.62],
                [y + 0.010, r * 1.25],
                [y + 0.020, r * 1.2],
                [y + 0.040, r * 0.62],
            ]);
        }
        let top = f32::from(count) * 0.052 + 0.01;
        outline.extend([[top, r * 0.7], [top + 0.012, 0.0]]);
        lathe(part, foot, way, &outline, 8, tint);
        top
    };
    let whole = state < State::Broken;
    for (z, count) in [(-0.09, 4), (0.09, if whole { 4 } else { 2 })] {
        let way = [0.0, 1.0, z * 1.6];
        let base = [X, 0.345, z];
        let top = skirts(&mut glazed, base, way, count, 0.034, BROWN);
        let tip = plus(base, [0.0, top, z * 1.6 * top]);
        rod(
            &mut steel,
            &[tip, plus(tip, [0.0, 0.05, 0.0])],
            0.009,
            5,
            DULL,
        );
    }
    // The low side: three short ones towards the street, with wires that go to the rack in a loop.
    for (n, z) in [-0.10_f32, 0.0, 0.10].into_iter().enumerate() {
        let out = [X - 0.02 + z.abs() * 0.4, 0.16, -R + z * 0.2];
        let from = [out[0] + (z * 1.1), 0.16, -R + 0.01 + z.abs() * 0.2];
        lathe(
            &mut glazed,
            from,
            [0.0, 0.0, -1.0],
            &[[0.0, 0.026], [0.02, 0.03], [0.05, 0.018], [0.06, 0.0]],
            6,
            GREY,
        );
        if whole {
            let tip = plus(from, [0.0, 0.0, -0.06]);
            let drop = SPOOLS[n] - RACK_BELOW;
            let path = [
                tip,
                plus(tip, [0.0, -0.10, -0.05]),
                [0.14 + z * 0.4, -0.52, -0.23 + z * 0.3],
                [-0.08 + z * 0.3, -0.74 + z, -0.19],
                [RACK + 0.02, drop, -0.05],
            ];
            rod(&mut steel, &bend(&path, 3), 0.008, 4, [70, 66, 62, 255]);
        }
    }
    // The fuse below the arm, and the wire that comes down from it.
    let fuse = [0.80, 1.02, -0.25];
    if whole {
        beam(
            &mut steel,
            [[0.80, 1.18, -0.20], [0.80, 0.98, -0.20]],
            [0.020, 0.004],
            0.0,
            RUSTY,
        );
        skirts(
            &mut glazed,
            plus(fuse, [0.0, -0.16, 0.0]),
            [0.0, 1.0, -0.22],
            5,
            0.026,
            BROWN,
        );
        let ends = [
            plus(fuse, [0.0, -0.17, -0.10]),
            plus(fuse, [0.0, 0.13, -0.17]),
        ];
        rod(&mut steel, &ends, 0.011, 5, [150, 120, 92, 255]);
        for end in ends {
            beam(
                &mut steel,
                [end, plus(end, [0.0, 0.0, 0.10])],
                [0.008, 0.012],
                0.0,
                RUSTY,
            );
        }
        let top = [X, 0.345 + 0.27, -0.09 - 0.032];
        let path = [
            ends[0],
            plus(ends[0], [-0.08, -0.13, 0.03]),
            [X + 0.14, 0.66, -0.20],
            top,
        ];
        rod(&mut steel, &bend(&path, 3), 0.006, 4, [84, 74, 62, 255]);
        let path = [
            ends[1],
            [0.95, 1.32, -0.36],
            [PINS[3] - 0.02, CAN_BELOW + GROOVE, BEFORE - 0.10],
        ];
        rod(&mut steel, &bend(&path, 3), 0.006, 4, [84, 74, 62, 255]);
    } else {
        // A wire that came off, and hangs.
        let from = [X, 0.345 + 0.27, -0.12];
        let path = [
            from,
            plus(from, [0.16, 0.05, -0.12]),
            plus(from, [0.24, -0.40, -0.14]),
            plus(from, [0.21, -0.95, -0.12]),
        ];
        rod(&mut steel, &bend(&path, 3), 0.006, 4, [84, 74, 62, 255]);
    }
    let mut far = paint(CREAM, state);
    pipe(
        &mut far,
        &[([X, -0.42, 0.0], R), ([X, 0.36, 0.0], R)],
        5,
        PAINTED,
    );
    Piece {
        near: vec![can, steel, glazed],
        far: vec![far],
        ..Piece::new(transformer_name(state))
    }
}
