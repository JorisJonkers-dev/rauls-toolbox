// SPDX-License-Identifier: GPL-3.0-only

//! What was in the houses, and what of it lies in the yards now: seats, a bed, a kitchen, a radio and a television, plates
//! and pans. Their backs look to +Z, so a frame at a wall puts them against it.
//!
//! The sizes are those of a kitchen of 1950: a counter 36 inches high and 25 deep, a table 30 high, a seat 18.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use super::looks::{Things, dull};
use super::tools::{Dice, Point, Tools, curve, part, pipe, plus, turn};
use super::yard::Maker;
use crate::kit::{Material, Part, State, Surface, sine_and_cosine};
use crate::map::noise::noise;

use State::{Broken, Worn};

#[rustfmt::skip]
pub(super) const HOME: &[(&str, Maker, &[State])] = &[
    ("table", table, &[Worn, Broken]), ("chair", chair, &[Worn, Broken]), ("stool", stool, &[Worn]),
    ("sofa", sofa, &[Worn, Broken]), ("armchair", armchair, &[Worn, Broken]), ("bed", bed, &[Worn, Broken]), ("mattress", mattress, &[Broken]),
    ("stove", stove, &[Worn, Broken]), ("fridge", fridge, &[Worn, Broken]), ("sink", sink, &[Worn, Broken]), ("bath", bath, &[Broken]),
    ("shelves", shelves, &[Worn, Broken]), ("chest", chest, &[Worn, Broken]), ("radio", radio, &[Worn]), ("television", television, &[Worn, Broken]),
    ("lamp_floor", lamp, &[Worn, Broken]), ("frame_picture", picture_frame, &[Worn, Broken]), ("rug", rug, &[Worn]), ("suitcase", suitcase, &[Worn, Broken]),
    ("plate", plate, &[Worn, Broken]), ("cup", cup, &[Worn]), ("pot", pot, &[Worn]), ("kettle", kettle, &[Worn]), ("books", books, &[Worn, Broken]),
];

const WHITE: [u8; 3] = [196, 194, 182];
const WOOD: [u8; 3] = [112, 78, 52];

/// White enamel on steel, which rusts where it chips.
const fn enamel(state: State) -> Surface {
    dull(Material::PaintedMetal, state).colour(WHITE)
}

/// Wood with varnish that has gone dull.
const fn varnish(state: State) -> Surface {
    dull(Material::WoodenFloor, state).colour(WOOD)
}

/// A tapered leg from here down to the ground.
fn leg(wood: &mut Part, from: Point, foot: [f32; 2], wide: f32) {
    wood.tube(&[(from, wide), ([foot[0], 0.0, foot[1]], wide * 0.6)], 8);
}

/// A table of five boards on four legs. The one that is broken stands on three.
#[rustfmt::skip]
fn table(state: State, dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let wood = all.of(varnish(state));
    for n in 0..5_u8 {
        let z = (f32::from(n) - 2.0) * 0.152;
        wood.plank([dice.about(0.004), 0.745 + dice.about(0.002), z], [0.56, 0.0745, 0.013], &turn(FRAC_PI_2, 0.0, 0.0), dice);
    }
    let paint = all.of(dull(Material::PaintedBoards, state).colour(WHITE));
    for side in [-1.0, 1.0] {
        paint.plank([0.0, 0.68, 0.32 * side], [0.49, 0.05, 0.010], &turn(0.0, 0.0, 0.0), dice);
        paint.plank([0.49 * side, 0.68, 0.0], [0.32, 0.05, 0.010], &turn(0.0, FRAC_PI_2, 0.0), dice);
        for z in [-0.30, 0.30] {
            if state == Broken && side > 0.0 && z < 0.0 {
                continue;
            }
            paint.tube(&[([0.47 * side, 0.73, z], 0.030), ([0.47 * side, 0.62, z], 0.030), ([0.47 * side, 0.60, z], 0.024), ([0.48 * side, 0.02, z * 1.02], 0.017), ([0.48 * side, 0.0, z * 1.02], 0.019)], 9);
        }
    }
    if state == Broken {
        // It fell on the corner without a leg.
        all.moved([0.0; 3], &turn(-0.60, 0.0, -0.62));
    }
    all
}

/// A pad with cloth or plastic over it, which sags in its middle.
#[rustfmt::skip]
fn pad(cover: &mut Part, half: Point, at: Point, by: [f32; 3], sag: f32) {
    let first = cover.at.len();
    cover.lump(half, half[1].min(0.05), 5, |[x, y, z]| {
        let part = (1.0 - (x / half[0]).powi(2)) * (1.0 - (z / half[2]).powi(2));
        [x, if y > 0.0 { y - sag * part + 0.004 * noise([x * 14.0, z * 14.0], 5) } else { y }, z]
    });
    cover.moved(first, at, &turn(by[0], by[1], by[2]));
}

/// A chair for a kitchen: a bright bent pipe, a seat and a back with red covers.
#[rustfmt::skip]
fn chair(state: State, _dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let steel = all.of(dull(Material::Steel, state));
    for side in [-1.0, 1.0] {
        let line = [[0.19, 0.0, -0.21], [0.185, 0.24, -0.19], [0.18, 0.44, -0.20], [0.18, 0.445, -0.10], [0.18, 0.44, 0.06], [0.18, 0.43, 0.17], [0.18, 0.60, 0.20], [0.175, 0.86, 0.26]];
        pipe(steel, &curve(&line.map(|[x, y, z]| [x * side, y, z]), 14), 0.0115, 7);
        pipe(steel, &curve(&[[0.18 * side, 0.42, -0.02], [0.185 * side, 0.30, 0.10], [0.19 * side, 0.0, 0.23]], 5), 0.0115, 7);
    }
    pipe(steel, &[[-0.18, 0.43, 0.13], [0.18, 0.43, 0.13]], 0.009, 5);
    let cover = all.of(dull(Material::Leather, state).colour([134, 48, 40]));
    pad(cover, [0.205, 0.028, 0.20], [0.0, 0.475, -0.02], [0.03, 0.0, 0.0], 0.016);
    if state == Worn {
        pad(cover, [0.185, 0.020, 0.11], [0.0, 0.74, 0.222], [-FRAC_PI_2 + 0.22, 0.0, 0.0], 0.004);
    } else {
        all.moved([0.0; 3], &turn(-1.50, 0.35, 0.0));
    }
    all
}

