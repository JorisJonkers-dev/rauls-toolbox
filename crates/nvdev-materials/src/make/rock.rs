// SPDX-License-Identifier: GPL-3.0-only

//! What the desert is made of below its sand: rock that lies in beds, and mud that dried and split.

use super::Task;
use crate::grid::{Grid, Spot};
use crate::line::{Lines, Way};
use crate::number::{Dice, Rgb, blend, chance, lit, mix, rgb, smooth};
use crate::surface::{Dot, Finish, Surface};
use crate::wear::{DUST, runs};

/// The dark film that a face of rock gets in some thousand years.
const VARNISH: Rgb = rgb(68, 48, 38);

/// Where a spot is in the rock.
#[derive(Debug, Clone, Copy)]
struct Bed {
    /// Which bed, and which block of it.
    number: u16,
    block: u32,
    /// How far the next gap between two beds is, and the next break through this one.
    parting: f32,
    joint: f32,
    /// How open that gap and that break are, from 0 to 1. Most breaks end somewhere.
    open: [f32; 2],
    /// How far below the upper edge of its bed it is, from 0 to 1.
    down: f32,
}

/// The beds of a tile, each with its upper edge, how thick it is, and how many blocks it broke into.
fn beds(task: &Task) -> Vec<[f32; 3]> {
    let mut dice = Dice::new(task.seed(1));
    let [long, high] = task.tile.metres;
    let mut thick = Vec::new();
    while thick.iter().sum::<f32>() < high {
        // Thin ones lie together between thick ones.
        if dice.part() < 0.35 {
            thick.extend((0..3).map(|_| dice.between(0.045, 0.10)));
        } else {
            thick.push(dice.between(0.16, 0.62));
        }
    }
    let all: f32 = thick.iter().sum();
    let mut from = 0.0;
    let mut bed = |thick: f32| {
        let thick = thick / all * high;
        let blocks = (long / (thick * dice.between(1.4, 3.4))).clamp(2.0, 9.0);
        from += thick;
        [from - thick, thick, blocks.round()]
    };
    thick.into_iter().map(&mut bed).collect()
}

fn bed_at(spot: Spot, beds: &[[f32; 3]], task: &Task) -> Bed {
    let [long, high] = spot.tile;
    // A bed is not quite level, and gets thicker and thinner.
    let bent = 0.085 * spot.noise([2.0, 1.0], task.seed(2))
        + 0.022 * spot.cloud([0.30, 0.16], 3, task.seed(3));
    let y = (spot.y + bent).rem_euclid(high);
    let here = beds.iter().rposition(|[from, ..]| y >= *from).unwrap_or(0);
    let [from, thick, blocks] = beds[here];
    let number = |n: usize| u16::try_from(n).unwrap_or(0);
    let (below, number) = (number((here + 1) % beds.len()), number(here));
    let own = |which: u32| chance(number.into(), which.cast_signed(), task.seed(4));
    let down = y - from;
    // The breaks lean, and are not at even distances.
    let x = spot.x
        + (own(1) - 0.5) * 0.7 * down
        + own(2) * long
        + 0.03 * spot.cloud([0.20, 0.35], 3, task.seed(5));
    let x = (x / long).rem_euclid(1.0) * blocks;
    let here = x.floor();
    let place = |n: f32| {
        let n = n.rem_euclid(blocks) as i32;
        0.62 * (chance(n, number.into(), task.seed(6)) - 0.5)
    };
    let (left, right) = (here + place(here), here + 1.0 + place(here + 1.0));
    let (block, to) = if x < left {
        (here - 1.0, left - x)
    } else if x > right {
        (here + 1.0, x - right)
    } else {
        (here, (x - left).min(right - x))
    };
    // The break that is next, by the block to its right.
    let next = if x < left || (x <= right && x - left < right - x) {
        here
    } else {
        here + 1.0
    };
    let breaks = chance(next.rem_euclid(blocks) as i32, number.into(), task.seed(25));
    let fades = spot.cloud([0.45, 0.30], 3, task.seed(26));
    let (parting, edge) = if down < thick - down {
        (down, number)
    } else {
        (thick - down, below)
    };
    let parts = chance(edge.into(), 9, task.seed(4));
    Bed {
        number,
        block: u32::from(number) * 16 + block.rem_euclid(blocks) as u32,
        parting,
        joint: to * long / blocks,
        open: [
            smooth(0.35 + 0.9 * parts + 0.55 * fades, 0.30, 1.05),
            smooth(1.5 * breaks + 0.7 * fades, 0.70, 1.25),
        ],
        down: down / thick,
    }
}

