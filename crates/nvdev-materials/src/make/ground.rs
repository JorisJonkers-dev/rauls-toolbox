// SPDX-License-Identifier: GPL-3.0-only

//! Roads, pavements, stones, earth and sand.

use super::Task;
use crate::grid::{Grid, Spot, Tile};
use crate::kind::INCH;
use crate::line::{Lines, Way};
use crate::number::{Dice, Rgb, bell, bits, blend, chance, lit, mix, rgb, smooth};
use crate::surface::{Dot, Finish, Surface};
use crate::wear::{DIRT, DUST, dirt, stain};

/// Stones that lie in or on something: how high each spot is from 0 to 1, and the number of the stone.
fn stones(spot: Spot, size: f32, seed: u32) -> (f32, u32) {
    let bent = spot.pushed(0.12 * size, 0.7 * size, 2, seed.wrapping_add(7));
    let cell = bent.cell([size; 2], 0.9, seed);
    // Not every cell has a stone of the full size.
    let large = mix(0.35, 1.0, cell.chance(2));
    let round = (cell.edge / (0.42 * size * large)).min(1.0);
    // Water and wheels took the corners off.
    let far = (cell.middle[0] * cell.middle[0] + cell.middle[1] * cell.middle[1]).sqrt();
    let round = round
        * smooth(
            far,
            0.62 * size * large.max(0.55),
            0.36 * size * large.max(0.55),
        );
    (
        (1.0 - (1.0 - round) * (1.0 - round)).max(0.0).sqrt() * large,
        cell.id,
    )
}

/// The dust that the wind left on the ground: more where it is lower. From 0 to 1.
fn blown(height: &Grid<f32>, much: f32, seed: u32) -> Grid<f32> {
    let tile = height.tile;
    let near = height.hollow(6.0 * tile.fine());
    let wide = height.hollow(0.12);
    let size = 0.3 * tile.metres[0].min(tile.metres[1]);
    tile.grid(|spot| {
        let drift = spot.pushed(0.3 * size, size, 3, seed).cloud(
            [size, 0.7 * size],
            7,
            seed.wrapping_add(1),
        );
        let low = 0.5 * smooth(near.at(spot), -0.0002, 0.0014)
            + 0.5 * smooth(wide.at(spot), -0.001, 0.005);
        let grain = 0.10 * spot.cloud([0.008; 2], 2, seed.wrapping_add(2));
        smooth(
            0.75 * drift + 0.9 * low + grain,
            0.98 - 1.30 * much,
            1.75 - 1.25 * much,
        )
    })
}

/// The colour of dust with its grains.
fn dust(spot: Spot, seed: u32) -> Rgb {
    let grain =
        spot.cloud([0.006; 2], 3, seed) + 0.6 * spot.cloud([0.3; 2], 4, seed.wrapping_add(3));
    lit(
        blend(DUST, rgb(150, 124, 94), 0.5 + 0.5 * grain),
        1.0 + 0.05 * grain,
    )
}

/// Where a road is broken.
#[derive(Debug)]
struct Broken {
    /// How far the next long crack is.
    long: Grid<f32>,
    /// How far the next crack is that somebody filled with tar.
    sealed: Grid<f32>,
    /// How deep the net of cracks is that a road gets where it is too weak, from 0 to 1, which piece it is, and how weak
    /// the road is there.
    net: Grid<(f32, u32, f32)>,
}

fn broken(task: &Task) -> Broken {
    let (tile, wear) = (task.tile, task.wear);
    let mut dice = Dice::new(task.seed(1));
    let long = tile.metres[0];
    let way = |length: f32, width: f32, branch: f32| Way {
        length,
        step: 0.026,
        bend: 0.50,
        back: 0.24,
        width,
        jag: 0.34,
        branch,
    };
    let mut lines = Lines::new(tile, 0.05);
    for _ in 0..(2.0 + 6.0 * wear) as u32 {
        let from = [dice.part() * tile.metres[0], dice.part() * tile.metres[1]];
        // Most go across the road or along it.
        let slant = dice.between(-0.5, 0.5);
        let towards = if dice.part() < 0.6 {
            [1.0, slant]
        } else {
            [slant, 1.0]
        };
        let one = way(
            dice.between(0.15, 0.55) * long,
            dice.between(0.002, 0.004 + 0.007 * wear),
            0.028,
        );
        lines.crack(from, towards, &one, &mut dice);
        lines.crack(from, towards.map(|part| -part), &one, &mut dice);
    }
    let mut tar = Lines::new(tile, 0.05);
    for number in 0..2 {
        // One that goes nearly all the way around the tile, and shorter ones.
        let (length, width) = if number == 0 {
            (0.6 * long, 0.034)
        } else {
            (dice.between(0.15, 0.35) * long, 0.026)
        };
        let from = [dice.part() * tile.metres[0], dice.part() * tile.metres[1]];
        let towards = if number == 1 {
            [0.25, 1.0]
        } else {
            [1.0, dice.between(-0.3, 0.3)]
        };
        let one = Way {
            bend: 0.42,
            ..way(length, width, 0.03)
        };
        tar.crack(from, towards, &one, &mut dice);
        tar.crack(from, towards.map(|part| -part), &one, &mut dice);
    }
    let weak = tile.grid(|spot| spot.cloud([0.42 * long, 0.55 * long], 5, task.seed(2)));
    let from = weak.value_at(1.0 - mix(0.02, 0.42, wear * wear));
    let net = tile.grid(|spot| {
        let here = smooth(weak.at(spot), from - 0.10, from + 0.22);
        let bent = spot.pushed(0.030, 0.11, 4, task.seed(3));
        let large = bent.cell([0.17, 0.19], 0.95, task.seed(4));
        let small = bent.cell([0.085, 0.095], 0.95, task.seed(5));
        // Where it is worst, the pieces break once more.
        let (edge, id) = if here > 0.62 + 0.4 * (large.chance(3) - 0.5) && small.edge < large.edge {
            (small.edge, small.id)
        } else {
            (large.edge, large.id)
        };
        let width = 0.0065 * here * (0.6 + 0.8 * spot.part([0.05; 2], 3, task.seed(6)));
        (
            smooth(edge, width, 0.25 * width - 0.0012) * smooth(here, 0.05, 0.35),
            id,
            here,
        )
    });
    Broken {
        long: lines.far(),
        sealed: tar.far(),
        net,
    }
}