/// A stool with three legs.
#[rustfmt::skip]
fn stool(state: State, dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let wood = all.of(varnish(state));
    wood.lathe([0.0, 0.42, 0.0], &turn(0.0, 0.0, 0.0), &[[0.0, 0.0], [0.145, 0.0], [0.155, 0.008], [0.155, 0.022], [0.145, 0.030], [0.10, 0.024], [0.0, 0.022]], 18);
    for n in 0..3_u8 {
        let [sine, cosine] = sine_and_cosine(f32::from(n) * TAU / 3.0 + dice.about(0.04));
        leg(wood, [0.09 * sine, 0.42, 0.09 * cosine], [0.17 * sine, 0.17 * cosine], 0.018);
    }
    all
}

/// A seat with arms for one or more. A cushion is gone from the broken one, and one sees its springs.
#[rustfmt::skip]
fn couch(state: State, dice: &mut Dice, seats: u8, colour: [u8; 3]) -> Things {
    let mut all = Things::default();
    let half = 0.29 * f32::from(seats);
    let cloth = all.of(dull(Material::Wool, state).colour(colour));
    // The case below, the back, which leans and has buttons, and two arms that roll over.
    let first = cloth.at.len();
    cloth.lump([half + 0.12, 0.10, 0.36], 0.03, 4, |p| p);
    cloth.moved(first, [0.0, 0.21, 0.0], &turn(0.0, 0.0, 0.0));
    let first = cloth.at.len();
    cloth.lump([half + 0.10, 0.27, 0.09], 0.075, 9, |[x, y, z]| {
        let fold = sine_and_cosine(x * PI / 0.29 * 1.5)[0].abs() * sine_and_cosine((y + 0.02) * PI / 0.20)[0].abs();
        [x, y - 0.03 * (x / half).powi(2), if z < 0.0 { z + 0.022 * (1.0 - fold) } else { z }]
    });
    cloth.moved(first, [0.0, 0.57, 0.30], &turn(0.16, 0.0, 0.0));
    for side in [-1.0, 1.0] {
        let first = cloth.at.len();
        cloth.lump([0.075, 0.14, 0.39], 0.05, 4, |p| p);
        cloth.moved(first, [side * (half + 0.075), 0.36, -0.02], &turn(0.0, 0.0, 0.0));
        cloth.lathe([side * (half + 0.085), 0.52, -0.02], &turn(FRAC_PI_2, 0.0, 0.0), &[[0.0, -0.405], [0.06, -0.40], [0.088, -0.37], [0.088, 0.34], [0.0, 0.36]], 12);
    }
    let gone = if state == Broken { dice.one_of(usize::from(seats)) } else { 99 };
    for n in 0..seats {
        let x = (f32::from(n) + 0.5) * 0.58 - half;
        if usize::from(n) == gone {
            let rust = all.of(dull(Material::Rust, Worn));
            for (a, b) in [(-0.17, -0.18), (0.0, -0.20), (0.17, -0.17), (-0.16, 0.02), (0.01, 0.0), (0.16, 0.03)] {
                let coil: Vec<Point> = (0..=14_u8).map(|m| {
                    let [sine, cosine] = sine_and_cosine(f32::from(m) * TAU / 5.0);
                    [x + a + 0.035 * sine, 0.31 + 0.0085 * f32::from(m), b + 0.035 * cosine]
                }).collect();
                pipe(rust, &coil, 0.0022, 3);
            }
            continue;
        }
        let cloth = all.of(dull(Material::Wool, state).colour(colour));
        pad(cloth, [0.283, 0.068, 0.31], [x + dice.about(0.008), 0.375, -0.07 + dice.about(0.015)], [dice.about(0.03), dice.about(0.02), dice.about(0.03)], 0.045);
    }
    let wood = all.of(varnish(state));
    for x in [-half, half] {
        for z in [-0.30, 0.30] {
            leg(wood, [x, 0.12, z], [x * 1.03, z * 1.05], 0.024);
        }
    }
    all
}

fn sofa(state: State, dice: &mut Dice) -> Things {
    let mut all = couch(state, dice, 3, [104, 112, 88]);
    if state == Broken {
        all.moved([0.0; 3], &turn(0.0, 0.0, 0.035));
    }
    all
}

fn armchair(state: State, dice: &mut Dice) -> Things {
    let colour = if state == Broken {
        [122, 84, 60]
    } else {
        [104, 112, 88]
    };
    couch(state, dice, 1, colour)
}

/// The mattress of a bed, with its buttons and stripes gone grey. It sags in its middle.
#[rustfmt::skip]
fn padding(all: &mut Things, state: State, at: Point, by: [f32; 3], sag: f32) {
    let ticking = all.of(dull(Material::Cotton, state).colour([178, 168, 146]));
    let first = ticking.at.len();
    ticking.lump([0.46, 0.085, 0.93], 0.06, 10, |[x, y, z]| {
        let button = sine_and_cosine(x * PI / 0.23)[1] * sine_and_cosine(z * PI / 0.31)[1];
        let low = sag * (1.0 - (x / 0.46).powi(2) * 0.6) * (1.0 - (z / 0.93).powi(2));
        [x, y - low - if y > 0.05 { 0.016 * button.max(0.0).powi(6) } else { 0.0 }, z]
    });
    ticking.moved(first, at, &turn(by[0], by[1], by[2]));
}

