// SPDX-License-Identifier: GPL-3.0-only

//! The rule of each material. A rule is read from top to bottom: where things are, how high they are, and what colour
//! they have.

#![allow(
    clippy::too_many_lines,
    clippy::similar_names,
    reason = "a rule is one list of what lies on what, and its words are those of the trade: tile and tilt, hole and hold"
)]

mod boards;
mod cloth;
mod ground;
mod metal;
mod rock;
mod roofs;
mod things;
mod tiles;
mod walls;

use crate::Order;
use crate::grid::Tile;
use crate::kind::{INCH, Kind};
use crate::number::{Rgb, rgb};
use crate::surface::Surface;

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
    /// A seed for one use. Two uses in a material have two numbers. It can be any number up to the largest there is, so
    /// a rule adds to it with `wrapping_add`.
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
        Kind::Denim => cloth::woven(&task, cloth::DENIM),
        Kind::Cotton => cloth::woven(&task, cloth::COTTON),
        Kind::Wool => cloth::woven(&task, cloth::WOOL),
        Kind::Canvas => cloth::woven(&task, cloth::CANVAS),
        Kind::Leather => cloth::leather(&task),
        Kind::Rock => rock::rock(&task),
        Kind::CrackedMud => rock::mud(&task),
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

#[cfg(test)]
mod tests {
    use super::*;

    /// What gives 1 when it is multiplied with this odd number, in 32 bits.
    fn inverse(odd: u32) -> u32 {
        (0..5).fold(odd, |near, _| {
            near.wrapping_mul(2_u32.wrapping_sub(odd.wrapping_mul(near)))
        })
    }

    #[test]
    fn a_seed_can_be_any_number() {
        assert_eq!(inverse(61).wrapping_mul(61), 1);
        // Each of these orders gives one of its uses the largest seed there is, so what a rule adds goes around.
        for kind in Kind::ALL {
            for which in 1..=50 {
                let own = (u32::MAX - which * 1009).wrapping_mul(inverse(0x9e37));
                let seed = own.wrapping_sub(*kind as u32).wrapping_mul(inverse(61));
                surface(&Order::new(*kind).size(16).seed(seed));
            }
        }
    }

    #[test]
    fn a_box_with_round_corners_is_inside_at_its_middle_and_outside_beside_it() {
        let half = [1.0, 0.5];
        let round = 0.1;
        // The middle is as far inside as the nearer side allows.
        assert!((inside_box([0.0, 0.0], half, round) - 0.5).abs() < 1e-6);
        // Beside the box it is negative, and as negative as how far beside it is.
        assert!((inside_box([1.5, 0.0], half, round) + 0.5).abs() < 1e-6);
        assert!((inside_box([0.0, 1.0], half, round) + 0.5).abs() < 1e-6);
        // On a side, away from the corners, it is the distance to that side.
        assert!((inside_box([0.9, 0.0], half, round) - 0.1).abs() < 1e-6);
        assert!((inside_box([0.0, 0.4], half, round) - 0.1).abs() < 1e-6);
        // In a corner the round cuts the corner off: less inside than on the sides.
        let corner = inside_box([0.95, 0.45], half, round);
        assert!(corner > 0.0 && corner < 0.05, "{corner}");
        // The same place from the other side gives the same number.
        assert!((inside_box([-0.95, -0.45], half, round) - corner).abs() < 1e-6);
        // A place outside on both axes is outside by the rounded corner.
        assert!(inside_box([2.0, 2.0], half, round) < 0.0);
    }
}
