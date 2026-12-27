// SPDX-License-Identifier: GPL-3.0-only

//! What gives light, or once did: the arm on a wooden pole with its fluted dish, the steel pole with its glass bowl, the
//! beacon over the junction, and the lamps of porches and of the canopy.
//!
//! The origin of a lamp is its bulb, so the light of its record comes from there whoever reads it. Its glass gives light in
//! the picture only when the record burns.

use std::f32::consts::{PI, TAU};

use super::shape::{
    CREAM, DARK, DULL, GREY, Point, RUSTY, Tint, WHITE, beam, bend, between, bolt, glaze, lathe,
    metal, over, paint, pipe, plus, rod, sheet, turn_about, within,
};
use super::{NAME, STATES};
use crate::kit::{
    Frame, Kind, Lamp, Material, Name, Part, Piece, Socket, Solid, State, Surface, Sway,
    sine_and_cosine,
};

/// Whether a lamp burns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Burns {
    Lit,
    Flickers,
    Dead,
}

impl Burns {
    const ALL: [Self; 3] = [Self::Lit, Self::Flickers, Self::Dead];

    const fn word(self) -> &'static str {
        match self {
            Self::Lit => "lit",
            Self::Flickers => "flickers",
            Self::Dead => "dead",
        }
    }
}

/// The kinds of lamps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Which {
    /// A fluted dish of enamel with a bare bulb.
    Wave,
    /// A hood of metal with a bowl of glass, on a steel pole.
    Drop,
    /// Four faces that flash over the junction.
    Beacon,
    /// A ball of white glass below a ceiling.
    Porch,
    /// A dish of enamel on a stem below the canopy.
    Canopy,
}

impl Which {
    const ALL: [Self; 5] = [
        Self::Wave,
        Self::Drop,
        Self::Beacon,
        Self::Porch,
        Self::Canopy,
    ];

    const fn word(self) -> &'static str {
        match self {
            Self::Wave => "head_wave",
            Self::Drop => "head_drop",
            Self::Beacon => "beacon",
            Self::Porch => "lamp_porch",
            Self::Canopy => "lamp_canopy",
        }
    }

    /// The colour of its light and how far that reaches. A street light hangs 9 metres above the street, and its light has
    /// to be seen there.
    const fn light(self) -> ([u8; 3], f32) {
        match self {
            Self::Wave => ([255, 206, 140], 24.0),
            Self::Drop => ([206, 236, 222], 25.0),
            Self::Beacon => ([255, 170, 48], 13.0),
            Self::Porch => ([255, 190, 112], 7.0),
            Self::Canopy => ([255, 224, 176], 11.0),
        }
    }

    /// Where it is fastened, from its bulb.
    pub(super) const fn hangs(self) -> Point {
        match self {
            Self::Wave => [0.0, 0.30, 0.0],
            Self::Drop => [0.36, 0.075, 0.0],
            Self::Beacon => [0.0, 1.05, 0.0],
            Self::Porch => [0.0, 0.16, 0.0],
            Self::Canopy => [0.0, 0.34, 0.0],
        }
    }
}

pub(super) fn name(which: Which, burns: Burns, state: State) -> Name {
    Name::new(NAME, &format!("{}_{}", which.word(), burns.word()), state)
}

pub(super) fn arm_name(state: State) -> Name {
    Name::new(NAME, "light_arm", state)
}

pub(super) fn steel_name(state: State) -> Name {
    Name::new(NAME, "light_steel", state)
}

pub(super) fn pieces() -> Vec<Piece> {
    let mut all = Vec::new();
    for state in STATES {
        all.extend([arm(state), steel(state)]);
        for which in Which::ALL {
            all.extend(Burns::ALL.map(|burns| lamp(which, burns, state)));
        }
    }
    all
}

const GREEN: [u8; 3] = [78, 98, 84];
const YELLOW: [u8; 3] = [202, 152, 42];

/// The glass of a lamp: white and dusty, or a surface that gives light. Its tint is the colour of the light.
fn glass(burns: Burns) -> Part {
    let glass = glaze();
    if burns == Burns::Dead {
        return glass;
    }
    Part::new(glass.surface.colour([255; 3]).glows())
}

/// The tint of glass: the colour of its light when it burns, and else what it has of its own.
const fn shine([red, green, blue]: [u8; 3], burns: Burns, dead: Tint) -> Tint {
    match burns {
        Burns::Dead => dead,
        _ => [red, green, blue, 255],
    }
}

