// SPDX-License-Identifier: GPL-3.0-only

//! Corrugated steel, and shingles of asphalt.

use super::Task;
use crate::kind::INCH;
use crate::number::{bits, blend, chance, lit, mix, rgb, smooth, wave};
use crate::surface::{Dot, Finish, Surface};
use crate::wear::{DIRT, DUST, dirt, runs, rust};

/// Sheets of corrugated steel. The waves run down.
pub(crate) fn corrugated(task: &Task) -> Surface {
    const PITCH: f32 = 8.0 / 3.0 * INCH;
    const SHEET: f32 = 24.0 * INCH;
    let (tile, wear) = (task.tile, task.wear);
    let sheets = (tile.metres[0] / SHEET).round() as i32;
    let screws = (tile.metres[0] / PITCH / 3.0).round() as i32;
    let high = tile.metres[1];
    // Which sheet, how far its two edges are, and how far the next screw is.
    let places = tile.grid(|spot| {
        // Two rows of sheets, whose laps do not meet, and no edge is quite straight.
        let row = i32::from(spot.y > 0.5 * high);
        let slip = 0.004 * (chance(row, 1, task.seed(1)) - 0.5)
            + 0.002 * spot.noise([9.0, 0.6], task.seed(2));
        let x = spot.x + slip;
        let number = (x / SHEET).floor();
        let along = x - number * SHEET;
        let id = bits((number as i32).rem_euclid(sheets), row, task.seed(3));
        let edge = 0.0035 * (chance(1, 1, id) - 0.5) + 0.0012 * spot.noise([0.2, 9.0], id);
        let down = (spot.y - 0.5 * high * row as f32 + edge).rem_euclid(high);
        let lap = down.min(0.5 * high - down);
        // Screws sit on every third wave, in a row just above each lap and in the middle.
        let wave = (spot.x / PITCH / 3.0).round();
        // The last one is the first one of the next tile.
        let number = (wave as i32).rem_euclid(screws);
        let shift = |which| 0.009 * (chance(number, row + which, task.seed(4)) - 0.5);
        let right = spot.x - wave * PITCH * 3.0 + shift(0);
        let rows =
            [0.06, 0.5 * high - 0.55, 0.5 * high + 0.06].map(|y| (down - y + shift(3)).abs());
        let below = rows.into_iter().fold(9.0, f32::min);
        (id, along, down, lap, (right * right + below * below).sqrt())
    });
    let dents = tile.grid(|spot| {
        let dent = spot.cloud([0.30, 0.22], 3, task.seed(5));
        smooth(dent, 0.35, 0.95) * (0.3 + 0.7 * wear)
    });
    let height = tile.grid(|spot| {
        let (_, along, down, _, screw) = places.at(spot);
        let bent = 0.05 * PITCH * spot.noise([0.5, 0.8], task.seed(6));
        let ridge = 0.25 * INCH * wave((spot.x + bent) / PITCH + 0.25);
        // The sheet that lies on top ends with an edge.
        let over = 0.0016 * smooth(along, 0.0, 0.0012) + 0.0018 * smooth(down, 0.0, 0.0015);
        let head = 0.0040 * smooth(screw, 0.0075, 0.0060) + 0.0015 * smooth(screw, 0.0130, 0.0120);
        ridge * (1.0 - 0.55 * dents.at(spot)) - 0.004 * dents.at(spot)
            + over
            + head
            + 0.00012 * spot.cloud([0.02; 2], 3, task.seed(7))
    });
    // Rust begins at the laps, the screws and in the dents, and in patches that are longer than wide.
    let hold = tile.grid(|spot| {
        let (id, along, down, _, screw) = places.at(spot);
        let side = along.min(SHEET - along);
        let patch = spot
            .pushed(0.02, 0.06, 3, task.seed(8))
            .cloud([0.22, 0.75], 6, task.seed(9));
        let fine = spot.cloud([0.012, 0.03], 3, task.seed(10));
        patch + 0.22 * fine + 0.5 * (chance(2, 1, id) - 0.5)
            - 0.55 * smooth(side, 0.035, 0.0)
            - 0.60 * smooth(down, 0.10, 0.0)
            - 0.50 * smooth(0.5 * high - down, 0.07, 0.0)
            - 0.90 * smooth(screw, 0.030, 0.006)
            - 0.30 * dents.at(spot)
    });
    let rusted = hold.peel(mix(0.015, 0.66, wear * (0.4 + 0.6 * wear)));
    let deep = hold.peel(mix(0.004, 0.38, wear * (0.35 + 0.65 * wear)));
    let from = tile.grid(|spot| {
        let (_, _, down, _, screw) = places.at(spot);
        let lap =
            smooth(down, 0.012, 0.0) * smooth(spot.cloud([0.05, 1.0], 3, task.seed(11)), 0.1, 0.6);
        (0.9 * smooth(screw, 0.014, 0.008))
            .max(lap)
            .max(0.55 * deep.bare.at(spot))
    });
    let running = runs(&from, 0.10 + 0.22 * wear, task.seed(12));
    let dirty = dirt(&height, 0.6 * wear, task.seed(13));
    let dots = tile.grid(|spot| {
        let (id, along, down, _, screw) = places.at(spot);
        let spangle = spot.cell([0.016; 2], 1.0, task.seed(14)).chance(1);
        let tone = 0.90 + 0.13 * chance(3, 1, id) + 0.05 * (spangle - 0.5);
        let zinc = lit(
            task.colour,
            tone + 0.05 * spot.cloud([0.05, 0.4], 4, task.seed(15)),
        );
        // White bloom where the zinc turned to powder.
        let bloom = smooth(spot.cloud([0.09, 0.30], 6, task.seed(16)), 0.15, 0.8);
        let own = blend(zinc, rgb(196, 194, 184), 0.40 * bloom);
        let grain = spot.cloud([0.007; 2], 3, task.seed(17));
        let fresh = 0.48 + 0.30 * spot.cloud([0.08, 0.16], 5, task.seed(18)) + 0.16 * grain;
        let own = blend(own, rust(0.72 + 0.2 * grain), 0.68 * running.at(spot));
        let thin = blend(own, rust(fresh + 0.18), 0.78);
        let own = blend(own, thin, rusted.bare.at(spot));
        let own = blend(own, rust(fresh - 0.10), 0.92 * deep.bare.at(spot));
        let own = blend(own, rust(0.05), 0.35 * smooth(screw, 0.020, 0.012));
        let own = blend(
            own,
            lit(rust(fresh), 0.8),
            0.7 * smooth(screw, 0.0125, 0.0115),
        );
        let line = smooth(along, 0.0030, 0.0).max(smooth(down, 0.0040, 0.0));
        let own = blend(own, rgb(40, 28, 22), 0.55 * line);
        // Dust stays in the valleys.
        let valley = smooth(wave(spot.x / PITCH + 0.25), 0.1, -1.0);
        let dust = 0.26 * valley * smooth(spot.cloud([0.3, 0.8], 5, task.seed(19)), -0.5, 0.7);
        let own = blend(blend(own, DUST, dust), DIRT, 0.42 * dirty.at(spot));
        let clean =
            (1.0 - rusted.bare.at(spot)) * (1.0 - 0.8 * running.at(spot)) * (1.0 - dirty.at(spot));
        Dot::new(own, 0.05 + mix(0.46, 0.22, bloom) * clean)
    });
    Surface {
        height,
        dots,
        finish: Finish {
            shade: 0.6,
            ..Finish::default()
        },
    }
}