fn mattress(state: State, _dice: &mut Dice) -> Things {
    let mut all = Things::default();
    padding(&mut all, state, [0.0; 3], [0.0; 3], 0.03);
    // It lies flat on what is below it.
    for at in all.parts.iter_mut().flat_map(|part| &mut part.at) {
        at[1] = at[1].max(-0.072);
    }
    all
}

/// A bed of iron pipes with its head to +Z, a mattress, and a blanket that slid down. The foot of the broken one gave way.
#[rustfmt::skip]
fn bed(state: State, _dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let iron = all.of(dull(Material::PaintedMetal, state).colour(WHITE));
    for (z, high) in [(-0.98, 0.72), (0.98, 1.05)] {
        let bow = [[-0.48, 0.0, z], [-0.48, high * 0.5, z], [-0.48, high, z], [-0.30, high + 0.04, z], [0.0, high + 0.05, z], [0.30, high + 0.04, z], [0.48, high, z], [0.48, high * 0.5, z], [0.48, 0.0, z]];
        pipe(iron, &curve(&bow, 20), 0.017, 8);
        pipe(iron, &[[-0.48, 0.36, z], [0.48, 0.36, z]], 0.012, 6);
        for n in 1..7_u8 {
            let x = -0.48 + f32::from(n) * 0.96 / 7.0;
            pipe(iron, &[[x, 0.36, z], [x, high + 0.03, z]], 0.006, 5);
        }
    }
    let [tilt, down] = if state == Broken { [-0.142, 0.14] } else { [0.0, 0.0] };
    for x in [-0.46, 0.46] {
        iron.block_turned([x, 0.30 - down, 0.0], [0.014, 0.022, 0.98], 0.0, &turn(tilt, 0.0, 0.0));
    }
    padding(&mut all, state, [0.0, 0.40 - down, 0.0], [tilt, 0.02, 0.0], 0.05);
    let wool = all.of(dull(Material::Wool, state).colour([116, 66, 54]));
    let start = wool.triangles.len();
    let middle = 0.46 - down;
    wool.sheet([12, 12], |a, b| {
        let across = -0.40 + 1.25 * a;
        let z = -0.90 + 0.95 * b + 0.10 * a * a;
        let rough = 0.035 * noise([across * 5.0, z * 5.0], 31);
        // From the edge of the bed on it hangs to the floor and lies there.
        let over = across - 0.47;
        if over > 0.0 {
            [0.485 + 0.02 * noise([z * 9.0, over], 8) + (over - 0.40).max(0.0), (middle - tilt * z - over).max(0.01) + rough, z]
        } else {
            [across, middle - tilt * z + rough, z]
        }
    });
    wool.backs(start, 0.006);
    all
}

/// Adds a door of sheet steel with round edges, whose hinge is at X 0 and which goes to +X, turned open by so much.
fn steel_door(steel: &mut Part, half: Point, at: Point, open: f32) {
    let mut door = part(steel.surface);
    door.lump(half, half[2] * 0.95, 3, |p| p);
    door.moved(0, [half[0], 0.0, 0.0], &turn(0.0, 0.0, 0.0));
    door.moved(0, at, &turn(0.0, open, 0.0));
    steel.append(&door);
}

/// Adds five sides of a box that is open to the north, seen from both sides.
#[rustfmt::skip]
fn shell(steel: &mut Part, low: Point, high: Point, thick: f32) {
    let middle = [0, 1, 2].map(|n| f32::midpoint(low[n], high[n]));
    let half = [0, 1, 2].map(|n| (high[n] - low[n]) / 2.0);
    for side in [-1.0, 1.0] {
        steel.block([middle[0] + side * (half[0] - thick), middle[1], middle[2]], [thick, half[1], half[2]], 0.006);
        steel.block([middle[0], middle[1] + side * (half[1] - thick), middle[2]], [half[0] - thick, thick, half[2] - 0.002], 0.006);
    }
    steel.block([middle[0], middle[1], high[2] - thick], [half[0] - thick, half[1] - thick, thick], 0.0);
}

/// A stove for gas with four rings and an oven, whose door hangs down on the broken one.
#[rustfmt::skip]
fn stove(state: State, dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let white = all.of(enamel(state));
    shell(white, [-0.38, 0.10, -0.30], [0.38, 0.90, 0.32], 0.012);
    for (at, half, bevel) in [
        ([0.0, 0.905, 0.01], [0.385, 0.014, 0.325], 0.010),
        ([0.0, 1.02, 0.30], [0.38, 0.11, 0.022], 0.018),
        ([0.0, 0.845, -0.312], [0.375, 0.05, 0.015], 0.010),
        ([0.0, 0.05, 0.02], [0.35, 0.05, 0.28], 0.0),
    ] {
        white.block(at, half, bevel);
    }
    let mut door = part(white.surface);
    door.block([0.0, 0.30, 0.0], [0.365, 0.295, 0.016], 0.014);
    let mut bright = part(dull(Material::Steel, state));
    pipe(&mut bright, &[[-0.24, 0.55, -0.02], [-0.24, 0.55, -0.055], [0.24, 0.55, -0.055], [0.24, 0.55, -0.02]], 0.010, 7);
    for one in [&mut door, &mut bright] {
        one.moved(0, [0.0, 0.17, -0.315], &turn(if state == Broken { -1.35 } else { -0.05 }, 0.0, 0.0));
    }
    white.append(&door);
    let steel = all.of(bright.surface);
    steel.append(&bright);
    for n in (0..5_u8).filter(|n| state == Worn || *n != 1) {
        let x = -0.29 + 0.145 * f32::from(n);
        steel.lathe([x, 0.845, -0.326], &turn(-FRAC_PI_2, 0.0, 0.0), &[[0.026, -0.004], [0.024, 0.016], [0.010, 0.018], [0.009, 0.030], [0.0, 0.030]], 10);
    }
    let black = all.of(dull(Material::Rust, state));
    for (x, z) in [(-0.19, -0.15), (0.19, -0.15), (-0.19, 0.14), (0.19, 0.14)] {
        let first = black.at.len();
        black.lathe([0.0; 3], &turn(0.0, 0.0, 0.0), &[[0.045, 0.0], [0.040, 0.012], [0.0, 0.013]], 10);
        for k in 0..4_u8 {
            black.block_turned([0.0, 0.018, 0.0], [0.105, 0.006, 0.005], 0.0, &turn(0.0, f32::from(k) * PI / 4.0, 0.0));
        }
        black.lathe([0.0; 3], &turn(0.0, 0.0, 0.0), &[[0.106, 0.008], [0.114, 0.012], [0.106, 0.022], [0.100, 0.014], [0.106, 0.008]], 14);
        black.moved(first, [x, 0.918, z + dice.about(0.01)], &turn(0.0, dice.about(0.6), 0.0));
    }
    for y in [0.33, 0.55] {
        for n in 0..9_u8 {
            let x = -0.32 + 0.08 * f32::from(n);
            pipe(black, &[[x, y, -0.27], [x, y, 0.28]], 0.003, 3);
        }
    }
    all
}

