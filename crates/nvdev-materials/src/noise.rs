// SPDX-License-Identifier: GPL-3.0-only

//! Noise that goes on on the other side of a tile. A size is that of one bump in metres, across and down; it is changed a
//! little so that a whole number of them fits.
//!
//! The first kind has a slope at each point of a grid, as Ken Perlin described it ("Improving Noise", 2002). The second
//! has a point in each square of a grid, as Steven Worley did ("A Cellular Texture Basis Function", 1996).

use crate::grid::Spot;
use crate::number::{bits, chance, part_of, smooth};

/// Directions around a circle, for the slopes.
const WAYS: [[f32; 2]; 16] = {
    const A: f32 = 0.923_879_5;
    const B: f32 = 0.382_683_43;
    const C: f32 = std::f32::consts::FRAC_1_SQRT_2;
    [
        [1.0, 0.0],
        [A, B],
        [C, C],
        [B, A],
        [0.0, 1.0],
        [-B, A],
        [-C, C],
        [-A, B],
        [-1.0, 0.0],
        [-A, -B],
        [-C, -C],
        [-B, -A],
        [0.0, -1.0],
        [B, -A],
        [C, -C],
        [A, -B],
    ]
};

/// What a place in a pattern of cells is like.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Cell {
    /// How far the border to the next cell is, in metres.
    pub(crate) edge: f32,
    /// How far the middle of the cell is to the right and down, in metres.
    pub(crate) middle: [f32; 2],
    /// Which cell it is.
    pub(crate) id: u32,
}

impl Cell {
    /// A number from 0 to 1 that belongs to the cell. Another `which` gives another one.
    pub(crate) fn chance(self, which: u32) -> f32 {
        chance(self.id.cast_signed(), 3, which)
    }
}

/// How many bumps of a size go around a tile.
fn count(tile: f32, size: f32) -> i32 {
    ((tile / size).round() as i32).max(1)
}

fn split(at: f32) -> (i32, f32) {
    let whole = at as i32 - i32::from(at < 0.0);
    (whole, at - whole as f32)
}

fn wrap(at: i32, count: i32) -> i32 {
    if (0..count).contains(&at) {
        at
    } else {
        at.rem_euclid(count)
    }
}

impl Spot {
    /// Smooth hills and valleys from about -1 to 1.
    pub(crate) fn noise(self, size: [f32; 2], seed: u32) -> f32 {
        let [wide, high] = [0, 1].map(|axis| count(self.tile[axis], size[axis]));
        let (x, right) = split(self.x / self.tile[0] * wide as f32);
        let (y, down) = split(self.y / self.tile[1] * high as f32);
        let (x, y) = (wrap(x, wide), wrap(y, high));
        let (next, below) = (wrap(x + 1, wide), wrap(y + 1, high));
        let at = |x: i32, y: i32, right: f32, down: f32| {
            let [a, b] = WAYS[(bits(x, y, seed) >> 28) as usize];
            a * right + b * down
        };
        let ease = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
        let (across, along) = (ease(right), ease(down));
        let above = at(x, y, right, down);
        let above = above + (at(next, y, right - 1.0, down) - above) * across;
        let under = at(x, below, right, down - 1.0);
        let under = under + (at(next, below, right - 1.0, down - 1.0) - under) * across;
        (above + (under - above) * along) * 1.5
    }

    /// Coarse noise with finer and weaker noise on it, `steps` times, from about -1 to 1.
    pub(crate) fn cloud(self, size: [f32; 2], steps: u32, seed: u32) -> f32 {
        let (mut sum, mut all, mut strength, mut size) = (0.0, 0.0, 1.0, size);
        for step in 0..steps {
            sum += strength * self.noise(size, seed.wrapping_add(101 * step));
            all += strength;
            strength *= 0.5;
            size = size.map(|size| size * 0.5);
        }
        // The steps do not have their hills at one place, so the sum is less than the sum of the strengths.
        sum / all * 1.35
    }

    /// The same from 0 to 1, for a part.
    pub(crate) fn part(self, size: [f32; 2], steps: u32, seed: u32) -> f32 {
        (0.5 + 0.5 * self.cloud(size, steps, seed)).clamp(0.0, 1.0)
    }

    /// Chance for each square of this size, with hard borders: sand and salt.
    pub(crate) fn grain(self, size: f32, seed: u32) -> f32 {
        let [wide, high] = self.tile.map(|tile| count(tile, size));
        let (x, _) = split(self.x / self.tile[0] * wide as f32);
        let (y, _) = split(self.y / self.tile[1] * high as f32);
        chance(wrap(x, wide), wrap(y, high), seed)
    }