/// The arm of a street light on a wooden pole, 6 feet long. Its origin is the middle of the pole where it is fastened, and
/// it goes to the street, to -X.
fn arm(state: State) -> Piece {
    let mut steel = metal(state);
    let path = [
        ([-0.10, 0.0], 0.024),
        ([-0.30, 0.07], 0.022),
        ([-0.62, 0.24], 0.021),
        ([-1.00, 0.42], 0.021),
        ([-1.40, 0.545], 0.021),
        ([-1.70, 0.575], 0.021),
        ([-1.87, 0.53], 0.021),
        ([-1.94, 0.44], 0.021),
        ([-1.95, 0.38], 0.021),
    ];
    let path = path.map(|([x, y], r)| ([x, y, 0.0], r));
    pipe(&mut steel, &path, 8, DULL);
    if state < State::Broken {
        rod(
            &mut steel,
            &[[-0.11, -0.52, 0.0], [-0.98, 0.40, 0.0]],
            0.008,
            4,
            RUSTY,
        );
        rod(
            &mut steel,
            &[[-0.10, 0.66, 0.0], [-1.22, 0.51, 0.0]],
            0.005,
            3,
            RUSTY,
        );
    }
    // What feeds it: a wire with a loop in which the rain drips off.
    let feed = [
        [-0.105, 0.95, -0.03],
        [-0.125, 0.40, -0.04],
        [-0.17, 0.02, -0.05],
        [-0.25, -0.07, -0.04],
        [-0.33, 0.02, -0.02],
        [-0.36, 0.09, 0.0],
    ];
    rod(&mut steel, &bend(&feed, 2), 0.006, 4, [70, 66, 62, 255]);
    let droop = droop(state);
    turn_about(&mut steel, 0, [-0.11, 0.0, 0.0], [0.0, 0.0, droop]);
    let plate = -0.105;
    beam(
        &mut steel,
        [[plate, -0.13, 0.0], [plate, 0.13, 0.0]],
        [0.045, 0.006],
        0.0,
        RUSTY,
    );
    for y in [-0.10, 0.10] {
        bolt(
            &mut steel,
            [plate - 0.006, y, 0.0],
            [-1.0, 0.0, 0.0],
            0.012,
            RUSTY,
        );
    }
    let mut far = metal(state);
    let ends = [[-0.1, 0.0, 0.0], [-1.0, 0.42, 0.0], [-1.95, 0.45, 0.0]];
    rod(&mut far, &ends, 0.03, 3, DULL);
    turn_about(&mut far, 0, [-0.11, 0.0, 0.0], [0.0, 0.0, droop]);
    let at = arm_tip(state);
    Piece {
        near: vec![steel],
        far: vec![far],
        sockets: vec![Socket {
            name: "lamp",
            at: Frame::at(at[0], at[1], at[2]),
        }],
        ..Piece::new(arm_name(state))
    }
}

/// How far an arm has come down, as a turn about Z.
pub(super) const fn droop(state: State) -> f32 {
    match state {
        State::Kept => 0.0,
        State::Worn => 0.05,
        State::Broken => 0.42,
        State::Ruined => 1.25,
    }
}

/// Where the bulb of the lamp on an arm is.
pub(super) fn arm_tip(state: State) -> Point {
    let hangs = Which::Wave.hangs();
    let at = [-1.95 + 0.11 - hangs[0], 0.40 - hangs[1], 0.0];
    let turn = crate::write::Turn::new([0.0, 0.0, droop(state)]);
    plus([-0.11, 0.0, 0.0], turn.of(at))
}

/// How high the pole of steel is where its arm begins, and where the bulb is.
const SHAFT: f32 = 8.45;
/// Where a car ran into it.
const DENT: f32 = 0.75;

/// How a steel pole leans above its dent, as a turn about X and Z.
const fn bent(state: State) -> Point {
    match state {
        State::Kept | State::Worn => [0.0; 3],
        State::Broken => [0.16, 0.0, -0.10],
        State::Ruined => [-1.52, 0.0, 0.12],
    }
}

/// Where the bulb of the lamp on a steel pole is.
pub(super) fn steel_tip(state: State) -> Point {
    let hangs = Which::Drop.hangs();
    let joint = [-1.62, 9.18, 0.0];
    let at = [joint[0] - hangs[0], joint[1] - hangs[1], 0.0];
    let turn = crate::write::Turn::new(bent(state));
    plus(
        [0.0, DENT, 0.0],
        turn.of(super::shape::less(at, [0.0, DENT, 0.0])),
    )
}

