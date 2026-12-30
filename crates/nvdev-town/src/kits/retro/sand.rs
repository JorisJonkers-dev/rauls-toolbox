// SPDX-License-Identifier: GPL-3.0-only

//! The sand that the wind piled up against the bus that lies on its side. It is made for that place: a drift that knows the
//! ground below it runs out on it to nothing, where a plate of sand would stand above every hollow.

use super::look;
use super::place::FALLEN;
use crate::form::{Build, Flat, Point, WHITE, cloud, count, fade, quad};
use crate::kit::{Frame, Map, Name, Part, Piece, State, turned};
use crate::map::noise::smooth;

/// How far a drift goes to each side and to its front.
const REACH: Flat = [5.4, 3.1];
/// The net: from the front of the drift at the roof to the front of the one at the belly, and along the bus to both ends.
const NET: [[f32; 2]; 2] = [[-6.6, 4.6], [-7.4, 7.2]];

/// How much sand lies at a place beside the bus, from 0 to 1. Its wheels are at X 0 and its roof points to -X.
fn much([x, z]: Flat) -> f32 {
    // `out` counts from the line at which the drift is highest, away from the bus.
    let one = |out: f32, along: f32, seed: u32| {
        // Behind that line the sand goes on below the bus, and at both ends it runs out around the corner.
        let corner = 0.5 + 1.3 * smooth(along.abs(), 3.2, 4.8);
        let out = if out < 0.0 { corner * out } else { out };
        let [a, c] = [along / REACH[0], out / REACH[1]];
        let rough = 0.40 * (cloud([along, 0.0, out], 2.4, seed) - 0.5)
            + 0.12 * (cloud([along, 3.0, out], 0.8, seed + 1) - 0.5);
        (1.0 - (a * a + c * c).sqrt() - rough).clamp(0.0, 1.0)
    };
    let roof = one(-2.3 - x, z - 0.3, 5);
    let belly = one(x - 0.12, z + 0.4, 15);
    roof.max(0.72 * belly)
}

/// The height of the sand over the ground there, for the state in which it lies in the town: what stands on it counts from this.
pub(super) fn over(at: Flat) -> f32 {
    heap(much(at), TALL[1])
}

/// How high the most of it is, by its state.
const TALL: [f32; 4] = [0.42, 0.78, 0.95, 1.1];

fn heap(much: f32, tall: f32) -> f32 {
    tall * much * (0.2 + 0.8 * much)
}

/// The drifts on both sides of the bus, from the ground below its middle. A body of sand sinks into the ground where it ends,
/// and over that edge lies a film that gets thin, so that no edge is to be seen.
pub(super) fn drift(state: State) -> Piece {
    let name = Name::new("retro", "drift_9", state);
    let mut b = Build::new("drift_9", state);
    let map = Map::tamarisk();
    let ([middle, along], yaw) = FALLEN;
    let on = Frame::at(middle, 0.0, along).yaw(yaw);
    let below = map.height(middle, along);
    let ground = |[x, z]: Flat| {
        let [a, _, c] = turned([x, 0.0, z], on.yaw);
        map.height(middle + a, along + c) - below
    };
    let tall = b.by(TALL);
    let high = |at: Flat| ground(at) + heap(much(at), tall);
    let normal = |[x, z]: Flat| -> Point {
        let step = 0.12;
        let along = high([x + step, z]) - high([x - step, z]);
        let out = high([x, z + step]) - high([x, z - step]);
        [-along, 2.0 * step, -out]
    };
    let net = |cells: [usize; 2], lay: &mut dyn FnMut([Flat; 4])| {
        let place = |n: usize, m: usize| {
            let part = [count(n) / count(cells[0]), count(m) / count(cells[1])];
            [0, 1].map(|n| NET[n][0] + part[n] * (NET[n][1] - NET[n][0]))
        };
        for n in 0..cells[0] {
            for m in 0..cells[1] {
                let four = [
                    place(n, m),
                    place(n, m + 1),
                    place(n + 1, m + 1),
                    place(n + 1, m),
                ];
                if four.iter().any(|at| much(*at) > 0.0) {
                    lay(four);
                }
            }
        }
    };
    let draw = |part: &mut Part, four: [Flat; 4], lift: &dyn Fn(f32) -> f32| {
        let points = four.map(|at| [at[0], high(at) + lift(much(at)), at[1]]);
        // The ripples of the wind go across the bus, as those of the land do.
        quad(part, points, four.map(normal), four.map(|[x, z]| [z, x]));
    };
    b.on(look::sand(), WHITE, |part| {
        net([18, 24], &mut |four| {
            draw(part, four, &|much| -0.05 - 0.2 * smooth(much, 0.12, 0.0));
        });
    });
    // The film is there at the edge alone. Over the rest the body has the same picture.
    let solid = |much: f32| smooth(much, 0.0, 0.30) * (1.0 - smooth(much, 0.42, 0.62));
    b.film(look::sand(), |part| {
        net([24, 30], &mut |four| {
            let thick = four.map(|at| solid(much(at)));
            if thick.iter().any(|part| *part > 0.01) {
                draw(part, four, &|much| 0.02 - 0.045 * smooth(much, 0.36, 0.62));
                fade(part, thick);
            }
        });
    });
    b.into_piece(Piece::new(name))
}
