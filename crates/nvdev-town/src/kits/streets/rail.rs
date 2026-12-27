// SPDX-License-Identifier: GPL-3.0-only

//! What stands at the county road and at its ditch: a rail of steel, and the ends of a culvert. And the mouth of a drain in
//! the kerb, which is made of the same concrete.

use super::net::{Dice, Flat, Look, Point, cross, less, mix, parts, push, shade, unit, wave};
use super::section::{INCH, REVEAL};
use super::signs::zinc;
use crate::kit::{Frame, MODULE, Material, Name, Part, Piece, Socket, Solid, State, Surface};
use crate::map::noise::smooth;
use crate::write::Turn;

/// How long a piece of the rail is.
pub(super) const RAIL: f32 = 3.0 * MODULE;
/// Its upper edge above the ground: 27 inches and three quarters, as it was built for a long time.
const TOP: f32 = 27.75 * INCH;
/// Its plate folded like a W, from its lower edge up, and how far to the road.
const FOLDS: [Flat; 11] = [
    [0.0, 0.018],
    [0.018, 0.010],
    [0.062, 0.074],
    [0.098, 0.083],
    [0.134, 0.022],
    [0.156, 0.012],
    [0.178, 0.022],
    [0.214, 0.083],
    [0.250, 0.074],
    [0.294, 0.010],
    [0.311, 0.018],
];

const fn concrete(state: State) -> Surface {
    let state = match state {
        State::Kept | State::Worn => State::Worn,
        State::Broken | State::Ruined => State::Broken,
    };
    Surface::new(Material::Concrete, state)
}

/// Gives the points of a part from this one on one tint.
fn tinted(part: &mut Part, first: usize, colour: [f32; 3], light: f32) {
    part.tint.resize(part.at.len(), [255; 4]);
    for tint in &mut part.tint[first..] {
        *tint = shade(colour, light, 1.0);
    }
}

/// Which end of a piece bends down into the earth.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum End {
    Neither,
    First,
    Last,
}

