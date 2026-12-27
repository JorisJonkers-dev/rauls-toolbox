// SPDX-License-Identifier: GPL-3.0-only

//! Lines on the asphalt as thin pieces of their own: broken and double in the middle, at the edges of the county road, stop
//! lines and crossings. Wheels wear them where they roll.
//!
//! Sizes, from the manual for traffic control (MUTCD, part 3): lines of 4 inches, 10 feet long with 30 feet between them, a
//! stop line 4 feet before a crossing, and at least 6 feet between the two lines of a crossing.

use super::net::{Dice, Flat, Look, Point, mix, parts, push, shade, steps, unit, wave};
use super::section::{HALF, INCH, LONG, WIDE, county, street};
use crate::kit::{MODULE, Material, Name, Part, Piece, State, Surface};
use crate::map::noise::smooth;

const FOOT: f32 = 12.0 * INCH;
/// How wide a line along the road is.
pub(super) const LINE: f32 = 4.0 * INCH;
/// How long a line of the broken one is, and from the beginning of one to that of the next.
pub(super) const DASH: f32 = 10.0 * FOOT;
pub(super) const EVERY: f32 = 40.0 * FOOT;
/// From the middle of one line of a double one to that of the other: as much as a line is free between them.
pub(super) const DOUBLE: f32 = 8.0 * INCH;
/// How wide a stop line and a line of a crossing are.
pub(super) const STOP: f32 = 24.0 * INCH;
pub(super) const BAR: f32 = 12.0 * INCH;
/// How much is free between the two lines of a crossing.
pub(super) const WAY: f32 = 6.5 * FOOT;
/// From the middle of the street that is crossed to the first line of the crossing.
pub(super) const FIRST: f32 = 6.50;
/// From there to the stop line: over the crossing and 4 feet more.
pub(super) const BEFORE: f32 = 2.0 * BAR + WAY + 4.0 * FOOT;
/// From the middle of the road to the middle of the line at its edge.
pub(super) const EDGE: f32 = WIDE - 6.0 * INCH;

/// How far the paint lies above the asphalt. It is 3 millimetres thick, and what lies in the gap is not seen.
const ABOVE: f32 = 0.0055;

const WHITE: [f32; 3] = [1.0, 0.99, 0.95];
/// Of the same white, so that all lines have one picture.
const YELLOW: [f32; 3] = [0.92, 0.66, 0.22];

/// The picture of one line, 4 inches of paint in 18.
const fn paint(state: State) -> Surface {
    let state = match state {
        State::Kept | State::Worn => State::Worn,
        State::Broken | State::Ruined => State::Broken,
    };
    Surface::new(Material::SingleLine, state)
}

/// How much of the paint is left on the whole.
fn left(state: State) -> f32 {
    match state {
        State::Kept => 0.92,
        State::Worn => 0.74,
        State::Broken => 0.52,
        State::Ruined => 0.30,
    }
}

/// One line on the road.
struct Line<'a> {
    from: Flat,
    to: Flat,
    wide: f32,
    colour: [f32; 3],
    /// How much of the paint wheels left at a place, from 0 to 1.
    worn: &'a dyn Fn(Flat) -> f32,
    /// How many points it has for each metre.
    fine: f32,
    seed: u32,
}