/// A road of asphalt.
pub(crate) fn asphalt(task: &Task) -> Surface {
    let (tile, wear, pixel) = (task.tile, task.wear, task.tile.fine());
    let Broken { long, sealed, net } = broken(task);
    // A patch is a rectangle that somebody cut out and filled again, darker and finer than the road.
    let mut dice = Dice::new(task.seed(7));
    let patches: Vec<[f32; 5]> = (0..if wear > 0.7 { 2 } else { 1 })
        .map(|_| {
            let half = [dice.between(0.22, 0.50), dice.between(0.18, 0.62)];
            [
                dice.part() * tile.metres[0],
                dice.part() * tile.metres[1],
                half[0],
                half[1],
                dice.between(-0.06, 0.06),
            ]
        })
        .collect();
    let patch = tile.grid(|spot| {
        let one = |[x, y, wide, high, turn]: &[f32; 5]| {
            let place = [spot.x - x, spot.y - y];
            let place = [0, 1].map(|axis| {
                place[axis] - (place[axis] / tile.metres[axis]).round() * tile.metres[axis]
            });
            let place = [place[0] + turn * place[1], place[1] - turn * place[0]];
            super::inside_box(place, [*wide, *high], 0.02)
                + 0.006 * spot.cloud([0.09; 2], 4, task.seed(8))
        };
        patches.iter().map(one).fold(-1.0, f32::max)
    });
    // Holes begin where the net is worst.
    let pits = tile.grid(|spot| {
        let (deep, id, weak) = net.at(spot);
        let lost =
            chance(id.cast_signed(), 9, task.seed(9)) < 0.48 * wear * smooth(weak, 0.62, 1.05);
        f32::from(lost) * (1.0 - deep)
    });
    let stone = tile.grid(|spot| {
        let (high, id) = stones(spot, 0.013, task.seed(10));
        let (small, other) = stones(spot, 0.0065, task.seed(11));
        if high > 0.55 {
            (high, id)
        } else {
            (0.75 * small, other)
        }
    });
    let worn = tile.grid(|spot| spot.cloud([0.7, 1.2], 6, task.seed(12)));
    let height = tile.grid(|spot| {
        let (high, _) = stone.at(spot);
        let on = smooth(patch.at(spot), 0.0, 0.004);
        let raw = 0.0010 + 0.0018 * smooth(worn.at(spot), -0.4, 0.7) * (0.4 + wear);
        let rough = mix(raw, 0.0008, on) * high;
        let wide = 0.006 * spot.cloud([0.9, 1.3], 3, task.seed(13));
        let crack = smooth(long.at(spot), 0.7 * pixel, -0.5 * pixel).max(net.at(spot).0);
        // The edge of a crack crumbles.
        let crumble =
            0.0024 * smooth(long.at(spot), 0.011, 0.0) * spot.part([0.02; 2], 3, task.seed(14));
        let tar = 0.0016 * smooth(sealed.at(spot), 0.0, -0.007);
        let gone = 0.016 * pits.at(spot) * (0.7 + 0.5 * spot.part([0.05; 2], 3, task.seed(15)));
        wide + rough * (1.0 - smooth(sealed.at(spot), 0.0, -0.004)) + tar + 0.0025 * on
            - 0.0030 * bell(patch.at(spot), 0.0, 0.006)
            - 0.0090 * crack
            - crumble
            - gone
    });
    let sand = blown(&height, 0.12 + 0.55 * wear, task.seed(16));
    let dots = tile.grid(|spot| {
        let (high, id) = stone.at(spot);
        let pick = chance(id.cast_signed(), 1, task.seed(17));
        // Tar that the sun bleached, with stones that came out of it.
        let wide = spot.cloud([1.1, 1.6], 5, task.seed(18));
        let tar = lit(
            task.colour,
            0.80 + 0.07 * wide + 0.06 * spot.cloud([0.05; 2], 3, task.seed(19)),
        );
        let grey = lit(rgb(158, 152, 142), 0.66 + 0.62 * pick);
        let warm = lit(
            rgb(158, 134, 108),
            0.74 + 0.4 * chance(id.cast_signed(), 2, 3),
        );
        let own = if pick > 0.78 { warm } else { grey };
        let bare =
            smooth(high, 0.16, 0.50) * smooth(worn.at(spot), -0.8, 0.5) * (0.55 + 0.4 * wear);
        let old = blend(lit(tar, 0.94 + 0.10 * high), own, bare);
        // Here and there the road is lighter or darker over the width of a hand.
        let blot = spot.cloud([0.22, 0.30], 6, task.seed(23));
        let old = lit(
            old,
            1.0 + 0.11 * blot + 0.10 * (spot.grain(1.1 * pixel, task.seed(24)) - 0.5),
        );
        let on = smooth(patch.at(spot), -0.002, 0.004);
        let fresh = lit(
            blend(task.colour, rgb(72, 69, 66), 0.72),
            0.95 + 0.12 * wide + 0.10 * high,
        );
        let own = blend(old, fresh, 0.50 * on);
        let own = blend(
            own,
            rgb(44, 41, 38),
            0.55 * bell(patch.at(spot), 0.0, 0.009),
        );
        let own = blend(
            own,
            lit(rgb(118, 108, 95), 0.85 + 0.3 * high),
            0.85 * pits.at(spot),
        );
        // Drops of oil, and the dark band that they make.
        let oil = smooth(
            spot.cloud([0.10, 0.14], 5, task.seed(20)) + 0.4 * wide,
            0.62,
            0.95,
        );
        let own = blend(own, rgb(48, 44, 40), 0.42 * oil);
        let seal = smooth(sealed.at(spot), 0.3 * pixel, -0.8 * pixel);
        let shine = 0.90 + 0.12 * spot.cloud([0.03; 2], 3, task.seed(21));
        let own = blend(own, lit(rgb(50, 47, 45), shine), 0.88 * seal);
        let crumbled = smooth(long.at(spot), 0.012, 0.0)
            * (1.0 - seal)
            * spot.part([0.06; 2], 3, task.seed(25));
        let own = blend(own, lit(own, 0.80), crumbled);
        let own = blend(own, dust(spot, task.seed(22)), 0.78 * sand.at(spot));
        let deep = smooth(long.at(spot), 0.6 * pixel, -0.4 * pixel).max(net.at(spot).0);
        let own = blend(
            own,
            rgb(38, 33, 28),
            0.80 * deep * (1.0 - 0.45 * sand.at(spot)),
        );
        Dot::new(
            own,
            (0.10 + 0.22 * seal + 0.10 * oil + 0.05 * on) * (1.0 - sand.at(spot)),
        )
    });
    Surface {
        height,
        dots,
        finish: Finish::default(),
    }
}

