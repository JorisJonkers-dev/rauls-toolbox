// SPDX-License-Identifier: GPL-3.0-only

//! Glazed tiles on a wall, and floor tiles in two colours.

use super::{Task, inside_box};
use crate::grid::{Grid, Tile};
use crate::kind::INCH;
use crate::line::Lines;
use crate::number::{Dice, bits, blend, chance, faded, lit, mix, rgb, smooth};
use crate::surface::{Dot, Finish, Surface};
use crate::wear::{DIRT, DUST, dirt, stain};

/// Which tile a spot is on, how far inside it, and where on it.
type Place = (u32, [i32; 2], f32, [f32; 2]);

/// Square tiles of a size with joints between them.
fn squares(task: &Task, size: f32, joint: f32) -> Grid<Place> {
    let count = task
        .tile
        .metres
        .map(|metres| (metres / size).round() as i32);
    task.tile.grid(|spot| {
        let at = [spot.x / size, spot.y / size].map(f32::floor);
        let number = [0, 1].map(|axis| (at[axis] as i32).rem_euclid(count[axis]));
        let id = bits(number[0], number[1], task.seed(1));
        let turned = 0.006 * (chance(1, 1, id) - 0.5);
        let [x, y] = [
            (spot.x / size - at[0] - 0.5) * size,
            (spot.y / size - at[1] - 0.5) * size,
        ];
        let place = [x + turned * y, y - turned * x];
        // Pieces broke off the corners and the edges of some.
        let rough = spot.cloud([0.022; 2], 4, task.seed(2)) + 0.5 * (chance(2, 1, id) - 0.5);
        let broken = 0.012 * smooth(rough, 0.85 - 0.45 * task.wear, 1.4 - 0.45 * task.wear);
        let half = 0.5 * (size - joint);
        (
            id,
            number,
            inside_box(place, [half; 2], 0.003) - broken,
            place,
        )
    })
}

/// A line through some of the tiles, from one side to another one.
fn broken(tile: Tile, tiles: &Grid<Place>, size: f32, part: f32, seed: u32) -> Grid<f32> {
    let mut lines = Lines::new(tile, 0.004);
    let mut dice = Dice::new(seed);
    let count = (tile.metres[0] * tile.metres[1] / (size * size) * part).round() as u32;
    for _ in 0..count {
        let corner = [0, 1].map(|axis| (dice.part() * tile.metres[axis] / size).floor() * size);
        let (a, b) = (dice.between(0.1, 0.9), dice.between(0.1, 0.9));
        let middle = [dice.between(0.35, 0.65), dice.between(0.35, 0.65)];
        let ends = if dice.part() < 0.5 {
            [[a, 0.0], [b, 1.0]]
        } else {
            [[0.0, a], [b, 1.0]]
        };
        let real = |place: [f32; 2]| [corner[0] + place[0] * size, corner[1] + place[1] * size];
        for end in ends {
            lines.straight(real(end), real(middle), [0.0007; 2]);
        }
        if dice.part() < 0.4 {
            lines.straight(real([1.0, dice.part()]), real(middle), [0.0006; 2]);
        }
    }
    let far = lines.far();
    tile.grid(|spot| {
        if tiles.at(spot).2 > 0.0 {
            far.at(spot)
        } else {
            0.004
        }
    })
}

