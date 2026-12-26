// SPDX-License-Identifier: GPL-3.0-only

//! The wood of a pole, glass and rubber, and the thin layers of dirt that lie on other things.

use super::Task;
use crate::line::{Lines, Way};
use crate::number::{Dice, bell, blend, lit, mix, rgb, smooth};
use crate::surface::{Dot, Finish, Surface};
use crate::wear::{DIRT, DUST, dirt, runs, rust};

/// The trunk of a pine that was soaked in creosote. It runs down, and the tile goes once around the pole.
pub(crate) fn pole(task: &Task) -> Surface {
    let (tile, wear, pixel) = (task.tile, task.wear, task.tile.fine());
    let [around, long] = tile.metres;
    let mut splits = Lines::new(tile, 0.02);
    let mut dice = Dice::new(task.seed(1));
    // The wood shrinks and tears open from top to bottom. A few of the splits are wide.
    for number in 0..(16.0 + 26.0 * wear) as u32 {
        let from = [dice.part() * around, dice.part() * long];
        let wide = if number < 5 { 0.0085 } else { 0.0030 };
        let way = Way {
            length: long * dice.between(0.08, if number < 5 { 0.55 } else { 0.26 }),
            step: 0.030,
            bend: 0.09,
            back: 0.35,
            width: wide * dice.between(0.5, 1.0),
            jag: 0.03,
            branch: 0.0,
        };
        for down in [1.0, -1.0] {
            splits.crack(from, [0.02, down], &way, &mut dice);
        }
    }
    // What the irons of climbers left: short cuts on two sides.
    let mut cuts = Lines::new(tile, 0.012);
    for number in 0..(10.0 + 24.0 * wear) as u32 {
        let side = if number % 2 == 0 { 0.25 } else { 0.72 };
        let from = [
            (side + 0.07 * dice.between(-1.0, 1.0)) * around,
            dice.part() * long,
        ];
        let to = [
            from[0] + dice.between(-0.006, 0.006),
            from[1] + dice.between(0.012, 0.030),
        ];
        cuts.straight(from, to, [0.0050, 0.0012]);
    }
    let (split, cut) = (splits.far(), cuts.far());
    let wood = tile.grid(|spot| {
        // Lines of the grain, that go around a knot here and there.
        let bent = spot.moved(
            0.010 * spot.noise([0.13, 0.5], task.seed(2))
                + 0.003 * spot.noise([0.04, 0.2], task.seed(3)),
            0.0,
        );
        let line = 0.8 * bent.noise([0.0065, 0.7], task.seed(4))
            + 0.55 * bent.noise([0.0024, 0.35], task.seed(5));
        let fine = bent.noise([1.1 * pixel, 0.08], task.seed(6));
        (line, fine)
    });
    let height = tile.grid(|spot| {
        let (line, fine) = wood.at(spot);
        0.0009 * line + 0.0002 * fine + 0.003 * spot.cloud([0.2, 0.8], 3, task.seed(7))
            - 0.0090 * smooth(split.at(spot), 0.7 * pixel, -0.0015)
            - 0.0045 * smooth(cut.at(spot), 0.7 * pixel, -0.0008)
            + 0.0015 * bell(cut.at(spot), 0.003, 0.004)
    });
    let dirty = dirt(&height, 0.6 * wear, task.seed(8));
    let drops = tile.grid(|spot| smooth(spot.cloud([0.05, 0.30], 4, task.seed(9)), 0.50, 0.85));
    let tar = runs(&drops, 0.25, task.seed(10));
    let dots = tile.grid(|spot| {
        let (line, fine) = wood.at(spot);
        let bleached = spot.cloud([0.22, 0.7], 6, task.seed(11)) + 0.5 * line - 0.35 + 1.0 * wear;
        let dark = lit(task.colour, 0.74 + 0.15 * line + 0.10 * fine);
        let grey = lit(rgb(148, 136, 119), 0.88 + 0.13 * line + 0.10 * fine);
        let own = blend(dark, grey, 0.75 * smooth(bleached, -0.55, 0.95));
        let own = blend(own, rgb(42, 32, 25), 0.72 * tar.at(spot));
        let open = smooth(split.at(spot), 0.7 * pixel, -0.8 * pixel);
        let own = blend(
            own,
            lit(own, 0.76),
            0.8 * smooth(split.at(spot), 0.007, 0.0),
        );
        let own = blend(own, rgb(27, 21, 17), 0.90 * open);
        let raw = smooth(cut.at(spot), 0.8 * pixel, -0.5 * pixel);
        let own = blend(own, rgb(56, 41, 30), 0.75 * raw);
        let own = blend(
            own,
            rgb(166, 142, 110),
            0.35 * bell(cut.at(spot), 0.002, 0.003),
        );
        let dust = 0.16 * smooth(spot.cloud([0.12, 0.4], 5, task.seed(12)), -0.2, 0.9);
        let own = blend(blend(own, DIRT, 0.35 * dirty.at(spot)), DUST, dust);
        Dot::new(own, 0.06 + 0.26 * tar.at(spot) * (1.0 - open))
    });
    Surface {
        height,
        dots,
        finish: Finish::default(),
    }
}

