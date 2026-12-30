// SPDX-License-Identifier: GPL-3.0-only

//! A value for each pixel of a tile, and what one works out from the values around it. The tile goes on on the other
//! side, everywhere: what leaves it on the right comes in on the left.
//!
//! Each row is worked out alone, so the bytes do not depend on how many cores there are.

use rayon::prelude::*;

/// Below this many pixels one thread does it alone: on macOS and Windows it costs more to hand out a piece than to do it.
const SMALL: usize = 1024;
/// The size of a tile, in pixels and in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Tile {
    pub(crate) wide: usize,
    pub(crate) high: usize,
    /// How much it covers, across and down.
    pub(crate) metres: [f32; 2],
}

/// The middle of a pixel, or a place beside it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Spot {
    /// The number of the pixel.
    pub(crate) pixel: usize,
    /// Metres from the left.
    pub(crate) x: f32,
    /// Metres from the top.
    pub(crate) y: f32,
    /// How much the tile covers, across and down.
    pub(crate) tile: [f32; 2],
}

impl Spot {
    /// The place so many metres to the right and down.
    pub(crate) fn moved(self, right: f32, down: f32) -> Self {
        Self {
            x: self.x + right,
            y: self.y + down,
            ..self
        }
    }

    /// The same place, where down is across: for what lies along the other way.
    pub(crate) fn turned(self) -> Self {
        Self {
            x: self.y,
            y: self.x,
            tile: [self.tile[1], self.tile[0]],
            ..self
        }
    }
}

impl Tile {
    /// The size of a pixel in metres, across and down.
    pub(crate) fn pixel(self) -> [f32; 2] {
        [
            self.metres[0] / self.wide as f32,
            self.metres[1] / self.high as f32,
        ]
    }

    /// The size of a pixel in metres, where one number is enough.
    pub(crate) fn fine(self) -> f32 {
        let [across, down] = self.pixel();
        across.max(down)
    }

    /// What a rule says for each pixel.
    pub(crate) fn grid<T: Send>(self, rule: impl Fn(Spot) -> T + Sync) -> Grid<T> {
        let [across, down] = self.pixel();
        let spot = |pixel: usize| Spot {
            pixel,
            x: ((pixel % self.wide) as f32 + 0.5) * across,
            y: ((pixel / self.wide) as f32 + 0.5) * down,
            tile: self.metres,
        };
        let count = self.wide * self.high;
        if count < SMALL {
            return Grid {
                tile: self,
                values: (0..count).map(|pixel| rule(spot(pixel))).collect(),
            };
        }
        let values = (0..count).into_par_iter().with_min_len(self.wide);
        Grid {
            tile: self,
            values: values.map(|pixel| rule(spot(pixel))).collect(),
        }
    }
}

/// A value for each pixel, row by row from the top.
#[derive(Debug, Clone)]
pub(crate) struct Grid<T> {
    pub(crate) tile: Tile,
    pub(crate) values: Vec<T>,
}

impl<T: Copy + Send + Sync> Grid<T> {
    pub(crate) fn at(&self, spot: Spot) -> T {
        self.values[spot.pixel]
    }

    /// The value so many pixels to the right and down.
    pub(crate) fn beside(&self, pixel: usize, right: isize, down: isize) -> T {
        let Tile { wide, high, .. } = self.tile;
        let x = (pixel % wide).cast_signed() + right;
        let y = (pixel / wide).cast_signed() + down;
        let x = x.rem_euclid(wide.cast_signed()).cast_unsigned();
        let y = y.rem_euclid(high.cast_signed()).cast_unsigned();
        self.values[y * wide + x]
    }

    pub(crate) fn map<U: Send>(&self, rule: impl Fn(T) -> U + Sync) -> Grid<U> {
        Grid {
            tile: self.tile,
            values: self.values.par_iter().map(|value| rule(*value)).collect(),
        }
    }
}

impl Grid<f32> {
    /// The value at a place between the pixels, from the four around it.
    pub(crate) fn look(&self, spot: Spot) -> f32 {
        let Tile { wide, high, .. } = self.tile;
        let [across, down] = self.tile.pixel();
        let (x, y) = (spot.x / across - 0.5, spot.y / down - 0.5);
        let (left, top) = (x.floor(), y.floor());
        let (right, below) = (x - left, y - top);
        let wrap = |at: f32, size: usize| (at as isize).rem_euclid(size.cast_signed()) as usize;
        let (x, y) = (wrap(left, wide), wrap(top, high));
        let (next, under) = ((x + 1) % wide, (y + 1) % high);
        let between = |row: usize| {
            let from = self.values[row * wide + x];
            from + (self.values[row * wide + next] - from) * right
        };
        between(y) * (1.0 - below) + between(under) * below
    }

    /// The mean of what is around each pixel, near things more than far ones. It is what three plain means after each
    /// other give, which is close to the curve of Gauss with half of this reach.
    pub(crate) fn blur(&self, reach: f32) -> Self {
        let [across, down] = self.tile.pixel();
        self.blur_apart([reach / across, reach / down])
    }

    fn blur_apart(&self, [across, down]: [f32; 2]) -> Self {
        let once = smear(&self.values, self.tile.wide, across);
        let turned = turn(&once, self.tile.wide);
        let twice = smear(&turned, self.tile.high, down);
        Self {
            tile: self.tile,
            values: turn(&twice, self.tile.high),
        }
    }

    /// How much lower a pixel is than what is around it: more than 0 in corners and gaps, less than 0 on edges.
    pub(crate) fn hollow(&self, reach: f32) -> Self {
        let around = self.blur(reach);
        self.tile.grid(|spot| around.at(spot) - self.at(spot))
    }