    /// The place, pushed about by noise of this size, so many metres at most.
    pub(crate) fn pushed(self, by: f32, size: f32, steps: u32, seed: u32) -> Self {
        let right = self.cloud([size; 2], steps, seed);
        let down = self.cloud([size; 2], steps, seed.wrapping_add(57));
        self.moved(by * right, by * down)
    }

    /// Cells beside each other, about so large. `loose` is from 0 for a grid to 1 for no order.
    pub(crate) fn cell(self, size: [f32; 2], loose: f32, seed: u32) -> Cell {
        let counts = [0, 1].map(|axis| count(self.tile[axis], size[axis]));
        let size = [0, 1].map(|axis| self.tile[axis] / counts[axis] as f32);
        let (x, right) = split(self.x / size[0]);
        let (y, down) = split(self.y / size[1]);
        let far = |to: [f32; 2]| to[0] * to[0] + to[1] * to[1];
        let (mut first, mut second, mut id) = ([9e9_f32; 2], [9e9_f32; 2], 0);
        for below in -1..=1 {
            for beside in -1..=1 {
                let (at, to) = (wrap(x + beside, counts[0]), wrap(y + below, counts[1]));
                let here = bits(at, to, seed);
                let other = here.wrapping_mul(0x9e37_79b1);
                let [a, b] =
                    [here, other ^ (other >> 13)].map(|bits| 0.5 + loose * (part_of(bits) - 0.5));
                let way = [
                    (beside as f32 + a - right) * size[0],
                    (below as f32 + b - down) * size[1],
                ];
                if far(way) < far(first) {
                    (second, first, id) = (first, way, here);
                } else if far(way) < far(second) {
                    second = way;
                }
            }
        }
        // The border is where both middles are equally far.
        let apart = far([second[0] - first[0], second[1] - first[1]]).sqrt();
        Cell {
            edge: (far(second) - far(first)) / (2.0 * apart),
            middle: first,
            id,
        }
    }

    /// Lines that branch: 1 on the ridges of the noise, and 0 from `width` on, as a part of its height.
    pub(crate) fn veins(self, size: [f32; 2], width: f32, seed: u32) -> f32 {
        1.0 - smooth(self.cloud(size, 3, seed).abs(), 0.0, width)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spot(x: f32, y: f32) -> Spot {
        Spot {
            pixel: 0,
            x,
            y,
            tile: [2.0, 1.0],
        }
    }

    #[test]
    fn everything_goes_on_on_the_other_side() {
        for step in 0..40_u8 {
            let along = f32::from(step) / 20.0;
            let pairs = [
                (spot(along, 0.0), spot(along, 1.0)),
                (spot(0.0, along / 2.0), spot(2.0, along / 2.0)),
                (spot(along, -0.25), spot(along, 0.75)),
            ];
            for (one, other) in pairs {
                let same = |a: f32, b: f32| assert!((a - b).abs() < 2e-3, "{a} {b}");
                same(one.noise([0.3, 0.1], 1), other.noise([0.3, 0.1], 1));
                same(one.cloud([0.5; 2], 4, 2), other.cloud([0.5; 2], 4, 2));
                let [a, b] = [one, other].map(|spot| spot.cell([0.2; 2], 1.0, 3));
                same(a.edge, b.edge);
            }
        }
    }

    #[test]
    fn noise_uses_its_room() {
        let all = (0..4000_u16).map(|n| {
            let at = f32::from(n) * 0.137;
            spot(at, at * 0.713).cloud([0.2; 2], 3, 9)
        });
        let (low, high) = all.fold((0.0_f32, 0.0_f32), |(a, b), v| (a.min(v), b.max(v)));
        assert!(
            (-1.3..-0.6).contains(&low) && (0.6..1.3).contains(&high),
            "{low} {high}"
        );
    }

    #[test]
    fn the_border_of_a_cell_is_between_two() {
        let cells = (0..200_u8).map(|n| spot(f32::from(n) * 0.01, 0.4).cell([0.25; 2], 1.0, 3));
        let cells: Vec<Cell> = cells.collect();
        for pair in cells.windows(2) {
            if pair[0].id != pair[1].id {
                assert!(pair[0].edge < 0.011 && pair[1].edge < 0.011, "{pair:?}");
            }
        }
        assert!(cells.iter().any(|cell| cell.edge > 0.05));
    }
}
