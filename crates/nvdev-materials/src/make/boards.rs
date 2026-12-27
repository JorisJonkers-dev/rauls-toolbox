// SPDX-License-Identifier: GPL-3.0-only

//! What is made of boards: siding, bare boards, and boards nailed over a window.

use super::Task;
use crate::grid::{Grid, Spot};
use crate::kind::INCH;
use crate::number::{bits, blend, chance, faded, lit, mix, rgb, smooth};
use crate::surface::{Dot, Finish, Surface};
use crate::wear::{DIRT, DUST, dirt, runs, rust, stain};
use crate::wood::{Cut, Wood};

/// How much of a board of siding is to be seen.
const LAP: f32 = 5.0 * INCH;
/// How far the studs behind a wall are from each other. A nail is in each.
const STUD: f32 = 16.0 * INCH;

/// Where on the siding a spot is.
#[derive(Debug, Clone, Copy)]
struct Board {
    /// A number for the board. Two boards that meet in a row have two.
    id: u32,
    /// From 0 at its upper edge to 1 at the lower one.
    down: f32,
    /// How far the end of the board is, in metres.
    end: f32,
    /// How far the next nail is, in metres.
    nail: f32,
    /// Whether that nail is there and not only its hole, from 0 to 1.
    kept: f32,
    wood: Wood,
}