impl Line<'_> {
    /// Adds it to a part, on a road of this height.
    fn draw(&self, part: &mut Part, road: &dyn Fn(Flat) -> f32) {
        let long = super::net::apart(self.from, self.to);
        let along = [0, 1].map(|n| (self.to[n] - self.from[n]) / long);
        let aside = [-along[1], along[0]];
        // A wider line has the same picture, only larger.
        let large = self.wide / LINE;
        let half = 3.0 * INCH * large;
        let begins = Dice::new(self.seed).part();
        let normal = |at: Flat| -> Point {
            let slope = |by: Flat| {
                road([at[0] + by[0], at[1] + by[1]]) - road([at[0] - by[0], at[1] - by[1]])
            };
            unit([-slope([0.01, 0.0]), 0.02, -slope([0.0, 0.01])])
        };
        let mut before: Option<[u32; 2]> = None;
        for n in parts(steps(long * self.fine)) {
            let on = [0, 1].map(|k| mix(self.from[k], self.to[k], n));
            let solid = (self.worn)(on).clamp(0.0, 1.0);
            let dirt = 0.90 + 0.10 * wave(on, 0.7, self.seed);
            let row = [-half, half].map(|out| {
                let at = [0, 1].map(|k| on[k] + aside[k] * out);
                let look = Look {
                    uv: [
                        0.5 + out / large / (18.0 * INCH),
                        begins + n * long / large / (144.0 * INCH),
                    ],
                    tint: shade(self.colour, dirt, solid),
                };
                push(part, [at[0], road(at) + ABOVE, at[1]], normal(at), look)
            });
            if let Some(old) = before {
                part.triangles.push([old[0], old[1], row[1]]);
                part.triangles.push([old[0], row[1], row[0]]);
            }
            before = Some(row);
        }
    }
}

/// How worn a line across a lane is: wheels roll 3 feet to the left and to the right of the middle of the lane.
fn rolled(from_middle: f32, lane: f32, much: f32) -> f32 {
    let from_lane = (from_middle.abs() - 0.5 * lane).abs();
    1.0 - much * (1.0 - smooth((from_lane - 0.90).abs(), 0.08, 0.48))
}

/// Paint that went here and there, by the state.
fn chance_left(state: State, seed: u32) -> impl Fn(Flat) -> f32 {
    move |at: Flat| {
        let cloud = wave(at, 1.3, seed) + 0.5 * wave(at, 0.45, seed + 1);
        left(state) * (1.0 + 0.45 * cloud)
    }
}

/// Which lines a piece has.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Kind {
    /// 10 feet in the middle of a road, broken.
    Centre { county: bool },
    /// Two lines of four modules in the middle.
    Double { county: bool },
    /// The two lines at the edges of the county road, eight modules long.
    Edge,
    /// Across the lane on the side of +Z.
    Stop,
    /// Two lines across the whole street.
    Cross,
}

/// Lines that lie on a road along +X, whose middle is at Z 0. A stop line and a crossing begin at X 0 too.
pub(super) fn line(name: Name, kind: Kind, seed: u32) -> Piece {
    let state = name.state;
    let mut piece = Piece::new(name);
    let draw = |fine: f32| {
        let mut part = Part::new(paint(state));
        let some = chance_left(state, seed);
        let town = |at: Flat| street(at[1]);
        let road = |at: Flat| county(at[1]);
        let one = |from: Flat, to: Flat, colour: [f32; 3]| Line {
            from,
            to,
            wide: LINE,
            colour,
            worn: &some,
            fine,
            seed: seed + 3,
        };
        let height = |county: bool| -> &dyn Fn(Flat) -> f32 { if county { &road } else { &town } };
        match kind {
            Kind::Centre { county } => {
                one([0.0, 0.0], [DASH, 0.0], YELLOW).draw(&mut part, height(county));
            }
            Kind::Double { county } => {
                for (number, side) in (0..).zip([-0.5, 0.5]) {
                    let mut line = one([0.0, side * DOUBLE], [LONG, side * DOUBLE], YELLOW);
                    line.seed += number;
                    line.draw(&mut part, height(county));
                }
            }
            Kind::Edge => {
                for (number, side) in (0..).zip([-1.0, 1.0]) {
                    let mut line = one([0.0, side * EDGE], [2.0 * LONG, side * EDGE], WHITE);
                    line.seed += number;
                    line.draw(&mut part, &road);
                }
            }
            Kind::Stop | Kind::Cross => {
                let much = match state {
                    State::Kept => 0.45,
                    State::Worn => 0.72,
                    State::Broken | State::Ruined => 0.92,
                };
                let lane = 11.0 * FOOT;
                let worn = |at: Flat| some(at) * rolled(at[1], lane, much);
                let edge = HALF - 14.0 * INCH;
                let bars = if kind == Kind::Stop {
                    vec![(0.5 * STOP, DOUBLE, edge, STOP)]
                } else {
                    let on = [0.5 * BAR, 1.5 * BAR + WAY];
                    on.map(|x| (x, -edge, edge, BAR)).to_vec()
                };
                for (number, (x, from, to, wide)) in (0..).zip(bars) {
                    let line = Line {
                        from: [x, from],
                        to: [x, to],
                        wide,
                        colour: WHITE,
                        worn: &worn,
                        fine: 2.0 * fine,
                        seed: seed + 5 + number,
                    };
                    line.draw(&mut part, &town);
                }
            }
        }
        part
    };
    piece.near = vec![draw(2.2)];
    piece.far = vec![draw(if matches!(kind, Kind::Stop | Kind::Cross) {
        0.35
    } else {
        0.1
    })];
    piece
}

