// SPDX-License-Identifier: GPL-3.0-only

//! Lines that are drawn: cracks that wander and branch, scratches and threads. The result says for each pixel how far
//! the nearest line is.

use crate::grid::{Grid, Tile};
use crate::number::{Dice, mix};

/// How a crack goes.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Way {
    /// Its length in metres.
    pub(crate) length: f32,
    /// The length of a straight piece.
    pub(crate) step: f32,
    /// How much each piece turns away from the one before, from 0 on.
    pub(crate) bend: f32,
    /// How much each piece turns back to where the crack goes, from 0 to 1.
    pub(crate) back: f32,
    /// How wide it is where it begins, in metres.
    pub(crate) width: f32,
    /// How far it jumps to a side on the way, as a part of a piece: a third in stone, and nothing in wood or glass.
    pub(crate) jag: f32,
    /// How often a piece has a branch, from 0 to 1.
    pub(crate) branch: f32,
}

/// The lines of a tile.
#[derive(Debug)]
pub(crate) struct Lines {
    tile: Tile,
    /// So far from a line something is still written down, in metres.
    reach: f32,
    far: Vec<f32>,
}

impl Lines {
    pub(crate) fn new(tile: Tile, reach: f32) -> Self {
        Self {
            tile,
            reach,
            far: vec![reach; tile.wide * tile.high],
        }
    }

    /// How far the edge of the nearest line is, in metres: less than 0 in a line, and `reach` at most.
    pub(crate) fn far(self) -> Grid<f32> {
        Grid {
            tile: self.tile,
            values: self.far,
        }
    }

    /// A straight line from one place to another, whose width goes from the first number to the second.
    pub(crate) fn straight(&mut self, from: [f32; 2], to: [f32; 2], width: [f32; 2]) {
        let pixel = self.tile.pixel();
        let sides = [self.tile.wide, self.tile.high];
        let reach = self.reach + width[0].max(width[1]);
        let range = [0, 1].map(|axis| {
            let first = ((from[axis].min(to[axis]) - reach) / pixel[axis]).floor() as isize;
            let last = ((from[axis].max(to[axis]) + reach) / pixel[axis]).ceil() as isize;
            first..=last.min(first + sides[axis].cast_signed() - 1)
        });
        let way = [to[0] - from[0], to[1] - from[1]];
        let square = (way[0] * way[0] + way[1] * way[1]).max(1e-12);
        for row in range[1].clone() {
            let y = (row as f32 + 0.5) * pixel[1] - from[1];
            let below = row.rem_euclid(sides[1].cast_signed()).cast_unsigned() * sides[0];
            for column in range[0].clone() {
                let x = (column as f32 + 0.5) * pixel[0] - from[0];
                let along = ((x * way[0] + y * way[1]) / square).clamp(0.0, 1.0);
                let (x, y) = (x - along * way[0], y - along * way[1]);
                let far = (x * x + y * y).sqrt() - 0.5 * mix(width[0], width[1], along);
                let at = below + column.rem_euclid(sides[0].cast_signed()).cast_unsigned();
                self.far[at] = self.far[at].min(far);
            }
        }
    }

    /// A crack from a place on, into a direction. It gets thinner to its end.
    pub(crate) fn crack(&mut self, from: [f32; 2], towards: [f32; 2], way: &Way, dice: &mut Dice) {
        let ahead = unit(towards);
        let (mut at, mut heading) = (from, ahead);
        let count = (way.length / way.step).ceil().max(1.0);
        let mut width = way.width;
        for number in 0..count as u32 {
            let part = (number as f32 + 1.0) / count;
            let aside = way.bend * dice.between(-1.0, 1.0);
            heading = unit([
                mix(heading[0], ahead[0], way.back) - aside * heading[1],
                mix(heading[1], ahead[1], way.back) + aside * heading[0],
            ]);
            let step = way.step * dice.between(0.5, 1.5);
            let next = [at[0] + heading[0] * step, at[1] + heading[1] * step];
            let end = way.width * (1.0 - part * part) * dice.between(0.6, 1.25);
            // It breaks to one side and back on the way, for it goes from grain to grain.
            let out = way.jag * step * dice.between(-1.0, 1.0);
            let half = [
                at[0] + 0.5 * (next[0] - at[0]) - out * heading[1],
                at[1] + 0.5 * (next[1] - at[1]) + out * heading[0],
            ];
            let between = (width + 0.5 * (end - width)) * dice.between(0.6, 1.2);
            self.straight(at, half, [width, between]);
            self.straight(half, next, [between, end]);
            (at, width) = (next, end);
            if dice.part() < way.branch {
                let side = if dice.part() < 0.5 { -1.0 } else { 1.0 } * dice.between(0.5, 1.4);
                let to = [
                    heading[0] - side * heading[1],
                    heading[1] + side * heading[0],
                ];
                let smaller = Way {
                    length: way.length * (1.0 - part) * dice.between(0.3, 0.8),
                    width: end * 0.7,
                    branch: way.branch * 0.5,
                    ..*way
                };
                if smaller.length > 2.0 * way.step {
                    self.crack(at, to, &smaller, dice);
                }
            }
        }
    }
}

fn unit([x, y]: [f32; 2]) -> [f32; 2] {
    let length = (x * x + y * y).sqrt().max(1e-9);
    [x / length, y / length]
}

#[cfg(test)]
mod tests {
    use super::*;

    const TILE: Tile = Tile {
        wide: 64,
        high: 64,
        metres: [1.0, 1.0],
    };

    #[test]
    fn a_line_over_the_edge_goes_on_on_the_other_side() {
        let mut lines = Lines::new(TILE, 0.1);
        lines.straight([0.9, 0.5], [1.1, 0.5], [0.02, 0.02]);
        let far = lines.far();
        let row = 32 * 64;
        assert!(far.values[row] < 0.0 && far.values[row + 63] < 0.0);
        assert!((far.values[row + 30] - 0.1).abs() < 1e-6);
        assert!(far.values[row + 64 * 3] > 0.02);
    }

    #[test]
    fn a_crack_is_as_long_as_asked_and_the_same_each_time() {
        let way = Way {
            length: 0.6,
            step: 0.02,
            bend: 0.3,
            back: 0.2,
            width: 0.01,
            jag: 0.3,
            branch: 0.1,
        };
        let draw = || {
            let mut lines = Lines::new(TILE, 0.02);
            lines.crack([0.2, 0.2], [1.0, 0.3], &way, &mut Dice::new(4));
            lines.far().values
        };
        assert_eq!(draw(), draw());
        assert!(draw().iter().filter(|far| **far < 0.01).count() > 40);
    }
}
