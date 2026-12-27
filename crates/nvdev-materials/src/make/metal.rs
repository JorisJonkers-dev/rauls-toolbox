// SPDX-License-Identifier: GPL-3.0-only

//! Steel with paint, with zinc, bare and rusted.

use super::Task;
use crate::grid::{Grid, Spot, Tile};
use crate::line::Lines;
use crate::number::{Dice, Rgb, blend, faded, lit, mix, rgb, smooth};
use crate::surface::{Dot, Finish, Surface};
use crate::wear::{DIRT, DUST, dirt, runs, rust};

/// Steel that rust has eaten: scales that lie over each other, pits, and orange powder. The height is in metres.
fn eaten(spot: Spot, seed: u32) -> (f32, Rgb) {
    let bent = spot.pushed(0.006, 0.03, 3, seed);
    let scale = bent.cell([0.030, 0.026], 1.0, seed.wrapping_add(1));
    let small = bent.cell([0.009; 2], 1.0, seed.wrapping_add(2));
    let cloud = spot.cloud([0.16; 2], 6, seed.wrapping_add(3));
    let grain = spot.cloud([0.006; 2], 4, seed.wrapping_add(4));
    let pit = smooth(spot.cloud([0.012; 2], 3, seed.wrapping_add(5)), 0.28, 0.75);
    let high = 0.0006 * scale.chance(1) * smooth(scale.edge, 0.0, 0.003)
        + 0.0002 * small.chance(1)
        + 0.0004 * grain
        + 0.0007 * cloud
        - 0.0009 * pit;
    let fresh = 0.40 + 0.30 * cloud + 0.17 * grain + 0.12 * (scale.chance(2) - 0.5) - 0.22 * pit;
    (high, rust(fresh))
}

/// Scratches that go all ways, or nearly along: how far the next one is, in metres.
fn scratches(tile: Tile, count: f32, long: [f32; 2], seed: u32) -> Grid<f32> {
    let mut lines = Lines::new(tile, 3.0 * tile.fine());
    let mut dice = Dice::new(seed);
    for _ in 0..count as u32 {
        let from = [dice.part() * tile.metres[0], dice.part() * tile.metres[1]];
        let to = [0, 1].map(|axis| from[axis] + long[axis] * dice.between(-1.0, 1.0));
        lines.straight(from, to, [dice.between(0.0, 0.6) * tile.fine(), 0.0]);
    }
    lines.far()
}