/// A rail along +X from X 0 on two posts, with its front to -Z.
pub(super) fn rail(name: Name, end: End, seed: u32) -> Piece {
    let state = name.state;
    let mut dice = Dice::new(seed);
    let hit = match state {
        State::Kept => 0.0,
        State::Worn => 0.05,
        State::Broken => 0.24,
        State::Ruined => 0.42,
    };
    let place = dice.between(0.3, 0.7) * RAIL;
    // A car went into it: it is pushed back there, and turned up.
    let pushed = |x: f32| {
        let far = (x - place).abs() / RAIL;
        hit * (1.0 - smooth(far, 0.0, 0.30))
            * smooth(x, 0.0, 0.5)
            * (1.0 - smooth(x, RAIL - 0.5, RAIL))
    };
    // How far a place is from the end that bends down, as a part of the piece.
    let up = |x: f32| match end {
        End::Neither => 1.0,
        End::First => x / RAIL,
        End::Last => 1.0 - x / RAIL,
    };
    let down = |x: f32| (TOP + 0.10) * (1.0 - smooth(up(x), 0.0, 0.8));
    let mut steel = Part::new(zinc());
    let back = |on: &Flat, x: f32| -> Point {
        let dent = 0.010 * hit * 10.0 * wave([x, on[0] * 3.0], 0.25, seed);
        let bend = pushed(x);
        let flat = smooth(up(x), 0.0, 0.5);
        [
            x,
            TOP - 0.311 + on[0] - down(x) + 0.35 * bend * on[0],
            -on[1] * mix(0.4, 1.0, flat) * (1.0 - 1.4 * bend) + bend + dent,
        ]
    };
    let rust = |x: f32, up: f32| {
        let cloud = wave([x, up], 0.5, seed + 3) + 0.5 * wave([x, up], 0.12, seed + 4);
        let much = hit * 1.4 + 0.12 * f32::from(u8::from(state != State::Kept));
        smooth(cloud + 1.6 * much, 0.55, 1.1)
    };
    for (side, off) in [(1.0_f32, 0.0), (-1.0, 0.003)] {
        let mut before: Option<Vec<u32>> = None;
        for part in parts(14) {
            let x = mix(0.0, RAIL, part);
            let row: Vec<u32> = (0..FOLDS.len())
                .map(|n| {
                    let at = back(&FOLDS[n], x);
                    let [low, high] = [n.saturating_sub(1), (n + 1).min(FOLDS.len() - 1)]
                        .map(|n| back(&FOLDS[n], x));
                    let along = less(back(&FOLDS[n], x + 0.02), back(&FOLDS[n], x - 0.02));
                    let normal = unit(cross(along, less(high, low))).map(|n| -n * side);
                    let red = rust(x, FOLDS[n][0]);
                    let colour = [0, 1, 2].map(|n| mix(0.86, [0.62, 0.40, 0.28][n], red));
                    let look = Look {
                        uv: zinc().uv(x, FOLDS[n][0] * 1.25),
                        tint: shade(colour, if side > 0.0 { 1.0 } else { 0.8 }, 1.0),
                    };
                    push(&mut steel, [at[0], at[1], at[2] + off], normal, look)
                })
                .collect();
            if let Some(old) = before {
                for n in 0..row.len() - 1 {
                    let four = [old[n], old[n + 1], row[n + 1], row[n]];
                    let four = if side > 0.0 {
                        four
                    } else {
                        [four[3], four[2], four[1], four[0]]
                    };
                    steel
                        .triangles
                        .extend([[four[0], four[1], four[2]], [four[0], four[2], four[3]]]);
                }
            }
            before = Some(row);
        }
    }
    // Posts 6 feet apart, the two edges of a beam with its web, and a block between each and the rail.
    for x in [0.25 * RAIL, 0.75 * RAIL] {
        if up(x) < 0.5 {
            continue;
        }
        let first = steel.at.len();
        let bend = pushed(x);
        let high = f32::midpoint(TOP, 0.03);
        for z in [0.110, 0.235] {
            steel.block([0.0, high - 0.15, z], [0.052, high + 0.15, 0.004], 0.0015);
        }
        steel.block([0.0, high - 0.15, 0.172], [0.003, high + 0.15, 0.060], 0.0);
        steel.block([0.0, TOP - 0.156, 0.052], [0.048, 0.150, 0.054], 0.004);
        let lean = Turn::new([
            1.1 * bend + 0.02 * dice.between(-1.0, 1.0),
            0.0,
            0.03 * dice.between(-1.0, 1.0),
        ]);
        steel.turn_from(first, [x, 0.0, 0.0], &lean);
        let first_bolt = steel.at.len();
        let bolt = back(&[0.156, 0.012], x);
        steel.tube(
            &[
                (bolt, 0.016),
                ([bolt[0], bolt[1], bolt[2] - 0.012], 0.014),
                ([bolt[0], bolt[1], bolt[2] - 0.014], 0.0),
            ],
            6,
        );
        tinted(&mut steel, first, [0.86, 0.82, 0.78], 0.9);
        tinted(&mut steel, first_bolt, [0.7, 0.55, 0.45], 0.9);
    }
    let mut piece = Piece::new(name);
    piece.far = vec![{
        let mut far = Part::new(zinc());
        let [low, high] = [TOP - 0.311, TOP];
        far.flat(&[
            [0.0, low - down(0.0), -0.05],
            [0.0, high - down(0.0), -0.05],
            [RAIL, high - down(RAIL), -0.05],
            [RAIL, low - down(RAIL), -0.05],
        ]);
        far
    }];
    piece.near = vec![steel];
    piece.solid = vec![Solid::Box {
        centre: [
            0.5 * RAIL,
            0.5 * TOP - 0.5 * down(0.5 * RAIL),
            0.08 + 0.5 * hit,
        ],
        half: [0.5 * RAIL, 0.5 * TOP, 0.12 + 0.5 * hit],
        yaw: 0.0,
    }];
    piece.sockets = vec![Socket {
        name: "next",
        at: Frame::at(RAIL, 0.0, 0.0),
    }];
    piece
}

