// SPDX-License-Identifier: GPL-3.0-only

//! What belongs to a wire at its other end: the mast with the meter beside a house, and the rope that holds a pole.

use super::pole::earth;
use super::shape::{
    AQUA, BROWN, DARK, DULL, GREY, Point, RUSTY, beam, bend, between, bolt, glaze, lathe, less,
    metal, over, pipe, plus, rod, times, unit,
};
use super::{NAME, STATES};
use crate::kit::{Frame, Name, Piece, Socket, Solid, State};

/// Where the wire of the house ends on the mast.
pub(super) const KNOB: Point = [0.0, 4.62, -0.13];

pub(super) fn name(state: State) -> Name {
    Name::new(NAME, "service_mast", state)
}

pub(super) fn pieces() -> Vec<Piece> {
    STATES.into_iter().map(mast).collect()
}

/// A pipe beside the wall with a hood, from which the wires go to the pole, and a box with the meter. It stands on the
/// ground at 0, 0 and looks to the street, and the wall is on one of its sides.
fn mast(state: State) -> Piece {
    let [mut steel, mut glazed] = [metal(state), glaze()];
    let bent = if state >= State::Broken { 0.16 } else { 0.0 };
    let path = [
        ([0.0, 1.70, 0.0], 0.028),
        ([0.0, 3.3, 0.0], 0.028),
        ([bent * 0.3, 4.1, 0.0], 0.028),
        ([bent, 4.86, 0.0], 0.028),
    ];
    pipe(&mut steel, &path, 8, DULL);
    pipe(
        &mut steel,
        &[([0.0, -0.1, 0.0], 0.024), ([0.0, 1.32, 0.0], 0.024)],
        8,
        DULL,
    );
    for y in [2.15, 3.02] {
        lathe(
            &mut steel,
            [0.0, y, 0.0],
            [0.0, 1.0, 0.0],
            &[[0.0, 0.030], [0.0, 0.035], [0.025, 0.035], [0.025, 0.030]],
            8,
            RUSTY,
        );
    }
    // The hood against the rain.
    let top = [bent, 4.84, 0.0];
    let hood = [
        [0.0, 0.034],
        [0.02, 0.046],
        [0.07, 0.052],
        [0.105, 0.036],
        [0.118, 0.0],
    ];
    lathe(&mut steel, top, [0.0, 1.0, -0.35], &hood, 9, DULL);
    // The knob for the wire.
    let knob = plus(KNOB, [bent * 0.8, 0.0, 0.0]);
    beam(
        &mut steel,
        [
            [bent * 0.8, KNOB[1], -0.02],
            [knob[0], KNOB[1], KNOB[2] + 0.03],
        ],
        [0.012, 0.012],
        0.0,
        RUSTY,
    );
    let spool = [
        [0.0, 0.012],
        [0.0, 0.032],
        [0.014, 0.036],
        [0.028, 0.024],
        [0.042, 0.036],
        [0.056, 0.032],
        [0.056, 0.0],
    ];
    lathe(
        &mut glazed,
        plus(knob, [0.0, -0.028, 0.030]),
        [0.0, 1.0, 0.0],
        &spool,
        8,
        BROWN,
    );
    if state < State::Broken {
        // Three wires go from the hood down in a loop, and up again to the one that comes from the pole.
        for side in [-0.022_f32, 0.0, 0.022] {
            let path = [
                plus(top, [side, 0.03, -0.05]),
                plus(top, [side * 1.5, -0.05, -0.11]),
                plus(top, [side * 2.2, -0.34, -0.12 - side.abs()]),
                plus(top, [side * 1.5, -0.42, -0.17]),
                plus(knob, [side * 0.8, -0.06, -0.09]),
                plus(knob, [side * 0.4, 0.0, -0.13]),
            ];
            rod(&mut steel, &bend(&path, 2), 0.0065, 4, [62, 58, 54, 255]);
        }
    }
    beam(
        &mut steel,
        [[0.0, 1.32, -0.01], [0.0, 1.70, -0.01]],
        [0.095, 0.055],
        0.008,
        [206, 210, 204, 255],
    );
    let face = [0.0, 1.55, -0.065];
    lathe(
        &mut steel,
        face,
        [0.0, 0.0, -1.0],
        &[[0.0, 0.085], [0.022, 0.083], [0.022, 0.070]],
        14,
        DULL,
    );
    let out = [0.0, 0.0, -1.0];
    if state < State::Broken {
        let glass = [[0.0, 0.074], [0.045, 0.070], [0.068, 0.052], [0.076, 0.0]];
        lathe(
            &mut glazed,
            plus(face, [0.0, 0.0, -0.018]),
            out,
            &glass,
            14,
            over(AQUA, 0.8),
        );
    } else {
        lathe(
            &mut steel,
            plus(face, [0.0, 0.0, -0.004]),
            out,
            &[[0.0, 0.072], [0.002, 0.0]],
            14,
            DARK,
        );
        lathe(
            &mut glazed,
            plus(face, [0.0, 0.0, -0.006]),
            out,
            &[[0.0, 0.045], [0.004, 0.0]],
            12,
            GREY,
        );
    }
    let mut far = metal(state);
    rod(&mut far, &[[0.0; 3], [bent, 4.9, 0.0]], 0.035, 3, DULL);
    let [x, y, z] = knob;
    Piece {
        near: vec![steel, glazed],
        far: vec![far],
        solid: vec![Solid::Box {
            centre: [0.0, 1.2, 0.0],
            half: [0.10, 1.2, 0.09],
            yaw: 0.0,
        }],
        sockets: vec![Socket {
            name: "wire_0",
            at: Frame::at(x, y, z),
        }],
        ..Piece::new(name(state))
    }
}

