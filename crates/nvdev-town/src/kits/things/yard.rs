// SPDX-License-Identifier: GPL-3.0-only

//! What stands and lies in a yard: fences, a mailbox, a bin, washing on its line, what children played with, a shed, and
//! what somebody left behind it.
//!
//! A mailbox has its bottom 41 to 45 inches above the road (the postal service of the United States), and a seat of a swing
//! at least 12 inches above the ground (the handbook of its commission for the safety of products, table 7). A drum of 55
//! gallons, a bin of 20 and the fences of 36 and 48 inches are the sizes of a hardware store.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use super::car::parts;
use super::looks::{Things, dull};
use super::tools::{
    Dice, Point, Tools, board, curve, less, link, mound, part, pipe, plus, real, turn, unit,
};
use crate::kit::{MODULE, Material, Part, State, sine_and_cosine};
use crate::map::noise::noise;

use State::{Broken, Ruined, Worn};

const RIGHT: f32 = -FRAC_PI_2;

/// Makes a thing in a state. The dice give each its own cracks and bends.
pub(super) type Maker = fn(State, &mut Dice) -> Things;

/// What there is, and the states in which it is made.
#[rustfmt::skip]
pub(super) const YARD: &[(&str, Maker, &[State])] = &[
    ("fence_picket_2", picket_fence, &[Worn, Broken, Ruined]), ("fence_link_2", link_fence, &[Worn, Broken]),
    ("fence_post", fence_post, &[Worn]), ("mailbox", mailbox, &[Worn, Broken]), ("bin", bin, &[Worn, Broken]),
    ("line_washing", washing_line, &[Worn, Broken]), ("wash_sheet", sheet, &[Worn, Broken]), ("wash_towel", towel, &[Worn, Broken]),
    ("wash_shirt", shirt, &[Worn, Broken]), ("wash_trousers", trousers, &[Worn]),
    ("swing", swing, &[Worn]), ("swing_seat", swing_seat, &[Worn, Broken]), ("seesaw", seesaw, &[Worn]), ("sandbox", sandbox, &[Worn]),
    ("shed", shed, &[Worn, Broken]), ("doghouse", doghouse, &[Worn]), ("barrel", barrel, &[Worn, Broken, Ruined]),
    ("tyre", tyre, &[Worn, Broken]), ("ladder", ladder, &[Worn]), ("crate", crate_box, &[Worn, Broken]), ("bucket", bucket, &[Worn, Broken]),
    ("lawn_chair", lawn_chair, &[Worn, Broken]), ("toy_wagon", toy_wagon, &[Worn]), ("tricycle", tricycle, &[Broken]),
    ("ball", ball, &[Worn]), ("can_fuel", fuel_can, &[Worn]), ("bench", bench, &[Worn, Broken]), ("path_3", path, &[Worn, Broken]),
];

/// Two modules of a fence of pickets, 36 inches high, with the post at its beginning. Its outside looks to the north.
#[rustfmt::skip]
fn picket_fence(state: State, dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let gone = match state { Worn => 0.07, Broken => 0.26, _ => 0.5 };
    let wood = all.of(dull(Material::PaintedBoards, state));
    for n in 0..20_u8 {
        if dice.is(gone) {
            continue;
        }
        let high = 0.914 - dice.part() * 0.018;
        let top = if dice.is(gone * 0.6) {
            // It broke, and the lower part is left.
            let high = high * dice.between(0.35, 0.75);
            [[0.034, high - 0.05], [0.012, high + 0.03], [-0.034, high - 0.02]]
        } else {
            [[0.034, high - 0.055], [0.0, high], [-0.034, high - 0.055]]
        };
        let outline = [&[[-0.034, 0.045 + dice.part() * 0.02], [0.034, 0.05]][..], &top].concat();
        // Some hang on one nail.
        let slant = dice.about(0.012) + if dice.is(gone) { dice.about(0.30) } else { 0.0 };
        let at = [0.061 + f32::from(n) * 0.1219, 0.0, dice.part() * 0.005];
        board(wood, &outline, 0.018, at, &turn(dice.about(0.02), dice.about(0.03), slant), dice);
    }
    for y in [0.23, 0.69] {
        let long = if state == Worn || dice.is(0.4) { MODULE } else { MODULE * dice.between(0.45, 0.8) };
        let down = if long < MODULE { -0.10 } else { dice.about(0.008) };
        wood.plank([long, y + down * long / 2.0, 0.041], [long, 0.043, 0.019], &turn(0.0, 0.0, down), dice);
    }
    post(&mut all, state, 0.045, 0.99, dice);
    if state == Ruined {
        // The wind laid it down, and the post broke off.
        all.moved([0.0; 3], &turn(-1.46, 0.0, 0.0));
    }
    all
}

/// A post of a fence whose top is cut to a point.
fn post(all: &mut Things, state: State, half: f32, high: f32, dice: &mut Dice) {
    let wood = all.of(dull(Material::PaintedBoards, state));
    let first = wood.at.len();
    let ring = |out: f32, y: f32| -> Vec<Point> {
        [
            [-1.0, 1.0],
            [-1.0, -1.0],
            [1.0, -1.0],
            [1.0, 1.0],
            [-1.0, 1.0],
        ]
        .map(|[x, z]: [f32; 2]| [x * out, y, z * out])
        .into()
    };
    wood.net(
        &[
            ring(half, 0.0),
            ring(half, high - 0.05),
            ring(half + 0.008, high - 0.045),
            ring(half + 0.008, high - 0.03),
            ring(0.001, high),
        ],
        -1.0,
    );
    for n in first..wood.at.len() {
        // The grain goes up.
        let [x, y, z] = wood.at[n];
        wood.uv[n] = wood.surface.uv(y, x + z);
    }
    wood.shifted(first, [dice.part(), dice.part()]);
    wood.moved(first, [0.0, 0.0, 0.066], &turn(0.0, 0.0, dice.about(0.02)));
}

fn fence_post(state: State, dice: &mut Dice) -> Things {
    let mut all = Things::default();
    post(&mut all, state, 0.045, 0.99, dice);
    // In a whole fence weeds and sand hide its foot.
    mound(
        all.of(dull(Material::DryEarth, Worn)),
        [0.0, 0.0, 0.066],
        0.17,
        0.035,
        dice,
    );
    all
}