/// One end of a culvert under the road: a wall of concrete with a low mouth, half full of what the water brought. Its front
/// looks along -Z, and its middle is at 0, 0 where the wall meets the flat ground beside the road.
pub(super) fn culvert(name: Name, seed: u32) -> Piece {
    let state = name.state;
    let mut dice = Dice::new(seed);
    let mut wall = Part::new(concrete(state));
    let broken = matches!(state, State::Broken | State::Ruined);
    let lean = if broken { 0.05 } else { 0.012 };
    let (wide, mouth, thick) = (1.05, 0.46, 0.12);
    // Two sides, the beam over the mouth, and wings that hold the earth: from the ends of the wall forward and down.
    for side in [-1.0, 1.0] {
        wall.block(
            [side * 0.5 * (wide + mouth), -0.30, 0.0],
            [0.5 * (wide - mouth), 0.34, thick],
            0.012,
        );
        let first = wall.at.len();
        wall.block([0.0, -0.33, 0.0], [0.42, 0.30, 0.075], 0.012);
        let turn = Turn::new([0.0, side * 0.62, side * -0.16]);
        wall.turn_from(first, [side * (wide + 0.30), 0.0, -0.30], &turn);
    }
    let gone = if state == State::Ruined { 0.55 } else { 1.0 };
    wall.block(
        [-wide * (1.0 - gone), 0.10, -0.01],
        [wide * gone + 0.04, 0.085, thick + 0.03],
        0.014,
    );
    wall.tint.resize(wall.at.len(), [255; 4]);
    for (at, tint) in wall.at.iter().zip(&mut wall.tint) {
        // Water left a line on it, and dirt from the earth.
        let low = 1.0 - smooth(at[1], -0.24, 0.02);
        let light = 0.86 - 0.34 * low + 0.05 * wave([at[0], at[1]], 0.3, seed);
        *tint = shade([1.0, 0.95, 0.87], light, 1.0);
    }
    let first = wall.at.len();
    wall.flat(&[
        [-mouth, 0.02, thick - 0.01],
        [mouth, 0.02, thick - 0.01],
        [mouth, -0.60, thick - 0.01],
        [-mouth, -0.60, thick - 0.01],
    ]);
    tinted(&mut wall, first, [0.04; 3], 1.0);
    let turn = Turn::new([
        lean * dice.between(0.3, 1.0),
        0.0,
        lean * dice.between(-1.0, 1.0),
    ]);
    wall.turn_from(0, [0.0; 3], &turn);
    let mut piece = Piece::new(name);
    piece.near = vec![wall];
    piece.solid = vec![Solid::Box {
        centre: [0.0, -0.1, 0.0],
        half: [wide, 0.29, thick],
        yaw: 0.0,
    }];
    piece
}

