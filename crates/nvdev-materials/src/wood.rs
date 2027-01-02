// SPDX-License-Identifier: GPL-3.0-only

//! Wood. A board is cut out of a tree whose rings are nearly round, so the lines on its face are where the cut meets the
//! rings: straight at the side, and long arches in the middle. Knots push the lines aside.

use crate::grid::Spot;
use crate::number::{Rgb, bell, blend, chance, mix, rgb, smooth};

/// Which board, and where on it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Cut {
    /// The place, whose x goes along the board.
    pub(crate) spot: Spot,
    /// How far from the middle of the board, in metres.
    pub(crate) across: f32,
    /// How wide the board is.
    pub(crate) width: f32,
    /// Another number for each board.
    pub(crate) board: u32,
    /// How many knots it may have, from 0 to 1.
    pub(crate) knots: f32,
    /// The size of a pixel in metres: lines that are finer fade.
    pub(crate) pixel: f32,
}

/// A spot of a board.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Wood {
    /// How dark and hard the line of a ring is, from 0 to 1.
    pub(crate) ring: f32,
    /// Fine lines along the board, from about -1 to 1.
    pub(crate) fibre: f32,
    /// A crack along the board, from 0 to 1.
    pub(crate) split: f32,
    /// 1 in a knot.
    pub(crate) knot: f32,
}

impl Cut {
    fn dice(&self, which: i32) -> f32 {
        chance(which, 11, self.board)
    }

    /// What the board looks like here. `dry` says how much of it is split, from 0 to 1.
    pub(crate) fn wood(&self, dry: f32) -> Wood {
        let (spot, seed) = (self.spot, self.board);
        // How far the middle of the tree is from the cut. It changes along the board, because no tree is straight.
        let aside = self.across - (self.dice(1) - 0.5) * 1.3 * self.width;
        let deep = mix(0.004, 0.075, self.dice(2))
            + 0.030 * spot.noise([0.9, 9.0], seed)
            + 0.008 * spot.noise([0.28, 0.08], seed.wrapping_add(1));
        let from_middle = (aside * aside + deep * deep).sqrt();
        let ring = mix(0.0032, 0.0065, self.dice(3));
        let mut turn = from_middle / ring + 0.35 * spot.noise([0.35, 0.02], seed.wrapping_add(2));
        let mut knot = 0.0;
        // Up to three knots on what is to be seen of a board.
        for number in 0..3 {
            if self.dice(10 + number) >= 0.5 * self.knots {
                continue;
            }
            let size = mix(0.006, 0.019, self.dice(20 + number));
            let x = self.dice(30 + number) * spot.tile[0];
            let beside = spot.x - x;
            let beside = beside - (beside / spot.tile[0]).round() * spot.tile[0];
            let up = self.across - (self.dice(40 + number) - 0.5) * 0.7 * self.width;
            // No knot is round, and the wood around it flows further along the board.
            let dent = 1.0
                + 0.30 * spot.noise([0.03, 0.02], seed.wrapping_add(8 + number.cast_unsigned()));
            let far = (beside * beside * 0.55 + up * up).sqrt() * dent;
            let near = smooth(far, 3.8 * size, 0.9 * size);
            turn += near * near * 1.3 * size / ring;
            let inside = smooth(far, 1.04 * size, 0.92 * size);
            turn = mix(turn, far / f32::max(0.0024, 4.0 * self.pixel), inside);
            // Dark at its border, lighter inside, and split.
            let border = bell(far, 0.96 * size, 0.30 * size);
            knot = f32::max(knot, (0.55 * inside + 0.45 * border).min(1.0));
        }
        let part = turn - turn.floor();
        // How many rings a pixel covers. Where it is more than a third of one, they become one tone.
        let per_metre = (aside.abs() / from_middle.max(1e-4) / ring).max(0.1 / ring);
        let clear = smooth(per_metre * self.pixel, 0.55, 0.22);
        let line = smooth(part, 0.30, 0.88) * smooth(part, 1.0, 0.94);
        let fine = |size: f32| size.max(1.1 * self.pixel);
        let fibre = 0.45 * spot.noise([0.22, fine(0.0022)], seed.wrapping_add(3))
            + 0.75 * spot.noise([0.045, fine(0.0008)], seed.wrapping_add(4))
            + 0.35 * spot.noise([0.5, fine(0.007)], seed.wrapping_add(5));
        let way = (spot.noise([0.60, 0.022], seed.wrapping_add(6))
            + 0.12 * spot.noise([0.05, 0.006], seed.wrapping_add(9)))
        .abs();
        let place = spot.noise([0.36, 0.030], seed.wrapping_add(7));
        // A split is as wide as a pixel at least, and widest in its middle.
        let wide =
            0.030 + 0.055 * smooth(place, 0.75 - 0.8 * dry, 1.2 - 0.8 * dry) + 14.0 * self.pixel;
        let split =
            smooth(way, wide, 0.35 * wide) * smooth(place, 0.75 - 0.8 * dry, 0.95 - 0.8 * dry);
        Wood {
            ring: mix(0.40, line, clear),
            fibre,
            split: split * (1.0 - knot),
            knot,
        }
    }
}