/// A refrigerator with a round top and one heavy door. Its shelves are of wire.
#[rustfmt::skip]
fn fridge(state: State, _dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let white = all.of(enamel(state));
    let [wide, high, deep] = [0.36, 0.72, 0.29];
    // The case is a hollow lump: what looks to the north is cut away.
    let mut case = part(white.surface);
    case.lump([wide, high, deep], 0.09, 8, |p| p);
    let front = |[x, y, z]: Point| (x.abs() - wide + 0.05).max(y.abs() - high + 0.05).max(z + deep - 0.05);
    let mut case = case.cut(front, 0.0).0;
    case.backs(0, 0.035);
    case.moved(0, [0.0, high + 0.06, 0.05], &turn(0.0, 0.0, 0.0));
    white.append(&case);
    white.block([0.0, 0.035, 0.05], [0.33, 0.035, 0.25], 0.0);
    let open = if state == Broken { 1.75 } else { 0.10 };
    let hinge = [-wide + 0.005, high + 0.06, -deep + 0.03];
    let mut door = part(white.surface);
    door.lump([wide - 0.005, high - 0.01, 0.045], 0.040, 5, |[x, y, z]| [x, y, z - if z < 0.0 { 0.025 * (1.0 - (x / wide).powi(2)) } else { 0.0 }]);
    door.moved(0, [wide - 0.005, 0.0, -0.045], &turn(0.0, 0.0, 0.0));
    let mut bright = part(dull(Material::Steel, state));
    bright.tube(&[([0.63, 0.14, -0.10], 0.013), ([0.63, 0.13, -0.145], 0.015), ([0.63, -0.06, -0.15], 0.011), ([0.63, -0.10, -0.135], 0.004)], 8);
    bright.block([0.36, 0.42, -0.118], [0.10, 0.012, 0.006], 0.004);
    for one in [&mut door, &mut bright] {
        one.moved(0, hinge, &turn(0.0, open, 0.0));
    }
    white.append(&door);
    all.of(bright.surface).append(&bright);
    let wire = all.of(dull(Material::Rust, Worn));
    for (y, tilt) in [(0.42, 0.0), (0.72, if state == Broken { 0.22 } else { 0.0 }), (1.02, 0.0)] {
        let first = wire.at.len();
        for n in 0..10_u8 {
            let x = -0.29 + 0.0644 * f32::from(n);
            pipe(wire, &[[x, 0.0, -0.17], [x, 0.0, 0.24]], 0.0025, 3);
        }
        for z in [-0.17, 0.24] {
            pipe(wire, &[[-0.31, 0.0, z], [0.31, 0.0, z]], 0.004, 4);
        }
        wire.moved(first, [0.0, y, 0.0], &turn(0.0, 0.0, tilt));
    }
    all
}

/// A sink of enamel on a cupboard with two doors, and its tap.
#[rustfmt::skip]
fn sink(state: State, _dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let white = all.of(enamel(state));
    shell(white, [-0.53, 0.09, -0.27], [0.53, 0.86, 0.32], 0.010);
    white.block([0.0, 0.045, 0.03], [0.50, 0.045, 0.24], 0.0);
    white.block([0.0, 0.79, -0.272], [0.53, 0.07, 0.010], 0.006);
    white.block([0.0, 0.40, -0.268], [0.025, 0.32, 0.010], 0.0);
    // The top with its bowl is one sheet, and it goes up at the wall.
    let start = white.triangles.len();
    white.sheet([26, 16], |a, b| {
        let [x, z] = [-0.545 + 1.09 * a, -0.30 + 0.62 * b];
        let bowl = ((x + 0.20).abs() / 0.24).max((z + 0.02).abs() / 0.19);
        let down = ((1.12 - bowl) / 0.22).clamp(0.0, 1.0);
        let up = ((z - 0.27) / 0.03).clamp(0.0, 1.0);
        let lip = if !(0.01..=0.99).contains(&a) || b < 0.01 { -0.03 } else { 0.0 };
        // The other half is the board on which the plates drain.
        let groove = if x > 0.09 && z < 0.22 { 0.005 * sine_and_cosine(x * TAU / 0.052)[0] } else { 0.0 };
        [x, 0.875 - 0.19 * down * down * (3.0 - 2.0 * down) + 0.12 * up + lip + groove, z]
    });
    white.backs(start, 0.004);
    let doors: &[(f32, f32)] = if state == Broken { &[(-0.50, 1.2)] } else { &[(-0.50, 0.12), (0.02, 0.0)] };
    for (x, open) in doors {
        steel_door(white, [0.232, 0.31, 0.012], [*x, 0.40, -0.285], *open);
    }
    let steel = all.of(dull(Material::Steel, state));
    let tap = [[-0.20, 0.99, 0.29], [-0.20, 1.00, 0.20], [-0.20, 1.09, 0.17], [-0.20, 1.12, 0.06], [-0.20, 1.04, 0.02]];
    pipe(steel, &curve(&tap, 9), 0.011, 7);
    pipe(steel, &[[-0.30, 0.97, 0.26], [-0.10, 0.97, 0.26]], 0.014, 7);
    for x in [-0.30, -0.10] {
        steel.lathe([x, 0.98, 0.26], &turn(0.0, 0.0, 0.0), &[[0.012, 0.0], [0.010, 0.03], [0.026, 0.034], [0.024, 0.046], [0.0, 0.050]], 8);
    }
    steel.lathe([-0.20, 0.688, -0.02], &turn(0.0, 0.0, 0.0), &[[0.032, 0.0], [0.028, 0.006], [0.018, 0.002], [0.0, 0.001]], 10);
    all
}

