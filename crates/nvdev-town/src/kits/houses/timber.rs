// SPDX-License-Identifier: GPL-3.0-only

//! What a carpenter has: chance, a heap of parts by surface, and boards that are cut, nailed, bent and broken.
//!
//! A picture of boards has them along, one below the other. So a board is laid on one row of its picture and never over the
//! gap between two.

use crate::kit::{Material, Part, Solid, Surface};
use crate::map::noise::chance;

pub(super) type Point = [f32; 3];

/// How much of a board of siding is to be seen: 5 inches.
pub(super) const LAP: f32 = 0.127;
/// From one stud to the next: 16 inches.
pub(super) const STUD: f32 = 0.4064;

pub(super) fn dot(a: Point, b: Point) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(super) fn cross(a: Point, b: Point) -> Point {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// The first and so many times the second.
pub(super) fn plus(a: Point, b: Point, times: f32) -> Point {
    [0, 1, 2].map(|n| a[n] + b[n] * times)
}

pub(super) fn less(a: Point, b: Point) -> Point {
    plus(a, b, -1.0)
}

/// The same direction, one long.
pub(super) fn unit(a: Point) -> Point {
    let long = dot(a, a).sqrt().max(1e-9);
    a.map(|n| n / long)
}

/// From one number to another.
pub(super) fn mix(a: f32, b: f32, part: f32) -> f32 {
    a + (b - a) * part
}

/// Chance that is the same every time.
#[derive(Debug, Clone)]
pub(super) struct Dice {
    seed: u32,
    thrown: i32,
}

impl Dice {
    /// The dice of a thing with this name.
    pub(super) fn new(name: &str, seed: u32) -> Self {
        let seed = name.bytes().fold(seed ^ 0x811c_9dc5, |sum, byte| {
            (sum ^ u32::from(byte)).wrapping_mul(0x0100_0193)
        });
        Self { seed, thrown: 0 }
    }

    /// From 0 to 1.
    pub(super) fn roll(&mut self) -> f32 {
        self.thrown += 1;
        chance(self.thrown, 17, self.seed)
    }

    /// Between two numbers.
    pub(super) fn of(&mut self, from: f32, to: f32) -> f32 {
        mix(from, to, self.roll())
    }

    /// So far to one side or the other.
    pub(super) fn off(&mut self, most: f32) -> f32 {
        self.of(-most, most)
    }

    /// Whether something happens that is so likely.
    pub(super) fn hits(&mut self, likely: f32) -> bool {
        self.roll() < likely
    }

    /// One of so many.
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss,
        reason = "there are few"
    )]
    pub(super) fn one(&mut self, of: u32) -> u32 {
        ((self.roll() * of as f32) as u32).min(of.saturating_sub(1))
    }
}

/// Grey as a tint.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "it is from 0 to 1"
)]
pub(super) fn grey(light: f32) -> [u8; 4] {
    let light = (light.clamp(0.0, 1.0) * 255.0) as u8;
    [light, light, light, 255]
}

/// The parts of a piece while it is made, one for each surface.
#[derive(Debug, Default)]
pub(super) struct Heap {
    pub(super) parts: Vec<Part>,
    pub(super) solid: Vec<Solid>,
}

impl Heap {
    /// The part with this surface.
    pub(super) fn on(&mut self, surface: Surface) -> &mut Part {
        let found = self.parts.iter().position(|part| part.surface == surface);
        let found = found.unwrap_or_else(|| {
            self.parts.push(Part::new(surface));
            self.parts.len() - 1
        });
        &mut self.parts[found]
    }

    /// A solid box between two corners.
    pub(super) fn holds(&mut self, low: Point, high: Point) {
        self.solid.push(Solid::Box {
            centre: [0, 1, 2].map(|n| f32::midpoint(low[n], high[n])),
            half: [0, 1, 2].map(|n| ((high[n] - low[n]) / 2.0).abs().max(0.005)),
            yaw: 0.0,
        });
    }