    /// The way up to the right and down, in metres for each metre.
    pub(crate) fn slope(&self, pixel: usize) -> [f32; 2] {
        let [across, down] = self.tile.pixel();
        let at = |right, below| self.beside(pixel, right, below);
        // The filter of Sobel: the row or column itself counts twice.
        let right =
            at(1, -1) + 2.0 * at(1, 0) + at(1, 1) - at(-1, -1) - 2.0 * at(-1, 0) - at(-1, 1);
        let below =
            at(-1, 1) + 2.0 * at(0, 1) + at(1, 1) - at(-1, -1) - 2.0 * at(0, -1) - at(1, -1);
        [right / (8.0 * across), below / (8.0 * down)]
    }

    /// What runs down from where something is: each pixel has the largest of its own value and of the one above, which
    /// got weaker. `length` says after how many metres about a third is left.
    pub(crate) fn runs(&self, length: impl Fn(usize) -> f32) -> Self {
        let Tile { wide, high, .. } = self.tile;
        let down = self.tile.pixel()[1];
        let keep: Vec<f32> = (0..wide)
            .map(|x| 1.0 / (1.0 + down / length(x).max(down)))
            .collect();
        let mut values = self.values.clone();
        let mut above = vec![0.0_f32; wide];
        // Twice around: what leaves at the lower edge comes in at the upper one.
        for row in (0..high).chain(0..high) {
            let row = &mut values[row * wide..(row + 1) * wide];
            for ((value, above), keep) in row.iter_mut().zip(&mut above).zip(&keep) {
                *above = value.max(*above * keep);
                *value = *above;
            }
        }
        Self {
            tile: self.tile,
            values,
        }
    }

    /// The mean of all, and how far the values are from it, as the root of the mean square.
    pub(crate) fn spread(&self) -> (f32, f32) {
        let count = self.values.len() as f64;
        let mean = self.values.iter().map(|v| f64::from(*v)).sum::<f64>() / count;
        let square = self.values.iter().map(|v| {
            let far = f64::from(*v) - mean;
            far * far
        });
        (mean as f32, (square.sum::<f64>() / count).sqrt() as f32)
    }
}

/// Three plain means along each row, whose reach together is about this many pixels.
fn smear(values: &[f32], wide: usize, reach: f32) -> Vec<f32> {
    let half = ((reach / 3.0).round() as usize).min((wide - 1) / 2);
    let mut out = values.to_vec();
    if half == 0 {
        return out;
    }
    let part = 1.0 / (2 * half + 1) as f32;
    let work = move |row: &mut [f32]| {
        let mut from = vec![0.0; wide];
        for _ in 0..3 {
            from.copy_from_slice(row);
            let mut sum: f32 =
                from[..=half].iter().sum::<f32>() + from[wide - half..].iter().sum::<f32>();
            for (x, value) in row.iter_mut().enumerate() {
                *value = sum * part;
                sum += from[(x + half + 1) % wide] - from[(x + wide - half) % wide];
            }
        }
    };
    if out.len() < SMALL {
        out.chunks_mut(wide).for_each(work);
    } else {
        out.par_chunks_mut(wide).for_each(work);
    }
    out
}

/// Rows become columns.
fn turn(values: &[f32], wide: usize) -> Vec<f32> {
    let high = values.len() / wide;
    let mut out = vec![0.0; values.len()];
    if out.len() < SMALL {
        for x in 0..wide {
            for y in 0..high {
                out[x * high + y] = values[y * wide + x];
            }
        }
        return out;
    }
    out.par_chunks_mut(high)
        .enumerate()
        .for_each(|(x, column)| {
            for (y, value) in column.iter_mut().enumerate() {
                *value = values[y * wide + x];
            }
        });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const TILE: Tile = Tile {
        wide: 32,
        high: 16,
        metres: [2.0, 1.0],
    };

    fn one_dot() -> Grid<f32> {
        TILE.grid(|spot| f32::from(spot.pixel == 0))
    }

    #[test]
    fn a_blur_goes_over_the_edge_and_keeps_the_sum() {
        let blurred = one_dot().blur(0.2);
        let sum: f32 = blurred.values.iter().sum();
        assert!((sum - 1.0).abs() < 1e-4, "{sum}");
        assert!((blurred.beside(0, -1, 0) - blurred.beside(0, 1, 0)).abs() < 1e-6);
        assert!(blurred.beside(0, 0, -1) > 0.01);
        assert!(one_dot().hollow(0.2).values[0] < -0.5);
    }

    #[test]
    fn what_runs_down_gets_weaker_and_comes_in_again_above() {
        let one = TILE.grid(|spot| f32::from(spot.pixel == 14 * 32));
        let runs = one.runs(|_| 0.5);
        let down = |rows| runs.beside(14 * 32, 0, rows);
        assert!(down(0) > down(1) && down(1) > down(2) && down(3) > 0.5);
        assert!(runs.beside(14 * 32, 1, 1).abs() < f32::EPSILON);
    }

    #[test]
    fn a_slope_is_in_metres() {
        let hill = TILE.grid(|spot| 0.25 * spot.x - 0.5 * spot.y);
        let [right, down] = hill.slope(5 * 32 + 10);
        assert!((right - 0.25).abs() < 1e-3 && (down + 0.5).abs() < 1e-3);
    }

    #[test]
    fn a_place_between_two_pixels_has_the_mean_of_them() {
        let grid = TILE.grid(|spot| (spot.pixel % 32) as f32);
        let spot = |x: f32| Spot {
            pixel: 0,
            x,
            y: 0.5,
            tile: TILE.metres,
        };
        assert!((grid.look(spot(0.125)) - 1.5).abs() < 1e-4);
        // Between the last pixel and the first one.
        assert!((grid.look(spot(2.0)) - 15.5).abs() < 1e-4);
    }
}