/// How what is on it is turned.
pub(super) const fn steel_turn(state: State) -> Point {
    bent(state)
}

/// The street light of steel, with a foot of iron on concrete. It stands with its middle at 0, 0, and its arm goes to the
/// street, to -X.
fn steel(state: State) -> Piece {
    let mut painted = paint(GREEN, state);
    let straight = [
        ([0.0, DENT, 0.0], 0.082),
        ([0.0, 3.2, 0.0], 0.072),
        ([0.0, 6.0, 0.0], 0.060),
    ];
    let bow = [
        ([0.0, SHAFT, 0.0], 0.050),
        ([-0.05, 8.72, 0.0], 0.046),
        ([-0.22, 8.98, 0.0], 0.042),
        ([-0.52, 9.15, 0.0], 0.038),
        ([-0.95, 9.20, 0.0], 0.034),
        ([-1.62, 9.18, 0.0], 0.030),
    ];
    let mut shaft = straight.to_vec();
    let round = bend(&bow.map(|(at, _)| at), 3);
    shaft.extend(round.into_iter().zip(0_u8..).map(|(at, n)| {
        let from = usize::from(n / 3);
        let to = (from + 1).min(bow.len() - 1);
        let part = f32::from(n % 3) / 3.0;
        (at, between(bow[from].1, bow[to].1, part))
    }));
    pipe(&mut painted, &shaft, 12, WHITE);
    let stay = [[-0.05, 8.0, 0.0], [-0.42, 8.62, 0.0], [-0.98, 9.18, 0.0]];
    rod(&mut painted, &bend(&stay, 3), 0.012, 5, WHITE);
    // A collar where the arm begins.
    lathe(
        &mut painted,
        [0.0, 8.30, 0.0],
        [0.0, 1.0, 0.0],
        &[[0.0, 0.051], [0.01, 0.064], [0.07, 0.064], [0.08, 0.050]],
        10,
        WHITE,
    );
    turn_about(&mut painted, 0, [0.0, DENT, 0.0], bent(state));
    let foot = [
        [0.0, 0.165],
        [0.035, 0.165],
        [0.05, 0.145],
        [0.10, 0.130],
        [0.36, 0.112],
        [0.40, 0.124],
        [0.44, 0.124],
        [0.48, 0.100],
        [0.56, 0.084],
        [DENT - 0.12, 0.083],
    ];
    lathe(
        &mut painted,
        [0.0, 0.12, 0.0],
        [0.0, 1.0, 0.0],
        &foot,
        10,
        over(WHITE, 0.82),
    );
    // The lid over the wires.
    beam(
        &mut painted,
        [[-0.120, 0.31, 0.0], [-0.132, 0.31, 0.0]],
        [0.042, 0.075],
        0.006,
        over(WHITE, 0.9),
    );
    let mut steel = metal(state);
    for [x, z] in [[1.0, 1.0], [1.0, -1.0], [-1.0, 1.0], [-1.0, -1.0]] {
        let at = [x * 0.118, 0.15, z * 0.118];
        lathe(
            &mut steel,
            at,
            [0.0, 1.0, 0.0],
            &[
                [0.0, 0.017],
                [0.018, 0.017],
                [0.018, 0.009],
                [0.05, 0.009],
                [0.05, 0.0],
            ],
            6,
            RUSTY,
        );
    }
    let mut concrete = Part::new(Surface::new(Material::Concrete, State::Worn));
    lathe(
        &mut concrete,
        [0.0, -0.25, 0.0],
        [0.0, 1.0, 0.0],
        &[[0.0, 0.29], [0.355, 0.285], [0.37, 0.265], [0.372, 0.0]],
        14,
        over(WHITE, 0.9),
    );
    let mut far = paint(GREEN, state);
    let line = [
        [0.0, DENT, 0.0],
        [0.0, SHAFT, 0.0],
        [-0.5, 9.15, 0.0],
        [-1.7, 9.18, 0.0],
    ];
    pipe(
        &mut far,
        &line.map(|at| (at, if at[1] < 1.0 { 0.08 } else { 0.045 })),
        4,
        WHITE,
    );
    turn_about(&mut far, 0, [0.0, DENT, 0.0], bent(state));
    rod(&mut far, &[[0.0; 3], [0.0, DENT, 0.0]], 0.11, 4, WHITE);
    let at = steel_tip(state);
    Piece {
        near: vec![painted, steel, concrete],
        far: vec![far],
        solid: vec![Solid::Box {
            centre: [0.0, 4.2, 0.0],
            half: [0.12, 4.2, 0.12],
            yaw: 0.0,
        }],
        sockets: vec![Socket {
            name: "lamp",
            at: Frame::at(at[0], at[1], at[2]),
        }],
        ..Piece::new(steel_name(state))
    }
}