/// Glazed tiles of a bathroom or a kitchen.
pub(crate) fn glazed(task: &Task) -> Surface {
    const SIZE: f32 = 4.25 * INCH;
    let (tile, wear, pixel) = (task.tile, task.wear, task.tile.fine());
    let tiles = squares(task, SIZE, 0.0026);
    let lines = broken(tile, &tiles, SIZE, 0.02 + 0.13 * wear, task.seed(3));
    // Tiles fall off beside each other, where the wall is wet.
    let gone = tile.grid(|spot| {
        let (id, ..) = tiles.at(spot);
        chance(3, 1, id) < 0.11 * wear * wear + 0.004 * wear
    });
    let height = tile.grid(|spot| {
        let (id, _, inside, [x, y]) = tiles.at(spot);
        let lean = 0.010 * ((chance(4, 1, id) - 0.5) * x + (chance(5, 1, id) - 0.5) * y);
        let pillow = 0.0011 * smooth(inside, 0.0, 0.006);
        let glaze = 0.00012 * spot.cloud([0.05; 2], 2, task.seed(4));
        let face = 0.0065 + lean + pillow + glaze
            - 0.0008 * smooth(lines.at(spot), 0.5 * pixel, -0.3 * pixel);
        let grout = 0.0050 - 0.0020 * wear * spot.part([0.15; 2], 4, task.seed(5));
        let bed = 0.0010 * spot.cloud([0.012; 2], 4, task.seed(6))
            + 0.0006 * spot.cloud([0.009, 0.05], 3, task.seed(7));
        if gone.at(spot) {
            bed + 0.0035 * smooth(inside, 0.002, -0.001)
        } else {
            mix(grout, face, smooth(inside, -0.0004, 0.0008))
        }
    });
    let dirty = dirt(&height, wear, task.seed(8));
    let dots = tile.grid(|spot| {
        let (id, _, inside, _) = tiles.at(spot);
        let on = smooth(inside, -0.0003, 0.0006);
        let own = lit(task.colour, 0.94 + 0.11 * chance(6, 1, id));
        // Fine cracks in the glaze, which took up dirt.
        let old = smooth(
            chance(7, 1, id) + 0.5 * spot.cloud([0.12; 2], 3, task.seed(9)),
            1.0 - 0.7 * wear,
            1.3 - 0.7 * wear,
        );
        let craze =
            spot.pushed(0.002, 0.012, 2, task.seed(10))
                .cell([0.013; 2], 1.0, task.seed(11));
        let own = blend(
            own,
            rgb(96, 84, 66),
            0.30 * old * smooth(craze.edge, 0.55 * pixel, 0.0),
        );
        let own = blend(own, rgb(182, 166, 128), 0.22 * old);
        // The edge of a break is raw clay.
        let clay = rgb(196, 176, 148);
        let raw =
            smooth(inside, 0.0022, 0.0004) * smooth(spot.noise([0.02; 2], task.seed(12)), 0.2, 0.5);
        let own = blend(own, clay, 0.8 * raw * wear);
        let own = blend(
            own,
            rgb(48, 40, 32),
            0.82 * smooth(lines.at(spot), 0.6 * pixel, -0.2 * pixel),
        );
        let sand = 1.0 + 0.10 * spot.cloud([0.004; 2], 2, task.seed(13));
        let black = spot.part([0.16; 2], 5, task.seed(14));
        let grout = lit(
            blend(
                rgb(190, 182, 164),
                rgb(74, 64, 52),
                (0.3 + 0.9 * wear) * black,
            ),
            sand,
        );
        let own = blend(grout, own, on);
        let bed = lit(
            rgb(156, 151, 140),
            sand * (0.86 + 0.24 * spot.part([0.05; 2], 4, task.seed(15))),
        );
        let own = if gone.at(spot) { bed } else { own };
        // Water left lime and rust in runs.
        let run = spot.cloud([0.045, 0.9], 4, task.seed(16))
            + 0.5 * spot.cloud([0.5; 2], 3, task.seed(17));
        let own = blend(
            own,
            rgb(140, 116, 80),
            0.42 * wear * smooth(run, 0.18, 0.95),
        );
        let dirty = dirty.at(spot);
        let own = blend(own, DIRT, 0.62 * dirty);
        let shine = if gone.at(spot) {
            0.03
        } else {
            mix(0.05, 0.86, on)
        };
        Dot::new(
            own,
            shine * (1.0 - 0.75 * dirty) * (1.0 - 0.5 * wear * smooth(run, 0.18, 0.95)),
        )
    });
    Surface {
        height,
        dots,
        finish: Finish::default(),
    }
}

