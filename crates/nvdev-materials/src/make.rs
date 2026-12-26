// SPDX-License-Identifier: GPL-3.0-only

//! The rule of each material.

use crate::Order;
use crate::grid::{Spot, Tile};
use crate::kind::Kind;
use crate::number::{Rgb, blend, lit, rgb};
use crate::surface::{Dot, Finish, Surface};

/// What every rule is given.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Task {
    pub(crate) tile: Tile,
    /// From 0 to 1.
    pub(crate) wear: f32,
    /// The colour of the paint, the cloth or the brick.
    pub(crate) colour: Rgb,
    seed: u32,
}

impl Task {
    /// A seed for one use. Two uses in a material have two numbers.
    pub(crate) fn seed(&self, which: u32) -> u32 {
        self.seed.wrapping_mul(0x9e37).wrapping_add(which * 1009)
    }
}

pub(crate) fn surface(order: &Order) -> Surface {
    let facts = order.kind.facts();
    let long = facts.shape[0].max(facts.shape[1]);
    let [wide, high] = facts
        .shape
        .map(|parts| (order.size * parts / long).max(4) as usize);
    let task = Task {
        tile: Tile {
            wide,
            high,
            metres: facts.metres,
        },
        wear: order.wear,
        colour: rgb(order.colour[0], order.colour[1], order.colour[2]),
        seed: order.seed,
    };
    plain(&task, order.kind)
}

/// Rough and stained in the right colour: what stands in for a material whose rule is not written yet.
fn plain(task: &Task, _kind: Kind) -> Surface {
    let size = task.tile.metres[0].min(task.tile.metres[1]) / 6.0;
    let rough = |spot: Spot| spot.cloud([size / 8.0; 2], 4, task.seed(1));
    Surface {
        height: task.tile.grid(|spot| 0.004 * rough(spot)),
        dots: task.tile.grid(|spot| {
            let stain = spot.part([size; 2], 5, task.seed(2)) * task.wear;
            let light = 1.0 + 0.2 * rough(spot);
            Dot::new(
                blend(lit(task.colour, light), rgb(92, 76, 58), 0.6 * stain),
                0.2,
            )
        }),
        finish: Finish::default(),
    }
}
