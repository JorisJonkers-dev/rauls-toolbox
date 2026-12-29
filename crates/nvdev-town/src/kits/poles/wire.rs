// SPDX-License-Identifier: GPL-3.0-only

//! Wires. They hang in the curve that a rope takes when it is nearly level, a parabola: its middle is lower than the straight
//! line by a part of the span.
//!
//! **How thick they are drawn.** A real wire of such a line is 8 to 16 mm thick, and the eye sees it against the sky far
//! away. A picture has points: at 1440 lines and 60 degrees a point is 0.8 mm wide for each metre of distance, and a wire
//! that is thinner than half a point comes and goes when somebody walks. So the near model has 2.2 times the true thickness,
//! 26 to 40 mm, which is half a point at 60 metres. The far one, from there on, has 84 mm: that is more than a point at 60
//! metres and half of one at 200. It is lighter, as a thin dark line is that fills a part of a point.

use super::shape::{Point, Tint, bend, between, metal, over, plus, rod, times};
use crate::kit::{Name, Part, Piece, State, Sway};

/// How far the middle of a wire hangs below the straight line, as a part of the span: the number of the plan.
pub(super) const SAG: f32 = 0.02;
/// How thick a wire is in the far model.
const FAR: f32 = 0.042;
/// How long a piece of a wire is at most.
const STEP: f32 = 4.2;

/// The tint of the far model, which is thicker than a wire and so lighter.
const LIGHTER: Tint = [150, 152, 156, 255];

/// What a wire is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Sort {
    /// Bare metal for the high voltage, or a rope of steel.
    Bare,
    /// For the houses, with cloth and tar around it.
    Covered,
    /// The thick cable for the telephones.
    Cable,
    /// Two wires around a third.
    Twisted,
}

impl Sort {
    /// The radius in the near model.
    const fn radius(self) -> f32 {
        match self {
            Self::Bare => 0.0130,
            Self::Covered => 0.0165,
            Self::Cable => 0.0200,
            Self::Twisted => 0.0140,
        }
    }

    const fn tint(self) -> Tint {
        match self {
            Self::Bare => [120, 116, 108, 255],
            Self::Covered | Self::Twisted => [64, 60, 56, 255],
            Self::Cable => [50, 48, 46, 255],
        }
    }
}

/// A wire between two points in the town.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Wire {
    pub(super) ends: [Point; 2],
    pub(super) sort: Sort,
    /// How much more than the plan says it hangs down: 1 is as the plan says.
    pub(super) slack: f32,
}

impl Wire {
    pub(super) const fn new(ends: [Point; 2], sort: Sort, slack: f32) -> Self {
        Self { ends, sort, slack }
    }

    /// How far its middle hangs below the straight line.
    pub(super) fn sag(&self) -> f32 {
        super::shape::long(super::shape::less(self.ends[1], self.ends[0])) * SAG * self.slack
    }

    /// The point at a part of the way from the first end to the second.
    pub(super) fn at(&self, part: f32) -> Point {
        let mut at = [0, 1, 2].map(|n| between(self.ends[0][n], self.ends[1][n], part));
        at[1] -= self.sag() * 4.0 * part * (1.0 - part);
        at
    }

    fn steps(&self) -> u16 {
        let span = super::shape::long(super::shape::less(self.ends[1], self.ends[0]));
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a small number"
        )]
        let steps = (span / STEP).ceil() as u16;
        steps.clamp(6, 12)
    }

    fn path(&self, steps: u16, origin: Point) -> Vec<Point> {
        let all = (0..=steps).map(|n| self.at(f32::from(n) / f32::from(steps)));
        all.map(|at| super::shape::less(at, origin)).collect()
    }

    fn near(&self, part: &mut Part, origin: Point) {
        let steps = self.steps();
        let path = self.path(steps, origin);
        rod(part, &path, self.sort.radius(), 3, self.sort.tint());
        if self.sort == Sort::Twisted {
            let mut way = super::shape::less(self.ends[1], self.ends[0]);
            way[1] = 0.0;
            let across = super::shape::unit(super::shape::cross(way, [0.0, 1.0, 0.0]));
            // The others go around it, on the axes across the wire and up. A loop is as long as a piece, longer than in
            // truth.
            let path: Vec<Point> = self
                .path(steps * 2, origin)
                .into_iter()
                .zip(0_u16..)
                .map(|(at, n)| {
                    let side = [[0.022, 0.0], [0.0, 0.024], [-0.022, 0.0], [0.0, -0.024]]
                        [usize::from(n % 4)];
                    plus(at, [across[0] * side[0], side[1], across[2] * side[0]])
                })
                .collect();
            rod(
                part,
                &path,
                self.sort.radius(),
                3,
                over(self.sort.tint(), 1.3),
            );
        }
    }
}