/// Lines of paint on a road, which cars have worn off the stones. `middles` says where the middle of each line is.
pub(crate) fn lines(task: &Task, middles: &[f32]) -> Surface {
    const HALF: f32 = 2.0 * INCH;
    let (tile, wear, pixel) = (task.tile, task.wear, task.tile.fine());
    let stone = tile.grid(|spot| {
        stones(spot, 0.013, task.seed(1))
            .0
            .max(0.8 * stones(spot, 0.0065, task.seed(2)).0)
    });
    let mut splits = Lines::new(tile, 0.02);
    let mut dice = Dice::new(task.seed(3));
    for _ in 0..(5.0 + 16.0 * wear) as u32 {
        let from = [0.0, dice.part() * tile.metres[1]];
        let way = Way {
            length: tile.metres[0] * dice.between(0.6, 1.3),
            step: 0.022,
            bend: 0.7,
            back: 0.12,
            width: dice.between(0.002, 0.006),
            jag: 0.34,
            branch: 0.06,
        };
        splits.crack(from, [1.0, dice.between(-0.5, 0.5)], &way, &mut dice);
    }
    let split = splits.far();
    let line = tile.grid(|spot| {
        // The machine did not drive quite straight, and the edge is as rough as the stones.
        let x = spot.x
            + 0.004 * spot.noise([9.0, 0.9], task.seed(4))
            + 0.0022 * spot.cloud([0.02; 2], 3, task.seed(5));
        middles
            .iter()
            .map(|middle| HALF - (x - middle).abs())
            .fold(-1.0, f32::max)
    });
    let hold = tile.grid(|spot| {
        spot.cloud([0.20, 0.50], 5, task.seed(6)) - 0.62 * stone.at(spot)
            + 0.35 * spot.cloud([0.020; 2], 4, task.seed(7))
            + 0.55 * smooth(line.at(spot), 0.0, 0.02)
            - 0.55 * smooth(split.at(spot), 0.014, 0.0)
    });
    let gone = hold.peel(mix(0.22, 0.80, wear));
    let height = tile.grid(|spot| {
        let paint = smooth(line.at(spot), 0.0, pixel) * (1.0 - gone.bare.at(spot));
        0.0016 * stone.at(spot) + 0.0007 * paint
            - 0.005 * smooth(split.at(spot), 0.5 * pixel, -0.5 * pixel)
    });
    let dots = tile.grid(|spot| {
        let on = smooth(line.at(spot), -0.2 * pixel, 0.8 * pixel) * (1.0 - gone.bare.at(spot));
        let sun = spot.part([0.3, 0.9], 5, task.seed(8));
        let own = lit(
            blend(task.colour, rgb(196, 184, 160), 0.20 + 0.28 * wear * sun),
            0.92 + 0.10 * stone.at(spot),
        );
        // Rubber and dust.
        let rubber = smooth(spot.cloud([0.06, 0.4], 5, task.seed(9)), 0.0, 0.9);
        let own = blend(own, rgb(82, 74, 64), (0.18 + 0.42 * wear) * rubber);
        let own = blend(own, DUST, 0.22 * sun);
        let crack = smooth(split.at(spot), 0.5 * pixel, -0.4 * pixel);
        Dot {
            hides: on * (0.90 - 0.25 * wear * rubber) * (1.0 - crack),
            ..Dot::new(own, 0.16)
        }
    });
    Surface {
        height,
        dots,
        finish: Finish {
            level: 0.0,
            ..Finish::default()
        },
    }
}