fn lamp(which: Which, burns: Burns, state: State) -> Piece {
    let (colour, radius) = which.light();
    let near = match which {
        Which::Wave => wave(colour, burns, state),
        Which::Drop => bowl(colour, burns, state),
        Which::Beacon => beacon(burns, state),
        Which::Porch => porch(colour, burns, state),
        Which::Canopy => canopy(colour, burns, state),
    };
    // From afar a lamp is a point of light, and a dead one a speck.
    let far = if which == Which::Beacon {
        beacon_from_afar(burns)
    } else {
        let mut far = if burns == Burns::Dead {
            metal(state)
        } else {
            glass(burns)
        };
        lathe(
            &mut far,
            [0.0, 0.08, 0.0],
            [0.0, -1.0, 0.0],
            &[[0.0, 0.0], [0.05, 0.10], [0.18, 0.0]],
            5,
            shine(colour, burns, WHITE),
        );
        far
    };
    let hangs = which.hangs();
    let burning = burns != Burns::Dead;
    Piece {
        kind: Kind::Lamp(Lamp {
            colour,
            radius,
            flickers: burns == Burns::Flickers,
            burns: burning,
        }),
        near,
        far: vec![far],
        sockets: vec![Socket {
            name: "hangs",
            at: Frame::at(hangs[0], hangs[1], hangs[2]),
        }],
        sways: (which == Which::Beacon).then_some(Sway::Hangs { from: hangs }),
        ..Piece::new(name(which, burns, state))
    }
}

/// A bulb with its socket, its middle at the origin.
fn bulb(near: &mut Vec<Part>, colour: [u8; 3], burns: Burns, state: State, size: f32) {
    let mut steel = metal(state);
    lathe(
        &mut steel,
        [0.0, size * 2.2, 0.0],
        [0.0, -1.0, 0.0],
        &[
            [0.0, size * 0.5],
            [size * 1.1, size * 0.5],
            [size * 1.1, 0.0],
        ],
        8,
        RUSTY,
    );
    near.push(steel);
    // Somebody threw stones at the dead ones.
    if burns == Burns::Dead && state >= State::Worn {
        return;
    }
    let mut glass = glass(burns);
    let outline = [
        [0.0, 0.36],
        [0.45, 0.46],
        [0.95, 0.85],
        [1.4, 1.0],
        [1.9, 0.82],
        [2.3, 0.36],
        [2.38, 0.0],
    ];
    let outline = outline.map(|at| at.map(|n| n * size));
    lathe(
        &mut glass,
        [0.0, size * 1.35, 0.0],
        [0.0, -1.0, 0.0],
        &outline,
        10,
        shine(colour, burns, GREY),
    );
    near.push(glass);
}

/// How dirty enamel is below, where nobody has cleaned it for a very long time.
fn soot([x, _, z]: Point) -> Tint {
    let far = (x * x + z * z).sqrt() / 0.26;
    let light = 0.52 + 0.30 * far.min(1.0);
    let [red, green, blue, solid] = over(WHITE, light);
    [
        red,
        over([green; 4], 0.97)[0],
        over([blue; 4], 0.88)[0],
        solid,
    ]
}

