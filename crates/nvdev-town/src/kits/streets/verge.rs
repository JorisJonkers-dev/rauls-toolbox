// SPDX-License-Identifier: GPL-3.0-only

//! What lies beside the county road: a shoulder of gravel, and behind it earth that is flat or goes down into a ditch. A
//! piece begins at the edge of the lane, which is its outside at Z 0, and goes away from the road along +Z.

use super::net::{
    Dice, Flat, Look, Net, Point, lump, mix, parts, scatter, shade, steps, tuft, wave,
};
use super::road::{SAND, inner, on_sand, sand};
use super::section::{DITCH, LONG, SHOULDER, WIDE, verge};
use super::side::earth;
use crate::kit::{Frame, Material, Name, Part, Piece, Socket, Solid, State, Surface};
use crate::map::noise::smooth;

/// How many different pieces there are in a state.
pub(super) const VARIANTS: u8 = 3;
/// How wide the gravel is.
const GRAVEL: f32 = SHOULDER - WIDE;
/// Where the earth ends on that of the land.
const OUT: f32 = GRAVEL + DITCH[1] + 0.45;

pub(super) const fn gravel() -> Surface {
    Surface::new(Material::Gravel, State::Worn)
}

/// Where along a piece a ditch begins and ends. It gets as deep as it is within two metres.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Ditch {
    from: f32,
    to: f32,
}

/// How long a ditch takes to get deep: the way between two points of the land.
const RAMP: f32 = 128.0 / 70.0;

impl Ditch {
    pub(super) const NONE: Self = Self::between(99.0, 99.0);
    pub(super) const WHOLE: Self = Self::between(-99.0, 99.0);

    pub(super) const fn between(from: f32, to: f32) -> Self {
        Self { from, to }
    }

    /// The same on a piece of four modules that goes the other way.
    pub(super) const fn left(self) -> Self {
        Self::between(LONG - self.to, LONG - self.from)
    }

    /// From 0 to 1 at a place along the piece.
    pub(super) fn deep(self, along: f32) -> f32 {
        let rise = ((along - self.from) / RAMP).clamp(0.0, 1.0);
        rise * ((self.to - along) / RAMP).clamp(0.0, 1.0)
    }
}

/// The height of the ground at a place of a piece.
fn ground(at: Flat, ditch: Ditch) -> f32 {
    let [flat, deep] = [false, true].map(|deep| verge(at[1], deep));
    mix(flat, deep, ditch.deep(at[0]))
}

/// The gravel beside the lane. It gets thin where it ends.
pub(super) fn shoulder(name: Name, long: f32, seed: u32) -> Piece {
    let ditch = Ditch::NONE;
    let state = name.state;
    let mut dice = Dice::new(seed);
    let ruts = match state {
        State::Kept => 0.006,
        State::Worn => 0.014,
        State::Broken | State::Ruined => 0.030,
    };
    let free = |at: Flat| inner(at[0], long) * smooth(at[1], 0.05, 0.5);
    let height = |at: Flat| {
        // Wheels went off the lane here and there.
        let rut = 1.0 - smooth((at[1] - 0.55 - 0.1 * wave(at, 1.4, seed)).abs(), 0.05, 0.28);
        ground(at, ditch) + free(at) * ruts * (wave(at, 0.8, seed) - 0.8 * rut) + 0.012
    };
    let solid = |at: Flat| {
        let end = GRAVEL + 0.05 + 0.30 * inner(at[0], long) * wave([at[0], 2.0], 0.9, seed + 3);
        let thin = if state == State::Ruined { 0.55 } else { 1.0 };
        thin * (1.0 - smooth(at[1], end - 0.45, end + 0.22))
    };
    let mut stones = Part::new(gravel());
    let points = scatter(
        [0.0, -0.06],
        [long, GRAVEL + 0.55],
        [steps(long / 0.49), 6],
        &mut dice,
    );
    let net = Net::over(&points, height, |_| true);
    let look = |at: Point| {
        let at = [at[0], at[2]];
        // Dark dust of rubber and crumbs of asphalt lie beside the lane.
        let near = 0.18 * (1.0 - smooth(at[1], 0.0, 0.45));
        let light = 0.90 + 0.08 * inner(at[0], long) * wave(at, 1.1, seed + 5) - near;
        Look {
            uv: gravel().uv(at[0] * 0.94 + at[1] * 0.34, at[1] * 0.94 - at[0] * 0.34),
            tint: shade([0.98, 0.95, 0.91], light, solid(at)),
        }
    };
    net.draw(
        &mut stones,
        look,
        |at| solid([at[0], at[2]]) > 0.02,
        |_| None,
    );

    // Sand that the wind left behind the edge of the lane.
    let mut loose = Part::new(sand());
    let much = match state {
        State::Kept => -0.75,
        State::Worn => -0.45,
        State::Broken => -0.2,
        State::Ruined => 0.9,
    };
    let covered = |at: Flat| {
        let cloud = wave([at[0], 1.7 * at[1]], 1.3, seed + 7) + 0.4 * wave(at, 0.35, seed + 8);
        let ends = if state == State::Ruined {
            1.0
        } else {
            inner(at[0], long)
        };
        ends * smooth(cloud + much, 0.0, 0.9)
            * (1.0 - smooth(at[1], GRAVEL - 0.3, GRAVEL + 0.5))
            * smooth(at[1], -0.05, 0.2)
    };
    let sheet = Net::over(
        &points,
        |at| net.height(at) + 0.006 + 0.045 * covered(at),
        |_| true,
    );
    let look = |at: Point| {
        let at = [at[0], at[2]];
        Look {
            uv: on_sand(at),
            tint: shade(SAND, 0.95, 0.94 * covered(at)),
        }
    };
    sheet.draw(
        &mut loose,
        look,
        |at| covered([at[0], at[2]]) > 0.03,
        |_| None,
    );

    let mut piece = Piece::new(name);
    piece.near = vec![stones, loose];
    piece.near.retain(|part| !part.triangles.is_empty());
    piece.solid = vec![solid_of(&[0.0, GRAVEL], long, ditch)];
    piece.sockets = vec![Socket {
        name: "next",
        at: Frame::at(long, 0.0, 0.0),
    }];
    piece
}