/// Two modules of a fence of wire, 48 inches high with meshes of 2 inches, on a pipe at each end.
#[rustfmt::skip]
fn link_fence(state: State, _dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let [wide, high] = [2.0 * MODULE, 1.18];
    let seed = u32::from(state == Broken);
    // It bulges where somebody climbed over it, and a corner is torn off the pipe.
    let torn = |x: f32, y: f32| if state == Broken { (1.0 - ((x - wide).abs() / 0.75 + y / 0.95)).max(0.0) } else { 0.0 };
    let place = |x: f32, y: f32| {
        let bulge = 0.09 * (noise([x * 1.3, y * 1.1], seed + 5) - 0.4) * (4.0 * x * (wide - x) / (wide * wide)).clamp(0.0, 1.0);
        let sag = -0.05 * (y / high) * (4.0 * x * (wide - x) / (wide * wide)) * if state == Broken { 1.6 } else { 0.5 };
        let curl = torn(x, y);
        [x - 0.35 * curl, 0.03 + y + sag + 0.30 * curl, bulge - 0.75 * curl]
    };
    let wire = all.of(dull(Material::Galvanised, state));
    let mesh = 0.0718;
    let count = 51_u8;
    for sign in [1.0, -1.0] {
        for n in 0..count {
            let from = f32::from(n) * mesh - high;
            // A wire goes up to one side; its ends are where it meets the frame.
            let at = |y: f32| { let x = from + y; [if sign > 0.0 { x } else { wide - x }, y] };
            let [low, up] = [(-from).max(0.0), (wide - from).min(high)];
            if up - low < 0.02 {
                continue;
            }
            let bends = if up - low > 0.8 { 2_u8 } else { 1 };
            let side = if n % 2 == 0 { 0.0018 } else { -0.0018 } * sign;
            let path: Vec<(Point, f32)> = (0..=bends).map(|m| {
                let [x, y] = at(low + (up - low) * f32::from(m) / f32::from(bends));
                (plus(place(x, y), [0.0, 0.0, side], 1.0), 0.0019)
            }).collect();
            ribbon(wire, &path);
        }
    }
    let bend = if state == Broken { -0.20 } else { -0.01 };
    let rail = curve(&[[0.0, high + 0.04, 0.03], [wide * 0.3, high + 0.04, 0.03], [wide * 0.55, high + 0.04 + bend, 0.02], [wide * 0.75, high + 0.04, 0.03], [wide, high + 0.04, 0.03]], 8);
    pipe(wire, &rail, 0.018, 7);
    pipe(wire, &[[0.0, 0.0, 0.03], [0.0, high + 0.07, 0.03]], 0.026, 9);
    wire.lathe([0.0, high + 0.07, 0.03], &turn(0.0, 0.0, 0.0), &[[0.030, -0.03], [0.031, 0.0], [0.022, 0.018], [0.0, 0.026]], 9);
    for y in [0.12, 0.5, 0.9] {
        // The bands that hold the wire.
        wire.lathe([0.0, y, 0.03], &turn(0.0, 0.0, 0.0), &[[0.026, -0.010], [0.029, -0.009], [0.029, 0.009], [0.026, 0.010]], 9);
    }
    all
}

/// A wire that is seen from the front and from behind, with a third of the triangles of a round one.
fn ribbon(part: &mut Part, path: &[(Point, f32)]) {
    for pair in path.windows(2) {
        let [(from, wide), (to, _)] = [pair[0], pair[1]];
        let way = unit(less(to, from));
        let aside = [-way[1] * wide, way[0] * wide, 0.0];
        let four = [
            plus(from, aside, -1.0),
            plus(from, aside, 1.0),
            plus(to, aside, 1.0),
            plus(to, aside, -1.0),
        ];
        part.flat(&four);
        part.flat(&[four[3], four[2], four[1], four[0]]);
    }
}

/// A box like a tunnel on a post, 43 inches above the road. Its door looks to the north.
#[rustfmt::skip]
fn mailbox(state: State, dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let wood = all.of(dull(Material::BareBoards, state));
    wood.plank([0.0, 0.52, 0.0], [0.52, 0.045, 0.045], &turn(0.0, 0.0, FRAC_PI_2), dice);
    wood.plank([0.0, 1.055, -0.08], [0.25, 0.045, 0.02], &turn(0.0, FRAC_PI_2, 0.0), dice);
    wood.plank([0.0, 0.90, -0.13], [0.17, 0.035, 0.018], &turn(0.75, 0.0, FRAC_PI_2), dice);
    wood.plank([0.0, 1.085, -0.08], [0.23, 0.075, 0.010], &turn(FRAC_PI_2, FRAC_PI_2, 0.0), dice);
    mound(all.of(dull(Material::DryEarth, Worn)), [0.0; 3], 0.16, 0.035, dice);

    let [wide, side, long] = [0.0825, 0.13, 0.48];
    let arch: Vec<[f32; 2]> = [[wide, 0.0]].into_iter().chain((0..=8_u8).map(|n| {
        let [sine, cosine] = sine_and_cosine(PI * f32::from(n) / 8.0);
        [wide * cosine, side + wide * sine]
    })).chain([[-wide, 0.0]]).collect();
    let steel = all.of(dull(Material::Galvanised, state));
    let first = steel.at.len();
    let seed = u32::from(state == Broken) + 2;
    let dent = |x: f32, y: f32, z: f32| {
        let push = if state == Broken { 0.045 } else { 0.012 } * (noise([z * 7.0 + x * 9.0, y * 9.0], seed) - 0.5);
        [x * (1.0 - push * 3.0), y - push.max(0.0) * y * 5.0, z]
    };
    let rows: Vec<Vec<Point>> = [0.0, 0.012, 0.12, 0.24, 0.36, 0.468, 0.48].iter().map(|z| {
        let rim = if *z < 0.02 || *z > 0.46 { 1.03 } else { 1.0 };
        arch.iter().map(|[x, y]| dent(x * rim, y * rim, *z)).collect()
    }).collect();
    let start = steel.triangles.len();
    steel.net(&rows, 0.5);
    steel.backs(start, 0.002);
    let back: Vec<Point> = arch.iter().rev().map(|[x, y]| dent(*x, *y, long)).collect();
    steel.flat(&back);
    let floor = [[-wide, 0.0], [wide, 0.0], [wide, long], [-wide, long]].map(|[x, z]| [x, 0.004, z]);
    steel.flat(&[floor[0], floor[3], floor[2], floor[1]]);
    steel.flat(&floor);
    // Its door hangs open, or is shut but not quite.
    let mut door = part(steel.surface);
    door.slab(&arch, 0.004, 0.0);
    door.tube(&[([0.0, 0.19, -0.02], 0.008), ([0.0, 0.19, 0.0], 0.006)], 6);
    door.moved(0, [0.0, 0.0, -0.005], &turn(if state == Broken { -2.1 } else { -0.12 }, 0.0, 0.0));
    steel.append(&door);
    steel.moved(first, [0.0, 1.10, -0.32], &turn(0.0, 0.0, 0.0));
    let red = all.of(dull(Material::PaintedMetal, state));
    let mut flag = part(red.surface);
    flag.block([0.0, 0.10, 0.0], [0.002, 0.10, 0.009], 0.0);
    flag.block([0.0, 0.175, 0.035], [0.002, 0.028, 0.045], 0.0);
    flag.moved(0, [wide + 0.006, 1.17, -0.10], &turn(if state == Broken { 1.9 } else { 0.15 }, 0.0, 0.0));
    red.append(&flag);
    all.moved([0.0; 3], &if state == Broken { turn(0.05, 0.2, 0.16) } else { turn(-0.02, 0.0, -0.035) });
    all
}