/// The face of concrete that was poured: grains of sand, small holes of air, and larger ones where it scaled off.
struct Cast {
    height: Grid<f32>,
    /// Where the smooth skin is gone and the stones show.
    scaled: Grid<f32>,
    colour: Grid<Rgb>,
}

fn cast(task: &Task, colour: Rgb, seed: u32) -> Cast {
    let (tile, wear) = (task.tile, task.wear);
    let hold = tile.grid(|spot| {
        spot.cloud([0.55; 2], 6, task.seed(seed))
            + 0.35 * spot.cloud([0.03; 2], 4, task.seed(seed + 1))
    });
    let scaled = hold.peel(mix(0.01, 0.30, wear * wear)).bare;
    let stone = tile.grid(|spot| stones(spot, 0.012, task.seed(seed + 2)));
    let height = tile.grid(|spot| {
        let sand = 0.00022 * spot.cloud([0.006; 2], 3, task.seed(seed + 3));
        let hole = 0.0024 * smooth(spot.noise([0.016; 2], task.seed(seed + 4)), 0.80, 0.98);
        let wide = 0.0022 * spot.cloud([0.35; 2], 4, task.seed(seed + 5));
        wide + sand - hole - scaled.at(spot) * (0.0032 - 0.0026 * stone.at(spot).0)
    });
    let colour = tile.grid(|spot| {
        let wide = spot.cloud([0.60; 2], 7, task.seed(seed + 6));
        let grain = spot.cloud([0.005; 2], 2, task.seed(seed + 7));
        let own = lit(colour, 0.94 + 0.13 * wide + 0.045 * grain);
        let hole = smooth(spot.noise([0.016; 2], task.seed(seed + 4)), 0.76, 0.92);
        let own = blend(own, rgb(92, 84, 72), 0.55 * hole);
        let (high, id) = stone.at(spot);
        let pebble = lit(
            rgb(146, 134, 118),
            0.72 + 0.55 * chance(id.cast_signed(), 1, 7),
        );
        let below = blend(rgb(128, 118, 102), pebble, smooth(high, 0.3, 0.6));
        blend(own, below, 0.85 * scaled.at(spot))
    });
    Cast {
        height,
        scaled,
        colour,
    }
}

/// Cracks through concrete.
fn splits(tile: Tile, count: u32, width: f32, seed: u32) -> Grid<f32> {
    let mut lines = Lines::new(tile, 0.03);
    let mut dice = Dice::new(seed);
    let long = (tile.metres[0] * tile.metres[1]).sqrt();
    for _ in 0..count {
        let from = [dice.part() * tile.metres[0], dice.part() * tile.metres[1]];
        let towards = [dice.between(-1.0, 1.0), dice.between(-1.0, 1.0)];
        let way = Way {
            length: dice.between(0.10, 0.32) * long,
            step: 0.020,
            bend: 0.55,
            back: 0.10,
            width: width * dice.between(0.6, 1.4),
            jag: 0.34,
            branch: 0.05,
        };
        lines.crack(from, towards, &way, &mut dice);
        lines.crack(from, towards.map(|part| -part), &way, &mut dice);
    }
    lines.far()
}