/// Steel with paint. That of a car is thin and shone once; that of a door or a pump is thick and was put on with a brush.
pub(crate) fn painted(task: &Task, car: bool) -> Surface {
    let (tile, wear, pixel) = (task.tile, task.wear, task.tile.fine());
    let scratched = scratches(tile, 20.0 + 90.0 * wear, [0.16, 0.10], task.seed(1));
    let hold = tile.grid(|spot| {
        let bent = spot.pushed(0.008, 0.04, 3, task.seed(2));
        let flake = bent.cell([0.020; 2], 1.0, task.seed(3)).chance(1);
        let chip = bent.cell([0.007; 2], 1.0, task.seed(4)).chance(1);
        spot.cloud([0.34, 0.42], 6, task.seed(5)) + 0.20 * flake + 0.16 * chip
            - 0.34
                * smooth(scratched.at(spot), 2.0 * pixel, -0.5 * pixel)
                * spot.part([0.1; 2], 3, task.seed(6))
    });
    let much = mix(0.004, 0.72, wear * wear * if car { 0.8 } else { 1.0 });
    let coat = hold.peel(much);
    let below = hold.peel(0.66 * much);
    // Rust lifts the paint around it in blisters before it breaks.
    let near = below.bare.blur(0.05);
    let blister = tile.grid(|spot| {
        let bump = smooth(spot.noise([0.011; 2], task.seed(7)), 0.20, 0.80);
        bump * smooth(near.at(spot), 0.04, 0.30) * (1.0 - coat.bare.at(spot))
    });
    let height = tile.grid(|spot| {
        let (rough, _) = eaten(spot, task.seed(10));
        let film = if car { 0.0003 } else { 0.0005 };
        let brush = if car {
            0.0
        } else {
            0.00007 * spot.cloud([0.010, 0.25], 3, task.seed(8))
        };
        let dent = 0.0035 * smooth(spot.cloud([0.22; 2], 2, task.seed(9)), 0.45, 1.0) * wear;
        let paint = film * (1.0 - coat.bare.at(spot)) + 0.5 * film * (1.0 - below.bare.at(spot));
        paint + brush + 0.0014 * blister.at(spot) + 1.6 * film * coat.lip.at(spot) - dent
            + below.bare.at(spot) * (rough - 0.0002)
            - 0.0002 * smooth(scratched.at(spot), pixel, -0.5 * pixel)
    });
    let bleeding = tile.grid(|spot| {
        let wet = smooth(spot.noise([0.02, 0.03], task.seed(11)), 0.0, 0.6);
        below.bare.at(spot) * wet * 0.85
    });
    let running = runs(&bleeding, 0.05 + 0.10 * wear, task.seed(12));
    let dirty = dirt(&height, wear, task.seed(13));
    let dots = tile.grid(|spot| {
        let sun = spot.part([0.5; 2], 5, task.seed(14));
        let chalk = wear.sqrt() * smooth(sun, 0.2, 0.9);
        let own = blend(task.colour, faded(task.colour, 0.55), 0.7 * chalk);
        let own = blend(own, rgb(202, 194, 178), 0.34 * chalk);
        let own = lit(own, 0.97 + 0.06 * spot.cloud([0.12; 2], 4, task.seed(15)));
        let own = blend(own, lit(own, 1.14), 0.8 * coat.lip.at(spot));
        let scratch = smooth(scratched.at(spot), 0.9 * pixel, -0.4 * pixel);
        let own = blend(own, rgb(190, 180, 166), 0.30 * scratch);
        let own = blend(
            own,
            rust(0.5),
            0.50 * blister.at(spot) * smooth(near.at(spot), 0.1, 0.4),
        );
        // Between the paint and the steel there is a coat against rust.
        let primer = if car {
            rgb(128, 122, 114)
        } else {
            rgb(136, 70, 52)
        };
        let own = blend(own, lit(primer, 0.94 + 0.12 * sun), coat.bare.at(spot));
        let (_, red) = eaten(spot, task.seed(10));
        let own = blend(
            own,
            lit(red, 1.0 - 0.30 * below.under.at(spot)),
            below.bare.at(spot),
        );
        let run = running.at(spot) * (1.0 - below.bare.at(spot));
        let own = blend(own, rust(0.62), 0.62 * run);
        let own = blend(own, DIRT, 0.40 * dirty.at(spot));
        // Dust that rain drew lines into.
        let film = 0.75 * spot.cloud([0.05, 0.45], 5, task.seed(16))
            + 0.6 * spot.cloud([0.5; 2], 6, task.seed(17))
            + 0.22 * spot.cloud([0.006; 2], 3, task.seed(18));
        let dusty = (0.10 + 0.40 * wear) * smooth(film, -0.5, 1.0);
        let own = blend(own, DUST, dusty);
        let gloss = if car {
            mix(0.92, 0.42, chalk)
        } else {
            mix(0.52, 0.24, chalk)
        };
        let shine = gloss
            * (1.0 - coat.bare.at(spot))
            * (1.0 - 1.1 * dusty)
            * (1.0 - 0.7 * dirty.at(spot))
            * (1.0 - 0.6 * run);
        Dot::new(own, shine + 0.04)
    });
    Surface {
        height,
        dots,
        finish: Finish::default(),
    }
}