/// Shingles of asphalt with three tabs, in rows that hide half of the one below.
pub(crate) fn shingles(task: &Task) -> Surface {
    const ROW: f32 = 5.0 * INCH;
    const TAB: f32 = 12.0 * INCH;
    const SLOT: f32 = 0.25 * INCH;
    let (tile, wear, pixel) = (task.tile, task.wear, task.tile.fine());
    let count = [
        (tile.metres[0] / TAB).round() as i32,
        (tile.metres[1] / ROW).round() as i32,
    ];
    let tabs = tile.grid(|spot| {
        // Each row lies on the one below it, and its lower edge is not straight any more.
        let sag = 0.0048 * spot.noise([0.35, ROW], task.seed(1))
            + 0.0009 * spot.cloud([0.03, ROW], 2, task.seed(2));
        let y = spot.y + sag;
        let row = (y / ROW).floor();
        let down = y - row * ROW;
        let row = (row as i32).rem_euclid(count[1]);
        let x = spot.x / TAB
            + 0.5 * f32::from(row % 2 == 1)
            + 0.03 * (chance(row, 1, task.seed(3)) - 0.5);
        let column = x.floor();
        let id = bits((column as i32).rem_euclid(count[0]), row, task.seed(4));
        let along = (x - column) * TAB;
        let slot =
            along.min(TAB - along) - 0.5 * SLOT + 0.0008 * spot.noise([0.02, 0.02], task.seed(5));
        // Corners and pieces of the lower edge are gone.
        let low = ROW - down;
        let corner = smooth(slot, 0.05, 0.0) * smooth(low, 0.05, 0.0);
        let bite = spot.cloud([0.06; 2], 4, id)
            + 0.8 * corner
            + 0.35 * smooth(low, 0.03, 0.0)
            + 0.9 * (chance(1, 1, id) - 0.5)
            - 0.7 * smooth(low.min(slot), 0.010, 0.045);
        let gone = smooth(bite, 1.50 - 0.75 * wear, 1.53 - 0.75 * wear);
        let lost = f32::from(chance(2, 1, id) < 0.05 * wear * wear);
        (id, down, slot, gone.max(lost), along / TAB - 0.5)
    });
    let bald = tile.grid(|spot| {
        let (id, down, slot, _, _) = tabs.at(spot);
        spot.cloud([0.11, 0.16], 6, task.seed(6)) + 0.5 * (chance(3, 1, id) - 0.5)
            - 0.35 * smooth(ROW - down, 0.025, 0.0)
            - 0.25 * smooth(slot, 0.012, 0.0)
            + 0.18 * spot.grain(1.3 * pixel, task.seed(7))
    });
    let bald = bald.peel(mix(0.02, 0.42, wear));
    let height = tile.grid(|spot| {
        let (id, down, slot, gone, side) = tabs.at(spot);
        let part = down / ROW;
        let on = smooth(slot, -0.5 * pixel, 0.5 * pixel) * (1.0 - gone);
        // Old tabs bend up at their lower corners.
        let curl = 0.009
            * wear
            * smooth(chance(4, 1, id), 0.35, 1.0)
            * part
            * part
            * (0.25 + 3.0 * side * side);
        let stone = 0.0005 * (spot.grain(1.25 * pixel, task.seed(8)) - 0.5)
            + 0.0004 * spot.noise([0.005; 2], task.seed(9));
        let lies = 0.0042 * part + 0.0011 * chance(5, 1, id);
        on * (0.0030 + lies + curl)
            + stone * (1.0 - 0.6 * bald.bare.at(spot))
            + 0.0006 * spot.cloud([0.12; 2], 3, id)
    });
    let dirty = dirt(&height, wear, task.seed(10));
    let dots = tile.grid(|spot| {
        let (id, down, slot, gone, _) = tabs.at(spot);
        // Stones of four colours, more of one kind on each tab.
        let which = spot.grain(1.25 * pixel, task.seed(11)) + 0.22 * (chance(6, 1, id) - 0.5);
        let shade = spot.grain(1.25 * pixel, task.seed(12));
        let stone = if which < 0.45 {
            lit(task.colour, 0.92)
        } else if which < 0.70 {
            lit(task.colour, 0.80)
        } else if which < 0.90 {
            blend(lit(task.colour, 1.10), rgb(142, 122, 100), 0.35)
        } else {
            blend(lit(task.colour, 1.25), rgb(172, 166, 152), 0.4)
        };
        let blotch = 1.0 + 0.10 * spot.cloud([0.08; 2], 4, task.seed(13));
        let tone = (0.84 + 0.30 * chance(7, 1, id)) * blotch;
        let own = lit(stone, tone * (0.93 + 0.14 * shade));
        let tar = lit(
            blend(rgb(52, 48, 45), rgb(92, 85, 77), wear),
            0.9 + 0.2 * shade,
        );
        let own = blend(own, tar, 0.80 * bald.bare.at(spot));
        // What lies below a slot or a lost piece is the row before, which never saw the sun.
        let hole = smooth(slot, 0.5 * pixel, -0.5 * pixel).max(gone);
        let own = blend(own, lit(rgb(66, 60, 55), 0.85 + 0.3 * shade), 0.72 * hole);
        let edge = smooth(ROW - down, 1.2 * pixel, 0.0) * (1.0 - hole);
        let own = blend(own, rgb(38, 34, 31), 0.45 * edge);
        let shadow = smooth(down, 0.010, 0.0);
        let own = lit(own, 1.0 - 0.45 * shadow);
        // Black streaks that rain and algae leave, and dust in the wind's lee.
        let streak = smooth(spot.cloud([0.13, 0.9], 5, task.seed(14)), 0.15, 0.9);
        let own = blend(own, rgb(48, 44, 40), 0.38 * wear * streak);
        let dust = 0.40
            * wear
            * smooth(
                spot.cloud([0.25, 0.10], 5, task.seed(15)) - 1.4 * (down / ROW - 0.35),
                -0.1,
                1.1,
            );
        let own = blend(blend(own, DUST, dust), DIRT, 0.35 * dirty.at(spot));
        Dot::new(own, 0.06 + 0.10 * bald.bare.at(spot) * (1.0 - hole))
    });
    Surface {
        height,
        dots,
        finish: Finish::default(),
    }
}