/// Floor tiles of nine inches, one light and one in the colour that was asked for.
pub(crate) fn checked(task: &Task) -> Surface {
    const SIZE: f32 = 9.0 * INCH;
    let (tile, wear, pixel) = (task.tile, task.wear, task.tile.fine());
    let tiles = squares(task, SIZE, 0.0008);
    let lines = broken(tile, &tiles, SIZE, 0.05 + 0.45 * wear, task.seed(3));
    let gone = tile.grid(|spot| {
        let (id, ..) = tiles.at(spot);
        let lost = chance(3, 1, id) < 0.09 * wear * wear;
        // Of some only a piece is gone, along the break.
        let piece = chance(4, 1, id) < 0.10 * wear && spot.cloud([0.2; 2], 4, task.seed(4)) > 0.18;
        f32::from(lost || piece)
    });
    let walked = tile.grid(|spot| spot.cloud([0.9; 2], 6, task.seed(5)));
    let height = tile.grid(|spot| {
        let (id, _, inside, [x, y]) = tiles.at(spot);
        // The corners of old tiles curl up.
        let corner = (x * x + y * y) / (SIZE * SIZE);
        let curl = 0.0032 * wear * chance(5, 1, id) * corner;
        let worn = 0.0004 * smooth(walked.at(spot), 0.0, 0.7)
            + 0.00012 * spot.cloud([0.03; 2], 3, task.seed(6));
        let gap = smooth(inside, 0.8 * pixel, -0.2 * pixel).max(smooth(
            lines.at(spot),
            0.5 * pixel,
            -0.3 * pixel,
        ));
        let face = 0.0032 + curl - worn - 0.0022 * gap;
        let glue = 0.0004 + 0.0004 * spot.cloud([0.006, 0.05], 3, task.seed(7));
        mix(face, glue, gone.at(spot))
    });
    let edges = gone.hollow(0.010);
    let dirty = dirt(&height, wear, task.seed(8));
    let mut scratches = Lines::new(tile, 0.002);
    let mut dice = Dice::new(task.seed(9));
    for _ in 0..(60.0 + 200.0 * wear) as u32 {
        let from = [dice.part() * tile.metres[0], dice.part() * tile.metres[1]];
        let to = [
            from[0] + dice.between(-0.12, 0.12),
            from[1] + dice.between(-0.12, 0.12),
        ];
        scratches.straight(from, to, [dice.between(0.0002, 0.001), 0.0]);
    }
    let scratched = scratches.far();
    let dots = tile.grid(|spot| {
        let (id, number, inside, _) = tiles.at(spot);
        let light = (number[0] + number[1]) % 2 == 0;
        let own = if light {
            rgb(206, 196, 168)
        } else {
            task.colour
        };
        // Streaks of other colours were rolled into them, along one way and then the other.
        let along = if (chance(6, 1, id) * 2.0) < 1.0 {
            spot
        } else {
            spot.turned()
        };
        let along = along.pushed(0.006, 0.05, 3, id);
        let streak = along.cloud([0.10, 0.008], 5, id.wrapping_add(5))
            + 0.35 * along.noise([0.12, 0.05], id.wrapping_add(6));
        let vein = if light {
            rgb(150, 132, 104)
        } else {
            rgb(222, 196, 170)
        };
        let own = blend(own, vein, 0.42 * smooth(streak, 0.20, 0.85));
        let own = blend(own, lit(own, 0.76), 0.5 * smooth(streak, -0.2, -0.8));
        let own = lit(own, 0.93 + 0.13 * chance(7, 1, id));
        let worn = smooth(
            walked.at(spot) + 0.12 * spot.cloud([0.02; 2], 3, task.seed(10)),
            0.35 - 0.7 * wear,
            1.0 - 0.6 * wear,
        );
        let own = blend(own, faded(lit(own, 0.88), 0.5), worn);
        let own = blend(own, rgb(140, 126, 104), 0.36 * worn);
        let scratch = smooth(scratched.at(spot), 0.0006, -0.0001);
        let own = blend(
            own,
            if light {
                rgb(120, 104, 82)
            } else {
                rgb(206, 180, 156)
            },
            0.30 * scratch,
        );
        let gap = smooth(inside, 0.9 * pixel, -0.1 * pixel).max(smooth(
            lines.at(spot),
            0.6 * pixel,
            -0.2 * pixel,
        ));
        let own = blend(own, rgb(40, 33, 27), 0.80 * gap);
        // Black glue on the boards below.
        let glue = blend(
            rgb(44, 38, 33),
            rgb(112, 96, 76),
            smooth(spot.cloud([0.03, 0.10], 5, task.seed(11)), 0.0, 0.8),
        );
        let own = blend(
            own,
            lit(glue, 1.0 - 0.4 * smooth(edges.at(spot), -0.05, -0.4)),
            gone.at(spot),
        );
        let (wet, rim) = stain(spot, 0.4, 0.60 - 0.35 * wear, task.seed(12));
        let own = blend(own, rgb(72, 58, 42), 0.22 * wet + 0.22 * rim);
        let dirty = dirty.at(spot);
        let own = blend(own, DIRT, 0.55 * dirty);
        let dusty = 0.62 * wear * smooth(spot.cloud([0.5; 2], 7, task.seed(13)), -0.6, 0.9);
        let own = blend(own, DUST, dusty);
        let shine = mix(0.66, 0.16, worn)
            * (1.0 - gone.at(spot))
            * (1.0 - 0.7 * dirty)
            * (1.0 - 1.4 * dusty);
        Dot::new(own, shine * (1.0 - 0.5 * scratch) + 0.02)
    });
    Surface {
        height,
        dots,
        finish: Finish::default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::Tile;
    use crate::number::rgb;

    fn task(wide: usize, high: usize, metres: [f32; 2]) -> Task {
        Task {
            tile: Tile { wide, high, metres },
            wear: 0.5,
            colour: rgb(200, 200, 200),
            seed: 1,
        }
    }

    #[test]
    fn a_tile_has_an_inside_that_reaches_from_side_to_side() {
        let size = 4.0 * INCH;
        let joint = 0.002;
        // Four tiles across and four down.
        let task = task(64, 64, [4.0 * size, 4.0 * size]);
        let tiles = squares(&task, size, joint);
        let half = 0.5 * (size - joint);
        let mut min_x = f32::INFINITY;
        let mut max_x = f32::NEG_INFINITY;
        let mut min_y = f32::INFINITY;
        let mut max_y = f32::NEG_INFINITY;
        let mut min_inside = f32::INFINITY;
        let mut max_inside = f32::NEG_INFINITY;
        for &(id, number, inside, place) in &tiles.values {
            let _ = (id, number);
            min_x = min_x.min(place[0]);
            max_x = max_x.max(place[0]);
            min_y = min_y.min(place[1]);
            max_y = max_y.max(place[1]);
            min_inside = min_inside.min(inside);
            max_inside = max_inside.max(inside);
        }
        // The place within a tile reaches nearly to its sides, both ways.
        assert!(
            min_x < -0.8 * half,
            "min_x {min_x} does not reach the left side"
        );
        assert!(
            max_x > 0.8 * half,
            "max_x {max_x} does not reach the right side"
        );
        assert!(min_y < -0.8 * half, "min_y {min_y} does not reach the top");
        assert!(
            max_y > 0.8 * half,
            "max_y {max_y} does not reach the bottom"
        );
        // At the sides the inside is negative, in the middle it is positive.
        assert!(min_inside < 0.0, "no edge: min inside {min_inside}");
        assert!(
            max_inside > 0.5 * half,
            "no middle: max inside {max_inside}"
        );
    }
}