/// Rock. A little worn it is one mass with a coarse grain and a few cracks. The more the weather took of it, the more one
/// sees the beds in which it lies: hard ones stand out, soft ones are washed back, and blocks broke off.
pub(crate) fn rock(task: &Task) -> Surface {
    let (tile, wear, pixel) = (task.tile, task.wear, task.tile.fine());
    let layers = smooth(wear, 0.12, 0.60);
    let list = beds(task);
    let bed = tile.grid(|spot| bed_at(spot, &list, task));
    let own = |id: u32, which: i32| chance(id.cast_signed(), which, task.seed(7));

    // Cracks that do not care about the beds.
    let mut lines = Lines::new(tile, 0.06);
    let mut dice = Dice::new(task.seed(8));
    for _ in 0..5 {
        let from = [dice.part() * tile.metres[0], dice.part() * tile.metres[1]];
        let towards = [dice.between(-0.7, 0.7), 1.0];
        let way = Way {
            length: dice.between(0.5, 1.7),
            step: 0.03,
            bend: 0.42,
            back: 0.2,
            width: dice.between(0.004, 0.013),
            jag: 0.34,
            branch: 0.04,
        };
        lines.crack(from, towards, &way, &mut dice);
        lines.crack(from, towards.map(|part| -part), &way, &mut dice);
    }
    let cracks = lines.far();
    // Shells of the face that came off: more where the rock is older.
    let hold = tile.grid(|spot| {
        spot.cloud([0.75, 0.55], 5, task.seed(9)) + 0.25 * spot.cloud([0.10; 2], 3, task.seed(10))
    });
    let shells = hold.peel(mix(0.07, 0.17, wear));

    let height = tile.grid(|spot| {
        let at = bed.at(spot);
        // How far a bed stands out, and a block of it.
        let hard = own(at.number.into(), 1);
        let [part, broke] = at.open;
        let own_block = (own(at.block, 2) - 0.5) * broke;
        let out = layers * (0.16 * (hard - 0.5) * part + 0.05 * own_block);
        let round =
            0.050 * layers * part * (1.0 - smooth(at.parting, 0.0, 0.07)) * (1.0 - 0.5 * hard);
        let gap = 0.034 * layers * part * smooth(at.parting, 0.010, 0.0)
            + 0.042 * layers * broke * smooth(at.joint, 0.012, 0.001)
            + 0.020 * smooth(cracks.at(spot), 0.8 * pixel, -0.6 * pixel);
        // Pieces broke off along a break, unevenly.
        let crumbled = 0.050
            * layers
            * broke
            * smooth(at.joint, 0.13, 0.0)
            * smooth(spot.cloud([0.13, 0.10], 4, task.seed(11)), -0.05, 0.5);
        // Holes that the wind and the salt ate into the soft beds.
        let soft = smooth(hard, 0.55, 0.2) * layers;
        let holes = 0.030
            * soft
            * smooth(spot.noise([0.13, 0.08], task.seed(12)), 0.42, 0.85)
            * smooth(at.parting, 0.0, 0.03);
        // Fine lines in a bed.
        let fine = 0.0065
            * layers
            * spot.noise([1.1, 0.026], task.seed(13).wrapping_add(at.number.into()))
            + 0.0035
                * layers
                * spot.noise([0.7, 0.011], task.seed(27).wrapping_add(at.number.into()));
        let wide = 0.070 * spot.cloud([1.3, 1.0], 4, task.seed(14)) * (1.0 - 0.4 * layers);
        let rough = 0.021 * spot.cloud([0.24, 0.20], 6, task.seed(15));
        // Crystals stand out, and what was between them is gone.
        let grain = mix(0.0040, 0.0014, layers) * spot.cloud([0.022; 2], 2, task.seed(16));
        out + wide + rough + grain + fine
            - round
            - gap
            - crumbled
            - holes
            - 0.011 * shells.bare.at(spot)
    });
    // The film is on what stands out, runs down from the edges, and is gone where a shell came off.
    let stands = height.hollow(0.35);
    let edges = tile.grid(|spot| {
        let at = bed.at(spot);
        let from = smooth(at.parting, 0.03, 0.0) * smooth(at.down, 0.5, 0.0);
        from * smooth(spot.noise([0.10, 1.0], task.seed(17)), 0.05, 0.6)
    });
    let streaks = runs(&edges, 0.55, task.seed(18));
    let film = tile.grid(|spot| {
        let cloud = 0.5 + 0.5 * spot.cloud([0.95, 0.70], 6, task.seed(19));
        let out = smooth(stands.at(spot), 0.018, -0.030);
        let much = smooth(
            0.62 * cloud + 0.55 * out + 0.16 * own(bed.at(spot).block, 3),
            0.52,
            1.02,
        );
        let much = much.max(0.85 * layers * streaks.at(spot));
        much * (1.0 - 0.90 * shells.bare.at(spot))
    });
    let dots = colours(task, &bed, &height, &film, &shells.bare, &cracks);
    Surface {
        height,
        dots,
        finish: Finish {
            shade: 0.85,
            ..Finish::default()
        },
    }
}