#[cfg(test)]
mod tests {
    use crate::{Kind, Order, make};

    #[test]
    fn a_screw_at_the_side_of_the_tile_is_one_screw() {
        for seed in 1..=4 {
            let height = make::surface(&Order::new(Kind::CorrugatedMetal).seed(seed)).height;
            let tile = height.tile;
            let row = |metres: f32| (metres / tile.pixel()[1]) as usize;
            // Two rows of sheets, each with a screw 6 centimetres below its upper edge.
            for sheet in [0.0, 0.5 * tile.metres[1]] {
                let rows = row(sheet + 0.03)..row(sheet + 0.09);
                // The middle of the screw's head in a column of pixels: it stands 4 millimetres above the rest.
                let middle = |column: usize| {
                    let up = |row: usize| height.values[row * tile.wide + column];
                    let mut all: Vec<f32> = rows.clone().map(up).collect();
                    all.sort_unstable_by(f32::total_cmp);
                    let head = rows
                        .clone()
                        .filter(|row| up(*row) > all[all.len() / 2] + 0.002);
                    let (sum, count) =
                        head.fold((0, 0), |(sum, count), row| (sum + row, count + 1));
                    sum as f32 / count as f32
                };
                let (left, right) = (middle(0), middle(tile.wide - 1));
                assert!(
                    (left - right).abs() <= 1.0,
                    "seed {seed}: {left} and {right}"
                );
            }
        }
    }