/// The pavement: slabs that settled each in its own way.
pub(crate) fn slabs(task: &Task) -> Surface {
    const SIZE: f32 = 60.0 * INCH;
    let (tile, wear, pixel) = (task.tile, task.wear, task.tile.fine());
    let cast = cast(task, task.colour, 1);
    let split = splits(
        tile,
        (2.0 + 7.0 * wear) as u32,
        0.002 + 0.004 * wear,
        task.seed(20),
    );
    let slab = tile.grid(|spot| {
        let at = [spot.x, spot.y].map(|place| (place / SIZE).floor());
        let id = bits(
            (at[0] as i32).rem_euclid(2),
            (at[1] as i32).rem_euclid(2),
            task.seed(21),
        );
        let place = [spot.x - (at[0] + 0.5) * SIZE, spot.y - (at[1] + 0.5) * SIZE];
        let broken = 0.022
            * smooth(
                spot.cloud([0.12; 2], 5, task.seed(22)),
                0.55 - 0.35 * wear,
                1.2,
            );
        let edge = super::inside_box(place, [0.5 * SIZE - 0.005; 2], 0.006)
            + 0.0012 * spot.cloud([0.03; 2], 3, 5);
        (id, edge - broken, place)
    });
    let height = tile.grid(|spot| {
        let (id, edge, [x, y]) = slab.at(spot);
        let lean = 0.012 * wear * ((chance(1, 1, id) - 0.5) * x + (chance(2, 1, id) - 0.5) * y);
        // The mason drew an edge around each slab, and a broom over it.
        let border = 0.0012 * bell(edge, 0.055, 0.007);
        let broom = 0.00025 * spot.noise([0.005, 0.5], task.seed(23));
        let crack = 0.010 * smooth(split.at(spot), 0.6 * pixel, -0.5 * pixel);
        cast.height.at(spot) + lean + 0.008 * (chance(3, 1, id) - 0.5) * wear + broom
            - border
            - 0.016 * smooth(edge, 0.004, -0.002)
            - crack
    });
    let dirty = dirt(&height, wear, task.seed(24));
    let sand = blown(&height, 0.05 + 0.42 * wear, task.seed(25));
    let dots = tile.grid(|spot| {
        let (id, edge, _) = slab.at(spot);
        let own = lit(cast.colour.at(spot), 0.92 + 0.15 * chance(4, 1, id));
        let (wet, rim) = stain(spot, 0.5, 0.55 - 0.25 * wear, task.seed(26));
        let own = blend(own, rgb(104, 92, 76), 0.22 * wet + 0.20 * rim);
        // Old chewing gum and drops.
        let drop = smooth(spot.noise([0.05; 2], task.seed(27)), 0.80, 0.86);
        let own = blend(own, rgb(72, 66, 58), 0.45 * drop);
        let own = blend(
            own,
            DIRT,
            0.42 * dirty.at(spot) + 0.25 * smooth(edge, 0.045, 0.0),
        );
        let own = blend(own, dust(spot, task.seed(28)), 0.72 * sand.at(spot));
        let joint = smooth(edge, 0.0025, -0.001);
        let earth = blend(rgb(74, 60, 44), DUST, 0.5 * sand.at(spot));
        let own = blend(own, earth, 0.88 * joint);
        let crack = smooth(split.at(spot), 0.6 * pixel, -0.4 * pixel);
        Dot::new(
            blend(own, rgb(50, 42, 34), 0.78 * crack),
            0.07 * (1.0 - cast.scaled.at(spot)),
        )
    });
    Surface {
        height,
        dots,
        finish: Finish::default(),
    }
}

