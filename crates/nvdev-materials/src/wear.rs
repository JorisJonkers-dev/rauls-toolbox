// SPDX-License-Identifier: GPL-3.0-only

//! What time does to a surface: paint that comes off, rust that runs down, dirt that stays in corners.

use crate::grid::{Grid, Spot, Tile};
use crate::number::{Rgb, bell, blend, rgb, smooth};

/// Dirt that stuck: earth and soot.
pub(crate) const DIRT: Rgb = rgb(79, 66, 51);
/// Dust of the desert, that lies loose.
pub(crate) const DUST: Rgb = rgb(176, 152, 121);

/// The colour of rust: 0 is old and nearly black, 1 is fresh and orange.
pub(crate) fn rust(fresh: f32) -> Rgb {
    let old = blend(rgb(52, 32, 24), rgb(104, 56, 32), smooth(fresh, 0.0, 0.5));
    blend(old, rgb(172, 98, 46), smooth(fresh, 0.45, 1.0))
}

/// Paint, or something else that comes off.
#[derive(Debug)]
pub(crate) struct Peel {
    /// How much of a spot is bare, from 0 to 1.
    pub(crate) bare: Grid<f32>,
    /// 1 where the paint ends, just inside it: there it stands up and is light. It fades away inwards.
    pub(crate) lip: Grid<f32>,
    /// 1 beside the paint on the bare side, where it throws a shadow and dirt stays.
    pub(crate) under: Grid<f32>,
}

impl Grid<f32> {
    /// The number that so large a part of all values is below, from 0 to 1.
    pub(crate) fn value_at(&self, part: f32) -> f32 {
        let mut values = self.values.clone();
        let last = values.len() - 1;
        let at = ((part * last as f32) as usize).min(last);
        *values.select_nth_unstable_by(at, f32::total_cmp).1
    }

    /// The paint comes off where these numbers are small, from so large a part of the surface.
    pub(crate) fn peel(&self, part: f32) -> Peel {
        let border = self.value_at(part);
        // How fast the numbers change says how wide the edge of a pixel is.
        let soft = self.tile.grid(|spot| {
            let around = [(1, 0), (-1, 0), (0, 1), (0, -1)];
            let here = self.at(spot);
            let far = |(x, y)| (self.beside(spot.pixel, x, y) - here).abs();
            around.into_iter().map(far).fold(1e-5, f32::max)
        });
        let bare = self
            .tile
            .grid(|spot| (0.5 + (border - self.at(spot)) / soft.at(spot)).clamp(0.0, 1.0));
        let pixel = self.tile.fine();
        let around = bare.blur((6.0 * pixel).max(0.004));
        Peel {
            lip: self
                .tile
                .grid(|spot| (1.0 - bare.at(spot)) * smooth(around.at(spot), 0.05, 0.45)),
            under: self
                .tile
                .grid(|spot| bare.at(spot) * smooth(around.at(spot), 0.95, 0.5)),
            bare,
        }
    }
}

/// What runs down from spots: narrow tongues that begin where `from` is more than 0, wander a little, and have streaks in
/// them. About a third of it is left after `length` metres.
pub(crate) fn runs(from: &Grid<f32>, length: f32, seed: u32) -> Grid<f32> {
    let tile = from.tile;
    let row = |x: usize, wide: f32, seed: u32| {
        let spot = Spot {
            pixel: x,
            x: (x as f32 + 0.5) * tile.pixel()[0],
            y: 0.0,
            tile: tile.metres,
        };
        spot.noise([wide, tile.metres[1]], seed)
    };
    // Some columns let the water go further than others.
    let far = |x: usize| {
        let part = 0.5 + 0.7 * row(x, 0.006, seed) + 0.5 * row(x, 0.03, seed.wrapping_add(1));
        length * part.clamp(0.06, 1.6)
    };
    let down = from.runs(far);
    tile.grid(|spot| {
        let aside = 0.006 * spot.noise([0.04, 0.12], seed.wrapping_add(2))
            + 0.002 * spot.noise([0.01, 0.04], seed.wrapping_add(3));
        let thin = 0.72 + 0.45 * spot.cloud([0.004, 0.25], 2, seed.wrapping_add(4));
        (down.look(spot.moved(aside, 0.0)) * thin).clamp(0.0, 1.0)
    })
}