/// A pane that nobody has cleaned for two hundred years.
pub(crate) fn glass(task: &Task) -> Surface {
    let (tile, wear, pixel) = (task.tile, task.wear, task.tile.fine());
    let [wide, high] = tile.metres;
    let mut lines = Lines::new(tile, 0.01);
    let mut dice = Dice::new(task.seed(1));
    // Where a stone hit it: cracks away from there, and some from one to the next.
    if wear > 0.45 {
        let hit = [
            wide * dice.between(0.25, 0.75),
            high * dice.between(0.25, 0.75),
        ];
        let ways = [
            [1.0, 0.1],
            [0.7, 0.8],
            [0.1, 1.0],
            [-0.6, 0.7],
            [-1.0, 0.2],
            [-0.7, -0.8],
            [0.0, -1.0],
            [0.8, -0.6],
        ];
        for towards in ways {
            let way = Way {
                length: dice.between(0.15, 0.48) * wide * (0.3 + 0.7 * wear),
                step: 0.035,
                bend: 0.07,
                back: 0.1,
                width: 1.1 * pixel,
                jag: 0.03,
                branch: 0.05,
            };
            let turned = [
                towards[0] + dice.between(-0.25, 0.25),
                towards[1] + dice.between(-0.25, 0.25),
            ];
            lines.crack(hit, turned, &way, &mut dice);
        }
    }
    let split = lines.far();
    // Rain runs down in tongues, and takes the dust with it or leaves it.
    let film = tile.grid(|spot| {
        let bent = spot.moved(0.010 * spot.noise([0.06, 0.2], task.seed(2)), 0.0);
        let run = bent.cloud([0.022, 0.7], 5, task.seed(3));
        let wide_dirt = spot.cloud([0.45; 2], 6, task.seed(4));
        // The frame keeps the corners dirty.
        let from_edge = spot.x.min(wide - spot.x).min(spot.y.min(high - spot.y));
        let frame = smooth(
            from_edge + 0.045 * spot.cloud([0.14; 2], 6, task.seed(5)),
            0.13,
            -0.02,
        );
        let drop = spot.cell([0.013; 2], 1.0, task.seed(6));
        let far = (drop.middle[0] * drop.middle[0] + drop.middle[1] * drop.middle[1]).sqrt();
        let ring = bell(far, 0.0045 * drop.chance(1), 0.0011) * f32::from(drop.chance(2) > 0.55);
        let grain = spot.cloud([0.004; 2], 2, task.seed(7));
        (0.36 + 0.30 * run + 0.40 * wide_dirt + 0.55 * frame + 0.20 * ring + 0.06 * grain)
            .clamp(0.0, 1.0)
    });
    let height = tile.grid(|spot| {
        0.0010 * spot.cloud([0.4, 0.3], 2, task.seed(8))
            + 0.00008 * film.at(spot)
            + 0.0010 * smooth(split.at(spot), pixel, 0.0)
    });
    let dots = tile.grid(|spot| {
        let much = film.at(spot);
        let own = blend(task.colour, rgb(150, 134, 108), smooth(much, 0.15, 0.8));
        let own = blend(own, rgb(96, 82, 62), 0.6 * smooth(much, 0.7, 1.0));
        let crack = smooth(split.at(spot), 0.7 * pixel, -0.3 * pixel);
        let own = blend(own, rgb(214, 220, 214), 0.8 * crack);
        let hides = 0.10 + (0.35 + 0.50 * wear) * much;
        Dot {
            hides: hides.max(0.75 * crack).min(0.96),
            ..Dot::new(own, 0.96 * (1.0 - 0.75 * much))
        }
    });
    Surface {
        height,
        dots,
        finish: Finish {
            shade: 0.2,
            level: 0.2,
            ..Finish::default()
        },
    }
}