/// A bin of zinc of 20 gallons with its lid. One that is broken lies on its side.
#[rustfmt::skip]
fn bin(state: State, dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let steel = all.of(dull(Material::Galvanised, state));
    let seed = u32::from(state == Broken) + 9;
    let sides = 30_usize;
    let ring = |wide: f32, high: f32, rib: f32| -> Vec<Point> {
        (0..=sides).map(|n| {
            let [sine, cosine] = sine_and_cosine(real(n % sides) / real(sides) * TAU);
            let dent = (noise([cosine * 2.2 + 3.0, high * 4.0 + sine], seed) - 0.58).max(0.0) * if state == Broken { 0.24 } else { 0.12 } * (high * 7.0 - 0.3).clamp(0.0, 1.0);
            // The sheet is folded into ribs that run up.
            let out = wide + if n % 2 == 0 { rib } else { 0.0 } - dent;
            [out * sine, high, -out * cosine]
        }).collect()
    };
    let rows = [ring(0.0, 0.02, 0.0), ring(0.205, 0.02, 0.0), ring(0.213, 0.0, 0.0), ring(0.215, 0.04, 0.0), ring(0.215, 0.07, 0.008), ring(0.232, 0.33, 0.008), ring(0.246, 0.58, 0.008), ring(0.248, 0.61, 0.0), ring(0.254, 0.65, 0.0), ring(0.250, 0.662, 0.0), ring(0.243, 0.655, 0.0), ring(0.238, 0.58, 0.0), ring(0.222, 0.33, 0.0), ring(0.205, 0.07, 0.0), ring(0.0, 0.04, 0.0)];
    steel.net(&rows, 0.6);
    for side in [1.0, -1.0] {
        let handle = [[0.250, 0.52, -0.055], [0.275, 0.52, -0.055], [0.292, 0.50, 0.0], [0.275, 0.52, 0.055], [0.250, 0.52, 0.055]];
        pipe(steel, &curve(&handle.map(|[x, y, z]| [x * side, y, z * side]), 6), 0.006, 5);
    }
    let mut lid = part(steel.surface);
    lid.lathe([0.0; 3], &turn(0.0, 0.0, 0.0), &[[0.250, 0.0], [0.268, -0.03], [0.272, -0.028], [0.268, 0.0], [0.250, 0.012], [0.17, 0.045], [0.06, 0.06], [0.0, 0.061]], 20);
    let first = lid.triangles.len();
    lid.lathe([0.0; 3], &turn(0.0, 0.0, 0.0), &[[0.25, -0.004], [0.17, 0.040], [0.0, 0.056]], 20);
    for three in &mut lid.triangles[first..] {
        three.swap(1, 2);
    }
    pipe(&mut lid, &curve(&[[-0.06, 0.055, 0.0], [-0.06, 0.09, 0.0], [0.06, 0.09, 0.0], [0.06, 0.055, 0.0]], 6), 0.007, 5);
    if state == Broken {
        steel.moved(0, [0.0, 0.255, 0.0], &turn(FRAC_PI_2 + 0.02, 0.0, 0.0));
        lid.moved(0, [0.42, 0.03, 0.55], &turn(0.05, 0.6, 0.04));
        steel.append(&lid);
        spill(&mut all, [0.0, 0.0, 0.85], dice);
    } else {
        lid.moved(0, [0.035, 0.668, 0.01], &turn(0.03, 0.4, -0.10));
        steel.append(&lid);
    }
    all
}

/// Rubbish that fell out of a bin: tins, papers and rags.
#[rustfmt::skip]
fn spill(all: &mut Things, at: Point, dice: &mut Dice) {
    for n in 0..5_u8 {
        let by = [at[0] + dice.about(0.28), 0.034, at[2] + dice.about(0.30)];
        let mut tin = super::rubble::tin(if n % 2 == 0 { Broken } else { Worn }, dice);
        tin.moved(by, &turn(FRAC_PI_2, dice.about(3.0), 0.0));
        all.join(tin);
    }
    for _ in 0..3 {
        let mut paper = super::rubble::paper(Worn, dice);
        paper.moved([at[0] + dice.about(0.35), 0.004, at[2] + dice.about(0.35)], &turn(0.0, dice.about(3.0), 0.0));
        all.join(paper);
    }
}

/// Two posts like a T, five modules from each other, with four lines between them.
#[rustfmt::skip]
fn washing_line(state: State, dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let long = 5.0 * MODULE;
    let steel = all.of(dull(Material::PaintedMetal, state).colour([126, 130, 118]));
    for (x, lean) in [(0.0, -0.02), (long, if state == Broken { 0.10 } else { 0.03 })] {
        let first = steel.at.len();
        pipe(steel, &[[0.0, 0.0, 0.0], [0.0, 1.98, 0.0]], 0.030, 10);
        pipe(steel, &[[0.0, 1.95, -0.62], [0.0, 1.95, 0.62]], 0.021, 8);
        for side in [-1.0, 1.0] {
            pipe(steel, &[[0.0, 1.66, 0.0], [0.0, 1.93, 0.34 * side]], 0.011, 6);
        }
        steel.moved(first, [x, 0.0, 0.0], &turn(0.0, 0.0, lean));
    }
    for x in [0.0, long] {
        mound(all.of(dull(Material::DryEarth, Worn)), [x, 0.0, 0.0], 0.20, 0.05, dice);
    }
    let rope = all.of(dull(Material::Canvas, State::Worn));
    for (n, z) in LINES.into_iter().enumerate() {
        let gone = state == Broken && n == 2;
        let path = if gone {
            // It tore, and lies from its hook to the ground.
            vec![[0.02, 1.96, z], [0.10, 1.2, z + 0.02], [0.18, 0.12, z + 0.03], [0.55, 0.004, z + 0.10], [1.2, 0.004, z - 0.06], [1.9, 0.004, z + 0.12]]
        } else {
            (0..=10_u8).map(|n| { let x = long * f32::from(n) / 10.0; [x, line_height(x), z] }).collect()
        };
        pipe(rope, &path, 0.0035, 3);
    }
    all
}

/// Where the lines are between the arms.
pub(super) const LINES: [f32; 4] = [-0.55, -0.19, 0.19, 0.55];

/// How high a line is so far from its first post.
pub(super) fn line_height(x: f32) -> f32 {
    let part = x / (5.0 * MODULE);
    1.965 - 0.17 * 4.0 * part * (1.0 - part)
}

/// Cloth that hangs over a line: its shape from its left edge to its right one and from the line down, folds, and holes.
#[rustfmt::skip]
fn cloth(all: &mut Things, surface: crate::kit::Surface, cells: [usize; 2], dice: &mut Dice, shape: impl Fn(f32, f32) -> [f32; 2]) {
    let seed = 40 + u32::try_from(dice.one_of(50)).unwrap_or(0);
    let mut one = part(surface);
    one.sheet(cells, |a, b| {
        let [x, y] = shape(a, b);
        let fold = 0.030 * sine_and_cosine(x * 17.0 + 2.0 * noise([x * 3.0, 0.3], seed))[0] * (0.25 + b);
        let blow = 0.10 * b * b * (noise([x * 1.4, y * 1.2], seed + 1) - 0.2);
        // Pegs hold it, and between them it hangs a little lower.
        let slack = 0.02 * (1.0 - b) * sine_and_cosine(a * PI * 3.0)[0].abs();
        [x, y - slack, fold + blow]
    });
    // Moths and the sun made holes, and the lower edge is in shreds.
    let worn = move |[x, y, _]: Point| 0.90 - noise([x * 6.0, y * 6.0], seed + 2) - 0.25 * (noise([x * 23.0, y * 5.0], seed + 3) - 0.5);
    let mut one = one.cut(worn, 0.0).0;
    one.backs(0, 0.0025);
    all.of(surface).append(&one);
}

