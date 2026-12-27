// SPDX-License-Identifier: GPL-3.0-only

//! Woven cloth, and leather.

use super::Task;
use crate::grid::{Grid, Spot};
use crate::line::Lines;
use crate::number::{Dice, Rgb, bell, blend, chance, faded, lit, mix, rgb, smooth, wave};
use crate::surface::{Dot, Finish, Surface};
use crate::wear::{DIRT, DUST, dirt, stain};

/// How the threads cross.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Weave {
    /// Over one and under one.
    Plain,
    /// Over three and under one, a step further in each row: slanted lines.
    Twill,
}

/// What kind of cloth it is.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Cloth {
    weave: Weave,
    /// How far two threads are from each other, in metres.
    pitch: f32,
    /// How much thicker and thinner a thread gets, from 0 to 1.
    uneven: f32,
    /// How much the threads across are lighter than the others: in denim they were never dyed.
    white: f32,
    /// How much hair stands out of it.
    hair: f32,
    /// How deep its folds are, in metres.
    folds: f32,
    /// The colour of the thread of its seam.
    seam: Option<Rgb>,
    shine: f32,
}

/// Work trousers.
pub(crate) const DENIM: Cloth = Cloth {
    weave: Weave::Twill,
    pitch: 0.000_43,
    uneven: 0.55,
    white: 0.60,
    hair: 0.10,
    folds: 0.0070,
    seam: Some(rgb(182, 128, 66)),
    shine: 0.07,
};
/// A shirt.
pub(crate) const COTTON: Cloth = Cloth {
    weave: Weave::Plain,
    pitch: 0.000_45,
    uneven: 0.35,
    white: 0.10,
    hair: 0.05,
    folds: 0.0060,
    seam: Some(rgb(206, 198, 178)),
    shine: 0.08,
};
/// A coat.
pub(crate) const WOOL: Cloth = Cloth {
    weave: Weave::Twill,
    pitch: 0.001_30,
    uneven: 0.50,
    white: 0.22,
    hair: 1.0,
    folds: 0.0050,
    seam: None,
    shine: 0.03,
};
/// A tent.
pub(crate) const CANVAS: Cloth = Cloth {
    weave: Weave::Plain,
    pitch: 0.001_00,
    uneven: 0.60,
    white: 0.12,
    hair: 0.12,
    folds: 0.0040,
    seam: Some(rgb(174, 160, 122)),
    shine: 0.05,
};

/// One place in the threads.
#[derive(Debug, Clone, Copy)]
struct Thread {
    /// How high it is, from 0 between threads to 1 on top of one.
    high: f32,
    /// Whether the thread on top goes down and not across.
    down: bool,
    /// A number from 0 to 1 for how light and thick it is here.
    tone: f32,
}

impl Cloth {
    /// How many threads go around the tile, so many that a pixel still shows them.
    fn count(self, tile: f32, pixel: f32) -> f32 {
        // A multiple of four, because the steps of the twill come back after four threads.
        (tile / self.pitch.max(2.6 * pixel) / 4.0).round().max(1.0) * 4.0
    }

    fn thread(self, spot: Spot, pixel: f32, seed: u32) -> Thread {
        let count = spot.tile.map(|tile| self.count(tile, pixel));
        // Threads are not straight.
        let bent = spot.moved(
            0.35 * self.pitch * spot.noise([0.03, 0.05], seed),
            0.35 * self.pitch * spot.noise([0.05, 0.03], seed.wrapping_add(1)),
        );
        let place = [
            bent.x / spot.tile[0] * count[0],
            bent.y / spot.tile[1] * count[1],
        ];
        let number = place.map(f32::floor);
        let [right, below] = [0, 1].map(|axis| place[axis] - number[axis] - 0.5);
        let number = [0, 1].map(|axis| (number[axis] as i32).rem_euclid(count[axis] as i32));
        let down = match self.weave {
            Weave::Plain => (number[0] + number[1]) % 2 == 0,
            Weave::Twill => (number[0] + number[1]) % 4 != 0,
        };
        let (across, along, which) = if down {
            (right, below, number[0])
        } else {
            (below, right, number[1])
        };
        let round = 1.0 - 4.0 * across * across;
        let over = if self.weave == Weave::Twill && down {
            1.0
        } else {
            1.0 - 1.6 * along * along
        };
        let length = if down { [0.003, 0.055] } else { [0.030, 0.004] };
        let thick = 0.5 + 0.5 * spot.noise(length, seed.wrapping_add(2 + u32::from(down)));
        let own = chance(which, i32::from(down), seed.wrapping_add(5));
        Thread {
            high: round.max(0.0).sqrt() * over,
            down,
            tone: mix(0.5, 0.45 * own + 0.55 * thick, self.uneven),
        }
    }
}