/// A bath of iron on four feet. This one stands in a yard.
#[rustfmt::skip]
fn bath(state: State, _dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let white = all.of(enamel(state));
    let ring = |[wide, long, y]: Point| -> Vec<Point> {
        (0..=20_u8).map(|n| {
            let [sine, cosine] = sine_and_cosine(f32::from(n % 20) * TAU / 20.0);
            let back = if cosine > 0.0 { 1.0 } else { 0.86 };
            [wide * sine * (0.90 + 0.10 * cosine.abs()), y + 0.05 * (cosine * long).max(0.0) * y, -long * cosine * back]
        }).collect()
    };
    let rows = [[0.0, 0.0, 0.12], [0.22, 0.52, 0.12], [0.30, 0.68, 0.20], [0.35, 0.76, 0.42], [0.36, 0.78, 0.55], [0.395, 0.815, 0.555], [0.40, 0.82, 0.575], [0.385, 0.805, 0.59], [0.35, 0.77, 0.575], [0.33, 0.74, 0.42], [0.28, 0.66, 0.22], [0.20, 0.50, 0.15], [0.0, 0.0, 0.15]];
    white.net(&rows.map(ring), 0.3);
    let rust = all.of(dull(Material::Rust, Worn));
    for x in [-1.0, 1.0] {
        for z in [-0.45, 0.42] {
            rust.tube(&[([0.20 * x, 0.17, z], 0.035), ([0.27 * x, 0.10, z], 0.026), ([0.26 * x, 0.03, z], 0.018), ([0.28 * x, 0.0, z], 0.034)], 7);
        }
    }
    all
}

/// A case with four shelves. On the broken one two lie across each other.
#[rustfmt::skip]
fn shelves(state: State, dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let wood = all.of(varnish(state));
    for side in [-1.0, 1.0] {
        let first = wood.at.len();
        wood.plank([0.0; 3], [0.76, 0.14, 0.010], &turn(FRAC_PI_2, 0.0, 0.0), dice);
        wood.moved(first, [0.45 * side, 0.76, 0.0], &turn(0.0, 0.0, FRAC_PI_2));
    }
    for n in 0..5_u8 {
        let fallen = match n { 2 if state == Broken => 0.34, 3 if state == Broken => -0.33, _ => 0.0 };
        let y = 0.08 + 0.355 * f32::from(n) - if fallen == 0.0 { 0.0 } else { 0.15 };
        let first = wood.at.len();
        wood.plank([0.0; 3], [0.44, 0.135, 0.010], &turn(FRAC_PI_2, 0.0, 0.0), dice);
        wood.moved(first, [0.0, y, 0.0], &turn(0.0, 0.0, fallen));
    }
    for n in (0..4_u8).filter(|n| state == Worn || *n > 1) {
        wood.plank([-0.33 + 0.22 * f32::from(n), 0.76, 0.137], [0.75, 0.108, 0.003], &turn(0.0, 0.0, FRAC_PI_2), dice);
    }
    for (y, count) in [(0.09, 5), (0.445, if state == Broken { 0 } else { 7 })] {
        let mut row = book_row(count, dice);
        row.moved([-0.40, y, 0.0], &turn(0.0, 0.0, 0.0));
        all.join(row);
    }
    all
}

/// The colours of the covers of books.
const COVERS: [[u8; 3]; 3] = [[104, 52, 42], [62, 78, 74], [124, 104, 66]];

/// Books that stand beside each other. The last one leans on them.
fn book_row(count: usize, dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let mut x = 0.0;
    for n in 0..count {
        let [thick, high] = [dice.between(0.012, 0.024), dice.between(0.095, 0.13)];
        let lean = if n + 1 == count {
            0.30
        } else {
            dice.about(0.02)
        };
        let mut one = volume(COVERS[dice.one_of(3)], [thick, high, 0.085]);
        x += thick;
        let at = [x + lean.max(0.0) * high, high, dice.about(0.012)];
        one.moved(at, &turn(0.0, 0.0, lean));
        all.join(one);
        x += thick + 0.001;
    }
    all
}

/// One book: its cover, and the paper that is seen at three sides.
fn volume(colour: [u8; 3], [thick, high, wide]: Point) -> Things {
    let mut all = Things::default();
    let cover = all.of(dull(Material::Canvas, Worn).colour(colour));
    for side in [-1.0, 1.0] {
        cover.block(
            [side * (thick - 0.001), 0.0, 0.0],
            [0.0015, high, wide],
            0.0,
        );
    }
    cover.block([0.0, 0.0, -wide], [thick, high, 0.002], 0.0);
    let paper = all.of(dull(Material::Cotton, Worn).colour([198, 190, 166]));
    paper.block([0.0; 3], [thick - 0.002, high - 0.004, wide - 0.004], 0.0);
    all
}