fn peg(all: &mut Things, x: f32) {
    let wood = all.of(dull(Material::BareBoards, Worn));
    wood.block_turned(
        [x, -0.012, 0.0],
        [0.006, 0.042, 0.008],
        0.0,
        &turn(0.0, 0.0, 0.06),
    );
}

/// A linen sheet, folded over the line. All washing has its origin on the line.
fn sheet(state: State, dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let linen = dull(Material::Cotton, state).colour([206, 200, 184]);
    let long = if state == Broken { 1.05 } else { 1.35 };
    cloth(&mut all, linen, [16, 9], dice, |a, b| {
        [-0.85 + 1.7 * a, 0.004 - long * b]
    });
    let first = all.of(linen).at.len();
    cloth(&mut all, linen, [10, 2], dice, |a, b| {
        [-0.85 + 1.7 * a, 0.004 - 0.32 * b]
    });
    all.of(linen)
        .moved(first, [0.0, 0.0, 0.012], &turn(0.05, 0.0, 0.0));
    for x in [-0.8, -0.27, 0.3, 0.82] {
        peg(&mut all, x);
    }
    all
}

fn towel(state: State, dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let colour = if state == Broken {
        [150, 92, 74]
    } else {
        [122, 146, 148]
    };
    cloth(
        &mut all,
        dull(Material::Cotton, state).colour(colour),
        [9, 10],
        dice,
        |a, b| [-0.27 + 0.54 * a, 0.004 - 0.92 * b],
    );
    for x in [-0.25, 0.25] {
        peg(&mut all, x);
    }
    all
}

/// A shirt that hangs from its hem, so its sleeves point down.
fn shirt(state: State, dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let colour = if state == Broken {
        [104, 112, 96]
    } else {
        [172, 176, 178]
    };
    let linen = dull(Material::Cotton, state).colour(colour);
    cloth(&mut all, linen, [9, 9], dice, |a, b| {
        // The shoulders slope to the collar, which is the lowest.
        let across = 2.0 * a - 1.0;
        let wide = 0.27 - 0.03 * b * b;
        [
            across * wide,
            0.004 - (0.66 + 0.07 * (1.0 - across.abs())) * b,
        ]
    });
    for side in [-1.0, 1.0] {
        cloth(&mut all, linen, [4, 8], dice, |a, b| {
            let a = if side > 0.0 { a } else { 1.0 - a } - 0.5;
            [
                side * (0.215 + 0.10 * b + a * (0.17 - 0.06 * b)),
                -0.53 - 0.52 * b - 0.05 * (1.0 - b) * a,
            ]
        });
    }
    for x in [-0.24, 0.24] {
        peg(&mut all, x);
    }
    all
}

/// Work trousers that hang from their waist.
fn trousers(state: State, dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let denim = dull(Material::Denim, state);
    cloth(&mut all, denim, [8, 4], dice, |a, b| {
        [(2.0 * a - 1.0) * (0.20 + 0.04 * b), 0.004 - 0.30 * b]
    });
    for side in [-1.0, 1.0] {
        cloth(&mut all, denim, [5, 10], dice, |a, b| {
            let a = if side > 0.0 { a } else { 1.0 - a } - 0.5;
            [
                side * (0.122 + 0.02 * b + a * (0.235 - 0.05 * b)),
                -0.27 - 0.80 * b,
            ]
        });
    }
    for x in [-0.17, 0.17] {
        peg(&mut all, x);
    }
    all
}

/// Where the seats of the swing hang.
pub(super) const SEATS: [f32; 2] = [-0.62, 0.62];
pub(super) const SWING: f32 = 2.32;

/// Two pairs of legs with a bar on them. Its seats are pieces of their own, which swing.
#[rustfmt::skip]
fn swing(state: State, dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let steel = all.of(dull(Material::PaintedMetal, state).colour([150, 74, 48]));
    pipe(steel, &[[-1.42, SWING, 0.0], [1.42, SWING, 0.0]], 0.030, 10);
    for x in [-1.30, 1.30] {
        for z in [-0.80, 0.80] {
            pipe(steel, &curve(&[[x, SWING - 0.01, 0.0], [x * 1.02, SWING * 0.6, z * 0.38], [x * 1.12, 0.0, z]], 4), 0.026, 9);
        }
        pipe(steel, &[[x * 1.07, 0.85, -0.51], [x * 1.07, 0.85, 0.51]], 0.018, 7);
        steel.lathe([x, SWING, 0.0], &turn(0.0, 0.0, FRAC_PI_2), &[[0.032, -0.05], [0.040, -0.045], [0.040, 0.045], [0.032, 0.05]], 10);
    }
    for seat in SEATS {
        for x in [seat - 0.21, seat + 0.21] {
            steel.block([x, SWING - 0.035, 0.0], [0.008, 0.030, 0.014], 0.0);
        }
    }
    for x in [-1.30, 1.30] {
        for z in [-0.80, 0.80] {
            mound(all.of(dull(Material::DryEarth, Worn)), [x * 1.12, 0.0, z], 0.16, 0.04, dice);
        }
    }
    all
}

/// A seat on its two chains, or on one. Its origin is the bar.
fn swing_seat(state: State, dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let low = 0.46 - SWING;
    let steel = all.of(dull(Material::Rust, Worn));
    link(steel, [-0.21, -0.06, 0.0], [-0.21, low + 0.02, 0.0], dice);
    let mut seat = part(dull(Material::BareBoards, state));
    seat.lump([0.25, 0.014, 0.085], 0.012, 4, |[x, y, z]| {
        [x, y - 0.02 * (1.0 - x * x * 16.0), z]
    });
    if state == Broken {
        link(steel, [0.21, -0.06, 0.0], [0.24, -0.62, 0.02], dice);
        seat.moved(0, [-0.20, low - 0.23, 0.0], &turn(0.1, 0.0, -1.45));
    } else {
        link(steel, [0.21, -0.06, 0.0], [0.21, low + 0.02, 0.0], dice);
        seat.moved(0, [0.0, low, 0.0], &turn(0.0, 0.0, 0.03));
    }
    all.of(seat.surface).append(&seat);
    all
}

/// A long board on a bar, down at one end.
#[rustfmt::skip]
fn seesaw(state: State, dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let steel = all.of(dull(Material::PaintedMetal, state).colour([82, 104, 118]));
    pipe(steel, &[[-0.30, 0.52, 0.0], [0.30, 0.52, 0.0]], 0.024, 8);
    for x in [-0.27, 0.27] {
        for z in [-0.32, 0.32] {
            pipe(steel, &[[x, 0.52, 0.0], [x, 0.0, z]], 0.020, 8);
        }
    }
    let slope = 0.262;
    let start = steel.at.len();
    for z in [-1.32, 1.32] {
        let grip = [[-0.16, 0.0, z], [-0.17, 0.20, z], [0.0, 0.24, z], [0.17, 0.20, z], [0.16, 0.0, z]];
        pipe(steel, &curve(&grip, 8), 0.011, 6);
    }
    steel.moved(start, [0.0, 0.565, 0.0], &turn(slope, 0.0, 0.0));
    let wood = all.of(dull(Material::PaintedBoards, state).colour([176, 146, 74]));
    let first = wood.at.len();
    wood.plank([0.0, 0.0, 0.0], [1.85, 0.12, 0.02], &turn(FRAC_PI_2, FRAC_PI_2, 0.0), dice);
    wood.moved(first, [0.0, 0.565, 0.0], &turn(slope, 0.0, 0.0));
    all
}