/// Folds: long ridges that bend and end, and small ones between them. From about -1 to 1, highest on a ridge.
fn folds(task: &Task, slack: f32) -> Grid<f32> {
    let ridge = |spot: Spot, size: [f32; 2], seed: u32| {
        let line = 1.0
            - spot
                .pushed(0.018, 0.09, 2, seed.wrapping_add(3))
                .noise(size, seed)
                .abs()
                * 1.7;
        line.max(0.0) * line.max(0.0)
    };
    task.tile.grid(|spot| {
        // They go slanted, for the cloth hangs and is pulled.
        let long = ridge(spot, [0.10, 0.20], task.seed(80));
        let other = ridge(spot.turned(), [0.075, 0.15], task.seed(81));
        let small = ridge(spot, [0.035, 0.05], task.seed(82));
        let here = spot.part([0.15; 2], 3, task.seed(83));
        let soft = spot.cloud([0.12, 0.16], 3, task.seed(84));
        slack * (0.55 * long * here + 0.40 * other * (1.0 - here) + 0.16 * small + 0.45 * soft)
    })
}

/// A seam that runs down at the left edge: how high it lies, how much of a spot is stitch, and the shade beside it.
fn seam(spot: Spot, stitch: f32, seed: u32) -> (f32, f32, f32) {
    let wide = spot.tile[0];
    let far = spot.x - (spot.x / wide).round() * wide + 0.0010 * spot.noise([9.0, 0.09], seed);
    let half = 0.0060;
    let lies = smooth(far.abs(), half + 0.0004, half - 0.0007);
    // Two rows of stitches, that many in the tile.
    let count = (spot.tile[1] / stitch).round();
    let along = spot.y / spot.tile[1] * count;
    let part = along - along.floor() - 0.5;
    let row = (far.abs() - 0.0036).abs();
    let thread = smooth(row, 0.0007, 0.0003) * smooth(part.abs(), 0.40, 0.32);
    let hole = smooth(row, 0.0010, 0.0004) * smooth(part.abs(), 0.40, 0.49);
    (lies, thread, hole + bell(far.abs(), half + 0.0008, 0.0016))
}

