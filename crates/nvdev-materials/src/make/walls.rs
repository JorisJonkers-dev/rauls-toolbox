// SPDX-License-Identifier: GPL-3.0-only

//! Brick, rough and smooth plaster, and paper on a wall.

use super::{Task, inside_box};
use crate::grid::{Grid, Spot, Tile};
use crate::kind::INCH;
use crate::line::{Lines, Way};
use crate::number::{Dice, Rgb, bell, bits, blend, chance, faded, lit, mix, rgb, smooth, wave};
use crate::surface::{Dot, Finish, Surface};
use crate::wear::{DIRT, DUST, dirt, stain};
use crate::wood::{Cut, Wood};

/// A wall of bricks in a running bond.
pub(crate) fn brick(task: &Task) -> Surface {
    const LONG: f32 = 8.0 * INCH;
    const HIGH: f32 = 8.0 / 3.0 * INCH;
    const JOINT: f32 = 0.375 * INCH;
    let (tile, wear) = (task.tile, task.wear);
    let count = [LONG, HIGH].map(f32::recip);
    let count = [0, 1].map(|axis| (tile.metres[axis] * count[axis]).round() as i32);
    // Each spot: which brick, how far inside it, and where on it.
    let bricks = tile.grid(|spot| {
        let row = (spot.y / HIGH).floor();
        let x = spot.x / LONG + 0.5 * f32::from((row as i32).rem_euclid(2) == 1);
        let column = x.floor();
        let id = bits(
            (column as i32).rem_euclid(count[0]),
            (row as i32).rem_euclid(count[1]),
            task.seed(1),
        );
        let shift = |which| 0.0022 * (chance(which, 1, id) - 0.5);
        let right = (x - column - 0.5) * LONG + shift(1);
        let down = (spot.y / HIGH - row - 0.5) * HIGH
            + shift(2)
            + 0.012 * (chance(3, 1, id) - 0.5) * right;
        let half = [0.5 * (LONG - JOINT), 0.5 * (HIGH - JOINT)];
        let rough = 0.0011 * spot.cloud([0.018; 2], 3, task.seed(2));
        // Corners break off first.
        let broken = 0.010
            * smooth(
                spot.cloud([0.05; 2], 4, task.seed(3)),
                0.62 - 0.35 * wear,
                1.1,
            );
        let inside = inside_box([right, down], half, 0.004) + rough - broken;
        (id, inside, [right, down])
    });
    // The face of some bricks came off with the frost.
    let spalled = tile.grid(|spot| {
        let (id, inside, _) = bricks.at(spot);
        let weak = chance(4, 1, id) + 0.42 * spot.cloud([0.07; 2], 5, task.seed(4));
        smooth(weak, 1.18 - 0.42 * wear, 1.22 - 0.42 * wear) * smooth(inside, 0.0, 0.004)
    });
    let washed = tile.grid(|spot| spot.part([0.35; 2], 5, task.seed(5)));
    let height = tile.grid(|spot| {
        let (id, inside, [right, down]) = bricks.at(spot);
        let on = smooth(inside, -0.0006, 0.0022);
        let pits = smooth(spot.noise([0.007; 2], task.seed(6)), 0.55, 0.9) * 0.0011;
        // Lines of the wire that cut the clay.
        let drag = 0.00022 * spot.noise([0.003, 0.06], task.seed(7));
        let grit = 0.00035 * spot.cloud([0.006; 2], 3, task.seed(8));
        let lean =
            0.010 * ((chance(5, 1, id) - 0.5) * down + 0.4 * (chance(6, 1, id) - 0.5) * right);
        let gone = spalled.at(spot) * (0.0042 + 0.0030 * spot.cloud([0.02; 2], 4, task.seed(9)));
        let face = 0.010 + 0.0016 * (chance(7, 1, id) - 0.5) + lean + drag + grit - pits - gone;
        let deep = 0.0045 + 0.0060 * wear * washed.at(spot);
        let mortar = 0.010 - deep + 0.0010 * spot.cloud([0.012; 2], 4, task.seed(10));
        mix(mortar, face, on)
    });
    let dirty = dirt(&height, wear, task.seed(11));
    let bloom = tile.grid(|spot| {
        let cloud = spot.cloud([0.45, 0.30], 6, task.seed(12));
        smooth(cloud, 0.24, 0.75) * (0.5 + 0.5 * spot.part([0.006; 2], 2, task.seed(13)))
    });
    let dots = tile.grid(|spot| {
        let (id, inside, _) = bricks.at(spot);
        let on = smooth(inside, -0.0004, 0.0012);
        let tone = chance(8, 1, id);
        let own = lit(task.colour, 0.80 + 0.42 * tone);
        // A few were too close to the fire, and others got too little of it.
        let burnt = smooth(chance(9, 1, id), 0.84, 0.94);
        let own = blend(own, lit(rgb(92, 62, 56), 0.9 + 0.3 * tone), 0.62 * burnt);
        let pale = smooth(chance(10, 1, id), 0.80, 0.84);
        let own = blend(own, rgb(178, 118, 84), 0.55 * pale);
        let speck = spot.cloud([0.005; 2], 2, task.seed(14));
        let cloudy = spot.cloud([0.06, 0.03], 4, task.seed(15));
        let own = lit(own, 1.0 + 0.10 * speck + 0.11 * cloudy);
        let dark = smooth(spot.noise([0.006; 2], task.seed(16)), 0.55, 0.8);
        let own = blend(own, rgb(60, 40, 36), 0.5 * dark);
        let core = lit(
            blend(rgb(176, 116, 86), task.colour, 0.45),
            1.0 + 0.16 * speck,
        );
        let own = blend(own, core, spalled.at(spot));
        let sand = 1.0 + 0.10 * speck + 0.10 * spot.noise([0.002; 2], task.seed(17));
        let mortar = lit(
            blend(rgb(186, 174, 152), rgb(158, 145, 125), washed.at(spot)),
            sand,
        );
        let own = blend(mortar, own, on);
        let own = blend(own, rgb(200, 188, 170), 0.42 * bloom.at(spot));
        // Dust and soot on everything, in streaks.
        let film = spot.cloud([0.10, 0.55], 5, task.seed(18))
            + 0.5 * spot.cloud([0.02; 2], 3, task.seed(19));
        let own = blend(
            own,
            rgb(150, 130, 108),
            (0.10 + 0.16 * wear) * smooth(film, -0.7, 0.8),
        );
        let own = blend(own, rgb(56, 48, 42), 0.34 * wear * smooth(film, 0.2, 1.1));
        let own = blend(own, DIRT, 0.58 * dirty.at(spot));
        Dot::new(
            own,
            0.10 * on * (1.0 - spalled.at(spot)) * (1.0 - dirty.at(spot)) + 0.03,
        )
    });
    Surface {
        height,
        dots,
        finish: Finish::default(),
    }
}

