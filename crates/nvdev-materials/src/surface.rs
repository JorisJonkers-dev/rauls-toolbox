// SPDX-License-Identifier: GPL-3.0-only

//! From what a material is made of to its pictures. A material says how high each spot is, in metres. The bumps and the
//! shade in the corners follow from that, so they always fit the colours.

use nvdata_dds::Image;

use crate::Pictures;
use crate::grid::{Grid, Tile};
use crate::kind::Kind;
use crate::number::{Rgb, light_of, lit, smooth};

/// What one spot of a material is like.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Dot {
    pub(crate) colour: Rgb,
    /// How strongly it shines, from 0 to 1.
    pub(crate) shine: f32,
    /// How much of what is behind it hides, from 0 to 1.
    pub(crate) hides: f32,
}

impl Dot {
    /// A spot that nothing is seen through.
    pub(crate) fn new(colour: Rgb, shine: f32) -> Self {
        Self {
            colour,
            shine,
            hides: 1.0,
        }
    }
}

/// A material before it becomes pictures.
#[derive(Debug)]
pub(crate) struct Surface {
    /// Metres above the lowest spot.
    pub(crate) height: Grid<f32>,
    pub(crate) dots: Grid<Dot>,
    pub(crate) finish: Finish,
}

/// How the pictures are made from it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Finish {
    /// How much steeper than real the bumps are drawn. A lamp is seldom low enough to show what an eye would feel.
    pub(crate) bumps: f32,
    /// How dark corners and gaps are, from 0 to 1.
    pub(crate) shade: f32,
    /// How much of the large light and dark patches goes away, from 0 to 1. They show how often a tile is there.
    pub(crate) level: f32,
}

impl Default for Finish {
    fn default() -> Self {
        Self {
            bumps: 1.3,
            shade: 0.7,
            level: 0.6,
        }
    }
}

/// How much less light gets to a spot, because what is around it is higher. From three distances: a gap of the size of a
/// pixel or two, a joint, and a fold.
fn shade(height: &Grid<f32>) -> Grid<f32> {
    let pixel = height.tile.fine();
    let reaches = [4.0, 12.0, 36.0].map(|pixels| pixels * pixel);
    let hollows = reaches.map(|reach| height.hollow(reach));
    height.tile.grid(|spot| {
        let parts = [0, 1, 2].map(|n| {
            // How steep the way out is.
            let up = hollows[n].at(spot).max(0.0) / reaches[n];
            smooth(up, 0.0, 0.42) * [0.5, 0.45, 0.35][n]
        });
        parts.iter().fold(1.0, |light, part| light * (1.0 - part))
    })
}

/// Keeps the large patches of light and dark small. Gives what each spot is multiplied with.
fn level(dots: &Grid<Dot>, tile: Tile, strength: f32) -> Grid<f32> {
    let light = dots.map(|dot| light_of(dot.colour));
    let small = tile.metres[0].min(tile.metres[1]);
    let [near, wide] = [0.11, 0.32].map(|part| light.blur(part * small));
    let (mean, _) = light.spread();
    let away = |light: f32, part: f32| {
        1.0 + part * strength * (mean / light.max(0.02) - 1.0).clamp(-0.6, 0.9)
    };
    tile.grid(|spot| {
        away(wide.at(spot), 1.0) * away(near.at(spot) / wide.at(spot).max(0.02) * mean, 0.6)
    })
}

impl Surface {
    pub(crate) fn pictures(&self, kind: Kind) -> Pictures {
        let (tile, finish) = (self.height.tile, self.finish);
        let shade = shade(&self.height);
        let level = level(&self.dots, tile, finish.level);
        let colour = tile.grid(|spot| {
            let dot = self.dots.at(spot);
            let light = level.at(spot) * (1.0 - finish.shade * (1.0 - shade.at(spot)));
            let [red, green, blue] = lit(dot.colour, light).map(byte);
            [red, green, blue, byte(dot.hides)]
        });
        let bumps = tile.grid(|spot| {
            let [right, down] = self.height.slope(spot.pixel).map(|up| up * finish.bumps);
            let part = 1.0 / (1.0 + right * right + down * down).sqrt();
            // Red is the way to the right in the picture and green the way down in it, as claim C18 of
            // specs/nif/surfaces.md has it for a texture whose rows go down.
            let way = [-right * part, -down * part, part].map(|part| byte(0.5 + 0.5 * part));
            let shine = self.dots.at(spot).shine * (0.4 + 0.6 * shade.at(spot));
            [way[0], way[1], way[2], byte(shine)]
        });
        Pictures {
            kind,
            colour: image(tile, &colour.values),
            bumps: image(tile, &bumps.values),
        }
    }
}

fn image(tile: Tile, pixels: &[[u8; 4]]) -> Image {
    let [wide, high] = [tile.wide, tile.high].map(|side| side as u32);
    Image::new(wide, high, pixels.as_flattened().to_vec())
        .expect("a tile is not larger than a file can be")
}

fn byte(part: f32) -> u8 {
    (part.clamp(0.0, 1.0) * 255.0).round() as u8
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::number::bell;

    const TILE: Tile = Tile {
        wide: 64,
        high: 64,
        metres: [0.5, 0.5],
    };

    fn made(height: Grid<f32>) -> Pictures {
        let dots = TILE.grid(|_| Dot::new([0.5; 3], 0.5));
        let finish = Finish::default();
        let surface = Surface {
            height,
            dots,
            finish,
        };
        surface.pictures(Kind::Concrete)
    }

    #[test]
    fn a_flat_surface_points_out_of_the_picture() {
        let pictures = made(TILE.grid(|_| 0.1));
        let bumps = pictures.bumps.pixel(9, 9).unwrap();
        assert!(bumps[0].abs_diff(128) < 2 && bumps[1].abs_diff(128) < 2);
        assert_eq!(bumps[2..], [255, 128]);
        assert_eq!(pictures.colour.pixel(9, 9), Some([128, 128, 128, 255]));
    }

    #[test]
    fn a_ridge_looks_away_from_its_middle_and_a_groove_is_dark() {
        // A ridge that runs down at a quarter, and a groove at three quarters.
        let ridge = |x: f32| bell(x, 0.125, 0.04) - bell(x, 0.375, 0.04);
        let pictures = made(TILE.grid(|spot| 0.02 * ridge(spot.x)));
        let red = |x| pictures.bumps.pixel(x, 30).unwrap()[0];
        assert!(red(13) < 100 && red(18) > 156);
        let light = |x| pictures.colour.pixel(x, 30).unwrap()[0];
        assert!(light(48) < light(16));
        // The same ridge across the picture: above it green points up, and below it down.
        let pictures = made(TILE.grid(|spot| 0.02 * ridge(spot.y)));
        let green = |y| pictures.bumps.pixel(30, y).unwrap()[1];
        assert!(green(13) < 100 && green(18) > 156);
    }
}