/// How long the piece with the lines at the edges is, in modules.
pub(super) const EDGE_LONG: f32 = 2.0 * LONG / MODULE;

#[cfg(test)]
mod tests {
    use super::*;

    /// The smallest and the largest place of the paint in a direction. The picture has 4 inches of paint in the middle of
    /// 18, and the strip is 6 wide.
    fn ends(piece: &Piece, axis: usize, within: impl Fn(&&Point) -> bool) -> [f32; 2] {
        let all = piece.near[0].at.iter().filter(within).map(|at| at[axis]);
        let all: Vec<f32> = all.collect();
        [
            all.iter().copied().fold(f32::MAX, f32::min),
            all.iter().copied().fold(f32::MIN, f32::max),
        ]
    }

    fn made(kind: Kind) -> Piece {
        let piece = line(Name::new("streets", "line", State::Worn), kind, 5);
        assert_eq!(piece.near[0].problem(), None);
        assert_eq!(piece.far[0].problem(), None);
        piece
    }

    /// How wide the paint of a strip is.
    fn paint_of([low, high]: [f32; 2]) -> f32 {
        (high - low) * 4.0 / 6.0
    }

    #[test]
    fn a_line_in_the_middle_is_4_inches_wide_and_10_feet_long_with_30_feet_between() {
        let dash = made(Kind::Centre { county: true });
        let [from, to] = ends(&dash, 0, |_| true);
        assert!((to - from - 3.048).abs() < 0.01, "{from} {to}");
        assert!((paint_of(ends(&dash, 2, |_| true)) - 0.1016).abs() < 0.005);
        assert!((EVERY - DASH - 9.144).abs() < 0.01);

        let double = made(Kind::Double { county: false });
        let one = ends(&double, 2, |at| at[2] > 0.0);
        assert!((paint_of(one) - 0.1016).abs() < 0.005);
        // Between both is as much as a line.
        let middle = f32::midpoint(one[0], one[1]);
        assert!((2.0 * middle - 0.1016 - 0.1016).abs() < 0.01, "{middle}");
    }

    #[test]
    fn a_stop_line_is_4_feet_before_the_crossing_whose_lines_are_6_feet_apart() {
        let stop = made(Kind::Stop);
        assert!((paint_of(ends(&stop, 0, |_| true)) - 0.6096).abs() < 0.01);
        // It is in its own lane.
        assert!(ends(&stop, 2, |_| true)[0] > 0.0);
        let cross = made(Kind::Cross);
        let [first, second] = [-0.5, 1.2].map(|from| {
            let [low, high] = ends(&cross, 0, |at| (from..from + 1.7).contains(&at[0]));
            f32::midpoint(low, high)
        });
        let free = second - first - 0.3048;
        assert!((1.83..2.1).contains(&free), "{free}");
        let crossing_ends = second + 0.5 * BAR;
        assert!((BEFORE - crossing_ends - 1.2192).abs() < 0.01);
    }
}