/// Cracks that go through plaster: a few long ones, and shorter ones from them.
fn cracks(tile: Tile, count: f32, width: f32, seed: u32) -> Grid<f32> {
    let mut lines = Lines::new(tile, 0.012);
    let mut dice = Dice::new(seed);
    for _ in 0..count.round() as u32 {
        let from = [dice.part() * tile.metres[0], dice.part() * tile.metres[1]];
        let slant = dice.between(-1.0, 1.0);
        // They like to go up and down more than along.
        let towards = if dice.part() < 0.65 {
            [slant * 0.7, 1.0]
        } else {
            [1.0, slant * 0.6]
        };
        let way = Way {
            length: dice.between(0.12, 0.55) * tile.metres[1] * 0.6,
            step: 0.016,
            bend: 0.55,
            back: 0.12,
            width: width * dice.between(0.5, 1.3),
            jag: 0.34,
            branch: 0.045,
        };
        lines.crack(from, towards, &way, &mut dice);
        // It goes the other way too, so that its widest place is not an end.
        lines.crack(from, towards.map(|part| -part), &way, &mut dice);
    }
    lines.far()
}

/// The laths that hold the plaster: strips of wood along the wall with gaps, where some of the plaster hangs through.
fn lath(spot: Spot, task: &Task) -> (f32, Wood, f32) {
    const PITCH: f32 = 2.0 * INCH;
    let row = (spot.y / PITCH).floor();
    let across = (spot.y / PITCH - row - 0.5) * PITCH;
    let row = (row as i32).rem_euclid((task.tile.metres[1] / PITCH).round() as i32);
    let board = bits(row, 3, task.seed(90));
    let cut = Cut {
        spot,
        across,
        width: PITCH,
        board,
        knots: 0.4,
        pixel: task.tile.fine(),
    };
    let edge = 0.5 * 1.6 * INCH - across.abs() + 0.0015 * spot.noise([0.06, 0.4], board);
    (edge, cut.wood(0.3), chance(row, 4, task.seed(91)))
}

