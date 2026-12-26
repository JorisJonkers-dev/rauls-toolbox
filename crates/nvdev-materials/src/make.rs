// SPDX-License-Identifier: GPL-3.0-only

//! The rule of each material.

use crate::Order;
mod boards;
mod ground;
mod metal;
mod roofs;
mod things;
mod tiles;
mod walls;

use crate::grid::{Spot, Tile};
use crate::kind::{INCH, Kind};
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
        // Two materials beside each other do not have their stains at the same places.
        seed: order.seed.wrapping_mul(61).wrapping_add(order.kind as u32),
    };
    match order.kind {
        Kind::PaintedBoards => boards::painted(&task),
        Kind::BareBoards => boards::bare(&task),
        Kind::NailedBoards => boards::nailed(&task),
        Kind::WoodenFloor => boards::floor(&task),
        Kind::Brick => walls::brick(&task),
        Kind::Stucco => walls::plaster(&task, true),
        Kind::Plaster => walls::plaster(&task, false),
        Kind::Wallpaper => walls::paper(&task),
        Kind::WallTiles => tiles::glazed(&task),
        Kind::CheckedFloor => tiles::checked(&task),
        Kind::CorrugatedMetal => roofs::corrugated(&task),
        Kind::Shingles => roofs::shingles(&task),
        Kind::Asphalt => ground::asphalt(&task),
        Kind::Slabs => ground::slabs(&task),
        Kind::Kerb => ground::kerb(&task),
        Kind::Concrete => ground::concrete(&task),
        Kind::Gravel => ground::gravel(&task),
        Kind::DryEarth => ground::earth(&task),
        Kind::Sand => ground::sand(&task),
        Kind::DoubleLine => ground::lines(&task, &[5.0 * INCH, 13.0 * INCH]),
        Kind::SingleLine => ground::lines(&task, &[9.0 * INCH]),
        Kind::CarPaint => metal::painted(&task, true),
        Kind::PaintedMetal => metal::painted(&task, false),
        Kind::Rust => metal::rusted(&task),
        Kind::Steel => metal::steel(&task),
        Kind::Galvanised => metal::galvanised(&task),
        Kind::PoleWood => things::pole(&task),
        Kind::Glass => things::glass(&task),
        Kind::Rubber => things::rubber(&task),
        Kind::FootDirt => things::foot_dirt(&task),
        Kind::RustRuns => things::from_above(&task, true),
        Kind::WaterRuns => things::from_above(&task, false),
        kind => plain(&task, kind),
    }
}

/// How far inside a box with round corners a place is, in metres: less than 0 beside it. The place is counted from the
/// middle of the box.
fn inside_box(place: [f32; 2], half: [f32; 2], round: f32) -> f32 {
    let [x, y] = [0, 1].map(|axis| half[axis] - place[axis].abs());
    let (a, b) = ((round - x).max(0.0), (round - y).max(0.0));
    if a > 0.0 && b > 0.0 {
        round - (a * a + b * b).sqrt()
    } else {
        x.min(y)
    }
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