/// Steel that is nothing but rust.
pub(crate) fn rusted(task: &Task) -> Surface {
    let (tile, wear) = (task.tile, task.wear);
    // Old scales break off in plates, and fresh rust comes out below them.
    let hold = tile.grid(|spot| {
        let bent = spot.pushed(0.012, 0.06, 4, task.seed(1));
        spot.cloud([0.22; 2], 6, task.seed(2))
            + 0.30 * bent.cell([0.040; 2], 1.0, task.seed(3)).chance(1)
    });
    let plate = hold.peel(mix(0.10, 0.55, wear));
    let height = tile.grid(|spot| {
        let (rough, _) = eaten(spot, task.seed(4));
        1.5 * rough + 0.0011 * (1.0 - plate.bare.at(spot)) + 0.0006 * plate.lip.at(spot)
    });
    let from = tile.grid(|spot| {
        0.6 * plate.under.at(spot) * smooth(spot.noise([0.03; 2], task.seed(5)), 0.0, 0.6)
    });
    let running = runs(&from, 0.10, task.seed(6));
    let dots = tile.grid(|spot| {
        let (_, red) = eaten(spot, task.seed(4));
        let pull = [0, 1, 2].map(|n| task.colour[n] / [0.463, 0.267, 0.165][n]);
        let own = [0, 1, 2].map(|n| red[n] * pull[n]);
        let old = lit(blend(own, rgb(66, 44, 36), 0.45), 0.98);
        let fresh = lit(own, 1.10);
        let own = blend(old, fresh, plate.bare.at(spot));
        let own = blend(own, lit(own, 1.2), 0.5 * plate.lip.at(spot));
        let own = blend(own, rgb(34, 24, 20), 0.45 * plate.under.at(spot));
        let own = blend(own, rust(0.95), 0.32 * running.at(spot));
        let powder = smooth(
            spot.cloud([0.09, 0.12], 7, task.seed(7))
                + 0.25 * spot.cloud([0.005; 2], 3, task.seed(8)),
            0.10,
            1.1,
        );
        let own = blend(own, rgb(160, 100, 60), 0.34 * powder);
        Dot::new(
            blend(own, DUST, 0.14 * powder),
            0.05 + 0.05 * (1.0 - plate.bare.at(spot)),
        )
    });
    Surface {
        height,
        dots,
        finish: Finish::default(),
    }
}

/// Bare steel, brushed along.
pub(crate) fn steel(task: &Task) -> Surface {
    let (tile, wear, pixel) = (task.tile, task.wear, task.tile.fine());
    let scratched = scratches(tile, 30.0 + 140.0 * wear, [0.09, 0.05], task.seed(1));
    let brushed = tile.grid(|spot| {
        0.6 * spot.cloud([0.12, 1.2 * pixel], 2, task.seed(2))
            + 0.4 * spot.cloud([0.4, 0.004], 3, task.seed(3))
    });
    let spots = tile.grid(|spot| {
        let place = spot.cloud([0.16; 2], 5, task.seed(4));
        let fine = spot.cloud([0.008; 2], 4, task.seed(5));
        smooth(fine + 0.9 * place, 1.05 - 0.75 * wear, 1.40 - 0.75 * wear)
    });
    let height = tile.grid(|spot| {
        let (rough, _) = eaten(spot, task.seed(6));
        let dent = 0.0016 * smooth(spot.cloud([0.10; 2], 2, task.seed(7)), 0.3, 1.0) * wear;
        0.000_025 * brushed.at(spot)
            - dent
            - 0.00012 * smooth(scratched.at(spot), pixel, -0.4 * pixel)
            + 0.5 * spots.at(spot) * rough
    });
    let halo = spots.blur(0.02);
    let dots = tile.grid(|spot| {
        let wide = spot.cloud([0.25; 2], 5, task.seed(8));
        let own = lit(task.colour, 0.94 + 0.09 * brushed.at(spot) + 0.08 * wide);
        // Old steel turns brown and blue where something stood on it.
        let tint = smooth(spot.cloud([0.14; 2], 5, task.seed(9)), 0.10, 0.80);
        let own = blend(own, rgb(112, 98, 84), 0.42 * wear * tint);
        let cold = smooth(spot.cloud([0.18; 2], 5, task.seed(10)), 0.25, 0.9);
        let own = blend(own, rgb(98, 104, 114), 0.30 * wear * cold);
        let scratch = smooth(scratched.at(spot), 0.9 * pixel, -0.4 * pixel);
        let own = blend(own, rgb(196, 194, 188), 0.38 * scratch);
        let (_, red) = eaten(spot, task.seed(6));
        let own = blend(own, rust(0.55), 0.55 * halo.at(spot));
        let own = blend(own, red, 0.92 * spots.at(spot));
        let grease =
            smooth(spot.cloud([0.12; 2], 6, task.seed(11)), 0.12, 0.85) * (0.2 + 0.6 * wear);
        let own = blend(own, rgb(70, 62, 52), 0.42 * grease);
        let clean = (1.0 - spots.at(spot))
            * (1.0 - 0.7 * halo.at(spot))
            * (1.0 - 0.6 * grease)
            * (1.0 - 0.4 * wear * tint);
        Dot::new(own, 0.04 + (0.74 + 0.12 * brushed.at(spot)) * clean)
    });
    Surface {
        height,
        dots,
        finish: Finish::default(),
    }
}