/// Four boards on their edge with sand between them, a bucket that is half in it, and a spade.
#[rustfmt::skip]
fn sandbox(state: State, dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let half = MODULE * 0.9;
    let sand = all.of(dull(Material::Sand, state));
    sand.sheet([12, 12], |a, b| {
        let [x, z] = [(a - 0.5) * 2.0 * half, (b - 0.5) * 2.0 * half];
        // The wind heaps it up in one corner, and it runs over the edge there.
        let drift = 0.14 * (a * b).powi(2);
        [x, 0.07 + drift + 0.10 * (noise([x * 1.7, z * 1.7], 71) - 0.4), z]
    });
    let wood = all.of(dull(Material::PaintedBoards, state).colour([150, 160, 142]));
    for n in 0..4_u8 {
        let yaw = f32::from(n) * FRAC_PI_2;
        let first = wood.at.len();
        wood.plank([0.0, 0.0, 0.0], [half + 0.02, 0.11, 0.019], &turn(0.0, 0.0, dice.about(0.012)), dice);
        // The seat in the corner.
        let corner = [[-half + 0.02, -half + 0.02], [-half + 0.42, -half + 0.02], [-half + 0.02, -half + 0.42]];
        let mut seat = part(wood.surface);
        board(&mut seat, &corner, 0.019, [0.0; 3], &turn(0.0, 0.0, 0.0), dice);
        seat.moved(0, [0.0, 0.245, 0.0], &turn(-FRAC_PI_2, 0.0, 0.0));
        wood.moved(first, [0.0, 0.11, -half], &turn(0.04, 0.0, 0.0));
        if n != 2 {
            wood.append(&seat);
        }
        wood.moved(first, [0.0; 3], &turn(0.0, yaw, 0.0));
    }
    let mut pail = bucket(Worn, dice);
    for one in &mut pail.parts {
        for at in &mut one.at {
            *at = at.map(|n| n * 0.6);
        }
    }
    pail.moved([0.25, 0.10, 0.1], &turn(1.1, 0.7, 0.0));
    all.join(pail);
    all
}

/// A shed of upright boards under a roof of corrugated steel, two modules wide and one and a half deep. Its door looks to
/// the north.
#[rustfmt::skip]
fn shed(state: State, dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let [wide, deep] = [MODULE, 0.75 * MODULE];
    let gone = if state == Broken { 0.20 } else { 0.05 };
    let slope = 0.17;
    let top = |z: f32| 1.98 - slope * z;
    let wood = all.of(dull(Material::BareBoards, state));
    // Four walls: where each begins, which way it goes, and how long it is.
    let walls = [([-wide, -deep], [1.0, 0.0], 2.0 * wide, 0.0), ([wide, -deep], [0.0, 1.0], 2.0 * deep, -FRAC_PI_2), ([wide, deep], [-1.0, 0.0], 2.0 * wide, PI), ([-wide, deep], [0.0, -1.0], 2.0 * deep, FRAC_PI_2)];
    for (side, (from, way, long, yaw)) in walls.into_iter().enumerate() {
        let count = if side % 2 == 0 { 14_u8 } else { 11 };
        let step = long / f32::from(count);
        for n in 0..count {
            let along = (f32::from(n) + 0.5) * step;
            let [x, z] = [from[0] + way[0] * along, from[1] + way[1] * along];
            // The door is in the front, five boards wide.
            if (side == 0 && (4..9).contains(&n)) || dice.is(gone) {
                continue;
            }
            let half = step / 2.0 - 0.003 - dice.part() * 0.004;
            let [a, b] = [-half, half].map(|by| top(z - way[1] * by) - 0.01);
            let foot = 0.02 + dice.part() * dice.part() * if state == Broken { 0.35 } else { 0.12 };
            let outline = [[-half, 0.02], [half, foot], [half, a], [-half, b]];
            board(wood, &outline, 0.019, [x, 0.0, z], &turn(0.0, yaw, dice.about(0.008)), dice);
        }
    }
    // The frame that one sees through the gaps, and the door that hangs on one hinge. Its sill lies on the ground.
    for x in [-wide + 0.05, wide - 0.05] {
        wood.plank([x, 0.03, 0.0], [deep - 0.09, 0.05, 0.03], &turn(0.0, FRAC_PI_2, 0.0), dice);
    }
    for z in [-deep + 0.05, deep - 0.05] {
        wood.plank([0.0, 0.03, z], [wide - 0.02, 0.05, 0.03], &turn(0.0, 0.0, 0.0), dice);
        for x in [-wide + 0.05, wide - 0.05] {
            wood.plank([x, top(z) / 2.0, z], [top(z) / 2.0, 0.035, 0.035], &turn(0.0, 0.0, FRAC_PI_2), dice);
        }
        wood.plank([0.0, top(z) - 0.05, z], [wide - 0.02, 0.04, 0.03], &turn(0.0, 0.0, 0.0), dice);
    }
    let mut door = part(wood.surface);
    for n in 0..5_u8 {
        let x = 0.09 + f32::from(n) * 0.174;
        board(&mut door, &[[-0.084, 0.03 + dice.part() * 0.05], [0.084, 0.03], [0.084, 1.98], [-0.084, 1.98]], 0.019, [x, 0.0, 0.0], &turn(0.0, 0.0, 0.0), dice);
    }
    for (y, tilt) in [(0.35, 0.0), (1.65, 0.0), (1.0, 0.98)] {
        door.plank([0.435, y, 0.030], [if tilt > 0.0 { 0.72 } else { 0.42 }, 0.045, 0.011], &turn(0.0, 0.0, tilt), dice);
    }
    door.moved(0, [-wide + 4.0 * wide / 7.0, 0.02, -deep], &turn(0.0, if state == Broken { 1.35 } else { 0.28 }, if state == Broken { -0.09 } else { -0.02 }));
    wood.append(&door);
    // The roof is one sheet beside the other, with real waves at its edges.
    let steel = all.of(dull(Material::Galvanised, state));
    for n in 0..3_u8 {
        let first = steel.at.len();
        let start = steel.triangles.len();
        let lift = if state == Broken && n == 2 { 0.30 } else { 0.012 * f32::from(n % 2) };
        steel.sheet([36, 2], |a, b| {
            let [x, z] = [(a - 0.5) * 0.93, (b - 0.5) * (2.0 * deep + 0.40)];
            let wave = 0.011 * sine_and_cosine(x / 0.076 * TAU)[0];
            [x, wave + lift * (0.5 - b).max(0.0), z]
        });
        steel.backs(start, 0.002);
        steel.moved(first, [(f32::from(n) - 1.0) * 0.86, top(0.0) + 0.03, 0.0], &turn(slope, 0.0, dice.about(0.01)));
    }
    if state == Broken {
        // It leans, and its foot stays where it stood.
        for at in all.parts.iter_mut().flat_map(|part| &mut part.at) {
            at[0] -= 0.055 * at[1];
        }
    }
    all
}