/// Plaster outside, with grains of sand thrown on it, and smooth plaster with paint inside.
pub(crate) fn plaster(task: &Task, outside: bool) -> Surface {
    let (tile, wear) = (task.tile, task.wear);
    let split = cracks(tile, 3.0 + 9.0 * wear, 0.0010 + 0.0016 * wear, task.seed(1));
    // Where it comes off: near cracks first, in pieces with corners.
    let hold = tile.grid(|spot| {
        let bent = spot.pushed(0.02, 0.10, 3, task.seed(2));
        let piece = bent.cell([0.09; 2], 1.0, task.seed(3)).chance(1);
        let small = bent.cell([0.025; 2], 1.0, task.seed(4)).chance(1);
        spot.cloud([0.85, 0.7], 5, task.seed(5)) + 0.22 * piece + 0.08 * small
            - 0.20 * smooth(split.at(spot), 0.012, 0.0)
    });
    let much = smooth(wear, 0.47, 1.0);
    let pixel = tile.fine();
    let coat = hold.peel(0.004 + 0.15 * much);
    let deep = hold.peel(0.001 + 0.075 * much);
    // Inside there is paint, which comes off in large thin flakes.
    let paint = tile.grid(|spot| {
        let bent = spot.pushed(0.010, 0.05, 2, task.seed(6));
        let flake = bent.cell([0.045, 0.055], 1.0, task.seed(7)).chance(1);
        spot.cloud([0.55, 0.65], 5, task.seed(8)) + 0.26 * flake + 0.25 * hold.at(spot)
            - 0.25 * smooth(split.at(spot), 0.010, 0.0)
    });
    let paint = paint.peel(if outside { 0.0 } else { mix(0.01, 0.30, wear) });
    let height = tile.grid(|spot| {
        let rough = if outside {
            // Blobs that were thrown on, and pressed flat where they are highest.
            let blob = 0.8 * spot.cloud([0.013; 2], 3, task.seed(9))
                + 0.5 * spot.noise([0.05; 2], task.seed(10));
            0.0020 * blob.min(0.55)
        } else {
            0.0011 * spot.cloud([0.16, 0.10], 3, task.seed(9))
                + 0.00008 * spot.cloud([0.006; 2], 2, task.seed(10))
        };
        let film = if outside {
            0.0
        } else {
            0.0005 * (1.0 - paint.bare.at(spot)) + 0.0011 * paint.lip.at(spot)
        };
        let groove = 0.0030 * smooth(split.at(spot), 0.6 * pixel, -0.3 * pixel);
        let face = 0.018 + rough + film - groove;
        // The layer below was scratched with a comb, so that the next one holds.
        let comb = 0.0008 * wave(spot.y / 0.02032 + 0.5 * spot.noise([0.2, 0.1], task.seed(11)));
        let under = 0.0125 + comb + 0.0012 * spot.cloud([0.02; 2], 4, task.seed(12));
        let (edge, wood, _) = lath(spot, task);
        let lath = 0.0042 * smooth(edge, -0.0008, 0.0010) + wood.height(0.6);
        let whole = mix(face, under, coat.bare.at(spot));
        mix(whole, lath, deep.bare.at(spot))
    });
    let dirty = dirt(&height, wear, task.seed(13));
    let wet = tile.grid(|spot| {
        spot.cloud([0.10, 1.2], 4, task.seed(14)) + 0.4 * spot.cloud([0.7; 2], 3, task.seed(15))
    });
    let dots = tile.grid(|spot| {
        let sand = 1.0 + 0.07 * spot.cloud([0.004; 2], 2, task.seed(16));
        let sun = spot.part([0.9; 2], 5, task.seed(17));
        let own = lit(
            blend(task.colour, faded(task.colour, 0.5), 0.6 * wear * sun),
            0.93 + 0.12 * sun,
        );
        let own = blend(own, rgb(216, 208, 192), 0.20 * wear * sun);
        let chalk = lit(rgb(200, 196, 182), sand * (0.94 + 0.08 * sun));
        let own = if outside {
            lit(own, sand)
        } else {
            blend(
                lit(own, 1.0 + 0.10 * paint.lip.at(spot)),
                chalk,
                paint.bare.at(spot),
            )
        };
        let own = blend(own, rgb(92, 80, 64), 0.30 * paint.under.at(spot));
        // Water that came through the roof, and what ran down the wall.
        let (spill, rim) = stain(spot, 0.55, 0.62 - 0.42 * wear, task.seed(18));
        let (tint, strong) = if outside {
            (rgb(120, 104, 82), 0.10)
        } else {
            (rgb(142, 108, 64), 0.30)
        };
        let own = blend(own, tint, strong * spill + 1.2 * strong * rim);
        let own = blend(
            own,
            rgb(88, 78, 64),
            0.30 * wear * smooth(wet.at(spot), 0.15, 0.9),
        );
        // Dirt that stuck in the hollows of the rough face, and places that somebody painted over.
        let pocks = smooth(spot.noise([0.014; 2], task.seed(19)), 0.45, 0.85)
            * if outside { 0.30 } else { 0.0 };
        let own = blend(own, rgb(104, 90, 70), pocks * (0.4 + 0.6 * wear));
        let patch = smooth(spot.cloud([1.1, 0.8], 6, task.seed(20)), 0.12, 0.16);
        let own = lit(own, 1.0 - 0.05 * patch);
        let own = blend(
            own,
            rgb(58, 48, 38),
            0.72 * smooth(split.at(spot), 0.6 * pixel, -0.3 * pixel),
        );
        let own = blend(own, DIRT, 0.22 * smooth(split.at(spot), 0.008, 0.0));
        let cement = lit(rgb(150, 141, 125), sand * (0.9 + 0.18 * sun));
        let own = blend(own, lit(own, 1.10), 0.7 * coat.lip.at(spot));
        let own = blend(
            own,
            lit(cement, 1.0 - 0.32 * coat.under.at(spot)),
            coat.bare.at(spot),
        );
        let (edge, wood, age) = lath(spot, task);
        let strip = blend(wood.colour(0.35 + 0.4 * age, age), DUST, 0.25);
        let strip = blend(rgb(24, 20, 17), strip, smooth(edge, -0.0004, 0.0010));
        let own = blend(
            own,
            lit(strip, 1.0 - 0.5 * deep.under.at(spot)),
            deep.bare.at(spot),
        );
        let own = blend(own, DIRT, 0.50 * dirty.at(spot));
        let film = if outside {
            0.05
        } else {
            mix(0.24, 0.05, paint.bare.at(spot).max(coat.bare.at(spot)))
        };
        Dot::new(own, film * (1.0 - 0.7 * dirty.at(spot)))
    });
    Surface {
        height,
        dots,
        finish: Finish::default(),
    }
}