/// The earth behind the gravel and below its thin edge.
pub(super) fn bank(name: Name, long: f32, ditch: Ditch, seed: u32) -> Piece {
    let state = name.state;
    let mut dice = Dice::new(seed);
    let from = GRAVEL - 0.95;
    let free = |at: Flat| inner(at[0], long) * smooth(at[1], from, from + 0.6);
    let bumps = match state {
        State::Kept => 0.014,
        State::Worn => 0.022,
        State::Broken | State::Ruined => 0.034,
    };
    let height = |at: Flat| {
        let wild = wave(at, 0.9, seed) + 0.5 * wave(at, 0.35, seed + 1);
        // At its far side it is as flat as the land.
        let bumps = bumps * (1.0 - smooth(at[1], OUT - 1.6, OUT - 0.7));
        ground(at, ditch) - 0.006 + free(at) * bumps * wild + 0.016 * smooth(at[1], 3.6, 4.6)
    };
    let solid = |at: Flat| {
        let edge = OUT - 0.25 + 0.25 * inner(at[0], long) * wave([at[0], 5.0], 0.8, seed + 2);
        1.0 - smooth(at[1], edge - 0.65, edge)
    };
    let mut soil = Part::new(earth());
    let mut points = scatter(
        [0.0, from],
        [long, OUT],
        [steps(long / 0.54), 11],
        &mut dice,
    );
    // The bottom of the ditch, and where it begins.
    let bottom = GRAVEL + DITCH[0];
    points.extend(parts(6).map(|part| [part * long, bottom]));
    for on in [ditch.from, ditch.from + RAMP, ditch.to - RAMP, ditch.to] {
        if on > 0.2 && on < long - 0.2 {
            points.extend([from + 0.9, bottom, OUT - 0.9].map(|across| [on, across]));
        }
    }
    let net = Net::over(&points, height, |_| true);
    let look = |at: Point| {
        let at = [at[0], at[2]];
        // Fine dark dirt that water left at the bottom.
        let wet = ditch.deep(at[0]) * (1.0 - smooth((at[1] - bottom).abs(), 0.1, 0.8));
        let light = 0.92 + 0.08 * inner(at[0], long) * wave(at, 1.0, seed + 4) - 0.22 * wet;
        Look {
            uv: earth().uv(at[0] * 0.96 + at[1] * 0.28, at[1] * 0.96 - at[0] * 0.28),
            tint: shade([0.97, 0.95, 0.93], light, solid(at)),
        }
    };
    // Its far side is a film that gets thin, so nobody sees where the land begins.
    let far = |at: Point| at[2] > OUT - 1.5;
    net.draw(&mut soil, look, |at| !far(at), |_| None);
    let mut film = Part::new(earth());
    net.draw(&mut film, look, far, |_| None);
    let mut weeds = Part::new(sand());
    let (tufts, high) = match state {
        State::Kept => (7_u8, 0.24),
        State::Worn => (10, 0.32),
        State::Broken => (12, 0.42),
        State::Ruined => (8, 0.42),
    };
    for number in 0..tufts {
        // More of them where water stood.
        let across = match number % 3 {
            0 => bottom + dice.between(-0.5, 0.5),
            1 => dice.between(GRAVEL - 0.1, GRAVEL + 0.6),
            _ => dice.between(GRAVEL + 0.3, OUT - 0.5),
        };
        let on = [dice.between(0.1, long - 0.1), across];
        let tall = high * dice.between(0.3, 1.0);
        let blades = 7 + dice.below(8);
        tuft(
            &mut weeds,
            [on[0], net.height(on), on[1]],
            tall,
            blades,
            &mut dice,
        );
    }
    for number in 0..steps(9.0) {
        let across = if number % 2 == 0 {
            bottom + dice.between(-0.6, 0.6)
        } else {
            dice.between(GRAVEL, OUT - 0.6)
        };
        let on = [dice.between(0.1, long - 0.1), across];
        let size = dice.between(0.015, 0.07);
        let light = dice.between(0.7, 1.0);
        lump(
            &mut soil,
            [on[0], net.height(on), on[1]],
            size,
            light,
            &mut dice,
        );
    }
    let mut piece = Piece::new(name);
    piece.near = vec![soil, weeds, film];
    piece.solid = vec![solid_of(&[GRAVEL, bottom, OUT - 0.5, OUT], long, ditch)];
    piece.sockets = vec![Socket {
        name: "next",
        at: Frame::at(long, 0.0, 0.0),
    }];
    piece
}