/// The fluted dish: enamel that is white below and green above, with a neck of cast metal.
fn wave(colour: [u8; 3], burns: Burns, state: State) -> Vec<Part> {
    const ROUND: u16 = 48;
    let mut enamel = paint(CREAM, state);
    let dented = state >= State::Broken;
    let row = |far: f32, high: f32, wave: f32, below: bool| -> Vec<Point> {
        (0..=ROUND)
            .map(|step| {
                let step = if step == ROUND { 0 } else { step };
                let turn = f32::from(step) / f32::from(ROUND) * TAU;
                let turn = if below { -turn } else { turn };
                let [sine, cosine] = sine_and_cosine(turn);
                let [flute, _] = sine_and_cosine(turn * 8.0);
                // The rim of an old one is bent up on one side.
                let [side, _] = sine_and_cosine(turn + 0.7);
                let bent = if dented {
                    0.09 * (side - 0.55).max(0.0) * far / 0.26
                } else {
                    0.0
                };
                [cosine * far, high + wave * flute + bent, -sine * far]
            })
            .collect()
    };
    // From the rim up to the neck above, and from the neck down to the rim below.
    let above = [
        row(0.262, 0.052, 0.011, false),
        row(0.185, 0.079, 0.007, false),
        row(0.050, 0.108, 0.0, false),
    ];
    sheet(&mut enamel, &above, [true; 2], |_| [104, 132, 112, 255]);
    let below = [
        row(0.262, 0.049, 0.011, true),
        row(0.185, 0.075, 0.007, true),
        row(0.001, 0.104, 0.0, true),
    ];
    // Dust and dead flies lie where the bulb hangs, and the rim is chipped.
    sheet(&mut enamel, &below, [true; 2], soot);
    let mut steel = metal(state);
    let outline = [
        [0.0, 0.024],
        [0.02, 0.031],
        [0.045, 0.031],
        [0.055, 0.044],
        [0.135, 0.047],
        [0.17, 0.060],
        [0.192, 0.064],
        [0.200, 0.050],
    ];
    lathe(
        &mut steel,
        [0.0, 0.302, 0.0],
        [0.0, -1.0, 0.0],
        &outline,
        10,
        DULL,
    );
    let mut near = vec![enamel];
    bulb(&mut near, colour, burns, state, 0.042);
    near[1].append(&steel);
    near
}

/// The hood of the steel pole with its bowl.
fn bowl(colour: [u8; 3], burns: Burns, state: State) -> Vec<Part> {
    const ROUND: u16 = 12;
    let mut hood = metal(state);
    let ring = |[x, wide, high, up]: [f32; 4]| -> Vec<Point> {
        (0..=ROUND)
            .map(|step| {
                let step = if step == ROUND { 0 } else { step };
                let [sine, cosine] = sine_and_cosine(f32::from(step) / f32::from(ROUND) * TAU);
                // Flat below, round above.
                let y = if sine < 0.0 {
                    sine * high * 0.45
                } else {
                    sine * high
                };
                [x, up + y, cosine * wide]
            })
            .collect()
    };
    let rings = [
        [0.375, 0.030, 0.030, 0.075],
        [0.33, 0.040, 0.044, 0.075],
        [0.22, 0.080, 0.080, 0.070],
        [0.08, 0.150, 0.115, 0.060],
        [-0.06, 0.170, 0.120, 0.055],
        [-0.19, 0.145, 0.090, 0.050],
        [-0.27, 0.080, 0.045, 0.045],
        [-0.295, 0.001, 0.001, 0.042],
    ];
    sheet(&mut hood, &rings.map(ring), [true, false], |_| DULL);
    // The hinge of the lid, and its latch.
    beam(
        &mut hood,
        [[0.13, 0.03, -0.10], [0.13, 0.03, 0.10]],
        [0.010, 0.012],
        0.0,
        RUSTY,
    );
    let mut near = vec![hood];
    let broken = burns == Burns::Dead && state >= State::Broken;
    let mut glass = glass(burns);
    let down = |y: f32, far: f32| -> Vec<Point> {
        (0..=16_u16)
            .map(|step| {
                let step = if step == 16 { 0 } else { step };
                let [sine, cosine] = sine_and_cosine(f32::from(step) / 16.0 * TAU);
                // Ribs that bend the light, and edges of what is broken.
                let rib = if step % 2 == 0 { 1.0 } else { 0.965 };
                let tear = if broken {
                    within(9, u32::from(step), [0.0, 0.05])
                } else {
                    0.0
                };
                [
                    -0.03 + cosine * far * rib * 1.12,
                    y - tear,
                    sine * far * rib,
                ]
            })
            .collect()
    };
    let tint = |_: Point| shine(colour, burns, GREY);
    if broken {
        sheet(
            &mut glass,
            &[down(0.035, 0.145), down(0.005, 0.147)],
            [true, false],
            tint,
        );
        let mut inside = [down(0.005, 0.143), down(0.035, 0.141)];
        for row in &mut inside {
            row.reverse();
        }
        inside.reverse();
        sheet(&mut glass, &inside, [true, false], |_| DARK);
    } else {
        let rows = [
            down(0.035, 0.145),
            down(-0.005, 0.150),
            down(-0.055, 0.128),
            down(-0.092, 0.080),
            down(-0.106, 0.001),
        ];
        sheet(&mut glass, &rows, [true, false], tint);
    }
    near.push(glass);
    near
}