/// The house of a dog, with a round door and a roof of two boards on each side.
#[rustfmt::skip]
fn doghouse(state: State, dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let [half, deep, wall, ridge] = [0.36, 0.46, 0.46, 0.78];
    let red = dull(Material::PaintedBoards, state).colour([156, 74, 58]);
    // The front is a sheet with many cells, out of which the gable and the door are cut.
    let gable = [[-half, 0.05], [half, 0.05], [half, wall], [0.0, ridge], [-half, wall]];
    let door = |[x, y, _]: Point| {
        let up = (y - 0.30).max(0.0);
        (x * x + up * up).sqrt() - 0.155
    };
    for z in [-deep, deep] {
        let mut one = part(red);
        one.sheet([12, 12], |a, b| [half - 2.0 * half * a, ridge - (ridge - 0.05) * b, 0.0]);
        let mut one = one.cut(|p| (-super::tools::outside(&gable, [p[0], p[1]])).min(if z < 0.0 { door(p) } else { 1.0 }), 0.0).0;
        one.backs(0, 0.018);
        one.moved(0, [0.0, 0.0, z], &turn(0.0, if z < 0.0 { 0.0 } else { PI }, 0.0));
        all.of(red).append(&one);
    }
    // The rim of the door, the sides, and the roof, whose boards stand out over the front.
    let trim = all.of(dull(Material::PaintedBoards, state));
    let arch: Vec<Point> = (0..=10_u8).map(|n| {
        let [sine, cosine] = sine_and_cosine(PI * f32::from(n) / 10.0);
        [0.168 * cosine, 0.30 + 0.168 * sine, -deep - 0.006]
    }).collect();
    let rim: Vec<Point> = [[0.168, 0.05, -deep - 0.006]].into_iter().chain(arch).chain([[-0.168, 0.05, -deep - 0.006]]).collect();
    let rim: Vec<Point> = rim.into_iter().rev().collect();
    trim.sweep(&rim, [0.0, 0.0, -1.0], &[[-0.016, -0.01], [0.016, -0.01], [0.016, 0.01], [-0.016, 0.01]]);
    for side in [-1.0, 1.0] {
        for n in 0..3_u8 {
            all.of(red).plank([(half - 0.010) * side, 0.12 + 0.14 * f32::from(n), 0.0], [deep, 0.069, 0.009], &turn(0.0, FRAC_PI_2, dice.about(0.01)), dice);
        }
        let boards = all.of(dull(Material::BareBoards, state));
        for n in 0..3_u8 {
            let down = 0.09 + 0.165 * f32::from(n);
            let slope = 0.7266;
            let [sine, cosine] = sine_and_cosine(slope);
            let at = [side * down * cosine, ridge + 0.025 - down * sine + 0.006 * f32::from(2 - n), dice.about(0.012)];
            let first = boards.at.len();
            boards.plank([0.0; 3], [deep + 0.09, 0.088, 0.009], &turn(FRAC_PI_2, FRAC_PI_2, 0.0), dice);
            boards.moved(first, at, &turn(0.0, 0.0, -side * slope));
        }
    }
    all
}

/// A drum of 55 gallons with two hoops. The one that is broken lies down.
#[rustfmt::skip]
fn barrel(state: State, _dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let surface = match state {
        Worn => dull(Material::PaintedMetal, Worn).colour([64, 92, 112]),
        Broken => dull(Material::PaintedMetal, Broken),
        _ => dull(Material::Rust, Ruined),
    };
    let steel = all.of(surface);
    let r = 0.286;
    let open = state == Ruined;
    let mut profile = vec![[0.0, 0.016], [r - 0.012, 0.016], [r - 0.008, 0.0], [r + 0.004, 0.0], [r + 0.005, 0.014], [r, 0.020], [r, 0.282], [r + 0.011, 0.292], [r + 0.011, 0.302], [r, 0.312], [r, 0.572], [r + 0.011, 0.582], [r + 0.011, 0.592], [r, 0.602], [r, 0.856], [r + 0.006, 0.862], [r + 0.005, 0.878], [r - 0.006, 0.878]];
    profile.extend(if open { vec![[r - 0.008, 0.85], [r - 0.010, 0.05], [0.0, 0.03]] } else { vec![[r - 0.010, 0.860], [0.0, 0.858]] });
    steel.lathe([0.0; 3], &turn(0.0, 0.0, 0.0), &profile, 24);
    let seed = 50 + u32::from(state == Broken);
    for at in &mut steel.at {
        let [x, y, z] = *at;
        // The same for the inside and the outside.
        let far = (x * x + z * z).sqrt().max(0.02);
        let dent = 1.0 - (noise([x / far * 1.5 + 9.0, y * 3.0 + z / far * 1.2], seed) - 0.55).max(0.0) * if state == Worn { 0.12 } else { 0.32 };
        *at = [x * dent, y, z * dent];
    }
    if !open {
        steel.lathe([0.17, 0.860, 0.0], &turn(0.0, 0.0, 0.0), &[[0.034, -0.01], [0.034, 0.010], [0.026, 0.013], [0.0, 0.013]], 10);
        steel.lathe([-0.20, 0.860, 0.0], &turn(0.0, 0.0, 0.0), &[[0.018, -0.01], [0.018, 0.010], [0.0, 0.012]], 8);
    }
    if state == Broken {
        all.moved([0.0; 3], &turn(FRAC_PI_2, 0.0, 0.4));
    }
    all
}

/// An old tyre that lies there, or two on each other.
fn tyre(state: State, dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let rubber = all.of(dull(Material::Rubber, state));
    for n in 0..if state == Broken { 2_u8 } else { 1 } {
        let first = rubber.at.len();
        parts::tyre(rubber, parts::TYRE);
        let lie = turn(dice.about(0.03), dice.about(3.0), FRAC_PI_2);
        rubber.moved(
            first,
            [
                0.05 * f32::from(n),
                0.09 + 0.18 * f32::from(n),
                0.03 * f32::from(n),
            ],
            &lie,
        );
    }
    all
}

/// A ladder of nine rungs, flat on its side rails. One rung is gone.
#[rustfmt::skip]
fn ladder(state: State, dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let wood = all.of(dull(Material::BareBoards, state));
    for side in [-1.0, 1.0] {
        wood.plank([0.0, 0.036, 0.20 * side], [1.40, 0.036, 0.014], &turn(0.0, 0.03 * side, 0.0), dice);
    }
    for n in (0..9_u8).filter(|n| *n != 5) {
        let x = -1.24 + f32::from(n) * 0.31;
        pipe(wood, &[[x, 0.036, -0.21], [x + dice.about(0.01), 0.036, 0.21]], 0.014, 7);
    }
    all
}