/// Woven cloth.
pub(crate) fn woven(task: &Task, cloth: Cloth) -> Surface {
    let (tile, wear, pixel) = (task.tile, task.wear, task.tile.fine());
    let fold = folds(task, 1.0);
    let threads = tile.grid(|spot| cloth.thread(spot, pixel, task.seed(1)));
    // Where it was rubbed for years: on the ridges of the folds, and in patches.
    let rubbed = tile.grid(|spot| {
        let patch = spot.cloud([0.16, 0.20], 6, task.seed(10));
        smooth(
            0.75 * fold.at(spot) + 0.75 * patch,
            0.75 - 0.75 * wear,
            1.35 - 0.55 * wear,
        )
    });
    // Where it is nearly through: only the threads across are left, and then nothing.
    let thin = tile.grid(|spot| {
        spot.cloud([0.11, 0.09], 6, task.seed(11))
            + 0.35 * rubbed.at(spot)
            + 0.10 * (threads.at(spot).tone - 0.5)
    });
    let bare = thin.value_at(1.0 - 0.050 * smooth(wear, 0.55, 1.0));
    let hairs = tile.grid(|spot| {
        let bent = spot.pushed(0.004, 0.012, 2, task.seed(12));
        let one = bent.noise([0.0105, 1.3 * pixel], task.seed(13));
        let two = bent.turned().noise([0.0105, 1.3 * pixel], task.seed(14));
        smooth(one.max(two), 0.35, 0.85)
    });
    let stitch = if cloth.pitch > 0.0008 { 0.0050 } else { 0.0032 };
    let seams = tile.grid(|spot| {
        if cloth.seam.is_some() {
            seam(spot, stitch, task.seed(15))
        } else {
            (0.0, 0.0, 0.0)
        }
    });
    let height = tile.grid(|spot| {
        let thread = threads.at(spot);
        let (lies, sewn, hole) = seams.at(spot);
        // The seam pulls the cloth beside it together.
        let from =
            (spot.x / tile.metres[0] - (spot.x / tile.metres[0]).round()).abs() * tile.metres[0];
        let pulls = f32::from(cloth.seam.is_some()) * smooth(from, 0.025, 0.006);
        let pucker = 0.0007 * lies.max(pulls) * spot.noise([0.05, 0.011], task.seed(16));
        let gone = smooth(thin.at(spot), bare, bare + 0.05);
        cloth.folds * fold.at(spot)
            + 0.30 * cloth.pitch.max(2.0 * pixel) * thread.high * (1.0 - 0.6 * gone)
            + 0.0009 * lies
            + 0.0005 * sewn
            - 0.0004 * hole
            + pucker
            + 0.0003 * cloth.hair * hairs.at(spot)
    });
    let dirty = dirt(&height, 0.8 * wear, task.seed(17));
    let dots = tile.grid(|spot| {
        let thread = threads.at(spot);
        let (lies, sewn, hole) = seams.at(spot);
        let wide = spot.cloud([0.14; 2], 5, task.seed(18));
        let dyed = lit(task.colour, 0.80 + 0.40 * thread.tone + 0.07 * wide);
        let raw = blend(task.colour, rgb(202, 196, 180), cloth.white);
        let own = if thread.down {
            dyed
        } else {
            blend(dyed, raw, 0.75)
        };
        let rub = rubbed.at(spot);
        // Sun and washing take the colour, most where it is rubbed.
        let own = blend(own, faded(lit(own, 1.08), 0.5), 0.45 * wear);
        let own = blend(
            own,
            blend(lit(own, 1.25), raw, 0.6),
            rub * (0.18 + 0.62 * cloth.white) * (0.45 + 0.55 * thread.high),
        );
        // Between the threads it is dark.
        let own = lit(own, 0.80 + 0.24 * thread.high);
        let own = blend(own, lit(own, 1.22), 0.55 * cloth.hair * hairs.at(spot));
        // Folds were dirty longer in their valleys.
        let own = lit(own, 1.0 + 0.17 * fold.at(spot).clamp(-1.0, 1.0));
        let gone = smooth(thin.at(spot), bare, bare + 0.05);
        let left = if thread.down {
            rgb(74, 64, 52)
        } else {
            lit(raw, 0.62 + 0.40 * thread.high)
        };
        let own = blend(own, left, 0.88 * gone);
        let hem = 1.0 - 0.10 * lies
            + 0.10 * lies * wear * smooth(spot.noise([0.05, 0.011], task.seed(16)), 0.0, 0.6);
        let own = lit(own, hem);
        let own = blend(own, lit(own, 0.55), 0.65 * hole.min(1.0));
        let own = cloth.seam.map_or(own, |colour| {
            blend(own, lit(colour, 0.80 + 0.25 * thread.tone), 0.88 * sewn)
        });
        let (wet, rim) = stain(spot, 0.10, 0.70 - 0.42 * wear, task.seed(19));
        let own = blend(own, rgb(92, 72, 48), 0.13 * wet + 0.13 * rim);
        let oil = smooth(
            spot.cloud([0.07; 2], 5, task.seed(20)),
            0.70 - 0.25 * wear,
            1.0,
        );
        let own = blend(own, rgb(46, 39, 32), 0.40 * oil);
        let own = blend(own, DIRT, 0.42 * dirty.at(spot));
        let dust = 0.30 * wear * smooth(spot.cloud([0.12; 2], 7, task.seed(21)), -0.3, 1.0);
        Dot::new(
            blend(own, DUST, dust),
            cloth.shine * (0.5 + 0.5 * thread.high) + 0.10 * oil,
        )
    });
    Surface {
        height,
        dots,
        finish: Finish {
            bumps: 1.0,
            ..Finish::default()
        },
    }
}