/// Bevel siding whose paint comes off.
pub(crate) fn painted(task: &Task) -> Surface {
    let (tile, wear) = (task.tile, task.wear);
    let rows = (tile.metres[1] / LAP).round();
    let studs = (tile.metres[0] / STUD).round();
    let boards = tile.grid(|spot| {
        // No board lies quite level.
        let y = spot.y + 0.0014 * spot.noise([0.7, LAP], task.seed(1));
        let row = (y / LAP).floor();
        let down = y / LAP - row;
        let row = (row as i32).rem_euclid(rows as i32);
        // In two rows of three a board ends on one of the studs.
        let meets = chance(row, 1, task.seed(2)) < 0.66;
        let stud =
            (chance(row, 2, task.seed(2)) * studs).floor() * STUD + 0.004 * chance(row, 3, 5);
        let from = (spot.x - stud).rem_euclid(tile.metres[0]);
        let end = if meets {
            from.min(tile.metres[0] - from)
        } else {
            9.0
        };
        let id = bits(row, 7, task.seed(3));
        let nail = (spot.x / STUD - 0.5).round();
        let shift = |which| 0.012 * (chance(row, nail as i32, task.seed(which)) - 0.5);
        let beside = spot.x - (nail + 0.5) * STUD - shift(4);
        let up = (down - 0.80) * LAP - shift(5);
        let cut = Cut {
            spot,
            across: (down - 0.4) * LAP,
            width: 1.3 * LAP,
            board: id,
            knots: 1.0,
            pixel: tile.fine(),
        };
        Board {
            id,
            down,
            end,
            nail: (beside * beside + up * up).sqrt(),
            kept: f32::from(chance(row, nail as i32 + 40, task.seed(6)) > 0.25 * wear),
            wood: cut.wood(0.25 + 0.6 * wear),
        }
    });
    let board = |spot: Spot, which: i32| chance(which, 5, boards.at(spot).id);

    // How well the paint holds. Worst where water stays: at the lower edge, at the ends and around the nails. It breaks
    // along the wood, and flake by flake.
    let hold = tile.grid(|spot| {
        let here = boards.at(spot);
        let bent = spot.pushed(0.004, 0.03, 2, task.seed(10));
        let flake = bent.cell([0.030, 0.009], 1.0, task.seed(11));
        let small = bent.cell([0.011, 0.004], 1.0, task.seed(12));
        let patch = spot.cloud([0.42, 0.13], 4, task.seed(13));
        let edge = 0.42 * smooth(here.down, 0.72, 1.0) + 0.16 * smooth(here.down, 0.10, 0.0);
        let end = 0.38 * smooth(here.end, 0.07, 0.0) + 0.24 * smooth(here.nail, 0.022, 0.003);
        0.60 * patch + 0.30 * flake.chance(1) + 0.16 * small.chance(1)
            - edge
            - end
            - 0.20 * here.wood.ring
            - 0.22 * here.wood.split
            + 0.34 * (board(spot, 1) - 0.5)
            + 0.10 * here.wood.fibre
    });
    let top = hold.peel(mix(0.015, 0.62, wear * wear * 0.55 + wear * 0.45));
    // Below the last coat there is an older one, that holds a little longer.
    let first = hold.peel(mix(0.008, 0.50, wear * wear * 0.6 + wear * 0.4));

    // Fine cracks where the paint is about to go.
    let near = top.bare.blur(0.07);
    let craze = tile.grid(|spot| {
        let bent = spot.moved(0.0, 0.004 * spot.cloud([0.03, 0.012], 3, task.seed(20)));
        let cell = bent.cell([0.045, 0.0065], 1.0, task.seed(21));
        let old = smooth(
            near.at(spot) + 0.35 * spot.cloud([0.16, 0.03], 3, task.seed(22)),
            0.20,
            0.55,
        );
        smooth(cell.edge, 0.9 * tile.fine(), 0.1 * tile.fine()) * old * (1.0 - top.bare.at(spot))
    });

    let gap = |here: Board| smooth(here.end, 0.0022, 0.0008);
    let height: Grid<f32> = tile.grid(|spot| {
        let here = boards.at(spot);
        let bevel = 0.0105 * here.down + 0.002 * (board(spot, 2) - 0.5);
        // The lower edge is rounded off.
        let edge = 0.0035 * smooth(here.down, 0.975, 1.0);
        let hole = smooth(here.nail, 0.0042, 0.0030);
        let paint = 0.0004 * (1.0 - top.bare.at(spot)) + 0.0003 * (1.0 - first.bare.at(spot));
        bevel - edge
            + paint
            + 0.0007 * top.lip.at(spot)
            + here.wood.height(0.1 + 0.9 * first.bare.at(spot))
            - 0.0003 * craze.at(spot)
            - 0.008 * gap(here)
            - hole * mix(0.003, 0.0006, here.kept)
    });

    let nails = tile.grid(|spot| {
        let here = boards.at(spot);
        smooth(here.nail, 0.0055, 0.003)
            * here.kept
            * smooth(board(spot, 3) + 0.5 * wear, 0.35, 0.8)
    });
    let rusty = runs(&nails, 0.045 + 0.05 * wear, task.seed(30));
    let dirty = dirt(&height, wear, task.seed(31));
    // Water that carried soot over the edge of a board.
    let drops = tile.grid(|spot| {
        let here = boards.at(spot);
        let wet = smooth(spot.cloud([0.09, 0.8], 3, task.seed(33)), 0.15, 0.7);
        smooth(here.down, 0.0, 0.03) * smooth(here.down, 0.10, 0.04) * wet
    });
    let drops = runs(&drops, 0.10, task.seed(34));

    let dots = tile.grid(|spot| {
        let here = boards.at(spot);
        let sun = spot.part([0.6, 0.3], 4, task.seed(40));
        let tone = 1.0
            + 0.09 * (board(spot, 4) - 0.5)
            + 0.035 * spot.cloud([0.02, 0.006], 3, task.seed(41));
        // Paint in the sun loses its colour and becomes chalk.
        let paint = faded(task.colour, 0.12 + 0.30 * wear * sun);
        let paint = blend(paint, rgb(214, 208, 194), 0.10 + 0.24 * wear * sun);
        let paint = lit(paint, tone);
        let paint = blend(paint, lit(paint, 1.12), top.lip.at(spot));
        let paint = blend(paint, rgb(70, 60, 48), 0.42 * craze.at(spot));
        let old = lit(rgb(178, 170, 152), 0.95 + 0.10 * here.wood.fibre);
        let grey =
            0.55 + 0.7 * spot.cloud([0.25, 0.05], 3, task.seed(42)) + 0.5 * (board(spot, 6) - 0.5);
        let wood = here.wood.colour(grey, board(spot, 5));
        let wood = blend(wood, rgb(64, 53, 42), 0.55 * first.under.at(spot));
        let under = blend(old, wood, first.bare.at(spot));
        let mut colour = blend(paint, under, top.bare.at(spot));
        let stained = 0.55 * dirty.at(spot) + 0.35 * drops.at(spot) * (0.3 + 0.7 * wear);
        colour = blend(colour, DIRT, stained);
        let red = rusty.at(spot);
        colour = blend(
            colour,
            rust(0.35 + 0.5 * spot.part([0.01; 2], 2, task.seed(43))),
            0.75 * red,
        );
        colour = blend(
            colour,
            rgb(58, 40, 31),
            smooth(here.nail, 0.0036, 0.0026) * mix(0.9, 0.75, here.kept),
        );
        colour = blend(
            colour,
            rgb(26, 22, 18),
            gap(here).max(smooth(here.down, 0.012, 0.0)),
        );
        // The board above keeps the sun off.
        let shadow = 1.0 - 0.42 * smooth(here.down, 0.13, 0.0);
        let dust = 0.10 * smooth(spot.cloud([0.3, 0.2], 4, task.seed(44)), 0.0, 0.8);
        let colour = lit(blend(colour, DUST, dust), shadow);
        let shine = mix(0.26, 0.06, top.bare.at(spot))
            * (1.0 - 0.7 * dirty.at(spot))
            * (1.0 - 0.6 * wear * sun);
        Dot::new(colour, shine)
    });
    Surface {
        height,
        dots,
        finish: Finish::default(),
    }
}