/// A kerb with its gutter, seen from the pavement down to the road.
pub(crate) fn kerb(task: &Task) -> Surface {
    let (tile, wear, pixel) = (task.tile, task.wear, task.tile.fine());
    let cast = cast(task, task.colour, 1);
    let split = splits(
        tile,
        (1.0 + 3.0 * wear) as u32,
        0.002 + 0.003 * wear,
        task.seed(20),
    );
    let [top, face] = [6.0 * INCH, 12.0 * INCH];
    let chips = tile.grid(|spot| {
        // Wheels hit the edge between the top and the face.
        let edge = (spot.y - top).abs();
        let bite = spot.cloud([0.13, 0.05], 5, task.seed(21)) - 9.0 * edge;
        smooth(bite, 0.62 - 0.55 * wear, 0.68 - 0.55 * wear)
    });
    let joint = tile.grid(|spot| {
        let half = 0.5 * tile.metres[0];
        let far = (spot.x / half - (spot.x / half).round()).abs() * half;
        smooth(far, 0.006, 0.0025)
    });
    let height = tile.grid(|spot| {
        let gutter = 0.006 * smooth(spot.y, face - 0.002, face + 0.004);
        let crack = 0.008 * smooth(split.at(spot), 0.6 * pixel, -0.5 * pixel);
        cast.height.at(spot)
            - chips.at(spot) * (0.007 + 0.004 * spot.cloud([0.02; 2], 4, task.seed(22)))
            - gutter
            - 0.010 * joint.at(spot)
            - crack
    });
    let dirty = dirt(&height, wear, task.seed(23));
    let dots = tile.grid(|spot| {
        let own = cast.colour.at(spot);
        let raw = lit(
            rgb(156, 146, 128),
            1.0 + 0.14 * spot.cloud([0.010; 2], 3, task.seed(24)),
        );
        let own = blend(own, raw, 0.75 * chips.at(spot));
        // Rubber on the face, and what the water brought into the gutter.
        let band = smooth(spot.y, top + 0.01, top + 0.05) * smooth(spot.y, face, face - 0.05);
        let rubber = band * smooth(spot.cloud([0.5, 0.02], 5, task.seed(25)), 0.05, 0.7);
        let own = blend(own, rgb(52, 48, 45), 0.50 * rubber);
        let low = smooth(
            spot.y + 0.03 * spot.cloud([0.2, 0.08], 5, task.seed(26)),
            face - 0.07,
            face + 0.03,
        );
        let own = blend(own, dust(spot, task.seed(27)), low * (0.45 + 0.45 * wear));
        let own = blend(own, rgb(66, 54, 41), 0.55 * bell(spot.y, face, 0.012));
        let run = smooth(spot.cloud([0.05, 0.6], 5, task.seed(28)), 0.1, 0.9)
            * smooth(spot.y, top, top + 0.04);
        let own = blend(own, DIRT, 0.40 * dirty.at(spot) + 0.30 * run * wear);
        let dark = joint
            .at(spot)
            .max(smooth(split.at(spot), 0.6 * pixel, -0.4 * pixel));
        // The edge catches light, and the face sees less of the sky.
        let light = 1.0 + 0.06 * bell(spot.y, top, 0.012) - 0.10 * smooth(spot.y, top, face);
        Dot::new(lit(blend(own, rgb(50, 42, 34), 0.8 * dark), light), 0.07)
    });
    Surface {
        height,
        dots,
        finish: Finish {
            level: 0.0,
            ..Finish::default()
        },
    }
}

/// Concrete that was poured between boards.
pub(crate) fn concrete(task: &Task) -> Surface {
    const BOARD: f32 = 8.0 * INCH;
    let (tile, wear, pixel) = (task.tile, task.wear, task.tile.fine());
    let cast = cast(task, task.colour, 1);
    let split = splits(
        tile,
        (1.0 + 7.0 * wear) as u32,
        0.0015 + 0.003 * wear,
        task.seed(20),
    );
    let rows = (tile.metres[1] / BOARD).round() as i32;
    let boards = tile.grid(|spot| {
        let row = (spot.y / BOARD).floor();
        let across = spot.y - (row + 0.5) * BOARD;
        let id = bits((row as i32).rem_euclid(rows), 1, task.seed(21));
        (id, 0.5 * BOARD - across.abs())
    });
    let height = tile.grid(|spot| {
        let (id, edge) = boards.at(spot);
        // The board left its grain, and mortar ran into the gap beside it.
        let grain = 0.00045 * spot.cloud([0.30, 0.006], 3, id);
        let fin = 0.0022 * smooth(edge, 0.003, 0.0) * spot.part([0.15, 0.4], 3, task.seed(22));
        let crack = 0.007 * smooth(split.at(spot), 0.6 * pixel, -0.5 * pixel);
        cast.height.at(spot)
            + (1.0 - cast.scaled.at(spot)) * (grain + fin + 0.0022 * (chance(1, 1, id) - 0.5))
            - crack
    });
    let dirty = dirt(&height, wear, task.seed(23));
    let dots = tile.grid(|spot| {
        let (id, edge) = boards.at(spot);
        let grain = spot.cloud([0.30, 0.006], 3, id);
        let own = lit(
            cast.colour.at(spot),
            0.96 + 0.09 * (chance(2, 1, id) - 0.3) + 0.04 * grain,
        );
        let own = blend(own, rgb(104, 96, 84), 0.32 * smooth(edge, 0.006, 0.0));
        // Lime that water brought out, and water that ran down with soot.
        let run = spot.cloud([0.07, 1.1], 5, task.seed(24))
            + 0.5 * spot.cloud([0.8; 2], 4, task.seed(25));
        let own = blend(own, rgb(84, 76, 65), 0.46 * wear * smooth(run, 0.15, 1.0));
        let own = blend(
            own,
            rgb(204, 198, 184),
            0.36 * wear * smooth(run, -0.45, -1.0),
        );
        let own = blend(own, DIRT, 0.45 * dirty.at(spot));
        let crack = smooth(split.at(spot), 0.6 * pixel, -0.4 * pixel);
        Dot::new(blend(own, rgb(48, 41, 34), 0.75 * crack), 0.06)
    });
    Surface {
        height,
        dots,
        finish: Finish::default(),
    }
}