    #[test]
    fn the_waves_stand_up_where_they_should() {
        // The ridge is `wave((x + bent) / PITCH + 0.25)`: at x = 0 the wave is at its top,
        // at x = PITCH / 2 at its bottom. The height must follow that.
        let height = make::surface(&Order::new(Kind::CorrugatedMetal).size(64)).height;
        let tile = height.tile;
        let pitch = 8.0 / 3.0 * crate::kind::INCH;
        let across = tile.metres[0] / tile.wide as f32;
        let mut top = (0.0, 0_usize);
        let mut bottom = (0.0, 0_usize);
        for column in 0..tile.wide {
            let x = (column as f32 + 0.5) * across;
            let phase = (x / pitch + 0.25).rem_euclid(1.0);
            // The mean height of the column over all rows.
            let mean = (0..tile.high)
                .map(|row| height.values[row * tile.wide + column])
                .sum::<f32>()
                / tile.high as f32;
            // Near phase 0.25 the wave is at its top; near 0.75 at its bottom.
            let near_top = (phase - 0.25).abs() < 0.1 || (phase - 0.25).abs() > 0.9;
            let near_bottom = (phase - 0.75).abs() < 0.1;
            if near_top {
                top.0 += mean;
                top.1 += 1;
            } else if near_bottom {
                bottom.0 += mean;
                bottom.1 += 1;
            }
        }
        let top = top.0 / top.1 as f32;
        let bottom = bottom.0 / bottom.1 as f32;
        assert!(
            top > bottom + 0.002,
            "the waves are the wrong way up: top {top}, bottom {bottom}"
        );
    }
}