/// How large the lenses of the beacon are: 12 inches, as the rules for American roads say.
const LENS: f32 = 0.1524;

/// The four lenses of the beacon: how far each is turned from -Z, and its colour.
fn lenses_of(burns: Burns) -> [(f32, Tint); 4] {
    let yellow = shine([255, 176, 44], burns, [168, 104, 36, 255]);
    let red = shine([255, 52, 34], burns, [122, 32, 28, 255]);
    [
        (PI * 0.5, yellow),
        (0.0, red),
        (-PI * 0.5, yellow),
        (PI, red),
    ]
}

/// Its lenses alone, so that it has the same colour from afar as from near.
fn beacon_from_afar(burns: Burns) -> Part {
    let mut far = glass(burns);
    for (turn, tint) in lenses_of(burns) {
        let first = far.at.len();
        let lens = [[0.0, 0.17], [0.03, 0.0]];
        lathe(
            &mut far,
            [0.0, 0.0, -0.17],
            [0.0, 0.0, -1.0],
            &lens,
            6,
            tint,
        );
        turn_about(&mut far, first, [0.0; 3], [0.0, turn, 0.0]);
    }
    far
}

/// The beacon: yellow to the county road, which goes from the west to the east, and red to the other two sides.
fn beacon(burns: Burns, state: State) -> Vec<Part> {
    let mut body = paint(YELLOW, State::Worn);
    let half = 0.185;
    body.block([0.0; 3], [half; 3], 0.02);
    lathe(
        &mut body,
        [0.0, half - 0.002, 0.0],
        [0.0, 1.0, 0.0],
        &[[0.0, 0.155], [0.05, 0.085], [0.08, 0.036], [0.08, 0.0]],
        8,
        WHITE,
    );
    lathe(
        &mut body,
        [0.0, -half + 0.002, 0.0],
        [0.0, -1.0, 0.0],
        &[[0.0, 0.12], [0.03, 0.06], [0.03, 0.0]],
        8,
        WHITE,
    );
    let mut lenses = glass(burns);
    for (turn, tint) in lenses_of(burns) {
        let first = body.at.len();
        // A face to -Z, which is turned to its side afterwards.
        lathe(
            &mut body,
            [0.0, 0.0, -half],
            [0.0, 0.0, -1.0],
            &[[0.0, 0.176], [0.022, 0.172], [0.022, LENS]],
            14,
            over(WHITE, 0.86),
        );
        for (inner, far) in [(false, LENS + 0.012), (true, LENS + 0.008)] {
            let row = |z: f32, open: f32| -> Vec<Point> {
                (0..=10_u16)
                    .map(|step| {
                        let part = f32::from(if inner { step } else { 10 - step }) / 10.0;
                        let turn = -open + part * (PI + 2.0 * open);
                        let [sine, cosine] = sine_and_cosine(turn);
                        [cosine * far, sine * far, -half - z]
                    })
                    .collect()
            };
            let rows = [row(0.02, 0.62), row(0.13, 0.36), row(0.25, 0.02)];
            sheet(&mut body, &rows, [false; 2], |_| {
                if inner {
                    [52, 48, 40, 255]
                } else {
                    over(WHITE, 0.9)
                }
            });
        }
        turn_about(&mut body, first, [0.0; 3], [0.0, turn, 0.0]);
        let first = lenses.at.len();
        lathe(
            &mut lenses,
            [0.0, 0.0, -half - 0.012],
            [0.0, 0.0, -1.0],
            &[
                [0.0, LENS],
                [0.018, LENS * 0.8],
                [0.034, LENS * 0.4],
                [0.038, 0.0],
            ],
            14,
            tint,
        );
        turn_about(&mut lenses, first, [0.0; 3], [0.0, turn, 0.0]);
    }
    let mut steel = metal(state);
    let top = Which::Beacon.hangs()[1];
    rod(
        &mut steel,
        &[[0.0, half + 0.07, 0.0], [0.0, top, 0.0]],
        0.021,
        8,
        DULL,
    );
    beam(
        &mut steel,
        [[0.0, top, -0.07], [0.0, top, 0.07]],
        [0.018, 0.030],
        0.004,
        RUSTY,
    );
    vec![body, steel, lenses]
}