/// A box of slats for fruit. The one that is broken has lost a side.
#[rustfmt::skip]
fn crate_box(state: State, dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let wood = all.of(dull(Material::BareBoards, state));
    let [long, wide] = [0.30, 0.20];
    for side in [-1.0, 1.0] {
        wood.plank([long * side, 0.15, 0.0], [wide, 0.145, 0.010], &turn(0.0, FRAC_PI_2, 0.0), dice);
        for n in 0..3_u8 {
            if state == Broken && (side > 0.0 || n == 2) {
                continue;
            }
            wood.plank([0.0, 0.05 + f32::from(n) * 0.10, (wide + 0.006) * side], [long + 0.012, 0.040, 0.005], &turn(0.0, 0.0, dice.about(0.02)), dice);
        }
    }
    for n in 0..4_u8 {
        wood.plank([0.0, 0.006, -0.15 + f32::from(n) * 0.10], [long, 0.044, 0.006], &turn(FRAC_PI_2, 0.0, 0.0), dice);
    }
    if state == Broken {
        for n in 0..2_u8 {
            wood.plank([dice.about(0.1), 0.008, 0.34 + 0.12 * f32::from(n)], [long, 0.04, 0.005], &turn(FRAC_PI_2, dice.about(0.5), 0.0), dice);
        }
    }
    all
}

/// A pail of zinc with its handle. The one that is broken lies on its side.
#[rustfmt::skip]
fn bucket(state: State, _dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let steel = all.of(dull(Material::Galvanised, state));
    let profile = [[0.0, 0.012], [0.098, 0.012], [0.102, 0.0], [0.106, 0.002], [0.112, 0.05], [0.142, 0.262], [0.148, 0.262], [0.150, 0.270], [0.144, 0.274], [0.138, 0.262], [0.104, 0.02], [0.0, 0.018]];
    steel.lathe([0.0; 3], &turn(0.0, 0.0, 0.0), &profile, 18);
    let fallen = [[0.146, 0.25, 0.0], [0.15, 0.24, 0.10], [0.0, 0.20, 0.19], [-0.15, 0.24, 0.10], [-0.146, 0.25, 0.0]];
    pipe(steel, &curve(&fallen, 10), 0.0035, 4);
    for side in [-1.0, 1.0] {
        steel.block([0.148 * side, 0.245, 0.0], [0.004, 0.018, 0.014], 0.0);
    }
    if state == Broken {
        all.moved([0.0; 3], &turn(FRAC_PI_2 - 0.16, 0.0, 0.0));
    }
    all
}

/// A chair for the garden of one bent pipe, with a seat and a back of pressed steel like a shell.
#[rustfmt::skip]
fn lawn_chair(state: State, _dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let colour = if state == Broken { [168, 160, 140] } else { [108, 146, 128] };
    let steel = all.of(dull(Material::PaintedMetal, state).colour(colour));
    // The seat goes up into the back, and the back spreads like a fan with grooves.
    let line = [[0.40, -0.25], [0.415, -0.20], [0.40, -0.05], [0.375, 0.10], [0.40, 0.21], [0.52, 0.27], [0.70, 0.33], [0.86, 0.385]];
    let half = [0.225, 0.24, 0.25, 0.235, 0.21, 0.26, 0.31, 0.235];
    let rows: Vec<Vec<Point>> = line.iter().zip(half).map(|([y, z], half)| (0..=6_u8).rev().map(|n| {
        let a = f32::from(n) / 3.0 - 1.0;
        [a * half, y + 0.045 * a * a * if *z > 0.24 { 0.3 } else { 1.0 }, z - if *z > 0.2 { 0.05 * a * a } else { 0.0 }]
    }).collect()).collect();
    let net = super::tools::Net { rows, mirrored: [false; 2] };
    let start = steel.triangles.len();
    steel.sheet([14, 12], |a, b| {
        let at = net.at(1.0 - b, a);
        let groove = if b < 0.52 { 0.007 * sine_and_cosine(a * TAU * 5.0)[0] } else { 0.0 };
        plus(at, [0.0, 0.0, 1.0], groove)
    });
    steel.backs(start, 0.004);
    for side in [-1.0, 1.0] {
        let frame = [[0.23, 0.36, 0.26], [0.25, 0.62, 0.20], [0.27, 0.63, -0.02], [0.27, 0.62, -0.27], [0.27, 0.30, -0.30], [0.265, 0.012, -0.28], [0.262, 0.012, -0.05], [0.26, 0.012, 0.26], [0.20, 0.012, 0.33], [0.0, 0.012, 0.34]];
        pipe(steel, &curve(&frame.map(|[x, y, z]| [x * side, y, z]), 22), 0.0125, 6);
        pipe(steel, &[[0.262 * side, 0.36, -0.22], [0.19 * side, 0.385, -0.18]], 0.009, 5);
    }
    if state == Broken {
        all.moved([0.0; 3], &turn(-1.52, 0.0, 0.0));
    }
    all
}