/// Dirt that stays where it is lower than around, and in large patches. 0.0 to 1.0, more with more wear.
pub(crate) fn dirt(height: &Grid<f32>, wear: f32, seed: u32) -> Grid<f32> {
    let tile: Tile = height.tile;
    let near = height.hollow(0.012_f32.max(5.0 * tile.fine()));
    let wide = height.hollow(0.06_f32.max(12.0 * tile.fine()));
    let size = 0.22 * tile.metres[0].min(tile.metres[1]);
    tile.grid(|spot| {
        let deep =
            smooth(near.at(spot), 0.0002, 0.004) + 0.8 * smooth(wide.at(spot), 0.0005, 0.012);
        // Hands, water and wind left it in patches that are streaked, with grains in them.
        let patch = spot.pushed(0.2 * size, size, 3, seed.wrapping_add(5)).part(
            [0.7 * size, size],
            7,
            seed,
        );
        let fine = spot.cloud([0.022, 0.030], 5, seed.wrapping_add(9));
        let much = deep * (0.35 + 0.9 * patch) + 0.8 * smooth(patch + 0.10 * fine, 0.50, 1.0);
        (much * (0.25 + 0.9 * wear)).clamp(0.0, 1.0)
    })
}

/// Where water stood: how wet a spot was, and the dark rim that the water left when it dried. `from` says how much of the
/// surface is dry: 0 is about a half, and 0.5 nearly all.
pub(crate) fn stain(spot: Spot, size: f32, from: f32, seed: u32) -> (f32, f32) {
    let edge =
        spot.cloud([size; 2], 6, seed) + 0.03 * spot.cloud([0.008; 2], 2, seed.wrapping_add(40));
    let wet = smooth(edge, from, from + 0.045);
    // Inside there are rims of other times, weaker than the last one.
    let rim = bell(edge, from + 0.035, 0.045) + 0.4 * bell(edge, from + 0.17, 0.035);
    (wet, rim.min(1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TILE: Tile = Tile {
        wide: 64,
        high: 64,
        metres: [0.5, 0.5],
    };

    #[test]
    fn as_much_paint_comes_off_as_asked() {
        let hold = TILE.grid(|spot| spot.cloud([0.1; 2], 3, 4));
        let peel = hold.peel(0.3);
        let (bare, _) = peel.bare.spread();
        assert!((bare - 0.3).abs() < 0.05, "{bare}");
        // A lip is on the paint, and its shadow beside it.
        let both = |pixel: usize| peel.lip.values[pixel] * peel.under.values[pixel];
        assert!((0..64 * 64).all(|pixel| both(pixel) < 0.3));
        assert!(peel.lip.spread().0 > 0.01 && peel.under.spread().0 > 0.01);
    }

    #[test]
    fn rust_runs_down_and_not_up() {
        let from = TILE
            .grid(|spot| f32::from((30..34).contains(&(spot.pixel % 64)) && spot.pixel / 64 == 10));
        let runs = runs(&from, 0.1, 1);
        let row = |y: usize| runs.values[y * 64..(y + 1) * 64].iter().sum::<f32>();
        assert!(row(14) > 0.3 && row(5) < 0.1 * row(14));
        assert!(row(14) > row(40));
    }

    #[test]
    fn dirt_stays_in_a_groove() {
        let groove = TILE.grid(|spot| {
            if (0.2..0.23).contains(&spot.x) {
                0.0
            } else {
                0.01
            }
        });
        let dirt = dirt(&groove, 0.5, 1);
        assert!(dirt.values[32 * 64 + 27] > dirt.values[32 * 64 + 50] + 0.2);
    }
}