/// A ball of white glass on a fitting of brass that is fastened to a ceiling.
fn porch(colour: [u8; 3], burns: Burns, state: State) -> Vec<Part> {
    let mut steel = metal(state);
    let top = Which::Porch.hangs()[1];
    let outline = [
        [0.0, 0.068],
        [0.012, 0.070],
        [0.028, 0.056],
        [0.050, 0.050],
        [0.062, 0.056],
        [0.082, 0.056],
        [0.082, 0.040],
    ];
    lathe(
        &mut steel,
        [0.0, top, 0.0],
        [0.0, -1.0, 0.0],
        &outline,
        12,
        [150, 126, 84, 255],
    );
    let mut near = vec![steel];
    let broken = burns == Burns::Dead && state >= State::Broken;
    let mut ball = glass(burns);
    let tint = shine(colour, burns, [226, 220, 204, 255]);
    if broken {
        // Teeth of glass in the fitting.
        let rows = |inner: bool| {
            let row = |y: f32, far: f32, torn: bool| -> Vec<Point> {
                (0..=12_u16)
                    .map(|step| {
                        let round = if step == 12 { 0 } else { step };
                        let turn = f32::from(round) / 12.0 * TAU;
                        let [sine, cosine] = sine_and_cosine(if inner { -turn } else { turn });
                        let which = u32::from(if inner { (12 - round) % 12 } else { round });
                        let down = if torn {
                            within(5, which, [0.0, 0.055])
                        } else {
                            0.0
                        };
                        [cosine * far, y - down, -sine * far]
                    })
                    .collect()
            };
            [row(0.040, 0.066, true), row(0.076, 0.045, false)]
        };
        sheet(&mut ball, &rows(false), [true, false], |_| tint);
        sheet(&mut ball, &rows(true), [true, false], |_| over(tint, 0.6));
    } else {
        let outline = [
            [0.0, 0.042],
            [0.010, 0.050],
            [0.030, 0.072],
            [0.062, 0.086],
            [0.095, 0.083],
            [0.128, 0.060],
            [0.148, 0.030],
            [0.153, 0.0],
        ];
        lathe(
            &mut ball,
            [0.0, 0.080, 0.0],
            [0.0, -1.0, 0.0],
            &outline,
            14,
            tint,
        );
    }
    near.push(ball);
    near
}

/// A dish of enamel on a stem, as they hang over pumps and in workshops.
fn canopy(colour: [u8; 3], burns: Burns, state: State) -> Vec<Part> {
    let mut enamel = paint(CREAM, state);
    let above = [
        [0.0, 0.032],
        [0.035, 0.040],
        [0.050, 0.070],
        [0.085, 0.135],
        [0.130, 0.180],
        [0.150, 0.186],
    ];
    lathe(
        &mut enamel,
        [0.0, 0.135, 0.0],
        [0.0, -1.0, 0.0],
        &above,
        18,
        [96, 126, 104, 255],
    );
    let below: [[f32; 2]; 4] = [[0.0, 0.183], [0.022, 0.176], [0.068, 0.128], [0.100, 0.0]];
    // From the rim up into the dish, seen from below.
    let rows = below.map(|[y, far]| {
        let row = (0..=18_u16).map(|step| {
            let step = if step == 18 { 0 } else { step };
            let [sine, cosine] = sine_and_cosine(f32::from(step) / 18.0 * TAU);
            [cosine * far, -0.014 + y, sine * far]
        });
        row.collect::<Vec<Point>>()
    });
    sheet(&mut enamel, &rows, [true; 2], soot);
    let mut near = vec![enamel];
    bulb(&mut near, colour, burns, state, 0.036);
    let top = Which::Canopy.hangs()[1];
    let stem = &mut near[1];
    rod(stem, &[[0.0, 0.13, 0.0], [0.0, top, 0.0]], 0.013, 6, DULL);
    lathe(
        stem,
        [0.0, top, 0.0],
        [0.0, -1.0, 0.0],
        &[[0.0, 0.055], [0.012, 0.055], [0.030, 0.022], [0.030, 0.012]],
        10,
        DULL,
    );
    near
}