/// A heap of books, or some that lie around.
#[rustfmt::skip]
fn books(state: State, dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let mut y = 0.0;
    for n in 0..5_u8 {
        let thick = dice.between(0.012, 0.022);
        let mut one = volume(COVERS[dice.one_of(3)], [thick, dice.between(0.09, 0.125), 0.082]);
        // It lies down first.
        one.moved([0.0; 3], &turn(0.0, 0.0, FRAC_PI_2));
        if state == Broken {
            let at = [dice.about(0.26), thick, 0.19 * f32::from(n) - 0.38];
            one.moved(at, &turn(0.0, dice.about(3.0), 0.0));
        } else {
            y += thick * 2.0;
            one.moved([dice.about(0.02), y - thick, dice.about(0.02)], &turn(0.0, dice.about(0.35), 0.0));
        }
        all.join(one);
    }
    all
}

/// A chest of four drawers. From the broken one two are gone.
#[rustfmt::skip]
fn chest(state: State, dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let wood = all.of(varnish(state));
    shell(wood, [-0.44, 0.10, -0.22], [0.44, 0.92, 0.23], 0.011);
    wood.plank([0.0, 0.93, 0.0], [0.47, 0.245, 0.012], &turn(FRAC_PI_2, 0.0, 0.0), dice);
    for x in [-0.40, 0.40] {
        for z in [-0.19, 0.20] {
            leg(wood, [x, 0.12, z], [x, z], 0.024);
        }
    }
    let mut knobs = part(dull(Material::Steel, state));
    for n in (0..4_u8).filter(|n| state == Worn || n % 2 == 0) {
        let y = 0.215 + 0.198 * f32::from(n);
        let out = if n == 2 { 0.16 } else { dice.part() * 0.02 };
        wood.plank([0.0, y, -0.225 - out], [0.412, 0.092, 0.010], &turn(0.0, 0.0, 0.0), dice);
        for side in [-1.0, 1.0] {
            wood.block([0.40 * side, y, -0.01 - out], [0.007, 0.075, 0.20], 0.0);
            knobs.lathe([0.22 * side, y, -0.235 - out], &turn(-FRAC_PI_2, 0.0, 0.0), &[[0.007, 0.0], [0.007, 0.012], [0.017, 0.018], [0.013, 0.027], [0.0, 0.028]], 8);
        }
        wood.block([0.0, y - 0.075, -0.01 - out], [0.40, 0.004, 0.20], 0.0);
    }
    all.of(knobs.surface).append(&knobs);
    all
}

/// A radio for a table: a round case, cloth before its speaker, a dial and two knobs.
#[rustfmt::skip]
fn radio(state: State, _dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let case = all.of(dull(Material::Leather, state).colour([92, 52, 34]));
    let first = case.at.len();
    case.lump([0.17, 0.11, 0.085], 0.055, 6, |[x, y, z]| [x * (1.0 - 0.10 * (y + 0.11)), y, z.max(-0.078)]);
    case.moved(first, [0.0, 0.118, 0.0], &turn(0.0, 0.0, 0.0));
    for x in [-0.12, 0.12] {
        case.block([x, 0.006, 0.0], [0.02, 0.006, 0.05], 0.0);
    }
    all.of(dull(Material::Canvas, state)).block([-0.055, 0.12, -0.079], [0.080, 0.066, 0.002], 0.0);
    let bright = all.of(dull(Material::Steel, state));
    for n in 0..5_u8 {
        bright.block([-0.055, 0.075 + 0.0225 * f32::from(n), -0.083], [0.083, 0.003, 0.003], 0.0);
    }
    bright.lathe([0.090, 0.145, -0.076], &turn(-FRAC_PI_2, 0.0, 0.0), &[[0.045, 0.0], [0.045, 0.008], [0.039, 0.010], [0.037, 0.004], [0.0, 0.004]], 18);
    bright.block_turned([0.090, 0.150, -0.083], [0.0015, 0.026, 0.001], 0.0, &turn(0.0, 0.0, 0.7));
    for x in [0.062, 0.118] {
        bright.lathe([x, 0.068, -0.076], &turn(-FRAC_PI_2, 0.0, 0.0), &[[0.015, 0.0], [0.014, 0.018], [0.0, 0.020]], 10);
    }
    all
}

/// A television on four thin legs. The broken one has a hole in its glass, and one sees into it.
#[rustfmt::skip]
fn television(state: State, dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let wood = all.of(varnish(state));
    shell(wood, [-0.31, 0.26, -0.24], [0.31, 0.80, 0.24], 0.010);
    for x in [-0.26, 0.26] {
        for z in [-0.19, 0.19] {
            leg(wood, [x, 0.27, z], [x * 1.12, z * 1.12], 0.016);
        }
    }
    // The front with a round hole for the tube, and below it a strip with knobs.
    let hole = |[x, y, _]: Point| ((x / 0.235).powi(4) + ((y - 0.585) / 0.165).powi(4)).sqrt().sqrt() - 1.0;
    let mut front = part(wood.surface);
    front.sheet([20, 18], |a, b| [0.295 - 0.59 * a, 0.785 - 0.51 * b, -0.225]);
    let mut front = front.cut(hole, 0.03).0;
    front.backs(0, 0.008);
    wood.append(&front);
    let round = |a: f32, b: f32, z: f32| {
        let [x, y] = [0.27 - 0.54 * a, 0.77 - 0.37 * b];
        [x, y, z + 0.72 * (x * x + (y - 0.585) * (y - 0.585))]
    };
    let mut tube = part(dull(Material::Glass, state));
    tube.sheet([12, 10], |a, b| round(a, b, -0.235));
    if state == Broken {
        let teeth: Vec<f32> = (0..15).map(|_| dice.between(0.5, 1.1)).collect();
        tube = tube.cut(|p| super::car::parts::star([p[0] + 0.03, (p[1] - 0.58) * 1.4], &teeth, 0.21), 0.0).0;
    } else {
        // Behind whole glass the tube is grey.
        all.of(dull(Material::Rubber, Worn).colour([96, 100, 94])).sheet([8, 6], |a, b| round(a, b, -0.225));
    }
    tube.backs(0, 0.004);
    all.of(tube.surface).append(&tube);
    let steel = all.of(dull(Material::Steel, state));
    for x in [-0.22, -0.13, 0.13, 0.22] {
        steel.lathe([x, 0.34, -0.225], &turn(-FRAC_PI_2, 0.0, 0.0), &[[0.022, 0.0], [0.021, 0.014], [0.012, 0.022], [0.0, 0.022]], 10);
    }
    for (x, lean) in [(-0.02, 0.5), (0.02, -0.75)] {
        pipe(steel, &[[x, 0.80, 0.05], [x - 0.55 * lean, 1.24, 0.05]], 0.0025, 4);
    }
    steel.lathe([0.0, 0.80, 0.05], &turn(0.0, 0.0, 0.0), &[[0.045, 0.0], [0.040, 0.016], [0.018, 0.030], [0.0, 0.032]], 10);
    all
}