impl Wood {
    /// The colour of a board: fresh and brown at 0, and grey from sun and rain at 1.
    pub(crate) fn colour(self, grey: f32, tone: f32) -> Rgb {
        let light = blend(rgb(170, 138, 101), rgb(158, 150, 138), grey);
        let dark = blend(rgb(112, 78, 49), rgb(94, 86, 76), grey);
        let part = 0.55 * self.ring + 0.42 * self.fibre + 0.30 * (tone - 0.5);
        let plain = blend(light, dark, part + 0.08);
        let knot = blend(
            plain,
            blend(rgb(74, 45, 27), rgb(66, 55, 45), grey),
            0.75 * self.knot,
        );
        blend(knot, rgb(34, 27, 21), 0.88 * self.split)
    }

    /// How much higher the hard lines stand where the soft wood between them is washed out, in metres.
    pub(crate) fn height(self, grey: f32) -> f32 {
        grey * (0.0005 * self.ring + 0.00025 * self.fibre + 0.0006 * self.knot)
            - 0.0022 * self.split
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::{Spot, Tile};

    #[test]
    fn wood_is_never_no_number_and_stays_in_its_ranges() {
        let tile = Tile {
            wide: 16,
            high: 16,
            metres: [0.4, 0.4],
        };
        let [across, down] = tile.pixel();
        for pixel in 0..16 * 16 {
            let spot = Spot {
                pixel,
                x: ((pixel % 16) as f32 + 0.5) * across,
                y: ((pixel / 16) as f32 + 0.5) * down,
                tile: tile.metres,
            };
            for across in [-0.08, -0.04, 0.0, 0.04, 0.08] {
                for board in 0..64 {
                    let cut = Cut {
                        spot,
                        across,
                        width: 0.1,
                        board,
                        knots: 1.0,
                        pixel: tile.fine(),
                    };
                    for dry in [0.0, 0.5, 1.0] {
                        let wood = cut.wood(dry);
                        assert!(
                            wood.ring.is_finite() && (0.0..=1.0).contains(&wood.ring),
                            "ring {} at pixel {pixel} across {across} board {board} dry {dry}",
                            wood.ring
                        );
                        assert!(
                            wood.fibre.is_finite() && wood.fibre.abs() <= 2.0,
                            "fibre {} at pixel {pixel} across {across} board {board} dry {dry}",
                            wood.fibre
                        );
                        assert!(
                            wood.split.is_finite() && (0.0..=1.0).contains(&wood.split),
                            "split {} at pixel {pixel} across {across} board {board} dry {dry}",
                            wood.split
                        );
                        assert!(
                            wood.knot.is_finite() && (0.0..=1.0).contains(&wood.knot),
                            "knot {} at pixel {pixel} across {across} board {board} dry {dry}",
                            wood.knot
                        );
                    }
                }
            }
        }
    }
}