/// Loose stones of three sizes with dust between them.
pub(crate) fn gravel(task: &Task) -> Surface {
    let (tile, wear) = (task.tile, task.wear);
    let top = tile.grid(|spot| {
        let bed = 0.0035 * spot.cloud([0.25; 2], 4, task.seed(1));
        // The larger the stones are the fewer of them there are. A stone lies on those below it.
        let kinds = [(0.011, 0.95), (0.021, 0.62), (0.036, 0.34), (0.058, 0.10)];
        let mut best = (bed, 0_u32);
        for (number, (size, part)) in kinds.into_iter().enumerate() {
            let (high, id) = stones(spot, size, task.seed(2 + number as u32));
            if chance(id.cast_signed(), 5, task.seed(9)) > part || high < 0.18 {
                continue;
            }
            // Flat on top, tilted, and rough.
            let tilt = 1.0 + 0.25 * spot.noise([1.3 * size; 2], id);
            let at = bed + size * (0.34 * high.min(0.86) * tilt - 0.03) + 0.0022 * number as f32;
            if at > best.0 {
                best = (at, id);
            }
        }
        best
    });
    // Dust and small grit fill the gaps up to a height.
    let fill = tile.grid(|spot| {
        0.0004
            + 0.0062 * wear
            + 0.0042 * spot.cloud([0.30; 2], 5, task.seed(17))
            + 0.0006 * spot.cloud([0.006; 2], 2, task.seed(12))
    });
    let height = tile.grid(|spot| {
        top.at(spot).0.max(fill.at(spot)) + 0.0003 * spot.cloud([0.005; 2], 3, task.seed(12))
    });
    let sand = blown(&height, 0.25 + 0.45 * wear, task.seed(13));
    let dots = tile.grid(|spot| {
        let (_, id) = top.at(spot);
        let pick = |which| chance(id.cast_signed(), which, task.seed(14));
        let own = match (pick(1) * 10.0) as u32 {
            0..=4 => task.colour,
            5..=6 => rgb(132, 124, 114),
            7 => rgb(154, 122, 98),
            8 => rgb(108, 96, 88),
            _ => rgb(186, 174, 154),
        };
        let own = lit(own, 0.78 + 0.40 * pick(2));
        let band = spot.cloud([0.03, 0.008], 3, id);
        let own = lit(
            own,
            1.0 + 0.09 * band + 0.06 * spot.cloud([0.004; 2], 2, task.seed(15)),
        );
        let bed = lit(dust(spot, task.seed(16)), 0.82);
        let own = blend(
            own,
            bed,
            smooth(top.at(spot).0 - fill.at(spot), 0.0008, -0.0008),
        );
        let own = blend(own, dust(spot, task.seed(16)), 0.16 + 0.62 * sand.at(spot));
        Dot::new(own, 0.06 + 0.06 * pick(3) * (1.0 - sand.at(spot)))
    });
    Surface {
        height,
        dots,
        finish: Finish {
            shade: 0.9,
            ..Finish::default()
        },
    }
}

/// Hard earth that dried and split.
pub(crate) fn earth(task: &Task) -> Surface {
    let (tile, wear) = (task.tile, task.wear);
    let dry = tile.grid(|spot| spot.cloud([0.8; 2], 5, task.seed(1)));
    // How far the crack beside a plate is, and which plate it is.
    let plates = tile.grid(|spot| {
        let bent = spot.pushed(0.018, 0.09, 4, task.seed(2));
        let large = bent.cell([0.15; 2], 0.9, task.seed(3));
        let small = bent.cell([0.062; 2], 0.9, task.seed(4));
        let here = smooth(dry.at(spot), 0.55 - 1.1 * wear, 1.0 - 1.1 * wear);
        let width = here * (0.0035 + 0.0045 * spot.part([0.12; 2], 3, task.seed(5)));
        let one = smooth(large.edge, width, 0.2 * width - 0.0008) * smooth(here, 0.0, 0.2);
        let two =
            0.6 * smooth(small.edge, 0.55 * width, 0.1 * width - 0.0008) * smooth(here, 0.35, 0.8);
        (one.max(two), large.edge, large.id, here)
    });
    let pebbles = tile.grid(|spot| {
        let (high, id) = stones(spot, 0.020, task.seed(6));
        let (more, other) = stones(spot, 0.042, task.seed(7));
        let lies = |id: u32, part: f32| chance(id.cast_signed(), 3, task.seed(8)) < part;
        if lies(other, 0.035) && more > 0.25 {
            (0.009 * more, other)
        } else if lies(id, 0.09) && high > 0.25 {
            (0.005 * high, id)
        } else {
            (0.0, 0)
        }
    });
    let height = tile.grid(|spot| {
        let (crack, edge, id, here) = plates.at(spot);
        let wide = 0.010 * spot.cloud([0.7; 2], 4, task.seed(9));
        let fine = 0.0013 * spot.cloud([0.035; 2], 5, task.seed(10));
        // The edges of a plate bend up when it dries.
        let bowl = 0.0035 * here * smooth(edge, 0.05, 0.0)
            + 0.0020 * here * chance(id.cast_signed(), 2, 5);
        wide + fine + bowl - 0.012 * crack + pebbles.at(spot).0 * (1.0 - crack)
    });
    let sand = blown(&height, 0.30, task.seed(11));
    let dots = tile.grid(|spot| {
        let (crack, _, id, here) = plates.at(spot);
        let wide = spot.cloud([0.9; 2], 7, task.seed(12));
        let grain = spot.cloud([0.007; 2], 3, task.seed(13));
        let own = lit(task.colour, 0.95 + 0.12 * wide + 0.09 * grain);
        let own = blend(
            own,
            rgb(182, 156, 126),
            0.5 * smooth(wide, 0.0, 0.9) + 0.12 * here,
        );
        let own = lit(own, 0.96 + 0.08 * chance(id.cast_signed(), 4, 9) * here);
        let speck = smooth(spot.noise([0.009; 2], task.seed(14)), 0.62, 0.8);
        let own = blend(own, rgb(112, 92, 72), 0.40 * speck);
        let (stone, which) = pebbles.at(spot);
        let pebble = lit(
            rgb(152, 128, 104),
            0.78 + 0.45 * chance(which.cast_signed(), 6, 3),
        );
        let own = blend(own, pebble, 0.85 * smooth(stone, 0.0008, 0.0022));
        let own = blend(own, dust(spot, task.seed(15)), 0.55 * sand.at(spot));
        Dot::new(blend(own, rgb(66, 48, 35), 0.82 * crack), 0.03)
    });
    Surface {
        height,
        dots,
        finish: Finish::default(),
    }
}