/// A lamp that stands on the floor, with a shade of cloth. The broken one lies there.
#[rustfmt::skip]
fn lamp(state: State, _dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let brass = all.of(dull(Material::Steel, state).colour([146, 118, 66]));
    brass.lathe([0.0; 3], &turn(0.0, 0.0, 0.0), &[[0.0, 0.002], [0.135, 0.0], [0.140, 0.010], [0.12, 0.022], [0.05, 0.032], [0.018, 0.055], [0.011, 0.10], [0.011, 0.72], [0.019, 0.74], [0.019, 0.76], [0.011, 0.78], [0.010, 1.36], [0.017, 1.38], [0.0, 1.42]], 12);
    let ring = |[wide, y]: [f32; 2]| -> Vec<Point> {
        (0..=24_u8).map(|n| {
            let [sine, cosine] = sine_and_cosine(f32::from(n % 24) * TAU / 24.0);
            let fold = wide + if n % 2 == 0 { 0.005 } else { -0.005 };
            [fold * sine, y, -fold * cosine]
        }).collect()
    };
    let mut shade = part(dull(Material::Canvas, state).colour([190, 170, 128]));
    shade.net(&[[0.225, 0.0], [0.185, 0.13], [0.145, 0.26]].map(ring), 0.2);
    let mut shade = shade.cut(|[x, y, z]| 0.94 - noise([x * 7.0 + 3.0, y * 9.0 + z * 6.0], 12), 0.0).0;
    shade.backs(0, 0.002);
    shade.moved(0, [0.012, 1.24, 0.0], &turn(0.10, 0.0, -0.16));
    all.of(shade.surface).append(&shade);
    if state == Broken {
        all.moved([0.0; 3], &turn(FRAC_PI_2 + 0.10, 0.0, 0.0));
    }
    all
}

/// A frame without a picture. The broken one has come apart at a corner.
#[rustfmt::skip]
fn picture_frame(state: State, dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let wood = all.of(varnish(state));
    let [wide, high] = [0.24, 0.31];
    for (n, (at, half, yaw)) in [([0.0, high, 0.0], wide, 0.0), ([0.0, -high, 0.0], wide, 0.0), ([-wide, 0.0, 0.0], high, FRAC_PI_2), ([wide, 0.0, 0.0], high, FRAC_PI_2)].into_iter().enumerate() {
        let (off, slant) = if state == Broken && n == 3 { ([0.05, -0.02, 0.0], 0.16) } else { ([0.0; 3], 0.0) };
        let at = plus(at, off, 1.0);
        wood.plank(at, [half + 0.020, 0.020, 0.010], &turn(0.0, 0.0, yaw + slant), dice);
        wood.plank(plus(at, [0.0, 0.0, -0.010], 1.0), [half + 0.008, 0.010, 0.006], &turn(0.0, 0.0, yaw + slant), dice);
    }
    let paper = all.of(dull(Material::Canvas, Broken).colour([150, 134, 100]));
    paper.block([0.0, 0.0, 0.006], [wide, high, 0.002], 0.0);
    if state == Broken {
        // It fell and leans against the wall.
        all.moved([0.0; 3], &turn(0.2, 0.0, 0.0));
    }
    all
}

/// A rug with fringes. One of its corners curls up.
#[rustfmt::skip]
fn rug(state: State, _dice: &mut Dice) -> Things {
    let mut all = Things::default();
    for (half, colour, up) in [([0.86, 1.22], [112, 44, 38], 0.0), ([0.70, 1.05], [150, 130, 92], 0.0022), ([0.63, 0.98], [72, 58, 52], 0.0044)] {
        let wool = all.of(dull(Material::Wool, state).colour(colour));
        wool.sheet([12, 16], |a, b| {
            let [x, z] = [(2.0 * a - 1.0) * half[0], (2.0 * b - 1.0) * half[1]];
            let wave = 0.052 * (noise([x * 2.2, z * 1.9], 17) - 0.45).max(0.0);
            let curl = (x + z - 1.35).max(0.0) / 0.73;
            let curl = curl * curl;
            [x - 0.09 * curl, 0.008 + up + wave + 0.10 * curl, z - 0.09 * curl]
        });
        if up == 0.0 {
            wool.backs(0, 0.007);
        }
    }
    let fringe = all.of(dull(Material::Canvas, state).colour([176, 164, 132]));
    for n in 0..43_u8 {
        let x = -0.85 + 0.04 * f32::from(n);
        fringe.block_turned([x, 0.006, -1.25], [0.007, 0.002, 0.034], 0.0, &turn(0.0, 0.35 * sine_and_cosine(x * 31.0)[0], 0.0));
    }
    all
}