/// Boards beside each other that never had paint.
pub(crate) fn bare(task: &Task) -> Surface {
    const WIDE: f32 = 10.0 * INCH;
    let (tile, wear) = (task.tile, task.wear);
    let rows = (tile.metres[1] / WIDE).round();
    let studs = (tile.metres[0] / STUD).round() as i32;
    let boards = tile.grid(|spot| {
        let y = spot.y + 0.0025 * spot.noise([0.5, WIDE], task.seed(1));
        let row = (y / WIDE).floor();
        let across = (y / WIDE - row - 0.5) * WIDE;
        let row = (row as i32).rem_euclid(rows as i32);
        let id = bits(row, 7, task.seed(3));
        // The edge is not straight: a corner broke off here and there.
        let broken = 0.010 * smooth(spot.noise([0.09, 0.06], task.seed(4)), 0.45, 0.9) * wear;
        let gap =
            0.5 * WIDE - across.abs() - 0.0022 - 0.002 * chance(row, 8, task.seed(5)) - broken;
        let stud = (spot.x / STUD).round();
        let side = i32::from(across > 0.0) + 2 * (stud as i32).rem_euclid(studs);
        let shift = |which| 0.022 * (chance(row, side, task.seed(which)) - 0.5);
        let nail = spot.x - stud * STUD + shift(10);
        let up = across.abs() - 0.3 * WIDE + shift(11);
        let cut = Cut {
            spot,
            across,
            width: WIDE,
            board: id,
            knots: 1.0,
            pixel: tile.fine(),
        };
        (
            id,
            gap,
            (nail * nail + up * up).sqrt(),
            across,
            cut.wood(0.30 + 0.5 * wear),
        )
    });
    let height = tile.grid(|spot| {
        let (id, gap, nail, across, wood) = boards.at(spot);
        let bent = (chance(1, 1, id) - 0.6) * 0.45 * across * across;
        let saw = 0.00007 * spot.noise([0.007, 0.4], id);
        let split = 0.6 * wood.split;
        0.003 * chance(2, 1, id) + bent + saw + wood.height(1.0)
            - 0.0008 * split
            - 0.016 * smooth(gap, 0.0030, -0.001)
            - 0.0012 * smooth(nail, 0.007, 0.003)
    });
    let nails = tile.grid(|spot| smooth(boards.at(spot).2, 0.0065, 0.0035));
    let halo = nails.blur(0.05);
    let rusty = runs(&nails, 0.05, task.seed(6));
    let dirty = dirt(&height, wear, task.seed(7));
    let dots = tile.grid(|spot| {
        let (id, gap, nail, _, wood) = boards.at(spot);
        let tone = chance(3, 1, id);
        let wet = spot.cloud([0.35, 0.12], 4, task.seed(8));
        let grey = 0.55 + 0.3 * wear + 0.5 * wet + 0.5 * (chance(4, 1, id) - 0.5);
        let own = lit(
            wood.colour(grey, tone),
            1.0 + 0.012 * spot.noise([0.007, 0.4], id),
        );
        // The colour asked for is that of a middle spot, so it pulls the others along.
        let own = [0, 1, 2].map(|n| own[n] * task.colour[n] / [0.545, 0.494, 0.431][n]);
        let own = blend(own, rgb(60, 54, 47), 0.5 * smooth(wet, 0.25, 0.9));
        let red = (0.55 * rusty.at(spot) + 1.4 * halo.at(spot)).min(0.85);
        let own = blend(own, rust(0.35), red);
        let own = blend(own, rust(0.12), smooth(nail, 0.0052, 0.0035));
        let own = blend(own, DIRT, 0.45 * dirty.at(spot));
        Dot::new(
            blend(own, rgb(20, 17, 14), smooth(gap, 0.0014, -0.0008)),
            0.05 + 0.03 * wood.ring,
        )
    });
    Surface {
        height,
        dots,
        finish: Finish::default(),
    }
}