    /// Darkens every point by what is around it: the function gets the place and where the surface faces, and gives a
    /// number for each colour. The layers of dirt stay as they are.
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "it is from 0 to 1"
    )]
    pub(super) fn soiled(&mut self, soil: impl Fn(Point, Point) -> [f32; 3]) {
        for part in &mut self.parts {
            if part.surface.kind.facts().group == nvdev_materials::Group::Layers {
                continue;
            }
            part.tint.resize(part.at.len(), [255; 4]);
            for (number, tint) in part.tint.iter_mut().enumerate() {
                let by = soil(part.at[number], part.normals[number]);
                for (colour, by) in tint.iter_mut().zip(by) {
                    *colour = (f32::from(*colour) * by.clamp(0.0, 1.0)) as u8;
                }
            }
        }
    }
}

/// Adds four corners against the clock with what each has.
pub(super) fn quad(
    part: &mut Part,
    at: [Point; 4],
    normals: [Point; 4],
    uv: [[f32; 2]; 4],
    light: [f32; 4],
) {
    part.tint.resize(part.at.len(), [255; 4]);
    let first = u32::try_from(part.at.len()).expect("a part has few points");
    part.at.extend(at);
    part.normals.extend(normals);
    part.uv.extend(uv);
    part.tint.extend(light.map(grey));
    part.triangles
        .extend([[first, first + 1, first + 2], [first, first + 2, first + 3]]);
}

/// Four corners in a plane whose picture lies on the axes of the piece in true metres, as [`Part::flat`] has it.
pub(super) fn plane(part: &mut Part, at: [Point; 4], light: f32) {
    let from = part.at.len();
    part.tint.resize(from, [255; 4]);
    part.flat(&at);
    part.tint.resize(part.at.len(), [255; 4]);
    for tint in &mut part.tint[from..] {
        *tint = grey(light);
    }
}

/// The same through corners in either order: it faces the side that is named.
pub(super) fn facing(part: &mut Part, mut at: [Point; 4], looks: Point, light: f32) {
    if dot(cross(less(at[1], at[0]), less(at[2], at[0])), looks) < 0.0 {
        at.reverse();
    }
    plane(part, at, light);
}

/// The same for the face of one planed board, such as a jamb: along it runs one row of the picture, without the shade that
/// siding has between two of them.
pub(super) fn planed(part: &mut Part, at: [Point; 4], looks: Point, light: f32) {
    let from = part.at.len();
    facing(part, at, looks, light);
    one_board(part, from);
}

/// Gives the points from this one on the picture of one board that goes along their longest side.
pub(super) fn one_board(part: &mut Part, from: usize) {
    let points = &part.at[from..];
    let ends = [0, 1, 2].map(|axis| {
        let along = points.iter().map(|at| at[axis]);
        let start = (f32::MAX, f32::MIN);
        along.fold(start, |(low, high), at| (low.min(at), high.max(at)))
    });
    let size = |axis: usize| ends[axis].1 - ends[axis].0;
    let mut axes = [0, 1, 2];
    axes.sort_by(|a, b| size(*b).total_cmp(&size(*a)));
    let [long, across, _] = axes;
    let scale = (0.8 * LAP / size(across).max(0.001)).min(1.0);
    let middle = f32::midpoint(ends[across].0, ends[across].1);
    let [tile, _] = part.surface.kind.facts().metres;
    for number in from..part.at.len() {
        let at = part.at[number];
        let down = 2.5 * LAP + (at[across] - middle) * scale;
        part.uv[number] = [at[long] / tile, down / tile];
    }
}

/// How a board ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum End {
    /// Sawn.
    Sawn,
    /// Nobody sees it.
    Hidden,
    /// It broke off.
    Broken,
}