/// A suitcase, shut, or open and empty.
#[rustfmt::skip]
fn suitcase(state: State, _dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let brown = dull(Material::Leather, state).colour([118, 78, 46]);
    let ring = |[wide, deep, y]: Point| -> Vec<Point> {
        (0..=16_u8).map(|n| {
            let square = |n: f32| n.signum() * n.abs().sqrt().sqrt();
            let [sine, cosine] = sine_and_cosine(f32::from(n % 16) * TAU / 16.0 + PI / 16.0).map(square);
            [wide * sine, y, -deep * cosine]
        }).collect()
    };
    let tray = [[0.0, 0.0, 0.0], [0.29, 0.185, 0.0], [0.30, 0.195, 0.010], [0.30, 0.195, 0.095], [0.294, 0.189, 0.095], [0.292, 0.187, 0.008], [0.0, 0.0, 0.007]].map(ring);
    // The lid is a tray upside down, whose hinge is at the back.
    let mut lid = part(brown);
    lid.net(&tray, 0.4);
    lid.moved(0, [0.0, 0.096, -0.195], &turn(PI, 0.0, 0.0));
    lid.moved(0, [0.0, 0.096, 0.195], &turn(if state == Broken { 1.95 } else { 0.0 }, 0.0, 0.0));
    let leather = all.of(brown);
    leather.net(&tray, 0.4);
    leather.append(&lid);
    pipe(leather, &curve(&[[-0.07, 0.07, -0.195], [-0.06, 0.07, -0.235], [0.06, 0.07, -0.235], [0.07, 0.07, -0.195]], 6), 0.007, 5);
    let steel = all.of(dull(Material::Steel, state));
    for x in [-0.18, 0.18] {
        steel.block([x, 0.085, -0.198], [0.022, 0.020, 0.004], 0.0);
    }
    all
}

/// China: smooth and white, with fine cracks.
const fn china() -> Surface {
    dull(Material::Leather, Worn).colour([206, 200, 184])
}

/// A plate, or one in three pieces.
#[rustfmt::skip]
fn plate(state: State, dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let mut whole = part(china());
    whole.lathe([0.0; 3], &turn(0.0, 0.0, 0.0), &[[0.0, 0.004], [0.050, 0.004], [0.055, 0.0], [0.060, 0.004], [0.080, 0.008], [0.122, 0.021], [0.125, 0.024], [0.120, 0.025], [0.078, 0.013], [0.0, 0.009]], 20);
    if state == Worn {
        all.of(china()).append(&whole);
        return all;
    }
    for n in 0..3_u8 {
        let [a, b] = [f32::from(n), f32::from(n) + 1.0].map(|n| sine_and_cosine(n * TAU / 3.0 + 0.3));
        let mut one = whole.cut(|[x, _, z]| (x * a[1] - z * a[0]).min(z * b[0] - x * b[1]), 0.0).0;
        one.moved(0, [0.045 * (a[0] + b[0]) + dice.about(0.02), 0.0, 0.045 * (a[1] + b[1]) + dice.about(0.02)], &turn(0.0, dice.about(0.5), 0.0));
        all.of(china()).append(&one);
    }
    all
}

/// A cup with its handle.
#[rustfmt::skip]
fn cup(_state: State, _dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let white = all.of(china());
    white.lathe([0.0; 3], &turn(0.0, 0.0, 0.0), &[[0.0, 0.004], [0.024, 0.004], [0.027, 0.0], [0.030, 0.005], [0.039, 0.030], [0.041, 0.075], [0.0425, 0.082], [0.039, 0.082], [0.036, 0.030], [0.022, 0.012], [0.0, 0.010]], 16);
    pipe(white, &curve(&[[0.038, 0.068, 0.0], [0.062, 0.072, 0.0], [0.070, 0.045, 0.0], [0.056, 0.022, 0.0], [0.035, 0.024, 0.0]], 7), 0.0055, 5);
    all
}

/// A cooking pot of steel with two handles.
#[rustfmt::skip]
fn pot(state: State, _dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let steel = all.of(dull(Material::Steel, state));
    steel.lathe([0.0; 3], &turn(0.0, 0.0, 0.0), &[[0.0, 0.0], [0.100, 0.0], [0.112, 0.010], [0.115, 0.145], [0.122, 0.150], [0.119, 0.155], [0.110, 0.148], [0.107, 0.014], [0.0, 0.008]], 20);
    for side in [-1.0, 1.0] {
        pipe(steel, &curve(&[[0.114 * side, 0.125, -0.035], [0.150 * side, 0.128, -0.035], [0.150 * side, 0.128, 0.035], [0.114 * side, 0.125, 0.035]], 6), 0.006, 5);
    }
    all
}

/// A kettle of enamel with its spout.
#[rustfmt::skip]
fn kettle(state: State, _dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let blue = all.of(dull(Material::PaintedMetal, state).colour([72, 100, 116]));
    blue.lathe([0.0; 3], &turn(0.0, 0.0, 0.0), &[[0.0, 0.0], [0.105, 0.0], [0.114, 0.012], [0.105, 0.075], [0.070, 0.122], [0.042, 0.132], [0.044, 0.138], [0.020, 0.148], [0.008, 0.152], [0.014, 0.166], [0.0, 0.172]], 18);
    blue.tube(&[([0.09, 0.055, 0.0], 0.022), ([0.135, 0.085, 0.0], 0.015), ([0.160, 0.130, 0.0], 0.010)], 8);
    pipe(blue, &curve(&[[-0.075, 0.115, 0.0], [-0.085, 0.200, 0.0], [0.0, 0.250, 0.0], [0.085, 0.200, 0.0], [0.075, 0.115, 0.0]], 9), 0.006, 6);
    all
}