/// Leather of a jacket, a belt or a boot.
pub(crate) fn leather(task: &Task) -> Surface {
    let (tile, wear, pixel) = (task.tile, task.wear, task.tile.fine());
    let fold = folds(task, 1.0);
    let grain = tile.grid(|spot| {
        let bent = spot.pushed(0.0009, 0.004, 2, task.seed(1));
        let size = 0.0021_f32.max(3.6 * pixel);
        let cell = bent.cell([size, 1.15 * size], 1.0, task.seed(2));
        let large = bent.cell([3.1 * size, 2.2 * size], 1.0, task.seed(3));
        // Pebbles with creases between them, and longer creases that cross them.
        let pebble = smooth(cell.edge, 0.0, 0.36 * size);
        let crease = smooth(large.edge, 0.32 * size, 0.0);
        (pebble, crease, cell.chance(1))
    });
    // Fine cracks where it was bent too often and never oiled.
    let cracked = tile.grid(|spot| {
        let bent = spot.pushed(0.004, 0.015, 3, task.seed(4));
        let cell = bent.cell([0.021, 0.0075], 1.0, task.seed(5));
        let here = smooth(
            spot.cloud([0.13; 2], 5, task.seed(6)) + 0.6 * fold.at(spot),
            0.95 - 1.05 * wear,
            1.45 - 0.75 * wear,
        );
        smooth(cell.edge, 1.3 * pixel, 0.1 * pixel) * here
    });
    let mut lines = Lines::new(tile, 3.0 * pixel);
    let mut dice = Dice::new(task.seed(7));
    for _ in 0..(14.0 + 60.0 * wear) as u32 {
        let from = [dice.part() * tile.metres[0], dice.part() * tile.metres[1]];
        let to = [
            from[0] + dice.between(-0.05, 0.05),
            from[1] + dice.between(-0.05, 0.05),
        ];
        lines.straight(from, to, [dice.between(0.2, 1.2) * pixel, 0.0]);
    }
    let scratched = lines.far();
    let height = tile.grid(|spot| {
        let (pebble, crease, tone) = grain.at(spot);
        let (lies, sewn, hole) = seam(spot, 0.0052, task.seed(8));
        0.0050 * fold.at(spot) + 0.00026 * pebble * (0.7 + 0.6 * tone)
            - 0.00024 * crease
            - 0.0006 * cracked.at(spot)
            + 0.0012 * lies
            + 0.0005 * sewn
            - 0.0006 * hole
            - 0.00015 * smooth(scratched.at(spot), pixel, -0.3 * pixel)
    });
    let dirty = dirt(&height, 0.7 * wear, task.seed(9));
    let dots = tile.grid(|spot| {
        let (pebble, crease, tone) = grain.at(spot);
        let (_, sewn, hole) = seam(spot, 0.0052, task.seed(8));
        let wide = spot.cloud([0.13; 2], 6, task.seed(10));
        let own = lit(task.colour, 0.88 + 0.10 * tone + 0.16 * wide);
        let own = lit(own, 0.74 + 0.28 * pebble - 0.14 * crease);
        // The dye is gone from the ridges, and grease made the rest dark.
        let rub = smooth(
            0.8 * fold.at(spot) + 0.7 * spot.cloud([0.10; 2], 6, task.seed(11)),
            0.60 - 0.70 * wear,
            1.45 - 0.55 * wear,
        );
        let pale = blend(lit(task.colour, 1.55), rgb(176, 140, 100), 0.45);
        let own = blend(own, pale, rub * (0.30 + 0.45 * pebble) * (0.4 + 0.6 * wear));
        let greasy = smooth(wide, 0.05, -0.8);
        let own = blend(own, lit(own, 0.58), 0.6 * greasy);
        let scratch = smooth(scratched.at(spot), 0.9 * pixel, -0.4 * pixel);
        let own = blend(own, pale, 0.50 * scratch);
        let own = blend(own, rgb(36, 26, 19), 0.70 * cracked.at(spot));
        let own = blend(own, rgb(30, 22, 17), 0.60 * hole.min(1.0));
        let own = blend(
            own,
            lit(rgb(166, 142, 104), 0.9 + 0.1 * wave(spot.y / 0.0013)),
            0.85 * sewn,
        );
        let own = blend(own, DIRT, 0.35 * dirty.at(spot));
        let dust = 0.26 * wear * smooth(spot.cloud([0.12; 2], 7, task.seed(12)), -0.2, 1.0);
        let shine = 0.36 * (1.0 - 0.6 * rub) * (1.0 - 1.5 * dust) + 0.12 * greasy;
        Dot::new(
            blend(own, DUST, dust),
            shine * (1.0 - 0.6 * cracked.at(spot)) * (0.6 + 0.4 * pebble),
        )
    });
    Surface {
        height,
        dots,
        finish: Finish {
            bumps: 1.0,
            ..Finish::default()
        },
    }
}