/// A board from one point to another.
#[derive(Debug, Clone, Copy)]
pub(super) struct Board {
    /// The middle of its back at both ends.
    pub(super) from: Point,
    pub(super) to: Point,
    /// Where its wide side looks.
    pub(super) face: Point,
    pub(super) wide: f32,
    pub(super) thick: f32,
    pub(super) ends: [End; 2],
    /// Whether one sees its back too.
    pub(super) back: bool,
    /// How far its middle has moved.
    pub(super) bent: Point,
    /// How bright it is: no two boards are the same.
    pub(super) light: f32,
}

impl Board {
    /// A sawn board that lies on something.
    pub(super) const fn new(from: Point, to: Point, face: Point, wide: f32, thick: f32) -> Self {
        Self {
            from,
            to,
            face,
            wide,
            thick,
            ends: [End::Sawn; 2],
            back: false,
            bent: [0.0; 3],
            light: 1.0,
        }
    }

    pub(super) const fn ends(self, ends: [End; 2]) -> Self {
        Self { ends, ..self }
    }

    /// One that is seen from every side: a post, a rail, a rafter.
    pub(super) const fn beam(self) -> Self {
        Self { back: true, ..self }
    }

    pub(super) const fn bent(self, bent: Point) -> Self {
        Self { bent, ..self }
    }

    pub(super) const fn light(self, light: f32) -> Self {
        Self { light, ..self }
    }