/// Rubber that the sun made hard.
pub(crate) fn rubber(task: &Task) -> Surface {
    let (tile, wear, pixel) = (task.tile, task.wear, task.tile.fine());
    let cracks = tile.grid(|spot| {
        // Fine cracks across the way it was bent, that join each other.
        let bent = spot.pushed(0.006, 0.02, 4, task.seed(1));
        let cell = bent.cell([0.030, 0.0085], 1.0, task.seed(2));
        let net = bent.cell([0.011; 2], 1.0, task.seed(3));
        let here = spot.part([0.16; 2], 5, task.seed(4));
        let old = smooth(here, 0.85 - 0.9 * wear, 1.15 - 0.7 * wear);
        let wide = 1.1 * pixel * (0.4 + old);
        smooth(cell.edge, wide, 0.1 * wide) * old
            + 0.6 * smooth(net.edge, wide, 0.1 * wide) * smooth(old, 0.5, 1.0)
    });
    let height = tile.grid(|spot| {
        0.00012 * spot.cloud([0.004; 2], 3, task.seed(5))
            + 0.0006 * spot.cloud([0.08; 2], 3, task.seed(6))
            - 0.0011 * cracks.at(spot).min(1.0)
    });
    let dots = tile.grid(|spot| {
        let wide = spot.cloud([0.18; 2], 6, task.seed(7));
        let grain = spot.cloud([0.004; 2], 2, task.seed(8));
        let own = lit(task.colour, 0.95 + 0.14 * wide + 0.06 * grain);
        // Grey bloom, and brown dust that was pressed into it.
        let bloom = smooth(wide + 0.3 * grain, 0.35 - 0.9 * wear, 1.1 - 0.5 * wear);
        let own = blend(own, rgb(112, 107, 100), 0.52 * bloom);
        let dust = smooth(
            spot.cloud([0.07, 0.05], 7, task.seed(9)) + 0.5 * grain,
            0.25 - 0.8 * wear,
            1.5 - 0.5 * wear,
        );
        let own = blend(own, DUST, 0.30 * dust);
        let scuff = smooth(spot.cloud([0.16, 0.010], 4, task.seed(10)), 0.42, 0.85);
        let own = blend(own, rgb(98, 94, 88), 0.40 * scuff);
        let deep = cracks.at(spot).min(1.0);
        Dot::new(
            blend(own, rgb(20, 18, 16), 0.80 * deep),
            0.05 + 0.20 * (1.0 - bloom) * (1.0 - dust),
        )
    });
    Surface {
        height,
        dots,
        finish: Finish::default(),
    }
}

/// A layer without bumps of its own that is thick where `film` is.
fn layer(
    task: &Task,
    film: &crate::grid::Grid<f32>,
    dot: impl Fn(crate::grid::Spot, f32) -> Dot + Sync,
) -> Surface {
    Surface {
        height: film.map(|film| 0.0004 * film),
        dots: task.tile.grid(|spot| dot(spot, film.at(spot))),
        finish: Finish {
            shade: 0.2,
            level: 0.0,
            ..Finish::default()
        },
    }
}