/// What is printed on the paper, at a place from 0 to 1 in one repeat: how much of each of two inks.
fn print(u: f32, v: f32) -> [f32; 2] {
    // A flower with eight petals around a place, so large.
    let flower = |x: f32, y: f32, size: f32| {
        let (x, y) = (x - x.round(), y - y.round());
        let far = (x * x + y * y).sqrt().max(1e-4);
        let square = (x / far) * (x / far);
        // The cosine of four times the angle, and of eight times.
        let four = 8.0 * square * square - 8.0 * square + 1.0;
        let eight = 2.0 * four * four - 1.0;
        let leaf = smooth(
            far,
            size * (0.72 + 0.28 * eight),
            size * (0.60 + 0.28 * eight),
        );
        leaf - 0.9 * bell(far, 0.36 * size, 0.10 * size)
    };
    // Two stems that wind around each other, with leaves.
    let stem = |shift: f32| {
        let middle = 0.5 + 0.30 * wave(v + shift);
        let line = smooth((u - middle).abs(), 0.022, 0.012);
        let leaves = (0..6).map(|n| {
            let y = (n as f32 + 0.5) / 6.0;
            let x = 0.5 + 0.30 * wave(y + shift) + if n % 2 == 0 { 0.05 } else { -0.05 };
            let (right, down) = (u - x, v - y);
            let turned = [right + 0.7 * down, 2.4 * (down - 0.7 * right)];
            smooth(
                (turned[0] * turned[0] + turned[1] * turned[1]).sqrt(),
                0.062,
                0.050,
            )
        });
        leaves.fold(line, f32::max)
    };
    let green = stem(0.0).max(stem(0.5)).max(flower(u, v - 0.25, 0.030));
    let red = flower(u - 0.5, v, 0.135)
        .max(flower(u - 0.5, v - 0.5, 0.135))
        .max(flower(u, v - 0.75, 0.07));
    [green * (1.0 - red.max(0.0)), red.max(0.0)]
}