/// What a wheel rolls on.
fn solid_of(across: &[f32], long: f32, ditch: Ditch) -> Solid {
    let mut points = Vec::new();
    let mut triangles = Vec::new();
    let along = [0.0, 0.3, 0.6, 1.0].map(|part| part * long);
    for (row, z) in (0_u32..).zip(across) {
        points.extend(along.map(|x| [x, ground([x, *z], ditch), *z]));
        if row > 0 {
            for n in 0..3 {
                let [a, b] = [4 * (row - 1) + n, 4 * row + n];
                triangles.extend([[a, b, b + 1], [a, b + 1, a + 1]]);
            }
        }
    }
    Solid::Mesh(points, triangles)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shoulder_begins_at_the_height_of_the_lane_and_the_ditch_is_as_deep_as_on_the_map() {
        let gravel = shoulder(Name::new("streets", "shoulder_4", State::Worn), LONG, 5);
        assert_eq!(gravel.near.iter().find_map(Part::problem), None);
        for at in gravel.near[0].at.iter().filter(|at| at[2] < 0.01) {
            assert!((at[1] - 0.099).abs() < 0.012, "{at:?}");
        }
        for (ditch, low) in [(Ditch::NONE, 0.0), (Ditch::WHOLE, -0.27)] {
            let earth = bank(Name::new("streets", "ditch_4", State::Worn), LONG, ditch, 6);
            assert_eq!(earth.near.iter().find_map(Part::problem), None);
            let lowest = earth.near[0].at.iter().filter(|at| at[2] < 5.0);
            let lowest = lowest.map(|at| at[1]).fold(1.0, f32::min);
            assert!((lowest - low).abs() < 0.07, "{lowest}");
        }
    }

    #[test]
    fn a_ditch_that_begins_on_one_piece_goes_on_with_the_next() {
        let first = Ditch::between(3.656, 99.0);
        let second = Ditch::between(3.656 - LONG, 99.0);
        assert!((first.deep(LONG) - second.deep(0.0)).abs() < 1e-4);
        assert!(first.deep(3.6) < 1e-6 && second.deep(1.0) > 1.0 - 1e-6);
        // On the other side of the road the same piece is seen from its other end.
        for along in [0.0, 1.0, 4.0, LONG] {
            assert!((first.left().deep(LONG - along) - first.deep(along)).abs() < 1e-4);
        }
    }
}