/// Where the wire ends on the mast in a state.
pub(super) fn knob(state: State) -> Point {
    let bent = if state >= State::Broken { 0.16 } else { 0.0 };
    plus(KNOB, [bent * 0.8, 0.0, 0.0])
}

/// A rope of steel from a pole to its anchor in the ground, with an insulator in it and a guard where somebody could walk
/// into it. Its origin is the anchor.
pub(super) fn guy(name: Name, from: Point, anchor: Point, slack: bool) -> (Piece, Point) {
    let state = name.state;
    let [mut steel, mut glazed] = [metal(state), glaze()];
    let top = less(from, anchor);
    let eye = plus([0.0; 3], times(unit(top), 0.42));
    let sag = if slack { 0.5 } else { 0.03 };
    let at = |part: f32| {
        let mut at = [0, 1, 2].map(|n| between(top[n], eye[n], part));
        at[1] -= sag * 4.0 * part * (1.0 - part);
        at
    };
    let path: Vec<Point> = (0..=8_u8).map(|n| at(f32::from(n) / 8.0)).collect();
    rod(&mut steel, &path, 0.0075, 3, [132, 128, 120, 255]);
    // The anchor: a rod with an eye that comes out of the ground.
    rod(&mut steel, &[times(eye, -0.4), eye], 0.011, 5, RUSTY);
    bolt(&mut steel, times(eye, 0.93), eye, 0.016, RUSTY);
    let middle = at(0.375);
    let way = unit(less(at(0.35), at(0.40)));
    let ball = [
        [0.0, 0.0],
        [0.004, 0.026],
        [0.035, 0.043],
        [0.060, 0.030],
        [0.085, 0.043],
        [0.116, 0.026],
        [0.12, 0.0],
    ];
    lathe(&mut glazed, middle, way, &ball, 8, BROWN);
    if !slack {
        // The guard is a pipe that is painted yellow, long ago.
        rod(
            &mut steel,
            &[at(0.985), at(0.76)],
            0.024,
            6,
            [206, 176, 96, 255],
        );
    }
    let mut far = metal(state);
    rod(&mut far, &[top, eye], 0.02, 3, [150, 152, 156, 255]);
    let piece = Piece {
        near: vec![steel, glazed, earth([0.0; 3], 71, 0.13)],
        far: vec![far],
        ..Piece::new(name)
    };
    (piece, anchor)
}