/// One of the boards over a window.
#[derive(Debug, Clone, Copy)]
struct Plank {
    middle: [f32; 2],
    /// How much it goes down for each metre to the right.
    slant: f32,
    half: [f32; 2],
    id: u32,
}

impl Plank {
    /// How far to the right of its middle and below it a place is.
    fn place(&self, spot: Spot) -> [f32; 2] {
        let right = spot.x - self.middle[0];
        [right, spot.y - self.middle[1] - self.slant * right]
    }

    /// How far the edge of the board is from there: less than 0 beside it. The ends are splintered.
    fn inside(&self, spot: Spot, [right, down]: [f32; 2]) -> f32 {
        // Sawn at most ends, and broken at some.
        let broken = chance(i32::from(right > 0.0), 9, self.id) > 0.7;
        let splinter = 0.0025 * spot.noise([0.4, 0.004], self.id)
            + if broken {
                0.026 * spot.cloud([0.4, 0.030], 4, self.id.wrapping_add(1))
            } else {
                0.0
            };
        let end = self.half[0] - right.abs() + splinter;
        let side =
            self.half[1] - down.abs() + 0.0015 * spot.noise([0.1, 0.4], self.id.wrapping_add(2));
        end.min(side)
    }
}

/// Boards nailed over a window by somebody who was in a hurry.
pub(crate) fn nailed(task: &Task) -> Surface {
    let (tile, wear) = (task.tile, task.wear);
    let [wide, high] = tile.metres;
    let mut planks = Vec::new();
    let (mut y, mut row) = (0.01, 0);
    while y < high - 0.07 {
        let dice = |which| chance(row, which, task.seed(1));
        // The widths of the trade: a board that is called 6 inches wide has 5 1/2, one of 8 has 7 1/4.
        let width = [5.5 * INCH, 7.25 * INCH, 9.25 * INCH, 7.25 * INCH][(dice(1) * 4.0) as usize];
        let width = width.min(high - 0.005 - y);
        planks.push(Plank {
            middle: [0.5 * wide + 0.01 * (dice(2) - 0.5), y + 0.5 * width],
            slant: 0.055 * (dice(3) - 0.5),
            half: [0.5 * wide - 0.012 - 0.03 * dice(4), 0.5 * width],
            id: bits(row, 5, task.seed(2)),
        });
        y += width + mix(-0.004, 0.030, dice(5));
        row += 1;
    }
    // Those that were put on last lie on the others.
    planks.sort_by_key(|plank| plank.id);
    let boards = tile.grid(|spot| {
        let place = |(number, plank): (usize, &Plank)| {
            let at = plank.place(spot);
            (plank.inside(spot, at), number, at)
        };
        let all = planks.iter().enumerate().map(place);
        let first = all.fold((-1.0, 0, [0.0; 2]), |best: (f32, usize, [f32; 2]), next| {
            // The upper one of two hides the other, and between two one sees neither.
            if next.0 > 0.0 || (best.0 < 0.0 && next.0 > best.0) {
                next
            } else {
                best
            }
        });
        let (inside, number, [right, down]) = first;
        let plank = planks[number];
        let nail = [-1.0, 1.0].map(|side| {
            [-1.0, 1.0].map(|row| {
                let shift = 0.02 * (chance(side as i32, row as i32, plank.id) - 0.5);
                let x = right - side * (plank.half[0] - 0.045 + shift);
                let y = down - row * 0.5 * plank.half[1] + shift;
                (x * x + y * y).sqrt()
            })
        });
        let cut = Cut {
            spot: Spot {
                x: spot.x + wide * chance(1, 1, plank.id),
                ..spot
            },
            across: down,
            width: 2.0 * plank.half[1],
            board: plank.id,
            knots: 1.0,
            pixel: tile.fine(),
        };
        let nail = nail.as_flattened().iter().fold(9.0_f32, |a, b| a.min(*b));
        (inside, number, nail, cut.wood(0.35 + 0.5 * wear))
    });
    let height = tile.grid(|spot| {
        let (inside, number, nail, wood) = boards.at(spot);
        let on = smooth(inside, -0.001, 0.0025);
        let head = 0.0014 * smooth(nail, 0.0058, 0.0045);
        on * (0.02 + 0.007 * number as f32) + 1.4 * wood.height(1.0) + head
    });
    let nails = tile.grid(|spot| smooth(boards.at(spot).2, 0.006, 0.004));
    let halo = nails.blur(0.05);
    let rusty = runs(&nails, 0.05 + 0.05 * wear, task.seed(6));
    let dirty = dirt(&height, wear, task.seed(7));
    let dots = tile.grid(|spot| {
        let (inside, number, nail, wood) = boards.at(spot);
        let id = planks[number].id;
        // Boards from everywhere: some new, some old, one with the rest of its paint.
        let age = chance(2, 1, id);
        let grey =
            0.35 + 0.8 * age * (0.4 + 0.8 * wear) + 0.35 * spot.cloud([0.3, 0.08], 4, task.seed(8));
        let own = wood.colour(grey, chance(3, 1, id));
        let own = [0, 1, 2].map(|n| own[n] * task.colour[n] / [0.588, 0.494, 0.38][n]);
        let flakes =
            spot.cloud([0.20, 0.05], 6, task.seed(9)) - 0.22 * wood.ring + 0.1 * wood.fibre;
        let old_paint = smooth(flakes, 0.05, 0.12) * f32::from(chance(4, 1, id) > 0.72);
        let own = blend(own, rgb(158, 172, 160), 0.8 * old_paint);
        let red = (0.55 * rusty.at(spot) + 1.4 * halo.at(spot)).min(0.8);
        let own = blend(own, rust(0.4), red);
        let own = blend(own, rust(0.2), smooth(nail, 0.0055, 0.0042));
        let own = blend(own, DIRT, 0.42 * dirty.at(spot));
        // The end of a board is dark and rough.
        let own = lit(own, mix(0.62, 1.0, smooth(inside, 0.0, 0.004)));
        Dot {
            hides: smooth(inside, -tile.fine(), tile.fine()),
            ..Dot::new(own, 0.06)
        }
    });
    Surface {
        height,
        dots,
        finish: Finish {
            level: 0.4,
            ..Finish::default()
        },
    }
}