fn colours(
    task: &Task,
    bed: &Grid<Bed>,
    height: &Grid<f32>,
    film: &Grid<f32>,
    fresh: &Grid<f32>,
    cracks: &Grid<f32>,
) -> Grid<Dot> {
    let (tile, wear, pixel) = (task.tile, task.wear, task.tile.fine());
    let layers = smooth(wear, 0.12, 0.60);
    let own = |id: u32, which: i32| chance(id.cast_signed(), which, task.seed(7));
    let deep = height.hollow(0.10);
    tile.grid(|spot| {
        let at = bed.at(spot);
        // A bed has more iron or more lime in it than the next one.
        let iron = blend(
            task.colour,
            rgb(158, 92, 62),
            0.30 * own(at.number.into(), 4) * layers,
        );
        let lime = blend(
            iron,
            rgb(206, 186, 154),
            0.30 * smooth(own(at.number.into(), 5), 0.45, 1.0) * layers,
        );
        let wide = spot.cloud([0.9, 0.6], 6, task.seed(20));
        let lines = spot.noise([1.1, 0.030], task.seed(21).wrapping_add(at.number.into()));
        let rock = lit(
            lime,
            0.94 + 0.10 * wide + 0.07 * lines * layers + 0.08 * (own(at.block, 6) - 0.5) * layers,
        );
        // Crystals of feldspar and quartz, light, and of a dark mineral between them.
        let coarse = 1.0 - 0.75 * layers;
        let light = spot.noise([0.021, 0.017], task.seed(22));
        let small = spot.noise([0.013; 2], task.seed(23));
        let sand = spot.grain(0.005, task.seed(28)) - 0.5;
        let rock = blend(
            rock,
            rgb(226, 208, 186),
            0.50 * coarse * smooth(light, 0.20, 0.50),
        );
        let rock = blend(
            rock,
            rgb(66, 56, 50),
            0.62 * coarse * smooth(small, 0.36, 0.62),
        );
        let rock = lit(rock, 1.0 + 0.11 * sand);
        let new = lit(blend(rock, rgb(206, 158, 118), 0.30), 1.05);
        let rock = blend(rock, new, (0.35 + 0.45 * layers) * fresh.at(spot));
        let dark = lit(
            VARNISH,
            0.92 + 0.22 * spot.cloud([0.05; 2], 4, task.seed(24)) + 0.3 * sand,
        );
        let film = film.at(spot);
        let rock = blend(rock, dark, mix(0.51, 0.56, layers) * film);
        // Dust stays in what is low.
        let low = smooth(deep.at(spot), 0.004, 0.026);
        let rock = blend(rock, lit(DUST, 0.82), 0.50 * low);
        let [part, broke] = at.open;
        let gap = (layers * part * smooth(at.parting, 0.008, 0.0))
            .max(layers * broke * smooth(at.joint, 0.009, 0.001))
            .max(smooth(cracks.at(spot), 0.5 * pixel, -0.5 * pixel));
        Dot::new(blend(rock, rgb(52, 39, 31), 0.66 * gap), 0.05 + 0.15 * film)
    })
}