/// A piece of wires that hang between the same two things. Its origin is the middle of the first wire, so that the near
/// model is there for whoever stands at one of its ends.
pub(super) fn piece(name: Name, wires: &[Wire]) -> (Piece, Point) {
    let origin = wires[0].at(0.5);
    let mut near = metal(State::Worn);
    let mut far = metal(State::Worn);
    for wire in wires {
        wire.near(&mut near, origin);
        rod(&mut far, &wire.path(5, origin), FAR, 3, LIGHTER);
    }
    let ends = wires[0].ends.map(|end| super::shape::less(end, origin));
    let piece = Piece {
        near: vec![near],
        far: vec![far],
        sways: Some(Sway::Line { ends }),
        ..Piece::new(name)
    };
    (piece, origin)
}

/// Wires that broke and hang from their points. The first comes down to the ground and lies there, and each further one ends
/// above it. Metal keeps the bend that it had on its reel, so each ends in a curl. It goes on
/// the way `lies`, and the curls are on the side `aside`.
pub(super) fn loose(
    name: Name,
    from: &[Point],
    ground: f32,
    [lies, side]: [Point; 2],
    sort: Sort,
) -> (Piece, Point) {
    let origin = from[0];
    let mut near = metal(State::Worn);
    for (at, n) in from.iter().zip(0_u8..) {
        let high = at[1] - ground;
        let along = |far: f32, up: f32, aside: f32| {
            let there = plus(times(lies, far), times(side, aside));
            super::shape::less([at[0] + there[0], ground + up, at[2] + there[2]], origin)
        };
        let mut path = vec![
            along(0.0, high, 0.0),
            along(0.16, high * 0.95, 0.06),
            along(0.62, high * 0.70, 0.24),
        ];
        if n == 0 {
            path.extend([
                along(0.86, high * 0.36, 0.20),
                along(1.12, high * 0.10, 0.08),
                along(1.75, 0.03, 0.10),
                along(2.70, 0.02, 0.62),
                along(3.30, 0.03, 1.40),
                along(2.80, 0.10, 1.95),
                along(2.15, 0.22, 1.55),
                along(2.35, 0.34, 0.95),
                along(2.85, 0.30, 0.85),
            ]);
        } else {
            let low = high * 0.52;
            path.extend([
                along(0.74, low, 0.20),
                along(0.92, low - 0.32, 0.10),
                along(1.24, low - 0.40, 0.14),
                along(1.42, low - 0.12, 0.28),
                along(1.22, low + 0.12, 0.38),
                along(1.02, low - 0.06, 0.36),
            ]);
        }
        rod(&mut near, &bend(&path, 2), sort.radius(), 3, sort.tint());
    }
    let mut far = metal(State::Worn);
    let foot = super::shape::less(
        [origin[0] + lies[0] * 1.1, ground, origin[2] + lies[2] * 1.1],
        origin,
    );
    let half = plus(times(foot, 0.4), times(lies, 0.4));
    rod(&mut far, &[[0.0; 3], half, foot], FAR * 0.8, 3, LIGHTER);
    let piece = Piece {
        near: vec![near],
        far: vec![far],
        sways: Some(Sway::Hangs { from: [0.0; 3] }),
        ..Piece::new(name)
    };
    (piece, origin)
}