/// A small wagon of red steel with four wheels and a handle.
#[rustfmt::skip]
fn toy_wagon(state: State, _dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let red = all.of(dull(Material::PaintedMetal, state));
    let ring = |half: [f32; 2], y: f32| -> Vec<Point> {
        [[-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(|[x, z]: [f32; 2]| [x * half[0], y, z * half[1]]).into()
    };
    red.net(&[ring([0.001, 0.001], 0.16), ring([0.19, 0.41], 0.16), ring([0.20, 0.43], 0.17), ring([0.205, 0.435], 0.255), ring([0.215, 0.445], 0.26), ring([0.205, 0.435], 0.265), ring([0.196, 0.425], 0.255), ring([0.19, 0.42], 0.172), ring([0.001, 0.001], 0.168)], 0.4);
    let rust = all.of(dull(Material::Rust, Worn));
    pipe(rust, &curve(&[[0.0, 0.13, -0.38], [0.0, 0.12, -0.55], [0.02, 0.06, -0.80], [0.05, 0.02, -1.02]], 5), 0.009, 5);
    pipe(rust, &[[-0.03, 0.02, -1.03], [0.13, 0.02, -1.01]], 0.010, 5);
    for z in [-0.29, 0.29] {
        let rust = all.of(dull(Material::Rust, Worn));
        rust.block([0.0, 0.125, z], [0.06, 0.035, 0.02], 0.0);
        pipe(rust, &[[-0.2, 0.09, z], [0.2, 0.09, z]], 0.007, 5);
        for x in [-0.21, 0.21] {
            small_wheel(&mut all, [x, 0.09, z], 0.09, 0.0);
        }
    }
    all
}

/// A wheel of a toy about an axle along X, turned by so much about the axis that points up.
#[rustfmt::skip]
fn small_wheel(all: &mut Things, at: Point, wide: f32, yaw: f32) {
    let lie = turn(0.0, yaw, -FRAC_PI_2);
    all.of(dull(Material::Rubber, Worn)).lathe(at, &lie, &[[wide * 0.72, -0.013], [wide * 0.93, -0.013], [wide, -0.006], [wide, 0.006], [wide * 0.93, 0.013], [wide * 0.72, 0.013]], 16);
    for one in [1.0, -1.0] {
        let lie = turn(0.0, yaw, -FRAC_PI_2 * one);
        all.of(dull(Material::PaintedMetal, Worn).colour([186, 178, 156])).lathe(at, &lie, &[[wide * 0.76, 0.006], [wide * 0.3, 0.004], [wide * 0.24, 0.016], [0.0, 0.020]], 12);
    }
}

/// A tricycle without one of its wheels.
#[rustfmt::skip]
fn tricycle(state: State, _dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let red = all.of(dull(Material::PaintedMetal, state));
    pipe(red, &curve(&[[0.0, 0.44, -0.24], [0.0, 0.34, -0.12], [0.0, 0.25, 0.05], [0.0, 0.16, 0.30]], 6), 0.017, 8);
    pipe(red, &[[-0.20, 0.10, 0.31], [0.20, 0.10, 0.31]], 0.011, 6);
    red.block([0.0, 0.14, 0.31], [0.15, 0.006, 0.06], 0.0);
    for x in [-0.035, 0.035] {
        pipe(red, &[[x, 0.42, -0.24], [x, 0.17, -0.30]], 0.008, 6);
    }
    let first = red.at.len();
    red.lump([0.085, 0.022, 0.11], 0.02, 3, |[x, y, z]| [x * (0.75 + z * 2.2), y + 0.02 * (z * 9.0).max(0.0) * 0.2, z]);
    red.moved(first, [0.0, 0.385, 0.03], &turn(0.1, 0.0, 0.0));
    let rust = all.of(dull(Material::Rust, Worn));
    pipe(rust, &[[0.0, 0.40, -0.23], [0.0, 0.54, -0.21]], 0.010, 6);
    pipe(rust, &curve(&[[-0.18, 0.56, -0.13], [-0.13, 0.57, -0.20], [0.0, 0.54, -0.22], [0.13, 0.57, -0.20], [0.18, 0.56, -0.13]], 8), 0.009, 6);
    pipe(rust, &[[0.0, 0.33, 0.04], [0.0, 0.37, 0.03]], 0.010, 6);
    pipe(rust, &[[-0.12, 0.17, -0.30], [0.12, 0.17, -0.30]], 0.007, 5);
    small_wheel(&mut all, [0.0, 0.17, -0.30], 0.17, 0.0);
    small_wheel(&mut all, [0.19, 0.10, 0.31], 0.10, 0.0);
    // It stands on two wheels and on the end of its axle.
    all.moved([0.0; 3], &turn(0.0, 0.0, 0.245));
    all
}

/// A ball that has lost some of its air: red with a white belt.
fn ball(state: State, _dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let rubber = all.of(dull(Material::Rubber, state).colour([206, 192, 172]));
    rubber.lump([0.105, 0.105, 0.105], 0.105, 7, |[x, y, z]| {
        let dent = (1.0 - ((x - 0.03) * (x - 0.03) + z * z) / 0.006).max(0.0) * 0.016;
        [
            x,
            if y > 0.0 {
                y * 0.94 - dent
            } else {
                y.max(-0.092)
            },
            z,
        ]
    });
    let belt = |at: &Point| (at[0] * 0.8 + at[1] * 0.6).abs() < 0.024;
    rubber.tint = rubber
        .at
        .iter()
        .map(|at| {
            if belt(at) {
                [255; 4]
            } else {
                [206, 74, 58, 255]
            }
        })
        .collect();
    all
}

/// A can for fuel, two gallons, with a spout and a handle.
#[rustfmt::skip]
fn fuel_can(state: State, _dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let red = all.of(dull(Material::PaintedMetal, state));
    red.lathe([0.0; 3], &turn(0.0, 0.0, 0.0), &[[0.0, 0.006], [0.108, 0.006], [0.112, 0.0], [0.116, 0.004], [0.112, 0.012], [0.112, 0.225], [0.116, 0.232], [0.108, 0.240], [0.05, 0.275], [0.03, 0.280], [0.030, 0.300], [0.034, 0.302], [0.034, 0.320], [0.0, 0.322]], 18);
    pipe(red, &[[0.07, 0.262, 0.0], [0.13, 0.32, 0.0], [0.19, 0.37, 0.0]], 0.012, 7);
    pipe(red, &curve(&[[-0.10, 0.235, 0.0], [-0.12, 0.33, 0.0], [0.0, 0.40, 0.0], [0.06, 0.33, 0.0], [0.065, 0.265, 0.0]], 8), 0.006, 5);
    all
}

/// A bench of a park: slats on two feet of concrete. It looks to the north.
fn bench(state: State, dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let feet = all.of(dull(Material::Concrete, Worn));
    for x in [-0.62, 0.62] {
        let outline = [
            [-0.24, 0.0],
            [0.24, 0.0],
            [0.22, 0.40],
            [0.30, 0.78],
            [0.22, 0.80],
            [0.12, 0.46],
            [-0.24, 0.42],
        ];
        // Two parts, because the outline has a hollow at the seat.
        for some in [
            &[outline[0], outline[1], outline[2], outline[6]][..],
            &[outline[5], outline[2], outline[3], outline[4]][..],
        ] {
            let first = feet.at.len();
            feet.slab(some, 0.08, 0.008);
            feet.moved(first, [x + 0.04, 0.0, 0.0], &turn(0.0, RIGHT, 0.0));
        }
    }
    let wood = all.of(dull(Material::PaintedBoards, state).colour([96, 118, 92]));
    let slats: [[f32; 3]; 6] = [
        [0.445, -0.18, 0.0],
        [0.445, -0.06, 0.0],
        [0.445, 0.06, 0.0],
        [0.57, 0.155, 1.0],
        [0.68, 0.185, 1.0],
        [0.77, 0.210, 1.0],
    ];
    for [y, z, stands] in slats {
        if state == Broken && dice.is(0.35) {
            continue;
        }
        let by = if stands > 0.0 {
            turn(0.27, 0.0, dice.about(0.006))
        } else {
            turn(FRAC_PI_2, 0.0, dice.about(0.006))
        };
        let slip = dice.about(0.015);
        wood.plank([slip, y, z], [0.80, 0.048, 0.016], &by, dice);
    }
    if state == Broken {
        // One slat hangs on one bolt.
        wood.plank(
            [0.24, 0.20, -0.21],
            [0.74, 0.048, 0.016],
            &turn(0.12, 0.05, 0.32),
            dice,
        );
    }
    all
}

/// The path from the walk to the steps of a house: three slabs that the ground has moved. It goes to the south, and X 0 is
/// its middle.
fn path(state: State, dice: &mut Dice) -> Things {
    let mut all = Things {
        solid: Some(Vec::new()),
        ..Things::default()
    };
    let slab = all.of(dull(Material::Concrete, state));
    for n in 0..3_u8 {
        let z = 0.62 + f32::from(n) * 1.21;
        let much = if state == Worn { 0.012 } else { 0.045 };
        let by = turn(dice.about(much), dice.about(0.012), dice.about(much));
        let first = slab.at.len();
        slab.shifted(first, [dice.part(), dice.part()]);
        if state == Broken && n == 1 {
            // It broke in two.
            slab.block_turned(
                [-0.28, 0.0, z],
                [0.24, 0.045, 0.59],
                0.012,
                &turn(much, 0.0, 0.06),
            );
            slab.block_turned(
                [0.27, 0.0, z + 0.02],
                [0.27, 0.045, 0.58],
                0.012,
                &turn(-much, 0.03, -0.05),
            );
        } else {
            slab.block_turned([0.0, 0.0, z], [0.533, 0.045, 0.593], 0.012, &by);
        }
    }
    all
}