/// Steel that was dipped in zinc, which froze in large crystals.
pub(crate) fn galvanised(task: &Task) -> Surface {
    let (tile, wear) = (task.tile, task.wear);
    let crystal = tile.grid(|spot| {
        let cell = spot
            .pushed(0.003, 0.014, 3, task.seed(1))
            .cell([0.017; 2], 1.0, task.seed(2));
        // Each one has fine ribs in its own direction.
        let way = [cell.chance(1) - 0.5, cell.chance(2) - 0.5];
        let along = Spot {
            x: spot.x * way[0] + spot.y * way[1],
            y: 0.0,
            ..spot
        };
        (
            cell.chance(3),
            0.5 * along.noise([0.0035, 9.0], cell.id),
            cell.edge,
        )
    });
    let hold = tile.grid(|spot| {
        spot.cloud([0.16, 0.28], 6, task.seed(3)) + 0.25 * spot.cloud([0.012; 2], 3, task.seed(4))
    });
    let red = hold.peel(0.42 * smooth(wear, 0.42, 1.0));
    let bloom = tile.grid(|spot| {
        let cloud = spot.cloud([0.10, 0.17], 6, task.seed(5))
            + 0.25 * spot.cloud([0.006; 2], 2, task.seed(6));
        smooth(cloud, 0.50 - 0.75 * wear, 1.10 - 0.55 * wear)
    });
    let height = tile.grid(|spot| {
        let (tone, _, edge) = crystal.at(spot);
        let (rough, _) = eaten(spot, task.seed(7));
        let zinc = 0.00005 * tone
            + 0.00004 * smooth(edge, 0.0, 0.001)
            + 0.0006 * spot.cloud([0.09; 2], 3, task.seed(8));
        zinc + 0.00012 * bloom.at(spot) * spot.cloud([0.004; 2], 2, task.seed(9))
            + red.bare.at(spot) * (0.7 * rough - 0.0002)
    });
    let from = red.bare.map(|bare| 0.7 * bare);
    let running = runs(&from, 0.06, task.seed(10));
    let dirty = dirt(&height, 0.7 * wear, task.seed(11));
    let dots = tile.grid(|spot| {
        let (tone, rib, edge) = crystal.at(spot);
        let clear = 1.0 - 0.75 * bloom.at(spot);
        let own = lit(
            task.colour,
            0.95 + clear * (0.12 * (tone - 0.5) + 0.10 * rib - 0.025 * smooth(edge, 0.0012, 0.0)),
        );
        let own = lit(own, 1.0 + 0.05 * spot.cloud([0.2; 2], 4, task.seed(12)));
        let own = blend(own, rgb(192, 192, 186), 0.50 * bloom.at(spot));
        let run = running.at(spot) * (1.0 - red.bare.at(spot));
        let own = blend(own, rust(0.70), 0.60 * run);
        let (_, colour) = eaten(spot, task.seed(7));
        let own = blend(own, blend(colour, rust(0.7), 0.3), 0.90 * red.bare.at(spot));
        let own = blend(own, DIRT, 0.42 * dirty.at(spot));
        let dust = 0.22 * wear * smooth(spot.cloud([0.04, 0.4], 5, task.seed(13)), -0.4, 0.9);
        let clean = (1.0 - red.bare.at(spot)) * (1.0 - 0.6 * run) * (1.0 - 0.6 * dirty.at(spot));
        let shine = mix(0.50 + 0.22 * (tone - 0.5), 0.16, bloom.at(spot));
        Dot::new(blend(own, DUST, dust), 0.04 + shine * clean)
    });
    Surface {
        height,
        dots,
        finish: Finish::default(),
    }
}