    /// Adds it to a part. The dice say which row of the picture it has, and how it broke.
    pub(super) fn add(self, part: &mut Part, dice: &mut Dice) {
        let way = less(self.to, self.from);
        let long = dot(way, way).sqrt();
        if long < 1e-4 {
            return;
        }
        let along = way.map(|n| n / long);
        let face = unit(plus(self.face, along, -dot(self.face, along)));
        let up = cross(face, along);
        let bevel = 0.004_f32.min(self.thick * 0.3).min(self.wide * 0.2);
        let half = self.wide / 2.0;

        // The row of the picture, and how far along it the board begins.
        let [tile, _] = part.surface.kind.facts().metres;
        let row = match part.surface.kind {
            Material::BareBoards => 2.0 * LAP,
            _ => LAP,
        };
        let begin = dice.of(0.0, tile);
        let middle = (dice.of(0.0, 8.0).floor() + 0.5) * row;
        // A picture of siding is a little lighter in the middle of a board than below the next one.
        let room = (row - 0.022).max(0.02);
        let scale = (room / (self.wide + 0.001)).min(1.0);
        let uv = |s: f32, across: f32| [(begin + s) / tile, (middle - across * scale) / tile];

        // Where the board begins and ends at each place across it.
        let broken = self.ends.contains(&End::Broken);
        let steps: u8 = if broken { 5 } else { 1 };
        let mut edge = |end: End| -> Vec<f32> {
            let deep = (self.wide * 1.1).min(long * 0.3);
            (0..=steps)
                .map(|_| {
                    if end == End::Broken {
                        dice.of(0.0, deep)
                    } else {
                        0.0
                    }
                })
                .collect()
        };
        let starts = edge(self.ends[0]);
        let stops: Vec<f32> = edge(self.ends[1]).iter().map(|gone| long - gone).collect();
        let is_straight = dot(self.bent, self.bent) <= 0.0;
        let pieces: u8 = if is_straight { 1 } else { 4 };

        let place = |s: f32, across: f32, out: f32| {
            let part = s / long;
            let at = plus(self.from, along, s);
            let at = plus(plus(at, up, across), face, out);
            plus(at, self.bent, 4.0 * part * (1.0 - part))
        };
        let dark = 0.72 * self.light;
        let across = |step: u8| {
            -half + bevel + (self.wide - 2.0 * bevel) * f32::from(step) / f32::from(steps)
        };
        for piece in 0..pieces {
            let [first, last] = [piece, piece + 1].map(|n| f32::from(n) / f32::from(pieces));
            let mut sides = vec![(face, up, self.thick)];
            if self.back {
                sides.push((face.map(|n| -n), up.map(|n| -n), 0.0));
            }
            for (number, (looks, _, out)) in sides.into_iter().enumerate() {
                for step in 0..steps {
                    let [low, high] = [step, step + 1].map(usize::from);
                    let [a, b] = [across(step), across(step + 1)];
                    let s = |edge: usize, part: f32| mix(starts[edge], stops[edge], part);
                    let mut corners = [
                        (s(low, first), a),
                        (s(low, last), a),
                        (s(high, last), b),
                        (s(high, first), b),
                    ];
                    if number == 1 {
                        corners.reverse();
                    }
                    quad(
                        part,
                        corners.map(|(s, across)| place(s, across, out)),
                        [looks; 4],
                        corners.map(|(s, across)| uv(s, across)),
                        [self.light; 4],
                    );
                }
            }
            // The two long edges, each with its bevel.
            for (side, edge) in [(1.0_f32, usize::from(steps)), (-1.0, 0)] {
                let looks = up.map(|n| n * side);
                let s = [first, last].map(|part| mix(starts[edge], stops[edge], part));
                let low = if self.back { bevel } else { 0.0 };
                let mut strips = vec![
                    (
                        [half - bevel, half],
                        [self.thick, self.thick - bevel],
                        [face, looks],
                    ),
                    ([half, half], [self.thick - bevel, low], [looks; 2]),
                ];
                if self.back {
                    let back = face.map(|n| -n);
                    strips.push(([half, half - bevel], [bevel, 0.0], [looks, back]));
                }
                for (far, out, normals) in strips {
                    let mut corners = [(s[0], 0), (s[0], 1), (s[1], 1), (s[1], 0)];
                    if side > 0.0 {
                        corners.reverse();
                    }
                    quad(
                        part,
                        corners.map(|(s, n): (f32, usize)| place(s, far[n] * side, out[n])),
                        corners.map(|(_, n)| normals[n]),
                        corners.map(|(s, n)| uv(s, (far[n] - self.thick + out[n]) * side)),
                        [mix(self.light, dark, 0.5); 4],
                    );
                }
            }
        }
        for (end, list, sign) in [
            (self.ends[0], &starts, -1.0_f32),
            (self.ends[1], &stops, 1.0),
        ] {
            if end == End::Hidden {
                continue;
            }
            for step in 0..steps {
                let [low, high] = [step, step + 1].map(usize::from);
                let [a, b] = [across(step), across(step + 1)];
                let mut corners = [
                    (list[low], a, self.thick),
                    (list[low], a, 0.0),
                    (list[high], b, 0.0),
                    (list[high], b, self.thick),
                ];
                if sign < 0.0 {
                    corners.reverse();
                }
                let slope = less(
                    place(corners[1].0, corners[1].1, 0.0),
                    place(corners[2].0, corners[2].1, 0.0),
                );
                let looks = unit(plus(
                    along.map(|n| n * sign),
                    slope,
                    -dot(slope, along) * sign / dot(slope, slope).max(1e-9) * 0.5,
                ));
                quad(
                    part,
                    corners.map(|(s, across, out)| place(s, across, out)),
                    [looks; 4],
                    corners.map(|(s, across, out)| uv(s + (self.thick - out) * sign, across)),
                    [dark; 4],
                );
            }
            if !self.back {
                continue;
            }
            // The end between the two bevels of each long edge.
            for (side, edge) in [(1.0_f32, usize::from(steps)), (-1.0, 0)] {
                let mut corners = [
                    (half - bevel, self.thick),
                    (half - bevel, 0.0),
                    (half, bevel),
                    (half, self.thick - bevel),
                ];
                if sign * side < 0.0 {
                    corners.reverse();
                }
                quad(
                    part,
                    corners.map(|(across, out)| place(list[edge], across * side, out)),
                    [along.map(|n| n * sign); 4],
                    corners.map(|(across, out)| uv(list[edge] + out * sign, across * side)),
                    [dark; 4],
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::State;

    fn volume(part: &Part) -> f32 {
        let all = part.triangles.iter();
        let six = all.map(|three| {
            let [a, b, c] = three.map(|n| part.at[n as usize]);
            dot(a, cross(b, c))
        });
        six.sum::<f32>() / 6.0
    }

    /// Whether every triangle looks where its normals look.
    fn agrees(part: &Part) -> bool {
        part.triangles.iter().all(|three| {
            let [a, b, c] = three.map(|n| part.at[n as usize]);
            let faces = cross(less(b, a), less(c, a));
            three
                .iter()
                .all(|n| dot(faces, part.normals[*n as usize]) > -1e-5)
        })
    }

    #[test]
    fn a_beam_is_closed_and_faces_out_however_it_lies() {
        for (from, to, face) in [
            ([0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 0.0, -1.0]),
            ([0.3, 0.0, 1.0], [0.3, 2.4, 1.2], [1.0, 0.0, 0.0]),
            ([1.0, 3.0, 1.0], [-1.0, 2.0, 4.0], [0.0, 1.0, 0.0]),
        ] {
            let mut part = Part::new(Surface::new(Material::BareBoards, State::Worn));
            let beam = Board::new(from, to, face, 0.1, 0.05).beam();
            beam.add(&mut part, &mut Dice::new("beam", 1));
            let long = dot(less(to, from), less(to, from)).sqrt();
            let expected = long * 0.1 * 0.05;
            let found = volume(&part);
            assert!(
                (found / expected - 1.0).abs() < 0.03,
                "{found} of {expected}"
            );
            assert!(agrees(&part));
            assert_eq!(part.problem(), None);
        }
    }

    #[test]
    fn a_broken_board_is_shorter_and_still_faces_out() {
        let mut part = Part::new(Surface::new(Material::PaintedBoards, State::Broken));
        let board = Board::new([0.0; 3], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0], 0.12, 0.02);
        board
            .ends([End::Sawn, End::Broken])
            .bent([0.0, -0.02, 0.0])
            .add(&mut part, &mut Dice::new("broken", 1));
        assert_eq!(part.problem(), None);
        assert!(agrees(&part));
        let ends = part.at.iter().map(|at| at[0]).filter(|x| *x > 0.8);
        assert!(ends.fold(0.0, f32::max) < 1.0);
    }

    #[test]
    fn a_planed_board_has_one_row_of_the_picture() {
        let mut part = Part::new(Surface::new(Material::PaintedBoards, State::Broken));
        let [low, high] = [[0.0, 0.0, 0.1], [0.0, 2.0, 0.1]];
        let wide = |at: Point| [at[0] + 0.3, at[1], at[2]];
        let looks = [0.0, 0.0, -1.0];
        planed(&mut part, [low, wide(low), wide(high), high], looks, 1.0);
        let [tile, _] = part.surface.kind.facts().metres;
        let rows = part.uv.iter().map(|[_, down]| down * tile / LAP);
        assert!(rows.into_iter().all(|row| (2.0..3.0).contains(&row)));
        let along = part.uv.iter().map(|[along, _]| along * tile);
        assert!((along.fold(0.0, f32::max) - 2.0).abs() < 1e-5);
        assert!(part.normals.iter().all(|normal| normal[2] < -0.99));
    }

    #[test]
    fn the_same_name_gives_the_same_chance() {
        let throw = |name| {
            let mut dice = Dice::new(name, 1);
            [dice.roll(), dice.roll(), dice.of(4.0, 5.0)]
        };
        assert_eq!(throw("wall"), throw("wall"));
        assert_ne!(throw("wall"), throw("door"));
        let mut dice = Dice::new("many", 1);
        let all: Vec<u32> = (0..60).map(|_| dice.one(3)).collect();
        assert_eq!(all.iter().max(), Some(&2));
    }
}