/// Earth that rain threw at the foot of a wall. The lower edge of the picture stands on the ground.
pub(crate) fn foot_dirt(task: &Task) -> Surface {
    let (tile, wear) = (task.tile, task.wear);
    let high = tile.metres[1];
    let film = tile.grid(|spot| {
        // From 0 on the ground to 1 at the upper edge.
        let up = 1.0 - spot.y / high;
        let hills = 0.16 * spot.cloud([0.70, 9.0], 5, task.seed(1))
            + 0.10 * spot.cloud([0.16, 0.22], 6, task.seed(2));
        let reach = 0.30 + 0.45 * wear + 1.4 * hills;
        let band = smooth(up, reach, 0.10 * reach);
        // Drops, fewer and fewer upwards.
        let splash = |size: f32, seed: u32| {
            let cell = spot.pushed(0.2 * size, 0.6 * size, 2, seed).cell(
                [size; 2],
                1.0,
                seed.wrapping_add(1),
            );
            let far = (cell.middle[0] * cell.middle[0] + cell.middle[1] * cell.middle[1]).sqrt();
            let radius = 0.42 * size * cell.chance(1);
            smooth(far, radius, 0.6 * radius)
                * f32::from(cell.chance(2) > 0.35 + 1.1 * up / (0.5 + 0.6 * wear))
        };
        let drops = splash(0.022, task.seed(3))
            .max(splash(0.009, task.seed(5)))
            .max(splash(0.05, task.seed(7)));
        let grain = 0.80
            + 0.40 * spot.cloud([0.010; 2], 4, task.seed(9))
            + 0.25 * spot.cloud([0.05, 0.03], 4, task.seed(10));
        let run = 0.75 + 0.45 * spot.cloud([0.02, 0.3], 4, task.seed(11));
        ((band * grain * run).max(0.75 * drops * smooth(up, 0.95, 0.4)) * smooth(up, 1.0, 0.90))
            .clamp(0.0, 1.0)
    });
    layer(task, &film, |spot, film| {
        let up = 1.0 - spot.y / high;
        let own = lit(
            task.colour,
            0.95 + 0.16 * spot.cloud([0.06; 2], 5, task.seed(12)),
        );
        // It is dark where it is wet longest.
        let own = blend(
            own,
            rgb(62, 50, 38),
            0.55 * smooth(up, 0.10 + 0.08 * wear, 0.0),
        );
        Dot {
            hides: smooth(film, 0.03, 0.85) * (0.70 + 0.28 * wear),
            ..Dot::new(own, 0.03)
        }
    })
}

/// What runs down from an edge above: rust, or dirty water. The upper edge of the picture is where it begins.
pub(crate) fn from_above(task: &Task, red: bool) -> Surface {
    let (tile, wear) = (task.tile, task.wear);
    let [wide, high] = tile.metres;
    let mut dice = Dice::new(task.seed(1));
    // Places where it begins: a few narrow ones for rust, and wide ones for water.
    let count = if red {
        6.0 + 12.0 * wear
    } else {
        10.0 + 16.0 * wear
    } as u32;
    let places: Vec<[f32; 3]> = (0..count)
        .map(|_| {
            let width = if red {
                dice.between(0.004, 0.030)
            } else {
                dice.between(0.010, 0.110)
            };
            [dice.part() * wide, width, dice.between(0.35, 1.0)]
        })
        .collect();
    let from = tile.grid(|spot| {
        let one = |[x, width, strong]: &[f32; 3]| {
            let far = spot.x - x;
            let far = (far - (far / wide).round() * wide).abs();
            strong * smooth(far, *width, 0.5 * width)
        };
        let here = places.iter().map(one).fold(0.0, f32::max);
        here * smooth(spot.y, 0.035, 0.015)
    });
    let long = runs(&from, high * mix(0.16, 0.50, wear), task.seed(2));
    let short = runs(&from, high * 0.09, task.seed(3));
    let film = tile.grid(|spot| {
        let streak = 0.62
            + 0.55 * spot.cloud([0.005, 0.45], 3, task.seed(4))
            + 0.25 * spot.cloud([0.02, 0.06], 4, task.seed(5));
        let all = (long.at(spot).max(short.at(spot)) * streak).clamp(0.0, 1.0);
        // Nothing is left at the lower edge, and nothing comes in from there at the upper one.
        all * smooth(spot.y, 0.97 * high, 0.35 * high) * smooth(spot.y, 0.0, 0.02)
    });
    layer(task, &film, |spot, film| {
        let tone = spot.cloud([0.03, 0.12], 4, task.seed(6));
        let own = if red {
            let own = blend(task.colour, rust(0.75 + 0.2 * tone), 0.5);
            blend(own, rust(0.25), 0.7 * smooth(film, 0.55, 1.0))
        } else {
            blend(
                lit(task.colour, 1.0 + 0.2 * tone),
                rgb(110, 98, 80),
                0.35 * smooth(film, 0.4, 0.0),
            )
        };
        let strong = if red {
            0.62 + 0.36 * wear
        } else {
            0.42 + 0.40 * wear
        };
        Dot {
            hides: strong * smooth(film, 0.02, 0.50),
            ..Dot::new(own, 0.05)
        }
    })
}