/// Narrow strips of oak with old varnish.
pub(crate) fn floor(task: &Task) -> Surface {
    const WIDE: f32 = 2.25 * INCH;
    let (tile, wear) = (task.tile, task.wear);
    let rows = (tile.metres[1] / WIDE).round() as i32;
    let strips = tile.grid(|spot| {
        let row = (spot.y / WIDE).floor();
        let across = (spot.y / WIDE - row - 0.5) * WIDE;
        let row = (row as i32).rem_euclid(rows);
        // Three strips in a row, none as long as the next one.
        let first = chance(row, 1, task.seed(1)) * tile.metres[0];
        let along = (spot.x - first).rem_euclid(tile.metres[0]) / tile.metres[0];
        let ends = [
            0.0,
            mix(0.22, 0.42, chance(row, 2, task.seed(1))),
            mix(0.58, 0.8, chance(row, 3, task.seed(1))),
            1.0,
        ];
        let number = ends[1..3].iter().filter(|end| along > **end).count();
        let end = (along - ends[number]).min(ends[number + 1] - along) * tile.metres[0];
        let id = bits(row, number.cast_signed() as i32, task.seed(2));
        let cut = Cut {
            spot,
            across,
            width: WIDE,
            board: id,
            knots: 0.0,
            pixel: tile.fine(),
        };
        let gap = (0.5 * WIDE - across.abs() - 0.0009 * chance(row, 4, 1) * wear).min(end);
        (id, gap, cut.wood(0.05 + 0.35 * wear))
    });
    // Where people walked the varnish is gone first.
    let walked = tile.grid(|spot| {
        spot.cloud([0.8, 0.6], 5, task.seed(3)) + 0.15 * spot.cloud([0.03, 0.006], 2, task.seed(4))
    });
    let varnish = tile.grid(|spot| {
        let (id, gap, wood) = strips.at(spot);
        walked.at(spot) + 0.25 * (chance(1, 1, id) - 0.5) - 0.14 * wood.ring
            + 0.10 * smooth(gap, 0.004, 0.0)
    });
    let gone = varnish.peel(mix(0.06, 0.72, wear));
    let height = tile.grid(|spot| {
        let (id, gap, wood) = strips.at(spot);
        let cup = 0.0007 * wear * (chance(2, 1, id) - 0.3);
        cup * smooth(gap, 0.0, 0.02)
            + 0.0008 * chance(3, 1, id) * wear
            + 0.6 * wood.height(gone.bare.at(spot))
            - 0.0032 * smooth(gap, 0.0016, -0.0002)
    });
    let dirty = dirt(&height, wear, task.seed(5));
    let mut lines = crate::line::Lines::new(tile, 0.002);
    let mut dice = crate::number::Dice::new(task.seed(6));
    for _ in 0..(30.0 + 130.0 * wear) as u32 {
        let from = [dice.part() * tile.metres[0], dice.part() * tile.metres[1]];
        let to = [dice.between(-0.22, 0.22), dice.between(-0.16, 0.16)];
        let wide = dice.between(0.0002, 0.0012);
        lines.straight(from, [from[0] + to[0], from[1] + to[1]], [wide, 0.0]);
    }
    let scratched = lines.far();
    let dots = tile.grid(|spot| {
        let (id, gap, wood) = strips.at(spot);
        let bare = gone.bare.at(spot);
        let tone = chance(4, 1, id);
        let light = lit(task.colour, 1.18 + 0.30 * (tone - 0.5));
        let dark = [0, 1, 2].map(|n| task.colour[n] * [0.72, 0.62, 0.52][n]);
        let own = blend(light, dark, 0.75 * wood.ring + 0.28 * wood.fibre + 0.1);
        let own = blend(own, lit(dark, 0.5), 0.8 * wood.split);
        let old = wood.colour(0.75, tone);
        let (wet, rim) = stain(spot, 0.34, 0.42 - 0.22 * wear, task.seed(7));
        let thin = 0.45 * spot.part([0.5, 0.06], 4, task.seed(9)) * wear.sqrt();
        let own = blend(own, blend(old, lit(own, 0.92), 0.42), bare.max(thin));
        let own = blend(own, rgb(56, 44, 34), 0.26 * wet + 0.22 * rim);
        let scratch = smooth(scratched.at(spot), 0.0006, -0.0001);
        let own = blend(own, rgb(181, 154, 118), 0.42 * scratch * (1.0 - bare));
        let own = blend(own, DIRT, 0.55 * dirty.at(spot));
        let dusty = 0.32 * wear * spot.part([0.3; 2], 5, task.seed(8));
        let own = blend(own, DUST, dusty);
        let own = blend(own, rgb(24, 18, 13), 0.9 * smooth(gap, 0.0013, 0.0002));
        let shine = mix(0.62, 0.10, bare)
            * (1.0 - 0.7 * dirty.at(spot))
            * (1.0 - 1.6 * dusty)
            * (1.0 - 0.6 * scratch);
        Dot::new(own, shine)
    });
    Surface {
        height,
        dots,
        finish: Finish::default(),
    }
}