/// The mouth of a drain in the kerb: a slot in its face below a plate of concrete with an iron edge. Its middle is at 0, 0
/// at the face of the kerb, which is as high as Y 0, and the street is along -Z.
pub(super) fn inlet(name: Name, seed: u32) -> Piece {
    let state = name.state;
    let mut dice = Dice::new(seed);
    let mut stone = Part::new(concrete(state));
    let half = 0.76;
    let deep = 0.66;
    let sunk = if state >= State::Broken { 0.022 } else { 0.004 };
    let first = stone.at.len();
    stone.block(
        [0.0, -0.045, 0.5 * deep - 0.012],
        [half, 0.055, 0.5 * deep],
        0.010,
    );
    let turn = Turn::new([
        sunk * dice.between(-1.0, 1.0),
        0.0,
        sunk * dice.between(-0.6, 0.6),
    ]);
    stone.turn_from(first, [0.0, 0.004, 0.0], &turn);
    tinted(&mut stone, first, [1.0, 0.96, 0.89], 0.80);
    let first = stone.at.len();
    for side in [-1.0, 1.0] {
        stone.block(
            [side * (half - 0.06), -0.10, 0.10],
            [0.06, 0.09, 0.11],
            0.008,
        );
    }
    tinted(&mut stone, first, [1.0, 0.95, 0.87], 0.62);
    let first = stone.at.len();
    let low = -REVEAL + 0.004;
    stone.flat(&[
        [-half + 0.12, -0.044, -0.016],
        [half - 0.12, -0.044, -0.016],
        [half - 0.12, low - 0.02, -0.016],
        [-half + 0.12, low - 0.02, -0.016],
    ]);
    tinted(&mut stone, first, [0.035; 3], 1.0);
    // The iron along its edge, and a cover on the plate.
    let mut iron = Part::new(super::iron::iron());
    iron.block([0.0, -0.022, -0.014], [half - 0.02, 0.022, 0.008], 0.003);
    let middle = [0.0, 0.016, 0.34];
    iron.tube(
        &[
            ([middle[0], 0.004, middle[2]], 0.225),
            ([middle[0], 0.014, middle[2]], 0.222),
            ([middle[0], 0.0145, middle[2]], 0.196),
            ([middle[0], 0.010, middle[2]], 0.194),
            ([middle[0], 0.0105, middle[2]], 0.186),
            ([middle[0], 0.0150, middle[2]], 0.184),
            ([middle[0], 0.0152, middle[2]], 0.0),
        ],
        20,
    );
    tinted(&mut iron, 0, super::iron::WORN, 0.8);
    let mut piece = Piece::new(name);
    piece.near = vec![stone, iron];
    piece
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_rails_meet_and_the_last_goes_into_the_earth() {
        let end_of = |piece: &Piece, x: f32| {
            let at = piece.near[0]
                .at
                .iter()
                .filter(|at| (at[0] - x).abs() < 1e-3);
            at.map(|at| at[1]).fold(f32::MIN, f32::max)
        };
        for state in State::ALL {
            let name = Name::new("streets", "rail_3", state);
            let ends = [End::Neither, End::First, End::Last];
            let [rail, first, last] = ends.map(|end| rail(name.clone(), end, 9));
            for piece in [&rail, &first, &last] {
                assert_eq!(piece.near[0].problem(), None);
                assert_eq!(piece.far[0].problem(), None);
            }
            assert!((end_of(&rail, 0.0) - TOP).abs() < 1e-3);
            for (piece, high, low) in [(&first, RAIL, 0.0), (&last, 0.0, RAIL)] {
                assert!((end_of(piece, high) - TOP).abs() < 1e-3);
                assert!(end_of(piece, low) < 0.0);
            }
        }
    }

    #[test]
    fn the_wings_of_a_culvert_go_forward_and_down_from_its_wall() {
        let piece = culvert(Name::new("streets", "culvert", State::Kept), 4);
        let top = |x: [f32; 2], z: [f32; 2]| {
            let on = piece.near[0]
                .at
                .iter()
                .filter(|at| (x[0]..x[1]).contains(&at[0].abs()) && (z[0]..z[1]).contains(&at[2]));
            on.map(|at| at[1]).fold(f32::NEG_INFINITY, f32::max)
        };
        let (near, far) = (
            top([0.95, 1.12], [-0.2, 0.0]),
            top([1.6, 1.9], [-0.7, -0.4]),
        );
        assert!(near > far + 0.08 && far > -0.27, "{near} {far}");
        // Behind the wall, to the road, is nothing but the wall.
        assert!(piece.near[0].at.iter().all(|at| at[2] < 0.2));
    }

    #[test]
    fn what_lies_at_a_ditch_and_at_a_kerb_is_sound() {
        for state in State::ALL {
            for piece in [
                culvert(Name::new("streets", "culvert", state), 4),
                inlet(Name::new("streets", "inlet", state), 4),
            ] {
                assert_eq!(piece.near.iter().find_map(Part::problem), None);
            }
        }
    }
}