/// Sand with ripples of the wind, which are broken, branch, and lie flat in places.
pub(crate) fn sand(task: &Task) -> Surface {
    let (tile, wear) = (task.tile, task.wear);
    let ripples = tile.grid(|spot| {
        // A whole number of ripples goes around the tile each way, and noise pushes them aside. Two sets of them, of
        // which one is a little closer together: where one takes over from the other, ripples fork and end.
        let set = |aside: f32, count: f32, seed: u32| {
            let across = spot.x / tile.metres[0] * aside + spot.y / tile.metres[1] * count;
            let push = 0.85 * spot.noise([0.95, 0.80], seed)
                + 0.30 * spot.noise([0.34, 0.45], seed.wrapping_add(1))
                + 0.07 * spot.noise([0.09, 0.10], seed.wrapping_add(2));
            let turn = across + push;
            let part = turn - turn.floor();
            // Long on the side of the wind and steep on the other one.
            smooth(part, 0.0, 0.66) * smooth(part, 1.0, 0.62)
        };
        let which = smooth(spot.cloud([0.55, 0.40], 2, task.seed(2)), -0.16, 0.16);
        let high = mix(
            set(1.0, 24.0, task.seed(1)),
            set(2.0, 28.0, task.seed(11)),
            which,
        );
        let strong = smooth(spot.cloud([0.9; 2], 4, task.seed(3)), -0.55, 0.45);
        high * strong
    });
    let pebbles = tile.grid(|spot| {
        let (high, id) = stones(spot, 0.018, task.seed(4));
        let lies = chance(id.cast_signed(), 3, task.seed(5)) < 0.01 + 0.03 * wear && high > 0.3;
        (if lies { high } else { 0.0 }, id)
    });
    let height = tile.grid(|spot| {
        0.0075 * ripples.at(spot)
            + 0.014 * spot.cloud([1.0; 2], 3, task.seed(6))
            + 0.0005 * spot.cloud([0.012; 2], 3, task.seed(7))
            + 0.004 * pebbles.at(spot).0
    });
    let dots = tile.grid(|spot| {
        let wide = spot.cloud([0.8; 2], 6, task.seed(8));
        let grain = spot.grain(1.2 * tile.fine(), task.seed(9)) - 0.5;
        let own = lit(
            task.colour,
            0.95 + 0.07 * wide + 0.10 * grain + 0.07 * (ripples.at(spot) - 0.5),
        );
        // Dark heavy grains collect between the ripples.
        let heavy = smooth(ripples.at(spot), 0.35, 0.0)
            * smooth(spot.cloud([0.3; 2], 5, task.seed(10)), -0.2, 0.7);
        let own = blend(own, rgb(128, 98, 72), 0.34 * heavy);
        let (stone, id) = pebbles.at(spot);
        let pebble = lit(
            rgb(140, 118, 98),
            0.65 + 0.6 * chance(id.cast_signed(), 6, 3),
        );
        Dot::new(blend(own, pebble, 0.85 * smooth(stone, 0.3, 0.5)), 0.05)
    });
    Surface {
        height,
        dots,
        finish: Finish::default(),
    }
}