/// Printed paper, in strips that were glued beside each other.
pub(crate) fn paper(task: &Task) -> Surface {
    const STRIP: f32 = 20.5 * INCH;
    const PRINT: f32 = 0.5 * STRIP;
    let (tile, wear) = (task.tile, task.wear);
    let strips = (tile.metres[0] / STRIP).round() as i32;
    // How far the next seam is, and which strip it is.
    let seam = |spot: Spot| {
        let place = spot.x + 0.0008 * spot.noise([9.0, 0.3], task.seed(1));
        let number = (place / STRIP).floor();
        let along = place - number * STRIP;
        (along.min(STRIP - along), (number as i32).rem_euclid(strips))
    };
    // It comes off at the seams, and in long pieces that somebody pulled at.
    let hold = tile.grid(|spot| {
        let (seam, _) = seam(spot);
        let bent = spot.pushed(0.012, 0.05, 3, task.seed(2));
        let piece = bent.cell([0.05, 0.16], 1.0, task.seed(3)).chance(1);
        spot.cloud([0.28, 0.8], 6, task.seed(4)) + 0.20 * piece - 0.32 * smooth(seam, 0.05, 0.0)
    });
    let torn = hold.peel(mix(0.004, 0.30, wear * wear));
    let glue = hold.peel(mix(0.002, 0.15, wear * wear));
    let bubbles = tile.grid(|spot| smooth(spot.cloud([0.10, 0.22], 3, task.seed(5)), 0.25, 0.9));
    let height = tile.grid(|spot| {
        let (seam, _) = seam(spot);
        let wall = 0.0009 * spot.cloud([0.2; 2], 4, task.seed(6))
            + 0.00007 * spot.cloud([0.005; 2], 2, task.seed(7));
        let on = 1.0 - torn.bare.at(spot);
        let folds = 0.0012 * wear * bubbles.at(spot)
            + 0.0005 * spot.veins([0.12, 0.5], 0.10, task.seed(8)) * wear;
        let lifted = 0.0010 * smooth(seam, 0.006, 0.0) * wear;
        wall + on * (0.0005 + folds + lifted) + 0.0022 * torn.lip.at(spot)
            - 0.0006 * smooth(seam, 0.0006, 0.0) * on
    });
    let dirty = dirt(&height, wear, task.seed(9));
    let dots = tile.grid(|spot| {
        let (seam, strip) = seam(spot);
        // No strip begins at quite the height of the one beside it.
        let shift = 0.004 * (chance(strip, 1, task.seed(10)) - 0.5);
        let [green, red] = print(
            (spot.x / PRINT).rem_euclid(1.0),
            ((spot.y + shift) / PRINT).rem_euclid(1.0),
        );
        let sun = spot.part([0.7; 2], 5, task.seed(11));
        let old = 0.25 + 0.45 * wear;
        let ink = |colour: Rgb| blend(colour, faded(colour, 0.6), old * (0.5 + 0.8 * sun));
        let paper = lit(
            task.colour,
            1.0 + 0.03 * spot.cloud([0.003, 0.012], 2, task.seed(12)),
        );
        let paper = blend(paper, rgb(178, 148, 98), 0.45 * old);
        let own = blend(
            paper,
            ink(rgb(106, 120, 88)),
            0.72 * green * (1.0 - 0.4 * old),
        );
        let own = blend(own, ink(rgb(150, 78, 62)), 0.74 * red * (1.0 - 0.4 * old));
        // Brown specks of age.
        let speck =
            smooth(spot.noise([0.013; 2], task.seed(13)), 0.72, 0.85) * smooth(sun, 0.35, 0.7);
        let own = blend(own, rgb(120, 84, 50), 0.40 * speck * wear);
        let (wet, rim) = stain(spot, 0.6, 0.55 - 0.42 * wear, task.seed(14));
        let own = blend(own, rgb(128, 92, 52), 0.18 * wet + 0.28 * rim);
        let own = blend(
            own,
            DIRT,
            0.28 * smooth(seam, 0.010, 0.0) + 0.45 * smooth(seam, 0.0012, 0.0003),
        );
        // Below it: the white back of the paper, then the wall with old glue.
        let back = lit(
            rgb(196, 184, 160),
            1.0 + 0.06 * spot.cloud([0.02, 0.004], 3, task.seed(15)),
        );
        let wall = lit(
            rgb(168, 157, 138),
            1.0 + 0.10 * spot.cloud([0.05; 2], 5, task.seed(16)),
        );
        let wall = blend(
            wall,
            rgb(134, 108, 72),
            0.4 * smooth(spot.cloud([0.02, 0.10], 4, task.seed(17)), 0.0, 0.6),
        );
        let below = blend(back, wall, glue.bare.at(spot));
        let own = blend(own, rgb(206, 196, 174), 0.75 * torn.lip.at(spot));
        let own = blend(
            own,
            lit(below, 1.0 - 0.38 * torn.under.at(spot)),
            torn.bare.at(spot),
        );
        let own = blend(own, DIRT, 0.45 * dirty.at(spot));
        Dot::new(
            own,
            0.10 * (1.0 - torn.bare.at(spot)) * (1.0 - dirty.at(spot)) + 0.02,
        )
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

    #[test]
    fn a_flower_has_eight_petals_and_the_inks_stay_between_nought_and_one() {
        // Around the large red flower at (0.5, 0), the red ink comes and goes with the angle:
        // eight petals, so eight maxima and eight minima in one turn.
        let far = 0.09;
        let mut reds = Vec::new();
        for n in 0..32 {
            let angle = n as f32 / 32.0 * std::f32::consts::TAU;
            let u = 0.5 + far * angle.cos();
            let v = far * angle.sin();
            let [green, red] = print(u, v);
            assert!(
                (0.0..=1.0).contains(&green) && (0.0..=1.0).contains(&red),
                "ink out of range at angle {angle}: {green}, {red}"
            );
            reds.push(red);
        }
        let min = reds.iter().copied().fold(f32::INFINITY, f32::min);
        let max = reds.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        assert!(
            max - min > 0.1,
            "the flower is round, not eight petals: min {min}, max {max}"
        );
        // The same at the green flower at (0, 0.25): the green ink varies with the angle.
        let far = 0.02;
        let mut greens = Vec::new();
        for n in 0..32 {
            let angle = n as f32 / 32.0 * std::f32::consts::TAU;
            let u = far * angle.cos();
            let v = 0.25 + far * angle.sin();
            greens.push(print(u, v)[0]);
        }
        let min = greens.iter().copied().fold(f32::INFINITY, f32::min);
        let max = greens.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        assert!(
            max - min > 0.05,
            "the green flower is round: min {min}, max {max}"
        );
    }
}