/// Mud that a flood left. It dried, split into plates, and their edges curl up.
pub(crate) fn mud(task: &Task) -> Surface {
    let (tile, wear, pixel) = (task.tile, task.wear, task.tile.fine());
    // How far the gap beside a plate is, which plate it is, and how far from its middle.
    let plates = tile.grid(|spot| {
        let bent = spot.pushed(0.014, 0.07, 3, task.seed(1));
        let large = bent.cell([0.21; 2], 0.88, task.seed(2));
        let small = bent.cell([0.105; 2], 0.88, task.seed(3));
        // About half of the large plates split once more, with a narrower gap.
        let split = large.chance(4) < mix(0.30, 0.55, wear);
        let far = |[x, y]: [f32; 2], size: f32| ((x * x + y * y).sqrt() / size).min(1.0);
        if split && small.edge < large.edge {
            (1.45 * small.edge, small.id, far(small.middle, 0.06))
        } else {
            (large.edge, large.id, far(large.middle, 0.12))
        }
    });
    let own = |id: u32, which: i32| chance(id.cast_signed(), which, task.seed(5));
    let wide = tile.grid(|spot| {
        mix(0.0035, 0.0085, wear) * (0.55 + 0.9 * spot.part([0.5; 2], 4, task.seed(6)))
    });
    let height = tile.grid(|spot| {
        let (edge, id, far) = plates.at(spot);
        let on = smooth(
            edge,
            wide.at(spot) - 0.5 * pixel,
            wide.at(spot) + 1.2 * pixel,
        );
        let curl = mix(0.004, 0.017, wear) * far * far * (0.35 + own(id, 1));
        let tilt = 0.004 * (own(id, 2) - 0.5);
        let skin = 0.0007 * spot.cloud([0.03; 2], 4, task.seed(7))
            - 0.0010 * smooth(spot.noise([0.02; 2], task.seed(8)), 0.62, 0.85);
        let low = 0.012 * spot.cloud([0.9; 2], 3, task.seed(9));
        let floor = -0.020 + 0.003 * spot.cloud([0.02; 2], 3, task.seed(10));
        low + mix(floor, curl + tilt + skin, on)
    });
    let dots = tile.grid(|spot| {
        let (edge, id, far) = plates.at(spot);
        let on = smooth(
            edge,
            wide.at(spot) - 0.4 * pixel,
            wide.at(spot) + 0.8 * pixel,
        );
        let stain = spot.cloud([0.7; 2], 6, task.seed(11));
        let silt = lit(
            task.colour,
            0.96 + 0.09 * stain
                + 0.10 * (own(id, 3) - 0.5)
                + 0.03 * spot.cloud([0.006; 2], 2, task.seed(12)),
        );
        // The thin rim that curls is lighter, because it is quite dry.
        let silt = blend(silt, rgb(214, 196, 168), 0.42 * smooth(far, 0.55, 1.0));
        let silt = blend(silt, rgb(150, 118, 88), 0.28 * smooth(stain, 0.1, 0.8));
        let sand = lit(
            rgb(140, 110, 82),
            0.80 + 0.2 * spot.grain(0.004, task.seed(13)),
        );
        let below = blend(
            rgb(58, 43, 32),
            sand,
            0.55 * spot.part([0.35; 2], 3, task.seed(14)),
        );
        Dot::new(blend(below, silt, on), 0.05)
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
